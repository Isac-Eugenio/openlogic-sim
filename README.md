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
- Montar uma bancada visual estilo IHM industrial com **63 símbolos**
  (IEC 60617, ISA 5.1/ISO 14617-6 e ISO 1219-1/ISO 11727).
- Salvar e abrir a bancada em um arquivo `.json` versionado
  (`openlogic-sim-instance`, versão 1).
- Alternar o fundo do canvas entre **Cinza (padrão)**, **Escuro CAD** e **Papel claro**.
- Montar **fluxogramas** ligando itens com linhas (com preview e seta de fluxo)
  e usar a **área de desenho** para retângulos, círculos/elipses e textos.
- Configurar o **semáforo** com três variáveis Bool independentes
  (verde, amarelo e vermelho).
- Abrir **exemplos prontos** pela galeria **Exemplos** do Lab: 4 processos
  (silo, saneamento, produção e trânsito) e 8 circuitos (elétricos,
  pneumáticos e hidráulicos), cada um com sua bancada e programa Ladder de
  apoio carregados automaticamente.
- Testar a lógica sem risco e sem equipamento físico, em aulas, estudos e
  depuração de projetos.

## Objetos da bancada

Os objetos ficam na paleta **Itens**, na seção superior do painel lateral
direito (no mesmo estilo do `right_panel` do OpenLogic Studio). A paleta tem
filtro em dois níveis: **categoria** (**Todos**, **Elétrica**, **Pneumática**,
**Hidráulica**, **Processos**) e, dentro de Processos, **processo**
(**Instrumentação**, **Silo**, **Saneamento**, **Produção**, **Trânsito**),
além de miniaturas SVG geradas pela biblioteca `symbols.js`.

Para adicionar um objeto, **arraste-o da grade para o canvas**: um fantasma
com o símbolo acompanha o ponteiro e o ponto de soltura mostra **"Soltar
aqui"**. Ao soltar, o objeto é criado ali, vinculado a uma variável compatível
(normalmente a primeira livre) e selecionado em **Propriedades**.

Os 63 tipos disponíveis (detalhes de norma e semântica em
[`docs/normas.md`](docs/normas.md)):

- **Elétrica (19)** — comandos, acionamentos e sinalização (IEC 60617):
  botão pulsador NA (`button`), pulsador NF (`button_nc`), botoeira
  (`botoeira`), emergência com trava (`emergency_stop`), chave com trava
  (`switch`), disjuntor (`breaker`), sensor de proximidade
  (`proximity_sensor`), chave fim de curso (`limit_switch`), pressostato
  (`pressure_switch`), bobina/contator (`coil`), motor trifásico (`motor`),
  motor CC (`motor_dc`), servo motor (`servo_motor`), ventilador/exaustor
  (`fan`), potenciômetro (`potentiometer`), sinalizador luminoso (`lamp`),
  torre luminosa (`sinaleira`), torre luminosa tripla (`sinaleira_3`) e
  sinaleiro sonoro/buzina (`buzzer`).
- **Pneumática (9)** — ISO 1219-1: compressor de ar (`compressor`),
  reservatório de ar (`air_receiver`), unidade FRL (`frl`), gerador de
  vácuo/ejetor (`vacuum_generator`), válvula direcional 3/2 (`valve_3_2`),
  5/2 (`valve_5_2`), válvula de fluxo unidirecional (`flow_control_valve`),
  cilindro de simples ação (`cylinder_sa`) e de dupla ação (`cylinder_da`).
- **Hidráulica (7)** — ISO 1219-1: bomba hidráulica (`hyd_pump`), motor
  hidráulico (`hyd_motor`), cilindro hidráulico de dupla ação
  (`hyd_cylinder`), válvula direcional 4/3 vias (`hyd_valve_4_3`), válvula de
  alívio (`hyd_relief_valve`), acumulador hidráulico (`hyd_accumulator`) e
  filtro hidráulico (`hyd_filter`).
