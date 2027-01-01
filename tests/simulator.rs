use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use openlogic_core::compile::compile;
use openlogic_core::model::{
    Element, GpioConfig, LadderElementKind, Operand, PinDirection, PinPull, Program, Rung, Tag,
    TargetSetup, Value,
};
use openlogic_core::service::CoreService;
use openlogic_protocol::{
    Envelope, ErrorKind, FrameDecoder, FrameEncoder, Payload, Request, Response,
    PROTOCOL_VERSION,
};
use openlogic_sim::server::serve_connection;
use openlogic_sim::Simulator;

fn gpio_program() -> Program {
    let btn = GpioConfig::new(6)
        .with_direction(PinDirection::Input)
        .with_pull(PinPull::Up);
    let pump = GpioConfig::new(2).with_direction(PinDirection::Output);

    Program {
        target: TargetSetup::default(),
        tags: vec![
            Tag::gpio(1, "botao", btn),
            Tag::gpio(2, "bomba", pump),
        ],
        functions: vec![],
        rungs: vec![Rung::with_elements(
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
        )],
    }
}

fn request(simulator: &mut Simulator, request: Request) -> Response {
    let response = simulator.handle(Envelope::new(Payload::Request(request)));
    let Payload::Response(response) = response.payload else {
        panic!("esperado Response");
    };
    response
}

fn load_gpio(simulator: &mut Simulator) {
    let ir = compile(&gpio_program()).unwrap();
    let bytes = ir.to_bytes().unwrap();
    let response = request(
        simulator,
        Request::LoadIr {
            bytes: heapless::Vec::from_slice(&bytes).unwrap(),
        },
    );
    assert_eq!(response, Response::Ack);
}

#[test]
fn ping_errors_without_program_and_wrong_version() {
    let mut simulator = Simulator::new();
    assert_eq!(
        request(&mut simulator, Request::Ping),
        Response::Pong {
            version: PROTOCOL_VERSION
        }
    );
    assert_eq!(
        request(&mut simulator, Request::Poll),
        Response::Error(ErrorKind::BadProgram)
    );
    assert_eq!(
        request(&mut simulator, Request::Run),
        Response::Error(ErrorKind::BadProgram)
    );
    assert_eq!(request(&mut simulator, Request::Stop), Response::Ack);

    let mut wrong = Envelope::new(Payload::Request(Request::Ping));
    wrong.version = 99;
    assert_eq!(
        simulator.handle(wrong).payload,
        Payload::Response(Response::Error(ErrorKind::BadVersion))
    );
    assert_eq!(
        simulator
            .handle(Envelope::new(Payload::Response(Response::Ack)))
            .payload,
        Payload::Response(Response::Error(ErrorKind::BadFrame))
    );
}

#[test]
fn scan_reads_virtual_input_and_drives_virtual_output() {
    let mut simulator = Simulator::new();
    load_gpio(&mut simulator);

    // SetTag em tag de entrada alimenta o pino virtual e a tag.
    assert_eq!(
        request(
            &mut simulator,
            Request::SetTag {
                id: 1,
                value: Value::Bool(true),
            }
        ),
        Response::Ack
    );
    assert!(simulator.gpio().input(6));

    assert_eq!(request(&mut simulator, Request::Run), Response::Ack);
    // Poll apenas lê o snapshot; quem avança o scan é o loop (tick) do servidor.
    let Response::Snapshot { scan, .. } = request(&mut simulator, Request::Poll) else {
        panic!("esperado Snapshot");
    };
    assert_eq!(scan, 0);
    simulator.tick().unwrap();
    let Response::Snapshot { scan, tags } = request(&mut simulator, Request::Poll) else {
        panic!("esperado Snapshot");
    };
    assert_eq!(scan, 1);
    assert_eq!(
        tags.iter().find(|tag| tag.id == 2).unwrap().value,
        Value::Bool(true)
    );
    assert_eq!(simulator.gpio().output(2), Some(true));

    assert_eq!(
        request(
            &mut simulator,
            Request::SetTag {
                id: 1,
                value: Value::Bool(false),
            }
        ),
        Response::Ack
    );
    simulator.tick().unwrap();
    let Response::Snapshot { scan, tags } = request(&mut simulator, Request::Poll) else {
        panic!("esperado Snapshot");
    };
    assert_eq!(scan, 2);
    assert_eq!(
        tags.iter().find(|tag| tag.id == 2).unwrap().value,
        Value::Bool(false)
    );
    assert_eq!(simulator.gpio().output(2), Some(false));

    // Stop congela o scan; Poll continua devolvendo snapshot.
    assert_eq!(request(&mut simulator, Request::Stop), Response::Ack);
    simulator.tick().unwrap();
    let Response::Snapshot { scan, .. } = request(&mut simulator, Request::Poll) else {
        panic!("esperado Snapshot");
    };
    assert_eq!(scan, 2);
}

