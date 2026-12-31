//! Objetos visuais da bancada do simulador (vivem no simulador, fora do Program/core).
//!
//! O estado interno dos objetos (`pressed`, `latched`, `position`, `switch_out`)
//! é de tempo de execução e **nunca** entra no JSON de instância salvo em disco.

use std::collections::BTreeMap;

use openlogic_core::model::{DataType, TagId, Value};
use openlogic_core::runtime::SharedTags;
use openlogic_protocol::MAX_TAGS;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::VirtualGpio;

/// Família normativa usada no filtro da paleta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NormGroup {
    Eletrica,
    Pid,
    Pneumatica,
    Saneamento,
}

impl NormGroup {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Eletrica => "eletrica",
            Self::Pid => "pid",
            Self::Pneumatica => "pneumatica",
            Self::Saneamento => "saneamento",
        }
    }
}

/// Porta física/lógica prevista para o futuro simulador de rede (ISO 1219 / P&ID).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PortSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub role: &'static str,
}

const PORT_IN: &[PortSpec] = &[PortSpec {
    id: "in",
    label: "Entrada",
    role: "signal_in",
}];
const PORT_OUT: &[PortSpec] = &[PortSpec {
    id: "out",
    label: "Saída",
    role: "signal_out",
}];
const PORT_SWITCH_2: &[PortSpec] = &[
    PortSpec { id: "1", label: "1", role: "contact_common" },
    PortSpec { id: "2", label: "2", role: "contact_no" },
];
const PORT_PNEU_3_2: &[PortSpec] = &[
    PortSpec { id: "1", label: "1", role: "supply_p" },
    PortSpec { id: "2", label: "2", role: "work_a" },
    PortSpec { id: "3", label: "3", role: "exhaust_r" },
];
const PORT_PNEU_5_2: &[PortSpec] = &[
    PortSpec { id: "1", label: "1", role: "supply_p" },
    PortSpec { id: "2", label: "2", role: "work_a" },
    PortSpec { id: "3", label: "3", role: "exhaust_r" },
    PortSpec { id: "4", label: "4", role: "work_b" },
    PortSpec { id: "5", label: "5", role: "exhaust_s" },
];
const PORT_CYL: &[PortSpec] = &[
    PortSpec { id: "1", label: "1 (extensão)", role: "work_a" },
    PortSpec { id: "2", label: "2 (retorno)", role: "work_b" },
];
const PORT_INLINE: &[PortSpec] = &[
    PortSpec { id: "1", label: "1 (entrada)", role: "in" },
    PortSpec { id: "2", label: "2 (saída)", role: "out" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetKind {
    // 15 originais
    Button,
    Switch,
    Lamp,
    Counter,
    Gauge,
    Slider,
    Speedometer,
    Potentiometer,
    Tank,
    Thermometer,
    Motor,
    Valve,
    Botoeira,
    Sinaleira,
    Incrementer,
    // 13 novos
    ButtonNc,
    EmergencyStop,
    Breaker,
    ProximitySensor,
    Valve3_2,
    Valve5_2,
    CylinderSa,
    CylinderDa,
    Frl,
    ControlValve,
    Pump,
    Manometer,
    ProcessSwitch,
    // 4 novos (saneamento / ISO 14617-6)
    Silo,
    PumpSuction,
    PumpDischarge,
    WellPump,
}

impl WidgetKind {
    pub const ALL: [Self; 32] = [
        Self::Button,
        Self::Switch,
        Self::Lamp,
        Self::Counter,
        Self::Gauge,
        Self::Slider,
        Self::Speedometer,
        Self::Potentiometer,
        Self::Tank,
        Self::Thermometer,
        Self::Motor,
        Self::Valve,
        Self::Botoeira,
        Self::Sinaleira,
        Self::Incrementer,
        Self::ButtonNc,
        Self::EmergencyStop,
        Self::Breaker,
        Self::ProximitySensor,
        Self::Valve3_2,
        Self::Valve5_2,
        Self::CylinderSa,
        Self::CylinderDa,
        Self::Frl,
        Self::ControlValve,
        Self::Pump,
        Self::Manometer,
        Self::ProcessSwitch,
        Self::Silo,
        Self::PumpSuction,
        Self::PumpDischarge,
        Self::WellPump,
    ];

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "button" => Some(Self::Button),
            "switch" => Some(Self::Switch),
            "lamp" => Some(Self::Lamp),
            "counter" => Some(Self::Counter),
            "gauge" => Some(Self::Gauge),
            "slider" => Some(Self::Slider),
            "speedometer" => Some(Self::Speedometer),
            "potentiometer" => Some(Self::Potentiometer),
            "tank" => Some(Self::Tank),
            "thermometer" => Some(Self::Thermometer),
            "motor" => Some(Self::Motor),
            "valve" => Some(Self::Valve),
            "botoeira" => Some(Self::Botoeira),
            "sinaleira" => Some(Self::Sinaleira),
            "incrementer" => Some(Self::Incrementer),
            "button_nc" => Some(Self::ButtonNc),
            "emergency_stop" => Some(Self::EmergencyStop),
            "breaker" => Some(Self::Breaker),
            "proximity_sensor" => Some(Self::ProximitySensor),
            "valve_3_2" => Some(Self::Valve3_2),
            "valve_5_2" => Some(Self::Valve5_2),
            "cylinder_sa" => Some(Self::CylinderSa),
            "cylinder_da" => Some(Self::CylinderDa),
            "frl" => Some(Self::Frl),
            "control_valve" => Some(Self::ControlValve),
            "pump" => Some(Self::Pump),
            "manometer" => Some(Self::Manometer),
            "process_switch" => Some(Self::ProcessSwitch),
            "silo" => Some(Self::Silo),
            "pump_suction" => Some(Self::PumpSuction),
            "pump_discharge" => Some(Self::PumpDischarge),
            "well_pump" => Some(Self::WellPump),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Switch => "switch",
            Self::Lamp => "lamp",
            Self::Counter => "counter",
            Self::Gauge => "gauge",
            Self::Slider => "slider",
            Self::Speedometer => "speedometer",
            Self::Potentiometer => "potentiometer",
            Self::Tank => "tank",
            Self::Thermometer => "thermometer",
            Self::Motor => "motor",
            Self::Valve => "valve",
            Self::Botoeira => "botoeira",
            Self::Sinaleira => "sinaleira",
            Self::Incrementer => "incrementer",
            Self::ButtonNc => "button_nc",
            Self::EmergencyStop => "emergency_stop",
            Self::Breaker => "breaker",
            Self::ProximitySensor => "proximity_sensor",
            Self::Valve3_2 => "valve_3_2",
            Self::Valve5_2 => "valve_5_2",
            Self::CylinderSa => "cylinder_sa",
            Self::CylinderDa => "cylinder_da",
            Self::Frl => "frl",
            Self::ControlValve => "control_valve",
            Self::Pump => "pump",
            Self::Manometer => "manometer",
            Self::ProcessSwitch => "process_switch",
            Self::Silo => "silo",
            Self::PumpSuction => "pump_suction",
            Self::PumpDischarge => "pump_discharge",
            Self::WellPump => "well_pump",
        }
    }

    pub fn requires_bool(self) -> bool {
        matches!(
            self,
            Self::Button
                | Self::Switch
                | Self::Lamp
                | Self::Motor
                | Self::Valve
                | Self::Botoeira
                | Self::Sinaleira
                | Self::ButtonNc
                | Self::EmergencyStop
                | Self::Breaker
                | Self::ProximitySensor
                | Self::Valve3_2
                | Self::Valve5_2
                | Self::CylinderSa
                | Self::CylinderDa
                | Self::Pump
                | Self::ProcessSwitch
                | Self::PumpSuction
                | Self::PumpDischarge
                | Self::WellPump
        )
    }

    pub fn compatible(self, data_type: DataType) -> bool {
        if self.requires_bool() {
            data_type == DataType::Bool
        } else {
            data_type != DataType::Bool
        }
    }

    pub fn norm_group(self) -> NormGroup {
        match self {
            Self::Button
            | Self::Switch
            | Self::Lamp
            | Self::Potentiometer
            | Self::Motor
            | Self::Botoeira
            | Self::Sinaleira
            | Self::ButtonNc
            | Self::EmergencyStop
            | Self::Breaker
            | Self::ProximitySensor => NormGroup::Eletrica,
            Self::Valve3_2
            | Self::Valve5_2
            | Self::CylinderSa
            | Self::CylinderDa
            | Self::Frl => NormGroup::Pneumatica,
            Self::Counter
            | Self::Gauge
            | Self::Slider
            | Self::Speedometer
            | Self::Tank
            | Self::Thermometer
            | Self::Valve
            | Self::Incrementer
            | Self::ControlValve
            | Self::Pump
            | Self::Manometer
            | Self::ProcessSwitch => NormGroup::Pid,
            Self::Silo
            | Self::PumpSuction
            | Self::PumpDischarge
            | Self::WellPump => NormGroup::Saneamento,
        }
    }

    pub fn label_pt(self) -> &'static str {
        match self {
            Self::Button => "Botão NA",
            Self::Switch => "Chave c/ trava",
            Self::Lamp => "Sinalizador",
            Self::Counter => "Totalizador",
            Self::Gauge => "Indicador",
            Self::Slider => "Controlador manual",
            Self::Speedometer => "Velocímetro",
            Self::Potentiometer => "Potenciômetro",
            Self::Tank => "Tanque",
            Self::Thermometer => "Temperatura",
            Self::Motor => "Motor",
            Self::Valve => "Válvula on-off",
            Self::Botoeira => "Botoeira",
            Self::Sinaleira => "Sinaleira",
            Self::Incrementer => "Incrementador",
            Self::ButtonNc => "Pulsador NF",
            Self::EmergencyStop => "Emergência",
            Self::Breaker => "Disjuntor",
            Self::ProximitySensor => "Sensor indutivo",
            Self::Valve3_2 => "Válvula 3/2",
            Self::Valve5_2 => "Válvula 5/2",
            Self::CylinderSa => "Cilindro simples ação",
            Self::CylinderDa => "Cilindro dupla ação",
            Self::Frl => "Unidade de conservação",
            Self::ControlValve => "Válvula de controle",
            Self::Pump => "Bomba centrífuga",
            Self::Manometer => "Manômetro",
            Self::ProcessSwitch => "Chave de processo",
            Self::Silo => "Silo / funil",
            Self::PumpSuction => "Bomba de sucção",
            Self::PumpDischarge => "Bomba de recalque",
            Self::WellPump => "Bomba de poço",
        }
    }

    pub fn default_designation(self) -> &'static str {
        match self {
            Self::Button => "-S1",
            Self::Switch => "-S2",
            Self::Lamp => "-H1",
            Self::Counter => "FQ-101",
            Self::Gauge => "PI-101",
            Self::Slider => "HC-101",
            Self::Speedometer => "SI-101",
            Self::Potentiometer => "-RP1",
            Self::Tank => "TK-101",
            Self::Thermometer => "TI-101",
            Self::Motor => "-M1",
            Self::Valve => "XV-101",
            Self::Botoeira => "-S1",
            Self::Sinaleira => "-HL1",
            Self::Incrementer => "HC-101",
            Self::ButtonNc => "-S3",
            Self::EmergencyStop => "-S0",
            Self::Breaker => "-Q1",
            Self::ProximitySensor => "-B1",
            Self::Valve3_2 => "1V1",
            Self::Valve5_2 => "1V1",
            Self::CylinderSa => "1A1",
            Self::CylinderDa => "1A1",
            Self::Frl => "1Z1",
            Self::ControlValve => "FV-101",
            Self::Pump => "P-101",
            Self::Manometer => "PI-101",
            Self::ProcessSwitch => "LSH-101",
            Self::Silo => "SL-101",
            Self::PumpSuction => "BS-101",
            Self::PumpDischarge => "BR-101",
            Self::WellPump => "BP-101",
        }
    }

    /// Objetos que impõem contato/estado de entrada à tag a cada scan.
    pub fn drives_bool_input(self) -> bool {
        matches!(
            self,
            Self::Button
                | Self::ButtonNc
                | Self::Switch
                | Self::Botoeira
                | Self::EmergencyStop
                | Self::Breaker
                | Self::ProximitySensor
        )
    }

    pub fn is_cylinder(self) -> bool {
        matches!(self, Self::CylinderSa | Self::CylinderDa)
    }

    pub fn ports(self) -> &'static [PortSpec] {
        match self {
            Self::Button
            | Self::Switch
            | Self::Botoeira
            | Self::ButtonNc
            | Self::EmergencyStop
            | Self::ProximitySensor => PORT_SWITCH_2,
            Self::Breaker => PORT_SWITCH_2,
            Self::Lamp
            | Self::Sinaleira
            | Self::Counter
            | Self::Gauge
            | Self::Speedometer
            | Self::Tank
            | Self::Silo
            | Self::Thermometer
            | Self::Manometer => PORT_IN,
            Self::Slider | Self::Potentiometer | Self::Incrementer => PORT_OUT,
            Self::Motor
            | Self::Pump
            | Self::PumpSuction
            | Self::PumpDischarge
            | Self::WellPump
            | Self::Valve => PORT_OUT,
            Self::Valve3_2 => PORT_PNEU_3_2,
            Self::Valve5_2 => PORT_PNEU_5_2,
            Self::CylinderSa => &PORT_PNEU_3_2[..1], // 1 porta de ar na câmara traseira
            Self::CylinderDa => PORT_CYL,
            Self::Frl => PORT_INLINE,
            Self::ControlValve => PORT_INLINE,
            Self::ProcessSwitch => PORT_OUT,
        }
    }
}

