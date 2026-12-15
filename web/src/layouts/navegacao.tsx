import {
  Headphones,
  Home,
  type LucideIcon,
  Mic2,
  Settings,
  SlidersHorizontal,
  Sparkles,
  Speaker,
  Wand2,
} from 'lucide-react'
import { type ReactNode, createContext, useContext, useState } from 'react'

export type Pagina =
  | 'inicio'
  | 'perfis'
  | 'ajustes'
  | 'vozes'
  | 'teste'
  | 'dispositivos'
  | 'somfones'
  | 'configuracoes'

export type ItemMenu = { pagina: Pagina; titulo: string; descricao: string; icone: LucideIcon }

export const PAGINAS: ItemMenu[] = [
  { pagina: 'inicio', titulo: 'Início', descricao: 'Visão geral e primeiros passos', icone: Home },
  {
    pagina: 'perfis',
    titulo: 'Perfis',
    descricao: 'Ajustes prontos para cada situação',
    icone: Wand2,
  },
  {
    pagina: 'ajustes',
    titulo: 'Ajustes da voz',
    descricao: 'Ruído, volume, equalizador e todos os efeitos',
    icone: SlidersHorizontal,
  },
  {
    pagina: 'vozes',
    titulo: 'Vozes',
    descricao: 'Esquilo, robô, caverna e mais 13',
    icone: Sparkles,
  },
  {
    pagina: 'teste',
    titulo: 'Testar meu mic',
    descricao: 'Grave 10 s e compare antes × depois',
    icone: Mic2,
  },
  {
    pagina: 'dispositivos',
    titulo: 'Áudio e fones',
    descricao: 'Microfone, saída e monitor nos fones',
    icone: Speaker,
  },
  {
    pagina: 'somfones',
    titulo: 'Som dos fones',
    descricao: 'Mixer do que você ouve: graves, equalizador e volume',
    icone: Headphones,
  },
  {
    pagina: 'configuracoes',
    titulo: 'Configurações',
    descricao: 'Inicialização, atalhos e preferências',
    icone: Settings,
  },
]

const CHAVE = 'mixerx.pagina'

type Navegacao = { pagina: Pagina; ir: (pagina: Pagina) => void }

const Contexto = createContext<Navegacao>({ pagina: 'inicio', ir: () => {} })

function lembrada(): Pagina {
  const salva = localStorage.getItem(CHAVE)
  return PAGINAS.some((item) => item.pagina === salva) ? (salva as Pagina) : 'inicio'
}

export function ProvedorNavegacao({ children }: { children: ReactNode }) {
  const [pagina, setPagina] = useState<Pagina>(lembrada)
  const ir = (nova: Pagina) => {
    localStorage.setItem(CHAVE, nova)
    setPagina(nova)
  }
  return <Contexto.Provider value={{ pagina, ir }}>{children}</Contexto.Provider>
}

export function useNavegacao() {
  return useContext(Contexto)
}
