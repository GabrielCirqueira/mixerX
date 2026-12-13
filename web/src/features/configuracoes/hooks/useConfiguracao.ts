import { useMutation, useQueryClient } from '@tanstack/react-query'
import { avisar } from '../../../shared/components/Notificacoes'
import { useConsulta } from '../../../shared/hooks/useConsulta'
import { type ConfiguracaoApp, apiConfiguracoes } from '../api'

const CHAVE = ['configuracao'] as const

export function useConfiguracao() {
  return useConsulta(CHAVE, apiConfiguracoes.ler)
}

export function useSalvarConfiguracao() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: (configuracao: ConfiguracaoApp) => apiConfiguracoes.salvar(configuracao),
    onSuccess: (salva) => cliente.setQueryData(CHAVE, salva),
    onError: (erro) => avisar.erro(erro, 'Não foi possível salvar a configuração'),
  })
}
