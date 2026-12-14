import type { CampoReducao } from '../../shared/components/audio'
import type { Unidade } from '../../shared/utils/unidades'
import type { EfeitosPreset } from './api'

export type CampoEfeito = keyof EfeitosPreset

/** Parâmetro contínuo (knob ou fader). */
export interface DefParametro {
  chave: string
  rotulo: string
  minimo: number
  maximo: number
  passo: number
  unidade: Unidade
  casas?: number
  logaritmica?: boolean
  /** Aparece no modo simples. */
  simples?: boolean
  /** Desenha como fader horizontal em vez de knob. */
  fader?: boolean
  /** Desabilita conforme o resto da configuração (ex.: ganho manual com compensação automática). */
  desabilitadoSe?: (config: Record<string, unknown>) => boolean
}

/** Parâmetro discreto (botões segmentados). */
export interface DefDiscreto {
  chave: string
  rotulo: string
  opcoes: ReadonlyArray<{ valor: string | number | boolean; texto: string }>
  simples?: boolean
}

export interface DefEfeito {
  campo: CampoEfeito
  titulo: string
  descricao: string
  /** Explicação em linguagem simples (botão ?). */
  ajuda: string
  /** Tem interruptor (ganhos e limiter estão sempre ligados). */
  alternavel: boolean
  reducao?: CampoReducao
  parametros: ReadonlyArray<DefParametro>
  discretos?: ReadonlyArray<DefDiscreto>
}

