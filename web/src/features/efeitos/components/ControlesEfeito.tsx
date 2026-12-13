import { Fader, Knob, Opcoes } from '../../../shared/components/audio'
import type { DefEfeito } from '../definicoes'

interface Props {
  definicao: DefEfeito
  config: Record<string, unknown>
  padrao: Record<string, unknown> | undefined
  avancado: boolean
  aoMudar: (config: Record<string, unknown>) => void
}

const numero = (valor: unknown, reserva: number) =>
  typeof valor === 'number' && Number.isFinite(valor) ? valor : reserva

/** Monta knobs, faders e seletores a partir da definição do efeito. */
export function ControlesEfeito({ definicao, config, padrao, avancado, aoMudar }: Props) {
  const parametros = definicao.parametros.filter((p) => avancado || p.simples)
  const discretos = (definicao.discretos ?? []).filter((d) => avancado || d.simples)
  const faders = parametros.filter((p) => p.fader)
  const knobs = parametros.filter((p) => !p.fader)

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      {faders.map((p) => (
        <Fader
          key={p.chave}
          {...p}
          valor={numero(config[p.chave], p.minimo)}
          padrao={numero(padrao?.[p.chave], 0)}
          aoMudar={(valor) => aoMudar({ ...config, [p.chave]: valor })}
        />
      ))}
      {knobs.length > 0 && (
        <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6 }}>
          {knobs.map((p) => (
            <Knob
              key={p.chave}
              {...p}
              valor={numero(config[p.chave], p.minimo)}
              padrao={numero(padrao?.[p.chave], p.minimo)}
              desabilitado={p.desabilitadoSe?.(config)}
              aoMudar={(valor) => aoMudar({ ...config, [p.chave]: valor })}
            />
          ))}
        </div>
      )}
      {discretos.length > 0 && (
        <div style={{ display: 'flex', flexWrap: 'wrap', gap: 14 }}>
          {discretos.map((d) => (
            <Opcoes
              key={d.chave}
              rotulo={d.rotulo}
              valor={String(config[d.chave])}
              opcoes={d.opcoes.map((o) => ({ valor: String(o.valor), texto: o.texto }))}
              aoMudar={(texto) => {
                const escolhida = d.opcoes.find((o) => String(o.valor) === texto)
                if (escolhida) aoMudar({ ...config, [d.chave]: escolhida.valor })
              }}
            />
          ))}
        </div>
      )}
    </div>
  )
}
