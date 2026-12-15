# Melhorias — Página 2 (M21–M40)

> Detalhamento das melhorias pontuais **M21** a **M40**.
> Veja as regras de preenchimento em [README.md](README.md).

---

### ✅ Melhoria 21 — Gravação de diagnóstico da voz

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: Para achar a causa dos cortes era preciso comparar o som original com o tratado.
- **Solução**: Ao terminar o "Testar meu mic", o MixerX salva `mixerx-original.wav` e `mixerx-com-mixerx.wav` em `diagnostico/` na pasta de dados. Em modo dev, o arquivo `diagnostico/AUTO` faz o app gravar trechos de 10 s continuamente (guarda os últimos 18). O exemplo `processar_wav` passa um WAV pela cadeia simulando o tempo real.
- **Arquivos**: `app/src/telemetria.rs`, `app/src/ciclo_vida.rs`, `crates/motor/examples/processar_wav.rs`
- **Commits**: 7c17d89, 23bf265

---

### ✅ Melhoria 22 — Layout mal distribuído e responsividade

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: Configurações espremida à esquerda, rótulos quebrando palavra por palavra, cartões com buracos e, em janela menor, texto uma letra por linha.
- **Solução**: Rótulos dos controles numa linha com número de largura fixa; cartões em mosaico sem buracos; Configurações em cartões ocupando a largura; o menu vira só ícones em janelas médias e o painel "Agora" vira gaveta em janelas pequenas; botões do topo só com ícone quando falta espaço.
- **Arquivos**: `web/src/shared/components/Mosaico.tsx`, `web/src/shared/hooks/useLarguraJanela.ts`, `Fader.tsx`, `OuvirMinhaVoz.tsx`, `PainelConfiguracoes.tsx`, `LayoutPrincipal.tsx`, `MenuLateral.tsx`, `PainelAgora.tsx`, `Cabecalho.tsx`
- **Commits**: 16fe399

---

