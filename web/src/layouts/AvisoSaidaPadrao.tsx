import { AlertTriangle } from 'lucide-react'
import { useSaidas } from '../features/entrada/hooks/useDispositivos'
import { cores } from '../theme/sistema'

export function AvisoSaidaPadrao() {
  const saidas = useSaidas()
  const padrao = saidas.data?.find((saida) => saida.padrao)
  if (!padrao?.caboVirtual) {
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
        <strong>O som do seu PC está indo para o VB-Cable</strong>, por isso você não escuta nada.
        Clique no ícone de som do Windows (perto do relógio) e escolha os seus fones como saída. O
        VB-Cable só deve ser usado pelo MixerX; no Discord, escolha <strong>CABLE Output</strong>{' '}
        como microfone.
      </span>
    </div>
  )
}
