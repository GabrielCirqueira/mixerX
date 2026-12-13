# Progresso do Roadmap — Lote 1 (Do esqueleto ao MixerX funcionando)

> Detalhamento dos tópicos 1 ao 20.

---

### ✅ Tópico 1 — Tipos de unidade e utilitários de sinal
- **Status**: Concluído
- **Implementação**: Newtypes validados (`Decibeis`, `GanhoLinear`, `Hertz`, `Milissegundos`, `Amostras`, `TaxaAmostragem`) em `dsp/src/unidades.rs`, enum `ErroDsp` (`thiserror`), utilitários sem alocação (`pico`, `rms`, `e_finito`, `sanear`, `coeficiente_suavizacao`) em `dsp/src/sinal.rs`, trait `Processador` migrado para os novos tipos e *flush-to-zero* isolado em `dispositivos/src/cpu.rs` (único `unsafe`, com `// SAFETY:`). Lints estritos do `GUIA_RUST.md` §20 ativados no workspace e todos os `mod.rs` removidos.
- **Verificação**: 16 testes em `dsp` (valores de referência 0 dB = 1,0, −6,02 dB ≈ 0,5, −20 dB = 0,1; ida e volta dentro de 1e-4; rejeição de NaN/infinito/fora da faixa com a variante certa; 10 ms a 48 kHz = 480 amostras; 4 `proptest` sem NaN) e 2 em `dispositivos` (FTZ restaura o MXCSR). `make check` limpo (fmt, clippy `-D warnings` no target Windows, testes, tsc e Biome).
- **Arquivos**: `Cargo.toml`, `clippy.toml`, `crates/dsp/src/{unidades.rs, erro.rs, sinal.rs, processador.rs, lib.rs}`, `crates/dispositivos/src/{cpu.rs, lib.rs}`, `docs/stack/DSP.md`

### ✅ Tópico 2 — Infraestrutura de testes e benchmarks de DSP
- **Status**: Concluído
- **Implementação**: módulo `dsp::testes` (só em `cfg(test)` ou com a feature `testes`) com geradores (`seno`, `ruido_branco` determinístico, `silencio`, `impulso`, `degrau`, `varredura`), `bloco_hostil`, `processar_em_blocos`, `ganho_em_frequencia`, leitura/escrita `.wav` via `hound` e o processador de referência `GanhoUnitario`. Macro `suite_basica_processador!` (saída finita com bloco hostil + `resetar()` restaura o estado). Teste-modelo `tests/nao_aloca.rs` com `AllocDisabler`. Bench criterion `benches/processamento.rs`. `make test` usa nextest (fallback `cargo test`) + doc-tests; `make clippy` cobre testes e benches.
- **Verificação**: `GanhoUnitario` passa a suíte básica, mede 0 dB em 100 Hz, 1 kHz e 8 kHz, e não aloca. Um processador sabotado com `Vec::with_capacity` em `processar` abortou o teste (`memory allocation of 1920 bytes failed`, SIGABRT) e foi removido. Mesma semente → mesmo ruído; WAV faz ida e volta sem perda. `make check` limpo.
- **Arquivos**: `Cargo.toml`, `Makefile`, `crates/dsp/{Cargo.toml, src/testes.rs, src/lib.rs, tests/nao_aloca.rs, benches/processamento.rs}`, `assets/testes/README.md`, `docs/ops/TESTES_E_BENCH.md`

