# Como escrever código neste repositório (Entrada para IA)

Este é o **primeiro arquivo** que uma IA deve ler antes de tocar no código do MixerX. Siga na ordem. Não invente pasta, padrão ou biblioteca.

Se precisar de aprofundamento em um tema específico, use a tabela **Onde buscar mais contexto** no final deste arquivo — abra **só a faixa de linhas** relevante do [GUIA_RUST.md](GUIA_RUST.md), nunca o compêndio inteiro de uma vez.

---

## 0. Antes de escrever uma linha

1. **A thread de áudio é sagrada (Regra nº 1):** dentro de `Processador::processar()` é **PROIBIDO** alocar memória (`Vec::new`, `Box`, `String`, `format!`), soltar heap (`drop`), usar lock (`Mutex`, `RwLock`, `try_lock`), fazer I/O, emitir `tracing::*`/`println!` ou dar `panic!`.
2. **Classifique a tarefa pelo crate:** `mic_dsp`, `mic_motor`, `mic_dispositivos`, `mic_presets`, `app` ou `web`. Abra apenas o crate alvo e seu vizinho direto.
3. **Código Rust idiomático:** não porte `Controller/Service/Repository`, herança ou getters/setters. Use *newtypes* (`Decibeis`, `Hertz`, `Milissegundos`, `Amostras`), *enum dispatch* (`enum Efeito`), *parse don't validate* (`TryFrom`) e `Result`.
4. **Nomes em português sem acento no domínio** (`ganho`, `limiar`, `cadeia`, `processar`, predicados `esta_*`/`tem_*`/`pode_*`). Convenções do ecossistema Rust permanecem em inglês (`new`, `from_*`, `as_*`, `to_*`, `into_*`, `iter`, `len`, `is_empty`).
5. **Proibido `unwrap()`, `expect()`, `panic!`, `todo!`, `dbg!` e `println!` fora de testes.** Use `?` e enums tipados com `thiserror` nos crates `mic_*`, e `anyhow` apenas na inicialização do `app/`.
6. **Importação explícita:** todo tipo entra via `use` no topo do arquivo. Proibido caminho completo inline (`crate::motor::cadeia::Cadeia::new()`) e glob (`use algo::*`), exceto `use super::*;` em `mod tests`.
7. **Sem `mod.rs` e sem `utils.rs`/`helpers.rs`:** submódulos usam `nome.rs` + pasta `nome/`.
8. **Documentação de código obrigatória:** `//!` no topo de todo módulo, `///` em todo item `pub` (com `# Erros` quando retorna `Result`) e `// SAFETY:` em todo bloco `unsafe` (permitido **somente** em `mic_dispositivos`). Proibido comentário `//` que só repete o código.
9. **Testes obrigatórios em `mic_dsp` e `mic_motor`:** todo efeito exige teste de sinal conhecido, limites, robustez (`NaN`/silêncio), `proptest` e `assert_no_alloc`.
10. **Qualidade antes de encerrar:** `just check` precisa passar sem avisos (`rustfmt`, `clippy -D warnings`, `nextest`, `deny`, `tsc` e `biome`).

---

## 1. Mapa do sistema

```text
web/ (React 19) ──invoke / listen / Channel──▶ app/ (Tauri 2: comandos finos, bandeja, atalhos)
                                                  ├──▶ mic_motor ──▶ mic_dsp (matemática pura, zero I/O)
                                                  │        └──────▶ mic_presets (serde, disco, migração)
                                                  └──▶ mic_dispositivos (cpal/WASAPI, VB-Cable)
```

Fluxo de ponta a ponta:

- **Novo efeito:** Newtypes (`mic_dsp`) → `Processador` + testes + bench (`mic_dsp`) → `Config*` serde (`mic_presets`) → variante em `enum Efeito` + atômicos (`mic_motor`) → `#[tauri::command]` fino (`app`) → `just bindings` → `api.ts` → hook → componente (`web`).
- **Tempo real:** `cpal` callback (~10 ms) → `Motor::processar_bloco` (drena comandos `rtrb`, lê `AtomicF32`, roda `Cadeia`, devolve cadeia antiga pela fila de descarte e publica medição no `triple_buffer`) → saída VB-Cable.

---

## 2. Onde colocar cada arquivo

