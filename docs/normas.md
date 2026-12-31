# Símbolos e normas — OpenLogic Lab

Este documento descreve os **32 símbolos** da bancada do OpenLogic Lab, as
convenções normativas usadas apenas para fins **didáticos** e a semântica de
operação de cada família.

> **Aviso importante:** os desenhos são representações esquemáticas
> simplificadas para ensino e simulação. Eles **não constituem certificação,
> laudo, projeto elétrico/pneumático executável nem reprodução integral de
> norma**. Para projetos reais, consulte sempre as edições vigentes das normas
> e um profissional habilitado. Nenhum texto das normas é reproduzido aqui.

## Referências normativas adotadas

| Família | Referências | Uso no Lab |
|---|---|---|
| Elétrica / comando | IEC 60617 (símbolos gráficos), ISO 13850 (parada de emergência) | Contatos, botões, chaves, proteção, sinalização e acionamentos |
| Instrumentação e P&ID | ISA 5.1 / ANSI/ISA-5.1 (símbolos e identificação de instrumentos), ISO 14617-6 | Balões de instrumento, válvulas, bomba, tanque e chaves de processo |
| Pneumática | ISO 1219-1 (símbolos gráficos), ISO 11727 (codificação de portas de válvulas) | Válvulas direcionais, cilindros e preparação de ar |
| Saneamento | ISO 14617-6 (símbolos de equipamentos e P&ID) e convenções usuais do setor | Silo com funil, bombas de sucção/captação, recalque e poço submersível |

## Grupos da paleta e filtro por norma

A paleta **Itens** agrupa os 32 tipos por aplicação e o seletor de filtro
(`Todos`, `Elétrica`, `P&ID`, `Pneumática`, `Saneamento`) exibe apenas os símbolos do grupo
escolhido, sem reconstruir a grade. O filtro é lembrado em
`localStorage` (`openlogic-sim.normFilter`).

| Grupo | Tipos |
|---|---|
| Elétrica (11) | `button`, `button_nc`, `botoeira`, `emergency_stop`, `switch`, `breaker`, `proximity_sensor`, `lamp`, `sinaleira`, `motor`, `potentiometer` |
| P&ID (12) | `valve`, `pump`, `tank`, `thermometer`, `counter`, `gauge`, `manometer`, `speedometer`, `slider`, `incrementer`, `control_valve`, `process_switch` |
| Pneumática (5) | `valve_3_2`, `valve_5_2`, `cylinder_sa`, `cylinder_da`, `frl` |
| Saneamento (4) | `silo`, `pump_suction`, `pump_discharge`, `well_pump` |

## Catálogo dos 32 símbolos

Legenda de parâmetros editáveis em **Propriedades**:

- **Faixa** — `min`/`max` (visualização e limite de comandos numéricos);
- **Balão** — `line_mode` e edição de `designation` (balão ISA 5.1);
- **Passo** — `passo` da estação de comando (`incrementer`);
- **Curso** — `curso_mm` e `tempo_curso_ms` (cilindros);
- **Processo** — `switch_kind`, `setpoint` e `histerese` (`process_switch`);
- **Texto** — texto exibido no corpo da botoeira;
- **Unidade** — `unit`: sufixo livre (até 12 caracteres) exibido junto ao valor, como
  `°C`, `bar`, `mca`, `kPa`, `m³`, `%`, `rpm`;
- **Cor por faixa** — `color_by_range`, `range_color_low` e `range_color_high`:
  o indicador interpola a cor conforme o valor dentro de `min..max`.

