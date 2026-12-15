import { Activity, Mic, MicOff, Power, Settings2 } from 'lucide-react'
import { useBypassGeral, useMudo, useStatusMotor } from '../features/motor/hooks/useMotor'
import { SeletorPreset } from '../features/presets/components/SeletorPreset'
import { Botao } from '../shared/components/Botao'
import { Dica } from '../shared/components/Dica'
import { MarcaMixerX } from '../shared/components/Logo'
import { cores } from '../theme/sistema'
import { IndicadorStatus } from './IndicadorStatus'

/** Marca, preset, status, bypass geral e configurações. */
export function Cabecalho({
  aoAbrirConfiguracoes,
  compacto = false,
  aoAbrirAgora,
}: {
  aoAbrirConfiguracoes: () => void
  /** Botões só com ícone (janela estreita). */
  compacto?: boolean
  /** Presente quando o painel "Agora" está escondido: mostra o botão que o abre. */
  aoAbrirAgora?: () => void
}) {
  const status = useStatusMotor()
  const bypass = useBypassGeral()
  const ligado = status.data?.bypass ?? false
  const mudo = status.data?.mudo ?? false
  const mutar = useMudo()

  return (
    <header
      style={{
        display: 'flex',
        alignItems: 'center',
        gap: 16,
        padding: '12px 20px',
        borderBottom: `1px solid ${cores.borda}`,
        background: cores.fundo,
        backdropFilter: 'blur(12px)',
      }}
    >
      <MarcaMixerX compacta={compacto} />
      <div style={{ width: 1, height: 24, background: cores.borda }} />
      <SeletorPreset />
      <div style={{ flex: 1 }} />
      <IndicadorStatus />
      <Dica texto="Mutar: o Discord passa a receber silêncio, mas o MixerX continua aberto. Clique de novo para voltar. Dá para criar um atalho de teclado nas configurações (engrenagem).">
        <Botao
          variante={mudo ? 'perigo' : 'secundario'}
          icone={mudo ? <MicOff size={15} /> : <Mic size={15} />}
          aria-pressed={mudo}
          onClick={() => mutar.mutate(!mudo)}
        >
          {compacto ? null : mudo ? 'Mutado' : 'Mutar'}
        </Botao>
      </Dica>
      <Dica texto="Bypass: desliga todos os efeitos de uma vez e manda a voz crua. Serve para comparar com e sem o MixerX. Lembre de desligar depois!">
        <Botao
          variante={ligado ? 'perigo' : 'secundario'}
          icone={<Power size={15} />}
          aria-pressed={ligado}
          onClick={() => bypass.mutate(!ligado)}
        >
          {compacto ? null : ligado ? 'Bypass ligado' : 'Bypass'}
        </Botao>
      </Dica>
      {aoAbrirAgora && (
        <Dica texto="Agora: como tudo está configurado neste momento (áudio, perfil, voz, efeitos) e os medidores.">
          <Botao icone={<Activity size={15} />} onClick={aoAbrirAgora}>
            {compacto ? null : 'Agora'}
          </Botao>
        </Dica>
      )}
      <Dica texto="Configurações: iniciar com o Windows, atalhos de teclado, bandeja e aviso de mudo.">
        <Botao
          variante="fantasma"
          aria-label="Configurações"
          icone={<Settings2 size={18} />}
          onClick={aoAbrirConfiguracoes}
        />
      </Dica>
    </header>
  )
}
