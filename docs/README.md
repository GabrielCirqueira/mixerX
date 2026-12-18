# Documentação — MixerX

Índice geral da documentação do MixerX. **IA: comece obrigatoriamente por [guias/PARA-IA.md](guias/PARA-IA.md).**

| Pasta | Responde à pergunta |
| :--- | :--- |
| [guias/](guias/) | *"Como devo escrever código, estruturar crates e construir telas neste repositório?"* |
| [stack/](stack/) | *"Como cada camada técnica (DSP, Motor, WASAPI, IA, Tauri, React) funciona por dentro?"* |
| [funcionalidades/](funcionalidades/) | *"O que cada efeito/recurso faz, com quais parâmetros, posição na cadeia e testes?"* |
| [ops/](ops/) | *"Como rodo comandos, testo, faço benchmark, valido lints e gero o instalador `.msi`?"* |
| [referencia/](referencia/) | *"Onde fica cada peça, quais são as constantes globais e quais padrões usamos?"* |
| [decisoes/](decisoes/) | *"Por que tomamos determinada decisão arquitetural no passado (ADRs)?"* |
| [progresso/](progresso/) | *"O que já foi implementado no roadmap e quais melhorias pontuais foram feitas?"* |

---

## Guias (regras de código e passo a passo)

| Arquivo | Quando abrir |
| :--- | :--- |
| [guias/PARA-IA.md](guias/PARA-IA.md) | **Comece aqui.** Regras inegociáveis, mapa de camadas e tabela de leitura por faixas de linhas |
| [guias/GUIA_RUST.md](guias/GUIA_RUST.md) | Compêndio completo de engenharia Rust e áudio em tempo real (§0 ao §24 — consulte por seção) |
| [guias/ESTRUTURA.md](guias/ESTRUTURA.md) | Organização de crates (`mic_*`), proibição de `mod.rs`, visibilidade e pastas do `web/` |
| [guias/NOVO-EFEITO.md](guias/NOVO-EFEITO.md) | Passo a passo de ponta a ponta para criar um efeito novo (newtypes → DSP → preset → motor → UI) |
| [guias/NOVA-TELA.md](guias/NOVA-TELA.md) | Passo a passo para expor comando Tauri → `tauri-specta` → `api.ts` → hook → componente React |
| [guias/DESIGN.md](guias/DESIGN.md) | Tokens visuais de estúdio, controles de áudio (`Knob`, `Fader`) e medidores em `<canvas>` a 60 fps |

---

## Stack Técnica

| Arquivo | Quando abrir |
| :--- | :--- |
| [stack/DSP.md](stack/DSP.md) | Trait `Processador`, unidades físicas, *smoothing*, proteção contra `NaN`/denormais e ordem da cadeia |
| [stack/MOTOR.md](stack/MOTOR.md) | Comunicação *lock-free* (`AtomicF32`, `rtrb`, `triple_buffer`), `enum Efeito` e troca de cadeia sem estalo |
| [stack/DISPOSITIVOS.md](stack/DISPOSITIVOS.md) | Captura/saída `cpal` (WASAPI e PulseAudio), cabo virtual, reconexão USB e isolamento de `unsafe` |
| [stack/IA_RUIDO.md](stack/IA_RUIDO.md) | Integração do DeepFilterNet3 (`tract`), alinhamento de frames de 10 ms e controle de atenuação |
| [stack/APP_TAURI.md](stack/APP_TAURI.md) | Comandos finos, `ErroComando`, eventos, `Channel` de telemetria, capabilities e CSP |
| [stack/FRONTEND.md](stack/FRONTEND.md) | React 19 dentro do Tauri, `web/bindings/`, TanStack Query e renderização `<canvas>` sem `useState` |

---

## Funcionalidades e Efeitos

