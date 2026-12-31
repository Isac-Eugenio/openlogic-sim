//! Carrega um arquivo Rust (`program.rs`) que define `pub fn program() -> Program`.
//!
//! O arquivo é compilado em um crate temporário que depende do `openlogic-core`;
//! a compilação para IR passa pelo `compile()` do core (mesmas regras do firmware).

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use openlogic_core::ir::IrProgram;

#[derive(Debug)]
pub enum LoadError {
    Io(std::io::Error),
    CorePath,
    CompileFailed(String),
    Compile(String),
    BadIr(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io(err) => write!(f, "erro de I/O: {err}"),
            LoadError::CorePath => write!(f, "não encontrei os crates do openlogic-core"),
            LoadError::CompileFailed(output) => write!(f, "falha ao compilar program.rs:\n{output}"),
            LoadError::Compile(err) => write!(f, "erro de compilação do programa: {err}"),
            LoadError::BadIr(err) => write!(f, "IR gerado inválido: {err}"),
        }
    }
}

impl std::error::Error for LoadError {}

impl From<std::io::Error> for LoadError {
    fn from(err: std::io::Error) -> Self {
        LoadError::Io(err)
    }
}

static LOAD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Compila `<program_path>` (usando `compile()` do core) e devolve o `IrProgram`.
pub fn load_program_file(program_path: &Path) -> Result<IrProgram, LoadError> {
    let program_path = program_path.canonicalize()?;
    let source = fs::read_to_string(&program_path)?;
    load_program_source(&source)
}

/// Compila o código-fonte Rust de um programa (mesmo formato de `program.rs`) em IR.
pub fn load_program_source(source: &str) -> Result<IrProgram, LoadError> {
    let _guard = LOAD_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let core_dir = core_crates_dir(&manifest_dir)?;

    let build_root = std::env::var_os("OPENLOGIC_SIM_BUILD_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("openlogic-sim-build"));
    let crate_dir = build_root.join("program-loader");
    let src_dir = crate_dir.join("src");
    fs::create_dir_all(&src_dir)?;

    let core_path = core_dir.join("core");
    let protocol_path = core_dir.join("protocol");
    let cargo_toml = format!(
        "[package]\nname = \"openlogic-sim-program\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
         [dependencies]\nopenlogic-core = {{ path = {:?} }}\nopenlogic-protocol = {{ path = {:?} }}\n",
        toml_path(&core_path),
        toml_path(&protocol_path)
    );
    fs::write(crate_dir.join("Cargo.toml"), cargo_toml)?;

    // O fonte do programa é gravado no crate temporário e incluído por `mod program;`.
    fs::write(src_dir.join("program.rs"), source)?;
    let main_rs = "mod program;\n\n\
         fn main() {\n\
         \x20   let out = std::env::args().nth(1).expect(\"caminho de saída do IR\");\n\
         \x20   let program = program::program();\n\
         \x20   let ir = match openlogic_core::compile::compile(&program) {\n\
         \x20       Ok(ir) => ir,\n\
         \x20       Err(err) => {\n\
         \x20           eprintln!(\"erro de compilação: {err:?}\");\n\
         \x20           std::process::exit(2);\n\
         \x20       }\n\
         \x20   };\n\
         \x20   let bytes = match ir.to_bytes() {\n\
         \x20       Ok(bytes) => bytes,\n\
         \x20       Err(err) => {\n\
         \x20           eprintln!(\"erro ao serializar IR: {err:?}\");\n\
         \x20           std::process::exit(3);\n\
         \x20       }\n\
         \x20   };\n\
         \x20   if let Err(err) = std::fs::write(&out, bytes) {\n\
         \x20       eprintln!(\"erro ao escrever IR: {err}\");\n\
         \x20       std::process::exit(4);\n\
         \x20   }\n\
         }\n";
    fs::write(src_dir.join("main.rs"), main_rs)?;

    let ir_path = crate_dir.join("program.ir");
    let _ = fs::remove_file(&ir_path);
    let target_dir = build_root.join("target");
    let output = Command::new("cargo")
        .args([
            "run",
            "--offline",
            "--quiet",
            "--manifest-path",
        ])
        .arg(crate_dir.join("Cargo.toml"))
        .arg("--")
        .arg(&ir_path)
        .env("CARGO_TARGET_DIR", &target_dir)
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut text = String::new();
        if !stderr.trim().is_empty() {
            text.push_str(stderr.trim());
        }
        if !stdout.trim().is_empty() {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(stdout.trim());
        }
        if output.status.code() == Some(2) {
            return Err(LoadError::Compile(text));
        }
        return Err(LoadError::CompileFailed(text));
    }

    let bytes = fs::read(&ir_path)?;
    IrProgram::from_bytes(&bytes).map_err(|err| LoadError::BadIr(err.to_string()))
}

fn core_crates_dir(manifest_dir: &Path) -> Result<PathBuf, LoadError> {
    if let Some(dir) = std::env::var_os("OPENLOGIC_CORE_DIR") {
        return Ok(PathBuf::from(dir));
    }
    let candidate = manifest_dir.join("../openlogic-core/crates");
    if candidate.join("core/Cargo.toml").exists() {
        return candidate.canonicalize().map_err(|_| LoadError::CorePath);
    }
    Err(LoadError::CorePath)
}

fn toml_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
