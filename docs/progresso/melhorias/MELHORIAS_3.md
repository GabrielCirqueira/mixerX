# Melhorias — Página 3 (M41+)

> Detalhamento das melhorias pontuais a partir da **M41**.
> Veja as regras de preenchimento em [README.md](README.md).

---

### ✅ Melhoria 41 — API e hooks do mixer dos fones no frontend

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: A interface não tinha camada de dados para o mixer dos fones: status, perfis e ajustes em tempo real.
- **Solução**: Nova feature `web/src/features/saida`: `api.ts` é o único ponto que chama os bindings; hooks de status (com evento `saida:estado`), fontes e fones, perfis (CRUD, importar e exportar, evento `saida:preset-alterado`), ajuste de efeitos com envio em voo e coalescência do último valor (sem enfileirar e sem perder o último ajuste) e canal de medidores compartilhado entre telas, guardado em `ref` para o desenho a 60 fps não passar pelo estado do React.
- **Arquivos**: `web/src/features/saida/api.ts`, `web/src/features/saida/hooks/*`

---

### ✅ Melhoria 42 — Definições e textos de ajuda dos controles do mixer

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Cada efeito do mixer precisava de faixas, unidades e uma explicação em português simples, separando o que aparece no modo Comum do que é só do Avançado.
- **Solução**: `definicoes.ts` descreve os 9 cartões (volume extra, graves, clareza, EQ de 10 bandas, compressor, volume estourado, espacialidade, volume geral e limitador) com faixa, passo, unidade, dica e marcação `comum`, mais a descrição de cada um dos 10 perfis de fábrica.
- **Arquivos**: `web/src/features/saida/definicoes.ts`

---

### ✅ Melhoria 43 — Cartões de controle, EQ de 10 bandas e curva de resposta dos fones

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Faltavam os controles do mixer: faders por efeito, equalizador gráfico de 10 bandas e uma visão da resposta de frequência combinada.
- **Solução**: `CartaoControles` gera faders e opções a partir das definições, mostrando só os controles Comuns ou todos no modo Avançado; `ControlesEqSaida` traz as 10 bandas (ganho no Comum; tipo, frequência, Q e liga/desliga no Avançado); `CurvaTom` desenha a resposta somada de graves, EQ e agudos calculada pelo Rust (`resposta_tom_saida`); `CadeiaSaida` monta os cartões na ordem do sinal e envia cada mudança por `useAjustarSaida`. `CartaoEfeito` (da voz) agora aceita só os campos de que precisa, para ser reaproveitado.
- **Arquivos**: `web/src/features/saida/components/{CartaoControles,ControlesEqSaida,CurvaTom,CadeiaSaida}.tsx`, `web/src/features/efeitos/components/CartaoEfeito.tsx`

---

### ✅ Melhoria 44 — Medidores L/R e painel de rota do mixer dos fones

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O usuário precisava ligar o mixer, escolher de onde vem o som e para onde vai, e ver o nível de cada fone.
- **Solução**: `PainelRoteamento` liga e desliga o mixer, escolhe fonte e fones, mostra o motivo se falhar e explica o roteamento no Linux (saída do sistema em “MixerX Áudio (som do sistema)”) e no Windows (segundo cabo virtual). `MedidoresSaida` e `ReducoesSaida` desenham nível, pico e redução do compressor e do limitador em canvas, lendo o canal por `ref` (sem `useState` a 60 fps).
- **Arquivos**: `web/src/features/saida/components/{PainelRoteamento,MedidoresSaida}.tsx`

---

### ✅ Melhoria 45 — Seletor e perfis prontos do mixer dos fones

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O mixer precisava de perfis: trocar, salvar, salvar como, renomear, duplicar, apagar, importar e exportar, além de atalhos para os de fábrica.
- **Solução**: `SeletorPerfilSaida` oferece todas as ações de perfil (perfis de fábrica não são sobrescritos: só “Salvar como”) com diálogos de nome e de apagar; `PerfisProntosSaida` mostra os 10 perfis de fábrica como cartões de um clique (Padrão, Música, Cinema, Graves fortes, Mega grave, Volume extra, Volume máximo, Estourado quente, Volume estourado e Jogos).
- **Arquivos**: `web/src/features/saida/components/{SeletorPerfilSaida,PerfisProntosSaida}.tsx`

