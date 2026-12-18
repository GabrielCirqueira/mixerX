# Stack — Aplicação Desktop Tauri 2 (`app`)

O `app/` é a raiz de composição: o único crate que conhece `motor`, `dispositivos`, `presets` e `dsp` juntos. Ele abre os dispositivos, guarda o estado, expõe comandos finos à interface e envia eventos e telemetria.

---

## 1. Módulos

| Módulo | Papel |
| :--- | :--- |
| `lib.rs` | Plugins, `especificacao()` (fonte dos bindings), `setup` e encerramento limpo |
| `estado.rs` | `EstadoApp`: um `Mutex` por parte (`audio`, `presets`, `configuracao`, `canal`), operações usadas pelos comandos |
| `ciclo_vida.rs` | `ServicoAudio`: escolhe dispositivos, cria a ponte, recria o motor, aplica o preset; `EstadoMotor` (`Parado`, `Iniciando`, `Rodando`, `Reconectando`, `Falhou`) |
| `fluxos.rs` | Thread `mixerx-fluxos`, dona dos `cpal::Stream` (que não podem trocar de thread no Windows) |
| `sessao.rs` | `SessaoPresets`: preset em edição, `AjusteEfeito`, salvamento automático |
| `telemetria.rs` | Thread `mixerx-telemetria` (~30 Hz): pacote pelo canal, alertas, falhas de dispositivo, salvamento automático |
| `eventos.rs` | Eventos tipados |
| `erro.rs` | `ErroComando { codigo, mensagem }` |
| `atualizacao.rs` | Consulta a release do GitHub, download, instalação e proxy |
| `saida/` | Mixer do equalizador do PC, separado do motor do microfone |
| `comandos/*.rs` | Comandos, lógica zero |
| `bin/exportar_bindings.rs` | Gera `web/src/bindings/index.ts` (`make bindings`) |

**Ordem de travamento:** `presets` antes de `audio`; `configuracao` sozinha. Assim nunca há *deadlock* entre comandos e a thread de telemetria.

## 2. Ciclo de vida

1. `setup`: resolve `%APPDATA%\MixerX`, abre `configuracao.json` e o preset ativo, sobe a telemetria e devolve a janela na hora.
2. Thread `mixerx-inicio`: carrega a IA de ruído **fora** do lock do áudio (`ServicoInferencia::iniciar` + `instalar_supressao_ruido`) e abre o microfone salvo (ou o padrão do Windows) e o VB-Cable, aplicando o preset salvo. Emite `motor:estado`.
3. Trocar dispositivo: `ControleMotor::recriar_motor` cria um motor novo mantendo parâmetros e IA; os fluxos antigos são fechados antes.
4. `RunEvent::Exit`: para a telemetria, grava o preset pendente e fecha os fluxos.

## 3. Comandos

Todos são `async` (rodam fora da thread principal) e devolvem `Result<T, ErroComando>`.

| Arquivo | Comandos |
| :--- | :--- |
| `ambiente.rs` | `info_app` |
| `dispositivos.rs` | `listar_entradas`, `listar_saidas`, `status_cabo_virtual`, `escolher_entrada(id)`, `escolher_saida(id)` |
| `motor.rs` | `status_motor`, `iniciar_motor`, `parar_motor`, `definir_bypass_geral(bypass)` |
| `efeitos.rs` | `ajustar_efeito(ajuste: AjusteEfeito)` — configuração completa de um efeito, inclusive `ativo`; `efeitos_padrao`; `resposta_eq(eq)` (256 pontos log, mesma conta do áudio); `frequencias_espectro` |
| `presets.rs` | `listar_presets`, `preset_atual`, `aplicar_preset(id)`, `salvar_preset`, `salvar_preset_como(nome)`, `renomear_preset(id, nome)`, `duplicar_preset(id)`, `apagar_preset(id)`, `importar_preset`, `exportar_preset(id)` (diálogos nativos abertos pelo Rust: a interface nunca envia caminhos) |
| `configuracoes.rs` | `ler_configuracao`, `salvar_configuracao(configuracao)` |
| `telemetria.rs` | `abrir_canal_telemetria(canal)` |
| `teste_mic.rs` | Monitor e teste A/B: `status_monitor`, `definir_monitor`, `iniciar_teste_mic`, `estado_teste_mic`, `tocar_teste_mic`, `escolher_versao_teste`, `parar_teste_mic`, `exportar_teste_mic` |
| `vozes.rs` | `voz_atual`, `definir_voz` |
| `saida.rs` | Equalizador do PC: dispositivos, ligar/desligar, efeitos, perfis, curva, aplicativos e `abrir_configuracoes_som`. Lista completa em [MIXER_FONES.md](../funcionalidades/MIXER_FONES.md) |
| `atualizacao.rs` | `verificar_atualizacao`, `instalar_atualizacao`, `concluir_atualizacao` |
| `sistema.rs` | `definir_mudo`, `confirmar_aviso_bandeja`, `sair_do_app` |

`AjusteEfeito` é um enum `{ efeito, config }` (`ganho_entrada`, `passa_alta`, `notch`, `supressao_ruido`, `gate`, `eq`, `de_esser`, `compressor`, `ganho_saida`, `limiter`). O estado grava no preset, aplica no motor (`aplicar_preset` manda só os estados que mudaram) e agenda o salvamento automático.

## 4. Eventos

