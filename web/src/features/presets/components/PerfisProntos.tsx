import {
  Gamepad2,
  Headphones,
  Keyboard,
  Laptop,
  Leaf,
  type LucideIcon,
  Mic,
  Radio,
  Save,
  Sliders,
  Volume1,
  Wind,
} from 'lucide-react'
import { useState } from 'react'
import { Botao } from '../../../shared/components/Botao'
import { Dialogo } from '../../../shared/components/Dialogo'
import { Dica } from '../../../shared/components/Dica'
import { cores } from '../../../theme/sistema'
import {
  usarAplicarPreset,
  usarRenomear,
  usarSalvarComo,
  useListaPresets,
  usePresetAtual,
} from '../hooks/usePresets'

const NOME_MAXIMO = 60
const SUFIXO_AUTOMATICO = ' (personalizado)'

/** Ícone e explicação de cada perfil pronto (pelo id fixo do preset de fábrica). */
const PERFIS: Record<string, { icone: LucideIcon; resumo: string }> = {
  '00000000-0000-4000-8000-000000000001': {
    icone: Mic,
    resumo: 'Equilibrado para quase tudo. Comece por aqui se não souber qual escolher.',
  },
  '00000000-0000-4000-8000-000000000002': {
    icone: Gamepad2,
    resumo: 'Voz clara e no mesmo volume para calls e jogos. Corta o ruído do PC.',
  },
  '00000000-0000-4000-8000-000000000009': {
    icone: Headphones,
    resumo: 'Para o microfone do próprio fone. Tira o abafado e o sopro da respiração.',
  },
  '00000000-0000-4000-8000-000000000008': {
    icone: Laptop,
    resumo: 'Para o microfone embutido do notebook: tira ventoinha e eco, dá mais presença.',
  },
  '00000000-0000-4000-8000-000000000006': {
    icone: Keyboard,
    resumo: 'Silencia o teclado e o mouse entre as frases, sem cortar o fim das palavras.',
  },
  '00000000-0000-4000-8000-000000000004': {
    icone: Wind,
    resumo: 'Ruído forte (ventilador, rua, ar-condicionado). A IA trabalha no máximo.',
  },
  '00000000-0000-4000-8000-000000000007': {
    icone: Leaf,
    resumo: 'Quarto silencioso e microfone bom: mexe pouco e deixa a voz bem natural.',
  },
  '00000000-0000-4000-8000-000000000003': {
    icone: Radio,
    resumo: 'Lives e gravações: voz mais encorpada, sibilos suaves e volume firme.',
  },
  '00000000-0000-4000-8000-000000000005': {
    icone: Volume1,
    resumo: 'Voz macia, sem agudos ásperos. Bom para falar baixo ou de noite.',
  },
}

function Cartao({
  ativo,
  icone: Icone,
  nome,
  resumo,
  aoEscolher,
  desabilitado,
}: {
  ativo: boolean
  icone: LucideIcon
  nome: string
  resumo: string
  aoEscolher: () => void
  desabilitado?: boolean
}) {
  return (
    <Dica texto={ativo ? `${resumo} (em uso agora)` : `${resumo} Clique para usar.`} bloco>
      <button
        type="button"
        className="mx-foco"
        onClick={aoEscolher}
        disabled={desabilitado}
        aria-pressed={ativo}
        style={{
          width: '100%',
          height: '100%',
          display: 'flex',
          gap: 10,
          alignItems: 'flex-start',
          textAlign: 'left',
          padding: '12px 12px',
          borderRadius: 12,
          cursor: desabilitado ? 'wait' : 'pointer',
          background: ativo ? cores.sinalSuave : cores.controle,
          border: `1px solid ${ativo ? cores.sinal : cores.borda}`,
          boxShadow: ativo ? `0 0 0 1px ${cores.sinal} inset` : 'none',
          transition: 'background 120ms, border-color 120ms',
        }}
      >
        <Icone
          size={18}
          color={ativo ? cores.sinal : cores.textoSuave}
          style={{ flexShrink: 0, marginTop: 1 }}
        />
        <span style={{ display: 'flex', flexDirection: 'column', gap: 3, minWidth: 0 }}>
          <span style={{ fontSize: 13, fontWeight: 600, color: cores.texto }}>{nome}</span>
          <span style={{ fontSize: 12, lineHeight: 1.4, color: cores.textoSuave }}>{resumo}</span>
        </span>
      </button>
    </Dica>
  )
}

/**
 * Perfis prontos: um clique aplica todos os ajustes de um caso comum. Mexer em qualquer
 * controle transforma o perfil em "Personalizado", que pode ser salvo com um nome.
 */
