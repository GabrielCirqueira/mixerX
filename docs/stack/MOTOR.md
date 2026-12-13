# Stack — Motor de Tempo Real (`mic_motor`)

Orquestra a comunicação *lock-free* entre a thread de controle (Tauri) e a thread de áudio (`cpal`).

---

## 1. Modelo de Threads e Canais

```text
┌───────────────────────────┐                         ┌───────────────────────────┐
│    Thread de Controle     │                         │      Thread de Áudio      │
│      (Tauri / Tokio)      │                         │     (Callback WASAPI)     │
│                           │                         │                           │
│  AtomicF32 / AtomicBool   │ ─── leitura Relaxed ──▶ │  Sliders e botões rápidos │
│  rtrb::Producer<Comando>  │ ─── SPSC lock-free ───▶ │  Troca de cadeia / reset  │
│  rtrb::Consumer<Cadeia>   │ ◀── fila de descarte ── │  Devolve cadeia antiga    │
│  triple_buffer::Output    │ ◀── snapshot recente ── │  Medidores (pico/RMS/GR)  │
└───────────────────────────┘                         └───────────────────────────┘
```

| Canal | Biblioteca | Uso |
| :--- | :--- | :--- |
| Parâmetros contínuos | `atomic_float::AtomicF32` / `AtomicBool` | Ganho, força da IA, limiar, *bypass* por efeito |
| Comandos estruturais | `rtrb` (capacidade fixa pré-alocada) | Substituir `CadeiaPreparada`, resetar estado |
| Fila de descarte (*garbage collection* fora do áudio) | `rtrb` | Devolve estruturas antigas para sofrerem `drop` na thread de controle |
| Telemetria | `triple_buffer` | Pico entrada/saída, RMS, redução de ganho, contadores de overrun/`NaN` |

---

## 2. Enum Dispatch (`enum Efeito`)

Como o conjunto de processadores nativos do MixerX é fechado e conhecido em tempo de compilação, a cadeia utiliza `enum Efeito` em vez de `Vec<Box<dyn Processador>>` para os efeitos internos:

- Zero indireção por *vtable* no laço crítico de 10 ms.
- Melhor localidade de cache.
- `match` exaustivo (sem `_ =>`) garante que todo novo efeito seja integrado em preparação, processamento, reset e cálculo de latência total.

---

## 3. Troca de Cadeia sem Estalo (*Glitch-Free Swap*)

1. A thread de controle constrói `CadeiaMontada` a partir do `Preset` e chama `.preparar(taxa, bloco_maximo)`, produzindo `CadeiaPreparada` com todos os buffers já alocados.
2. Envia `ComandoMotor::SubstituirCadeia(nova_cadeia)` pela fila `rtrb`.
3. No início do próximo `processar_bloco()`, a thread de áudio faz `let antiga = std::mem::replace(&mut self.cadeia, nova);` e empurra `antiga` na fila de descarte.
4. Uma tarefa periódica na thread de controle esvazia a fila de descarte e executa o `Drop` da memória antiga longe do áudio.

---

## 5. Ponte entre dispositivos (Tópico 4)

```text
cpal entrada (taxa do mic, i16/f32, mono/estéreo)
  └─ dispositivos::conversao: intercalado → mono f32 (média dos canais)
      └─ motor::LadoEntrada::receber
           ├─ Reamostrador 44,1 → 48 kHz (só se o mic não estiver a 48 kHz)
           ├─ Acumulador → blocos fixos de 480 amostras (10 ms)
           ├─ processar(bloco)   ← a cadeia entra aqui no tópico 5
           └─ rtrb::Producer<f32> (bloco inteiro ou overrun)
rtrb::Consumer<f32>
  └─ motor::LadoSaida::preencher
       ├─ pré-enchimento (1080 amostras) antes de tocar
       ├─ controle PI da folga mínima → Reamostrador com correção em ppm
       └─ underrun → silêncio + contador + novo pré-enchimento
  └─ dispositivos::conversao: mono f32 → todos os canais, formato do driver
```

| Peça | Arquivo | Dono |
| :--- | :--- | :--- |
| `criar_ponte(ConfigPonte)` | `crates/motor/src/ponte.rs` | Thread de controle cria; cada lado é movido para o callback do seu dispositivo |
| `LadoEntrada` | idem | Callback do microfone |
| `LadoSaida` | idem | Callback da saída |
| `Arc<EstatisticasPonte>` | idem | Áudio escreve (atômicos `Relaxed`); controle lê com `retrato()` |
| `Acumulador` | `crates/motor/src/acumulador.rs` | `LadoEntrada` |
| `Reamostrador` | `crates/motor/src/reamostragem.rs` | `LadoEntrada` (fixo) e `LadoSaida` (variável) |

Falhas do driver (`FalhaFluxo`) chegam por callback de erro e vão para uma fila `rtrb` lida pela
thread de controle; nada é logado dentro do callback. A decisão sobre a deriva de relógio está em
[002-deriva-de-relogio.md](../decisoes/002-deriva-de-relogio.md).

Diagnóstico no Windows: `cargo run -p motor --example passthrough [segundos]`.
