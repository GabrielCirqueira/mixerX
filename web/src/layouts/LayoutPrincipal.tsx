import { useState } from 'react'
import { PainelConfiguracoes } from '../features/configuracoes/components/PainelConfiguracoes'
import { CadeiaEfeitos } from '../features/efeitos/components/CadeiaEfeitos'
import { PainelEntrada } from '../features/entrada/components/PainelEntrada'
import { useAvisosDispositivo } from '../features/entrada/hooks/useDispositivos'
import { OuvirMinhaVoz } from '../features/facil/components/OuvirMinhaVoz'
import { PainelFacil } from '../features/facil/components/PainelFacil'
import { useAlertasMotor } from '../features/motor/hooks/useMotor'
import { PerfisProntos } from '../features/presets/components/PerfisProntos'
import { Dica } from '../shared/components/Dica'
import { Opcoes } from '../shared/components/audio'
import { executandoNoTauri } from '../shared/tauri'
import { cores } from '../theme/sistema'
import { AvisoBandeja } from './AvisoBandeja'
import { AvisoSaidaPadrao } from './AvisoSaidaPadrao'
import { BannerAudio } from './BannerAudio'
import { Cabecalho } from './Cabecalho'

type Modo = 'facil' | 'completo' | 'avancado'

function Painel({ titulo, children }: { titulo: string; children: React.ReactNode }) {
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
      <h2
        style={{
          margin: 0,
          fontSize: 11,
          letterSpacing: 0.8,
          textTransform: 'uppercase',
          color: cores.textoApagado,
        }}
      >
        {titulo}
      </h2>
      {children}
    </section>
  )
}

/** Cabeçalho + cadeia no centro + coluna lateral com entrada e medidores. */
export function LayoutPrincipal({ lateral }: { lateral?: React.ReactNode }) {
  const [configuracoes, setConfiguracoes] = useState(false)
  const [modo, setModoEstado] = useState<Modo>(
    () => (localStorage.getItem('mixerx.modo') as Modo | null) ?? 'facil'
  )
  const setModo = (novo: Modo) => {
    localStorage.setItem('mixerx.modo', novo)
    setModoEstado(novo)
  }
  useAlertasMotor()
  useAvisosDispositivo()

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh' }}>
      <Cabecalho aoAbrirConfiguracoes={() => setConfiguracoes(true)} />
      <AvisoSaidaPadrao />
      <BannerAudio />
      {!executandoNoTauri() && (
        <div
          style={{
            padding: '8px 20px',
            fontSize: 12,
            background: cores.alertaSuave,
            color: cores.alerta,
          }}
        >
          Pré-visualização no navegador: abra pelo app (make dev) para controlar o áudio.
        </div>
      )}
      <div
        style={{
          flex: 1,
          minHeight: 0,
          display: 'grid',
          gridTemplateColumns: 'minmax(0, 1fr) 320px',
        }}
      >
        <main
          style={{
            overflowY: 'auto',
            padding: 20,
            display: 'flex',
            flexDirection: 'column',
            gap: 16,
          }}
        >
          <div
            style={{
              display: 'flex',
              alignItems: 'flex-end',
              justifyContent: 'space-between',
              gap: 16,
            }}
          >
            <div>
              <h1 style={{ margin: 0, fontSize: 20, fontWeight: 700, letterSpacing: -0.3 }}>
                {modo === 'facil' ? 'Ajuste a sua voz' : 'Todos os efeitos'}
              </h1>
              <p style={{ margin: '4px 0 0', fontSize: 13, color: cores.textoSuave }}>
                {modo === 'facil'
                  ? 'O essencial, em 5 passos. Passe o mouse em qualquer controle para ver o que ele faz.'
                  : 'Na ordem em que a sua voz passa. Passe o mouse em qualquer controle para ver o que ele faz.'}
              </p>
            </div>
            <Dica texto="Fácil: só os 5 ajustes essenciais, em português simples. Completo: todos os efeitos com os controles principais. Avançado: todos os controles de cada efeito, para quem já entende de áudio.">
              <Opcoes
                rotulo="Modo"
                valor={modo}
                opcoes={[
                  { valor: 'facil', texto: 'Fácil' },
                  { valor: 'completo', texto: 'Completo' },
                  { valor: 'avancado', texto: 'Avançado' },
                ]}
                aoMudar={setModo}
              />
            </Dica>
          </div>
          <OuvirMinhaVoz />
          <PerfisProntos />
          {modo === 'facil' ? <PainelFacil /> : <CadeiaEfeitos avancado={modo === 'avancado'} />}
        </main>
        <aside
          style={{
            borderLeft: `1px solid ${cores.borda}`,
            overflowY: 'auto',
            padding: 16,
            display: 'flex',
            flexDirection: 'column',
            gap: 16,
            background: cores.fundo,
          }}
        >
          {lateral}
          <Painel titulo="Entrada e saída">
            <PainelEntrada />
          </Painel>
        </aside>
      </div>
      <PainelConfiguracoes aberto={configuracoes} aoFechar={() => setConfiguracoes(false)} />
      <AvisoBandeja />
    </div>
  )
}