export function PerfisProntos() {
  const atual = usePresetAtual()
  const lista = useListaPresets()
  const aplicar = usarAplicarPreset()
  const salvarComo = usarSalvarComo()
  const renomear = usarRenomear()
  const [dialogo, setDialogo] = useState(false)
  const [nome, setNome] = useState('')

  const preset = atual.data?.preset
  const deFabrica = atual.data?.origem === 'fabrica'
  const personalizado = !!preset && (!deFabrica || atual.data?.alterado === true)
  const automatico = !deFabrica && !!preset?.nome.endsWith(SUFIXO_AUTOMATICO)
  const fabrica = (lista.data ?? []).filter((p) => p.origem === 'fabrica')
  const meus = (lista.data ?? []).filter((p) => p.origem === 'usuario')

  const abrirSalvar = () => {
    const base = preset?.nome.replace(SUFIXO_AUTOMATICO, '') ?? ''
    setNome(automatico || deFabrica ? `Meu ${base}`.slice(0, NOME_MAXIMO) : (preset?.nome ?? ''))
    setDialogo(true)
  }

  const confirmar = () => {
    const limpo = nome.trim()
    if (!preset || !limpo) return
    // A cópia automática ("X (personalizado)") só ganha o nome; nos demais casos cria um novo.
    if (automatico) renomear.mutate({ id: preset.id, nome: limpo })
    else salvarComo.mutate(limpo)
    setDialogo(false)
  }

  return (
    <section
      style={{
        background: cores.painel,
        border: `1px solid ${cores.borda}`,
        borderRadius: 16,
        padding: 16,
        display: 'flex',
        flexDirection: 'column',
        gap: 12,
      }}
    >
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: 12,
          flexWrap: 'wrap',
        }}
      >
        <div>
          <h2 style={{ margin: 0, fontSize: 15, fontWeight: 700 }}>Perfis prontos</h2>
          <p style={{ margin: '2px 0 0', fontSize: 12, color: cores.textoSuave }}>
            Escolha o que mais parece com o seu caso: todos os ajustes já vêm certos. Mexeu em algo?
            Vira “Personalizado” e você salva com o nome que quiser.
          </p>
        </div>
        {personalizado && (
          <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
            <span
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: 6,
                fontSize: 13,
                color: cores.alerta,
              }}
            >
              <Sliders size={15} />
              Personalizado
              {deFabrica || automatico
                ? ` (a partir de “${preset?.nome.replace(SUFIXO_AUTOMATICO, '')}”)`
                : `: ${preset?.nome}`}
            </span>
            {(deFabrica || automatico) && (
              <Dica texto="Guarda os ajustes atuais com um nome seu. Ele aparece em “Meus perfis” para usar quando quiser.">
                <Botao compacto variante="primario" onClick={abrirSalvar}>
                  <Save size={14} /> Salvar com nome
                </Botao>
              </Dica>
            )}
          </div>
        )}
      </div>

      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fill, minmax(230px, 1fr))',
          gap: 8,
        }}
      >
        {fabrica.map((item) => {
          const perfil = PERFIS[item.id] ?? { icone: Mic, resumo: 'Perfil pronto do MixerX.' }
          return (
            <Cartao
              key={item.id}
              ativo={deFabrica && !atual.data?.alterado && preset?.id === item.id}
              icone={perfil.icone}
              nome={item.nome}
              resumo={perfil.resumo}
              desabilitado={aplicar.isPending}
              aoEscolher={() => aplicar.mutate(item.id)}
            />
          )
        })}
      </div>

      {meus.length > 0 && (
        <>
          <h3
            style={{
              margin: '4px 0 0',
              fontSize: 11,
              letterSpacing: 0.8,
              textTransform: 'uppercase',
              color: cores.textoApagado,
            }}
          >
            Meus perfis
          </h3>
          <div
            style={{
              display: 'grid',
              gridTemplateColumns: 'repeat(auto-fill, minmax(230px, 1fr))',
              gap: 8,
            }}
          >
            {meus.map((item) => (
              <Cartao
                key={item.id}
                ativo={preset?.id === item.id}
                icone={Sliders}
                nome={item.nome}
                resumo="Salvo por você. Ajustes feitos nele são gravados sozinhos."
                desabilitado={aplicar.isPending}
                aoEscolher={() => aplicar.mutate(item.id)}
              />
            ))}
          </div>
        </>
      )}

      <Dialogo
        aberto={dialogo}
        aoFechar={() => setDialogo(false)}
        titulo="Salvar o meu perfil"
        rodape={
          <>
            <Botao variante="fantasma" onClick={() => setDialogo(false)}>
              Cancelar
            </Botao>
            <Botao variante="primario" disabled={!nome.trim()} onClick={confirmar}>
              Salvar
            </Botao>
          </>
        }
      >
        <label style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
          <span style={{ fontSize: 12, color: cores.textoSuave }}>
            Nome do perfil (até {NOME_MAXIMO} caracteres)
          </span>
          <input
            // biome-ignore lint/a11y/noAutofocus: diálogo aberto pelo usuário para digitar o nome
            autoFocus
            maxLength={NOME_MAXIMO}
            value={nome}
            onChange={(evento) => setNome(evento.target.value)}
            onKeyDown={(evento) => evento.key === 'Enter' && confirmar()}
            className="mx-foco"
            style={{
              height: 38,
              padding: '0 12px',
              borderRadius: 9,
              background: cores.fundo,
              color: cores.texto,
              border: `1px solid ${cores.bordaForte}`,
              fontSize: 14,
            }}
          />
        </label>
      </Dialogo>
    </section>
  )
}