- **Processos (28)** — organizados por processo:
  - **Instrumentação & P&ID (12)**: válvula on-off (`valve`), bomba
    centrífuga (`pump`), tanque (`tank`), temperatura TI (`thermometer`),
    totalizador FQ (`counter`), indicador PI/FI/LI (`gauge`), manômetro
    (`manometer`), velocímetro (`speedometer`), controlador manual HC
    (`slider`), estação HC ▲/▼ (`incrementer`), válvula de controle FV/LV/TV
    (`control_valve`) e chave de processo LSH/LSL/PSH/PSL/TSH/TSL
    (`process_switch`);
  - **Silo (4)**: silo com funil (`silo`), elevador de caçambas
    (`bucket_elevator`), rosca transportadora (`screw_conveyor`) e válvula
    rotativa/eclusa (`rotary_valve`);
  - **Saneamento (6)**: bomba de sucção/captação (`pump_suction`), bomba de
    recalque (`pump_discharge`), bomba de poço submersível (`well_pump`),
    gradeamento/peneira (`screen`), soprador/aerador (`blower`) e
    decantador/sedimentador (`clarifier`);
  - **Produção (3)**: misturador/agitador (`mixer`), esteira transportadora
    (`conveyor`) e envasadora/dosadora (`filling_machine`);
  - **Trânsito & Automação (3)**: semáforo veicular (`traffic_light`, com verde/amarelo/vermelho em três variáveis Bool), cancela
    automática (`barrier`) e detector de laço indutivo (`loop_detector`).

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
  `bar`, indicador/velocímetro com `%`/`rpm`, tanque/silo com `%`, reservatório
  de ar e acumulador hidráulico com `bar`, filtro hidráulico e decantador com
  `%` e o totalizador sem sufixo — todos editáveis para qualquer valor de até
  12 caracteres (ex.: `mca`, `kPa`, `m³`, `°F`);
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
Itens e a largura do painel são ajustáveis arrastando os divisores. Filtros,
fundo, largura/altura e visibilidade ficam em `localStorage` com prefixo
`openlogic-sim.` (`categoryFilter`, `processFilter`, `background` etc.).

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
- **Silo, saneamento, produção e trânsito**: o `silo` é uma indicação analógica
  de nível (0..100% ou unidade escolhida) com funil e balão `SL`; bombas,
  elevador de caçambas, rosca, eclusa, gradeamento, soprador, misturador,
  esteira, envasadora, semáforo, cancela e laço indutivo alternam a variável
  Bool por clique e exibem estado/legenda no próprio símbolo.
- **Hidráulica**: bomba, motor, válvula 4/3, válvula de alívio e cilindro
  alternam Bool por clique (o cilindro hidráulico tem curso animado por
  `tempo_curso_ms`, inclusive em STOP); acumulador e filtro são indicações
  analógicas com unidade e cor por faixa; o filtro mostra saturação em `%`.
- **Elétrica**: bobina/contator, motores (CA, CC e servo), ventilador, torre
  tripla e buzina alternam Bool; chave fim de curso e pressostato são entradas
  de contato (com `switch_out` sincronizado e pré-scan como as demais chaves).
  As designações de todos os objetos — inclusive válvulas — são editáveis em
  **Propriedades**.

O estado de runtime dos objetos (`pressed`, `latched`, `position`,
`switch_out`) vive no simulador, no mesmo ciclo do CLP, e não no navegador:
**F5** mantém a bancada e o estado atual.

> **Escopo:** este projeto é apenas o simulador de objetos. Ainda não há fios
> nem solver de rede elétrica/pneumática/hidráulica, e a edição de Ladder
> permanece no `openlogic-studio`.

## Fluxograma e área de desenho

Na barra da bancada ficam as ferramentas **⇄ Conectar** e **Desenho**.

### Conexões (linhas de fluxograma)

- Clique em **⇄ Conectar** (ou no botão **⇄** de um item) e depois clique no
  item de origem e no item de destino: a linha é criada vinda da saída do
  primeiro para a entrada do segundo, com pré-visualização tracejada e seta.
- O modo conectar permanece ativo para criar várias linhas; **Esc** cancela a
  origem e um segundo **Esc** (ou o botão) sai do modo.
- O tipo da linha é escolhido automaticamente pela categoria dos itens:
  `electrical` (âmbar), `pneumatic` (azul), `hydraulic` (laranja),
  `process` (verde) ou `link` (cinza) quando as categorias são diferentes.
- As linhas são **ortogonais**, acompanham o item ao arrastar, e não ligam um
  item a ele mesmo nem duplicam o mesmo par.
- Clique em uma linha para selecioná-la; use o botão **×** no meio da linha ou
  **Delete** para removê-la. Remover um objeto também remove as linhas ligadas
  a ele.
- As conexões são salvas no `.json` da bancada (`connections`).

### Desenho (retângulos, círculos e textos)

- **▭ Retângulo** e **◯ Círculo**: arraste no canvas para definir a área; um
  clique simples cria a forma no tamanho padrão.
- **T Texto**: clique no canvas para inserir um rótulo e edite o conteúdo em
  **Propriedades**.
- Formas e textos podem ser arrastados para reposicionar e selecionados por
  clique. O inspetor de desenho permite alterar texto, largura/altura, fonte,
  cor, preencher/fundo e espessura do traço.
