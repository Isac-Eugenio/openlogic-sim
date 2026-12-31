//! Dashboard HTTP embutida no simulador (OpenLogic Lab).
//!
//! Toda interação passa pelo mesmo `Arc<Mutex<Simulator>>` (lock único) e, quando
//! aplicável, pelo `CoreService` (`Envelope`/`Request`), respeitando as regras do core.
//! Os objetos da bancada vivem em `Simulator::bench`, no mesmo estado do scan.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use openlogic_core::model::{Binding, DataType, PinDirection, PinPull, TagId, TagWire, Value};
use openlogic_core::service::CoreService;
use openlogic_protocol::{Envelope, ErrorKind, Payload, Request, Response, PROTOCOL_VERSION};

use crate::bench::{escape_json, valid_color, WidgetKind};
use crate::{data_type_label, Simulator};

const INDEX_HTML: &str = include_str!("dashboard.html");
const SYMBOLS_JS: &str = include_str!("symbols.js");
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

struct HttpState {
    simulator: Arc<Mutex<Simulator>>,
}

/// Sobe o servidor HTTP (bloqueante).
pub fn serve(listener: TcpListener, simulator: Simulator) -> io::Result<()> {
    serve_with(listener, crate::shared(simulator))
}

/// Sobe o servidor HTTP compartilhando o mesmo simulador do servidor de protocolo.
pub fn serve_with(listener: TcpListener, simulator: Arc<Mutex<Simulator>>) -> io::Result<()> {
    let state = Arc::new(HttpState { simulator });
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

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn parse_content_length(headers: &str) -> io::Result<usize> {
    for line in headers.lines().skip(1) {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case("content-length") {
            return value
                .trim()
                .parse::<usize>()
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Content-Length inválido"));
        }
    }
    Ok(0)
}

fn handle_connection(mut stream: TcpStream, state: Arc<HttpState>) -> io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 4096];
    let header_end = loop {
        if let Some(pos) = find_header_end(&buf) {
            break pos;
        }
        if buf.len() > 32 * 1024 {
            return write_response(
                &mut stream,
                json_error(400, "cabeçalho HTTP excede o limite permitido"),
            );
        }
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break find_header_end(&buf).unwrap_or(0);
        }
        buf.extend_from_slice(&chunk[..read]);
    };

    let header_text = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let content_length = match parse_content_length(&header_text) {
        Ok(len) => len,
        Err(_) => {
            return write_response(&mut stream, json_error(400, "Content-Length inválido"));
        }
    };
    if content_length > MAX_BODY_BYTES {
        return write_response(
            &mut stream,
            json_error(400, "corpo da requisição excede o limite de 2 MB"),
        );
    }

    let body_start = header_end + 4;
    let total_needed = body_start + content_length;
    while buf.len() < total_needed {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..read]);
    }
    if buf.len() < total_needed {
        return write_response(
            &mut stream,
            json_error(400, "corpo da requisição incompleto"),
        );
    }

    let body = match std::str::from_utf8(&buf[body_start..total_needed]) {
        Ok(text) => text,
        Err(_) => {
            return write_response(&mut stream, json_error(400, "corpo deve ser UTF-8 válido"));
        }
    };

    let first_line = header_text.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    let (path, query) = match target.split_once('?') {
        Some((path, query)) => (path, query),
        None => (target, ""),
    };

    let (status, content_type, resp_body) = route(method, path, query, body, &state);
    write_response(&mut stream, (status, content_type, resp_body))
}

fn write_response(
    stream: &mut TcpStream,
    (status, content_type, body): (u16, &'static str, String),
) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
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

/// Extrai parâmetro de query string ou de corpo JSON (`{"id":1,"action":"press",...}`).
fn param_from<'a>(query: &'a str, body_json: Option<&'a serde_json::Value>, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(raw) = query_param(query, key) {
            return Some(percent_decode(raw));
        }
    }
    if let Some(obj) = body_json.and_then(|v| v.as_object()) {
        for key in keys {
            if let Some(value) = obj.get(*key) {
                if value.is_null() {
                    continue;
                }
                if let Some(s) = value.as_str() {
                    return Some(s.to_string());
                }
                return Some(value.to_string());
            }
        }
    }
    None
}

