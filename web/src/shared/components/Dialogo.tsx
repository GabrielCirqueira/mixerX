import { Dialog, Portal } from '@chakra-ui/react'
import type { ReactNode } from 'react'
import { cores } from '../../theme/sistema'

interface Props {
  aberto: boolean
  aoFechar: () => void
  titulo: string
  children: ReactNode
  rodape: ReactNode
}

/** Diálogo modal escuro. */
export function Dialogo({ aberto, aoFechar, titulo, children, rodape }: Props) {
  return (
    <Dialog.Root
      open={aberto}
      onOpenChange={(detalhes) => !detalhes.open && aoFechar()}
      placement="center"
    >
      <Portal>
        <Dialog.Backdrop style={{ background: 'rgba(0,0,0,0.7)', backdropFilter: 'blur(4px)' }} />
        <Dialog.Positioner>
          <Dialog.Content
            style={{
              background: cores.cartao,
              border: `1px solid ${cores.bordaForte}`,
              borderRadius: 16,
              color: cores.texto,
              boxShadow: '0 24px 80px rgba(0,0,0,0.8)',
            }}
          >
            <Dialog.Header>
              <Dialog.Title style={{ fontSize: 16 }}>{titulo}</Dialog.Title>
            </Dialog.Header>
            <Dialog.Body>{children}</Dialog.Body>
            <Dialog.Footer style={{ gap: 8 }}>{rodape}</Dialog.Footer>
          </Dialog.Content>
        </Dialog.Positioner>
      </Portal>
    </Dialog.Root>
  )
}
