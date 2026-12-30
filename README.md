# OpenLogic Sim

Simulador do **OpenLogic Studio** para testar programas do `openlogic-core` sem
precisar de hardware ESP32. Roda exatamente o mesmo runtime do firmware
(`ScanCycle`, `Vm`, `SharedTags`) com **GPIO virtual** e expõe duas interfaces:

- **Dashboard HTTP** interativa, com banco de testes visual;
- **Servidor TCP** com o mesmo protocolo de fio do firmware (`Envelope` em
  COBS + postcard), para o IDE e testes automatizados.

Todo estado do CLP (carregar programa, ler/escrever variáveis, run/stop, scan e
snapshot) passa pelo `Envelope`/`CoreService` do `openlogic-core`. O simulador
não reimplementa a lógica nem relaxa as regras do core.

---

## Uso

```bash
# carrega um program.rs e abre a dashboard (inicia em STOP)
cargo run --offline -- programs/demo.rs

# inicia já em Run
cargo run --offline -- programs/demo.rs --run

# simulador vazio, aguardando LoadIr pelo protocolo TCP
cargo run --offline
```

Depois abra a dashboard em `http://127.0.0.1:8080`.

### Opções de linha de comando

```text
openlogic-sim [program.rs] [--program <arquivo.rs>]
  --addr <host:port>   protocolo TCP do IDE/firmware (padrão 127.0.0.1:7777)
  --http <host:port>   dashboard HTTP               (padrão 127.0.0.1:8080)
  --tick-ms <ms>       período do loop de scan      (padrão 10)
  --run                já inicia o scan em Run      (padrão: STOP)
```

Variáveis de ambiente:

- `OPENLOGIC_SIM_ADDR` — endereço do protocolo TCP;
- `OPENLOGIC_SIM_HTTP` — endereço da dashboard HTTP;
- `OPENLOGIC_CORE_DIR` — caminho para `openlogic-core/crates`;
- `OPENLOGIC_SIM_BUILD_DIR` — diretório de cache do crate temporário do loader.

---

## Carregando um `program.rs`

O programa é carregado ao iniciar o simulador pelo terminal. O arquivo pode
estar em qualquer caminho e deve expor:

```rust
use openlogic_core::model::Program;

pub fn program() -> Program {
    // use as APIs de openlogic_core::model
}
```

O loader cria um crate temporário com dependência do `openlogic-core` local,
chama `openlogic_core::compile::compile(&program())` (portanto aplica todas as
regras de compilação do core) e carrega o IR gerado no simulador.

Quando o programa termina de carregar, o simulador fica em **STOP** e com
`scan = 0`. O loop de scan fica pronto para rodar a cada `--tick-ms`; clique em
**Run** na dashboard (ou use `--run`) para iniciar. **Stop** pausa o loop e
**Run** retoma.

---

## Dashboard

A interface é separada em duas áreas:

- **Variáveis** (sidebar): todas as tags do programa carregado, tipo, binding,
  valor atual e controles de escrita (`SetTag`).
- **Dashboard** (canvas livre): objetos visuais vinculados às tags.

No topo ficam o status `RUN/STOP`, o contador de scan e os botões **Run** e
**Stop**.

### Objetos do banco de testes

| Tipo | Nome na UI | Tipos aceitos | Função |
|---|---|---|---|
| `button` | Botão (pulsador) | `Bool` | true enquanto pressionado |
| `switch` | Chave (alterna) | `Bool` | alterna true/false |
| `lamp` | Lâmpada | `Bool` | indicador luminoso |
| `counter` | Contador | `Int`/`Real`/`Time` | exibe valor numérico |
| `gauge` | Régua / barra | `Int`/`Real`/`Time` | barra com min/max |
| `slider` | Slider | `Int`/`Real`/`Time` | escrita numérica |
| `speedometer` | Velocímetro | `Int`/`Real`/`Time` | arco com ponteiro |
| `potentiometer` | Potenciômetro | `Int`/`Real`/`Time` | knob giratório (arraste vertical) |
| `tank` | Tanque | `Int`/`Real`/`Time` | nível percentual |
| `thermometer` | Termômetro | `Int`/`Real`/`Time` | coluna de temperatura |
| `motor` | Motor demonstrativo | `Bool` | rotor animado quando ligado |
| `valve` | Válvula | `Bool` | abre/fecha com o Bool |
| `botoeira` | Botoeira industrial | `Bool` | botão circular com texto próprio |
| `sinaleira` | Sinaleira industrial | `Bool` | torre/indicador luminoso |

