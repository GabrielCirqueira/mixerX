import { useMutation, useQueryClient } from '@tanstack/react-query'
import { avisar } from '../../../shared/components/Notificacoes'
import { useConsulta } from '../../../shared/hooks/useConsulta'
import { useEventoTauri } from '../../../shared/hooks/useEventoTauri'
import {
  type AjusteMonitor,
  type EstadoTeste,
  type VersaoTeste,
  apiTesteMic,
  eventosTesteMic,
} from '../api'

const CHAVE_MONITOR = ['monitor'] as const
const CHAVE_TESTE = ['teste-mic'] as const

export function useStatusMonitor() {
  return useConsulta(CHAVE_MONITOR, apiTesteMic.statusMonitor)
}

export function useDefinirMonitor() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: (ajuste: AjusteMonitor) => apiTesteMic.definirMonitor(ajuste),
    onSuccess: (status) => {
      cliente.setQueryData(CHAVE_MONITOR, status)
      if (status.avisoAltoFalante) {
        avisar.alerta(
          'Use fones de ouvido',
          'Com alto-falantes o microfone capta o monitor e dá microfonia.'
        )
      }
    },
    onError: (erro) => avisar.erro(erro, 'Não foi possível ajustar o monitor'),
  })
}

/** Estado do teste; o evento `teste:pronto` traz o resultado assim que os 10 s acabam. */
export function useEstadoTeste() {
  const cliente = useQueryClient()
  useEventoTauri(eventosTesteMic.pronto, (estado) => {
    cliente.setQueryData(CHAVE_TESTE, estado)
    avisar.sucesso('Teste gravado', 'Ouça o original e o tratado nos fones.')
  })
  return useConsulta(CHAVE_TESTE, apiTesteMic.estado)
}

function useAcaoTeste<A>(executar: (argumento: A) => Promise<EstadoTeste>, falha: string) {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: executar,
    onSuccess: (estado) => cliente.setQueryData(CHAVE_TESTE, estado),
    onError: (erro) => avisar.erro(erro, falha),
  })
}

export const useIniciarTeste = () =>
  useAcaoTeste((_: undefined) => apiTesteMic.iniciar(), 'Não foi possível gravar')
export const useTocarTeste = () =>
  useAcaoTeste((versao: VersaoTeste) => apiTesteMic.tocar(versao), 'Não foi possível tocar')
export const useEscolherVersao = () =>
  useAcaoTeste(
    (versao: VersaoTeste) => apiTesteMic.escolherVersao(versao),
    'Não foi possível trocar a versão'
  )
export const usePararTeste = () =>
  useAcaoTeste((_: undefined) => apiTesteMic.parar(), 'Não foi possível parar')

export function useExportarTeste() {
  return useMutation({
    mutationFn: apiTesteMic.exportar,
    onSuccess: () =>
      avisar.sucesso('Arquivos salvos', 'mixerx-original.wav e mixerx-com-mixerx.wav'),
    onError: (erro) => {
      const codigo = (erro as { codigo?: string } | null)?.codigo
      if (codigo !== 'cancelado') avisar.erro(erro, 'Não foi possível exportar')
    },
  })
}
