import {
  Activity,
  Headphones,
  type LucideIcon,
  Mic,
  Power,
  Send,
  Sparkles,
  VolumeX,
  Wand2,
  X,
} from 'lucide-react'
import type { ReactNode } from 'react'
import { PainelMedidores } from '../features/medidores/components/PainelMedidores'
import { useStatusMotor } from '../features/motor/hooks/useMotor'
import { usePerfisProntos, usePresetAtual } from '../features/presets/hooks/usePresets'
import { useStatusMonitor } from '../features/teste-mic/hooks/useTesteMic'
import { infoVoz } from '../features/vozes/catalogo'
import { useVozAtual } from '../features/vozes/hooks/useVozes'
import { Dica } from '../shared/components/Dica'
import { cores, fontes } from '../theme/sistema'
import { type Pagina, useNavegacao } from './navegacao'
import { resumir } from './resumoEfeitos'

const SUFIXO_AUTOMATICO = ' (personalizado)'

function Cartao({ titulo, children }: { titulo: string; children: ReactNode }) {
  return (
    <section
      style={{
        background: cores.painel,
        border: `1px solid ${cores.borda}`,
        borderRadius: 14,
        padding: 14,
        display: 'flex',
        flexDirection: 'column',
        gap: 8,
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

function Linha({
  icone: Icone,
  rotulo,
  valor,
  cor,
  pagina,
}: {
  icone: LucideIcon
  rotulo: string
  valor: string
  cor?: string
  pagina: Pagina
}) {
  const { ir } = useNavegacao()
  return (
    <button
      type="button"
      className="mx-foco"
      onClick={() => ir(pagina)}
      title={`Abrir ${rotulo.toLowerCase()}`}
      style={{
        display: 'flex',
        alignItems: 'center',
        gap: 10,
        padding: '6px 4px',
        border: 'none',
        borderRadius: 8,
        background: 'transparent',
        cursor: 'pointer',
        textAlign: 'left',
        width: '100%',
      }}
    >
      <Icone size={15} color={cor ?? cores.textoSuave} style={{ flexShrink: 0 }} />
      <span style={{ fontSize: 12, color: cores.textoSuave, flexShrink: 0 }}>{rotulo}</span>
      <span
        style={{
          marginLeft: 'auto',
          fontSize: 12,
          fontWeight: 600,
          color: cor ?? cores.texto,
          whiteSpace: 'nowrap',
          overflow: 'hidden',
          textOverflow: 'ellipsis',
          minWidth: 0,
        }}
      >
        {valor}
      </span>
    </button>
  )
}

/** Como o MixerX está agora: áudio, perfil, voz, monitor. */
export function Situacao() {
  const status = useStatusMotor()
  const atual = usePresetAtual()
  const voz = useVozAtual()
  const monitor = useStatusMonitor()

  const estado = status.data?.estado.tipo
  const rodando = estado === 'rodando'
  const preset = atual.data?.preset
  const personalizado = atual.data?.origem === 'usuario' || atual.data?.alterado === true
  const infoDaVoz = infoVoz(voz.data?.voz)
  const saida = status.data?.saida
  const volumeMonitor = monitor.data?.volumeDb ?? -6

  return (
    <Cartao titulo="Agora">
      <Linha
        icone={Activity}
        rotulo="Áudio"
        valor={
          rodando
            ? 'Ao vivo'
            : estado === 'reconectando'
              ? 'Reconectando…'
              : estado === 'iniciando'
                ? 'Abrindo…'
                : 'Parado'
        }
        cor={rodando ? cores.sinal : estado === 'reconectando' ? cores.alerta : cores.perigo}
        pagina="dispositivos"
      />
      <Linha
        icone={Mic}
        rotulo="Microfone"
        valor={status.data?.entrada?.nome ?? '—'}
        pagina="dispositivos"
      />
      <Linha
        icone={Send}
        rotulo="Envia para"
        valor={saida ? (saida.caboVirtual ? 'Discord (VB-Cable)' : saida.nome) : '—'}
        cor={saida && !saida.caboVirtual ? cores.alerta : undefined}
        pagina="dispositivos"
      />
      <Linha
        icone={Wand2}
        rotulo="Perfil"
        valor={`${preset?.nome.replace(SUFIXO_AUTOMATICO, '') ?? '—'}${personalizado ? ' · meu' : ''}`}
        cor={personalizado ? cores.alerta : undefined}
        pagina="perfis"
      />
      <Linha
        icone={Sparkles}
        rotulo="Voz"
        valor={
          infoDaVoz.voz === 'nenhuma'
            ? 'Normal'
            : `${infoDaVoz.nome} · ${voz.data?.intensidade ?? 100} %`
        }
        cor={infoDaVoz.voz === 'nenhuma' ? undefined : cores.sinal}
        pagina="vozes"
      />
      <Linha
        icone={Headphones}
        rotulo="Ouvindo nos fones"
        valor={monitor.data?.ativo ? `Sim · ${volumeMonitor} dB` : 'Não'}
        cor={monitor.data?.ativo ? cores.sinal : undefined}
        pagina="dispositivos"
      />
      {status.data?.mudo && (
        <Linha icone={VolumeX} rotulo="Mudo" valor="Ligado" cor={cores.perigo} pagina="inicio" />
      )}
      {status.data?.bypass && (
        <Linha
          icone={Power}
          rotulo="Efeitos"
          valor="Desligados (bypass)"
          cor={cores.alerta}
          pagina="inicio"
        />
      )}
    </Cartao>
  )
}

/** Cada efeito do perfil, com o que mudou em relação ao perfil pronto de origem. */
function Efeitos() {
  const atual = usePresetAtual()
  const prontos = usePerfisProntos()
  const preset = atual.data?.preset
  if (!preset) return null

  const base =
    (prontos.data ?? []).find((pronto) => pronto.id === preset.id) ??
    (prontos.data ?? []).find(
      (pronto) => pronto.nome === preset.nome.replace(SUFIXO_AUTOMATICO, '')
    )
  const linhas = resumir(preset.efeitos)
  const antes = base ? resumir(base.efeitos) : null
  const mudancas = antes
    ? linhas.filter(
        (linha, i) => linha.valor !== antes[i]?.valor || linha.ligado !== antes[i]?.ligado
      ).length
    : 0

  return (
    <Cartao titulo="Efeitos do perfil">
      {base && (
        <p style={{ margin: 0, fontSize: 12, color: mudancas ? cores.alerta : cores.textoSuave }}>
          {mudancas
            ? `${mudancas} ajuste${mudancas > 1 ? 's' : ''} diferente${mudancas > 1 ? 's' : ''} de “${base.nome}” (em amarelo).`
            : `Igual ao perfil pronto “${base.nome}”.`}
        </p>
      )}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 2 }}>
        {linhas.map((linha, i) => {
          const anterior = antes?.[i]
          const mudou =
            !!anterior && (anterior.valor !== linha.valor || anterior.ligado !== linha.ligado)
          const textoAntes = anterior
            ? `Antes: ${anterior.ligado ? anterior.valor : 'desligado'}`
            : undefined
          return (
            <Dica key={linha.chave} texto={mudou ? textoAntes : undefined} bloco>
              <div
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: 8,
                  padding: '5px 6px',
                  borderRadius: 8,
                  background: mudou ? cores.alertaSuave : 'transparent',
                }}
              >
                <span
                  style={{
                    width: 7,
                    height: 7,
                    borderRadius: '50%',
                    flexShrink: 0,
                    background: linha.ligado ? cores.sinal : cores.textoApagado,
                  }}
                />
                <span
                  style={{ fontSize: 12, color: linha.ligado ? cores.texto : cores.textoApagado }}
                >
                  {linha.rotulo}
                </span>
                <span
                  style={{
                    marginLeft: 'auto',
                    fontSize: 11,
                    fontFamily: fontes.numeros,
                    color: mudou
                      ? cores.alerta
                      : linha.ligado
                        ? cores.textoSuave
                        : cores.textoApagado,
                    whiteSpace: 'nowrap',
                  }}
                >
                  {linha.ligado ? linha.valor : 'desligado'}
                </span>
              </div>
            </Dica>
          )
        })}
      </div>
    </Cartao>
  )
}

