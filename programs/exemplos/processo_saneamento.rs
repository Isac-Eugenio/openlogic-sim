use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Estação de saneamento.
/// Instância: `examples/lab/processo_saneamento.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "bomba_poco", Value::Bool(false)),
        Tag::new(2, "grade_limpa", Value::Bool(true)),
        Tag::new(3, "nivel_lodo", Value::Real(35.0)),
        Tag::new(4, "soprador", Value::Bool(false)),
        Tag::new(5, "bomba_recalque", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::LessEqual, 1, 1, 0, Some(Operand::Tag(3))).with_rhs(Operand::Literal(Value::Real(20.0))),
                Element::new(LadderElementKind::SetBool, 1, 2, 0, Some(Operand::Tag(4))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(LadderElementKind::GreaterEqual, 2, 1, 0, Some(Operand::Tag(3))).with_rhs(Operand::Literal(Value::Real(65.0))),
                Element::new(LadderElementKind::ResetBool, 2, 2, 0, Some(Operand::Tag(4))),
            ],
        ))
        .unwrap();

    program
}
