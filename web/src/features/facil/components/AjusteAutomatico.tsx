import { Wand2 } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Botao } from '../../../shared/components/Botao'
import { Dica } from '../../../shared/components/Dica'
import { useCanalTelemetria } from '../../../shared/hooks/useCanalTelemetria'
import { cores } from '../../../theme/sistema'

const DURACAO_MS = 5000
/** Nível RMS da fala que queremos na entrada, em dBFS. */
const ALVO_DB = -20
/** Abaixo disso a leitura é silêncio (não conta). */
const PISO_FALA_DB = -55
const GANHO_MINIMO = -24
const GANHO_MAXIMO = 24

type Estado =
  | { tipo: 'parado' }
  | { tipo: 'ouvindo'; restante: number }
  | { tipo: 'pronto'; ganho: number }
  | { tipo: 'sem_voz' }

/**
 * Ouve 5 s de fala e acerta o volume do microfone sozinho.
 *
 * Mede o nível que chega do microfone (antes de qualquer ganho) e escolhe o ganho que
 * leva a fala típica a −20 dBFS.
 */
export function AjusteAutomatico({
  ganhoAtual,
  aoAjustar,
}: {
  ganhoAtual: number
  aoAjustar: (ganho: number) => void
}) {
  const telemetria = useCanalTelemetria()
  const [estado, definirEstado] = useState<Estado>({ tipo: 'parado' })
  const leituras = useRef<number[]>([])
  // Guardado em ref: o pai recria a função a cada render e isso não pode reiniciar a escuta.
  const ajustarRef = useRef(aoAjustar)
  ajustarRef.current = aoAjustar
  const ouvindo = estado.tipo === 'ouvindo'

  useEffect(() => {
    if (!ouvindo) return
    leituras.current = []
    const inicio = Date.now()
    const intervalo = window.setInterval(() => {
      const nivel = telemetria.current?.entrada.nivelDb
      if (typeof nivel === 'number' && nivel > PISO_FALA_DB) leituras.current.push(nivel)
      const passado = Date.now() - inicio
      if (passado < DURACAO_MS) {
        definirEstado({ tipo: 'ouvindo', restante: Math.ceil((DURACAO_MS - passado) / 1000) })
        return
      }
      window.clearInterval(intervalo)
      const ordenadas = [...leituras.current].sort((a, b) => a - b)
      if (ordenadas.length < 15) {
        definirEstado({ tipo: 'sem_voz' })
        return
      }
      const tipico = ordenadas[Math.floor(ordenadas.length * 0.8)]
      const ganho = Math.round((ALVO_DB - tipico) * 2) / 2
      const limitado = Math.min(GANHO_MAXIMO, Math.max(GANHO_MINIMO, ganho))
      ajustarRef.current(limitado)
      definirEstado({ tipo: 'pronto', ganho: limitado })
    }, 50)
    return () => window.clearInterval(intervalo)
  }, [ouvindo, telemetria])

  let mensagem = 'Fale normalmente por 5 segundos e o MixerX acerta o volume sozinho.'
  let cor: string = cores.textoSuave
  if (estado.tipo === 'ouvindo') {
    mensagem = `Fale normalmente… ${estado.restante} s`
    cor = cores.sinal
  } else if (estado.tipo === 'pronto') {
    mensagem =
      estado.ganho <= GANHO_MINIMO
        ? `Volume ajustado para ${estado.ganho} dB, o mínimo. O microfone ainda chega alto demais: abaixe-o no Windows.`
        : `Pronto: volume ajustado para ${estado.ganho > 0 ? '+' : ''}${estado.ganho} dB.`
    cor = estado.ganho <= GANHO_MINIMO ? cores.alerta : cores.sinal
  } else if (estado.tipo === 'sem_voz') {
    mensagem = 'Não ouvi sua voz. Confira se o microfone certo está escolhido e tente de novo.'
    cor = cores.alerta
  }

  return (
    <div style={{ display: 'flex', alignItems: 'center', gap: 12, flexWrap: 'wrap' }}>
      <Dica texto="Mede o volume da sua fala por 5 segundos e escolhe o volume do microfone ideal. Fale como fala no Discord, no seu tom normal.">
        <Botao
          compacto
          onClick={() => definirEstado({ tipo: 'ouvindo', restante: 5 })}
          disabled={ouvindo}
        >
          <Wand2 size={14} /> {ouvindo ? 'Ouvindo…' : 'Ajustar automaticamente'}
        </Botao>
      </Dica>
      <span style={{ fontSize: 12.5, color: cor, flex: 1, minWidth: 200 }} aria-live="polite">
        {mensagem}
        {estado.tipo === 'parado' && ganhoAtual !== 0 && ` (agora: ${ganhoAtual} dB)`}
      </span>
    </div>
  )
}
