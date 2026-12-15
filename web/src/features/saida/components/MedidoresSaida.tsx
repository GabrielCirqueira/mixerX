import { useCanvasAnimado } from '../../../shared/hooks/useCanvasAnimado'
import { cores, fontes } from '../../../theme/sistema'
import type { PacoteSaida } from '../api'
import { useCanalSaida } from '../hooks/useCanalSaida'

const PISO = -60
const fracao = (db: number | null | undefined) =>
  Math.min(1, Math.max(0, ((db ?? PISO) - PISO) / -PISO))

function barra(
  ctx: CanvasRenderingContext2D,
  y: number,
  largura: number,
  altura: number,
  nivel: number | null,
  pico: number | null
) {
  ctx.fillStyle = cores.controle
  ctx.fillRect(0, y, largura, altura)
  const gradiente = ctx.createLinearGradient(0, 0, largura, 0)
  gradiente.addColorStop(0, '#007e51')
  gradiente.addColorStop(fracao(-18), cores.sinal)
  gradiente.addColorStop(fracao(-6), cores.alerta)
  gradiente.addColorStop(fracao(-3), cores.perigo)
  gradiente.addColorStop(1, cores.perigo)
  ctx.fillStyle = gradiente
  ctx.fillRect(0, y, fracao(nivel) * largura, altura)
  ctx.fillStyle = (pico ?? PISO) > -3 ? cores.perigo : cores.texto
  ctx.fillRect(Math.min(largura - 2, fracao(pico) * largura), y, 2, altura)
}

const texto = (db: number | null | undefined) =>
  db === null || db === undefined || db <= PISO ? '−∞' : db.toFixed(1).replace('-', '−')

/** Medidores esquerdo e direito. Desenhados em canvas, sem estado do React por quadro. */
export function MedidoresSaida() {
  const pacote = useCanalSaida()

  const canvas = useCanvasAnimado((ctx, largura, altura) => {
    const atual: PacoteSaida | null = pacote.current
    const margem = 22
    const larguraBarra = largura - margem - 56
    const alturaBarra = Math.max(10, (altura - 12) / 2)
    ctx.font = `11px ${fontes.numeros}`
    ctx.textBaseline = 'middle'
    const canais = [
      { rotulo: 'E', medidor: atual?.esquerdo },
      { rotulo: 'D', medidor: atual?.direito },
    ]
    canais.forEach((canal, i) => {
      const y = i * (alturaBarra + 12)
      ctx.fillStyle = cores.textoSuave
      ctx.textAlign = 'left'
      ctx.fillText(canal.rotulo, 0, y + alturaBarra / 2)
      ctx.save()
      ctx.translate(margem, 0)
      barra(
        ctx,
        y,
        larguraBarra,
        alturaBarra,
        canal.medidor?.nivelDb ?? null,
        canal.medidor?.picoDb ?? null
      )
      ctx.restore()
      ctx.fillStyle = cores.texto
      ctx.textAlign = 'right'
      ctx.fillText(`${texto(canal.medidor?.picoDb)} dB`, largura, y + alturaBarra / 2)
    })
  })

  return (
    <canvas
      ref={canvas}
      role="img"
      aria-label="Medidores de nível dos fones"
      style={{ width: '100%', height: 64, display: 'block' }}
    />
  )
}

/** Mostra a redução do compressor e do limitador, atualizada por `ref`. */
export function ReducoesSaida() {
  const pacote = useCanalSaida()
  const canvas = useCanvasAnimado((ctx, largura) => {
    const atual = pacote.current
    ctx.font = `11px ${fontes.numeros}`
    ctx.textBaseline = 'middle'
    const itens = [
      { rotulo: 'COMP', db: atual?.reducaoCompressorDb ?? 0 },
      { rotulo: 'LIM', db: atual?.reducaoLimiterDb ?? 0 },
    ]
    itens.forEach((item, i) => {
      const x = (largura / 2) * i
      const reducao = Math.min(0, item.db ?? 0)
      ctx.fillStyle = cores.textoApagado
      ctx.textAlign = 'left'
      ctx.fillText(item.rotulo, x, 10)
      ctx.fillStyle = cores.controleRealce
      ctx.fillRect(x + 40, 6, largura / 2 - 110, 8)
      ctx.fillStyle = cores.alerta
      ctx.fillRect(x + 40, 6, Math.min(1, -reducao / 24) * (largura / 2 - 110), 8)
      ctx.fillStyle = cores.texto
      ctx.textAlign = 'right'
      ctx.fillText(
        reducao < -0.05 ? `${reducao.toFixed(1).replace('-', '−')} dB` : '0 dB',
        x + largura / 2 - 16,
        10
      )
    })
  })
  return (
    <canvas
      ref={canvas}
      role="img"
      aria-label="Redução de ganho do compressor e do limitador"
      style={{ width: '100%', height: 20, display: 'block' }}
    />
  )
}
