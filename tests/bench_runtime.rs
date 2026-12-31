use openlogic_core::compile::compile;
use openlogic_core::model::{
    Element, GpioConfig, LadderElementKind, Operand, PinDirection, PinPull, Program, Rung, Tag,
    TargetSetup, Value,
};
use openlogic_sim::bench::{WidgetKind, INSTANCE_FORMAT};
use openlogic_sim::Simulator;

fn full_program(bomba_id: u32, botao_id: u32) -> Program {
    let btn_gpio = GpioConfig::new(6)
        .with_direction(PinDirection::Input)
        .with_pull(PinPull::Up);
    let pump_gpio = GpioConfig::new(2).with_direction(PinDirection::Output);

    Program {
        target: TargetSetup::default(),
        tags: vec![
            Tag::gpio(botao_id, "botao", btn_gpio),
            Tag::gpio(bomba_id, "bomba", pump_gpio),
            Tag::new(10, "nivel", Value::Real(25.0)),
            Tag::new(11, "nivel_alto", Value::Bool(false)),
            Tag::new(12, "nivel_baixo", Value::Bool(false)),
            Tag::new(13, "posicao_valvula", Value::Int(0)),
            Tag::new(14, "solenoide", Value::Bool(false)),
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
                    Some(Operand::Tag(botao_id)),
                ),
                Element::new(
                    LadderElementKind::Coil,
                    1,
                    5,
                    0,
                    Some(Operand::Tag(bomba_id)),
                ),
            ],
        )],
    }
}

fn sim_with_program() -> Simulator {
    let mut sim = Simulator::new();
    sim.tick_ms = 100.0;
    let ir = compile(&full_program(2, 1)).unwrap();
    sim.load_ir(ir).unwrap();
    sim.set_running(true).unwrap();
    sim
}

fn add_widget(sim: &mut Simulator, kind: WidgetKind, tag_id: u32) -> u32 {
    let added = sim.bench.add(
        kind,
        tag_id,
        "Objeto".to_string(),
        String::new(),
        0.0,
        100.0,
        "#38a3f8".to_string(),
        48.0,
        None,
    );
    if let Some(tag) = sim.tag_wires().and_then(|tags| {
        tags.into_iter().find(|t| t.id == tag_id)
    }) {
        if let Some(w) = sim.bench.get_mut(added.id) {
            w.tag_name = tag.name.as_str().to_string();
        }
    }
    added.id
}

#[test]
fn button_drives_virtual_gpio_input_and_ladder_coil_in_same_scan() {
    let mut sim = sim_with_program();
    let id = add_widget(&mut sim, WidgetKind::Button, 1);

    sim.tick().unwrap();
    assert_eq!(sim.read_tag(1), Some(Value::Bool(false)));
    assert_eq!(sim.read_tag(2), Some(Value::Bool(false)));
    assert!(!sim.gpio().input(6));

    sim.object_action(id, "press", None).unwrap();
    sim.tick().unwrap();
    assert!(sim.gpio().input(6));
    assert_eq!(sim.read_tag(1), Some(Value::Bool(true)));
    assert_eq!(sim.read_tag(2), Some(Value::Bool(true)));
    assert_eq!(sim.gpio().output(2), Some(true));
    assert_eq!(sim.scan_count(), Some(2));

    sim.object_action(id, "release", None).unwrap();
    sim.tick().unwrap();
    assert!(!sim.gpio().input(6));
    assert_eq!(sim.read_tag(2), Some(Value::Bool(false)));
    assert_eq!(sim.gpio().output(2), Some(false));
}

#[test]
fn button_nc_stays_true_released_and_false_pressed() {
    let mut sim = sim_with_program();
    let id = add_widget(&mut sim, WidgetKind::ButtonNc, 1);

    sim.tick().unwrap();
    assert_eq!(sim.read_tag(1), Some(Value::Bool(true)));

    sim.object_action(id, "press", None).unwrap();
    assert_eq!(sim.read_tag(1), Some(Value::Bool(false)));
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(1), Some(Value::Bool(false)));

    sim.object_action(id, "release", None).unwrap();
    assert_eq!(sim.read_tag(1), Some(Value::Bool(true)));
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(1), Some(Value::Bool(true)));
}

