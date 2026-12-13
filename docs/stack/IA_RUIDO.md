# Stack — Supressão de Ruído por IA (`DeepFilterNet`)

Integração do modelo neural **DeepFilterNet3** (`libDF` / `tract`) dentro do `mic_dsp` para remoção de ruído estacionário e não estacionário em tempo real.

---

## 1. Características Técnicas

| Propriedade | Valor de Referência |
| :--- | :--- |
| Taxa de amostragem nativa | `48_000 Hz` |
| Hop size (passo de inferência) | `480` amostras (`10 ms`) |
| Latência algorítmica | ~`10` a `20 ms` (1–2 frames STFT conforme configuração de lookahead) |
| Custo de CPU | Real-time factor ~`0,19` em 1 thread de CPU notebook intermediário |
| Execução | CPU local em Rust puro (`tract`), sem dependência de GPU NVIDIA |

---

## 2. Adaptação ao Contrato `Processador`

- **Carregamento fora do áudio:** o arquivo `.tar.gz` / pesos embutidos em `assets/modelos/` são lidos e compilados no grafo `tract` durante a inicialização ou em `preparar()`, **nunca** em `processar()`.
- **Alinhamento de blocos:** como o WASAPI pode entregar buffers de tamanho variável (ex.: `128`, `256` ou `512` amostras), o adaptador mantém um *ring buffer* interno pré-alocado em `preparar()` que acumula exatamente `480` amostras por passo do DeepFilterNet.
- **Parâmetros ajustáveis em tempo real:**
  - `limite_atenuacao_db` (*Attenuation Limit*): controla a força da supressão (`0 dB` = desligado até `100 dB` = supressão máxima), permitindo um slider contínuo "Força" sem recriar o estado da rede.
  - `limiar_pos_filtro`: controla agressividade residual em trechos muito ruidosos.

---

## 3. Fallback e Segurança

- Se o tempo de execução de blocos consecutivos ultrapassar o orçamento de segurança (CPU sobrecarregada), o motor pode sinalizar aviso de CPU alta na telemetria e permitir alternar para o perfil **Leve** sem reiniciar o aplicativo.