- Remova com **Delete** ou pelo botão **Remover**; **Esc** cancela a ferramenta
  ativa. Os desenhos ficam atrás dos objetos e das linhas e são salvos em
  `annotations` no `.json`.

### Semáforo com três variáveis

O `traffic_light` tem três vínculos Bool em **Propriedades**: **Verde**
(`tag_id`/`tag_name`), **Amarelo** (`tag2_id`/`tag2_name`) e **Vermelho**
(`tag3_id`/`tag3_name`). Cada lâmpada acende conforme sua variável
(`LIVRE`, `ATENÇÃO`, `PARE` ou `APAGADO`). Se apenas a variável principal
estiver definida, o comportamento antigo é mantido: `true` acende o verde e
`false` o vermelho. Ao criar um semáforo pela paleta, o Lab reserva
automaticamente três variáveis Bool livres.

## Fundo do canvas

O seletor **Fundo** oferece **Cinza** (`gray`, padrão), **Escuro CAD** (`dark`)
e **Papel claro** (`paper`). A escolha é sincronizada com o servidor
(`POST /api/view`), por isso é mantida ao recarregar a página e incluída no
arquivo de instância (`view.background`).

## Salvar e abrir a bancada

Os botões **Salvar bancada** e **Abrir bancada** no topo do canvas exportam e
importam um arquivo JSON versionado. O formato é:

```json
{
  "format": "openlogic-sim-instance",
  "version": 1,
  "view": { "background": "gray" },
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
  "connections": [
    {
      "id": 1,
      "from": { "object": 1, "port": "" },
      "to": { "object": 2, "port": "" },
      "kind": "electrical",
      "label": ""
    }
  ],
  "annotations": [
    {
      "id": 1,
      "kind": "rect",
      "x": 40.0, "y": 40.0, "w": 160.0, "h": 90.0,
      "text": "", "color": "#5aaaff", "fill": "none",
      "stroke_width": 2.0, "font_size": 16.0
    }
  ]
}
```

O que o arquivo **guarda**: layout (`x`, `y`, `size`), aparência (`color`,
`label`, `text`, `group`), faixa (`min`, `max`), classificação
(`kind`, `designation`), vínculos por `tag_id` + `tag_name` (e
`source_tag_id` + `source_tag_name` na chave de processo; `tag2_*`/`tag3_*` no
semáforo), parâmetros (inclusive `unit`, `color_by_range`,
`range_color_low/high`, curso, passo, chave de processo e `line_mode`),
conexões (`connections`), desenhos (`annotations`) e `view.background`.

O que o arquivo **não guarda**: o programa Ladder (o simulador carrega o
programa separadamente) nem estado de runtime (`pressed`, `latched`,
`position`, `switch_out`).

Ao abrir:

- o JSON é validado por completo (`format`, `version`, `view.background`,
  limites de campos, tipos de tag e parâmetros) antes de alterar a bancada;
  um arquivo inválido mostra um erro e mantém a bancada atual;
- os vínculos são reconciliados **pelo nome da variável** (`tag_name`,
  `source_tag_name`, `tag2_name`, `tag3_name`); se o nome não existir no
  programa carregado, tenta-se o `tag_id` antigo;
- conexões e desenhos são validados antes de substituir a bancada; referências
  a objetos inexistentes ou tipos inválidos rejeitam a importação inteira;
- o estado de runtime é zerado (objetos `reset_runtime`), inclusive
  emergência destravada e cilindros recolhidos.

## Galeria de exemplos do Lab

O botão **Exemplos** na barra da bancada abre uma galeria com **12 exemplos
prontos** agrupados por categoria. Ao escolher um exemplo, o Lab:

1. compila e carrega o **programa Ladder de apoio** do exemplo (cacheado em
   memória; não é preciso reiniciar o Lab nem passar `--program`);
2. importa a **instância** correspondente (objetos, conexões, desenhos, fundo
   e parâmetros);
3. mostra um aviso com o nome do exemplo — clique em **Run** para executar a
   lógica.

Os arquivos ficam em `examples/lab/<id>.json` (instâncias) e
`programs/exemplos/<id>.rs` (programas), ambos embutidos no binário; o
manifesto é `examples/lab/index.json`. Também é possível iniciar o Lab
diretamente com um deles, por exemplo:

```bash
cargo run --offline -- programs/exemplos/processo_silo_dosagem.rs
```

