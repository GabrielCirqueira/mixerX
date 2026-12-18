# Stack — Dispositivos e Roteamento (`mic_dispositivos`)

Camada de infraestrutura responsável por enumerar hardware de áudio, abrir fluxos WASAPI de baixa latência via `cpal`, localizar o VB-Cable e lidar com desconexões físicas.

---

## 1. Fluxo de Captura e Saída no Windows

```text
Microfone Físico (WASAPI Input)
   └──▶ Buffer de Adaptação / Resampler (se taxas divergirem)
          └──▶ mic_motor::Motor::processar_bloco (blocos de 10 ms / 480 amostras @ 48 kHz)
                 ├──▶ Saída Principal: "CABLE Input (VB-Audio Virtual Cable)" (WASAPI Output)
                 └──▶ Saída Opcional de Monitor: Fone de ouvido selecionado pelo usuário
```

- **Taxa alvo interna:** `48_000 Hz`, mono (`f32`), blocos de `480` amostras (`10 ms`), alinhada nativamente com o Discord, OBS e o modelo do DeepFilterNet.
- Quando o microfone opera em `44_100 Hz` ou entrega estéreo, a conversão para mono `48_000 Hz` ocorre com buffers pré-alocados na inicialização do fluxo.

---

## 2. Listagem, ids estáveis e VB-Cable (Tópico 3)

API pública (`crates/dispositivos/src/`):

| Função | Arquivo | Faz |
| :--- | :--- | :--- |
| `listar_entradas()` | `listagem.rs` | Microfones do host **WASAPI** (explícito, `HostId::Wasapi`), **sem** os dispositivos da VB-Audio |
| `listar_saidas()` | `listagem.rs` | Saídas, incluindo o `CABLE Input` |
| `detectar_cabo_virtual()` | `cabo_virtual.rs` | Devolve o `CABLE Input` ou `ErroDispositivo::CaboVirtualAusente` |
| `escolher_configuracao(info, preferencia)` | `configuracao.rs` | Escolhe taxa, canais e formato para abrir o fluxo |

`InfoDispositivo` (`Serialize`, `camelCase`) traz `id`, `nome`, `tipo`, `padrao`, `taxasSuportadasHz`,
`canais`, `formatos` e as `capacidades` brutas (`FaixaConfiguracao`).

- **Id estável:** o `cpal` 0.18 expõe `DeviceId`; no Windows é o id do endpoint WASAPI
  (`wasapi:{...}`), que sobrevive a reinício e à troca do nome amigável. Se o sistema não
  fornecer id, cai para a chave composta `nome#indice` (índice entre homônimos), que muda se o
  nome ou a ordem dos homônimos mudar.
- **VB-Cable:** aparece como **saída** `CABLE Input` (onde o MixerX escreve) e como **entrada**
  `CABLE Output` (o que o Discord escolhe). `e_cabo_virtual(nome)` reconhece `CABLE Input/Output`,
  `CABLE-A/B…` e qualquer nome com `VB-Audio`. A lista de microfones esconde todos eles para
  o usuário não criar um laço de áudio.
- **Escolha da configuração** (critérios em sequência; cada um só desempata o anterior):
  1. Taxa: a preferida (48 kHz) → 48 kHz ou 44,1 kHz → a aceita mais próxima da preferida.
  2. Formato: `f32` → `i32` → `i16` → `u16` → `u8`.
  3. Canais: o preferido (mono na entrada, estéreo na saída) → o mais próximo (estéreo na entrada vira mono por média).
- No Linux as mesmas funções listam pelo host PulseAudio (que também atende o PipeWire). Portas sem plugue ficam de fora. O cabo virtual é criado com `pactl` (`cabo_linux.rs`), não com VB-Cable. Ver [LINUX.md](../funcionalidades/LINUX.md).
- Diagnóstico: `cargo run -p dispositivos --example listar` imprime microfones, saídas, a
  configuração escolhida de cada um e o VB-Cable.

---

## 3. Reconexão Automática (Microfones USB)

1. O callback de erro do `cpal` sinaliza falha atômica/canal sem bloquear a thread do driver.
2. O supervisor em `mic_dispositivos` encerra o fluxo quebrado, emite o evento `dispositivo:desconectado` para o `app` e entra em tentativa de reconexão exponencial leve (`500 ms` → `1 s` → `2 s`).
3. Assim que o dispositivo retorna ao WASAPI, o fluxo é reaberto com a `CadeiaPreparada` atual e o evento `dispositivo:reconectado` é emitido.

---

## 4. Isolamento de `unsafe`

`mic_dispositivos` é o **único** crate do workspace autorizado a usar `unsafe` (`#![allow(unsafe_code, reason = "FFI com WASAPI e COM do Windows")]`), exclusivamente quando for necessário configurar prioridade de thread MMCSS (*Pro Audio*) ou propriedades específicas do WASAPI não expostas pelo `cpal`. Todo bloco exige comentário `// SAFETY:` detalhando as pré-condições.

---

## Robustez (tópico 18)

| Peça | O que faz |
| :--- | :--- |
| `dispositivos::presente(id, tipo)` | Confere se o id estável ainda está na lista do sistema (verificação a cada 2 s) |
| `app/src/vigia.rs` | Lógica pura e testada: *watchdog* (rodando sem blocos novos por 500 ms = falha), volta da hibernação (relógio de parede salta mais de 5 s além do monotônico), espera crescente entre tentativas (1, 2, 4, 8, 16, 30, 30… s) |
| `EstadoMotor` | `Parado`, `Iniciando`, `Rodando`, `Reconectando { tentativas, motivo }`, `Falhou { motivo }` |
| Thread `mixerx-telemetria` | A cada 33 ms: falha do driver, *watchdog*, hibernação e presença levam a `Reconectando`; na hora agendada reabre com os mesmos ids e o mesmo preset (`reiniciar_audio`); deu certo → `dispositivo:reconectado` + `motor:estado`; falhou → próxima espera dobrada |
| Fallback | `configuracao.fallback_entrada`: `esperar_escolhido` (padrão: fica mudo e avisa) ou `usar_padrao` (abre o microfone padrão do Windows) |
| Troca a quente | `escolher_entrada`/`escolher_saida` fecham os fluxos, recriam o motor (cadeia nova, sem estado antigo) e reabrem com o mesmo preset; a configuração do dispositivo novo (taxa, canais) é renegociada pelo `escolher_configuracao` e a ponte reamostra |
| Início sem dispositivo | Microfone ou VB-Cable ausentes ao abrir o app também entram em `Reconectando` |
| Monitor | Se os fones somem, o monitor desliga (o áudio principal continua) |
| Interface | Banner persistente enquanto reconecta/falhou (com "Tentar agora"), toast ao reconectar, status no cabeçalho |
