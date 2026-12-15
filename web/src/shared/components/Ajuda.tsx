import { HelpCircle } from 'lucide-react'
import { cores } from '../../theme/sistema'
import { Dica } from './Dica'

export function Ajuda({ texto }: { texto: string }) {
  return (
    <Dica texto={texto}>
      <span
        tabIndex={0}
        aria-label={`O que é isso? ${texto}`}
        className="mx-foco"
        style={{ display: 'inline-flex', padding: 2, color: cores.textoApagado, cursor: 'help' }}
      >
        <HelpCircle size={15} />
      </span>
    </Dica>
  )
}