| # | Tipo (`kind`) | Rótulo | Norma de referência | Grupo | Designação padrão | Parâmetros |
|---|---|---|---|---|---|---|
| 1 | `button` | Botão pulsador NA | IEC 60617 | Elétrica | `-S1` | — |
| 2 | `switch` | Chave seletora c/ trava | IEC 60617 | Elétrica | `-S2` | — |
| 3 | `lamp` | Sinalizador luminoso | IEC 60617 | Elétrica | `-H1` | — |
| 4 | `counter` | Totalizador | ISA 5.1 | P&ID | `FQ-101` | Balão, Unidade |
| 5 | `gauge` | Indicador (PI/FI/LI) | ISA 5.1 | P&ID | `PI-101` | Faixa, Balão, Unidade, Cor por faixa |
| 6 | `slider` | Controlador manual (HC) | ISA 5.1 | P&ID | `HC-101` | Faixa, Balão, Cor por faixa |
| 7 | `speedometer` | Indicador de velocidade | ISA 5.1 | P&ID | `SI-101` | Faixa, Unidade, Cor por faixa |
| 8 | `potentiometer` | Potenciômetro | IEC 60617 | Elétrica | `-RP1` | Faixa |
| 9 | `tank` | Tanque / reservatório | ISO 14617-6 | P&ID | `TK-101` | Faixa, Balão, Unidade, Cor por faixa |
| 10 | `thermometer` | Temperatura (TI) | ISA 5.1 | P&ID | `TI-101` | Faixa, Balão, Unidade, Cor por faixa |
| 11 | `motor` | Motor trifásico | IEC 60617 | Elétrica | `-M1` | — |
| 12 | `valve` | Válvula on-off (XV) | ISA 5.1 / P&ID | P&ID | `XV-101` | Balão |
| 13 | `botoeira` | Botoeira industrial | IEC 60617 | Elétrica | `-S1` | Texto |
| 14 | `sinaleira` | Torre luminosa (HL) | IEC 60617 | Elétrica | `-HL1` | — |
| 15 | `incrementer` | Estação HC ▲/▼ | ISA 5.1 | P&ID | `HC-101` | Faixa, Balão, Passo, Cor por faixa |
| 16 | `button_nc` | Pulsador NF (contato abertura) | IEC 60617 | Elétrica | `-S3` | — |
| 17 | `emergency_stop` | Botão de emergência c/ trava | IEC 60617 / ISO 13850 | Elétrica | `-S0` | — |
| 18 | `breaker` | Disjuntor (-Q) | IEC 60617 | Elétrica | `-Q1` | — |
| 19 | `proximity_sensor` | Sensor de proximidade indutivo | IEC 60617 | Elétrica | `-B1` | — |
| 20 | `valve_3_2` | Válvula direcional 3/2 | ISO 1219-1 | Pneumática | `1V1` | — |
| 21 | `valve_5_2` | Válvula direcional 5/2 | ISO 1219-1 | Pneumática | `1V1` | — |
| 22 | `cylinder_sa` | Cilindro simples ação | ISO 1219-1 | Pneumática | `1A1` | Curso |
| 23 | `cylinder_da` | Cilindro dupla ação | ISO 1219-1 | Pneumática | `1A1` | Curso |
| 24 | `frl` | Unidade de conservação (FRL) | ISO 1219-1 | Pneumática | `1Z1` | Faixa, Unidade, Cor por faixa |
| 25 | `control_valve` | Válvula de controle (FV/LV/TV) | ISA 5.1 / P&ID | P&ID | `FV-101` | Faixa, Balão, Cor por faixa |
| 26 | `pump` | Bomba centrífuga | ISO 14617-6 | P&ID | `P-101` | — |
| 27 | `manometer` | Manômetro (PI) | ISA 5.1 | P&ID | `PI-101` | Faixa, Balão, Unidade, Cor por faixa |
| 28 | `process_switch` | Chave de processo (LSH/PSH...) | ISA 5.1 | P&ID | `LSH-101` | Processo, Balão |
| 29 | `silo` | Silo / funil | ISO 14617-6 | Saneamento | `SL-101` | Faixa, Balão, Unidade, Cor por faixa |
| 30 | `pump_suction` | Bomba de sucção (captação) | ISO 14617-6 | Saneamento | `BS-101` | — |
| 31 | `pump_discharge` | Bomba de recalque | ISO 14617-6 | Saneamento | `BR-101` | — |
| 32 | `well_pump` | Bomba de poço (submersível) | ISO 14617-6 | Saneamento | `BP-101` | — |

