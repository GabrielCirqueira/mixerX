# CI (GitHub Actions)

Arquivo: `.github/workflows/ci.yml`. Roda em todo push na `main`, em pull requests e em tags `v*`, no Windows e no Linux, com cache do cargo (`Swatinem/rust-cache`).

| Etapa | Comando | Falha se |
| :--- | :--- | :--- |
| 1. Formatação | `cargo fmt --all -- --check` | Código fora do `rustfmt` |
| 2. Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | Qualquer aviso (lints estritos do `GUIA_RUST.md`) |
| 3. Testes | `cargo nextest run --workspace` + `cargo test --workspace --doc` | Teste vermelho |
| 4. Dependências | `cargo deny check` (`deny.toml`) | Licença fora da lista, aviso de segurança, fonte desconhecida |
| 5. Bindings | `exportar_bindings` + `git diff --exit-code web/src/bindings` | Rust mudou e `make bindings` não foi rodado |
| 6. Frontend | `npm --prefix web run validate` (`tsc` + Biome) | Erro de tipo ou de lint |
| 7. Benchmarks | `cargo bench -p dsp` (só na `main`) | — (o relatório `target/criterion` fica 90 dias como artefato, para comparar) |
| 8. Instalador | Windows: NSIS. Linux: `.deb` e AppImage | Build quebrado; os pacotes viram artefato |

**Release:** um push de tag `vX.Y.Z` publica a release no GitHub com o `.exe`, o `.deb` e o AppImage. O texto vem da seção da versão no `CHANGELOG.md`; a CI acrescenta `---` e as instruções de instalação. Ver [RELEASE.md](RELEASE.md) e [ATUALIZACAO.md](../funcionalidades/ATUALIZACAO.md).

**Merge:** proteja a `main` exigindo os jobs de verificação do Windows e do Linux verdes (Settings → Branches).

**Localmente** (WSL/Linux): `make check` faz 1, 2 (núcleo nativo + `dispositivos`/`presets` no alvo Windows), 3, 5 e 6.
