import { Channel } from '@tauri-apps/api/core'
import { type MutableRefObject, useEffect, useRef } from 'react'
import { type PacoteSaida, commands } from '../../../bindings'
import { executandoNoTauri } from '../../../shared/tauri'

type Ouvinte = (pacote: PacoteSaida) => void

const ouvintes = new Set<Ouvinte>()
let ultimo: PacoteSaida | null = null
let aberto = false

function abrirCanal() {
  if (aberto || !executandoNoTauri()) {
    return
  }
  aberto = true
  const canal = new Channel<PacoteSaida>()
  canal.onmessage = (pacote) => {
    ultimo = pacote
    for (const ouvinte of ouvintes) {
      ouvinte(pacote)
    }
  }
  commands.abrirCanalSaida(canal).catch(() => {
    aberto = false
  })
}

export function useCanalSaida(): MutableRefObject<PacoteSaida | null> {
  const referencia = useRef<PacoteSaida | null>(ultimo)

  useEffect(() => {
    abrirCanal()
    const ouvinte: Ouvinte = (pacote) => {
      referencia.current = pacote
    }
    ouvintes.add(ouvinte)
    return () => {
      ouvintes.delete(ouvinte)
    }
  }, [])

  return referencia
}
