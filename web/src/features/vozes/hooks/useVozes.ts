import { useMutation, useQueryClient } from '@tanstack/react-query'
import { avisar } from '../../../shared/components/Notificacoes'
import { useConsulta } from '../../../shared/hooks/useConsulta'
import { type PreferenciasVoz, apiVozes } from '../api'

export const CHAVE_VOZ = ['voz'] as const

export function useVozAtual() {
  return useConsulta(CHAVE_VOZ, apiVozes.atual)
}

/** Troca a voz com resposta imediata na tela (o áudio faz o fade). */
export function useDefinirVoz() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: apiVozes.definir,
    onMutate: (nova) => {
      const anterior = cliente.getQueryData<PreferenciasVoz>(CHAVE_VOZ)
      cliente.setQueryData(CHAVE_VOZ, nova)
      return { anterior }
    },
    onSuccess: (salva) => cliente.setQueryData(CHAVE_VOZ, salva),
    onError: (erro, _nova, contexto) => {
      if (contexto?.anterior) cliente.setQueryData(CHAVE_VOZ, contexto.anterior)
      avisar.erro(erro, 'Não foi possível trocar a voz')
    },
  })
}
