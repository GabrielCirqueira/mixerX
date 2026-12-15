import { useEffect, useState } from 'react'

export function useLarguraJanela() {
  const [largura, setLargura] = useState(() => window.innerWidth)
  useEffect(() => {
    const aoMudar = () => setLargura(window.innerWidth)
    window.addEventListener('resize', aoMudar)
    return () => window.removeEventListener('resize', aoMudar)
  }, [])
  return largura
}

export const LARGURA = {
  menuCompleto: 1360,
  painelFixo: 1120,
  cabecalhoCompleto: 1200,
} as const
