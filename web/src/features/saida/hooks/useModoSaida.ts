import { useState } from 'react'

export type ModoSaida = 'comum' | 'avancado'
const CHAVE = 'mixerx.modo-saida'

export function useModoSaida(): [ModoSaida, (modo: ModoSaida) => void] {
  const [modo, setEstado] = useState<ModoSaida>(() =>
    localStorage.getItem(CHAVE) === 'avancado' ? 'avancado' : 'comum'
  )
  const mudar = (novo: ModoSaida) => {
    localStorage.setItem(CHAVE, novo)
    setEstado(novo)
  }
  return [modo, mudar]
}
