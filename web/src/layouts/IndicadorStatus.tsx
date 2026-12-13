import type { EstadoMotor } from '../features/motor/api'
import { useIniciarMotor, useStatusMotor } from '../features/motor/hooks/useMotor'
import { cores } from '../theme/sistema'

function aparencia(estado: EstadoMotor | undefined): {
  cor: string
  texto: string
  detalhe: string
} {
  switch (estado?.tipo) {
    case 'rodando':
      return { cor: cores.sinal, texto: 'Ao vivo', detalhe: 'Sua voz está passando pelo MixerX' }
    case 'iniciando':
      return { cor: cores.alerta, texto: 'Iniciando', detalhe: 'Abrindo o microfone e o VB-Cable' }
    case 'reconectando':
      return {
        cor: cores.alerta,
        texto: 'Reconectando',
        detalhe: `${estado.motivo} (tentativa ${estado.tentativas + 1})`,
      }
    case 'falhou':
      return { cor: cores.perigo, texto: 'Parado', detalhe: estado.motivo }
    default:
      return {
        cor: cores.perigo,
        texto: 'Parado',
        detalhe: 'O áudio não está passando. Clique para ligar.',
      }
  }
}

/** Verde = passando, amarelo = alerta, vermelho = parado. Parado: clique liga. */
export function IndicadorStatus() {
  const status = useStatusMotor()
  const iniciar = useIniciarMotor()
  const estado = status.data?.estado
  const { cor, texto, detalhe } = aparencia(estado)
  const parado = estado?.tipo === 'parado' || estado?.tipo === 'falhou' || !estado

  return (
    <button
      type="button"
      className="mx-foco"
      title={detalhe}
      disabled={!parado || iniciar.isPending}
      onClick={() => iniciar.mutate()}
      style={{
        display: 'inline-flex',
        alignItems: 'center',
        gap: 8,
        height: 32,
        padding: '0 12px',
        borderRadius: 999,
        background: cores.painel,
        border: `1px solid ${cores.bordaForte}`,
        fontSize: 12,
        fontWeight: 600,
        cursor: parado ? 'pointer' : 'default',
        maxWidth: 260,
      }}
    >
      <span
        className={estado?.tipo === 'rodando' ? 'mx-pulso' : undefined}
        style={{
          width: 8,
          height: 8,
          borderRadius: '50%',
          background: cor,
          boxShadow: `0 0 10px ${cor}`,
          flexShrink: 0,
        }}
      />
      {texto}
    </button>
  )
}
