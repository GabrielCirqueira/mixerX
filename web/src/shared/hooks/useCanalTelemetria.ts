import { Channel } from '@tauri-apps/api/core'
import { type MutableRefObject, useEffect, useRef } from 'react'
import { type PacoteTelemetria, commands } from '../../bindings'
import { executandoNoTauri } from '../tauri'

type Ouvinte = (pacote: PacoteTelemetria) => void

const ouvintes = new Set<Ouvinte>()
let ultimo: PacoteTelemetria | null = null
let aberto = false

function abrirCanal() {
  if (aberto || !executandoNoTauri()) {
    return
  }
  aberto = true
  const canal = new Channel<PacoteTelemetria>()
  canal.onmessage = (pacote) => {
    ultimo = pacote
    for (const ouvinte of ouvintes) {
      ouvinte(pacote)
    }
  }
  commands.abrirCanalTelemetria(canal).catch(() => {
    aberto = false
  })
}

export function useCanalTelemetria(): MutableRefObject<PacoteTelemetria | null> {
  const referencia = useRef<PacoteTelemetria | null>(ultimo)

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
