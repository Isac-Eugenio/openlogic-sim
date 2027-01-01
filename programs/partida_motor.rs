use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Partida de motor com selo (Set/Reset) e intertravamento de emergência.
///
/// Execute com:
/// `cargo run --offline -- programs/partida_motor.rs`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "botao_liga", Value::Bool(false)),
        Tag::new(2, "botao_desliga", Value::Bool(false)),
        Tag::new(3, "emergencia", Value::Bool(false)),
        Tag::new(4, "motor", Value::Bool(false)),
        Tag::new(5, "sinaleira_motor", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    // Partida: botao_liga (NA) + emergencia (NF) -> SET motor.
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
                    LadderElementKind::NormalClosed,
                    1,
                    2,
                    0,
                    Some(Operand::Tag(3)),
                ),
                Element::new(
                    LadderElementKind::SetBool,
                    1,
                    5,
                    0,
                    Some(Operand::Tag(4)),
                ),
            ],
        ))
        .unwrap();

    // Parada: botao_desliga OR emergencia (ramo paralelo) -> RESET motor.
    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(
                    LadderElementKind::NormalOpen,
                    2,
                    1,
                    0,
                    Some(Operand::Tag(2)),
                ),
                Element::new(
                    LadderElementKind::NormalOpen,
                    2,
                    1,
                    1,
                    Some(Operand::Tag(3)),
                ),
                Element::new(LadderElementKind::Or, 2, 3, 0, None),
                Element::new(
                    LadderElementKind::ResetBool,
                    2,
                    5,
                    0,
                    Some(Operand::Tag(4)),
                ),
            ],
        ))
        .unwrap();

    // Indicação visual do motor ligado.
    program
        .add_rung(Rung::with_elements(
            3,
            vec![
                Element::new(
                    LadderElementKind::NormalOpen,
                    3,
                    1,
                    0,
                    Some(Operand::Tag(4)),
                ),
                Element::new(
                    LadderElementKind::Coil,
                    3,
                    5,
                    0,
                    Some(Operand::Tag(5)),
                ),
            ],
        ))
        .unwrap();

    program
}
