use openlogic_core::model::{
    Element, LadderElementKind, Operand, Program, Rung, Tag, TargetSetup, Value,
};

/// Exemplo do OpenLogic Lab: Trânsito e automação viária.
/// Instância: `examples/lab/processo_transito.json`
pub fn program() -> Program {
    let mut program = Program::with_target(TargetSetup::default());

    for tag in [
        Tag::new(1, "semaforo_verde", Value::Bool(false)),
        Tag::new(2, "semaforo_amarelo", Value::Bool(false)),
        Tag::new(3, "semaforo_vermelho", Value::Bool(true)),
        Tag::new(4, "cancela", Value::Bool(false)),
        Tag::new(5, "laco_veiculo", Value::Bool(false)),
    ] {
        program.add_tag(tag).unwrap();
    }

    program
        .add_rung(Rung::with_elements(
            1,
            vec![
                Element::new(LadderElementKind::NormalOpen, 1, 1, 0, Some(Operand::Tag(5))),
                Element::new(LadderElementKind::Coil, 1, 2, 0, Some(Operand::Tag(4))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            2,
            vec![
                Element::new(LadderElementKind::NormalOpen, 2, 1, 0, Some(Operand::Tag(4))),
                Element::new(LadderElementKind::Coil, 2, 2, 0, Some(Operand::Tag(1))),
            ],
        ))
        .unwrap();

    program
        .add_rung(Rung::with_elements(
            3,
            vec![
                Element::new(LadderElementKind::NormalClosed, 3, 1, 0, Some(Operand::Tag(4))),
                Element::new(LadderElementKind::Coil, 3, 2, 0, Some(Operand::Tag(3))),
            ],
        ))
        .unwrap();

    program
}
