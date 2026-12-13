# Supressão de Ruído por IA

Remove ruído de fundo (ventilador, ar-condicionado, teclado, chiado do pré-amplificador) mantendo a voz natural, com o **DeepFilterNet3** rodando na CPU.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Inferência | Quadros de 10 ms (480 amostras a 48 kHz) numa thread dedicada (`mixerx-ia`), nunca no callback de áudio |
| Força | Limita quanto o ruído pode ser atenuado: 20–40 dB soa natural; 100 dB remove todo o fundo; 0 dB deixa passar |
| Pós-filtro | Opcional: limpa um pouco mais o fundo nos trechos sem voz, deixando a voz um pouco mais seca |
| CPU sobrecarregada | Se o resultado de um quadro não chegar a tempo, aquele quadro sai sem processar (alinhado no tempo, sem salto) e a telemetria conta `quadros_ia_atrasados` |
| Sem o modelo | Se a IA não iniciar, o efeito deixa o áudio passar e o resto da cadeia funciona |

## Parâmetros

| Nome | Faixa | Padrão | Unidade | Suavizado |
| :--- | :--- | :--- | :--- | :--- |
| `ativo` | `Ativo` / `Ignorado` | `Ativo` | enum | não |
| `forca` | 0 a 100 | 30 | dB | não (vale no próximo quadro de 10 ms) |
| `pos_filtro` | `Desligado` / `Ligado` | `Desligado` | enum | não |

Só há um modelo (DeepFilterNet3 completo): custa 0,77 ms por quadro, então o perfil "leve" não foi necessário.

## Na cadeia

- **Posição:** `GanhoEntrada → PassaAlta → Notch → SupressaoRuido → (Gate) → … → GanhoSaida → Limiter`. Os filtros tiram o grave antes, e a IA gasta menos esforço.
- **Latência:** `1 920` amostras (40 ms): 30 ms do modelo (janela + 2 quadros de *lookahead*) + 10 ms da troca com a thread.
- **Custo medido:** `0,77 ms` por quadro de 10 ms na thread de IA; no callback, só cópias (microssegundos).

## Preset (JSON)

```json
"supressao_ruido": { "ativo": true, "forca_db": 30.0, "pos_filtro": false }
```

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `definir_supressao_ruido` | Força e pós-filtro (tópico 14) |
| `definir_estado_efeito` | Liga ou ignora a supressão (tópico 14) |

Hoje a API é `ControleMotor::{iniciar_supressao_ruido, definir_forca_supressao, definir_pos_filtro_supressao}`.

## Testes

- `crates/motor/tests/supressao_ruido.rs`:
  - ruído de ventilador a −40 dBFS cai **30 dB**; a voz (nos quadros com voz) perde **1,9 dB** (critérios: ≥ 20 dB e < 3 dB);
  - com força 0, a saída é a entrada atrasada de 40 ms (alinhamento);
  - com a IA atrasada de propósito, a saída é a entrada crua alinhada, finita, e os atrasos são contados;
  - sem iniciar a IA, latência zero;
  - `assets/testes/voz_com_ruido.wav`, se existir: ruído dos 2 s iniciais cai ≥ 20 dB.
- `crates/motor/tests/nao_aloca.rs`: o callback com a IA ligada não aloca.
- `crates/dsp/src/ruido/modelo.rs`: faixa da força, carga do modelo e latência de 1 440 amostras, quadro de tamanho errado vira erro.
- `crates/dsp/benches/processamento.rs`: `supressao_ruido_dfn3_quadro_480_amostras`.

## Código

| Peça | Local |
| :--- | :--- |
| Modelo | `crates/dsp/src/ruido/modelo.rs`, `assets/modelos/DeepFilterNet3_onnx.tar.gz` |
| Thread de IA | `crates/motor/src/inferencia.rs` |
| Efeito | `crates/motor/src/efeitos/ruido.rs`, `Efeito::SupressaoRuido` |
| Parâmetros | `crates/motor/src/parametros.rs` (`ParametrosRuido`) |
| Preset | `crates/presets/src/efeitos/ruido.rs` (`ConfigSupressaoRuido`) |
| App / Web | tópicos 14 e 15 |
