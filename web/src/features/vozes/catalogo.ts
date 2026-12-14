import {
  Baby,
  Bath,
  Bot,
  Building2,
  Flame,
  Ghost,
  type LucideIcon,
  Megaphone,
  MicOff,
  Mountain,
  Orbit,
  Phone,
  Radio,
  Rat,
  Skull,
  Volume2,
  Waves,
} from 'lucide-react'
import type { VozEscolhida } from './api'

export type InfoVoz = {
  voz: VozEscolhida
  nome: string
  descricao: string
  icone: LucideIcon
}

export type GrupoVozes = { titulo: string; vozes: InfoVoz[] }

export const SEM_VOZ: InfoVoz = {
  voz: 'nenhuma',
  nome: 'Voz normal',
  descricao: 'Sem efeito: a sua voz tratada pelo perfil, do jeito que ela é.',
  icone: MicOff,
}

/** As 16 vozes, nos grupos da página. */
export const GRUPOS_VOZES: GrupoVozes[] = [
  {
    titulo: 'Mudar o tom',
    vozes: [
      {
        voz: 'esquilo',
        nome: 'Esquilo',
        descricao: 'Bem aguda e rápida, de desenho animado.',
        icone: Rat,
      },
      { voz: 'crianca', nome: 'Criança', descricao: 'Mais aguda e leve.', icone: Baby },
      {
        voz: 'grave',
        nome: 'Grave',
        descricao: 'Mais grave e encorpada, de locutor.',
        icone: Volume2,
      },
      {
        voz: 'gigante',
        nome: 'Gigante',
        descricao: 'Muito grave, com um pouco de eco.',
        icone: Mountain,
      },
    ],
  },
  {
    titulo: 'Personagens',
    vozes: [
      { voz: 'robo', nome: 'Robô', descricao: 'Metálica e chiada, de máquina.', icone: Bot },
      {
        voz: 'alienigena',
        nome: 'Alienígena',
        descricao: 'Aguda, ondulando, com um zumbido estranho.',
        icone: Orbit,
      },
      {
        voz: 'demonio',
        nome: 'Demônio',
        descricao: 'Muito grave, rasgada e com eco de catedral.',
        icone: Flame,
      },
      {
        voz: 'fantasma',
        nome: 'Fantasma',
        descricao: 'Distante, tremida e cheia de eco.',
        icone: Ghost,
      },
      { voz: 'monstro', nome: 'Monstro', descricao: 'Grave, rasgada e rosnando.', icone: Skull },
    ],
  },
  {
    titulo: 'Lugares',
    vozes: [
      {
        voz: 'caverna',
        nome: 'Caverna',
        descricao: 'Eco que volta várias vezes.',
        icone: Mountain,
      },
      {
        voz: 'estadio',
        nome: 'Estádio',
        descricao: 'Sala enorme, como num ginásio.',
        icone: Building2,
      },
      { voz: 'banheiro', nome: 'Banheiro', descricao: 'Sala pequena e azulejada.', icone: Bath },
      {
        voz: 'debaixo_dagua',
        nome: 'Debaixo d’água',
        descricao: 'Abafada e ondulando.',
        icone: Waves,
      },
    ],
  },
  {
    titulo: 'Aparelhos',
    vozes: [
      {
        voz: 'radio',
        nome: 'Rádio antigo',
        descricao: 'Rádio AM chiado, sem graves.',
        icone: Radio,
      },
      {
        voz: 'telefone',
        nome: 'Telefone',
        descricao: 'Ligação telefônica, fina e granulada.',
        icone: Phone,
      },
      {
        voz: 'megafone',
        nome: 'Megafone',
        descricao: 'Estridente e distorcida.',
        icone: Megaphone,
      },
    ],
  },
]

const TODAS = [SEM_VOZ, ...GRUPOS_VOZES.flatMap((grupo) => grupo.vozes)]

export function infoVoz(voz: VozEscolhida | undefined): InfoVoz {
  return TODAS.find((item) => item.voz === voz) ?? SEM_VOZ
}
