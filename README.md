# OpenLogic Lab

Simulador do **OpenLogic Studio** para estudar, testar e ensinar **linguagens
industriais, automação industrial e lógica de programação** sem precisar de um
CLP físico ou de uma placa ESP32.

> O nome visual da aplicação é **OpenLogic Lab**. A pasta e o crate continuam
> `openlogic-sim`; a edição de Ladder continua no `openlogic-studio`.

## Por que esse projeto existe

Aprender programação industrial fica muito mais fácil quando é possível ver o
efeito de cada linha de lógica na hora. Na automação real, testar um projeto
exige firmware, ligação elétrica, sensores, botoeiras e atuadores; além disso,
um erro pode danificar equipamentos ou exigir um ambiente industrial montado.

O OpenLogic Lab resolve isso criando uma bancada virtual:

- você carrega um programa feito como no OpenLogic Studio;
- o simulador executa essa lógica em ciclo contínuo, como um CLP;
- as variáveis podem ser alteradas em tempo real e os objetos da bancada
  interagem com elas;
- objetos visuais com símbolos normalizados — botoeiras, chaves, disjuntor,
  emergência, lâmpadas, torre luminosa, motor, válvulas, cilindros, bomba,
  tanque, instrumentos e chaves de processo — são ligados às variáveis para
  você observar e provocar o comportamento da lógica.

Assim o foco deixa de ser hardware ou configuração e passa a ser o aprendizado
da lógica: contatos, bobinas, set/reset, comparações, operadores booleanos,
funções, temporização e automação de processos.

## O que dá para fazer

- Executar um programa com controle de **Run** e **Stop**.
- Ver o contador de ciclos de scan rodando em tempo real.
- Acompanhar e alterar variáveis `Bool`, `Int`, `Real` e `Time`.
- Simular entradas e saídas digitais virtuais (GPIO).
- Montar uma bancada visual estilo IHM industrial com **32 símbolos**
  (IEC 60617, ISA 5.1/ISO 14617-6 e ISO 1219-1/ISO 11727).
- Salvar e abrir a bancada em um arquivo `.json` versionado
  (`openlogic-sim-instance`, versão 1).
- Alternar o fundo do canvas entre **Escuro CAD** e **Papel claro**.
- Testar a lógica sem risco e sem equipamento físico, em aulas, estudos e
  depuração de projetos.

## Objetos da bancada

Os objetos ficam na paleta **Itens**, na seção superior do painel lateral
direito (no mesmo estilo do `right_panel` do OpenLogic Studio). A paleta tem
um filtro por norma/aplicação (**Todos**, **Elétrica**, **P&ID**,
**Pneumática**) e miniaturas SVG geradas pela biblioteca `symbols.js`.

Para adicionar um objeto, **arraste-o da grade para o canvas**: um fantasma
com o símbolo acompanha o ponteiro e o ponto de soltura mostra **"Soltar
aqui"**. Ao soltar, o objeto é criado ali, vinculado a uma variável compatível
(normalmente a primeira livre) e selecionado em **Propriedades**.

Os 32 tipos disponíveis (detalhes de norma e semântica em
[`docs/normas.md`](docs/normas.md)):

- **Elétrica (11)**: botão pulsador NA (`button`), pulsador NF (`button_nc`),
  botoeira (`botoeira`), emergência com trava (`emergency_stop`), chave com
  trava (`switch`), disjuntor (`breaker`), sensor de proximidade
  (`proximity_sensor`), sinalizador luminoso (`lamp`), torre luminosa
  (`sinaleira`), motor trifásico (`motor`), potenciômetro (`potentiometer`).
- **P&ID (12)**: válvula on-off (`valve`), bomba centrífuga (`pump`), tanque
  (`tank`), temperatura TI (`thermometer`), totalizador FQ (`counter`),
  indicador PI/FI/LI (`gauge`), manômetro (`manometer`), velocímetro
  (`speedometer`), controlador manual HC (`slider`), estação HC ▲/▼
  (`incrementer`), válvula de controle FV/LV/TV (`control_valve`), chave de
  processo LSH/LSL/PSH/PSL/TSH/TSL (`process_switch`).
