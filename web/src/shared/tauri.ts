/** Indica se a página está dentro do app Tauri (no `npm run dev` puro não está). */
export function executandoNoTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

/** Extrai a mensagem de um `ErroComando` (ou de qualquer erro) para mostrar ao usuário. */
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
