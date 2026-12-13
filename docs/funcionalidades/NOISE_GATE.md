# Noise Gate

Deixa o microfone em silêncio (ou só mais baixo) quando você não está falando: tira o "ar" que sobra depois da IA, a respiração e os estalos de boca entre as frases.

---

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Detector | Pico com envelope (sobe em 0,1 ms, cai em 20 ms) medido depois de um passa-alta de 100 Hz (*sidechain*): ronco e batida na mesa não abrem o gate |
| Abertura | Quando o nível passa do `limiar`, o ganho sobe até 1 no tempo de `ataque` |
| Histerese | Só começa a fechar 6 dB abaixo do limiar: um nível oscilando na borda não abre e fecha em rajada |
| Sustentação (*hold*) | Depois que a voz cai, fica aberto pelo `hold`, para não cortar o fim das sílabas |
| Fechamento (*release*) | O ganho desce até a `atenuacao` no tempo de `release` |
| Lookahead | O áudio é atrasado em 0–3 ms enquanto o detector olha à frente: o gate abre antes da palavra chegar e não come a primeira consoante |
| Sem clique | Ganho sempre em rampa exponencial (nunca em degrau); com −90 dB, o fechado é silêncio exato |

## Parâmetros

| Nome | Faixa | Padrão | Unidade | Suavizado |
| :--- | :--- | :--- | :--- | :--- |
| `ativo` | `Ativo` / `Ignorado` | `Ativo` | enum | sim (crossfade de 1 bloco, latência constante) |
| `limiar` | −80 a 0 | −45 | dBFS | sim (pelo envelope de ganho) |
| `atenuacao` | −90 (silêncio) a −6 | −80 | dB | sim (pelo envelope de ganho) |
| `ataque` | 0,1 a 50 | 2 | ms | — |
| `hold` | 0 a 500 | 80 | ms | — |
| `release` | 5 a 1000 | 150 | ms | — |
| `lookahead` | 0 a 3 | 2 | ms | vale na próxima cadeia montada (muda a latência) |

## Na cadeia

- **Posição:** `… → SupressaoRuido → Gate → (EQ) → … → GanhoSaida → Limiter`. Depois da IA, o detector mede a voz já limpa, e o limiar pode ficar mais baixo.
- **Latência:** o lookahead (2 ms = 96 amostras no padrão).
- **Custo medido:** `2,3 µs` por bloco de 480 amostras.
- **Telemetria:** `voz_ativa` (gate aberto) e `reducao.gate_db` (maior atenuação do último bloco).

## Preset (JSON)

```json
"gate": {
  "ativo": true,
  "limiar_db": -45.0,
  "atenuacao_db": -80.0,
  "ataque_ms": 2.0,
  "hold_ms": 80.0,
  "release_ms": 150.0,
  "lookahead_ms": 2.0
}
```

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `definir_estado_efeito` | Liga ou ignora o gate, sem estalo (tópico 14) |
| `definir_gate` | Limiar, atenuação, tempos e lookahead (tópico 14) |

Hoje a API é `ControleMotor::{definir_limiar_gate, definir_atenuacao_gate, definir_tempos_gate, definir_lookahead_gate}`.

## Testes

- `crates/dsp/src/dinamica/gate.rs`:
  - suíte básica do `Processador`;
  - ruído a −60 dB com limiar −45 sai exatamente 40 dB abaixo (atenuação configurada); com −90, silêncio;
  - seno a −20 dB passa idêntico (só atrasado) depois do ataque;
  - o lookahead preserva os primeiros 2 ms da palavra (> 3 dB melhor que sem lookahead);
  - nível oscilando ±2 dB em torno do limiar: no máximo 1 transição em 2 s (histerese);
  - abrindo e fechando a cada 200 ms, a derivada da saída não passa a da entrada (sem clique);
  - o hold segura o gate aberto 100 ms depois do fim da fala, e ele fecha antes de 300 ms.
- `crates/dsp/src/dinamica/detector.rs`: envelope chega a 63 % no tempo de ataque; RMS de um seno; o *sidechain* ignora 30 Hz.
- `crates/motor/tests/cadeia_padrao.rs`: chiado silenciado e voz intacta na cadeia, telemetria (`voz_ativa`, redução), limiar mudando ao vivo, ligar e desligar o gate a cada 100 ms sem estalo.
- `crates/dsp/benches/processamento.rs`: `gate_bloco_480_amostras`.

## Código

| Peça | Local |
| :--- | :--- |
| DSP | `crates/dsp/src/dinamica/{gate.rs, detector.rs}` (o detector é reaproveitado pelo compressor) |
| Motor | `crates/motor/src/efeitos/gate.rs`, `ParametrosGate` em `parametros.rs`, `Efeito::Gate` |
| Preset | `crates/presets/src/efeitos/gate.rs` (`ConfigGate`) |
| App / Web | tópicos 14 e 15 |
