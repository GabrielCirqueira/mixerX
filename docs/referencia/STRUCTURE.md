# Árvore de Diretórios do Repositório (`STRUCTURE`)

Mapa estrutural completo do MixerX e grafo de dependências entre camadas.

---

## 1. Estrutura do Repositório

```text
mixerX/
├── Cargo.toml                  Workspace Rust: membros, dependências, lints e perfis
├── Cargo.lock                  Versões exatas travadas (commitado)
├── README.md                   Apresentação rápida do projeto
├── ROADMAP.md                  (Criado a cada lote ativo a partir do ROADMAP.TEMPLATE.md)
├── rustfmt.toml                Regras do formatador Rust
├── crates/
│   ├── dsp/                    Matemática pura de áudio (zero I/O, zero Tauri/cpal); pacote `dsp`
│   │   ├── src/                lib.rs, erro.rs, unidades.rs, processador.rs, filtros/, dinamica/, eq/, ruido/, saida/, voz/
│   │   ├── tests/              Testes de sinal, limites, proptest e assert_no_alloc
│   │   └── benches/            Benchmarks Criterion (< 3 ms por bloco)
│   ├── motor/                  Cadeia, enum Efeito, voz, saída, AtomicF32, filas rtrb e triple_buffer
│   ├── dispositivos/           cpal (WASAPI no Windows, PulseAudio no Linux), cabo virtual, reconexão
│   └── presets/                Presets do microfone e do equalizador do PC, JSON e migração
├── app/                        Shell Desktop Tauri 2 (Composition Root)
│   ├── capabilities/           Permissões mínimas da janela principal
│   ├── icons/                  Ícones .png e .ico do aplicativo e bandeja
│   ├── src/                    lib.rs, estado.rs, atualizacao.rs, saida/, comandos/
│   └── tauri.conf.json         Configuração de build, janela e CSP estrita
├── web/                        Frontend React 19 + TypeScript + Vite
│   ├── src/
│   │   ├── bindings/           Gerado por tauri-specta (não editar manualmente)
│   │   ├── features/           entrada/, efeitos/, presets/, saida/, vozes/, atualizacao/, …
│   │   ├── layouts/            Cabeçalho, menu, Início não fica aqui: páginas em paginas/
│   │   ├── paginas/            Início e as demais páginas do menu
│   │   └── shared/             Controles de áudio (Knob, Fader, Medidor), hooks e formatadores
│   ├── biome.json              Regras de lint e formatação TypeScript/React/CSS
│   ├── package.json
│   └── vite.config.ts          Dev server restrito a 127.0.0.1:5173
├── assets/                     Modelos DeepFilterNet e arquivos .wav de referência
└── docs/                       Documentação completa do projeto
    ├── README.md               Índice geral ("quando abrir cada arquivo")
    ├── guias/                  Padrões obrigatórios de código Rust, estrutura, UI e passo a passo
    ├── stack/                  Como cada camada técnica funciona
    ├── funcionalidades/        Especificação funcional e acústica de cada efeito/módulo
    ├── ops/                    Build, instalador, justfile, qualidade, testes e CI
    ├── referencia/             Enciclopédia técnica, árvore e padrões arquiteturais
    ├── decisoes/               ADRs numerados
    └── progresso/              Histórico paginado do Roadmap e de Melhorias
```

> [!NOTE]
> Os crates publicados são `dsp`, `motor`, `dispositivos` e `presets` (pastas `crates/`). Textos antigos ainda falam em `mic_*`; é o mesmo papel, com o nome curto.

---

## 2. Grafo de Dependências

```mermaid
flowchart TD
    WEB["web (React 19 + TypeScript)"] -->|invoke / listen / Channel| APP["app (Tauri 2)"]
    APP --> MOTOR["motor"]
    APP --> DISP["dispositivos"]
    APP --> PRESETS["presets"]
    MOTOR --> DSP["dsp"]
    MOTOR --> PRESETS
    PRESETS --> DSP
```

- As setas apontam **sempre para dentro** (rumo ao domínio puro `mic_dsp`).
- Ciclos de dependência são proibidos pelo Cargo e pela arquitetura.
