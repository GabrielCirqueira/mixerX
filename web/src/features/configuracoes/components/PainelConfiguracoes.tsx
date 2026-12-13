import { Drawer, Portal } from '@chakra-ui/react'
import { X } from 'lucide-react'
import type { ReactNode } from 'react'
import { Botao } from '../../../shared/components/Botao'
import { Interruptor, Opcoes } from '../../../shared/components/audio'
import { cores } from '../../../theme/sistema'
import { PainelEntrada } from '../../entrada/components/PainelEntrada'
import { useInfoApp } from '../../motor/hooks/useMotor'
import type { ConfiguracaoApp } from '../api'
import { useConfiguracao, useSalvarConfiguracao } from '../hooks/useConfiguracao'
import { CampoAtalho } from './CampoAtalho'

function Secao({ titulo, children }: { titulo: string; children: ReactNode }) {
  return (
    <section
      style={{
        display: 'flex',
        flexDirection: 'column',
        gap: 12,
        paddingBottom: 20,
        borderBottom: `1px solid ${cores.borda}`,
      }}
    >
      <h3
        style={{
          margin: 0,
          fontSize: 11,
          letterSpacing: 0.8,
          textTransform: 'uppercase',
          color: cores.textoApagado,
        }}
      >
        {titulo}
      </h3>
      {children}
    </section>
  )
}

function Linha({
  texto,
  detalhe,
  children,
}: { texto: string; detalhe?: string; children: ReactNode }) {
  return (
    <div
      style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 12 }}
    >
      <div>
        <div style={{ fontSize: 13 }}>{texto}</div>
        {detalhe && <div style={{ fontSize: 12, color: cores.textoSuave }}>{detalhe}</div>}
      </div>
      {children}
    </div>
  )
}

type Preferencia =
  | 'iniciar_com_windows'
  | 'iniciar_minimizado'
  | 'fechar_para_bandeja'
  | 'mostrar_overlay_mudo'
type Acao = keyof ConfiguracaoApp['atalhos']

const ACOES: ReadonlyArray<{ chave: Acao; texto: string }> = [
  { chave: 'alternar_mudo', texto: 'Mutar / desmutar' },
  { chave: 'push_to_talk', texto: 'Segurar para falar' },
  { chave: 'alternar_bypass', texto: 'Bypass geral' },
  { chave: 'proximo_preset', texto: 'Próximo preset' },
  { chave: 'preset_anterior', texto: 'Preset anterior' },
]

