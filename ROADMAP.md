# Roadmap — Do esqueleto ao MixerX funcionando

> Backlog do primeiro lote de implementação. O setup (toolchain, workspace, esqueleto dos crates, shell Tauri, frontend e documentação) já está pronto. Ao fechar o tópico 20, o MixerX está instalável e em uso no dia a dia: o microfone passa pela cadeia completa e sai limpo no VB-Cable para Discord, OBS e jogos.
> Cada tópico diz o que existe, por que importa, o que precisa acontecer, como saber que terminou e quais arquivos mexe. Marque `[x]` no checklist ao concluir e rode `make progresso`.

**Numeração:** tópicos 1–20.

**Índice visual:** [PROGRESSO_ROADMAP.md](docs/progresso/PROGRESSO_ROADMAP.md) · **Detalhamento:** [PROGRESSO_ROADMAP_1.md](docs/progresso/PROGRESSO_ROADMAP_1.md) · **Regras de código:** [GUIA_RUST.md](docs/guias/GUIA_RUST.md)

---

## Índice

| # | Tópico |
|---|---|
| 1 | Tipos de unidade e utilitários de sinal |
| 2 | Infraestrutura de testes e benchmarks de DSP |
| 3 | Listagem e seleção de dispositivos de áudio |
| 4 | Passthrough do microfone para o VB-Cable |
| 5 | Motor de áudio: cadeia, comandos e descarte |
| 6 | Parâmetros suavizados e telemetria |
| 7 | Ganho de entrada, ganho de saída e limiter |
| 8 | Filtro passa-alta e notch anti-zumbido |
| 9 | Supressão de ruído com DeepFilterNet |
| 10 | Noise gate |
| 11 | Compressor |
| 12 | Equalizador paramétrico e de-esser |
| 13 | Presets: modelo, persistência e migração |
| 14 | Ponte Tauri: comandos, eventos, canais e bindings |
| 15 | Interface: tela principal e controles da cadeia |
| 16 | Interface: medidores, espectro e curva do EQ |
| 17 | Monitor de retorno e gravação A/B |
| 18 | Robustez: reconexão e troca de dispositivos |
| 19 | Integração com o Windows: bandeja, atalhos e auto-start |
| 20 | Release: CI, instalador e primeiro uso |

---

## Checklist

- [x] **1. Tipos de unidade e utilitários de sinal**
- [x] **2. Infraestrutura de testes e benchmarks de DSP**
- [x] **3. Listagem e seleção de dispositivos de áudio**
- [x] **4. Passthrough do microfone para o VB-Cable**
- [x] **5. Motor de áudio: cadeia, comandos e descarte**
- [x] **6. Parâmetros suavizados e telemetria**
- [x] **7. Ganho de entrada, ganho de saída e limiter**
- [x] **8. Filtro passa-alta e notch anti-zumbido**
- [x] **9. Supressão de ruído com DeepFilterNet**
- [x] **10. Noise gate**
- [ ] **11. Compressor**
- [ ] **12. Equalizador paramétrico e de-esser**
- [ ] **13. Presets: modelo, persistência e migração**
- [ ] **14. Ponte Tauri: comandos, eventos, canais e bindings**
- [ ] **15. Interface: tela principal e controles da cadeia**
- [ ] **16. Interface: medidores, espectro e curva do EQ**
- [ ] **17. Monitor de retorno e gravação A/B**
- [ ] **18. Robustez: reconexão e troca de dispositivos**
- [ ] **19. Integração com o Windows: bandeja, atalhos e auto-start**
- [ ] **20. Release: CI, instalador e primeiro uso**

---

## Ordem e dependências

```
1 ─▶ 2 ─▶ 7, 8, 10, 11, 12 (efeitos clássicos, podem ser feitos em qualquer ordem)
3 ─▶ 4 ─▶ 5 ─▶ 6 ─▶ 7 ... 12 ─▶ 13 ─▶ 14 ─▶ 15 ─▶ 16
                               9 (IA) depende de 5 e 6
                    14 ─▶ 17, 18, 19 ─▶ 20
```

Marco intermediário: **ao fechar o tópico 9, o MixerX já é útil** (ganho, passa-alta, IA de ruído e limiter funcionando, ainda sem interface completa). Do 10 ao 20, ele fica completo e polido.

---

## Detalhamento

### Tópico 1 — Tipos de unidade e utilitários de sinal

**O que existe hoje:** o crate `dsp` tem o trait `Processador` e as pastas de submódulos vazias. Todos os valores de áudio ainda seriam `f32` soltos. Nada impede passar dB onde se espera ganho linear, ou milissegundos onde se espera número de amostras.

**Por que importa:** confundir unidades é o bug mais comum em código de áudio, e ele não dá erro: só deixa o som errado (ganho de 20× em vez de 20 dB, ataque de 5 amostras em vez de 5 ms). Todos os tópicos seguintes recebem e devolvem esses tipos, então eles precisam existir e estar testados antes de qualquer efeito.

**O que precisa acontecer:**
- Criar `crates/dsp/src/unidades.rs` com os newtypes, todos com campo privado, `Debug`, `Clone`, `Copy`, `PartialEq`, `PartialOrd`:
  - `Decibeis` (faixa válida de −120 a +24 dB): `to_linear()`, `from_linear()`, constante `SILENCIO`
  - `GanhoLinear` (≥ 0, finito): `to_decibeis()`, constante `UNITARIO`
  - `Hertz` (> 0 e abaixo de Nyquist, validado contra a taxa)
  - `Milissegundos` (≥ 0): `to_amostras(taxa)`
  - `Amostras` (`usize`): constante `ZERO`
  - `TaxaAmostragem` (só valores suportados: 44.100 e 48.000 Hz): `nyquist()`, `periodo()`
- Construção só por `TryFrom<f32>` (ou `new` validado), devolvendo `ErroDsp` com variantes descritivas (`ValorNaoFinito`, `DecibeisForaDaFaixa`, `FrequenciaAcimaDeNyquist`, …).
- Criar `crates/dsp/src/erro.rs` com o enum `ErroDsp` (`thiserror`, mensagens em português).
- Criar `crates/dsp/src/sinal.rs` com utilitários puros e sem alocação, usados por todos os efeitos:
  - `pico(bloco)` e `rms(bloco)` sobre `&[f32]`
  - `e_finito(bloco)` e `sanear(bloco)` (troca NaN e infinito por 0)
  - Coeficiente de envelope a partir de um tempo (`coeficiente_suavizacao(tempo, taxa)`), a fórmula exponencial padrão de ataque e release
- Criar a função de *flush-to-zero* para desligar números subnormais na thread de áudio (com `#[cfg(target_arch = "x86_64")]`), isolada e documentada. É o único ponto que pode precisar de `unsafe` fora de `dispositivos`. Se precisar, ela vai para `dispositivos` e o motor chama de lá.
- Reexportar tudo no `lib.rs` do `dsp`.

**Critérios de aceite:**
- Testes de ida e volta: `Decibeis → linear → Decibeis` dentro de 1e-4.
- Valores conhecidos: 0 dB = 1,0; −6,0206 dB ≈ 0,5; −20 dB = 0,1.
- `TryFrom` rejeita NaN, infinito e valores fora da faixa, cada um com a variante de erro certa.
- `Milissegundos(10).to_amostras(48 kHz) == 480`.
- `proptest`: para qualquer `f32` finito na faixa, a conversão nunca produz NaN.
- `make check` limpo.

