import { type PreferenciasVoz_Deserialize, commands } from '../../bindings'

export const apiVozes = {
  atual: () => commands.vozAtual(),
  definir: (preferencias: PreferenciasVoz_Deserialize) => commands.definirVoz(preferencias),
}

export type { PreferenciasVoz_Serialize as PreferenciasVoz, VozEscolhida } from '../../bindings'