/** A cadeia, na ordem do áudio. */
export const CADEIA: ReadonlyArray<DefEfeito> = [
  {
    campo: 'ganho_entrada',
    titulo: 'Ganho de entrada',
    descricao: 'Volume do microfone antes de tudo. Ajuste até a fala ficar perto de −18 dB.',
    ajuda:
      'Volume do microfone antes de tudo. Fale normalmente e deixe o medidor IN perto de −18 dB: muito baixo, os efeitos não agem; muito alto, estoura.',
    alternavel: false,
    parametros: [
      {
        chave: 'ganho_db',
        rotulo: 'Ganho',
        minimo: -24,
        maximo: 36,
        passo: 0.5,
        unidade: 'dB',
        simples: true,
        fader: true,
      },
    ],
  },
  {
    campo: 'passa_alta',
    titulo: 'Passa-alta',
    descricao: 'Corta os graves abaixo do corte: ronco, vento e batidas na mesa.',
    ajuda:
      'Remove sons muito graves que você não precisa: ronco do PC, vento, batida na mesa. 80 Hz serve para quase todo mundo; vozes muito graves podem preferir 60 Hz.',
    alternavel: true,
    parametros: [
      {
        chave: 'frequencia_hz',
        rotulo: 'Corte',
        minimo: 20,
        maximo: 300,
        passo: 1,
        unidade: 'Hz',
        logaritmica: true,
        simples: true,
      },
    ],
    discretos: [
      {
        chave: 'inclinacao_db_por_oitava',
        rotulo: 'Inclinação',
        opcoes: [
          { valor: 12, texto: '12 dB/oit' },
          { valor: 24, texto: '24 dB/oit' },
        ],
      },
    ],
  },
  {
    campo: 'notch',
    titulo: 'Anti-zumbido',
    descricao: 'Remove o zumbido da rede elétrica (50/60 Hz). Ligue só se ouvir o “hum”.',
    ajuda:
      "Remove o 'hummm' constante da rede elétrica que alguns microfones captam. No Brasil é 60 Hz. Deixe desligado se você não ouve esse zumbido.",
    alternavel: true,
    parametros: [],
    discretos: [
      {
        chave: 'rede_hz',
        rotulo: 'Rede elétrica',
        simples: true,
        opcoes: [
          { valor: 60, texto: '60 Hz (Brasil)' },
          { valor: 50, texto: '50 Hz' },
        ],
      },
      {
        chave: 'harmonicos',
        rotulo: 'Harmônicos',
        opcoes: [
          { valor: true, texto: 'Também 2× e 3×' },
          { valor: false, texto: 'Só a rede' },
        ],
      },
    ],
  },
  {
    campo: 'supressao_ruido',
    titulo: 'Supressão de ruído (IA)',
    descricao: 'Rede neural que separa a sua voz de ventilador, teclado, rua e ar-condicionado.',
    ajuda:
      "Uma IA separa sua voz do barulho de fundo. 'Força' é quanto o ruído pode ser reduzido: 30 dB é natural; acima de 50 pode deixar a voz levemente metálica.",
    alternavel: true,
    parametros: [
      {
        chave: 'forca_db',
        rotulo: 'Força',
        minimo: 0,
        maximo: 100,
        passo: 1,
        unidade: 'dB',
        casas: 0,
        simples: true,
      },
    ],
    discretos: [
      {
        chave: 'pos_filtro',
        rotulo: 'Pós-filtro',
        opcoes: [
          { valor: false, texto: 'Natural' },
          { valor: true, texto: 'Mais limpo' },
        ],
      },
    ],
  },
  {
    campo: 'gate',
    titulo: 'Noise gate',
    descricao: 'Silencia o microfone quando você não está falando. Abre acima do limiar.',
    ajuda:
      "Fecha o microfone quando o som fica abaixo do 'Limiar'. Barulho passando entre as frases: suba o limiar. Começo das palavras sumindo: abaixe. 'Fechado' é quanto ele abaixa (−80 = silêncio).",
    alternavel: true,
    reducao: 'reducaoGateDb',
    parametros: [
      {
        chave: 'limiar_db',
        rotulo: 'Limiar',
        minimo: -80,
        maximo: 0,
        passo: 0.5,
        unidade: 'dB',
        simples: true,
      },
      {
        chave: 'atenuacao_db',
        rotulo: 'Fechado',
        minimo: -90,
        maximo: -6,
        passo: 1,
        unidade: 'dB',
        casas: 0,
        simples: true,
      },
      {
        chave: 'ataque_ms',
        rotulo: 'Ataque',
        minimo: 0.1,
        maximo: 50,
        passo: 0.1,
        unidade: 'ms',
        logaritmica: true,
      },
      {
        chave: 'hold_ms',
        rotulo: 'Hold',
        minimo: 0,
        maximo: 500,
        passo: 5,
        unidade: 'ms',
        casas: 0,
      },
      {
        chave: 'release_ms',
        rotulo: 'Release',
        minimo: 5,
        maximo: 1000,
        passo: 1,
        unidade: 'ms',
        casas: 0,
        logaritmica: true,
        simples: true,
      },
      {
        chave: 'lookahead_ms',
        rotulo: 'Antecipação',
        minimo: 0,
        maximo: 3,
        passo: 0.5,
        unidade: 'ms',
      },
    ],
  },
  {
    campo: 'eq',
    titulo: 'Equalizador',
    descricao: 'Molda o timbre em 6 bandas: mais corpo, mais clareza, menos nasal.',
    ajuda:
      'Ajusta o timbre por faixas: graves (corpo), médios (presença) e agudos (brilho). Arraste os pontos no gráfico. Pequenas mudanças (±3 dB) já fazem diferença.',
    alternavel: true,
    parametros: [],
  },
  {
    campo: 'de_esser',
    titulo: 'De-esser',
    descricao: 'Suaviza os “S” e “X” estridentes sem abafar a voz.',
    ajuda:
      "Abaixa só os chiados do 'S' e 'X' quando eles ficam fortes demais. Se os 'S' ainda incomodam, abaixe o limiar.",
    alternavel: true,
    reducao: 'reducaoDeEsserDb',
    parametros: [
      {
        chave: 'limiar_db',
        rotulo: 'Limiar',
        minimo: -60,
        maximo: 0,
        passo: 0.5,
        unidade: 'dB',
        simples: true,
      },
      {
        chave: 'frequencia_hz',
        rotulo: 'Frequência',
        minimo: 4000,
        maximo: 10000,
        passo: 50,
        unidade: 'Hz',
        logaritmica: true,
      },
      {
        chave: 'reducao_maxima_db',
        rotulo: 'Redução máx.',
        minimo: -12,
        maximo: 0,
        passo: 0.5,
        unidade: 'dB',
        simples: true,
      },
    ],
  },
  {
    campo: 'compressor',
    titulo: 'Compressor',
    descricao: 'Aproxima as partes fortes e fracas da fala para um volume constante.',
    ajuda:
      "Diminui a diferença entre fala alta e baixa. 'Limiar' é onde começa a agir; 'Razão' é o quanto aperta (3:1 é natural, 6:1 é forte).",
    alternavel: true,
    reducao: 'reducaoCompressorDb',
    parametros: [
      {
        chave: 'limiar_db',
        rotulo: 'Limiar',
        minimo: -60,
        maximo: 0,
        passo: 0.5,
        unidade: 'dB',
        simples: true,
      },
      {
        chave: 'razao',
        rotulo: 'Razão',
        minimo: 1,
        maximo: 20,
        passo: 0.1,
        unidade: ':1',
        logaritmica: true,
        simples: true,
      },
      { chave: 'joelho_db', rotulo: 'Joelho', minimo: 0, maximo: 12, passo: 0.5, unidade: 'dB' },
      {
        chave: 'ataque_ms',
        rotulo: 'Ataque',
        minimo: 0.1,
        maximo: 100,
        passo: 0.1,
        unidade: 'ms',
        logaritmica: true,
      },
      {
        chave: 'release_ms',
        rotulo: 'Release',
        minimo: 10,
        maximo: 1000,
        passo: 1,
        unidade: 'ms',
        casas: 0,
        logaritmica: true,
      },
      {
        chave: 'ganho_compensacao_db',
        rotulo: 'Compensação',
        minimo: 0,
        maximo: 24,
        passo: 0.5,
        unidade: 'dB',
        desabilitadoSe: (config) => config.compensacao_automatica === true,
      },
    ],
    discretos: [
      {
        chave: 'compensacao_automatica',
        rotulo: 'Compensação',
        simples: true,
        opcoes: [
          { valor: true, texto: 'Automática' },
          { valor: false, texto: 'Manual' },
        ],
      },
      {
        chave: 'deteccao',
        rotulo: 'Detecção',
        opcoes: [
          { valor: 'rms', texto: 'RMS (voz)' },
          { valor: 'pico', texto: 'Pico' },
        ],
      },
    ],
  },
  {
    campo: 'ganho_saida',
    titulo: 'Ganho de saída',
    descricao: 'Volume final enviado ao Discord, depois de todo o tratamento.',
    ajuda:
      'Volume final que chega ao Discord. Pode aumentar sem medo: o limiter logo depois impede que estoure.',
    alternavel: false,
    parametros: [
      {
        chave: 'ganho_db',
        rotulo: 'Ganho',
        minimo: -24,
        maximo: 36,
        passo: 0.5,
        unidade: 'dB',
        simples: true,
        fader: true,
      },
    ],
  },
  {
    campo: 'limiter',
    titulo: 'Limiter de segurança',
    descricao: 'Teto que nunca deixa a saída estourar. Sempre ligado.',
    ajuda:
      "Rede de segurança: nada passa do 'Teto'. Fica sempre ligado para nunca estourar o ouvido de quem te escuta.",
    alternavel: false,
    reducao: 'reducaoLimiterDb',
    parametros: [
      {
        chave: 'teto_db',
        rotulo: 'Teto',
        minimo: -12,
        maximo: 0,
        passo: 0.1,
        unidade: 'dB',
        simples: true,
      },
      {
        chave: 'release_ms',
        rotulo: 'Release',
        minimo: 10,
        maximo: 500,
        passo: 1,
        unidade: 'ms',
        casas: 0,
        logaritmica: true,
      },
    ],
  },
]