| Arquivo | Quando abrir |
| :--- | :--- |
| [funcionalidades/README.md](funcionalidades/README.md) | Modelo fixo de seções para documentar qualquer novo efeito ou módulo do usuário |
| [funcionalidades/SUPRESSAO_RUIDO.md](funcionalidades/SUPRESSAO_RUIDO.md) | Regras, parâmetros, latência e comandos da supressão neural de ruído |
| [funcionalidades/NOISE_GATE.md](funcionalidades/NOISE_GATE.md) | Regras de abertura/hold/release, parâmetros, JSON e testes do Noise Gate |
| [funcionalidades/EQ_PARAMETRICO.md](funcionalidades/EQ_PARAMETRICO.md) | Bandas biquad, tipos de filtro, curva visual e testes do Equalizador Paramétrico |
| [funcionalidades/MIXER_FONES.md](funcionalidades/MIXER_FONES.md) | Equalizador do PC: cadeia, 14 perfis, roteamento e efeito por aplicativo no Linux |
| [funcionalidades/VOZES.md](funcionalidades/VOZES.md) | 36 vozes, inclusive Homem e Mulher, aplicadas depois do perfil |
| [funcionalidades/INTERFACE.md](funcionalidades/INTERFACE.md) | Páginas do menu, Início, avisos e painel Agora |
| [funcionalidades/ATUALIZACAO.md](funcionalidades/ATUALIZACAO.md) | Sino de atualizações, instalação e proxy |
| [funcionalidades/LINUX.md](funcionalidades/LINUX.md) | Aparelhos virtuais, Discord e pacotes no Linux |
| [funcionalidades/PRESETS.md](funcionalidades/PRESETS.md) | Perfis salvos, troca atômica, importação/exportação segura e migração de versão |
| [funcionalidades/MONITOR_E_TESTE.md](funcionalidades/MONITOR_E_TESTE.md) | Monitor nos fones e teste A/B de 10 s |

---

## Operação, Qualidade e Build (`ops/`)

| Arquivo | Quando abrir |
| :--- | :--- |
| [ops/BUILD_E_INSTALADOR.md](ops/BUILD_E_INSTALADOR.md) | Pré-requisitos Windows vs. WSL2, `cargo tauri build`, instaladores `.msi`/`.exe` e assinatura |
| [ops/JUSTFILE.md](ops/JUSTFILE.md) | Atalhos `just dev`, `just check`, `just fix`, `just test`, `just bench`, `just bindings` e `just progresso` |
| [ops/QUALIDADE.md](ops/QUALIDADE.md) | Configuração de `rust-toolchain.toml`, `rustfmt`, lints do `clippy`, `cargo-deny` e Biome |
| [ops/TESTES_E_BENCH.md](ops/TESTES_E_BENCH.md) | `cargo-nextest`, `proptest`, `assert_no_alloc`, fixtures `.wav` e orçamento `< 3 ms` no Criterion |
| [ops/CI.md](ops/CI.md) | Ordem dos 8 portões obrigatórios no GitHub Actions (`windows-latest`) |

---

## Referência e Decisões

| Arquivo | Quando abrir |
| :--- | :--- |
| [referencia/DOCUMENTACAO_TECNICA.md](referencia/DOCUMENTACAO_TECNICA.md) | Enciclopédia geral: stack, parâmetros acústicos (48 kHz / 480 amostras), pastas `%APPDATA%` e convenções |
| [referencia/STRUCTURE.md](referencia/STRUCTURE.md) | Árvore completa de diretórios do projeto e grafo de direção das dependências |
| [referencia/ARCHITECTURE_PATTERNS.md](referencia/ARCHITECTURE_PATTERNS.md) | Hexagonal por crates, *Newtypes*, *Parse don't validate*, *Enum Dispatch*, *Typestate* e *Lock-Free* |
| [decisoes/001-arquitetura-inicial.md](decisoes/001-arquitetura-inicial.md) | ADR 001: escolha de Rust + Tauri 2 + React 19 e regras da thread de áudio |

---

## Progresso, Roadmap e Melhorias

- Guia do fluxo e formato regex do `just progresso`: [progresso/README.md](progresso/README.md)
- Template para abrir novo lote na raiz (`ROADMAP.md`): [progresso/ROADMAP.TEMPLATE.md](progresso/ROADMAP.TEMPLATE.md)
- Índice histórico do Roadmap: [progresso/PROGRESSO_ROADMAP.md](progresso/PROGRESSO_ROADMAP.md)
- Índice e guia de melhorias pontuais (`M1..MN`): [progresso/melhorias/MELHORIAS.md](progresso/melhorias/MELHORIAS.md) e [progresso/melhorias/README.md](progresso/melhorias/README.md)
