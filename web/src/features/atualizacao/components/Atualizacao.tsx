import { Bell } from 'lucide-react'
import { useCallback, useEffect, useRef, useState } from 'react'
import { Botao } from '../../../shared/components/Botao'
import { Dialogo } from '../../../shared/components/Dialogo'
import { Dica } from '../../../shared/components/Dica'
import { avisar } from '../../../shared/components/Notificacoes'
import { useEventoTauri } from '../../../shared/hooks/useEventoTauri'
import { executandoNoTauri } from '../../../shared/tauri'
import { cores } from '../../../theme/sistema'
import {
  type AtualizacaoDisponivel,
  type ProgressoAtualizacao,
  apiAtualizacao,
  eventosAtualizacao,
} from '../api'

type Fase = 'oferecer' | 'baixando' | 'novidades'

const PROGRESSO_INICIAL: ProgressoAtualizacao = { baixado: 0, total: 0, etapa: 'baixando' }
const INTERVALO_CONSULTA_MS = 3 * 60 * 1000

/** Sino no topo: procura versões novas com o app aberto e instala quando o usuário pede. */
export function Atualizacao() {
  const [oferta, setOferta] = useState<AtualizacaoDisponivel | null>(null)
  const [adiada, setAdiada] = useState(false)
  const [fase, setFase] = useState<Fase>('oferecer')
  const [progresso, setProgresso] = useState(PROGRESSO_INICIAL)
  const [ocupado, setOcupado] = useState(false)
  const [procurando, setProcurando] = useState(false)
  const faseRef = useRef(fase)
  const versaoRef = useRef<string | null>(null)
  faseRef.current = fase

  const consultar = useCallback((avisarSeNaoHouver = false) => {
    if (!executandoNoTauri() || faseRef.current !== 'oferecer') {
      return
    }
    setProcurando(true)
    apiAtualizacao
      .verificar()
      .then((encontrada) => {
        if (faseRef.current !== 'oferecer') {
          return
        }
        if (encontrada && encontrada.versao !== versaoRef.current) {
          setAdiada(false)
        }
        versaoRef.current = encontrada?.versao ?? null
        setOferta(encontrada)
        if (!encontrada && avisarSeNaoHouver) {
          avisar.sucesso('Nenhuma atualização', 'Você já está na versão mais recente.')
        }
      })
      .catch(() => undefined)
      .finally(() => setProcurando(false))
  }, [])

  useEffect(() => {
    if (!executandoNoTauri()) {
      return
    }
    consultar()
    const relogio = setInterval(() => consultar(), INTERVALO_CONSULTA_MS)
    const aoVoltar = () => {
      if (document.visibilityState === 'visible') {
        consultar()
      }
    }
    document.addEventListener('visibilitychange', aoVoltar)
    return () => {
      clearInterval(relogio)
      document.removeEventListener('visibilitychange', aoVoltar)
    }
  }, [consultar])

  useEventoTauri(eventosAtualizacao.progresso, setProgresso)

  const instalar = () => {
    setOcupado(true)
    setFase('baixando')
    setProgresso(PROGRESSO_INICIAL)
    apiAtualizacao
      .instalar()
      .then(() => setFase('novidades'))
      .catch((erro: unknown) => {
        avisar.erro(erro, 'Não foi possível atualizar')
        setFase('oferecer')
      })
      .finally(() => setOcupado(false))
  }

  const concluir = () => {
    setOcupado(true)
    apiAtualizacao.concluir().catch((erro: unknown) => {
      avisar.erro(erro, 'Não foi possível abrir a versão nova')
      setOcupado(false)
    })
  }

  const dialogoAberto = Boolean(oferta) && (!adiada || fase !== 'oferecer')

  return (
    <>
      <Sino
        temNovidade={Boolean(oferta)}
        procurando={procurando}
        aoClicar={() => {
          if (oferta && fase === 'oferecer') {
            setAdiada(false)
            return
          }
          if (fase !== 'oferecer') {
            return
          }
          consultar(true)
        }}
      />
      {oferta && (
        <Dialogo
          aberto={dialogoAberto}
          aoFechar={() => {
            if (oferta.obrigatoria || fase !== 'oferecer') {
              return
            }
            setAdiada(true)
          }}
          titulo={titulo(fase, oferta.versao)}
          rodape={
            <Rodape
              fase={fase}
              obrigatoria={oferta.obrigatoria}
              ocupado={ocupado}
              aoAtualizar={instalar}
              aoDepois={() => setAdiada(true)}
              aoConcluir={concluir}
            />
          }
        >
          {fase === 'baixando' ? (
            <Barra progresso={progresso} />
          ) : fase === 'novidades' ? (
            <Notas texto={oferta.notas} />
          ) : (
            <TextoOferta versao={oferta.versao} obrigatoria={oferta.obrigatoria} />
          )}
        </Dialogo>
      )}
    </>
  )
}

function titulo(fase: Fase, versao: string) {
  if (fase === 'baixando') {
    return 'Atualizando'
  }
  if (fase === 'novidades') {
    return `Novidades da ${versao}`
  }
  return 'Atualização disponível'
}

