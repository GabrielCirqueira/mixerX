import type { CampoEfeito } from './definicoes'

/**
 * Explicação de cada controle, em linguagem simples, mostrada ao passar o mouse.
 * Chave: `campo.chave` do efeito.
 */
const AJUDAS: Record<string, string> = {
  'ganho_entrada.ganho_db':
    'Aumenta ou diminui o volume do microfone antes de qualquer efeito. Fale normal: a barra deve ficar no verde. Se o medidor fica vermelho o tempo todo, abaixe aqui (ou no Windows).',
  'passa_alta.frequencia_hz':
    'Tudo abaixo desta frequência é cortado. 80 Hz tira ronco, vento e batida na mesa sem afinar a voz. Voz grave: 60 Hz. Mais alto que 120 Hz deixa a voz fina.',
  'passa_alta.inclinacao_db_por_oitava':
    'O quanto o corte é abrupto. 12 dB é suave e natural; 24 dB corta mais forte o que fica abaixo do corte.',
  'notch.rede_hz':
    'Frequência da energia elétrica do seu país. No Brasil é 60 Hz. Serve para tirar o zumbido "hummm" de cabo mal aterrado.',
  'notch.harmonicos':
    'Quantas repetições do zumbido (60, 120, 180 Hz...) também são removidas. Aumente só se o zumbido continuar.',
  'supressao_ruido.forca_db':
    'Quanto a IA abaixa o barulho de fundo. 25 dB é sutil, 45 dB limpa bem teclado e ventilador, 100 remove tudo que não é voz (pode deixar a voz levemente metálica).',
  'supressao_ruido.pos_filtro':
    'Uma limpeza extra depois da IA, que tira restos de ruído entre as palavras. Deixe ligado se ainda ouvir chiado; desligue se a voz ficar "abafada".',
  'gate.limiar_db':
    'Volume a partir do qual o som passa. Abaixo dele (respiração, teclado) o microfone é fechado. Se o começo das palavras some, abaixe este valor.',
  'gate.atenuacao_db':
    'Quanto o som é abaixado quando o gate fecha. −80 dB é silêncio total; −15 dB só abaixa o fundo e soa mais natural.',
  'gate.ataque_ms':
    'Rapidez para abrir quando você começa a falar. Valores baixos (1 a 5 ms) não comem o início das palavras.',
  'gate.hold_ms':
    'Tempo que o gate fica aberto depois que você para de falar. Aumente se o fim das palavras ou as pausas curtas estiverem sendo cortados (dá aqueles "cortinhos").',
  'gate.release_ms':
    'Rapidez para fechar depois do hold. Valores maiores (150 a 300 ms) fecham suave, sem cortes bruscos.',
  'gate.lookahead_ms':
    'O gate "enxerga" alguns milissegundos à frente para abrir antes da palavra começar. Ajuda a não cortar consoantes como "p" e "t".',
  'de_esser.limiar_db':
    'A partir de que volume os "s" e "x" chiados são abaixados. Mais baixo = age mais vezes.',
  'de_esser.frequencia_hz':
    'Onde fica o chiado da sua voz. Vozes masculinas: 5 a 6 kHz; femininas: 6 a 8 kHz.',
  'de_esser.reducao_maxima_db':
    'O máximo que o chiado pode ser abaixado. 6 a 8 dB resolve sem deixar a voz com "língua presa".',
  'compressor.limiar_db':
    'A partir deste volume o compressor começa a segurar a voz. Mais baixo = age em mais partes da fala.',
  'compressor.razao':
    'Força da compressão. 2:1 é leve e natural; 4:1 deixa a voz bem uniforme; acima de 6:1 soa "esmagada".',
  'compressor.joelho_db':
    'Suaviza a entrada da compressão perto do limiar. Valores maiores soam mais naturais.',
  'compressor.ataque_ms':
    'Rapidez para segurar um pico. Rápido (1 a 5 ms) controla gritos; mais lento deixa a voz com mais "punch".',
  'compressor.release_ms':
    'Rapidez para soltar depois do pico. Muito rápido dá efeito de "bombeamento"; 100 a 250 ms é natural.',
  'compressor.ganho_compensacao_db':
    'Devolve o volume que a compressão tirou. Só vale com a compensação automática desligada.',
  'compressor.compensacao_automatica':
    'Ajusta sozinho o volume depois da compressão, para a voz não ficar mais baixa.',
  'compressor.deteccao':
    'Pico reage a cada som instantâneo (segura melhor gritos); RMS reage ao volume médio (soa mais natural).',
  'ganho_saida.ganho_db':
    'Volume final que vai para o Discord. Ajuste se as pessoas disserem que você está baixo ou alto.',
  'limiter.teto_db':
    'Volume máximo absoluto: nada passa disso, então nunca estoura no Discord. −1 dB é o recomendado.',
  'limiter.release_ms':
    'Rapidez com que o limiter solta depois de segurar um pico. 50 a 100 ms é natural.',
  'eq.ganho_db': 'Quanto esta faixa de frequência é aumentada (+) ou abaixada (−).',
  'eq.frequencia_hz':
    'Centro da faixa. Graves: 80–250 Hz (corpo), médios: 300–1.000 Hz (abafado/nasal), 2–5 kHz (clareza), acima de 8 kHz (brilho).',
  'eq.q':
    'Largura da faixa. Q baixo (0,7) mexe numa região larga e soa natural; Q alto (4+) mexe só num ponto específico.',
  'eq.tipo':
    'Sino mexe só numa faixa; prateleira (shelf) mexe em tudo acima ou abaixo; passa-alta/baixa cortam de vez.',
}

/** Explicação de um controle, se houver. */
export function ajudaDe(campo: CampoEfeito | 'eq', chave: string): string | undefined {
  return AJUDAS[`${campo}.${chave}`]
}
