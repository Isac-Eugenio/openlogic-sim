//! Servidor TCP de simulação: fala o mesmo framing COBS + postcard do firmware.

use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

use openlogic_core::service::CoreService;
use openlogic_protocol::{FrameDecoder, FrameEncoder, FrameError};

use crate::Simulator;

/// Aceita conexões TCP indefinidamente e atende cada cliente em uma thread.
pub fn serve(listener: TcpListener, simulator: Simulator) -> io::Result<()> {
    serve_with(listener, crate::shared(simulator))
}

/// Variante que compartilha o mesmo simulador com outro servidor (ex.: dashboard HTTP).
pub fn serve_with(
    listener: TcpListener,
    simulator: Arc<Mutex<Simulator>>,
) -> io::Result<()> {
    for stream in listener.incoming() {
        let stream = stream?;
        let simulator = Arc::clone(&simulator);
        thread::spawn(move || {
            if let Err(err) = serve_connection(stream, simulator) {
                eprintln!("openlogic-sim: conexão encerrada: {err}");
            }
        });
    }
    Ok(())
}

/// Atende uma conexão já aceita, decodificando `Envelope` byte a byte.
pub fn serve_connection(
    mut stream: TcpStream,
    simulator: Arc<Mutex<Simulator>>,
) -> io::Result<()> {
    let _ = stream.set_nodelay(true);
    let mut decoder = FrameDecoder::new();
    let mut encoder = FrameEncoder::new();
    let mut buf = [0u8; 1024];

    loop {
        let read = stream.read(&mut buf)?;
        if read == 0 {
            return Ok(());
        }
        for &byte in &buf[..read] {
            match decoder.push(byte) {
                Ok(Some(envelope)) => {
                    let response = {
                        let mut simulator = simulator
                            .lock()
                            .map_err(|_| io::Error::other("simulador envenenado"))?;
                        simulator.handle(envelope)
                    };
                    let encoded = encoder
                        .encode(&response)
                        .map_err(frame_error)?;
                    stream.write_all(encoded)?;
                }
                Ok(None) => {}
                Err(_) => {
                    // Frame inválido/ruído: o decoder já ressincroniza no próximo 0x00.
                }
            }
        }
    }
}

fn frame_error(err: FrameError) -> io::Error {
    match err {
        FrameError::TooLarge => io::Error::new(io::ErrorKind::InvalidData, "frame muito grande"),
        FrameError::BadFrame => io::Error::new(io::ErrorKind::InvalidData, "frame inválido"),
        FrameError::BadVersion => {
            io::Error::new(io::ErrorKind::InvalidData, "versão incompatível")
        }
    }
}
