# Como registrar melhorias

Este diretório concentra o histórico de melhorias pontuais do MixerX (correções de bugs, eliminação de estalos específicos de dispositivos, refinamentos de UI/UX e ajustes de scripts/CI).

Novos efeitos de áudio, épicos e mudanças arquiteturais **não** entram aqui — vão para o `ROADMAP.md` da raiz (veja [../README.md](../README.md)).

---

## Estrutura

| Arquivo | Conteúdo |
|---|---|
| [MELHORIAS.md](MELHORIAS.md) | Índice central com todas as melhorias (`M1`, `M2`, …) |
| [MELHORIAS_1.md](MELHORIAS_1.md) | Detalhamento das melhorias **M1–M20** |
| `MELHORIAS_N.md` | Próximos blocos de 20 melhorias cada (`N = ceil(id / 20)`) |

Cada arquivo sequencial agrupa **até 20 melhorias**.

---

## Fluxo para registrar uma nova melhoria

### 1. Definir o próximo ID

Consulte a tabela em [MELHORIAS.md](MELHORIAS.md) e use o próximo identificador livre (ex.: após `M3`, use `M4`).

### 2. Adicionar a linha no índice central (`MELHORIAS.md`)

```markdown
| M1 | Título curto da melhoria | ✅ Concluído | DD/MM/AAAA | [ver](MELHORIAS_1.md) |
```

### 3. Escolher o arquivo paginado

- Melhorias **M1–M20** → `MELHORIAS_1.md`
- Melhorias **M21–M40** → `MELHORIAS_2.md`

Quando um arquivo atingir 20 itens, crie o próximo e adicione o link no cabeçalho de [MELHORIAS.md](MELHORIAS.md).

### 4. Escrever o detalhamento

No final da página correspondente (incluindo **Como reproduzir** sempre que envolver áudio, dispositivo ou latência):

```markdown
### ✅ Melhoria 1 — Título descritivo

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: O que estava errado ou faltando.
- **Como reproduzir**: Dispositivo, taxa de amostragem (ex.: 44,1 kHz USB) e ação que gerava o estalo/falha (opcional para ajustes puramente visuais).
- **Solução**: O que foi feito e como foi verificado.
- **Arquivos**: `crates/mic_dispositivos/src/...`, `web/src/...`

---
```

> Não indente o conteúdo com 4 espaços no início da linha para não transformá-lo em bloco de código no Markdown.

### 5. Atualizar documentação relacionada

Se a melhoria alterar comportamento documentado:

- DSP / Motor / Dispositivos → `docs/stack/`
- Parâmetros ou regras de um efeito → `docs/funcionalidades/`
- Interface React / Tauri → [FRONTEND.md](../../stack/FRONTEND.md) ou [APP_TAURI.md](../../stack/APP_TAURI.md)

---

## Convenções

- **ID:** prefixo `M` + número sequencial (`M1`, `M2`, …).
- **Status:** `✅ Concluído`, `🔄 Em andamento` ou `⏳ Pendente`.
- **Data:** `DD/MM/AAAA` na tabela do índice; por extenso no detalhamento.
- **Uma melhoria por ID:** nunca agrupe correções independentes no mesmo registro.
