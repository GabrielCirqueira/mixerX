import { usePresetAtual } from '../../presets/hooks/usePresets'
import type { ConfigEq, EfeitosPreset } from '../api'
import { CADEIA, type CampoEfeito } from '../definicoes'
import { useAjustarEfeito, usePadroesEfeitos } from '../hooks/useEfeitos'
import { CartaoEfeito } from './CartaoEfeito'
import { ControlesEfeito } from './ControlesEfeito'
import { ControlesEq } from './ControlesEq'

/** Todos os efeitos, na ordem em que o áudio passa por eles. */
export function CadeiaEfeitos({ avancado }: { avancado: boolean }) {
  const atual = usePresetAtual()
  const padroes = usePadroesEfeitos()
  const ajustar = useAjustarEfeito()
  const efeitos = atual.data?.preset.efeitos

  if (!efeitos) {
    return null
  }

  const mudar = (campo: CampoEfeito, config: unknown) =>
    ajustar(campo, config as EfeitosPreset[typeof campo])

  return (
    <div
      style={{
        display: 'grid',
        gridTemplateColumns: 'repeat(auto-fill, minmax(340px, 1fr))',
        gap: 14,
      }}
    >
      {CADEIA.map((definicao, indice) => {
        const config = efeitos[definicao.campo] as unknown as Record<string, unknown>
        const ativo = !definicao.alternavel || config.ativo === true
        const padrao = padroes.data?.[definicao.campo] as unknown as
          | Record<string, unknown>
          | undefined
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
              <ControlesEq
                config={efeitos.eq}
                padrao={padroes.data?.eq as ConfigEq | undefined}
                avancado={avancado}
                aoMudar={(eq) => mudar('eq', eq)}
              />
            ) : (
              <ControlesEfeito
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
  )
}
