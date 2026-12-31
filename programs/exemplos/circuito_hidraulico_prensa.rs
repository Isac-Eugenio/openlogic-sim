use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Prensa hidráulica com indicador de pressão.
/// Instância: `examples/lab/circuito_hidraulico_prensa.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "bomba_prensa", Value::Bool(false)),
        Tag::new(2, "saturacao_filtro_prensa", Value::Real(25.0)),
        Tag::new(3, "pressao_prensa", Value::Real(65.0)),
        Tag::new(4, "alivio_prensa", Value::Bool(false)),
        Tag::new(5, "valvula_prensa", Value::Bool(false)),
        Tag::new(6, "cilindro_prensa", Value::Bool(false)),
        Tag::new(7, "luz_pressao", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::NormalOpen, 1, 1, 0, Some(Operand::Tag(5))),
                Element::new(LadderElementKind::NormalClosed, 1, 2, 0, Some(Operand::Tag(4))),
                Element::new(LadderElementKind::Coil, 1, 3, 0, Some(Operand::Tag(6))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(LadderElementKind::GreaterEqual, 2, 1, 0, Some(Operand::Tag(3))).with_rhs(Operand::Literal(Value::Real(70.0))),
                Element::new(LadderElementKind::Coil, 2, 2, 0, Some(Operand::Tag(7))),
            ],
        ))
        .unwrap();

    program
}