#[test]
fn load_ir_rejects_bad_program_and_set_tag_validates() {
    let mut simulator = Simulator::new();
    load_gpio(&mut simulator);

    let response = request(
        &mut simulator,
        Request::LoadIr {
            bytes: heapless::Vec::from_slice(&[0xff, 0x00, 0x12]).unwrap(),
        },
    );
    assert_eq!(response, Response::Error(ErrorKind::BadProgram));

    assert_eq!(
        request(
            &mut simulator,
            Request::SetTag {
                id: 99,
                value: Value::Bool(true),
            }
        ),
        Response::Error(ErrorKind::UnknownTag)
    );
    assert_eq!(
        request(
            &mut simulator,
            Request::SetTag {
                id: 1,
                value: Value::Int(1),
            }
        ),
        Response::Error(ErrorKind::TypeMismatch)
    );
}

#[test]
fn bench_objects_validate_and_crud() {
    use openlogic_core::model::DataType;
    use openlogic_sim::bench::{Bench, WidgetKind};

    assert!(WidgetKind::Button.compatible(DataType::Bool));
    assert!(!WidgetKind::Button.compatible(DataType::Int));
    assert!(WidgetKind::Gauge.compatible(DataType::Real));
    assert!(!WidgetKind::Gauge.compatible(DataType::Bool));
    assert!(WidgetKind::Speedometer.compatible(DataType::Real));
    assert!(WidgetKind::Potentiometer.compatible(DataType::Int));
    assert!(WidgetKind::Tank.compatible(DataType::Time));
    assert!(WidgetKind::Thermometer.compatible(DataType::Real));
    assert!(WidgetKind::Motor.compatible(DataType::Bool));
    assert!(!WidgetKind::Motor.compatible(DataType::Int));
    assert!(WidgetKind::Valve.compatible(DataType::Bool));
    assert!(WidgetKind::Botoeira.compatible(DataType::Bool));
    assert!(WidgetKind::Sinaleira.compatible(DataType::Bool));
    assert!(WidgetKind::Incrementer.compatible(DataType::Int));
    assert!(!WidgetKind::Incrementer.compatible(DataType::Bool));

    let mut bench = Bench::new();
    let button = bench.add(
        WidgetKind::Button,
        1,
        "Partida".into(),
        "Ligar".into(),
        0.0,
        100.0,
        "#5aaaff".into(),
        48.0,
        None,
    );
    let gauge = bench.add(
        WidgetKind::Gauge,
        3,
        "Valor".into(),
        String::new(),
        0.0,
        50.0,
        "#ff8f00".into(),
        60.0,
        Some("grupo-a".into()),
    );
    assert_eq!(button.id, 1);
    assert_eq!(gauge.id, 2);
    assert_eq!(bench.widgets().len(), 2);
    assert!(bench.to_json_array().contains("\"kind\":\"gauge\""));
    assert!(bench.to_json_array().contains("\"group\":\"grupo-a\""));
    assert_eq!(bench.remove(1).unwrap().label, "Partida");
    assert!(bench.remove(99).is_none());
    assert_eq!(bench.widgets().len(), 1);
}

