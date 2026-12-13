# CI (GitHub Actions)

Arquivo: `.github/workflows/ci.yml`. Roda em todo push na `main`, em pull requests e em tags `v*`, sempre em `windows-latest` (WASAPI, MSVC e o `tract` da IA só compilam lá), com cache do cargo (`Swatinem/rust-cache`).

| Etapa | Comando | Falha se |
| :--- | :--- | :--- |
| 1. Formatação | `cargo fmt --all -- --check` | Código fora do `rustfmt` |
| 2. Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | Qualquer aviso (lints estritos do `GUIA_RUST.md`) |
| 3. Testes | `cargo nextest run --workspace` + `cargo test --workspace --doc` | Teste vermelho |
| 4. Dependências | `cargo deny check` (`deny.toml`) | Licença fora da lista, aviso de segurança, fonte desconhecida |
| 5. Bindings | `exportar_bindings` + `git diff --exit-code web/src/bindings` | Rust mudou e `make bindings` não foi rodado |
| 6. Frontend | `npm --prefix web run validate` (`tsc` + Biome) | Erro de tipo ou de lint |
| 7. Benchmarks | `cargo bench -p dsp` (só na `main`) | — (o relatório `target/criterion` fica 90 dias como artefato, para comparar) |
| 8. Instalador | `tauri build --bundles nsis` | Build quebrado; o `.exe` vira artefato |

**Release:** um push de tag `vX.Y.Z` roda o `tauri-apps/tauri-action`, que compila e publica a release no GitHub com o instalador anexado.

**Merge:** proteja a `main` exigindo os jobs `Verificar (Windows)` e `Instalador` verdes (Settings → Branches).

**Localmente** (WSL/Linux): `make check` faz 1, 2 (núcleo nativo + `dispositivos`/`presets` no alvo Windows), 3, 5 e 6.
