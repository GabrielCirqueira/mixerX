import { useState } from 'react'
import { Atualizacao } from '../features/atualizacao/components/Atualizacao'
import { useAvisosDispositivo } from '../features/entrada/hooks/useDispositivos'
import { useAlertasMotor } from '../features/motor/hooks/useMotor'
import { PaginaSomFones } from '../features/saida/components/PaginaSomFones'
import { PaginaInicio } from '../paginas/PaginaInicio'
import {
  PaginaAjustes,
  PaginaConfiguracoes,
  PaginaDeVozes,
  PaginaDispositivos,
  PaginaPerfis,
  PaginaTeste,
} from '../paginas/Paginas'
import { LARGURA, useLarguraJanela } from '../shared/hooks/useLarguraJanela'
import { executandoNoTauri } from '../shared/tauri'
import { cores } from '../theme/sistema'
import { AvisoBandeja } from './AvisoBandeja'
import { AvisoSaidaPadrao } from './AvisoSaidaPadrao'
import { BannerAudio } from './BannerAudio'
import { Cabecalho } from './Cabecalho'
import { MenuLateral } from './MenuLateral'
import { PainelAgora } from './PainelAgora'
import { Rodape } from './Rodape'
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
    case 'somfones':
      return <PaginaSomFones />
    case 'configuracoes':
      return <PaginaConfiguracoes />
  }
}

function Estrutura() {
  const { pagina, ir } = useNavegacao()
  const largura = useLarguraJanela()
  const menuCompacto = largura < LARGURA.menuCompleto
  const painelFixo = largura >= LARGURA.painelFixo
  const [agoraAberto, setAgoraAberto] = useState(false)
  useAlertasMotor()
  useAvisosDispositivo()

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh' }}>
      <Atualizacao />
      <Cabecalho
        aoAbrirConfiguracoes={() => ir('configuracoes')}
        compacto={largura < LARGURA.cabecalhoCompleto}
        aoAbrirAgora={painelFixo ? undefined : () => setAgoraAberto(true)}
      />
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
          gridTemplateColumns: `${menuCompacto ? 68 : 232}px minmax(0, 1fr)${painelFixo ? ' 320px' : ''}`,
        }}
      >
        <MenuLateral compacto={menuCompacto} />
        <main key={pagina} style={{ overflowY: 'auto', padding: menuCompacto ? 18 : 24 }}>
          <div style={{ maxWidth: 1400, margin: '0 auto' }}>
            <Conteudo pagina={pagina} />
          </div>
        </main>
        {painelFixo && <PainelAgora />}
      </div>
      {!painelFixo && agoraAberto && (
        <PainelAgora flutuante aoFechar={() => setAgoraAberto(false)} />
      )}
      <Rodape />
      <AvisoBandeja />
    </div>
  )
}

export function LayoutPrincipal() {
  return (
    <ProvedorNavegacao>
      <Estrutura />
    </ProvedorNavegacao>
  )
}
