# Stack — Frontend React (`web`)

Interface gráfica construída com **React 19 + TypeScript + Vite**, executando dentro do WebView2 do Tauri 2 e organizada por features de domínio.

---

## 1. Arquitetura de Pastas

- `web/src/bindings/`: tipos TypeScript e wrappers `invoke` gerados automaticamente por `tauri-specta` via `make bindings`. **Nunca editado manualmente.**
- `web/src/features/`: módulos isolados por domínio (`entrada/`, `efeitos/`, `presets/`, `medidores/`, `configuracoes/`). Cada feature contém seu próprio `api.ts`, `hooks/` e `components/`.
- `web/src/shared/`: primitivos reutilizáveis de áudio (`Knob`, `Fader`, `MedidorCanvas`), hooks globais (`useEventoTauri`, `useCanalTelemetria`) e formatadores de unidade (`formatarDecibeis`, `formatarHertz`, `formatarMs`).

---

## 2. Sincronização de Estado com o Rust

1. **O Rust é a única fonte da verdade:** parâmetros da cadeia e preset ativo pertencem ao backend Rust.
2. **Consultas e mutações discretas:** gerenciadas com **TanStack Query** sobre as funções geradas em `features/{feature}/api.ts` (sem Axios nem `fetch` HTTP externo).
3. **Sliders de tempo real:** ao arrastar um controle contínuo, a UI atualiza visualmente o cursor local para resposta imediata e dispara o comando síncrono Tauri (que escreve num `AtomicF32` em microssegundos).
4. **Eventos push do backend:** escutados via `useEventoTauri`, que invalida a query correspondente no TanStack Query (ex.: ao trocar preset por atalho global ou reconectar microfone USB).

---

## 3. Renderização de Medidores e Espectro

- O `Channel` de telemetria entrega snapshots a 30–60 Hz diretamente para um `MutableRefObject<TelemetriaSnapshot>`.
- Componentes visuais de medição (`MedidorEntradaSaida`, `MedidorReducaoGanho`, `AnalisadorEspectro`) desenham em `<canvas>` dentro de um laço `requestAnimationFrame`.
- **Proibido** acoplar telemetria de alta frequência a `useState`, Context API ou stores reativas do React.

---

## 4. Segurança no Frontend

- Renderização textual sempre pelo auto-escaping nativo do JSX (**proibido** `dangerouslySetInnerHTML`, `innerHTML`, `outerHTML` ou `document.write`, fiscalizado pelo Biome com `noDangerouslySetInnerHtml: "error"`).
- Servidor de desenvolvimento Vite restrito exclusivamente a `127.0.0.1:5173` (`strictPort: true`).

---

## 5. Implementação (tópico 15)

| Peça | Local |
| :--- | :--- |
| Tema Chakra v3 (preto) | `src/theme/sistema.ts`, ver [DESIGN.md](../guias/DESIGN.md) |
| Layout | `src/layouts/{LayoutPrincipal, Cabecalho, IndicadorStatus}.tsx` |
| Cadeia | `src/features/efeitos/{definicoes.ts, components/*, hooks/useEfeitos.ts}` |
| Presets | `src/features/presets/{hooks/usePresets.ts, components/SeletorPreset.tsx}` |
| Dispositivos | `src/features/entrada/{hooks/useDispositivos.ts, components/PainelEntrada.tsx}` |
| Configurações | `src/features/configuracoes/{hooks/useConfiguracao.ts, components/PainelConfiguracoes.tsx}` |
| Motor | `src/features/motor/hooks/useMotor.ts` |
| Compartilhado | `src/shared/{components/{audio/*, Botao, Dialogo, Selecao, Notificacoes}, hooks/{useConsulta, useEventoTauri, useCanalTelemetria}, utils/unidades.ts}` |

**Ajuste em tempo real:** `useAjustarEfeito` atualiza o cache do TanStack Query na hora (o controle responde sem esperar o Rust) e envia `ajustar_efeito` com no máximo **um envio em voo por efeito**: ajustes que chegam durante o envio ficam só com o mais recente. Arrastar um knob a 60 Hz nunca empilha comandos, e o Rust aplica com rampa (sem estalo).

**Definições declarativas:** `features/efeitos/definicoes.ts` descreve cada efeito (título, frase, parâmetros com faixa/passo/unidade/escala, discretos, quais aparecem no modo simples). Os padrões do duplo clique vêm do Rust (`efeitos_padrao`), nunca escritos no TypeScript.

**Sem `useEffect` nas features:** eventos via `useEventoTauri`, telemetria via `useCanalTelemetria` (ambos em `shared/hooks`). Erros dos comandos viram toasts (`avisar.erro`) com a mensagem do `ErroComando`.
