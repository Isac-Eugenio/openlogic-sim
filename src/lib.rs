//! Simulador do OpenLogic Studio (visualmente "OpenLogic Lab").
//!
//! Roda o mesmo `ScanCycle`/`Vm`/`SharedTags` do firmware, com GPIO virtual,
//! e expõe o mesmo protocolo de fio (`Envelope` COBS + postcard) via TCP.
//! O `CoreService` aqui é a implementação do "ESP32 virtual".

pub mod bench;
pub mod examples;
pub mod http;
pub mod loader;
pub mod server;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use openlogic_core::ir::IrProgram;
use openlogic_core::model::{Binding, DataType, GpioConfig, PinDirection, TagId, TagWire, Value};
use openlogic_core::runtime::{GpioIo, ScanCycle, TagError};
use openlogic_core::service::CoreService;
use openlogic_protocol::{
    Envelope, ErrorKind, MAX_IR_BYTES, MAX_TAGS, Payload, Request, Response,
};

use bench::{
    numeric_value_for_type, valid_color, Bench, InstanceDocument, InstanceView, Widget, WidgetKind,
    INSTANCE_FORMAT, INSTANCE_VERSION,
};

const SIM_TAGS: usize = MAX_TAGS;
const SIM_MAILBOX: usize = 64;

/// GPIO virtual: entradas são escritas pelo teste/IDE e saídas registradas pelo scan.
#[derive(Debug, Clone, Default)]
pub struct VirtualGpio {
    inputs: BTreeMap<u8, bool>,
    outputs: BTreeMap<u8, bool>,
}

impl VirtualGpio {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_input(&mut self, pin: u8, level: bool) {
        self.inputs.insert(pin, level);
    }

    pub fn input(&self, pin: u8) -> bool {
        self.inputs.get(&pin).copied().unwrap_or(false)
    }

    pub fn output(&self, pin: u8) -> Option<bool> {
        self.outputs.get(&pin).copied()
    }

    pub fn outputs(&self) -> &BTreeMap<u8, bool> {
        &self.outputs
    }

    pub fn clear(&mut self) {
        self.inputs.clear();
        self.outputs.clear();
    }

    pub fn clear_outputs(&mut self) {
        self.outputs.clear();
    }
}

impl GpioIo for VirtualGpio {
    fn read(&self, cfg: GpioConfig) -> bool {
        self.input(cfg.pin)
    }

    fn write(&mut self, cfg: GpioConfig, level: bool) {
        self.outputs.insert(cfg.pin, level);
    }
}

struct Runtime {
    cycle: ScanCycle<SIM_TAGS, SIM_MAILBOX>,
    /// Tag global -> pino físico, para `SetTag` alimentar a input image virtual.
    input_pins: BTreeMap<TagId, u8>,
}

/// Simulador stateful: mantém o IR carregado, o scan, os objetos de bancada e os pinos virtuais.
pub struct Simulator {
    state: Option<Runtime>,
    gpio: VirtualGpio,
    /// Bancada de instrumentos/objetos: vive no simulador (sobrevive a F5 da dashboard).
    pub bench: Bench,
    /// Período do loop de scan em ms (usado como `dt` na dinâmica dos objetos).
    pub tick_ms: f64,
    /// Fundo da dashboard (`dark` = Escuro CAD, `paper` = Papel claro).
    pub view_background: String,
}

impl Default for Simulator {
    fn default() -> Self {
        Self {
            state: None,
            gpio: VirtualGpio::default(),
            bench: Bench::new(),
            tick_ms: 20.0,
            view_background: "gray".to_string(),
        }
    }
}

