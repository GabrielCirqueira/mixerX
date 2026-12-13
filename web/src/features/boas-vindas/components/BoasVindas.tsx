import { Check, ExternalLink } from 'lucide-react'
import { type ReactNode, useState } from 'react'
import { Botao } from '../../../shared/components/Botao'
import { Selecao } from '../../../shared/components/Selecao'
import { useCanalTelemetria } from '../../../shared/hooks/useCanalTelemetria'
import { useCanvasAnimado } from '../../../shared/hooks/useCanvasAnimado'
import { cores } from '../../../theme/sistema'
import { useConfiguracao, useSalvarConfiguracao } from '../../configuracoes/hooks/useConfiguracao'
import {
  useCaboVirtual,
  useEntradas,
  useEscolherEntrada,
} from '../../entrada/hooks/useDispositivos'
import { useStatusMotor } from '../../motor/hooks/useMotor'
import { usarAplicarPreset, useListaPresets, usePresetAtual } from '../../presets/hooks/usePresets'
import { useEstadoTeste, useIniciarTeste } from '../../teste-mic/hooks/useTesteMic'

const PASSOS = ['VB-Cable', 'Microfone', 'Preset', 'Teste', 'Discord'] as const

/** Barra de nível do microfone ao vivo (para confirmar que é o certo). */
function NivelAoVivo() {
  const telemetria = useCanalTelemetria()
  const canvas = useCanvasAnimado((ctx, largura, altura) => {
    const nivel = telemetria.current?.entrada.nivelDb ?? -60
    const fracao = Math.min(1, Math.max(0, ((nivel ?? -60) + 60) / 60))
    ctx.fillStyle = cores.controle
    ctx.fillRect(0, 0, largura, altura)
    ctx.fillStyle = fracao > 0.95 ? cores.perigo : cores.sinal
    ctx.fillRect(0, 0, largura * fracao, altura)
  })
  return (
    <canvas
      ref={canvas}
      role="img"
      aria-label="Nível do microfone"
      style={{ width: '100%', height: 10, borderRadius: 6, display: 'block' }}
    />
  )
}

function Passo({ titulo, children }: { titulo: string; children: ReactNode }) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      <h2 style={{ margin: 0, fontSize: 22, fontWeight: 700, letterSpacing: -0.4 }}>{titulo}</h2>
      {children}
    </div>
  )
}

const texto = { margin: 0, fontSize: 14, lineHeight: 1.6, color: cores.textoSuave } as const

