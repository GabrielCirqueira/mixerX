import { type AjusteEfeito_Deserialize, type ConfigEq_Deserialize, commands } from '../../bindings'

export const apiEfeitos = {
  ajustar: (ajuste: AjusteEfeito_Deserialize) => commands.ajustarEfeito(ajuste),
  padrao: () => commands.efeitosPadrao(),
  resposta: (eq: ConfigEq_Deserialize) => commands.respostaEq(eq),
  frequenciasEspectro: () => commands.frequenciasEspectro(),
}

export type {
  AjusteEfeito_Deserialize as AjusteEfeito,
  ConfigBandaEq_Serialize as ConfigBandaEq,
  ConfigCompressor_Serialize as ConfigCompressor,
  ConfigDeEsser_Serialize as ConfigDeEsser,
  ConfigEq_Serialize as ConfigEq,
  ConfigGanho_Serialize as ConfigGanho,
  ConfigGate_Serialize as ConfigGate,
  ConfigLimiter_Serialize as ConfigLimiter,
  ConfigNotch_Serialize as ConfigNotch,
  ConfigPassaAlta_Serialize as ConfigPassaAlta,
  ConfigSupressaoRuido_Serialize as ConfigSupressaoRuido,
  EfeitosPreset_Serialize as EfeitosPreset,
  TipoBandaConfig,
  DeteccaoConfig,
} from '../../bindings'
