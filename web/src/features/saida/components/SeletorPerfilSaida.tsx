import { Copy, Download, Pencil, Save, SaveAll, Trash2, Upload } from 'lucide-react'
import { useState } from 'react'
import { Botao } from '../../../shared/components/Botao'
import { Dialogo } from '../../../shared/components/Dialogo'
import { Selecao } from '../../../shared/components/Selecao'
import { cores } from '../../../theme/sistema'
import {
  useApagarPerfil,
  useAplicarPerfil,
  useDuplicarPerfil,
  useExportarPerfil,
  useImportarPerfil,
  useListaPerfisSaida,
  usePerfilSaidaAtual,
  useRenomearPerfil,
  useSalvarPerfil,
  useSalvarPerfilComo,
} from '../hooks/usePerfisSaida'

const NOME_MAXIMO = 60
type Pedido = null | { tipo: 'salvar_como' | 'renomear' | 'apagar' }

/** Troca, salva, duplica, renomeia, apaga, importa e exporta os perfis do mixer. */
export function SeletorPerfilSaida() {
  const atual = usePerfilSaidaAtual()
  const lista = useListaPerfisSaida()
  const aplicar = useAplicarPerfil()
  const salvar = useSalvarPerfil()
  const salvarComo = useSalvarPerfilComo()
  const renomear = useRenomearPerfil()
  const apagar = useApagarPerfil()
  const duplicar = useDuplicarPerfil()
  const importar = useImportarPerfil()
  const exportar = useExportarPerfil()
  const [pedido, setPedido] = useState<Pedido>(null)
  const [nome, setNome] = useState('')

  const perfil = atual.data?.preset
  const alterado = atual.data?.alterado === true
  const deFabrica = atual.data?.origem === 'fabrica'

  const abrirNome = (tipo: 'salvar_como' | 'renomear') => {
    setNome(
      tipo === 'renomear'
        ? (perfil?.nome ?? '')
        : `${perfil?.nome ?? 'Perfil'} (2)`.slice(0, NOME_MAXIMO)
    )
    setPedido({ tipo })
  }

  const confirmarNome = () => {
    const limpo = nome.trim()
    if (!limpo) return
    if (pedido?.tipo === 'renomear' && perfil) renomear.mutate({ id: perfil.id, nome: limpo })
    if (pedido?.tipo === 'salvar_como') salvarComo.mutate(limpo)
    setPedido(null)
  }

  const opcoes = (lista.data ?? []).map((p) => ({
    valor: p.id,
    texto: `${p.origem === 'fabrica' ? '★ ' : ''}${p.nome}`,
  }))

  return (
    <>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 10, alignItems: 'flex-end' }}>
        <div style={{ flex: '1 1 260px' }}>
          <Selecao
            rotulo={alterado ? 'Perfil (com mudanças não salvas)' : 'Perfil'}
            valor={perfil?.id ?? ''}
            opcoes={opcoes}
            aoMudar={(id) => aplicar.mutate(id)}
          />
        </div>
        <Botao
          icone={<Save size={15} />}
          disabled={!alterado || deFabrica || salvar.isPending}
          title={
            deFabrica ? 'Perfis de fábrica não são alterados: use “Salvar como”' : 'Salvar mudanças'
          }
          onClick={() => salvar.mutate(undefined)}
        >
          Salvar
        </Botao>
        <Botao icone={<SaveAll size={15} />} onClick={() => abrirNome('salvar_como')}>
          Salvar como
        </Botao>
        <Botao
          compacto
          icone={<Pencil size={14} />}
          aria-label="Renomear perfil"
          title="Renomear"
          disabled={!perfil || deFabrica}
          onClick={() => abrirNome('renomear')}
        />
        <Botao
          compacto
          icone={<Copy size={14} />}
          aria-label="Duplicar perfil"
          title="Duplicar"
          disabled={!perfil}
          onClick={() => perfil && duplicar.mutate(perfil.id)}
        />
        <Botao
          compacto
          icone={<Upload size={14} />}
          aria-label="Importar perfil"
          title="Importar de um arquivo"
          onClick={() => importar.mutate()}
        />
        <Botao
          compacto
          icone={<Download size={14} />}
          aria-label="Exportar perfil"
          title="Exportar para um arquivo"
          disabled={!perfil}
          onClick={() => perfil && exportar.mutate(perfil.id)}
        />
        <Botao
          compacto
          variante="perigo"
          icone={<Trash2 size={14} />}
          aria-label="Apagar perfil"
          title="Apagar"
          disabled={!perfil || deFabrica}
          onClick={() => setPedido({ tipo: 'apagar' })}
        />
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
                if (perfil) apagar.mutate(perfil.id)
                setPedido(null)
              }}
            >
              Apagar
            </Botao>
          </>
        }
      >
        <p style={{ margin: 0, color: cores.textoSuave, fontSize: 14 }}>
          “{perfil?.nome}” será apagado para sempre e o mixer volta para o perfil “Padrão”.
        </p>
      </Dialogo>
    </>
  )
}
