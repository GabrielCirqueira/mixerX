import { PainelMedidores } from './features/medidores/components/PainelMedidores'
import { PainelTesteMic } from './features/teste-mic/components/PainelTesteMic'
import { LayoutPrincipal } from './layouts/LayoutPrincipal'

export function App() {
  return (
    <LayoutPrincipal
      lateral={
        <>
          <PainelMedidores />
          <PainelTesteMic />
        </>
      }
    />
  )
}
