use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Controle analógico de temperatura com histerese para aquecedor e resfriador.
///
/// - Resfriador liga com temperatura >= 30.0 e desliga com <= 25.0.
/// - Aquecedor liga com temperatura <= 20.0 e desliga com >= 25.0.
/// - Alarmes: alto acima de 35.0 e baixo abaixo de 15.0.
///
/// Execute com:
/// `cargo run --offline -- programs/controle_temperatura.rs`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "temperatura", Value::Real(25.0)),
        Tag::new(2, "aquecedor", Value::Bool(false)),
        Tag::new(3, "resfriador", Value::Bool(false)),
        Tag::new(4, "alarme_alto", Value::Bool(false)),
        Tag::new(5, "alarme_baixo", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    // Resfriador: SET se temperatura >= 30.0.
    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(
                    LadderElementKind::GreaterEqual,
                    1,
                    1,
                    0,
                    Some(Operand::Tag(1)),
                )
                .with_rhs(Operand::Literal(Value::Real(30.0))),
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

    // Resfriador: RESET se temperatura <= 25.0 (histerese).
    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(
                    LadderElementKind::LessEqual,
                    2,
                    1,
                    0,
                    Some(Operand::Tag(1)),
                )
                .with_rhs(Operand::Literal(Value::Real(25.0))),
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

    // Aquecedor: SET se temperatura <= 20.0.
    program
        .add_rung(Rung::with_elements(
            3,
            vec![
                Element::new(
                    LadderElementKind::LessEqual,
                    3,
                    1,
                    0,
                    Some(Operand::Tag(1)),
                )
                .with_rhs(Operand::Literal(Value::Real(20.0))),
                Element::new(
                    LadderElementKind::SetBool,
                    3,
                    5,
                    0,
                    Some(Operand::Tag(2)),
                ),
            ],
        ))
        .unwrap();

    // Aquecedor: RESET se temperatura >= 25.0 (histerese).
    program
        .add_rung(Rung::with_elements(
            4,
            vec![
                Element::new(
                    LadderElementKind::GreaterEqual,
                    4,
                    1,
                    0,
                    Some(Operand::Tag(1)),
                )
                .with_rhs(Operand::Literal(Value::Real(25.0))),
                Element::new(
                    LadderElementKind::ResetBool,
                    4,
                    5,
                    0,
                    Some(Operand::Tag(2)),
                ),
            ],
        ))
        .unwrap();

    // Alarme alto: temperatura > 35.0.
    program
        .add_rung(Rung::with_elements(
            5,
            vec![
                Element::new(
                    LadderElementKind::Greater,
                    5,
                    1,
                    0,
                    Some(Operand::Tag(1)),
                )
                .with_rhs(Operand::Literal(Value::Real(35.0))),
                Element::new(
                    LadderElementKind::Coil,
                    5,
                    5,
                    0,
                    Some(Operand::Tag(4)),
                ),
            ],
        ))
        .unwrap();

    // Alarme baixo: temperatura < 15.0.
    program
        .add_rung(Rung::with_elements(
            6,
            vec![
                Element::new(
                    LadderElementKind::Less,
                    6,
                    1,
                    0,
                    Some(Operand::Tag(1)),
                )
                .with_rhs(Operand::Literal(Value::Real(15.0))),
                Element::new(
                    LadderElementKind::Coil,
                    6,
                    5,
                    0,
                    Some(Operand::Tag(5)),
                ),
            ],
        ))
        .unwrap();

    program
}
