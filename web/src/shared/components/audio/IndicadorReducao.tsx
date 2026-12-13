import { useEffect, useRef } from 'react'
import type { PacoteTelemetria } from '../../../bindings'
import { cores, fontes } from '../../../theme/sistema'
import { useCanalTelemetria } from '../../hooks/useCanalTelemetria'

/** Campos de redução de ganho do pacote de telemetria. */
export type CampoReducao =
  | 'reducaoGateDb'
  | 'reducaoCompressorDb'
  | 'reducaoDeEsserDb'
  | 'reducaoLimiterDb'

const ESCALA_DB = 24

/**
 * Barra fina de redução de ganho (cresce da direita para a esquerda) + valor em dB.
 * Desenha por `requestAnimationFrame` direto no DOM: nenhum `setState` por quadro.
 */
export function IndicadorReducao({ campo }: { campo: CampoReducao }) {
  const telemetria = useCanalTelemetria()
  const barra = useRef<HTMLDivElement>(null)
  const texto = useRef<HTMLSpanElement>(null)

  useEffect(() => {
    let quadro = 0
    const desenhar = () => {
      const pacote: PacoteTelemetria | null = telemetria.current
      const reducao = Math.min(0, pacote?.[campo] ?? 0)
      const fracao = Math.min(1, -reducao / ESCALA_DB)
      if (barra.current) {
        barra.current.style.width = `${fracao * 100}%`
      }
      if (texto.current) {
        texto.current.textContent =
          reducao < -0.05 ? `${reducao.toFixed(1).replace('-', '−')} dB` : '0 dB'
      }
      quadro = requestAnimationFrame(desenhar)
    }
    quadro = requestAnimationFrame(desenhar)
    return () => cancelAnimationFrame(quadro)
  }, [campo, telemetria])

  return (
    <div title="Redução de ganho agora" style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
      <div
        style={{
          position: 'relative',
          width: 56,
          height: 4,
          borderRadius: 4,
          background: cores.controleRealce,
          overflow: 'hidden',
        }}
      >
        <div
          ref={barra}
          style={{
            position: 'absolute',
            right: 0,
            top: 0,
            bottom: 0,
            width: 0,
            background: cores.alerta,
          }}
        />
      </div>
      <span
        ref={texto}
        style={{
          fontFamily: fontes.numeros,
          fontSize: 11,
          color: cores.textoSuave,
          width: 54,
          textAlign: 'right',
        }}
      >
        0 dB
      </span>
    </div>
  )
}
