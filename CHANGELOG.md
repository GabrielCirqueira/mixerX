# Changelog

Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/). Versão única do workspace, [SemVer](https://semver.org/lang/pt-BR/).

Para obrigar a instalação, coloque na seção da versão a linha `Atualização obrigatória: sim`. Sem essa linha, o usuário pode deixar para depois e o sino no topo fica marcado.

## [1.2.6] — 2026-12-18

### Novidades
- **Sino de atualizações:** fica no topo e procura versões novas com o MixerX aberto. Quando aparece uma, o aviso abre na hora. Dá para instalar sem fechar e abrir o app de novo.

### Correções
- O aviso de atualização não aparecia quando o computador usa um proxy. Agora a consulta da versão nova passa por ele.
- O aviso vermelho de “o som do PC está indo para o VB-Cable” aparecia com o equalizador do PC ligado e o som funcionando. Agora ele só aparece quando a saída padrão é mesmo o cabo do Discord.

### Interface
- **Início:** ouvir a voz em cima, três atalhos (perfil, ajustes, voz), dois atalhos (teste e equalizador do PC) e os passos do Discord em três cartões iguais.

## [1.2.5] — 2026-12-18

### Novidades
- **Voz de homem e voz de mulher:** na página de vozes, Homem deixa a fala mais grave e encorpada, e Mulher deixa mais aguda e clara.

## [1.2.4] — 2026-12-18

### Novidades
- **Atualização pelo próprio app:** ao abrir o MixerX, se houver uma versão nova, aparece um aviso. Dá para instalar com uma barra de progresso e, no fim, ver o que mudou. Se a atualização não for obrigatória, o aviso fica no topo da tela.

## [1.2.3] — 2026-12-18

### Novidades
- **Equalizador por aplicativo (Linux):** na página do equalizador do PC dá para desligar o efeito em um programa e deixar os outros com o perfil escolhido. Por exemplo, o Discord fica com o som original e o Spotify ou o YouTube seguem com graves, equalizador e o restante. A escolha fica salva para a próxima vez.

### Correções
- A supressão de ruído reconhece melhor quando você está falando, então palavras curtas somem menos.
- Com ventilador ou ruído alto e contínuo, a limpeza continua depois que a fala termina.

## [1.2.2] — 2026-12-16

### Correções
- A versão 1.2.1 não chegou a ser publicada por causa de um erro de formatação no código da interface. Esta versão traz exatamente as mesmas novidades da 1.2.1 (graves mais fortes, perfis mais fortes e 4 perfis novos), já corrigidas.

## [1.2.1] — 2026-12-16

### Novidades
- **Equalizador do PC com efeito bem mais forte:** o reforço de graves agora alcança o corpo do bumbo e do baixo (80 a 250 Hz), e não só o grave muito profundo. Com +12 dB no controle, o ganho real em 150 Hz passou de +1 dB para +8 dB.
- **Perfis prontos mais fortes:** Graves fortes, Mega grave e Música e imersão ganharam curvas de equalizador de 10 bandas, com o volume ajustado para não estourar o limitador.
- **4 perfis novos** (14 no total): Bass booster, Rock, Vocal e podcast, Eletrônica e festa.

### Observações
- Os perfis que você já salvou não mudam. Escolha o perfil pronto de novo para ouvir a versão nova.
- O reforço de graves mais largo vale para qualquer perfil, inclusive os seus: o mesmo valor de antes agora soa mais forte.

## [1.2.0] — 2026-12-16

Primeira versão publicada para download. Inclui também tudo da 1.1.0 (perfis prontos, vozes, nova interface, suporte a Linux), descrito mais abaixo.

### Novidades
- **Equalizador do PC:** melhora o som que você ouve no computador (música, jogos, vídeos): reforço de graves, equalizador de 10 bandas, agudos, compressor, amplificador, saturação, estéreo e limitador para proteger os ouvidos. 10 perfis prontos (Música, Cinema, Graves fortes, Mega grave, Volume máximo, Jogos para ouvir passos…), que podem ser salvos, renomeados, importados e exportados.
- **Configuração em passos:** a página do equalizador guia a configuração em 4 passos que ficam verdes sozinhos, com um botão que abre as configurações de som do Windows. No Linux o som do sistema passa pelo MixerX automaticamente.
- **34 vozes divertidas:** 18 vozes novas (Voz aguda, Locutor, Zumbi, Velhinho, Ciborgue, Vilão mascarado, Anjo, Inseto, Com frio, Tonto, Catedral, Eco de montanha, Dentro do tubo, Aviso de aeroporto, Walkie-talkie, Drive-thru, Videogame 8 bits e Disco antigo).
- **Nomes comuns:** controles com o nome usual e o termo em inglês entre parênteses (bass boost, treble, threshold, ratio, release…).

### Correções
- O Windows não reconhecia qual era a saída padrão; agora as listas marcam o aparelho certo.
- O equalizador do PC dava erro no Windows com qualquer escolha.
- Linux: fim do vazamento de conexões com o servidor de som e das entradas fantasmas nas listas de dispositivos.
- O instalador não leva mais uma ferramenta interna de desenvolvimento.

## [1.1.0] — 2026-12-15

### Novidades
- **Linux:** o MixerX agora roda no Linux (PulseAudio ou PipeWire). Ele cria sozinho o microfone virtual **MixerX Microfone** para usar no Discord; não precisa de VB-Cable. Pacotes `.deb` e AppImage.
- **Perfis prontos:** 9 perfis (Padrão, Discord e jogos, Headset, Notebook, Teclado barulhento, Microfone muito ruidoso, Sala silenciosa, Live e gravação, Voz suave). Mexeu em algo, vira "Personalizado" e pode ser salvo com o seu nome.
- **Vozes divertidas:** 16 efeitos de voz (Esquilo, Robô, Demônio, Caverna, Rádio antigo, Telefone…) com controle de intensidade, por cima do perfil.
- **Ouvir minha voz:** escute a voz tratada nos fones enquanto ajusta, com comparação "Com MixerX" × "Sem nada".
- **Modo Fácil:** 5 passos em português simples, com ajuste automático do volume do microfone.
- **Nova interface:** menu lateral com páginas (Início, Perfis, Ajustes da voz, Vozes, Testar meu mic, Áudio e fones, Configurações), painel "Agora" com tudo o que está configurado e o que foi mudado, explicação ao passar o mouse em cada controle e controles deslizantes no lugar dos botões giratórios.
- **Visual da família CirqueiraX:** novas cores, fontes Poppins e Lato, logo nova e layout que se adapta ao tamanho da janela.

### Correções
- A voz falhava no meio das frases com ruído de fundo forte: a supressão de ruído agora segura a voz por 80 ms em vez de apagar finais e começos de palavra.
- A voz chegava ao Discord com 2–4 s de atraso quando a saída era o "CABLE In 16ch" do VB-Cable: essa entrada não é mais usada.
- Microfone chegando estourado do Windows: o MixerX abaixa sozinho antes de tratar e avisa na tela.
- Microfonia (som dos fones voltando para o microfone) desliga o monitor sozinho.
- Interface travando enquanto o app conferia os dispositivos.

## [1.0.0] — 2026-12-13

Primeira versão completa (tópicos 1 a 20 do roadmap).

### Áudio
- Microfone → cadeia de efeitos → VB-Cable, a 48 kHz em blocos de 10 ms, com reamostragem e correção de deriva entre os relógios dos dispositivos.
- Cadeia: ganho de entrada, passa-alta, anti-zumbido (50/60 Hz), supressão de ruído por IA (DeepFilterNet3), noise gate, equalizador de 6 bandas, de-esser, compressor, ganho de saída e limiter de segurança.
- Troca de preset, liga/desliga de efeitos, bypass e mudo sem estalo (rampas e *crossfade*); latência constante.
- Monitor nos fones (tratado ou original) e teste A/B de 10 s com exportação em WAV.
- Reconexão automática (microfone USB, Bluetooth, hibernação) com espera crescente.

### Interface
- Tela preta com a cadeia em cartões, modo simples/avançado, knobs e faders com unidade, digitação e duplo clique para o padrão.
- Medidores de entrada/saída e redução de ganho, espectro da saída e curva do EQ com pontos arrastáveis.
- Presets: 5 de fábrica, salvar, salvar como, renomear, duplicar, apagar, importar e exportar; salvamento automático.
- Primeiro uso guiado (VB-Cable, microfone, preset, teste A/B e Discord).

### Windows
- Bandeja com estado, menu e troca de preset; fechar esconde na bandeja; instância única.
- Atalhos globais (mutar, segurar para falar, bypass, próximo/anterior preset) e aviso "MUTADO" sobre jogos.
- Iniciar com o Windows, minimizado.
- Instalador NSIS por usuário, em português, com o modelo de IA embutido no executável.