| Nome | Carga | Quando |
| :--- | :--- | :--- |
| `dispositivo:desconectado` | `{ direcao, nome }` | O driver avisou que o dispositivo sumiu |
| `dispositivo:reconectado` | `{ direcao, nome }` | O dispositivo voltou (tópico 18) |
| `motor:estado` | `StatusMotor` | Ao iniciar, parar, trocar dispositivo, bypass ou falha |
| `preset:alterado` | `PresetAtual` | Troca, renomeação, apagar o ativo, cópia "(editado)" criada pelo salvamento |
| `motor:alerta` | `{ tipo, mensagem }` | CPU acima de 90 % ou efeito isolado por `NaN` (no máximo a cada 10 s por tipo) |
| `teste:pronto` | resultado do teste | Gravação A/B terminou |
| `janela:para-bandeja` | — | Primeira vez que a janela fecha para a bandeja |
| `saida:estado` | `StatusSaida` | Liga, desliga, troca rota ou falha do equalizador do PC |
| `saida:preset-alterado` | `PresetSaidaAtual` | Troca ou edição de perfil do equalizador |
| `atualizacao:progresso` | `{ baixado, total, etapa }` | Download ou instalação da versão nova |

## 5. Canal de telemetria

A interface abre **um** `Channel<PacoteTelemetria>` (`useCanalTelemetria`). A thread `mixerx-telemetria` lê o `triple_buffer` do motor a cada 33 ms, aplica a balística (`MedidorBalistico`: subida instantânea, queda de 20 dB/s, pico retido por 1,5 s) e envia:

`entrada { nivelDb, picoDb }`, `saida { … }`, `reducaoGateDb`, `reducaoCompressorDb`, `reducaoDeEsserDb`, `reducaoLimiterDb`, `vozAtiva`, `cargaCpu`, `cargaIa`, `latenciaTotalMs`, `underruns`, `espectro` (96 bandas em dB, FFT calculada na thread de telemetria).

## 6. Erros

`ErroComando { codigo, mensagem }`, com `From` para `ErroMotor`, `ErroDispositivo` e `ErroPreset`. Códigos: `motor`, `dispositivo`, `cabo_virtual_ausente`, `plataforma_nao_suportada`, `preset`, `preset_somente_leitura`, `preset_nao_encontrado`, `cancelado`, `interno`. Todo erro é registrado no log (`comando.falhou`) ao cruzar a fronteira.

## 7. Bindings

`make bindings` roda `exportar_bindings`, que usa `tauri-specta` (`=2.0.0-rc.30`, `specta =2.0.0-rc.29`). O arquivo `web/src/bindings/index.ts` é versionado; `make check` roda `bindings-check` e falha se ele estiver desatualizado. Os `u64` (datas em ms, contadores) saem como `number` (`dangerously_cast_bigints_to_number`: os valores ficam muito abaixo de 2^53). Tipos com `serde(default)` geram duas versões (`X_Serialize` para o que o Rust devolve e `X_Deserialize` para o que ele aceita); as features reexportam o nome curto.

## 8. Permissões

`capabilities/default.json` só tem `core:default` (eventos e canais). Comandos do app e diálogos rodam no Rust. Plugins: `single-instance` (abrir de novo só foca a janela), `dialog`, `global-shortcut` e `autostart` (tópico 19).

## 9. Compilar no Linux/WSL

O Tauri precisa das bibliotecas de sistema:

```bash
sudo apt install -y pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev libxdo-dev
```

No Linux o áudio abre pelo PulseAudio/PipeWire. O microfone virtual e o equalizador do PC estão em [LINUX.md](../funcionalidades/LINUX.md). O `cpal` usa um host compartilhado; listar dispositivos não abre uma conexão nova a cada chamada.

## 10. Windows: bandeja, atalhos, auto-start e overlay (tópico 19)

| Peça | Comportamento |
| :--- | :--- |
| `bandeja.rs` | Ícone desenhado em código (5 barras): verde ao vivo, vermelho mutado, cinza bypass, âmbar parado/reconectando. Clique esquerdo abre a janela; o menu tem Abrir, Mutado, Bypass, Preset (submenu) e Sair. Redesenha só quando algo muda (verificado 1×/s pela thread de telemetria e na hora após cada ação) |
| Fechar a janela | `fechar_para_bandeja` (padrão): esconde e o áudio continua. Na primeira vez, o evento `janela:para-bandeja` abre um aviso na interface; "Entendi" chama `confirmar_aviso_bandeja` (salva e esconde). Desligado, o X sai do app |
| Sair | Menu "Sair do MixerX" ou `sair_do_app` → `RunEvent::Exit`: salva o preset pendente e fecha os streams |
| Instância única | `tauri-plugin-single-instance`: abrir de novo só foca a janela |
| `atalhos.rs` | Mutar, segurar para falar (solto = mudo), bypass, próximo e anterior. `validar` recusa formato inválido e o mesmo atalho em duas ações; `registrar` troca todos e, se outro programa já usa a combinação, `salvar_configuracao` volta à configuração anterior e devolve o erro |
| Mudo | `ComandoMotor::DefinirMudo`: rampa linear de um bloco (10 ms) até o silêncio, sem estalo; lembrado ao reabrir dispositivos. `definir_mudo` (comando, bandeja e atalhos) |
| Auto-start | `tauri-plugin-autostart` com `--minimizado`: com o Windows, abre direto na bandeja; a janela nasce invisível e só aparece se não for início minimizado |
| `overlay.rs` | Janela `overlay` sem borda, transparente, sempre no topo, fora da barra de tarefas e clicável através (`set_ignore_cursor_events`), no canto superior direito. Mostra "MUTADO" enquanto mutado, se `mostrar_overlay_mudo` |
| Configuração | Tudo em `configuracao.json`: `interface` (auto-start, minimizado, bandeja, overlay, aviso visto) e `atalhos` |
