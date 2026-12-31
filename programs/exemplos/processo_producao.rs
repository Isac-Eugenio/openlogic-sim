use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Linha de produção e envase.
/// Instância: `examples/lab/processo_producao.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "nivel_tanque", Value::Real(60.0)),
        Tag::new(2, "misturador", Value::Bool(false)),
        Tag::new(3, "esteira", Value::Bool(false)),
        Tag::new(4, "envasadora", Value::Bool(false)),
        Tag::new(5, "luz_producao", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::LessEqual, 1, 1, 0, Some(Operand::Tag(1))).with_rhs(Operand::Literal(Value::Real(20.0))),
                Element::new(LadderElementKind::ResetBool, 1, 2, 0, Some(Operand::Tag(2))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(LadderElementKind::GreaterEqual, 2, 1, 0, Some(Operand::Tag(1))).with_rhs(Operand::Literal(Value::Real(25.0))),
                Element::new(LadderElementKind::SetBool, 2, 2, 0, Some(Operand::Tag(2))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            3,
            vec![
                Element::new(LadderElementKind::NormalOpen, 3, 1, 0, Some(Operand::Tag(2))),
                Element::new(LadderElementKind::Coil, 3, 2, 0, Some(Operand::Tag(5))),
            ],
        ))
        .unwrap();

    program
}
