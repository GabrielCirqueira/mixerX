# Qualidade, Formatação e Lints

Ferramentas que mantêm o código Rust e TypeScript padronizado e impedem regressões de segurança ou de áudio em tempo real.

---

## 1. Rust (`rustfmt`, `clippy` e `cargo-deny`)

| Ferramenta | Arquivo de Configuração | Papel |
| :--- | :--- | :--- |
| `rustup` | `rust-toolchain.toml` | Fixa a versão do compilador, `rustfmt` e `clippy` para builds determinísticos |
| `rustfmt` | `rustfmt.toml` | Largura máxima (`100`–`110`), `use_field_init_shorthand = true`, `use_try_shorthand = true` |
| `clippy` | `[workspace.lints]` no `Cargo.toml` + `clippy.toml` | Bloqueia `unsafe` fora de `mic_dispositivos`, `unwrap()`, `panic!`, `dbg!`, `println!`, `_ =>` em enums próprios e `#[allow]` sem `reason` |
| `cargo-deny` | `deny.toml` | Audita vulnerabilidades (RustSec), licenças incompatíveis e duplicação excessiva na árvore de dependências |

### Exceções em Testes (`clippy.toml`)

Em código de teste (`#[cfg(test)]` e `tests/*.rs`), `unwrap()`, `expect()` e `panic!` são permitidos via:

```toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
too-many-lines-threshold = 60
too-many-arguments-threshold = 5
```

---

## 2. Frontend (`tsc` + `Biome`)

Configurado em `web/biome.json` e `web/tsconfig.json`:

- **TypeScript estrito:** `strict: true`, `noUnusedLocals: true`, `noUnusedParameters: true`, `noFallthroughCasesInSwitch: true`.
- **Biome:** indentação de 2 espaços, largura de 100 colunas, aspas simples em TS/TSX, sem ponto e vírgula desnecessário (`asNeeded`), organização automática de imports e `noDangerouslySetInnerHtml: "error"` ativo.

### Comandos Rápidos do Frontend

```bash
npm --prefix web run validate    # tsc --noEmit + biome check src
npm --prefix web run check:fix   # formata e corrige imports automaticamente
```