---

### ✅ Melhoria 46 — Página “Som dos fones” (Comum e Avançado) no menu e no Início

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O mixer dos fones não tinha página: faltava juntar roteamento, medidores, perfis e efeitos, com as abas Comum e Avançado como na página de voz.
- **Solução**: `PaginaSomFones` reúne ligar e rotear, níveis e comparação com o original (bypass), perfis e a cadeia de efeitos, com as opções **Comum** e **Avançado** (lembradas em `localStorage`). Entrou no menu lateral (ícone de fones) e ganhou um atalho no Início mostrando o perfil em uso. `tsc` e `biome` passam; o app não foi executado aqui.
- **Arquivos**: `web/src/features/saida/components/PaginaSomFones.tsx`, `web/src/layouts/{navegacao,LayoutPrincipal}.tsx`, `web/src/paginas/PaginaInicio.tsx`

---

### ✅ Melhoria 47 — Documentação do mixer dos fones

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: A funcionalidade nova não tinha documento no catálogo.
- **Solução**: Criado `docs/funcionalidades/MIXER_FONES.md` (rota, cadeia, parâmetros, perfis de fábrica, comandos e testes) e linha no catálogo.
- **Arquivos**: `docs/funcionalidades/MIXER_FONES.md`, `docs/funcionalidades/README.md`

---

### ✅ Melhoria 48 — Verificação real do app: bindings gerados e clippy do crate app

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O crate `app` nunca tinha sido compilado com o mixer dos fones, e os bindings eram escritos à mão.
- **Solução**: Com as bibliotecas do webkit2gtk instaladas, `cargo check`, `clippy -D warnings` da lib e `cargo test -p mixerx --lib` (13 testes) passam. `make bindings` regenerou o arquivo: a única diferença funcional era o nome do evento (`saidaPresetAlterado`, que corrigi em `features/saida/api.ts`); o resto são comentários de documentação. Extraí `alertar_microfonia` de `laco` (passava de 60 linhas) e marquei `especificacao` com `#[allow]` e motivo (lista declarativa de comandos). `tsc` e `biome` passam.
- **Arquivos**: `web/src/bindings/index.ts`, `web/src/features/saida/api.ts`, `app/src/telemetria.rs`, `app/src/lib.rs`

---

### ✅ Melhoria 49 — Som do sistema desviado sozinho para o mixer dos fones (Linux)

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O mixer só processa o som que chega em 'MixerX Áudio (som do sistema)'. Com a saída padrão nos fones reais, os programas tocavam direto neles e as mudanças da página 'Som dos fones' quase não eram ouvidas.
- **Solução**: Ao ligar o mixer no Linux, a saída padrão passa para a saída virtual do MixerX e os programas já tocando são movidos para ela. Ao desligar ou fechar o app, tudo volta para a saída anterior. Os fluxos do próprio MixerX ficam de fora, para não criar loop.
- **Arquivos**: crates/dispositivos/src/cabo_linux.rs, crates/dispositivos/src/roteamento.rs, crates/dispositivos/src/lib.rs, app/src/saida/servico.rs

---

### ✅ Melhoria 50 — Aviso de 'nenhum som chegando' e texto de roteamento atualizado

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Com o mixer ligado e sem som passando, a página não explicava por que nada mudava.
- **Solução**: Depois de 6 s de silêncio nos medidores aparece um aviso com o que conferir (checagem 1 vez por segundo, sem estado por quadro). O texto do Linux agora diz que o desvio é automático.
- **Arquivos**: web/src/features/saida/components/PainelRoteamento.tsx

---

### ✅ Melhoria 51 — CI verde: clippy dos testes e formatação

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O CI (Windows e Linux) falhava no clippy com -D warnings: float_cmp em testes de dsp/sinal.rs e motor/protecao.rs e duration_suboptimal_units nos testes de app/src/vigia.rs.
- **Solução**: Dois #[allow(clippy::float_cmp)] com motivo nos testes de comparação exata e Duration::from_mins/from_hours no vigia. Rodei localmente o que o CI roda: fmt, clippy --workspace --all-targets, testes, bindings e validate do web.
- **Arquivos**: crates/dsp/src/sinal.rs, crates/motor/src/protecao.rs, app/src/vigia.rs

