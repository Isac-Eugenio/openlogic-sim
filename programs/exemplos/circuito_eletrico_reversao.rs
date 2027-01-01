use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Reversão de motor com intertravamento.
/// Instância: `examples/lab/circuito_eletrico_reversao.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "emergencia_rev", Value::Bool(true)),
        Tag::new(2, "botao_frente", Value::Bool(false)),
        Tag::new(3, "botao_reverso", Value::Bool(false)),
        Tag::new(4, "bobina_frente", Value::Bool(false)),
        Tag::new(5, "bobina_reverso", Value::Bool(false)),
        Tag::new(6, "motor_ligado", Value::Bool(false)),
        Tag::new(7, "luz_frente", Value::Bool(false)),
        Tag::new(8, "luz_reverso", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::NormalOpen, 1, 1, 0, Some(Operand::Tag(2))),
                Element::new(LadderElementKind::NormalOpen, 1, 2, 0, Some(Operand::Tag(1))),
                Element::new(LadderElementKind::NormalClosed, 1, 3, 0, Some(Operand::Tag(5))),
                Element::new(LadderElementKind::SetBool, 1, 4, 0, Some(Operand::Tag(4))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(LadderElementKind::NormalOpen, 2, 1, 0, Some(Operand::Tag(3))),
                Element::new(LadderElementKind::NormalOpen, 2, 2, 0, Some(Operand::Tag(1))),
                Element::new(LadderElementKind::NormalClosed, 2, 3, 0, Some(Operand::Tag(4))),
                Element::new(LadderElementKind::SetBool, 2, 4, 0, Some(Operand::Tag(5))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            3,
            vec![
                Element::new(LadderElementKind::NormalClosed, 3, 1, 0, Some(Operand::Tag(1))),
                Element::new(LadderElementKind::ResetBool, 3, 2, 0, Some(Operand::Tag(4))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            4,
            vec![
                Element::new(LadderElementKind::NormalClosed, 4, 1, 0, Some(Operand::Tag(1))),
                Element::new(LadderElementKind::ResetBool, 4, 2, 0, Some(Operand::Tag(5))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            5,
            vec![
                Element::new(LadderElementKind::NormalOpen, 5, 1, 0, Some(Operand::Tag(4))),
                Element::new(LadderElementKind::Coil, 5, 2, 0, Some(Operand::Tag(7))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            6,
            vec![
                Element::new(LadderElementKind::NormalOpen, 6, 1, 0, Some(Operand::Tag(5))),
                Element::new(LadderElementKind::Coil, 6, 2, 0, Some(Operand::Tag(8))),
            ],
        ))
        .unwrap();

    // Motor ligado: bobina_frente OR bobina_reverso em ramo paralelo.
    // row 0: tag4 (bobina_frente) ──┐
    // row 1: tag5 (bobina_reverso) ─┴─ OR estrutural -> Coil motor_ligado
    program
        .add_rung(Rung::with_elements(
            7,
            vec![
                Element::new(LadderElementKind::NormalOpen, 7, 1, 0, Some(Operand::Tag(4))),
                Element::new(LadderElementKind::NormalOpen, 7, 1, 1, Some(Operand::Tag(5))),
                Element::new(LadderElementKind::Or, 7, 3, 0, None),
                Element::new(LadderElementKind::Coil, 7, 5, 0, Some(Operand::Tag(6))),
            ],
        ))
        .unwrap();

    program
}
