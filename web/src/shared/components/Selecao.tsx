import { ChevronDown } from 'lucide-react'
import { cores } from '../../theme/sistema'

interface Props {
  rotulo: string
  valor: string
  opcoes: ReadonlyArray<{ valor: string; texto: string }>
  aoMudar: (valor: string) => void
  desabilitado?: boolean
  vazio?: string
}

/** `<select>` nativo com o visual do app (acessível e leve). */
export function Selecao({ rotulo, valor, opcoes, aoMudar, desabilitado, vazio }: Props) {
  return (
    <label style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
      <span style={{ fontSize: 11, color: cores.textoSuave }}>{rotulo}</span>
      <span style={{ position: 'relative', display: 'block' }}>
        <select
          className="mx-foco"
          value={valor}
          disabled={desabilitado}
          onChange={(evento) => aoMudar(evento.target.value)}
          style={{
            width: '100%',
            appearance: 'none',
            height: 36,
            padding: '0 32px 0 12px',
            borderRadius: 9,
            background: cores.controle,
            color: cores.texto,
            border: `1px solid ${cores.bordaForte}`,
            fontSize: 13,
            cursor: desabilitado ? 'not-allowed' : 'pointer',
            textOverflow: 'ellipsis',
          }}
        >
          {vazio && valor === '' && <option value="">{vazio}</option>}
          {opcoes.map((opcao) => (
            <option key={opcao.valor} value={opcao.valor} style={{ background: cores.cartao }}>
              {opcao.texto}
            </option>
          ))}
        </select>
        <ChevronDown
          size={16}
          color={cores.textoSuave}
          style={{ position: 'absolute', right: 10, top: 10, pointerEvents: 'none' }}
        />
      </span>
    </label>
  )
}