---

### ✅ Melhoria 52 — CI: clippy manual_midpoint

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O clippy do CI (Rust mais novo que o local) recusou 0.5 * (a + b) por poder estourar: manual_midpoint em dispositivos/conversao.rs e dsp/saida/espacial.rs.
- **Solução**: Troquei por f32::midpoint(a, b), com o mesmo resultado. Clippy do workspace e testes de dsp, dispositivos e motor passam.
- **Arquivos**: crates/dispositivos/src/conversao.rs, crates/dsp/src/saida/espacial.rs

---

### ✅ Melhoria 53 — Fim do vazamento de conexões com o servidor de som (Linux)

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: A vigia lista dispositivos a cada 2 s e cada listagem criava um Host novo, abrindo conexões que não eram fechadas. Em poucos minutos o app tinha 61 sockets e o servidor (PipeWire) passou a recusar tudo, até o pactl ('Conexão terminada'), então ligar o mixer e desviar o som falhavam.
- **Solução**: Um Host compartilhado no Linux, recriado só se a listagem falhar. Medido com o app rodando: de 61 conexões crescendo para 11 estáveis, e o pactl voltou a responder.
- **Arquivos**: crates/dispositivos/src/nativo.rs

---

### ✅ Melhoria 54 — Listas de dispositivos sem entradas fantasma (Linux)

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: 'De onde vem o som' e 'Seus fones' mostravam HDMI sem monitor, monitores de todas as placas e o cabo do Discord, mesmo com só o alto-falante do notebook.
- **Solução**: Saídas e entradas cuja porta ativa está sem plugue (pactl, com LC_ALL=C) ficam fora das listas. No Linux a fonte do som lista só 'MixerX Áudio (som do sistema)'. Teste de unidade para a leitura do pactl.
- **Arquivos**: crates/dispositivos/src/cabo_linux.rs, crates/dispositivos/src/nativo.rs, app/src/saida/servico.rs

---

### ✅ Melhoria 55 — CI: clippy do Windows e build dos pacotes Linux

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Windows: absolute_paths em dispositivos/configuracao.rs (caminho crate::nativo dentro de cfg(windows)). Pacotes Linux: o beforeBuildCommand 'npm run build' rodava na raiz do repositório, sem package.json, porque o Tauri usa uma pasta diferente conforme quem o chama (localmente web/, no CI a raiz).
- **Solução**: use com cfg(windows) em configuracao.rs, cfg_attr nos pontos do roteamento que só o Linux usa, e beforeDevCommand/beforeBuildCommand com 'npm --prefix web run X || npm run X', que funciona nas duas pastas.
- **Arquivos**: crates/dispositivos/src/configuracao.rs, crates/dispositivos/src/roteamento.rs, app/tauri.conf.json

---

### ✅ Melhoria 56 — CI: clippy map_unwrap_or e benchmark com --noplot

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Linux: map(..).unwrap_or_default() em cabo_linux.rs (map_unwrap_or). Benchmarks: 'cargo bench -p dsp -- --noplot' repassava --noplot também aos testes da lib, que não reconhecem a opção.
- **Solução**: map_or_else no pactl_em_ingles. O CI passa a rodar só o benchmark do Criterion: cargo bench -p dsp --bench processamento -- --noplot. Conferi que ele compila localmente com --no-run.
- **Arquivos**: .github/workflows/ci.yml, crates/dispositivos/src/cabo_linux.rs

---

