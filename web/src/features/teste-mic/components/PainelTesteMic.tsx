import { Download, Headphones, Mic, Play, Square } from 'lucide-react'
import { Botao } from '../../../shared/components/Botao'
import { Dica } from '../../../shared/components/Dica'
import { Selecao } from '../../../shared/components/Selecao'
import { Fader, Interruptor, Opcoes } from '../../../shared/components/audio'
import { useCanalTelemetria } from '../../../shared/hooks/useCanalTelemetria'
import { useCanvasAnimado } from '../../../shared/hooks/useCanvasAnimado'
import { formatarValor } from '../../../shared/utils/unidades'
import { cores } from '../../../theme/sistema'
import { useSaidas } from '../../entrada/hooks/useDispositivos'
import type { MedidasVersao, StatusMonitor } from '../api'
import {
  useDefinirMonitor,
  useEscolherVersao,
  useEstadoTeste,
  useExportarTeste,
  useIniciarTeste,
  usePararTeste,
  useStatusMonitor,
  useTocarTeste,
} from '../hooks/useTesteMic'

function Medidas({
  titulo,
  medidas,
  destaque,
}: { titulo: string; medidas: MedidasVersao; destaque: boolean }) {
  const linha = (rotulo: string, valor: number | null) => (
    <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12 }}>
      <span style={{ color: cores.textoSuave }}>{rotulo}</span>
      <span style={{ fontVariantNumeric: 'tabular-nums' }}>
        {formatarValor(valor ?? -120, 'dB')}
      </span>
    </div>
  )
  return (
    <div
      style={{
        flex: 1,
        padding: 10,
        borderRadius: 10,
        background: cores.fundo,
        border: `1px solid ${destaque ? cores.sinal : cores.borda}`,
        display: 'flex',
        flexDirection: 'column',
        gap: 4,
      }}
    >
      <strong style={{ fontSize: 12, color: destaque ? cores.sinal : cores.texto }}>
        {titulo}
      </strong>
      {linha('Médio', medidas.nivelMedioDb)}
      {linha('Pico', medidas.picoDb)}
      {linha('Ruído', medidas.ruidoFundoDb)}
    </div>
  )
}

/** Barra de progresso dos 10 s, desenhada pelo rAF a partir da telemetria. */
function ProgressoGravacao() {
  const telemetria = useCanalTelemetria()
  const canvas = useCanvasAnimado((ctx, largura, altura) => {
    const progresso = telemetria.current?.gravacaoProgresso ?? 0
    ctx.fillStyle = cores.controle
    ctx.fillRect(0, 0, largura, altura)
    ctx.fillStyle = cores.perigo
    ctx.fillRect(0, 0, largura * Math.min(1, progresso ?? 0), altura)
  })
  return (
    <canvas
      ref={canvas}
      role="img"
      aria-label="Progresso da gravação"
      style={{ width: '100%', height: 6, borderRadius: 6, display: 'block' }}
    />
  )
}

