# Passo a Passo — Novo Efeito de Áudio

Roteiro obrigatório de ponta a ponta para adicionar um efeito DSP à cadeia do MixerX sem violar as garantias de tempo real.

---

## Visão do Fluxo

```text
1. Unidades (mic_dsp) → 2. Processador + Testes + Bench (mic_dsp)
→ 3. Config serde + Migração (mic_presets) → 4. Enum Efeito + Atômicos (mic_motor)
→ 5. Comando Tauri (app) → 6. Bindings + UI (web) → 7. Doc + Progresso + just check
```

---

## Etapa 1 — Tipos e Unidades (`mic_dsp`)

1. Verifique em `crates/mic_dsp/src/unidades.rs` se todas as unidades necessárias já existem (`Decibeis`, `Hertz`, `Milissegundos`, `Amostras`, `TaxaAmostragem`, `GanhoLinear`).
2. Se precisar de um domínio novo (ex.: `FatorQ`, `RazaoCompressao`), crie um **newtype** com campo privado, validação em `TryFrom<f32>` retornando `ErroDsp` e testes unitários dos limites.

## Etapa 2 — Processador Puro (`mic_dsp`)

1. Crie `crates/mic_dsp/src/{grupo}/{efeito}.rs` (ex.: `dinamica/gate.rs`).
2. Implemente o trait `Processador`:
   - `preparar(&mut self, taxa: TaxaAmostragem, bloco_maximo: Amostras)`: faça **toda** alocação de buffers e cálculo inicial de coeficientes aqui.
   - `processar(&mut self, bloco: &mut [f32])`: zero alocação, zero lock, zero log, zero `unwrap()`. Aplique *smoothing* nos parâmetros contínuos e proteja a saída contra `NaN`/infinito.
   - `resetar(&mut self)`: zere envelopes, linhas de atraso e estados de filtro.
   - `latencia(&self) -> Amostras`: informe o atraso real em amostras (ou `Amostras::ZERO`).
3. Reexporte o tipo em `{grupo}.rs` e no `lib.rs` se ele fizer parte da API pública do crate.

## Etapa 3 — Testes Obrigatórios e Benchmark (`mic_dsp`)

1. **Sinal conhecido:** valide atenuação/ganho esperado com senoides sintéticas.
2. **Limites e bordas:** silêncio absoluto, fundo de escala (`1.0` / `-1.0`), `NaN` na entrada.
3. **Propriedade (`proptest`):** prove a invariante principal para blocos arbitrários.
4. **Não alocação (`assert_no_alloc`):** garanta que `processar()` não toca no alocador global.
5. **Benchmark (`criterion`):** adicione o efeito em `crates/mic_dsp/benches/` e verifique que o orçamento total da cadeia permanece **< 3 ms** por bloco de 480 amostras (48 kHz).

## Etapa 4 — Configuração Serializável (`mic_presets`)

1. Crie `Config{Efeito}` em `crates/mic_presets/src/efeitos/{efeito}.rs` com `#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]` e `#[serde(default)]`.
2. Defina `Default` com valores seguros de fábrica (constantes nomeadas com unidade).
3. Se alterar o formato de um preset já existente, incremente `VERSAO_SCHEMA_ATUAL` e escreva a função `migrar_vN_para_vN1`.
4. Implemente a conversão explícita na fronteira (`{Efeito}::from_config(&config)`).

## Etapa 5 — Integração no Motor (`mic_motor`)

1. Adicione a variante correspondente no `enum Efeito` (`crates/mic_motor/src/efeito.rs`).
2. Trate a nova variante em todos os `match` exaustivos (proibido `_ =>`).
3. Para controles contínuos de tempo real (sliders), exponha os `AtomicF32` / `AtomicBool` agrupados no bloco de parâmetros do efeito em `mic_motor`.

## Etapa 6 — Ponte Tauri (`app`)

1. Adicione comandos finos (máximo ~15 linhas, lógica zero) em `app/src/comandos/efeitos.rs` com `#[tauri::command]` e `#[specta::specta]`.
2. Valide entradas primitivas convertendo imediatamente via `TryFrom` para os newtypes de `mic_dsp` e retorne `Result<T, ErroComando>`.
3. Registre o comando em `app/src/lib.rs` e verifique `app/capabilities/`.

## Etapa 7 — Interface (`web`)

1. Rode `just bindings` para atualizar `web/bindings/`.
2. Crie `web/src/features/efeitos/{efeito}/` com `api.ts`, hooks e componentes usando os controles de `shared/components/audio/`.
3. Exiba sempre a unidade física formatada (`dB`, `Hz`, `ms`, `:1`).

## Etapa 8 — Documentação e Fechamento

1. Crie ou atualize `docs/funcionalidades/{EFEITO}.md` seguindo o modelo de [funcionalidades/README.md](../funcionalidades/README.md).
2. Marque o tópico no `ROADMAP.md`, preencha o campo **Verificação** na página paginada em `docs/progresso/` e rode `just progresso`.
3. Execute `just check` até passar sem avisos.