### ✅ Melhoria 57 — Seleção de fonte e fones passa a aparecer na lista

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Ao escolher 'De onde vem o som' ou 'Seus fones' a opção não ficava marcada: a escolha era salva, mas a interface só lia a fonte/fones em uso, que só existem com o mixer ligado. Com o mixer ligado os campos ficavam travados.
- **Solução**: O status do mixer agora traz fonteEscolhida e fonesEscolhidos (do config, ligado ou não); sem escolha, a lista mostra a primeira fonte e os fones padrão. Os campos não travam mais com o mixer ligado: trocar reabre o mixer. Bindings regenerados.
- **Arquivos**: app/src/saida/servico.rs, app/src/saida/operacoes.rs, web/src/bindings/index.ts, web/src/features/saida/components/PainelRoteamento.tsx

---

### ✅ Melhoria 58 — Som dos fones: a saída do mixer não vai mais para a própria entrada

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Ao mudar a saída padrão para a saída virtual, o sistema arrastava também o fluxo que o MixerX toca nos fones. O som processado voltava para a entrada do mixer e nada saía no fone (silêncio). Achado rodando o serviço de verdade e olhando o pactl.
- **Solução**: O desvio lê as reproduções com o PID de cada uma (pactl em inglês) e deixa os fluxos do próprio processo na saída em que já estavam; só os dos outros programas vão para a saída virtual. Verificado: Spotify foi para a saída virtual e o fluxo do mixer ficou no fone USB.
- **Arquivos**: crates/dispositivos/src/cabo_linux.rs, crates/dispositivos/src/roteamento.rs, crates/dispositivos/src/lib.rs, app/src/saida/servico.rs

---

### ✅ Melhoria 59 — Mais 18 vozes modificadas (34 no total)

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Pedido de mais vozes modificadas além das 16 originais.
- **Como reproduzir**: Página Vozes → escolher qualquer voz nova → "Ouvir minha voz".
- **Solução**: 18 receitas novas montadas com as peças que já existiam (tom, anel, vibrato, tremolo, filtros, distorção, *bitcrusher*, eco e reverb), sem custo extra na thread de áudio. Mudar o tom: Voz aguda, Locutor. Personagens: Zumbi, Velhinho, Ciborgue, Vilão mascarado, Anjo, Inseto, Com frio, Tonto. Lugares: Catedral, Eco de montanha, Dentro do tubo, Aviso de aeroporto. Aparelhos: Walkie-talkie, Drive-thru, Videogame 8 bits, Disco antigo. As novas ficam no fim da lista, então quem já tinha uma voz salva continua com ela. Testes: todas as 35 opções soam, ficam abaixo de 0 dBFS, trocam sem estalo e têm receita própria; os códigos antigos não mudam.
- **Arquivos**: `crates/dsp/src/voz/receitas.rs`, `crates/presets/src/configuracao.rs`, `app/src/comandos/vozes.rs`, `web/src/features/vozes/catalogo.ts`, `web/src/bindings/index.ts`, `web/src/paginas/PaginaInicio.tsx`, `docs/funcionalidades/VOZES.md`, `docs/funcionalidades/README.md`

---

### ✅ Melhoria 60 — Equalizador do PC dava erro no Windows com qualquer escolha

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: No Windows, "Ligar" sempre mostrava "Nenhuma fonte de som do sistema foi encontrada", com texto do Linux junto. A lista "De onde vem o som" exibia o primeiro item como se estivesse escolhido, mas nada era salvo (`dispositivo_fonte: null`); sem escolha, o app procurava um segundo VB-Cable que não existe. A lista também oferecia os próprios fones e placas reais como fonte, o que duplicaria o som.
- **Como reproduzir**: Windows com só o VB-Cable do microfone; página do mixer → escolher qualquer item → Ligar.
- **Solução**: No Windows a lista de fontes só traz aparelhos virtuais livres (nome com "virtual", "VB-Audio", "Voicemeeter", "cable" ou "MixerX"), nunca o cabo do microfone; o primeiro é escolhido e salvo sozinho. A configuração virou 4 passos que ficam verdes sozinhos: onde você escuta → aparelho virtual → mandar o som do Windows para ele (botão novo "Abrir configurações de som", comando `abrir_configuracoes_som`; a tela relê a saída padrão a cada 3 s) → ligar. O botão Ligar só libera com tudo pronto; sem aparelho virtual livre, a tela indica o VB-Cable A+B. Mensagens de erro separadas por sistema.
- **Arquivos**: `app/src/saida/servico.rs`, `app/src/comandos/saida.rs`, `app/src/lib.rs`, `web/src/features/saida/components/PainelRoteamento.tsx`, `web/src/bindings/index.ts`, `docs/funcionalidades/MIXER_FONES.md`

