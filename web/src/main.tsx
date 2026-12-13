import { ChakraProvider } from '@chakra-ui/react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './App'
import { OverlayMudo } from './layouts/OverlayMudo'
import { Notificacoes } from './shared/components/Notificacoes'
import { sistema } from './theme/sistema'
import './index.css'

const clienteConsultas = new QueryClient({
  defaultOptions: { queries: { retry: false, refetchOnWindowFocus: false } },
})

const raiz = document.getElementById('root')

if (raiz && window.location.hash === '#overlay') {
  createRoot(raiz).render(<OverlayMudo />)
} else if (raiz) {
  createRoot(raiz).render(
    <StrictMode>
      <ChakraProvider value={sistema}>
        <QueryClientProvider client={clienteConsultas}>
          <App />
          <Notificacoes />
        </QueryClientProvider>
      </ChakraProvider>
    </StrictMode>
  )
}
