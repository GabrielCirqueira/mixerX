import { CheckCircle2, Circle, ExternalLink, Headphones, Power, Settings2 } from 'lucide-react'
import { type ReactNode, useEffect, useRef, useState } from 'react'
import { commands } from '../../../bindings'
import { Botao } from '../../../shared/components/Botao'
import { Selecao } from '../../../shared/components/Selecao'
import { cores } from '../../../theme/sistema'
import type { Dispositivo } from '../api'
import { useCanalSaida } from '../hooks/useCanalSaida'
import {
  useEscolherFones,
  useEscolherFonte,
  useFonesSaida,
  useFontesSom,
  useIniciarSaida,
  usePararSaida,
  useStatusSaida,
} from '../hooks/useSaida'

const NO_WINDOWS = navigator.userAgent.includes('Windows')
const SEGUNDOS_SEM_SOM = 6
const PICO_SILENCIO_DB = -70
const RELER_DISPOSITIVOS_MS = 3000
const LINK_CABO_EXTRA = 'https://vb-audio.com/Cable/'

const opcoes = (lista: Dispositivo[]) => lista.map((d) => ({ valor: d.id, texto: d.nome }))

/** Vira `true` depois de alguns segundos sem som nos fones; atualiza 1 vez por segundo, não por quadro. */
function useSemSom(ligado: boolean) {
  const pacote = useCanalSaida()
  const [semSom, definirSemSom] = useState(false)
  useEffect(() => {
    if (!ligado) {
      definirSemSom(false)
      return
    }
    let silencio = 0
    const intervalo = window.setInterval(() => {
      const atual = pacote.current
      const pico = Math.max(atual?.esquerdo?.picoDb ?? -120, atual?.direito?.picoDb ?? -120)
      silencio = pico > PICO_SILENCIO_DB ? 0 : silencio + 1
      definirSemSom(silencio >= SEGUNDOS_SEM_SOM)
    }, 1000)
    return () => window.clearInterval(intervalo)
  }, [ligado, pacote])
  return semSom
}

function Passo({
  numero,
  feito,
  titulo,
  children,
}: {
  numero: number
  feito: boolean
  titulo: string
  children: ReactNode
}) {
  return (
    <div style={{ display: 'flex', gap: 12 }}>
      <div style={{ paddingTop: 1, color: feito ? cores.sinal : cores.textoSuave }}>
        {feito ? <CheckCircle2 size={20} /> : <Circle size={20} />}
      </div>
      <div style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: 8, minWidth: 0 }}>
        <strong style={{ fontSize: 14, color: cores.texto }}>
          {numero}. {titulo}
        </strong>
        {children}
      </div>
    </div>
  )
}

const textoSuave = { margin: 0, fontSize: 13, lineHeight: 1.5, color: cores.textoSuave }