Cada objeto tem:

- `color` — cor em hexadecimal (`#RRGGBB`);
- `size` — tamanho (8–200);
- `x` / `y` — posição livre no canvas;
- `group` — grupo opcional; arrastar um item move todos do mesmo grupo;
- `label` — rótulo exibido no texto flutuante;
- `text` — texto exibido no corpo de `button`/`botoeira` (padrão `Pressionar`);
- `min` / `max` — faixa usada por régua, slider, velocímetro, potenciômetro,
  tanque e termômetro.

Os objetos são desenhados como **símbolos sem caixa**, com **rótulo flutuante**.
Ao passar o mouse/selecionar aparecem dois botões:

- `⠿` — arrastar/mover;
- `✎` — abrir o inspetor para editar rótulo, texto, cor, tamanho, grupo e
  min/max, ou remover o objeto.

Clicar/pressionar um objeto **não abre** o inspetor; isso evita atrapalhar o
fluxo de teste. A tecla `Delete` remove o objeto selecionado.

Os objetos vivem apenas no simulador (`src/bench.rs`), não no `Program` nem no
core.

### API HTTP

| Método | Rota | Descrição |
|---|---|---|
| `GET` | `/` | Dashboard HTML |
| `GET` | `/api/state` | Snapshot atual + objetos (`Poll`) |
| `POST` | `/api/run` | `Run` no runtime |
| `POST` | `/api/stop` | `Stop` no runtime |
| `POST` | `/api/set?id=&kind=&value=` | Envia `SetTag` |
| `GET` | `/api/objects` | Lista objetos do banco de testes |
| `POST` | `/api/objects?kind=&tag=&label=&text=&color=&size=&group=&min=&max=` | Cria objeto |
| `POST`/`PATCH` | `/api/objects/update?id=...` | Atualiza campos/posição do objeto |
| `DELETE` | `/api/objects?id=...` | Remove objeto |
| `POST` | `/api/objects/delete?id=...` | Alternativa para remover |

O estado retornado por `/api/state` inclui `running`, `scan`, `tags` e
`objects`.

---

## Protocolo TCP (IDE/firmware)

A porta padrão `127.0.0.1:7777` fala o mesmo framing do firmware:

```text
Envelope (postcard) ─► COBS ─► terminador 0x00
```

Requests suportados via `Envelope`: `Ping`, `LoadIr`, `SetTag`, `Run`, `Stop`,
`Poll`. A versão do protocolo é a `PROTOCOL_VERSION` do `openlogic-protocol`.

O simulador atende múltiplas conexões, compartilhando o mesmo estado.

---

## GPIO virtual

Tags com `Binding::Gpio` de entrada são alimentadas por `SetTag` (dashboard ou
protocolo): o simulador atualiza o pino virtual e o scan lê esse pino na input
image do core. Saídas são registradas no `VirtualGpio` e refletidas nas tags do
snapshot.

---

## Estrutura

```text
src/
├── lib.rs        Simulador, VirtualGpio e CoreService
├── main.rs       CLI: carrega program.rs, sobe servidores e loop de scan
├── loader.rs     Compila program.rs em crate temporário -> IR do core
├── server.rs     Servidor TCP com framing COBS + postcard
├── http.rs       API HTTP da dashboard
├── bench.rs      Modelo dos objetos do banco de testes
└── dashboard.html Dashboard embutida (HTML/CSS/JS)
programs/
└── demo.rs       Programa de exemplo
tests/
└── simulator.rs  Testes de simulação, GPIO, TCP, loader e objetos
```

---

## Testes

```bash
cargo test --offline
```

---

## Relacionados

- `openlogic-core` — modelo, IR, compilador, runtime e protocolo;
- `openlogic-studio` — IDE desktop em egui/eframe.

---

## Licença

Uso **não comercial, apenas educativo**. Veja [`LICENSE`](LICENSE).
