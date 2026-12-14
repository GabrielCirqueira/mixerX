import { type ReactNode, useEffect, useState } from 'react'
import { Ajuda } from '../../../shared/components/Ajuda'
import { Mosaico } from '../../../shared/components/Mosaico'
import { Fader, Interruptor, Opcoes } from '../../../shared/components/audio'
import { useCanalTelemetria } from '../../../shared/hooks/useCanalTelemetria'
import { useCanvasAnimado } from '../../../shared/hooks/useCanvasAnimado'
import { cores } from '../../../theme/sistema'
import { useAjustarEfeito } from '../../efeitos/hooks/useEfeitos'
import { usePresetAtual } from '../../presets/hooks/usePresets'
import { AjusteAutomatico } from './AjusteAutomatico'

function Cartao(props: {
  numero: number
  titulo: string
  frase: string
  ajuda: string
  ligado?: boolean
  aoAlternar?: (ligado: boolean) => void
  children: ReactNode
}) {
  const ativo = props.ligado ?? true
  return (
    <section
      style={{
        background: cores.cartao,
        border: `1px solid ${ativo ? cores.bordaForte : cores.borda}`,
        borderRadius: 16,
        padding: 18,
        display: 'flex',
        flexDirection: 'column',
        gap: 14,
      }}
    >
      <header style={{ display: 'flex', alignItems: 'flex-start', gap: 12 }}>
        <span
          style={{
            width: 26,
            height: 26,
            borderRadius: 8,
            display: 'grid',
            placeItems: 'center',
            fontSize: 12,
            fontWeight: 700,
            background: ativo ? cores.sinalSuave : cores.controle,
            color: ativo ? cores.sinal : cores.textoApagado,
            flexShrink: 0,
          }}
        >
          {props.numero}
        </span>
        <div style={{ flex: 1, minWidth: 0 }}>
          <h3
            style={{
              margin: 0,
              fontSize: 15,
              fontWeight: 650,
              display: 'flex',
              alignItems: 'center',
              gap: 6,
              position: 'relative',
            }}
          >
            {props.titulo} <Ajuda texto={props.ajuda} />
          </h3>
          <p style={{ margin: '4px 0 0', fontSize: 13, lineHeight: 1.5, color: cores.textoSuave }}>
            {props.frase}
          </p>
        </div>
        {props.aoAlternar && (
          <Interruptor ligado={ativo} rotulo={props.titulo} aoAlternar={props.aoAlternar} />
        )}
      </header>
      <div style={{ opacity: ativo ? 1 : 0.45, pointerEvents: ativo ? 'auto' : 'none' }}>
        {props.children}
      </div>
    </section>
  )
}

/** Barra do microfone com a faixa ideal da fala marcada (−24 a −12 dB). */
function MedidorVolume() {
  const telemetria = useCanalTelemetria()
  const { estourando, protecao } = useEntradaEstourando()
  const canvas = useCanvasAnimado((ctx, largura, altura) => {
    const x = (db: number) => ((Math.max(-60, Math.min(0, db)) + 60) / 60) * largura
    ctx.fillStyle = cores.controle
    ctx.fillRect(0, 0, largura, altura)
    ctx.fillStyle = 'rgba(47,224,138,0.18)'
    ctx.fillRect(x(-24), 0, x(-12) - x(-24), altura)
    const nivel = telemetria.current?.entrada.nivelDb ?? -60
    // O pico medido é o bruto do microfone; o que segue para os efeitos já passou pela
    // proteção de entrada.
    const pico =
      (telemetria.current?.entrada.picoDb ?? -60) + (telemetria.current?.protecaoEntradaDb ?? 0)
    const bom = (nivel ?? -60) >= -24 && (nivel ?? -60) <= -12
    ctx.fillStyle = (pico ?? -60) > -3 ? cores.perigo : bom ? cores.sinal : cores.textoSuave
    ctx.fillRect(0, altura * 0.25, x(nivel ?? -60), altura * 0.5)
    ctx.fillStyle = cores.texto
    ctx.fillRect(x(pico ?? -60) - 1, 0, 2, altura)
  })
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
      <canvas
        ref={canvas}
        role="img"
        aria-label="Volume do microfone"
        style={{ width: '100%', height: 16, borderRadius: 6, display: 'block' }}
      />
      <div
        style={{
          display: 'flex',
          justifyContent: 'space-between',
          fontSize: 11,
          color: cores.textoApagado,
        }}
      >
        <span>baixo demais</span>
        <span style={{ color: cores.sinal }}>faixa ideal ao falar</span>
        <span>estourando</span>
      </div>
      {protecao < -0.5 ? (
        <output
          style={{
            display: 'block',
            margin: '4px 0 0',
            fontSize: 13,
            lineHeight: 1.5,
            color: cores.info,
          }}
        >
          O Windows está mandando o seu microfone {Math.round(-protecao)} dB acima do máximo. O
          MixerX está abaixando isso sozinho para a voz não falhar. Para a melhor qualidade, abaixe
          o nível do microfone no Windows (Win+R → mmsys.cpl → Gravação → Microfone → Níveis) até
          esta mensagem sumir.
        </output>
      ) : (
        estourando && (
          <p
            role="alert"
            style={{ margin: '4px 0 0', fontSize: 13, lineHeight: 1.5, color: cores.perigo }}
          >
            O microfone está chegando no limite. Clique em "Ajustar automaticamente" ou abaixe o
            Volume do microfone abaixo.
          </p>
        )
      )}
    </div>
  )
}