Além dos 15 tipos originais do simulador, a bancada ganhou 13 novos símbolos
(`button_nc`, `emergency_stop`, `breaker`, `proximity_sensor`, `valve_3_2`,
`valve_5_2`, `cylinder_sa`, `cylinder_da`, `frl`, `control_valve`, `pump`,
`manometer`, `process_switch`) e mais 4 para saneamento (`silo`,
`pump_suction`, `pump_discharge`, `well_pump`), totalizando os 32 tipos atuais.

## Convenções por família

### Instrumentação e P&ID (ISA 5.1 / ISO 14617-6)

- **Balão de instrumento**: as **letras funcionais** ficam acima da linha
  central (ex.: `PI`, `TI`, `FQ`, `LSH`, `HC`, `XV`, `FV`) e o **número do
  laço** fica abaixo (`101`, `102`...). A `designation` editável segue o padrão
  `LETRAS-LAÇO` (ex.: `PI-101`). Ao editar a `designation` na forma
  `LETRAS-NNN`, o desenho é atualizado: as letras vão para o topo do balão e
  o número para a base.
- **Modo de ligação (`line_mode`)** — linha horizontal do balão:
  - `field` — **sem linha**: instrumento de campo / local;
  - `panel` — **linha contínua**: instrumento montado em painel;
  - `aux` — **linha tracejada**: instrumento auxiliar / secundário.
- Para `process_switch`, as letras do balão seguem o `switch_kind` escolhido
  (`LSH`, `LSL`, `PSH`, `PSL`, `TSH`, `TSL`); ao trocar o tipo, o prefixo da
  designação é atualizado automaticamente se ela estava no padrão.
- `tank`, `pump`, `gauge`, `manometer`, `thermometer`, `control_valve`,
  `slider`, `incrementer` e `counter` exibem também o valor/estado do processo
  no corpo do símbolo, além da designação.

### Comando elétrico (IEC 60617 / ISO 13850)

- Os contatos são desenhados em **estado de repouso** e a interação reflete o
  movimento real do contato:
  - `button` (NA): contato aberto em repouso, **fecha** ao pressionar
    (`press` → Bool `true`) e reabre ao soltar (`release` → Bool `false`);
  - `button_nc` (NF): contato fechado em repouso (`true`), **abre** ao
    pressionar (`false`) e volta a fechar ao soltar (`true`);
  - `botoeira`: botão de comando com texto editável (padrão `LIGAR`), mesma
    semântica do contato NA;
  - `emergency_stop`: corpo de cogumelo com trava (ISO 13850). O clique
    **trava** o botão (`latched = true`) e impõe a variável Bool para `false`
    (contato NF aberto); um segundo clique **destrava** (`latched = false` →
    Bool `true`). Soltar o mouse **não** destrava;
  - `switch` e `breaker`: contato com retenção; cada clique alterna o estado
    (`true` ↔ `false`), e o desenho do disjuntor reflete o fechamento/abertura;
  - `proximity_sensor`: sensor indutivo que alterna a presença de alvo
    (`pressed` → Bool) a cada clique;
- `lamp`, `sinaleira` e `motor` são **indicações**: apenas leem a variável
  Bool e não escrevem nela. O `motor` anima o anel de rotação e indica
  `GIRANDO` quando a variável está em `true`; a `sinaleira` indica `ON`.
- `potentiometer` (`-RP1`) é um resistor variável ajustado por arraste
  vertical (faixa `min..max`).
- Designações típicas: `-S` botões/chaves, `-H` sinalizador, `-HL` torre
  luminosa, `-Q` disjuntor, `-B` sensor, `-M` motor, `-RP` potenciômetro,
  `-S0` parada de emergência.

### Pneumática (ISO 1219-1 / ISO 11727)

- **Codificação de portas (ISO 11727)**: `1 = P` (pressão), `2 = A` / `4 = B`
  (trabalho), `3 = R` / `5 = S` (escape). Os símbolos de válvula direcional
  exibem a numeração das portas junto ao desenho.
- `valve_3_2`: válvula direcional **3/2** (3 portas, 2 posições); cada
  clique alterna a posição de comando e o estado da variável Bool associada.