**Arquivos previstos:** `crates/dsp/src/unidades.rs`, `erro.rs`, `sinal.rs`, `lib.rs`, `docs/stack/DSP.md` (seção de unidades).

**Depende de:** nada.

---

### Tópico 2 — Infraestrutura de testes e benchmarks de DSP

**O que existe hoje:** o `make check` roda `cargo test`, mas não há geradores de sinal, nem teste de não alocação, nem `proptest`, nem benchmark. Cada efeito teria que inventar seu próprio jeito de testar.

**Por que importa:** o guia exige teste de sinal conhecido, robustez, propriedade e não alocação em todo efeito. Se a infraestrutura não existir antes, cada efeito vai testar de um jeito diferente, ou não vai testar. Com ela pronta, um teste novo vira três linhas.

**O que precisa acontecer:**
- Adicionar ao workspace (dev-dependencies): `proptest`, `criterion`, `assert_no_alloc` e `approx`. Configurar `cargo-nextest` no Makefile (`make test` passa a usar `nextest`).
- Criar um módulo de apoio a testes no `dsp`, disponível só em testes (`#[cfg(any(test, feature = "testes"))]`, feature `testes` sem efeito em produção):
  - Geradores: `seno(freq, amplitude, taxa, n)`, `ruido_branco(semente, amplitude, n)` determinístico, `silencio(n)`, `impulso(n)`, `degrau(n)`, `varredura(f_inicial, f_final, n)`
  - Medidas: `ganho_em_frequencia(processador, freq)` (passa um seno, mede RMS de saída/entrada em dB, descartando o transiente inicial)
  - `bloco_hostil()`: NaN, infinito, ±1e30, subnormais, para os testes de robustez
- Criar o teste-modelo de não alocação (`crates/dsp/tests/nao_aloca.rs`) com `#[global_allocator] AllocDisabler`, que recebe qualquer `Processador` preparado e roda `processar` dentro de `assert_no_alloc`.
- Criar uma macro ou função `suite_basica_processador!` que gera para qualquer efeito: saída finita com bloco hostil, `resetar()` restaura o estado inicial, e não aloca.
- Criar `crates/dsp/benches/processamento.rs` com criterion, medindo blocos de 480 amostras a 48 kHz. Adicionar `make bench`.
- Criar `assets/testes/` com um README explicando os arquivos (voz limpa, voz com ruído de ventilador, voz com teclado) e o crate `hound` (dev-dependency) para ler e escrever .wav nos testes.
- Documentar o padrão em `docs/ops/TESTES_E_BENCH.md`.

**Critérios de aceite:**
- Um processador de exemplo (ganho unitário, só para validar a infraestrutura) passa a suíte básica.
- Um processador "sabotado" que faz `Vec::new()` dentro de `processar` **falha** o teste de não alocação (o teste prova que funciona e depois é removido).
- `make test` usa nextest; `make bench` gera o relatório do criterion.
- Mesma semente → mesmo ruído (testes determinísticos).

**Arquivos previstos:** `Cargo.toml` (workspace), `crates/dsp/src/testes.rs`, `crates/dsp/tests/nao_aloca.rs`, `crates/dsp/benches/processamento.rs`, `Makefile`, `assets/testes/README.md`, `docs/ops/TESTES_E_BENCH.md`.

**Depende de:** 1.

---

### Tópico 3 — Listagem e seleção de dispositivos de áudio

**O que existe hoje:** o crate `dispositivos` tem `TipoDispositivo`, `ResumoDispositivo`, `ErroDispositivo` e só consulta o backend padrão do cpal. Não lista entradas e saídas reais, não sabe quais formatos cada uma aceita e não encontra o VB-Cable.

**Por que importa:** sem escolher o microfone certo e a saída certa (o VB-Cable), nada funciona. E o VB-Cable tem um detalhe que confunde: ele aparece como **saída** "CABLE Input" (onde o MixerX escreve) e como **entrada** "CABLE Output" (que o Discord escolhe). Se o MixerX não entender isso, o usuário vai escolher errado.

**O que precisa acontecer:**
- Usar o host WASAPI do cpal explicitamente no Windows.
- `listar_entradas()` e `listar_saidas()` devolvendo `Vec<InfoDispositivo>` com: id estável, nome amigável, se é o padrão do sistema, taxas suportadas, número de canais e formatos de amostra (f32, i16, …).
- **Id estável:** o nome do dispositivo pode repetir ou mudar. Definir uma chave composta (nome + índice entre homônimos) e documentar a limitação. Se o cpal expuser um id do WASAPI na versão usada, preferir ele.
- `detectar_cabo_virtual()`: encontra a saída "CABLE Input" e devolve `Option<InfoDispositivo>`. Se não houver, `ErroDispositivo::CaboVirtualAusente`.
- `escolher_configuracao(dispositivo, preferencia)`: escolhe a configuração de stream preferindo 48 kHz, f32 e mono na entrada (ou estéreo com downmix) e documenta a ordem de fallback.
- **Filtrar o próprio VB-Cable da lista de microfones** (para o usuário não escolher "CABLE Output" como entrada e criar um laço).
- Tipos de saída `Serialize` (vão para a interface no tópico 14).
- Exemplo de linha de comando `cargo run -p dispositivos --example listar` que imprime tudo. O exemplo pode usar `println!`, com `#[allow]` e motivo, porque não é código de produção.

**Critérios de aceite:**
- No PC real, o exemplo lista o microfone, os fones e o "CABLE Input" corretamente.
- Sem VB-Cable instalado, a detecção devolve o erro certo, com mensagem clara.
- Testes unitários da escolha de configuração com listas falsas de capacidades (sem depender de hardware).
- Nenhum `unwrap`. Erros do cpal preservados como `#[source]`.

**Arquivos previstos:** `crates/dispositivos/src/{lib.rs, erro.rs, listagem.rs, configuracao.rs, cabo_virtual.rs}`, `crates/dispositivos/examples/listar.rs`, `docs/stack/DISPOSITIVOS.md`.

**Depende de:** nada (pode ser feito em paralelo com 1 e 2).

---

### Tópico 4 — Passthrough do microfone para o VB-Cable

**O que existe hoje:** nada abre stream de áudio. O microfone não chega a lugar nenhum.

**Por que importa:** é a espinha do produto. Antes de qualquer efeito, o som precisa sair do microfone e chegar no VB-Cable **sem estalo, sem atraso crescente e com latência baixa**. Todos os problemas difíceis de áudio aparecem aqui, e é melhor resolver com o sinal limpo do que com oito efeitos no meio.

**O que precisa acontecer:**
- Abrir **dois streams**: entrada (microfone) e saída (CABLE Input). Eles têm **relógios diferentes**, então os callbacks não acontecem no mesmo ritmo.
- Ligar os dois por um **ring buffer lock-free** (`rtrb`) de amostras:
  - O callback de **entrada** converte o formato (i16 → f32, estéreo → mono), processa (por enquanto nada) e escreve no ring.
  - O callback de **saída** lê do ring e duplica mono → estéreo se a saída exigir.
- **Pré-enchimento:** começar a saída só quando o ring tiver uma margem (ex.: 2 blocos), para não faltar amostra no início.
- **Deriva de relógio:** os dois dispositivos nunca rodam exatamente na mesma taxa, e em minutos o ring esvazia ou enche. Tratar assim:
  - Medir o nível do ring continuamente.
  - Fora de uma janela-alvo, corrigir aos poucos com reamostragem levemente variável (crate `rubato`, razão ajustada em partes por milhão), **ou** na primeira versão descartar/duplicar uma amostra durante silêncio. Documentar a escolha em `docs/decisoes/`.
  - Faltar amostra (underrun) → saída em silêncio, não lixo, e incrementa um contador.
