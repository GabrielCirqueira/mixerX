import { Fader, type PropsFader } from './Fader'

export interface PropsKnob extends PropsFader {
  tamanho?: number
}

export function Knob({ tamanho: _tamanho, ...props }: PropsKnob) {
  return (
    <div style={{ flex: '1 1 240px', minWidth: 220 }}>
      <Fader {...props} />
    </div>
  )
}