- `valve_5_2`: válvula direcional **5/2** (5 portas, 2 posições); mesma
  lógica de alternância.
- `cylinder_sa` (simples ação) e `cylinder_da` (dupla ação): o estado Bool
  comanda o avanço (`true`) e o retorno (`false`). A haste se desloca de forma
  contínua entre `0` (recolhida) e `1` (avançada) em `tempo_curso_ms` para o
  `curso_mm` configurado — a dinâmica ocorre **inclusive com o CLP em STOP**.
- `frl`: unidade de condicionamento de ar (filtro, regulador e lubrificador),
  com ajuste de pressão por arraste vertical na faixa `min..max`.
- Designações típicas: `1V1` válvula direcional, `1A1` cilindro, `1Z1`
  preparação de ar.

### Cores por faixa e unidade/sufixo (instrumentos analógicos)

- **Unidade/sufixo (`unit`)**: os instrumentos de medição (termômetro,
  manômetro, FRL, indicador, velocímetro, tanque, silo e totalizador) exibem
  um sufixo livre de até 12 caracteres junto ao valor. Cada tipo nasce com um
  padrão (`°C`, `bar`, `%`, `rpm`; totalizador sem sufixo) e o usuário pode
  trocar em **Propriedades → Unidade** por `mca`, `kPa`, `m³`, `°F`, `kgf/cm²`
  etc. O valor gravado em `params.unit` fica no `.json` da bancada.
- **Cor por faixa (`color_by_range`)**: ao marcar **Cor por faixa** em
  **Propriedades → Faixa**, o indicador deixa de usar a cor fixa e interpola
  linearmente entre `range_color_low` (no mínimo da faixa) e
  `range_color_high` (no máximo). O percentual é
  `(valor - min) / (max - min)`, limitado a `0..100%`. Funciona em todos os
  símbolos com indicação analógica/barra: termômetro (padrão azul→vermelho),
  manômetro/FRL (azul→vermelho), indicador/velocímetro (azul→âmbar),
  tanque/silo (azul claro→azul / âmbar→castanho), válvula de controle,
  slider e estação HC.
- O tema do canvas (Escuro CAD ou Papel) não muda as cores escolhidas; as
  duas cores são validadas como `#RRGGBB` e também persistidas no `.json`.

### Saneamento (ISO 14617-6)

Os símbolos de saneamento partem das formas de equipamento/P&ID da
ISO 14617-6 e das convenções usuais do setor (captação, recalque e poço
tubular); são representações didáticas simplificadas, sem certificação.

- `silo` (`SL-101`): silo vertical com corpo cilíndrico, cone/funil de descarga,
  comporta e pernas de apoio. É um objeto numérico de indicação: o nível do
  material (0..100% ou a unidade escolhida) preenche o corpo e o funil a partir
  do fundo, com balão ISA 5.1 `SL` e opção de cor por faixa.
- `pump_suction` (`BS-101`): bomba de **sucção/captação** — poço de sucção
  aberto com linha de água, tubo de sucção com válvula de pé/crivo e voluta
  centrífuga com descarga ascendente.
- `pump_discharge` (`BR-101`): bomba de **recalque** — sucção axial, linha de
  recalque que sobe e segue horizontal, válvula de retenção (triângulo +
  batente) e seta de fluxo.
- `well_pump` (`BP-101`): bomba de **poço submersível** — revestimento do
  poço com trecho filtrante tracejado, corpo da bomba com estágios e tomada
  d'água, cabeça de poço e coluna de recalque com seta.
- As três bombas são objetos Bool como a bomba centrífuga (`pump`): um clique
  alterna a variável associada e o símbolo indica `OPERANDO`/`PARADA`, com o
  corpo e os estágios destacados na cor configurada. As designações padrão
  (`BS`, `BR`, `BP`, `SL`) são editáveis em **Propriedades**.

## Semântica de simulação

O estado dos objetos vive no simulador, no mesmo ciclo de scan do programa
Ladder — não no navegador. A cada tick:

