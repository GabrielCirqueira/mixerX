# 🎙️ MixerX

Trata o microfone em tempo real no Windows e no Linux: supressão de ruído por IA, gate, EQ, compressor, limiter e ganho. O resultado sai num **microfone virtual** que você escolhe no Discord, no OBS ou em qualquer outro app. O **equalizador do PC** melhora o som que você ouve (música, jogos, vídeos), separado da voz.

```
Microfone real → MixerX (cadeia de efeitos) → microfone virtual → Discord / OBS / jogos
Som do PC     → MixerX (equalizador)        → fones
```

Versão atual: **1.2.5**. Novidades em [CHANGELOG.md](CHANGELOG.md). O mapa da documentação está em [docs/README.md](docs/README.md).

## Instalar e usar

**Windows**

1. Instale o **[VB-Audio Virtual Cable](https://vb-audio.com/Cable/)** (como administrador) e reinicie o PC.
2. Baixe `MixerX_X.Y.Z_x64-setup.exe` na página de [Releases](https://github.com/GabrielCirqueira/mixerX/releases) e instale (não precisa de administrador).
3. No Discord: **Configurações → Voz e vídeo → Dispositivo de entrada: CABLE Output**.

**Linux** (Debian, Ubuntu, Mint, Pop!_OS, ou qualquer distro via AppImage)

1. Instale o `.deb` ou rode o AppImage. Não precisa de VB-Cable: o MixerX cria o microfone virtual.
2. No Discord: **Dispositivo de entrada: MixerX Microfone**.

Nos dois sistemas, desligue a supressão de ruído e o ganho automático do Discord. O primeiro uso guia pelo cabo, pelo microfone, por um perfil e por um teste de 10 s. Fechar a janela deixa o MixerX na bandeja. Se houver versão nova, o sino no topo avisa e instala.

| No dia a dia | Como |
| :--- | :--- |
| Mutar | Botão "Mutar", ícone da bandeja ou atalho global (com aviso "MUTADO" na tela) |
| Segurar para falar | Configure o atalho em Configurações → Atalhos globais |
| Trocar de perfil | Seletor de perfil no topo, menu da bandeja ou atalhos de próximo/anterior |
| Ouvir a própria voz | "Ouvir minha voz" no Início, ou o monitor em Áudio e fones (use fones) |
| Comparar antes/depois | "Testar meu mic": grava 10 s e toca original × tratado |
| Som de música, jogo e vídeo | Equalizador do PC. No Linux dá para deixar um programa (o Discord, por exemplo) sem o efeito |
| Voz diferente | Página Vozes: homem, mulher, esquilo, robô e outras 32 |
| Microfone caiu | O MixerX reconecta sozinho quando ele volta (banner amarelo enquanto isso) |
| Atualizar | Sino no topo. Se a versão for obrigatória, o aviso não deixa adiar |

Presets e configuração ficam em `%APPDATA%\com.cirqueirax.mixerx\` no Windows e em `~/.local/share/com.cirqueirax.mixerx/` no Linux.

---

## Índice

1. [Stack](#1-stack)
2. [Pré-requisitos](#2-pré-requisitos)
3. [Criando o projeto do zero](#3-criando-o-projeto-do-zero)
4. [Estrutura de pastas](#4-estrutura-de-pastas)
5. [Arquitetura](#5-arquitetura)
6. [Regras de ouro](#6-regras-de-ouro)
7. [Comandos do dia a dia](#7-comandos-do-dia-a-dia)
8. [Testes e qualidade](#8-testes-e-qualidade)
9. [Roadmap](#9-roadmap)
10. [Convenções](#10-convenções)

---

## 1. Stack

| Camada | Tecnologia | Papel |
| :--- | :--- | :--- |
| Linguagem do núcleo | **Rust** (stable) | Áudio em tempo real, sem garbage collector |
| App desktop | **Tauri 2** | Janela, bandeja, atalhos globais, auto-start, instalador |
| Interface | **React 19 + TypeScript + Vite** | Mesma base de frontend do CirqueiraX |
| Entrada e saída de áudio | **cpal** (WASAPI) | Captura do mic e saída para o dispositivo virtual |
| DSP | **biquad**, **fundsp**, **dasp** | Filtros, EQ, dinâmica, conversões |
| IA de ruído | **DeepFilterNet** (`deep_filter`) + **tract** | Supressão de ruído |
| Comunicação entre threads | **rtrb**, **triple_buffer**, **atomic_float** | Troca de dados entre a interface e o áudio sem lock |
| Presets | **serde** + **serde_json** | Salvar e carregar configurações |
| Erros e logs | **thiserror**, **anyhow**, **tracing** | Erros tipados e logs estruturados |
| Mic virtual | **VB-Cable** (externo) | "Cano" entre o MixerX e os outros apps |

Referência de organização: o framework [NIH-plug](https://github.com/robbert-vdh/nih-plug), que mostra como separar parâmetros, processadores e interface em apps de áudio em Rust.

---

## 2. Pré-requisitos

Instale no Windows:

1. **Rust:** [rustup.rs](https://rustup.rs) (toolchain `stable-x86_64-pc-windows-msvc`)
2. **Visual Studio Build Tools** com a carga *"Desenvolvimento para desktop com C++"* (o linker MSVC)
3. **WebView2:** já vem no Windows 10 e 11 atualizados
4. **Node.js 22+** e **npm**
5. **VB-Cable:** [vb-audio.com/Cable](https://vb-audio.com/Cable/). Instale como administrador e reinicie o PC.

Confira:

```powershell
rustc --version
cargo --version
node --version
```

Ferramentas extras (opcionais, mas recomendadas):

```powershell
rustup component add clippy rustfmt
cargo install cargo-watch
```

---

## 3. Criando o projeto do zero

### 3.1 Workspace Rust

```powershell
mkdir mic-studio
cd mic-studio
git init
```

Crie o `Cargo.toml` na raiz:

```toml
[workspace]
resolver = "2"
members = [
    "crates/dsp",
    "crates/motor",
    "crates/dispositivos",
    "crates/presets",
    "app",
]

[workspace.package]
version = "0.1.0"
edition = "2021"

[workspace.dependencies]
# Áudio
cpal = "0.15"
biquad = "0.4"
dasp = "0.11"
# Tempo real
rtrb = "0.3"
triple_buffer = "8"
atomic_float = "1"
# Dados e erros
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
anyhow = "1"
tracing = "0.1"
tracing-subscriber = "0.3"

[profile.release]
lto = true
codegen-units = 1
opt-level = 3

# Áudio em debug sem otimização estala, então otimiza até em dev
[profile.dev]
opt-level = 1
```

> Antes de fixar as versões, confira as atuais no [crates.io](https://crates.io).

### 3.2 Crates internos

```powershell
cargo new --lib crates/dsp
cargo new --lib crates/motor
cargo new --lib crates/dispositivos
cargo new --lib crates/presets
```

Em cada `Cargo.toml` interno, use as dependências do workspace:

```toml
[package]
name = "dsp"
version.workspace = true
edition.workspace = true

[dependencies]
biquad.workspace = true
```

### 3.3 App Tauri + frontend

```powershell
npm create tauri-app@latest
# Project name: app
# Frontend: TypeScript / JavaScript → npm → React → TypeScript
```

Depois reorganize:

- mova o frontend gerado (`src/`, `index.html`, `package.json`, `vite.config.ts`, …) para `web/`
- mova `src-tauri/` para `app/`

No `app/tauri.conf.json`, aponte para o frontend:

```json
{
  "build": {
    "beforeDevCommand": "npm --prefix ../web run dev",
    "beforeBuildCommand": "npm --prefix ../web run build",
    "devUrl": "http://localhost:5173",
    "frontendDist": "../web/dist"
  }
}
```

Instale os plugins do Tauri que vamos usar:

```powershell
cd app
cargo add tauri-plugin-global-shortcut tauri-plugin-autostart tauri-plugin-store
```

### 3.4 Primeiro teste

```powershell
cd web
npm install
cd ..
cargo tauri dev
```

Se abrir a janela, o esqueleto está pronto.

---

## 4. Estrutura de pastas

```text
mic-studio/
├── Cargo.toml              Workspace
├── crates/
│   ├── dsp/                Efeitos puros: só matemática, sem I/O, 100% testável
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── processador.rs      Trait Processador
│   │       ├── filtros/            Passa-alta, passa-baixa, notch
│   │       ├── dinamica/           Gate, compressor, limiter, AGC
│   │       ├── eq/                 EQ paramétrico
│   │       ├── ruido/              Adaptador do DeepFilterNet
│   │       └── medicao/            Pico, RMS, espectro (FFT)
│   ├── motor/              Engine: cadeia, threads, filas, parâmetros
│   │   └── src/
│   │       ├── cadeia.rs           Lista de processadores
│   │       ├── parametros.rs       Parâmetros atômicos
│   │       ├── comandos.rs         Enum de comandos (interface → áudio)
│   │       └── telemetria.rs       Medidores (áudio → interface)
│   ├── dispositivos/       Infra: cpal/WASAPI, listar e abrir dispositivos, VB-Cable
│   └── presets/            Modelos serializáveis, valores padrão, migração de versão
├── app/                    Tauri: comandos #[tauri::command], bandeja, atalhos
│   ├── src/
│   │   ├── main.rs
│   │   ├── comandos/
│   │   └── estado.rs
│   └── tauri.conf.json
├── web/                    React + TypeScript
│   └── src/
│       ├── features/       entrada, efeitos, presets, medidores, configuracoes
│       ├── shared/
│       └── api/            Wrappers de invoke() do Tauri
├── assets/                 Modelos de IA, .wav de teste
└── docs/                   Decisões de arquitetura
```

**Direção das dependências** (sempre para dentro):

```
app ──▶ motor ──▶ dsp
 │        │
 │        └──▶ presets
 └──▶ dispositivos
```

O `dsp` não depende de nada do projeto. O `app` é o único que conhece tudo.

---

## 5. Arquitetura

### 5.1 Duas threads e nenhuma memória compartilhada com lock

```
┌──────────────────────┐   comandos (rtrb)       ┌──────────────────────┐
│  Thread da interface │ ──────────────────────▶ │   Thread de áudio    │
│  (Tauri + React)     │   parâmetros (atômicos) │   (callback do cpal) │
│                      │ ──────────────────────▶ │                      │
│                      │ ◀────────────────────── │                      │
└──────────────────────┘   medidores             └──────────────────────┘
                           (triple_buffer)
```

| Tipo de dado | Canal | Exemplo |
| :--- | :--- | :--- |
| Valor contínuo | `AtomicF32` | Slider de ganho, força do ruído |
| Evento discreto | Fila `rtrb` | Ligar/desligar efeito, trocar cadeia |
| Telemetria | `triple_buffer` | Nível de entrada e saída, redução de ganho |

### 5.2 O contrato de todo efeito

```rust
pub trait Processador: Send {
    /// Chamado FORA da thread de áudio. Aqui pode alocar.
    fn preparar(&mut self, taxa_amostragem: f32, tamanho_maximo_bloco: usize);

    /// Chamado NA thread de áudio. Proibido alocar, travar ou fazer I/O.
    fn processar(&mut self, bloco: &mut [f32]);

    /// Limpa o estado interno (buffers, envelopes).
    fn resetar(&mut self);

    /// Latência que este efeito adiciona, em amostras.
    fn latencia(&self) -> usize { 0 }
}
```

### 5.3 Troca de cadeia sem estalo

1. A interface monta a nova cadeia (`Vec<Box<dyn Processador>>`) **fora** da thread de áudio e chama `preparar()`.
2. Envia a cadeia pronta pela fila.
3. A thread de áudio troca o ponteiro e devolve a cadeia antiga por outra fila.
4. A cadeia antiga é destruída na thread da interface, nunca na de áudio.

### 5.4 Ordem padrão da cadeia

```
Ganho de entrada → Passa-alta → Supressão de ruído (IA) → Gate
→ EQ paramétrico → De-esser → Compressor → Ganho de saída → Limiter
```

---

## 6. Regras de ouro

1. **Dentro de `processar()` é proibido:** `Vec::new`, `push` que realoque, `String`, `format!`, `Box::new`, `Mutex`, `RwLock`, `println!`, logs, arquivos e rede.
2. **Toda alocação acontece em `preparar()`.** Buffers são criados com o tamanho máximo do bloco.
3. **Nada de `unwrap()` na thread de áudio.** Se algo falhar, passe o áudio sem processar (bypass) e avise pela telemetria.
4. **O `dsp` não conhece cpal, Tauri nem arquivos.** Ele recebe `&mut [f32]` e devolve `&mut [f32]`.
5. **Parâmetros mudam suavemente.** Ganho e frequência passam por *smoothing* para não estalar.
6. **Um efeito por arquivo** e uma struct de configuração (`serde`) separada do processador.
7. **Todo efeito novo tem teste.** Sinal conhecido na entrada, resultado verificado na saída.
8. **O limiter é sempre o último** e não pode ser desligado pela interface.

---

## 7. Comandos do dia a dia

| Comando | O que faz |
| :--- | :--- |
| `cargo tauri dev` | Roda o app com hot reload do frontend |
| `cargo tauri build` | Gera o instalador (`.msi` / `.exe`) em `app/target/release/bundle/` |
| `cargo test --workspace` | Roda todos os testes |
| `cargo test -p dsp` | Testa só os efeitos |
| `cargo clippy --workspace -- -D warnings` | Lint (o PHPStan do Rust) |
| `cargo fmt --all` | Formata o código |
| `cargo watch -x "test -p dsp"` | Roda os testes a cada arquivo salvo |
| `cargo bench -p dsp` | Mede o desempenho da cadeia |

---

## 8. Testes e qualidade

**Testes unitários de DSP** (`crates/dsp/tests/`):

- passa-alta de 80 Hz: um seno de 30 Hz sai atenuado, e um de 1 kHz passa intacto
- limiter: nenhuma amostra de saída passa do teto configurado
- gate: silêncio abaixo do limiar vira zero (ou atenuação configurada)
- sem `NaN` nem infinito na saída para nenhuma entrada

**Testes com áudio real** (`assets/testes/`):

- processa `voz_com_ruido.wav` e compara com uma referência, usando uma tolerância

**Orçamento de desempenho:**

- a cadeia inteira deve processar um bloco de 10 ms (480 amostras a 48 kHz) em **menos de 3 ms** num CPU médio
- medido com `criterion` em `crates/dsp/benches/`

**CI (GitHub Actions):** `fmt --check`, `clippy -D warnings`, `test --workspace` e `cargo tauri build` a cada push.

---

## 9. Roadmap

### Fase 1: MVP (o mic já fica melhor que no Discord)
- [ ] Listar dispositivos de entrada e saída
- [ ] Capturar o mic e jogar no VB-Cable (passthrough)
- [ ] Ganho de entrada e saída
- [ ] Supressão de ruído com DeepFilterNet e slider de força
- [ ] Limiter final
- [ ] Interface mínima: escolher dispositivos, dois sliders, botão de bypass

### Fase 2: cadeia completa
- [ ] Passa-alta e notch de 60 Hz
- [ ] Noise gate
- [ ] Compressor
- [ ] Medidores de entrada, saída e redução de ganho

### Fase 3: timbre
- [ ] EQ paramétrico com gráfico de curva
- [ ] Analisador de espectro
- [ ] De-esser

### Fase 4: usabilidade
- [ ] Presets (salvar, carregar, importar, exportar)
- [ ] Monitor (se ouvir no fone)
- [ ] Gravação A/B de 10 segundos
- [ ] Bandeja, atalhos globais, iniciar com o Windows
- [ ] Reconexão automática do mic USB

### Fase 5: extras
- [ ] Assistente de calibração automática
- [ ] Troca de preset por app aberto
- [ ] Suporte a plugins VST3
- [ ] Integração com o CirqueiraX (presets na conta, status no dashboard)

---

## 10. Convenções

- **Idioma:** nomes de domínio em português (`processar`, `cadeia`, `ganho`), seguindo o padrão do CirqueiraX. Termos técnicos consagrados podem ficar em inglês (`buffer`, `sample`, `FFT`).
- **Rust:** `snake_case` para funções e variáveis, `PascalCase` para tipos, sem `unsafe` fora de `dispositivos/` e sem `unwrap()` fora dos testes.
- **Frontend:** mesmas regras do `web/` do CirqueiraX (features por domínio, Biome).
- **Commits:** [Conventional Commits](https://www.conventionalcommits.org/pt-br/) (`feat(dsp): adiciona compressor`).
- **Decisões de arquitetura:** registradas em `docs/decisoes/NNN-titulo.md`.
- **Unidades:** ganho em dB na interface e linear no DSP; frequência em Hz; tempo em ms na interface e em amostras no DSP.