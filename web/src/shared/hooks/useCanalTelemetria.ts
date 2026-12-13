import { Channel } from '@tauri-apps/api/core'
import { type MutableRefObject, useEffect, useRef } from 'react'
import { type PacoteTelemetria, commands } from '../../bindings'
import { executandoNoTauri } from '../tauri'

type Ouvinte = (pacote: PacoteTelemetria) => void

const ouvintes = new Set<Ouvinte>()
let ultimo: PacoteTelemetria | null = null
let aberto = false

/** Abre o canal uma única vez para o app inteiro e distribui os pacotes (~30 Hz). */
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

/**
 * Último pacote de telemetria num `useRef` (nunca em `useState`): quem desenha lê o
 * `ref.current` dentro de um `requestAnimationFrame`.
 */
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
