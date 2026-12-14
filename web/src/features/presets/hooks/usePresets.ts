import { useMutation, useQueryClient } from '@tanstack/react-query'
import { avisar } from '../../../shared/components/Notificacoes'
import { useConsulta } from '../../../shared/hooks/useConsulta'
import { useEventoTauri } from '../../../shared/hooks/useEventoTauri'
import { CHAVE_STATUS_MOTOR } from '../../motor/hooks/useMotor'
import { type PresetAtual, apiPresets, eventosPresets } from '../api'

export const CHAVE_PRESETS = ['presets'] as const
export const CHAVE_PRESET_ATUAL = ['presets', 'atual'] as const
const CHAVE_LISTA = ['presets', 'lista'] as const

/** O preset tocando, mantido em dia pelo evento `preset:alterado`. */
export function usePresetAtual() {
  const cliente = useQueryClient()
  useEventoTauri(eventosPresets.alterado, (atual) => {
    cliente.setQueryData(CHAVE_PRESET_ATUAL, atual)
    cliente.invalidateQueries({ queryKey: CHAVE_LISTA })
  })
  return useConsulta(CHAVE_PRESET_ATUAL, apiPresets.atual)
}

/** Os perfis prontos completos (não mudam durante a execução). */
export function usePerfisProntos() {
  return useConsulta(['presets', 'prontos'], apiPresets.prontos, true)
}

export function useListaPresets() {
  return useConsulta(CHAVE_LISTA, apiPresets.listar)
}

/** Mutação que devolve o preset atual: atualiza o cache e a lista. */
function useMutacaoPreset<A>(
  executar: (argumento: A) => Promise<PresetAtual>,
  falha: string,
  sucesso?: string
) {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: executar,
    onSuccess: (atual) => {
      cliente.setQueryData(CHAVE_PRESET_ATUAL, atual)
      cliente.invalidateQueries({ queryKey: CHAVE_LISTA })
      cliente.invalidateQueries({ queryKey: CHAVE_STATUS_MOTOR })
      if (sucesso) avisar.sucesso(sucesso)
    },
    onError: (erro) => avisar.erro(erro, falha),
  })
}

export const usarAplicarPreset = () =>
  useMutacaoPreset(apiPresets.aplicar, 'Não foi possível trocar de preset')
export const usarSalvarPreset = () =>
  useMutacaoPreset((_: undefined) => apiPresets.salvar(), 'Não foi possível salvar', 'Preset salvo')
export const usarSalvarComo = () =>
  useMutacaoPreset(apiPresets.salvarComo, 'Não foi possível salvar', 'Preset criado')
export const usarRenomear = () =>
  useMutacaoPreset(
    ({ id, nome }: { id: string; nome: string }) => apiPresets.renomear(id, nome),
    'Não foi possível renomear',
    'Preset renomeado'
  )
export const usarApagar = () =>
  useMutacaoPreset(apiPresets.apagar, 'Não foi possível apagar', 'Preset apagado')

export function usarDuplicar() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: apiPresets.duplicar,
    onSuccess: (copia) => {
      cliente.invalidateQueries({ queryKey: CHAVE_LISTA })
      avisar.sucesso('Cópia criada', copia.nome)
    },
    onError: (erro) => avisar.erro(erro, 'Não foi possível duplicar'),
  })
}

export function usarImportar() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: apiPresets.importar,
    onSuccess: (novo) => {
      cliente.invalidateQueries({ queryKey: CHAVE_LISTA })
      avisar.sucesso('Preset importado', novo.nome)
    },
    onError: (erro) => {
      if (!ehCancelamento(erro)) avisar.erro(erro, 'Não foi possível importar')
    },
  })
}

export function usarExportar() {
  return useMutation({
    mutationFn: apiPresets.exportar,
    onSuccess: () => avisar.sucesso('Preset exportado'),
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