fn route(
    method: &str,
    path: &str,
    query: &str,
    body: &str,
    state: &Arc<HttpState>,
) -> (u16, &'static str, String) {
    let body_json: Option<serde_json::Value> = if body.trim_start().starts_with('{') {
        match serde_json::from_str::<serde_json::Value>(body) {
            Ok(value) => Some(value),
            Err(err) => {
                return json_error(400, &format!("corpo JSON inválido: {err}"));
            }
        }
    } else {
        None
    };

    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", INDEX_HTML.to_string()),
        ("GET", "/symbols.js") => (
            200,
            "application/javascript; charset=utf-8",
            SYMBOLS_JS.to_string(),
        ),
        ("GET", "/api/examples") => (
            200,
            "application/json",
            crate::examples::list_json().to_string(),
        ),
        ("GET", "/api/examples/get") => {
            let id = param_from(query, body_json.as_ref(), &["id"]).unwrap_or_default();
            match crate::examples::instance_json(&id) {
                Some(raw) => (200, "application/json", raw.to_string()),
                None => json_error(404, "exemplo não encontrado"),
            }
        }
        ("POST", "/api/examples/open") => {
            let Some(id) = param_from(query, body_json.as_ref(), &["id"]) else {
                return json_error(400, "id do exemplo ausente");
            };
            if crate::examples::instance_json(&id).is_none() {
                return json_error(404, &format!("exemplo '{id}' não encontrado"));
            }
            let ir = match crate::examples::program_ir(&id) {
                Ok(ir) => ir,
                Err(err) => return json_error(400, &err),
            };
            let raw = crate::examples::instance_json(&id).unwrap();
            with_sim(state, |sim| {
                sim.load_ir(ir)
                    .map_err(|err| format!("falha ao carregar programa do exemplo: {err:?}"))?;
                let _ = sim.set_running(false);
                sim.import_instance(raw)?;
                poll_state(sim)
            })
        }
        ("GET", "/api/state") => with_sim(state, |sim| poll_state(sim)),
        ("POST", "/api/run") => with_sim(state, |sim| {
            let _ = sim.handle(Envelope::new(Payload::Request(Request::Run)));
            poll_state(sim)
        }),
        ("POST", "/api/stop") => with_sim(state, |sim| {
            let _ = sim.handle(Envelope::new(Payload::Request(Request::Stop)));
            poll_state(sim)
        }),
        ("POST", "/api/set") => with_sim(state, |sim| {
            let id_raw = param_from(query, body_json.as_ref(), &["id", "tag"])
                .ok_or_else(|| "id/tag ausente".to_string())?;
            let id = id_raw
                .parse::<TagId>()
                .map_err(|_| "id/tag inválido".to_string())?;
            let kind = param_from(query, body_json.as_ref(), &["kind"])
                .ok_or_else(|| "kind ausente".to_string())?;
            let raw = param_from(query, body_json.as_ref(), &["value"])
                .ok_or_else(|| "value ausente".to_string())?;
            let value = parse_value(&kind, &raw)?;
            let response = sim.handle(Envelope::new(Payload::Request(Request::SetTag {
                id,
                value,
            })));
            if let Payload::Response(Response::Error(err)) = response.payload {
                return Err(format!("{err:?}"));
            }
            poll_state(sim)
        }),
        ("GET", "/api/catalog") => with_sim(state, |_| Ok(catalog_json())),
        ("GET", "/api/objects") => with_sim(state, |sim| Ok(sim.bench.to_json_array())),
        ("POST", "/api/objects") => with_sim(state, |sim| {
            let kind_raw = param_from(query, body_json.as_ref(), &["kind"])
                .ok_or_else(|| "kind ausente".to_string())?;
            let kind = WidgetKind::parse(&kind_raw)
                .ok_or_else(|| format!("tipo de objeto inválido: {kind_raw}"))?;
            let tag_id_raw = param_from(query, body_json.as_ref(), &["tag", "tag_id", "id"])
                .ok_or_else(|| "tag ausente".to_string())?;
            let tag_id = tag_id_raw
                .parse::<TagId>()
                .map_err(|_| "tag inválida".to_string())?;

            let min = parse_f64_opt(query, body_json.as_ref(), "min")?.unwrap_or(0.0);
            let max = parse_f64_opt(query, body_json.as_ref(), "max")?.unwrap_or(100.0);
            if max <= min {
                return Err("max deve ser maior que min".to_string());
            }
            let color = param_from(query, body_json.as_ref(), &["color"])
                .unwrap_or_else(|| "#5aaaff".to_string());
            if !valid_color(&color) {
                return Err("color deve ser hex no formato #RRGGBB".to_string());
            }
            let size = parse_f64_opt(query, body_json.as_ref(), "size")?.unwrap_or(48.0);
            if !(8.0..=200.0).contains(&size) {
                return Err("size deve estar entre 8 e 200".to_string());
            }
            let x = parse_f64_opt(query, body_json.as_ref(), "x")?;
            let y = parse_f64_opt(query, body_json.as_ref(), "y")?;
            let group = param_from(query, body_json.as_ref(), &["group"])
                .map(|v| clean_str(&v, 40))
                .filter(|v| !v.is_empty());
            let mut params = crate::bench::WidgetParams::default();
            apply_params_query(&mut params, query, body_json.as_ref(), kind)?;
            params.validate()?;

            let tags = sim
                .tag_wires()
                .ok_or_else(|| "carregue um programa antes de adicionar objetos".to_string())?;
            let tag = tags
                .iter()
                .find(|tag| tag.id == tag_id)
                .ok_or_else(|| format!("tag {tag_id} não encontrada"))?;
            if !kind.compatible(tag.data_type) {
                return Err(format!(
                    "objeto {} não aceita variável do tipo {}",
                    kind.as_str(),
                    data_type_label(tag.data_type)
                ));
            }

            let mut label = param_from(query, body_json.as_ref(), &["label"])
                .map(|v| clean_str(&v, 80))
                .unwrap_or_default();
            if label.is_empty() {
                label = tag.name.as_str().to_string();
            }
            let text = param_from(query, body_json.as_ref(), &["text"])
                .map(|v| clean_str(&v, 40))
                .unwrap_or_default();

            let source_param = param_from(
                query,
                body_json.as_ref(),
                &["source_tag_id", "source_tag"],
            );
            let source_tag_id = if let Some(raw_src) = source_param {
                let raw_src = raw_src.trim();
                if raw_src.is_empty() || raw_src == "none" || raw_src == "null" {
                    None
                } else {
                    let sid = raw_src
                        .parse::<TagId>()
                        .map_err(|_| "source_tag_id inválido".to_string())?;
                    Some(validate_source_tag(&tags, sid)?)
                }
            } else if kind == WidgetKind::ProcessSwitch {
                // Escolhe automaticamente uma tag numérica livre para o processo.
                tags.iter()
                    .find(|t| t.data_type != DataType::Bool)
                    .map(|t| t.id)
            } else {
                None
            };
            if kind == WidgetKind::ProcessSwitch && source_tag_id.is_none() {
                return Err(
                    "chave de processo precisa de uma variável numérica (source_tag_id)"
                        .to_string(),
                );
            }

            let default_desig = default_designation_for(kind, &params);
            let designation = param_from(query, body_json.as_ref(), &["designation"])
                .map(|v| clean_str(&v, 32))
                .filter(|v| !v.is_empty())
                .unwrap_or(default_desig);

            let tag_name = tag.name.as_str().to_string();
            let initial_bool = match tag.value {
                Value::Bool(v) => v,
                _ => false,
            };
            let source_name = source_tag_id
                .and_then(|sid| tags.iter().find(|t| t.id == sid))
                .map(|t| t.name.as_str().to_string())
                .unwrap_or_default();

            let (tag2_id, tag2_name, tag3_id, tag3_name) = if kind == WidgetKind::TrafficLight {
                let resolve = |keys: &[&str]| -> Result<(Option<TagId>, String), String> {
                    match param_from(query, body_json.as_ref(), keys) {
                        Some(raw) => {
                            let id = parse_bool_tag_value(&tags, &raw)?;
                            let name = id
                                .and_then(|id| tags.iter().find(|t| t.id == id))
                                .map(|t| t.name.as_str().to_string())
                                .unwrap_or_default();
                            Ok((id, name))
                        }
                        None => Ok((None, String::new())),
                    }
                };
                let (a, b) = resolve(&["tag2", "tag2_id", "yellow"])?;
                let (c, d) = resolve(&["tag3", "tag3_id", "red"])?;
                (a, b, c, d)
            } else {
                (None, String::new(), None, String::new())
            };

            let added = sim.bench.add(
                kind, tag_id, label, text, min, max, color, size, group,
            );
            if let Some(widget) = sim.bench.get_mut(added.id) {
                widget.tag_name = tag_name;
                widget.designation = designation;
                widget.params = params;
                widget.source_tag_id = source_tag_id;
                widget.source_tag_name = source_name;
                widget.tag2_id = tag2_id;
                widget.tag2_name = tag2_name;
                widget.tag3_id = tag3_id;
                widget.tag3_name = tag3_name;
                widget.switch_out = initial_bool;
                if let Some(x) = x {
                    widget.x = x.clamp(0.0, 10_000.0);
                }
                if let Some(y) = y {
                    widget.y = y.clamp(0.0, 10_000.0);
                }
            }
            poll_state(sim)
        }),
        ("POST", "/api/objects/update") | ("PATCH", "/api/objects") => {
            with_sim(state, |sim| {
                let id = param_from(query, body_json.as_ref(), &["id"])
                    .and_then(|raw| raw.parse::<u32>().ok())
                    .ok_or_else(|| "id inválido".to_string())?;

                let current = sim
                    .bench
                    .get(id)
                    .ok_or_else(|| format!("objeto {id} não encontrado"))?
                    .clone();
                let kind = current.kind;

                let next_min = parse_f64_opt(query, body_json.as_ref(), "min")?
                    .unwrap_or(current.min);
                let next_max = parse_f64_opt(query, body_json.as_ref(), "max")?
                    .unwrap_or(current.max);
                if next_max <= next_min {
                    return Err("max deve ser maior que min".to_string());
                }
                let next_size = parse_f64_opt(query, body_json.as_ref(), "size")?
                    .unwrap_or(current.size);
                if !(8.0..=200.0).contains(&next_size) {
                    return Err("size deve estar entre 8 e 200".to_string());
                }
                let next_color = param_from(query, body_json.as_ref(), &["color"])
                    .unwrap_or_else(|| current.color.clone());
                if !valid_color(&next_color) {
                    return Err("color deve ser hex no formato #RRGGBB".to_string());
                }
                let next_x = parse_f64_opt(query, body_json.as_ref(), "x")?;
                let next_y = parse_f64_opt(query, body_json.as_ref(), "y")?;

                let mut next_params = current.params.clone();
                apply_params_query(&mut next_params, query, body_json.as_ref(), kind)?;
                next_params.validate()?;

                let next_tag = param_from(query, body_json.as_ref(), &["tag", "tag_id"])
                    .map(|raw| {
                        raw.parse::<TagId>().map_err(|_| "tag inválida".to_string())
                    })
                    .transpose()?;
                let tags_opt = sim.tag_wires();
                let mut next_tag_name = current.tag_name.clone();
                if let Some(tag_id) = next_tag {
                    let tags = tags_opt
                        .as_ref()
                        .ok_or_else(|| "carregue um programa antes de vincular variáveis".to_string())?;
                    let tag = tags
                        .iter()
                        .find(|t| t.id == tag_id)
                        .ok_or_else(|| format!("tag {tag_id} não encontrada"))?;
                    if !kind.compatible(tag.data_type) {
                        return Err(format!(
                            "objeto {} não aceita variável do tipo {}",
                            kind.as_str(),
                            data_type_label(tag.data_type)
                        ));
                    }
                    next_tag_name = tag.name.as_str().to_string();
                }

                let next_source: Option<Option<TagId>> =
                    match param_from(query, body_json.as_ref(), &["source_tag_id", "source_tag"]) {
                        Some(raw_src) => {
                            let trimmed = raw_src.trim();
                            if trimmed.is_empty() || trimmed == "none" || trimmed == "null" {
                                Some(None)
                            } else {
                                let sid = trimmed
                                    .parse::<TagId>()
                                    .map_err(|_| "source_tag_id inválido".to_string())?;
                                let tags = tags_opt.as_ref().ok_or_else(|| {
                                    "carregue um programa antes de vincular variáveis".to_string()
                                })?;
                                Some(Some(validate_source_tag(tags, sid)?))
                            }
                        }
                        None => None,
                    };
                let mut next_source_name = current.source_tag_name.clone();
                let mut next_source_id = current.source_tag_id;
                if let Some(src) = next_source {
                    next_source_id = src;
                    next_source_name = src
                        .and_then(|sid| {
                            tags_opt.as_ref().and_then(|tags| {
                                tags.iter()
                                    .find(|t| t.id == sid)
                                    .map(|t| t.name.as_str().to_string())
                            })
                        })
                        .unwrap_or_default();
                }

                let (next_tag2, next_tag3): (Option<Option<TagId>>, Option<Option<TagId>>) =
                    if kind == WidgetKind::TrafficLight {
                        let parse = |keys: &[&str]| -> Result<Option<Option<TagId>>, String> {
                            match param_from(query, body_json.as_ref(), keys) {
                                Some(raw) => {
                                    let tags = tags_opt.as_ref().ok_or_else(|| {
                                        "carregue um programa antes de vincular variáveis"
                                            .to_string()
                                    })?;
                                    Ok(Some(parse_bool_tag_value(tags, &raw)?))
                                }
                                None => Ok(None),
                            }
                        };
                        (
                            parse(&["tag2", "tag2_id", "yellow"])?,
                            parse(&["tag3", "tag3_id", "red"])?,
                        )
                    } else {
                        (None, None)
                    };
                let tag_display_name = |tid: TagId| {
                    tags_opt
                        .as_ref()
                        .and_then(|tags| tags.iter().find(|t| t.id == tid))
                        .map(|t| t.name.as_str().to_string())
                        .unwrap_or_default()
                };

                let widget = sim.bench.get_mut(id).unwrap();
                if let Some(tag_id) = next_tag {
                    widget.tag_id = tag_id;
                    widget.tag_name = next_tag_name;
                }
                if let Some(t2) = next_tag2 {
                    widget.tag2_id = t2;
                    widget.tag2_name = t2.map(tag_display_name).unwrap_or_default();
                }
                if let Some(t3) = next_tag3 {
                    widget.tag3_id = t3;
                    widget.tag3_name = t3.map(tag_display_name).unwrap_or_default();
                }
                widget.source_tag_id = next_source_id;
                widget.source_tag_name = next_source_name;
                widget.params = next_params;
                if let Some(label) = param_from(query, body_json.as_ref(), &["label"]) {
                    let label = clean_str(&label, 80);
                    if !label.is_empty() {
                        widget.label = label;
                    }
                }
                if let Some(text) = param_from(query, body_json.as_ref(), &["text"]) {
                    widget.text = clean_str(&text, 40);
                }
                if let Some(desig) = param_from(query, body_json.as_ref(), &["designation"]) {
                    let desig = clean_str(&desig, 32);
                    if !desig.is_empty() {
                        widget.designation = desig;
                    }
                }
                widget.color = next_color;
                widget.size = next_size;
                widget.min = next_min;
                widget.max = next_max;
                if let Some(x) = next_x {
                    widget.x = x.clamp(0.0, 10_000.0);
                }
                if let Some(y) = next_y {
                    widget.y = y.clamp(0.0, 10_000.0);
                }
                if let Some(group) = param_from(query, body_json.as_ref(), &["group"]) {
                    let group = clean_str(&group, 40);
                    widget.group = if group.is_empty() { None } else { Some(group) };
                }
                poll_state(sim)
            })
        }
        ("DELETE", "/api/objects") | ("POST", "/api/objects/delete") => {
            with_sim(state, |sim| {
                let id = param_from(query, body_json.as_ref(), &["id"])
                    .and_then(|raw| raw.parse::<u32>().ok())
                    .ok_or_else(|| "id inválido".to_string())?;
                sim.bench
                    .remove(id)
                    .ok_or_else(|| format!("objeto {id} não encontrado"))?;
                poll_state(sim)
            })
        }
        ("POST", "/api/objects/action") => with_sim(state, |sim| {
            let id = param_from(query, body_json.as_ref(), &["id"])
                .and_then(|raw| raw.parse::<u32>().ok())
                .ok_or_else(|| "id inválido".to_string())?;
            let action = param_from(query, body_json.as_ref(), &["action"])
                .ok_or_else(|| "action ausente".to_string())?;
            let arg = parse_f64_opt(query, body_json.as_ref(), "value")?
                .or(parse_f64_opt(query, body_json.as_ref(), "direction")?);
            sim.object_action(id, &action, arg)?;
            poll_state(sim)
        }),
        ("GET", "/api/connections") => with_sim(state, |sim| Ok(sim.bench.connections_json())),
        ("POST", "/api/connections") => with_sim(state, |sim| {
            let from = param_from(query, body_json.as_ref(), &["from_object", "from"])
                .and_then(|v| v.trim().parse::<u32>().ok())
                .ok_or_else(|| "from_object inválido".to_string())?;
            let to = param_from(query, body_json.as_ref(), &["to_object", "to"])
                .and_then(|v| v.trim().parse::<u32>().ok())
                .ok_or_else(|| "to_object inválido".to_string())?;
            let from_port = param_from(query, body_json.as_ref(), &["from_port"]).unwrap_or_default();
            let to_port = param_from(query, body_json.as_ref(), &["to_port"]).unwrap_or_default();
            let kind = param_from(query, body_json.as_ref(), &["kind"]).unwrap_or_default();
            let label = param_from(query, body_json.as_ref(), &["label"]).unwrap_or_default();
            let conn = crate::bench::Connection {
                id: 0,
                from: crate::bench::ConnectionEnd { object: from, port: from_port },
                to: crate::bench::ConnectionEnd { object: to, port: to_port },
                kind,
                label,
            };
            sim.bench.add_connection(conn)?;
            poll_state(sim)
        }),
        ("DELETE", "/api/connections") | ("POST", "/api/connections/delete") => {
            with_sim(state, |sim| {
                let id = param_from(query, body_json.as_ref(), &["id"])
                    .and_then(|raw| raw.parse::<u32>().ok())
                    .ok_or_else(|| "id inválido".to_string())?;
                sim.bench
                    .remove_connection(id)
                    .ok_or_else(|| format!("conexão {id} não encontrada"))?;
                poll_state(sim)
            })
        }
        ("GET", "/api/annotations") => with_sim(state, |sim| Ok(sim.bench.annotations_json())),
        ("POST", "/api/annotations") => with_sim(state, |sim| {
            let ann = apply_annotation_params(
                crate::bench::Annotation::default(),
                query,
                body_json.as_ref(),
            )?;
            sim.bench.add_annotation(ann)?;
            poll_state(sim)
        }),
        ("PATCH", "/api/annotations") | ("PUT", "/api/annotations")
        | ("POST", "/api/annotations/update") => with_sim(state, |sim| {
            let id = param_from(query, body_json.as_ref(), &["id"])
                .and_then(|raw| raw.parse::<u32>().ok())
                .ok_or_else(|| "id inválido".to_string())?;
            let current = sim
                .bench
                .get_annotation(id)
                .cloned()
                .ok_or_else(|| format!("desenho {id} não encontrado"))?;
            let next = apply_annotation_params(current, query, body_json.as_ref())?;
            let slot = sim.bench.get_annotation_mut(id).unwrap();
            *slot = next;
            poll_state(sim)
        }),
        ("DELETE", "/api/annotations") | ("POST", "/api/annotations/delete") => {
            with_sim(state, |sim| {
                let id = param_from(query, body_json.as_ref(), &["id"])
                    .and_then(|raw| raw.parse::<u32>().ok())
                    .ok_or_else(|| "id inválido".to_string())?;
                sim.bench
                    .remove_annotation(id)
                    .ok_or_else(|| format!("desenho {id} não encontrado"))?;
                poll_state(sim)
            })
        }
        ("POST", "/api/view") | ("PUT", "/api/view") => with_sim(state, |sim| {
            let background = param_from(query, body_json.as_ref(), &["background", "bg"])
                .ok_or_else(|| "background ausente (gray, dark ou paper)".to_string())?;
            let background = match background.trim().to_lowercase().as_str() {
                "gray" | "cinza" => "gray",
                "dark" => "dark",
                "paper" => "paper",
                _ => return Err("background deve ser gray, dark ou paper".to_string()),
            };
            sim.view_background = background.to_string();
            poll_state(sim)
        }),
        ("GET", "/api/instance") => with_sim(state, |sim| sim.export_instance()),
        ("POST", "/api/instance") => with_sim(state, |sim| {
            if body.trim().is_empty() {
                return Err("corpo JSON da instância ausente".to_string());
            }
            sim.import_instance(body)?;
            poll_state(sim)
        }),
        ("GET", _) => json_error(404, "rota não encontrada"),
        _ => json_error(405, "método não permitido"),
    }
}

