import { Fader, type PropsFader } from './Fader'

export interface PropsKnob extends PropsFader {
  /** Ignorado: mantido por compatibilidade com o antigo botão giratório. */
  tamanho?: number
}

/**
 * Antigo botão giratório, agora um controle deslizante com − e + (muito mais fácil de
 * acertar com o mouse). Ocupa uma coluna da grade de controles.
 */
export function Knob({ tamanho: _tamanho, ...props }: PropsKnob) {
  return (
    <div style={{ flex: '1 1 240px', minWidth: 220 }}>
      <Fader {...props} />
    </div>
  )
}
