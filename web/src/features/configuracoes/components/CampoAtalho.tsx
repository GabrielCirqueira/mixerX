import { type KeyboardEvent, useState } from 'react'
import { cores, fontes } from '../../../theme/sistema'

const MODIFICADORES: Record<string, string> = {
  Control: 'Ctrl',
  Alt: 'Alt',
  Shift: 'Shift',
  Meta: 'Super',
}

/** Converte o evento de teclado no formato do Tauri (`Ctrl+Alt+M`). `null` = só modificadores. */
function combinacao(evento: KeyboardEvent): string | null {
  if (evento.key in MODIFICADORES) return null
  const partes: string[] = []
  if (evento.ctrlKey) partes.push('Ctrl')
  if (evento.altKey) partes.push('Alt')
  if (evento.shiftKey) partes.push('Shift')
  if (evento.metaKey) partes.push('Super')
  const codigo = evento.code
  const tecla = codigo.startsWith('Key')
    ? codigo.slice(3)
    : codigo.startsWith('Digit')
      ? codigo.slice(5)
      : codigo
  partes.push(tecla)
  return partes.join('+')
}

interface Props {
  rotulo: string
  valor: string | null
  conflito: boolean
  aoMudar: (valor: string | null) => void
}

/** Clique e pressione a combinação; Esc cancela, Backspace limpa. */
export function CampoAtalho({ rotulo, valor, conflito, aoMudar }: Props) {
  const [gravando, setGravando] = useState(false)

  const teclar = (evento: KeyboardEvent<HTMLButtonElement>) => {
    if (!gravando) return
    evento.preventDefault()
    if (evento.key === 'Escape') {
      setGravando(false)
      return
    }
    if (evento.key === 'Backspace' || evento.key === 'Delete') {
      aoMudar(null)
      setGravando(false)
      return
    }
    const texto = combinacao(evento)
    if (texto) {
      aoMudar(texto)
      setGravando(false)
    }
  }

  return (
    <div
      style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 12 }}
    >
      <span style={{ fontSize: 13 }}>{rotulo}</span>
      <button
        type="button"
        className="mx-foco"
        onClick={() => setGravando(true)}
        onBlur={() => setGravando(false)}
        onKeyDown={teclar}
        title="Clique e pressione a combinação. Backspace limpa."
        style={{
          minWidth: 130,
          height: 30,
          padding: '0 10px',
          borderRadius: 8,
          fontFamily: fontes.numeros,
          fontSize: 12,
          cursor: 'pointer',
          background: gravando ? cores.sinalSuave : cores.controle,
          color: conflito ? cores.perigo : valor ? cores.texto : cores.textoApagado,
          border: `1px solid ${conflito ? cores.perigo : gravando ? cores.sinal : cores.bordaForte}`,
        }}
      >
        {gravando ? 'Pressione…' : (valor ?? 'Nenhum')}
      </button>
    </div>
  )
}
