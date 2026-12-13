import { useRef } from 'react'
import { cores } from '../../../theme/sistema'
import type { Unidade } from '../../utils/unidades'
import { ValorComUnidade } from './ValorComUnidade'
import { type Faixa, dePosicao, paraPosicao } from './escala'
import { rodaDeSlider, teclaDeSlider } from './teclado'
import { useArrasto } from './useArrasto'

export interface PropsKnob extends Faixa {
  rotulo: string
  valor: number
  padrao: number
  unidade: Unidade
  casas?: number
  desabilitado?: boolean
  tamanho?: number
  aoMudar: (valor: number) => void
}

const VARREDURA = 270
const INICIO = -135

function ponto(cx: number, cy: number, raio: number, graus: number) {
  const radianos = ((graus - 90) * Math.PI) / 180
  return { x: cx + raio * Math.cos(radianos), y: cy + raio * Math.sin(radianos) }
}

function arco(cx: number, cy: number, raio: number, de: number, ate: number) {
  const [a, b] = de <= ate ? [de, ate] : [ate, de]
  const p1 = ponto(cx, cy, raio, a)
  const p2 = ponto(cx, cy, raio, b)
  const grande = b - a > 180 ? 1 : 0
  return `M ${p1.x} ${p1.y} A ${raio} ${raio} 0 ${grande} 1 ${p2.x} ${p2.y}`
}

/**
 * Botão giratório: arrastar na vertical (Shift = fino), roda do mouse, setas do teclado,
 * duplo clique volta ao padrão e clique no valor para digitar.
 */
export function Knob(props: PropsKnob) {
  const { rotulo, valor, padrao, unidade, casas, desabilitado, aoMudar, tamanho = 56 } = props
  const faixa: Faixa = props
  const posicaoInicial = useRef(0)
  const posicao = paraPosicao(valor, faixa)

  const mudar = (novo: number) => {
    if (!desabilitado && novo !== valor) {
      aoMudar(novo)
    }
  }

  const arrasto = useArrasto((deslocamento, fino) => {
    mudar(dePosicao(posicaoInicial.current + deslocamento / (fino ? 900 : 180), faixa))
  }, 'y')

  const bipolar = props.minimo < 0 && props.maximo > 0 && !props.logaritmica
  const origem = INICIO + (bipolar ? paraPosicao(0, faixa) : 0) * VARREDURA
  const angulo = INICIO + posicao * VARREDURA
  const c = tamanho / 2
  const raio = c - 5
  const ponteiro = ponto(c, c, raio - 9, angulo)
  const corAtiva = desabilitado ? cores.textoApagado : cores.sinal

  return (
    <div
      style={{
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        gap: 4,
        width: tamanho + 28,
        opacity: desabilitado ? 0.45 : 1,
      }}
    >
      <span style={{ fontSize: 11, color: cores.textoSuave, letterSpacing: 0.2 }}>{rotulo}</span>
      <div
        role="slider"
        tabIndex={desabilitado ? -1 : 0}
        aria-label={rotulo}
        aria-valuemin={props.minimo}
        aria-valuemax={props.maximo}
        aria-valuenow={valor}
        aria-disabled={desabilitado}
        title="Arraste, use a roda ou as setas. Duplo clique: padrão."
        onPointerDown={(evento) => {
          posicaoInicial.current = posicao
          arrasto.onPointerDown(evento)
        }}
        onPointerMove={arrasto.onPointerMove}
        onPointerUp={arrasto.onPointerUp}
        onPointerCancel={arrasto.onPointerCancel}
        onDoubleClick={() => mudar(padrao)}
        onKeyDown={(evento) => teclaDeSlider(evento, valor, faixa, mudar)}
        onWheel={(evento) => rodaDeSlider(evento, valor, faixa, mudar)}
        style={{
          width: tamanho,
          height: tamanho,
          cursor: desabilitado ? 'default' : 'ns-resize',
          touchAction: 'none',
          outline: 'none',
          borderRadius: '50%',
        }}
        className="mx-foco"
      >
        <svg width={tamanho} height={tamanho} aria-hidden="true">
          <path
            d={arco(c, c, raio, INICIO, INICIO + VARREDURA)}
            stroke={cores.controleRealce}
            strokeWidth={4}
            fill="none"
            strokeLinecap="round"
          />
          {Math.abs(angulo - origem) > 0.5 && (
            <path
              d={arco(c, c, raio, origem, angulo)}
              stroke={corAtiva}
              strokeWidth={4}
              fill="none"
              strokeLinecap="round"
            />
          )}
          <circle cx={c} cy={c} r={raio - 7} fill={cores.controle} stroke={cores.bordaForte} />
          <line
            x1={c}
            y1={c}
            x2={ponteiro.x}
            y2={ponteiro.y}
            stroke={cores.texto}
            strokeWidth={2.5}
            strokeLinecap="round"
          />
        </svg>
      </div>
      <ValorComUnidade
        valor={valor}
        unidade={unidade}
        casas={casas}
        minimo={props.minimo}
        maximo={props.maximo}
        rotulo={rotulo}
        aoConfirmar={mudar}
      />
    </div>
  )
}
