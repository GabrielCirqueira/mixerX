# Noise Gate

Silencia ou atenua o microfone automaticamente quando o nível do sinal fica abaixo do limiar de fala.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Abertura | Abre suavemente no tempo de `ataque` assim que o envelope do sinal ultrapassa o `limiar` |
| Sustentação (*Hold*) | Mantém o gate aberto pelo tempo de `hold` após a voz cair abaixo do limiar, evitando cortar finais de sílabas |
| Fechamento (*Release*) | Fecha gradualmente no tempo de `release` até atingir a `atenuacao` configurada (silêncio total ou redução parcial) |
| Histerese | Fecha alguns dB abaixo do limiar de abertura para impedir oscilação rápida (*chattering*) em ruído constante |

## Parâmetros

| Nome | Faixa | Padrão | Unidade | Suavizado |
| :--- | :--- | :--- | :--- | :--- |
| `ativo` | `Ativo` / `Ignorado` | `Ativo` | enum | sim (crossfade curto) |
| `limiar` | −80 a 0 | −45 | dBFS | sim |
| `atenuacao` | −90 a 0 | −80 | dB | sim |
| `ataque` | 0,1 a 50 | 2,0 | ms | não |
| `hold` | 0 a 500 | 80,0 | ms | não |
| `release` | 5 a 1000 | 150,0 | ms | não |

## Na cadeia

- **Posição:** depois da Supressão de Ruído (IA) e antes do EQ Paramétrico (para que o detector de envelope meça apenas a voz já limpa de ruído de fundo).
- **Latência:** `0` amostras.
- **Custo estimado:** `~0,02 ms` por bloco de 480 amostras (48 kHz).

## Preset (JSON)

```json
"gate": {
  "ativo": true,
  "limiar_db": -45.0,
  "atenuacao_db": -80.0,
  "ataque_ms": 2.0,
  "hold_ms": 80.0,
  "release_ms": 150.0
}
```

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `definir_estado_gate` | Ativa ou coloca o Noise Gate em bypass sem estalo |
| `definir_parametro_gate` | Atualiza limiar, atenuação, ataque, hold ou release via atômicos |

## Testes

- `crates/mic_dsp/tests/gate.rs`: silêncio abaixo do limiar sofre a atenuação exata; voz acima do limiar passa intacta após o ataque; `hold` impede corte prematuro; saída sempre finita sem `NaN`; `assert_no_alloc` verde.

## Código

- **DSP:** `crates/mic_dsp/src/dinamica/gate.rs`
- **Config:** `crates/mic_presets/src/efeitos/gate.rs`
- **Motor:** `crates/mic_motor/src/parametros/gate.rs`
- **Comandos:** `app/src/comandos/efeitos.rs`
- **Interface:** `web/src/features/efeitos/gate/`
