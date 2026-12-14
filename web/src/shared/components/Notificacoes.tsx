import { Portal, Stack, Toast, Toaster, createToaster } from '@chakra-ui/react'
import { cores } from '../../theme/sistema'
import { mensagemDeErro } from '../tauri'

export const toaster = createToaster({ placement: 'bottom-end', pauseOnPageIdle: true, max: 4 })

/** Atalhos para os avisos do app. */
export const avisar = {
  erro: (erro: unknown, titulo = 'Algo deu errado') =>
    toaster.create({ type: 'error', title: titulo, description: mensagemDeErro(erro) }),
  alerta: (titulo: string, descricao?: string, duracao?: number) =>
    toaster.create({ type: 'warning', title: titulo, description: descricao, duration: duracao }),
  sucesso: (titulo: string, descricao?: string) =>
    toaster.create({ type: 'success', title: titulo, description: descricao, duration: 2500 }),
}

const corDoTipo: Record<string, string> = {
  error: cores.perigo,
  warning: cores.alerta,
  success: cores.sinal,
  info: cores.info,
}

/** Pilha de avisos no canto inferior direito. */
export function Notificacoes() {
  return (
    <Portal>
      <Toaster toaster={toaster} insetInline={{ mdDown: '4' }}>
        {(toast) => (
          <Toast.Root
            width={{ md: 'sm' }}
            style={{
              background: cores.cartao,
              color: cores.texto,
              border: `1px solid ${cores.bordaForte}`,
              borderLeft: `3px solid ${corDoTipo[toast.type ?? 'info'] ?? cores.info}`,
              boxShadow: '0 12px 40px rgba(0,0,0,0.6)',
            }}
          >
            <Stack gap="1" flex="1" maxWidth="100%">
              {toast.title && <Toast.Title style={{ fontWeight: 600 }}>{toast.title}</Toast.Title>}
              {toast.description && (
                <Toast.Description style={{ color: cores.textoSuave }}>
                  {toast.description}
                </Toast.Description>
              )}
            </Stack>
            <Toast.CloseTrigger />
          </Toast.Root>
        )}
      </Toaster>
    </Portal>
  )
}
