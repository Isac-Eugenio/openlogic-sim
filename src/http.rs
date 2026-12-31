//! Dashboard HTTP embutida no simulador.
//!
//! Toda interação (ler snapshot, `SetTag`, `Run`, `Stop`) passa por `Simulator::handle`,
//! ou seja, usa o mesmo `Envelope`/`CoreService` do core e respeita todas as regras.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use openlogic_core::model::{
    Binding, DataType, PinDirection, PinPull, TagId, TagWire, Value,
};
use openlogic_core::service::CoreService;
use openlogic_protocol::{Envelope, ErrorKind, Payload, Request, Response, PROTOCOL_VERSION};

use crate::bench::{escape_json, Bench, WidgetKind};
use crate::Simulator;

const INDEX_HTML: &str = include_str!("dashboard.html");

struct HttpState {
    simulator: Arc<Mutex<Simulator>>,
    bench: Mutex<Bench>,
}

/// Sobe o servidor HTTP (bloqueante).
pub fn serve(listener: TcpListener, simulator: Simulator) -> io::Result<()> {
    serve_with(listener, crate::shared(simulator))
}

/// Sobe o servidor HTTP compartilhando o mesmo simulador do servidor de protocolo.
pub fn serve_with(listener: TcpListener, simulator: Arc<Mutex<Simulator>>) -> io::Result<()> {
    let state = Arc::new(HttpState {
        simulator,
        bench: Mutex::new(Bench::new()),
    });
    for stream in listener.incoming() {
        let stream = stream?;
        let state = Arc::clone(&state);
        thread::spawn(move || {
            if let Err(err) = handle_connection(stream, state) {
                eprintln!("openlogic-sim dashboard: {err}");
            }
        });
    }
    Ok(())
}

fn handle_connection(mut stream: TcpStream, state: Arc<HttpState>) -> io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    loop {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..read]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() > 16 * 1024 {
            break;
        }
    }

    let request = String::from_utf8_lossy(&buf);
    let first_line = request.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    let (path, query) = match target.split_once('?') {
        Some((path, query)) => (path, query),
        None => (target, ""),
    };

    let (status, content_type, body) = route(method, path, query, &state);
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Internal Server Error",
    };
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Cache-Control: no-store\r\n\
         Connection: close\r\n\
         \r\n\
         {body}",
        body.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

