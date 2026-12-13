import { createSystem, defaultConfig, defineConfig } from '@chakra-ui/react'

/**
 * Paleta do MixerX: preto puro, superfícies em grafite e verde de sinal como destaque.
 * Âmbar e vermelho só aparecem para alerta e para a zona quente dos medidores.
 */
export const cores = {
  fundo: '#000000',
  painel: '#0a0a0c',
  cartao: '#111114',
  controle: '#18181d',
  controleRealce: '#202027',
  borda: '#1f1f26',
  bordaForte: '#2c2c35',
  texto: '#f4f4f6',
  textoSuave: '#9b9ba8',
  textoApagado: '#5f5f6b',
  sinal: '#2fe08a',
  sinalSuave: 'rgba(47, 224, 138, 0.14)',
  alerta: '#f6b93b',
  alertaSuave: 'rgba(246, 185, 59, 0.14)',
  perigo: '#ff4d61',
  perigoSuave: 'rgba(255, 77, 97, 0.14)',
  info: '#7aa7ff',
} as const

export const fontes = {
  corpo: '"Inter", "Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, sans-serif',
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
  },
  theme: {
    tokens: {
      fonts: {
        body: { value: fontes.corpo },
        heading: { value: fontes.corpo },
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
