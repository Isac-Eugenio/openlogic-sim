use openlogic_core::compile::compile;

mod ex_processo_silo_dosagem {
    include!("../programs/exemplos/processo_silo_dosagem.rs");
}

mod ex_processo_saneamento {
    include!("../programs/exemplos/processo_saneamento.rs");
}

mod ex_processo_producao {
    include!("../programs/exemplos/processo_producao.rs");
}

mod ex_processo_transito {
    include!("../programs/exemplos/processo_transito.rs");
}

mod ex_circuito_eletrico_partida_motor {
    include!("../programs/exemplos/circuito_eletrico_partida_motor.rs");
}

mod ex_circuito_eletrico_reversao {
    include!("../programs/exemplos/circuito_eletrico_reversao.rs");
}

mod ex_circuito_eletrico_sinalizacao {
    include!("../programs/exemplos/circuito_eletrico_sinalizacao.rs");
}

mod ex_circuito_pneumatico_cilindro_simples {
    include!("../programs/exemplos/circuito_pneumatico_cilindro_simples.rs");
}

mod ex_circuito_pneumatico_cilindro_dupla {
    include!("../programs/exemplos/circuito_pneumatico_cilindro_dupla.rs");
}

mod ex_circuito_pneumatico_vacuo {
    include!("../programs/exemplos/circuito_pneumatico_vacuo.rs");
}

mod ex_circuito_hidraulico_central {
    include!("../programs/exemplos/circuito_hidraulico_central.rs");
}

mod ex_circuito_hidraulico_prensa {
    include!("../programs/exemplos/circuito_hidraulico_prensa.rs");
}

#[test]
fn all_lab_example_programs_compile_within_ir_limit() {
    for (name, program) in [
        ("processo_silo_dosagem", ex_processo_silo_dosagem::program()),
        ("processo_saneamento", ex_processo_saneamento::program()),
        ("processo_producao", ex_processo_producao::program()),
        ("processo_transito", ex_processo_transito::program()),
        ("circuito_eletrico_partida_motor", ex_circuito_eletrico_partida_motor::program()),
        ("circuito_eletrico_reversao", ex_circuito_eletrico_reversao::program()),
        ("circuito_eletrico_sinalizacao", ex_circuito_eletrico_sinalizacao::program()),
        ("circuito_pneumatico_cilindro_simples", ex_circuito_pneumatico_cilindro_simples::program()),
        ("circuito_pneumatico_cilindro_dupla", ex_circuito_pneumatico_cilindro_dupla::program()),
        ("circuito_pneumatico_vacuo", ex_circuito_pneumatico_vacuo::program()),
        ("circuito_hidraulico_central", ex_circuito_hidraulico_central::program()),
        ("circuito_hidraulico_prensa", ex_circuito_hidraulico_prensa::program()),
    ] {
        let ir = compile(&program).unwrap_or_else(|err| panic!("{name}: {err:?}"));
        assert!(!ir.tags.is_empty(), "{name} sem tags");
        assert!(!ir.rungs.is_empty(), "{name} sem rungs");
    }
}