- **Taxas diferentes** entre mic e cabo (ex.: 44,1 vs 48 kHz): reamostrar na entrada para a taxa interna fixa de **48 kHz** (o DeepFilterNet do tópico 9 exige 48 kHz).
- **Blocos de tamanho fixo:** os efeitos sempre recebem 480 amostras (10 ms). Um acumulador junta o que o driver entrega (que varia) em blocos de 480.
- Callback de erro do cpal registra o problema numa fila para a thread de controle (sem log dentro do callback).
- Exemplo `cargo run -p motor --example passthrough` que roda por 60 s e imprime ao final: latência estimada, underruns, overruns e o nível médio do ring.

**Critérios de aceite:**
- Falando no microfone com o Discord apontado para "CABLE Output", a voz chega limpa.
- 30 minutos rodando sem estalo e sem a latência crescer (o nível do ring fica estável).
- Latência total do passthrough medida e registrada (meta: abaixo de 30 ms).
- Teste de não alocação nos callbacks (com dispositivo simulado alimentando blocos).
- Funciona com microfone a 44,1 kHz e a 48 kHz.

**Arquivos previstos:** `crates/dispositivos/src/fluxo.rs`, `crates/motor/src/{ponte.rs, acumulador.rs, reamostragem.rs}`, `crates/motor/examples/passthrough.rs`, `docs/decisoes/002-deriva-de-relogio.md`, `docs/stack/MOTOR.md`.

**Depende de:** 3.

---

### Tópico 5 — Motor de áudio: cadeia, comandos e descarte

**O que existe hoje:** o `motor` tem o esqueleto da `Cadeia`, a fila `ComandoMotor` (rtrb) e o `triple_buffer` de telemetria, mas nada disso está ligado ao passthrough do tópico 4 e não existe o enum de efeitos.

**Por que importa:** é aqui que a arquitetura de tempo real do guia vira código: a cadeia é trocada sem estalo, a memória antiga é liberada fora da thread de áudio, um efeito com problema não derruba o som. Se isso ficar certo agora, os efeitos dos tópicos 7–12 só se encaixam.

**O que precisa acontecer:**
- Criar o `enum Efeito` (enum dispatch, sem `Box<dyn>`) com as variantes previstas. Elas entram conforme cada efeito fica pronto, e o `match` exaustivo força o tratamento.
- Criar o typestate `CadeiaMontada` → `preparar(taxa, bloco_maximo)` → `CadeiaPreparada`. Só a preparada tem `processar`.
- Criar o `Motor`, que vive dentro do callback de entrada:
  - `processar_bloco(&mut [f32])`: aplica comandos pendentes → processa a cadeia → publica telemetria
  - Comandos: `SubstituirCadeia(CadeiaPreparada)`, `DefinirBypassGeral(Estado)`, `DefinirBypassEfeito { indice, estado }`, `Resetar`
- **Descarte:** a cadeia antiga volta por uma segunda fila `rtrb` e é solta pela thread de controle. Se a fila de descarte estiver cheia, a troca é adiada para o próximo bloco (nunca solta na thread de áudio).
- **Proteção por efeito:** depois de cada efeito, se o bloco tiver NaN ou infinito, sanear, resetar aquele efeito, aplicar bypass nele por N blocos e incrementar um contador. O resto da cadeia continua.
- **Bypass geral:** passa o áudio cru, mas o limiter de segurança (tópico 7) continua ativo.
- Criar o `ControleMotor` (do lado da thread de controle): monta cadeias, envia comandos, solta o descarte e lê a telemetria. É a única API que o `app` usa.
- Ligar o motor no passthrough do tópico 4.

**Critérios de aceite:**
- Teste: trocar a cadeia 10.000 vezes durante o processamento contínuo, sem alocação na thread de áudio e sem perder bloco.
- Teste: um efeito falso que devolve NaN é isolado, e a saída continua finita.
- Teste: o drop da cadeia antiga acontece na thread de controle (verificado com um tipo que registra em qual thread foi solto).
- Teste de não alocação de `processar_bloco` com cadeia de 3 efeitos falsos.
- `docs/stack/MOTOR.md` descreve o ciclo, as filas e quem é dono de quê.

**Arquivos previstos:** `crates/motor/src/{efeito.rs, cadeia.rs, motor.rs, controle.rs, comandos.rs, descarte.rs}`, testes em `crates/motor/tests/`.

**Depende de:** 1, 2, 4.

---

### Tópico 6 — Parâmetros suavizados e telemetria

**O que existe hoje:** `ParametrosAtomicos` com `AtomicF32`/`AtomicBool` e o tipo `TelemetriaAudio` existem como esqueleto, mas não há suavização, nem medição real, nem contadores de saúde.

**Por que importa:** mexer num slider não pode estalar, e isso exige suavização. A interface precisa mostrar níveis, redução de ganho e se algo está errado, e isso exige telemetria. Sem os dois, os efeitos funcionam mas o app fica inutilizável e frágil.

**O que precisa acontecer:**
- `ParametroSuavizado` no `dsp`: lê o alvo (atômico) uma vez por bloco e caminha até ele em rampa linear ou exponencial ao longo de um tempo configurável (padrão 20 ms). Expõe o próximo valor por amostra ou por bloco, sem alocar.
- Struct de parâmetros por efeito (ex.: `ParametrosGate { limiar: AtomicF32, ataque: AtomicF32, … }`) compartilhada por `Arc` entre controle e áudio. Leitura com `Ordering::Relaxed`, com a justificativa documentada.
- O setter do lado de controle recebe **tipos de unidade** (`Decibeis`, `Milissegundos`), nunca `f32` cru.
- `Telemetria` publicada a cada bloco no `triple_buffer`:
  - Pico e RMS de **entrada** e de **saída** (em dB)
  - Redução de ganho de cada efeito dinâmico (gate, compressor, limiter, de-esser)
  - Atividade de voz (o gate está aberto?)
  - Contadores cumulativos: underruns, overruns, blocos saneados por NaN, blocos em bypass forçado
  - Carga de CPU do bloco: tempo gasto / tempo disponível (medido com `Instant`, que não aloca)
- Do lado de controle: `ControleMotor::ler_telemetria()` devolve uma cópia; uma função calcula *peak hold* e decaimento dos medidores (isso é responsabilidade da interface, não do áudio).

**Critérios de aceite:**
- Teste: saltar o ganho de −60 para 0 dB produz rampa sem descontinuidade (a diferença entre amostras vizinhas fica abaixo de um limite).
- Teste: pico e RMS de um seno de amplitude 0,5 batem com o esperado (−6 dB pico, −9 dB RMS).
- O passthrough com telemetria mostra a carga de CPU e os contadores no exemplo do tópico 4.
- Não alocação mantida.

**Arquivos previstos:** `crates/dsp/src/suavizacao.rs`, `crates/motor/src/{parametros.rs, telemetria.rs}`, `docs/stack/MOTOR.md`.

**Depende de:** 5.

---

### Tópico 7 — Ganho de entrada, ganho de saída e limiter

**O que existe hoje:** nenhum efeito real existe.