impl Simulator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn gpio(&self) -> &VirtualGpio {
        &self.gpio
    }

    pub fn gpio_mut(&mut self) -> &mut VirtualGpio {
        &mut self.gpio
    }

    /// Carrega um IR já decodificado (equivalente ao `LoadIr` do firmware).
    pub fn load_ir(&mut self, ir: IrProgram) -> Result<(), ErrorKind> {
        if ir.to_bytes().map_or(true, |bytes| bytes.len() > MAX_IR_BYTES) {
            return Err(ErrorKind::BadProgram);
        }

        let mut input_pins = BTreeMap::new();
        for tag in &ir.tags {
            if let Some(Binding::Gpio(cfg)) = tag.binding {
                if cfg.direction == PinDirection::Input {
                    input_pins.insert(tag.id, cfg.pin);
                }
            }
        }

        // Reconcilia vínculos dos objetos por `tag_name` antes de substituir o runtime.
        self.bench.reconcile(&ir.tags);

        let cycle = ScanCycle::<SIM_TAGS, SIM_MAILBOX>::new(ir)
            .map_err(|_| ErrorKind::BadProgram)?;
        self.gpio.clear();
        self.state = Some(Runtime { cycle, input_pins });
        Ok(())
    }

    pub fn load_ir_bytes(&mut self, bytes: &[u8]) -> Result<(), ErrorKind> {
        let ir = IrProgram::from_bytes(bytes).map_err(|_| ErrorKind::BadProgram)?;
        self.load_ir(ir)
    }

    pub fn is_running(&self) -> bool {
        self.state
            .as_ref()
            .is_some_and(|runtime| runtime.cycle.vm.is_running())
    }

    pub fn set_running(&mut self, running: bool) -> Result<(), ErrorKind> {
        let runtime = self.state.as_mut().ok_or(ErrorKind::BadProgram)?;
        runtime.cycle.vm.set_running(running);
        Ok(())
    }

    pub fn scan_count(&self) -> Option<u32> {
        self.state
            .as_ref()
            .map(|runtime| runtime.cycle.vm.scan_count())
    }

    pub fn tag_wires(&self) -> Option<Vec<TagWire>> {
        let runtime = self.state.as_ref()?;
        Some(
            runtime
                .cycle
                .tags
                .consistent_snapshot()
                .into_iter()
                .collect(),
        )
    }

    pub fn read_tag(&self, id: TagId) -> Option<Value> {
        self.state.as_ref()?.cycle.tags.get(id)
    }

    /// Executa um passo do simulador:
    /// 1. objetos de entrada impõem contato nas tags e na input image do GPIO virtual;
    /// 2. `ScanCycle::run_once` roda o Ladder se o CLP estiver em Run;
    /// 3. dinâmica local dos objetos (haste de cilindro, chave de processo com histerese)
    ///    avança com `dt` — inclusive quando o CLP está em STOP ou ainda sem IR.
    pub fn tick(&mut self) -> Result<(), ErrorKind> {
        let dt_ms = self.tick_ms.max(0.0);
        let Simulator {
            state,
            gpio,
            bench,
            ..
        } = self;
        let empty_pins = BTreeMap::new();

        if let Some(runtime) = state.as_ref() {
            bench.apply_inputs(&runtime.cycle.tags, &runtime.input_pins, gpio);
        }

        let scan_result = match state.as_mut() {
            Some(runtime) if runtime.cycle.vm.is_running() => runtime.cycle.run_once(gpio),
            _ => Ok(()),
        };

        match state.as_ref() {
            Some(runtime) => bench.advance_dynamics(
                dt_ms,
                Some(&runtime.cycle.tags),
                &runtime.input_pins,
                gpio,
            ),
            None => bench.advance_dynamics(dt_ms, None, &empty_pins, gpio),
        }

        scan_result.map_err(|_| ErrorKind::BadProgram)
    }

    fn set_tag(&mut self, id: TagId, value: Value) -> Result<(), ErrorKind> {
        self.write_tag(id, value)
    }

    /// Escreve tag respeitando GPIO de entrada virtual e `DataType` (mesmo caminho do `SetTag`).
    pub fn write_tag(&mut self, id: TagId, value: Value) -> Result<(), ErrorKind> {
        let Simulator { state, gpio, .. } = self;
        let runtime = state.as_mut().ok_or(ErrorKind::BadProgram)?;
        if let Some(&pin) = runtime.input_pins.get(&id) {
            let Value::Bool(level) = value else {
                return Err(ErrorKind::TypeMismatch);
            };
            gpio.set_input(pin, level);
        }
        runtime.cycle.tags.set(id, value).map_err(tag_error)
    }

    fn snapshot(&self) -> Result<(u32, heapless::Vec<TagWire, SIM_TAGS>), ErrorKind> {
        let runtime = self.state.as_ref().ok_or(ErrorKind::BadProgram)?;
        let scan = runtime.cycle.vm.scan_count();
        let tags = runtime.cycle.tags.consistent_snapshot();
        Ok((scan, tags))
    }

    /// Aplica uma ação de UI diretamente no estado do objeto no simulador.
    /// `arg` carrega valor numérico/direção quando a ação exige (`set_value`, `adjust`, `step`).
    pub fn object_action(
        &mut self,
        id: u32,
        action: &str,
        arg: Option<f64>,
    ) -> Result<(), String> {
        if let Some(v) = arg {
            if !v.is_finite() {
                return Err("argumento numérico inválido".to_string());
            }
        }
        let widget = self
            .bench
            .get(id)
            .ok_or_else(|| format!("objeto {id} não encontrado"))?;
        let kind = widget.kind;
        let tag_id = widget.tag_id;
        let min = widget.min;
        let max = widget.max;

        enum Planned {
            Write { tag: TagId, value: Value },
        }

        let planned = match action {
            "press" => match kind {
                WidgetKind::Button | WidgetKind::Botoeira => {
                    let w = self.bench.get_mut(id).unwrap();
                    w.pressed = true;
                    Planned::Write { tag: tag_id, value: Value::Bool(true) }
                }
                WidgetKind::ButtonNc => {
                    let w = self.bench.get_mut(id).unwrap();
                    w.pressed = true;
                    Planned::Write { tag: tag_id, value: Value::Bool(false) }
                }
                WidgetKind::EmergencyStop => {
                    let w = self.bench.get_mut(id).unwrap();
                    w.latched = !w.latched;
                    let latched = w.latched;
                    Planned::Write { tag: tag_id, value: Value::Bool(!latched) }
                }
                _ => return Err(format!("ação 'press' não se aplica a {}", kind.as_str())),
            },
            "release" => match kind {
                WidgetKind::Button | WidgetKind::Botoeira => {
                    self.bench.get_mut(id).unwrap().pressed = false;
                    Planned::Write { tag: tag_id, value: Value::Bool(false) }
                }
                WidgetKind::ButtonNc => {
                    self.bench.get_mut(id).unwrap().pressed = false;
                    Planned::Write { tag: tag_id, value: Value::Bool(true) }
                }
                _ => return Err(format!("ação 'release' não se aplica a {}", kind.as_str())),
            },
            "unlock" => {
                if kind != WidgetKind::EmergencyStop {
                    return Err("'unlock' só se aplica a emergency_stop".to_string());
                }
                self.bench.get_mut(id).unwrap().latched = false;
                Planned::Write { tag: tag_id, value: Value::Bool(true) }
            }
            "toggle" => match kind {
                WidgetKind::Switch
                | WidgetKind::Breaker
                | WidgetKind::LimitSwitch
                | WidgetKind::PressureSwitch => {
                    let w = self.bench.get_mut(id).unwrap();
                    w.switch_out = !w.switch_out;
                    Planned::Write { tag: tag_id, value: Value::Bool(w.switch_out) }
                }
                WidgetKind::EmergencyStop => {
                    let w = self.bench.get_mut(id).unwrap();
                    w.latched = !w.latched;
                    let latched = w.latched;
                    Planned::Write { tag: tag_id, value: Value::Bool(!latched) }
                }
                WidgetKind::ProximitySensor => {
                    let w = self.bench.get_mut(id).unwrap();
                    w.pressed = !w.pressed;
                    Planned::Write { tag: tag_id, value: Value::Bool(w.pressed) }
                }
                other
                    if other.requires_bool()
                        && !matches!(
                            other,
                            WidgetKind::Button | WidgetKind::ButtonNc | WidgetKind::Botoeira
                        ) =>
                {
                    let current = match self.read_tag(tag_id) {
                        Some(Value::Bool(v)) => v,
                        _ => return Err("variável Bool não encontrada para alternar".to_string()),
                    };
                    let next = !current;
                    if kind.is_cylinder() {
                        self.bench.get_mut(id).unwrap().switch_out = next;
                    }
                    Planned::Write { tag: tag_id, value: Value::Bool(next) }
                }
                _ => return Err(format!("ação 'toggle' não se aplica a {}", kind.as_str())),
            },
            "set_bool" => {
                let level = arg.ok_or_else(|| "set_bool exige value (0 ou 1)".to_string())? != 0.0;
                let w = self.bench.get_mut(id).unwrap();
                match kind {
                    WidgetKind::Button | WidgetKind::Botoeira | WidgetKind::ProximitySensor => {
                        w.pressed = level;
                    }
                    WidgetKind::ButtonNc => w.pressed = !level,
                    WidgetKind::EmergencyStop => w.latched = !level,
                    WidgetKind::Switch | WidgetKind::Breaker => w.switch_out = level,
                    _ => return Err(format!("set_bool não se aplica a {}", kind.as_str())),
                }
                Planned::Write { tag: tag_id, value: Value::Bool(w.bool_contact_value()) }
            }
            "step" | "adjust" | "set_value" => {
                if kind.compatible(DataType::Bool) {
                    return Err(format!("ação '{action}' exige objeto numérico"));
                }
                let current_num = match self.read_tag(tag_id) {
                    Some(Value::Int(v)) => v as f64,
                    Some(Value::Real(v)) if v.is_finite() => v as f64,
                    Some(Value::Time(v)) => v as f64,
                    _ => min,
                };
                let raw_next = match action {
                    "set_value" => arg.ok_or_else(|| "set_value exige value".to_string())?,
                    "step" => {
                        let dir = arg.unwrap_or(1.0).signum();
                        let passo = self.bench.get(id).unwrap().params.passo;
                        current_num + dir * passo
                    }
                    _ => current_num + arg.unwrap_or(1.0),
                };
                let clamped = raw_next.max(min).min(max);
                let data_type = self
                    .read_tag(tag_id)
                    .map(|v| v.data_type())
                    .ok_or_else(|| format!("variável #{tag_id} não encontrada no programa"))?;
                let value = numeric_value_for_type(data_type, clamped)
                    .ok_or_else(|| "valor numérico fora do alcance do tipo da variável".to_string())?;
                Planned::Write { tag: tag_id, value }
            }
            other => return Err(format!("ação de objeto desconhecida: {other}")),
        };

        match planned {
            Planned::Write { tag, value } => self
                .write_tag(tag, value)
                .map_err(|err| format!("falha ao escrever tag #{tag}: {err:?}")),
        }
    }

    /// Exporta layout/configuração/parâmetros/vínculos em JSON versionado (sem Ladder nem estado).
    pub fn export_instance(&self) -> Result<String, String> {
        let doc = InstanceDocument {
            format: INSTANCE_FORMAT.to_string(),
            version: INSTANCE_VERSION,
            view: InstanceView {
                background: self.view_background.clone(),
            },
            objects: self.bench.widgets().to_vec(),
            connections: self.bench.connections().to_vec(),
            annotations: self.bench.annotations().to_vec(),
        };
        serde_json::to_string_pretty(&doc)
            .map_err(|err| format!("falha ao serializar instância: {err}"))
    }

    /// Valida tudo antes de mutar; reconcilia `tag_id` por `tag_name` contra o IR carregado.
    pub fn import_instance(&mut self, raw: &str) -> Result<(), String> {
        let doc: InstanceDocument = serde_json::from_str(raw)
            .map_err(|err| format!("JSON de instância inválido: {err}"))?;
        if doc.format != INSTANCE_FORMAT {
            return Err(format!(
                "formato inválido: esperado '{INSTANCE_FORMAT}', recebido '{}'",
                doc.format
            ));
        }
        if doc.version != INSTANCE_VERSION {
            return Err(format!(
                "versão de instância não suportada: {} (esperado {INSTANCE_VERSION})",
                doc.version
            ));
        }
        if !matches!(doc.view.background.as_str(), "gray" | "dark" | "paper") {
            return Err(
                "view.background deve ser 'gray', 'dark' ou 'paper'".to_string(),
            );
        }
        if doc.objects.len() > 500 {
            return Err("instância excede o limite de 500 objetos".to_string());
        }
        if doc.connections.len() > 2000 {
            return Err("instância excede o limite de 2000 conexões".to_string());
        }
        if doc.annotations.len() > 2000 {
            return Err("instância excede o limite de 2000 desenhos".to_string());
        }

        let tags = self.tag_wires();
        let mut seen_ids = BTreeSet::new();
        let mut validated: Vec<Widget> = Vec::with_capacity(doc.objects.len());

        for mut obj in doc.objects {
            if obj.id == 0 || !seen_ids.insert(obj.id) {
                return Err(format!(
                    "id de objeto inválido ou duplicado: {} (deve ser inteiro positivo único)",
                    obj.id
                ));
            }
            for (name, value) in [
                ("min", obj.min),
                ("max", obj.max),
                ("x", obj.x),
                ("y", obj.y),
                ("size", obj.size),
            ] {
                if !value.is_finite() {
                    return Err(format!("objeto {}: campo {name} não finito", obj.id));
                }
            }
            if obj.max <= obj.min {
                return Err(format!("objeto {}: max deve ser maior que min", obj.id));
            }
            if !(8.0..=200.0).contains(&obj.size) {
                return Err(format!("objeto {}: size deve estar entre 8 e 200", obj.id));
            }
            if !valid_color(&obj.color) {
                return Err(format!(
                    "objeto {}: color deve ser hex no formato #RRGGBB",
                    obj.id
                ));
            }
            obj.params
                .validate()
                .map_err(|err| format!("objeto {}: {err}", obj.id))?;

            if let Some(tag_list) = &tags {
                let resolved_main = resolve_tag(obj.tag_id, &obj.tag_name, tag_list);
                if let Some(tag) = resolved_main {
                    if !obj.kind.compatible(tag.data_type) {
                        return Err(format!(
                            "objeto {} ({}) incompatível com variável {} ({})",
                            obj.id,
                            obj.kind.as_str(),
                            tag.name.as_str(),
                            data_type_label(tag.data_type)
                        ));
                    }
                    obj.tag_id = tag.id;
                    obj.tag_name = tag.name.as_str().to_string();
                } else if !obj.tag_name.is_empty() {
                    // Mantém o vínculo salvo para reconciliar quando o IR correspondente carregar.
                }
                if obj.source_tag_id.is_some() || !obj.source_tag_name.is_empty() {
                    if let Some(src_id) = obj.source_tag_id {
                        let resolved_src = resolve_tag(src_id, &obj.source_tag_name, tag_list);
                        if let Some(src) = resolved_src {
                            if src.data_type == DataType::Bool {
                                return Err(format!(
                                    "objeto {}: variável de processo source_tag deve ser numérica",
                                    obj.id
                                ));
                            }
                            obj.source_tag_id = Some(src.id);
                            obj.source_tag_name = src.name.as_str().to_string();
                        }
                    } else if let Some(src) = tag_list
                        .iter()
                        .find(|t| t.name.as_str() == obj.source_tag_name.trim())
                    {
                        if src.data_type == DataType::Bool {
                            return Err(format!(
                                "objeto {}: variável de processo source_tag deve ser numérica",
                                obj.id
                            ));
                        }
                        obj.source_tag_id = Some(src.id);
                        obj.source_tag_name = src.name.as_str().to_string();
                    }
                }
            }

            if obj.kind == WidgetKind::TrafficLight {
                if let Some(tag_list) = &tags {
                    for (slot_id, slot_name) in [
                        (&mut obj.tag2_id, &mut obj.tag2_name),
                        (&mut obj.tag3_id, &mut obj.tag3_name),
                    ] {
                        let resolved = slot_id
                            .and_then(|id| resolve_tag(id, slot_name, tag_list))
                            .or_else(|| {
                                if slot_name.trim().is_empty() {
                                    None
                                } else {
                                    tag_list
                                        .iter()
                                        .find(|t| t.name.as_str() == slot_name.trim())
                                }
                            });
                        if let Some(tag) = resolved {
                            if tag.data_type != DataType::Bool {
                                return Err(format!(
                                    "objeto {}: variável do semáforo deve ser Bool",
                                    obj.id
                                ));
                            }
                            *slot_id = Some(tag.id);
                            *slot_name = tag.name.as_str().to_string();
                        }
                    }
                }
            } else {
                obj.tag2_id = None;
                obj.tag2_name.clear();
                obj.tag3_id = None;
                obj.tag3_name.clear();
            }

            obj.designation = clean_text(&obj.designation, 32);
            if obj.designation.is_empty() {
                obj.designation = obj.kind.default_designation().to_string();
            }
            obj.label = clean_text(&obj.label, 80);
            if obj.label.is_empty() {
                obj.label = if !obj.tag_name.is_empty() {
                    obj.tag_name.clone()
                } else {
                    obj.designation.clone()
                };
            }
            obj.text = clean_text(&obj.text, 40);
            obj.group = obj
                .group
                .as_deref()
                .map(|g| clean_text(g, 40))
                .filter(|g| !g.is_empty());
            obj.x = obj.x.clamp(0.0, 10_000.0);
            obj.y = obj.y.clamp(0.0, 10_000.0);

            // Zera estado de tempo de execução: instância guarda configuração, não estado.
            obj.reset_runtime();
            validated.push(obj);
        }

        let kind_by_id: std::collections::BTreeMap<u32, WidgetKind> = validated
            .iter()
            .map(|w| (w.id, w.kind))
            .collect();
        let mut seen_conn_ids = BTreeSet::new();
        let mut validated_connections = Vec::with_capacity(doc.connections.len());
        for mut conn in doc.connections {
            if conn.id == 0 || !seen_conn_ids.insert(conn.id) {
                return Err(format!(
                    "id de conexão inválido ou duplicado: {}",
                    conn.id
                ));
            }
            let from_kind = *kind_by_id
                .get(&conn.from.object)
                .ok_or_else(|| format!("conexão {}: objeto de origem {} não existe", conn.id, conn.from.object))?;
            let to_kind = *kind_by_id
                .get(&conn.to.object)
                .ok_or_else(|| format!("conexão {}: objeto de destino {} não existe", conn.id, conn.to.object))?;
            crate::bench::normalize_connection(&mut conn, from_kind, to_kind)
                .map_err(|err| format!("conexão {}: {err}", conn.id))?;
            validated_connections.push(conn);
        }

        let mut seen_ann_ids = BTreeSet::new();
        let mut validated_annotations = Vec::with_capacity(doc.annotations.len());
        for mut ann in doc.annotations {
            if ann.id == 0 || !seen_ann_ids.insert(ann.id) {
                return Err(format!("id de desenho inválido ou duplicado: {}", ann.id));
            }
            crate::bench::validate_annotation(&mut ann)?;
            validated_annotations.push(ann);
        }

        self.bench.replace_all(validated);
        self.bench.replace_connections(validated_connections);
        self.bench.replace_annotations(validated_annotations);
        self.view_background = doc.view.background;
        Ok(())
    }

    fn response(payload: Payload) -> Envelope {
        Envelope::new(payload)
    }

    fn error(kind: ErrorKind) -> Envelope {
        Self::response(Payload::Response(Response::Error(kind)))
    }

    fn handle_request(&mut self, request: Request) -> Envelope {
        match request {
            Request::Ping => Self::response(Payload::Response(Response::Pong {
                version: openlogic_protocol::PROTOCOL_VERSION,
            })),
            Request::LoadIr { bytes } => match self.load_ir_bytes(&bytes) {
                Ok(()) => Self::response(Payload::Response(Response::Ack)),
                Err(kind) => Self::error(kind),
            },
            Request::SetTag { id, value } => match self.set_tag(id, value) {
                Ok(()) => Self::response(Payload::Response(Response::Ack)),
                Err(kind) => Self::error(kind),
            },
            Request::Run => match self.state.as_mut() {
                Some(runtime) => {
                    runtime.cycle.vm.set_running(true);
                    Self::response(Payload::Response(Response::Ack))
                }
                None => Self::error(ErrorKind::BadProgram),
            },
            Request::Stop => {
                if let Some(runtime) = self.state.as_mut() {
                    runtime.cycle.vm.set_running(false);
                }
                Self::response(Payload::Response(Response::Ack))
            }
            Request::Poll => match self.snapshot() {
                Ok((scan, tags)) => {
                    Self::response(Payload::Response(Response::Snapshot { scan, tags }))
                }
                Err(kind) => Self::error(kind),
            },
        }
    }

    pub fn is_tag_compatible(&self, kind: WidgetKind, tag_id: TagId) -> Result<(), String> {
        let tags = self
            .tag_wires()
            .ok_or_else(|| "carregue um programa antes de vincular variáveis".to_string())?;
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
        Ok(())
    }

}

