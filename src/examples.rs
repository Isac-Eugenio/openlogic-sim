//! Exemplos prontos do OpenLogic Lab (instâncias em `examples/lab/` e
//! programas de apoio em `programs/exemplos/`).
//!
//! O manifesto, as instâncias e os programas são embutidos no binário para que
//! a galeria funcione sem depender de arquivos ao lado do executável. O
//! programa de apoio é compilado sob demanda pelo loader (com cache em memória).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use openlogic_core::ir::IrProgram;

pub const PROGRAM_HINT: &str = "programs/exemplos/<id>.rs";

pub struct ExampleSource {
    pub id: &'static str,
    pub instance: &'static str,
    pub program: &'static str,
}

/// Manifesto JSON da galeria (`examples/lab/index.json`).
pub fn list_json() -> &'static str {
    include_str!("../examples/lab/index.json")
}

/// Metadados embutidos de um exemplo pelo id.
pub fn source(id: &str) -> Option<ExampleSource> {
    match id {
        "processo_silo_dosagem" => Some(ExampleSource {
            id: "processo_silo_dosagem",
            instance: include_str!("../examples/lab/processo_silo_dosagem.json"),
            program: include_str!("../programs/exemplos/processo_silo_dosagem.rs"),
        }),
        "processo_saneamento" => Some(ExampleSource {
            id: "processo_saneamento",
            instance: include_str!("../examples/lab/processo_saneamento.json"),
            program: include_str!("../programs/exemplos/processo_saneamento.rs"),
        }),
        "processo_producao" => Some(ExampleSource {
            id: "processo_producao",
            instance: include_str!("../examples/lab/processo_producao.json"),
            program: include_str!("../programs/exemplos/processo_producao.rs"),
        }),
        "processo_transito" => Some(ExampleSource {
            id: "processo_transito",
            instance: include_str!("../examples/lab/processo_transito.json"),
            program: include_str!("../programs/exemplos/processo_transito.rs"),
        }),
        "circuito_eletrico_partida_motor" => Some(ExampleSource {
            id: "circuito_eletrico_partida_motor",
            instance: include_str!("../examples/lab/circuito_eletrico_partida_motor.json"),
            program: include_str!("../programs/exemplos/circuito_eletrico_partida_motor.rs"),
        }),
        "circuito_eletrico_reversao" => Some(ExampleSource {
            id: "circuito_eletrico_reversao",
            instance: include_str!("../examples/lab/circuito_eletrico_reversao.json"),
            program: include_str!("../programs/exemplos/circuito_eletrico_reversao.rs"),
        }),
        "circuito_eletrico_sinalizacao" => Some(ExampleSource {
            id: "circuito_eletrico_sinalizacao",
            instance: include_str!("../examples/lab/circuito_eletrico_sinalizacao.json"),
            program: include_str!("../programs/exemplos/circuito_eletrico_sinalizacao.rs"),
        }),
        "circuito_pneumatico_cilindro_simples" => Some(ExampleSource {
            id: "circuito_pneumatico_cilindro_simples",
            instance: include_str!("../examples/lab/circuito_pneumatico_cilindro_simples.json"),
            program: include_str!("../programs/exemplos/circuito_pneumatico_cilindro_simples.rs"),
        }),
        "circuito_pneumatico_cilindro_dupla" => Some(ExampleSource {
            id: "circuito_pneumatico_cilindro_dupla",
            instance: include_str!("../examples/lab/circuito_pneumatico_cilindro_dupla.json"),
            program: include_str!("../programs/exemplos/circuito_pneumatico_cilindro_dupla.rs"),
        }),
        "circuito_pneumatico_vacuo" => Some(ExampleSource {
            id: "circuito_pneumatico_vacuo",
            instance: include_str!("../examples/lab/circuito_pneumatico_vacuo.json"),
            program: include_str!("../programs/exemplos/circuito_pneumatico_vacuo.rs"),
        }),
        "circuito_hidraulico_central" => Some(ExampleSource {
            id: "circuito_hidraulico_central",
            instance: include_str!("../examples/lab/circuito_hidraulico_central.json"),
            program: include_str!("../programs/exemplos/circuito_hidraulico_central.rs"),
        }),
        "circuito_hidraulico_prensa" => Some(ExampleSource {
            id: "circuito_hidraulico_prensa",
            instance: include_str!("../examples/lab/circuito_hidraulico_prensa.json"),
            program: include_str!("../programs/exemplos/circuito_hidraulico_prensa.rs"),
        }),
        _ => None,
    }
}

/// JSON da instância do exemplo (ou `None` se não existir).
pub fn instance_json(id: &str) -> Option<&'static str> {
    source(id).map(|entry| entry.instance)
}

static PROGRAM_CACHE: OnceLock<Mutex<HashMap<&'static str, IrProgram>>> = OnceLock::new();

/// Compila (ou obtém do cache) o programa Ladder de apoio do exemplo.
pub fn program_ir(id: &str) -> Result<IrProgram, String> {
    let entry = source(id).ok_or_else(|| format!("exemplo '{id}' não encontrado"))?;
    let cache = PROGRAM_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(map) = cache.lock() {
        if let Some(ir) = map.get(entry.id) {
            return Ok(ir.clone());
        }
    }
    let ir = crate::loader::load_program_source(entry.program).map_err(|err| {
        format!("falha ao compilar o programa do exemplo '{id}': {err}")
    })?;
    if let Ok(mut map) = cache.lock() {
        map.insert(entry.id, ir.clone());
    }
    Ok(ir)
}
