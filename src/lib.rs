//! Simulador do OpenLogic Studio.
//!
//! Roda o mesmo `ScanCycle`/`Vm`/`SharedTags` do firmware, com GPIO virtual,
//! e expõe o mesmo protocolo de fio (`Envelope` COBS + postcard) via TCP.
//! O `CoreService` aqui é a implementação do "ESP32 virtual".

pub mod bench;
pub mod http;
pub mod loader;
pub mod server;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use openlogic_core::ir::IrProgram;
use openlogic_core::model::{Binding, GpioConfig, PinDirection, TagId, TagWire, Value};
use openlogic_core::runtime::{GpioIo, ScanCycle, TagError};
use openlogic_core::service::CoreService;
use openlogic_protocol::{
    Envelope, ErrorKind, MAX_IR_BYTES, MAX_TAGS, Payload, Request, Response,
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

/// Simulador stateful: mantém o IR carregado, o scan e os pinos virtuais.
#[derive(Default)]
pub struct Simulator {
    state: Option<Runtime>,
    gpio: VirtualGpio,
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

    /// Executa um ciclo de scan se houver programa carregado e o runtime estiver em Run.
    /// É chamado periodicamente pelo loop do servidor; não faz nada se estiver parado.
    pub fn tick(&mut self) -> Result<(), ErrorKind> {
        let Simulator { state, gpio } = self;
        let Some(runtime) = state.as_mut() else {
            return Ok(());
        };
        if runtime.cycle.vm.is_running() {
            runtime
                .cycle
                .run_once(gpio)
                .map_err(|_| ErrorKind::BadProgram)?;
        }
        Ok(())
    }

    fn set_tag(&mut self, id: TagId, value: Value) -> Result<(), ErrorKind> {
        let Simulator { state, gpio } = self;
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
