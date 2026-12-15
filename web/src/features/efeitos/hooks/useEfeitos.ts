import { useQueryClient } from '@tanstack/react-query'
import { avisar } from '../../../shared/components/Notificacoes'
import { useConsulta } from '../../../shared/hooks/useConsulta'
import type { PresetAtual } from '../../presets/api'
import { CHAVE_PRESET_ATUAL } from '../../presets/hooks/usePresets'
import { type AjusteEfeito, type EfeitosPreset, apiEfeitos } from '../api'

export function usePadroesEfeitos() {
  return useConsulta(['efeitos', 'padrao'], apiEfeitos.padrao, true)
}

type Campo = keyof EfeitosPreset

const emVoo = new Set<Campo>()
const pendentes = new Map<Campo, EfeitosPreset[Campo]>()

export function useAjustarEfeito() {
  const cliente = useQueryClient()

  const enviar = (campo: Campo, config: EfeitosPreset[Campo]) => {
    emVoo.add(campo)
    apiEfeitos
      .ajustar({ efeito: campo, config } as AjusteEfeito)
      .then((atual) => {
        if (!pendentes.has(campo)) {
          cliente.setQueryData<PresetAtual>(CHAVE_PRESET_ATUAL, (anterior) =>
            anterior
              ? {
                  ...anterior,
                  alterado: atual.alterado,
                  preset: { ...anterior.preset, id: atual.preset.id, nome: atual.preset.nome },
                }
              : atual
          )
        }
      })
      .catch((erro: unknown) => avisar.erro(erro, 'Não foi possível aplicar o ajuste'))
      .finally(() => {
        emVoo.delete(campo)
        const proximo = pendentes.get(campo)
        if (proximo !== undefined) {
          pendentes.delete(campo)
          enviar(campo, proximo)
        }
      })
  }

  return <C extends Campo>(campo: C, config: EfeitosPreset[C]) => {
    cliente.setQueryData<PresetAtual>(CHAVE_PRESET_ATUAL, (anterior) =>
      anterior
        ? {
            ...anterior,
            alterado: true,
            preset: {
              ...anterior.preset,
              efeitos: { ...anterior.preset.efeitos, [campo]: config },
            },
          }
        : anterior
    )
    if (emVoo.has(campo)) {
      pendentes.set(campo, config)
    } else {
      enviar(campo, config)
    }
  }
}
