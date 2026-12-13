import { BoasVindas } from './features/boas-vindas/components/BoasVindas'
import { PainelMedidores } from './features/medidores/components/PainelMedidores'
import { PainelTesteMic } from './features/teste-mic/components/PainelTesteMic'
import { LayoutPrincipal } from './layouts/LayoutPrincipal'

export function App() {
  return (
    <>
      <BoasVindas />
      <LayoutPrincipal
        lateral={
          <>
            <PainelMedidores />
            <PainelTesteMic />
          </>
        }
      />
    </>
  )
}
