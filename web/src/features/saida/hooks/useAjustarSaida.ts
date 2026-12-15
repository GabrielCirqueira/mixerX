import { useQueryClient } from '@tanstack/react-query'
import { avisar } from '../../../shared/components/Notificacoes'
import { type EfeitosSaida, type PresetSaidaAtual, apiSaida } from '../api'
import { CHAVE_PERFIL_SAIDA } from './usePerfisSaida'

let emVoo = false
let pendente: EfeitosSaida | null = null

export function useAjustarSaida() {
  const cliente = useQueryClient()

  const enviar = (efeitos: EfeitosSaida) => {
    emVoo = true
    apiSaida
      .ajustar(efeitos)
      .then((atual) => {
        if (pendente === null) {
          cliente.setQueryData<PresetSaidaAtual>(CHAVE_PERFIL_SAIDA, (anterior) =>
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
        emVoo = false
        const proximo = pendente
        pendente = null
        if (proximo) enviar(proximo)
      })
  }

  return (efeitos: EfeitosSaida) => {
    cliente.setQueryData<PresetSaidaAtual>(CHAVE_PERFIL_SAIDA, (anterior) =>
      anterior ? { ...anterior, alterado: true, preset: { ...anterior.preset, efeitos } } : anterior
    )
    if (emVoo) {
      pendente = efeitos
    } else {
      enviar(efeitos)
    }
  }
}
