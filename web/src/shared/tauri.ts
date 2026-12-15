export function executandoNoTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

export function mensagemDeErro(erro: unknown): string {
  if (typeof erro === 'object' && erro !== null && 'mensagem' in erro) {
    const { mensagem } = erro as { mensagem: unknown }
    if (typeof mensagem === 'string') {
      return mensagem
    }
  }
  if (erro instanceof Error) {
    return erro.message
  }
  return typeof erro === 'string' ? erro : 'Erro inesperado.'
}
