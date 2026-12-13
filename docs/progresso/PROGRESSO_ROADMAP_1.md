# Progresso do Roadmap — Lote 1 (Fundação e MVP)

> Detalhamento dos tópicos 1 ao 20.

---

### ✅ Tópico 1 — Setup inicial do workspace Rust + Tauri 2 + React 19
- **Status**: Concluído
- **Implementação**: Configuração da toolchain Rust, workspace Cargo em camadas (`dsp`, `motor`, `dispositivos`, `presets`, `app`) e frontend React 19 + TypeScript + Vite + Biome em `web/`.
- **Verificação**: `cargo fmt --all -- --check`, `cargo test`, `cargo clippy -- -D warnings` (target `x86_64-pc-windows-msvc`) e `npm --prefix web run validate && npm --prefix web run build` sem erros.
- **Arquivos**: `Cargo.toml`, `rustfmt.toml`, `crates/*`, `app/*`, `web/*`

---

### ✅ Tópico 2 — Estrutura de documentação, guia Rust, funcionalidades e progresso
- **Status**: Concluído
- **Implementação**: Criação da árvore completa em `docs/` (`guias/`, `stack/`, `funcionalidades/`, `ops/`, `referencia/`, `progresso/`), incluindo `PARA-IA.md`, `GUIA_RUST.md`, especificações de efeitos e fluxo automatizado de roadmap/melhorias.
- **Verificação**: Revisão estrutural de links, faixas de linhas do `PARA-IA.md` e sintaxe do `update_roadmap.py`.
- **Arquivos**: `docs/README.md`, `docs/guias/*`, `docs/stack/*`, `docs/funcionalidades/*`, `docs/ops/*`, `docs/referencia/*`, `docs/progresso/*`
