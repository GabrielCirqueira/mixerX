# Melhorias — Página 1 (M1–M20)

> Detalhamento das melhorias pontuais **M1** a **M20**.
> Veja as regras de preenchimento em [README.md](README.md).

---

### ✅ Melhoria 1 — Ambiente de desenvolvimento no Windows

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: O app só tinha sido compilado no WSL; o pedido foi compilar e rodar em modo dev no Windows para testar e ir pedindo mudanças.
- **Solução**: Rust e Visual Studio Build Tools instalados no Windows; projeto copiado para `C:\Users\Gabriel Cirqueira\dev\mixerX` (rsync a partir do WSL) e aberto com `tauri dev` pelo `dev-windows.ps1` (log em `dev.log`). Os caminhos `beforeDevCommand`/`beforeBuildCommand` foram corrigidos para rodar a partir da raiz. Cada mudança é sincronizada e o app recarrega sozinho (Vite na interface, recompilação no Rust).
- **Arquivos**: `app/tauri.conf.json`, `dev-windows.ps1` (só na cópia do Windows)
- **Commits**: 2715d6c

---

### ✅ Melhoria 2 — Microfones a 96 kHz (Realtek) e filtro anti-aliasing

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: O áudio não abria no Windows: o microfone Realtek vem de fábrica a 96 kHz e o motor só aceitava 44,1 e 48 kHz.
- **Como reproduzir**: Microfone Realtek onboard a 96 kHz, 2 canais, F32; abrir o MixerX.
- **Solução**: `TaxaAmostragem` passou a aceitar as taxas comuns de dispositivo (8 a 192 kHz); os efeitos continuam a 48 kHz e a ponte converte nas pontas. Acima de 48 kHz a entrada passa por um passa-baixa Butterworth de 4ª ordem em 20 kHz antes da reamostragem, para o que passa de 24 kHz não virar chiado.
- **Arquivos**: `crates/dsp/src/unidades.rs`, `crates/motor/src/ponte.rs`, `crates/motor/tests/ponte_simulada.rs`
- **Commits**: 2715d6c

---

### ✅ Melhoria 3 — Cartão do noise gate quebrado e aviso do VB-Cable

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: Na primeira execução no Windows o texto do cartão do noise gate ficava espremido pela barra de redução de ganho, e o banner vermelho de erro não dizia o que fazer sem VB-Cable.
- **Solução**: A barra "Redução agora" foi para uma linha própria nos efeitos dinâmicos. O banner ganhou o link "Baixar VB-Cable" e explica como testar mandando a voz direto para os fones.
- **Arquivos**: `web/src/features/efeitos/components/CartaoEfeito.tsx`, `web/src/layouts/BannerAudio.tsx`
- **Commits**: 2715d6c

---

### ✅ Melhoria 4 — Interface travando (equalizador e barra de gravação)

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: A animação do equalizador e a barra da gravação de teste paravam por instantes e voltavam.
- **Como reproduzir**: Windows, app aberto; observar a curva do EQ ou gravar em "Testar meu mic".
- **Solução**: A cada 2 s o app conferia se microfone e saída ainda existiam; no Windows essa listagem é lenta e rodava na mesma thread que atualiza a tela. A conferência e as tentativas de reconexão foram para uma thread própria (vigia), e a telemetria da tela não espera mais por ela.
- **Arquivos**: `app/src/telemetria.rs`, `app/src/estado.rs`, `app/src/ciclo_vida.rs`, `app/src/lib.rs`
- **Commits**: 2715d6c

---

### ✅ Melhoria 5 — Voz robotizada, com zumbido e picotada

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: A voz saía robótica, com zumbido de ~100 Hz e falhas; a telemetria mostrava cerca de 100 quadros por segundo da IA chegando atrasados.
- **Como reproduzir**: Microfone a 96 kHz ou 44,1 kHz (callbacks que não são múltiplos de 480 amostras), supressão de ruído ligada.
- **Solução**: O driver às vezes completa dois quadros de 10 ms no mesmo callback; com um quadro só de folga para a thread da IA, o segundo saía cru e a alternância tratado/cru soava robótica. A folga passou para 2 quadros (`QUADROS_FOLGA_IA`). Resultado medido: zero quadros atrasados e latência total de 148 para ~100 ms.
- **Arquivos**: `crates/motor/src/efeitos/ruido.rs`, `crates/motor/tests/supressao_ruido.rs`, `docs/stack/IA_RUIDO.md`
- **Commits**: 2715d6c

---

### ✅ Melhoria 6 — Modo Fácil com explicações

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: A tela tinha muitas funções sem explicação e era difícil de usar.
- **Solução**: Novo modo Fácil (padrão) com 5 passos em português simples: volume do microfone com faixa ideal em verde, tirar ruído (Suave/Médio/Forte), silenciar quando não falo, volume constante e volume final. Cada passo tem um "?" que explica o que faz e quando mexer; os modos Completo e Avançado continuam disponíveis.
- **Arquivos**: `web/src/features/facil/components/PainelFacil.tsx`, `web/src/shared/components/Ajuda.tsx`, `web/src/features/efeitos/definicoes.ts`
- **Commits**: 2715d6c

