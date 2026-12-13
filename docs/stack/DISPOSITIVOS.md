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

## 2. Detecção do VB-Cable

- Ao iniciar, `mic_dispositivos` inspeciona os dispositivos de saída WASAPI procurando identificadores compatíveis com `CABLE Input` / `VB-Audio Virtual Cable`.
- Caso ausente, retorna `ErroDispositivo::CaboVirtualAusente` para que a interface exiba instruções claras de instalação sem derrubar o aplicativo.

---

## 3. Reconexão Automática (Microfones USB)

1. O callback de erro do `cpal` sinaliza falha atômica/canal sem bloquear a thread do driver.
2. O supervisor em `mic_dispositivos` encerra o fluxo quebrado, emite o evento `dispositivo:desconectado` para o `app` e entra em tentativa de reconexão exponencial leve (`500 ms` → `1 s` → `2 s`).
3. Assim que o dispositivo retorna ao WASAPI, o fluxo é reaberto com a `CadeiaPreparada` atual e o evento `dispositivo:reconectado` é emitido.

---

## 4. Isolamento de `unsafe`

`mic_dispositivos` é o **único** crate do workspace autorizado a usar `unsafe` (`#![allow(unsafe_code, reason = "FFI com WASAPI e COM do Windows")]`), exclusivamente quando for necessário configurar prioridade de thread MMCSS (*Pro Audio*) ou propriedades específicas do WASAPI não expostas pelo `cpal`. Todo bloco exige comentário `// SAFETY:` detalhando as pré-condições.