pub(crate) fn data_type_label(data_type: DataType) -> &'static str {
    match data_type {
        DataType::Bool => "Bool",
        DataType::Int => "Int",
        DataType::Real => "Real",
        DataType::Time => "Time",
    }
}

fn resolve_tag<'a>(
    id: TagId,
    name: &str,
    tags: &'a [TagWire],
) -> Option<&'a TagWire> {
    let trimmed = name.trim();
    if !trimmed.is_empty() {
        if let Some(tag) = tags.iter().find(|t| t.name.as_str() == trimmed) {
            return Some(tag);
        }
    }
    tags.iter().find(|t| t.id == id)
}

fn clean_text(raw: &str, max_chars: usize) -> String {
    raw.chars()
        .filter(|ch| !ch.is_control() || *ch == ' ')
        .take(max_chars)
        .collect::<String>()
        .trim()
        .to_string()
}

impl CoreService for Simulator {
    fn handle(&mut self, envelope: Envelope) -> Envelope {
        if !envelope.is_supported_version() {
            return Self::error(ErrorKind::BadVersion);
        }
        match envelope.payload {
            Payload::Request(request) => self.handle_request(request),
            Payload::Response(_) => Self::error(ErrorKind::BadFrame),
        }
    }
}

fn tag_error(err: TagError) -> ErrorKind {
    match err {
        TagError::Unknown(_) => ErrorKind::UnknownTag,
        TagError::TypeMismatch { .. } => ErrorKind::TypeMismatch,
        TagError::Full => ErrorKind::Busy,
    }
}

/// Cria um `Arc<Mutex<Simulator>>` para compartilhar entre conexões do servidor.
pub fn shared(simulator: Simulator) -> Arc<Mutex<Simulator>> {
    Arc::new(Mutex::new(simulator))
}
