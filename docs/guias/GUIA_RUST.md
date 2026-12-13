# 🦀 Guia de Padrões — Rust

Este é o guia completo de engenharia Rust deste repositório. Para um resumo rápido com mapa de leitura por faixas de linhas, comece por [PARA-IA.md](PARA-IA.md). Siga na ordem. Não invente pasta, padrão ou biblioteca.

Este guia não é uma tradução de padrões de Symfony, Java ou C#. Ele segue o que a comunidade Rust e as empresas que usam Rust em produção consolidaram:

- **Rust API Guidelines**: convenções oficiais do time de bibliotecas do Rust
- **Pragmatic Rust Guidelines (Microsoft)**: regras de produção para código Rust que escala
- **Comprehensive Rust (Google)**: o curso interno de Rust do Google
- **Clippy e Cargo**: o lint oficial e a configuração por workspace
- **matklad (rust-analyzer)**: organização de workspaces grandes
- **Prática de áudio em tempo real**: as regras usadas em engines de áudio, DAWs e plugins

> [!IMPORTANT]
> **Regra-mãe:** código Rust resolve problemas do jeito Rust. Não porte `Controller/Service/Repository`, herança, injeção de dependência por container, exceções ou getters/setters de outra linguagem. Rust tem tipos, traits, enums, ownership e `Result`, e é com eles que o código se organiza.

---

## Índice

