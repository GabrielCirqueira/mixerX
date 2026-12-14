import { useAvisosDispositivo } from '../features/entrada/hooks/useDispositivos'
import { useAlertasMotor } from '../features/motor/hooks/useMotor'
import { PaginaInicio } from '../paginas/PaginaInicio'
import {
  PaginaAjustes,
  PaginaConfiguracoes,
  PaginaDeVozes,
  PaginaDispositivos,
  PaginaPerfis,
  PaginaTeste,
} from '../paginas/Paginas'
import { executandoNoTauri } from '../shared/tauri'
import { cores } from '../theme/sistema'
import { AvisoBandeja } from './AvisoBandeja'
import { AvisoSaidaPadrao } from './AvisoSaidaPadrao'
import { BannerAudio } from './BannerAudio'
import { Cabecalho } from './Cabecalho'
import { MenuLateral } from './MenuLateral'
import { PainelAgora } from './PainelAgora'
import { type Pagina, ProvedorNavegacao, useNavegacao } from './navegacao'

function Conteudo({ pagina }: { pagina: Pagina }) {
  switch (pagina) {
    case 'inicio':
      return <PaginaInicio />
    case 'perfis':
      return <PaginaPerfis />
    case 'ajustes':
      return <PaginaAjustes />
    case 'vozes':
      return <PaginaDeVozes />
    case 'teste':
      return <PaginaTeste />
    case 'dispositivos':
      return <PaginaDispositivos />
    case 'configuracoes':
      return <PaginaConfiguracoes />
  }
}

function Estrutura() {
  const { pagina, ir } = useNavegacao()
  useAlertasMotor()
  useAvisosDispositivo()

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh' }}>
      <Cabecalho aoAbrirConfiguracoes={() => ir('configuracoes')} />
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
          gridTemplateColumns: '232px minmax(0, 1fr) 320px',
        }}
      >
        <MenuLateral />
        <main key={pagina} style={{ overflowY: 'auto', padding: 24 }}>
          <Conteudo pagina={pagina} />
        </main>
        <PainelAgora />
      </div>
      <AvisoBandeja />
    </div>
  )
}

/** Cabeçalho, menu de páginas à esquerda, página no centro e "Agora" à direita. */
export function LayoutPrincipal() {
  return (
    <ProvedorNavegacao>
      <Estrutura />
    </ProvedorNavegacao>
  )
}