- **Pneumática (5)**: válvula direcional 3/2 (`valve_3_2`), 5/2 (`valve_5_2`),
  cilindro de simples ação (`cylinder_sa`), cilindro de dupla ação
  (`cylinder_da`), unidade de conservação FRL (`frl`).
- **Saneamento (4)**: silo com funil (`silo`), bomba de sucção/captação
  (`pump_suction`), bomba de recalque (`pump_discharge`) e bomba de poço
  submersível (`well_pump`).

À esquerda, a área **Variáveis** segue o mesmo estilo do painel: cabeçalho
com contador, campo de filtro por nome, `#id`, tipo, valor ou vínculo, e um
cartão por variável com faixa colorida pelo tipo (`Bool`, `Int`, `Real`,
`Time`), valor atual em pílula e controle inline (checkbox para Bool; campo
numérico + **Aplicar**/Enter para os demais). A digitação em um campo
focado não é sobrescrita pelo poll de 200 ms.

Logo abaixo de Itens fica **Propriedades**: ao clicar em um objeto (ou soltar
um novo item), ela mostra nome, detalhes, variável vinculada (e permite
trocar por outra compatível), designação editável (padrão `LETRAS-LAÇO` ou
`-S1`, `1V1`...), e campos específicos conforme o tipo:

- **Aparência**: rótulo flutuante, texto da botoeira, **unidade/sufixo**
  (`unit`) dos instrumentos de medição, cor, tamanho, grupo e faixa
  Mín./Máx.;
- **Unidade/sufixo** (`unit`): termômetro nasce com `°C`, manômetro/FRL com
  `bar`, indicador/velocímetro com `%`/`rpm`, tanque/silo com `%` e o
  totalizador sem sufixo — todos editáveis para qualquer valor de até 12
  caracteres (ex.: `mca`, `kPa`, `m³`, `°F`);
- **Balão ISA 5.1** (`line_mode`): `field` (sem linha), `panel` (contínua) ou
  `aux` (tracejada);
- **Cor por faixa** (`color_by_range`, `range_color_low`, `range_color_high`):
  opção que faz o indicador analógico interpolar de **Cor Mín.** a
  **Cor Máx.** conforme o valor entre Mín. e Máx. (termômetro, manômetro,
  FRL, indicador, velocímetro, tanque, silo, válvula de controle, slider e
  estação HC);
- **Passo** (`incrementer`), **Curso** (`curso_mm`, `tempo_curso_ms`) dos
  cilindros e **Processo** (`switch_kind`, `setpoint`, `histerese`) da chave de
  processo.

As seções Itens e Propriedades podem ser minimizadas (`—`/`□`), e a altura de
Itens e a largura do painel são ajustáveis arrastando os divisores. Essas
preferências ficam em `localStorage` com prefixo `openlogic-sim.`.

Cada objeto tem símbolo próprio, cor, tamanho, rótulo flutuante, posição
livre e possibilidade de agrupar itens para mover vários juntos. Arrastar o
objeto pelo corpo do SVG ou pelo rótulo move e persiste a posição no
simulador (inclusive após **F5**), sem mudar o valor de processo quando o
arraste começa sobre um controle.

### Interações principais

- **Botões** (`button`, `button_nc`, `botoeira`): pressionar mantém o contato
  atuado enquanto o mouse fica pressionado (`press`/`release`).
- **Emergência** (`emergency_stop`): o clique alterna travar/destravar; soltar
  o mouse não destrava. Travada impõe a variável Bool em `false`.
- **Chaves** (`switch`, `breaker`, `proximity_sensor`, válvulas, bomba,
  cilindros): clique alterna o estado e a variável Bool associada.
- **Cilindros**: a haste (posição `0..1`) avança/retorna por tick conforme o
  comando e o tempo de curso, **inclusive com o CLP em STOP**.
- **Chave de processo**: escreve a saída Bool a partir da variável numérica
  de origem (`source_tag_id`) com setpoint e histerese, sem alterar a variável
  de processo.
- **Indicações** (`lamp`, `sinaleira`, `motor`): apenas leem a variável Bool;
  o motor anima o anel de rotação e mostra `GIRANDO` quando ligado.
