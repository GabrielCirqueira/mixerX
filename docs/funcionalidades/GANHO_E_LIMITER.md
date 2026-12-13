# Ganho e Limiter

Aumenta ou reduz o volume do microfone (antes e depois dos efeitos) e garante que nada que sai para o Discord passe do teto, nem com grito, batida ou EQ exagerado.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Ganho de entrada | Multiplica o sinal antes de toda a cadeia. Cada mudança vira uma rampa linear de 20 ms (sem clique) |
| Ganho de saída | Igual ao de entrada, mas aplicado depois dos efeitos, logo antes do limiter (compensação final) |
| Limiter: detecção | Calcula, para cada amostra, o ganho que a deixaria no teto, e pega o menor valor numa janela de 1,5 ms à frente (*lookahead*) |
| Limiter: ataque | O ganho desce numa rampa de 1,5 ms (média móvel) que termina exatamente no pico: o pico chega já reduzido, sem distorção |
| Limiter: release | Depois do pico, o ganho volta exponencialmente no tempo de `release` |
| Garantia | Nenhuma amostra de saída passa do teto. Um *clamp* final cobre o erro de arredondamento |
| Bypass geral | Os ganhos param; o limiter continua (é obrigatório e não pode ser desligado pela interface) |
| Medidor | A redução do limiter (dB) vai para a telemetria a cada bloco (`reducao.limiter_db`) |

## Parâmetros

| Nome | Faixa | Padrão | Unidade | Suavizado |
| :--- | :--- | :--- | :--- | :--- |
| `ganho_entrada` | −24 a +36 | 0 | dB | sim (rampa linear de 20 ms, em escala linear) |
| `ganho_saida` | −24 a +36 | 0 | dB | sim (rampa linear de 20 ms, em escala linear) |
| `teto` (limiter) | −12 a 0 | −1 | dBFS | sim (pela média móvel de 1,5 ms) |
| `release` (limiter) | 10 a 500 | 50 | ms | não (o coeficiente muda no bloco seguinte) |

Valores fora da faixa saturam no limite mais próximo.

## Na cadeia

- **Posição:** `GanhoEntrada → (filtros, IA, gate, compressor, EQ, de-esser) → GanhoSaida → Limiter`. O limiter é sempre o último.
- **Latência:** ganhos `0`; limiter `72` amostras a 48 kHz (1,5 ms; 66 a 44,1 kHz), somada em `latencia_cadeia_ms`.
- **Custo medido:** ganho + limiter ≈ `0,004 ms` por bloco de 480 amostras (meta: 0,05 ms).

## Preset (JSON)

```json
"ganho_entrada": { "ganho_db": 0.0 },
"ganho_saida": { "ganho_db": 0.0 },
"limiter": { "teto_db": -1.0, "release_ms": 50.0 }
```

Campo ausente usa o padrão (`#[serde(default)]`).

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `definir_ganho_entrada` | Ganho de entrada em dB (tópico 14) |
| `definir_ganho_saida` | Ganho de saída em dB (tópico 14) |
| `definir_limiter` | Teto e release do limiter (tópico 14) |

Hoje a API é `ControleMotor::{definir_ganho_entrada, definir_ganho_saida, definir_teto_limiter, definir_release_limiter}`.

## Testes

- `crates/dsp/src/dinamica/ganho.rs`: −20 dBFS + 6 dB = −14 dBFS (± 0,1); saturação na faixa; rampa sem passo acima do esperado; suíte básica.
- `crates/dsp/src/dinamica/limiter.rs`: `proptest` com amostras entre −10 e +10, qualquer ganho e qualquer teto → saída ≤ teto; transiente isolado; seno alto no teto; release; latência; suíte básica.
- `crates/dsp/tests/nao_aloca.rs` e `crates/motor/tests/nao_aloca.rs`: não alocação (inclusive mudando parâmetros a cada bloco).
- `crates/motor/tests/cadeia_padrao.rs`: cadeia padrão, bypass geral com limiter ativo, limiter não pode ser desligado, mudança de ganho sem estalo, release vindo do controle.
- `crates/dsp/benches/processamento.rs`: `ganho_e_limiter_480_amostras_48khz`.

## Código

| Peça | Local |
| :--- | :--- |
| DSP | `crates/dsp/src/dinamica/{ganho.rs, limiter.rs}` |
| Presets | `crates/presets/src/efeitos/{ganho.rs, limiter.rs}` (`ConfigGanho`, `ConfigLimiter`) |
| Motor | `crates/motor/src/efeitos/{ganho.rs, limiter.rs}`, variantes `Efeito::{GanhoEntrada, GanhoSaida, Limiter}`, `ParametrosAtomicos`, `ControleMotor::cadeia_padrao` |
| App / Web | tópicos 14 e 15 |