impl Serialize for WidgetKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for WidgetKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).ok_or_else(|| {
            serde::de::Error::custom(format!("tipo de objeto inválido: {raw}"))
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetParams {
    pub passo: f64,
    pub curso_mm: f64,
    pub tempo_curso_ms: f64,
    pub switch_kind: String,
    pub setpoint: f64,
    pub histerese: f64,
    /// Linha do balão ISA 5.1: `field` (sem linha = campo), `panel` (contínua = painel),
    /// `aux` (tracejada = secundário/inacessível).
    pub line_mode: String,
    /// Sufixo/unidade exibido nos instrumentos de medição (ex.: `°C`, `bar`, `mca`, `%`).
    /// Vazio = sem sufixo.
    pub unit: String,
    /// Pinta o indicador interpolando `range_color_low` → `range_color_high` conforme o valor.
    pub color_by_range: bool,
    /// Cor do indicador no mínimo da faixa (quando `color_by_range`).
    pub range_color_low: String,
    /// Cor do indicador no máximo da faixa (quando `color_by_range`).
    pub range_color_high: String,
}

impl Default for WidgetParams {
    fn default() -> Self {
        Self {
            passo: 1.0,
            curso_mm: 100.0,
            tempo_curso_ms: 1000.0,
            switch_kind: "LSH".to_string(),
            setpoint: 80.0,
            histerese: 5.0,
            line_mode: "field".to_string(),
            unit: String::new(),
            color_by_range: false,
            range_color_low: "#38bdf8".to_string(),
            range_color_high: "#ef4444".to_string(),
        }
    }
}

pub fn valid_hex_color(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

pub const SWITCH_KINDS: [&str; 6] = ["LSH", "LSL", "PSH", "PSL", "TSH", "TSL"];

impl WidgetParams {
    pub fn validate(&self) -> Result<(), String> {
        if !self.passo.is_finite() || self.passo <= 0.0 || self.passo > 1_000_000.0 {
            return Err("passo deve ser um número finito maior que 0".to_string());
        }
        if !self.curso_mm.is_finite() || !(1.0..=10_000.0).contains(&self.curso_mm) {
            return Err("curso_mm deve estar entre 1 e 10000".to_string());
        }
        if !self.tempo_curso_ms.is_finite()
            || !(10.0..=600_000.0).contains(&self.tempo_curso_ms)
        {
            return Err("tempo_curso_ms deve estar entre 10 e 600000".to_string());
        }
        if !SWITCH_KINDS.contains(&self.switch_kind.as_str()) {
            return Err(
                "switch_kind deve ser LSH, LSL, PSH, PSL, TSH ou TSL".to_string()
            );
        }
        if !self.setpoint.is_finite() || self.setpoint.abs() > 1e9 {
            return Err("setpoint inválido".to_string());
        }
        if !self.histerese.is_finite() || self.histerese < 0.0 || self.histerese > 1e9 {
            return Err("histerese deve ser um número finito >= 0".to_string());
        }
        if !matches!(self.line_mode.as_str(), "field" | "panel" | "aux") {
            return Err("line_mode deve ser field, panel ou aux".to_string());
        }
        if self.unit.chars().count() > 12 || self.unit.chars().any(|c| c.is_control()) {
            return Err("unidade deve ter até 12 caracteres sem controle".to_string());
        }
        if !valid_hex_color(&self.range_color_low) {
            return Err("range_color_low deve ser hex no formato #RRGGBB".to_string());
        }
        if !valid_hex_color(&self.range_color_high) {
            return Err("range_color_high deve ser hex no formato #RRGGBB".to_string());
        }
        Ok(())
    }

    pub fn is_low_switch(&self) -> bool {
        self.switch_kind.ends_with('L')
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Widget {
    pub id: u32,
    pub kind: WidgetKind,
    #[serde(default)]
    pub tag_id: TagId,
    #[serde(default)]
    pub tag_name: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub min: f64,
    #[serde(default = "default_max")]
    pub max: f64,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default = "default_size")]
    pub size: f64,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub designation: String,
    #[serde(default)]
    pub source_tag_id: Option<TagId>,
    #[serde(default)]
    pub source_tag_name: String,
    #[serde(default)]
    pub params: WidgetParams,
    /// Runtime: botão pressionado / alvo presente no sensor / estado lógico interno.
    #[serde(skip)]
    pub pressed: bool,
    /// Runtime: emergência travada.
    #[serde(skip)]
    pub latched: bool,
    /// Runtime: posição da haste 0..1 (0 = recolhida, 1 = avançada).
    #[serde(skip)]
    pub position: f64,
    /// Runtime: posição/estado booliano do dispositivo (chave, disjuntor, comando cilindro).
    #[serde(skip)]
    pub switch_out: bool,
}

impl Widget {
    pub fn bool_contact_value(&self) -> bool {
        match self.kind {
            WidgetKind::Button | WidgetKind::Botoeira => self.pressed,
            WidgetKind::ButtonNc => !self.pressed,
            WidgetKind::EmergencyStop => !self.latched,
            WidgetKind::ProximitySensor => self.pressed,
            _ => self.switch_out,
        }
    }

    pub fn reset_runtime(&mut self) {
        self.pressed = false;
        self.latched = false;
        self.position = 0.0;
        self.switch_out = false;
    }
}

#[derive(Debug, Default)]
pub struct Bench {
    widgets: Vec<Widget>,
    next_id: u32,
}

impl Bench {
    pub fn new() -> Self {
        Self {
            widgets: Vec::new(),
            next_id: 1,
        }
    }

    fn alloc_id(&mut self) -> u32 {
        let max_existing = self.widgets.iter().map(|w| w.id).max().unwrap_or(0);
        let id = self.next_id.max(max_existing + 1).max(1);
        self.next_id = id.saturating_add(1);
        id
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &mut self,
        kind: WidgetKind,
        tag_id: TagId,
        label: String,
        text: String,
        min: f64,
        max: f64,
        color: String,
        size: f64,
        group: Option<String>,
    ) -> Widget {
        let id = self.alloc_id();
        let slot = self.widgets.len();
        let x = 28.0 + (slot % 5) as f64 * 170.0;
        let y = 28.0 + (slot / 5) as f64 * 170.0;
        let designation = kind.default_designation().to_string();
        let widget = Widget {
            id,
            kind,
            tag_id,
            tag_name: String::new(),
            label,
            text,
            min,
            max,
            color,
            size,
            x,
            y,
            group,
            designation,
            source_tag_id: None,
            source_tag_name: String::new(),
            params: WidgetParams::default(),
            pressed: false,
            latched: false,
            position: 0.0,
            switch_out: false,
        };
        self.widgets.push(widget.clone());
        widget
    }

    pub fn push_validated(&mut self, mut widget: Widget) -> Widget {
        widget.id = self.alloc_id();
        let copy = widget.clone();
        self.widgets.push(widget);
        copy
    }

    pub fn replace_all(&mut self, widgets: Vec<Widget>) {
        let max_id = widgets.iter().map(|w| w.id).max().unwrap_or(0);
        self.next_id = max_id.saturating_add(1);
        self.widgets = widgets;
    }

    pub fn get(&self, id: u32) -> Option<&Widget> {
        self.widgets.iter().find(|w| w.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Widget> {
        self.widgets.iter_mut().find(|w| w.id == id)
    }

    pub fn remove(&mut self, id: u32) -> Option<Widget> {
        let index = self.widgets.iter().position(|w| w.id == id)?;
        Some(self.widgets.remove(index))
    }

    pub fn widgets(&self) -> &[Widget] {
        &self.widgets
    }

    pub fn to_json_array(&self) -> String {
        #[derive(Serialize)]
        struct LiveView<'a> {
            #[serde(flatten)]
            base: &'a Widget,
            pressed: bool,
            latched: bool,
            position: f64,
            switch_out: bool,
        }
        let views: Vec<LiveView<'_>> = self
            .widgets
            .iter()
            .map(|widget| LiveView {
                base: widget,
                pressed: widget.pressed,
                latched: widget.latched,
                position: widget.position,
                switch_out: widget.switch_out,
            })
            .collect();
        serde_json::to_string(&views).unwrap_or_else(|_| "[]".to_string())
    }

    /// Reconcilia `tag_id`/`tag_name` (e o par `source_tag_*`) contra as tags do IR.
    /// Estratégia: nome primeiro; se o nome não existir no novo IR, tenta o id antigo.
    pub fn reconcile(&mut self, tags: &[openlogic_core::model::TagWire]) {
        for widget in &mut self.widgets {
            if let Some(id) = reconcile_one(widget.tag_id, &widget.tag_name, tags) {
                widget.tag_id = id;
                if let Some(tag) = tags.iter().find(|t| t.id == id) {
                    widget.tag_name = tag.name.as_str().to_string();
                }
            }
            if let Some(source_id) = widget.source_tag_id {
                if let Some(resolved) =
                    reconcile_one(source_id, &widget.source_tag_name, tags)
                {
                    widget.source_tag_id = Some(resolved);
                    if let Some(tag) = tags.iter().find(|t| t.id == resolved) {
                        widget.source_tag_name = tag.name.as_str().to_string();
                    }
                }
            }
            // Sincroniza estado inicial de chaves com a tag atual quando possível.
            if widget.kind.drives_bool_input() {
                if let Some(tag) = tags.iter().find(|t| t.id == widget.tag_id) {
                    if let Value::Bool(v) = tag.value {
                        match widget.kind {
                            WidgetKind::Switch | WidgetKind::Breaker => widget.switch_out = v,
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    /// Fase pré-scan: dispositivos de entrada escrevem contato em `tags` e no GPIO virtual.
    pub fn apply_inputs(
        &mut self,
        tags: &SharedTags<MAX_TAGS>,
        input_pins: &BTreeMap<TagId, u8>,
        gpio: &mut VirtualGpio,
    ) {
        for widget in &self.widgets {
            if !widget.kind.drives_bool_input() {
                continue;
            }
            let level = widget.bool_contact_value();
            let value = Value::Bool(level);
            if tags.set(widget.tag_id, value).is_ok() {
                if let Some(&pin) = input_pins.get(&widget.tag_id) {
                    gpio.set_input(pin, level);
                }
            }
        }
    }

    /// Fase pós-scan / dinâmica local: cilindros (curso em dt) e chaves de processo.
    pub fn advance_dynamics(
        &mut self,
        dt_ms: f64,
        tags: Option<&SharedTags<MAX_TAGS>>,
        input_pins: &BTreeMap<TagId, u8>,
        gpio: &mut VirtualGpio,
    ) {
        let dt = if dt_ms.is_finite() {
            dt_ms.max(0.0)
        } else {
            0.0
        };
        for widget in &mut self.widgets {
            if widget.kind.is_cylinder() {
                if let Some(tags) = tags {
                    if let Some(Value::Bool(cmd)) = tags.get(widget.tag_id) {
                        widget.switch_out = cmd;
                    }
                }
                let duration = widget.params.tempo_curso_ms.max(10.0);
                let step = (dt / duration).clamp(0.0, 1.0);
                if widget.switch_out {
                    widget.position = (widget.position + step).min(1.0);
                } else {
                    widget.position = (widget.position - step).max(0.0);
                }
            } else if widget.kind == WidgetKind::ProcessSwitch {
                let Some(tags) = tags else { continue };
                let Some(source_id) = widget.source_tag_id else { continue };
                let pv = match tags.get(source_id) {
                    Some(Value::Real(v)) if v.is_finite() => v as f64,
                    Some(Value::Int(v)) => v as f64,
                    Some(Value::Time(v)) => v as f64,
                    _ => continue,
                };
                let sp = widget.params.setpoint;
                let hyst = widget.params.histerese;
                let next = if widget.params.is_low_switch() {
                    if pv <= sp {
                        true
                    } else if pv >= sp + hyst {
                        false
                    } else {
                        widget.switch_out
                    }
                } else if pv >= sp {
                    true
                } else if pv <= sp - hyst {
                    false
                } else {
                    widget.switch_out
                };
                widget.switch_out = next;
                let value = Value::Bool(next);
                if tags.set(widget.tag_id, value).is_ok() {
                    if let Some(&pin) = input_pins.get(&widget.tag_id) {
                        gpio.set_input(pin, next);
                    }
                }
            }
        }
    }
}

fn reconcile_one(current_id: TagId, name: &str, tags: &[openlogic_core::model::TagWire]) -> Option<TagId> {
    if !name.trim().is_empty() {
        if let Some(tag) = tags.iter().find(|t| t.name.as_str() == name.trim()) {
            return Some(tag.id);
        }
    }
    if tags.iter().any(|t| t.id == current_id) {
        Some(current_id)
    } else {
        None
    }
}

/// Escreve valor numérico na tag respeitando o `DataType` dela.
pub fn numeric_value_for_type(data_type: DataType, value: f64) -> Option<Value> {
    if !value.is_finite() {
        return None;
    }
    match data_type {
        DataType::Bool => None,
        DataType::Int => {
            if value < i32::MIN as f64 || value > i32::MAX as f64 {
                None
            } else {
                Some(Value::Int(value.round() as i32))
            }
        }
        DataType::Real => {
            if value < -(f32::MAX as f64) || value > f32::MAX as f64 {
                None
            } else {
                Some(Value::Real(value as f32))
            }
        }
        DataType::Time => {
            if value < 0.0 || value > u32::MAX as f64 {
                None
            } else {
                Some(Value::Time(value.round() as u32))
            }
        }
    }
}

pub fn valid_color(color: &str) -> bool {
    let bytes = color.as_bytes();
    (bytes.len() == 4 || bytes.len() == 7)
        && bytes[0] == b'#'
        && bytes[1..].iter().all(|byte| byte.is_ascii_hexdigit())
}

fn default_max() -> f64 {
    100.0
}
fn default_color() -> String {
    "#5aaaff".to_string()
}
fn default_size() -> f64 {
    48.0
}

pub const INSTANCE_FORMAT: &str = "openlogic-sim-instance";
pub const INSTANCE_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceView {
    #[serde(default = "default_background")]
    pub background: String,
}

fn default_background() -> String {
    "dark".to_string()
}

impl Default for InstanceView {
    fn default() -> Self {
        Self {
            background: default_background(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceDocument {
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub view: InstanceView,
    #[serde(default)]
    pub objects: Vec<Widget>,
    #[serde(default)]
    pub connections: Vec<serde_json::Value>,
}

pub(crate) fn escape_json(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