| O quê | Onde |
| :--- | :--- |
| Processador matemático (filtro, gate, EQ, compressor, limiter, medição) | `crates/mic_dsp/src/{grupo}/{efeito}.rs` |
| Unidades físicas (`Decibeis`, `Hertz`, `Milissegundos`, `Amostras`) | `crates/mic_dsp/src/unidades.rs` |
| Enum `Efeito`, `Cadeia`, parâmetros atômicos, filas `rtrb` e `triple_buffer` | `crates/mic_motor/src/` |
| Captura/saída `cpal`/WASAPI, detecção do VB-Cable e reconexão | `crates/mic_dispositivos/src/` |
| Structs `Config*`, `Preset`, leitura/escrita JSON e migração `vN -> vN+1` | `crates/mic_presets/src/` |
| Enum de erro tipado (`thiserror`) | `src/erro.rs` na raiz de cada crate `mic_*` |
| Comando Tauri (`#[tauri::command]`, até ~15 linhas, lógica zero) | `app/src/comandos/{contexto}.rs` |
| Estado gerenciado pelo Tauri e erro serializável de fronteira | `app/src/estado.rs` e `app/src/erro.rs` |
| Bindings TypeScript gerados por `tauri-specta` (nunca editar à mão) | `web/bindings/` |
| Chamadas ao Rust, hooks e componentes de uma tela/domínio | `web/src/features/{feature}/` |
| Controles de áudio reutilizáveis (`Knob`, `Fader`, `Medidor`) e hooks globais | `web/src/shared/` |

---

## 3. Responsabilidade por camada (Faz × Não faz)

| Camada | Faz | Não faz |
| :--- | :--- | :--- |
| `mic_dsp` | Processa `&mut [f32]` no lugar, pré-aloca em `preparar()`, suaviza parâmetros | I/O, threads, logs, `cpal`, Tauri, alocar em `processar()` |
| `mic_motor` | Orquestra `Cadeia`, `enum Efeito`, atômicos, fila SPSC `rtrb` e `triple_buffer` | Abrir hardware de áudio, acessar disco, falar com React |
| `mic_dispositivos` | Lista/abre fluxos WASAPI, localiza VB-Cable, isola `unsafe` com `// SAFETY:` | Matemática de DSP, ler presets |
| `mic_presets` | Serializa/desserializa `Preset`, valida versão e migra schemas antigos | Processar áudio, conhecer Tauri/React |
| `app` | Liga as peças, expõe comandos finos `Result<T, ErroComando>`, loga erros na fronteira | Regra de negócio, matemática de áudio |
| `web` | Exibe controles com unidade, consome `web/bindings/`, desenha medidores em `<canvas>` | Guardar cópia paralela do estado do áudio, `useState` a 60 fps |

---

## 4. Regras críticas (PROIBIDO × SEMPRE)

- **PROIBIDO** passar `f32` solto com significado físico (`limiar: f32`, `freq: f32`) entre funções internas. **SEMPRE** converta na fronteira para `Decibeis`, `Hertz`, `Milissegundos` ou `Amostras` via `TryFrom`.
- **PROIBIDO** usar `bool` ou `&str` para estado/modo em API pública (`criar_filtro("notch", true)`). **SEMPRE** use `enum` (`TipoFiltro::Notch`, `Estado::Ativo`).
- **PROIBIDO** usar `_ =>` em `match` sobre `enum` do próprio projeto. **SEMPRE** liste todas as variantes para o compilador cobrar novos casos.
- **PROIBIDO** `Result<T, String>` ou `map_err(|_| ...)`. **SEMPRE** use `thiserror` com frase completa em português e `#[source]` / `#[from]`.
- **PROIBIDO** logar e propagar o mesmo erro. **SEMPRE** propague com `?` nas camadas internas e registre com `tracing::error!` uma única vez na fronteira (`app/`).
- **PROIBIDO** destruir (`drop`) a `Cadeia` antiga dentro do callback de áudio. **SEMPRE** substitua com `std::mem::replace` e devolva a antiga por uma fila de descarte para a thread de controle.

---

## 5. Passo a passo resumido

- **Novo efeito DSP:** siga [NOVO-EFEITO.md](NOVO-EFEITO.md).
- **Novo comando Tauri / nova tela React:** siga [NOVA-TELA.md](NOVA-TELA.md).

---

## 6. Checklist rápido antes de encerrar

