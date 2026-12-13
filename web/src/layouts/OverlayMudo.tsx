import { MicOff } from 'lucide-react'

/** Conteúdo da janela de sobreposição (rota `#overlay`): só aparece com o mic mutado. */
export function OverlayMudo() {
  document.documentElement.style.background = 'transparent'
  document.body.style.background = 'transparent'
  return (
    <div
      style={{
        height: '100vh',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        gap: 8,
        borderRadius: 12,
        background: 'rgba(10, 10, 12, 0.88)',
        border: '1px solid rgba(255, 77, 97, 0.6)',
        color: '#ff4d61',
        fontFamily: '"Inter", "Segoe UI", system-ui, sans-serif',
        fontWeight: 800,
        letterSpacing: 1.5,
        fontSize: 15,
      }}
    >
      <MicOff size={18} /> MUTADO
    </div>
  )
}