/**
 * Coluna da direita: medidores e um retrato de tudo o que está configurado.
 * Em janelas estreitas vira uma gaveta por cima do conteúdo (`flutuante`).
 */
export function PainelAgora({
  flutuante = false,
  aoFechar,
}: { flutuante?: boolean; aoFechar?: () => void }) {
  const painel = (
    <aside
      aria-label="Situação atual"
      style={{
        ...(flutuante
          ? {
              position: 'fixed',
              top: 0,
              right: 0,
              bottom: 0,
              width: 340,
              maxWidth: '92vw',
              zIndex: 40,
              boxShadow: '-24px 0 60px rgba(0,0,0,0.7)',
            }
          : {}),
        borderLeft: `1px solid ${cores.borda}`,
        overflowY: 'auto',
        padding: 14,
        display: 'flex',
        flexDirection: 'column',
        gap: 14,
        background: cores.fundo,
      }}
    >
      {flutuante && (
        <button
          type="button"
          className="mx-foco"
          onClick={aoFechar}
          style={{
            alignSelf: 'flex-end',
            display: 'flex',
            alignItems: 'center',
            gap: 6,
            padding: '6px 10px',
            borderRadius: 8,
            border: `1px solid ${cores.borda}`,
            background: cores.controle,
            color: cores.textoSuave,
            cursor: 'pointer',
            fontSize: 12,
          }}
        >
          <X size={14} /> Fechar
        </button>
      )}
      <Situacao />
      <PainelMedidores />
      <Efeitos />
    </aside>
  )
  if (!flutuante) return painel
  return (
    <>
      <button
        type="button"
        aria-label="Fechar o painel"
        onClick={aoFechar}
        style={{
          position: 'fixed',
          inset: 0,
          zIndex: 39,
          border: 'none',
          background: 'rgba(0,0,0,0.55)',
          cursor: 'default',
        }}
      />
      {painel}
    </>
  )
}