**Por que importa:** é o pedido mais básico ("aumentar o volume do mic"), e o limiter é a rede de segurança de todo o resto: com ele no fim da cadeia, nenhuma combinação de EQ, compressor e ganho estoura o áudio no Discord. Por isso ele vem antes dos outros efeitos.

**O que precisa acontecer:**
- `Ganho` (`dsp/src/dinamica/ganho.rs`): de −24 a +36 dB, suavizado. Duas instâncias na cadeia: entrada (antes de tudo) e saída (antes do limiter).
- `Limiter` (`dsp/src/dinamica/limiter.rs`):
  - Teto configurável (padrão −1 dBFS), release configurável (padrão 50 ms)
  - **Lookahead** curto (ex.: 1–2 ms) com buffer pré-alocado em `preparar()`, para segurar picos sem distorcer. A latência adicionada é declarada em `latencia()`.
  - Garantia dura: **nenhuma amostra de saída passa do teto**, nem com transiente (clamp final como última defesa).
  - Expõe a redução de ganho na telemetria.
- O limiter é **fixo no fim da cadeia** e não pode ser removido pela interface (só o teto e o release mudam).
- Configs serde (`ConfigGanho`, `ConfigLimiter`) em `presets`, com `Default`.
- Variantes no `enum Efeito` e cadeia padrão: `GanhoEntrada → GanhoSaida → Limiter`.
- Parâmetros atômicos e setters no `ControleMotor`.

**Critérios de aceite:**
- `proptest`: para qualquer bloco com amostras entre −10 e +10 e qualquer ganho, a saída do limiter fica ≤ teto.
- Seno a −20 dBFS com ganho de +6 dB sai a −14 dBFS (± 0,1 dB), sem o limiter atuar.
- Suíte básica (robustez, reset, não alocação) passando para os dois.
- Benchmark: ganho + limiter abaixo de 0,05 ms por bloco.
- `docs/funcionalidades/GANHO_E_LIMITER.md` no formato padrão (parâmetros, faixas, padrões, posição na cadeia, latência).

**Arquivos previstos:** `crates/dsp/src/dinamica/{ganho.rs, limiter.rs}`, `crates/presets/src/efeitos/{ganho.rs, limiter.rs}`, `crates/motor/src/efeito.rs`, docs.

**Depende de:** 5, 6.

---

### Tópico 8 — Filtro passa-alta e notch anti-zumbido

**O que existe hoje:** a pasta `filtros/` está vazia. O ronco grave (ventilador, batida na mesa, vibração do braço do mic) e o zumbido elétrico de 60 Hz passam direto.

**Por que importa:** limpar o grave **antes** da IA de ruído e do compressor melhora os dois: a IA gasta menos esforço e o compressor não reage a batidas. É o filtro mais barato com o maior ganho de clareza.

**O que precisa acontecer:**
- `Biquad` interno em `dsp/src/filtros/biquad.rs`, com coeficientes do **Audio EQ Cookbook (RBJ)** e estrutura *Transposed Direct Form II* (estável em f32). Pode usar o crate `biquad` se ele atender à troca suave de coeficientes. Senão, implementação própria (é curta). Documentar a escolha.
- **Troca de coeficientes sem clique:** ao mudar a frequência, recalcular os coeficientes uma vez por bloco a partir do valor suavizado. Nunca por amostra, por custo.
- `PassaAlta`: frequência de 20 a 300 Hz (padrão 80 Hz), inclinação de 12 ou 24 dB/oitava (dois biquads em cascata).
- `Notch`: frequência fundamental de 50 ou 60 Hz (escolha do usuário; padrão **60 Hz**, que é a rede do Brasil) + opção de atenuar os 2 primeiros harmônicos (120 e 180 Hz), com Q alto.
- Configs, variantes no `Efeito`, parâmetros e posição na cadeia: `GanhoEntrada → PassaAlta → Notch → …`.

**Critérios de aceite:**
- Passa-alta a 80 Hz / 12 dB: −3 dB (± 0,5) em 80 Hz; menos de −20 dB em 20 Hz; 1 kHz passa com menos de 0,1 dB de diferença.
- Notch a 60 Hz: atenuação acima de 30 dB em 60 Hz; 100 Hz afetado em menos de 1 dB.
- Varrer a frequência de 20 a 300 Hz durante a reprodução de um seno: nenhum clique (derivada limitada).
- Filtro estável com entrada impulsiva e com bloco hostil.
- Doc de funcionalidade e benchmark.

**Arquivos previstos:** `crates/dsp/src/filtros/{biquad.rs, passa_alta.rs, notch.rs}`, `crates/presets/src/efeitos/filtros.rs`, `docs/funcionalidades/FILTROS.md`.

**Depende de:** 2, 5, 6.

---

### Tópico 9 — Supressão de ruído com DeepFilterNet

**O que existe hoje:** a pasta `ruido/` está vazia, e `docs/funcionalidades/SUPRESSAO_RUIDO.md` descreve o plano. O modelo ainda não está no projeto.

**Por que importa:** é **o motivo do MixerX existir**: o cancelamento de ruído do Discord é ruim. Este tópico é o mais arriscado tecnicamente (modelo de IA, CPU, latência) e por isso vem cedo. Ao fechá-lo, o app já entrega o valor principal.

**O que precisa acontecer:**
- **Investigar e decidir a integração** (registrar em `docs/decisoes/003-deepfilternet.md`):
  - Usar o runtime Rust oficial do DeepFilterNet (crate `deep_filter` / libDF, com inferência via `tract`), por crates.io ou por git com **tag fixa**.
  - Confirmar a licença (Apache-2.0/MIT) e incluir no `deny.toml`.
  - Modelo **DeepFilterNet3** empacotado em `assets/modelos/` e embutido no instalador (resource do Tauri). Nunca baixado em execução.
- `SupressaoRuido` como `Processador`:
  - O modelo trabalha a **48 kHz com saltos de 480 amostras (10 ms)**, o que bate com o bloco interno do tópico 4. Confirmar o tamanho de quadro e o *lookahead* reais da versão usada e declarar a latência em `latencia()`.
  - **Carregar o modelo em `preparar()`** (pesado, aloca), nunca em `processar`.
  - Parâmetros: **força** (atenuação máxima do ruído em dB, ex.: 0–100 dB, padrão ~30 dB, vinda do `atten_lim` do modelo) e **pós-filtro** liga/desliga. Escolha de modelo "qualidade" × "leve" se houver mais de uma variante.
  - **Verificar se a inferência aloca.** Se a biblioteca alocar por quadro (comum em runtimes de ML), **não pode rodar no callback**. Nesse caso, criar uma **thread dedicada de inferência** com prioridade alta: o callback entrega o quadro por `rtrb`, a thread processa e devolve por outro `rtrb`, com um quadro de atraso extra declarado na latência. Documentar a escolha com a medição.
  - Se a inferência atrasar (CPU sobrecarregada), entregar o áudio sem processar naquele quadro (bypass) e contar na telemetria, sem travar o áudio.
- Posição na cadeia: `… → Notch → SupressaoRuido → (Gate) → …`.
- Testes com `assets/testes/voz_com_ruido.wav`: medir a redução do ruído em trechos sem voz e conferir que a voz não some.

