import type { PacoteTelemetria } from '../../../bindings'
import { useCanalTelemetria } from '../../../shared/hooks/useCanalTelemetria'
import { useCanvasAnimado } from '../../../shared/hooks/useCanvasAnimado'
import { cores, fontes } from '../../../theme/sistema'

const PISO = -60
const MARCAS = [0, -3, -6, -12, -18, -24, -36, -48, -60]
const REDUCOES: ReadonlyArray<{ campo: keyof PacoteTelemetria; rotulo: string }> = [
  { campo: 'reducaoGateDb', rotulo: 'GATE' },
  { campo: 'reducaoCompressorDb', rotulo: 'COMP' },
  { campo: 'reducaoDeEsserDb', rotulo: 'S' },
  { campo: 'reducaoLimiterDb', rotulo: 'LIM' },
]
const ESCALA_REDUCAO = 24

const fracao = (db: number | null | undefined) =>
  Math.min(1, Math.max(0, ((db ?? PISO) - PISO) / -PISO))

/** Barra vertical com gradiente verde → âmbar → vermelho (zona acima de −3 dB). */
function barra(
  ctx: CanvasRenderingContext2D,
  x: number,
  topo: number,
  largura: number,
  altura: number,
  nivel: number | null,
  pico: number | null
) {
  ctx.fillStyle = cores.controle
  ctx.fillRect(x, topo, largura, altura)
  const gradiente = ctx.createLinearGradient(0, topo + altura, 0, topo)
  gradiente.addColorStop(0, '#1a8f58')
  gradiente.addColorStop(fracao(-18), cores.sinal)
  gradiente.addColorStop(fracao(-6), cores.alerta)
  gradiente.addColorStop(fracao(-3), cores.perigo)
  gradiente.addColorStop(1, cores.perigo)
  const h = fracao(nivel) * altura
  ctx.fillStyle = gradiente
  ctx.fillRect(x, topo + altura - h, largura, h)
  const yPico = topo + altura - fracao(pico) * altura
  ctx.fillStyle = (pico ?? PISO) > -3 ? cores.perigo : cores.texto
  ctx.fillRect(x, Math.max(topo, yPico - 1), largura, 2)
}

/** Medidores de entrada/saída, redução de ganho, voz ativa, CPU e latência. */
export function PainelMedidores() {
  const telemetria = useCanalTelemetria()

  const canvas = useCanvasAnimado((ctx, largura, altura) => {
    const pacote = telemetria.current
    const topo = 18
    const base = altura - 18
    const alt = base - topo
    const larguraBarra = 22
    const xEscala = 34
    const xEntrada = xEscala + 8
    const xSaida = xEntrada + larguraBarra + 8

    ctx.font = `10px ${fontes.numeros}`
    ctx.textAlign = 'right'
    ctx.textBaseline = 'middle'
    for (const marca of MARCAS) {
      const y = topo + alt - fracao(marca) * alt
      ctx.fillStyle = marca >= -3 ? cores.perigo : cores.textoApagado
      ctx.fillText(marca === 0 ? '0' : `${marca}`, xEscala, y)
      ctx.fillStyle = cores.borda
      ctx.fillRect(xEntrada - 3, y, 2, 1)
    }
    barra(
      ctx,
      xEntrada,
      topo,
      larguraBarra,
      alt,
      pacote?.entrada.nivelDb ?? null,
      pacote?.entrada.picoDb ?? null
    )
    barra(
      ctx,
      xSaida,
      topo,
      larguraBarra,
      alt,
      pacote?.saida.nivelDb ?? null,
      pacote?.saida.picoDb ?? null
    )
    ctx.textAlign = 'center'
    ctx.textBaseline = 'alphabetic'
    ctx.fillStyle = cores.textoSuave
    ctx.fillText('IN', xEntrada + larguraBarra / 2, altura - 4)
    ctx.fillText('OUT', xSaida + larguraBarra / 2, altura - 4)

    const xReducao = xSaida + larguraBarra + 22
    const larguraReducao = Math.max(8, (largura - xReducao - 4) / REDUCOES.length - 6)
    REDUCOES.forEach(({ campo, rotulo }, i) => {
      const x = xReducao + i * (larguraReducao + 6)
      ctx.fillStyle = cores.controle
      ctx.fillRect(x, topo, larguraReducao, alt)
      const reducao = Math.min(0, (pacote?.[campo] as number | null) ?? 0)
      const h = Math.min(1, -reducao / ESCALA_REDUCAO) * alt
      ctx.fillStyle = cores.alerta
      ctx.fillRect(x, topo, larguraReducao, h)
      ctx.fillStyle = cores.textoSuave
      ctx.fillText(rotulo, x + larguraReducao / 2, altura - 4)
    })

    const vozAtiva = pacote?.vozAtiva ?? false
    ctx.beginPath()
    ctx.arc(largura - 8, 7, 4, 0, Math.PI * 2)
    ctx.fillStyle = vozAtiva ? cores.sinal : cores.controleRealce
    ctx.shadowColor = cores.sinal
    ctx.shadowBlur = vozAtiva ? 10 : 0
    ctx.fill()
    ctx.shadowBlur = 0
    ctx.textAlign = 'right'
    ctx.textBaseline = 'middle'
    ctx.fillStyle = vozAtiva ? cores.sinal : cores.textoApagado
    ctx.fillText('VOZ', largura - 16, 7)
  })

  const rodape = useCanvasAnimado((ctx, largura, altura) => {
    const pacote = telemetria.current
    ctx.font = `11px ${fontes.numeros}`
    ctx.textBaseline = 'middle'
    const cpu = (pacote?.cargaCpu ?? 0) * 100
    const ia = (pacote?.cargaIa ?? 0) * 100
    const latencia = pacote?.latenciaTotalMs ?? 0
    const itens: Array<[string, string, string]> = [
      ['CPU', `${cpu.toFixed(1)} %`, cpu > 70 ? cores.alerta : cores.texto],
      ['IA', `${ia.toFixed(0)} %`, ia > 80 ? cores.alerta : cores.texto],
      ['LAT', `${latencia.toFixed(0)} ms`, cores.texto],
    ]
    const coluna = largura / itens.length
    itens.forEach(([rotulo, valor, cor], i) => {
      ctx.textAlign = 'left'
      ctx.fillStyle = cores.textoApagado
      ctx.fillText(rotulo, i * coluna, altura / 2)
      ctx.fillStyle = pacote ? cor : cores.textoApagado
      ctx.fillText(pacote ? valor : '—', i * coluna + 28, altura / 2)
    })
  })

  return (
    <section
      aria-label="Medidores"
      style={{
        background: cores.painel,
        border: `1px solid ${cores.borda}`,
        borderRadius: 16,
        padding: 16,
        display: 'flex',
        flexDirection: 'column',
        gap: 12,
      }}
    >
      <h2
        style={{
          margin: 0,
          fontSize: 11,
          letterSpacing: 0.8,
          textTransform: 'uppercase',
          color: cores.textoApagado,
        }}
      >
        Medidores
      </h2>
      <canvas
        ref={canvas}
        style={{ width: '100%', height: 260, display: 'block' }}
        role="img"
        aria-label="Medidores de nível e redução de ganho"
      />
      <canvas
        ref={rodape}
        style={{ width: '100%', height: 20, display: 'block' }}
        role="img"
        aria-label="Carga de CPU, IA e latência"
      />
    </section>
  )
}
