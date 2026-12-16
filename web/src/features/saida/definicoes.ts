import type { Unidade } from '../../shared/utils/unidades'
import type { EfeitosSaida } from './api'

export type CampoSaida = keyof EfeitosSaida

export interface DefParametroSaida {
  chave: string
  rotulo: string
  minimo: number
  maximo: number
  passo: number
  unidade: Unidade
  dica: string
  casas?: number
  logaritmica?: boolean
  comum?: boolean
}

export interface DefDiscretoSaida {
  chave: string
  rotulo: string
  dica: string
  opcoes: ReadonlyArray<{ valor: string | boolean; texto: string }>
  comum?: boolean
}

export interface DefCartaoSaida {
  campo: CampoSaida
  titulo: string
  descricao: string
  ajuda: string
  alternavel: boolean
  parametros: ReadonlyArray<DefParametroSaida>
  discretos?: ReadonlyArray<DefDiscretoSaida>
}

export const CARTOES_SAIDA: ReadonlyArray<DefCartaoSaida> = [
  {
    campo: 'volume_extra',
    titulo: 'Amplificador (volume extra)',
    descricao: 'Sobe o volume antes dos efeitos, além do que o Windows ou o Linux deixam.',
    ajuda:
      'Soma ganho ao som do sistema antes de qualquer efeito. +6 dB dobra a força aparente; +12 dB é bem alto; passar de +20 dB só com o limitador ligado, senão distorce.',
    alternavel: false,
    parametros: [
      {
        chave: 'ganho_db',
        rotulo: 'Ganho',
        minimo: -24,
        maximo: 36,
        passo: 0.5,
        unidade: 'dB',
        comum: true,
        dica: 'Quanto volume somar. 0 dB não muda nada. Valores altos pedem o limitador ligado para proteger seus ouvidos.',
      },
    ],
  },
  {
    campo: 'graves',
    titulo: 'Reforço de graves (bass boost)',
    descricao:
      'Mais peso e pancada: prateleira de graves mais harmônicos que o fone consegue tocar.',
    ajuda:
      'A prateleira sobe todos os graves abaixo da frequência escolhida. A “pegada” cria harmônicos que fazem o grave ser percebido mesmo em fones pequenos, sem estourar o driver.',
    alternavel: true,
    parametros: [
      {
        chave: 'ganho_db',
        rotulo: 'Quantidade de grave',
        minimo: -12,
        maximo: 18,
        passo: 0.5,
        unidade: 'dB',
        comum: true,
        dica: 'Quanto subir (ou baixar) os graves. +6 a +10 dB dá bastante peso; passe disso com cuidado.',
      },
      {
        chave: 'pegada_pct',
        rotulo: 'Impacto (punch)',
        minimo: 0,
        maximo: 100,
        passo: 1,
        unidade: '%',
        casas: 0,
        comum: true,
        dica: 'Gera harmônicos do grave para ele “bater” mais forte e aparecer até em fones fracos.',
      },
      {
        chave: 'frequencia_hz',
        rotulo: 'Frequência dos graves',
        minimo: 40,
        maximo: 160,
        passo: 1,
        unidade: 'Hz',
        logaritmica: true,
        dica: 'Até onde vai a faixa de graves. 60 a 90 Hz é o “bumbo”; 120 Hz já invade o corpo das vozes.',
      },
    ],
    discretos: [
      {
        chave: 'corte_sub_grave',
        rotulo: 'Sub-grave (abaixo de 25 Hz)',
        dica: 'Corta o que fica abaixo de 25 Hz: ninguém ouve, mas gasta energia do fone e faz o som “tremer”.',
        opcoes: [
          { valor: true, texto: 'Cortar' },
          { valor: false, texto: 'Deixar passar' },
        ],
      },
    ],
  },
  {
    campo: 'agudos',
    titulo: 'Agudos (treble)',
    descricao: 'Brilho e detalhe: passos, vozes e efeitos finos ficam mais nítidos.',
    ajuda:
      'Prateleira de agudos. Subir deixa o som mais aberto e detalhado; em excesso cansa e realça chiado.',
    alternavel: true,
    parametros: [
      {
        chave: 'ganho_db',
        rotulo: 'Quantidade de agudo',
        minimo: -12,
        maximo: 15,
        passo: 0.5,
        unidade: 'dB',
        comum: true,
        dica: 'Quanto subir (ou baixar) os agudos. +3 a +5 dB já dá clareza sem cansar.',
      },
      {
        chave: 'frequencia_hz',
        rotulo: 'Frequência dos agudos',
        minimo: 2000,
        maximo: 16000,
        passo: 50,
        unidade: 'Hz',
        logaritmica: true,
        dica: 'A partir de onde o brilho começa. 4 kHz realça passos e vozes; 8 kHz ou mais dá “ar”.',
      },
    ],
  },
  {
    campo: 'eq',
    titulo: 'Equalizador (10 bandas)',
    descricao: 'Controle fino de cada região do som, dos 31 Hz aos 16 kHz.',
    ajuda:
      'Cada barra mexe em uma faixa: 31 a 125 Hz são os graves, 250 a 1 kHz o corpo, 2 a 4 kHz a presença e 8 a 16 kHz o brilho. No modo avançado dá para trocar tipo, frequência e largura de cada banda.',
    alternavel: true,
    parametros: [],
  },
  {
    campo: 'compressor',
    titulo: 'Compressor',
    descricao: 'Aproxima o baixinho do altinho: explosões não machucam e os sussurros aparecem.',
    ajuda:
      'Reduz a diferença entre sons fracos e fortes, nos dois canais ao mesmo tempo para não deslocar a imagem estéreo. Bom para filmes, jogos e para ouvir baixo sem perder detalhe.',
    alternavel: true,
    parametros: [
      {
        chave: 'limiar_db',
        rotulo: 'Limite (threshold)',
        minimo: -60,
        maximo: 0,
        passo: 0.5,
        unidade: 'dB',
        comum: true,
        dica: 'A partir de que volume o compressor age. Mais baixo = age em mais coisas.',
      },
      {
        chave: 'compensacao_db',
        rotulo: 'Ganho de compensação',
        minimo: -12,
        maximo: 24,
        passo: 0.5,
        unidade: 'dB',
        comum: true,
        dica: 'Devolve o volume que a compressão tirou.',
      },
      {
        chave: 'razao',
        rotulo: 'Força (ratio)',
        minimo: 1,
        maximo: 20,
        passo: 0.1,
        unidade: ':1',
        logaritmica: true,
        dica: 'Quão forte é a compressão. 2:1 é suave, 4:1 firme, 10:1 ou mais já é limitação.',
      },
      {
        chave: 'ataque_ms',
        rotulo: 'Ataque (attack)',
        minimo: 0.1,
        maximo: 100,
        passo: 0.1,
        unidade: 'ms',
        logaritmica: true,
        dica: 'Rapidez para agir. Lento deixa a pancada inicial passar (mais vida); rápido achata tudo.',
      },
      {
        chave: 'release_ms',
        rotulo: 'Recuperação (release)',
        minimo: 10,
        maximo: 1000,
        passo: 1,
        unidade: 'ms',
        logaritmica: true,
        dica: 'Rapidez para soltar. Muito curto “bombeia”; 100 a 250 ms é natural.',
      },
    ],
  },
  {
    campo: 'estourado',
    titulo: 'Saturação (distorção)',
    descricao: 'Satura o som de propósito: mais volume percebido, mais agressividade.',
    ajuda:
      'Empurra o som contra um teto e arredonda (Quente) ou corta (Agressivo) as pontas. Deixa tudo parecer muito mais alto, com distorção de propósito. Comece com pouco drive.',
    alternavel: true,
    parametros: [
      {
        chave: 'drive_db',
        rotulo: 'Intensidade (drive)',
        minimo: 0,
        maximo: 36,
        passo: 0.5,
        unidade: 'dB',
        comum: true,
        dica: 'Quanto o som é empurrado contra o teto. 6 a 12 dB é “quente”; acima de 20 dB é estourado de verdade.',
      },
      {
        chave: 'mistura_pct',
        rotulo: 'Mistura',
        minimo: 0,
        maximo: 100,
        passo: 1,
        unidade: '%',
        casas: 0,
        dica: 'Quanto do som estourado entra junto do original. 100 % é só estourado.',
      },
      {
        chave: 'teto_db',
        rotulo: 'Teto',
        minimo: -24,
        maximo: 0,
        passo: 0.5,
        unidade: 'dB',
        dica: 'Nível máximo depois da saturação.',
      },
    ],
    discretos: [
      {
        chave: 'modo',
        rotulo: 'Tipo de saturação',
        comum: true,
        dica: 'Quente arredonda as pontas (som de válvula); Agressivo corta mais seco (som de pedal).',
        opcoes: [
          { valor: 'quente', texto: 'Quente' },
          { valor: 'agressivo', texto: 'Agressivo' },
        ],
      },
    ],
  },
  {
    campo: 'espacial',
    titulo: 'Estéreo',
    descricao: 'Abre ou fecha o palco sonoro e acerta o equilíbrio esquerda × direita.',
    ajuda:
      'A largura mexe na diferença entre os canais: 0 % vira mono, 100 % é o original e 200 % abre bastante o palco. O balanço desloca tudo para um lado.',
    alternavel: true,
    parametros: [
      {
        chave: 'largura_pct',
        rotulo: 'Largura do estéreo',
        minimo: 0,
        maximo: 200,
        passo: 1,
        unidade: '%',
        casas: 0,
        comum: true,
        dica: '100 % é o som original. Acima disso o som “sai” mais dos lados; abaixo, fecha para o centro.',
      },
      {
        chave: 'balanco_pct',
        rotulo: 'Balanço (E ← → D)',
        minimo: -100,
        maximo: 100,
        passo: 1,
        unidade: '%',
        casas: 0,
        dica: 'Negativo favorece o lado esquerdo; positivo, o direito. Útil se um ouvido escuta menos.',
      },
    ],
  },
  {
    campo: 'volume_mestre',
    titulo: 'Volume geral',
    descricao: 'O volume final, depois de todos os efeitos e antes do limitador.',
    ajuda:
      'Controle de volume do mixer inteiro. Abaixe aqui para compensar o que os efeitos somaram.',
    alternavel: false,
    parametros: [
      {
        chave: 'ganho_db',
        rotulo: 'Volume geral',
        minimo: -60,
        maximo: 24,
        passo: 0.5,
        unidade: 'dB',
        comum: true,
        dica: '0 dB mantém o volume que chega ao limitador. Negativo abaixa tudo.',
      },
    ],
  },
  {
    campo: 'limiter',
    titulo: 'Limitador (proteção dos ouvidos)',
    descricao: 'Última barreira: nada passa do teto, por mais alto que fique.',
    ajuda:
      'Segura os picos no teto escolhido para proteger os fones e os ouvidos. Deixe ligado, principalmente com volume extra ou estourado.',
    alternavel: true,
    parametros: [
      {
        chave: 'teto_db',
        rotulo: 'Teto',
        minimo: -24,
        maximo: 0,
        passo: 0.5,
        unidade: 'dB',
        comum: true,
        dica: 'O som nunca passa deste nível. −0,5 dB é o normal; mais baixo é mais seguro.',
      },
      {
        chave: 'release_ms',
        rotulo: 'Recuperação (release)',
        minimo: 5,
        maximo: 500,
        passo: 1,
        unidade: 'ms',
        logaritmica: true,
        dica: 'Rapidez com que o volume volta depois de um pico.',
      },
    ],
  },
]

