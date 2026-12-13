# Padrões de Arquitetura (`ARCHITECTURE_PATTERNS`)

Catálogo dos padrões de engenharia adotados no MixerX e o motivo técnico de cada escolha em Rust.

---

## 1. Arquitetura Hexagonal (Ports & Adapters por Crates)

- **Domínio puro no centro (`mic_dsp`):** opera apenas sobre `&mut [f32]` e tipos algébricos de unidade (`Decibeis`, `Hertz`, `Amostras`). Pode rodar em testes unitários, CLI offline de `.wav` ou motor em tempo real sem mudar uma linha.
- **Aplicação/Orquestração (`mic_motor`):** coordena estado em tempo real sem depender de APIs do Windows nem de interface web.
- **Adaptadores na borda (`mic_dispositivos`, `mic_presets`, `app`):** traduzem hardware WASAPI, sistema de arquivos JSON e IPC do WebView2 para tipos do domínio.

---

## 2. *Newtypes* e *Parse, Don't Validate*

Em vez de espalhar `if db < -120.0 || db > 24.0` pelo código, a validação ocorre uma única vez ao construir `Decibeis::try_from(valor)?` na fronteira (comando Tauri ou desserialização de preset). Todo o código interno recebe `Decibeis` e tem garantia estática de validade e de unidade física correta.

---

## 3. *Enum Dispatch* para Conjunto Fechado

Diferente de linguagens orientadas a objetos que exigem `Vec<Box<dyn Processador>>` (alocação no heap + despacho dinâmico por vtable), o MixerX modela os efeitos internos num `enum Efeito`. O compilador gera salto direto otimizado (passível de *inlining*) e acusa erro de compilação se qualquer variante nova deixar de ser tratada num `match`.

---

## 4. *Typestate* para Preparação Obrigatória

Separar `CadeiaMontada` (configurada, ainda sem buffers) de `CadeiaPreparada` (buffers pré-alocados para `TaxaAmostragem` e `Amostras` máximas) impede em tempo de compilação que uma cadeia não preparada seja enviada para a thread de áudio.

---

## 5. Concorrência *Lock-Free* + Coleta Fora do Áudio

- **Zero `Mutex` no callback:** `AtomicF32` para sliders contínuos, fila SPSC `rtrb` para comandos discretos e `triple_buffer` para telemetria.
- **Desalocação diferida:** substituir a cadeia na thread de áudio usa `std::mem::replace` e empurra a estrutura antiga para uma fila `rtrb` de descarte, garantindo que `free()` nunca rode dentro da janela crítica de 10 ms.

---

## Histórico de Decisões (ADRs)

- [ADR 001 — Arquitetura Inicial do MixerX](../decisoes/001-arquitetura-inicial.md)
