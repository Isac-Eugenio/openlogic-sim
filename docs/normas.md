# Símbolos e normas — OpenLogic Lab

Este documento descreve os **63 símbolos** da bancada do OpenLogic Lab, as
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
| Pneumática | ISO 1219-1 (símbolos gráficos), ISO 11727 (codificação de portas de válvulas) | Compressor, reservatório, preparação de ar, válvulas, cilindros e vácuo |
| Hidráulica | ISO 1219-1 (símbolos de potência fluida hidráulica) | Bomba, motor, cilindro, válvula 4/3, alívio, acumulador e filtro |
| Saneamento | ISO 14617-6 (símbolos de equipamentos e P&ID) e convenções usuais do setor | Silo com funil, bombas, gradeamento, soprador e decantador |
| Trânsito e automação | Simbologia didática de automação viária (não vinculada a norma ISO específica) | Semáforo, cancela e detector de laço indutivo |

## Categorias, processos e filtros

A paleta **Itens** agrupa os 63 tipos em **categorias** e, dentro de
**Processos**, em **processos**. O filtro tem dois níveis: categoria
(`Todos`, `Elétrica`, `Pneumática`, `Hidráulica`, `Processos`) e, quando
Processos está ativo, processo (`Todos`, `Instrumentação`, `Silo`,
`Saneamento`, `Produção`, `Trânsito`). A grade não é reconstruída ao filtrar.
As escolhas ficam em `localStorage` (`openlogic-sim.categoryFilter` e
`openlogic-sim.processFilter`).

| Categoria | Tipos |
|---|---|
| Elétrica (19) | `button`, `button_nc`, `botoeira`, `emergency_stop`, `switch`, `breaker`, `proximity_sensor`, `limit_switch`, `pressure_switch`, `coil`, `motor`, `motor_dc`, `servo_motor`, `fan`, `potentiometer`, `lamp`, `sinaleira`, `sinaleira_3`, `buzzer` |
| Pneumática (9) | `compressor`, `air_receiver`, `frl`, `vacuum_generator`, `valve_3_2`, `valve_5_2`, `flow_control_valve`, `cylinder_sa`, `cylinder_da` |
| Hidráulica (7) | `hyd_pump`, `hyd_motor`, `hyd_cylinder`, `hyd_valve_4_3`, `hyd_relief_valve`, `hyd_accumulator`, `hyd_filter` |
| Processos (28) | ver subprocessos abaixo |

| Processo | Tipos |
|---|---|
| Instrumentação & P&ID (12) | `gauge`, `manometer`, `thermometer`, `tank`, `counter`, `speedometer`, `slider`, `incrementer`, `valve`, `control_valve`, `pump`, `process_switch` |
| Silo (4) | `silo`, `bucket_elevator`, `screw_conveyor`, `rotary_valve` |
| Saneamento (6) | `pump_suction`, `pump_discharge`, `well_pump`, `screen`, `blower`, `clarifier` |
| Produção (3) | `mixer`, `conveyor`, `filling_machine` |
| Trânsito & Automação (3) | `traffic_light`, `barrier`, `loop_detector` |

## Catálogo dos 63 símbolos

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

