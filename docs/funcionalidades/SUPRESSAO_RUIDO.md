# Supressão de Ruído por IA

Remove ruídos estacionários e transientes (ventilador, ar-condicionado, cliques de teclado e ruído de pré-amplificador) preservando o timbre natural da voz usando **DeepFilterNet3**.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Inferência em tempo real | Processa quadros de 10 ms (480 amostras a 48 kHz) em CPU via runtime Rust puro |
| Controle de Força | Ajusta o limite máximo de atenuação em dB: valores moderados (25–40 dB) soam mais naturais; 100 dB remove todo o fundo |
| Modo de modelo | Permite escolher entre perfil **Qualidade** (DeepFilterNet3 completo) e **Leve** para máquinas com CPU limitada |
| Bypass sem clique | Alternar entre ativo e ignorado mantém o alinhamento ou aplica transição suave sem salto de amplitude |

## Parâmetros

| Nome | Faixa | Padrão | Unidade | Suavizado |
| :--- | :--- | :--- | :--- | :--- |
| `ativo` | `Ativo` / `Ignorado` | `Ativo` | enum | sim |
| `forca_atenuacao` | 0 a 100 | 45 | dB | sim |
| `perfil_modelo` | `Qualidade` / `Leve` | `Qualidade` | enum | troca de cadeia fora do áudio |

## Na cadeia

- **Posição:** logo após o Filtro Passa-Alta (que remove energia sub-grave antes da rede neural) e antes do Noise Gate.
- **Latência:** `480` a `960` amostras (`10` a `20 ms` a 48 kHz, conforme lookahead STFT do modelo).
- **Custo estimado:** `~1,5` a `2,0 ms` por bloco de 480 amostras em CPU intermediária.

## Preset (JSON)

```json
"supressao_ruido": {
  "ativo": true,
  "forca_atenuacao_db": 45.0,
  "perfil_modelo": "qualidade"
}
```

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `definir_estado_supressao_ruido` | Liga ou coloca a supressão de ruído em bypass |
| `definir_forca_supressao_ruido` | Ajusta o limite de atenuação em dB em tempo real (atômico) |
| `selecionar_perfil_supressao_ruido` | Prepara nova cadeia com o modelo escolhido e substitui via fila `rtrb` |

## Testes

- `crates/mic_dsp/tests/supressao_ruido.rs`: redução mensurável de SNR em fixture `.wav` de voz com ruído branco/ventilador; força `0 dB` preserva o sinal; ausência de `NaN` e zero alocação durante `processar()`.

## Código

- **DSP:** `crates/mic_dsp/src/ruido/deep_filter.rs`
- **Config:** `crates/mic_presets/src/efeitos/supressao_ruido.rs`
- **Motor:** `crates/mic_motor/src/parametros/supressao_ruido.rs`
- **Comandos:** `app/src/comandos/efeitos.rs`
- **Interface:** `web/src/features/efeitos/supressao-ruido/`
