import {
  Baby,
  Bath,
  Biohazard,
  Bot,
  Bug,
  Building2,
  Car,
  Church,
  Cpu,
  Cylinder,
  Disc3,
  Flame,
  Gamepad2,
  Ghost,
  Glasses,
  type LucideIcon,
  Mars,
  Megaphone,
  MicOff,
  MicVocal,
  Mountain,
  MountainSnow,
  Orbit,
  Phone,
  Plane,
  Radio,
  RadioTower,
  Rat,
  Skull,
  Snowflake,
  Sparkles,
  Tornado,
  TrendingUp,
  VenetianMask,
  Venus,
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

export const GRUPOS_VOZES: GrupoVozes[] = [
  {
    titulo: 'Mudar o tom',
    vozes: [
      {
        voz: 'homem',
        nome: 'Homem',
        descricao: 'Mais grave e encorpada, com o peito de uma voz masculina.',
        icone: Mars,
      },
      {
        voz: 'mulher',
        nome: 'Mulher',
        descricao: 'Mais aguda e clara, com o brilho de uma voz feminina.',
        icone: Venus,
      },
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
      {
        voz: 'voz_aguda',
        nome: 'Voz aguda',
        descricao: 'Um pouco mais aguda e clara, sem virar desenho animado.',
        icone: TrendingUp,
      },
      {
        voz: 'locutor',
        nome: 'Locutor',
        descricao: 'Grave, encorpada e brilhante, de rádio FM.',
        icone: MicVocal,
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
      {
        voz: 'zumbi',
        nome: 'Zumbi',
        descricao: 'Grave, abafada e arrastada, gemendo.',
        icone: Biohazard,
      },
      {
        voz: 'velhinho',
        nome: 'Velhinho',
        descricao: 'Voz trêmula e fina, de vovô.',
        icone: Glasses,
      },
      {
        voz: 'ciborgue',
        nome: 'Ciborgue',
        descricao: 'Meio humano, meio máquina, com brilho metálico.',
        icone: Cpu,
      },
      {
        voz: 'vilao_mascarado',
        nome: 'Vilão mascarado',
        descricao: 'Grave e abafada, como quem fala por trás de um capacete.',
        icone: VenetianMask,
      },
      {
        voz: 'anjo',
        nome: 'Anjo',
        descricao: 'Aguda, brilhante e cheia de reverberação celestial.',
        icone: Sparkles,
      },
      {
        voz: 'inseto',
        nome: 'Inseto',
        descricao: 'Minúscula e zumbindo, como uma mosca falando.',
        icone: Bug,
      },
      {
        voz: 'com_frio',
        nome: 'Com frio',
        descricao: 'Batendo o queixo, a voz tremendo sem parar.',
        icone: Snowflake,
      },
      {
        voz: 'tonto',
        nome: 'Tonto',
        descricao: 'O tom vai e volta devagar, como quem está zonzo.',
        icone: Tornado,
      },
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
      {
        voz: 'catedral',
        nome: 'Catedral',
        descricao: 'Igreja enorme, a voz ecoando por vários segundos.',
        icone: Church,
      },
      {
        voz: 'eco_montanha',
        nome: 'Eco de montanha',
        descricao: 'Grito no alto do morro: a voz volta várias vezes.',
        icone: MountainSnow,
      },
      {
        voz: 'dentro_do_tubo',
        nome: 'Dentro do tubo',
        descricao: 'Falando dentro de um cano ou de uma lata.',
        icone: Cylinder,
      },
      {
        voz: 'aeroporto',
        nome: 'Aviso de aeroporto',
        descricao: 'Alto-falante de saguão, longe e com eco.',
        icone: Plane,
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
      {
        voz: 'walkie_talkie',
        nome: 'Walkie-talkie',
        descricao: 'Rádio comunicador, fina, chiada e cortada.',
        icone: RadioTower,
      },
      {
        voz: 'drive_thru',
        nome: 'Drive-thru',
        descricao: 'Interfone de lanchonete, estourado e granulado.',
        icone: Car,
      },
      {
        voz: 'oito_bits',
        nome: 'Videogame 8 bits',
        descricao: 'Voz digitalizada de jogo antigo.',
        icone: Gamepad2,
      },
      {
        voz: 'disco_antigo',
        nome: 'Disco antigo',
        descricao: 'Vinil velho: abafado, com o tom balançando de leve.',
        icone: Disc3,
      },
    ],
  },
]

const TODAS = [SEM_VOZ, ...GRUPOS_VOZES.flatMap((grupo) => grupo.vozes)]

export function infoVoz(voz: VozEscolhida | undefined): InfoVoz {
  return TODAS.find((item) => item.voz === voz) ?? SEM_VOZ
}
