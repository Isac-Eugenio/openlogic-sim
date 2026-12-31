use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Partida direta de motor com emergência.
/// Instância: `examples/lab/circuito_eletrico_partida_motor.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "disjuntor_fechado", Value::Bool(false)),
        Tag::new(2, "emergencia_ok", Value::Bool(true)),
        Tag::new(3, "parada_nf", Value::Bool(true)),
        Tag::new(4, "partida_na", Value::Bool(false)),
        Tag::new(5, "bobina_km1", Value::Bool(false)),
        Tag::new(6, "motor_principal", Value::Bool(false)),
        Tag::new(7, "exaustor", Value::Bool(false)),
        Tag::new(8, "luz_marcha", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::NormalOpen, 1, 1, 0, Some(Operand::Tag(4))),
                Element::new(LadderElementKind::NormalOpen, 1, 2, 0, Some(Operand::Tag(2))),
                Element::new(LadderElementKind::NormalOpen, 1, 3, 0, Some(Operand::Tag(3))),
                Element::new(LadderElementKind::NormalOpen, 1, 4, 0, Some(Operand::Tag(1))),
                Element::new(LadderElementKind::SetBool, 1, 5, 0, Some(Operand::Tag(6))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(LadderElementKind::NormalClosed, 2, 1, 0, Some(Operand::Tag(2))),
                Element::new(LadderElementKind::ResetBool, 2, 2, 0, Some(Operand::Tag(6))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            3,
            vec![
                Element::new(LadderElementKind::NormalClosed, 3, 1, 0, Some(Operand::Tag(3))),
                Element::new(LadderElementKind::ResetBool, 3, 2, 0, Some(Operand::Tag(6))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            4,
            vec![
                Element::new(LadderElementKind::NormalClosed, 4, 1, 0, Some(Operand::Tag(1))),
                Element::new(LadderElementKind::ResetBool, 4, 2, 0, Some(Operand::Tag(6))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            5,
            vec![
                Element::new(LadderElementKind::NormalOpen, 5, 1, 0, Some(Operand::Tag(6))),
                Element::new(LadderElementKind::Coil, 5, 2, 0, Some(Operand::Tag(5))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            6,
            vec![
                Element::new(LadderElementKind::NormalOpen, 6, 1, 0, Some(Operand::Tag(6))),
                Element::new(LadderElementKind::Coil, 6, 2, 0, Some(Operand::Tag(7))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            7,
            vec![
                Element::new(LadderElementKind::NormalOpen, 7, 1, 0, Some(Operand::Tag(6))),
                Element::new(LadderElementKind::Coil, 7, 2, 0, Some(Operand::Tag(8))),
            ],
        ))
        .unwrap();

    program
}
