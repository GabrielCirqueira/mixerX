import { useEffect, useRef } from 'react'

export type Desenho = (contexto: CanvasRenderingContext2D, largura: number, altura: number) => void

/**
 * Laço de `requestAnimationFrame` num `<canvas>` que acompanha o tamanho do elemento e a
 * densidade da tela. Com a janela escondida ou minimizada não desenha nada.
 */
export function useCanvasAnimado(desenhar: Desenho) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const funcao = useRef(desenhar)
  funcao.current = desenhar

  useEffect(() => {
    let quadro = 0
    const laco = () => {
      quadro = requestAnimationFrame(laco)
      const elemento = canvas.current
      if (!elemento || document.hidden) {
        return
      }
      const densidade = window.devicePixelRatio || 1
      const largura = elemento.clientWidth
      const altura = elemento.clientHeight
      if (largura === 0 || altura === 0) {
        return
      }
      const larguraReal = Math.round(largura * densidade)
      const alturaReal = Math.round(altura * densidade)
      if (elemento.width !== larguraReal || elemento.height !== alturaReal) {
        elemento.width = larguraReal
        elemento.height = alturaReal
      }
      const contexto = elemento.getContext('2d')
      if (!contexto) {
        return
      }
      contexto.setTransform(densidade, 0, 0, densidade, 0, 0)
      contexto.clearRect(0, 0, largura, altura)
      funcao.current(contexto, largura, altura)
    }
    quadro = requestAnimationFrame(laco)
    return () => cancelAnimationFrame(quadro)
  }, [])

  return canvas
}