/** Gaveta de configurações: dispositivos, inicialização, aparência e sobre. */
export function PainelConfiguracoes({
  aberto,
  aoFechar,
}: { aberto: boolean; aoFechar: () => void }) {
  const configuracao = useConfiguracao()
  const salvar = useSalvarConfiguracao()
  const info = useInfoApp()

  const alternar = (chave: Preferencia, valor: boolean) => {
    if (configuracao.data) {
      salvar.mutate({
        ...configuracao.data,
        interface: { ...configuracao.data.interface, [chave]: valor },
      })
    }
  }

  const preferencias: ReadonlyArray<{ chave: Preferencia; texto: string; detalhe: string }> = [
    {
      chave: 'iniciar_com_windows',
      texto: 'Iniciar com o Windows',
      detalhe: 'O mic já sai tratado ao ligar o PC',
    },
    { chave: 'iniciar_minimizado', texto: 'Iniciar minimizado', detalhe: 'Abre direto na bandeja' },
    {
      chave: 'fechar_para_bandeja',
      texto: 'Fechar para a bandeja',
      detalhe: 'O X esconde a janela e o áudio continua',
    },
    {
      chave: 'mostrar_overlay_mudo',
      texto: 'Aviso "MUTADO" na tela',
      detalhe: 'Canto superior direito, por cima de jogos',
    },
  ]

  const atalhos = configuracao.data?.atalhos
  const repetidos = new Set(
    ACOES.map((a) => atalhos?.[a.chave]).filter(
      (valor, indice, todos): valor is string => !!valor && todos.indexOf(valor) !== indice
    )
  )
  const mudarAtalho = (chave: Acao, valor: string | null) => {
    if (configuracao.data) {
      salvar.mutate({
        ...configuracao.data,
        atalhos: { ...configuracao.data.atalhos, [chave]: valor },
      })
    }
  }

  return (
    <Drawer.Root
      open={aberto}
      onOpenChange={(detalhes) => !detalhes.open && aoFechar()}
      placement="end"
      size="sm"
    >
      <Portal>
        <Drawer.Backdrop style={{ background: 'rgba(0,0,0,0.6)' }} />
        <Drawer.Positioner>
          <Drawer.Content
            style={{
              background: cores.painel,
              borderLeft: `1px solid ${cores.bordaForte}`,
              color: cores.texto,
            }}
          >
            <Drawer.Header
              style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}
            >
              <Drawer.Title style={{ fontSize: 16 }}>Configurações</Drawer.Title>
              <Botao
                variante="fantasma"
                compacto
                aria-label="Fechar"
                icone={<X size={16} />}
                onClick={aoFechar}
              />
            </Drawer.Header>
            <Drawer.Body style={{ display: 'flex', flexDirection: 'column', gap: 20 }}>
              <Secao titulo="Dispositivos">
                <PainelEntrada />
              </Secao>
              <Secao titulo="Se o microfone sumir">
                <Opcoes
                  rotulo="Enquanto o microfone escolhido estiver desconectado"
                  valor={configuracao.data?.fallback_entrada ?? 'esperar_escolhido'}
                  opcoes={[
                    { valor: 'esperar_escolhido', texto: 'Ficar mudo e esperar' },
                    { valor: 'usar_padrao', texto: 'Usar o padrão do Windows' },
                  ]}
                  aoMudar={(fallback_entrada) => {
                    if (configuracao.data) salvar.mutate({ ...configuracao.data, fallback_entrada })
                  }}
                />
              </Secao>
              <Secao titulo="Inicialização">
                {preferencias.map((p) => (
                  <Linha key={p.chave} texto={p.texto} detalhe={p.detalhe}>
                    <Interruptor
                      ligado={configuracao.data?.interface[p.chave] ?? false}
                      rotulo={p.texto}
                      desabilitado={!configuracao.data}
                      aoAlternar={(valor) => alternar(p.chave, valor)}
                    />
                  </Linha>
                ))}
              </Secao>
              <Secao titulo="Atalhos globais">
                <p style={{ margin: 0, fontSize: 12, color: cores.textoSuave }}>
                  Funcionam com o MixerX na bandeja e com jogos em tela cheia.
                </p>
                {ACOES.map((acao) => (
                  <CampoAtalho
                    key={acao.chave}
                    rotulo={acao.texto}
                    valor={atalhos?.[acao.chave] ?? null}
                    conflito={!!atalhos?.[acao.chave] && repetidos.has(atalhos?.[acao.chave] ?? '')}
                    aoMudar={(valor) => mudarAtalho(acao.chave, valor)}
                  />
                ))}
              </Secao>
              <Secao titulo="Aparência">
                <Linha
                  texto="Tema"
                  detalhe="O MixerX é escuro de propósito: some na tela durante jogos e lives"
                >
                  <span style={{ fontSize: 13, color: cores.textoSuave }}>Escuro</span>
                </Linha>
                <Linha texto="Idioma">
                  <span style={{ fontSize: 13, color: cores.textoSuave }}>Português (Brasil)</span>
                </Linha>
              </Secao>
              <section style={{ fontSize: 12, color: cores.textoApagado }}>
                MixerX {info.data?.versao ?? ''} · áudio {info.data?.backendAudio ?? ''}
              </section>
            </Drawer.Body>
          </Drawer.Content>
        </Drawer.Positioner>
      </Portal>
    </Drawer.Root>
  )
}