### ✅ Melhoria 23 — Visual da família CirqueiraX

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: Pedido de usar o mesmo design do CirqueiraX, com marca d'água "cirqueiraX" no rodapé.
- **Solução**: Paleta do CirqueiraX (fundo #121315, painéis #161717, verde da marca #009966/#007e51/#2dba84), fontes Poppins e Lato embutidas, botões e cartões que reagem ao mouse, página Início em grade bento e rodapé com a versão e a marca d'água "cirqueiraX".
- **Arquivos**: `web/src/theme/sistema.ts`, `web/src/index.css`, `web/src/main.tsx`, `web/src/shared/components/Botao.tsx`, `web/src/layouts/Rodape.tsx`, `web/src/paginas/PaginaInicio.tsx`
- **Commits**: 3e95d32

---

### ✅ Melhoria 24 — Logo nova do MixerX

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: O ícone era o padrão (roxo e redondo); depois a primeira versão repetia o X do CirqueiraX. Pedido: algo de áudio no mesmo estilo.
- **Solução**: Símbolo de barras de equalizador em losango no estilo do X do CirqueiraX (quadrado #141816, metade verde-água #00ba9c, metade branca, espelhadas no centro). Aplicado no topo do app, favicon, janela, barra de tarefas, bandeja e instalador.
- **Arquivos**: `web/src/shared/components/Logo.tsx`, `web/public/favicon.svg`, `app/icons/*`
- **Commits**: 3e95d32, 7c49426

---

### ✅ Melhoria 25 — Cortes no meio da fala

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: Em todos os perfis a voz falhava no meio das frases.
- **Como reproduzir**: Microfone Realtek com ruído de fundo forte (−29 dB, ronco < 15 Hz e zumbido em 50/120 Hz); perfil Padrão; falar frases longas.
- **Solução**: Gravações reais mostraram que só a supressão de ruído (DeepFilterNet) causava os cortes: finais e começos de palavra afundavam 20–40 dB por 10–50 ms. Depois da IA entrou uma retenção: o maior ganho recente da IA fica retido por 80 ms e solta 2 dB a cada 10 ms, completando o buraco com a entrada alinhada; só voz confirmada (2 quadros com ganho ≥ −12 dB) arma a retenção, para teclas não segurarem ruído. Medido: saltos bruscos na fala de 15 para 5, ruído nas pausas igual.
- **Arquivos**: `crates/motor/src/efeitos/ruido.rs`, `docs/stack/MOTOR.md`
- **Commits**: 23bf265

---

### ✅ Melhoria 26 — Voz chegando 2–4 s atrasada no Discord

- **Status**: Concluído
- **Data**: 14 de dezembro de 2026
- **Problema**: No Discord a voz chegava 2 a 4 segundos depois da fala.
- **Como reproduzir**: Saída do MixerX em "CABLE In 16ch (VB-Audio Virtual Cable)", Discord com microfone CABLE Output.
- **Solução**: O MixerX em si leva ~100 ms. A saída estava na entrada de 16 canais do VB-Cable, que acumula segundos de buffer; ela tinha sido escolhida pelo botão "Parar de ouvir" (primeiro VB-Cable da lista). A entrada de 16 canais saiu da lista de saídas, uma escolha salva dela cai no CABLE Input, e o botão prefere sempre o CABLE Input.
- **Arquivos**: `crates/dispositivos/src/cabo_virtual.rs`, `crates/dispositivos/src/listagem.rs`, `web/src/features/facil/components/OuvirMinhaVoz.tsx`
- **Commits**: b2c7e4d, c532ed1

---

### ✅ Melhoria 27 — Iniciar junto com o sistema, minimizado

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Pedido de opção para iniciar com o sistema, minimizado, para ficar sempre ativo.
- **Solução**: A opção já existia (autostart com o argumento de minimizado); os textos ficaram mais claros: "Iniciar junto com o sistema" (abre escondido na bandeja com a voz já tratada) e "Abrir sempre minimizado". Só vale de verdade com o MixerX instalado (em modo dev depende do terminal).
- **Arquivos**: `web/src/features/configuracoes/components/PainelConfiguracoes.tsx`, `web/src/layouts/Cabecalho.tsx`
- **Commits**: 409b179

---

### ✅ Melhoria 28 — Suporte a Linux

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O áudio só funcionava no Windows (WASAPI).
- **Como reproduzir**: Linux com PulseAudio ou PipeWire.
- **Solução**: Host PulseAudio da cpal (atende também o PipeWire), com buffer fixo de 10 ms para não acumular segundos de atraso; fontes "monitor" escondidas da lista de microfones. No lugar do VB-Cable o MixerX cria com o `pactl` a saída "MixerX (saída para o Discord)" e o microfone "MixerX Microfone". Pacotes `.deb` e AppImage e verificação no Linux na CI. Não foi compilado localmente (faltavam `libasound2-dev` e `pulseaudio-utils` no WSL); a compilação e os testes no Linux ficaram a cargo do job "Verificar (Linux)" da CI.
- **Arquivos**: `crates/dispositivos/src/nativo.rs` (antes `wasapi.rs`), `cabo_linux.rs`, `cabo_virtual.rs`, `erro.rs`, `fluxo.rs`, `listagem.rs`, `crates/dispositivos/Cargo.toml`, `app/src/erro.rs`, `app/tauri.conf.json`, `.github/workflows/ci.yml`
- **Commits**: 409b179

---

### ✅ Melhoria 29 — Versões e instaladores na aba Releases do GitHub

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Pedido de publicar as versões com os instaladores no GitHub, como na página de releases do Hydra.
- **Solução**: Ao enviar uma tag `vX.Y.Z`, a CI verifica Windows e Linux, confere a versão, cria a release com as notas do CHANGELOG e instruções de instalação, gera em paralelo o instalador do Windows, o `.deb` e o AppImage, anexa tudo e publica. `make release VERSAO=X.Y.Z` troca a versão nos três arquivos, faz o commit e cria a tag. CHANGELOG ganhou a seção 1.1.0. Primeira versão publicada por esse fluxo: tag `v1.1.0`.
- **Arquivos**: `.github/workflows/ci.yml`, `scripts/release.sh`, `Makefile`, `CHANGELOG.md`, `docs/ops/RELEASE.md`
- **Commits**: 409b179, 08a72ac

---
### ✅ Melhoria 30 — CI da release v1.1.0 falhando

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: A tag `v1.1.0` não gerou a release: a verificação do Windows falhou na formatação (`cargo fmt`) e a do Linux no clippy (`absolute_paths`); dois testes também esperavam a mensagem do VB-Cable, que no Linux fala do `pactl`.
- **Como reproduzir**: `cargo fmt --all -- --check` e `cargo clippy --workspace --all-targets -- -D warnings` num Linux com `libasound2-dev`.
- **Solução**: Código formatado; `use` do `garantir_cabo_virtual` no lugar do caminho absoluto; `PulseAudio` e `PipeWire` aceitos na documentação (`clippy.toml`); os testes da mensagem de cabo ausente conferem o texto certo de cada sistema. Verificado aqui no Linux (clippy do workspace inteiro e 239 testes) e no alvo Windows.
- **Arquivos**: `crates/dispositivos/src/cabo_linux.rs`, `cabo_virtual.rs`, `erro.rs`, `lib.rs`, `app/src/erro.rs`, `clippy.toml`

---
### ✅ Melhoria 31 — Instalação de verdade no Windows (sem modo dev)

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O MixerX só rodava em modo dev, dependendo do terminal aberto. Pedido de instalar como aplicativo de verdade.
- **Como reproduzir**: `npx --prefix ../web tauri build --bundles nsis` dentro de `app/`.
- **Solução**: Build de produção no Windows e instalação do `MixerX_1.1.0_x64-setup.exe` em `%LOCALAPPDATA%\MixerX`, com atalho no Menu Iniciar. Dois defeitos do empacotamento corrigidos no caminho: a categoria `AudioVideo` não existe no Tauri e derrubava o empacotamento (inclusive o da CI), virou `Music`; e o instalador levava a ferramenta interna `exportar_bindings.exe`, que agora só é compilada com `--features exportar-bindings`.
- **Arquivos**: `app/tauri.conf.json`, `app/Cargo.toml`, `Makefile`, `.github/workflows/ci.yml`

---

### ✅ Melhoria 32 — Quebra de linha LF no checkout do Windows (CI)

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O job `Verificar (Windows)` da CI falhava no passo `1. Formatação` (`cargo fmt --all -- --check`) com `Incorrect newline style` em todos os arquivos `.rs`, porque o runner `windows-latest` usa `core.autocrlf=true` e convertia os arquivos para `CRLF` no checkout, conflitando com `newline_style = "Unix"` do `rustfmt.toml` e `lineEnding: "lf"` do `biome.json`.
- **Como reproduzir**: Fazer checkout do repositório sem `.gitattributes` no Windows (`core.autocrlf=true`) e rodar `cargo fmt --all -- --check`.
- **Solução**: Criado `.gitattributes` na raiz com `* text=auto eol=lf` (e extensões binárias explícitas), garantindo fim de linha `LF` em qualquer sistema operacional e nos runners Windows do GitHub Actions.
- **Arquivos**: `.gitattributes`

---

### ✅ Melhoria 33 — Política do cargo-deny na CI (`bans` e `advisories`)

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: Após passar por formatação, Clippy e testes no Windows, o passo `4. Dependências` (`cargo deny check`) falhou por dois motivos: (1) `wildcards = "deny"` recusava as dependências internas por `path` (sem `publish = false`) e a dependência Git `deep_filter` sem campo `version`; (2) o aviso `RUSTSEC-2026-0217` em `tract-nnef 0.19.16` (fixado pelo `deep_filter v0.5.6`), referente a leitura de modelos NNEF externos malformados.
- **Como reproduzir**: Rodar `cargo deny check` na raiz do workspace.
- **Solução**: Definido `publish = false` nos crates internos do workspace, `version = "0.5.6"` na entrada Git do `deep_filter`, `allow-wildcard-paths = true` em `[bans]` e exceção justificada para `RUSTSEC-2026-0217` em `[advisories]` (o MixerX só carrega o modelo oficial embutido com `include_bytes!`, nunca arquivos externos), além de limpar licenças não utilizadas em `deny.toml`.
- **Arquivos**: `deny.toml`, `Cargo.toml`, `app/Cargo.toml`, `crates/*/Cargo.toml`

---

### ✅ Melhoria 34 — Processadores DSP estéreo para o áudio dos fones

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O crate `dsp` só possuía processadores mono voltados à voz do microfone; para tratar o áudio que sai nos fones era necessário processamento estéreo real sem perder imagem espacial.
- **Solução**: Criado `dsp::saida` com processadores estéreo sem alocação na thread de áudio e parâmetros suavizados: `ReforcoGraves` (prateleira + harmônicos graves + corte sub-sônico de 25 Hz), `ClarezaAgudos`, `EqualizadorSaida` de 10 bandas (31 Hz a 16 kHz) + cálculo da curva combinada em frequência, `CompressorEstereo` linkado entre L/R, `Estourado` (modos `Quente` e `Agressivo` com drive, mistura e teto), `EspacialEstereo` (abertura Mid/Side 0–200 % e balanço L/R), `GanhoEstereo` (volume extra até +36 dB e volume mestre) e `LimiterEstereo`.
- **Arquivos**: `crates/dsp/src/lib.rs`, `crates/dsp/src/saida.rs`, `crates/dsp/src/saida/{graves.rs, agudos.rs, equalizador.rs, compressor.rs, estourado.rs, espacial.rs, limiter.rs}`

---

### ✅ Melhoria 35 — Presets de saída (perfis dos fones) com 10 perfis de fábrica

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O crate `presets` só guardava perfis de voz do microfone; o mixer de saída precisava de perfis próprios (criar, editar, duplicar, exportar) sem misturar com os de voz.
- **Solução**: Criado `presets::saida` com `PresetSaida`/`EfeitosSaida` (graves, agudos, EQ de 10 bandas, compressor, estourado, espacial, ganho e limiter), `ArmazenamentoSaida` (pasta `presets_saida`, exportação `.mixerx-audio.json`, perfis de fábrica somente leitura), `SalvamentoAutomaticoSaida` e `PreferenciasSaida` na configuração do app. Dez perfis de fábrica em JSON: Padrão, Música, Cinema, Graves fortes, Mega grave, Volume extra, Volume máximo, Estourado quente, Estourado extremo e Jogos (ouvir passos). Teste valida que todos carregam e respeitam os limites.
- **Arquivos**: `crates/presets/src/saida.rs`, `crates/presets/src/saida/{efeitos.rs, armazenamento.rs, fabrica.rs}`, `crates/presets/fabrica_saida/*.json`, `crates/presets/src/configuracao.rs`, `crates/presets/src/lib.rs`

---

### ✅ Melhoria 36 — Captura do som do sistema e saída estéreo nos fones (dispositivos)

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O crate `dispositivos` só abria entrada e saída mono; para o mixer dos fones era preciso capturar o áudio do sistema em estéreo e tocar nos fones sem perder o canal direito.
- **Como reproduzir**: Linux (PulseAudio/PipeWire) e Windows (WASAPI loopback); abrir a fonte do sistema e a saída dos fones com 44,1 e 48 kHz.
- **Solução**: Adicionados `listar_fontes_do_sistema`, `abrir_fonte_sistema` (captura estéreo: monitor do sink no Linux, loopback da saída no Windows) e `abrir_saida_estereo`, além de `separar_estereo`/`juntar_estereo` em `conversao`. No Linux, `garantir_saida_do_sistema` cria o sink virtual "MixerX Áudio (som do sistema)", que nunca é escolhido como cabo do microfone. Testes cobrem ida e volta estéreo, mono e canais extras mudos.
- **Arquivos**: `crates/dispositivos/src/{cabo_linux.rs, cabo_virtual.rs, configuracao.rs, conversao.rs, fluxo.rs, listagem.rs, nativo.rs, lib.rs}`

---

### ✅ Melhoria 37 — Motor estéreo lock-free do áudio dos fones (cadeia, ponte e telemetria)

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O motor só processava o microfone em mono; faltava uma cadeia estéreo para o som do sistema, com troca de perfil sem estalo e sem alocar no callback.
- **Como reproduzir**: Captura a 44,1 kHz tocando em fones a 48 kHz (relógios diferentes) com troca de perfil a cada 100 blocos.
- **Solução**: Criado `motor::saida`: `CadeiaSaida` (volume extra → graves → EQ → agudos → compressor → estourado → espacial → volume mestre → limiter, com bypass), `MotorSaida`/`ControleSaida` que trocam o perfil inteiro por `triple_buffer` (sem fila que possa encher e perder o último ajuste) e publicam medidores L/R, redução de compressor/limiter, CPU e underruns. A ponte estéreo (`criar_ponte_estereo`) reaproveita duas pontes mono em passo travado (mesma deriva, mesma reamostragem), sem duplicar lógica. Teste `saida_nao_aloca` roda ponte + motor com `assert_no_alloc` trocando perfil; testes de sinal cobrem padrão transparente, +12 dB com limiter, bypass e `NaN`.
- **Arquivos**: `crates/motor/src/saida.rs`, `crates/motor/src/saida/{cadeia.rs, motor.rs, ponte.rs}`, `crates/motor/src/montagem.rs`, `crates/motor/src/lib.rs`, `crates/motor/tests/saida_nao_aloca.rs`

---

### ✅ Melhoria 38 — Serviço e sessão de perfis do mixer dos fones no app

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O app só sabia ligar microfone → cabo virtual; não havia dono dos fluxos do som do sistema → fones nem sessão de perfis separada da voz.
- **Como reproduzir**: Ligar o mixer com a fonte e os fones iguais (loop de áudio) ou com um fone desconectado no meio da reprodução.
- **Solução**: `ServicoSaida` abre captura do sistema + saída estéreo na thread de fluxos (`GuardiaoFluxos` ganhou `abrir_fones`/`fechar_fones`), escolhe fonte e fones padrão (prefere "MixerX Áudio (som do sistema)"), recusa fonte igual aos fones e marca falha se um dispositivo sumir. `SessaoSaida` mantém o perfil vigente, salvamento automático, salvar como, renomear, duplicar, apagar, importar e exportar. `EstadoApp` passou a guardar `saida`, `sessao_saida` e `canal_saida`; o app religa o mixer ao abrir se ele estava ligado. Verificado com clippy `-D warnings` e testes em um crate temporário, pois o crate `app` não compila nesta máquina (faltam `webkit2gtk`/`javascriptcore`).
- **Arquivos**: `app/src/saida.rs`, `app/src/saida/{servico.rs, sessao.rs, operacoes.rs}`, `app/src/fluxos.rs`, `app/src/estado.rs`, `app/src/lib.rs`

---

### ✅ Melhoria 39 — Comandos Tauri, eventos e medidores do mixer dos fones

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: A interface não tinha como listar fontes e fones, ligar o mixer, ajustar os efeitos, gerenciar perfis nem receber os medidores L/R.
- **Solução**: Novo `comandos/saida.rs` (finos, sem lógica): `listar_fontes_som`, `listar_fones_saida`, `status_saida`, `iniciar_saida`, `parar_saida`, `escolher_fonte_som`, `escolher_fones`, `ajustar_saida`, `definir_bypass_saida`, `efeitos_saida_padrao`, `perfis_prontos_saida`, CRUD de perfis (`listar/aplicar/salvar/salvar_como/renomear/duplicar/apagar/importar/exportar`) e `resposta_tom_saida` (curva combinada de graves + EQ + agudos). Eventos `saida:estado` e `saida:preset-alterado`; `abrir_canal_saida` envia `PacoteSaida` (níveis e picos L/R, redução do compressor e do limiter, CPU, latência, underruns) a cada 33 ms pela thread de telemetria existente.
- **Arquivos**: `app/src/comandos/saida.rs`, `app/src/comandos.rs`, `app/src/eventos.rs`, `app/src/saida/telemetria.rs`, `app/src/telemetria.rs`, `app/src/lib.rs`

---

### ✅ Melhoria 40 — Bindings TypeScript do mixer dos fones

- **Status**: Concluído
- **Data**: 15 de dezembro de 2026
- **Problema**: O frontend não conhecia os comandos, eventos e tipos do mixer dos fones; o `make bindings` não roda nesta máquina (faltam as bibliotecas do webkit2gtk).
- **Solução**: Escritos à mão, no mesmo formato do tauri-specta (ordem alfabética, variantes `_Serialize`/`_Deserialize`): 23 comandos, eventos `saidaEstado` e `presetSaidaAlterado`, `EfeitosSaida` com EQ de 10 bandas, `PresetSaida`, `PresetSaidaAtual`, `StatusSaida`, `PacoteSaida` e `PreferenciasSaida` em `ConfiguracaoApp`. Rodar `make bindings` localmente deve regenerar o arquivo; qualquer diferença vem do gerador.
- **Arquivos**: `web/src/bindings/index.ts`

---
