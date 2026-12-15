import { Selecao } from '../../../shared/components/Selecao'
import { Fader, Interruptor } from '../../../shared/components/audio'
import { formatarHertz } from '../../../shared/utils/unidades'
import { cores } from '../../../theme/sistema'
import type { ConfigBandaEq, ConfigEqSaida, TipoBandaConfig } from '../api'

const TIPOS: ReadonlyArray<{ valor: TipoBandaConfig; texto: string }> = [
  { valor: 'prateleira_graves', texto: 'Prateleira graves' },
  { valor: 'sino', texto: 'Sino' },
  { valor: 'prateleira_agudos', texto: 'Prateleira agudos' },
  { valor: 'passa_alta', texto: 'Passa-alta' },
  { valor: 'passa_baixa', texto: 'Passa-baixa' },
  { valor: 'notch', texto: 'Notch' },
]

const temGanho = (tipo: TipoBandaConfig) =>
  tipo === 'sino' || tipo === 'prateleira_graves' || tipo === 'prateleira_agudos'
const num = (valor: number | null | undefined, reserva: number) => valor ?? reserva

interface Props {
  config: ConfigEqSaida
  padrao: ConfigEqSaida | undefined
  avancado: boolean
  aoMudar: (config: ConfigEqSaida) => void
}

export function ControlesEqSaida({ config, padrao, avancado, aoMudar }: Props) {
  const mudarBanda = (indice: number, banda: ConfigBandaEq) => {
    const bandas = config.bandas.map((b, i) =>
      i === indice ? banda : b
    ) as ConfigEqSaida['bandas']
    aoMudar({ ...config, bandas })
  }

  return (
    <div
      style={{
        display: 'grid',
        gridTemplateColumns: `repeat(auto-fill, minmax(${avancado ? 250 : 200}px, 1fr))`,
        gap: 10,
      }}
    >
      {config.bandas.map((banda, indice) => {
        const base = padrao?.bandas[indice]
        const frequencia = num(banda.frequencia_hz, 1000)
        const chave = `banda-${frequencia}-${indice}`
        return (
          <div
            key={chave}
            style={{
              background: cores.fundo,
              border: `1px solid ${cores.borda}`,
              borderRadius: 12,
              padding: 10,
              display: 'flex',
              flexDirection: 'column',
              gap: 8,
              opacity: banda.ativa ? 1 : 0.5,
            }}
          >
            <div style={{ display: 'flex', justifyContent: 'space-between', gap: 6 }}>
              <span style={{ fontSize: 11, color: cores.textoSuave }}>
                {indice + 1} · {formatarHertz(frequencia)}
              </span>
              {avancado && (
                <Interruptor
                  tamanho="p"
                  ligado={banda.ativa}
                  rotulo={`Banda ${indice + 1}`}
                  aoAlternar={(ativa) => mudarBanda(indice, { ...banda, ativa })}
                />
              )}
            </div>
            {avancado && (
              <Selecao
                rotulo="Tipo"
                valor={banda.tipo}
                opcoes={TIPOS}
                aoMudar={(tipo) => mudarBanda(indice, { ...banda, tipo: tipo as TipoBandaConfig })}
              />
            )}
            <Fader
              rotulo="Ganho"
              dica="Quanto subir ou baixar esta faixa de frequência."
              minimo={-18}
              maximo={18}
              passo={0.5}
              unidade="dB"
              valor={num(banda.ganho_db, 0)}
              padrao={num(base?.ganho_db, 0)}
              desabilitado={!temGanho(banda.tipo)}
              aoMudar={(ganho_db) => mudarBanda(indice, { ...banda, ganho_db })}
            />
            {avancado && (
              <>
                <Fader
                  rotulo="Frequência"
                  dica="Centro da faixa que esta banda mexe."
                  minimo={20}
                  maximo={20000}
                  passo={1}
                  unidade="Hz"
                  logaritmica
                  valor={frequencia}
                  padrao={num(base?.frequencia_hz, 1000)}
                  aoMudar={(frequencia_hz) => mudarBanda(indice, { ...banda, frequencia_hz })}
                />
                <Fader
                  rotulo="Largura (Q)"
                  dica="Quão estreita é a banda. Q alto mexe só num pedacinho; Q baixo pega uma faixa larga."
                  minimo={0.1}
                  maximo={10}
                  passo={0.01}
                  unidade="Q"
                  casas={2}
                  logaritmica
                  valor={num(banda.q, Math.SQRT1_2)}
                  padrao={num(base?.q, Math.SQRT1_2)}
                  aoMudar={(q) => mudarBanda(indice, { ...banda, q })}
                />
              </>
            )}
          </div>
        )
      })}
    </div>
  )
}
