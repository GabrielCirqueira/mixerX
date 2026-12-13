import { events, commands } from '../../bindings'

export const apiEntrada = {
  listarEntradas: () => commands.listarEntradas(),
  listarSaidas: () => commands.listarSaidas(),
  statusCaboVirtual: () => commands.statusCaboVirtual(),
  escolherEntrada: (id: string) => commands.escolherEntrada(id),
  escolherSaida: (id: string) => commands.escolherSaida(id),
}

export const eventosEntrada = {
  desconectado: events.dispositivoDesconectado,
  reconectado: events.dispositivoReconectado,
}

export type {
  Direcao,
  Dispositivo,
  StatusCaboVirtual_Serialize as StatusCaboVirtual,
} from '../../bindings'
