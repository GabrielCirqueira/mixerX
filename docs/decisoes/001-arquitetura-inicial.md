# ADR 001 — Arquitetura Inicial do MixerX

- **Status:** Aceito
- **Data:** 2026-12-13

## Contexto

O MixerX processa áudio de microfone em tempo real no Windows (blocos de ~10 ms via WASAPI) e entrega o sinal tratado em um dispositivo virtual (VB-Cable) para uso no Discord, OBS e jogos. Qualquer pausa de *garbage collector*, bloqueio de thread (`Mutex`) ou alocação dinâmica na thread de áudio gera estalos audíveis (*dropouts*).

## Decisão

1. **Stack principal:** Rust (núcleo de áudio em tempo real) + Tauri 2 (shell desktop, bandeja, atalhos globais) + React 19 / TypeScript / Vite (interface seguindo as convenções do CirqueiraX).
2. **Separação em camadas (Cargo Workspace):**
   - `crates/dsp`: matemática pura de processamento de sinal (`Processador`), sem I/O nem dependências externas de sistema.
   - `crates/presets`: modelos de configuração serializáveis (`serde`).
   - `crates/motor`: orquestração da cadeia de efeitos, parâmetros atômicos (`atomic_float`), fila de comandos *lock-free* (`rtrb`) e telemetria (`triple_buffer`).
   - `crates/dispositivos`: infraestrutura de entrada/saída de áudio (`cpal` / WASAPI / VB-Cable).
   - `app`: camada Tauri (`#[tauri::command]`, estado da janela, bandeja e plugins).
   - `web`: frontend React + TypeScript.
3. **Regra da thread de áudio:** dentro de `Processador::processar()` são proibidas alocações de memória, *locks*, logs, I/O e `unwrap()`.

## Consequências

- A direção de dependências aponta sempre para dentro (`app` → `motor`/`dispositivos` → `dsp`/`presets`).
- Os crates puros (`dsp`, `motor`, `presets`) podem ser testados isoladamente em qualquer SO com `cargo test`, enquanto a captura/roteamento WASAPI + VB-Cable roda nativamente no Windows.
