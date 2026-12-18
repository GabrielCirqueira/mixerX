import { Caixa, Pagina } from '../../../paginas/Pagina'
import { Dica } from '../../../shared/components/Dica'
import { Interruptor, Opcoes } from '../../../shared/components/audio'
import { cores } from '../../../theme/sistema'
import { useModoSaida } from '../hooks/useModoSaida'
import { useBypassSaida, usePerfilSaidaAtual } from '../hooks/usePerfisSaida'
import { CadeiaSaida } from './CadeiaSaida'
import { MedidoresSaida, ReducoesSaida } from './MedidoresSaida'
import { PainelAplicativos } from './PainelAplicativos'
import { PainelRoteamento } from './PainelRoteamento'
import { PerfisProntosSaida } from './PerfisProntosSaida'
import { SeletorPerfilSaida } from './SeletorPerfilSaida'

export function PaginaSomFones() {
  const [modo, setModo] = useModoSaida()
  const atual = usePerfilSaidaAtual()
  const bypass = useBypassSaida()
  const contornado = atual.data?.preset.bypass_geral === true

  return (
    <Pagina
      titulo="Equalizador do PC"
      descricao="Melhore o som que você ouve no computador (música, jogos, vídeos): mais graves, mais volume, mais clareza. Dá para deixar um aplicativo, como o Discord, com o som original e aplicar o equalizador só nos outros."
      acoes={
        <Dica texto="Comum: os controles principais de cada efeito. Avançado: todos os parâmetros, inclusive tipo, frequência e largura de cada banda do equalizador.">
          <Opcoes
            rotulo="Modo"
            valor={modo}
            opcoes={[
              { valor: 'comum', texto: 'Comum' },
              { valor: 'avancado', texto: 'Avançado' },
            ]}
            aoMudar={setModo}
          />
        </Dica>
      }
    >
      <Caixa titulo="Configurar">
        <PainelRoteamento />
      </Caixa>
      <Caixa titulo="Aplicativos">
        <PainelAplicativos />
      </Caixa>
      <Caixa titulo="Volume agora">
        <MedidoresSaida />
        <ReducoesSaida />
        <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
          <Interruptor
            ligado={contornado}
            rotulo="Ouvir sem o equalizador"
            aoAlternar={(ligado) => bypass.mutate(ligado)}
          />
          <span style={{ fontSize: 12, color: cores.textoSuave }}>
            Ouvir sem o equalizador (para comparar com o som original)
          </span>
        </div>
      </Caixa>
      <Caixa titulo="Perfis prontos">
        <SeletorPerfilSaida />
        <PerfisProntosSaida />
      </Caixa>
      <CadeiaSaida avancado={modo === 'avancado'} />
    </Pagina>
  )
}