### ✅ Tópico 3 — Listagem e seleção de dispositivos de áudio
- **Status**: Concluído (validação no hardware pendente, veja abaixo)
- **Implementação**: `listar_entradas()`/`listar_saidas()` pelo host WASAPI explícito, devolvendo `InfoDispositivo` (`Serialize`, camelCase) com id estável, nome, padrão, taxas, canais, formatos e faixas brutas. Id = `DeviceId` do endpoint WASAPI (exposto pelo `cpal` 0.18), com reserva `nome#indice` para homônimos sem id. `detectar_cabo_virtual()` localiza o `CABLE Input` ou devolve `CaboVirtualAusente`; a lista de microfones esconde todos os dispositivos da VB-Audio. `escolher_configuracao()` com ordem de fallback documentada (taxa → formato → canais). Código do `cpal` isolado em `wasapi.rs` (`cfg(windows)`); fora do Windows a listagem devolve `PlataformaNaoSuportada`. Exemplo `cargo run -p dispositivos --example listar`.
- **Verificação**: 14 testes novos sem hardware (escolha de configuração com capacidades falsas: 48 kHz/f32/mono, downmix estéreo, taxa antes de formato, mic de 44,1 kHz, faixa contínua, taxa arbitrária mais próxima, saída estéreo, faixa inválida; reconhecimento e localização do VB-Cable; erro com mensagem clara sem o cabo; filtro do `CABLE Output`; ids com homônimos; serialização camelCase). Clippy `-D warnings` limpo nos targets nativo e `x86_64-pc-windows-msvc` (com o exemplo). **Pendente:** rodar o exemplo no PC com Windows (o WSL não tem linker MSVC) e confirmar que lista o microfone, os fones e o `CABLE Input`.
- **Arquivos**: `clippy.toml`, `crates/dispositivos/{Cargo.toml, src/lib.rs, src/erro.rs, src/listagem.rs, src/configuracao.rs, src/cabo_virtual.rs, src/wasapi.rs, examples/listar.rs}`, `docs/stack/DISPOSITIVOS.md`

### ✅ Tópico 4 — Passthrough do microfone para o VB-Cable
- **Status**: Concluído (validação no hardware pendente, veja abaixo)
- **Implementação**: `dispositivos::fluxo` abre os fluxos WASAPI de entrada e saída (f32/i32/i16/u16/u8) com conversão intercalado ↔ mono `f32` em `conversao.rs` (genérica via `dasp_sample`, buffers pré-alocados). `motor::ponte` liga os callbacks por um `rtrb` de amostras a 48 kHz: `LadoEntrada` reamostra o mic para 48 kHz quando preciso, acumula blocos fixos de 480 (`Acumulador`), chama o processamento e envia o bloco (ou conta overrun); `LadoSaida` faz pré-enchimento, corrige a deriva de relógio com `Reamostrador` (Hermite cúbico, razão variável em ppm) controlado por PI sobre a folga mínima do ring, e toca silêncio + conta underrun quando falta amostra. Falhas do driver chegam como `FalhaFluxo` por fila, sem log no callback. Exemplo `cargo run -p motor --example passthrough [segundos]`. Decisão em `docs/decisoes/002-deriva-de-relogio.md`.
- **Verificação**: 13 testes novos no `motor` + 5 no `dispositivos`. Simulação com relógios independentes por **10 minutos** em quatro cenários (48/48 e 44,1/48 kHz, deriva relativa de ±200–250 ppm): 0 underrun e 0 overrun após o aquecimento, nível do ring limitado, latência estimada < 50 ms. Seno de 1 kHz (mic a 44,1 kHz, +100 ppm) sai sem salto entre amostras acima da derivada do seno, com pico de 0,5 e frequência correta. `assert_no_alloc` nos dois callbacks (mic a 48 e a 44,1 kHz, com pedaços irregulares). A simulação revelou underruns periódicos (a cada ~47 s, na inversão de ordem dos callbacks) com margem menor que um bloco; a margem passou a ser 1 bloco + 2,5 ms. **Latência estimada: ~40–45 ms** com buffers de 10 ms do WASAPI compartilhado, acima da meta de 30 ms; a análise do piso e os caminhos para reduzir estão no ADR 002. **Pendente no PC com Windows:** rodar o exemplo com o Discord em "CABLE Output", 30 min sem estalo e medir a latência real.
- **Arquivos**: `Cargo.toml`, `crates/dispositivos/{Cargo.toml, src/lib.rs, src/erro.rs, src/conversao.rs, src/fluxo.rs, src/wasapi.rs}`, `crates/motor/{Cargo.toml, src/lib.rs, src/acumulador.rs, src/reamostragem.rs, src/ponte.rs, tests/ponte_simulada.rs, tests/nao_aloca.rs, examples/passthrough.rs}`, `docs/decisoes/002-deriva-de-relogio.md`, `docs/stack/MOTOR.md`

