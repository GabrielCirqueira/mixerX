# Compressor

Deixa o volume da voz uniforme e presente: quando você fala baixo ela não some, quando ri alto ela não estoura.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Detecção | **RMS** (padrão): média quadrática de 10 ms, próxima do volume que se ouve. **Pico**: sobe na hora e cai em 10 ms, reage a transientes |
| Curva | Acima do `limiar`, cada `razao` dB de entrada vira 1 dB de saída (4:1 → 12 dB acima viram 3 dB). O `joelho` arredonda a transição numa faixa de até 12 dB (curva quadrática de Giannoulis, Massberg e Reiss, 2012) |
| Tempos | A redução (em dB) segue um envelope: chega a 63 % da mudança no tempo de `ataque` quando o nível sobe e volta 63 % no tempo de `release` quando ele desce |
| Compensação | **Manual**: `ganho_compensacao` de 0 a +24 dB. **Automática** (padrão): metade da redução que a curva aplicaria a um sinal em 0 dBFS (limiar −24, 3:1 → +8 dB). Muda sempre em rampa de 20 ms |
| Segurança | Nível medido limitado a −120…+40 dB e saída sempre finita; o limiter continua sendo a rede final |

## Parâmetros

| Nome | Faixa | Padrão | Unidade | Suavizado |
| :--- | :--- | :--- | :--- | :--- |
| `ativo` | `Ativo` / `Ignorado` | `Ativo` | enum | sim (crossfade de 1 bloco) |
| `limiar` | −60 a 0 | −24 | dBFS | sim (pelo envelope da redução) |
| `razao` | 1 a 20 | 3 | `R:1` | sim (pelo envelope da redução) |
| `joelho` | 0 a 12 | 6 | dB | sim (pelo envelope da redução) |
| `ataque` | 0,1 a 100 | 5 | ms | — |
| `release` | 10 a 1000 | 120 | ms | — |
| `ganho_compensacao` | 0 a 24 | 0 | dB | sim (rampa de 20 ms) |
| `compensacao` | `Manual` / `Automatica` | `Automatica` | enum | sim (rampa de 20 ms) |
| `deteccao` | `Pico` / `Rms` | `Rms` | enum | não |

## Na cadeia

- **Posição:** `… → Gate → (EQ → DeEsser) → Compressor → GanhoSaida → Limiter`. Comprime a voz já limpa e equalizada; o limiter segura o que passar.
- **Latência:** `0` amostras.
- **Custo medido:** `14 µs` por bloco de 480 amostras (um `log10` e uma potência por amostra).
- **Telemetria:** `reducao.compressor_db`, a maior redução do último bloco (sem a compensação).

## Preset (JSON)

```json
"compressor": {
  "ativo": true,
  "limiar_db": -24.0,
  "razao": 3.0,
  "joelho_db": 6.0,
  "ataque_ms": 5.0,
  "release_ms": 120.0,
  "ganho_compensacao_db": 0.0,
  "compensacao_automatica": true,
  "deteccao": "rms"
}
```

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `definir_estado_efeito` | Liga ou ignora o compressor, sem estalo (tópico 14) |
| `definir_compressor` | Curva, tempos, compensação e detecção (tópico 14) |

Hoje a API é `ControleMotor::{definir_curva_compressor, definir_tempos_compressor, definir_compensacao_compressor, definir_deteccao_compressor}`.

## Testes

- `crates/dsp/src/dinamica/curva.rs`:
  - limiar −20, 4:1, sem joelho: −8 dB vira −17 dB;
  - abaixo do limiar a curva é a identidade;
  - o joelho encontra as duas retas nas bordas;
  - *proptest*: a curva é contínua e monótona em toda a faixa de parâmetros.
- `crates/dsp/src/dinamica/compressor.rs`:
  - suíte básica do `Processador`;
  - curva estática medida, por pico (seno com pico de −8 dB sai com pico de −17 ± 0,3) e por RMS (RMS −8 → −17 ± 0,3);
  - abaixo do limiar, ganho unitário (± 0,1 dB) nos dois modos;
  - ataque de 10 ms e release de 200 ms medidos até 63 % da mudança, dentro de ± 20 %;
  - compensação automática = metade da redução em 0 dBFS;
  - mudar a compensação não estala.
- `crates/motor/tests/cadeia_padrao.rs`: o compressor na cadeia segura −8 dB em −17 dB e relata −9 dB de redução na telemetria.
- `crates/dsp/benches/processamento.rs`: `compressor_bloco_480_amostras`.

## Código

| Peça | Local |
| :--- | :--- |
| DSP | `crates/dsp/src/dinamica/{compressor.rs, curva.rs}`; detector e envelope comuns em `detector.rs` |
| Motor | `crates/motor/src/efeitos/compressor.rs`, `ParametrosCompressor` em `parametros.rs`, `Efeito::Compressor` |
| Preset | `crates/presets/src/efeitos/compressor.rs` (`ConfigCompressor`) |
| App / Web | tópicos 14 e 15 |
