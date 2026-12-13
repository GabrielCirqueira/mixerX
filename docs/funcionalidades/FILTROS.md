# Filtros: Passa-Alta e Notch Anti-Zumbido

Tira o ronco grave (ventilador, batida na mesa, vibração do braço do microfone) e o zumbido elétrico da rede antes de qualquer outro efeito, deixando a voz mais limpa para a IA de ruído e para o compressor.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Passa-alta | Corta tudo abaixo da frequência de corte (−3 dB exatamente no corte), com resposta Butterworth (sem ressonância) |
| Inclinação | 12 dB/oitava (um biquad) ou 24 dB/oitava (dois biquads, Butterworth de 4ª ordem) |
| Notch | Filtro muito estreito (4 Hz de largura) na frequência da rede, com atenuação acima de 30 dB no centro |
| Harmônicos | Opcionalmente atenua também 2× e 3× a rede (120 e 180 Hz no Brasil), com a mesma largura em Hz |
| Mudança de frequência | Rampa exponencial de 20 ms; os coeficientes são recalculados a cada 32 amostras enquanto a rampa dura (nunca por amostra), sem clique |
| Estado | O histórico do filtro é mantido na troca de coeficientes; denormais e valores não finitos são zerados uma vez por bloco |

## Parâmetros

| Nome | Faixa | Padrão | Unidade | Suavizado |
| :--- | :--- | :--- | :--- | :--- |
| `passa_alta.ativo` | `Ativo` / `Ignorado` | `Ativo` | enum | não |
| `passa_alta.frequencia` | 20 a 300 | 80 | Hz | sim (exponencial, 20 ms) |
| `passa_alta.inclinacao` | 12 / 24 | 12 | dB/oitava | não (o 2º estágio entra com estado zerado) |
| `notch.ativo` | `Ativo` / `Ignorado` | `Ignorado` | enum | não |
| `notch.rede` | 50 / 60 | 60 | Hz | sim (exponencial, 20 ms) |
| `notch.harmonicos` | `Desligados` / `Atenuados` | `Atenuados` | enum | não |

O notch começa desligado: só vale a pena quando há zumbido audível.

## Na cadeia

- **Posição:** `GanhoEntrada → PassaAlta → Notch → … → GanhoSaida → Limiter`.
- **Latência:** `0` amostras (filtros IIR).
- **Custo medido:** passa-alta de 24 dB + 3 notches ≈ `0,008 ms` por bloco de 480 amostras.

## Preset (JSON)

```json
"passa_alta": { "ativo": true, "frequencia_hz": 80.0, "inclinacao_db_por_oitava": 12 },
"notch": { "ativo": false, "rede_hz": 60, "harmonicos": true }
```

Inclinação diferente de 12/24 vira 12; rede diferente de 50/60 vira 60.

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `definir_passa_alta` | Frequência e inclinação (tópico 14) |
| `definir_notch` | Rede e harmônicos (tópico 14) |
| `definir_estado_efeito` | Liga ou ignora cada filtro (tópico 14) |

Hoje a API é `ControleMotor::{definir_frequencia_passa_alta, definir_inclinacao_passa_alta, definir_rede_notch, definir_harmonicos_notch}`.

## Testes

- `crates/dsp/src/filtros/passa_alta.rs`: 80 Hz/12 dB → −3 dB (± 0,5) em 80 Hz, abaixo de −20 dB em 20 Hz, 1 kHz com menos de 0,1 dB; 24 dB abaixo de −40 dB em 20 Hz; varredura de 20 a 300 Hz durante um seno sem derivada acima de 1,25× a da entrada; suíte básica (bloco hostil, impulso, reset).
- `crates/dsp/src/filtros/notch.rs`: mais de 30 dB de atenuação em 60 Hz, 100 Hz com menos de 1 dB (com e sem harmônicos); 120 e 180 Hz atenuados; rede de 50 Hz; troca 50↔60 durante um seno sem estalo; suíte básica.
- `crates/dsp/src/filtros/biquad.rs`: coeficientes RBJ (corte de −3,01 dB, sino de +6 dB), impulso decai, estado higienizado.
- `crates/dsp/tests/nao_aloca.rs`: não alocação, inclusive durante a rampa.
- `crates/motor/tests/cadeia_padrao.rs`: filtros na cadeia padrão, ligar/ignorar, troca de rede e harmônicos pelo controle.
- `crates/dsp/benches/processamento.rs`: `passa_alta_24db_e_notch_3x_480_amostras_48khz`.

## Código

| Peça | Local |
| :--- | :--- |
| DSP | `crates/dsp/src/filtros/{biquad.rs, passa_alta.rs, notch.rs}` |
| Presets | `crates/presets/src/efeitos/filtros.rs` (`ConfigPassaAlta`, `ConfigNotch`) |
| Motor | `crates/motor/src/efeitos/filtros.rs`, `Efeito::{PassaAlta, Notch}`, `ParametrosPassaAlta`, `ParametrosNotch`, `ParametroDiscreto` |
| App / Web | tópicos 14 e 15 |

**Decisão:** biquad próprio em vez do crate `biquad`. São poucas linhas, a forma TDF-II é estável em `f32`, e precisamos trocar coeficientes mantendo o estado, calcular a resposta em frequência (curva do EQ, tópico 16) e limpar denormais.
