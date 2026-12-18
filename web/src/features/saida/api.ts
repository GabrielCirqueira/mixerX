import {
  events,
  type ConfigAgudosSaida_Deserialize,
  type ConfigEqSaida_Deserialize,
  type ConfigGravesSaida_Deserialize,
  type EfeitosSaida_Deserialize,
  type PresetId,
  commands,
} from '../../bindings'

export const apiSaida = {
  fontes: () => commands.listarFontesSom(),
  fones: () => commands.listarFonesSaida(),
  status: () => commands.statusSaida(),
  iniciar: () => commands.iniciarSaida(),
  parar: () => commands.pararSaida(),
  escolherFonte: (id: string) => commands.escolherFonteSom(id),
  escolherFones: (id: string) => commands.escolherFones(id),
  aplicativos: () => commands.listarAplicativosSaida(),
  definirEqualizadorApp: (chave: string, equalizador: boolean) =>
    commands.definirEqualizadorAplicativo(chave, equalizador),
  ajustar: (efeitos: EfeitosSaida_Deserialize) => commands.ajustarSaida(efeitos),
  bypass: (bypass: boolean) => commands.definirBypassSaida(bypass),
  padrao: () => commands.efeitosSaidaPadrao(),
  resposta: (
    eq: ConfigEqSaida_Deserialize,
    graves: ConfigGravesSaida_Deserialize,
    agudos: ConfigAgudosSaida_Deserialize
  ) => commands.respostaTomSaida(eq, graves, agudos),
}

export const apiPerfisSaida = {
  listar: () => commands.listarPresetsSaida(),
  atual: () => commands.presetSaidaAtual(),
  prontos: () => commands.perfisProntosSaida(),
  aplicar: (id: PresetId) => commands.aplicarPresetSaida(id),
  salvar: () => commands.salvarPresetSaida(),
  salvarComo: (nome: string) => commands.salvarPresetSaidaComo(nome),
  renomear: (id: PresetId, nome: string) => commands.renomearPresetSaida(id, nome),
  duplicar: (id: PresetId) => commands.duplicarPresetSaida(id),
  apagar: (id: PresetId) => commands.apagarPresetSaida(id),
  importar: () => commands.importarPresetSaida(),
  exportar: (id: PresetId) => commands.exportarPresetSaida(id),
}

export const eventosSaida = {
  estado: events.saidaEstado,
  presetAlterado: events.saidaPresetAlterado,
}

export type {
  AplicativoSaida,
  ConfigAgudosSaida_Serialize as ConfigAgudosSaida,
  ConfigBandaEq_Serialize as ConfigBandaEq,
  ConfigCompressorSaida_Serialize as ConfigCompressorSaida,
  ConfigEqSaida_Serialize as ConfigEqSaida,
  ConfigEspacialSaida_Serialize as ConfigEspacialSaida,
  ConfigEstouradoSaida_Serialize as ConfigEstouradoSaida,
  ConfigGanho_Serialize as ConfigGanho,
  ConfigGravesSaida_Serialize as ConfigGravesSaida,
  ConfigLimiterSaida_Serialize as ConfigLimiterSaida,
  Dispositivo,
  EfeitosSaida_Serialize as EfeitosSaida,
  ModoEstouradoConfig,
  OrigemPreset,
  PacoteSaida,
  PresetId,
  PresetSaidaAtual_Serialize as PresetSaidaAtual,
  PresetSaida_Serialize as PresetSaida,
  ResumoPreset,
  StatusSaida_Serialize as StatusSaida,
  TipoBandaConfig,
} from '../../bindings'
