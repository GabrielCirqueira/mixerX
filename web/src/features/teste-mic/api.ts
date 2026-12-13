import { type AjusteMonitor, type VersaoTeste, commands, events } from '../../bindings'

export const apiTesteMic = {
  statusMonitor: () => commands.statusMonitor(),
  definirMonitor: (ajuste: AjusteMonitor) => commands.definirMonitor(ajuste),
  iniciar: () => commands.iniciarTesteMic(),
  estado: () => commands.estadoTesteMic(),
  tocar: (versao: VersaoTeste) => commands.tocarTesteMic(versao),
  escolherVersao: (versao: VersaoTeste) => commands.escolherVersaoTeste(versao),
  parar: () => commands.pararTesteMic(),
  exportar: () => commands.exportarTesteMic(),
}

export const eventosTesteMic = {
  pronto: events.testeMicPronto,
}

export type {
  AjusteMonitor,
  EstadoTeste,
  FonteRetorno,
  MedidasVersao,
  StatusMonitor,
  VersaoTeste,
} from '../../bindings'
