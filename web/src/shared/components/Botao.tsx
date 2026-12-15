import type { ButtonHTMLAttributes, ReactNode } from 'react'
import { cores } from '../../theme/sistema'

type Variante = 'primario' | 'secundario' | 'perigo' | 'fantasma'

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  variante?: Variante
  icone?: ReactNode
  compacto?: boolean
}

const estilos: Record<Variante, { fundo: string; texto: string; borda: string }> = {
  primario: { fundo: cores.marca, texto: '#ffffff', borda: cores.marca },
  secundario: { fundo: cores.controle, texto: cores.texto, borda: cores.bordaForte },
  perigo: { fundo: cores.perigoSuave, texto: cores.perigo, borda: 'rgba(255,77,97,0.4)' },
  fantasma: { fundo: 'transparent', texto: cores.textoSuave, borda: 'transparent' },
}

/** Botão do MixerX (padrão CirqueiraX: verde da marca no principal, grafite nos demais). */
export function Botao({
  variante = 'secundario',
  icone,
  compacto,
  children,
  style,
  ...resto
}: Props) {
  const estilo = estilos[variante]
  return (
    <button
      type="button"
      className={`mx-foco mx-botao mx-botao-${variante}`}
      {...resto}
      style={{
        display: 'inline-flex',
        alignItems: 'center',
        justifyContent: 'center',
        gap: 8,
        height: compacto ? 30 : 36,
        padding: children ? (compacto ? '0 10px' : '0 14px') : 0,
        width: children ? undefined : compacto ? 30 : 36,
        borderRadius: 10,
        fontSize: 13,
        fontWeight: 600,
        cursor: resto.disabled ? 'not-allowed' : 'pointer',
        opacity: resto.disabled ? 0.5 : 1,
        background: estilo.fundo,
        color: estilo.texto,
        border: `1px solid ${estilo.borda}`,
        whiteSpace: 'nowrap',
        ...style,
      }}
    >
      {icone}
      {children}
    </button>
  )
}
