import { events, type PresetId, commands } from '../../bindings'

export const apiPresets = {
  listar: () => commands.listarPresets(),
  atual: () => commands.presetAtual(),
  prontos: () => commands.perfisProntos(),
  aplicar: (id: PresetId) => commands.aplicarPreset(id),
  salvar: () => commands.salvarPreset(),
  salvarComo: (nome: string) => commands.salvarPresetComo(nome),
  renomear: (id: PresetId, nome: string) => commands.renomearPreset(id, nome),
  duplicar: (id: PresetId) => commands.duplicarPreset(id),
  apagar: (id: PresetId) => commands.apagarPreset(id),
  importar: () => commands.importarPreset(),
  exportar: (id: PresetId) => commands.exportarPreset(id),
}

export const eventosPresets = {
  alterado: events.presetAlterado,
}

export type {
  OrigemPreset,
  EfeitosPreset_Serialize as EfeitosPreset,
  PresetAtual_Serialize as PresetAtual,
  PresetId,
  Preset_Serialize as Preset,
  ResumoPreset,
} from '../../bindings'
