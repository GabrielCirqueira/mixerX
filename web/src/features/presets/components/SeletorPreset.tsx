import { Menu, Portal } from '@chakra-ui/react'
import {
  Check,
  ChevronDown,
  Copy,
  Download,
  FilePlus2,
  Pencil,
  Save,
  Trash2,
  Upload,
} from 'lucide-react'
import { type ReactNode, useState } from 'react'
import { Botao } from '../../../shared/components/Botao'
import { Dialogo } from '../../../shared/components/Dialogo'
import { Dica } from '../../../shared/components/Dica'
import { cores } from '../../../theme/sistema'
import {
  usarApagar,
  usarAplicarPreset,
  usarDuplicar,
  usarExportar,
  usarImportar,
  usarRenomear,
  usarSalvarComo,
  usarSalvarPreset,
  useListaPresets,
  usePresetAtual,
} from '../hooks/usePresets'

type Pedido = { tipo: 'salvar_como' } | { tipo: 'renomear' } | { tipo: 'apagar' } | null

const NOME_MAXIMO = 60

function ItemMenu({
  valor,
  icone,
  children,
  perigo,
}: { valor: string; icone: ReactNode; children: ReactNode; perigo?: boolean }) {
  return (
    <Menu.Item
      value={valor}
      style={{ gap: 10, color: perigo ? cores.perigo : cores.texto, cursor: 'pointer' }}
    >
      {icone}
      {children}
    </Menu.Item>
  )
}

