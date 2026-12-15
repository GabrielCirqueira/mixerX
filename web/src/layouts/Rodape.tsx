import { useInfoApp } from '../features/motor/hooks/useMotor'
import { SimboloCirqueiraX } from '../shared/components/Logo'
import { cores, fontes } from '../theme/sistema'

/** Rodapé com a versão e a marca d'água "cirqueiraX". */
export function Rodape() {
  const info = useInfoApp()
  return (
    <footer
      style={{
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        gap: 12,
        height: 30,
        padding: '0 16px',
        borderTop: `1px solid ${cores.borda}`,
        background: cores.fundo,
        fontSize: 11,
        color: cores.textoApagado,
      }}
    >
      <span>MixerX {info.data?.versao ?? ''}</span>
      <span
        title="Um sistema da família cirqueiraX"
        style={{ display: 'flex', alignItems: 'center', gap: 6, opacity: 0.45 }}
      >
        <SimboloCirqueiraX tamanho={14} />
        <span
          style={{
            fontFamily: fontes.titulo,
            fontWeight: 800,
            fontSize: 12,
            letterSpacing: '-0.03em',
            color: cores.textoSuave,
          }}
        >
          cirqueiraX
        </span>
      </span>
    </footer>
  )
}
