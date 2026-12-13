import { events, commands } from '../../bindings'

export const apiMotor = {
  info: () => commands.infoApp(),
  status: () => commands.statusMotor(),
  iniciar: () => commands.iniciarMotor(),
  parar: () => commands.pararMotor(),
  definirBypass: (bypass: boolean) => commands.definirBypassGeral(bypass),
}

export const eventosMotor = {
  estado: events.motorEstado,
  alerta: events.motorAlerta,
}

export type {
  EstadoMotor,
  InfoApp,
  MotorAlerta,
  StatusMotor_Serialize as StatusMotor,
} from '../../bindings'