**Critérios de aceite:**
- No uso real com o Discord: ventilador e teclado praticamente somem, e a voz fica natural com força padrão.
- Benchmark: inferência de 10 ms de áudio em **menos de 3 ms** no seu CPU (registrar o número). Se não bater, usar o modelo leve ou reduzir o custo.
- Latência total do caminho (passthrough + IA) medida e registrada; meta abaixo de 50 ms.
- Teste de não alocação no caminho do callback (seja inferência direta ou troca de quadros com a thread dedicada).
- Teste: o trecho de silêncio com ruído cai pelo menos 20 dB de RMS; o trecho de voz perde menos de 3 dB.
- Doc de funcionalidade atualizada com os números reais.

**Arquivos previstos:** `crates/dsp/src/ruido/{supressao.rs, modelo.rs}` (ou `crates/motor/src/inferencia.rs` se for thread dedicada), `assets/modelos/`, `crates/presets/src/efeitos/ruido.rs`, `docs/decisoes/003-deepfilternet.md`, `docs/funcionalidades/SUPRESSAO_RUIDO.md`, `docs/stack/IA_RUIDO.md`.

**Depende de:** 4, 5, 6 (e se beneficia do 8).

---

### Tópico 10 — Noise gate

**O que existe hoje:** nada. Mesmo com a IA, sobra um "ar" de fundo baixo quando você não fala, e respiração e estalos de boca entre frases passam.

**Por que importa:** o gate é o que deixa o mic **em silêncio total** quando você não está falando. A IA limpa o ruído junto com a voz; o gate fecha o canal entre as falas.

**O que precisa acontecer:**
- `Gate` em `dsp/src/dinamica/gate.rs`:
  - **Detector de nível** com envelope (pico ou RMS curto) sobre o sinal; opcionalmente com filtro *sidechain* passa-alta no detector, para graves não abrirem o gate
  - **Limiar de abertura** e **histerese** (fecha alguns dB abaixo de onde abre, para não "metralhar" na borda)
  - **Ataque** (0,1–50 ms), **hold** (0–500 ms), **release** (5–1000 ms)
  - **Atenuação** quando fechado: de −∞ (silêncio) a −6 dB (só abaixa)
  - Transições com envelope suave (sem clique ao abrir e fechar)
  - Lookahead opcional de 1–3 ms para não cortar o começo das palavras (latência declarada)
- Telemetria: estado aberto/fechado e redução de ganho atual.
- Posição: depois da supressão de ruído e antes do EQ.
- Config, variante, parâmetros e doc.

**Critérios de aceite:**
- Silêncio com ruído a −60 dB e limiar em −45 dB → saída na atenuação configurada.
- Voz a −20 dB → passa intacta depois do ataque.
- Sinal oscilando em torno do limiar não abre e fecha em rajada (a histerese funciona: teste conta as transições).
- Sem clique: transições com derivada limitada.
- Suíte básica + benchmark + doc (`NOISE_GATE.md` atualizado).

**Arquivos previstos:** `crates/dsp/src/dinamica/{gate.rs, detector.rs}`, `crates/presets/src/efeitos/gate.rs`, `docs/funcionalidades/NOISE_GATE.md`.

**Depende de:** 2, 5, 6.

---

### Tópico 11 — Compressor

**O que existe hoje:** nada. Quando você fala baixo some, e quando ri alto estoura (o limiter segura, mas soa esmagado).

**Por que importa:** o compressor deixa a voz **uniforme e presente**, que é o que faz um mic barato soar "de streamer". O limiter segura picos de emergência; o compressor controla o volume no dia a dia.

**O que precisa acontecer:**
- `Compressor` em `dsp/src/dinamica/compressor.rs`, *feed-forward* com detecção em dB:
  - **Threshold** (−60 a 0 dB), **ratio** (1:1 a 20:1), **knee** suave (0–12 dB), **ataque** (0,1–100 ms), **release** (10–1000 ms), **makeup gain** (0 a +24 dB) e opção de **makeup automático**
  - Detector RMS ou pico (escolha), com envelope em dB (*log-domain*)
  - Curva de transferência com knee quadrático (fórmula clássica, referenciada no código)
- Reaproveitar o detector e o envelope do gate (tópico 10) num módulo comum de dinâmica, sem duplicar.
- Telemetria: redução de ganho.
- Posição: depois do EQ e do de-esser, antes do ganho de saída e do limiter.
- Config, variante, parâmetros e doc.

**Critérios de aceite:**
- Curva estática: threshold −20 dB, ratio 4:1, sem knee → entrada a −8 dB sai a −17 dB (± 0,3 dB) em regime.
- Abaixo do threshold, ganho unitário (± 0,1 dB).
- O ataque e o release medidos batem com o configurado (tempo até 63% da mudança, ± 20%).
- Knee contínua (sem salto na curva).
- Suíte básica + benchmark + doc.

**Arquivos previstos:** `crates/dsp/src/dinamica/{compressor.rs, curva.rs}`, `crates/presets/src/efeitos/compressor.rs`, `docs/funcionalidades/COMPRESSOR.md`.

**Depende de:** 10 (detector comum).

---

### Tópico 12 — Equalizador paramétrico e de-esser

**O que existe hoje:** `docs/funcionalidades/EQ_PARAMETRICO.md` descreve o plano; não há código.

**Por que importa:** o EQ é o que **corrige o timbre** de um mic ruim: tira o "abafado", dá corpo e presença. O de-esser segura os "S" chiados que o EQ e o compressor costumam realçar.

**O que precisa acontecer:**
- `Equalizador` em `dsp/src/eq/`:
  - **6 bandas** (número fixo, pré-alocadas), cada uma com: ativa/inativa, tipo (*low shelf*, *peaking*, *high shelf*, *passa-alta*, *passa-baixa*, *notch*), frequência (20 Hz – 20 kHz), ganho (−18 a +18 dB) e Q (0,1 a 10)
  - Reaproveita o `Biquad` do tópico 8; coeficientes recalculados por bloco a partir de valores suavizados
  - Função pura `resposta_em_frequencia(config, frequencias) -> Vec<Decibeis>` para a interface desenhar a curva (roda na thread de controle, não no áudio)
  - Valores padrão pensados para voz: banda 1 *low shelf* 100 Hz 0 dB, banda 3 *peaking* 3 kHz 0 dB, banda 6 *high shelf* 10 kHz 0 dB…
- `DeEsser` em `dsp/src/dinamica/de_esser.rs`:
  - Detector com filtro passa-banda na faixa dos sibilantes (4–10 kHz, central ajustável, padrão 6,5 kHz)
  - Quando o detector passa do limiar, reduz ganho **só na banda de agudos** (compressão em banda dividida), não no sinal inteiro
  - Parâmetros: frequência, limiar, redução máxima (0 a −12 dB)
  - Telemetria: redução atual
- Posição: `… → Gate → Equalizador → DeEsser → Compressor → …`.
- Configs, variantes, parâmetros e docs.

**Critérios de aceite:**
- Banda *peaking* 1 kHz +6 dB Q 1 → +6 dB (± 0,2) em 1 kHz medidos com seno; a curva calculada por `resposta_em_frequencia` bate com a medida (± 0,5 dB) em 10 frequências.
- Mudar a frequência de uma banda durante a reprodução não estala.
- De-esser: um seno de 7 kHz acima do limiar é reduzido; um seno de 500 Hz no mesmo nível passa intacto.
- Suíte básica + benchmark (EQ de 6 bandas abaixo de 0,1 ms por bloco) + docs.

**Arquivos previstos:** `crates/dsp/src/eq/{equalizador.rs, banda.rs, resposta.rs}`, `crates/dsp/src/dinamica/de_esser.rs`, `crates/presets/src/efeitos/{eq.rs, de_esser.rs}`, `docs/funcionalidades/{EQ_PARAMETRICO.md, DE_ESSER.md}`.

