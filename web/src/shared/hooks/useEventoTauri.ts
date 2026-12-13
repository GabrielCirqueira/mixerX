import type { EventCallback, UnlistenFn } from '@tauri-apps/api/event'
import { useEffect, useRef } from 'react'
import { executandoNoTauri } from '../tauri'

/** Evento tipado dos bindings (`events.x`). */
export interface EventoTauri<T> {
  listen: (cb: EventCallback<T>) => Promise<UnlistenFn>
}

/**
 * Escuta um evento do Rust enquanto o componente existir. O `listen` e a limpeza ficam
 * aqui para as features não precisarem de `useEffect`.
 */
export function useEventoTauri<T>(evento: EventoTauri<T>, aoReceber: (payload: T) => void) {
  const callback = useRef(aoReceber)
  callback.current = aoReceber

  useEffect(() => {
    if (!executandoNoTauri()) {
      return
    }
    let cancelado = false
    let desligar: UnlistenFn | undefined
    evento
      .listen((recebido) => callback.current(recebido.payload))
      .then((fn) => {
        if (cancelado) {
          fn()
        } else {
          desligar = fn
        }
      })
      .catch(() => undefined)
    return () => {
      cancelado = true
      desligar?.()
    }
  }, [evento])
}