| # | Tipo (`kind`) | Rótulo | Norma de referência | Categoria · Processo | Designação padrão | Parâmetros |
|---|---|---|---|---|---|---|
| 1 | `button` | Botão pulsador NA | IEC 60617 | Elétrica | `-S1` | — |
| 2 | `switch` | Chave seletora c/ trava | IEC 60617 | Elétrica | `-S2` | — |
| 3 | `lamp` | Sinalizador luminoso | IEC 60617 | Elétrica | `-H1` | — |
| 4 | `counter` | Totalizador | ISA 5.1 | Processos · Instrumentação | `FQ-101` | Balão, Unidade |
| 5 | `gauge` | Indicador (PI/FI/LI) | ISA 5.1 | Processos · Instrumentação | `PI-101` | Faixa, Balão, Unidade, Cor por faixa |
| 6 | `slider` | Controlador manual (HC) | ISA 5.1 | Processos · Instrumentação | `HC-101` | Faixa, Balão, Cor por faixa |
| 7 | `speedometer` | Indicador de velocidade | ISA 5.1 | Processos · Instrumentação | `SI-101` | Faixa, Unidade, Cor por faixa |
| 8 | `potentiometer` | Potenciômetro | IEC 60617 | Elétrica | `-RP1` | Faixa |
| 9 | `tank` | Tanque / reservatório | ISO 14617-6 | Processos · Instrumentação | `TK-101` | Faixa, Balão, Unidade, Cor por faixa |
| 10 | `thermometer` | Temperatura (TI) | ISA 5.1 | Processos · Instrumentação | `TI-101` | Faixa, Balão, Unidade, Cor por faixa |
| 11 | `motor` | Motor trifásico | IEC 60617 | Elétrica | `-M1` | — |
| 12 | `valve` | Válvula on-off (XV) | ISA 5.1 / P&ID | Processos · Instrumentação | `XV-101` | Balão |
| 13 | `botoeira` | Botoeira industrial | IEC 60617 | Elétrica | `-S1` | Texto |
| 14 | `sinaleira` | Torre luminosa (HL) | IEC 60617 | Elétrica | `-HL1` | — |
| 15 | `incrementer` | Estação HC ▲/▼ | ISA 5.1 | Processos · Instrumentação | `HC-101` | Faixa, Balão, Passo, Cor por faixa |
| 16 | `button_nc` | Pulsador NF (contato abertura) | IEC 60617 | Elétrica | `-S3` | — |
| 17 | `emergency_stop` | Botão de emergência c/ trava | IEC 60617 / ISO 13850 | Elétrica | `-S0` | — |
| 18 | `breaker` | Disjuntor (-Q) | IEC 60617 | Elétrica | `-Q1` | — |
| 19 | `proximity_sensor` | Sensor de proximidade indutivo | IEC 60617 | Elétrica | `-B1` | — |
| 20 | `valve_3_2` | Válvula direcional 3/2 | ISO 1219-1 | Pneumática | `1V1` | — |
| 21 | `valve_5_2` | Válvula direcional 5/2 | ISO 1219-1 | Pneumática | `1V1` | — |
| 22 | `cylinder_sa` | Cilindro simples ação | ISO 1219-1 | Pneumática | `1A1` | Curso |
| 23 | `cylinder_da` | Cilindro dupla ação | ISO 1219-1 | Pneumática | `1A1` | Curso |
| 24 | `frl` | Unidade de conservação (FRL) | ISO 1219-1 | Pneumática | `1Z1` | Faixa, Unidade, Cor por faixa |
| 25 | `control_valve` | Válvula de controle (FV/LV/TV) | ISA 5.1 / P&ID | Processos · Instrumentação | `FV-101` | Faixa, Balão, Cor por faixa |
| 26 | `pump` | Bomba centrífuga | ISO 14617-6 | Processos · Instrumentação | `P-101` | — |
| 27 | `manometer` | Manômetro (PI) | ISA 5.1 | Processos · Instrumentação | `PI-101` | Faixa, Balão, Unidade, Cor por faixa |
| 28 | `process_switch` | Chave de processo (LSH/PSH...) | ISA 5.1 | Processos · Instrumentação | `LSH-101` | Processo, Balão |
| 29 | `silo` | Silo / funil | ISO 14617-6 | Processos · Silo | `SL-101` | Faixa, Balão, Unidade, Cor por faixa |
| 30 | `pump_suction` | Bomba de sucção (captação) | ISO 14617-6 | Processos · Saneamento | `BS-101` | — |
| 31 | `pump_discharge` | Bomba de recalque | ISO 14617-6 | Processos · Saneamento | `BR-101` | — |
| 32 | `well_pump` | Bomba de poço (submersível) | ISO 14617-6 | Processos · Saneamento | `BP-101` | — |
| 33 | `coil` | Bobina / contator | IEC 60617 | Elétrica | `-K1` | — |
| 34 | `motor_dc` | Motor CC | IEC 60617 | Elétrica | `-M2` | — |
| 35 | `servo_motor` | Servo motor | IEC 60617 | Elétrica | `-M3` | — |
| 36 | `fan` | Ventilador / exaustor | IEC 60617 | Elétrica | `-M4` | — |
| 37 | `limit_switch` | Chave fim de curso | IEC 60617 | Elétrica | `-S4` | — |
| 38 | `pressure_switch` | Pressostato | IEC 60617 | Elétrica | `-S5` | — |
| 39 | `sinaleira_3` | Torre luminosa tripla | IEC 60617 | Elétrica | `-HL2` | — |
| 40 | `buzzer` | Sinaleiro sonoro (buzina) | IEC 60617 | Elétrica | `-H2` | — |
| 41 | `compressor` | Compressor de ar | ISO 1219-1 | Pneumática | `1C1` | — |
| 42 | `air_receiver` | Reservatório de ar (pulmão) | ISO 1219-1 | Pneumática | `1T1` | Faixa, Unidade, Cor por faixa |
| 43 | `flow_control_valve` | Válvula de fluxo unidirecional | ISO 1219-1 | Pneumática | `1V2` | — |
| 44 | `vacuum_generator` | Gerador de vácuo (ejetor) | ISO 1219-1 | Pneumática | `1G1` | — |
| 45 | `hyd_pump` | Bomba hidráulica | ISO 1219-1 | Hidráulica | `HP-101` | — |
| 46 | `hyd_motor` | Motor hidráulico | ISO 1219-1 | Hidráulica | `HM-101` | — |
| 47 | `hyd_cylinder` | Cilindro hidráulico dupla ação | ISO 1219-1 | Hidráulica | `HY-101` | Curso |
| 48 | `hyd_valve_4_3` | Válvula direcional 4/3 vias | ISO 1219-1 | Hidráulica | `HV-101` | — |
| 49 | `hyd_relief_valve` | Válvula de alívio | ISO 1219-1 | Hidráulica | `HV-102` | — |
| 50 | `hyd_accumulator` | Acumulador hidráulico | ISO 1219-1 | Hidráulica | `HA-101` | Faixa, Unidade, Cor por faixa |
| 51 | `hyd_filter` | Filtro hidráulico | ISO 1219-1 | Hidráulica | `HF-101` | Faixa, Unidade, Cor por faixa |
| 52 | `bucket_elevator` | Elevador de caçambas | ISO 14617-6 | Processos · Silo | `BE-101` | — |
| 53 | `screw_conveyor` | Rosca transportadora | ISO 14617-6 | Processos · Silo | `SC-101` | — |
| 54 | `rotary_valve` | Válvula rotativa (eclusa) | ISO 14617-6 | Processos · Silo | `RV-101` | — |
| 55 | `screen` | Gradeamento / peneira | ISO 14617-6 | Processos · Saneamento | `GR-101` | — |
| 56 | `blower` | Soprador / aerador | ISO 14617-6 | Processos · Saneamento | `BL-101` | — |
| 57 | `clarifier` | Decantador / sedimentador | ISO 14617-6 | Processos · Saneamento | `DC-101` | Faixa, Unidade, Cor por faixa |
| 58 | `mixer` | Misturador / agitador | ISO 14617-6 | Processos · Produção | `MX-101` | — |
| 59 | `conveyor` | Esteira transportadora | ISO 14617-6 | Processos · Produção | `CV-101` | — |
| 60 | `filling_machine` | Envasadora / dosadora | ISO 14617-6 | Processos · Produção | `FM-101` | — |
| 61 | `traffic_light` | Semáforo veicular | Automação viária | Processos · Trânsito | `TL-101` | 3 variáveis Bool |
| 62 | `barrier` | Cancela automática | Automação viária | Processos · Trânsito | `BG-101` | — |
| 63 | `loop_detector` | Detector de laço indutivo | Automação viária | Processos · Trânsito | `LD-101` | — |

