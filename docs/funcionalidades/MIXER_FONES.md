# Equalizador do PC

Melhora o som que o usuário **ouve** (música, jogos, vídeos). Pega o som do sistema, passa por graves, equalizador de 10 bandas, agudos, compressor, saturação, estéreo, volume e limitador, e toca nos fones. Não mexe na voz que vai para o Discord.

A página no menu chama **Equalizador do PC** (`somfones`).

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Fonte no Linux | Ao ligar, a saída padrão vira o sink `mixerx_audio` (“MixerX Áudio (som do sistema)”). Os programas passam por ele e o MixerX devolve a saída antiga ao desligar ou fechar. Os fluxos do próprio MixerX ficam de fora, para o som dos fones não voltar para a entrada. |
| Fonte no Windows | Loopback de um aparelho virtual livre (nome com “virtual”, “VB-Audio”, “Voicemeeter”, “cable” ou “MixerX”), nunca o cabo que leva o microfone ao Discord. O usuário põe esse aparelho como saída padrão do Windows. Sem um aparelho livre, a tela pede o VB-Cable A+B. |
| Fones | Qualquer saída real. A fonte nunca pode ser igual aos fones (evita microfonia). |
| Ponte | Duas pontes mono em passo travado cuidam da deriva de relógio e da reamostragem. |
| Perfis | Trocados sem estalo por `triple_buffer`; vale sempre o último valor. |
| Modos | **Comum**: controles principais. **Avançado**: todos os parâmetros, inclusive tipo, frequência e Q de cada banda. A escolha fica em `localStorage`. |
| Bypass | “Ouvir sem o equalizador” compara com o som original, ignorando todos os efeitos. |
| Silêncio | Depois de 6 s sem som nos medidores (checagem 1 vez por segundo) a tela avisa que nada está chegando. |
| Aviso do topo | Só aparece quando a saída padrão do sistema é o cabo do microfone (VB-Cable no Windows, “MixerX (saída para o Discord)” no Linux). A saída do equalizador (“MixerX Áudio (som do sistema)” ou o aparelho virtual do Windows) não dispara o aviso: o som continua nos fones. A lista é relida a cada 3 s, então o aviso some sozinho quando a saída padrão muda. |

## A página

| Bloco | O que mostra |
| :--- | :--- |
| Configurar | Passos que ficam verdes sozinhos: onde você escuta, aparelho virtual (Windows), mandar o som do Windows para ele, ligar. No Linux o segundo passo explica que o desvio é automático. |
| Aplicativos | No Linux, cada programa que está tocando (e os que já foram lembrados) tem um interruptor. Desligado, aquele programa vai direto para os fones, com o som original; os outros continuam no perfil. A escolha fica em `configuracao.json` (`saida_fones.aplicativos_sem_equalizador`). No Windows o equalizador ainda vale para o som inteiro do PC e o bloco só explica isso. |
| Volume agora | Medidores L/R, redução do compressor e do limitador, e o interruptor “Ouvir sem o equalizador”. |
| Perfis prontos | Seletor e os 14 perfis de fábrica. |
| Cadeia | Cartões dos efeitos, na ordem da cadeia. No modo avançado aparecem tipo, frequência e Q de cada banda. |

## Configuração na tela (passos)

**Windows**

1. **Onde você escuta**: fones ou caixas de verdade (a lista não mostra o aparelho virtual escolhido).
2. **Aparelho virtual**: escolhido sozinho quando há um livre; sem nenhum, a tela indica o VB-Cable A+B.
3. **Mandar o som do Windows para ele**: botão que abre `ms-settings:sound` (`abrir_configuracoes_som`); o passo fica verde sozinho quando o aparelho virtual vira a saída padrão (a lista é relida a cada 3 s). Enquanto o equalizador estiver desligado e o Windows já aponta para o aparelho virtual, a tela avisa que o som do PC não chega aos fones.
4. **Ligar o equalizador**: só libera com os passos anteriores prontos.

**Linux**