### ✅ Tópico 5 — Motor de áudio: cadeia, comandos e descarte
- **Status**: Concluído
- **Implementação**: `enum Efeito` com *enum dispatch* (variantes reais entram nos tópicos 7–12; `Teste(Box<dyn Processador>)` só com a feature `testes`). *Typestate* `CadeiaMontada` → `preparar()` → `CadeiaPreparada`. `Motor::processar_bloco` aplica comandos (`SubstituirCadeia`, `DefinirBypassGeral(Bypass)`, `DefinirEstadoEfeito`, `Resetar`), saneia a entrada, processa e publica telemetria no `triple_buffer`. Cadeia antiga volta por fila de descarte; com o descarte cheio a troca espera (conferida com `peek`, nunca solta no áudio). Proteção por efeito com reserva pré-alocada: NaN → bloco restaurado, efeito resetado e em bypass forçado por 50 blocos. `ControleMotor` (única API do `app`) com `ErroMotor` tipado. Motor ligado no exemplo `passthrough`.
- **Verificação**: 10.000 trocas de cadeia com `processar_bloco` dentro de `assert_no_alloc`, cada bloco conferido contra o fator da cadeia nova (nenhum bloco perdido, 10.000 contados na telemetria). Efeito que devolve NaN é isolado, a saída fica finita e intacta, e ele é retentado após o bypass forçado. Drop das cadeias antigas registrado por thread: com o áudio numa thread própria e 200 trocas, nenhum drop aconteceu na thread de áudio. Não alocação com 3 efeitos. Troca adiada com descarte cheio e retomada após liberar. Bypass geral e estado por efeito. 25 testes no `motor`, estáveis em execuções repetidas.
- **Arquivos**: `crates/motor/{Cargo.toml, src/lib.rs, src/efeito.rs, src/cadeia.rs, src/motor.rs, src/controle.rs, src/comandos.rs, src/erro.rs, src/telemetria.rs, tests/motor_tempo_real.rs, tests/nao_aloca.rs, examples/passthrough.rs}`, `docs/stack/MOTOR.md`

### ✅ Tópico 6 — Parâmetros suavizados e telemetria
- **Status**: Concluído
- **Implementação**: `dsp::ParametroSuavizado` (rampa linear ou exponencial, 20 ms padrão, `proximo()` por amostra e `avancar(n)` por bloco, sem alocar). `motor::ParametroAtomico<T>` tipado pela unidade (`Decibeis`, `Hertz`, `Milissegundos`, `GanhoLinear`), com `Ordering::Relaxed` justificado; `ParametrosAtomicos` com ganho de entrada e saída tipados. `TelemetriaAudio` completa: pico e RMS de entrada e saída, redução de ganho por efeito dinâmico, voz ativa, carga de CPU (`Instant`), contadores de isolamento, bypass forçado e saneamento; underruns, overruns e latência da ponte mesclados por `ControleMotor::vincular_ponte`. `MedidorBalistico` (peak hold de 1,5 s, queda de 20 dB/s) na thread de controle. Exemplo `passthrough` mostra CPU e contadores.
- **Verificação**: salto de −60 para 0 dB vira rampa sem nenhum passo acima de 1/960 do total; rampa linear chega no alvo em exatamente 960 amostras; exponencial atinge 63 % na constante de tempo; `avancar(480)` equivale a 480 `proximo()`; `proptest` da rampa. Seno de amplitude 0,5 mede −6,02 dB de pico e −9,03 dB de RMS na telemetria. Bypass forçado contado (9 de 10 blocos), contadores da ponte vinculada (4 overruns com ring cheio), balística do medidor. Testes de não alocação seguem verdes. 33 testes no `motor`, 34 no `dsp`.
- **Arquivos**: `crates/dsp/src/{suavizacao.rs, lib.rs}`, `crates/motor/src/{parametros.rs, telemetria.rs, motor.rs, cadeia.rs, efeito.rs, controle.rs, lib.rs}`, `crates/motor/tests/motor_tempo_real.rs`, `crates/motor/examples/passthrough.rs`, `docs/stack/{MOTOR.md, DSP.md}`

