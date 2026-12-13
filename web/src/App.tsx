import { PainelMedidores } from './features/medidores/components/PainelMedidores'
import { LayoutPrincipal } from './layouts/LayoutPrincipal'

export function App() {
  return <LayoutPrincipal lateral={<PainelMedidores />} />
}