fn route(
    method: &str,
    path: &str,
    query: &str,
    state: &Arc<HttpState>,
) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", INDEX_HTML.to_string()),
        ("GET", "/api/state") => with_state(state, |sim, bench| poll_state(sim, bench)),
        ("POST", "/api/run") => with_state(state, |sim, bench| {
            let _ = sim.handle(Envelope::new(Payload::Request(Request::Run)));
            poll_state(sim, bench)
        }),
        ("POST", "/api/stop") => with_state(state, |sim, bench| {
            let _ = sim.handle(Envelope::new(Payload::Request(Request::Stop)));
            poll_state(sim, bench)
        }),
        ("POST", "/api/set") => with_state(state, |sim, bench| {
            let id = parse_tag_id(query)?;
            let kind = query_param(query, "kind")
                .map(percent_decode)
                .ok_or_else(|| "kind ausente".to_string())?;
            let raw = query_param(query, "value")
                .map(percent_decode)
                .ok_or_else(|| "value ausente".to_string())?;
            let value = parse_value(&kind, &raw)?;
            let response = sim.handle(Envelope::new(Payload::Request(Request::SetTag {
                id,
                value,
            })));
            if let Payload::Response(Response::Error(err)) = response.payload {
                return Err(format!("{err:?}"));
            }
            poll_state(sim, bench)
        }),
        ("GET", "/api/objects") => with_state(state, |_, bench| Ok(bench.to_json_array())),
        ("POST", "/api/objects") => with_state_mut(state, |sim, bench| {
            let kind_raw = query_param(query, "kind")
                .map(percent_decode)
                .ok_or_else(|| "kind ausente".to_string())?;
            let kind = WidgetKind::parse(&kind_raw)
                .ok_or_else(|| format!("tipo de objeto inválido: {kind_raw}"))?;
            let tag_id = parse_tag_id(query)?;
            let label = query_param(query, "label")
                .map(percent_decode)
                .unwrap_or_default()
                .trim()
                .to_string();
            let text = query_param(query, "text")
                .map(percent_decode)
                .unwrap_or_default()
                .trim()
                .to_string();
            let min = parse_f64_param(query, "min", 0.0)?;
            let max = parse_f64_param(query, "max", 100.0)?;
            if max <= min {
                return Err("max deve ser maior que min".to_string());
            }
            let color = query_param(query, "color")
                .map(percent_decode)
                .unwrap_or_else(|| "#5aaaff".to_string());
            if !valid_color(&color) {
                return Err("color deve ser hex no formato #RRGGBB".to_string());
            }
            let size = parse_f64_param(query, "size", 48.0)?;
            if !(8.0..=200.0).contains(&size) {
                return Err("size deve estar entre 8 e 200".to_string());
            }
            let group = query_param(query, "group")
                .map(percent_decode)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty());
            let x = query_param(query, "x")
                .map(|raw| parse_f64_value("x", raw))
                .transpose()?;
            let y = query_param(query, "y")
                .map(|raw| parse_f64_value("y", raw))
                .transpose()?;

            let snapshot = sim.handle(Envelope::new(Payload::Request(Request::Poll)));
            let Payload::Response(Response::Snapshot { tags, .. }) = snapshot.payload else {
                return Err("carregue um programa antes de adicionar objetos".to_string());
            };
            let tag = tags
                .iter()
                .find(|tag| tag.id == tag_id)
                .ok_or_else(|| format!("tag {tag_id} não encontrada"))?;
            if !kind.compatible(tag.data_type) {
                return Err(format!(
                    "objeto {} não aceita variável do tipo {}",
                    kind.as_str(),
                    data_type_name(tag.data_type)
                ));
            }
            let label = if label.is_empty() {
                tag.name.as_str().to_string()
            } else {
                label
            };
            let added = bench.add(kind, tag_id, label, text, min, max, color, size, group);
            if let Some(widget) = bench.get_mut(added.id) {
                if let Some(x) = x {
                    widget.x = x.clamp(0.0, 10_000.0);
                }
                if let Some(y) = y {
                    widget.y = y.clamp(0.0, 10_000.0);
                }
            }
            poll_state(sim, bench)
        }),
        ("POST", "/api/objects/update") | ("PATCH", "/api/objects") => {
            with_state_mut(state, |sim, bench| {
                let id = query_param(query, "id")
                    .and_then(|raw| raw.parse::<u32>().ok())
                    .ok_or_else(|| "id inválido".to_string())?;

                let label = query_param(query, "label").map(percent_decode);
                let text = query_param(query, "text").map(percent_decode);
                let color = query_param(query, "color").map(percent_decode);
                if let Some(color) = &color {
                    if !valid_color(color) {
                        return Err("color deve ser hex no formato #RRGGBB".to_string());
                    }
                }
                let size = match query_param(query, "size") {
                    Some(raw) => Some(parse_f64_value("size", raw)?),
                    None => None,
                };
                if let Some(size) = size {
                    if !(8.0..=200.0).contains(&size) {
                        return Err("size deve estar entre 8 e 200".to_string());
                    }
                }
                let min = match query_param(query, "min") {
                    Some(raw) => Some(parse_f64_value("min", raw)?),
                    None => None,
                };
                let max = match query_param(query, "max") {
                    Some(raw) => Some(parse_f64_value("max", raw)?),
                    None => None,
                };
                let x = match query_param(query, "x") {
                    Some(raw) => Some(parse_f64_value("x", raw)?),
                    None => None,
                };
                let y = match query_param(query, "y") {
                    Some(raw) => Some(parse_f64_value("y", raw)?),
                    None => None,
                };
                let group = query_param(query, "group").map(percent_decode);
                let new_tag = query_param(query, "tag")
                    .or_else(|| query_param(query, "tag_id"))
                    .map(|raw| raw.parse::<TagId>().map_err(|_| "tag inválida".to_string()))
                    .transpose()?;

                // Valida tudo antes de mutar para não deixar o objeto pela metade em caso de erro.
                let current = bench
                    .get(id)
                    .ok_or_else(|| format!("objeto {id} não encontrado"))?;
                let kind = current.kind;
                let next_min = min.unwrap_or(current.min);
                let next_max = max.unwrap_or(current.max);
                if next_max <= next_min {
                    return Err("max deve ser maior que min".to_string());
                }
                if let Some(tag_id) = new_tag {
                    let snapshot = sim.handle(Envelope::new(Payload::Request(Request::Poll)));
                    let Payload::Response(Response::Snapshot { tags, .. }) = snapshot.payload
                    else {
                        return Err("carregue um programa antes de vincular variáveis".to_string());
                    };
                    let tag = tags
                        .iter()
                        .find(|tag| tag.id == tag_id)
                        .ok_or_else(|| format!("tag {tag_id} não encontrada"))?;
                    if !kind.compatible(tag.data_type) {
                        return Err(format!(
                            "objeto {} não aceita variável do tipo {}",
                            kind.as_str(),
                            data_type_name(tag.data_type)
                        ));
                    }
                }

                let widget = bench
                    .get_mut(id)
                    .ok_or_else(|| format!("objeto {id} não encontrado"))?;
                if let Some(tag_id) = new_tag {
                    widget.tag_id = tag_id;
                }
                if let Some(label) = label {
                    let label = label.trim();
                    if !label.is_empty() {
                        widget.label = label.to_string();
                    }
                }
                if let Some(text) = text {
                    widget.text = text.trim().to_string();
                }
                if let Some(color) = color {
                    widget.color = color;
                }
                if let Some(size) = size {
                    widget.size = size;
                }
                widget.min = next_min;
                widget.max = next_max;
                if let Some(x) = x {
                    widget.x = x.clamp(0.0, 10_000.0);
                }
                if let Some(y) = y {
                    widget.y = y.clamp(0.0, 10_000.0);
                }
                if let Some(group) = group {
                    let group = group.trim();
                    widget.group = if group.is_empty() {
                        None
                    } else {
                        Some(group.to_string())
                    };
                }
                poll_state(sim, bench)
            })
        }
        ("DELETE", "/api/objects") | ("POST", "/api/objects/delete") => {
            with_state_mut(state, |sim, bench| {
                let id = query_param(query, "id")
                    .and_then(|raw| raw.parse::<u32>().ok())
                    .ok_or_else(|| "id inválido".to_string())?;
                bench
                    .remove(id)
                    .ok_or_else(|| format!("objeto {id} não encontrado"))?;
                poll_state(sim, bench)
            })
        }
        ("GET", _) => json_error(404, "rota não encontrada"),
        _ => json_error(405, "método não permitido"),
    }
}

