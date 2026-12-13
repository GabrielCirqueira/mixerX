# ADR 002 — Deriva de relógio entre microfone e VB-Cable

- **Status:** Aceito
- **Data:** 2026-12-13
- **Tópico:** 4 (Passthrough do microfone para o VB-Cable)

## Contexto

O microfone e a saída (`CABLE Input`) são dois dispositivos com cristais diferentes. Mesmo
anunciando a mesma taxa (48 kHz), eles diferem tipicamente em 20–200 ppm. Ligados por um ring
buffer, a diferença acumula: a 200 ppm são ~10 amostras por segundo, e em poucos minutos o ring
esvazia (estalo de underrun) ou enche (atraso crescente e overrun). Além disso, o microfone pode
rodar a 44,1 kHz enquanto o motor trabalha a 48 kHz fixos (exigência do DeepFilterNet).

## Decisão

1. **Reamostragem de razão variável na saída** (`motor::reamostragem::Reamostrador`), por
   interpolação cúbica de Hermite (Catmull-Rom), implementada no próprio projeto (~30 linhas):
   - Sem dependência nova (`rubato` exigiria blocos de tamanho fixo e uma API de razão relativa
     que complica o laço do callback).
   - A razão pode mudar a cada amostra sem alocar e sem estado extra.
   - O mesmo tipo faz a conversão fixa 44,1 → 48 kHz na entrada.
   - Custo: leve atenuação de agudos perto de Nyquist (irrelevante para voz, cujo conteúdo útil
     fica abaixo de ~12 kHz) e 2 amostras de atraso.
   - Descartar ou duplicar amostras no silêncio foi rejeitado: depende de detectar silêncio, e
     numa voz contínua (música, risada longa) a correção atrasaria até o ring estourar.
2. **Controle PI sobre a folga mínima.** A cada callback de saída mede-se a *folga* (nível do
   ring menos o que este callback vai consumir). A cada janela de 50 callbacks (~0,5 s), o
   controle compara a **menor** folga da janela com a margem de segurança:
   `correção_ppm = 2·erro + Σ 0,05·erro`, limitada a ±1000 ppm (0,1 %, ≈ 1,7 cent, inaudível).
   - Controlar o mínimo, e não a média, mantém a menor latência segura qualquer que seja o padrão
     de rajadas da entrada (a 44,1 kHz o acumulador entrega blocos de 480 em ritmo irregular).
   - O termo integral zera o erro de regime causado pela deriva constante.
3. **Margem de um bloco inteiro + 2,5 ms (600 amostras).** Os relógios escorregam um em relação
   ao outro, e a cada período de batimento (≈ 50 s a 200 ppm) a ordem dos callbacks se inverte.
   Nesse instante o nível visto pela saída cai de uma vez um bloco inteiro (480 amostras). Uma
   margem menor que um bloco gerou underruns periódicos na simulação.
4. **Underrun:** silêncio (nunca lixo), contador incrementado e volta ao pré-enchimento.
   **Overrun:** o bloco inteiro é descartado e contado (nunca meio bloco).

## Verificação

Testes em `crates/motor/tests/ponte_simulada.rs` simulam os dois relógios de forma independente
por **10 minutos** em quatro cenários (48/48 kHz e 44,1/48 kHz, com deriva relativa positiva e
negativa de até 250 ppm): zero underrun e zero overrun depois do aquecimento, nível do ring
limitado e latência estimada abaixo de 50 ms. Um seno de 1 kHz atravessa a ponte sem salto entre
amostras acima da derivada máxima do seno (sem estalo), com pico preservado e frequência correta.

## Consequências

- **Latência:** buffer do driver de entrada (~10 ms) + ring (~22–25 ms) + buffer do driver de saída
  (~10 ms) ≈ **40–45 ms** no modo compartilhado do WASAPI com buffers de 10 ms. A meta de 30 ms do
  roadmap não é atingível nessa configuração: o piso teórico é um buffer de cada lado mais um
  bloco de folga (~30 ms) e a margem de agendamento soma o resto. Caminhos para reduzir (fora do
  lote 1): buffers menores (`BufferSize::Fixed`), modo exclusivo do WASAPI e bloco interno menor.
- A latência real precisa ser confirmada no PC com o exemplo `passthrough`.