- **Numéricos** (`slider`, `incrementer`, `potentiometer`, `frl`): escrevem
  valores limitados a Mín./Máx. (arraste horizontal/vertical, botões ▲/▼ com
  passo configurável).
- **Silo e bombas de saneamento**: o `silo` é uma indicação analógica de nível
  (0..100% ou unidade escolhida) com funil e balão `SL`; `pump_suction`,
  `pump_discharge` e `well_pump` alternam a variável Bool por clique e exibem
  `OPERANDO`/`PARADA`.

O estado de runtime dos objetos (`pressed`, `latched`, `position`,
`switch_out`) vive no simulador, no mesmo ciclo do CLP, e não no navegador:
**F5** mantém a bancada e o estado atual.

> **Escopo:** este projeto é apenas o simulador de objetos. Ainda não há fios
> nem solver de rede elétrica/pneumática/hidráulica, e a edição de Ladder
> permanece no `openlogic-studio`.

## Fundo do canvas

O seletor **Fundo** oferece **Escuro CAD** (`dark`) e **Papel claro**
(`paper`). A escolha é sincronizada com o servidor (`POST /api/view`), por
isso é mantida ao recarregar a página e incluída no arquivo de instância.

## Salvar e abrir a bancada

Os botões **Salvar bancada** e **Abrir bancada** no topo do canvas exportam e
importam um arquivo JSON versionado. O formato é:

```json
{
  "format": "openlogic-sim-instance",
  "version": 1,
  "view": { "background": "dark" },
  "objects": [
    {
      "id": 1,
      "kind": "switch",
      "tag_id": 2,
      "tag_name": "partida",
      "label": "partida",
      "text": "",
      "min": 0.0,
      "max": 100.0,
      "color": "#5aaaff",
      "size": 64.0,
      "x": 120.0,
      "y": 80.0,
      "group": null,
      "designation": "-S1",
      "source_tag_id": null,
      "source_tag_name": "",
      "params": {
        "passo": 1.0,
        "curso_mm": 100.0,
        "tempo_curso_ms": 1000.0,
        "switch_kind": "LSH",
        "setpoint": 80.0,
        "histerese": 5.0,
        "line_mode": "field",
        "unit": "bar",
        "color_by_range": false,
        "range_color_low": "#38bdf8",
        "range_color_high": "#ef4444"
      }
    }
  ],
  "connections": []
}
```

O que o arquivo **guarda**: layout (`x`, `y`, `size`), aparência (`color`,
`label`, `text`, `group`), faixa (`min`, `max`), classificação
(`kind`, `designation`), vínculos por `tag_id` + `tag_name` (e
`source_tag_id` + `source_tag_name` na chave de processo), parâmetros
(inclusive `unit`, `color_by_range`, `range_color_low/high`, curso, passo,
chave de processo e `line_mode`) e `view.background`.

O que o arquivo **não guarda**: o programa Ladder (o simulador carga o
programa separadamente), estado de runtime (`pressed`, `latched`, `position`,
`switch_out`) e fios (por enquanto `connections` é sempre `[]`).

Ao abrir:

- o JSON é validado por completo (`format`, `version`, `view.background`,
  limites de campos, tipos de tag e parâmetros) antes de alterar a bancada;
  um arquivo inválido mostra um erro e mantém a bancada atual;
- os vínculos são reconciliados **pelo nome da variável** (`tag_name`, e
  `source_tag_name`); se o nome não existir no programa carregado, tenta-se o
  `tag_id` antigo;
- o estado de runtime é zerado (objetos `reset_runtime`), inclusive
  emergência destravada e cilindros recolhidos.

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

A faixa entre 25 °C e 30 °C funciona como histerese: evita que o aquecedor ou
o resfriador fiquem ligando e desligando a todo instante em torno de um único
ponto. Para testar na dashboard, adicione um **Termômetro** (`thermometer`)
vinculado a `temperatura`, **Sinaleiras** para `aquecedor`, `resfriador` e os
alarmes, e use um **Slider** (`slider`) ou **Potenciômetro**
(`potentiometer`) para variar a temperatura durante o **Run**. A
**Chave de processo** (`process_switch`) também pode substituir a comparação
com histerese no próprio objeto, lendo `temperatura` e escrevendo uma Bool.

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

