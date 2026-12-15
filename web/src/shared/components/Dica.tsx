import { type ReactNode, useEffect, useId, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import { cores } from '../../theme/sistema'

const ATRASO_MS = 350
const LARGURA = 300
const MARGEM = 8

interface Posicao {
  x: number
  y: number
  acima: boolean
}

/**
 * Balão de explicação ao passar o mouse (ou focar com Tab) em qualquer elemento.
 *
 * Desenhado num portal com posição fixa, então nunca fica cortado por cartões ou rolagem.
 */
export function Dica({
  texto,
  children,
  bloco = false,
}: {
  texto?: string
  children: ReactNode
  /** Ocupa a largura toda (para controles); senão fica em linha. */
  bloco?: boolean
}) {
  const alvo = useRef<HTMLSpanElement>(null)
  const timer = useRef<number | undefined>(undefined)
  const [posicao, definirPosicao] = useState<Posicao | null>(null)
  const id = useId()

  useEffect(() => () => window.clearTimeout(timer.current), [])

  if (!texto) {
    return <>{children}</>
  }

  const mostrar = () => {
    window.clearTimeout(timer.current)
    timer.current = window.setTimeout(() => {
      const caixa = alvo.current?.getBoundingClientRect()
      if (!caixa) return
      const x = Math.min(
        Math.max(MARGEM, caixa.left + caixa.width / 2 - LARGURA / 2),
        window.innerWidth - LARGURA - MARGEM
      )
      const acima = caixa.bottom + 140 > window.innerHeight
      definirPosicao({ x, y: acima ? caixa.top - MARGEM : caixa.bottom + MARGEM, acima })
    }, ATRASO_MS)
  }
  const esconder = () => {
    window.clearTimeout(timer.current)
    definirPosicao(null)
  }

  return (
    <span
      ref={alvo}
      aria-describedby={posicao ? id : undefined}
      onMouseEnter={mostrar}
      onMouseLeave={esconder}
      onFocus={mostrar}
      onBlur={esconder}
      onPointerDown={esconder}
      style={{ display: bloco ? 'block' : 'inline-flex', minWidth: 0 }}
    >
      {children}
      {posicao &&
        createPortal(
          <span
            id={id}
            role="tooltip"
            style={{
              position: 'fixed',
              left: posicao.x,
              top: posicao.y,
              transform: posicao.acima ? 'translateY(-100%)' : undefined,
              width: LARGURA,
              zIndex: 1000,
              padding: '10px 12px',
              borderRadius: 10,
              fontSize: 12.5,
              lineHeight: 1.55,
              color: cores.texto,
              background: '#1f2221',
              border: `1px solid ${cores.bordaForte}`,
              boxShadow: '0 14px 34px rgba(0,0,0,0.65)',
              pointerEvents: 'none',
            }}
          >
            {texto}
          </span>,
          document.body
        )}
    </span>
  )
}