- [0. Antes de escrever uma linha](#0-antes-de-escrever-uma-linha)
- [1. Mapa do sistema](#1-mapa-do-sistema)
- [2. Onde colocar cada arquivo](#2-onde-colocar-cada-arquivo)
- [3. Responsabilidade de cada crate](#3-responsabilidade-de-cada-crate)
- [4. Nomenclatura](#4-nomenclatura)
- [5. Modelagem com tipos](#5-modelagem-com-tipos)
- [6. Erros e panics](#6-erros-e-panics)
- [7. Ownership, borrowing e estado](#7-ownership-borrowing-e-estado)
- [8. Traits, enums e extensibilidade](#8-traits-enums-e-extensibilidade)
- [9. Áudio em tempo real](#9-áudio-em-tempo-real)
- [10. Controle de fluxo e tamanho de funções](#10-controle-de-fluxo-e-tamanho-de-funções)
- [11. Constantes e valores mágicos](#11-constantes-e-valores-mágicos)
- [12. Documentação no código](#12-documentação-no-código)
- [13. Logs e telemetria](#13-logs-e-telemetria)
- [14. Serialização e presets](#14-serialização-e-presets)
- [15. Tauri: a ponte com a interface](#15-tauri-a-ponte-com-a-interface)
- [16. Frontend: o lado React da ponte](#16-frontend-o-lado-react-da-ponte)
- [17. Testes e benchmarks](#17-testes-e-benchmarks)
- [18. Unsafe e FFI](#18-unsafe-e-ffi)
- [19. Dependências](#19-dependências)
- [20. Ferramentas e configuração](#20-ferramentas-e-configuração)
- [21. Passo a passo](#21-passo-a-passo)
- [22. Antipadrões: o que é gambiarra em Rust](#22-antipadrões-o-que-é-gambiarra-em-rust)
- [23. Checklist antes de encerrar](#23-checklist-antes-de-encerrar)
- [24. Referências](#24-referências)

---

## 0. Antes de escrever uma linha

1. **Classifique a tarefa pelo crate que ela toca:** `mic_dsp`, `mic_motor`, `mic_dispositivos`, `mic_presets`, `app` ou `web`. Abra só esse crate e o vizinho direto.
2. **Copie o padrão que já existe.** Antes de criar um efeito, abra um efeito pronto. Antes de criar um comando Tauri, abra um comando pronto.
3. **Nomes de domínio em português, sem acento** (`ganho`, `limiar`, `cadeia`, `processar`). Convenções do ecossistema em inglês (`new`, `from_*`, `as_*`, `to_*`, `into_*`, `iter`, `len`, `is_empty`) porque traits e ferramentas esperam esses nomes.
4. **Proibido `unwrap()`, `panic!`, `todo!`, `dbg!` e `println!` fora de testes.** O Clippy barra isso no CI.
5. **A thread de áudio é sagrada:** dentro de `processar()` é proibido alocar, travar (*lock*), fazer I/O, logar ou formatar string. Veja o [§ 9](#9-áudio-em-tempo-real).
6. **Sem comentário que repete o código.** São obrigatórios: `///` em todo item `pub`, `//!` em todo módulo e `// SAFETY:` em todo bloco `unsafe`. Um comentário que explica o porquê de uma decisão não óbvia é permitido.
7. **Testes são obrigatórios para tudo em `mic_dsp` e `mic_motor`.** Sem teste, o efeito não existe.
8. **Importação explícita.** Todo tipo vem por `use` no topo do arquivo. Proibido caminho completo no meio do código (`crate::motor::cadeia::Cadeia::new()`) e `use algo::*`, exceto `use super::*` dentro de `mod tests`.
9. **`unsafe` só no crate `mic_dispositivos`, e sempre com `// SAFETY:`.** Nos outros crates é erro de compilação.
10. **`#[allow(...)]` sempre com motivo:** `#[allow(clippy::cast_precision_loss, reason = "índice de amostra cabe em f32")]`.
11. **Commit e push:** sempre com `just push`. Proibido `Co-Authored-By` ou qualquer assinatura de IA na mensagem.
12. **Antes de encerrar:** `just check` precisa passar (`fmt`, `clippy`, testes, `deny`, `biome`).

---

## 1. Mapa do sistema

```text
┌────────────────────────────── MixerX.exe ──────────────────────────────┐
│                                                                        │
│  web/ (React) ──invoke / listen / Channel──▶ app/ (Tauri, binário)     │
│                                                    │                   │
│                            ┌───────────────────────┼─────────────────┐ │
│                            ▼                       ▼                 ▼ │
│                        mic_motor ──────────▶   mic_dsp   mic_dispositivos
│                            │              (matemática pura) (cpal/WASAPI)
│                            ▼                                           │
│                       mic_presets (serde, disco)                       │
└────────────────────────────────────────────────────────────────────────┘
```

**Direção das dependências** (sempre para dentro, nunca o contrário):

```text
app ──▶ mic_motor ──▶ mic_dsp
 │         │
 │         └────────▶ mic_presets ──▶ mic_dsp (tipos de parâmetro)
 └──▶ mic_dispositivos
```

- `mic_dsp` não depende de nenhum crate do projeto.
- Só o `app` conhece todos. É o único lugar onde as peças são ligadas.
- Se um crate de dentro precisa "chamar" um de fora, isso vira um `trait` definido no crate de dentro e implementado no de fora.

**Fluxo de um efeito novo:**

```text
Tipos de parâmetro (newtypes) → Processador em mic_dsp + testes → Config serde em mic_presets
→ variante no enum Efeito (mic_motor) → Comando Tauri em app → bindings gerados → api.ts → hook → componente
```

**Fluxo do áudio:**

```text
cpal (callback) → mic_motor::Motor::processar_bloco → Cadeia → mic_dsp::* → cpal (saída VB-Cable)
                        ▲ comandos (fila)       │ telemetria (triple buffer)
                        │                       ▼
                  app (thread de controle)    app → Channel → web
```

---

## 2. Onde colocar cada arquivo

### 2.1 Workspace

> [!IMPORTANT]
> Um único `Cargo.toml` de workspace na raiz. Todas as bibliotecas como irmãs em `crates/`, sem pastas aninhadas de crates. O namespace de crates do Cargo é plano, e hierarquias de pastas sempre acabam erradas. Por isso todo crate tem o prefixo `mic_`.

```text
mixerX/
├── Cargo.toml              Workspace: membros, dependências, lints, perfis
├── Cargo.lock              Commitado (é uma aplicação)
├── rust-toolchain.toml     Versão fixa do Rust
├── rustfmt.toml
├── clippy.toml
├── deny.toml               Política de licenças e vulnerabilidades
├── justfile                Comandos do dia a dia
├── crates/
│   ├── mic_dsp/
│   ├── mic_motor/
│   ├── mic_dispositivos/
│   └── mic_presets/
├── app/                    Binário Tauri (fica fora de crates/ por ser o ponto de entrada)
├── web/                    React + TypeScript
├── assets/                 Modelos de IA, .wav de teste
└── docs/                   Documentação viva do projeto
```

### 2.2 Dentro de um crate

```text
crates/mic_dsp/
├── Cargo.toml
├── src/
│   ├── lib.rs              Só declara módulos e reexporta a API pública
│   ├── erro.rs             Enum de erro do crate
│   ├── unidades.rs         Newtypes: Decibeis, Hertz, Milissegundos, Amostras
│   ├── processador.rs      Trait Processador
│   ├── filtros.rs          Declara os submódulos de filtros
│   ├── filtros/
│   │   ├── passa_alta.rs
│   │   └── notch.rs
│   ├── dinamica.rs
│   └── dinamica/
│       ├── gate.rs
│       ├── compressor.rs
│       └── limiter.rs
├── tests/                  Testes de integração (API pública)
│   └── cadeia_completa.rs
└── benches/
    └── processamento.rs
```

| O quê | Onde |
| :--- | :--- |
| Módulo com submódulos | `nome.rs` + pasta `nome/`. **Proibido** `mod.rs` |
| API pública do crate | Reexportada no `lib.rs` com `pub use` |
| Tudo que não é API | `pub(crate)` ou privado. `pub` só no que outro crate usa |
| Enum de erro | `erro.rs` na raiz do crate (um por crate) |
| Tipos de domínio (newtypes) | `unidades.rs` / `tipos.rs` no crate que é dono do conceito |
| Teste unitário | No próprio arquivo, em `#[cfg(test)] mod tests` |
| Teste de integração | `tests/*.rs`: só usa a API pública |
| Benchmark | `benches/*.rs` com `criterion` |
| Fixtures de teste (`.wav`) | `assets/testes/` |

**Proibido:** `utils.rs`, `helpers.rs`, `common.rs` ou `misc.rs`. Todo código tem um dono de domínio. Se não tem, o domínio ainda não foi entendido.

### 2.3 O `lib.rs`

O `lib.rs` é o sumário do crate: declara módulos e expõe a API. Ele não tem lógica.

```rust
//! Processadores de sinal de áudio: filtros, dinâmica, equalização e medição.
//!
//! Tudo aqui é matemática pura sobre `&mut [f32]`, sem I/O e sem alocação em `processar`.

mod dinamica;
mod erro;
mod filtros;
mod processador;
mod unidades;

pub use dinamica::{Compressor, Gate, Limiter};
pub use erro::ErroDsp;
pub use filtros::{Notch, PassaAlta};
pub use processador::Processador;
pub use unidades::{Amostras, Decibeis, Hertz, Milissegundos};
```

---

## 3. Responsabilidade de cada crate

| Crate | Faz | Não faz |
| :--- | :--- | :--- |
| `mic_dsp` | Matemática de sinal: filtros, dinâmica, EQ, medição. Recebe `&mut [f32]` e altera no lugar | I/O, threads, logs, serde de arquivo, conhecer `cpal` ou Tauri, alocar em `processar` |
| `mic_motor` | Monta e troca a cadeia, gerencia parâmetros atômicos, fila de comandos, telemetria, callback de áudio | Abrir dispositivo, ler arquivo, falar com a interface |
| `mic_dispositivos` | Listar, abrir e reconectar dispositivos (`cpal`/WASAPI), detectar o VB-Cable. Único crate com `unsafe` permitido | Processar áudio, conhecer presets |
| `mic_presets` | Structs de configuração `serde`, leitura e escrita em disco, migração de versão, valores padrão | Processar áudio, conhecer a interface |
| `app` | Inicializar tudo, comandos Tauri, eventos, bandeja, atalhos, ligar as peças, converter erros para a interface | Regra de áudio, matemática de DSP, lógica que deveria estar num crate de domínio |
| `web` | Interface: mostrar estado, enviar comandos, desenhar medidores | Calcular áudio, guardar estado que é do Rust |

Os comandos Tauri têm lógica zero: convertem a entrada em tipos de domínio, chamam um método do motor ou dos presets e convertem o resultado. Se um comando passa de ~15 linhas, a lógica está no lugar errado.

---

## 4. Nomenclatura

### 4.1 Caixa (obrigatória, segue o RFC 430)

| Item | Estilo | Exemplo |
| :--- | :--- | :--- |
| Crate | `snake_case` com prefixo | `mic_dsp` |
| Módulo e arquivo | `snake_case` | `passa_alta.rs` |
| Tipo, trait, enum | `PascalCase` | `PassaAlta`, `Processador`, `TipoFiltro` |
| Variante de enum | `PascalCase` | `TipoFiltro::PassaAlta` |
| Função e método | `snake_case`, verbo no infinitivo | `processar`, `definir_limiar`, `carregar_preset` |
| Variável e campo | `snake_case`, substantivo | `taxa_amostragem`, `limiar` |
| Constante e `static` | `SCREAMING_SNAKE_CASE` com unidade | `ATAQUE_PADRAO_MS` |
| Genérico | Uma letra maiúscula ou nome curto | `T`, `P: Processador` |
| Lifetime | Curto, minúsculo | `'a`, `'bloco` |

Sem acento em identificador (`ganho`, não `ganhô`; `funcao`, não `função`). O lint `non_ascii_idents` barra isso.

### 4.2 Métodos: convenções do Rust

| Tipo de método | Convenção | Exemplo |
| :--- | :--- | :--- |
| Construtor principal | `new` | `Gate::new(config)` |
| Construtor alternativo | `from_*` / `with_*` | `Cadeia::from_preset(&preset)` |
| Conversão grátis, empresta | `as_*` | `amostras.as_slice()` |
| Conversão com custo | `to_*` | `decibeis.to_linear()` |
| Conversão que consome | `into_*` | `preset.into_config()` |
| Getter | Nome do campo, sem `get_` | `gate.limiar()` |
| Setter (quando existir) | `definir_*` | `gate.definir_limiar(limiar)` |
| Predicado de domínio | `esta_*`, `tem_*`, `pode_*` | `efeito.esta_ativo()`, `nivel.tem_clipping()` |
| Predicado que espelha a `std` | O nome da `std` | `is_empty()` |
| Iteradores | `iter`, `iter_mut`, `into_iter` | `cadeia.iter()` |

### 4.3 Nomes descritivos, sem gagueira

- **Descritivo:** `taxa_amostragem`, `tempo_ataque`, `bloco_entrada`. Nunca `tx`, `t`, `buf2`, `dados`, `tmp`, `info`.
- **Sem repetir o módulo:** `dsp::filtros::PassaAlta`, não `dsp::filtros::FiltroPassaAlta`. `presets::carregar`, não `presets::carregar_preset`. O caminho já dá contexto.
- **Exceção aceita:** variáveis de laço matemático curtas e convencionais (`i`, `n`, `x`) somente dentro de funções de DSP de poucas linhas.

---

## 5. Modelagem com tipos

**Princípio:** torne estados inválidos impossíveis de representar. Em Rust, o compilador é a primeira camada de validação. O que puder ser checado por tipo não vira `if` em tempo de execução.

### 5.1 Newtypes para unidades (obrigatório)

Nunca passe `f32` solto entre funções quando ele tem unidade. Confundir dB com valor linear, ou ms com amostras, é o bug número 1 de áudio.

```rust
//! Unidades físicas usadas em toda a cadeia de áudio.

use crate::erro::ErroDsp;

const DECIBEIS_MINIMO: f32 = -120.0;
const DECIBEIS_MAXIMO: f32 = 24.0;

/// Nível em decibéis relativo ao fundo de escala (dBFS).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Decibeis(f32);

impl Decibeis {
    /// Nível usado como silêncio absoluto.
    pub const SILENCIO: Self = Self(DECIBEIS_MINIMO);

    /// Converte para fator de ganho linear.
    #[must_use]
    pub fn to_linear(self) -> f32 {
        10.0_f32.powf(self.0 / 20.0)
    }

    /// Valor numérico em dB.
    #[must_use]
    pub const fn valor(self) -> f32 {
        self.0
    }
}

impl TryFrom<f32> for Decibeis {
    type Error = ErroDsp;

    fn try_from(valor: f32) -> Result<Self, Self::Error> {
        if !valor.is_finite() {
            return Err(ErroDsp::ValorNaoFinito);
        }
        if !(DECIBEIS_MINIMO..=DECIBEIS_MAXIMO).contains(&valor) {
            return Err(ErroDsp::DecibeisForaDaFaixa { valor });
        }
        Ok(Self(valor))
    }
}
```

Tipos obrigatórios: `Decibeis`, `Hertz`, `Milissegundos`, `Amostras`, `TaxaAmostragem`, `GanhoLinear`.

### 5.2 Parse, don't validate

Valide na fronteira, uma vez, e transforme em um tipo que só existe se for válido. Depois disso, ninguém revalida.

- **Fronteiras:** comando Tauri (entrada do usuário), leitura de preset (disco) e abertura de dispositivo.
- O campo interno do newtype é privado. O único jeito de criar é por `TryFrom`, `new` validado ou constante.
- Funções internas recebem `Decibeis`, nunca `f32`. Assim não existe "esqueci de validar".

### 5.3 Enums no lugar de booleanos e strings

```rust
// ❌ Proibido
fn criar_filtro(tipo: &str, passa_alta: bool, ativo: bool) { /* ... */ }

// ✅ Obrigatório
pub enum TipoFiltro { PassaAlta, PassaBaixa, Notch }
pub enum Estado { Ativo, Ignorado }

fn criar_filtro(tipo: TipoFiltro, estado: Estado) { /* ... */ }
```

- Parâmetro `bool` em função pública é proibido. Ninguém sabe o que `processar(bloco, true)` significa.
- Conjunto fechado de valores é sempre `enum`, nunca `String` ou número mágico.
- Estado com dados diferentes por caso vira um `enum` com dados, não uma `struct` com vários `Option`:

```rust
// ❌ Struct com campos que só valem em certos estados
struct Conexao {
    conectado: bool,
    nome: Option<String>,
    erro: Option<String>,
}

// ✅ Cada estado carrega só o que faz sentido
enum Conexao {
    Desconectado,
    Conectado { nome: String },
    Falhou { motivo: ErroDispositivo },
}
```

### 5.4 Typestate (quando a ordem das operações importa)

Quando uma operação só pode acontecer depois de outra, codifique isso no tipo. Exemplo: um processador só pode processar depois de preparado.

```rust
pub struct CadeiaMontada {
    efeitos: Vec<Efeito>,
}

pub struct CadeiaPreparada {
    efeitos: Vec<Efeito>,
    taxa: TaxaAmostragem,
}

impl CadeiaMontada {
    /// Aloca buffers e calcula coeficientes. Consome a cadeia montada.
    #[must_use]
    pub fn preparar(mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras) -> CadeiaPreparada {
        for efeito in &mut self.efeitos {
            efeito.preparar(taxa, bloco_maximo);
        }
        CadeiaPreparada { efeitos: self.efeitos, taxa }
    }
}

impl CadeiaPreparada {
    pub fn processar(&mut self, bloco: &mut [f32]) { /* ... */ }
}
```

`CadeiaMontada` não tem `processar`, então é impossível processar sem preparar. Use typestate só quando a ordem errada for um bug real. Para o resto, um `enum` de estado basta.

### 5.5 Structs: dados × invariantes

| Tipo de struct | Campos | Exemplo |
| :--- | :--- | :--- |
| Dados puros (config, DTO de fronteira) | `pub`, com derives `Debug, Clone, Serialize, Deserialize` | `ConfigGate` |
| Com invariante (regra que precisa valer sempre) | Privados, criados por `new`/`TryFrom`, mudados por métodos de intenção | `Decibeis`, `Gate`, `Cadeia` |

- Todo tipo público implementa `Debug`. Tipos para mostrar ao usuário implementam `Display`.
- Mais de 3 parâmetros opcionais no construtor → `struct` de configuração com `Default`, ou builder.
- Métodos de intenção, não sequência de setters: `gate.abrir()`, `cadeia.substituir_por(nova)`, e não `gate.set_aberto(true); gate.set_contador(0);`.

---

## 6. Erros e panics

### 6.1 Quando usar cada coisa

| Situação | Use |
| :--- | :--- |
| Falha esperada (arquivo não existe, dispositivo sumiu, valor inválido) | `Result<T, Erro>` |
| Bug do programa (invariante interna quebrada, índice impossível) | `panic` via `expect("invariante: ...")`, só fora da thread de áudio |
| Erro em crate de biblioteca (`mic_*`) | Enum próprio com `thiserror` |
| Erro na aplicação (`app`, inicialização) | `anyhow` com `.context()`, ou o erro serializável do comando |
| Erro dentro da thread de áudio | Nunca propaga e nunca dá panic. Faz bypass do efeito e sinaliza pela telemetria |

Panic significa "o programa precisa parar". Não é para reportar erro nem para ser capturado. Erro previsto é `Result`.

### 6.2 Um enum de erro por crate

```rust
//! Erros do acesso a dispositivos de áudio.

use cpal::{BuildStreamError, DevicesError};
use thiserror::Error;

/// Falhas ao listar, abrir ou manter dispositivos de áudio.
#[derive(Debug, Error)]
pub enum ErroDispositivo {
    #[error("Nenhum microfone foi encontrado no sistema.")]
    NenhumaEntradaEncontrada,

    #[error("O cabo virtual (VB-Cable) não está instalado.")]
    CaboVirtualAusente,

    #[error("O dispositivo \"{nome}\" foi desconectado durante a captura.")]
    Desconectado { nome: String },

    #[error("Não foi possível listar os dispositivos de áudio.")]
    FalhaAoListar(#[from] DevicesError),

    #[error("Não foi possível abrir o fluxo de áudio do dispositivo \"{nome}\".")]
    FalhaAoAbrirFluxo {
        nome: String,
        #[source]
        causa: BuildStreamError,
    },
}
```

Regras:

- Mensagem é uma frase completa em português, que pode ser mostrada ao usuário.
- Variante descritiva (`FalhaAoAbrirFluxo`), nunca `Erro1`, `Outro` ou `Generico(String)`.
- Preserve a causa com `#[source]` ou `#[from]`. Proibido `map_err(|_| ...)` que joga fora o erro original, e proibido `.to_string()` do erro de baixo para dentro da mensagem.
- Proibido `Result<T, String>` e `Box<dyn Error>` na API de um crate `mic_*`.
- O erro de um crate não vaza tipos de dependências que o chamador não conhece, exceto como `#[source]`.

### 6.3 Propagação

```rust
pub fn abrir_entrada(nome: &str) -> Result<Entrada, ErroDispositivo> {
    let dispositivo = buscar_por_nome(nome)?;
    let fluxo = dispositivo
        .build_input_stream(&configuracao, ao_receber_bloco, ao_falhar, None)
        .map_err(|causa| ErroDispositivo::FalhaAoAbrirFluxo {
            nome: nome.to_owned(),
            causa,
        })?;
    Ok(Entrada { fluxo })
}
```

- Use `?`. Nada de `match` que só reembrulha o erro.
- O erro é registrado no log **uma única vez**, na fronteira (no comando Tauri ou no `main`). Camadas do meio só propagam. Logar e propagar gera o mesmo erro cinco vezes no log.

---

## 7. Ownership, borrowing e estado

### 7.1 Assinaturas

| Precisa de | Receba | Não receba |
| :--- | :--- | :--- |
| Ler um texto | `&str` | `String`, `&String` |
| Ler uma lista | `&[T]` | `Vec<T>`, `&Vec<T>` |
| Alterar uma lista no lugar | `&mut [T]` | `&mut Vec<T>` (a menos que vá crescer) |
| Um caminho | `impl AsRef<Path>` | `String` |
| Guardar o valor | `T` (por valor, quem chama decide se clona) | `&T` e clonar por dentro |

Retorne valores próprios (`String`, `Vec<T>`, structs). Não retorne referência para dado temporário.

### 7.2 Proibições de estado

- **Proibido** `static mut` e estado global mutável. **Proibido** singleton com `lazy_static`/`OnceLock` para estado de negócio. Dependências são passadas pelo construtor: em Rust, injeção de dependência é passar o valor como argumento.
- **Proibido** `clone()` para calar o borrow checker. Se o compilador reclamou, a estrutura de dados está errada: reorganize a posse, não clone.
- `Arc::clone(&valor)`, nunca `valor.clone()` em `Arc`/`Rc`. Assim fica explícito que é só um contador.
- **Proibido** teia de `Rc<RefCell<T>>` imitando objetos que se referenciam. Use dono único + índices, ou mensagens entre partes.
- **Proibido** `Arc<Mutex<EstadoGigante>>` com tudo dentro. Cada parte de estado tem seu dono e seu mecanismo (atômico, fila, mutex pequeno).

### 7.3 Qual mecanismo de compartilhamento usar

| Dado | Mecanismo |
| :--- | :--- |
| Parâmetro contínuo (slider) entre interface e áudio | `AtomicF32` (crate `atomic_float`) |
| Liga/desliga simples | `AtomicBool` |
| Comando discreto interface → áudio | Fila SPSC `rtrb` |
| Medidores áudio → interface | `triple_buffer` |
| Estado de controle fora da thread de áudio | `Mutex` pequeno (`parking_lot` ou `std`), lock curto, nunca segurado em `.await` |
| Estado em comando Tauri `async` que atravessa `.await` | `tokio::sync::Mutex` |

---

## 8. Traits, enums e extensibilidade

### 8.1 Enum dispatch para conjunto fechado (padrão dos efeitos)

Os efeitos do MixerX são um conjunto conhecido. Em Rust, isso é um `enum`: sem alocação, sem chamada virtual, e o `match` exaustivo obriga a tratar todo efeito novo em todo lugar.

```rust
/// Um efeito da cadeia. Adicionar um efeito = adicionar uma variante.
#[derive(Debug)]
pub enum Efeito {
    PassaAlta(PassaAlta),
    SupressaoRuido(SupressaoRuido),
    Gate(Gate),
    Equalizador(Equalizador),
    Compressor(Compressor),
    Limiter(Limiter),
}

impl Efeito {
    pub fn processar(&mut self, bloco: &mut [f32]) {
        match self {
            Self::PassaAlta(efeito) => efeito.processar(bloco),
            Self::SupressaoRuido(efeito) => efeito.processar(bloco),
            Self::Gate(efeito) => efeito.processar(bloco),
            Self::Equalizador(efeito) => efeito.processar(bloco),
            Self::Compressor(efeito) => efeito.processar(bloco),
            Self::Limiter(efeito) => efeito.processar(bloco),
        }
    }
}
```

**Proibido** `_ =>` em `match` sobre `enum` do próprio projeto. O curinga esconde a variante nova que você esqueceu de tratar (lint `wildcard_enum_match_arm`).

### 8.2 Trait para contrato comum

Todo efeito implementa o mesmo `trait`. É o contrato que testes e benchmarks usam:

```rust
/// Contrato de todo processador de áudio.
pub trait Processador {
    /// Aloca buffers e calcula coeficientes. Roda fora da thread de áudio.
    fn preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras);

    /// Processa um bloco no lugar. Roda na thread de áudio: não aloca, não trava.
    fn processar(&mut self, bloco: &mut [f32]);

    /// Zera o estado interno (envelopes, histórico dos filtros).
    fn resetar(&mut self);

    /// Atraso que este processador adiciona.
    fn latencia(&self) -> Amostras {
        Amostras::ZERO
    }
}
```

### 8.3 Quando criar um trait

Crie `trait` só quando houver:

1. Duas ou mais implementações reais (ex.: `FonteAudio` com `cpal` real e com arquivo `.wav` nos testes), ou
2. Uma fronteira que precisa ser substituída em teste (dispositivo, relógio, disco), ou
3. Inversão de dependência entre crates (o crate de dentro define e o de fora implementa).

**Proibido** `trait` com uma implementação só "para o futuro". **Proibido** hierarquia de traits imitando herança (`trait Base`, `trait Intermediario: Base`, …).

### 8.4 Genérico × `dyn`

| Situação | Use |
| :--- | :--- |
| Caminho quente (áudio), tipo conhecido em compilação | Genérico `<P: Processador>` ou `enum` |
| Coleção heterogênea, plugins externos, fora do caminho quente | `Box<dyn Processador>` |
| Parâmetro de função simples | `impl Trait` |

---

## 9. Áudio em tempo real

> [!IMPORTANT]
> O callback de áudio tem cerca de **10 ms** para devolver cada bloco. Se atrasar uma vez, sai um estalo. Tudo que pode demorar um tempo imprevisível é proibido dentro dele.

### 9.1 Proibido na thread de áudio

| Proibido | Por quê | Alternativa |
| :--- | :--- | :--- |
| `Vec::new`, `push` que realoca, `Box::new`, `String`, `format!`, `to_string` | Alocação pode travar no alocador do sistema | Pré-alocar em `preparar()` |
| Soltar (`drop`) `Vec`/`Box`/`String` | Desalocação também trava | Devolver o objeto por uma fila para outra thread soltar |
| `Mutex`, `RwLock`, `lock()`, até `try_lock` | Pode esperar a outra thread | Atômicos e filas lock-free |
| `println!`, `tracing::*`, escrita em arquivo | I/O bloqueia | Contadores na telemetria |
| `unwrap`, `expect`, `panic!`, indexação que pode estourar | Panic no callback derruba o áudio | Iteradores, `get()`, bypass em caso de falha |
| Canais `std::sync::mpsc` / `crossbeam` sem garantia lock-free | Podem alocar ou travar | `rtrb` |
| `async`/`.await` | Não pertence ao callback | Nada de `async` no áudio |

### 9.2 O ciclo do callback

```rust
use std::mem;

impl Motor {
    /// Chamado pelo callback do dispositivo a cada bloco.
    pub fn processar_bloco(&mut self, bloco: &mut [f32]) {
        self.aplicar_comandos_pendentes();
        self.cadeia.processar(bloco);
        self.telemetria.publicar(Medicao::de(bloco));
    }

    fn aplicar_comandos_pendentes(&mut self) {
        while let Ok(comando) = self.comandos.pop() {
            match comando {
                Comando::SubstituirCadeia(nova) => {
                    let antiga = mem::replace(&mut self.cadeia, nova);
                    self.descarte.enviar(antiga);
                }
                Comando::DefinirBypass(estado) => self.bypass = estado,
            }
        }
    }
}
```

- A cadeia nova é montada e preparada **fora** da thread de áudio e chega pronta pela fila.
- A cadeia antiga volta por outra fila (`descarte`) e é solta na thread de controle.
- Parâmetros contínuos são lidos dos atômicos dentro de `processar` com `Ordering::Relaxed`, porque cada valor é independente e não ordena outros dados.

### 9.3 Saúde do sinal

- Suavize todo parâmetro contínuo (ganho, frequência, limiar) ao longo de alguns ms. Salto brusco gera clique.
- Proteja contra `NaN` e infinito: se a saída de um efeito não for finita, zere o estado do efeito e faça bypass naquele bloco.
- Denormais: ative *flush-to-zero* na thread de áudio. Números subnormais deixam o processamento dezenas de vezes mais lento.
- O **limiter** é sempre o último da cadeia e não pode ser desligado.

### 9.4 Fiscalização automática

Em debug e nos testes, o callback roda dentro de `assert_no_alloc`. Qualquer alocação acidental derruba o teste na hora, em vez de virar um estalo raro em produção (veja o [§ 17.4](#174-teste-de-não-alocação)).

---

## 10. Controle de fluxo e tamanho de funções

- **Retorno cedo:** `?`, `let ... else` e guard clauses. Evite `else` depois de `return`.
- **Guard clauses em ordem de custo:** checagens locais primeiro, depois memória, depois disco ou dispositivo.
- **No máximo 2 níveis de indentação** dentro de uma função. O corpo do laço vira função nomeada.
- **Função com até ~50 linhas** (o Clippy avisa a partir de 60). Passou disso, extraia passos com nome.
- **No máximo 5 parâmetros.** Passou disso, crie uma `struct` de entrada.
- **Prefira iteradores** (`iter().zip()`, `chunks_exact`) a índices. Eles eliminam checagem de limite e o risco de panic.

```rust
// ✅ Guard clause com let-else
pub fn carregar(caminho: &Path) -> Result<Preset, ErroPreset> {
    let Some(extensao) = caminho.extension() else {
        return Err(ErroPreset::ExtensaoAusente);
    };
    if extensao != EXTENSAO_PRESET {
        return Err(ErroPreset::ExtensaoInvalida);
    }

    let conteudo = fs::read_to_string(caminho)?;
    Ok(serde_json::from_str(&conteudo)?)
}
```

---

## 11. Constantes e valores mágicos

- Todo número ou texto de comportamento vira `const` com nome, mesmo que apareça uma vez.
- O nome carrega a unidade: `TEMPO_ATAQUE_PADRAO_MS`, `FREQUENCIA_CORTE_PADRAO_HZ`, `TETO_LIMITER_DBFS`, `TAMANHO_BLOCO_AMOSTRAS`.
- A constante fica no módulo que a usa. Só sobe para um módulo comum se dois módulos usarem.
- Se o valor foi escolhido por um motivo (norma, limite do hardware, ouvido), um comentário curto explica o porquê:

```rust
// Abaixo de 20 Hz não há voz; cortar aqui remove ronco de mesa e vento sem afetar o timbre.
const FREQUENCIA_CORTE_PADRAO_HZ: f32 = 80.0;
const TETO_LIMITER_DBFS: f32 = -1.0;
const TAXA_AMOSTRAGEM_PADRAO_HZ: u32 = 48_000;
```

- Use separador de milhar em literais (`48_000`) e sufixo de tipo quando ajudar (`1.0_f32`).
- Fórmulas clássicas (`20.0 * log10(x)`) podem usar o número direto, mas a função tem nome (`to_decibeis`).

---

## 12. Documentação no código

| O quê | Obrigatório |
| :--- | :--- |
| Todo módulo | `//!` no topo: uma frase do que o módulo é |
| Todo item `pub` | `///` com a primeira frase em uma linha (até ~15 palavras) |
| Função que retorna `Result` | Seção `# Erros` dizendo quando falha |
| Função que pode dar panic | Seção `# Panics` dizendo quando |
| Bloco `unsafe` | `// SAFETY:` explicando por que é seguro |
| Função de DSP com fórmula | Referência da fórmula (ex.: *Audio EQ Cookbook*) |

```rust
/// Carrega um preset do disco e migra para a versão atual se necessário.
///
/// # Erros
///
/// Retorna [`ErroPreset::ArquivoNaoEncontrado`] se o caminho não existir e
/// [`ErroPreset::FormatoInvalido`] se o JSON não corresponder a nenhuma versão conhecida.
pub fn carregar(caminho: &Path) -> Result<Preset, ErroPreset> { /* ... */ }
```

**Proibido:** comentário que repete o código (`// incrementa o contador`), código comentado e `TODO` sem tópico do roadmap (`// TODO(#42): ...` é aceito).

---

## 13. Logs e telemetria

Logs com `tracing`, sempre com campos estruturados, nunca texto montado com `format!`:

```rust
tracing::info!(dispositivo = %nome, taxa_hz = taxa, "dispositivo.entrada.aberto");
tracing::error!(erro = %erro, "preset.carregar.falhou");
```

- **Nome do evento:** `componente.operacao.estado` (`dispositivo.entrada.aberto`, `preset.salvar.falhou`).
- **Níveis:** `error` (algo falhou e o usuário percebe), `warn` (algo inesperado com recuperação), `info` (ciclo de vida: abriu, trocou, fechou), `debug`/`trace` (diagnóstico).
- **Zero log na thread de áudio.** O áudio publica contadores (blocos com bypass, `NaN` detectado, overrun) na telemetria. A thread de controle lê esses números e decide se loga.
- O inscritor (`tracing-subscriber`) é configurado só no `app`. Bibliotecas só emitem eventos.

---

## 14. Serialização e presets

- Configs e presets são structs `serde` em `mic_presets`, separadas dos processadores (`ConfigGate` → dados; `Gate` → processador).
- Todo preset tem campo `versao`. Ao ler uma versão antiga, uma função `migrar_vN_para_vN1` converte passo a passo. Nunca quebre preset salvo de usuário.
- Campo novo recebe `#[serde(default)]` para presets antigos continuarem abrindo.
- Tipos que cruzam para o frontend usam `#[serde(rename_all = "camelCase")]`. Tipos internos não precisam.
- **Proibido** montar JSON à mão (`format!("{{\"ganho\": {}}}", ...)`) e **proibido** `serde_json::Value` como tipo de domínio.
- Converter config em processador é uma função explícita, na fronteira: `Gate::from_config(&config)` (ou `impl From<&ConfigGate> for Gate`).

---

## 15. Tauri: a ponte com a interface

### 15.1 Estrutura do `app`

```text
app/
├── Cargo.toml
├── tauri.conf.json
├── capabilities/
│   └── principal.json      Só os comandos e plugins que a janela usa
└── src/
    ├── main.rs             Só chama app::executar()
    ├── lib.rs              Builder do Tauri: plugins, estado, registro de comandos
    ├── estado.rs           EstadoApp: handles do motor e dos presets
    ├── erro.rs             ErroComando (serializável)
    ├── eventos.rs          Nomes e payloads dos eventos
    ├── telemetria.rs       Thread que lê o triple buffer e envia pelo Channel
    └── comandos/
        ├── dispositivos.rs
        ├── efeitos.rs
        └── presets.rs
```

### 15.2 Comandos

```rust
//! Comandos de controle dos efeitos.

use mic_dsp::Decibeis;
use tauri::State;

use crate::erro::ErroComando;
use crate::estado::EstadoApp;

/// Define o limiar do noise gate.
#[tauri::command]
#[specta::specta]
pub fn definir_limiar_gate(estado: State<'_, EstadoApp>, limiar_db: f32) -> Result<(), ErroComando> {
    let limiar = Decibeis::try_from(limiar_db)?;
    estado.parametros().gate().definir_limiar(limiar);
    Ok(())
}
```

- Um arquivo por contexto em `comandos/`. Todos registrados em um lugar só (`lib.rs`).
- Lógica zero: converter entrada → chamar domínio → converter saída.
- Sempre `Result<T, ErroComando>`. Nunca `Result<T, String>`.
- Comando com I/O (disco, listar dispositivos) é `async`. Comando que só mexe em atômico é síncrono.
- O tipo em `State<'_, T>` precisa ser exatamente o registrado com `.manage()`. Se registrou `Mutex<T>`, peça `State<'_, Mutex<T>>`, senão dá panic em execução.

### 15.3 Erro do comando

```rust
/// Erro entregue à interface: código estável e mensagem pronta para exibir.
#[derive(Debug, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ErroComando {
    codigo: CodigoErro,
    mensagem: String,
}

impl From<ErroDispositivo> for ErroComando {
    fn from(erro: ErroDispositivo) -> Self {
        tracing::error!(erro = ?erro, "comando.dispositivo.falhou");
        Self {
            codigo: CodigoErro::Dispositivo,
            mensagem: erro.to_string(),
        }
    }
}
```

O erro é registrado no log aqui, na fronteira, uma vez, com a cadeia de causas. A interface recebe só a frase.

### 15.4 Eventos e canais

| Mecanismo | Quando | Exemplo |
| :--- | :--- | :--- |
| Comando | A interface pede, o Rust responde | `definir_limiar_gate` |
| Evento | O Rust avisa algo que aconteceu sozinho | `dispositivo:desconectado`, `preset:trocado` |
| `Channel` | Fluxo contínuo de dados | Medidores a 30–60 Hz |

- Nomes de evento em `contexto:acontecimento`, definidos como constantes em `eventos.rs`. Proibido string solta.
- Payload de evento é uma `struct` com `Serialize`, nunca tupla ou JSON solto.

### 15.5 Tipos gerados

Os tipos TypeScript e as funções de `invoke` são gerados a partir do Rust com `tauri-specta`, num `web/bindings/` que não se edita à mão. Mudou uma struct no Rust, o TypeScript quebra na compilação. **Proibido** escrever à mão no frontend um tipo que vem do Rust.

### 15.6 Segurança

- Capabilities mínimas: a janela só tem permissão para os comandos e plugins que usa.
- Nenhum comando aceita caminho de arquivo arbitrário vindo da interface. O Rust decide onde ficam os presets.

---

## 16. Frontend: o lado React da ponte

O `web/` segue o guia de React do projeto (Chakra, features, sem `useEffect` desnecessário, TanStack Query). O que muda por causa do Tauri:

| Regra | Como |
| :--- | :--- |
| Chamadas ao Rust | Só em `features/{feature}/api.ts`, usando as funções geradas em `web/bindings/`. Sem Axios |
| Dados que o Rust devolve | TanStack Query, como antes (`invoke` devolve `Promise`) |
| Eventos do Rust | Hook global `useEventoTauri` em `shared/hooks/` (encapsula o `listen` e a limpeza) |
| Medidores e espectro | `<canvas>` + `useRef` + `requestAnimationFrame`. **Proibido** `useState` a 60 fps |
| Estado de áudio (parâmetros) | A fonte da verdade é o Rust. A interface mostra e envia, mas não guarda uma cópia que pode divergir |
| Controles de áudio | Componentes reutilizáveis em `shared/components/audio/` (`Knob`, `Fader`, `Medidor`) |
| Unidades na tela | Sempre visíveis (`-45 dB`, `80 Hz`, `5 ms`) e formatadas por utilitário em `shared/utils/` |

---

## 17. Testes e benchmarks

### 17.1 Onde

| Tipo | Onde | Testa |
| :--- | :--- | :--- |
| Unitário | `#[cfg(test)] mod tests` no próprio arquivo | Detalhe interno de uma função |
| Integração | `crates/*/tests/*.rs` | A API pública do crate, como outro crate usaria |
| Propriedade | `proptest` dentro de unitário ou integração | Regras que valem para qualquer entrada |
| Áudio real | `tests/` com `.wav` de `assets/testes/` | Cadeia completa contra uma referência |
| Benchmark | `benches/*.rs` com `criterion` | Tempo por bloco |

Rode com `cargo nextest` (mais rápido e isola cada teste).

### 17.2 O que testar em todo efeito

1. **Sinal conhecido:** seno de 30 Hz no passa-alta de 80 Hz sai atenuado; seno de 1 kHz passa intacto.
2. **Limites:** o limiter nunca passa do teto; o gate zera abaixo do limiar.
3. **Robustez:** silêncio, valor máximo, `NaN` na entrada → a saída é sempre finita.
4. **Estado:** `resetar()` volta ao comportamento inicial.

### 17.3 Proibido teste tautológico

Teste que repete a constante ou espelha a implementação não testa nada:

```rust
// ❌ Só repete a constante
assert_eq!(TETO_LIMITER_DBFS, -1.0);

// ✅ Testa uma propriedade do comportamento
proptest! {
    #[test]
    fn limiter_nunca_ultrapassa_o_teto(amostras in vec(-10.0_f32..10.0, 480)) {
        let mut bloco = amostras;
        let mut limiter = limiter_preparado();

        limiter.processar(&mut bloco);

        let teto = Decibeis::try_from(TETO_LIMITER_DBFS).unwrap().to_linear();
        prop_assert!(bloco.iter().all(|amostra| amostra.abs() <= teto));
    }
}
```

(`unwrap` é permitido em teste.)

### 17.4 Teste de não alocação

```rust
use assert_no_alloc::{AllocDisabler, assert_no_alloc};

#[global_allocator]
static ALOCADOR: AllocDisabler = AllocDisabler;

#[test]
fn processar_cadeia_completa_nao_aloca() {
    let mut cadeia = cadeia_completa_preparada();
    let mut bloco = vec![0.25_f32; TAMANHO_BLOCO_AMOSTRAS];

    assert_no_alloc(|| cadeia.processar(&mut bloco));
}
```

### 17.5 Orçamento de desempenho

A cadeia inteira processa um bloco de 480 amostras (10 ms a 48 kHz) em **menos de 3 ms** num CPU médio. O benchmark está no CI. Uma regressão acima de 20% bloqueia o merge.

---

## 18. Unsafe e FFI

- `unsafe` só é aceito por três motivos: FFI (APIs do Windows), abstração nova que não dá para fazer em Rust seguro, ou desempenho medido com benchmark.
- Só no crate `mic_dispositivos`. Nos outros, o lint `unsafe_code = "deny"` impede.
- Todo bloco tem `// SAFETY:` explicando quais condições garantem que ele é seguro.
- O `unsafe` fica escondido atrás de uma função segura e pequena. Quem usa o crate nunca vê `unsafe`.
- Código *unsound* (código "seguro" que pode causar comportamento indefinido) nunca é aceitável, sem exceção.

```rust
// SAFETY: `ponteiro` veio de `CoTaskMemAlloc` na chamada acima, não é nulo
// (checado na linha anterior) e é liberado exatamente uma vez aqui.
unsafe { CoTaskMemFree(Some(ponteiro.cast())) };
```

---

## 19. Dependências

- Toda versão declarada só em `[workspace.dependencies]`. Os crates usam `nome.workspace = true`.
- Toda dependência nova é justificada no PR: por que ela, e por que não dá com o que já temos.
- **Proibido** versão curinga (`*`) e dependência de git sem tag fixa.
- Ative só as features que usa (`default-features = false` quando fizer sentido). Features do projeto são aditivas: qualquer combinação precisa compilar.
- `cargo deny` no CI barra licença incompatível, crate com vulnerabilidade conhecida e versões duplicadas.
- O `Cargo.lock` é commitado, porque isto é uma aplicação.

---

## 20. Ferramentas e configuração

### 20.1 `rust-toolchain.toml`

```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
```

Fixe uma versão exata (`channel = "1.NN.0"`) assim que o projeto estabilizar a base. Lints do Clippy mudam entre versões, e o CI precisa ser determinístico. Atualize de propósito, num commit próprio.

### 20.2 `Cargo.toml` do workspace: lints

```toml
[workspace.package]
edition = "2024"
version = "0.1.0"

[workspace.lints.rust]
unsafe_code = "deny"
non_ascii_idents = "deny"
missing_docs = "warn"
missing_debug_implementations = "warn"
unused_qualifications = "warn"
trivial_numeric_casts = "warn"
unused_lifetimes = "warn"
redundant_lifetimes = "warn"

[workspace.lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }

# Proibições do projeto
unwrap_used = "deny"
panic = "deny"
dbg_macro = "deny"
print_stdout = "deny"
print_stderr = "deny"
todo = "warn"
unimplemented = "warn"
expect_used = "warn"

# Disciplina
allow_attributes_without_reason = "deny"
undocumented_unsafe_blocks = "deny"
clone_on_ref_ptr = "warn"
map_err_ignore = "warn"
absolute_paths = "warn"
wildcard_enum_match_arm = "warn"
mod_module_files = "warn"

# Ruído do pedantic em código de DSP
cast_precision_loss = "allow"
cast_possible_truncation = "allow"
must_use_candidate = "allow"
```

Cada crate herda com:

```toml
[lints]
workspace = true
```

O `mic_dispositivos` libera `unsafe` com motivo, no topo do `lib.rs`:

```rust
#![allow(unsafe_code, reason = "FFI com WASAPI e COM do Windows")]
```

### 20.3 `clippy.toml`

```toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
too-many-lines-threshold = 60
too-many-arguments-threshold = 5
```

### 20.4 `rustfmt.toml`

```toml
max_width = 110
use_field_init_shorthand = true
```

(Ordenação e agrupamento de `use` ficam com o padrão do `rustfmt`. Não brigue com o formatador.)

### 20.5 `justfile`

| Comando | Faz |
| :--- | :--- |
| `just dev` | `cargo tauri dev` |
| `just check` | `fmt --check` + `clippy -D warnings` + `nextest` + `deny` + `biome`. Igual ao CI |
| `just fix` | `cargo fmt` + `cargo clippy --fix` + `biome --write` |
| `just test` | `cargo nextest run --workspace` |
| `just bench` | `cargo bench -p mic_dsp` |
| `just bindings` | Regenera `web/bindings/` (`tauri-specta`) |
| `just build` | Instalador de release |
| `just progresso` | Sincroniza o `ROADMAP.md` com `docs/progresso/` |
| `just push` | `git add .` + commit guiado + `push` |

### 20.6 CI (ordem dos portões)

1. `cargo fmt --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo nextest run --workspace`
4. `cargo test --doc` (exemplos da documentação)
5. `cargo deny check`
6. Biome + `tsc` no `web/`
7. `cargo bench` comparado com a base (só na branch principal)
8. `cargo tauri build`

---

## 21. Passo a passo

### 21.1 Novo efeito

1. Ler `docs/funcionalidades/` e um efeito parecido já pronto.
2. **Tipos:** se precisar de unidade nova, criar o newtype em `mic_dsp/src/unidades.rs` com `TryFrom` e testes.
3. **Processador:** `mic_dsp/src/{grupo}/{efeito}.rs`, implementando `Processador`. Alocação só em `preparar()`.
4. **Testes:** sinal conhecido, limites, robustez (`NaN`, silêncio), `resetar()` e a propriedade principal com `proptest`.
5. **Benchmark** em `mic_dsp/benches/`.
6. **Config:** `ConfigEfeito` serde em `mic_presets`, com `Default`, `#[serde(default)]` e a conversão para o processador.
7. **Motor:** nova variante em `Efeito` e tratamento em todo `match`. O compilador aponta onde.
8. **Parâmetros:** atômicos em `mic_motor` para os controles contínuos.
9. **Comandos Tauri** em `app/src/comandos/efeitos.rs`, registrados no `lib.rs`.
10. `just bindings` → `web/features/efeitos/{efeito}/api.ts` → hook → componentes.
11. **Docs:** `docs/funcionalidades/{EFEITO}.md` + tópico no progresso.
12. `just check`.

### 21.2 Novo comando ou tela

1. Definir o contrato: entrada, saída e erros.
2. Tipos de entrada e saída `Serialize`/`Deserialize` + `specta::Type`.
3. A lógica entra no crate de domínio (com teste). O comando só liga as peças.
4. Comando em `app/src/comandos/{contexto}.rs`, registrado e liberado na capability.
5. `just bindings` → `api.ts` → hook → componente → tela.
6. `just check`.

---

## 22. Antipadrões: o que é gambiarra em Rust

| Gambiarra | Por que é ruim | Faça assim |
| :--- | :--- | :--- |
| `.unwrap()` "porque nunca falha" | Um dia falha, e o app fecha sem mensagem | `?`, `let else`, ou `expect("invariante: ...")` se for bug de verdade |
| `.clone()` para calar o compilador | Esconde um problema de posse e custa memória | Reorganizar quem é dono do dado |
| `Result<T, String>` | Perde o tipo, a causa e a possibilidade de tratar o caso | Enum de erro com `thiserror` |
| `Rc<RefCell<...>>` em todo lugar | Recria objetos de Java com panics em execução | Dono único, índices, mensagens |
| `Arc<Mutex<Tudo>>` | Contenção, deadlock, estado global disfarçado | Estado dividido por dono e mecanismo certo |
| Parâmetro `bool` | `configurar(true, false)` é ilegível | Enum com nome |
| `String` para estado ou tipo | Erro de digitação vira bug em execução | Enum |
| `f32` para dB, Hz e ms | Mistura unidades sem o compilador ver | Newtypes |
| Trait com uma implementação "para o futuro" | Abstração sem uso, só ruído | Struct concreta. O trait entra quando surgir a segunda implementação |
| Hierarquia de traits imitando herança | Rust não é orientado a herança | Composição e enums |
| `Deref` para "herdar" métodos | Antipadrão documentado da comunidade | Métodos explícitos ou composição |
| `_ =>` em enum próprio | Esconde a variante nova esquecida | Listar todas as variantes |
| `#[allow(...)]` sem motivo | Silencia um alerta que ninguém revisa | `reason = "..."` ou corrigir |
| `pub` em tudo | Vaza detalhe interno e trava a evolução | `pub(crate)` por padrão |
| `utils.rs` / `helpers.rs` | Vira gaveta de bagunça | Módulo com nome de domínio |
| `mod.rs` gigante | Difícil de achar e de revisar | `nome.rs` + pasta, arquivos pequenos |
| Logar e propagar o mesmo erro | O mesmo erro aparece N vezes no log | Logar uma vez, na fronteira |
| Alocar ou travar no callback | Estalos aleatórios difíceis de reproduzir | [§ 9](#9-áudio-em-tempo-real) inteiro |

---

## 23. Checklist antes de encerrar

### Estrutura
- [ ] O código está no crate certo ([§ 3](#3-responsabilidade-de-cada-crate)) e a direção das dependências foi respeitada
- [ ] Sem `mod.rs`, sem `utils.rs`/`helpers.rs`, sem crate aninhado
- [ ] `pub` só no que outro crate usa; o resto é `pub(crate)` ou privado
- [ ] `lib.rs` só declara módulos e reexporta

### Tipos
- [ ] Unidades com newtype (`Decibeis`, `Hertz`, `Milissegundos`, `Amostras`); nenhum `f32` solto com unidade
- [ ] Validação na fronteira (`TryFrom`); o interior confia no tipo
- [ ] Sem parâmetro `bool` em função pública; conjunto fechado é `enum`
- [ ] Todo tipo público tem `Debug`; os exibíveis têm `Display`

### Erros
- [ ] Zero `unwrap`, `panic!`, `todo!`, `dbg!`, `println!` fora de testes
- [ ] Erro de crate é enum `thiserror` com frase em português e causa preservada
- [ ] Sem `Result<T, String>`, sem `map_err(|_| ...)`
- [ ] Erro logado uma vez, na fronteira

### Tempo real
- [ ] Nada de alocação, drop de heap, lock, log, I/O ou panic em `processar`
- [ ] Alocação só em `preparar()`; objetos antigos soltos fora da thread de áudio
- [ ] Parâmetros contínuos suavizados; saída protegida contra `NaN`
- [ ] Teste `assert_no_alloc` passando

### Código
- [ ] Nomes de domínio em português sem acento; convenções do ecossistema em inglês
- [ ] Getters sem `get_`; predicados `esta_*`/`tem_*`/`pode_*`
- [ ] Sem `_ =>` em enum próprio
- [ ] Funções com até ~50 linhas, até 5 parâmetros, até 2 níveis de indentação
- [ ] Valores de comportamento em `const` com unidade no nome
- [ ] `use` no topo; sem caminho absoluto no meio do código; sem glob
- [ ] Sem `clone()` para calar o borrow checker; `Arc::clone(&x)` explícito
- [ ] `#[allow]` sempre com `reason`

### Documentação e testes
- [ ] `//!` no módulo, `///` em todo `pub`, `# Erros` em todo `Result` público
- [ ] `// SAFETY:` em todo `unsafe` (e `unsafe` só em `mic_dispositivos`)
- [ ] Efeito novo com teste de sinal, limite, robustez e propriedade; nada tautológico
- [ ] Benchmark dentro do orçamento

### Tauri e interface
- [ ] Comando com lógica zero, retornando `Result<T, ErroComando>`
- [ ] `just bindings` rodado; nenhum tipo do Rust escrito à mão no TypeScript
- [ ] Capability atualizada só com o necessário
- [ ] Medidores em canvas, sem `useState` em alta frequência

### Final
- [ ] `just check` passou
- [ ] Documentação de funcionalidade e progresso atualizada

---

## 24. Referências

### Guias de estilo e design
- Rust API Guidelines (checklist): https://rust-lang.github.io/api-guidelines/checklist.html
- Pragmatic Rust Guidelines (Microsoft): https://microsoft.github.io/rust-guidelines/
- Comprehensive Rust (Google): https://google.github.io/comprehensive-rust/
- Rust Style Guide: https://doc.rust-lang.org/nightly/style-guide/
- Rust Design Patterns (padrões e antipadrões): https://rust-unofficial.github.io/patterns/

### Organização e ferramentas
- Large Rust Workspaces (matklad): https://matklad.github.io/2021/08/22/large-rust-workspaces.html
- Seção `[lints]` do Cargo: https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section
- Lista de lints do Clippy: https://rust-lang.github.io/rust-clippy/stable/
- Configuração do Clippy: https://doc.rust-lang.org/clippy/lint_configuration.html
- Effective Rust (CI e ferramentas): https://www.lurklurk.org/effective-rust/

### Erros e tipos
- Make Illegal States Unrepresentable (corrode): https://corrode.dev/blog/illegal-state/
- Parse, don't validate (Comprehensive Rust): https://google.github.io/comprehensive-rust/idiomatic/leveraging-the-type-system/newtype-pattern/parse-don-t-validate.html
- `thiserror`: https://docs.rs/thiserror · `anyhow`: https://docs.rs/anyhow

### Áudio e Tauri
- `assert_no_alloc`: https://docs.rs/assert_no_alloc
- `rtrb` (fila lock-free): https://docs.rs/rtrb
- Tauri 2 (estado e comandos): https://v2.tauri.app/develop/state-management/
- `tauri-specta`: https://github.com/specta-rs/tauri-specta