export const DESCRICAO_PERFIS: Readonly<Record<string, string>> = {
  '10000000-0000-4000-8000-000000000001': 'Som original, sem efeito, só com a proteção ligada.',
  '10000000-0000-4000-8000-000000000002': 'Mais peso nos graves, sem exagero.',
  '10000000-0000-4000-8000-000000000003':
    'Graves e impacto no máximo, com compressor para segurar.',
  '10000000-0000-4000-8000-000000000004': 'Palco aberto, graves cheios e brilho suave.',
  '10000000-0000-4000-8000-000000000005':
    'Realça passos, recarga e vozes; tira o grave que mascara.',
  '10000000-0000-4000-8000-000000000006': 'Diálogos claros e explosões controladas.',
  '10000000-0000-4000-8000-000000000007': '+12 dB de volume com limitador ligado.',
  '10000000-0000-4000-8000-000000000008':
    '+22 dB: para vídeos muito baixos. Cuidado com os ouvidos.',
  '10000000-0000-4000-8000-000000000009': 'Saturação suave que aumenta o volume percebido.',
  '10000000-0000-4000-8000-000000000010': 'Distorcido de propósito, agressivo e muito alto.',
  '10000000-0000-4000-8000-000000000011': 'Graves largos e cheios, como o Bass Booster do Spotify.',
  '10000000-0000-4000-8000-000000000012':
    'Guitarras e bateria à frente: graves e agudos em destaque.',
  '10000000-0000-4000-8000-000000000013': 'Voz clara e na frente; corta o grave que embola a fala.',
  '10000000-0000-4000-8000-000000000014': 'Grave profundo, brilho alto e palco largo para festa.',
}
