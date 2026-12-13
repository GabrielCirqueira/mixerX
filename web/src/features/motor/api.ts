import { events, commands } from '../../bindings'

export const apiMotor = {
  info: () => commands.infoApp(),
  status: () => commands.statusMotor(),
  iniciar: () => commands.iniciarMotor(),
  parar: () => commands.pararMotor(),
  definirBypass: (bypass: boolean) => commands.definirBypassGeral(bypass),
  definirMudo: (mudo: boolean) => commands.definirMudo(mudo),
  confirmarAvisoBandeja: () => commands.confirmarAvisoBandeja(),
  sair: () => commands.sairDoApp(),
}

export const eventosMotor = {
  estado: events.motorEstado,
  alerta: events.motorAlerta,
  paraBandeja: events.janelaParaBandeja,
}

export type {
  EstadoMotor,
  InfoApp,
  MotorAlerta,
  StatusMotor_Serialize as StatusMotor,
} from '../../bindings'
