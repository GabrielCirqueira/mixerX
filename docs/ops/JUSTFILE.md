# Comandos do Dia a Dia (`justfile`)

O MixerX utiliza o [`just`](https://github.com/casey/just) como executor único de tarefas (substituindo o `Makefile` em ambientes multiplataforma Windows + WSL2).

---

## Tabela de Comandos

| Comando | O que executa | Quando usar |
| :--- | :--- | :--- |
| `just dev` | `cargo tauri dev` | Rodar o app completo com hot reload do frontend no Windows |
| `just check` | `fmt --check` + `clippy -D warnings` + `nextest` + `doc` + `deny` + `tsc` + `biome` | **Obrigatório antes de todo commit** (espelha o CI) |
| `just fix` | `cargo fmt --all` + `cargo clippy --fix` + `npm --prefix web run check:fix` | Corrigir formatação e lints automáticos |
| `just test` | `cargo nextest run --workspace` | Executar toda a suíte de testes unitários, propriedades e integração |
| `just bench` | `cargo bench -p mic_dsp` | Medir tempo por bloco de 480 amostras no Criterion |
| `just bindings` | Regenera `web/bindings/` via `tauri-specta` | Sempre que alterar struct ou comando na fronteira `app/` |
| `just build` | `cargo tauri build` | Gerar instaladores `.msi` / `.exe` otimizados (`LTO`) |
| `just progresso` | `python3 docs/progresso/update_roadmap.py` | Sincronizar `ROADMAP.md` da raiz com `docs/progresso/` |
| `just push` | `just check` + commit Conventional Commits + `git push` | Publicar alterações validadas sem assinatura de IA |

---

## Referência de `justfile`

```just
set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

dev:
    npx --prefix web tauri dev

check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo nextest run --workspace
    cargo test --doc --workspace
    cargo deny check
    npm --prefix web run validate

fix:
    cargo fmt --all
    npm --prefix web run check:fix

test:
    cargo nextest run --workspace

bench:
    cargo bench -p mic_dsp

bindings:
    cargo test -p mixerx exportar_bindings_typescript

build:
    npx --prefix web tauri build

progresso:
    python3 docs/progresso/update_roadmap.py
```
