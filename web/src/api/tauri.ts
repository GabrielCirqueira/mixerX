import { invoke } from '@tauri-apps/api/core'

export interface StatusAmbiente {
  nomeApp: string
  versao: string
  backendAudio: string
  presetAtivo: string
  bypassAtivo: boolean
}

function executandoNoTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

export async function obterStatusAmbiente(): Promise<StatusAmbiente> {
  if (!executandoNoTauri()) {
    return {
      nomeApp: 'MixerX (Modo Web Preview)',
      versao: '0.1.0',
      backendAudio: 'Aguardando runtime Tauri',
      presetAtivo: 'Padrão',
      bypassAtivo: false,
    }
  }

  return invoke<StatusAmbiente>('status_ambiente')
}