#[test]
fn emergency_stop_latches_false_until_unlocked() {
    let mut sim = sim_with_program();
    let id = add_widget(&mut sim, WidgetKind::EmergencyStop, 1);

    sim.tick().unwrap();
    assert_eq!(sim.read_tag(1), Some(Value::Bool(true)));
    assert!(!sim.bench.get(id).unwrap().latched);

    // Primeiro clique trava em false e sustenta o intertravamento nos scans seguintes.
    sim.object_action(id, "press", None).unwrap();
    assert!(sim.bench.get(id).unwrap().latched);
    assert_eq!(sim.read_tag(1), Some(Value::Bool(false)));
    sim.tick().unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(1), Some(Value::Bool(false)));

    // Segundo clique destrava e devolve true.
    sim.object_action(id, "press", None).unwrap();
    assert!(!sim.bench.get(id).unwrap().latched);
    assert_eq!(sim.read_tag(1), Some(Value::Bool(true)));

    // Ação explícita unlock também funciona.
    sim.object_action(id, "toggle", None).unwrap();
    assert_eq!(sim.read_tag(1), Some(Value::Bool(false)));
    sim.object_action(id, "unlock", None).unwrap();
    assert_eq!(sim.read_tag(1), Some(Value::Bool(true)));
}

#[test]
fn cylinders_move_with_scan_dt_and_freeze_extension_at_limits() {
    let mut sim = sim_with_program();
    let da = add_widget(&mut sim, WidgetKind::CylinderDa, 14);
    {
        let w = sim.bench.get_mut(da).unwrap();
        w.params.curso_mm = 200.0;
        w.params.tempo_curso_ms = 1000.0;
    }
    sim.tick_ms = 100.0;

    // Comando Bool true na solenoide (tag 14) avança 0.1 a cada 100 ms.
    sim.write_tag(14, Value::Bool(true)).unwrap();
    for _ in 0..5 {
        sim.tick().unwrap();
    }
    let pos = sim.bench.get(da).unwrap().position;
    assert!((pos - 0.5).abs() < 1e-6, "esperado 0.5, obtido {pos}");

    for _ in 0..10 {
        sim.tick().unwrap();
    }
    assert!((sim.bench.get(da).unwrap().position - 1.0).abs() < 1e-6);

    // Comando false retorna proporcionalmente.
    sim.write_tag(14, Value::Bool(false)).unwrap();
    for _ in 0..3 {
        sim.tick().unwrap();
    }
    let pos_back = sim.bench.get(da).unwrap().position;
    assert!((pos_back - 0.7).abs() < 1e-6, "esperado 0.7, obtido {pos_back}");

    // Em STOP a dinâmica física local continua, mas o scan não avança.
    sim.set_running(false).unwrap();
    let scan_before = sim.scan_count();
    sim.write_tag(14, Value::Bool(false)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.scan_count(), scan_before);
    assert!((sim.bench.get(da).unwrap().position - 0.6).abs() < 1e-6);

    // Simples ação usa a mesma dinâmica de curso.
    let sa = add_widget(&mut sim, WidgetKind::CylinderSa, 14);
    sim.bench.get_mut(sa).unwrap().params.tempo_curso_ms = 500.0;
    sim.set_running(true).unwrap();
    sim.write_tag(14, Value::Bool(true)).unwrap();
    for _ in 0..5 {
        sim.tick().unwrap();
    }
    assert!((sim.bench.get(sa).unwrap().position - 1.0).abs() < 1e-6);
}

