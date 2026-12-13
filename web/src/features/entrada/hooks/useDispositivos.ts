import { useMutation, useQueryClient } from '@tanstack/react-query'
import { avisar } from '../../../shared/components/Notificacoes'
import { useConsulta } from '../../../shared/hooks/useConsulta'
import { useEventoTauri } from '../../../shared/hooks/useEventoTauri'
import { CHAVE_STATUS_MOTOR } from '../../motor/hooks/useMotor'
import { apiEntrada, eventosEntrada } from '../api'

const CHAVE = ['dispositivos'] as const

export function useEntradas() {
  return useConsulta([...CHAVE, 'entradas'], apiEntrada.listarEntradas)
}

export function useSaidas() {
  return useConsulta([...CHAVE, 'saidas'], apiEntrada.listarSaidas)
}

export function useCaboVirtual() {
  return useConsulta([...CHAVE, 'cabo'], apiEntrada.statusCaboVirtual)
}

function useEscolher(escolher: (id: string) => ReturnType<typeof apiEntrada.escolherEntrada>) {
  const cliente = useQueryClient()
  return useMutation({
    mutationFn: escolher,
    onSuccess: (status) => {
      cliente.setQueryData(CHAVE_STATUS_MOTOR, status)
      cliente.invalidateQueries({ queryKey: ['configuracao'] })
    },
    onError: (erro) => {
      cliente.invalidateQueries({ queryKey: CHAVE_STATUS_MOTOR })
      avisar.erro(erro, 'Não foi possível abrir o dispositivo')
    },
  })
}

export function useEscolherEntrada() {
  return useEscolher(apiEntrada.escolherEntrada)
}

export function useEscolherSaida() {
  return useEscolher(apiEntrada.escolherSaida)
}

/** Avisa quando um dispositivo some ou volta e atualiza as listas. */
export function useAvisosDispositivo() {
  const cliente = useQueryClient()
  useEventoTauri(eventosEntrada.desconectado, (evento) => {
    cliente.invalidateQueries({ queryKey: CHAVE })
    avisar.alerta(
      evento.direcao === 'entrada' ? 'Microfone desconectado' : 'Saída desconectada',
      `"${evento.nome}" sumiu. O MixerX volta sozinho quando ele reaparecer.`
    )
  })
  useEventoTauri(eventosEntrada.reconectado, (evento) => {
    cliente.invalidateQueries({ queryKey: CHAVE })
    avisar.sucesso('Dispositivo de volta', `"${evento.nome}" reconectado.`)
  })
}
