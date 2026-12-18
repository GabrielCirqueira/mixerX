import { events, commands } from '../../bindings'

export const apiAtualizacao = {
  verificar: () => commands.verificarAtualizacao(),
  instalar: () => commands.instalarAtualizacao(),
  concluir: () => commands.concluirAtualizacao(),
}

export const eventosAtualizacao = {
  progresso: events.atualizacaoProgresso,
}

export type { AtualizacaoDisponivel, ProgressoAtualizacao } from '../../bindings'
