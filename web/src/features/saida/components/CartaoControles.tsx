import { Dica } from '../../../shared/components/Dica'
import { Fader, Opcoes } from '../../../shared/components/audio'
import type { DefCartaoSaida } from '../definicoes'

interface Props {
  definicao: DefCartaoSaida
  config: Record<string, unknown>
  padrao: Record<string, unknown> | undefined
  avancado: boolean
  aoMudar: (config: Record<string, unknown>) => void
}

const numero = (valor: unknown, reserva: number) =>
  typeof valor === 'number' && Number.isFinite(valor) ? valor : reserva

export function CartaoControles({ definicao, config, padrao, avancado, aoMudar }: Props) {
  const parametros = definicao.parametros.filter((p) => avancado || p.comum)
  const discretos = (definicao.discretos ?? []).filter((d) => avancado || d.comum)

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      {parametros.map((p) => (
        <Fader
          key={p.chave}
          rotulo={p.rotulo}
          minimo={p.minimo}
          maximo={p.maximo}
          passo={p.passo}
          unidade={p.unidade}
          casas={p.casas}
          logaritmica={p.logaritmica}
          dica={p.dica}
          valor={numero(config[p.chave], p.minimo)}
          padrao={numero(padrao?.[p.chave], p.minimo)}
          aoMudar={(valor) => aoMudar({ ...config, [p.chave]: valor })}
        />
      ))}
      {discretos.length > 0 && (
        <div style={{ display: 'flex', flexWrap: 'wrap', gap: 14 }}>
          {discretos.map((d) => (
            <Dica key={d.chave} texto={d.dica}>
              <Opcoes
                rotulo={d.rotulo}
                valor={String(config[d.chave])}
                opcoes={d.opcoes.map((o) => ({ valor: String(o.valor), texto: o.texto }))}
                aoMudar={(texto) => {
                  const escolhida = d.opcoes.find((o) => String(o.valor) === texto)
                  if (escolhida) aoMudar({ ...config, [d.chave]: escolhida.valor })
                }}
              />
            </Dica>
          ))}
        </div>
      )}
    </div>
  )
}
