import { type ConfiguracaoApp_Deserialize, commands } from '../../bindings'

export const apiConfiguracoes = {
  ler: () => commands.lerConfiguracao(),
  salvar: (configuracao: ConfiguracaoApp_Deserialize) => commands.salvarConfiguracao(configuracao),
}

export type { ConfiguracaoApp_Serialize as ConfiguracaoApp } from '../../bindings'
