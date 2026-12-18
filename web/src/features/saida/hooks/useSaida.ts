import { useMutation, useQueryClient } from '@tanstack/react-query'
import { useEffect } from 'react'
import { avisar } from '../../../shared/components/Notificacoes'
import { useConsulta } from '../../../shared/hooks/useConsulta'
import { useEventoTauri } from '../../../shared/hooks/useEventoTauri'
import { type StatusSaida, apiSaida, eventosSaida } from '../api'

export const CHAVE_STATUS_SAIDA = ['saida', 'status'] as const

export function useStatusSaida() {
  const cliente = useQueryClient()
  useEventoTauri(eventosSaida.estado, (status) => {
    cliente.setQueryData(CHAVE_STATUS_SAIDA, status)
  })
  return useConsulta(CHAVE_STATUS_SAIDA, apiSaida.status)
}

export function useFontesSom() {
  return useConsulta(['saida', 'fontes'], apiSaida.fontes)
}

export function useFonesSaida() {
  return useConsulta(['saida', 'fones'], apiSaida.fones)
}

export const CHAVE_APLICATIVOS_SAIDA = ['saida', 'aplicativos'] as const

export function useAplicativosSaida(ligado: boolean) {
  const consulta = useConsulta(CHAVE_APLICATIVOS_SAIDA, apiSaida.aplicativos)
  const cliente = useQueryClient()
  useEffect(() => {
    cliente.invalidateQueries({ queryKey: CHAVE_APLICATIVOS_SAIDA })
    if (!ligado) {
      return
    }
    const intervalo = window.setInterval(() => {
      cliente.invalidateQueries({ queryKey: CHAVE_APLICATIVOS_SAIDA })
    }, 2000)
    return () => window.clearInterval(intervalo)
  }, [ligado, cliente])
  return consulta
}

export function useDefinirEqualizadorApp() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: ({ chave, equalizador }: { chave: string; equalizador: boolean }) =>
      apiSaida.definirEqualizadorApp(chave, equalizador),
    onSuccess: (lista) => cliente.setQueryData(CHAVE_APLICATIVOS_SAIDA, lista),
    onError: (erro) => avisar.erro(erro, 'Não foi possível mudar o equalizador deste aplicativo'),
  })
}

export function useEfeitosSaidaPadrao() {
  return useConsulta(['saida', 'padrao'], apiSaida.padrao, true)
}

function useMutacaoStatus<A>(executar: (argumento: A) => Promise<StatusSaida>, titulo: string) {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: executar,
    onSuccess: (status) => cliente.setQueryData(CHAVE_STATUS_SAIDA, status),
    onError: (erro) => {
      avisar.erro(erro, titulo)
      cliente.invalidateQueries({ queryKey: CHAVE_STATUS_SAIDA })
    },
  })
}

export const useIniciarSaida = () =>
  useMutacaoStatus((_: undefined) => apiSaida.iniciar(), 'Não foi possível ligar o som dos fones')
export const usePararSaida = () =>
  useMutacaoStatus((_: undefined) => apiSaida.parar(), 'Não foi possível desligar o som dos fones')
export const useEscolherFonte = () =>
  useMutacaoStatus(apiSaida.escolherFonte, 'Não foi possível trocar a fonte do som')
export const useEscolherFones = () =>
  useMutacaoStatus(apiSaida.escolherFones, 'Não foi possível trocar os fones')
