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

---

## 6. Motor, cadeia e descarte (Tópico 5)

| Peça | Arquivo | Thread | Papel |
| :--- | :--- | :--- | :--- |
| `enum Efeito` | `efeito.rs` | ambas | *Enum dispatch*; `match` exaustivo em `preparar`, `processar`, `resetar`, `latencia`, `e_obrigatorio`. A variante `Teste(Box<dyn Processador>)` só existe com a feature `testes` |
| `CadeiaMontada` → `preparar()` → `CadeiaPreparada` | `cadeia.rs` | controle → áudio | *Typestate*: só a preparada tem `processar`. `preparar` aloca a reserva do bloco |
| `Motor::processar_bloco` | `motor.rs` | áudio | Aplica comandos → saneia a entrada → processa a cadeia → publica a telemetria |
| `ComandoMotor` | `comandos.rs` | controle → áudio | `SubstituirCadeia`, `DefinirBypassGeral(Bypass)`, `DefinirEstadoEfeito { indice, estado }`, `Resetar` |
| `ControleMotor` | `controle.rs` | controle | Única API usada pelo `app`: monta/prepara, envia comandos, `liberar_descarte()`, `ler_telemetria()` |

**Ciclo de vida da memória:** a cadeia nova é montada e preparada na thread de controle e viaja
pela fila de comandos (64 vagas). O áudio troca com `mem::replace` e devolve a antiga pela fila de
descarte (4 vagas). Se o descarte estiver cheio, a troca **espera** o próximo bloco (o comando fica
na fila, conferido com `peek`): a cadeia antiga nunca é solta no áudio. `liberar_descarte()` (e
cada `substituir_cadeia`) solta as antigas na thread de controle.

**Proteção por efeito:** antes de cada efeito o bloco é copiado para a reserva pré-alocada. Se a
saída do efeito tiver `NaN`/infinito, o bloco volta ao que era antes dele, o efeito é resetado e
fica em bypass forçado por 50 blocos (0,5 s); o resto da cadeia continua e
`TelemetriaAudio::efeitos_isolados` incrementa. Entrada com `NaN` é saneada antes da cadeia
(`entradas_saneadas`).

**Bypass geral:** só os efeitos com `e_obrigatorio() == true` processam (o limiter do tópico 7).

**Ligação com a ponte:** `LadoEntrada::receber(amostras, |bloco| motor.processar_bloco(bloco))`.

---

## 7. Parâmetros suavizados e telemetria (Tópico 6)

**Parâmetros:** `ParametroAtomico<T>` (`parametros.rs`) guarda um `AtomicF32` tipado pela unidade
(`Decibeis`, `Hertz`, `Milissegundos`, `GanhoLinear`). O controle só chama `definir(T)` com valores
já validados; o áudio chama `ler()` uma vez por bloco e passa o número a um
`dsp::ParametroSuavizado`, que caminha até o alvo em rampa linear (ganhos) ou exponencial
(frequências), em 20 ms por padrão, sem alocar. Leitura e escrita usam `Ordering::Relaxed`: cada
parâmetro é independente e não publica outros dados. Cada efeito terá a própria struct de
parâmetros (`ParametrosGate`, …) compartilhada por `Arc` a partir do tópico 7.

**Telemetria por bloco** (`TelemetriaAudio`, publicada no `triple_buffer`):

| Campo | Origem |
| :--- | :--- |
| `pico_*_db`, `rms_*_db` (entrada e saída) | `Motor`, antes e depois da cadeia |
| `reducao.{gate,compressor,de_esser,limiter}_db` | `Efeito::registrar_reducao` (efeitos dinâmicos, tópicos 7–12) |
| `voz_ativa` | `Efeito::voz_ativa` (gate); sem gate na cadeia, sempre `true` |
| `carga_cpu` | `Instant` no início/fim do bloco ÷ duração do bloco (não aloca) |
| `efeitos_isolados`, `blocos_em_bypass_forcado`, `entradas_saneadas`, `blocos_processados` | `Motor` (cumulativos) |
| `underruns`, `overruns`, `latencia_ponte_ms` | `EstatisticasPonte`, mesclados por `ControleMotor::ler_telemetria` após `vincular_ponte` |

