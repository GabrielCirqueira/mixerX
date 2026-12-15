import { Sparkles } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Dica } from '../../../shared/components/Dica'
import { Fader } from '../../../shared/components/audio'
import { cores } from '../../../theme/sistema'
import { OuvirMinhaVoz } from '../../facil/components/OuvirMinhaVoz'
import type { VozEscolhida } from '../api'
import { GRUPOS_VOZES, type InfoVoz, SEM_VOZ, infoVoz } from '../catalogo'
import { useDefinirVoz, useVozAtual } from '../hooks/useVozes'

function CartaoVoz({
  info,
  ativa,
  aoEscolher,
}: { info: InfoVoz; ativa: boolean; aoEscolher: () => void }) {
  const Icone = info.icone
  return (
    <Dica
      texto={ativa ? `${info.descricao} (em uso agora)` : `${info.descricao} Clique para usar.`}
      bloco
    >
      <button
        type="button"
        className="mx-foco"
        aria-pressed={ativa}
        onClick={aoEscolher}
        style={{
          width: '100%',
          height: '100%',
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'flex-start',
          gap: 8,
          padding: 14,
          textAlign: 'left',
          borderRadius: 14,
          cursor: 'pointer',
          background: ativa ? cores.sinalSuave : cores.controle,
          border: `1px solid ${ativa ? cores.sinal : cores.borda}`,
          boxShadow: ativa
            ? `0 0 0 1px ${cores.sinal} inset, 0 0 24px rgba(45,186,132,0.12)`
            : 'none',
          transition: 'background 120ms, border-color 120ms',
        }}
      >
        <span
          style={{
            display: 'grid',
            placeItems: 'center',
            width: 36,
            height: 36,
            borderRadius: 10,
            background: ativa ? cores.marca : cores.controleRealce,
            color: ativa ? '#ffffff' : cores.textoSuave,
          }}
        >
          <Icone size={18} />
        </span>
        <span style={{ fontSize: 14, fontWeight: 650, color: cores.texto }}>{info.nome}</span>
        <span style={{ fontSize: 12, lineHeight: 1.4, color: cores.textoSuave }}>
          {info.descricao}
        </span>
      </button>
    </Dica>
  )
}

/** Página "Vozes": 16 vozes divertidas aplicadas por cima do perfil. */
export function PaginaVozes() {
  const atual = useVozAtual()
  const definir = useDefinirVoz()
  const voz = atual.data?.voz ?? 'nenhuma'
  const [intensidade, setIntensidade] = useState(atual.data?.intensidade ?? 100)
  const espera = useRef<number | undefined>(undefined)

  useEffect(() => {
    if (atual.data) setIntensidade(atual.data.intensidade)
  }, [atual.data])

  const escolher = (nova: VozEscolhida) => definir.mutate({ voz: nova, intensidade })

  const mudarIntensidade = (valor: number) => {
    const inteiro = Math.round(valor)
    setIntensidade(inteiro)
    window.clearTimeout(espera.current)
    espera.current = window.setTimeout(() => definir.mutate({ voz, intensidade: inteiro }), 120)
  }

  const escolhida = infoVoz(voz)

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
      <OuvirMinhaVoz />
      <section
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: 16,
          flexWrap: 'wrap',
          padding: 16,
          borderRadius: 16,
          background: cores.painel,
          border: `1px solid ${voz === 'nenhuma' ? cores.borda : cores.sinal}`,
        }}
      >
        <Sparkles size={20} color={voz === 'nenhuma' ? cores.textoSuave : cores.sinal} />
        <div style={{ flex: '1 1 220px' }}>
          <div
            style={{
              fontSize: 12,
              color: cores.textoApagado,
              textTransform: 'uppercase',
              letterSpacing: 0.8,
            }}
          >
            Voz em uso
          </div>
          <div style={{ fontSize: 18, fontWeight: 700 }}>{escolhida.nome}</div>
          <div style={{ fontSize: 12, color: cores.textoSuave }}>
            Vale para o Discord e para o monitor, por cima do perfil. Troca na hora, sem estalo.
          </div>
        </div>
        <div style={{ flex: '1 1 300px', minWidth: 260 }}>
          <Fader
            rotulo="Intensidade"
            valor={intensidade}
            padrao={100}
            minimo={0}
            maximo={100}
            passo={5}
            unidade="%"
            desabilitado={voz === 'nenhuma'}
            dica="Quanto do efeito entra: 0 % é a sua voz normal, 100 % é a voz completa. Valores no meio deixam o efeito mais sutil."
            aoMudar={mudarIntensidade}
          />
        </div>
      </section>

      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fill, minmax(190px, 1fr))',
          gap: 10,
        }}
      >
        <CartaoVoz
          info={SEM_VOZ}
          ativa={voz === 'nenhuma'}
          aoEscolher={() => escolher('nenhuma')}
        />
      </div>

      {GRUPOS_VOZES.map((grupo) => (
        <section key={grupo.titulo} style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
          <h2
            style={{
              margin: 0,
              fontSize: 11,
              letterSpacing: 0.8,
              textTransform: 'uppercase',
              color: cores.textoApagado,
            }}
          >
            {grupo.titulo}
          </h2>
          <div
            style={{
              display: 'grid',
              gridTemplateColumns: 'repeat(auto-fill, minmax(190px, 1fr))',
              gap: 10,
            }}
          >
            {grupo.vozes.map((info) => (
              <CartaoVoz
                key={info.voz}
                info={info}
                ativa={voz === info.voz}
                aoEscolher={() => escolher(info.voz)}
              />
            ))}
          </div>
        </section>
      ))}

      <p style={{ margin: 0, fontSize: 12, color: cores.textoApagado }}>
        Dica: as vozes que mudam o tom (Esquilo, Grave, Demônio...) atrasam a voz uns 20 ms. No
        monitor você pode notar um pequeno eco da própria voz; no Discord não faz diferença.
      </p>
    </div>
  )
}