fn parse_bool_tag_value(tags: &[TagWire], raw: &str) -> Result<Option<TagId>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("none")
        || trimmed.eq_ignore_ascii_case("null")
    {
        return Ok(None);
    }
    let id = trimmed
        .parse::<TagId>()
        .map_err(|_| "tag inválida".to_string())?;
    let tag = tags
        .iter()
        .find(|t| t.id == id)
        .ok_or_else(|| format!("tag {id} não encontrada"))?;
    if tag.data_type != DataType::Bool {
        return Err(format!(
            "semáforo aceita apenas variáveis Bool ({})",
            tag.name.as_str()
        ));
    }
    Ok(Some(id))
}

fn apply_annotation_params(
    mut ann: crate::bench::Annotation,
    query: &str,
    body_json: Option<&serde_json::Value>,
) -> Result<crate::bench::Annotation, String> {
    if let Some(v) = param_from(query, body_json, &["kind", "type"]) {
        ann.kind = v;
    }
    if let Some(v) = parse_f64_opt(query, body_json, "x")? {
        ann.x = v;
    }
    if let Some(v) = parse_f64_opt(query, body_json, "y")? {
        ann.y = v;
    }
    if let Some(v) = parse_f64_opt(query, body_json, "w")? {
        ann.w = v;
    }
    if let Some(v) = parse_f64_opt(query, body_json, "h")? {
        ann.h = v;
    }
    if let Some(v) = param_from(query, body_json, &["text"]) {
        ann.text = clean_str(&v, 200);
    }
    if let Some(v) = param_from(query, body_json, &["color"]) {
        ann.color = clean_str(&v, 16).to_lowercase();
    }
    if let Some(v) = param_from(query, body_json, &["fill"]) {
        let fill = clean_str(&v, 16).to_lowercase();
        ann.fill = if fill.is_empty() { "none".to_string() } else { fill };
    }
    if let Some(v) = parse_f64_opt(query, body_json, "stroke_width")? {
        ann.stroke_width = v;
    } else if let Some(v) = parse_f64_opt(query, body_json, "stroke")? {
        ann.stroke_width = v;
    }
    if let Some(v) = parse_f64_opt(query, body_json, "font_size")? {
        ann.font_size = v;
    } else if let Some(v) = parse_f64_opt(query, body_json, "font")? {
        ann.font_size = v;
    }
    crate::bench::validate_annotation(&mut ann)?;
    Ok(ann)
}

