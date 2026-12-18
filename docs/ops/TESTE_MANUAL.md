# Teste manual de ponta a ponta

Antes de cada release, numa máquina Windows **sem nada instalado** (ou numa VM limpa) e com um microfone USB.

## 1. Instalação (meta: falando no Discord em menos de 5 minutos)

- [ ] Abrir o instalador sem o VB-Cable: o MixerX abre e o primeiro uso avisa que falta o VB-Cable, com o link oficial.
- [ ] Instalar o VB-Cable, reiniciar, abrir o MixerX: passo 1 mostra "VB-Cable encontrado".
- [ ] Passo 2: escolher o microfone; a barra mexe com a voz.
- [ ] Passo 3: escolher "Discord".
- [ ] Passo 4: gravar 10 s; ligar o monitor (fones) e ouvir A e B; exportar os `.wav` (abrem em qualquer player, 10,0 s).
- [ ] Passo 5: no Discord, CABLE Output como entrada; um amigo confirma a voz limpa.

## 2. Uso de 1 hora numa call

- [ ] Nenhum estalo, corte ou robotização (pedir ao outro lado para avisar).
- [ ] CPU média do MixerX abaixo de 5 % (Gerenciador de Tarefas) e sem crescer.
- [ ] Ajustar gate, EQ e compressor durante a fala: muda na hora, sem estalo.
- [ ] Trocar de preset durante a fala: sem estalo.

## 3. Robustez

- [ ] Tirar o microfone USB: banner amarelo "desconectado", Discord recebe silêncio, sem crash.
- [ ] Recolocar: em até ~5 s volta sozinho, com aviso.
- [ ] Trocar de microfone pela interface durante a call: troca em menos de 1 s.
- [ ] Hibernar o PC com o MixerX aberto e voltar: retoma sem intervenção.
- [ ] Desinstalar o VB-Cable com o app aberto: erro claro, sem crash.

## 4. Windows

- [ ] Fechar a janela: aviso da bandeja na primeira vez; o áudio continua.
- [ ] Jogo em tela cheia: atalho de mutar funciona, a bandeja fica vermelha e o "MUTADO" aparece por cima.
- [ ] Segurar para falar: solto = mudo; segurando = voz.
- [ ] Abrir o executável de novo: só foca a janela existente.
- [ ] "Iniciar com o Windows" + reiniciar: sobe sozinho na bandeja e o mic já sai tratado.
- [ ] "Sair do MixerX" no menu da bandeja: encerra; ao abrir de novo, o preset e os dispositivos são os mesmos.

## 5. Desinstalação

- [ ] Desinstalar marcando "apagar dados": `%APPDATA%\com.cirqueirax.mixerx` some.

## 6. Equalizador do PC

- [ ] Windows: com um segundo cabo virtual, os 4 passos ficam verdes e uma música sai nos fones com o perfil "Mega grave".
- [ ] Windows: enquanto o equalizador está desligado e a saída padrão é o aparelho virtual, a tela avisa que o som não chega aos fones.
- [ ] Linux: ligar desvia a saída para "MixerX Áudio (som do sistema)" e desligar devolve a anterior.
- [ ] Linux: desligar o equalizador só no Discord; Spotify ou o navegador continuam com o perfil. Fechar e abrir de novo mantém a escolha.
- [ ] Com o equalizador ligado e o som nos fones, o aviso vermelho do topo não aparece.
- [ ] O aviso vermelho aparece se a saída padrão for o cabo do microfone (CABLE Input ou "MixerX (saída para o Discord)") e some ao voltar para os fones, sem reiniciar o app.

## 7. Linux

- [ ] Sem VB-Cable, o Discord recebe a voz em "MixerX Microfone".
- [ ] Listas de microfone não mostram o monitor do MixerX como se fosse o microfone físico.

## 8. Atualização

- [ ] Com uma versão mais nova publicada, o sino marca e o aviso abre sem fechar o app (espera de até 3 minutos, ou clique no sino).
- [ ] "Deixar para depois" fecha o aviso e o sino continua marcado.
- [ ] Atualizar mostra a barra, as novidades e reabre o programa na versão nova.
- [ ] Numa rede que só sai por proxy, a consulta ainda encontra a versão.