function TextoOferta({ versao, obrigatoria }: { versao: string; obrigatoria: boolean }) {
  return (
    <p style={{ margin: 0, fontSize: 14, lineHeight: 1.5, color: cores.textoSuave }}>
      A versão <strong style={{ color: cores.texto }}>{versao}</strong> já está pronta.
      {obrigatoria
        ? ' Esta atualização precisa ser instalada para continuar.'
        : ' Você pode instalar agora. Se deixar para depois, o sino no topo continua marcado.'}
    </p>
  )
}

function Barra({ progresso }: { progresso: ProgressoAtualizacao }) {
  const percentual =
    progresso.total > 0 ? Math.min(100, Math.round((progresso.baixado / progresso.total) * 100)) : 0
  const instalando = progresso.etapa === 'instalando'
  const largura = instalando || progresso.total === 0 ? 100 : percentual
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
      <div style={{ fontSize: 13, color: cores.textoSuave }}>
        {instalando
          ? 'Instalando…'
          : progresso.total > 0
            ? `Baixando… ${percentual}%`
            : 'Baixando…'}
      </div>
      <div style={{ height: 8, borderRadius: 999, background: cores.controle, overflow: 'hidden' }}>
        <div
          style={{
            width: `${largura}%`,
            height: '100%',
            background: cores.sinal,
            transition: 'width 160ms ease',
            opacity: instalando || progresso.total === 0 ? 0.7 : 1,
          }}
        />
      </div>
    </div>
  )
}

function Notas({ texto }: { texto: string }) {
  const linhas = texto.trim() ? texto.split('\n') : ['A versão nova foi instalada.']
  return (
    <div
      style={{
        display: 'flex',
        flexDirection: 'column',
        gap: 6,
        maxHeight: 280,
        overflowY: 'auto',
      }}
    >
      {linhas.map((linha, indice) => (
        <Linha key={`${indice}-${linha}`} linha={linha} />
      ))}
    </div>
  )
}

function Linha({ linha }: { linha: string }) {
  const titulo = /^#{1,3}\s+(.*)/.exec(linha)
  if (titulo?.[1]) {
    return <strong style={{ marginTop: 6 }}>{formatar(titulo[1])}</strong>
  }
  const item = /^[-*]\s+(.*)/.exec(linha)
  if (item?.[1]) {
    return <div style={{ fontSize: 14, lineHeight: 1.5 }}>• {formatar(item[1])}</div>
  }
  if (!linha.trim()) {
    return <div style={{ height: 4 }} />
  }
  return <div style={{ fontSize: 14, lineHeight: 1.5 }}>{formatar(linha)}</div>
}

function formatar(texto: string) {
  return texto
    .split(/(\*\*[^*]+\*\*)/g)
    .map((parte, indice) =>
      parte.startsWith('**') && parte.endsWith('**') ? (
        <strong key={`${indice}-${parte}`}>{parte.slice(2, -2)}</strong>
      ) : (
        <span key={`${indice}-${parte}`}>{parte}</span>
      )
    )
}

function Rodape({
  fase,
  obrigatoria,
  ocupado,
  aoAtualizar,
  aoDepois,
  aoConcluir,
}: {
  fase: Fase
  obrigatoria: boolean
  ocupado: boolean
  aoAtualizar: () => void
  aoDepois: () => void
  aoConcluir: () => void
}) {
  if (fase === 'baixando') {
    return null
  }
  if (fase === 'novidades') {
    return (
      <Botao variante="primario" disabled={ocupado} onClick={aoConcluir}>
        Concluir
      </Botao>
    )
  }
  return (
    <>
      {!obrigatoria && (
        <Botao variante="fantasma" disabled={ocupado} onClick={aoDepois}>
          Agora não
        </Botao>
      )}
      <Botao variante="primario" disabled={ocupado} onClick={aoAtualizar}>
        Atualizar
      </Botao>
    </>
  )
}

function Sino({
  temNovidade,
  procurando,
  aoClicar,
}: {
  temNovidade: boolean
  procurando: boolean
  aoClicar: () => void
}) {
  return (
    <div style={{ position: 'relative' }}>
      <Dica
        texto={
          temNovidade
            ? 'Tem uma atualização. Clique para ver e instalar.'
            : 'Procura versões novas com o MixerX aberto.'
        }
      >
        <Botao
          variante="fantasma"
          aria-label="Atualizações"
          icone={
            <Bell
              size={18}
              style={{ opacity: procurando ? 0.45 : 1, transition: 'opacity 160ms ease' }}
            />
          }
          onClick={aoClicar}
        />
      </Dica>
      {temNovidade && (
        <span
          style={{
            position: 'absolute',
            top: 6,
            right: 6,
            width: 8,
            height: 8,
            borderRadius: 99,
            background: cores.alerta,
            boxShadow: `0 0 0 2px ${cores.fundo}`,
            pointerEvents: 'none',
          }}
        />
      )}
    </div>
  )
}