#[test]
fn all_program_examples_compile_with_core() {
    mod demo {
        include!("../programs/demo.rs");
    }
    mod partida_motor {
        include!("../programs/partida_motor.rs");
    }
    mod tanque {
        include!("../programs/tanque.rs");
    }
    mod intertravamento_booleanos {
        include!("../programs/intertravamento_booleanos.rs");
    }
    mod controle_temperatura {
        include!("../programs/controle_temperatura.rs");
    }
    mod logica_paralela {
        include!("../programs/logica_paralela.rs");
    }

    for (name, program) in [
        ("demo", demo::program()),
        ("partida_motor", partida_motor::program()),
        ("tanque", tanque::program()),
        ("intertravamento_booleanos", intertravamento_booleanos::program()),
        ("controle_temperatura", controle_temperatura::program()),
        ("logica_paralela", logica_paralela::program()),
    ] {
        let ir = compile(&program).unwrap_or_else(|err| panic!("{name}: {err:?}"));
        assert!(!ir.tags.is_empty(), "{name} sem tags");
        assert!(!ir.rungs.is_empty(), "{name} sem rungs");
    }
}

#[test]
fn parallel_branches_work_in_simulator() {
    mod logica_paralela {
        include!("../programs/logica_paralela.rs");
    }
    let mut sim = Simulator::new();
    sim.load_ir(compile(&logica_paralela::program()).unwrap())
        .unwrap();
    sim.set_running(true).unwrap();

    sim.tick().unwrap();
    assert_eq!(sim.read_tag(4), Some(Value::Bool(false)));

    // Qualquer um dos botões em paralelo liga o motor se a emergência ok.
    sim.write_tag(1, Value::Bool(true)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(4), Some(Value::Bool(true)));

    sim.write_tag(1, Value::Bool(false)).unwrap();
    sim.write_tag(2, Value::Bool(true)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(4), Some(Value::Bool(true)));

    // Condição em série depois do merge desliga.
    sim.write_tag(3, Value::Bool(false)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(4), Some(Value::Bool(false)));
}

#[test]
fn lab_reversao_uses_parallel_branch_for_motor() {
    mod reversao {
        include!("../programs/exemplos/circuito_eletrico_reversao.rs");
    }
    let mut sim = Simulator::new();
    sim.load_ir(compile(&reversao::program()).unwrap()).unwrap();
    sim.set_running(true).unwrap();

    sim.write_tag(4, Value::Bool(true)).unwrap(); // bobina_frente
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(6), Some(Value::Bool(true)));

    sim.write_tag(4, Value::Bool(false)).unwrap();
    sim.write_tag(5, Value::Bool(true)).unwrap(); // bobina_reverso
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(6), Some(Value::Bool(true)));

    sim.write_tag(5, Value::Bool(false)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(6), Some(Value::Bool(false)));
}

#[test]
fn loader_compiles_program_rs_into_core_ir() {
    let program_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("programs/demo.rs");
    let ir = openlogic_sim::loader::load_program_file(&program_path).unwrap();
    assert_eq!(ir.tags.len(), 7);
    assert_eq!(ir.tags[0].name.as_str(), "botao");
    assert_eq!(ir.rungs.len(), 4);

    let mut simulator = Simulator::new();
    simulator.load_ir(ir).unwrap();
    assert_eq!(simulator.scan_count(), Some(0));
}

#[test]
fn tcp_server_roundtrips_envelopes() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let simulator = Arc::new(Mutex::new(Simulator::new()));
    let server_sim = Arc::clone(&simulator);

    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        serve_connection(stream, server_sim).unwrap();
    });

    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();

    let mut encoder = FrameEncoder::new();
    let frame = encoder
        .encode(&Envelope::new(Payload::Request(Request::Ping)))
        .unwrap()
        .to_vec();
    stream.write_all(&frame).unwrap();

    let mut decoder = FrameDecoder::new();
    let mut buf = [0u8; 64];
    let mut response = None;
    loop {
        let read = stream.read(&mut buf).unwrap();
        assert!(read > 0);
        for &byte in &buf[..read] {
            if let Some(envelope) = decoder.push(byte).unwrap() {
                response = Some(envelope);
                break;
            }
        }
        if response.is_some() {
            break;
        }
    }
    assert_eq!(
        response.unwrap().payload,
        Payload::Response(Response::Pong {
            version: PROTOCOL_VERSION
        })
    );

    drop(stream);
    server.join().unwrap();
}
