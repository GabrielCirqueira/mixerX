import { CartaoEfeito } from '../../efeitos/components/CartaoEfeito'
import type { ConfigEqSaida } from '../api'
import { CARTOES_SAIDA, type CampoSaida } from '../definicoes'
import { useAjustarSaida } from '../hooks/useAjustarSaida'
import { usePerfilSaidaAtual } from '../hooks/usePerfisSaida'
import { useEfeitosSaidaPadrao } from '../hooks/useSaida'
import { CartaoControles } from './CartaoControles'
import { ControlesEqSaida } from './ControlesEqSaida'
import { CurvaTom } from './CurvaTom'

type Registro = Record<string, unknown>

/** Todos os efeitos do mixer, na ordem em que o som passa por eles. */
export function CadeiaSaida({ avancado }: { avancado: boolean }) {
  const atual = usePerfilSaidaAtual()
  const padroes = useEfeitosSaidaPadrao()
  const ajustar = useAjustarSaida()
  const efeitos = atual.data?.preset.efeitos
  if (!efeitos) {
    return null
  }

  const mudar = (campo: CampoSaida, config: unknown) =>
    ajustar({ ...efeitos, [campo]: config } as typeof efeitos)

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      <CurvaTom efeitos={efeitos} />
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fill, minmax(340px, 1fr))',
          gap: 14,
        }}
      >
        {CARTOES_SAIDA.map((definicao, indice) => {
          const config = efeitos[definicao.campo] as unknown as Registro
          const ativo = !definicao.alternavel || config.ativo === true
          const padrao = padroes.data?.[definicao.campo] as unknown as Registro | undefined
          const ehEq = definicao.campo === 'eq'
          return (
            <CartaoEfeito
              key={definicao.campo}
              definicao={definicao}
              ordem={indice + 1}
              ativo={ativo}
              largo={ehEq}
              aoAlternar={(ligado) => mudar(definicao.campo, { ...config, ativo: ligado })}
            >
              {ehEq ? (
                <ControlesEqSaida
                  config={efeitos.eq}
                  padrao={padroes.data?.eq as ConfigEqSaida | undefined}
                  avancado={avancado}
                  aoMudar={(eq) => mudar('eq', eq)}
                />
              ) : (
                <CartaoControles
                  definicao={definicao}
                  config={config}
                  padrao={padrao}
                  avancado={avancado}
                  aoMudar={(novo) => mudar(definicao.campo, novo)}
                />
              )}
            </CartaoEfeito>
          )
        })}
      </div>
    </div>
  )
}
