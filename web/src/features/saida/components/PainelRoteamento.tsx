import { Headphones, Power } from 'lucide-react'
import { useEffect, useState } from 'react'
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

const opcoes = (lista: Dispositivo[] | undefined) =>
  (lista ?? []).map((d) => ({ valor: d.id, texto: d.padrao ? `${d.nome} (padrão)` : d.nome }))

const SEGUNDOS_SEM_SOM = 6
const PICO_SILENCIO_DB = -70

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

/** Liga e desliga o mixer dos fones e escolhe de onde vem o som e para onde ele vai. */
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

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 14, alignItems: 'flex-end' }}>
        <div style={{ flex: '1 1 260px' }}>
          <Selecao
            rotulo="De onde vem o som"
            valor={
              status.data?.fonteEscolhida ?? status.data?.fonte?.id ?? fontes.data?.[0]?.id ?? ''
            }
            vazio="Escolha a fonte"
            opcoes={opcoes(fontes.data)}
            desabilitado={escolherFonte.isPending}
            aoMudar={(id) => escolherFonte.mutate(id)}
          />
        </div>
        <div style={{ flex: '1 1 260px' }}>
          <Selecao
            rotulo="Seus fones"
            valor={
              status.data?.fonesEscolhidos ??
              status.data?.fones?.id ??
              fones.data?.find((d) => d.padrao)?.id ??
              ''
            }
            vazio="Escolha os fones"
            opcoes={opcoes(fones.data)}
            desabilitado={escolherFones.isPending}
            aoMudar={(id) => escolherFones.mutate(id)}
          />
        </div>
        <Botao
          variante={ligado ? 'secundario' : 'primario'}
          icone={ligado ? <Power size={16} /> : <Headphones size={16} />}
          disabled={ocupado}
          onClick={() => (ligado ? parar.mutate(undefined) : iniciar.mutate(undefined))}
        >
          {ligado ? 'Desligar mixer' : 'Ligar mixer dos fones'}
        </Botao>
      </div>
      {estado?.tipo === 'falhou' && (
        <p style={{ margin: 0, fontSize: 13, color: cores.perigo }}>{estado.motivo}</p>
      )}
      {semSom && (
        <p style={{ margin: 0, fontSize: 13, color: cores.alerta }}>
          Mixer ligado, mas nenhum som está chegando. Toque algo no computador. Se continuar mudo, o
          programa que toca o som pode estar mandando direto para os fones: no Linux escolha “MixerX
          Áudio (som do sistema)” como saída dele; no Windows confira a saída padrão.
        </p>
      )}
      <p style={{ margin: 0, fontSize: 12, lineHeight: 1.5, color: cores.textoSuave }}>
        <strong style={{ color: cores.texto }}>Linux:</strong> ao ligar, o MixerX passa o som do
        sistema por “MixerX Áudio (som do sistema)” sozinho e devolve a saída antiga ao desligar ou
        fechar o app. <strong style={{ color: cores.texto }}>Windows:</strong> use um segundo cabo
        virtual (por exemplo VB-Cable A+B) como saída padrão e escolha ele em “De onde vem o som”,
        senão o microfone e o som se misturam. Escolher a mesma coisa nos dois campos é recusado
        para não gerar microfonia.
      </p>
    </div>
  )
}
