use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Silo de dosagem e transporte.
/// Instância: `examples/lab/processo_silo_dosagem.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "silo_nivel", Value::Real(75.0)),
        Tag::new(2, "valvula_rotativa", Value::Bool(false)),
        Tag::new(3, "rosca_transportadora", Value::Bool(false)),
        Tag::new(4, "elevador_cacambas", Value::Bool(false)),
        Tag::new(5, "alarme_silo", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::LessEqual, 1, 1, 0, Some(Operand::Tag(1))).with_rhs(Operand::Literal(Value::Real(25.0))),
                Element::new(LadderElementKind::SetBool, 1, 2, 0, Some(Operand::Tag(5))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(LadderElementKind::GreaterEqual, 2, 1, 0, Some(Operand::Tag(1))).with_rhs(Operand::Literal(Value::Real(35.0))),
                Element::new(LadderElementKind::ResetBool, 2, 2, 0, Some(Operand::Tag(5))),
            ],
        ))
        .unwrap();

    program
}