1. **Pré-scan** (`apply_inputs`): objetos de entrada (`button`, `button_nc`,
   `botoeira`, `emergency_stop`, `switch`, `breaker`, `proximity_sensor`)
   impõem o valor de contato na variável Bool e no pino virtual de entrada
   (GPIO). Por isso `button_nc` solto mantém a tag em `true` e
   `emergency_stop` livre mantém `true`.
2. **Scan** (`run_once`): o Ladder é executado somente em **RUN**. Em
   **STOP** o scan não roda, mas as etapas 1 e 3 continuam acontecendo.
3. **Pós-scan / dinâmica local** (`advance_dynamics`): cilindros avançam ou
   retornam a haste e as chaves de processo atualizam sua saída.

### Chave de processo (`process_switch`)

- Lê uma variável **numérica** de origem (`source_tag_id`, exibida no seletor
  *Processo PV* — apenas tags `Int`/`Real`/`Time`) e escreve uma variável
  **Bool** de saída (`tag_id`).
- Para chaves altas (`LSH`, `PSH`, `TSH`): a saída liga em
  `PV >= setpoint` e desliga em `PV <= setpoint - histerese`.
- Para chaves baixas (`LSL`, `PSL`, `TSL`): a saída liga em
  `PV <= setpoint` e desliga em `PV >= setpoint + histerese`.
- Na zona morta entre os limiares, a saída mantém o estado anterior
  (histerese). O resultado é disponibilizado no fim do tick, portanto o Ladder
  do próximo scan já o enxerga.

### Comandos numéricos

- `slider` (controlador manual `HC`): clique ou arraste na pista horizontal
  escreve o valor proporcional à posição na faixa `min..max`;
- `incrementer` (`HC ▲/▼`): cada clique em ▲/▼ soma ou subtrai `passo`
  (configurável em Propriedades), respeitando `min..max`;
- `potentiometer` e `frl`: arraste vertical (140 px = faixa cheia);
- `set_value`/`step` exigem objeto numérico e gravam via `write_tag`, o mesmo
  caminho do `SetTag` (incluindo pino de entrada virtual quando aplicável).

## Parâmetros e limites (`params`)

| Campo | Limites / valores | Usado por |
|---|---|---|
| `passo` | finito, `> 0` e `<= 1 000 000` (padrão `1`) | `incrementer` |
| `curso_mm` | `1..=10 000` (padrão `100`) | `cylinder_sa`, `cylinder_da` |
| `tempo_curso_ms` | `10..=600 000` (padrão `1000`) | `cylinder_sa`, `cylinder_da` |
| `switch_kind` | `LSH`, `LSL`, `PSH`, `PSL`, `TSH`, `TSL` (padrão `LSH`) | `process_switch` |
| `setpoint` | finito, `|valor| <= 1e9` (padrão `80`) | `process_switch` |
| `histerese` | finito, `>= 0` e `<= 1e9` (padrão `5`) | `process_switch` |
| `line_mode` | `field`, `panel`, `aux` (padrão `field`) | símbolos com balão |
| `unit` | texto de até 12 caracteres sem controle (padrão vazio; padrões por tipo: `°C`, `bar`, `%`, `rpm`) | instrumentos de medição e totalizador |
| `color_by_range` | booleano (padrão `false`) | símbolos com indicador analógico/barra |
| `range_color_low` | hex `#RRGGBB` (padrão `#38bdf8`) | com `color_by_range` |
| `range_color_high` | hex `#RRGGBB` (padrão `#ef4444`) | com `color_by_range` |

Alterações inválidas são rejeitadas pelo servidor com mensagem em pt-BR e não
substituem o valor anterior.

## Escopo e limitações

- O OpenLogic Lab **simula objetos**; a edição de Ladder pertence ao
  `openlogic-studio` e não é alterada por este projeto.
- Ainda **não há fios nem solver de rede** elétrica/pneumática/hidráulica: os
  objetos são vinculados diretamente às variáveis do programa.
- O arquivo de instância guarda apenas layout, configuração, parâmetros e
  vínculos — nunca o programa Ladder nem estado de runtime.
- Os símbolos priorizam legibilidade em tela (bancada/IHM didática); não são
  destinados a fabricação, documentação oficial ou projetos executivos.