/**
 * `estourando`: verdadeiro por 3 s depois de um pico acima de −1 dBFS na entrada.
 * `protecao`: a maior redução da proteção de entrada nos últimos 3 s, em dB.
 */
function useEntradaEstourando(): { estourando: boolean; protecao: number } {
  const telemetria = useCanalTelemetria()
  const [estado, definirEstado] = useState({ estourando: false, protecao: 0 })
  useEffect(() => {
    let ultimoEstouro = 0
    let ultimaProtecao = 0
    let maiorProtecao = 0
    const intervalo = window.setInterval(() => {
      const agora = Date.now()
      const pacote = telemetria.current
      if ((pacote?.entrada.picoDb ?? -100) > -1) ultimoEstouro = agora
      const protecao = pacote?.protecaoEntradaDb ?? 0
      if (protecao < -0.5) {
        ultimaProtecao = agora
        maiorProtecao = Math.min(maiorProtecao, protecao)
      } else if (agora - ultimaProtecao > 3000) {
        maiorProtecao = 0
      }
      definirEstado((anterior) => {
        const novo = {
          estourando: agora - ultimoEstouro < 3000,
          protecao: Math.round(maiorProtecao),
        }
        return anterior.estourando === novo.estourando && anterior.protecao === novo.protecao
          ? anterior
          : novo
      })
    }, 100)
    return () => window.clearInterval(intervalo)
  }, [telemetria])
  return estado
}

const NIVEIS_RUIDO = { suave: 25, medio: 45, forte: 100 } as const
const NIVEIS_COMPRESSAO = {
  leve: { limiar_db: -18, razao: 2 },
  media: { limiar_db: -24, razao: 3 },
  forte: { limiar_db: -30, razao: 5 },
} as const