#[test]
fn process_switch_lsh_and_lsl_apply_setpoint_and_hysteresis() {
    let mut sim = sim_with_program();
    let lsh = add_widget(&mut sim, WidgetKind::ProcessSwitch, 11);
    let lsl = add_widget(&mut sim, WidgetKind::ProcessSwitch, 12);
    {
        let w = sim.bench.get_mut(lsh).unwrap();
        w.source_tag_id = Some(10);
        w.source_tag_name = "nivel".to_string();
        w.params.switch_kind = "LSH".to_string();
        w.params.setpoint = 50.0;
        w.params.histerese = 2.0;

        let w2 = sim.bench.get_mut(lsl).unwrap();
        w2.source_tag_id = Some(10);
        w2.source_tag_name = "nivel".to_string();
        w2.params.switch_kind = "LSL".to_string();
        w2.params.setpoint = 20.0;
        w2.params.histerese = 3.0;
    }

    // Nível inicial 25: LSH desligado, LSL desligado (25 > 20).
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(11), Some(Value::Bool(false)));
    assert_eq!(sim.read_tag(12), Some(Value::Bool(false)));

    // Sobe para 49 (zona morta LSH: < 50 e > 48 → mantém false) e LSL continua false.
    sim.write_tag(10, Value::Real(49.0)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(11), Some(Value::Bool(false)));

    // Sobe para 50 → LSH liga; fonte numérica não é alterada.
    sim.write_tag(10, Value::Real(50.0)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(11), Some(Value::Bool(true)));
    assert_eq!(sim.read_tag(10), Some(Value::Real(50.0)));

    // Cai para 48.5 (dentro da histerese) → mantém ligado.
    sim.write_tag(10, Value::Real(48.5)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(11), Some(Value::Bool(true)));

    // Cai para 48 → LSH desliga.
    sim.write_tag(10, Value::Real(48.0)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(11), Some(Value::Bool(false)));

    // LSL: desce para 20 → liga; sobe para 22 (zona morta) → mantém; sobe para 23 → desliga.
    sim.write_tag(10, Value::Real(20.0)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(12), Some(Value::Bool(true)));

    sim.write_tag(10, Value::Real(22.0)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(12), Some(Value::Bool(true)));

    sim.write_tag(10, Value::Real(23.0)).unwrap();
    sim.tick().unwrap();
    assert_eq!(sim.read_tag(12), Some(Value::Bool(false)));
}

#[test]
fn object_state_survives_scan_and_is_not_saved_in_instance_json() {
    let mut sim = sim_with_program();
    let id = add_widget(&mut sim, WidgetKind::EmergencyStop, 1);
    sim.bench.get_mut(id).unwrap().x = 333.0;
    sim.bench.get_mut(id).unwrap().designation = "-ES1".to_string();
    sim.bench.get_mut(id).unwrap().params.line_mode = "aux".to_string();

    sim.object_action(id, "press", None).unwrap(); // trava (latched = true)
    sim.view_background = "paper".to_string();
    let json = sim.export_instance().unwrap();
    assert!(json.contains(INSTANCE_FORMAT));
    assert!(json.contains("\"connections\": []"));
    assert!(json.contains("\"tag_name\""));
    assert!(!json.contains("\"latched\""));
    assert!(!json.contains("\"pressed\""));
    assert!(!json.contains("\"position\""));
    assert!(!json.contains("rungs"));

    // Reinicia bancada simulando novo processo/F5 limpo do backend e importa.
    let mut sim2 = Simulator::new();
    let ir = compile(&full_program(2, 1)).unwrap();
    sim2.load_ir(ir).unwrap();
    sim2.import_instance(&json).unwrap();

    assert_eq!(sim2.view_background, "paper");
    let w = sim2.bench.get(id).unwrap();
    assert_eq!(w.x, 333.0);
    assert_eq!(w.designation, "-ES1");
    assert_eq!(w.tag_id, 1);
    assert_eq!(w.tag_name, "botao");
    assert_eq!(w.params.line_mode, "aux");
    assert!(!w.latched); // estado de runtime não vem do JSON

    // Importação inválida não altera a bancada existente.
    let before = sim2.bench.to_json_array();
    assert!(sim2.import_instance("{\"format\":\"errado\",\"version\":1}").is_err());
    assert!(sim2.import_instance(&json.replace("\"version\": 1", "\"version\": 99")).is_err());
    assert!(sim2.import_instance(&json.replace("\"min\": 0.0", "\"min\": 500.0")).is_err());
    assert!(sim2.import_instance("{nao json").is_err());
    assert_eq!(sim2.bench.to_json_array(), before);
}

