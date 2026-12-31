use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Central hidráulica com acumulador.
/// Instância: `examples/lab/circuito_hidraulico_central.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "bomba_hidraulica", Value::Bool(false)),
        Tag::new(2, "saturacao_filtro", Value::Real(20.0)),
        Tag::new(3, "pressao_acumulador", Value::Real(60.0)),
        Tag::new(4, "valvula_alivio", Value::Bool(false)),
        Tag::new(5, "nivel_oleo", Value::Real(70.0)),
        Tag::new(6, "valvula_43", Value::Bool(false)),
        Tag::new(7, "cilindro_hidraulico", Value::Bool(false)),
        Tag::new(8, "motor_hidraulico", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::NormalOpen, 1, 1, 0, Some(Operand::Tag(1))),
                Element::new(LadderElementKind::Coil, 1, 2, 0, Some(Operand::Tag(8))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(LadderElementKind::NormalOpen, 2, 1, 0, Some(Operand::Tag(6))),
                Element::new(LadderElementKind::Coil, 2, 2, 0, Some(Operand::Tag(7))),
            ],
        ))
        .unwrap();

    program
}
