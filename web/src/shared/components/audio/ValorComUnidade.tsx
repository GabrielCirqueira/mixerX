import { type KeyboardEvent, useState } from 'react'
import { cores, fontes } from '../../../theme/sistema'
import { type Unidade, formatarValor, lerValor, limitar } from '../../utils/unidades'

interface Props {
  valor: number
  unidade: Unidade
  casas?: number
  minimo: number
  maximo: number
  aoConfirmar: (valor: number) => void
  rotulo: string
}

/** Valor com unidade sempre visível; clique para digitar (Enter confirma, Esc cancela). */
export function ValorComUnidade({
  valor,
  unidade,
  casas,
  minimo,
  maximo,
  aoConfirmar,
  rotulo,
}: Props) {
  const [editando, setEditando] = useState<string | null>(null)

  const confirmar = (texto: string) => {
    const lido = lerValor(texto, unidade)
    if (lido !== null) {
      aoConfirmar(limitar(lido, minimo, maximo))
    }
    setEditando(null)
  }

  const teclar = (evento: KeyboardEvent<HTMLInputElement>) => {
    if (evento.key === 'Enter') {
      confirmar(evento.currentTarget.value)
    } else if (evento.key === 'Escape') {
      setEditando(null)
    }
  }

  const estilo = {
    fontFamily: fontes.numeros,
    fontSize: '12px',
    fontVariantNumeric: 'tabular-nums',
    color: cores.texto,
    width: '100%',
    textAlign: 'center' as const,
    height: '22px',
    borderRadius: '6px',
  }

  if (editando !== null) {
    return (
      <input
        aria-label={`Digitar ${rotulo}`}
        // biome-ignore lint/a11y/noAutofocus: o campo só aparece depois do clique do usuário
        autoFocus
        value={editando}
        onChange={(evento) => setEditando(evento.target.value)}
        onKeyDown={teclar}
        onBlur={(evento) => confirmar(evento.currentTarget.value)}
        onFocus={(evento) => evento.currentTarget.select()}
        style={{
          ...estilo,
          background: cores.fundo,
          border: `1px solid ${cores.sinal}`,
          outline: 'none',
        }}
      />
    )
  }

  return (
    <button
      type="button"
      title="Clique para digitar"
      onClick={() => setEditando(formatarValor(valor, unidade, casas).replace(/[^\d,.\-−k]/g, ''))}
      style={{
        ...estilo,
        background: 'transparent',
        border: '1px solid transparent',
        cursor: 'text',
      }}
    >
      {formatarValor(valor, unidade, casas)}
    </button>
  )
}
