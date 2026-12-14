import { AlertTriangle, RefreshCw } from 'lucide-react'
import { useIniciarMotor, useStatusMotor } from '../features/motor/hooks/useMotor'
import { Botao } from '../shared/components/Botao'
import { cores } from '../theme/sistema'

/** Faixa persistente enquanto o áudio está caído (reconectando sozinho ou falhou). */
export function BannerAudio() {
  const status = useStatusMotor()
  const iniciar = useIniciarMotor()
  const estado = status.data?.estado
  if (estado?.tipo !== 'reconectando' && estado?.tipo !== 'falhou') {
    return null
  }
  const reconectando = estado.tipo === 'reconectando'
  const semCabo = estado.motivo.includes('VB-Cable')
  const cor = reconectando ? cores.alerta : cores.perigo
  return (
    <div
      aria-live="polite"
      style={{
        display: 'flex',
        alignItems: 'center',
        gap: 12,
        padding: '10px 20px',
        background: reconectando ? cores.alertaSuave : cores.perigoSuave,
        borderBottom: `1px solid ${cor}`,
        color: cor,
        fontSize: 13,
      }}
    >
      {reconectando ? <RefreshCw size={16} className="mx-girar" /> : <AlertTriangle size={16} />}
      <span style={{ flex: 1, color: cores.texto }}>
        {semCabo ? (
          <>
            O VB-Cable não está instalado: é ele que leva a sua voz ao Discord.{' '}
            <a
              href="https://vb-audio.com/Cable/"
              target="_blank"
              rel="noreferrer"
              style={{ color: cores.alerta, fontWeight: 600 }}
            >
              Baixar VB-Cable
            </a>
            <span style={{ color: cores.textoSuave }}>
              {' '}
              · Para testar agora, escolha os seus fones em{' '}
              <strong>Entrada e saída → Enviar para</strong>.
            </span>
          </>
        ) : (
          estado.motivo
        )}
        {reconectando && (
          <span style={{ color: cores.textoSuave }}>
            {' '}
            · seu microfone está mudo no Discord até voltar.
          </span>
        )}
      </span>
      <Botao compacto onClick={() => iniciar.mutate()} disabled={iniciar.isPending}>
        Tentar agora
      </Botao>
    </div>
  )
}
