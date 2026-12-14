import { useEffect, useState } from 'react'

/** Largura atual da janela (atualiza ao redimensionar). */
export function useLarguraJanela() {
  const [largura, setLargura] = useState(() => window.innerWidth)
  useEffect(() => {
    const aoMudar = () => setLargura(window.innerWidth)
    window.addEventListener('resize', aoMudar)
    return () => window.removeEventListener('resize', aoMudar)
  }, [])
  return largura
}

/** Faixas de largura usadas pelo layout. */
export const LARGURA = {
  /** Abaixo disso o menu da esquerda mostra só os ícones. */
  menuCompleto: 1360,
  /** Abaixo disso o painel "Agora" vira uma gaveta aberta pelo cabeçalho. */
  painelFixo: 1120,
  /** Abaixo disso os botões do cabeçalho mostram só os ícones. */
  cabecalhoCompleto: 1200,
} as const
