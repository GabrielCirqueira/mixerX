import { keepPreviousData, useQuery } from '@tanstack/react-query'
import { type PointerEvent, useRef } from 'react'
import { useCanalTelemetria } from '../../../shared/hooks/useCanalTelemetria'
import { useCanvasAnimado } from '../../../shared/hooks/useCanvasAnimado'
import { useConsulta } from '../../../shared/hooks/useConsulta'
import { executandoNoTauri } from '../../../shared/tauri'
import { formatarHertz, limitar } from '../../../shared/utils/unidades'
import { cores, fontes } from '../../../theme/sistema'
import { type ConfigBandaEq, type ConfigEq, apiEfeitos } from '../api'

const F_MIN = 20
const F_MAX = 20000
const G_MAX = 18
const ESPECTRO_MIN = -90
const ESPECTRO_MAX = -10
const GRADE_HZ = [50, 100, 200, 500, 1000, 2000, 5000, 10000]
const CORES_BANDAS = ['#2fe08a', '#5ad1ff', '#a98bff', '#ff8bd1', '#f6b93b', '#ff7a59']

const xDe = (hz: number) => Math.log(hz / F_MIN) / Math.log(F_MAX / F_MIN)
const hzDe = (x: number) => F_MIN * (F_MAX / F_MIN) ** limitar(x, 0, 1)
const yDe = (db: number) => (G_MAX - limitar(db, -G_MAX, G_MAX)) / (2 * G_MAX)
const temGanho = (b: ConfigBandaEq) =>
  b.tipo === 'sino' || b.tipo === 'prateleira_graves' || b.tipo === 'prateleira_agudos'

interface Props {
  config: ConfigEq
  aoMudarBanda: (indice: number, banda: ConfigBandaEq) => void
}

/**
 * Curva do EQ sobre o espectro da saída. Arraste um ponto: frequência e ganho; roda do
 * mouse sobre o ponto: Q. A curva vem do Rust (`resposta_eq`), a mesma conta do áudio.
 */
