import type { ReactNode } from 'react'
import { cores } from '../theme/sistema'

/** Moldura comum: título, explicação curta e, à direita, ações da página. */
export function Pagina({
  titulo,
  descricao,
  acoes,
  children,
}: {
  titulo: string
  descricao: string
  acoes?: ReactNode
  children: ReactNode
}) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
      <div
        style={{
          display: 'flex',
          alignItems: 'flex-end',
          justifyContent: 'space-between',
          gap: 16,
          flexWrap: 'wrap',
        }}
      >
        <div>
          <h1 style={{ margin: 0, fontSize: 22, fontWeight: 750, letterSpacing: -0.4 }}>
            {titulo}
          </h1>
          <p style={{ margin: '4px 0 0', fontSize: 13, color: cores.textoSuave, maxWidth: 720 }}>
            {descricao}
          </p>
        </div>
        {acoes}
      </div>
      {children}
    </div>
  )
}

/** Caixa preta com borda, para agrupar conteúdo. */
export function Caixa({ titulo, children }: { titulo?: string; children: ReactNode }) {
  return (
    <section
      style={{
        background: cores.painel,
        border: `1px solid ${cores.borda}`,
        borderRadius: 16,
        padding: 16,
        display: 'flex',
        flexDirection: 'column',
        gap: 14,
      }}
    >
      {titulo && (
        <h2
          style={{
            margin: 0,
            fontSize: 11,
            letterSpacing: 0.8,
            textTransform: 'uppercase',
            color: cores.textoApagado,
          }}
        >
          {titulo}
        </h2>
      )}
      {children}
    </section>
  )
}
