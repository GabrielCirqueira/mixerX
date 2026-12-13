# Fixtures de áudio para testes

Arquivos `.wav` mono usados pelos testes de cadeia completa (a partir do tópico 9).
O formato esperado é PCM 16 ou 32 bits, ou float 32 bits, a 48 kHz.
Leitura e escrita nos testes: `dsp::testes::{ler_wav, escrever_wav}` (crate `hound`).

| Arquivo | Conteúdo | Uso |
| :--- | :--- | :--- |
| `voz_limpa.wav` | Voz sem ruído de fundo | Conferir que a voz não é degradada |
| `voz_com_ruido.wav` | Voz com ruído de ventilador | Medir a redução de ruído da supressão por IA |
| `voz_com_teclado.wav` | Voz com cliques de teclado | Gate e supressão de transientes |

> [!NOTE]
> Os arquivos de voz ainda não foram gravados. Grave 10 a 20 segundos de cada situação com o seu microfone
> (silêncio de 2 s no início e no fim, para medir o ruído de fundo) e salve aqui com os nomes da tabela.
> Os testes que dependem deles devem ignorar o caso se o arquivo não existir, avisando no resultado.

Enquanto `voz_com_ruido.wav` não existe, a supressão de ruído é testada com
`dsp::testes::voz_sintetica` (síntese de formantes com entonação e F1–F5), que o DeepFilterNet3
trata como voz (perde 1,9 dB com força 30 dB).

Os testes de DSP puro (filtros, gate, compressor) não usam arquivos: geram sinais com
`dsp::testes::{seno, ruido_branco, varredura}`, de forma determinística.
