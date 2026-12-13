# Testes de Áudio e Benchmarks

Em DSP de tempo real, escutar manualmente não substitui verificação matemática automatizada. Todo efeito em `mic_dsp` e toda orquestração em `mic_motor` exigem cobertura determinística.

---

## 1. Camadas de Teste

| Camada | Ferramenta | O que valida |
| :--- | :--- | :--- |
| **Sinal conhecido** | `cargo nextest` | Resposta em frequência/amplitude com senoides, impulso unitário e degrau |
| **Limites e estado** | `cargo nextest` | Teto do Limiter, silêncio do Gate, restauração exata em `resetar()` |
| **Propriedades** | `proptest` | Ausência de `NaN`/`Inf`, estabilidade numérica e respeito a tetos para entradas aleatórias |
| **Zero alocação** | `assert_no_alloc` | Garante em tempo de teste que `processar()` não aloca nem desaloca memória no heap |
| **Áudio real (`.wav`)** | Fixtures em `assets/testes/` | Processamento offline da cadeia completa comparado contra referência com tolerância controlada |
| **Desempenho** | `criterion` (`benches/`) | Tempo médio e percentil p99 para processar 480 amostras a 48 kHz |

---

## 2. Orçamento Rigoroso de Tempo Real

- **Tamanho do bloco de referência:** `480` amostras a `48_000 Hz` = **`10,0 ms`** de janela real.
- **Teto da cadeia completa (incluindo IA):** **`< 3,0 ms`** em CPU intermediária (folga > 3× contra *underruns* do escalonador do Windows).
- **Teto de cada efeito clássico (filtro, gate, EQ, compressor, limiter):** **`< 0,05 ms`** por bloco.

---

## 3. Executando Localmente

```bash
# Todos os testes do workspace isolados por processo
cargo nextest run --workspace

# Apenas um efeito específico durante desenvolvimento
cargo nextest run -p mic_dsp gate

# Exemplos das docstrings (///)
cargo test --doc --workspace

# Benchmarks com relatório HTML em target/criterion/
cargo bench -p mic_dsp
```
