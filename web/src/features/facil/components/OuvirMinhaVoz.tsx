import { Headphones, Volume2 } from 'lucide-react'
import { Botao } from '../../../shared/components/Botao'
import { Dica } from '../../../shared/components/Dica'
import { Opcoes } from '../../../shared/components/audio'
import { cores } from '../../../theme/sistema'
import { useCaboVirtual, useEscolherSaida, useSaidas } from '../../entrada/hooks/useDispositivos'
import { useBypassGeral, useStatusMotor } from '../../motor/hooks/useMotor'
import { useDefinirMonitor, useStatusMonitor } from '../../teste-mic/hooks/useTesteMic'

/**
 * "Ouvir minha voz": a forma mais rápida de ajustar ouvindo.
 * - Com o áudio rodando (VB-Cable): liga o monitor nos fones.
 * - Sem VB-Cable: manda o som tratado direto para os fones (a saída vira os fones).
 */
export function OuvirMinhaVoz() {
  const status = useStatusMotor()
  const cabo = useCaboVirtual()
  const saidas = useSaidas()
  const monitor = useStatusMonitor()
  const definirMonitor = useDefinirMonitor()
  const escolherSaida = useEscolherSaida()
  const bypass = useBypassGeral()

  const rodando = status.data?.estado.tipo === 'rodando'
  const saidaDireta = rodando && status.data?.saida && !status.data.saida.caboVirtual
  const ouvindo = saidaDireta || (monitor.data?.ativo ?? false)
  const semCabo = cabo.data && !cabo.data.instalado
  const fones = (saidas.data ?? []).filter((d) => !d.caboVirtual)
  const fonesPadrao = fones.find((d) => d.padrao) ?? fones[0]

  const ligar = () => {
    if (rodando && !saidaDireta) {
      definirMonitor.mutate({
        ativo: true,
        dispositivo: monitor.data?.dispositivo?.id ?? null,
        volumeDb: monitor.data?.volumeDb ?? -6,
        fonte: 'tratada',
      })
    } else if (fonesPadrao) {
      escolherSaida.mutate(fonesPadrao.id)
    }
  }
  // Prefere o "CABLE Input" normal (a variante de 16 canais atrasa a voz em segundos).
  const cabos = (saidas.data ?? []).filter((d) => d.caboVirtual)
  const caboNaLista =
    cabos.find((d) => d.nome.toLowerCase().startsWith('cable input')) ?? cabos[0]
  const desligar = () => {
    // Som indo direto para os fones: volta a saída para o VB-Cable (o Discord).
    if (saidaDireta) {
      if (caboNaLista) escolherSaida.mutate(caboNaLista.id)
      return
    }
    if (monitor.data?.ativo) {
      definirMonitor.mutate({
        ativo: false,
        dispositivo: monitor.data.dispositivo?.id ?? null,
        volumeDb: monitor.data.volumeDb ?? -6,
        fonte: 'tratada',
      })
    }
  }

  return (
    <section
      style={{
        display: 'flex',
        alignItems: 'center',
        flexWrap: 'wrap',
        gap: 16,
        padding: 18,
        borderRadius: 18,
        background: ouvindo
          ? 'linear-gradient(135deg, rgba(45,186,132,0.16), rgba(22,23,23,1) 60%)'
          : cores.cartao,
        border: `1px solid ${ouvindo ? cores.sinal : cores.bordaForte}`,
      }}
    >
      <span
        style={{
          width: 52,
          height: 52,
          borderRadius: 14,
          display: 'grid',
          placeItems: 'center',
          background: ouvindo ? cores.marca : cores.controle,
          color: ouvindo ? '#ffffff' : cores.textoSuave,
          flexShrink: 0,
        }}
      >
        <Headphones size={26} />
      </span>
      <div style={{ flex: '1 1 260px', minWidth: 0 }}>
        <h2 style={{ margin: 0, fontSize: 17, fontWeight: 700 }}>
          {ouvindo ? 'Você está se ouvindo' : 'Ouvir minha voz enquanto ajusto'}
        </h2>
        <p style={{ margin: '4px 0 0', fontSize: 13, lineHeight: 1.5, color: cores.textoSuave }}>
          {ouvindo
            ? 'Fale e mexa nos controles abaixo: você ouve na hora como o Discord vai te ouvir. Use fones (alto-falante dá microfonia).'
            : semCabo
              ? 'Sem o VB-Cable, o som tratado vai direto para os seus fones, só para você ajustar. Depois instale o VB-Cable para usar no Discord.'
              : 'Liga o som tratado nos seus fones, para você ajustar ouvindo o resultado.'}
        </p>
        {saidaDireta && (
          <p style={{ margin: '4px 0 0', fontSize: 12, color: cores.textoApagado }}>
            <Volume2 size={12} style={{ verticalAlign: -2 }} /> Saindo em:{' '}
            {status.data?.saida?.nome}
          </p>
        )}
      </div>
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: 12,
          flexWrap: 'wrap',
          marginLeft: 'auto',
        }}
      >
        {ouvindo && (
          <Opcoes
            rotulo="Comparar"
            valor={status.data?.bypass ? 'sem' : 'com'}
            opcoes={[
              { valor: 'com', texto: 'Com MixerX' },
              { valor: 'sem', texto: 'Sem nada' },
            ]}
            aoMudar={(v) => bypass.mutate(v === 'sem')}
          />
        )}
        {ouvindo ? (
          <Dica
            texto={
              saidaDireta
                ? caboNaLista
                  ? 'Para de mandar o som para os fones e volta a enviar a sua voz para o Discord (VB-Cable).'
                  : 'O som está indo direto para os fones porque o VB-Cable não foi encontrado. Instale o VB-Cable para poder parar e usar no Discord.'
                : 'Desliga o retorno nos fones. O Discord continua recebendo a sua voz normalmente.'
            }
          >
            <Botao
              onClick={desligar}
              disabled={
                definirMonitor.isPending ||
                escolherSaida.isPending ||
                (!!saidaDireta && !caboNaLista)
              }
            >
              Parar de ouvir
            </Botao>
          </Dica>
        ) : (
          <Botao
            variante="primario"
            icone={<Headphones size={16} />}
            onClick={ligar}
            disabled={definirMonitor.isPending || escolherSaida.isPending || !fonesPadrao}
          >
            Ouvir minha voz
          </Botao>
        )}
      </div>
    </section>
  )
}
