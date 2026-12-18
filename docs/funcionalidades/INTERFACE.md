# Interface

A janela tem cabeçalho, menu à esquerda, a página no centro e, quando cabe, o painel **Agora** à direita. A última página aberta fica em `localStorage` (`mixerx.pagina`).

## Páginas

| Menu | O que faz |
| :--- | :--- |
| Início | Visão geral: ouvir a própria voz, atalhos e os três passos do Discord |
| Perfis | Os 9 perfis prontos da voz. Mexer vira “Personalizado” e pode ser salvo com nome |
| Ajustes da voz | Ruído, volume, equalizador de 6 bandas e o restante da cadeia do microfone |
| Vozes | As 36 vozes, por cima do perfil. Ver [VOZES.md](VOZES.md) |
| Testar meu mic | Grava 10 s e compara original e tratado. Ver [MONITOR_E_TESTE.md](MONITOR_E_TESTE.md) |
| Áudio e fones | Microfone, para onde a voz vai, e o monitor nos fones |
| Equalizador do PC | O som que você ouve. Ver [MIXER_FONES.md](MIXER_FONES.md) |
| Configurações | Inicialização, atalhos, bandeja e a versão instalada |

## Início

De cima para baixo, em colunas iguais:

1. Cartão **Ouvir minha voz enquanto ajusto**, na largura toda.
2. Três atalhos: Perfil, Ajustes da voz, Voz. Cada um mostra o valor atual e abre a página.
3. Dois atalhos: Testar meu mic e Equalizador do PC.
4. **Como usar no Discord**, em três cartões: escolher um perfil, ouvir e ajustar, e no Discord escolher a entrada certa (CABLE Output no Windows, MixerX Microfone no Linux) e desligar a supressão de ruído do Discord.

Abaixo de 860 px de largura da área, os cartões empilham em uma coluna. O painel Agora continua à direita quando a janela é larga; ele não se repete no meio da página.

## Cabeçalho

Perfil ativo, salvar como novo, estado do áudio (Parado / Ao vivo), mutar, bypass, sino de atualizações e configurações. O sino está em [ATUALIZACAO.md](ATUALIZACAO.md).

## Avisos fixos

| Aviso | Quando aparece |
| :--- | :--- |
| Saída padrão é o cabo do microfone | O som do PC está indo para o VB-Cable (Windows) ou para a saída do Discord (Linux), então o usuário não escuta o computador. Não aparece quando a saída padrão é a do equalizador do PC. Some sozinho, a lista é relida a cada 3 s. |
| Áudio parado, reconectando ou falhou | Banner do motor, com o motivo e “Tentar agora” quando cabe |
| Pré-visualização no navegador | Só no Vite, fora do app |

## Painel Agora

Áudio, microfone, para onde a voz vai, perfil, voz e se está ouvindo nos fones. Abaixo, os medidores do microfone. Em janela estreita o painel abre por um botão do cabeçalho.

## Código

`web/src/layouts/`, `web/src/paginas/`, `web/src/index.css` (classes `.mx-inicio`, `.mx-inicio-3`, `.mx-inicio-2`).