**Medidores:** `MedidorBalistico` (thread de controle ou interface, nunca o áudio) sobe na hora,
cai a 20 dB/s e retém o pico por 1,5 s. Piso de exibição: −60 dBFS.

---

## 8. Efeitos reais e cadeia padrão (Tópico 7)

Cada efeito real do motor (`src/efeitos/*.rs`) junta o processador do `dsp` a um `Arc` da sua parte
de `ParametrosAtomicos`; a cada bloco lê o atômico e passa o alvo ao processador (que suaviza).
`ControleMotor` é dono dos `ParametrosAtomicos`, tem os setters tipados e monta a
`cadeia_padrao()` (`GanhoEntrada → GanhoSaida → Limiter`). Efeitos obrigatórios
(`Efeito::e_obrigatorio`, hoje só o limiter) continuam no bypass geral e
`definir_estado_efeito(_, Ignorado)` neles devolve `ErroMotor::EfeitoObrigatorio`.
Detalhes do efeito: [GANHO_E_LIMITER.md](../funcionalidades/GANHO_E_LIMITER.md).

**Tópico 8:** a cadeia padrão passou a ser `GanhoEntrada → PassaAlta → Notch (ignorado) → GanhoSaida → Limiter`.
Escolhas discretas (inclinação, rede, harmônicos) usam `ParametroDiscreto<T>` (`AtomicU8` + trait
`ValorDiscreto`); um código desconhecido vira o padrão.

**Tópico 9:** a cadeia padrão passou a ser `GanhoEntrada → PassaAlta → Notch (ignorado) →
SupressaoRuido → GanhoSaida → Limiter`. O `ControleMotor` é dono do `ServicoInferencia` (thread
`mixerx-ia`, iniciada por `iniciar_supressao_ruido`); cada `cadeia_padrao()` cria uma conexão nova
(duas filas `rtrb` de quadros numerados) e a telemetria mescla `quadros_ia_processados`,
`quadros_ia_atrasados` e `carga_ia`. Detalhes em [IA_RUIDO.md](IA_RUIDO.md).

**Tópico 10: latência constante e troca sem estalo.**
- Até aqui, um efeito ignorado deixava o áudio passar sem atraso. Ligar ou desligar um efeito com latência (gate, IA) fazia o áudio saltar no tempo, com estalo, e a latência informada mudava.
- Agora cada estágio da `CadeiaPreparada` tem uma linha de compensação do tamanho da latência do efeito. O efeito **sempre processa**, com o estado quente; se estiver ignorado, em bypass geral ou em bypass forçado, a saída é a entrada atrasada.
- A troca entre as duas saídas é um *crossfade* linear de um bloco.
- Consequências:
  - `latencia()` passa a ser a soma de **todos** os efeitos, constante;
  - o bypass geral entrega o áudio cru com a mesma latência, o que serve bem para comparar A/B;
  - um efeito em bypass forçado (NaN) não processa;
  - o custo extra é de duas cópias de bloco por estágio.
- A cadeia padrão ganhou o `Gate` entre a IA e o ganho de saída, e `voz_ativa` vem dele.

**Tópico 11:** a cadeia padrão ganhou o `Compressor` entre o gate e o ganho de saída:
`GanhoEntrada → PassaAlta → Notch → SupressaoRuido → Gate → Compressor → GanhoSaida → Limiter`.
`ParametrosCompressor` guarda a razão (`dsp::Razao`, que implementa `ValorAtomico`), a compensação
e a detecção (`ValorDiscreto`). A telemetria informa `reducao.compressor_db`.

**Tópico 12:**
- A cadeia padrão completa ficou assim: `GanhoEntrada → PassaAlta → Notch → SupressaoRuido → Gate → Equalizador → DeEsser → Compressor → GanhoSaida → Limiter`, com índices de 0 a 9.
- `ParametrosEq` tem 6 `ParametrosBanda` (estado e tipo discretos; frequência, ganho e `FatorQ` atômicos), lidos uma vez por bloco. Uma banda só é recalculada quando muda.
- O estado do equalizador fica numa `Box`, para não inchar o enum `Efeito`.
- No controle: `definir_banda_eq` (`ErroMotor::BandaInexistente`), `resposta_eq` e `definir_de_esser`.

