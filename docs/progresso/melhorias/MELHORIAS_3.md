# Melhorias — Página 3 (M41+)

> Detalhamento das melhorias pontuais a partir da **M41**.
> Veja as regras de preenchimento em [README.md](README.md).

---

### ✅ Melhoria 41 — API e hooks do mixer dos fones no frontend

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: A interface não tinha camada de dados para o mixer dos fones: status, perfis e ajustes em tempo real.
- **Solução**: Nova feature `web/src/features/saida`: `api.ts` é o único ponto que chama os bindings; hooks de status (com evento `saida:estado`), fontes e fones, perfis (CRUD, importar e exportar, evento `saida:preset-alterado`), ajuste de efeitos com envio em voo e coalescência do último valor (sem enfileirar e sem perder o último ajuste) e canal de medidores compartilhado entre telas, guardado em `ref` para o desenho a 60 fps não passar pelo estado do React.
- **Arquivos**: `web/src/features/saida/api.ts`, `web/src/features/saida/hooks/*`

---

### ✅ Melhoria 42 — Definições e textos de ajuda dos controles do mixer

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Cada efeito do mixer precisava de faixas, unidades e uma explicação em português simples, separando o que aparece no modo Comum do que é só do Avançado.
- **Solução**: `definicoes.ts` descreve os 9 cartões (volume extra, graves, clareza, EQ de 10 bandas, compressor, volume estourado, espacialidade, volume geral e limitador) com faixa, passo, unidade, dica e marcação `comum`, mais a descrição de cada um dos 10 perfis de fábrica.
- **Arquivos**: `web/src/features/saida/definicoes.ts`

---
