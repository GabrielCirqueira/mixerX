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

---

## 5. Implementação atual (Tópico 1)

| Arquivo | Conteúdo |
| :--- | :--- |
| `crates/dsp/src/unidades.rs` | `Decibeis` (−120 a +24 dB), `GanhoLinear` (≥ 0), `TaxaAmostragem` (44 100 e 48 000 Hz), `Hertz` (> 0 e < Nyquist), `Milissegundos` (≥ 0), `Amostras` (`usize`). Campo privado e construção por `TryFrom`/`new` validado |
| `crates/dsp/src/erro.rs` | `ErroDsp` com uma variante descritiva por falha, mensagens em português |
| `crates/dsp/src/sinal.rs` | `pico`, `rms`, `e_finito`, `sanear` e `coeficiente_suavizacao` (sem alocação, puros) |
| `crates/dispositivos/src/cpu.rs` | `ativar_flush_to_zero()` e `GuardaFlushToZero` (bits FTZ/DAZ do MXCSR em x86_64, restaurados no `Drop`; no-op em outras arquiteturas). É o único `unsafe` do projeto e fica fora do `dsp` |

Conversões: `Decibeis::to_linear()` → `GanhoLinear` e `GanhoLinear::to_decibeis()`; `Milissegundos::to_amostras(taxa)` e `Amostras::to_milissegundos(taxa)`.

---

## Suavização de parâmetros (`suavizacao.rs`, Tópico 6)

`ParametroSuavizado::new(inicial, tempo, Rampa::Linear | Rampa::Exponencial)` → `preparar(taxa)`.
A cada bloco: `definir_alvo(alvo)` (lido do atômico); dentro do bloco, `proximo()` por amostra ou
`avancar(n)` por bloco (coeficientes de filtro). `encaixar()` salta para o alvo (usado em `resetar`).

- **Linear:** chega exatamente no alvo após `tempo` (padrão 20 ms = 960 amostras a 48 kHz). Use para ganho, em escala **linear**.
- **Exponencial:** constante de tempo igual a `tempo` (63 % em 20 ms). Use para frequências.
- Alvo novo no meio de uma rampa recomeça do valor atual (sem salto). Alvo não finito é ignorado.
- Testado: salto de −60 para 0 dB sem nenhum passo maior que 1/960 do total; `proptest` mantém o valor entre o início e o alvo.

---

## Filtros IIR (`filtros/`, Tópico 8)

- `biquad.rs`: `Coeficientes::{passa_alta, notch, sino}` (Audio EQ Cookbook, calculados em `f64` e guardados em `f32`), `resposta_db(f, taxa)` para curvas; `Biquad` em *Transposed Direct Form II*, com `definir()` que troca coeficientes sem zerar o estado e `higienizar()` que zera denormais e não finitos uma vez por bloco. Implementação própria (o crate `biquad` não oferece troca de coeficientes com estado nem resposta em frequência).
- Frequências são `ParametroSuavizado` exponenciais; enquanto a rampa dura, os coeficientes são recalculados a cada `SUBBLOCO_COEFICIENTES` (32) amostras, nunca por amostra.
- `PassaAlta` (Butterworth 12/24 dB) e `Notch` (rede 50/60 Hz + harmônicos, largura fixa de 4 Hz). Detalhes em [FILTROS.md](../funcionalidades/FILTROS.md).

## Dinâmica: detector e gate (`dinamica/`, Tópico 10)

- **`detector.rs`** é comum a gate e compressor:
  - `Envelope` é um seguidor de um polo com ataque e release separados (constante de tempo de 63 %);
  - `DetectorNivel` mede `Pico` ou `Rms` e tem filtro *sidechain* opcional (`FiltroDetector::PassaAlta`, 100 Hz, Butterworth), aplicado só ao sinal medido.
- **`gate.rs`:**
  - detector de pico com *sidechain*;
  - histerese fixa de 6 dB e hold contado em amostras;
  - ganho com envelope exponencial (ataque ao abrir, release ao fechar);
  - linha de atraso de *lookahead* alocada em `preparar`;
  - `reducao_db()` dá a maior atenuação do bloco, `aberto()` alimenta `voz_ativa`;
  - com atenuação ≤ −90 dB, o ganho fechado é 0 exato.

## Compressor (`dinamica/{compressor.rs, curva.rs}`, Tópico 11)

- **`curva.rs`:**
  - curva estática com joelho quadrático (Giannoulis, Massberg e Reiss, *JAES* 2012, eq. 4), como funções puras `curva` e `reducao`;
  - `Razao` validada de 1 a 20 (`ErroDsp::RazaoForaDaFaixa`).
- **`compressor.rs`:** *feed-forward*, estrutura "log-domain, smooth decoupled":
  1. o `DetectorNivel` mede o nível, em RMS de 10 ms ou em pico (subida instantânea, queda de 10 ms);
  2. o nível vira dB, limitado a −120…+40;
  3. a curva dá a redução;
  4. um `Envelope` com ataque e release suaviza a redução em dB.
- **Compensação:** manual ou automática (metade da redução em 0 dBFS), num `ParametroSuavizado` linear de 20 ms.
- **Saída:** sempre finita.

## Equalizador e de-esser (`eq/`, `dinamica/de_esser.rs`, Tópico 12)

- **`filtros/biquad.rs`:** ganhou `passa_baixa`, `passa_banda` (0 dB no centro), `prateleira_graves` e `prateleira_agudos` (RBJ).
- **`eq/banda.rs`:**
  - `ConfigBanda` tem estado, tipo, frequência, ganho e `FatorQ` (0,1–10);
  - `Banda` suaviza frequência, ganho e Q, e recalcula os coeficientes a cada 32 amostras;
  - a presença (0–1) faz ligar, desligar e trocar de forma sem degrau.
- **`eq/equalizador.rs`:** 6 bandas fixas em série (`bandas_padrao()`, neutras).
- **`eq/resposta.rs`:** `resposta_em_frequencia` e `frequencias_logaritmicas`, para a interface; alocam.
- **`dinamica/de_esser.rs`:** EQ dinâmico. O detector é um passa-banda; a prateleira de agudos recebe a redução (razão 4:1) e é recalculada a cada 32 amostras quando ela muda.
