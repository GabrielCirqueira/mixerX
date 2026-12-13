import { type PointerEvent, useRef } from 'react'

/**
 * Arrasto com captura do ponteiro: chama `aoMover` com o deslocamento desde o início
 * (em px, positivo para cima/direita) e se o Shift está pressionado (ajuste fino).
 */
export function useArrasto(
  aoMover: (deslocamento: number, fino: boolean) => void,
  eixo: 'x' | 'y'
) {
  const inicio = useRef<number | null>(null)

  const aoPressionar = (evento: PointerEvent<Element>) => {
    if (evento.button !== 0) {
      return
    }
    evento.currentTarget.setPointerCapture(evento.pointerId)
    inicio.current = eixo === 'y' ? evento.clientY : evento.clientX
  }

  const aoMoverPonteiro = (evento: PointerEvent<Element>) => {
    if (inicio.current === null) {
      return
    }
    const atual = eixo === 'y' ? evento.clientY : evento.clientX
    const deslocamento = eixo === 'y' ? inicio.current - atual : atual - inicio.current
    aoMover(deslocamento, evento.shiftKey)
  }

  const aoSoltar = (evento: PointerEvent<Element>) => {
    inicio.current = null
    if (evento.currentTarget.hasPointerCapture(evento.pointerId)) {
      evento.currentTarget.releasePointerCapture(evento.pointerId)
    }
  }

  return {
    onPointerDown: aoPressionar,
    onPointerMove: aoMoverPonteiro,
    onPointerUp: aoSoltar,
    onPointerCancel: aoSoltar,
  }
}
