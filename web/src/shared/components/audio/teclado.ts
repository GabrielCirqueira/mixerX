import type { KeyboardEvent, WheelEvent } from 'react'
import { type Faixa, passoDe } from './escala'

/** Setas, PageUp/PageDown (×10), Home/End para controles do tipo slider. */
export function teclaDeSlider(
  evento: KeyboardEvent,
  valor: number,
  faixa: Faixa,
  aoMudar: (valor: number) => void
) {
  const mapa: Record<string, [number, number]> = {
    ArrowUp: [1, 1],
    ArrowRight: [1, 1],
    ArrowDown: [-1, 1],
    ArrowLeft: [-1, 1],
    PageUp: [1, 10],
    PageDown: [-1, 10],
  }
  if (evento.key === 'Home') {
    aoMudar(faixa.minimo)
  } else if (evento.key === 'End') {
    aoMudar(faixa.maximo)
  } else if (evento.key in mapa) {
    const [direcao, multiplicador] = mapa[evento.key]
    aoMudar(passoDe(valor, faixa, direcao, evento.shiftKey ? 0.1 : multiplicador))
  } else {
    return
  }
  evento.preventDefault()
}

/** Roda do mouse: um passo por entalhe. */
export function rodaDeSlider(
  evento: WheelEvent,
  valor: number,
  faixa: Faixa,
  aoMudar: (valor: number) => void
) {
  if (evento.deltaY === 0) {
    return
  }
  aoMudar(passoDe(valor, faixa, evento.deltaY < 0 ? 1 : -1, evento.shiftKey ? 0.2 : 1))
}