A bancada evoluiu dos 15 tipos originais para **63 símbolos**: 19 de
Elétrica, 9 de Pneumática, 7 de Hidráulica e 28 de Processos (12 de
Instrumentação & P&ID, 4 de Silo, 6 de Saneamento, 3 de Produção e 3 de
Trânsito & Automação).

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
  manômetro, FRL, indicador, velocímetro, tanque, silo, reservatório de ar,
  acumulador hidráulico, filtro hidráulico, decantador e totalizador) exibem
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
- O tema do canvas (Cinza, Escuro CAD ou Papel) não muda as cores escolhidas; as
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

### Elétrica — itens adicionais (IEC 60617)

- `coil` (`-K`): bobina de contator/relé; clique alterna o Bool e destaca o
  enrolamento quando energizado.
- `motor_dc` (`-M`) e `servo_motor` (`-M`): motor CC (M + símbolo CC) e servo
  motor com acionador `SV`; anel tracejado gira quando ligados.
- `fan` (`-M`): ventilador/exaustor com pás giratórias.
- `limit_switch` (`-S`) e `pressure_switch` (`-S`): chave fim de curso com
  rolete e pressostato com câmara de pressão; são entradas de contato NA
  (como `switch`, entram no pré-scan e sincronizam `switch_out`).
- `sinaleira_3` (`-HL`): torre de três módulos; Bool `true` acende o verde e
  `false` o vermelho (âmbar fica em espera).
