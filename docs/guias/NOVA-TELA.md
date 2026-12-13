# Passo a Passo — Novo Comando Tauri e Nova Tela

Roteiro para expor uma funcionalidade do núcleo Rust para a interface React em `web/`.

---

## Fluxo Obrigatório

```text
Domínio testado (mic_motor / mic_presets / mic_dispositivos)
  → Comando fino #[tauri::command] + #[specta::specta] (app/src/comandos/)
  → Capability mínima (app/capabilities/)
  → just bindings (web/bindings/ gerado)
  → features/{feature}/api.ts → Hook (TanStack Query / evento) → Componente → Tela
```

---

## 1. Contrato no Rust (`app`)

1. **Regra da lógica zero:** o comando Tauri nunca implementa regra de negócio ou cálculo de áudio. Ele apenas converte argumentos, chama o crate de domínio e devolve `Result<T, ErroComando>`.
2. **Síncrono × Assíncrono:**
   - Alterar `AtomicF32` / `AtomicBool` ou enfileirar em `rtrb` → comando **síncrono** (`pub fn ...`).
   - Ler/salvar preset em disco ou enumerar hardware WASAPI → comando **assíncrono** (`pub async fn ...`).
3. **Serialização e tipos:** structs de entrada/saída que cruzam a ponte usam `#[derive(Serialize, Deserialize, specta::Type)]` e `#[serde(rename_all = "camelCase")]`.
4. **Segurança:** nunca receba caminhos de arquivo arbitrários (`PathBuf`/`String`) da interface; passe apenas identificadores validados ou nomes sanitizados, e deixe `mic_presets` resolver o diretório oficial de dados do usuário.

## 2. Geração de Bindings (`tauri-specta`)

- Execute `just bindings`.
- **PROIBIDO** criar interfaces TypeScript manuais copiando structs do Rust ou editar qualquer arquivo dentro de `web/bindings/`.

## 3. Camada de Dados na Feature (`web/src/features/{feature}/`)

1. **`api.ts`:** único arquivo da feature autorizado a importar de `web/bindings/`. Encapsula as chamadas geradas.
2. **`hooks/`:**
   - Leitura e mutação discreta (listar dispositivos, carregar/salvar presets): use **TanStack Query** (`useQuery`, `useMutation` com invalidação explícita de query key).
   - Eventos assíncronos vindos do Rust (`dispositivo:desconectado`, `preset:trocado`): use o hook compartilhado `useEventoTauri`.
   - Telemetria contínua (30–60 Hz via `Channel`): escreva direto em `useRef` e desenhe com `<canvas>` + `requestAnimationFrame` (**proibido** `useState` em alta frequência).

## 4. Componentes e Tela

1. Componentes específicos da feature ficam em `web/src/features/{feature}/components/` com nomes concretos (`SeletorDispositivoEntrada`, `CartaoPreset`, `CurvaEqualizador`).
2. Controles reutilizáveis de áudio (`Knob`, `Fader`, `MedidorPicoRms`, `BotaoBypass`) ficam em `web/src/shared/components/audio/`.
3. A fonte da verdade dos parâmetros de áudio é sempre o Rust — não mantenha estado duplicado desconectado em stores locais.

## 5. Verificação Final

1. Rode `just check` (`rustfmt`, `clippy -D warnings`, `nextest`, `deny`, `tsc` e `biome`).
2. Atualize `docs/stack/APP_TAURI.md` ou `docs/stack/FRONTEND.md` se um novo evento, canal ou contrato global tiver sido criado.
