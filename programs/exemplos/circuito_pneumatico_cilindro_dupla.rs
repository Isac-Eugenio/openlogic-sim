use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Cilindro pneumático de dupla ação.
/// Instância: `examples/lab/circuito_pneumatico_cilindro_dupla.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "compressor_dupla", Value::Bool(false)),
        Tag::new(2, "pressao_rede_dupla", Value::Real(6.0)),
        Tag::new(3, "pressao_frl_dupla", Value::Real(5.5)),
        Tag::new(4, "regulador_fluxo_a", Value::Bool(false)),
        Tag::new(5, "valvula_dupla", Value::Bool(false)),
        Tag::new(6, "cilindro_dupla", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::NormalOpen, 1, 1, 0, Some(Operand::Tag(5))),
                Element::new(LadderElementKind::Coil, 1, 2, 0, Some(Operand::Tag(6))),
            ],
        ))
        .unwrap();

    program
}
