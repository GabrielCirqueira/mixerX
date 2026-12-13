# Progresso, Roadmap e Melhorias

Dois fluxos complementares, sempre com **índice central + arquivos paginados** (no máximo 20 itens por arquivo).

| Fluxo | Quando usar | Índice | Páginas |
| :--- | :--- | :--- | :--- |
| **Roadmap** | Efeito novo, épico, arquitetura, mudança estrutural | [PROGRESSO_ROADMAP.md](PROGRESSO_ROADMAP.md) | `PROGRESSO_ROADMAP_1.md`, `_2.md`, … |
| **Melhorias** | Bug pontual, ajuste de estalo/latência, UI, script | [MELHORIAS.md](melhorias/MELHORIAS.md) | `MELHORIAS_1.md`, `_2.md`, … |

O arquivo `ROADMAP.md` na raiz do repositório contém **apenas o lote que está em andamento**. Cada vez que começa um lote novo de tópicos, ele é **reescrito** — todo o histórico concluído permanece no índice e nas páginas paginadas desta pasta.

Modelo pronto para copiar: [ROADMAP.TEMPLATE.md](ROADMAP.TEMPLATE.md).

---

## Como gerar um `ROADMAP.md`

O script [update_roadmap.py](update_roadmap.py) (acionado via `just progresso`) lê o `ROADMAP.md` da raiz com expressões regulares estritas. Qualquer desvio (hífen no lugar de travessão, checklist sem negrito ou ID fora da tabela) impede a sincronização.

Copie o template, troque os números e títulos e mantenha **estas quatro peças, nesta ordem**:

### 1. Título do lote

```markdown
# Roadmap — Nome curto do lote
```

Use o travessão `—` (não o hífen `-`). O comando `just progresso` extrai o nome depois de `Roadmap —` para o cabeçalho da página paginada.

### 2. Faixa de IDs

```markdown
**Numeração:** tópicos 1–20.
```

- A linha precisa conter `Numeração:` e `tópicos INÍCIO–FIM`.
- O intervalo representa o lote **atual**, e o próximo lote começa em `último_id + 1` (ex.: `21–40`).

### 3. Tabela `## Índice`

```markdown
## Índice

| # | Tópico |
|---|---|
| 3 | Unidades físicas e trait Processador em mic_dsp |
| 4 | Captura WASAPI e passthrough para o VB-Cable |
```

- Primeira célula = número inteiro (ID do tópico).
- Segunda célula = título curto, **idêntico** ao do checklist.
- Sem `[x]` e sem prefixo `Tópico N —`.

### 4. Checklist `## Checklist`

```markdown
## Checklist

- [ ] **3. Unidades físicas e trait Processador em mic_dsp**
- [x] **4. Captura WASAPI e passthrough para o VB-Cable**
```

Desenho exato obrigatório:
`- [ ]` ou `- [x]` + espaço + `**` + `ID` + `.` + espaço + `título` + `**`

| Funciona | Não funciona |
| :--- | :--- |
| `- [x] **3. Título**` | `- [x] 3. Título` |
| `- [ ] **4. Título**` | `- [x] **Tópico 3 — Título**` |
| | `- [x] **3 — Título**` |
| | `* [x] **3. Título**` |

### 5. Detalhamento (guia de implementação, ignorado pelo script)

```markdown
### Tópico 3 — Título curto

**O que existe hoje:** o que o sistema faz (ou ainda não faz) agora.

**Por que importa:** o custo técnico ou acústico de deixar como está.

**O que precisa acontecer:** critérios concretos para dar o tópico como concluído.
```

---

## Sequência de Trabalho

1. Copie [ROADMAP.TEMPLATE.md](ROADMAP.TEMPLATE.md) para `ROADMAP.md` na raiz do repositório.
2. Preencha título, `Numeração`, índice, checklist e detalhamento do lote.
3. Rode `just progresso` (`python3 docs/progresso/update_roadmap.py`) — cria `PROGRESSO_ROADMAP_N.md` se ainda não existir e reconstrói o índice preservando lotes anteriores.
4. Implemente o tópico seguindo [../guias/PARA-IA.md](../guias/PARA-IA.md).
5. Ao concluir: marque `[x]` no `ROADMAP.md` **e** preencha a seção `### ✅ Tópico N` na página paginada incluindo obrigatoriamente o campo **Verificação** (testes + benchmark).
6. Rode `just progresso` novamente para atualizar o status no índice central.

Páginas: IDs `1–20` → `_1.md`; `21–40` → `_2.md`; `41–60` → `_3.md`.

### Modelo de Tópico Concluído (com Verificação de Áudio)

```markdown
### ✅ Tópico 5 — Noise gate
- **Status**: Concluído
- **Implementação**: Gate com limiar, ataque, hold, release e atenuação configurável em `mic_dsp`.
- **Verificação**: 6 testes + `assert_no_alloc` em `crates/mic_dsp/tests/gate.rs`; bench `0,02 ms` por bloco de 480 amostras.
- **Arquivos**: `crates/mic_dsp/src/dinamica/gate.rs`, `crates/mic_presets/src/efeitos/gate.rs`
```

Se a mudança alterar contrato ou arquitetura, atualize também:

- DSP / IA → [DSP.md](../stack/DSP.md) ou [IA_RUIDO.md](../stack/IA_RUIDO.md)
- Motor / Dispositivos → [MOTOR.md](../stack/MOTOR.md) ou [DISPOSITIVOS.md](../stack/DISPOSITIVOS.md)
- Tauri / Frontend → [APP_TAURI.md](../stack/APP_TAURI.md) ou [FRONTEND.md](../stack/FRONTEND.md)
- Especificação do efeito → `docs/funcionalidades/{EFEITO}.md`
- Visão global / árvore → [DOCUMENTACAO_TECNICA.md](../referencia/DOCUMENTACAO_TECNICA.md) e [STRUCTURE.md](../referencia/STRUCTURE.md)

---

## Melhorias Pontuais

Correções de bugs, estalos específicos de hardware e refinamentos pequenos não entram no `ROADMAP.md`. Siga o fluxo em [melhorias/README.md](melhorias/README.md) (`M1`, `M2`, …, 20 por página).
