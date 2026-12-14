import { Minus, Plus, RotateCcw } from 'lucide-react'
import { useRef } from 'react'
import { cores } from '../../../theme/sistema'
import type { Unidade } from '../../utils/unidades'
import { Dica } from '../Dica'
import { ValorComUnidade } from './ValorComUnidade'
import { type Faixa, dePosicao, paraPosicao, passoDe } from './escala'
import { teclaDeSlider } from './teclado'

export interface PropsFader extends Faixa {
  rotulo: string
  valor: number
  padrao: number
  unidade: Unidade
  casas?: number
  desabilitado?: boolean
  /** Explicação mostrada ao passar o mouse. */
  dica?: string
  aoMudar: (valor: number) => void
}

const ALTURA_TRILHA = 6
const TAMANHO_PINO = 18

function BotaoPasso(props: {
  rotulo: string
  desabilitado?: boolean
  aoClicar: () => void
  children: React.ReactNode
}) {
  return (
    <button
      type="button"
      className="mx-foco"
      aria-label={props.rotulo}
      title={props.rotulo}
      disabled={props.desabilitado}
      onClick={props.aoClicar}
      style={{
        width: 28,
        height: 28,
        flexShrink: 0,
        display: 'grid',
        placeItems: 'center',
        borderRadius: 8,
        border: `1px solid ${cores.borda}`,
        background: cores.controle,
        color: cores.textoSuave,
        cursor: props.desabilitado ? 'default' : 'pointer',
      }}
    >
      {props.children}
    </button>
  )
}

/**
 * Controle deslizante: arrastar ou clicar na trilha, botões − e +, setas do teclado,
 * valor digitável e botão para voltar ao padrão. A roda do mouse não mexe no valor (rolar
 * a página não pode alterar o som sem querer).
 */
export function Fader(props: PropsFader) {
  const { rotulo, valor, padrao, unidade, casas, desabilitado, dica, aoMudar } = props
  const faixa: Faixa = props
  const trilha = useRef<HTMLDivElement>(null)
  const arrastando = useRef(false)
  const posicao = paraPosicao(valor, faixa)
  const zero = props.minimo < 0 && props.maximo > 0 ? paraPosicao(0, faixa) : 0
  const noPadrao = Math.abs(valor - padrao) < props.passo / 2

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
    <Dica texto={dica} bloco>
      <div
        style={{
          display: 'flex',
          flexDirection: 'column',
          gap: 8,
          padding: '10px 12px',
          borderRadius: 10,
          background: 'rgba(255,255,255,0.02)',
          border: `1px solid ${cores.borda}`,
          opacity: desabilitado ? 0.45 : 1,
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <span
            style={{
              flex: 1,
              minWidth: 0,
              fontSize: 12.5,
              color: cores.texto,
              fontWeight: 500,
              whiteSpace: 'nowrap',
              overflow: 'hidden',
              textOverflow: 'ellipsis',
            }}
          >
            {rotulo}
          </span>
          {!noPadrao && !desabilitado && (
            <button
              type="button"
              className="mx-foco"
              aria-label={`Voltar ${rotulo} ao padrão`}
              title="Voltar ao padrão"
              onClick={() => mudar(padrao)}
              style={{
                display: 'grid',
                placeItems: 'center',
                padding: 4,
                border: 'none',
                background: 'transparent',
                color: cores.textoApagado,
                cursor: 'pointer',
              }}
            >
              <RotateCcw size={13} />
            </button>
          )}
          <span style={{ width: 88, flexShrink: 0 }}>
            <ValorComUnidade
              valor={valor}
              unidade={unidade}
              casas={casas}
              minimo={props.minimo}
              maximo={props.maximo}
              rotulo={rotulo}
              aoConfirmar={mudar}
            />
          </span>
        </div>
        <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
          <BotaoPasso
            rotulo={`Diminuir ${rotulo}`}
            desabilitado={desabilitado}
            aoClicar={() => mudar(passoDe(valor, faixa, -1))}
          >
            <Minus size={14} />
          </BotaoPasso>
          <div
            ref={trilha}
            role="slider"
            tabIndex={desabilitado ? -1 : 0}
            aria-label={rotulo}
            aria-valuemin={props.minimo}
            aria-valuemax={props.maximo}
            aria-valuenow={valor}
            aria-disabled={desabilitado}
            className="mx-foco"
            onPointerDown={(evento) => {
              if (evento.button !== 0 || desabilitado) return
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
            style={{
              position: 'relative',
              flex: 1,
              height: 28,
              cursor: desabilitado ? 'default' : 'pointer',
              touchAction: 'none',
              borderRadius: 8,
              outline: 'none',
            }}
          >
            <div
              style={{
                position: 'absolute',
                top: (28 - ALTURA_TRILHA) / 2,
                left: 0,
                right: 0,
                height: ALTURA_TRILHA,
                borderRadius: ALTURA_TRILHA,
                background: cores.controleRealce,
              }}
            />
            <div
              style={{
                position: 'absolute',
                top: (28 - ALTURA_TRILHA) / 2,
                height: ALTURA_TRILHA,
                borderRadius: ALTURA_TRILHA,
                left: `${de * 100}%`,
                width: `${(ate - de) * 100}%`,
                background: desabilitado ? cores.textoApagado : cores.sinal,
              }}
            />
            <div
              style={{
                position: 'absolute',
                top: (28 - TAMANHO_PINO) / 2,
                left: `calc(${posicao * 100}% - ${TAMANHO_PINO / 2}px)`,
                width: TAMANHO_PINO,
                height: TAMANHO_PINO,
                borderRadius: '50%',
                background: cores.texto,
                border: `3px solid ${desabilitado ? cores.textoApagado : cores.sinal}`,
                boxShadow: '0 2px 8px rgba(0,0,0,0.6)',
              }}
            />
          </div>
          <BotaoPasso
            rotulo={`Aumentar ${rotulo}`}
            desabilitado={desabilitado}
            aoClicar={() => mudar(passoDe(valor, faixa, 1))}
          >
            <Plus size={14} />
          </BotaoPasso>
        </div>
      </div>
    </Dica>
  )
}