---

### ✅ Melhoria 7 — Ouvir a própria voz em tempo real

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: Não havia como se ouvir enquanto ajustava para saber quando estava no ponto ideal.
- **Solução**: Cartão "Ouvir minha voz": sem VB-Cable manda a voz tratada direto para os fones; com VB-Cable liga o monitor e o Discord continua recebendo. Enquanto ouve, "Comparar: Com MixerX / Sem nada".
- **Arquivos**: `web/src/features/facil/components/OuvirMinhaVoz.tsx`
- **Commits**: 2715d6c

---

### ✅ Melhoria 8 — Aviso quando o VB-Cable vira a saída padrão do Windows

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: Ao instalar o VB-Cable o Windows passou a mandar todo o som do PC para ele e o usuário deixou de ouvir o computador.
- **Como reproduzir**: Instalar o VB-Cable; o Windows o escolhe como saída padrão.
- **Solução**: Aviso no topo explicando como voltar a saída padrão para os fones.
- **Arquivos**: `web/src/layouts/AvisoSaidaPadrao.tsx`, `web/src/layouts/LayoutPrincipal.tsx`
- **Commits**: 2715d6c

---

### ✅ Melhoria 9 — Explicação ao passar o mouse em todos os controles

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: Pedido de tooltip em cima de tudo explicando o que cada coisa configura.
- **Solução**: Componente `Dica` (balão ao passar o mouse ou focar) aplicado em todos os controles dos efeitos, EQ, cabeçalho, monitor, teste de mic, dispositivos e seletor de perfil; textos de ajuda por controle em `ajudas.ts`.
- **Arquivos**: `web/src/shared/components/Dica.tsx`, `web/src/features/efeitos/ajudas.ts`, `ControlesEfeito.tsx`, `ControlesEq.tsx`, `Cabecalho.tsx`, `PainelEntrada.tsx`, `PainelTesteMic.tsx`
- **Commits**: 49e12d1

---

### ✅ Melhoria 10 — Controles deslizantes no lugar dos botões giratórios

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: Os knobs de volume eram difíceis de mexer.
- **Solução**: Os knobs viraram controles deslizantes largos com botões − e +, número digitável e botão para voltar ao padrão; a roda do mouse não altera mais valores sem querer ao rolar a página.
- **Arquivos**: `web/src/shared/components/audio/Fader.tsx`, `Knob.tsx`, `Opcoes.tsx`, `teclado.ts` (removido `useArrasto.ts`)
- **Commits**: 49e12d1

---

### ✅ Melhoria 11 — Salvar os próprios filtros

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: Não havia como salvar os ajustes feitos.
- **Solução**: Botões ao lado do perfil: "Salvar meus ajustes" (a partir de um perfil de fábrica) e "Salvar"/"Salvar como novo" nos perfis do usuário.
- **Arquivos**: `web/src/features/presets/components/SeletorPreset.tsx`
- **Commits**: 49e12d1

---

### ✅ Melhoria 12 — Modo Fácil cortado e "Ouvir minha voz" só no Fácil

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: No modo Fácil parte da tela ficava cortada e a outra vazia; o cartão "Você está se ouvindo" só aparecia no modo Fácil.
- **Solução**: Cartões do modo Fácil distribuídos em colunas ocupando a largura; "Ouvir minha voz" no topo dos três modos.
- **Arquivos**: `web/src/features/facil/components/PainelFacil.tsx`, `web/src/layouts/LayoutPrincipal.tsx`
- **Commits**: 49e12d1

---

### ✅ Melhoria 13 — Ajuste automático do volume do microfone

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: Difícil acertar o volume de entrada; a voz estourava.
- **Como reproduzir**: Microfone com nível alto no Windows.
- **Solução**: Botão "Ajustar automaticamente" no passo 1: o usuário fala por 5 s e o MixerX acerta o ganho de entrada; se mesmo no mínimo o microfone continuar alto, avisa para abaixar no Windows.
- **Arquivos**: `web/src/features/facil/components/AjusteAutomatico.tsx`, `PainelFacil.tsx`
- **Commits**: 49e12d1

---

### ✅ Melhoria 14 — Medição de falhas no áudio dos fones (monitor)

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: Para investigar os cortes ouvidos nos fones faltavam números do caminho do monitor.
- **Solução**: A ponte do monitor passou a contar underruns e overruns e a medir a latência; os valores entram no diagnóstico periódico do log.
- **Arquivos**: `app/src/ciclo_vida.rs`, `app/src/telemetria.rs`
- **Commits**: 49e12d1

---

### ✅ Melhoria 15 — Proteção contra microfonia

