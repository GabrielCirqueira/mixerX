import { useState } from 'react'
import { apiMotor, eventosMotor } from '../features/motor/api'
import { Botao } from '../shared/components/Botao'
import { Dialogo } from '../shared/components/Dialogo'
import { avisar } from '../shared/components/Notificacoes'
import { useEventoTauri } from '../shared/hooks/useEventoTauri'
import { cores } from '../theme/sistema'

/** Na primeira vez que a janela é fechada: explica que o MixerX continua na bandeja. */
export function AvisoBandeja() {
  const [aberto, setAberto] = useState(false)
  useEventoTauri(eventosMotor.paraBandeja, () => setAberto(true))

  const entendi = () => {
    setAberto(false)
    apiMotor.confirmarAvisoBandeja().catch((erro: unknown) => avisar.erro(erro))
  }

  return (
    <Dialogo
      aberto={aberto}
      aoFechar={entendi}
      titulo="O MixerX continua ligado"
      rodape={
        <>
          <Botao variante="fantasma" onClick={() => apiMotor.sair()}>
            Sair de verdade
          </Botao>
          <Botao variante="primario" onClick={entendi}>
            Entendi
          </Botao>
        </>
      }
    >
      <p style={{ margin: 0, color: cores.textoSuave, fontSize: 14, lineHeight: 1.55 }}>
        Fechar a janela só esconde o MixerX na bandeja, perto do relógio: sua voz continua tratada
        no Discord. Para sair, use <strong style={{ color: cores.texto }}>Sair do MixerX</strong> no
        menu do ícone.
      </p>
    </Dialogo>
  )
}
