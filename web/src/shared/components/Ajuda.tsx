import { HelpCircle } from 'lucide-react'
import { useState } from 'react'
import { cores } from '../../theme/sistema'

/** Botão "?" que abre uma explicação curta logo abaixo. */
export function Ajuda({ texto }: { texto: string }) {
  const [aberta, setAberta] = useState(false)
  return (
    <span style={{ display: 'inline-flex', flexDirection: 'column' }}>
      <button
        type="button"
        className="mx-foco"
        aria-expanded={aberta}
        aria-label="O que é isso?"
        title="O que é isso?"
        onClick={() => setAberta(!aberta)}
        style={{
          background: 'transparent',
          border: 'none',
          padding: 2,
          cursor: 'pointer',
          color: aberta ? cores.sinal : cores.textoApagado,
          display: 'inline-flex',
        }}
      >
        <HelpCircle size={15} />
      </button>
      {aberta && (
        <span
          style={{
            position: 'absolute',
            zIndex: 20,
            marginTop: 24,
            maxWidth: 320,
            padding: '10px 12px',
            borderRadius: 10,
            fontSize: 12,
            lineHeight: 1.55,
            color: cores.texto,
            background: cores.controleRealce,
            border: `1px solid ${cores.bordaForte}`,
            boxShadow: '0 12px 30px rgba(0,0,0,0.6)',
          }}
        >
          {texto}
        </span>
      )}
    </span>
  )
}
