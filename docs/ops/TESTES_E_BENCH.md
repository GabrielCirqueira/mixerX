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
# Testes dos crates de núcleo (nextest, com fallback para cargo test) + doc-tests
make test

# Apenas um efeito específico durante desenvolvimento
cargo nextest run -p dsp gate

# Benchmarks com relatório HTML em target/criterion/
make bench
```

---

## 4. Infraestrutura pronta (`dsp::testes`)

O módulo `crates/dsp/src/testes.rs` só compila em `cfg(test)` ou com a feature `testes`
(ligada automaticamente para `tests/` e `benches/` pela auto-dependência em `[dev-dependencies]`).
Nada dele vai para o binário de produção.

| Item | Uso |
| :--- | :--- |
| `seno(freq, amplitude, taxa, n)` | Sinal conhecido para resposta em frequência |
| `ruido_branco(semente, amplitude, n)` | Ruído determinístico (xorshift): mesma semente → mesma sequência |
| `silencio(n)`, `impulso(n)`, `degrau(n)` | Testes de estado, resposta ao impulso e transiente |
| `varredura(f_inicial, f_final, taxa, n)` | Varredura logarítmica (sweep) |
| `bloco_hostil()` | 480 amostras com `NaN`, `±inf`, `±1e30`, `f32::MAX/MIN` e subnormais |
| `processar_em_blocos(proc, entrada)` | Roda o sinal em blocos de 480 e devolve a saída |
| `ganho_em_frequencia(proc, freq, taxa)` | Ganho em dB (RMS saída/entrada), descartando o primeiro quarto (transiente) |
| `ler_wav` / `escrever_wav` | Fixtures em `assets/testes/` via `hound` |
| `GanhoUnitario` | Processador de referência que valida a própria infraestrutura |

### Suíte básica em uma linha

```rust
#[cfg(test)]
mod tests {
    use super::*;

    dsp::suite_basica_processador!(suite_basica, MeuEfeito::new());
}
```

Gera dois testes: **saída finita com bloco hostil** e **`resetar()` restaura o estado inicial**
(processa ruído, reseta e compara bit a bit com uma instância nova).

### Não alocação

`crates/dsp/tests/nao_aloca.rs` instala `AllocDisabler` como alocador global. Para cobrir um efeito
novo, adicione uma linha em `todos_os_efeitos_nao_alocam`:

```rust
verificar_nao_aloca(MeuEfeito::new());
```

`preparar()` roda fora da região protegida (pode alocar); `processar()` e `resetar()` rodam dentro
de `assert_no_alloc`. Uma alocação aborta o processo (`memory allocation of N bytes failed`, SIGABRT),
então a violação nunca passa despercebida. Isso foi validado com um processador sabotado que chamava
`Vec::with_capacity` dentro de `processar`.

### Benchmarks

`crates/dsp/benches/processamento.rs` (criterion, `harness = false`) mede um bloco de 480 amostras
a 48 kHz. Cada efeito novo ganha uma função e entra em `criterion_group!`.
