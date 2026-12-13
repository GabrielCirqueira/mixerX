# ADR 003 — Integração do DeepFilterNet3

- **Status:** Aceito
- **Data:** 2026-12-13
- **Tópico:** 9 (Supressão de ruído com DeepFilterNet)

## Contexto

A supressão de ruído é o motivo do MixerX existir. O DeepFilterNet3 é o melhor modelo aberto para
voz em tempo real a 48 kHz, e o projeto oficial traz um runtime em Rust (`libDF`, crate
`deep_filter`) com inferência pelo `tract` (Rust puro, sem ONNX Runtime nem GPU). A última versão
no crates.io (0.2.5, de 2022) não tem o runtime `tract`; a versão atual só existe no Git.

## Decisão

1. **Runtime oficial por Git com tag fixa:** `deep_filter` de
   `https://github.com/Rikorose/DeepFilterNet`, tag `v0.5.6`, `default-features = false`,
   feature `tract`. Licença MIT/Apache-2.0, a mesma do projeto. O fork mantido `deep-filter-rt`
   (tract 0.23, modelo embutido) foi avaliado e fica como plano B, se a versão oficial parar de
   compilar.
2. **Modelo versionado e embutido:** `assets/modelos/DeepFilterNet3_onnx.tar.gz` (o arquivo
   oficial da mesma tag, SHA-256 `c94d91f7…3616`) entra no executável com `include_bytes!`. Nada é
   baixado nem lido do disco em execução, e o instalador não precisa de um recurso separado.
3. **Thread dedicada de inferência.** A inferência do `libDF` aloca a cada quadro (clona tensores,
   `to_owned`, `tvec!` do tract) e pode logar, então não pode rodar no callback de áudio:
   - O callback acumula quadros de 480 amostras, numera e entrega cada um à thread `mixerx-ia` por
     uma fila `rtrb` de quadros (`Copy`, sem alocar), e a acorda com `Thread::unpark`.
   - A thread (prioridade alta quando o sistema permite) roda o modelo e devolve o quadro numerado
     por outra fila.
   - O callback usa o resultado do **quadro anterior**: um quadro de atraso extra (10 ms),
     declarado na latência.
   - Se o resultado não chegou a tempo, o callback entrega a entrada crua atrasada exatamente o
     mesmo tanto (sem salto no tempo) e conta `quadros_ia_atrasados`. Resultados velhos são
     descartados pela numeração, então o alinhamento nunca se perde.
4. **Força 0 dB tratada no wrapper:** o `libDF` devolve a entrada **sem atraso** quando o limite de
   atenuação é 0 dB, o que quebraria o alinhamento. O wrapper usa no mínimo 0,01 dB (inaudível) e
   mantém o atraso.

## Medições (Linux/WSL, release)

| Medida | Valor |
| :--- | :--- |
| Inferência por quadro de 10 ms | **0,77 ms** (meta: < 3 ms) |
| Carga do modelo | ~0,33 s (uma vez, ao iniciar) |
| Latência do modelo | 1 440 amostras = **30 ms** (janela de 20 ms − salto de 10 ms + 2 quadros de *lookahead*) |
| Latência do efeito | 1 920 amostras = **40 ms** (+1 quadro da troca com a thread) |
| Ruído de ventilador (−40 dBFS), força 30 dB | caiu **30 dB** (−40,1 → −70,1 dBFS) |
| Voz (sintética, quadros com voz), força 30 dB | perdeu **1,9 dB** (−20,0 → −21,9 dBFS) |

## Consequências

- **Latência total acima da meta de 50 ms.** Ponte (~40–45 ms, ADR 002) + IA (40 ms) + limiter
  (1,5 ms) ≈ **85 ms**. Para voz no Discord (que já soma 100 ms ou mais de rede e *jitter
  buffer*) é aceitável, mas fica registrado. Caminhos para reduzir, em ordem de ganho:
  1. Modelo `DeepFilterNet3_ll` (sem *lookahead*: −20 ms), mais pesado em CPU.
  2. Processar no mesmo callback com prazo (esperar a IA até ~3 ms antes de cair no cru): −10 ms,
     ao custo de mais quadros crus em CPUs lentas.
  3. Reduzir a margem da ponte (ADR 002) depois de medir os buffers reais do WASAPI.
- O `tract-linalg` monta assembly com o `ml64` do MSVC no Windows. Por isso o `make check` no
  WSL confere no target Windows só os crates com código `cfg(windows)` (`dispositivos`, `presets`);
  `dsp` e `motor` compilam no Windows nativo e na CI.
- O teste de voz usa uma voz sintética (formantes) porque o repositório ainda não tem gravação;
  `assets/testes/voz_com_ruido.wav`, quando gravado, é testado automaticamente.
