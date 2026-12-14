import { cores } from '../../../theme/sistema'
import { Dica } from '../Dica'

interface Props<T extends string | number> {
  rotulo: string
  valor: T
  opcoes: ReadonlyArray<{ valor: T; texto: string }>
  aoMudar: (valor: T) => void
  desabilitado?: boolean
  /** Explicação mostrada ao passar o mouse. */
  dica?: string
}

/** Seletor segmentado (ex.: 50/60 Hz, 12/24 dB/oit, RMS/Pico). */
export function Opcoes<T extends string | number>({
  rotulo,
  valor,
  opcoes,
  aoMudar,
  desabilitado,
  dica,
}: Props<T>) {
  return (
    <Dica texto={dica} bloco>
      <div
        style={{
          display: 'flex',
          flexDirection: 'column',
          gap: 6,
          opacity: desabilitado ? 0.45 : 1,
        }}
      >
        <span style={{ fontSize: 11, color: cores.textoSuave }}>{rotulo}</span>
        <div
          role="radiogroup"
          aria-label={rotulo}
          style={{
            display: 'inline-flex',
            background: cores.controle,
            border: `1px solid ${cores.borda}`,
            borderRadius: 8,
            padding: 2,
            gap: 2,
          }}
        >
          {opcoes.map((opcao) => {
            const ativa = opcao.valor === valor
            return (
              <button
                key={String(opcao.valor)}
                type="button"
                aria-pressed={ativa}
                disabled={desabilitado}
                className="mx-foco"
                onClick={() => aoMudar(opcao.valor)}
                style={{
                  flex: 1,
                  border: 'none',
                  borderRadius: 6,
                  padding: '4px 10px',
                  fontSize: 12,
                  cursor: 'pointer',
                  color: ativa ? cores.fundo : cores.textoSuave,
                  background: ativa ? cores.sinal : 'transparent',
                  fontWeight: ativa ? 600 : 500,
                  whiteSpace: 'nowrap',
                }}
              >
                {opcao.texto}
              </button>
            )
          })}
        </div>
      </div>
    </Dica>
  )
}