#[test]
fn widgets_reconcile_tag_id_by_tag_name_when_program_reloads() {
    let mut sim = sim_with_program();
    let id = add_widget(&mut sim, WidgetKind::Lamp, 2);
    assert_eq!(sim.bench.get(id).unwrap().tag_name, "bomba");

    // Novo programa: "bomba" agora tem id 42 e "botao" id 41.
    let ir_b = compile(&full_program(42, 41)).unwrap();
    sim.load_ir(ir_b).unwrap();

    let w = sim.bench.get(id).unwrap();
    assert_eq!(w.tag_id, 42);
    assert_eq!(w.tag_name, "bomba");

    // Também reconcilia ao importar JSON salvo com IDs antigos (tag_id = 2).
    let saved = sim.export_instance().unwrap();
    assert!(saved.contains("\"tag_id\": 42"));
    let with_old_id = saved.replace("\"tag_id\": 42", "\"tag_id\": 2");
    sim.import_instance(&with_old_id).unwrap();
    assert_eq!(sim.bench.get(id).unwrap().tag_id, 42);
}

#[test]
fn widget_params_and_widget_actions_validate_inputs() {
    let mut sim = sim_with_program();
    assert_eq!(WidgetKind::ALL.len(), 63);
    for kind in WidgetKind::ALL {
        assert_eq!(WidgetKind::parse(kind.as_str()), Some(kind));
    }
    // Silo é numérico; bombas de saneamento são Bool.
    assert!(!WidgetKind::Silo.requires_bool());
    assert!(WidgetKind::PumpSuction.requires_bool());
    assert!(WidgetKind::PumpDischarge.requires_bool());
    assert!(WidgetKind::WellPump.requires_bool());
    // Categorias/processos e novos atuadores.
    assert_eq!(WidgetKind::HydPump.category(), "hidraulica");
    assert_eq!(WidgetKind::HydPump.process(), "");
    assert_eq!(WidgetKind::AirReceiver.category(), "pneumatica");
    assert!(WidgetKind::HydCylinder.is_cylinder());
    assert!(WidgetKind::TrafficLight.process() == "transito");
    assert_eq!(WidgetKind::Mixer.process(), "producao");
    assert_eq!(WidgetKind::Screen.process(), "saneamento");
    assert_eq!(WidgetKind::Gauge.process(), "instrumentacao");

    // Toggle em tipo incompatível retorna erro descritivo.
    let gauge_id = add_widget(&mut sim, WidgetKind::Gauge, 10);
    assert!(sim.object_action(gauge_id, "toggle", None).is_err());
    assert!(sim.object_action(gauge_id, "step", Some(f64::NAN)).is_err());
    assert!(sim.object_action(9999, "press", None).is_err());

    // Incrementer respeita passo e limites min/max.
    let inc = add_widget(&mut sim, WidgetKind::Incrementer, 13);
    {
        let w = sim.bench.get_mut(inc).unwrap();
        w.params.passo = 5.0;
        w.min = 0.0;
        w.max = 20.0;
    }
    sim.write_tag(13, Value::Int(18)).unwrap();
    sim.object_action(inc, "step", Some(1.0)).unwrap();
    assert_eq!(sim.read_tag(13), Some(Value::Int(20)));
    sim.object_action(inc, "step", Some(1.0)).unwrap();
    assert_eq!(sim.read_tag(13), Some(Value::Int(20)));
    sim.object_action(inc, "step", Some(-1.0)).unwrap();
    assert_eq!(sim.read_tag(13), Some(Value::Int(15)));

    // Validação de parâmetros inválidos.
    let mut bad = sim.bench.get(inc).unwrap().params.clone();
    bad.passo = 0.0;
    assert!(bad.validate().is_err());
    bad.passo = 1.0;
    bad.histerese = -1.0;
    assert!(bad.validate().is_err());
    bad.histerese = 0.0;
    bad.tempo_curso_ms = 0.0;
    assert!(bad.validate().is_err());
    bad.tempo_curso_ms = 1000.0;
    bad.unit = "1234567890123".to_string();
    assert!(bad.validate().is_err());
    bad.unit = "mca".to_string();
    bad.range_color_low = "red".to_string();
    assert!(bad.validate().is_err());
    bad.range_color_low = "#112233".to_string();
    bad.range_color_high = "#aabbcc".to_string();
    bad.color_by_range = true;
    assert!(bad.validate().is_ok());
}
