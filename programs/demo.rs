use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo de arquivo de programa para o simulador:
/// `cargo run --offline -- programs/demo.rs`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "botao", Value::Bool(false)),
        Tag::new(2, "bomba", Value::Bool(false)),
        Tag::new(3, "valor", Value::Int(10)),
        Tag::new(4, "igual_dez", Value::Bool(false)),
        Tag::new(5, "temperatura", Value::Real(25.0)),
        Tag::new(6, "alerta", Value::Bool(false)),
        Tag::new(7, "botao_ou_igual", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    // botao -> bomba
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
                    LadderElementKind::Coil,
                    1,
                    5,
                    0,
                    Some(Operand::Tag(2)),
                ),
            ],
        ))
        .unwrap();

    // valor == 10 -> igual_dez
    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(
                    LadderElementKind::Equal,
                    2,
                    1,
                    0,
                    Some(Operand::Tag(3)),
                )
                .with_rhs(Operand::Literal(Value::Int(10))),
                Element::new(
                    LadderElementKind::Coil,
                    2,
                    5,
                    0,
                    Some(Operand::Tag(4)),
                ),
            ],
        ))
        .unwrap();

    // temperatura == 25.0 -> alerta
    program
        .add_rung(Rung::with_elements(
            3,
            vec![
                Element::new(
                    LadderElementKind::Equal,
                    3,
                    1,
                    0,
                    Some(Operand::Tag(5)),
                )
                .with_rhs(Operand::Literal(Value::Real(25.0))),
                Element::new(
                    LadderElementKind::Coil,
                    3,
                    5,
                    0,
                    Some(Operand::Tag(6)),
                ),
            ],
        ))
        .unwrap();

    // botao OR igual_dez -> botao_ou_igual
    program
        .add_rung(Rung::with_elements(
            4,
            vec![
                Element::new(LadderElementKind::Or, 4, 1, 0, None).with_args(&[
                    Operand::Tag(1),
                    Operand::Tag(4),
                ]),
                Element::new(
                    LadderElementKind::Coil,
                    4,
                    5,
                    0,
                    Some(Operand::Tag(7)),
                ),
            ],
        ))
        .unwrap();

    program
}