1. arrastar objetos da seção **Itens** do painel direito para o canvas e
   ajustar a variável, designação e parâmetros em **Propriedades**;
2. interagir com os objetos (pressionar, alternar, arrastar) e com as
   variáveis;
3. acompanhar o resultado da lógica e o número de scans em tempo real;
4. escolher o fundo, salvar/abrir a bancada e recarregar sem perder o layout.

Para iniciar já rodando, adicione `--run`:

```bash
cargo run --offline -- programs/demo.rs --run
cargo run --offline -- programs/partida_motor.rs --run
cargo run --offline -- programs/tanque.rs --run
cargo run --offline -- programs/intertravamento_booleanos.rs --run
cargo run --offline -- programs/controle_temperatura.rs --run
```

Opções de linha de comando:

- `--program <arquivo.rs>` (ou o arquivo como primeiro argumento);
- `--addr <host:port>` — protocolo do IDE/firmware (padrão `127.0.0.1:7777`,
  ou `OPENLOGIC_SIM_ADDR`);
- `--http <host:port>` — dashboard HTTP (padrão `127.0.0.1:8080`, ou
  `OPENLOGIC_SIM_HTTP`);
- `--tick-ms <ms>` — período do loop de scan (padrão `10`);
- `--run` — já inicia em Run (padrão: STOP).

Consulte também `cargo run --offline -- --help`.

## API HTTP da bancada

Além da dashboard (`/`), o servidor expõe:

| Método e rota | Função |
|---|---|
| `GET /symbols.js` | Biblioteca SVG dos 32 símbolos (`OpenLogicSymbols.META/create/thumbnail/splitDesignation`) |
| `GET /api/state` | Snapshot: `running`, `scan`, `tags`, `objects` (com runtime), `view.background` |
| `POST /api/run` / `POST /api/stop` | Liga/desliga o scan do Ladder |
| `POST /api/set?id=&kind=&value=` | Escreve uma variável |
| `GET /api/catalog` | Catálogo dos 32 tipos (`kind`, `label`, `norm_group`, `bool`, `designation`, portas...) |
| `GET /api/objects` | Lista os objetos com estado vivo |
| `POST /api/objects` | Cria objeto (`kind`, `tag`, `x`, `y`, `size`, `color`, `designation`, parâmetros...) |
| `POST /api/objects/update` (ou `PATCH /api/objects`) | Atualiza objeto por `id` |
| `DELETE /api/objects?id=` (ou `POST /api/objects/delete`) | Remove objeto |
| `POST /api/objects/action?id=&action=&value=` | Ações: `press`, `release`, `toggle`, `unlock`, `step`, `adjust`, `set_value`, `set_bool` |
| `POST\|PUT /api/view` | Define `{"background":"dark"\|"paper"}` (leitura vem em `/api/state` → `view.background`) |
| `GET /api/instance` | Exporta a instância (`openlogic-sim-instance` v1) |
| `POST /api/instance` | Importa e valida a instância |

As respostas de criação/edição/ação retornam o snapshot completo de
`/api/state` (ou `{"error": "..."}` com HTTP 400 em entrada inválida). O corpo
JSON aceita até 2 MB.

## Testes

```bash
cargo test --offline
```

A suíte cobre:

- 7 testes de `tests/simulator.rs` (protocolo TCP, load IR, bench CRUD,
  scan/IO virtual, loader e exemplos);
- 8 testes de `tests/bench_runtime.rs` (GPIO virtual e bobina no mesmo scan,
  botão NF, emergência com trava, cilindros em STOP, chave de processo com
  histerese, JSON de instância sem runtime, validação de parâmetros/ações,
  reconciliação por nome);
- 3 testes unitários do módulo (`http`, etc.).

Contratos do JSON de instância e documentação das normas em
[`docs/normas.md`](docs/normas.md).

## Licença

Uso **não comercial, apenas educativo**. Veja [`LICENSE`](LICENSE).
