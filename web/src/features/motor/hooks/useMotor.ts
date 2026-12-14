import { useMutation, useQueryClient } from '@tanstack/react-query'
import { avisar } from '../../../shared/components/Notificacoes'
import { useConsulta } from '../../../shared/hooks/useConsulta'
import { useEventoTauri } from '../../../shared/hooks/useEventoTauri'
import { type StatusMotor, apiMotor, eventosMotor } from '../api'

export const CHAVE_STATUS_MOTOR = ['motor', 'status'] as const

/** Status do motor, mantido em dia pelo evento `motor:estado`. */
export function useStatusMotor() {
  const cliente = useQueryClient()
  useEventoTauri(eventosMotor.estado, (status) => {
    cliente.setQueryData(CHAVE_STATUS_MOTOR, status)
  })
  return useConsulta(CHAVE_STATUS_MOTOR, apiMotor.status)
}

export function useInfoApp() {
  return useConsulta(['app', 'info'], apiMotor.info, true)
}

function useMutacaoStatus(executar: () => Promise<StatusMotor>, titulo: string) {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: executar,
    onSuccess: (status) => cliente.setQueryData(CHAVE_STATUS_MOTOR, status),
    onError: (erro) => avisar.erro(erro, titulo),
  })
}

export function useIniciarMotor() {
  return useMutacaoStatus(apiMotor.iniciar, 'Não foi possível ligar o áudio')
}

export function usePararMotor() {
  return useMutacaoStatus(apiMotor.parar, 'Não foi possível parar o áudio')
}

export function useBypassGeral() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: apiMotor.definirBypass,
    onSuccess: (status) => {
      cliente.setQueryData(CHAVE_STATUS_MOTOR, status)
      cliente.invalidateQueries({ queryKey: ['presets', 'atual'] })
    },
    onError: (erro) => avisar.erro(erro, 'Não foi possível alternar o bypass'),
  })
}

/** Avisos do motor (CPU alta, efeito isolado) viram toasts. */
export function useAlertasMotor() {
  const cliente = useQueryClient()
  useEventoTauri(eventosMotor.alerta, (alerta) => {
    if (alerta.tipo === 'microfonia') {
      // O monitor foi desligado pelo motor: atualiza o interruptor e o "Ouvir minha voz".
      cliente.invalidateQueries({ queryKey: ['monitor'] })
      avisar.alerta('Microfonia detectada', alerta.mensagem, 20000)
      return
    }
    avisar.alerta('Atenção', alerta.mensagem)
  })
}

export function useMudo() {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: apiMotor.definirMudo,
    onSuccess: (status) => cliente.setQueryData(CHAVE_STATUS_MOTOR, status),
    onError: (erro) => avisar.erro(erro, 'Não foi possível mutar'),
  })
}