fn with_state<F>(state: &Arc<HttpState>, action: F) -> (u16, &'static str, String)
where
    F: FnOnce(&mut Simulator, &Bench) -> Result<String, String>,
{
    let mut sim = match state.simulator.lock() {
        Ok(sim) => sim,
        Err(_) => return json_error(500, "simulador envenenado"),
    };
    let bench = match state.bench.lock() {
        Ok(bench) => bench,
        Err(_) => return json_error(500, "banco de testes envenenado"),
    };
    match action(&mut sim, &bench) {
        Ok(body) => (200, "application/json", body),
        Err(err) => json_error(400, &err),
    }
}

fn with_state_mut<F>(state: &Arc<HttpState>, action: F) -> (u16, &'static str, String)
where
    F: FnOnce(&mut Simulator, &mut Bench) -> Result<String, String>,
{
    let mut sim = match state.simulator.lock() {
        Ok(sim) => sim,
        Err(_) => return json_error(500, "simulador envenenado"),
    };
    let mut bench = match state.bench.lock() {
        Ok(bench) => bench,
        Err(_) => return json_error(500, "banco de testes envenenado"),
    };
    match action(&mut sim, &mut bench) {
        Ok(body) => (200, "application/json", body),
        Err(err) => json_error(400, &err),
    }
}

fn json_error(status: u16, message: &str) -> (u16, &'static str, String) {
    (
        status,
        "application/json",
        format!("{{\"error\":\"{}\"}}", escape_json(message)),
    )
}

fn poll_state(sim: &mut Simulator, bench: &Bench) -> Result<String, String> {
    let response = sim.handle(Envelope::new(Payload::Request(Request::Poll)));
    match response.payload {
        Payload::Response(Response::Snapshot { scan, tags }) => {
            Ok(state_json(sim.is_running(), scan, &tags, bench))
        }
        Payload::Response(Response::Error(ErrorKind::BadProgram)) => Ok(empty_state_json(bench)),
        Payload::Response(Response::Error(kind)) => Err(format!("{kind:?}")),
        _ => Err("resposta inesperada do simulador".to_string()),
    }
}

fn empty_state_json(bench: &Bench) -> String {
    format!(
        "{{\"ok\":true,\"protocol\":{PROTOCOL_VERSION},\"loaded\":false,\
         \"running\":false,\"scan\":0,\"tags\":[],\"objects\":{}}}",
        bench.to_json_array()
    )
}

fn parse_tag_id(query: &str) -> Result<TagId, String> {
    query_param(query, "id")
        .and_then(|raw| raw.parse::<TagId>().ok())
        .or_else(|| {
            query_param(query, "tag").and_then(|raw| raw.parse::<TagId>().ok())
        })
        .ok_or_else(|| "id/tag inválido".to_string())
}

fn parse_f64_param(query: &str, key: &str, default: f64) -> Result<f64, String> {
    match query_param(query, key) {
        Some(raw) => parse_f64_value(key, raw),
        None => Ok(default),
    }
}

fn parse_f64_value(key: &str, raw: &str) -> Result<f64, String> {
    raw.parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| format!("{key} inválido"))
}

fn valid_color(color: &str) -> bool {
    let bytes = color.as_bytes();
    (bytes.len() == 4 || bytes.len() == 7)
        && bytes[0] == b'#'
        && bytes[1..].iter().all(|byte| byte.is_ascii_hexdigit())
}

fn parse_value(kind: &str, raw: &str) -> Result<Value, String> {
    match kind {
        "Bool" => match raw {
            "true" | "1" => Ok(Value::Bool(true)),
            "false" | "0" => Ok(Value::Bool(false)),
            _ => Err("valor bool inválido".to_string()),
        },
        "Int" => raw
            .parse::<i32>()
            .map(Value::Int)
            .map_err(|_| "valor Int inválido".to_string()),
        "Real" => raw
            .parse::<f32>()
            .map(Value::Real)
            .map_err(|_| "valor Real inválido".to_string()),
        "Time" => raw
            .parse::<u32>()
            .map(Value::Time)
            .map_err(|_| "valor Time inválido".to_string()),
        _ => Err(format!("tipo desconhecido: {kind}")),
    }
}

fn query_param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=')?;
        (name == key).then_some(value)
    })
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&value[index + 1..index + 3], 16) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn state_json(running: bool, scan: u32, tags: &[TagWire], bench: &Bench) -> String {
    let mut out = String::new();
    out.push_str("{\"ok\":true,\"protocol\":");
    out.push_str(&PROTOCOL_VERSION.to_string());
    out.push_str(",\"loaded\":true,\"running\":");
    out.push_str(if running { "true" } else { "false" });
    out.push_str(",\"scan\":");
    out.push_str(&scan.to_string());
    out.push_str(",\"tags\":[");
    for (index, tag) in tags.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"id\":");
        out.push_str(&tag.id.to_string());
        out.push_str(",\"name\":\"");
        out.push_str(&escape_json(tag.name.as_str()));
        out.push_str("\",\"data_type\":\"");
        out.push_str(data_type_name(tag.data_type));
        out.push_str("\",\"value\":");
        out.push_str(&value_json(tag.value));
        out.push_str(",\"binding\":");
        out.push_str(&binding_json(tag.binding));
        out.push('}');
    }
    out.push_str("],\"objects\":");
    out.push_str(&bench.to_json_array());
    out.push('}');
    out
}

