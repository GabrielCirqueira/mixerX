# Atualização pelo próprio app

O MixerX consulta a última release pública do GitHub e, se houver uma versão mais nova com pacote para esta máquina, avisa e instala sem o usuário baixar o arquivo à mão.

## Como funciona

| Parte | Comportamento |
| :--- | :--- |
| Onde aparece | Sino no cabeçalho, ao lado da engrenagem de configurações |
| Quando procura | Ao abrir, a cada 3 minutos, ao voltar para a janela e ao clicar no sino |
| Versão nova | O aviso abre na hora. O ponto no sino fica marcado |
| Deixar para depois | O aviso fecha e o sino continua marcado. Clicar no sino abre de novo. A mesma versão não reabre sozinha |
| Sem novidade | Clicar no sino mostra “Você já está na versão mais recente.” |
| Durante a instalação | A consulta para. A barra mostra o download e depois “Instalando…” |
| No fim | As novidades da versão aparecem. “Concluir” abre o programa novo e fecha este |
| Falha de rede | A consulta devolve “não há atualização”. O app continua abrindo |
| Obrigatória | Linha `Atualização obrigatória: sim` na seção da versão no `CHANGELOG.md`. Sem essa linha, o usuário pode adiar |

A comparação é numérica, ignorando o `v` da tag. Só oferece a versão se o GitHub tiver o pacote desta máquina: `*_x64-setup.exe` no Windows, `*_amd64.deb` no Linux instalado pelo pacote, `*.AppImage` quando o programa está rodando como AppImage.

## Instalação

| Sistema | O que acontece |
| :--- | :--- |
| Windows | O instalador NSIS roda em silêncio (`/S`) depois que esta janela fecha, e o MixerX novo abre em `%LOCALAPPDATA%\MixerX\mixerx.exe` |
| Linux (`.deb`) | `pkexec dpkg -i` pede a senha. “Concluir” abre `/usr/bin/mixerx` |
| Linux (AppImage) | O arquivo novo substitui o AppImage em uso e “Concluir” abre ele de novo |

## Proxy

A consulta e o download passam pelo proxy do ambiente (`ALL_PROXY`, `HTTPS_PROXY`, `HTTP_PROXY` e as variantes em minúsculas). No Linux, se nenhuma dessas variáveis existir e o modo do GNOME/Cinnamon for manual, usa o proxy HTTPS (ou HTTP) lido do `gsettings`.

## O que o usuário vê nas novidades

O texto é a seção da versão no changelog, sem a linha `Atualização obrigatória:` e sem tudo que vem depois de `---`. A CI acrescenta `---` e as instruções de instalação na página da release; isso não entra no aviso.

## Comandos e evento

| Nome | Descrição |
| :--- | :--- |
| `verificar_atualizacao` | `AtualizacaoDisponivel { versao, notas, obrigatoria }` ou nada |
| `instalar_atualizacao` | Baixa e instala. O reinício fica para o comando seguinte |
| `concluir_atualizacao` | Abre a versão nova e fecha esta |
| `atualizacao:progresso` | `{ baixado, total, etapa }` com etapa `baixando` ou `instalando` |

## Código

`app/src/atualizacao.rs`, `app/src/comandos/atualizacao.rs`, `web/src/features/atualizacao/`.
