import { Headphones, Power } from 'lucide-react'
import { Botao } from '../../../shared/components/Botao'
import { Selecao } from '../../../shared/components/Selecao'
import { cores } from '../../../theme/sistema'
import type { Dispositivo } from '../api'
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

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 14, alignItems: 'flex-end' }}>
        <div style={{ flex: '1 1 260px' }}>
          <Selecao
            rotulo="De onde vem o som"
            valor={status.data?.fonte?.id ?? ''}
            vazio="Escolha a fonte"
            opcoes={opcoes(fontes.data)}
            desabilitado={ligado || escolherFonte.isPending}
            aoMudar={(id) => escolherFonte.mutate(id)}
          />
        </div>
        <div style={{ flex: '1 1 260px' }}>
          <Selecao
            rotulo="Seus fones"
            valor={status.data?.fones?.id ?? ''}
            vazio="Escolha os fones"
            opcoes={opcoes(fones.data)}
            desabilitado={ligado || escolherFones.isPending}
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
      <p style={{ margin: 0, fontSize: 12, lineHeight: 1.5, color: cores.textoSuave }}>
        <strong style={{ color: cores.texto }}>Linux:</strong> deixe a saída de som do sistema em
        “MixerX Áudio (som do sistema)”; o MixerX pega o som dali, aplica o mixer e toca nos fones.{' '}
        <strong style={{ color: cores.texto }}>Windows:</strong> use um segundo cabo virtual (por
        exemplo VB-Cable A+B) como saída padrão e escolha ele em “De onde vem o som”, senão o
        microfone e o som se misturam. Escolher a mesma coisa nos dois campos é recusado para não
        gerar microfonia.
      </p>
    </div>
  )
}