- **Status**: Concluído
- **Data**: 13 de dezembro de 2026
- **Problema**: Com o monitor ligado, o som dos fones voltava ao microfone e fechava um laço: microfone saturado o tempo todo e voz cortada.
- **Como reproduzir**: Monitor ligado com volume alto, fone aberto perto do microfone.
- **Solução**: Se o microfone fica saturado por 2 s seguidos com o monitor ligado, o MixerX desliga o monitor e mostra o aviso "Microfonia detectada" por 20 s.
- **Arquivos**: `app/src/telemetria.rs`, `app/src/eventos.rs`, `web/src/features/motor/hooks/useMotor.ts`, `web/src/shared/components/Notificacoes.tsx`
- **Commits**: b0b3e64

---

### ✅ Melhoria 16 — Proteção de entrada para microfone estourado

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: O Windows entregava o microfone até 9 dB acima do máximo; a IA confundia a voz saturada com ruído e cortava pedaços.
- **Como reproduzir**: Microfone Realtek com nível 90 % (+18,7 dB) ou aumento de +20 dB no Windows.
- **Solução**: `ProtecaoEntrada` antes da cadeia: quando o pico passa de 0 dBFS, o ganho cai na hora para deixar o pico em −3 dBFS e volta a 3 dB/s quando há folga, com rampa para não estalar. O modo Fácil mostra um aviso azul enquanto ela atua.
- **Arquivos**: `crates/motor/src/protecao.rs`, `crates/motor/src/motor.rs`, `crates/motor/src/controle.rs`, `crates/motor/src/telemetria.rs`, `web/src/features/facil/components/PainelFacil.tsx`
- **Commits**: 7162afd, 3b58399

---

### ✅ Melhoria 17 — Perfis prontos e perfil "Personalizado"

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: Pedido de modelos pré-configurados (microfone com muito ruído e outros) que ao serem escolhidos já setam tudo; ao mudar algo, vira personalizado e pode ser salvo com nome.
- **Solução**: 9 perfis de fábrica (Padrão, Discord e jogos, Headset, Notebook, Teclado barulhento, Microfone muito ruidoso, Sala silenciosa, Live e gravação, Voz suave), com gates de atenuação parcial e hold ≥ 250 ms para não cortar finais de palavra. Ao mexer em qualquer controle aparece "Personalizado" e o botão "Salvar com nome"; os salvos ficam em "Meus perfis".
- **Arquivos**: `crates/presets/fabrica/*.json`, `crates/presets/src/fabrica.rs`, `crates/presets/src/armazenamento.rs`, `web/src/features/presets/components/PerfisProntos.tsx`, `docs/funcionalidades/PRESETS.md`
- **Commits**: 7162afd

---

### ✅ Melhoria 18 — Efeitos de voz (estilo Voicemod)

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: Pedido de efeitos de voz aplicados por cima da voz já tratada pelo perfil.
- **Solução**: 16 vozes em 4 grupos (Esquilo, Criança, Grave, Gigante; Robô, Alienígena, Demônio, Fantasma, Monstro; Caverna, Estádio, Banheiro, Debaixo d'água; Rádio antigo, Telefone, Megafone) com intensidade de 0 a 100 %, troca sem estalo e escolha salva na configuração. Processadas depois da cadeia, antes do monitor e do Discord.
- **Arquivos**: `crates/dsp/src/voz.rs`, `crates/dsp/src/voz/*`, `crates/motor/src/voz.rs`, `app/src/comandos/vozes.rs`, `web/src/features/vozes/*`, `docs/funcionalidades/VOZES.md`
- **Commits**: 749a748, 9a4e133

---

### ✅ Melhoria 19 — Menu lateral com páginas e painel "Agora"

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: Tudo estava misturado numa página só; pedido de menu à esquerda com páginas, página inicial e painel à direita mostrando a configuração atual e o que foi editado.
- **Solução**: Menu com 7 páginas (Início, Perfis, Ajustes da voz, Vozes, Testar meu mic, Áudio e fones, Configurações), lembrando a última aberta. Painel "Agora" com situação do áudio, medidores e cada efeito com seu valor; o que difere do perfil de fábrica aparece em âmbar.
- **Arquivos**: `web/src/layouts/MenuLateral.tsx`, `navegacao.tsx`, `PainelAgora.tsx`, `resumoEfeitos.ts`, `web/src/paginas/*`, `LayoutPrincipal.tsx`
- **Commits**: 749a748

---

### ✅ Melhoria 20 — Botão "Você está se ouvindo" não desligava

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: Com a voz indo direto para os fones, não havia como parar de se ouvir.
- **Como reproduzir**: Sem VB-Cable como saída, clicar em "Ouvir minha voz".
- **Solução**: Quando a saída é direta para os fones, "Parar de ouvir" devolve a saída para o VB-Cable (o Discord).
- **Arquivos**: `web/src/features/facil/components/OuvirMinhaVoz.tsx`
- **Commits**: 7c17d89

---
