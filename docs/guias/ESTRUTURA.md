# Estrutura de Crates, Módulos e Visibilidade

Guia objetivo de organização física do código Rust e TypeScript no MixerX.

---

## 1. Regra do Workspace Plano

> [!IMPORTANT]
> Um único `Cargo.toml` de workspace na raiz. Todos os crates de biblioteca são irmãos diretos dentro de `crates/` e usam o prefixo `mic_` para evitar colisões no namespace plano do Cargo.

```text
mixerX/
├── crates/
│   ├── mic_dsp/            Matemática pura de áudio (&mut [f32])
│   ├── mic_motor/          Cadeia, atômicos, fila rtrb, triple_buffer
│   ├── mic_dispositivos/   Infraestrutura cpal/WASAPI e VB-Cable
│   └── mic_presets/        Configurações serde, disco e migração de versão
├── app/                    Binário Tauri 2 (comandos, bandeja, atalhos, capabilities)
├── web/                    Frontend React 19 + TypeScript + Vite
├── assets/                 Modelos DeepFilterNet e fixtures .wav de teste
└── docs/                   Documentação viva, arquitetura e histórico de progresso
```

> [!NOTE]
> No esqueleto inicial do repositório os diretórios ainda aparecem sem o prefixo `mic_` (`crates/dsp`, `crates/motor`, `crates/dispositivos`, `crates/presets`); ao iniciar o Lote 1 de implementação real, padronize os nomes para `mic_*` conforme o [GUIA_RUST.md](GUIA_RUST.md#2-onde-colocar-cada-arquivo).

---

## 2. Módulos Rust (Proibido `mod.rs`)

- **SEMPRE** use o padrão moderno do Rust 2018+: um arquivo `filtros.rs` ao lado da pasta `filtros/`.
- **PROIBIDO** criar `filtros/mod.rs`. Arquivos `mod.rs` dificultam busca por aba no editor e acumulam lógica indevida.
- **PROIBIDO** criar módulos genéricos como `utils.rs`, `helpers.rs`, `common.rs` ou `misc.rs`. Nomeie pelo conceito de domínio (`unidades.rs`, `suavizacao.rs`, `conversao.rs`).

```text
crates/mic_dsp/src/
├── lib.rs
├── erro.rs
├── unidades.rs
├── processador.rs
├── filtros.rs          <-- declara `pub mod passa_alta; pub mod notch;`
└── filtros/
    ├── passa_alta.rs
    └── notch.rs
```

---

## 3. Visibilidade e Encapsulamento

| Escopo | Quando usar |
| :--- | :--- |
| Privado (padrão) | Campos internos com invariantes, funções auxiliares locais ao módulo |
| `pub(crate)` | Tipos e funções compartilhados entre módulos do **mesmo** crate, mas que não fazem parte do contrato externo |
| `pub` | Apenas a API pública reexportada no `lib.rs` do crate |

- O `lib.rs` funciona exclusivamente como **sumário**: declara `mod ...;` e faz `pub use ...;`, sem implementar algoritmos.
- Newtypes de unidade (`Decibeis`, `Hertz`, `Milissegundos`, `Amostras`) mantêm o campo interno **privado** para obrigar construção validada via `TryFrom` ou constantes.

---

## 4. Organização do Frontend (`web/`)

```text
web/
├── bindings/               Gerado automaticamente por tauri-specta (PROIBIDO editar à mão)
└── src/
    ├── features/           Módulos por domínio: entrada/, efeitos/, presets/, medidores/, configuracoes/
    │   └── {feature}/
    │       ├── api.ts      Único ponto que chama os bindings Tauri da feature
    │       ├── hooks/      TanStack Query / estado derivado de UI
    │       └── components/ Componentes exclusivos da feature
    └── shared/
        ├── components/audio/  Knob, Fader, MedidorCanvas, CurvaEq
        ├── hooks/             useEventoTauri, useCanalTelemetria
        └── utils/             Formatadores de unidades (-45 dB, 80 Hz, 5 ms)
```

- **Regra dos 2+ arquivos:** se um assunto tem dois ou mais arquivos, vive em `features/{feature}/`.
- **Reutilizável em 2+ features:** sobe para `shared/`.
