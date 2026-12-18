import { AlertTriangle } from 'lucide-react'
import { useEffect } from 'react'
import { useCaboVirtual, useSaidas } from '../features/entrada/hooks/useDispositivos'
import { cores } from '../theme/sistema'

const RELER_MS = 3000
const NO_WINDOWS = navigator.userAgent.includes('Windows')

export function AvisoSaidaPadrao() {
  const saidas = useSaidas()
  const cabo = useCaboVirtual()
  const relerSaidas = saidas.refetch
  const relerCabo = cabo.refetch

  useEffect(() => {
    const intervalo = window.setInterval(() => {
      void relerSaidas()
      void relerCabo()
    }, RELER_MS)
    return () => window.clearInterval(intervalo)
  }, [relerSaidas, relerCabo])

  const padrao = saidas.data?.find((saida) => saida.padrao)
  const nomeDoCabo = cabo.data?.nome
  // A saída do equalizador do PC também é virtual, mas o som segue para os fones.
  if (!padrao || !nomeDoCabo || padrao.nome !== nomeDoCabo) {
    return null
  }

  return (
    <div
      role="alert"
      style={{
        display: 'flex',
        alignItems: 'flex-start',
        gap: 12,
        padding: '10px 20px',
        background: cores.perigoSuave,
        borderBottom: `1px solid ${cores.perigo}`,
        color: cores.perigo,
        fontSize: 13,
        lineHeight: 1.5,
      }}
    >
      <AlertTriangle size={16} style={{ flexShrink: 0, marginTop: 2 }} />
      <span style={{ color: cores.texto }}>
        {NO_WINDOWS ? (
          <>
            <strong>O som do seu PC está indo para o VB-Cable</strong>, por isso você não escuta
            nada. Clique no ícone de som do Windows (perto do relógio) e escolha os seus fones como
            saída. O VB-Cable só deve ser usado pelo MixerX; no Discord, escolha{' '}
            <strong>CABLE Output</strong> como microfone.
          </>
        ) : (
          <>
            <strong>O som do seu PC está indo para a saída do Discord</strong>, por isso você não
            escuta nada. Nas configurações de som, escolha os seus fones como saída. No Discord,
            escolha <strong>MixerX Microfone</strong>.
          </>
        )}
      </span>
    </div>
  )
}
