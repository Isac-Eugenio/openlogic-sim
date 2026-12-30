//! Objetos visuais do banco de testes do simulador (fora do Program/core).

use openlogic_core::model::{DataType, TagId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetKind {
    /// Botão pulsador: true enquanto pressionado, false ao soltar.
    Button,
    /// Chave alternada: clica e alterna true/false.
    Switch,
    /// Lâmpada: apenas indica o Bool da tag.
    Lamp,
    /// Contador: exibe o valor numérico da tag.
    Counter,
    /// Régua/barra: exibe valor numérico entre min e max.
    Gauge,
    /// Slider: escreve valor numérico entre min e max.
    Slider,
    /// Velocímetro: exibe valor numérico como ponteiro em arco.
    Speedometer,
    /// Potenciômetro: entrada numérica giratória (arraste vertical).
    Potentiometer,
    /// Tanque: exibe nível percentual entre min e max.
    Tank,
    /// Termômetro: exibe valor numérico como coluna.
    Thermometer,
    /// Motor demonstrativo: gira quando o Bool está ligado.
    Motor,
    /// Válvula demonstrativa: aberta/fechada pelo Bool.
    Valve,
    /// Botoeira industrial: botão pulsador com cap circular e texto.
    Botoeira,
    /// Sinaleira industrial: torre/indicador luminoso com base.
    Sinaleira,
    /// Incrementador: botões + e - para ajustar valor numérico em passos de 1.
    Incrementer,
}

impl WidgetKind {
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
        )
    }

    pub fn compatible(self, data_type: DataType) -> bool {
        if self.requires_bool() {
            data_type == DataType::Bool
        } else {
            data_type != DataType::Bool
        }
    }
}

#[derive(Debug, Clone)]
pub struct Widget {
    pub id: u32,
    pub kind: WidgetKind,
    pub tag_id: TagId,
    pub label: String,
    /// Texto exibido no corpo do botão/botoeira (vazio = padrão "Pressionar").
    pub text: String,
    pub min: f64,
    pub max: f64,
    pub color: String,
    pub size: f64,
    pub x: f64,
    pub y: f64,
    pub group: Option<String>,
}

impl Widget {
    fn to_json(&self) -> String {
        let group = match &self.group {
            Some(group) => format!("\"{}\"", escape_json(group)),
            None => "null".to_string(),
        };
        format!(
            "{{\"id\":{},\"kind\":\"{}\",\"tag_id\":{},\"label\":\"{}\",\
             \"text\":\"{}\",\"min\":{},\"max\":{},\"color\":\"{}\",\"size\":{},\
             \"x\":{},\"y\":{},\"group\":{}}}",
            self.id,
            self.kind.as_str(),
            self.tag_id,
            escape_json(&self.label),
            escape_json(&self.text),
            json_number(self.min),
            json_number(self.max),
            escape_json(&self.color),
            json_number(self.size),
            json_number(self.x),
            json_number(self.y),
            group,
        )
    }
}

#[derive(Debug, Default)]
pub struct Bench {
    widgets: Vec<Widget>,
}

impl Bench {
    pub fn new() -> Self {
        Self::default()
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
        let id = self.widgets.iter().map(|w| w.id).max().unwrap_or(0) + 1;
        let slot = self.widgets.len();
        let x = 28.0 + (slot % 5) as f64 * 170.0;
        let y = 28.0 + (slot / 5) as f64 * 150.0;
        let widget = Widget {
            id,
            kind,
            tag_id,
            label,
            text,
            min,
            max,
            color,
            size,
            x,
            y,
            group,
        };
        self.widgets.push(widget.clone());
        widget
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
        let mut out = String::from("[");
        for (index, widget) in self.widgets.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&widget.to_json());
        }
        out.push(']');
        out
    }
}

fn json_number(value: f64) -> String {
    if value.is_finite() {
        value.to_string()
    } else {
        "0".to_string()
    }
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
