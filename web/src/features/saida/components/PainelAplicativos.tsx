import { Interruptor } from '../../../shared/components/audio'
import { cores } from '../../../theme/sistema'
import { useAplicativosSaida, useDefinirEqualizadorApp, useStatusSaida } from '../hooks/useSaida'

const NO_WINDOWS = navigator.userAgent.includes('Windows')

/** Lista os programas que estão saindo som e liga ou desliga o equalizador em cada um. */
export function PainelAplicativos() {
  const status = useStatusSaida()
  const ligado = status.data?.estado.tipo === 'rodando'
  const aplicativos = useAplicativosSaida(ligado)
  const definir = useDefinirEqualizadorApp()
  const lista = aplicativos.data ?? []

  if (NO_WINDOWS) {
    return (
      <p style={{ margin: 0, fontSize: 13, lineHeight: 1.5, color: cores.textoSuave }}>
        No Windows o equalizador ainda vale para o som inteiro do PC. O controle por aplicativo
        funciona no Linux.
      </p>
    )
  }

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      <p style={{ margin: 0, fontSize: 13, lineHeight: 1.5, color: cores.textoSuave }}>
        Desligue o equalizador num aplicativo para ouvi-lo com o som original. Os outros continuam
        com o perfil escolhido. A escolha fica salva para a próxima vez que o programa tocar.
      </p>
      {!ligado && (
        <p style={{ margin: 0, fontSize: 13, color: cores.textoSuave }}>
          Ligue o equalizador para o MixerX separar o som de cada aplicativo.
        </p>
      )}
      {lista.length === 0 ? (
        <p style={{ margin: 0, fontSize: 13, color: cores.textoSuave }}>
          Nenhum aplicativo está saindo som agora. Toque algo no Spotify, no YouTube ou no Discord
          para ele aparecer aqui.
        </p>
      ) : (
        <ul
          style={{
            listStyle: 'none',
            margin: 0,
            padding: 0,
            display: 'flex',
            flexDirection: 'column',
            gap: 8,
          }}
        >
          {lista.map((app) => (
            <li
              key={app.chave}
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: 12,
                padding: '10px 12px',
                borderRadius: 12,
                background: cores.controle,
                border: `1px solid ${cores.borda}`,
              }}
            >
              <div style={{ flex: 1, minWidth: 0 }}>
                <div style={{ fontSize: 14, fontWeight: 650, color: cores.texto }}>{app.nome}</div>
                <div style={{ fontSize: 12, color: cores.textoSuave }}>
                  {app.tocando ? 'Saindo som agora' : 'Lembrado, sem som agora'}
                  {app.equalizador ? ' · com equalizador' : ' · som original'}
                </div>
              </div>
              <Interruptor
                ligado={app.equalizador}
                rotulo={`Equalizador em ${app.nome}`}
                desabilitado={!ligado || definir.isPending}
                aoAlternar={(equalizador) => definir.mutate({ chave: app.chave, equalizador })}
              />
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}
