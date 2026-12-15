import type { ReactNode } from 'react'
import { Mosaico } from '../../../shared/components/Mosaico'
import { Interruptor, Opcoes } from '../../../shared/components/audio'
import { cores } from '../../../theme/sistema'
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
        padding: 18,
        borderRadius: 16,
        background: cores.painel,
        border: `1px solid ${cores.borda}`,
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
/** Preferências do app: inicialização, atalhos, microfone que some e aparência. */
export function ConteudoConfiguracoes() {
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
      texto: 'Iniciar junto com o sistema',
      detalhe:
        'Ao ligar o PC, o MixerX abre escondido na bandeja (perto do relógio) e a voz já sai tratada, sempre ativa',
    },
    {
      chave: 'iniciar_minimizado',
      texto: 'Abrir sempre minimizado',
      detalhe: 'Também quando você abre o MixerX pelo atalho: vai direto para a bandeja',
    },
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
    <Mosaico larguraMinima={380} colunasMaximas={2}>
      <Secao key="microfone" titulo="Se o microfone sumir">
        <Opcoes
          rotulo="Enquanto o microfone escolhido estiver desconectado"
          valor={configuracao.data?.fallback_entrada ?? 'esperar_escolhido'}
          opcoes={[
            { valor: 'esperar_escolhido', texto: 'Ficar mudo e esperar' },
            { valor: 'usar_padrao', texto: 'Usar o microfone padrão do sistema' },
          ]}
          aoMudar={(fallback_entrada) => {
            if (configuracao.data) salvar.mutate({ ...configuracao.data, fallback_entrada })
          }}
        />
      </Secao>
      <Secao key="inicio" titulo="Inicialização">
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
      <Secao key="atalhos" titulo="Atalhos globais">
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
      <Secao key="aparencia" titulo="Aparência">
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
      <Secao key="sobre" titulo="Sobre">
        <Linha texto="Versão">
          <span style={{ fontSize: 13, color: cores.textoSuave }}>
            MixerX {info.data?.versao ?? ''}
          </span>
        </Linha>
        <Linha texto="Áudio">
          <span style={{ fontSize: 13, color: cores.textoSuave }}>
            {info.data?.backendAudio ?? '—'}
          </span>
        </Linha>
      </Secao>
    </Mosaico>
  )
}