- `buzzer` (`-H`): sinaleiro sonoro/buzina; ativo exibe ondas sonoras.

### Pneumática — itens adicionais (ISO 1219-1)

- `compressor` (`1C1`): compressor de ar com descarga; clique alterna
  OPERANDO/PARADA.
- `air_receiver` (`1T1`): reservatório de ar (pulmão) com indicação de pressão
  em `bar` (unidade editável, cor por faixa opcional).
- `flow_control_valve` (`1V2`): válvula reguladora de fluxo unidirecional com
  estrangulamento, seta de ajuste e retenção em bypass; clique alterna
  LIVRE/BLOQUEADO.
- `vacuum_generator` (`1G1`): gerador de vácuo venturi/ejetor com porta de
  sucção; clique alterna VÁCUO/PARADO.

### Hidráulica (ISO 1219-1)

- `hyd_pump` (`HP`): bomba hidráulica — círculo com triângulo cheio apontando
  para fora; clique alterna OPERANDO/PARADA.
- `hyd_motor` (`HM`): motor hidráulico — círculo com triângulo cheio apontando
  para dentro.
- `hyd_cylinder` (`HY`): cilindro hidráulico de dupla ação; o Bool comanda
  avanço/retorno com curso proporcional em `tempo_curso_ms`, inclusive em STOP.
- `hyd_valve_4_3` (`HV`): válvula direcional 4/3 vias (portas P, T, A, B);
  Bool `true` destaca a posição B e `false` o centro bloqueado.
- `hyd_relief_valve` (`HV`): válvula de alívio com mola; clique alterna
  ALIVIANDO/FECHADA.
- `hyd_accumulator` (`HA`): acumulador com gás `N₂`, indicação de pressão em
  `bar` e preenchimento proporcional à pressão.
- `hyd_filter` (`HF`): filtro hidráulico (losango com elemento tracejado) com
  indicação analógica de saturação em `%`.

### Silo (ISO 14617-6)

- `silo` (`SL-101`): silo vertical com corpo cilíndrico, cone/funil de
  descarga, comporta e pernas de apoio; nível de material proporcional entre
  Mín. e Máx., balão ISA 5.1 `SL`, unidade e cor por faixa.
- `bucket_elevator` (`BE`): elevador de caçambas — coluna com polias, correia
  tracejada animada e caçambas; clique alterna OPERANDO/PARADA.
- `screw_conveyor` (`SC`): rosca transportadora horizontal com hélice e
  animação de fluxo; clique alterna OPERANDO/PARADA.
- `rotary_valve` (`RV`): válvula rotativa/eclusa com rotor de pás animado;
  clique alterna OPERANDO/PARADA.

### Saneamento — itens adicionais (ISO 14617-6)

- `screen` (`GR`): gradeamento/peneira em canal aberto; Bool `true` = fluxo
  livre/limpo; `false` = obstruído (sólidos destacados em vermelho).
- `blower` (`BL`): soprador/aerador de lóbulos; clique alterna
  OPERANDO/PARADA.
- `clarifier` (`DC`): decantador/sedimentador com nível de lodo/água
  proporcional (padrão `%`, unidade editável, cor por faixa).

### Produção (ISO 14617-6)

- `mixer` (`MX`): misturador/agitador de tanque com eixo de pás; clique
  alterna OPERANDO/PARADA.
- `conveyor` (`CV`): esteira transportadora com correia em movimento e caixas;
  clique alterna OPERANDO/PARADA.
- `filling_machine` (`FM`): envasadora/dosadora com bico, fluxo e garrafa;
  clique alterna ENCHENDO/PARADA.

### Trânsito e automação (simbologia didática)

> Estes itens usam símbolos didáticos usuais de automação viária; não são
> apresentados como símbolos de uma norma ISO específica.

- `traffic_light` (`TL`): semáforo veicular com **três variáveis Bool**:
  - `tag_id` / `tag_name` = **Verde**;
  - `tag2_id` / `tag2_name` = **Amarelo**;
  - `tag3_id` / `tag3_name` = **Vermelho**.
  Cada lâmpada acende conforme sua variável (`LIVRE`, `ATENÇÃO`, `PARE` ou
  `APAGADO` quando todas estão falsas). Com apenas a variável principal
  definida, mantém-se o comportamento de compatibilidade: `true` acende o
  verde e `false` o vermelho. Os três seletores ficam em **Propriedades →
  Variáveis** e os vínculos são salvos no `.json`.
