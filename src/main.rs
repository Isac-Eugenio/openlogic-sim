use std::net::TcpListener;
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use openlogic_sim::{http, loader, server, Simulator};

fn usage() -> String {
    "Uso:\n  \
     openlogic-sim [program.rs] [--program <arquivo.rs>]\n  \
       [--addr <host:port>]   protocolo do IDE/firmware (padrão 127.0.0.1:7777)\n  \
       [--http <host:port>]   dashboard HTTP           (padrão 127.0.0.1:8080)\n  \
       [--tick-ms <ms>]       período do loop de scan  (padrão 10)\n  \
       [--run]                já inicia o scan em Run   (padrão: STOP)"
        .to_string()
}

fn main() {
    let mut program_path: Option<String> = None;
    let mut wire_addr = std::env::var("OPENLOGIC_SIM_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:7777".to_string());
    let mut http_addr = std::env::var("OPENLOGIC_SIM_HTTP")
        .unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let mut tick_ms: u64 = 10;
    let mut auto_run = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{}", usage());
                return;
            }
            "--program" => {
                program_path = Some(args.next().unwrap_or_else(|| {
                    eprintln!("--program exige um caminho");
                    std::process::exit(2);
                }));
            }
            "--addr" | "--wire" => {
                wire_addr = args.next().unwrap_or_else(|| {
                    eprintln!("{arg} exige um endereço host:port");
                    std::process::exit(2);
                });
            }
            "--http" => {
                http_addr = args.next().unwrap_or_else(|| {
                    eprintln!("--http exige um endereço host:port");
                    std::process::exit(2);
                });
            }
            "--tick-ms" => {
                tick_ms = args
                    .next()
                    .and_then(|raw| raw.parse::<u64>().ok())
                    .filter(|ms| *ms > 0)
                    .unwrap_or_else(|| {
                        eprintln!("--tick-ms exige um inteiro positivo");
                        std::process::exit(2);
                    });
            }
            "--run" => auto_run = true,
            // Compatibilidade com a flag antiga; o padrão agora já é STOP.
            "--paused" => auto_run = false,
            other if !other.starts_with('-') && program_path.is_none() => {
                program_path = Some(other.to_string());
            }
            other => {
                eprintln!("argumento desconhecido: {other}\n\n{}", usage());
                std::process::exit(2);
            }
        }
    }

    let mut simulator = Simulator::new();
    simulator.tick_ms = tick_ms as f64;
    if let Some(path) = &program_path {
        let path = Path::new(path);
        match loader::load_program_file(path) {
            Ok(ir) => {
                if let Err(kind) = simulator.load_ir(ir) {
                    eprintln!("openlogic-sim: IR rejeitado pelo core: {kind:?}");
                    std::process::exit(1);
                }
                if auto_run {
                    let _ = simulator.set_running(true);
                }
                println!(
                    "Programa carregado de {} ({})",
                    path.display(),
                    if auto_run { "RUN" } else { "STOP" }
                );
            }
            Err(err) => {
                eprintln!("openlogic-sim: {err}");
                std::process::exit(1);
            }
        }
    } else {
        println!("Nenhum program.rs informado: simulador vazio aguardando LoadIr.");
    }

    let wire_listener = match TcpListener::bind(&wire_addr) {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("openlogic-sim: não foi possível escutar protocolo em {wire_addr}: {err}");
            std::process::exit(1);
        }
    };
    let http_listener = match TcpListener::bind(&http_addr) {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("openlogic-sim: não foi possível escutar dashboard em {http_addr}: {err}");
            std::process::exit(1);
        }
    };

    println!("  Dashboard: http://{http_addr}");
    println!("  Protocolo: tcp://{wire_addr} (COBS + postcard Envelope)");

    let shared = openlogic_sim::shared(simulator);

    let tick_shared = Arc::clone(&shared);
    let tick = Duration::from_millis(tick_ms);
    thread::spawn(move || loop {
        thread::sleep(tick);
        let mut simulator = match tick_shared.lock() {
            Ok(simulator) => simulator,
            Err(_) => break,
        };
        if let Err(kind) = simulator.tick() {
            eprintln!("openlogic-sim: erro no scan: {kind:?}");
            break;
        }
    });

    let wire_shared = Arc::clone(&shared);
    thread::spawn(move || {
        if let Err(err) = server::serve_with(wire_listener, wire_shared) {
            eprintln!("openlogic-sim: erro no servidor de protocolo: {err}");
        }
    });

    if let Err(err) = http::serve_with(http_listener, shared) {
        eprintln!("openlogic-sim: erro na dashboard: {err}");
        std::process::exit(1);
    }
}