- [ ] Direção das dependências respeitada (`app` → `mic_motor`/`mic_dispositivos` → `mic_dsp`/`mic_presets`)
- [ ] Zero alocação, lock, I/O, log ou `unwrap()` na thread de áudio (`assert_no_alloc` verde)
- [ ] Unidades em newtypes, `match` exaustivo sem `_ =>`, constantes com unidade no nome
- [ ] `//!` nos módulos, `///` nos itens `pub`, `# Erros` nos `Result` públicos
- [ ] Comandos Tauri finos (`Result<T, ErroComando>`) + bindings atualizados
- [ ] Documentação em `docs/funcionalidades/`, `docs/stack/` e `docs/progresso/` atualizada
- [ ] `just check` passando 100%

---

## Onde buscar mais contexto

> [!IMPORTANT]
> Leia apenas o arquivo ou a faixa de linhas referente à tarefa atual. Pule todo o resto para economizar contexto.

| Tarefa | Arquivo e faixa de linhas | O que pular |
| :--- | :--- | :--- |
| Pastas, `lib.rs`, visibilidade e proibição de `mod.rs` | [ESTRUTURA.md](ESTRUTURA.md) ou [GUIA_RUST.md](GUIA_RUST.md#L113-L217) (`L113–L217`) | Frontend e Tauri |
| Nomenclatura e convenções de métodos Rust | [GUIA_RUST.md](GUIA_RUST.md#L218-L258) (`L218–L258`) | Resto do guia |
| Newtypes, *Parse don't validate*, enums e typestate | [GUIA_RUST.md](GUIA_RUST.md#L259-L398) (`L259–L398`) | Tauri e CI |
| Tratamento de erros (`thiserror`, `anyhow`, propagação) | [GUIA_RUST.md](GUIA_RUST.md#L399-L472) (`L399–L472`) | UI e DSP |
| Ownership, assinaturas e estado compartilhado | [GUIA_RUST.md](GUIA_RUST.md#L473-L584) (`L473–L584`) | Frontend |
| Regras da thread de áudio em tempo real | [GUIA_RUST.md](GUIA_RUST.md#L585-L645) (`L585–L645`) e [../stack/MOTOR.md](../stack/MOTOR.md) | `web/` e `mic_presets` |
| Matemática DSP, `Processador` e smoothing | [../stack/DSP.md](../stack/DSP.md) e [NOVO-EFEITO.md](NOVO-EFEITO.md) | `mic_dispositivos` |
| Captura WASAPI, VB-Cable, Linux e `unsafe` | [../stack/DISPOSITIVOS.md](../stack/DISPOSITIVOS.md), [../funcionalidades/LINUX.md](../funcionalidades/LINUX.md) e [GUIA_RUST.md](GUIA_RUST.md#L924-L939) (`L924–L939`) | `web/` e EQ |
| Equalizador do PC | [../funcionalidades/MIXER_FONES.md](../funcionalidades/MIXER_FONES.md) | Cadeia do microfone |
| Atualização, páginas e avisos | [../funcionalidades/ATUALIZACAO.md](../funcionalidades/ATUALIZACAO.md) e [../funcionalidades/INTERFACE.md](../funcionalidades/INTERFACE.md) | DSP |
| DeepFilterNet e supressão de ruído por IA | [../stack/IA_RUIDO.md](../stack/IA_RUIDO.md) | Presets e UI |
| Serialização e migração de presets | [GUIA_RUST.md](GUIA_RUST.md#L732-L742) (`L732–L742`) e [../funcionalidades/PRESETS.md](../funcionalidades/PRESETS.md) | WASAPI |
| Comandos Tauri, eventos, `Channel` e `tauri-specta` | [GUIA_RUST.md](GUIA_RUST.md#L743-L838) (`L743–L838`) e [../stack/APP_TAURI.md](../stack/APP_TAURI.md) | Matemática interna de DSP |
| React 19, medidores em `<canvas>` e design de controles | [GUIA_RUST.md](GUIA_RUST.md#L839-L854) (`L839–L854`), [DESIGN.md](DESIGN.md) e [../stack/FRONTEND.md](../stack/FRONTEND.md) | Crates `mic_*` |
| Testes (`proptest`, `assert_no_alloc`) e benchmarks | [GUIA_RUST.md](GUIA_RUST.md#L855-L923) (`L855–L923`) e [../ops/TESTES_E_BENCH.md](../ops/TESTES_E_BENCH.md) | Frontend |
| Lints, `justfile`, build `.msi` e CI | [GUIA_RUST.md](GUIA_RUST.md#L951-L1067) (`L951–L1067`) e `docs/ops/` | Código de negócio |
| Registrar roadmap ou melhoria pontual | [../progresso/README.md](../progresso/README.md) e [../progresso/melhorias/README.md](../progresso/melhorias/README.md) | Código-fonte |