- `barrier` (`BG`): cancela automática com haste articulada; `true` = aberta e
  `false` = fechada.
- `loop_detector` (`LD`): detector de laço indutivo no pavimento; clique
  alterna veículo PRESENTE/LIVRE.

## Exemplos prontos

Os exemplos prontos ficam em `examples/lab/` (instâncias) e
`programs/exemplos/` (programas Ladder de apoio). Eles não alteram as normas:
servem como bancadas de demonstração dos 63 símbolos e da lógica. A galeria
**Exemplos** do Lab carrega o programa e a instância automaticamente; o
programa de cada exemplo tem o mesmo nome do arquivo `.json`.

Categorias disponíveis: **Processos** (silo, saneamento, produção e trânsito),
**Circuitos elétricos** (partida direta, reversão e sinalização), **Circuitos
pneumáticos** (cilindro de simples ação, cilindro de dupla ação e estação de
vácuo) e **Circuitos hidráulicos** (central com acumulador e prensa).

## Conexões, desenhos e semáforo (instância v1)

### Conexões (`connections`)

As linhas de fluxograma ligam dois objetos e guardam a topologia; ainda não
executam um solver de rede.

```json
{
  "id": 1,
  "from": { "object": 1, "port": "" },
  "to": { "object": 2, "port": "" },
  "kind": "electrical",
  "label": ""
}
```

- `kind`: `electrical`, `pneumatic`, `hydraulic`, `process`, `signal` ou
  `link`. O valor `auto` (ou vazio) é resolvido na criação: mesma categoria
  Elétrica → `electrical`, Pneumática → `pneumatic`, Hidráulica → `hydraulic`,
  Processos → `process`; categorias diferentes → `link`.
- `from.port` / `to.port` são opcionais (vazio = âncora automática pela
  geometria); quando informados, precisam existir em `ports` do tipo.
- Regras: não é permitido ligar um item nele mesmo nem duplicar o mesmo par
  (em qualquer sentido); remover um objeto remove suas conexões; o servidor
  rejeita conexões com objeto inexistente ou tipo inválido.
- Na tela, a linha é ortogonal, com seta no destino e cor por domínio:
  `electrical` `#f59e0b`, `pneumatic` `#38bdf8`, `hydraulic` `#f97316`,
  `process` `#22c55e`, `signal` `#a78bfa`, `link` `#94a3b8`.

### Desenhos (`annotations`)

A camada de desenho aceita retângulos, elipses/círculos e textos:

```json
{
  "id": 1,
  "kind": "rect",
  "x": 40.0, "y": 40.0, "w": 160.0, "h": 90.0,
  "text": "", "color": "#5aaaff", "fill": "none",
  "stroke_width": 2.0, "font_size": 16.0
}
```

- `kind`: `rect`, `ellipse` ou `text`; `x`/`y` são o canto superior esquerdo
  (0..10000); `w`/`h` 1..5000; `stroke_width` 0.5..20; `font_size` 6..200.
- `color` é `#RRGGBB`; `fill` é `none` ou `#RRGGBB`; `text` até 200 caracteres
  (texto vazio vira `Texto`).
- Os desenhos ficam atrás dos objetos e das conexões, podem ser arrastados e
  editados no inspetor; são salvos em `annotations` e restaurados com F5 ou ao
  abrir a instância.

### Semáforo (`traffic_light`)

O semáforo estende o objeto com dois vínculos extras serializados apenas quando
presentes: `tag2_id`/`tag2_name` (amarelo) e `tag3_id`/`tag3_name` (vermelho);
o vínculo principal `tag_id`/`tag_name` é o verde. Na importação, os três são
reconciliados pelo nome da variável e validados como Bool; campos ausentes
mantêm o comportamento de uma variável (verde/vermelho).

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
3. **Pós-scan / dinâmica local** (`advance_dynamics`): cilindros (pneumáticos
   e o hidráulico) avançam ou retornam a haste e as chaves de processo
   atualizam sua saída.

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
- As linhas de fluxograma (`connections`) guardam a topologia visual entre
  itens; ainda **não há solver de rede** elétrica/pneumática/hidráulica — os
  objetos continuam vinculados diretamente às variáveis do programa.
- O arquivo de instância guarda apenas layout, configuração, parâmetros e
  vínculos — nunca o programa Ladder nem estado de runtime.
- Os símbolos priorizam legibilidade em tela (bancada/IHM didática); não são
  destinados a fabricação, documentação oficial ou projetos executivos.