---

### ✅ Melhoria 61 — Nomes comuns no equalizador do PC

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Nomes fora do convencional dificultavam entender o que configurar ("Som dos fones", "Ligar e rotear", "Pegada", "Volume estourado", "Espacialidade", "Soltura", "Contornar todos os efeitos").
- **Solução**: Página renomeada para "Equalizador do PC" (menu e Início). Controles com o nome usual e o termo em inglês entre parênteses: Amplificador (volume extra), Reforço de graves (bass boost), Impacto (punch), Agudos (treble), Limite (threshold), Força (ratio), Recuperação (release), Saturação (distorção), Estéreo. "Ouvir sem o equalizador" no lugar de "Contornar". Perfis "Estourado quente" e "Volume estourado" viraram "Saturação leve" e "Saturação forte (distorcido)".
- **Arquivos**: `web/src/features/saida/definicoes.ts`, `web/src/features/saida/components/PaginaSomFones.tsx`, `web/src/layouts/navegacao.tsx`, `web/src/paginas/PaginaInicio.tsx`, `crates/presets/fabrica_saida/estourado_*.json`, `docs/funcionalidades/MIXER_FONES.md`

---

### ✅ Melhoria 62 — Windows não reconhecia a saída padrão

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Com "Virtual Speakers" já como saída padrão do Windows, o passo 3 do equalizador do PC nunca ficava verde. Nenhuma lista do Windows marcava o aparelho padrão.
- **Como reproduzir**: Windows → Configurações → Som → Saída = Virtual Speakers; MixerX → Equalizador do PC → passo 3 continua cinza.
- **Solução**: Na cpal 0.18 o padrão do WASAPI é um aparelho "segue o padrão" (`DeviceHandle::DefaultOutput`), que nunca é igual a um item da lista. A marcação passou a comparar o id resolvido do padrão (`Device::id`, que aponta para o aparelho real atual) com o id de cada item. Vale para entradas e saídas, em Windows e Linux.
- **Arquivos**: `crates/dispositivos/src/nativo.rs`

---

### ✅ Melhoria 63 — Primeira release publicada no GitHub (v1.2.0)

- **Status**: Concluído
- **Data**: 16 de dezembro de 2026
- **Problema**: A página de Releases do GitHub estava vazia: a tag `v1.1.0` aponta para um commit que falhava na CI, então a release nunca foi criada.
- **Solução**: Seção 1.2.0 no `CHANGELOG.md` com tudo o que entrou depois da 1.1.0 e `make release VERSAO=1.2.0` (versão nos três arquivos, commit e tag `v1.2.0`). O envio da tag dispara a CI, que verifica Windows e Linux, gera o instalador `.exe`, o `.deb` e o AppImage e publica a release com as notas da versão.
- **Arquivos**: `CHANGELOG.md`, `Cargo.toml`, `Cargo.lock`, `app/tauri.conf.json`, `web/package.json`, `web/package-lock.json`

---

---

### ✅ Melhoria 64 — Graves do mixer alcançam o corpo do bumbo e do baixo

- **Status**: Concluído
- **Data**: 16 de dezembro de 2026
- **Problema**: A prateleira de graves tinha o canto na frequência do controle (85 Hz). Medido: +12 dB no controle davam só +6 dB em 85 Hz, +1,4 dB em 150 Hz e nada em 250 Hz, por isso o efeito soava fraco perto do equalizador do Spotify. Os harmônicos da pegada também eram tímidos.
- **Solução**: O canto da prateleira passou para 2,2 vezes a frequência do controle: +12 dB agora dão +11 dB em 85 Hz, +8 dB em 150 Hz e +3 dB em 250 Hz. Pegada dos harmônicos de 0,65 para 1,0. Teste novo para 150 Hz.
- **Arquivos**: crates/dsp/src/saida/graves.rs

---

### ✅ Melhoria 65 — Perfis de fábrica mais fortes e 4 novos com curva de equalizador