### ✅ Tópico 7 — Ganho de entrada, ganho de saída e limiter
- **Status**: Concluído
- **Implementação**: `dsp::Ganho` (−24 a +36 dB, rampa linear de 20 ms em escala linear, saída saneada). `dsp::Limiter` com *lookahead* de 1,5 ms: mínimo deslizante do ganho necessário (fila monotônica pré-alocada), release exponencial e média móvel de 1,5 ms, com *clamp* final; latência declarada (72 amostras a 48 kHz) e redução exposta. `Decibeis` passou a aceitar até +48 dB. `ConfigGanho` e `ConfigLimiter` (serde, `Default`, campos ausentes usam o padrão) em `presets`. No motor, `EfeitoGanho` e `EfeitoLimiter` leem os atômicos a cada bloco; variantes `GanhoEntrada`, `GanhoSaida` e `Limiter` (obrigatório). `ControleMotor` passou a ser dono dos `ParametrosAtomicos`, com setters tipados e `cadeia_padrao()`; ignorar o limiter devolve `ErroMotor::EfeitoObrigatorio`. Exemplo `passthrough` usa a cadeia padrão e aceita o ganho de entrada como argumento.
- **Verificação**: `proptest` (amostras entre −10 e +10, qualquer ganho de −24 a +36 dB, qualquer teto) sem nenhuma amostra acima do teto. Seno a −20 dBFS com +6 dB sai a −14 dBFS (± 0,1) sem o limiter atuar, no DSP e na cadeia padrão do motor. Suíte básica e não alocação para os dois, e para a cadeia padrão mudando parâmetros a cada bloco. Bypass geral mantém o limiter. Benchmark ganho + limiter: 3,7 µs por bloco (meta: 50 µs).
- **Arquivos**: `crates/dsp/src/{dinamica.rs, dinamica/ganho.rs, dinamica/limiter.rs, unidades.rs, erro.rs, lib.rs}`, `crates/dsp/{tests/nao_aloca.rs, benches/processamento.rs}`, `crates/presets/src/{lib.rs, efeitos.rs, efeitos/ganho.rs, efeitos/limiter.rs}`, `crates/motor/src/{efeitos.rs, efeitos/ganho.rs, efeitos/limiter.rs, efeito.rs, cadeia.rs, controle.rs, parametros.rs, erro.rs, lib.rs}`, `crates/motor/tests/{cadeia_padrao.rs, nao_aloca.rs}`, `crates/motor/examples/passthrough.rs`, `app/src/comandos.rs`, `docs/funcionalidades/{GANHO_E_LIMITER.md, README.md}`, `docs/stack/MOTOR.md`

