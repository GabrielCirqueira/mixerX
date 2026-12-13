import { Mic, MicOff, Power, Settings2 } from 'lucide-react'
import { useBypassGeral, useMudo, useStatusMotor } from '../features/motor/hooks/useMotor'
import { SeletorPreset } from '../features/presets/components/SeletorPreset'
import { Botao } from '../shared/components/Botao'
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
export function Cabecalho({ aoAbrirConfiguracoes }: { aoAbrirConfiguracoes: () => void }) {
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
      <Botao
        variante={mudo ? 'perigo' : 'secundario'}
        icone={mudo ? <MicOff size={15} /> : <Mic size={15} />}
        aria-pressed={mudo}
        title="Mutar: o Discord recebe silêncio (atalho configurável)"
        onClick={() => mutar.mutate(!mudo)}
      >
        {mudo ? 'Mutado' : 'Mutar'}
      </Botao>
      <Botao
        variante={ligado ? 'perigo' : 'secundario'}
        icone={<Power size={15} />}
        aria-pressed={ligado}
        title="Bypass geral: ouve o microfone sem nenhum efeito (para comparar)"
        onClick={() => bypass.mutate(!ligado)}
      >
        {ligado ? 'Bypass ligado' : 'Bypass'}
      </Botao>
      <Botao
        variante="fantasma"
        aria-label="Configurações"
        title="Configurações"
        icone={<Settings2 size={18} />}
        onClick={aoAbrirConfiguracoes}
      />
    </header>
  )
}
