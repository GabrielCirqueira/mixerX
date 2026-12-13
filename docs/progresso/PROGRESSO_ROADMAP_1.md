# Progresso do Roadmap — Lote 1 (Do esqueleto ao MixerX funcionando)

> Detalhamento dos tópicos 1 ao 20.

---

### ✅ Tópico 1 — Tipos de unidade e utilitários de sinal
- **Status**: Concluído
- **Implementação**: Newtypes validados (`Decibeis`, `GanhoLinear`, `Hertz`, `Milissegundos`, `Amostras`, `TaxaAmostragem`) em `dsp/src/unidades.rs`, enum `ErroDsp` (`thiserror`), utilitários sem alocação (`pico`, `rms`, `e_finito`, `sanear`, `coeficiente_suavizacao`) em `dsp/src/sinal.rs`, trait `Processador` migrado para os novos tipos e *flush-to-zero* isolado em `dispositivos/src/cpu.rs` (único `unsafe`, com `// SAFETY:`). Lints estritos do `GUIA_RUST.md` §20 ativados no workspace e todos os `mod.rs` removidos.
- **Verificação**: 16 testes em `dsp` (valores de referência 0 dB = 1,0, −6,02 dB ≈ 0,5, −20 dB = 0,1; ida e volta dentro de 1e-4; rejeição de NaN/infinito/fora da faixa com a variante certa; 10 ms a 48 kHz = 480 amostras; 4 `proptest` sem NaN) e 2 em `dispositivos` (FTZ restaura o MXCSR). `make check` limpo (fmt, clippy `-D warnings` no target Windows, testes, tsc e Biome).
- **Arquivos**: `Cargo.toml`, `clippy.toml`, `crates/dsp/src/{unidades.rs, erro.rs, sinal.rs, processador.rs, lib.rs}`, `crates/dispositivos/src/{cpu.rs, lib.rs}`, `docs/stack/DSP.md`

### ⏳ Tópico 2 — Infraestrutura de testes e benchmarks de DSP
- **Status**: Pendente

### ⏳ Tópico 3 — Listagem e seleção de dispositivos de áudio
- **Status**: Pendente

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
