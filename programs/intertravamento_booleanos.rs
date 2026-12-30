use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Intertravamento com operadores booleanos (AND/NAND) e sinaleiros.
///
/// Execute com:
/// `cargo run --offline -- programs/intertravamento_booleanos.rs`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "porta_fechada", Value::Bool(false)),
        Tag::new(2, "emergencia_ok", Value::Bool(true)),
        Tag::new(3, "sensor_presenca", Value::Bool(false)),
        Tag::new(4, "motor", Value::Bool(false)),
        Tag::new(5, "alarme_seguranca", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    // Motor só roda com porta fechada AND emergência OK AND sensor de presença.
    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::And, 1, 1, 0, None).with_args(&[
                    Operand::Tag(1),
                    Operand::Tag(2),
                    Operand::Tag(3),
                ]),
                Element::new(
                    LadderElementKind::Coil,
                    1,
                    5,
                    0,
                    Some(Operand::Tag(4)),
                ),
            ],
        ))
        .unwrap();

    // Alarme por NAND das condições de segurança: dispara se alguma falhar.
    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(LadderElementKind::Nand, 2, 1, 0, None).with_args(&[
                    Operand::Tag(1),
                    Operand::Tag(2),
                ]),
                Element::new(
                    LadderElementKind::Coil,
                    2,
                    5,
                    0,
                    Some(Operand::Tag(5)),
                ),
            ],
        ))
        .unwrap();

    program
}