/** Preset ativo no cabeçalho: troca, salva e gerencia presets. */
export function SeletorPreset() {
  const atual = usePresetAtual()
  const lista = useListaPresets()
  const aplicar = usarAplicarPreset()
  const salvar = usarSalvarPreset()
  const salvarComo = usarSalvarComo()
  const renomear = usarRenomear()
  const duplicar = usarDuplicar()
  const apagar = usarApagar()
  const importar = usarImportar()
  const exportar = usarExportar()
  const [pedido, setPedido] = useState<Pedido>(null)
  const [nome, setNome] = useState('')

  const preset = atual.data?.preset
  const deFabrica = atual.data?.origem === 'fabrica'
  const fabrica = (lista.data ?? []).filter((p) => p.origem === 'fabrica')
  const usuario = (lista.data ?? []).filter((p) => p.origem === 'usuario')

  const escolher = (valor: string) => {
    if (!preset) return
    if (valor.startsWith('preset:')) {
      const id = valor.slice('preset:'.length)
      if (id !== preset.id) aplicar.mutate(id)
      return
    }
    switch (valor) {
      case 'salvar':
        salvar.mutate(undefined)
        break
      case 'salvar_como':
        setNome(`${preset.nome} (2)`.slice(0, NOME_MAXIMO))
        setPedido({ tipo: 'salvar_como' })
        break
      case 'renomear':
        setNome(preset.nome)
        setPedido({ tipo: 'renomear' })
        break
      case 'duplicar':
        duplicar.mutate(preset.id)
        break
      case 'apagar':
        setPedido({ tipo: 'apagar' })
        break
      case 'importar':
        importar.mutate()
        break
      case 'exportar':
        exportar.mutate(preset.id)
        break
    }
  }

  const confirmarNome = () => {
    const limpo = nome.trim()
    if (!preset || !limpo) return
    if (pedido?.tipo === 'salvar_como') salvarComo.mutate(limpo)
    if (pedido?.tipo === 'renomear') renomear.mutate({ id: preset.id, nome: limpo })
    setPedido(null)
  }

  const grupo = (titulo: string, itens: typeof fabrica) =>
    itens.length > 0 && (
      <Menu.ItemGroup>
        <Menu.ItemGroupLabel
          style={{
            fontSize: 11,
            color: cores.textoApagado,
            textTransform: 'uppercase',
            letterSpacing: 0.6,
          }}
        >
          {titulo}
        </Menu.ItemGroupLabel>
        {itens.map((item) => (
          <Menu.Item
            key={item.id}
            value={`preset:${item.id}`}
            style={{ justifyContent: 'space-between', cursor: 'pointer', color: cores.texto }}
          >
            <span style={{ overflow: 'hidden', textOverflow: 'ellipsis' }}>{item.nome}</span>
            {item.id === preset?.id && <Check size={14} color={cores.sinal} />}
          </Menu.Item>
        ))}
      </Menu.ItemGroup>
    )

  return (
    <>
      <Menu.Root
        onSelect={(detalhes) => escolher(detalhes.value)}
        positioning={{ placement: 'bottom-start' }}
      >
        <Menu.Trigger asChild>
          <button
            type="button"
            className="mx-foco"
            aria-label="Perfil ativo"
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 10,
              height: 38,
              padding: '0 12px',
              minWidth: 220,
              maxWidth: 340,
              borderRadius: 10,
              background: cores.controle,
              border: `1px solid ${cores.bordaForte}`,
              cursor: 'pointer',
            }}
          >
            <span
              style={{
                display: 'flex',
                flexDirection: 'column',
                alignItems: 'flex-start',
                flex: 1,
                minWidth: 0,
              }}
            >
              <span
                style={{
                  fontSize: 10,
                  color: cores.textoApagado,
                  textTransform: 'uppercase',
                  letterSpacing: 0.8,
                }}
              >
                Perfil {deFabrica ? '· pronto' : '· meu'}
              </span>
              <span
                style={{
                  fontSize: 13,
                  fontWeight: 600,
                  whiteSpace: 'nowrap',
                  overflow: 'hidden',
                  textOverflow: 'ellipsis',
                  maxWidth: '100%',
                }}
              >
                {preset?.nome ?? '—'}
              </span>
            </span>
            {atual.data?.alterado && (
              <span
                title="Personalizado: será salvo em instantes"
                style={{
                  width: 8,
                  height: 8,
                  borderRadius: '50%',
                  background: cores.alerta,
                  boxShadow: `0 0 8px ${cores.alerta}`,
                }}
              />
            )}
            <ChevronDown size={16} color={cores.textoSuave} />
          </button>
        </Menu.Trigger>
        <Portal>
          <Menu.Positioner>
            <Menu.Content
              style={{
                background: cores.cartao,
                border: `1px solid ${cores.bordaForte}`,
                minWidth: 260,
                maxHeight: 460,
                overflowY: 'auto',
              }}
            >
              {grupo('Perfis prontos', fabrica)}
              {grupo('Meus perfis', usuario)}
              <Menu.Separator style={{ borderColor: cores.borda }} />
              <ItemMenu valor="salvar" icone={<Save size={14} />}>
                Salvar agora
              </ItemMenu>
              <ItemMenu valor="salvar_como" icone={<FilePlus2 size={14} />}>
                Salvar como…
              </ItemMenu>
              {!deFabrica && (
                <ItemMenu valor="renomear" icone={<Pencil size={14} />}>
                  Renomear…
                </ItemMenu>
              )}
              <ItemMenu valor="duplicar" icone={<Copy size={14} />}>
                Duplicar
              </ItemMenu>
              <ItemMenu valor="importar" icone={<Download size={14} />}>
                Importar arquivo…
              </ItemMenu>
              <ItemMenu valor="exportar" icone={<Upload size={14} />}>
                Exportar…
              </ItemMenu>
              {!deFabrica && (
                <ItemMenu valor="apagar" icone={<Trash2 size={14} />} perigo>
                  Apagar…
                </ItemMenu>
              )}
            </Menu.Content>
          </Menu.Positioner>
        </Portal>
      </Menu.Root>
      <div style={{ display: 'flex', gap: 6 }}>
        {!deFabrica && atual.data?.alterado && (
          <Dica texto="Grava os ajustes atuais neste perfil. (Ele também se salva sozinho 1 segundo depois de cada mudança.)">
            <Botao compacto onClick={() => salvar.mutate(undefined)} disabled={salvar.isPending}>
              <Save size={14} /> Salvar
            </Botao>
          </Dica>
        )}
        <Dica
          texto={
            deFabrica
              ? 'Os perfis prontos não mudam. Salve os seus ajustes com um nome para poder voltar a eles quando quiser.'
              : 'Cria um perfil novo com os ajustes atuais, com o nome que você escolher.'
          }
        >
          <Botao
            compacto
            variante={deFabrica && atual.data?.alterado ? 'primario' : undefined}
            onClick={() => setPedido({ tipo: 'salvar_como' })}
          >
            <FilePlus2 size={14} /> {deFabrica ? 'Salvar meus ajustes' : 'Salvar como novo'}
          </Botao>
        </Dica>
      </div>

      <Dialogo
        aberto={pedido?.tipo === 'salvar_como' || pedido?.tipo === 'renomear'}
        aoFechar={() => setPedido(null)}
        titulo={pedido?.tipo === 'renomear' ? 'Renomear perfil' : 'Salvar como novo perfil'}
        rodape={
          <>
            <Botao variante="fantasma" onClick={() => setPedido(null)}>
              Cancelar
            </Botao>
            <Botao variante="primario" disabled={!nome.trim()} onClick={confirmarNome}>
              {pedido?.tipo === 'renomear' ? 'Renomear' : 'Salvar'}
            </Botao>
          </>
        }
      >
        <label style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
          <span style={{ fontSize: 12, color: cores.textoSuave }}>
            Nome (até {NOME_MAXIMO} caracteres)
          </span>
          <input
            // biome-ignore lint/a11y/noAutofocus: diálogo aberto pelo usuário para digitar o nome
            autoFocus
            maxLength={NOME_MAXIMO}
            value={nome}
            onChange={(evento) => setNome(evento.target.value)}
            onKeyDown={(evento) => evento.key === 'Enter' && confirmarNome()}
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

      <Dialogo
        aberto={pedido?.tipo === 'apagar'}
        aoFechar={() => setPedido(null)}
        titulo="Apagar perfil?"
        rodape={
          <>
            <Botao variante="fantasma" onClick={() => setPedido(null)}>
              Cancelar
            </Botao>
            <Botao
              variante="perigo"
              onClick={() => {
                if (preset) apagar.mutate(preset.id)
                setPedido(null)
              }}
            >
              Apagar
            </Botao>
          </>
        }
      >
        <p style={{ margin: 0, color: cores.textoSuave, fontSize: 14 }}>
          “{preset?.nome}” será apagado para sempre e o MixerX volta para o perfil “Padrão”.
        </p>
      </Dialogo>
    </>
  )
}