fn default_designation_for(kind: WidgetKind, params: &crate::bench::WidgetParams) -> String {
    if kind == WidgetKind::ProcessSwitch {
        format!("{}-101", params.switch_kind)
    } else {
        kind.default_designation().to_string()
    }
}

fn validate_source_tag(
    tags: &[TagWire],
    source_id: TagId,
) -> Result<TagId, String> {
    let tag = tags
        .iter()
        .find(|t| t.id == source_id)
        .ok_or_else(|| format!("variável de processo #{source_id} não encontrada"))?;
    if tag.data_type == DataType::Bool {
        return Err(format!(
            "source_tag_id deve ser numérica (Int/Real/Time), não Bool ({})",
            tag.name.as_str()
        ));
    }
    Ok(source_id)
}

fn apply_params_query(
    params: &mut crate::bench::WidgetParams,
    query: &str,
    body_json: Option<&serde_json::Value>,
    kind: WidgetKind,
) -> Result<(), String> {
    if let Some(v) = parse_f64_opt(query, body_json, "passo")? {
        params.passo = v;
    }
    if let Some(v) = parse_f64_opt(query, body_json, "curso_mm")? {
        params.curso_mm = v;
    }
    if let Some(v) = parse_f64_opt(query, body_json, "tempo_curso_ms")? {
        params.tempo_curso_ms = v;
    }
    if let Some(v) = param_from(query, body_json, &["switch_kind", "switchType"]) {
        params.switch_kind = v.trim().to_uppercase();
    }
    if let Some(v) = parse_f64_opt(query, body_json, "setpoint")? {
        params.setpoint = v;
    }
    if let Some(v) = parse_f64_opt(query, body_json, "histerese")? {
        params.histerese = v;
    }
    if let Some(v) = param_from(query, body_json, &["line_mode", "linha"]) {
        let mode = v.trim().to_lowercase();
        params.line_mode = match mode.as_str() {
            "field" | "campo" | "none" | "sem_linha" => "field".to_string(),
            "panel" | "painel" | "solid" | "continua" => "panel".to_string(),
            "aux" | "tracejada" | "dashed" | "auxiliar" => "aux".to_string(),
            _ => mode,
        };
    }
    if let Some(v) = param_from(query, body_json, &["unit", "unidade", "sufixo"]) {
        params.unit = clean_str(&v, 12);
    }
    if let Some(v) = param_from(query, body_json, &["color_by_range", "cor_por_faixa"]) {
        let lowered = v.trim().to_lowercase();
        params.color_by_range =
            matches!(lowered.as_str(), "true" | "1" | "on" | "sim" | "yes");
    }
    if let Some(v) = param_from(
        query,
        body_json,
        &["range_color_low", "cor_min", "cor_faixa_min"],
    ) {
        params.range_color_low = clean_str(&v, 16).to_lowercase();
    }
    if let Some(v) = param_from(
        query,
        body_json,
        &["range_color_high", "cor_max", "cor_faixa_max"],
    ) {
        params.range_color_high = clean_str(&v, 16).to_lowercase();
    }
    // `switch_kind` inválido só é erro quando o tipo usa chave de processo.
    if kind != WidgetKind::ProcessSwitch && !crate::bench::SWITCH_KINDS.contains(&params.switch_kind.as_str()) {
        params.switch_kind = "LSH".to_string();
    }
    Ok(())
}

