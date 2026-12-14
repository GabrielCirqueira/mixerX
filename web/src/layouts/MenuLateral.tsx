import { cores } from '../theme/sistema'
import { PAGINAS, useNavegacao } from './navegacao'

/** Menu da esquerda: uma página por assunto. */
export function MenuLateral({ compacto = false }: { compacto?: boolean }) {
  const { pagina, ir } = useNavegacao()
  return (
    <nav
      aria-label="Páginas"
      style={{
        display: 'flex',
        flexDirection: 'column',
        gap: 4,
        padding: compacto ? 8 : 12,
        borderRight: `1px solid ${cores.borda}`,
        background: cores.fundo,
        overflowY: 'auto',
      }}
    >
      {PAGINAS.map((item) => {
        const ativa = item.pagina === pagina
        const Icone = item.icone
        return (
          <button
            key={item.pagina}
            type="button"
            className="mx-foco"
            aria-current={ativa ? 'page' : undefined}
            title={compacto ? `${item.titulo}: ${item.descricao}` : item.descricao}
            aria-label={item.titulo}
            onClick={() => ir(item.pagina)}
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 12,
              width: '100%',
              justifyContent: compacto ? 'center' : 'flex-start',
              padding: compacto ? '12px 0' : '10px 12px',
              borderRadius: 10,
              border: 'none',
              textAlign: 'left',
              cursor: 'pointer',
              background: ativa ? cores.controle : 'transparent',
              color: ativa ? cores.texto : cores.textoSuave,
              boxShadow: ativa ? `inset 3px 0 0 ${cores.sinal}` : 'none',
              transition: 'background 120ms, color 120ms',
            }}
          >
            <Icone
              size={18}
              color={ativa ? cores.sinal : cores.textoSuave}
              style={{ flexShrink: 0 }}
            />
            {!compacto && (
              <span style={{ display: 'flex', flexDirection: 'column', minWidth: 0 }}>
                <span style={{ fontSize: 13, fontWeight: ativa ? 650 : 500 }}>{item.titulo}</span>
                <span
                  style={{
                    fontSize: 11,
                    color: cores.textoApagado,
                    whiteSpace: 'nowrap',
                    overflow: 'hidden',
                    textOverflow: 'ellipsis',
                  }}
                >
                  {item.descricao}
                </span>
              </span>
            )}
          </button>
        )
      })}
    </nav>
  )
}