1. **Onde você escuta**.
2. **Som do PC**: ao ligar, o MixerX desvia sozinho para “MixerX Áudio (som do sistema)” e devolve a saída anterior ao desligar.
3. **Ligar o equalizador**.

## Parâmetros

| Efeito | Parâmetros | Faixa |
| :--- | :--- | :--- |
| Volume extra | ganho | −24 a +36 dB |
| Graves | ganho, frequência, pegada, corte do sub-grave | −12 a +18 dB; 40 a 160 Hz; 0 a 100 %; 25 Hz |
| Equalizador | 10 bandas (ganho, tipo, frequência, Q) | ±18 dB |
| Agudos | ganho, frequência | −12 a +15 dB; 2 a 16 kHz |
| Compressor | limiar, razão, ataque, soltura, volume de volta | −60 a 0 dB; 1 a 20:1; 0,1 a 100 ms; 10 a 1000 ms; −12 a +24 dB |
| Saturação (volume estourado) | modo (quente ou agressivo), drive, mistura, teto | 0 a 36 dB; 0 a 100 %; −24 a 0 dB |
| Espacialidade | largura, balanço | 0 a 200 %; −100 a +100 % |
| Volume geral | ganho | −60 a +24 dB |
| Limitador | teto, soltura | −24 a 0 dB; 5 a 500 ms |

O reforço de graves tem o canto em 2,2 vezes a frequência do controle, para alcançar o corpo do bumbo e do baixo (cerca de 80 a 250 Hz), não só o sub-grave. Com +12 dB no controle, o ganho real em 150 Hz fica perto de +8 dB.

## Na cadeia

Volume extra → graves → equalizador → agudos → compressor → estourado → espacial → volume geral → limitador. Sem alocação, bloqueio, log ou I/O na thread de áudio (teste `saida_nao_aloca`).

## Perfis de fábrica

São 14, somente leitura. Mexer cria uma cópia “(personalizado)”; “Salvar como” dá o nome que o usuário quiser. Perfis do usuário podem ser editados, renomeados, duplicados, apagados, importados e exportados (`.json`). Perfis já salvos não mudam quando a fábrica é atualizada: é preciso escolher o perfil pronto de novo.

Padrão, Graves fortes, Mega grave, Música e imersão, Jogos (ouvir passos), Cinema e séries, Volume extra (+12 dB), Volume máximo (+22 dB), Saturação leve, Saturação forte (distorcido), Bass booster, Rock, Vocal e podcast, Eletrônica e festa.

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `listar_fontes_som`, `listar_fones_saida` | Dispositivos disponíveis |
| `status_saida`, `iniciar_saida`, `parar_saida` | Liga e desliga o mixer |
| `escolher_fonte_som`, `escolher_fones` | Rota |
| `abrir_configuracoes_som` | No Windows abre a tela de som; no Linux não faz nada |
| `listar_aplicativos_saida`, `definir_equalizador_aplicativo(chave, equalizador)` | Liga ou desliga o efeito por programa (Linux) |
| `ajustar_saida`, `definir_bypass_saida`, `efeitos_saida_padrao` | Efeitos em tempo real |
| `perfis_prontos_saida`, `listar_presets_saida`, `preset_saida_atual`, `aplicar/salvar/salvar_como/renomear/duplicar/apagar/importar/exportar_preset_saida` | Perfis |
| `resposta_tom_saida` | Curva de graves + EQ + agudos |
| `abrir_canal_saida` | Medidores L/R a cada 33 ms |

Eventos: `saida:estado` e `saida:preset-alterado`.

## Testes

`cargo test -p dsp --lib saida`, `-p presets --lib`, `-p dispositivos --lib`, `-p motor --lib saida` e `-p motor --test saida_nao_aloca`.

## Código

`crates/dsp/src/saida*`, `crates/presets/src/saida*` e `fabrica_saida/`, `crates/dispositivos/src/cabo_linux.rs` e `roteamento.rs`, `crates/motor/src/saida*`, `app/src/saida*`, `app/src/comandos/saida.rs`, `web/src/features/saida/`, `web/src/layouts/AvisoSaidaPadrao.tsx`.
