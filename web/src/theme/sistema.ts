import { createSystem, defaultConfig, defineConfig } from '@chakra-ui/react'

/**
 * Paleta do MixerX, a mesma do CirqueiraX: tema escuro grafite (#121315 / #161717), cinzas
 * levemente esverdeados e o verde da marca (#009966; claro #2dba84 para destaques no escuro).
 * Âmbar e vermelho só aparecem para alerta e para a zona quente dos medidores.
 */
export const cores = {
  fundo: '#121315',
  painel: '#161717',
  cartao: '#1b1d1c',
  controle: '#212423',
  controleRealce: '#292d2b',
  borda: '#252927',
  bordaForte: '#323735',
  texto: '#f9fbfa',
  textoSuave: '#a4aca8',
  textoApagado: '#6c7470',
  /** Verde claro da marca: estados ligados, medidores e destaques. */
  sinal: '#2dba84',
  sinalSuave: 'rgba(45, 186, 132, 0.14)',
  /** Verde da marca: botões principais. */
  marca: '#009966',
  marcaHover: '#007e51',
  /** Fundo do símbolo do X. */
  marcaFundo: '#141816',
  /** Verde-água da peça esquerda do X. */
  marcaAgua: '#00ba9c',
  alerta: '#f6b93b',
  alertaSuave: 'rgba(246, 185, 59, 0.14)',
  perigo: '#ff4d61',
  perigoSuave: 'rgba(255, 77, 97, 0.14)',
  info: '#7aa7ff',
} as const

export const fontes = {
  corpo: '"Lato", "Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, sans-serif',
  titulo: '"Poppins", "Segoe UI Variable Display", "Segoe UI", system-ui, sans-serif',
  numeros: '"JetBrains Mono", "Cascadia Mono", "SF Mono", Consolas, monospace',
} as const

const config = defineConfig({
  globalCss: {
    'html, body, #root': {
      height: '100%',
      background: cores.fundo,
      color: cores.texto,
      fontFamily: fontes.corpo,
    },
    body: {
      margin: 0,
      overflow: 'hidden',
      userSelect: 'none',
    },
    '*::-webkit-scrollbar': { width: '10px', height: '10px' },
    '*::-webkit-scrollbar-thumb': {
      background: cores.bordaForte,
      borderRadius: '999px',
      border: `3px solid ${cores.fundo}`,
    },
    '*::-webkit-scrollbar-track': { background: 'transparent' },
    'input, textarea': { userSelect: 'text' },
    'h1, h2, h3, h4': { fontFamily: fontes.titulo, letterSpacing: '-0.01em' },
  },
  theme: {
    tokens: {
      fonts: {
        body: { value: fontes.corpo },
        heading: { value: fontes.titulo },
        mono: { value: fontes.numeros },
      },
    },
    semanticTokens: {
      colors: {
        bg: { value: cores.fundo },
        'bg.panel': { value: cores.cartao },
        'bg.subtle': { value: cores.painel },
        'bg.muted': { value: cores.controle },
        'bg.emphasized': { value: cores.controleRealce },
        fg: { value: cores.texto },
        'fg.muted': { value: cores.textoSuave },
        'fg.subtle': { value: cores.textoApagado },
        border: { value: cores.borda },
        'border.emphasized': { value: cores.bordaForte },
      },
    },
  },
})

export const sistema = createSystem(defaultConfig, config)
