import { useQuery } from '@tanstack/react-query'
import { apiMotor } from './features/motor/api'
import { apiPresets } from './features/presets/api'

/** Tela provisória do tópico 14: confirma a ponte tipada (a interface completa vem no 15). */
export function App() {
  const info = useQuery({ queryKey: ['app', 'info'], queryFn: apiMotor.info })
  const status = useQuery({ queryKey: ['motor', 'status'], queryFn: apiMotor.status })
  const preset = useQuery({ queryKey: ['presets', 'atual'], queryFn: apiPresets.atual })

  return (
    <main className="container">
      <h1>MixerX {info.data?.versao}</h1>
      <p>Áudio: {status.data?.estado.tipo ?? 'carregando'}</p>
      <p>Preset: {preset.data?.preset.nome ?? 'carregando'}</p>
    </main>
  )
}