### ✅ Tópico 8 — Filtro passa-alta e notch anti-zumbido
- **Status**: Concluído
- **Implementação**: biquad próprio (RBJ, TDF-II, coeficientes em `f64` → `f32`, troca de coeficientes mantendo o estado, `resposta_db` para curvas, higienização de denormais por bloco); decisão documentada em `FILTROS.md`. `PassaAlta` Butterworth de 12 ou 24 dB/oitava (20–300 Hz, padrão 80) e `Notch` 50/60 Hz (padrão 60) com 2º e 3º harmônicos opcionais e largura fixa de 4 Hz. Frequências suavizadas com rampa exponencial e coeficientes recalculados a cada 32 amostras durante a rampa. `ConfigPassaAlta` e `ConfigNotch` em `presets`. No motor, `EfeitoPassaAlta`, `EfeitoNotch`, `ParametroDiscreto<T>` (`AtomicU8`) para inclinação, rede e harmônicos, setters no `ControleMotor` e cadeia padrão `GanhoEntrada → PassaAlta → Notch (ignorado) → GanhoSaida → Limiter`.
- **Verificação**: passa-alta 80 Hz/12 dB com −3 dB (± 0,5) em 80 Hz, abaixo de −20 dB em 20 Hz e menos de 0,1 dB em 1 kHz; notch com mais de 30 dB em 60 Hz e menos de 1 dB em 100 Hz (com e sem harmônicos); varredura de 20 a 300 Hz e troca 50↔60 Hz durante um seno sem derivada acima de 1,25× a da entrada; impulso e bloco hostil estáveis; não alocação; filtros ligados e desligados pela cadeia padrão do motor. Benchmark passa-alta 24 dB + 3 notches: 8 µs por bloco.
- **Arquivos**: `crates/dsp/src/{filtros.rs, filtros/biquad.rs, filtros/passa_alta.rs, filtros/notch.rs, unidades.rs, lib.rs}`, `crates/dsp/{tests/nao_aloca.rs, benches/processamento.rs}`, `crates/presets/src/{lib.rs, efeitos.rs, efeitos/filtros.rs}`, `crates/motor/src/{efeitos.rs, efeitos/filtros.rs, efeito.rs, controle.rs, parametros.rs, lib.rs}`, `crates/motor/tests/cadeia_padrao.rs`, `docs/funcionalidades/{FILTROS.md, README.md}`, `docs/stack/{DSP.md, MOTOR.md}`

### ✅ Tópico 9 — Supressão de ruído com DeepFilterNet
- **Status**: Concluído (validação de ouvido com o Discord pendente no Windows)
- **Implementação**: DeepFilterNet3 oficial (`deep_filter` por Git, tag `v0.5.6`, feature `tract`) com o modelo versionado em `assets/modelos/` e embutido no executável (ADR 003). `dsp::ModeloRuido` (carga, `processar_quadro`, força 0–100 dB com padrão 30, pós-filtro, latência lida do modelo). A inferência aloca, então roda na thread dedicada `mixerx-ia` (prioridade alta quando permitido): o callback numera quadros de 480 amostras, entrega por `rtrb`, acorda com `unpark` e usa o resultado do quadro anterior (+10 ms declarados); se atrasar, sai a entrada crua com o mesmo atraso e conta na telemetria. `ServicoInferencia` no `ControleMotor` (`iniciar_supressao_ruido`, conexão nova por cadeia, encerramento no `Drop`), `ParametrosRuido`, `ConfigSupressaoRuido` em `presets`, telemetria com quadros processados, atrasados e carga da IA. Cadeia padrão: `GanhoEntrada → PassaAlta → Notch → SupressaoRuido → GanhoSaida → Limiter`. Exemplo `passthrough` inicia a IA. `deny.toml` criado com a fonte Git permitida. `make check` confere no target Windows só os crates com `cfg(windows)` (o `tract-linalg` precisa do `ml64` do MSVC).
- **Verificação**: ruído de ventilador a −40 dBFS caiu 30 dB e a voz (sintética, nos quadros com voz) perdeu 1,9 dB com força 30 (critérios: ≥ 20 dB e < 3 dB); com força 0 a saída é a entrada atrasada de 40 ms; com a IA atrasada de propósito a saída é a entrada crua alinhada e os atrasos são contados; callback sem alocação com a IA ligada; sem a IA, latência zero. Benchmark: 0,77 ms por quadro de 10 ms (meta: < 3 ms). Latência: 40 ms da IA; total estimado com a ponte ≈ 85 ms, acima da meta de 50 ms (caminhos de redução no ADR 003). Pendente no Windows: ouvir com o Discord (ventilador e teclado) e registrar a carga real.
- **Arquivos**: `Cargo.toml`, `Makefile`, `clippy.toml`, `deny.toml`, `assets/modelos/{DeepFilterNet3_onnx.tar.gz, README.md}`, `assets/testes/README.md`, `crates/dsp/{Cargo.toml, src/ruido.rs, src/ruido/modelo.rs, src/erro.rs, src/lib.rs, src/testes.rs, benches/processamento.rs}`, `crates/motor/{Cargo.toml, src/inferencia.rs, src/efeitos.rs, src/efeitos/ruido.rs, src/efeito.rs, src/controle.rs, src/parametros.rs, src/telemetria.rs, src/erro.rs, src/lib.rs, tests/supressao_ruido.rs, tests/nao_aloca.rs, tests/cadeia_padrao.rs, examples/passthrough.rs}`, `crates/presets/src/{lib.rs, efeitos.rs, efeitos/ruido.rs}`, `docs/decisoes/003-deepfilternet.md`, `docs/funcionalidades/{SUPRESSAO_RUIDO.md, README.md}`, `docs/stack/{IA_RUIDO.md, MOTOR.md}`