/** Monitor nos fones + "Testar meu mic" com comparação A/B. */
export function PainelTesteMic() {
  const monitor = useStatusMonitor()
  const definir = useDefinirMonitor()
  const saidas = useSaidas()
  const teste = useEstadoTeste()
  const iniciar = useIniciarTeste()
  const tocar = useTocarTeste()
  const escolher = useEscolherVersao()
  const parar = usePararTeste()
  const exportar = useExportarTeste()

  const atual: StatusMonitor | undefined = monitor.data
  const ajustar = (
    parcial: Partial<{
      ativo: boolean
      dispositivo: string | null
      volumeDb: number
      fonte: 'tratada' | 'original'
    }>
  ) => {
    if (!atual) return
    definir.mutate({
      ativo: parcial.ativo ?? atual.ativo,
      dispositivo:
        parcial.dispositivo !== undefined ? parcial.dispositivo : (atual.dispositivo?.id ?? null),
      volumeDb: parcial.volumeDb ?? atual.volumeDb ?? -6,
      fonte: parcial.fonte ?? atual.fonte,
    })
  }
  const estado = teste.data
  const versao = estado?.versao ?? 'tratada'
  const fones = (saidas.data ?? []).filter((d) => !d.caboVirtual)

  return (
    <section
      style={{
        background: cores.painel,
        border: `1px solid ${cores.borda}`,
        borderRadius: 16,
        padding: 16,
        display: 'flex',
        flexDirection: 'column',
        gap: 14,
      }}
    >
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
        <h2
          style={{
            margin: 0,
            fontSize: 11,
            letterSpacing: 0.8,
            textTransform: 'uppercase',
            color: cores.textoApagado,
            display: 'flex',
            gap: 6,
            alignItems: 'center',
          }}
        >
          <Headphones size={13} /> Monitor nos fones
        </h2>
        <Dica texto="Liga o retorno: você escuta nos fones a sua voz como o Discord recebe, em tempo real, enquanto mexe nos ajustes.">
          <Interruptor
            ligado={atual?.ativo ?? false}
            rotulo="Monitor"
            desabilitado={!atual || definir.isPending}
            aoAlternar={(ativo) => ajustar({ ativo })}
          />
        </Dica>
      </div>
      <Dica
        bloco
        texto="Onde você escuta o retorno. Fones ligados na placa de som aparecem como 'Alto-falantes (Realtek…)'; isso é normal."
      >
        <Selecao
          rotulo="Fones"
          valor={atual?.dispositivo?.id ?? ''}
          vazio="Saída padrão do sistema"
          opcoes={fones.map((d) => ({ valor: d.id, texto: d.nome }))}
          aoMudar={(id) => ajustar({ dispositivo: id })}
        />
      </Dica>
      <Fader
        rotulo="Volume do monitor"
        dica="Só o volume que VOCÊ escuta nos fones. Não muda nada no que o Discord recebe."
        valor={atual?.volumeDb ?? -6}
        padrao={-6}
        minimo={-60}
        maximo={6}
        passo={1}
        casas={0}
        unidade="dB"
        aoMudar={(volumeDb) => ajustar({ volumeDb })}
      />
      <Opcoes
        rotulo="Ouvir ao vivo"
        dica="Com MixerX: sua voz tratada (como o Discord ouve). Original: o microfone cru, para comparar a diferença."
        valor={atual?.fonte ?? 'tratada'}
        opcoes={[
          { valor: 'tratada', texto: 'Com MixerX' },
          { valor: 'original', texto: 'Original' },
        ]}
        aoMudar={(fonte) => ajustar({ fonte })}
      />
      {atual?.avisoAltoFalante && (
        <p style={{ margin: 0, fontSize: 12, color: cores.alerta }}>
          Se isto for uma caixa de som (e não fones), o microfone vai captar o retorno e dar
          microfonia.
        </p>
      )}

      <div style={{ height: 1, background: cores.borda }} />

      <h2
        style={{
          margin: 0,
          fontSize: 11,
          letterSpacing: 0.8,
          textTransform: 'uppercase',
          color: cores.textoApagado,
          display: 'flex',
          gap: 6,
          alignItems: 'center',
        }}
      >
        <Mic size={13} /> Testar meu mic
      </h2>
      <p style={{ margin: 0, fontSize: 12, color: cores.textoSuave, lineHeight: 1.5 }}>
        Fale normalmente por 10 s. O MixerX grava o original e o tratado ao mesmo tempo para você
        comparar.
      </p>
      {estado?.gravando ? (
        <ProgressoGravacao />
      ) : (
        <Botao
          variante="primario"
          icone={<Mic size={15} />}
          onClick={() => iniciar.mutate(undefined)}
          disabled={iniciar.isPending}
        >
          {estado?.resultado ? 'Gravar de novo' : 'Gravar 10 s'}
        </Botao>
      )}
      {estado?.resultado && !estado.gravando && (
        <>
          <div style={{ display: 'flex', gap: 8 }}>
            <Medidas
              titulo="Original"
              medidas={estado.resultado.original}
              destaque={estado.tocando && versao === 'original'}
            />
            <Medidas
              titulo="Com MixerX"
              medidas={estado.resultado.tratada}
              destaque={estado.tocando && versao === 'tratada'}
            />
          </div>
          <Opcoes
            rotulo="Ouvir (troca sem parar)"
            dica="Troque entre A e B enquanto toca para comparar a mesma frase sem e com o MixerX."
            valor={versao}
            opcoes={[
              { valor: 'original', texto: 'A · Original' },
              { valor: 'tratada', texto: 'B · Com MixerX' },
            ]}
            aoMudar={(nova) => (estado.tocando ? escolher.mutate(nova) : tocar.mutate(nova))}
          />
          <div style={{ display: 'flex', gap: 8 }}>
            {estado.tocando ? (
              <Botao
                icone={<Square size={14} />}
                onClick={() => parar.mutate(undefined)}
                style={{ flex: 1 }}
              >
                Parar
              </Botao>
            ) : (
              <Botao
                icone={<Play size={14} />}
                onClick={() => tocar.mutate(versao)}
                style={{ flex: 1 }}
              >
                Tocar
              </Botao>
            )}
            <Botao
              variante="fantasma"
              icone={<Download size={14} />}
              onClick={() => exportar.mutate()}
              disabled={estado.tocando}
            >
              .wav
            </Botao>
          </div>
        </>
      )}
    </section>
  )
}
