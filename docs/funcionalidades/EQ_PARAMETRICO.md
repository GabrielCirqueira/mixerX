# Equalizador Paramétrico

Corrige o timbre do microfone com bandas independentes configuráveis em frequência, ganho, fator Q e tipo de filtro, acompanhadas do gráfico da curva de resposta.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Bandas em cascata | Até 6 filtros biquad IIR em série (*Audio EQ Cookbook*), dando corpo aos graves e clareza aos médios/agudos |
| Tipos por banda | `PassaAlta`, `LowShelf`, `Sino` (*Peaking*), `HighShelf` e `PassaBaixa` |
| Atualização contínua | Mudanças em frequência, ganho ou Q interpolam parâmetros sem gerar cliques ou instabilidade nos polos do filtro |
| Curva visual | A interface desenha a soma da magnitude em dB de `20 Hz` a `20 kHz` (escala logarítmica) sobre o analisador de espectro |

## Parâmetros (por banda)

| Nome | Faixa | Padrão | Unidade | Suavizado |
| :--- | :--- | :--- | :--- | :--- |
| `ativa` | `Ativo` / `Ignorado` | `Ativo` | enum | sim |
| `tipo` | `PassaAlta` / `LowShelf` / `Sino` / `HighShelf` / `PassaBaixa` | `Sino` | enum | recalcula coeficientes |
| `frequencia` | 20 a 20 000 | 1 000 | Hz | sim |
| `ganho` | −18 a +18 | 0,0 | dB | sim |
| `fator_q` | 0,1 a 18,0 | 0,707 | adimensional | sim |

## Na cadeia

- **Posição:** depois do Noise Gate e antes do De-esser / Compressor (modela o timbre antes do controle dinâmico de volume).
- **Latência:** `0` amostras (fase mínima IIR).
- **Custo estimado:** `~0,05 ms` para 6 bandas por bloco de 480 amostras.

## Preset (JSON)

```json
"eq_parametrico": {
  "ativo": true,
  "bandas": [
    { "ativa": true, "tipo": "low_shelf", "frequencia_hz": 120.0, "ganho_db": 2.5, "fator_q": 0.707 },
    { "ativa": true, "tipo": "sino", "frequencia_hz": 350.0, "ganho_db": -3.0, "fator_q": 1.8 },
    { "ativa": true, "tipo": "high_shelf", "frequencia_hz": 6500.0, "ganho_db": 3.0, "fator_q": 0.707 }
  ]
}
```

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `definir_estado_eq` | Ativa ou coloca o equalizador inteiro em bypass |
| `atualizar_banda_eq` | Atualiza tipo, frequência, ganho, Q ou estado de uma banda específica |

## Testes

- `crates/mic_dsp/tests/eq_parametrico.rs`: banda `Sino` em `1 kHz` com `+6 dB` amplifica senoide de `1 kHz` em ~`2x` sem alterar `100 Hz`; todas as bandas em `0 dB` resultam em ganho unitário; estabilidade numérica sem `NaN` sob varredura rápida de frequência.

## Código

- **DSP:** `crates/mic_dsp/src/eq/parametrico.rs`
- **Config:** `crates/mic_presets/src/efeitos/eq_parametrico.rs`
- **Motor:** `crates/mic_motor/src/parametros/eq.rs`
- **Comandos:** `app/src/comandos/efeitos.rs`
- **Interface:** `web/src/features/efeitos/eq-parametrico/`
