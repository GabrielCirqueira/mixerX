import { cores } from '../../../theme/sistema'
import { DESCRICAO_PERFIS } from '../definicoes'
import {
  useAplicarPerfil,
  usePerfilSaidaAtual,
  usePerfisSaidaProntos,
} from '../hooks/usePerfisSaida'

/** Cartões com os perfis de fábrica: um clique aplica. */
export function PerfisProntosSaida() {
  const prontos = usePerfisSaidaProntos()
  const atual = usePerfilSaidaAtual()
  const aplicar = useAplicarPerfil()
  const idAtual = atual.data?.preset.id

  return (
    <div
      style={{
        display: 'grid',
        gridTemplateColumns: 'repeat(auto-fill, minmax(220px, 1fr))',
        gap: 10,
      }}
    >
      {(prontos.data ?? []).map((perfil) => {
        const ativo = perfil.id === idAtual
        return (
          <button
            key={perfil.id}
            type="button"
            className="mx-foco"
            aria-pressed={ativo}
            disabled={aplicar.isPending}
            onClick={() => aplicar.mutate(perfil.id)}
            style={{
              textAlign: 'left',
              padding: 12,
              borderRadius: 12,
              cursor: 'pointer',
              display: 'flex',
              flexDirection: 'column',
              gap: 3,
              background: ativo ? cores.sinalSuave : cores.controle,
              border: `1px solid ${ativo ? cores.sinal : cores.borda}`,
            }}
          >
            <span style={{ fontSize: 13, fontWeight: 600, color: cores.texto }}>{perfil.nome}</span>
            <span style={{ fontSize: 12, lineHeight: 1.4, color: cores.textoSuave }}>
              {DESCRICAO_PERFIS[perfil.id] ?? ''}
            </span>
          </button>
        )
      })}
    </div>
  )
}
