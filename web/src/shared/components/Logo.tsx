import { cores, fontes } from '../../theme/sistema'

const PECA_ESQUERDA = '14,14 27,14 32,23 32,41 27,50 14,50 24,32'
const PECA_DIREITA = '50,14 37,14 32,23 32,41 37,50 50,50 40,32'

/** Barras de equalizador do lado esquerdo; o lado direito é o espelho (como o X do CirqueiraX). */
const BARRAS_ESQUERDA = [
  '14,29 19,26 19,38 14,35',
  '21,23 26,20 26,44 21,41',
  '28,16.4 32,14 32,50 28,47.6',
]

function espelhar(pontos: string) {
  return pontos
    .split(' ')
    .map((par) => {
      const [x, y] = par.split(',').map(Number)
      return `${64 - (x ?? 0)},${y ?? 0}`
    })
    .join(' ')
}

/**
 * Símbolo do MixerX: barras de equalizador em losango, no estilo do X do CirqueiraX
 * (quadrado #141816, metade verde-água, metade branca, espelhadas no centro).
 */
export function SimboloMixerX({ tamanho = 32 }: { tamanho?: number }) {
  return (
    <svg width={tamanho} height={tamanho} viewBox="0 0 64 64" aria-hidden="true">
      <rect width="64" height="64" rx="14" fill={cores.marcaFundo} />
      {BARRAS_ESQUERDA.map((pontos) => (
        <g key={pontos}>
          <polygon points={pontos} fill={cores.marcaAgua} />
          <polygon points={espelhar(pontos)} fill="#ffffff" />
        </g>
      ))}
    </svg>
  )
}

/** O X original do CirqueiraX (para a marca d'água). */
export function SimboloCirqueiraX({ tamanho = 16 }: { tamanho?: number }) {
  return (
    <svg width={tamanho} height={tamanho} viewBox="0 0 64 64" aria-hidden="true">
      <rect width="64" height="64" rx="14" fill={cores.marcaFundo} />
      <polygon points={PECA_ESQUERDA} fill={cores.marcaAgua} />
      <polygon points={PECA_DIREITA} fill="#ffffff" />
    </svg>
  )
}

/** Símbolo + nome "MixerX" (Poppins pesada, letras juntas, "X" em verde claro). */
export function MarcaMixerX({ compacta = false }: { compacta?: boolean }) {
  return (
    <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
      <SimboloMixerX tamanho={30} />
      {!compacta && (
        <span
          style={{
            fontFamily: fontes.titulo,
            fontSize: 18,
            fontWeight: 800,
            letterSpacing: '-0.03em',
            color: cores.texto,
          }}
        >
          Mixer<span style={{ color: cores.sinal }}>X</span>
        </span>
      )}
    </div>
  )
}
