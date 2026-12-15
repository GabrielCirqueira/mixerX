import { Caixa, Pagina } from '../../../paginas/Pagina'
import { Dica } from '../../../shared/components/Dica'
import { Interruptor, Opcoes } from '../../../shared/components/audio'
import { cores } from '../../../theme/sistema'
import { useModoSaida } from '../hooks/useModoSaida'
import { useBypassSaida, usePerfilSaidaAtual } from '../hooks/usePerfisSaida'
import { CadeiaSaida } from './CadeiaSaida'
import { MedidoresSaida, ReducoesSaida } from './MedidoresSaida'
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
      titulo="Som dos fones"
      descricao="Um mixer para o que você ouve: graves, equalizador, volume extra, volume estourado e mais. Passe o mouse em qualquer controle para ver o que ele faz."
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
      <Caixa titulo="Ligar e rotear">
        <PainelRoteamento />
      </Caixa>
      <Caixa titulo="Níveis nos fones">
        <MedidoresSaida />
        <ReducoesSaida />
        <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
          <Interruptor
            ligado={contornado}
            rotulo="Contornar todos os efeitos"
            aoAlternar={(ligado) => bypass.mutate(ligado)}
          />
          <span style={{ fontSize: 12, color: cores.textoSuave }}>
            Comparar com o som original (ignora todos os efeitos)
          </span>
        </div>
      </Caixa>
      <Caixa titulo="Perfis">
        <SeletorPerfilSaida />
        <PerfisProntosSaida />
      </Caixa>
      <CadeiaSaida avancado={modo === 'avancado'} />
    </Pagina>
  )
}
