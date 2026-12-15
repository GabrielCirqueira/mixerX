import { useMutation, useQueryClient } from '@tanstack/react-query'
import { avisar } from '../../../shared/components/Notificacoes'
import { useConsulta } from '../../../shared/hooks/useConsulta'
import { useEventoTauri } from '../../../shared/hooks/useEventoTauri'
import { type PresetSaidaAtual, apiPerfisSaida, apiSaida, eventosSaida } from '../api'
import { CHAVE_STATUS_SAIDA } from './useSaida'

export const CHAVE_PERFIL_SAIDA = ['saida', 'perfil'] as const
const CHAVE_LISTA = ['saida', 'perfis', 'lista'] as const

export function usePerfilSaidaAtual() {
  const cliente = useQueryClient()
  useEventoTauri(eventosSaida.presetAlterado, (atual) => {
    cliente.setQueryData(CHAVE_PERFIL_SAIDA, atual)
    cliente.invalidateQueries({ queryKey: CHAVE_LISTA })
  })
  return useConsulta(CHAVE_PERFIL_SAIDA, apiPerfisSaida.atual)
}

export function usePerfisSaidaProntos() {
  return useConsulta(['saida', 'perfis', 'prontos'], apiPerfisSaida.prontos, true)
}

export function useListaPerfisSaida() {
  return useConsulta(CHAVE_LISTA, apiPerfisSaida.listar)
}

function useMutacaoPerfil<A>(
  executar: (argumento: A) => Promise<PresetSaidaAtual>,
  falha: string,
  sucesso?: string
) {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: executar,
    onSuccess: (atual) => {
      cliente.setQueryData(CHAVE_PERFIL_SAIDA, atual)
      cliente.invalidateQueries({ queryKey: CHAVE_LISTA })
      cliente.invalidateQueries({ queryKey: CHAVE_STATUS_SAIDA })
      if (sucesso) avisar.sucesso(sucesso)
    },
    onError: (erro) => avisar.erro(erro, falha),
  })
}

export const useAplicarPerfil = () =>
  useMutacaoPerfil(apiPerfisSaida.aplicar, 'Não foi possível trocar de perfil')
export const useSalvarPerfil = () =>
  useMutacaoPerfil(
    (_: undefined) => apiPerfisSaida.salvar(),
    'Não foi possível salvar',
    'Perfil salvo'
  )
export const useSalvarPerfilComo = () =>
  useMutacaoPerfil(apiPerfisSaida.salvarComo, 'Não foi possível salvar', 'Perfil criado')
export const useRenomearPerfil = () =>
  useMutacaoPerfil(
    ({ id, nome }: { id: string; nome: string }) => apiPerfisSaida.renomear(id, nome),
    'Não foi possível renomear',
    'Perfil renomeado'
  )
export const useApagarPerfil = () =>
  useMutacaoPerfil(apiPerfisSaida.apagar, 'Não foi possível apagar', 'Perfil apagado')
export const useBypassSaida = () =>
  useMutacaoPerfil(apiSaida.bypass, 'Não foi possível contornar os efeitos')

export function useDuplicarPerfil() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: apiPerfisSaida.duplicar,
    onSuccess: (copia) => {
      cliente.invalidateQueries({ queryKey: CHAVE_LISTA })
      avisar.sucesso('Cópia criada', copia.nome)
    },
    onError: (erro) => avisar.erro(erro, 'Não foi possível duplicar'),
  })
}

export function useImportarPerfil() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: apiPerfisSaida.importar,
    onSuccess: (novo) => {
      cliente.invalidateQueries({ queryKey: CHAVE_LISTA })
      avisar.sucesso('Perfil importado', novo.nome)
    },
    onError: (erro) => {
      if (!ehCancelamento(erro)) avisar.erro(erro, 'Não foi possível importar')
    },
  })
}

export function useExportarPerfil() {
  return useMutation({
    mutationFn: apiPerfisSaida.exportar,
    onSuccess: () => avisar.sucesso('Perfil exportado'),
    onError: (erro) => {
      if (!ehCancelamento(erro)) avisar.erro(erro, 'Não foi possível exportar')
    },
  })
}

function ehCancelamento(erro: unknown): boolean {
  return (
    typeof erro === 'object' &&
    erro !== null &&
    (erro as { codigo?: string }).codigo === 'cancelado'
  )
}
