# Documentação Técnica — Enciclopédia do MixerX

Visão consolidada das especificações técnicas, parâmetros globais, diretórios do sistema operacional e regras estruturais do MixerX.

---

## 1. Resumo da Stack

| Domínio | Tecnologia | Observação |
| :--- | :--- | :--- |
| Linguagem núcleo | Rust (stable, workspace único) | Sem GC; garantias em compilação para concorrência e memória |
| Shell desktop | Tauri 2 | WebView2 no Windows, bandeja, atalhos globais, autostart, store |
| Frontend | React 19 + TypeScript 5.9 + Vite 7 | Mesma ergonomia visual e Biome do CirqueiraX |
| Captura / Saída | `cpal` (WASAPI) + VB-Cable | Bloco alvo de 10 ms a 48 kHz |
| DSP e IA | `biquad`, `dasp`, `fundsp`, DeepFilterNet3 (`tract`) | Processamento local em CPU |
| Tempo real *lock-free* | `atomic_float`, `rtrb`, `triple_buffer` | Comunicação sem `Mutex` na thread de áudio |
| Contratos IPC | `serde` + `tauri-specta` | Bindings TypeScript gerados automaticamente em `web/bindings/` |

---

## 2. Parâmetros Acústicos de Referência

| Parâmetro | Valor Padrão | Regra |
| :--- | :--- | :--- |
| Taxa de amostragem interna | `48_000 Hz` | Padrão nativo do Discord, OBS e DeepFilterNet3 |
| Bloco nominal de processamento | `480` amostras (`10 ms`) | Orçamento máximo da cadeia: `< 3,0 ms` |
| Formato interno das amostras | `f32` mono normalizado `[-1.0, +1.0]` | `0.0 dBFS` = amplitude `1.0` |
| Teto padrão do Limiter final | `-1.0 dBFS` | Sempre ativo no fim da cadeia; evita clipping inter-sample |

---

## 3. Diretórios em Execução no Windows

| Finalidade | Caminho Padrão no Windows |
| :--- | :--- |
| Presets do usuário | `%APPDATA%\com.cirqueirax.mixerx\presets\*.json` |
| Estado da janela e último dispositivo | `%APPDATA%\com.cirqueirax.mixerx\config.json` (`tauri-plugin-store`) |
| Logs rotacionados de diagnóstico | `%LOCALAPPDATA%\com.cirqueirax.mixerx\logs\` |
| Modelos neurais de fábrica | Embutidos / empacotados nos `resources` do instalador (`assets/modelos/`) |

---

## 4. Convenções Globais

- **Unidades na fronteira vs. núcleo:** interface e JSON operam em `dB`, `Hz` e `ms`; o interior do DSP converte na entrada para `Decibeis`, `Hertz`, `Milissegundos`, `GanhoLinear` e `Amostras`.
- **Commits:** Conventional Commits em português (`feat(dsp): adiciona filtro passa-alta`, `fix(dispositivos): reconecta microfone usb`). Proibida assinatura `Co-Authored-By` de IA.
- **ADRs (Decisões de Arquitetura):** registradas historicamente em `docs/decisoes/` (ver [001-arquitetura-inicial.md](../decisoes/001-arquitetura-inicial.md)).