**Tópico 13: presets no motor (`montagem.rs`).**
- `posicao::*` fixa o índice de cada efeito na cadeia padrão. `cadeia_padrao_com(estados)` monta a cadeia com o estado de cada posição.
- `escrever_parametros` converte o `EfeitosPreset` em unidades do `dsp`, saturando os valores.
- `ControleMotor::aplicar_preset` grava os parâmetros e manda `DefinirEstadoEfeito` para cada posição. A cadeia só é remontada se ainda não for a padrão ou se o lookahead do gate mudou (`lookahead_da_cadeia`). Assim a troca de preset usa as rampas e os *crossfades* já existentes, sem cadeia fria.

**Tópico 16: espectro e picos retidos.**
- `espectro.rs`: o `Motor` empurra cada bloco tratado num ring `rtrb` de 8192 amostras (`empurrar`: sem alocar; ring cheio descarta o resto). Na thread de controle, `AnalisadorEspectro` junta as últimas 2048 amostras, aplica Hann, roda a FFT real (`realfft`, plano e buffers alocados no `new`) e resume em 96 bandas log de 20 Hz a 20 kHz (máximo dos bins de cada banda; bandas graves mais estreitas que um bin usam o bin mais próximo), em dB normalizado (seno de amplitude 1 = 0 dB), com subida imediata e queda de 2 dB por análise. `ControleMotor::espectro()`; `recriar_motor` troca a fonte.
- Picos: o motor publica o maior pico dos últimos 4 blocos (40 ms), para a leitura a 30 Hz nunca perder um pico de um bloco que ela pulou.

**Tópico 16: espectro e picos retidos.**
- `espectro.rs`: o `Motor` empurra cada bloco tratado num ring `rtrb` de 8192 amostras (sem alocar; ring cheio descarta o resto). Na thread de controle, `AnalisadorEspectro` junta as últimas 2048 amostras, aplica Hann, roda a FFT real (`realfft`) e resume em 96 bandas log de 20 Hz a 20 kHz, com subida imediata e queda de 2 dB por análise. `recriar_motor` troca a fonte.
- Picos: o motor publica o maior pico dos últimos 4 blocos (40 ms), para a leitura a 30 Hz não perder picos.

**Proteção de entrada (`protecao.rs`).** No Windows o driver entrega `f32` e o ganho digital do Realtek (até +30 dB) leva o microfone muito acima de 1,0 sem cortar. Acima de ±1 a IA de ruído confunde voz com ruído e come pedaços da fala. Antes da cadeia, quando o pico do bloco passa de 0 dBFS, o ganho desce na hora até −3 dBFS e só volta (3 dB/s) quando sobra folga. Sem excesso o sinal passa intacto. A redução sai na telemetria (`protecao_entrada_db`) e o modo Fácil avisa o usuário.

**Retenção depois da IA (cortes na voz).**
- Com ruído de fundo forte (microfone com ganho alto, zumbido, ventoinha), o DeepFilterNet afundava finais e começos de palavra em 20–40 dB por 10–50 ms: a voz soava picotada.
- `efeitos/ruido.rs` (`Retencao`): o maior ganho recente da IA (saída/entrada, por quadro de 10 ms) fica retido por 80 ms e depois solta 2 dB por quadro. Enquanto a IA estiver abaixo dele, a diferença é completada com a entrada alinhada.
- Só voz confirmada arma a retenção (2 quadros seguidos com ganho ≥ −12 dB): um estalo de tecla não segura ruído.
- Medido em gravações reais: os saltos bruscos de volume dentro da fala caíram de 15 para 5; o ruído nas pausas não mudou.
- Diagnóstico: `cargo run -p motor --example processar_wav --release -- entrada.wav saida.wav [preset] [efeitos a desligar]` passa um WAV pela cadeia simulando o tempo real. Em modo dev, o arquivo `diagnostico/AUTO` na pasta de dados faz o app gravar trechos de 10 s (original e tratado) continuamente.
