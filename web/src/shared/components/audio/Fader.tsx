import { useRef } from 'react'
import { cores } from '../../../theme/sistema'
import type { Unidade } from '../../utils/unidades'
import { ValorComUnidade } from './ValorComUnidade'
import { type Faixa, dePosicao, paraPosicao } from './escala'
import { rodaDeSlider, teclaDeSlider } from './teclado'

export interface PropsFader extends Faixa {
  rotulo: string
  valor: number
  padrao: number
  unidade: Unidade
  casas?: number
  desabilitado?: boolean
  aoMudar: (valor: number) => void
}

/** Fader horizontal: clicar/arrastar na trilha, roda, setas, duplo clique = padrão. */
export function Fader(props: PropsFader) {
  const { rotulo, valor, padrao, unidade, casas, desabilitado, aoMudar } = props
  const faixa: Faixa = props
  const trilha = useRef<HTMLDivElement>(null)
  const arrastando = useRef(false)
  const posicao = paraPosicao(valor, faixa)
  const zero = props.minimo < 0 && props.maximo > 0 ? paraPosicao(0, faixa) : 0

  const mudar = (novo: number) => {
    if (!desabilitado && novo !== valor) {
      aoMudar(novo)
    }
  }

  const doPonteiro = (x: number) => {
    const caixa = trilha.current?.getBoundingClientRect()
    if (caixa) {
      mudar(dePosicao((x - caixa.left) / caixa.width, faixa))
    }
  }

  const de = Math.min(zero, posicao)
  const ate = Math.max(zero, posicao)

  return (
    <div
      style={{
        display: 'grid',
        gridTemplateColumns: '1fr 84px',
        gap: 10,
        alignItems: 'center',
        opacity: desabilitado ? 0.45 : 1,
      }}
    >
      <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
        <span style={{ fontSize: 11, color: cores.textoSuave }}>{rotulo}</span>
        <div
          ref={trilha}
          role="slider"
          tabIndex={desabilitado ? -1 : 0}
          aria-label={rotulo}
          aria-valuemin={props.minimo}
          aria-valuemax={props.maximo}
          aria-valuenow={valor}
          className="mx-foco"
          title="Arraste, use a roda ou as setas. Duplo clique: padrão."
          onPointerDown={(evento) => {
            if (evento.button !== 0) return
            evento.currentTarget.setPointerCapture(evento.pointerId)
            arrastando.current = true
            doPonteiro(evento.clientX)
          }}
          onPointerMove={(evento) => arrastando.current && doPonteiro(evento.clientX)}
          onPointerUp={() => {
            arrastando.current = false
          }}
          onPointerCancel={() => {
            arrastando.current = false
          }}
          onDoubleClick={() => mudar(padrao)}
          onKeyDown={(evento) => teclaDeSlider(evento, valor, faixa, mudar)}
          onWheel={(evento) => rodaDeSlider(evento, valor, faixa, mudar)}
          style={{
            position: 'relative',
            height: 20,
            cursor: 'ew-resize',
            touchAction: 'none',
            borderRadius: 6,
            outline: 'none',
          }}
        >
          <div
            style={{
              position: 'absolute',
              top: 8,
              left: 0,
              right: 0,
              height: 4,
              borderRadius: 4,
              background: cores.controleRealce,
            }}
          />
          <div
            style={{
              position: 'absolute',
              top: 8,
              height: 4,
              borderRadius: 4,
              left: `${de * 100}%`,
              width: `${(ate - de) * 100}%`,
              background: desabilitado ? cores.textoApagado : cores.sinal,
            }}
          />
          <div
            style={{
              position: 'absolute',
              top: 2,
              left: `calc(${posicao * 100}% - 8px)`,
              width: 16,
              height: 16,
              borderRadius: '50%',
              background: cores.texto,
              boxShadow: '0 0 0 3px rgba(0,0,0,0.8)',
            }}
          />
        </div>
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
