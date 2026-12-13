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

### ⏳ Tópico 4 — Passthrough do microfone para o VB-Cable
- **Status**: Pendente

### ⏳ Tópico 5 — Motor de áudio: cadeia, comandos e descarte
- **Status**: Pendente

### ⏳ Tópico 6 — Parâmetros suavizados e telemetria
- **Status**: Pendente

### ⏳ Tópico 7 — Ganho de entrada, ganho de saída e limiter
- **Status**: Pendente

### ⏳ Tópico 8 — Filtro passa-alta e notch anti-zumbido
- **Status**: Pendente

### ⏳ Tópico 9 — Supressão de ruído com DeepFilterNet
- **Status**: Pendente

### ⏳ Tópico 10 — Noise gate
- **Status**: Pendente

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
