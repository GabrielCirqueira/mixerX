import { cores, fontes } from '../../theme/sistema'

const PECA_ESQUERDA = '14,14 27,14 32,23 32,41 27,50 14,50 24,32'
const PECA_DIREITA = '50,14 37,14 32,23 32,41 37,50 50,50 40,32'

/** Onda sonora que atravessa o X (3 ciclos, mais alta no centro). */
function caminhoOnda() {
  const pontos: string[] = []
  for (let i = 0; i <= 96; i++) {
    const t = i / 96
    const x = 8 + 48 * t
    const envelope = Math.sin(Math.PI * t) ** 1.2
    const y = 32 - 9 * envelope * Math.sin(2 * Math.PI * 3 * t)
    pontos.push(`${x.toFixed(2)},${y.toFixed(2)}`)
  }
  return `M${pontos.join(' L')}`
}

const ONDA = caminhoOnda()

/**
 * Símbolo do MixerX: o X do CirqueiraX (mesma geometria e cores) cortado por uma onda
 * sonora.
 */
export function SimboloMixerX({ tamanho = 32 }: { tamanho?: number }) {
  return (
    <svg width={tamanho} height={tamanho} viewBox="0 0 64 64" aria-hidden="true">
      <rect width="64" height="64" rx="14" fill={cores.marcaFundo} />
      <polygon points={PECA_ESQUERDA} fill={cores.marcaAgua} />
      <polygon points={PECA_DIREITA} fill="#ffffff" />
      <path
        d={ONDA}
        fill="none"
        stroke={cores.marcaFundo}
        strokeWidth={3}
        strokeLinecap="round"
        strokeLinejoin="round"
      />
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