| Categoria | Exemplo | Conteúdo |
|---|---|---|
| Processos | `processo_silo_dosagem` | Silo com nível analógico, eclusa rotativa, rosca transportadora, elevador de caçambas e alarme de nível baixo. |
| Processos | `processo_saneamento` | Bomba de poço, gradeamento, decantador com nível de lodo, soprador/aerador e bomba de recalque. |
| Processos | `processo_producao` | Tanque de mistura, misturador, esteira transportadora, envasadora e luz de produção. |
| Processos | `processo_transito` | Semáforo com três variáveis Bool, cancela automática e detector de laço indutivo. |
| Elétricos | `circuito_eletrico_partida_motor` | Partida direta com selo, emergência, parada NF, disjuntor, contator, motor, exaustor e luz de marcha. |
| Elétricos | `circuito_eletrico_reversao` | Botoeiras frente/reverso, contatores intertravados, lâmpadas de marcha e motor (acionado por ramo paralelo dos contatores). |
| Elétricos | `circuito_eletrico_sinalizacao` | Chave, fim de curso, pressostato, luz de painel, buzina, torre luminosa e torre tripla. |
| Pneumáticos | `circuito_pneumatico_cilindro_simples` | Compressor, reservatório, FRL, regulador de fluxo, válvula 3/2 e cilindro de simples ação. |
| Pneumáticos | `circuito_pneumatico_cilindro_dupla` | Preparação de ar, válvula 5/2 (portas ISO 11727) e cilindro de dupla ação. |
| Pneumáticos | `circuito_pneumatico_vacuo` | Preparação de ar, regulador, válvula 3/2, gerador de vácuo venturi e manômetro. |
| Hidráulicos | `circuito_hidraulico_central` | Bomba, filtro, acumulador, alívio, válvula 4/3, cilindro, motor hidráulico e reservatório. |
| Hidráulicos | `circuito_hidraulico_prensa` | Bomba, filtro, acumulador, alívio, válvula 4/3, cilindro da prensa e luz de pressão atingida. |

Os exemplos usam o mesmo formato `openlogic-sim-instance` v1 e ficam prontos
para, no futuro, serem reunidos aos programas no OpenLogic Studio.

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
| `programs/logica_paralela.rs` | Ramo paralelo no Ladder: `(partida_local OR partida_remota) AND emergencia_ok` usando OR estrutural (`row` + OR sem operandos). | `cargo run --offline -- programs/logica_paralela.rs` |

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
| `GET /symbols.js` | Biblioteca SVG dos 63 símbolos (`OpenLogicSymbols.META/create/thumbnail/splitDesignation`) |
| `GET /api/examples` | Manifesto JSON dos exemplos prontos (`id`, `title`, `category`, `description`, `program`) |
| `GET /api/examples/get?id=` | JSON da instância de um exemplo |
| `POST /api/examples/open?id=` | Compila/carrega o programa do exemplo e importa a instância na bancada |
| `GET /api/state` | Snapshot: `running`, `scan`, `tags`, `objects` (com runtime), `connections`, `annotations`, `view.background` |
| `POST /api/run` / `POST /api/stop` | Liga/desliga o scan do Ladder |
| `POST /api/set?id=&kind=&value=` | Escreve uma variável |
| `GET /api/catalog` | Catálogo dos 63 tipos (`kind`, `label`, `category`, `process`, `norm_group`, `bool`, `designation`, portas...) |
| `GET /api/objects` | Lista os objetos com estado vivo |
| `POST /api/objects` | Cria objeto (`kind`, `tag`, `x`, `y`, `size`, `color`, `designation`, parâmetros...) |
| `POST /api/objects/update` (ou `PATCH /api/objects`) | Atualiza objeto por `id` |
| `DELETE /api/objects?id=` (ou `POST /api/objects/delete`) | Remove objeto |
| `POST /api/objects/action?id=&action=&value=` | Ações: `press`, `release`, `toggle`, `unlock`, `step`, `adjust`, `set_value`, `set_bool` |
| `POST\|PUT /api/view` | Define `{"background":"gray"\|"dark"\|"paper"}` (leitura vem em `/api/state` → `view.background`) |
| `GET` / `POST` / `DELETE /api/connections` | Lista, cria (`from_object`, `to_object`, `kind`: `auto`/domínio) ou remove (`id`) conexões |
| `GET` / `POST` / `PATCH` / `DELETE /api/annotations` | Lista, cria, atualiza (`/api/annotations/update` ou `PATCH`) ou remove (`id`) desenhos (`kind`: `rect`, `ellipse`, `text`) |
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
- 1 teste de `tests/examples_lab.rs` (os 12 programas de apoio compilam dentro
  do limite de IR);
- 5 testes unitários do módulo (`http`, incluindo conexões, desenhos, semáforo
  com três variáveis e importação de todos os exemplos).

Contratos do JSON de instância e documentação das normas em
[`docs/normas.md`](docs/normas.md).

## Licença

Uso **não comercial, apenas educativo**. Veja [`LICENSE`](LICENSE).
