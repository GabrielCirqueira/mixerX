# Equalizador Paramétrico

Corrige o timbre do microfone (tira o "abafado", dá corpo e presença) com 6 bandas configuráveis e a curva de resposta desenhada na tela.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Bandas em série | 6 biquads fixos (pré-alocados), coeficientes do *Audio EQ Cookbook* (RBJ) |
| Formas | Prateleira de graves, sino (*peaking*), prateleira de agudos, passa-alta, passa-baixa e notch |
| Mudanças ao vivo | Frequência (rampa exponencial), ganho (linear) e Q (exponencial) em 20 ms; coeficientes recalculados a cada 32 amostras durante a rampa, nunca por amostra |
| Ligar e desligar banda | A banda entra e sai por uma rampa de presença de 20 ms (`x + p·(filtrada − x)`) |
| Trocar a forma | A banda sai (20 ms), troca e volta, sem degrau |
| Curva | `dsp::resposta_em_frequencia` soma a resposta das bandas ativas; roda na thread de controle (`ControleMotor::resposta_eq`) |
| Padrão neutro | Todas as bandas em 0 dB: o som não muda até o usuário mexer |

## Parâmetros (por banda)

| Nome | Faixa | Padrão | Unidade | Suavizado |
| :--- | :--- | :--- | :--- | :--- |
| `estado` | `Ativa` / `Inativa` | ver abaixo | enum | sim (presença em 20 ms) |
| `tipo` | `PrateleiraGraves` / `Sino` / `PrateleiraAgudos` / `PassaAlta` / `PassaBaixa` / `Notch` | ver abaixo | enum | sim (sai, troca, volta) |
| `frequencia` | 20 a 20 000 | ver abaixo | Hz | sim (exponencial) |
| `ganho` | −18 a +18 | 0 | dB | sim (linear) |
| `q` | 0,1 a 10 | ver abaixo | — | sim (exponencial) |

Bandas padrão:

| Banda | Forma | Frequência | Q | Estado |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Prateleira de graves | 100 Hz | 0,707 | ativa |
| 2 | Sino | 400 Hz | 1 | ativa |
| 3 | Sino | 3 kHz | 1 | ativa |
| 4 | Sino | 5 kHz | 2 | ativa |
| 5 | Passa-baixa | 18 kHz | 0,707 | inativa |
| 6 | Prateleira de agudos | 10 kHz | 0,707 | ativa |

## Na cadeia

- **Posição:** `… → Gate → Equalizador → DeEsser → Compressor → …`. O timbre é ajustado antes do controle de volume.
- **Latência:** `0` amostras (IIR de fase mínima).
- **Custo medido:** `9,3 µs` por bloco de 480 amostras, no pior caso (6 bandas ativas e uma em rampa). A meta era < 100 µs.

## Preset (JSON)

```json
"eq": {
  "ativo": true,
  "bandas": [
    { "ativa": true, "tipo": "prateleira_graves", "frequencia_hz": 100.0, "ganho_db": 0.0, "q": 0.707 },
    { "ativa": true, "tipo": "sino", "frequencia_hz": 400.0, "ganho_db": 0.0, "q": 1.0 },
    { "ativa": true, "tipo": "sino", "frequencia_hz": 3000.0, "ganho_db": 0.0, "q": 1.0 },
    { "ativa": true, "tipo": "sino", "frequencia_hz": 5000.0, "ganho_db": 0.0, "q": 2.0 },
    { "ativa": false, "tipo": "passa_baixa", "frequencia_hz": 18000.0, "ganho_db": 0.0, "q": 0.707 },
    { "ativa": true, "tipo": "prateleira_agudos", "frequencia_hz": 10000.0, "ganho_db": 0.0, "q": 0.707 }
  ]
}
```

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `definir_estado_efeito` | Liga ou ignora o equalizador inteiro, sem estalo (tópico 14) |
| `definir_banda_eq` | Muda uma banda (tópico 14) |
| `resposta_eq` | Pontos da curva para o gráfico (tópico 14) |

Hoje a API é `ControleMotor::{definir_banda_eq, resposta_eq}` (`ErroMotor::BandaInexistente` fora de `0..6`).

## Testes

- `crates/dsp/src/eq/equalizador.rs`:
  - suíte básica do `Processador`;
  - as bandas padrão não mudam o som;
  - sino de 1 kHz com +6 dB e Q 1 mede +6 dB (± 0,2);
  - com as 6 formas misturadas, a curva calculada bate com a medida por seno em 10 frequências (± 0,5 dB);
  - mudar a frequência de uma banda a cada 100 ms com +12 dB não estala;
  - ligar, desligar e trocar a forma da banda não estala.
- `crates/dsp/src/filtros/biquad.rs`: prateleiras com meio ganho no corte e ganho cheio longe dele; passa-baixa a −3 dB no corte; passa-banda a 0 dB no centro.
- `crates/motor/tests/cadeia_padrao.rs`: banda mudada ao vivo pelo controle mede +6 dB, a `resposta_eq` bate, e banda inexistente dá erro.
- `crates/dsp/benches/processamento.rs`: `eq_6_bandas_em_rampa_bloco_480_amostras`.

## Código

| Peça | Local |
| :--- | :--- |
| DSP | `crates/dsp/src/eq/{banda.rs, equalizador.rs, resposta.rs}`; coeficientes em `filtros/biquad.rs` |
| Motor | `crates/motor/src/efeitos/eq.rs` (`EfeitoEqualizador`), `ParametrosEq` e `ParametrosBanda` em `parametros.rs` |
| Preset | `crates/presets/src/efeitos/eq.rs` (`ConfigEq`, `ConfigBandaEq`) |
| App / Web | tópicos 14 e 15 |