fn clean_str(raw: &str, max_chars: usize) -> String {
    raw.chars()
        .filter(|ch| !ch.is_control() || *ch == ' ')
        .take(max_chars)
        .collect::<String>()
        .trim()
        .to_string()
}

fn catalog_json() -> String {
    let mut out = String::from("[");
    for (index, kind) in WidgetKind::ALL.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let ports: Vec<serde_json::Value> = kind
            .ports()
            .iter()
            .map(|p| serde_json::json!({"id": p.id, "label": p.label, "role": p.role}))
            .collect();
        out.push_str(
            &serde_json::json!({
                "kind": kind.as_str(),
                "label": kind.label_pt(),
                "category": kind.category(),
                "process": kind.process(),
                "norm_group": kind.norm_group().as_str(),
                "bool": kind.requires_bool(),
                "designation": kind.default_designation(),
                "ports": ports,
            })
            .to_string(),
        );
    }
    out.push(']');
    out
}

fn with_sim<F>(state: &Arc<HttpState>, action: F) -> (u16, &'static str, String)
where
    F: FnOnce(&mut Simulator) -> Result<String, String>,
{
    let mut sim = match state.simulator.lock() {
        Ok(sim) => sim,
        Err(_) => return json_error(500, "simulador envenenado"),
    };
    match action(&mut sim) {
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

fn poll_state(sim: &mut Simulator) -> Result<String, String> {
    let response = sim.handle(Envelope::new(Payload::Request(Request::Poll)));
    match response.payload {
        Payload::Response(Response::Snapshot { scan, tags }) => {
            Ok(state_json(
                sim.is_running(),
                scan,
                &tags,
                sim.bench.to_json_array(),
                &sim.bench.connections_json(),
                &sim.bench.annotations_json(),
                &sim.view_background,
            ))
        }
        Payload::Response(Response::Error(ErrorKind::BadProgram)) => Ok(empty_state_json(sim)),
        Payload::Response(Response::Error(kind)) => Err(format!("{kind:?}")),
        _ => Err("resposta inesperada do simulador".to_string()),
    }
}

fn empty_state_json(sim: &Simulator) -> String {
    state_json(
        false,
        0,
        &[],
        sim.bench.to_json_array(),
        &sim.bench.connections_json(),
        &sim.bench.annotations_json(),
        &sim.view_background,
    )
    .replacen(
        "\"loaded\":true",
        "\"loaded\":false",
        1,
    )
}

fn parse_f64_opt(
    query: &str,
    body_json: Option<&serde_json::Value>,
    key: &str,
) -> Result<Option<f64>, String> {
    match param_from(query, body_json, &[key]) {
        Some(raw) => parse_f64_value(key, &raw).map(Some),
        None => Ok(None),
    }
}

fn parse_f64_value(key: &str, raw: &str) -> Result<f64, String> {
    raw.trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| format!("{key} inválido"))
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
            .ok()
            .filter(|v| v.is_finite())
            .map(Value::Real)
            .ok_or_else(|| "valor Real inválido".to_string()),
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
        } else if bytes[index] == b'+' {
            out.push(b' ');
            index += 1;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn state_json(
    running: bool,
    scan: u32,
    tags: &[TagWire],
    objects_json: String,
    connections_json: &str,
    annotations_json: &str,
    background: &str,
) -> String {
    let background = match background {
        "paper" => "paper",
        "dark" => "dark",
        _ => "gray",
    };
    let mut out = String::new();
    out.push_str("{\"ok\":true,\"protocol\":");
    out.push_str(&PROTOCOL_VERSION.to_string());
    out.push_str(",\"loaded\":true,\"running\":");
    out.push_str(if running { "true" } else { "false" });
    out.push_str(",\"view\":{\"background\":\"");
    out.push_str(background);
    out.push_str("\"},\"scan\":");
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
        out.push_str(data_type_label(tag.data_type));
        out.push_str("\",\"value\":");
        out.push_str(&value_json(tag.value));
        out.push_str(",\"binding\":");
        out.push_str(&binding_json(tag.binding));
        out.push('}');
    }
    out.push_str("],\"objects\":");
    out.push_str(&objects_json);
    out.push_str(",\"connections\":");
    out.push_str(connections_json);
    out.push_str(",\"annotations\":");
    out.push_str(annotations_json);
    out.push('}');
    out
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
            .add_tag(Tag::new(4, "semaforo_vermelho", Value::Bool(false)))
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
        })
    }

    #[test]
    fn create_places_at_drop_position_and_update_rebinds_compatible_tag() {
        let state = test_state();

        let (status, _, body) = route(
            "POST",
            "/api/objects",
            "kind=lamp&tag=2&x=140&y=90",
            "",
            &state,
        );
        assert_eq!(status, 200, "{body}");
        {
            let sim = state.simulator.lock().unwrap();
            let widget = sim.bench.get(1).unwrap();
            assert_eq!((widget.x, widget.y), (140.0, 90.0));
            assert_eq!(widget.tag_id, 2);
            assert_eq!(widget.label, "bomba");
            assert_eq!(widget.designation, "-H1");
        }

        // Tag numérica não combina com lâmpada: rejeita sem alterar nada.
        let (status, _, _) = route("POST", "/api/objects/update", "id=1&tag=3", "", &state);
        assert_eq!(status, 400);
        assert_eq!(
            state.simulator.lock().unwrap().bench.get(1).unwrap().tag_id,
            2
        );

        // Outra Bool: aceita.
        let (status, _, body) = route("POST", "/api/objects/update", "id=1&tag=1", "", &state);
        assert_eq!(status, 200, "{body}");
        assert_eq!(
            state.simulator.lock().unwrap().bench.get(1).unwrap().tag_id,
            1
        );

        // min/max inválidos: rejeita sem corromper os valores anteriores.
        let (status, _, _) =
            route("POST", "/api/objects/update", "id=1&min=80&max=10", "", &state);
        assert_eq!(status, 400);
        {
            let sim = state.simulator.lock().unwrap();
            let widget = sim.bench.get(1).unwrap();
            assert_eq!((widget.min, widget.max), (0.0, 100.0));
        }

        // Coordenadas não finitas são recusadas.
        let (status, _, _) =
            route("POST", "/api/objects", "kind=lamp&tag=1&x=NaN", "", &state);
        assert_eq!(status, 400);
    }

    #[test]
    fn action_instance_and_catalog_routes_work() {
        let state = test_state();
        let (status, _, body) = route(
            "GET",
            "/api/catalog",
            "",
            "",
            &state,
        );
        assert_eq!(status, 200);
        let catalog: serde_json::Value = serde_json::from_str(&body).unwrap();
        let items = catalog.as_array().unwrap();
        assert_eq!(items.len(), 63);
        let hyd = items.iter().find(|i| i["kind"] == "hyd_pump").unwrap();
        assert_eq!(hyd["category"].as_str(), Some("hidraulica"));
        let traf = items.iter().find(|i| i["kind"] == "traffic_light").unwrap();
        assert_eq!(traf["category"].as_str(), Some("processos"));
        assert_eq!(traf["process"].as_str(), Some("transito"));

        // Cria botão NF, chave de processo e cilindro DA.
        let (status, _, body) = route(
            "POST",
            "/api/objects",
            "kind=button_nc&tag=1&label=Parada",
            "",
            &state,
        );
        assert_eq!(status, 200, "{body}");

        let (status, _, body) = route(
            "POST",
            "/api/objects",
            "kind=process_switch&tag=2&source_tag_id=3&switch_kind=LSH&setpoint=50&histerese=5",
            "",
            &state,
        );
        assert_eq!(status, 200, "{body}");

        // source_tag Bool é rejeitado.
        let (status, _, _) = route(
            "POST",
            "/api/objects",
            "kind=process_switch&tag=2&source_tag_id=1",
            "",
            &state,
        );
        assert_eq!(status, 400);

        // Botão NF solto mantém tag em true no tick.
        {
            let mut sim = state.simulator.lock().unwrap();
            sim.tick().unwrap();
            assert_eq!(sim.read_tag(1), Some(Value::Bool(true)));
        }
        let (status, _, _) = route(
            "POST",
            "/api/objects/action",
            "",
            r#"{"id":1,"action":"press"}"#,
            &state,
        );
        assert_eq!(status, 200);
        {
            let mut sim = state.simulator.lock().unwrap();
            sim.tick().unwrap();
            assert_eq!(sim.read_tag(1), Some(Value::Bool(false)));
        }

        // Salva e reabre instância via JSON body.
        let exported = {
            let sim = state.simulator.lock().unwrap();
            sim.export_instance().unwrap()
        };
        assert!(!exported.contains("\"pressed\""));
        assert!(!exported.contains("\"rungs\""));
        assert!(!exported.contains("\"latched\""));
        assert!(exported.contains("\"format\": \"openlogic-sim-instance\""));
        assert!(exported.contains("\"tag_name\""));

        let (status, _, body) = route("POST", "/api/instance", "", &exported, &state);
        assert_eq!(status, 200, "{body}");
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(parsed["objects"].as_array().unwrap().len(), 2);

        // Versão inválida não altera objetos existentes.
        let bad = exported.replace("\"version\": 1", "\"version\": 99");
        let (status, _, _) = route("POST", "/api/instance", "", &bad, &state);
        assert_eq!(status, 400);
        assert_eq!(
            state
                .simulator
                .lock()
                .unwrap()
                .bench
                .widgets()
                .len(),
            2
        );
    }

    #[test]
    fn sanitation_kinds_and_analog_params_roundtrip() {
        let state = test_state();
        // Silo numérico com unidade e cor por faixa persiste os novos params.
        let payload = r##"{"kind":"silo","tag":3,"unit":"m³","color_by_range":true,"range_color_low":"#112233","range_color_high":"#AABBCC","min":0,"max":100,"line_mode":"panel"}"##;
        let (status, _, body) = route("POST", "/api/objects", "", payload, &state);
        assert_eq!(status, 200, "{body}");
        let created: serde_json::Value = serde_json::from_str(&body).unwrap();
        let silo = created["objects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["kind"] == "silo")
            .expect("silo criado")
            .clone();
        assert_eq!(silo["params"]["unit"].as_str(), Some("m³"));
        assert_eq!(silo["params"]["color_by_range"].as_bool(), Some(true));
        assert_eq!(silo["params"]["range_color_low"].as_str(), Some("#112233"));
        assert_eq!(silo["params"]["range_color_high"].as_str(), Some("#aabbcc"));
        assert_eq!(silo["params"]["line_mode"].as_str(), Some("panel"));

        // Atualização parcial altera só o que foi enviado.
        let silo_id = silo["id"].as_u64().unwrap();
        let update = format!(
            r#"{{"id":{silo_id},"unit":"mca","color_by_range":false}}"#
        );
        let (status, _, body) = route("POST", "/api/objects/update", "", &update, &state);
        assert_eq!(status, 200, "{body}");
        let updated: serde_json::Value = serde_json::from_str(&body).unwrap();
        let silo_after = updated["objects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["id"].as_u64() == Some(silo_id))
            .unwrap();
        assert_eq!(silo_after["params"]["unit"].as_str(), Some("mca"));
        assert_eq!(silo_after["params"]["color_by_range"].as_bool(), Some(false));
        assert_eq!(
            silo_after["params"]["range_color_low"].as_str(),
            Some("#112233")
        );

        // Bombas de saneamento são Bool e alternam por clique (toggle).
        for kind in ["pump_suction", "pump_discharge", "well_pump"] {
            let payload = format!(r#"{{"kind":"{kind}","tag":2}}"#);
            let (status, _, body) = route("POST", "/api/objects", "", &payload, &state);
            assert_eq!(status, 200, "{body}");
        }
        let (status, _, body) = route(
            "POST",
            "/api/objects/action",
            "",
            r#"{"id":2,"action":"toggle"}"#,
            &state,
        );
        assert_eq!(status, 200, "{body}");
        let toggled: serde_json::Value = serde_json::from_str(&body).unwrap();
        let pump = toggled["objects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["id"] == 2)
            .unwrap();
        assert_eq!(pump["kind"].as_str(), Some("pump_suction"));
        let tag_bomba = toggled["tags"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["id"].as_u64() == Some(2))
            .unwrap();
        assert_eq!(tag_bomba["value"].as_bool(), Some(true));

        // Unidade longa é limitada a 12 caracteres; cor inválida é rejeitada.
        let long_unit = r#"{"kind":"silo","tag":3,"unit":"1234567890123"}"#;
        let (status, _, body) = route("POST", "/api/objects", "", long_unit, &state);
        assert_eq!(status, 200, "{body}");
        let created: serde_json::Value = serde_json::from_str(&body).unwrap();
        let obj = created["objects"].as_array().unwrap().last().unwrap();
        assert_eq!(obj["params"]["unit"].as_str(), Some("123456789012"));
        let (status, _, _) = route(
            "POST",
            "/api/objects",
            "kind=silo&tag=3&range_color_low=red",
            "",
            &state,
        );
        assert_eq!(status, 400);
    }

    #[test]
    fn connections_annotations_and_traffic_three_tags_work() {
        let state = test_state();

        // Cria dois objetos elétricos (lâmpada e bobina) para conectar.
        let (status, _, body) = route("POST", "/api/objects", "kind=lamp&tag=2&x=100&y=100", "", &state);
        assert_eq!(status, 200, "{body}");
        let (status, _, body) = route("POST", "/api/objects", "kind=coil&tag=1&x=300&y=100", "", &state);
        assert_eq!(status, 200, "{body}");
        let state_json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(state_json["objects"].as_array().unwrap().len(), 2);

        // Conexão automática entre dois itens elétricos vira 'electrical'.
        let (status, _, body) = route(
            "POST",
            "/api/connections",
            "",
            r#"{"from_object":1,"to_object":2,"kind":"auto"}"#,
            &state,
        );
        assert_eq!(status, 200, "{body}");
        let connected: serde_json::Value = serde_json::from_str(&body).unwrap();
        let conns = connected["connections"].as_array().unwrap();
        assert_eq!(conns.len(), 1);
        assert_eq!(conns[0]["kind"].as_str(), Some("electrical"));
        assert_eq!(conns[0]["from"]["object"].as_u64(), Some(1));
        assert_eq!(conns[0]["to"]["object"].as_u64(), Some(2));

        // Duplicada, laço e referência inexistente são rejeitados.
        for payload in [
            r#"{"from_object":1,"to_object":2}"#,
            r#"{"from_object":1,"to_object":1}"#,
            r#"{"from_object":1,"to_object":999}"#,
        ] {
            let (status, _, _) = route("POST", "/api/connections", "", payload, &state);
            assert_eq!(status, 400, "{payload}");
        }

        // Desenho: cria, atualiza, valida e remove.
        let (status, _, body) = route(
            "POST",
            "/api/annotations",
            "",
            r##"{"kind":"rect","x":10,"y":20,"w":120,"h":80,"color":"#5aaaff","fill":"none","stroke_width":2,"font_size":16}"##,
            &state,
        );
        assert_eq!(status, 200, "{body}");
        let with_ann: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(with_ann["annotations"].as_array().unwrap().len(), 1);
        assert_eq!(with_ann["annotations"][0]["kind"].as_str(), Some("rect"));
        let (status, _, body) = route(
            "POST",
            "/api/annotations/update",
            "",
            r#"{"id":1,"x":42,"text":"Sala de controle"}"#,
            &state,
        );
        assert_eq!(status, 200, "{body}");
        let updated: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(updated["annotations"][0]["x"].as_f64(), Some(42.0));
        let (status, _, _) = route(
            "POST",
            "/api/annotations",
            "",
            r#"{"kind":"triangle","x":0,"y":0,"w":10,"h":10}"#,
            &state,
        );
        assert_eq!(status, 400);
        let (status, _, _) = route(
            "POST",
            "/api/annotations",
            "",
            r#"{"kind":"rect","x":0,"y":0,"w":10,"h":10,"color":"azul"}"#,
            &state,
        );
        assert_eq!(status, 400);

        // Semáforo com três variáveis Bool (verde = tag_id, amarelo = tag2, vermelho = tag3).
        let traffic_payload = r#"{"kind":"traffic_light","tag":1,"tag2":2,"tag3":4,"x":200,"y":200}"#;
        let (status, _, body) = route("POST", "/api/objects", "", traffic_payload, &state);
        assert_eq!(status, 200, "{body}");
        let with_traffic: serde_json::Value = serde_json::from_str(&body).unwrap();
        let traffic = with_traffic["objects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["kind"] == "traffic_light")
            .unwrap();
        assert_eq!(traffic["tag_id"].as_u64(), Some(1));
        assert_eq!(traffic["tag2_id"].as_u64(), Some(2));
        assert_eq!(traffic["tag3_id"].as_u64(), Some(4));
        assert_eq!(traffic["tag3_name"].as_str(), Some("semaforo_vermelho"));
        // Variável numérica não é aceita como lâmpada do semáforo.
        let bad_traffic = r#"{"kind":"traffic_light","tag":1,"tag2":2,"tag3":3}"#;
        let (status, _, _) = route("POST", "/api/objects", "", bad_traffic, &state);
        assert_eq!(status, 400);
        let traffic_id = traffic["id"].as_u64().unwrap();
        let update_red = format!(r#"{{"id":{traffic_id},"tag3":"none"}}"#);
        let (status, _, body) = route("POST", "/api/objects/update", "", &update_red, &state);
        assert_eq!(status, 200, "{body}");
        let updated_traffic: serde_json::Value = serde_json::from_str(&body).unwrap();
        let t2 = updated_traffic["objects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["id"].as_u64() == Some(traffic_id))
            .unwrap();
        assert!(t2["tag3_id"].is_null());

        // Exporta/importa instância preservando conexão, desenho e vínculos extras.
        let exported = {
            let sim = state.simulator.lock().unwrap();
            sim.export_instance().unwrap()
        };
        assert!(exported.contains("\"connections\""));
        assert!(exported.contains("\"annotations\""));
        assert!(exported.contains("\"tag2_id\""));
        assert!(exported.contains("electrical"));
        let (status, _, body) = route("POST", "/api/instance", "", &exported, &state);
        assert_eq!(status, 200, "{body}");
        let imported: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(imported["connections"].as_array().unwrap().len(), 1);
        assert_eq!(imported["annotations"].as_array().unwrap().len(), 1);
        assert_eq!(imported["objects"].as_array().unwrap().len(), 3);

        // Remover objeto remove conexões ligadas a ele; remover desenho.
        let (status, _, body) = route("DELETE", "/api/objects", "id=1", "", &state);
        assert_eq!(status, 200, "{body}");
        let after_delete: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert!(after_delete["connections"].as_array().unwrap().is_empty());
        let (status, _, body) = route("DELETE", "/api/annotations", "id=1", "", &state);
        assert_eq!(status, 200, "{body}");
        let after_ann: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert!(after_ann["annotations"].as_array().unwrap().is_empty());
    }

    #[test]
    fn examples_gallery_lists_and_imports_all_instances() {
        let state = Arc::new(HttpState {
            simulator: crate::shared(Simulator::new()),
        });
        let (status, _, body) = route("GET", "/api/examples", "", "", &state);
        assert_eq!(status, 200, "{body}");
        let list: serde_json::Value = serde_json::from_str(&body).unwrap();
        let items = list.as_array().unwrap();
        assert_eq!(items.len(), 12);
        let categories: std::collections::BTreeSet<&str> = items
            .iter()
            .filter_map(|i| i["category"].as_str())
            .collect();
        for expected in ["processos", "eletricos", "pneumaticos", "hidraulicos"] {
            assert!(categories.contains(expected), "categoria {expected}");
        }
        for item in items {
            let id = item["id"].as_str().unwrap();
            let (status, _, raw) = route(
                "GET",
                "/api/examples/get",
                &format!("id={id}"),
                "",
                &state,
            );
            assert_eq!(status, 200, "{id}: {raw}");
            let doc: serde_json::Value = serde_json::from_str(&raw).unwrap();
            assert_eq!(doc["format"].as_str(), Some("openlogic-sim-instance"));
            assert!(doc["objects"].as_array().unwrap().len() >= 3, "{id} objetos");
            assert!(!doc["connections"].as_array().unwrap().is_empty(), "{id} conexões");
            assert!(!doc["annotations"].as_array().unwrap().is_empty(), "{id} desenhos");

            let (status, _, opened) = route(
                "POST",
                "/api/examples/open",
                &format!("id={id}"),
                "",
                &state,
            );
            assert_eq!(status, 200, "{id}: {opened}");
            let opened_json: serde_json::Value = serde_json::from_str(&opened).unwrap();
            assert_eq!(
                opened_json["objects"].as_array().unwrap().len(),
                doc["objects"].as_array().unwrap().len(),
                "{id} importou os objetos"
            );
            assert_eq!(
                opened_json["connections"].as_array().unwrap().len(),
                doc["connections"].as_array().unwrap().len(),
                "{id} importou as conexões"
            );
            assert_eq!(
                opened_json["annotations"].as_array().unwrap().len(),
                doc["annotations"].as_array().unwrap().len(),
                "{id} importou os desenhos"
            );
            assert_eq!(opened_json["loaded"].as_bool(), Some(true), "{id} programa carregado");
            let tag_names: std::collections::BTreeSet<String> = opened_json["tags"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|t| t["name"].as_str().map(str::to_string))
                .collect();
            for obj in doc["objects"].as_array().unwrap() {
                for key in ["tag_name", "tag2_name", "tag3_name"] {
                    if let Some(name) = obj[key].as_str() {
                        if !name.is_empty() {
                            assert!(tag_names.contains(name), "{id}: tag {name} ausente no programa");
                        }
                    }
                }
            }
        }
        let (status, _, _) = route("GET", "/api/examples/get", "id=nao_existe", "", &state);
        assert_eq!(status, 404);
        let (status, _, _) = route("POST", "/api/examples/open", "id=nao_existe", "", &state);
        assert_eq!(status, 404);
    }
}
