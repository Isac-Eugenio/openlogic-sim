use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Partida de motor com dois botões em paralelo (ramo OR estrutural) e
/// intertravamento de emergência em série:
/// `(partida_local OR partida_remota) AND emergencia_ok -> motor`.
///
/// Execute com:
/// `cargo run --offline -- programs/logica_paralela.rs`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "partida_local", Value::Bool(false)),
        Tag::new(2, "partida_remota", Value::Bool(false)),
        Tag::new(3, "emergencia_ok", Value::Bool(true)),
        Tag::new(4, "motor", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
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
                    LadderElementKind::NormalOpen,
                    1,
                    1,
                    1,
                    Some(Operand::Tag(2)),
                ),
                // OR sem operandos = junção estrutural do ramo paralelo.
                Element::new(LadderElementKind::Or, 1, 3, 0, None),
                Element::new(
                    LadderElementKind::NormalOpen,
                    1,
                    5,
                    0,
                    Some(Operand::Tag(3)),
                ),
                Element::new(LadderElementKind::Coil, 1, 7, 0, Some(Operand::Tag(4))),
            ],
        ))
        .unwrap();

    program
}
