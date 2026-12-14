import { Activity, Mic, MicOff, Power, Settings2 } from 'lucide-react'
import { useBypassGeral, useMudo, useStatusMotor } from '../features/motor/hooks/useMotor'
import { SeletorPreset } from '../features/presets/components/SeletorPreset'
import { Botao } from '../shared/components/Botao'
import { Dica } from '../shared/components/Dica'
import { cores } from '../theme/sistema'
import { IndicadorStatus } from './IndicadorStatus'

function Marca() {
  return (
    <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
      <svg width="28" height="28" viewBox="0 0 28 28" aria-hidden="true">
        <rect width="28" height="28" rx="8" fill={cores.cartao} stroke={cores.bordaForte} />
        {[6, 10, 14, 18, 22].map((x, i) => (
          <rect
            key={x}
            x={x - 1}
            y={14 - [3, 6, 9, 6, 3][i]}
            width="2"
            height={[3, 6, 9, 6, 3][i] * 2}
            rx="1"
            fill={cores.sinal}
          />
        ))}
      </svg>
      <span style={{ fontSize: 16, fontWeight: 750, letterSpacing: -0.3 }}>
        Mixer<span style={{ color: cores.sinal }}>X</span>
      </span>
    </div>
  )
}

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
        background: 'rgba(0,0,0,0.85)',
        backdropFilter: 'blur(12px)',
      }}
    >
      <Marca />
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
