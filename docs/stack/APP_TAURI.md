# Stack — Aplicação Desktop Tauri 2 (`app`)

Camada de borda que hospeda a janela WebView2, bandeja do sistema, atalhos globais, persistência leve de janela e a ponte IPC com o React.

---

## 1. Papel do `app/`

O `app/` é o **Composition Root** do MixerX: o único crate que conhece `mic_motor`, `mic_dispositivos`, `mic_presets` e `mic_dsp` simultaneamente.

- Configura o `tracing-subscriber` uma única vez na inicialização.
- Inicializa `EstadoApp` e registra no `.manage(...)` do Tauri.
- Registra plugins oficiais: `tauri-plugin-global-shortcut`, `tauri-plugin-autostart` e `tauri-plugin-store`.
- Expõe comandos finos em `app/src/comandos/{contexto}.rs` com `#[tauri::command]` e `#[specta::specta]`.

---

## 2. Padrão de Comandos, Eventos e Canais

| Canal IPC | Direção | Uso |
| :--- | :--- | :--- |
| `#[tauri::command]` síncrono | React → Rust | Sliders contínuos (`AtomicF32`) e switches (`AtomicBool`) |
| `#[tauri::command]` `async` | React → Rust | Listar dispositivos WASAPI, carregar/salvar/importar presets |
| Eventos (`app.emit`) | Rust → React | `dispositivo:desconectado`, `dispositivo:reconectado`, `preset:trocado`, `atalho:mute` |
| `tauri::ipc::Channel` | Rust → React (30–60 Hz) | Stream de telemetria (`pico_entrada_db`, `pico_saida_db`, `reducao_ganho_db`, espectro) |

---

## 3. Tratamento de Erros na Fronteira (`ErroComando`)

- Todos os comandos retornam `Result<T, ErroComando>`.
- `impl From<Erro*> for ErroComando` faz `tracing::error!(erro = ?erro, ...)` **uma única vez** com toda a cadeia `#[source]` para diagnóstico técnico e entrega para a interface apenas `{ codigo, mensagem }` com frase limpa em português.

---

## 4. Segurança e Capabilities

- **CSP restrita** em `app/tauri.conf.json`: `script-src 'self'` (sem `unsafe-inline` nem `unsafe-eval`), `object-src 'none'`, `frame-ancestors 'none'`.
- **Capabilities mínimas** em `app/capabilities/`: libera apenas as permissões efetivamente utilizadas pela janela principal.
- **Zero path traversal:** comandos de preset recebem um identificador validado ou usam diálogos nativos controlados pelo backend, nunca caminhos brutos arbitrários vindos do JavaScript.
