import { AlertTriangle, ExternalLink, Info } from 'lucide-react'
import { Dica } from '../../../shared/components/Dica'
import { Selecao } from '../../../shared/components/Selecao'
import { cores } from '../../../theme/sistema'
import { useStatusMotor } from '../../motor/hooks/useMotor'
import {
  useCaboVirtual,
  useEntradas,
  useEscolherEntrada,
  useEscolherSaida,
  useSaidas,
} from '../hooks/useDispositivos'

/** Microfone, saída (VB-Cable) e a dica do Discord. */
export function PainelEntrada() {
  const entradas = useEntradas()
  const saidas = useSaidas()
  const cabo = useCaboVirtual()
  const status = useStatusMotor()
  const escolherEntrada = useEscolherEntrada()
  const escolherSaida = useEscolherSaida()

  const microfoneAtual = status.data?.entrada?.id ?? ''
  const saidaAtual = status.data?.saida?.id ?? ''
  const ocupado = escolherEntrada.isPending || escolherSaida.isPending

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      <Dica
        bloco
        texto="O microfone físico que você usa para falar. Escolha o mesmo em que você fala no Discord (não escolha o CABLE Output aqui)."
      >
        <Selecao
          rotulo="Microfone"
          valor={microfoneAtual}
          vazio={entradas.isLoading ? 'Procurando…' : 'Escolha o microfone'}
          desabilitado={ocupado}
          opcoes={(entradas.data ?? []).map((d) => ({
            valor: d.id,
            texto: d.padrao ? `${d.nome} (padrão)` : d.nome,
          }))}
          aoMudar={(id) => escolherEntrada.mutate(id)}
        />
      </Dica>
      <Dica
        bloco
        texto="Para onde vai a voz tratada. Deixe no VB-Cable (CABLE Input, marcado com ★) e escolha 'CABLE Output' como microfone no Discord. Escolher os seus fones aqui só serve para testar."
      >
        <Selecao
          rotulo="Enviar para"
          valor={saidaAtual}
          vazio="VB-Cable (automático)"
          desabilitado={ocupado}
          opcoes={(saidas.data ?? []).map((d) => ({
            valor: d.id,
            texto: d.caboVirtual ? `${d.nome} ★` : d.nome,
          }))}
          aoMudar={(id) => escolherSaida.mutate(id)}
        />
      </Dica>
      {cabo.data && !cabo.data.instalado ? (
        <div
          style={{
            display: 'flex',
            gap: 10,
            padding: 12,
            borderRadius: 12,
            background: cores.alertaSuave,
            border: '1px solid rgba(246,185,59,0.35)',
          }}
        >
          <AlertTriangle size={18} color={cores.alerta} style={{ flexShrink: 0, marginTop: 1 }} />
          <div style={{ fontSize: 12, lineHeight: 1.5 }}>
            <strong>VB-Cable não encontrado.</strong> Ele é o “fio virtual” que leva sua voz tratada
            para o Discord.
            <a
              href={cabo.data.urlDownload}
              target="_blank"
              rel="noreferrer"
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: 4,
                color: cores.alerta,
                marginTop: 6,
                fontWeight: 600,
              }}
            >
              Baixar o VB-Audio Virtual Cable <ExternalLink size={12} />
            </a>
          </div>
        </div>
      ) : (
        <div
          style={{
            display: 'flex',
            gap: 10,
            padding: 12,
            borderRadius: 12,
            background: cores.fundo,
            border: `1px solid ${cores.borda}`,
          }}
        >
          <Info size={16} color={cores.sinal} style={{ flexShrink: 0, marginTop: 1 }} />
          <p style={{ margin: 0, fontSize: 12, lineHeight: 1.5, color: cores.textoSuave }}>
            No Discord, em <em>Voz e vídeo</em>, escolha{' '}
            <strong style={{ color: cores.texto }}>CABLE Output</strong> como microfone e desligue a
            supressão de ruído dele.
          </p>
        </div>
      )}
    </div>
  )
}