/** Primeiro uso: VB-Cable, microfone, preset, teste A/B e Discord. Aparece uma vez. */
export function BoasVindas() {
  const configuracao = useConfiguracao()
  const salvar = useSalvarConfiguracao()
  const [passo, setPasso] = useState(0)
  const cabo = useCaboVirtual()
  const entradas = useEntradas()
  const escolher = useEscolherEntrada()
  const status = useStatusMotor()
  const presets = useListaPresets()
  const atual = usePresetAtual()
  const aplicar = usarAplicarPreset()
  const teste = useEstadoTeste()
  const gravar = useIniciarTeste()

  if (!configuracao.data || configuracao.data.interface.boas_vindas_concluidas) {
    return null
  }
  const concluir = () => {
    if (configuracao.data) {
      salvar.mutate({
        ...configuracao.data,
        interface: { ...configuracao.data.interface, boas_vindas_concluidas: true },
      })
    }
  }
  const ultimo = passo === PASSOS.length - 1

  return (
    <dialog
      open
      aria-modal="true"
      aria-label="Primeiro uso do MixerX"
      style={{
        position: 'fixed',
        inset: 0,
        zIndex: 1000,
        width: '100%',
        height: '100%',
        maxWidth: 'none',
        maxHeight: 'none',
        margin: 0,
        padding: 0,
        border: 'none',
        color: cores.texto,
        background: 'rgba(0,0,0,0.92)',
        backdropFilter: 'blur(6px)',
        display: 'grid',
        placeItems: 'center',
      }}
    >
      <div
        style={{
          width: 560,
          maxWidth: 'calc(100vw - 40px)',
          background: cores.cartao,
          border: `1px solid ${cores.bordaForte}`,
          borderRadius: 20,
          padding: 28,
          display: 'flex',
          flexDirection: 'column',
          gap: 24,
          boxShadow: '0 30px 100px rgba(0,0,0,0.9)',
        }}
      >
        <ol style={{ display: 'flex', gap: 6, margin: 0, padding: 0, listStyle: 'none' }}>
          {PASSOS.map((nome, i) => (
            <li key={nome} style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: 6 }}>
              <span
                style={{
                  height: 3,
                  borderRadius: 3,
                  background: i <= passo ? cores.sinal : cores.controleRealce,
                }}
              />
              <span style={{ fontSize: 11, color: i === passo ? cores.texto : cores.textoApagado }}>
                {nome}
              </span>
            </li>
          ))}
        </ol>

        {passo === 0 && (
          <Passo titulo="Bem-vindo ao MixerX">
            <p style={texto}>
              O MixerX trata o seu microfone e entrega a voz limpa ao Discord por um “fio virtual”,
              o VB-Audio Virtual Cable.
            </p>
            {cabo.data?.instalado ? (
              <p
                style={{
                  ...texto,
                  color: cores.sinal,
                  display: 'flex',
                  gap: 8,
                  alignItems: 'center',
                }}
              >
                <Check size={16} /> VB-Cable encontrado ({cabo.data.nome}).
              </p>
            ) : (
              <>
                <p style={{ ...texto, color: cores.alerta }}>
                  O VB-Cable não está instalado. Baixe, rode o instalador como administrador e
                  reinicie o PC.
                </p>
                <a
                  href={cabo.data?.urlDownload ?? 'https://vb-audio.com/Cable/'}
                  target="_blank"
                  rel="noreferrer"
                  style={{
                    color: cores.sinal,
                    display: 'inline-flex',
                    gap: 6,
                    alignItems: 'center',
                    fontWeight: 600,
                  }}
                >
                  Baixar no site oficial <ExternalLink size={14} />
                </a>
              </>
            )}
          </Passo>
        )}

        {passo === 1 && (
          <Passo titulo="Qual é o seu microfone?">
            <p style={texto}>Escolha e fale: a barra tem que se mexer com a sua voz.</p>
            <Selecao
              rotulo="Microfone"
              valor={status.data?.entrada?.id ?? ''}
              vazio="Escolha o microfone"
              opcoes={(entradas.data ?? []).map((d) => ({ valor: d.id, texto: d.nome }))}
              aoMudar={(id) => escolher.mutate(id)}
            />
            <NivelAoVivo />
          </Passo>
        )}

        {passo === 2 && (
          <Passo titulo="Escolha um ponto de partida">
            <p style={texto}>Dá para ajustar tudo depois. Na dúvida, fique com o “Padrão”.</p>
            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
              {(presets.data ?? [])
                .filter((p) => p.origem === 'fabrica')
                .map((p) => {
                  const ativo = atual.data?.preset.id === p.id
                  return (
                    <button
                      key={p.id}
                      type="button"
                      className="mx-foco"
                      onClick={() => aplicar.mutate(p.id)}
                      style={{
                        padding: '12px 14px',
                        borderRadius: 12,
                        textAlign: 'left',
                        cursor: 'pointer',
                        fontSize: 14,
                        fontWeight: 600,
                        background: ativo ? cores.sinalSuave : cores.controle,
                        border: `1px solid ${ativo ? cores.sinal : cores.bordaForte}`,
                      }}
                    >
                      {p.nome}
                    </button>
                  )
                })}
            </div>
          </Passo>
        )}

        {passo === 3 && (
          <Passo titulo="Ouça a diferença">
            <p style={texto}>
              Grave 10 s falando normalmente. Depois, ligue o monitor nos fones (painel lateral) e
              compare o original com o MixerX.
            </p>
            <Botao
              variante="primario"
              onClick={() => gravar.mutate(undefined)}
              disabled={teste.data?.gravando || gravar.isPending}
            >
              {teste.data?.gravando
                ? 'Gravando…'
                : teste.data?.resultado
                  ? 'Gravado! Gravar de novo'
                  : 'Gravar 10 s'}
            </Botao>
          </Passo>
        )}

        {passo === 4 && (
          <Passo titulo="Agora, no Discord">
            <ol
              style={{
                ...texto,
                paddingLeft: 20,
                display: 'flex',
                flexDirection: 'column',
                gap: 6,
              }}
            >
              <li>
                Abra <strong style={{ color: cores.texto }}>Configurações → Voz e vídeo</strong>.
              </li>
              <li>
                Em <em>Dispositivo de entrada</em>, escolha{' '}
                <strong style={{ color: cores.texto }}>CABLE Output</strong>.
              </li>
              <li>
                Desligue a <strong style={{ color: cores.texto }}>supressão de ruído</strong> e o{' '}
                <strong style={{ color: cores.texto }}>ganho automático</strong> do Discord: o
                MixerX já faz isso.
              </li>
              <li>Fechar a janela deixa o MixerX na bandeja, sempre ligado.</li>
            </ol>
          </Passo>
        )}

        <div style={{ display: 'flex', justifyContent: 'space-between', gap: 8 }}>
          <Botao variante="fantasma" onClick={passo === 0 ? concluir : () => setPasso(passo - 1)}>
            {passo === 0 ? 'Pular' : 'Voltar'}
          </Botao>
          <Botao variante="primario" onClick={ultimo ? concluir : () => setPasso(passo + 1)}>
            {ultimo ? 'Começar a usar' : 'Continuar'}
          </Botao>
        </div>
      </div>
    </dialog>
  )
}
