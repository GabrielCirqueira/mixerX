# Stack — DSP (`mic_dsp`)

Camada de processamento digital de sinais puro. Não conhece threads, dispositivos, arquivos nem interface gráfica.

---

## 1. Contrato `Processador`

Todo efeito implementa o trait `Processador`:

| Método | Onde roda | Responsabilidade |
| :--- | :--- | :--- |
| `preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras)` | Thread de controle | Pré-alocar todos os buffers internos e calcular coeficientes dependentes da taxa de amostragem |
| `processar(&mut self, bloco: &mut [f32])` | **Thread de áudio** | Alterar as amostras no lugar (*in-place*), sem alocar, sem travar e sem I/O |
| `resetar(&mut self)` | Controle ou áudio | Zerar histórico de filtros biquad, envelopes seguidores e buffers circulares |
| `latencia(&self) -> Amostras` | Controle | Informar o atraso algorítmico em amostras (padrão `Amostras::ZERO`) |

---

## 2. Unidades e Conversões (`unidades.rs`)

Toda grandeza física possui um *newtype* com validação em `TryFrom<f32>` / `TryFrom<u32>`:

- **`Decibeis`:** faixa válida `[-120.0, +24.0]` dBFS. Conversão linear via `10^(dB / 20)`.
- **`GanhoLinear`:** fator multiplicativo não negativo finito.
- **`Hertz`:** frequência válida `(10.0 Hz ..= metade da taxa de amostragem)`.
- **`Milissegundos`:** tempos de ataque, hold, release e suavização (`>= 0.0`).
- **`Amostras` / `TaxaAmostragem`:** inteiros tipados para dimensionamento de buffers e conversão tempo ↔ amostras.

---

## 3. Suavização de Parâmetros (*Smoothing*)

Alterar ganho, frequência de corte ou limiar em degrau entre dois blocos consecutivos gera descontinuidade na forma de onda (estalo audível).

- Todo parâmetro contínuo usa um suavizador exponencial de um polo (*one-pole smoothing*, ~5–20 ms) atualizado por amostra ou sub-bloco dentro de `processar()`.
- Quando o valor atual converge para o alvo dentro de `1e-6`, o suavizador fixa o valor exato para evitar cálculo desnecessário.

---

## 4. Ordem Padrão da Cadeia e Saúde do Sinal

```text
Ganho de Entrada → Passa-Alta / Notch → Supressão de Ruído (IA) → Noise Gate
→ EQ Paramétrico → De-esser → Compressor → Ganho de Saída → Limiter (obrigatório)
```

- **Proteção contra `NaN` / Infinito:** se qualquer estágio produzir amostra não finita (`!x.is_finite()`), o estágio chama `resetar()`, preserva o bloco de entrada (*bypass* de segurança) e incrementa o contador de anomalia para a telemetria.
- **Denormais (*Flush-to-Zero*):** filtros IIR (`biquad`) e envelopes exponenciais operam com *flush-to-zero* ativo na thread de áudio para evitar degradação severa de CPU em silêncio.
- **Limiter final inegociável:** o último estágio da cadeia é sempre o `Limiter` (teto padrão `-1.0 dBFS`), garantindo ausência de *clipping* digital na entrada do VB-Cable.
