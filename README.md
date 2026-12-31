# OpenLogic Sim

Simulador do **OpenLogic Studio** para estudar, testar e ensinar **linguagens
industriais, automação industrial e lógica de programação** sem precisar de um
CLP físico ou de uma placa ESP32.

## Por que esse projeto existe

Aprender programação industrial fica muito mais fácil quando é possível ver o
efeito de cada linha de lógica na hora. Na automação real, testar um projeto
exige firmware, ligação elétrica, sensores, botoeiras e atuadores; além disso,
um erro pode danificar equipamentos ou exigir um ambiente industrial montado.

O OpenLogic Sim resolve isso criando uma bancada virtual:

- você escreve a lógica do programa como faria no OpenLogic Studio;
- o simulador executa essa lógica em ciclo contínuo, como um CLP;
- as variáveis podem ser alteradas em tempo real pela dashboard;
- objetos visuais como botoeiras, sinaleiras, lâmpadas, tanques, motores,
  válvulas, termômetros e velocímetros são ligados às variáveis para você
  observar e provocar o comportamento da lógica.

Assim o foco deixa de ser hardware ou configuração e passa a ser o aprendizado
da lógica: contatos, bobinas, set/reset, comparações, operadores booleanos,
funções, temporização e automação de processos.

## O que dá para fazer

- Executar um programa passo a passo com controle de **Run** e **Stop**.
- Ver o contador de ciclos de scan rodando em tempo real.
- Acompanhar todas as variáveis do programa em uma área dedicada.
- Alterar variáveis `Bool`, `Int`, `Real` e `Time` durante a execução.
- Simular entradas e saídas digitais virtuais (GPIO).
- Montar uma bancada visual no estilo de uma IHM industrial.
- Testar a lógica sem risco e sem equipamento físico.
- Usar o simulador em aulas, estudos, experimentos e depuração de projetos.

## Objetos da bancada

Os objetos ficam na paleta **Itens**, na seção superior do painel lateral
direito (no mesmo estilo do `right_panel` do OpenLogic Studio). Para adicionar
um objeto na área **Dashboard**, basta **arrastar o item da grade para o canvas**
e soltá-lo onde quiser: ele já é criado no ponto solto e vinculado a uma variável
compatível do programa (Bool para botões/lâmpadas/atuadores, numérica para
medidores/controles).

A paleta reúne, com ícone e nome:

- **Botões e chaves**: botão pulsador, botoeira e chave;
- **Indicadores e atuadores**: lâmpada, sinaleira, motor demonstrativo e válvula;
- **Valores e medição**: contador, régua/barra, slider, velocímetro,
  potenciômetro, tanque, termômetro e incrementador (+/−).

Logo abaixo de Itens fica a seção **Propriedades**: ao clicar em um objeto do
canvas (ou soltar um novo item), ela mostra o nome, detalhes, variável vinculada
(e permite trocá-la por outra compatível) e aparência (rótulo, texto do botão,
cor, tamanho, grupo e faixa mín./máx.), além de aplicar ou remover o objeto. As
seções Itens e Propriedades podem ser minimizadas (`—`/`□`), e a altura de Itens
e a largura do painel são ajustáveis arrastando os divisores.

Cada objeto tem símbolo próprio, cor, tamanho, rótulo flutuante, posição livre
e possibilidade de agrupar itens para mover vários juntos.

## Exemplos incluídos

Cada arquivo em `programs/` é um programa de estudo pronto para abrir no
simulador. Um programa é um arquivo `.rs`, em qualquer caminho, que expõe:

```rust
pub fn program() -> openlogic_core::model::Program
```

Use os arquivos abaixo como referência para criar seus próprios exemplos:

| Exemplo | O que demonstra | Comando para executar |
|---|---|---|
| `programs/demo.rs` | Visão geral: botão acionando bomba, Equal/NotEqual, função `detector_dez` com parâmetro/local/retorno e operador OR. | `cargo run --offline -- programs/demo.rs` |
| `programs/partida_motor.rs` | Partida de motor com selo (SET/RESET), intertravamento por emergência e sinaleira do motor. | `cargo run --offline -- programs/partida_motor.rs` |
| `programs/tanque.rs` | Controle de nível de tanque com sensores de mínimo/máximo, bomba com selo, sinaleira e alarme de transbordo. | `cargo run --offline -- programs/tanque.rs` |
| `programs/intertravamento_booleanos.rs` | Intertravamento de segurança usando AND e NAND com múltiplas entradas (porta, emergência e sensor de presença). | `cargo run --offline -- programs/intertravamento_booleanos.rs` |
| `programs/controle_temperatura.rs` | Lógica analógica com comparações `GT`/`GE`/`LT`/`LE`: controle de temperatura com histerese para aquecedor e resfriador, além de alarmes alto/baixo. | `cargo run --offline -- programs/controle_temperatura.rs` |

### Sobre o exemplo de controle de temperatura

O arquivo `programs/controle_temperatura.rs` mostra como trabalhar com uma
grandeza analógica (`temperatura`, do tipo `Real`) em vez de apenas sinais
booleanos. Ele usa os comparadores ordenados do ladder:

- `GreaterEqual` (`temperatura >= 30.0`) liga o resfriador com `SET`;
- `LessEqual` (`temperatura <= 25.0`) desliga o resfriador com `RESET`;
- `LessEqual` (`temperatura <= 20.0`) liga o aquecedor com `SET`;
- `GreaterEqual` (`temperatura >= 25.0`) desliga o aquecedor com `RESET`;
- `Greater` (`temperatura > 35.0`) e `Less` (`temperatura < 15.0`) acionam os
  alarmes alto e baixo.

A faixa entre 25 °C e 30 °C funciona como histerese: evitar que o aquecedor ou
o resfriador fiquem ligando e desligando a todo instante em torno de um único
ponto. Para testar na dashboard, adicione um **Termômetro** vinculado a
`temperatura`, **Sinaleiras** para `aquecedor`, `resfriador` e os alarmes, e
use um **Slider**, **Potenciômetro** ou **Incrementador** para variar a
temperatura durante o `Run`.

## Como executar

Escolha um dos exemplos e execute:

```bash
cargo run --offline -- programs/demo.rs
```

Depois abra no navegador:

```text
http://127.0.0.1:8080
```

O simulador inicia em **STOP**. Clique em **Run** para começar o ciclo de scan.
Na dashboard você pode:

1. arrastar objetos da seção **Itens** do painel direito para a dashboard e
   ajustar a variável em **Propriedades** (por exemplo, uma lâmpada em `bomba`,
   um botão em `botao` ou um termômetro em `temperatura`);
2. interagir com os objetos e com as variáveis;
3. acompanhar o resultado da lógica e o número de scans em tempo real.

Para iniciar já rodando, adicione `--run`:

```bash
cargo run --offline -- programs/demo.rs --run
cargo run --offline -- programs/partida_motor.rs --run
cargo run --offline -- programs/tanque.rs --run
cargo run --offline -- programs/intertravamento_booleanos.rs --run
cargo run --offline -- programs/controle_temperatura.rs --run
```

Outras opções podem ser consultadas com:

```bash
cargo run --offline -- --help
```

## Licença

Uso **não comercial, apenas educativo**. Veja [`LICENSE`](LICENSE).
