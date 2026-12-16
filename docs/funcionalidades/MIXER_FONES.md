# Equalizador do PC (mixer dos fones)

Mixer estéreo para o que o usuário **ouve**: pega o som do sistema, passa por graves, equalizador de 10 bandas, compressor, volume estourado e limitador, e toca nos fones.

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Fonte | Linux: monitor do sink virtual “MixerX Áudio (som do sistema)”, criado com `pactl`. Windows: loopback de um aparelho virtual livre (nome com “virtual”, “VB-Audio”, “Voicemeeter”, “cable” ou “MixerX”), nunca o cabo que leva o microfone ao Discord; o usuário põe esse aparelho como saída padrão do Windows. |
| Fones | Qualquer saída do sistema. A fonte nunca pode ser igual aos fones (evita microfonia). |
| Ponte | Duas pontes mono em passo travado cuidam da deriva de relógio e da reamostragem. |
| Perfis | Trocados sem estalo por `triple_buffer`; vale sempre o último valor. |
| Modos | **Comum**: controles principais. **Avançado**: todos os parâmetros, inclusive tipo, frequência e Q de cada banda. |
| Bypass | Compara com o som original ignorando todos os efeitos. |

## Configuração na tela (passos)

1. **Onde você escuta**: fones ou caixas de verdade (a lista não mostra o aparelho virtual escolhido).
2. **Aparelho virtual** (Windows): escolhido sozinho quando há um livre; sem nenhum, a tela indica o VB-Cable A+B.
3. **Mandar o som do Windows para ele** (Windows): botão que abre `ms-settings:sound` (`abrir_configuracoes_som`); o passo fica verde sozinho quando o aparelho virtual vira a saída padrão (a lista é relida a cada 3 s).
4. **Ligar o equalizador**: só libera com os passos anteriores prontos.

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

## Na cadeia

Volume extra → graves → equalizador → agudos → compressor → estourado → espacial → volume geral → limitador. Sem alocação, bloqueio, log ou I/O na thread de áudio (teste `saida_nao_aloca`).

## Perfis de fábrica

Padrão, Música e imersão, Cinema e séries, Graves fortes, Mega grave, Volume extra (+12 dB), Volume máximo (+22 dB), Saturação leve, Saturação forte (distorcido) e Jogos (ouvir passos). Perfis de fábrica não são sobrescritos: use “Salvar como”. Perfis do usuário podem ser editados, renomeados, duplicados, apagados, importados e exportados.

## Comandos Tauri

| Comando | Descrição |
| :--- | :--- |
| `listar_fontes_som`, `listar_fones_saida` | Dispositivos disponíveis |
| `status_saida`, `iniciar_saida`, `parar_saida` | Liga e desliga o mixer |
| `escolher_fonte_som`, `escolher_fones` | Rota |
| `ajustar_saida`, `definir_bypass_saida`, `efeitos_saida_padrao` | Efeitos em tempo real |
| `perfis_prontos_saida`, `listar_presets_saida`, `preset_saida_atual`, `aplicar/salvar/salvar_como/renomear/duplicar/apagar/importar/exportar_preset_saida` | Perfis |
| `resposta_tom_saida` | Curva de graves + EQ + agudos |
| `abrir_canal_saida` | Medidores L/R a cada 33 ms |

## Testes

`cargo test -p dsp --lib saida`, `-p presets --lib`, `-p dispositivos --lib`, `-p motor --lib saida` e `-p motor --test saida_nao_aloca`.

## Código

`crates/dsp/src/saida*`, `crates/presets/src/saida*` e `fabrica_saida/`, `crates/dispositivos`, `crates/motor/src/saida*`, `app/src/saida*`, `app/src/comandos/saida.rs`, `web/src/features/saida/`.
