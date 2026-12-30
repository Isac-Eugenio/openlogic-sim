use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Controle de nível de tanque com sensores de mínimo/máximo e alarme.
///
/// Execute com:
/// `cargo run --offline -- programs/tanque.rs`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "nivel_baixo", Value::Bool(false)),
        Tag::new(2, "nivel_alto", Value::Bool(false)),
        Tag::new(3, "bomba", Value::Bool(false)),
        Tag::new(4, "sinaleira_bomba", Value::Bool(false)),
        Tag::new(5, "alarme_transbordo", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    // Nível baixo liga a bomba (selo).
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
                    LadderElementKind::SetBool,
                    1,
                    5,
                    0,
                    Some(Operand::Tag(3)),
                ),
            ],
        ))
        .unwrap();

    // Nível alto desliga a bomba.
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
                    LadderElementKind::ResetBool,
                    2,
                    5,
                    0,
                    Some(Operand::Tag(3)),
                ),
            ],
        ))
        .unwrap();

    // Sinaleira da bomba.
    program
        .add_rung(Rung::with_elements(
            3,
            vec![
                Element::new(
                    LadderElementKind::NormalOpen,
                    3,
                    1,
                    0,
                    Some(Operand::Tag(3)),
                ),
                Element::new(
                    LadderElementKind::Coil,
                    3,
                    5,
                    0,
                    Some(Operand::Tag(4)),
                ),
            ],
        ))
        .unwrap();

    // Alarme se o nível alto for atingido com a bomba ainda ligada.
    program
        .add_rung(Rung::with_elements(
            4,
            vec![
                Element::new(LadderElementKind::And, 4, 1, 0, None)
                    .with_args(&[Operand::Tag(2), Operand::Tag(3)]),
                Element::new(
                    LadderElementKind::Coil,
                    4,
                    5,
                    0,
                    Some(Operand::Tag(5)),
                ),
            ],
        ))
        .unwrap();

    program
}
