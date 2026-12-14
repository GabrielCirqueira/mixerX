# Stack — Supressão de Ruído por IA (DeepFilterNet3)

Integração do **DeepFilterNet3** oficial (`libDF` v0.5.6, inferência com `tract`, Rust puro) para
remover ruído estacionário e transiente em tempo real. Decisão e medições: [ADR 003](../decisoes/003-deepfilternet.md).

---

## 1. Características

| Propriedade | Valor |
| :--- | :--- |
| Taxa | 48 kHz (a do motor) |
| Quadro (salto) | 480 amostras = 10 ms (o bloco do motor) |
| Latência do modelo | 1 440 amostras = 30 ms (`fft − salto + lookahead × salto`, lida do modelo) |
| Latência do efeito | 2 400 amostras = 50 ms (30 ms do modelo + 2 quadros de folga da thread: com 1 só, dois quadros completados no mesmo callback faziam o segundo sair cru e o som ficava robótico), declarada em `latencia()` |
| Custo | 0,77 ms por quadro (release, ~8 % de um núcleo) |
| Modelo | `assets/modelos/DeepFilterNet3_onnx.tar.gz`, embutido com `include_bytes!` |

## 2. Peças

| Peça | Onde | Thread | Papel |
| :--- | :--- | :--- | :--- |
| `ModeloRuido` | `dsp/src/ruido/modelo.rs` | IA | Carrega o modelo, `processar_quadro` (aloca), força e pós-filtro |
| `ForcaSupressao`, `PosFiltro` | idem | ambas | Força 0–100 dB (padrão 30), pós-filtro liga/desliga |
| `ServicoInferencia` | `motor/src/inferencia.rs` | controle | Sobe a thread `mixerx-ia`, cria uma conexão por cadeia, encerra no `Drop` |
| `EfeitoSupressaoRuido` | `motor/src/efeitos/ruido.rs` | áudio | Acumula, numera, entrega, recolhe; cai no cru alinhado se atrasar |
| `ParametrosRuido` | `motor/src/parametros.rs` | ambas | Força (`ParametroAtomico`) e pós-filtro (`ParametroDiscreto`), lidos pela IA a cada quadro |

## 3. Fluxo de um quadro

```text
callback (áudio)                          thread mixerx-ia
───────────────                           ────────────────
acumula 480 amostras → quadro n
historico[n] = cru
para_ia.push(Quadro n)  ─────────────►   pop Quadro n
unpark(mixerx-ia)                         modelo.processar_quadro (aloca, ~0,8 ms)
                                          da_ia.push(Quadro n limpo)
emite o quadro n−1:
  descarta resultados < n−1
  usa o resultado n−1 se chegou  ◄──────
  senão: historico[n−1−3] (cru com o mesmo atraso) + conta atrasado
```

## 4. Sem a IA

`ControleMotor::iniciar_supressao_ruido()` é opcional: sem ele (ou se o modelo falhar), o
`EfeitoSupressaoRuido` deixa o áudio passar com latência zero, e o resto da cadeia funciona.
