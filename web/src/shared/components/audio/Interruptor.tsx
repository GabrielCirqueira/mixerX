import { cores } from '../../../theme/sistema'

interface Props {
  ligado: boolean
  rotulo: string
  aoAlternar: (ligado: boolean) => void
  desabilitado?: boolean
  tamanho?: 'p' | 'm'
}

/** Interruptor liga/desliga acessível (`role="switch"`, Espaço/Enter). */
export function Interruptor({ ligado, rotulo, aoAlternar, desabilitado, tamanho = 'm' }: Props) {
  const largura = tamanho === 'p' ? 30 : 38
  const altura = tamanho === 'p' ? 18 : 22
  const bola = altura - 6
  return (
    <button
      type="button"
      role="switch"
      aria-checked={ligado}
      aria-label={rotulo}
      title={rotulo}
      disabled={desabilitado}
      onClick={() => aoAlternar(!ligado)}
      className="mx-foco"
      style={{
        position: 'relative',
        width: largura,
        height: altura,
        flexShrink: 0,
        borderRadius: altura,
        border: `1px solid ${ligado ? cores.sinal : cores.bordaForte}`,
        background: ligado ? cores.sinalSuave : cores.controle,
        cursor: desabilitado ? 'not-allowed' : 'pointer',
        opacity: desabilitado ? 0.5 : 1,
        transition: 'background 120ms, border-color 120ms',
        padding: 0,
      }}
    >
      <span
        style={{
          position: 'absolute',
          top: 2,
          left: ligado ? largura - bola - 4 : 2,
          width: bola,
          height: bola,
          borderRadius: '50%',
          background: ligado ? cores.sinal : cores.textoSuave,
          transition: 'left 120ms, background 120ms',
          boxShadow: ligado ? `0 0 10px ${cores.sinal}` : 'none',
        }}
      />
    </button>
  )
}
