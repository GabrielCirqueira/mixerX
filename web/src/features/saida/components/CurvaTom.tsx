import { keepPreviousData, useQuery } from '@tanstack/react-query'
import { executandoNoTauri } from '../../../shared/tauri'
import { limitar } from '../../../shared/utils/unidades'
import { cores } from '../../../theme/sistema'
import { type EfeitosSaida, apiSaida } from '../api'

const F_MIN = 20
const F_MAX = 20000
const G_MAX = 18
const GRADE_HZ = [50, 100, 200, 500, 1000, 2000, 5000, 10000]
const xDe = (hz: number) => Math.log(hz / F_MIN) / Math.log(F_MAX / F_MIN)
const yDe = (db: number) => (G_MAX - limitar(db, -G_MAX, G_MAX)) / (2 * G_MAX)

/** Resposta de frequência somada de graves, equalizador e agudos. */
export function CurvaTom({ efeitos }: { efeitos: EfeitosSaida }) {
  const { eq, graves, agudos } = efeitos
  const resposta = useQuery({
    queryKey: ['saida', 'resposta', eq, graves, agudos],
    queryFn: () => apiSaida.resposta(eq, graves, agudos),
    enabled: executandoNoTauri(),
    placeholderData: keepPreviousData,
  })
  const dados = resposta.data
  const caminho = dados
    ? dados.frequenciasHz
        .map(
          (hz, i) =>
            `${i === 0 ? 'M' : 'L'} ${(xDe(hz ?? F_MIN) * 1000).toFixed(1)} ${(yDe(dados.ganhosDb[i] ?? 0) * 200).toFixed(1)}`
        )
        .join(' ')
    : ''

  return (
    <div
      style={{
        height: 160,
        borderRadius: 12,
        background: cores.fundo,
        border: `1px solid ${cores.borda}`,
        overflow: 'hidden',
      }}
    >
      <svg
        viewBox="0 0 1000 200"
        preserveAspectRatio="none"
        role="img"
        aria-label="Curva de graves, equalizador e agudos"
        style={{ width: '100%', height: '100%' }}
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
            stroke={cores.sinal}
            strokeWidth={2.5}
            vectorEffect="non-scaling-stroke"
          />
        )}
      </svg>
    </div>
  )
}
