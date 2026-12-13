import { arredondarAoPasso, limitar } from '../../utils/unidades'

/** Faixa de um controle: linear (dB, ms) ou logarítmica (Hz, Q, razão). */
export interface Faixa {
  minimo: number
  maximo: number
  passo: number
  logaritmica?: boolean
}

/** Valor → posição de 0 a 1. */
export function paraPosicao(valor: number, faixa: Faixa): number {
  const { minimo, maximo, logaritmica } = faixa
  const v = limitar(valor, minimo, maximo)
  if (logaritmica && minimo > 0) {
    return Math.log(v / minimo) / Math.log(maximo / minimo)
  }
  return (v - minimo) / (maximo - minimo)
}

/** Posição de 0 a 1 → valor arredondado ao passo. */
export function dePosicao(posicao: number, faixa: Faixa): number {
  const { minimo, maximo, logaritmica, passo } = faixa
  const p = limitar(posicao, 0, 1)
  const bruto =
    logaritmica && minimo > 0 ? minimo * (maximo / minimo) ** p : minimo + p * (maximo - minimo)
  return limitar(arredondarAoPasso(bruto, passo), minimo, maximo)
}

/** Um passo de teclado/roda a partir do valor atual (em escala log, 1 % da faixa). */
export function passoDe(valor: number, faixa: Faixa, direcao: number, multiplicador = 1): number {
  if (faixa.logaritmica) {
    return dePosicao(paraPosicao(valor, faixa) + direcao * 0.01 * multiplicador, faixa)
  }
  return limitar(
    arredondarAoPasso(valor + direcao * faixa.passo * multiplicador, faixa.passo),
    faixa.minimo,
    faixa.maximo
  )
}
