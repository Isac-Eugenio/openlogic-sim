use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Estação de vácuo com gerador venturi.
/// Instância: `examples/lab/circuito_pneumatico_vacuo.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "compressor_vacuo", Value::Bool(false)),
        Tag::new(2, "pressao_rede_vacuo", Value::Real(6.0)),
        Tag::new(3, "pressao_frl_vacuo", Value::Real(5.5)),
        Tag::new(4, "regulador_vacuo", Value::Bool(false)),
        Tag::new(5, "valvula_vacuo", Value::Bool(false)),
        Tag::new(6, "gerador_vacuo", Value::Bool(false)),
        Tag::new(7, "vacuo", Value::Real(0.4)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::NormalOpen, 1, 1, 0, Some(Operand::Tag(5))),
                Element::new(LadderElementKind::NormalOpen, 1, 2, 0, Some(Operand::Tag(4))),
                Element::new(LadderElementKind::Coil, 1, 3, 0, Some(Operand::Tag(6))),
            ],
        ))
        .unwrap();

    program
}
