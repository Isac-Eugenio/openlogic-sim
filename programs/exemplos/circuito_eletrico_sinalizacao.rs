use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Sinalização e painel elétrico.
/// Instância: `examples/lab/circuito_eletrico_sinalizacao.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "chave_painel", Value::Bool(false)),
        Tag::new(2, "fim_curso_porta", Value::Bool(false)),
        Tag::new(3, "pressostato_painel", Value::Bool(false)),
        Tag::new(4, "luz_painel", Value::Bool(false)),
        Tag::new(5, "alarme_sonoro", Value::Bool(false)),
        Tag::new(6, "torre", Value::Bool(false)),
        Tag::new(7, "torre_tripla", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::NormalOpen, 1, 1, 0, Some(Operand::Tag(1))),
                Element::new(LadderElementKind::NormalOpen, 1, 2, 0, Some(Operand::Tag(2))),
                Element::new(LadderElementKind::Coil, 1, 3, 0, Some(Operand::Tag(4))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(LadderElementKind::NormalOpen, 2, 1, 0, Some(Operand::Tag(1))),
                Element::new(LadderElementKind::NormalClosed, 2, 2, 0, Some(Operand::Tag(2))),
                Element::new(LadderElementKind::Coil, 2, 3, 0, Some(Operand::Tag(5))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            3,
            vec![
                Element::new(LadderElementKind::NormalOpen, 3, 1, 0, Some(Operand::Tag(5))),
                Element::new(LadderElementKind::Coil, 3, 2, 0, Some(Operand::Tag(6))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            4,
            vec![
                Element::new(LadderElementKind::NormalOpen, 4, 1, 0, Some(Operand::Tag(3))),
                Element::new(LadderElementKind::Coil, 4, 2, 0, Some(Operand::Tag(7))),
            ],
        ))
        .unwrap();

    program
}
