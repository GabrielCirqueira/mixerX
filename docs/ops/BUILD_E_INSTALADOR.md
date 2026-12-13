# Build, Empacotamento e Instalador Windows

Procedimento para compilar o MixerX em modo desenvolvimento e gerar os instaladores finais (`.msi` e `.exe` NSIS) para Windows 10/11 (`x86_64-pc-windows-msvc`).

---

## 1. Pré-requisitos no Host Windows

1. **Rust Toolchain:** `stable-x86_64-pc-windows-msvc` via [rustup.rs](https://rustup.rs).
2. **Visual Studio Build Tools:** carga *"Desenvolvimento para desktop com C++"* (linker `link.exe`, `rc.exe` e Windows SDK).
3. **Node.js 22+** e `npm`.
4. **WebView2 Runtime:** nativo no Windows 10 (atualizado) e Windows 11.
5. **VB-Cable:** instalado no Windows como dispositivo virtual de destino (`CABLE Input`).
6. **Ferramentas auxiliares de dev:** `just`, `cargo-nextest`, `cargo-deny`.

---

## 2. Desenvolvimento Local vs. WSL2

| Ambiente | O que rodar | Observação |
| :--- | :--- | :--- |
| **WSL2 (Linux)** | `cargo test`, `cargo clippy`, `cargo bench`, `npm --prefix web run validate` | Ideal para desenvolver e testar matemática pura (`mic_dsp`, `mic_motor`, `mic_presets`) e UI isolada |
| **Windows Nativo** | `just dev` (`cargo tauri dev`) e `just build` (`cargo tauri build`) | Necessário para abrir janela WebView2 real, capturar microfone via WASAPI e enviar ao VB-Cable |

> [!TIP]
> Mesmo em `profile.dev`, o `Cargo.toml` mantém `opt-level = 1` para evitar estalos de CPU na thread de áudio durante testes ao vivo.

---

## 3. Gerando o Instalador de Produção

```powershell
just check
just build
# Equivalente interno: cargo tauri build
```

Artefatos gerados em `target/release/bundle/`:

- `msi/MixerX_0.1.0_x64_en-US.msi` (Windows Installer corporativo/padrão)
- `nsis/MixerX_0.1.0_x64-setup.exe` (instalador compacto com suporte futuro a auto-update)

### Perfil de Release

O binário final compila com:

- `lto = true` (otimização entre todos os crates, crucial para `mic_dsp` + `tract`)
- `codegen-units = 1`
- `opt-level = 3`
- `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` (oculta janela de console)

---

## 4. Assinatura de Código (*Code Signing*)

- Para distribuição pública sem alerta do Windows SmartScreen, configure as variáveis `TAURI_SIGNING_PRIVATE_KEY` (updates) e certificado Authenticode EV/OV (`.pfx` / Azure Trusted Signing) apenas via segredos do GitHub Actions — **nunca** armazene chaves ou certificados no repositório.