### ✅ Tópico 10 — Noise gate
- **Status**: Concluído
- **Implementação**: `dsp::dinamica::detector` (comum a gate e compressor): `Envelope` com ataque e release, `DetectorNivel` de pico ou RMS com *sidechain* passa-alta de 100 Hz opcional. `dsp::Gate`: detector de pico com *sidechain*, limiar de −80 a 0 dB, histerese de 6 dB, ataque, hold e release, atenuação de −90 (silêncio exato) a −6 dB, ganho sempre em rampa e *lookahead* de 0–3 ms (latência declarada). No motor: `EfeitoGate`, `ParametrosGate` (lidos uma vez por bloco, recalcula só quando mudam), setters no `ControleMotor`, telemetria `voz_ativa` e `reducao.gate_db`, cadeia padrão `… → SupressaoRuido → Gate → GanhoSaida → Limiter` e `ConfigGate` em `presets`. Corrigido na cadeia: efeito ignorado deixava o áudio sem atraso (salto no tempo ao ligar ou desligar). Agora cada estágio compensa a própria latência e sempre processa, a troca é um *crossfade* de um bloco e a latência da cadeia é constante.
- **Verificação**: ruído a −60 dB com limiar −45 sai na atenuação configurada (40 dB ± 1); voz a −20 dB passa idêntica depois do ataque; histerese com nível oscilando ±2 dB na borda dá no máximo 1 transição em 2 s; abrir e fechar não aumenta a derivada máxima (sem clique); lookahead preserva o começo da palavra; ligar e desligar o gate a cada 100 ms na cadeia não estala. Benchmark: 2,3 µs por bloco. `make check` verde.
- **Arquivos**: `crates/dsp/src/{dinamica.rs, dinamica/detector.rs, dinamica/gate.rs, lib.rs}`, `crates/dsp/benches/processamento.rs`, `crates/motor/src/{cadeia.rs, efeito.rs, efeitos.rs, efeitos/gate.rs, parametros.rs, controle.rs, lib.rs}`, `crates/motor/tests/{cadeia_padrao.rs, motor_tempo_real.rs, supressao_ruido.rs}`, `crates/presets/src/{lib.rs, efeitos.rs, efeitos/gate.rs}`, `docs/funcionalidades/NOISE_GATE.md`, `docs/stack/{DSP.md, MOTOR.md}`

### ⏳ Tópico 11 — Compressor
- **Status**: Pendente

### ⏳ Tópico 12 — Equalizador paramétrico e de-esser
- **Status**: Pendente

### ⏳ Tópico 13 — Presets: modelo, persistência e migração
- **Status**: Pendente

### ⏳ Tópico 14 — Ponte Tauri: comandos, eventos, canais e bindings
- **Status**: Pendente

### ⏳ Tópico 15 — Interface: tela principal e controles da cadeia
- **Status**: Pendente

### ⏳ Tópico 16 — Interface: medidores, espectro e curva do EQ
- **Status**: Pendente

### ⏳ Tópico 17 — Monitor de retorno e gravação A/B
- **Status**: Pendente

### ⏳ Tópico 18 — Robustez: reconexão e troca de dispositivos
- **Status**: Pendente

### ⏳ Tópico 19 — Integração com o Windows: bandeja, atalhos e auto-start
- **Status**: Pendente

### ⏳ Tópico 20 — Release: CI, instalador e primeiro uso
- **Status**: Pendente
