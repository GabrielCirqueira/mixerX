# Integração Contínua (CI — GitHub Actions)

Todo push e Pull Request passa pelos portões automatizados em runner `windows-latest` (garantindo compilação real contra WASAPI, WebView2 e `rc.exe`).

---

## Ordem Obrigatória dos Portões

1. **Formatação Rust:** `cargo fmt --all -- --check`
2. **Análise Estática Rust:** `cargo clippy --workspace --all-targets -- -D warnings`
3. **Testes Unitários, Propriedades e `assert_no_alloc`:** `cargo nextest run --workspace`
4. **Doc-tests:** `cargo test --doc --workspace`
5. **Auditoria de Licenças e Vulnerabilidades:** `cargo deny check`
6. **Frontend (Tipos + Lint/Format):** `npm --prefix web ci && npm --prefix web run validate`
7. **Benchmarks de Regressão (branch `main`):** `cargo bench -p mic_dsp` (regressão > 20% falha o pipeline)
8. **Build Completo e Empacotamento:** `npx --prefix web tauri build --no-sign`

---

## Cache Recomendado no GitHub Actions

- Utilize `Swatinem/rust-cache@v2` para cachear `~/.cargo` e `target/` por chave do `Cargo.lock` e `rust-toolchain.toml`.
- Utilize `actions/setup-node@v4` com `cache: 'npm'` e `cache-dependency-path: web/package-lock.json`.
