# De-esser

Segura os "S" e "X" chiados (sibilância), que o EQ e o compressor costumam realçar, sem mexer no resto da voz.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Detector | Passa-banda (Q 1,4) na `frequencia` → envelope de pico (sobe em 0,5 ms, cai em 30 ms) → nível em dB |
| Redução | Acima do `limiar`, razão fixa de 4:1, limitada à `reducao_maxima`, suavizada (ataque de 1 ms, release de 60 ms) |
| Só nos agudos | EQ dinâmico: uma prateleira de agudos em 60 % da frequência recebe a redução como ganho. Graves e médios não são tocados, e sem sibilância a saída é idêntica à entrada |
| Sem degrau | A prateleira é recalculada a cada 32 amostras, e só quando a redução muda mais de 0,01 dB |

## Parâmetros

| Nome | Faixa | Padrão | Unidade | Suavizado |
| :--- | :--- | :--- | :--- | :--- |
| `ativo` | `Ativo` / `Ignorado` | `Ativo` | enum | sim (crossfade de 1 bloco) |
| `frequencia` | 4 000 a 10 000 | 6 500 | Hz | não |
| `limiar` | −60 a 0 | −30 | dBFS | sim (pelo envelope da redução) |
| `reducao_maxima` | −12 a 0 | −6 | dB | sim (pelo envelope da redução) |

## Na cadeia

- **Posição:** `… → Equalizador → DeEsser → Compressor → …`, depois do EQ, que pode ter realçado os agudos.
- **Latência:** `0` amostras.
- **Custo medido:** `8,8 µs` por bloco de 480 amostras, atuando.
- **Telemetria:** `reducao.de_esser_db`.

## Preset (JSON)

```json
"de_esser": { "ativo": true, "frequencia_hz": 6500.0, "limiar_db": -30.0, "reducao_maxima_db": -6.0 }
```

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `definir_estado_efeito` | Liga ou ignora o de-esser (tópico 14) |
| `definir_de_esser` | Frequência, limiar e redução máxima (tópico 14) |

Hoje a API é `ControleMotor::definir_de_esser`.

## Testes

- `crates/dsp/src/dinamica/de_esser.rs`:
  - suíte básica do `Processador`;
  - um seno de 7 kHz a −12 dB é reduzido mais de 3 dB;
  - um seno de 500 Hz no mesmo nível passa intacto (± 0,05 dB) e sem redução;
  - abaixo do limiar, nada muda;
  - a redução máxima de −6 dB é respeitada.
- `crates/motor/tests/cadeia_padrao.rs`: na cadeia, a telemetria relata a redução.
- `crates/dsp/benches/processamento.rs`: `de_esser_bloco_480_amostras`.

## Código

| Peça | Local |
| :--- | :--- |
| DSP | `crates/dsp/src/dinamica/de_esser.rs` |
| Motor | `crates/motor/src/efeitos/eq.rs` (`EfeitoDeEsser`), `ParametrosDeEsser` em `parametros.rs` |
| Preset | `crates/presets/src/efeitos/eq.rs` (`ConfigDeEsser`) |
| App / Web | tópicos 14 e 15 |
