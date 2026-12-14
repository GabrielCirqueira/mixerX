import { Selecao } from '../../../shared/components/Selecao'
import { Interruptor, Knob } from '../../../shared/components/audio'
import { formatarHertz } from '../../../shared/utils/unidades'
import { cores } from '../../../theme/sistema'
import { ajudaDe } from '../ajudas'
import type { ConfigBandaEq, ConfigEq, TipoBandaConfig } from '../api'
import { CurvaEq } from '../eq/CurvaEq'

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
  config: ConfigEq
  padrao: ConfigEq | undefined
  avancado: boolean
  aoMudar: (config: ConfigEq) => void
}

/** 6 bandas: no modo simples, só o ganho de cada uma; no avançado, tudo por banda. */
export function ControlesEq({ config, padrao, avancado, aoMudar }: Props) {
  const mudarBanda = (indice: number, banda: ConfigBandaEq) => {
    const bandas = config.bandas.map((b, i) => (i === indice ? banda : b)) as ConfigEq['bandas']
    aoMudar({ ...config, bandas })
  }

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      <CurvaEq config={config} aoMudarBanda={mudarBanda} />
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: `repeat(auto-fill, minmax(${avancado ? 280 : 220}px, 1fr))`,
          gap: 10,
        }}
      >
        {config.bandas.map((banda, indice) => {
          const base = padrao?.bandas[indice]
          const frequencia = num(banda.frequencia_hz, 1000)
          const chave = `banda-${indice}`
          return (
            <div
              key={chave}
              style={{
                background: cores.fundo,
                border: `1px solid ${cores.borda}`,
                borderRadius: 12,
                padding: avancado ? 12 : 8,
                display: 'flex',
                flexDirection: 'column',
                alignItems: 'center',
                gap: 8,
                opacity: banda.ativa ? 1 : 0.5,
              }}
            >
              <div
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  width: '100%',
                  gap: 6,
                }}
              >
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
                <div style={{ width: '100%' }}>
                  <Selecao
                    rotulo="Tipo"
                    valor={banda.tipo}
                    opcoes={TIPOS}
                    aoMudar={(tipo) =>
                      mudarBanda(indice, { ...banda, tipo: tipo as TipoBandaConfig })
                    }
                  />
                </div>
              )}
              <div style={{ display: 'flex', flexDirection: 'column', gap: 8, width: '100%' }}>
                <Knob
                  rotulo="Ganho"
                  dica={ajudaDe('eq', 'ganho_db')}
                  minimo={-18}
                  maximo={18}
                  passo={0.5}
                  unidade="dB"
                  tamanho={avancado ? 48 : 52}
                  valor={num(banda.ganho_db, 0)}
                  padrao={num(base?.ganho_db, 0)}
                  desabilitado={!temGanho(banda.tipo)}
                  aoMudar={(ganho_db) => mudarBanda(indice, { ...banda, ganho_db })}
                />
                {avancado && (
                  <>
                    <Knob
                      rotulo="Frequência"
                      dica={ajudaDe('eq', 'frequencia_hz')}
                      minimo={20}
                      maximo={20000}
                      passo={1}
                      unidade="Hz"
                      logaritmica
                      tamanho={48}
                      valor={frequencia}
                      padrao={num(base?.frequencia_hz, 1000)}
                      aoMudar={(frequencia_hz) => mudarBanda(indice, { ...banda, frequencia_hz })}
                    />
                    <Knob
                      rotulo="Largura (Q)"
                      dica={ajudaDe('eq', 'q')}
                      minimo={0.1}
                      maximo={10}
                      passo={0.01}
                      unidade="Q"
                      casas={2}
                      logaritmica
                      tamanho={48}
                      valor={num(banda.q, Math.SQRT1_2)}
                      padrao={num(base?.q, Math.SQRT1_2)}
                      aoMudar={(q) => mudarBanda(indice, { ...banda, q })}
                    />
                  </>
                )}
              </div>
            </div>
          )
        })}
      </div>
    </div>
  )
}