export function CurvaEq({ config, aoMudarBanda }: Props) {
  const area = useRef<HTMLDivElement>(null)
  const arrastando = useRef<number | null>(null)
  const telemetria = useCanalTelemetria()
  const frequencias = useConsulta(['espectro', 'frequencias'], apiEfeitos.frequenciasEspectro, true)
  const resposta = useQuery({
    queryKey: ['eq', 'resposta', config],
    queryFn: () => apiEfeitos.resposta(config),
    enabled: executandoNoTauri(),
    placeholderData: keepPreviousData,
  })

  const espectro = useCanvasAnimado((ctx, largura, altura) => {
    const bandas = telemetria.current?.espectro
    const eixo = frequencias.data
    if (!bandas || !eixo || bandas.length === 0) return
    const gradiente = ctx.createLinearGradient(0, 0, 0, altura)
    gradiente.addColorStop(0, 'rgba(47, 224, 138, 0.35)')
    gradiente.addColorStop(1, 'rgba(47, 224, 138, 0.02)')
    ctx.beginPath()
    ctx.moveTo(0, altura)
    bandas.forEach((db, i) => {
      const x = xDe(eixo[i] ?? F_MIN) * largura
      const nivel = ((db ?? ESPECTRO_MIN) - ESPECTRO_MIN) / (ESPECTRO_MAX - ESPECTRO_MIN)
      ctx.lineTo(x, altura - limitar(nivel, 0, 1) * altura)
    })
    ctx.lineTo(largura, altura)
    ctx.closePath()
    ctx.fillStyle = gradiente
    ctx.fill()
  })

  const caminho = (() => {
    const dados = resposta.data
    if (!dados) return ''
    return dados.frequenciasHz
      .map(
        (hz, i) =>
          `${i === 0 ? 'M' : 'L'} ${(xDe(hz ?? F_MIN) * 1000).toFixed(1)} ${(yDe(dados.ganhosDb[i] ?? 0) * 200).toFixed(1)}`
      )
      .join(' ')
  })()

  const mover = (evento: PointerEvent<HTMLDivElement>) => {
    const indice = arrastando.current
    const caixa = area.current?.getBoundingClientRect()
    const banda = indice === null ? undefined : config.bandas[indice]
    if (indice === null || !caixa || !banda) return
    const x = (evento.clientX - caixa.left) / caixa.width
    const y = (evento.clientY - caixa.top) / caixa.height
    const frequencia_hz = Math.round(hzDe(x))
    const ganho_db = temGanho(banda)
      ? Math.round((G_MAX - limitar(y, 0, 1) * 2 * G_MAX) * 2) / 2
      : banda.ganho_db
    aoMudarBanda(indice, { ...banda, frequencia_hz, ganho_db })
  }

  return (
    <div
      ref={area}
      onPointerMove={mover}
      onPointerUp={() => {
        arrastando.current = null
      }}
      style={{
        position: 'relative',
        height: 200,
        borderRadius: 12,
        background: cores.fundo,
        border: `1px solid ${cores.borda}`,
        overflow: 'hidden',
        touchAction: 'none',
      }}
    >
      <canvas
        ref={espectro}
        role="img"
        aria-label="Espectro da saída"
        style={{ position: 'absolute', inset: 0, width: '100%', height: '100%' }}
      />
      <svg
        viewBox="0 0 1000 200"
        preserveAspectRatio="none"
        aria-hidden="true"
        style={{ position: 'absolute', inset: 0, width: '100%', height: '100%' }}
      >
        {GRADE_HZ.map((hz) => (
          <line
            key={hz}
            x1={xDe(hz) * 1000}
            x2={xDe(hz) * 1000}
            y1={0}
            y2={200}
            stroke={cores.borda}
            vectorEffect="non-scaling-stroke"
          />
        ))}
        {[-12, -6, 0, 6, 12].map((db) => (
          <line
            key={db}
            x1={0}
            x2={1000}
            y1={yDe(db) * 200}
            y2={yDe(db) * 200}
            stroke={db === 0 ? cores.bordaForte : cores.borda}
            vectorEffect="non-scaling-stroke"
          />
        ))}
        {caminho && (
          <path
            d={caminho}
            fill="none"
            stroke={config.ativo ? cores.texto : cores.textoApagado}
            strokeWidth={2}
            vectorEffect="non-scaling-stroke"
          />
        )}
      </svg>
      {GRADE_HZ.map((hz) => (
        <span
          key={hz}
          style={{
            position: 'absolute',
            bottom: 4,
            left: `calc(${xDe(hz) * 100}% + 3px)`,
            fontSize: 9,
            fontFamily: fontes.numeros,
            color: cores.textoApagado,
            pointerEvents: 'none',
          }}
        >
          {formatarHertz(hz).replace(' ', '')}
        </span>
      ))}
      {[12, 6, -6, -12].map((db) => (
        <span
          key={db}
          style={{
            position: 'absolute',
            left: 4,
            top: `calc(${yDe(db) * 100}% - 7px)`,
            fontSize: 9,
            fontFamily: fontes.numeros,
            color: cores.textoApagado,
            pointerEvents: 'none',
          }}
        >
          {db > 0 ? `+${db}` : `${db}`.replace('-', '−')}
        </span>
      ))}
      {config.bandas.map((banda, indice) => {
        const frequencia = banda.frequencia_hz ?? 1000
        const ganho = temGanho(banda) ? (banda.ganho_db ?? 0) : 0
        const cor = CORES_BANDAS[indice] ?? cores.sinal
        const chave = `ponto-${indice}`
        return (
          <div
            key={chave}
            role="slider"
            tabIndex={-1}
            aria-label={`Banda ${indice + 1}`}
            aria-valuenow={frequencia}
            aria-valuemin={F_MIN}
            aria-valuemax={F_MAX}
            title={`Banda ${indice + 1}: ${formatarHertz(frequencia)}, ${ganho.toFixed(1)} dB, Q ${(banda.q ?? 0.7).toFixed(2)}. Arraste; roda = Q.`}
            onPointerDown={(evento) => {
              evento.currentTarget.parentElement?.setPointerCapture(evento.pointerId)
              arrastando.current = indice
            }}
            onWheel={(evento) => {
              const q = limitar((banda.q ?? 0.7) * (evento.deltaY < 0 ? 1.12 : 1 / 1.12), 0.1, 10)
              aoMudarBanda(indice, { ...banda, q: Math.round(q * 100) / 100 })
            }}
            onDoubleClick={() => aoMudarBanda(indice, { ...banda, ativa: !banda.ativa })}
            style={{
              position: 'absolute',
              left: `calc(${xDe(frequencia) * 100}% - 9px)`,
              top: `calc(${yDe(ganho) * 100}% - 9px)`,
              width: 18,
              height: 18,
              borderRadius: '50%',
              display: 'grid',
              placeItems: 'center',
              fontSize: 10,
              fontWeight: 700,
              color: '#000',
              background: banda.ativa ? cor : cores.controleRealce,
              boxShadow: banda.ativa
                ? `0 0 0 3px rgba(0,0,0,0.75), 0 0 14px ${cor}`
                : '0 0 0 3px rgba(0,0,0,0.75)',
              cursor: 'grab',
              opacity: config.ativo ? 1 : 0.5,
            }}
          >
            {indice + 1}
          </div>
        )
      })}
    </div>
  )
}