fn data_type_name(data_type: DataType) -> &'static str {
    match data_type {
        DataType::Bool => "Bool",
        DataType::Int => "Int",
        DataType::Real => "Real",
        DataType::Time => "Time",
    }
}

fn value_json(value: Value) -> String {
    match value {
        Value::Bool(value) => value.to_string(),
        Value::Int(value) => value.to_string(),
        Value::Real(value) => {
            if value.is_finite() {
                value.to_string()
            } else {
                "null".to_string()
            }
        }
        Value::Time(value) => value.to_string(),
    }
}

fn binding_json(binding: Option<Binding>) -> String {
    match binding {
        Some(Binding::Gpio(cfg)) => {
            let direction = match cfg.direction {
                PinDirection::Input => "in",
                PinDirection::Output => "out",
            };
            let pull = match cfg.pull {
                PinPull::None => "none",
                PinPull::Up => "up",
                PinPull::Down => "down",
            };
            format!("\"gpio:{direction}:pin{}:{pull}\"", cfg.pin)
        }
        None => "null".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlogic_core::compile::compile;
    use openlogic_core::model::{
        Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup,
    };

    fn test_state() -> Arc<HttpState> {
        let mut program = Program::with_target(TargetSetup::default());
        program.add_tag(Tag::new(1, "botao", Value::Bool(false))).unwrap();
        program.add_tag(Tag::new(2, "bomba", Value::Bool(false))).unwrap();
        program
            .add_tag(Tag::new(3, "temperatura", Value::Real(25.0)))
            .unwrap();
        program
            .add_rung(Rung::with_elements(
                1,
                vec![
                    Element::new(
                        LadderElementKind::NormalOpen,
                        1,
                        1,
                        0,
                        Some(Operand::Tag(1)),
                    ),
                    Element::new(
                        LadderElementKind::Coil,
                        1,
                        5,
                        0,
                        Some(Operand::Tag(2)),
                    ),
                ],
            ))
            .unwrap();
        let ir = compile(&program).unwrap();

        let mut sim = Simulator::new();
        sim.load_ir(ir).unwrap();
        Arc::new(HttpState {
            simulator: crate::shared(sim),
            bench: Mutex::new(Bench::new()),
        })
    }

    #[test]
    fn create_places_at_drop_position_and_update_rebinds_compatible_tag() {
        let state = test_state();

        let (status, _, body) = route(
            "POST",
            "/api/objects",
            "kind=lamp&tag=2&x=140&y=90",
            &state,
        );
        assert_eq!(status, 200, "{body}");
        {
            let bench = state.bench.lock().unwrap();
            let widget = bench.get(1).unwrap();
            assert_eq!((widget.x, widget.y), (140.0, 90.0));
            assert_eq!(widget.tag_id, 2);
            assert_eq!(widget.label, "bomba");
        }

        // Tag numérica não combina com lâmpada: rejeita sem alterar nada.
        let (status, _, _) = route("POST", "/api/objects/update", "id=1&tag=3", &state);
        assert_eq!(status, 400);
        assert_eq!(state.bench.lock().unwrap().get(1).unwrap().tag_id, 2);

        // Outra Bool: aceita.
        let (status, _, body) = route("POST", "/api/objects/update", "id=1&tag=1", &state);
        assert_eq!(status, 200, "{body}");
        assert_eq!(state.bench.lock().unwrap().get(1).unwrap().tag_id, 1);

        // min/max inválidos: rejeita sem corromper os valores anteriores.
        let (status, _, _) =
            route("POST", "/api/objects/update", "id=1&min=80&max=10", &state);
        assert_eq!(status, 400);
        {
            let bench = state.bench.lock().unwrap();
            let widget = bench.get(1).unwrap();
            assert_eq!((widget.min, widget.max), (0.0, 100.0));
        }

        // Coordenadas não finitas são recusadas.
        let (status, _, _) =
            route("POST", "/api/objects", "kind=lamp&tag=1&x=NaN", &state);
        assert_eq!(status, 400);
    }
}
