# Monitor nos fones e "Testar meu mic"

Ouvir o próprio microfone tratado é a única forma de ajustar com confiança. O teste A/B grava 10 s do original e do tratado ao mesmo tempo, para comparar.

## Monitor

| Item | Comportamento |
| :--- | :--- |
| Stream | Terceira saída (fones), aberta só com o monitor ligado: desligado não gasta CPU |
| Sinal | Tratado (o que o Discord recebe) ou original, para comparar |
| Deriva de relógio | O áudio alimenta o lado de entrada de uma ponte (`criar_ponte(48 kHz → taxa dos fones)`), a mesma do microfone → VB-Cable: reamostragem e controle PI de deriva |
| Volume | Próprio (−60 a +6 dB), independente da saída para o VB-Cable |
| Segurança | Começa sempre desligado; aviso quando o nome da saída parece alto-falante (microfonia) |
| Persistência | Fones e volume em `configuracao.json` (`monitor`), nunca o "ligado" |

## Gravação A/B

| Item | Comportamento |
| :--- | :--- |
| Buffers | `GravacaoAB::nova()` aloca 2 × 480 000 amostras no controle; o áudio só copia para dentro deles |
| O que grava | "Original": entrada do microfone antes da cadeia (já saneada); "Com MixerX": saída final |
| Volta ao controle | Gravação completa ou reprodução terminada voltam por uma fila de devolução: nada é desalocado no áudio |
| Ouvir | A gravação toca no monitor no lugar do som ao vivo; o seletor A/B troca a versão sem parar |
| Medidas | Nível médio (RMS), pico e ruído de fundo (média das 10 % janelas de 50 ms mais baixas) |
| Exportar | Pasta escolhida no diálogo nativo; `mixerx-original.wav` e `mixerx-com-mixerx.wav`, mono float 32 bits, 48 kHz, exatamente 10 s |

## Comandos e eventos

`status_monitor`, `definir_monitor(ajuste)`, `iniciar_teste_mic`, `estado_teste_mic`, `tocar_teste_mic(versao)`, `escolher_versao_teste(versao)`, `parar_teste_mic`, `exportar_teste_mic`. Evento `teste:pronto` (com o resultado). O progresso da gravação vem no canal de telemetria (`gravacaoProgresso`).

## Código

| Peça | Local |
| :--- | :--- |
| Gravação, WAV, medidas | `crates/motor/src/gravacao.rs` |
| Monitor e reprodução no áudio | `crates/motor/src/monitor.rs` (`Retorno`, `ParametrosMonitor`, `Devolucao`) |
| Stream dos fones | `app/src/fluxos.rs` (`PedidoMonitor`), `app/src/ciclo_vida.rs` |
| Comandos | `app/src/comandos/teste_mic.rs`, tipos em `app/src/retorno.rs` |
| Interface | `web/src/features/teste-mic/` |