- **Status**: Concluído
- **Data**: 16 de dezembro de 2026
- **Problema**: Os perfis usavam quase só o controle de graves e agudos, com o equalizador de 10 bandas zerado, e o compressor segurava o reforço: o ganho real era pequeno perto do equalizador do Spotify.
- **Solução**: Graves fortes, Mega grave e Música e imersão ganharam curvas de equalizador e graves mais fortes, com volume extra negativo para compensar o pico (medido: +11 a +17 dB em 50 a 100 Hz, com o meio levemente reduzido). Novos perfis: Bass booster, Rock, Vocal e podcast, Eletrônica e festa. Agora são 14 perfis de fábrica; os seus perfis salvos não mudam, escolha o de fábrica de novo para ouvir.
- **Arquivos**: crates/presets/fabrica_saida/*.json, crates/presets/src/saida/fabrica.rs, web/src/features/saida/definicoes.ts

### ✅ Melhoria 66 — Palavras curtas ("não") sumiam com a remoção de ruído

- **Status**: Concluído
- **Data**: 16 de dezembro de 2026
- **Problema**: Falando em volume normal, o MixerX cortava palavras, e palavras curtas como "não" nem saíam. A retenção da M25 só segurava a voz depois de a IA já ter deixado passar 20 ms de fala; uma palavra curta depois de um silêncio a IA apagava inteira, e a retenção nunca armava. Pior com a força de supressão no máximo (perfil "Microfone muito ruidoso", 100 dB).
- **Como reproduzir**: Perfil "Microfone muito ruidoso", microfone com ruído de fundo forte; ficar em silêncio e dizer só "não". A palavra não sai ou sai sem o começo.
- **Solução**: Detector de fala no som cru, antes da IA (`DetectorFala`). Ele acompanha o ruído de fundo (piso que desce na hora e sobe ~2 dB/s) e marca como fala 30 ms seguidos 6 dB acima dele. Como a saída da IA sai atrasada, o detector já viu os quadros seguintes e decide olhando à frente, sem perder o começo da palavra. Com fala detectada, a IA tira no máximo 6 dB; depois a retenção solta aos poucos e o ruído nas pausas continua sendo removido. Estalos de tecla (menos de 30 ms) não ativam o detector.
- **Arquivos**: `crates/motor/src/efeitos/ruido.rs`

---

### ✅ Melhoria 67 — Ruído do ventilador passava junto com a proteção de fala

- **Status**: Concluído
- **Data**: 16 de dezembro de 2026
- **Problema**: Depois da M66, o ruído do ventilador ficava alto o tempo todo e o corte entre falas nunca fechava.
- **Como reproduzir**: Microfone com ventilador alto perto; perfil "Microfone muito ruidoso"; ficar em silêncio. O ventilador sai no Discord.
- **Causa**: Nas gravações do próprio microfone, o detector só por volume disparava em 16 % dos quadros de ruído puro: o ventilador é alto e irregular, e o piso de ruído segue o mínimo. Cada disparo segurava o som cru por 80 ms, o que mantinha o gate aberto.
- **Solução**: A proteção só entra quando o volume subiu **e** a IA viu indício de voz (tirou menos de 35 dB). Nas mesmas gravações, a IA tira 55 a 65 dB do ruído puro e bem menos onde há voz, então o ventilador sozinho não abre mais passagem. Teste novo garante que ruído que a IA apaga continua apagado mesmo com o detector disparando.
- **Arquivos**: `crates/motor/src/efeitos/ruido.rs`

---

### ✅ Melhoria 68 — Equalizador por aplicativo no Linux

- **Status**: Concluído
- **Data**: 18 de dezembro de 2026
- **Problema**: O equalizador do PC valia para todo o som. Quem queria o Discord limpo e o Spotify com graves não tinha como separar.
- **Solução**: Na página Equalizador do PC, cada programa tem um interruptor. Desligado, aquele fluxo vai direto para os fones. A lista fica em `saida_fones.aplicativos_sem_equalizador`. No Windows o bloco explica que o efeito ainda é do PC inteiro.
- **Arquivos**: `crates/dispositivos/src/cabo_linux.rs`, `app/src/saida/`, `web/src/features/saida/components/PainelAplicativos.tsx`, [MIXER_FONES.md](../../funcionalidades/MIXER_FONES.md)

---

### ✅ Melhoria 69 — Atualização pelo próprio app

- **Status**: Concluído
- **Data**: 18 de dezembro de 2026
- **Problema**: Cada versão nova exigia baixar o instalador na página do GitHub.
- **Solução**: Ao abrir, se a última release for mais nova e tiver pacote para esta máquina, um aviso oferece instalar, com barra de progresso e as novidades no fim. A linha `Atualização obrigatória: sim` no changelog impede adiar.
- **Arquivos**: `app/src/atualizacao.rs`, `web/src/features/atualizacao/`, [ATUALIZACAO.md](../../funcionalidades/ATUALIZACAO.md)

---

### ✅ Melhoria 70 — Vozes Homem e Mulher

- **Status**: Concluído
- **Data**: 18 de dezembro de 2026
- **Problema**: As vozes de tom iam de esquilo a gigante, sem um homem e uma mulher no meio.
- **Solução**: Homem (−4 semitons, corpo em 160 Hz, menos agudo) e Mulher (+5 semitons, corte abaixo de 130 Hz, presença em 2,8 kHz). Códigos 35 e 36, no fim da lista, para não mudar os anteriores.
- **Arquivos**: `crates/dsp/src/voz/receitas.rs`, `crates/presets/src/configuracao.rs`, `web/src/features/vozes/catalogo.ts`, [VOZES.md](../../funcionalidades/VOZES.md)

---

### ✅ Melhoria 71 — Sino de atualizações com o app aberto

- **Status**: Concluído
- **Data**: 18 de dezembro de 2026
- **Problema**: A versão nova só era vista ao abrir o MixerX de novo.
- **Solução**: Sino no cabeçalho. Procura ao abrir, a cada 3 minutos, ao voltar para a janela e ao clicar. Versão nova abre o aviso na hora. Adiar deixa o sino marcado.
- **Arquivos**: `web/src/features/atualizacao/components/Atualizacao.tsx`, `web/src/layouts/Cabecalho.tsx`

---

### ✅ Melhoria 72 — Consulta de atualização pelo proxy

- **Status**: Concluído
- **Data**: 18 de dezembro de 2026
- **Problema**: Com proxy manual, a consulta ao GitHub falhava e o aviso nunca aparecia.
- **Solução**: `ureq` com `proxy-from-env`. No Linux, se não houver variável de ambiente, lê o proxy HTTPS/HTTP do `gsettings` quando o modo é manual.
- **Arquivos**: `app/Cargo.toml`, `app/src/atualizacao.rs`

---

### ✅ Melhoria 73 — Página inicial redistribuída

- **Status**: Concluído
- **Data**: 18 de dezembro de 2026
- **Problema**: Os atalhos iam de quatro em quatro e o equalizador sobrava sozinho. O bloco "Agora" da página repetia o painel da direita e as alturas não batiam.
- **Solução**: Ouvir a voz na largura toda; três atalhos; dois atalhos; passos do Discord em três cartões. Abaixo de 860 px, uma coluna.
- **Arquivos**: `web/src/paginas/PaginaInicio.tsx`, `web/src/index.css`, [INTERFACE.md](../../funcionalidades/INTERFACE.md)

---

### ✅ Melhoria 74 — Aviso falso com o equalizador do PC ligado

- **Status**: Concluído
- **Data**: 18 de dezembro de 2026
- **Problema**: Com o equalizador ligado no Linux, a saída padrão é "MixerX Áudio (som do sistema)" e o som chega nos fones. O aviso dizia que o PC estava mudo no VB-Cable e não sumia.
- **Solução**: O aviso só compara a saída padrão com o cabo do microfone. A saída do equalizador não conta. A lista é relida a cada 3 s. No Linux o texto fala da saída do Discord e de "MixerX Microfone", não do ícone do Windows.
- **Arquivos**: `web/src/layouts/AvisoSaidaPadrao.tsx`

---