**Depende de:** 8, 11.

---

### Tópico 13 — Presets: modelo, persistência e migração

**O que existe hoje:** `Preset` e `ErroPreset` existem como esqueleto em `presets`. Cada efeito já tem sua config serde dos tópicos 7–12, mas nada junta tudo, salva em disco nem aplica na cadeia.

**Por que importa:** sem presets, o usuário perde todo o ajuste ao fechar o app. Presets também são a forma de alternar entre "Discord", "Live" e "Noite" e de recuperar uma configuração boa depois de experimentar.

**O que precisa acontecer:**
- `Preset` completo: `versao`, `nome`, `id` (UUID), datas de criação e alteração, e a config de cada efeito na ordem da cadeia, com o estado ativo/inativo de cada um.
- `ConfiguracaoApp` separada do preset: dispositivos escolhidos (por id estável do tópico 3), preset ativo, preferências de interface, atalhos (tópico 19).
- **Persistência** em `%APPDATA%\MixerX\`: `presets/*.json` e `configuracao.json`. Caminho resolvido pelo Tauri no `app` e passado ao crate `presets` (o crate não conhece o Tauri).
  - **Escrita atômica:** grava num arquivo temporário e renomeia, para nunca corromper um preset se o PC desligar no meio.
- **Migração:** campo `versao` + funções `migrar_v1_para_v2`… Testes com JSON de versões antigas guardados em `crates/presets/tests/fixtures/`.
- **Presets de fábrica** embutidos (`include_str!`), somente leitura: "Padrão", "Discord", "Live", "Mic muito ruidoso", "Voz suave". "Duplicar" um de fábrica cria um preset do usuário.
- Operações: listar, carregar, salvar, salvar como, renomear, duplicar, apagar (com confirmação na interface), importar e exportar arquivo `.mixerx.json`.
- `Preset → CadeiaMontada` no `motor` (conversão explícita) e aplicação pelo `ControleMotor::aplicar_preset` (monta, prepara fora do áudio e troca pela fila).
- **Salvamento automático** das alterações no preset ativo, com *debounce* (ex.: 1 s depois do último ajuste) e indicação de "alterado".

**Critérios de aceite:**
- Ida e volta: preset → JSON → preset idêntico (teste com `proptest` gerando configs válidas).
- Preset da versão anterior abre e migra.
- Arquivo corrompido não derruba o app: erro claro e volta para o "Padrão".
- Trocar de preset durante o áudio não estala (usa a troca de cadeia do tópico 5).
- `docs/funcionalidades/PRESETS.md` atualizado com o formato do arquivo.

**Arquivos previstos:** `crates/presets/src/{preset.rs, configuracao.rs, armazenamento.rs, migracao.rs, fabrica.rs}`, `crates/presets/fabrica/*.json`, `crates/motor/src/montagem.rs`, `docs/funcionalidades/PRESETS.md`.

**Depende de:** 7–12.

---

### Tópico 14 — Ponte Tauri: comandos, eventos, canais e bindings

**O que existe hoje:** o `app` inicializa logs e plugins e tem `EstadoApp` e o comando de teste `status_ambiente`. O frontend chama esse comando por um `tauri.ts` escrito à mão.

**Por que importa:** é por aqui que a interface controla tudo. Se a ponte for desorganizada (tipos escritos à mão, erros em `String`, telemetria por eventos a 60 Hz), a interface vira gambiarra. Fazendo direito, os tópicos 15–17 são só React.

**O que precisa acontecer:**
- **`tauri-specta`**: gerar `web/src/bindings/` (funções `invoke` tipadas + tipos) com `make bindings`. Apagar o `tauri.ts` manual. Os bindings gerados são versionados no git e o CI confere que estão atualizados.
- `EstadoApp` com o `ControleMotor`, o armazenamento de presets e a configuração. Cada um com seu mecanismo (sem um `Mutex` gigante).
- **Ciclo de vida do motor** no `app`: iniciar com os dispositivos e o preset salvos ao abrir; parar ao fechar, de forma limpa.
- `ErroComando { codigo, mensagem }` serializável, com `From` para cada erro de domínio; log na fronteira.
- Comandos, em `app/src/comandos/`, **lógica zero**:
  - `dispositivos.rs`: listar entradas e saídas, status do VB-Cable, escolher entrada, escolher saída
  - `motor.rs`: iniciar, parar, bypass geral, status
  - `efeitos.rs`: um setter por parâmetro (ou um `definir_parametro` com enum tipado), ativar/desativar efeito
  - `presets.rs`: todas as operações do tópico 13
  - `configuracoes.rs`: ler e salvar a configuração do app
- **Eventos** (nomes como constantes em `eventos.rs`): `dispositivo:desconectado`, `dispositivo:reconectado`, `motor:estado`, `preset:alterado`, `motor:alerta` (sobrecarga de CPU, NaN recorrente).
- **Telemetria por `Channel`**: uma thread no `app` lê o `triple_buffer` a 30 Hz e envia um pacote compacto. A interface abre o canal uma vez.
- **Capabilities**: `default.json` só com os comandos e plugins usados.
- No frontend: `web/src/features/*/api.ts` usando os bindings; hook `useEventoTauri` e `useCanalTelemetria` em `shared/hooks/`.

**Critérios de aceite:**
- `make bindings` gera os tipos; mudar um campo no Rust quebra o `tsc` até regenerar.
- Todo comando devolve `Result<T, ErroComando>`; nenhum `String` como erro.
- Telemetria chega na interface a ~30 Hz sem travar a janela (conferido no DevTools).
- O app abre já com o áudio passando pela cadeia do preset salvo.
- `docs/stack/APP_TAURI.md` lista comandos, eventos e o canal.

**Arquivos previstos:** `app/src/{lib.rs, estado.rs, erro.rs, eventos.rs, telemetria.rs, ciclo_vida.rs}`, `app/src/comandos/*.rs`, `app/capabilities/default.json`, `web/src/bindings/`, `web/src/shared/hooks/{useEventoTauri.ts, useCanalTelemetria.ts}`, `Makefile`.

**Depende de:** 5, 6, 13.

---

### Tópico 15 — Interface: tela principal e controles da cadeia

**O que existe hoje:** a interface é uma tela de diagnóstico do ambiente. As pastas `features/` existem vazias.

**Por que importa:** é onde o usuário de fato configura o mic. Precisa ser rápida de entender, com cada efeito explicado em uma linha, e bonita, seguindo a identidade do CirqueiraX.

**O que precisa acontecer:**
- **Layout** (`layouts/`): cabeçalho com seletor de preset, indicador de "alterado", botão de bypass geral e status (verde = passando, amarelo = alerta, vermelho = parado); área central com a cadeia; barra lateral ou rodapé com medidores de entrada e saída (os medidores em si vêm no tópico 16).
- **Seleção de dispositivos** (`features/entrada/`): microfone e saída, com o VB-Cable sugerido; aviso claro e link de instalação quando o VB-Cable não existir; explicação "No Discord, escolha *CABLE Output* como microfone".
- **Cadeia de efeitos** (`features/efeitos/`): um cartão por efeito, na ordem do áudio, cada um com:
  - Interruptor ativo/inativo, nome, uma frase explicando o que faz, indicador de redução de ganho quando for dinâmico
  - Controles com unidade visível (`-45 dB`, `80 Hz`, `5 ms`), valor editável por digitação, duplo clique para voltar ao padrão
  - Modo "simples" (2–3 controles principais) e "avançado" (todos)
- **Componentes de áudio reutilizáveis** em `shared/components/audio/`: `Knob`, `Fader`, `Interruptor`, `ValorComUnidade`. Arrastar com o mouse, roda do mouse e teclado (acessível).
- **Presets** (`features/presets/`): lista, salvar como, renomear, duplicar, apagar (com confirmação), importar e exportar.
- **Configurações** (`features/configuracoes/`): dispositivos, tema, idioma fixo pt-BR.
- Toasts para erros dos comandos (mensagem do `ErroComando`).
- Segue as regras do guia de React do projeto: Chakra, paleta gerada, sem `useEffect` nas features, TanStack Query para leitura e mutações para comandos.

**Critérios de aceite:**
- Do zero, um usuário escolhe o mic, liga a IA de ruído, ajusta o gate e salva um preset sem abrir documentação.
- Todo controle mostra unidade, aceita digitação e volta ao padrão no duplo clique.
- Ajustar um knob aplica no áudio em tempo real, sem estalo.
- `tsc` e Biome limpos; nenhum tipo do Rust escrito à mão.

**Arquivos previstos:** `web/src/layouts/`, `web/src/features/{entrada, efeitos, presets, configuracoes}/`, `web/src/shared/components/audio/`, `docs/guias/DESIGN.md` (componentes de áudio), `docs/stack/FRONTEND.md`.

**Depende de:** 14.

---

### Tópico 16 — Interface: medidores, espectro e curva do EQ

**O que existe hoje:** a telemetria chega pelo canal (tópico 14), mas nada é desenhado.

**Por que importa:** sem enxergar o som, configurar gate, compressor e EQ é chute. Os medidores mostram se o volume está bom e quanto cada efeito está agindo; o espectro e a curva mostram o que o EQ faz.

**O que precisa acontecer:**
- **Medidores** (`features/medidores/`), em `<canvas>` com `requestAnimationFrame`, lendo a telemetria de um `useRef` (sem `useState` por quadro):
  - Entrada e saída: barra de RMS, marca de pico com *peak hold* (1,5 s) e decaimento suave, escala em dB (−60 a 0) com marcas, zona vermelha acima de −3 dB
  - Redução de ganho de gate, compressor, de-esser e limiter (barras finas descendo)
  - Indicador de voz ativa (gate aberto)
  - Carga de CPU e latência total no rodapé
- **Espectro**: FFT de 2048 pontos com janela de Hann, calculada **na thread de controle do Rust** (crate `realfft`) a partir de um ring de amostras de saída alimentado pelo áudio sem alocação. Enviada pelo canal a ~30 Hz em bandas logarítmicas (ex.: 96 bandas de 20 Hz a 20 kHz), com suavização temporal.
- **Curva do EQ**: desenhada a partir de `resposta_em_frequencia` (tópico 12), recalculada quando a config muda (comando que devolve os pontos); pontos arrastáveis por banda (arrastar = frequência e ganho, roda = Q), sobreposta ao espectro.
- Desempenho: a janela fica abaixo de ~5% de CPU com os medidores rodando; os medidores param de desenhar com a janela minimizada.

**Critérios de aceite:**
- Os medidores acompanham a voz sem atraso perceptível e sem travar a interface.
- Arrastar um ponto da curva muda o EQ e o som em tempo real.
- Com a janela minimizada, o uso de CPU da interface cai a praticamente zero.
- O espectro mostra claramente um seno de teste na frequência certa.

**Arquivos previstos:** `crates/motor/src/espectro.rs`, `app/src/telemetria.rs`, `web/src/features/medidores/`, `web/src/features/efeitos/eq/CurvaEq.tsx`.

**Depende de:** 12, 14, 15.

---

### Tópico 17 — Monitor de retorno e gravação A/B

**O que existe hoje:** nada. O usuário não tem como ouvir o resultado sem pedir para alguém no Discord.

**Por que importa:** ouvir o próprio mic tratado é a única forma de ajustar com confiança. A gravação A/B (cru × tratado) mostra objetivamente o que cada ajuste fez.

**O que precisa acontecer:**
- **Monitor:**
  - Terceiro stream de saída (fones escolhidos pelo usuário), alimentado por um ring próprio com o sinal **tratado**, ou cru se o usuário quiser comparar
  - Volume próprio do monitor, independente da saída para o VB-Cable
  - Aviso de microfonia: monitor só com fones; avisar se a saída escolhida for alto-falante (pelo nome, se possível) e começar sempre desligado
  - Mesmo tratamento de deriva de relógio do tópico 4
- **Gravação A/B:**
  - Botão "Testar meu mic": grava **10 segundos** simultaneamente do sinal cru (logo após o ganho de entrada) e do tratado (saída final), em buffers **pré-alocados** pelo controle antes de começar e preenchidos pelo áudio sem alocar
  - Ao terminar, a interface mostra dois botões: tocar "Original" e tocar "Com MixerX" (tocados pelo monitor), e um seletor A/B para alternar durante a reprodução
  - Opção de exportar os dois `.wav` (pasta escolhida pelo diálogo do Tauri)
  - Mostrar ao lado: nível médio e pico de cada versão e o ruído de fundo estimado (RMS nos trechos sem voz)

**Critérios de aceite:**
- O monitor toca a voz tratada nos fones com latência baixa e sem estalo.
- A gravação A/B não gera estalo nem alocação no áudio (teste de não alocação na escrita dos buffers).
- Os dois `.wav` exportados abrem em qualquer player e têm exatamente 10 s.
- Com o monitor desligado, o stream de fones fica fechado (não gasta CPU).

**Arquivos previstos:** `crates/motor/src/{monitor.rs, gravacao.rs}`, `crates/dispositivos/src/fluxo.rs`, `app/src/comandos/teste_mic.rs`, `web/src/features/teste-mic/`, `docs/funcionalidades/MONITOR_E_TESTE.md`.

**Depende de:** 4, 14, 15.

---

### Tópico 18 — Robustez: reconexão e troca de dispositivos

**O que existe hoje:** se o mic USB desconectar, o stream do cpal falha, e nada acontece além do erro.

**Por que importa:** um app que fica rodando o dia todo **vai** ver o mic desconectar, o fone Bluetooth trocar de modo, o Windows trocar o dispositivo padrão e o PC hibernar. Se o MixerX não se recuperar sozinho, o usuário vai descobrir no meio de uma call que está mudo.

**O que precisa acontecer:**
- **Detecção:** callback de erro do cpal + verificação periódica (ex.: a cada 2 s) na thread de controle se os dispositivos escolhidos ainda existem; detectar retorno da hibernação.
- **Máquina de estados** do motor no `app` (enum, não booleanos): `Parado`, `Iniciando`, `Rodando`, `Reconectando { tentativas }`, `Falhou { motivo }`.
- **Reconexão automática** com espera crescente (1 s, 2 s, 4 s… até 30 s): quando o mic volta (mesmo id estável), reabre os streams e retoma com o mesmo preset, sem o usuário fazer nada.
- **Fallback configurável:** se o mic escolhido sumir, usar o padrão do Windows ou ficar mudo esperando (escolha do usuário; padrão: esperar o escolhido e avisar).
- **Troca a quente** de dispositivo pela interface, sem reiniciar o app: para os streams, reabre e mantém a cadeia (com `resetar()` nos efeitos para limpar estado antigo).
- **Mudança de formato** (taxa ou canais diferentes no dispositivo novo): renegociar a configuração e a reamostragem do tópico 4.
- **Interface:** evento `dispositivo:desconectado`/`reconectado`; banner persistente enquanto desconectado; toast ao reconectar; status no cabeçalho.
- Vigia (*watchdog*): se o callback parar de ser chamado por mais de ~500 ms com o stream "rodando", tratar como falha e reconectar.

**Critérios de aceite:**
- Tirar e recolocar o mic USB: em até ~5 s o áudio volta sozinho, com aviso na interface.
- Trocar de microfone pela interface durante uma call: troca em menos de 1 s, sem travar o app.
- Hibernar e voltar: o MixerX retoma sem intervenção.
- Desinstalar o VB-Cable com o app aberto: erro claro, sem crash.
- Testes da máquina de estados com dispositivos simulados (sem hardware).

**Arquivos previstos:** `app/src/{ciclo_vida.rs, vigia.rs}`, `crates/dispositivos/src/monitoramento.rs`, `web/src/features/entrada/`, `docs/stack/DISPOSITIVOS.md`.

**Depende de:** 4, 14.

---

### Tópico 19 — Integração com o Windows: bandeja, atalhos e auto-start

**O que existe hoje:** os plugins `global-shortcut`, `autostart` e `store` estão nas permissões, mas não são usados. Fechar a janela fecha o app (e mata o áudio).

**Por que importa:** o MixerX precisa ficar **invisível e sempre ligado**: iniciar com o Windows, ficar na bandeja e responder a atalhos mesmo com um jogo em tela cheia. Se o usuário precisar abrir a janela para mutar, ele não vai usar.

**O que precisa acontecer:**
- **Bandeja do sistema:**
  - Ícone que muda de estado: normal, mutado, bypass, alerta
  - Menu: abrir, mutar/desmutar, bypass, trocar preset (submenu), sair
  - Clique esquerdo abre a janela; clique direito abre o menu
- **Fechar a janela minimiza para a bandeja** (o áudio continua). "Sair" de verdade só pelo menu. Primeira vez: aviso explicando isso.
- **Instância única:** abrir o MixerX de novo só foca a janela existente (plugin `single-instance`).
- **Atalhos globais** configuráveis na tela de configurações, com detecção de conflito:
  - Mutar/desmutar (o motor envia silêncio para o cabo; som opcional de confirmação no monitor)
  - Push-to-talk (segurar para falar)
  - Bypass geral
  - Próximo preset / preset anterior
- **Iniciar com o Windows** (plugin `autostart`), **minimizado na bandeja**, restaurando dispositivos e preset.
- Sobreposição (*overlay*) opcional pequena mostrando "MUTADO" no canto da tela (janela sem borda, sempre no topo, clicável através).
- Tudo salvo na `ConfiguracaoApp` (tópico 13).

**Critérios de aceite:**
- Reiniciar o PC: o MixerX sobe sozinho na bandeja e o mic já sai tratado no Discord.
- Com um jogo em tela cheia, o atalho de mute funciona e a bandeja e o overlay refletem o estado.
- Fechar a janela não interrompe o áudio; "Sair" no menu encerra tudo de forma limpa (streams fechados, configuração salva).
- Abrir o executável de novo só foca a janela.

**Arquivos previstos:** `app/src/{bandeja.rs, atalhos.rs, overlay.rs}`, `app/capabilities/default.json`, `web/src/features/configuracoes/`, `docs/stack/APP_TAURI.md`.

**Depende de:** 13, 14.

---

### Tópico 20 — Release: CI, instalador e primeiro uso

**O que existe hoje:** o `make check` passa localmente; não há CI, instalador, versionamento nem fluxo de primeiro uso.

**Por que importa:** é o tópico que transforma o projeto em **produto instalado**. Sem CI, as regras do guia se perdem com o tempo; sem instalador, o app não sai do ambiente de desenvolvimento; sem um primeiro uso guiado, a configuração do VB-Cable e do Discord confunde até quem fez o app.

**O que precisa acontecer:**
- **CI (GitHub Actions)**, rodando em `windows-latest` (porque o áudio e o Tauri dependem do Windows) com cache do cargo:
  1. `cargo fmt --check`
  2. `cargo clippy --workspace --all-targets -- -D warnings`
  3. `cargo nextest run --workspace` + `cargo test --doc`
  4. `cargo deny check` (criar `deny.toml`: licenças permitidas, advisories, duplicados)
  5. Bindings atualizados (`make bindings` e `git diff --exit-code`)
  6. `tsc --noEmit` + Biome
  7. Benchmarks na branch principal, guardando o histórico
  8. `cargo tauri build` gerando o instalador como artefato
- **Instalador** (NSIS do Tauri): ícone, nome "MixerX", modelo do DeepFilterNet incluído como resource, atalho no menu Iniciar, desinstalador limpo (pergunta se apaga os presets).
- **Versionamento:** versão única do workspace (SemVer), `CHANGELOG.md`, tag `v1.0.0` gera release no GitHub com o instalador anexado.
- **Primeiro uso** (`features/boas-vindas/`), mostrado uma vez:
  1. Verifica o VB-Cable; se faltar, explica e leva ao download oficial
  2. Escolher o microfone (com medidor ao vivo para confirmar que é o certo)
  3. Escolher um preset de fábrica
  4. Gravação A/B de 10 s para ouvir a diferença
  5. Instrução final com o passo a passo do Discord: *Configurações → Voz e vídeo → Dispositivo de entrada: CABLE Output* e desligar a supressão de ruído e o ganho automático do próprio Discord (para não processar duas vezes)
- **Teste de ponta a ponta manual** documentado (`docs/ops/TESTE_MANUAL.md`): instalar do zero numa máquina sem nada, configurar, usar 1 h numa call, desconectar o mic, hibernar, reiniciar.
- **Docs finais:** `README.md` com instalação e uso, `PROGRESSO_ROADMAP_1.md` com os 20 tópicos detalhados, `docs/` revisado.

**Critérios de aceite:**
- Todo push roda o CI, e o merge só acontece com tudo verde.
- O instalador gerado pelo CI instala e roda num Windows limpo (só com o VB-Cable).
- Uma pessoa que nunca viu o app instala, segue o primeiro uso e está falando no Discord com a voz tratada em menos de 5 minutos.
- Uma hora de call sem estalo, sem crash e com CPU média abaixo de 5%.
- Release `v1.0.0` publicada.

**Arquivos previstos:** `.github/workflows/ci.yml`, `deny.toml`, `app/tauri.conf.json` (bundle), `CHANGELOG.md`, `web/src/features/boas-vindas/`, `docs/ops/{CI.md, BUILD_E_INSTALADOR.md, TESTE_MANUAL.md}`, `README.md`.

**Depende de:** todos.

---

## Fora deste lote (próximo roadmap)

Ficam para o lote 21–40, porque não são necessários para o app estar completo e em uso:

- Assistente de calibração automática (mede o ruído do ambiente e sugere gate, ganho e EQ)
- Troca automática de preset pelo app em foco (OBS aberto → preset "Live")
- Plugins VST3 na cadeia
- Efeitos de voz (pitch, robô, reverb) e soundboard
- Segunda saída virtual (uma limpa para o Discord, outra com efeitos para a live)
- Integração com o CirqueiraX (presets na conta, status no dashboard)
- Controle por Stream Deck / MIDI