/** Modo fácil: só o essencial, em linguagem simples. */
export function PainelFacil() {
  const atual = usePresetAtual()
  const ajustar = useAjustarEfeito()
  const e = atual.data?.preset.efeitos
  if (!e) return null

  const forca = e.supressao_ruido.forca_db ?? 30
  const nivelRuido = forca <= 30 ? 'suave' : forca <= 60 ? 'medio' : 'forte'
  const razao = e.compressor.razao ?? 3
  const nivelCompressao = razao <= 2.5 ? 'leve' : razao <= 4 ? 'media' : 'forte'
  const limiarGate = e.gate.limiar_db ?? -45
  // Slider "quanto corta": 0 = só corta silêncio total (−75 dB), 100 = corta bastante (−25 dB).
  const corte = Math.round(((limiarGate + 75) / 50) * 100)

  return (
    <Mosaico larguraMinima={360} colunasMaximas={3}>
      <Cartao
        key="volume"
        numero={1}
        titulo="Volume do microfone"
        frase="Fale normalmente: a barra deve ficar na faixa verde."
        ajuda="É o volume do seu microfone antes de qualquer tratamento. Muito baixo, os outros efeitos não funcionam direito; muito alto, a voz estoura (barra vermelha). Ajuste falando no seu tom normal."
      >
        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
          <MedidorVolume />
          <AjusteAutomatico
            ganhoAtual={e.ganho_entrada.ganho_db ?? 0}
            aoAjustar={(ganho_db) => ajustar('ganho_entrada', { ganho_db })}
          />
          <Fader
            rotulo="Volume do microfone"
            dica="Aumenta ou diminui o volume que entra no MixerX. Arraste, use − e + ou clique no número para digitar. Se a barra acima fica vermelha, abaixe."
            valor={e.ganho_entrada.ganho_db ?? 0}
            padrao={0}
            minimo={-24}
            maximo={24}
            passo={0.5}
            unidade="dB"
            aoMudar={(ganho_db) => ajustar('ganho_entrada', { ganho_db })}
          />
        </div>
      </Cartao>
      <Cartao
        key="ruido"
        numero={2}
        titulo="Tirar ruído de fundo"
        frase="Some com ventilador, teclado, rua e ar-condicionado. Sua voz fica."
        ajuda="Uma inteligência artificial separa a sua voz do barulho. 'Suave' mantém a voz mais natural; 'Forte' limpa mais, mas em excesso pode deixar a voz um pouco metálica. Comece no Médio."
        ligado={e.supressao_ruido.ativo}
        aoAlternar={(ativo) => ajustar('supressao_ruido', { ...e.supressao_ruido, ativo })}
      >
        <Opcoes
          rotulo="Intensidade"
          dica="Suave: tira só o ruído constante (ventilador), voz bem natural. Médio: tira também teclado e barulhos curtos; o recomendado. Forte: remove tudo que não for voz; se a voz falhar ou ficar metálica, volte para o Médio."
          valor={nivelRuido}
          opcoes={[
            { valor: 'suave', texto: 'Suave' },
            { valor: 'medio', texto: 'Médio' },
            { valor: 'forte', texto: 'Forte' },
          ]}
          aoMudar={(n) =>
            ajustar('supressao_ruido', { ...e.supressao_ruido, forca_db: NIVEIS_RUIDO[n] })
          }
        />
      </Cartao>
      <Cartao
        key="gate"
        numero={3}
        titulo="Silenciar quando eu não falo"
        frase="Corta o som entre as frases, para ninguém ouvir respiração ou teclado."
        ajuda="Se ainda ouvir barulho quando está calado, mova para a direita (corta mais). Se o começo ou o fim das palavras estiver sumindo, mova para a esquerda (corta menos)."
        ligado={e.gate.ativo}
        aoAlternar={(ativo) => ajustar('gate', { ...e.gate, ativo })}
      >
        <Fader
          rotulo="Quanto corta"
          dica="Esquerda: só fecha no silêncio total. Direita: fecha também com barulhos mais altos. Se o começo das palavras some, mova para a esquerda."
          valor={corte}
          padrao={60}
          minimo={0}
          maximo={100}
          passo={1}
          casas={0}
          unidade="%"
          aoMudar={(v) => ajustar('gate', { ...e.gate, limiar_db: -75 + (v / 100) * 50 })}
        />
        <Fader
          rotulo="Esperar antes de fechar"
          dica="Quanto tempo o microfone continua aberto depois que você para de falar. Se ouve 'cortinhos' no fim das palavras ou nas pausas curtas, aumente (300 a 500 ms)."
          valor={e.gate.hold_ms ?? 150}
          padrao={200}
          minimo={20}
          maximo={800}
          passo={10}
          casas={0}
          unidade="ms"
          aoMudar={(hold_ms) =>
            ajustar('gate', {
              ...e.gate,
              hold_ms,
              release_ms: Math.max(e.gate.release_ms ?? 150, 150),
            })
          }
        />
      </Cartao>
      <Cartao
        key="compressor"
        numero={4}
        titulo="Volume constante"
        frase="Deixa a voz no mesmo volume, sem gritos altos demais nem partes sumindo."
        ajuda="Quando você fala alto, ele abaixa; quando fala baixo, você continua audível. 'Leve' é quase imperceptível; 'Forte' deixa a voz bem uniforme, estilo rádio."
        ligado={e.compressor.ativo}
        aoAlternar={(ativo) => ajustar('compressor', { ...e.compressor, ativo })}
      >
        <Opcoes
          rotulo="Intensidade"
          dica="Leve: quase imperceptível. Média: voz uniforme, boa para jogos e calls. Forte: estilo rádio, tudo no mesmo volume."
          valor={nivelCompressao}
          opcoes={[
            { valor: 'leve', texto: 'Leve' },
            { valor: 'media', texto: 'Média' },
            { valor: 'forte', texto: 'Forte' },
          ]}
          aoMudar={(n) => ajustar('compressor', { ...e.compressor, ...NIVEIS_COMPRESSAO[n] })}
        />
      </Cartao>
      <Cartao
        key="saida"
        numero={5}
        titulo="Volume final"
        frase="Quão alto você chega no Discord. Se os amigos disserem que está baixo, aumente."
        ajuda="É o último ajuste antes de sair. Um limitador de segurança nunca deixa passar do máximo, então aumentar aqui não estoura."
      >
        <Fader
          rotulo="Volume final"
          dica="Volume que chega no Discord. Um limitador de segurança nunca deixa estourar, então pode aumentar à vontade."
          valor={e.ganho_saida.ganho_db ?? 0}
          padrao={0}
          minimo={-12}
          maximo={12}
          passo={0.5}
          unidade="dB"
          aoMudar={(ganho_db) => ajustar('ganho_saida', { ganho_db })}
        />
      </Cartao>
    </Mosaico>
  )
}