/** Configuração em passos: onde você ouve, de onde vem o som do PC e o botão de ligar. */
export function PainelRoteamento() {
  const status = useStatusSaida()
  const fontes = useFontesSom()
  const fones = useFonesSaida()
  const iniciar = useIniciarSaida()
  const parar = usePararSaida()
  const escolherFonte = useEscolherFonte()
  const escolherFones = useEscolherFones()

  const estado = status.data?.estado
  const ligado = estado?.tipo === 'rodando'
  const ocupado = iniciar.isPending || parar.isPending
  const semSom = useSemSom(ligado)

  const listaFontes = fontes.data ?? []
  const idFonte = status.data?.fonteEscolhida ?? status.data?.fonte?.id ?? ''
  const fonte = listaFontes.find((d) => d.id === idFonte)
  const listaFones = (fones.data ?? []).filter((d) => d.id !== idFonte)
  const idFones = status.data?.fonesEscolhidos ?? status.data?.fones?.id ?? ''
  const fonesEscolhidos = listaFones.find((d) => d.id === idFones)
  const windowsMandaParaFonte = fonte?.padrao === true

  // Escolhe sozinho o aparelho virtual (uma tentativa só), para o usuário não precisar entender a lista.
  const tentouEscolher = useRef(false)
  const { mutate: definirFonte } = escolherFonte
  const primeiraFonte = listaFontes[0]?.id
  useEffect(() => {
    if (!fonte && primeiraFonte && !tentouEscolher.current) {
      tentouEscolher.current = true
      definirFonte(primeiraFonte)
    }
  }, [fonte, primeiraFonte, definirFonte])

  // Relê os aparelhos enquanto o usuário troca a saída do Windows na outra janela.
  const { refetch: relerFontes } = fontes
  useEffect(() => {
    if (!NO_WINDOWS || ligado) {
      return
    }
    const intervalo = window.setInterval(() => relerFontes(), RELER_DISPOSITIVOS_MS)
    return () => window.clearInterval(intervalo)
  }, [ligado, relerFontes])

  const podeLigar = Boolean(fonte && fonesEscolhidos) && (!NO_WINDOWS || windowsMandaParaFonte)

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 18 }}>
      <Passo numero={1} feito={Boolean(fonesEscolhidos)} titulo="Onde você escuta">
        <p style={textoSuave}>Os seus fones de ouvido ou caixas de som de verdade.</p>
        <div style={{ maxWidth: 520 }}>
          <Selecao
            rotulo="Fones ou caixas de som"
            valor={fonesEscolhidos?.id ?? ''}
            vazio="Escolha onde você escuta"
            opcoes={opcoes(listaFones)}
            desabilitado={escolherFones.isPending}
            aoMudar={(id) => escolherFones.mutate(id)}
          />
        </div>
      </Passo>

      {NO_WINDOWS ? (
        <>
          <Passo numero={2} feito={Boolean(fonte)} titulo="Aparelho virtual para o som do PC">
            {listaFontes.length === 0 ? (
              <p style={{ ...textoSuave, color: cores.alerta }}>
                Falta um aparelho de som virtual livre. O VB-Cable que você já tem leva o seu
                microfone para o Discord, então o equalizador precisa de outro: instale o{' '}
                <a
                  href={LINK_CABO_EXTRA}
                  target="_blank"
                  rel="noreferrer"
                  style={{ color: cores.sinal }}
                >
                  VB-Cable A+B <ExternalLink size={11} style={{ verticalAlign: 'middle' }} />
                </a>{' '}
                (ou outro alto-falante virtual) e reinicie o PC.
              </p>
            ) : (
              <>
                <p style={textoSuave}>
                  O Windows toca o som do PC num aparelho que ninguém ouve direto; o MixerX pega o
                  som de lá, aplica o equalizador e manda para os seus fones.
                </p>
                <div style={{ maxWidth: 520 }}>
                  <Selecao
                    rotulo="Aparelho virtual"
                    valor={fonte?.id ?? ''}
                    vazio="Escolha o aparelho virtual"
                    opcoes={opcoes(listaFontes)}
                    desabilitado={escolherFonte.isPending}
                    aoMudar={(id) => escolherFonte.mutate(id)}
                  />
                </div>
              </>
            )}
          </Passo>

          <Passo
            numero={3}
            feito={windowsMandaParaFonte}
            titulo="Mandar o som do Windows para o aparelho virtual"
          >
            {windowsMandaParaFonte ? (
              <p style={textoSuave}>
                Pronto: o Windows já toca o som em “{fonte?.nome}”. Se um dia desinstalar o MixerX,
                volte a saída do Windows para os seus fones.
              </p>
            ) : (
              <>
                <p style={textoSuave}>
                  Clique no botão abaixo e, em <strong style={{ color: cores.texto }}>Saída</strong>
                  , escolha{' '}
                  <strong style={{ color: cores.texto }}>
                    “{fonte?.nome ?? 'o aparelho virtual'}”
                  </strong>
                  . Este passo fica verde sozinho quando der certo.
                </p>
                <div>
                  <Botao
                    variante="secundario"
                    icone={<Settings2 size={16} />}
                    disabled={!fonte}
                    onClick={() => commands.abrirConfiguracoesSom()}
                  >
                    Abrir configurações de som
                  </Botao>
                </div>
              </>
            )}
          </Passo>
        </>
      ) : (
        <Passo numero={2} feito={ligado} titulo="Som do PC">
          <p style={textoSuave}>
            Automático: ao ligar, o MixerX passa o som do sistema por “MixerX Áudio (som do
            sistema)” e devolve a saída antiga quando você desliga ou fecha o app. Na lista de
            aplicativos você escolhe quem usa o equalizador.
          </p>
        </Passo>
      )}

      <Passo numero={NO_WINDOWS ? 4 : 3} feito={ligado} titulo="Ligar o equalizador">
        <div style={{ display: 'flex', flexWrap: 'wrap', gap: 12, alignItems: 'center' }}>
          <Botao
            variante={ligado ? 'secundario' : 'primario'}
            icone={ligado ? <Power size={16} /> : <Headphones size={16} />}
            disabled={ocupado || (!ligado && !podeLigar)}
            onClick={() => (ligado ? parar.mutate(undefined) : iniciar.mutate(undefined))}
          >
            {ligado ? 'Desligar equalizador' : 'Ligar equalizador'}
          </Botao>
          {ligado && (
            <span style={{ fontSize: 13, color: cores.sinal }}>
              Ligado: escolha um perfil abaixo e toque uma música para ouvir a diferença.
            </span>
          )}
          {!ligado && !podeLigar && (
            <span style={{ fontSize: 13, color: cores.textoSuave }}>Complete os passos acima.</span>
          )}
        </div>
        {NO_WINDOWS && windowsMandaParaFonte && !ligado && (
          <p style={{ ...textoSuave, color: cores.alerta }}>
            Enquanto o equalizador estiver desligado, o som do PC não chega aos fones.
          </p>
        )}
      </Passo>

      {estado?.tipo === 'falhou' && (
        <p style={{ margin: 0, fontSize: 13, color: cores.perigo }}>{estado.motivo}</p>
      )}
      {semSom && (
        <p style={{ margin: 0, fontSize: 13, color: cores.alerta }}>
          Equalizador ligado, mas nenhum som está chegando. Toque algo no computador. Se continuar
          mudo, confira se a saída do{' '}
          {NO_WINDOWS
            ? `Windows está em “${fonte?.nome ?? 'aparelho virtual'}”`
            : 'programa está em “MixerX Áudio (som do sistema)”'}
          .
        </p>
      )}
    </div>
  )
}
