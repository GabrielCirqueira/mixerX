import { useState } from 'react'
import { ConteudoConfiguracoes } from '../features/configuracoes/components/PainelConfiguracoes'
import { CadeiaEfeitos } from '../features/efeitos/components/CadeiaEfeitos'
import { PainelEntrada } from '../features/entrada/components/PainelEntrada'
import { OuvirMinhaVoz } from '../features/facil/components/OuvirMinhaVoz'
import { PainelFacil } from '../features/facil/components/PainelFacil'
import { PerfisProntos } from '../features/presets/components/PerfisProntos'
import { PainelTesteMic } from '../features/teste-mic/components/PainelTesteMic'
import { PaginaVozes } from '../features/vozes/components/PaginaVozes'
import { Dica } from '../shared/components/Dica'
import { Opcoes } from '../shared/components/audio'
import { cores } from '../theme/sistema'
import { Caixa, Pagina } from './Pagina'

type Modo = 'facil' | 'completo' | 'avancado'

export function PaginaPerfis() {
  return (
    <Pagina
      titulo="Perfis"
      descricao="Um clique aplica todos os ajustes de uma situação. Mexeu em algo? Ele vira “Personalizado” e você salva com o nome que quiser. Importar, exportar, renomear e apagar ficam no seletor do topo."
    >
      <OuvirMinhaVoz />
      <PerfisProntos />
    </Pagina>
  )
}

export function PaginaAjustes() {
  const [modo, setModoEstado] = useState<Modo>(
    () => (localStorage.getItem('mixerx.modo') as Modo | null) ?? 'facil'
  )
  const setModo = (novo: Modo) => {
    localStorage.setItem('mixerx.modo', novo)
    setModoEstado(novo)
  }
  return (
    <Pagina
      titulo="Ajustes da voz"
      descricao={
        modo === 'facil'
          ? 'O essencial em 5 passos. Passe o mouse em qualquer controle para ver o que ele faz.'
          : 'Todos os efeitos, na ordem em que a voz passa. Passe o mouse em qualquer controle para ver o que ele faz.'
      }
      acoes={
        <Dica texto="Fácil: só os 5 ajustes essenciais, em português simples. Completo: todos os efeitos com os controles principais. Avançado: todos os controles de cada efeito, para quem já entende de áudio.">
          <Opcoes
            rotulo="Modo"
            valor={modo}
            opcoes={[
              { valor: 'facil', texto: 'Fácil' },
              { valor: 'completo', texto: 'Completo' },
              { valor: 'avancado', texto: 'Avançado' },
            ]}
            aoMudar={setModo}
          />
        </Dica>
      }
    >
      <OuvirMinhaVoz />
      {modo === 'facil' ? <PainelFacil /> : <CadeiaEfeitos avancado={modo === 'avancado'} />}
    </Pagina>
  )
}

export function PaginaDeVozes() {
  return (
    <Pagina
      titulo="Vozes"
      descricao="Transforme a sua voz depois do perfil: ruído e volume continuam tratados, e a voz escolhida vai para o Discord e para os fones. Clique em uma voz e fale."
    >
      <PaginaVozes />
    </Pagina>
  )
}

export function PaginaTeste() {
  return (
    <Pagina
      titulo="Testar meu mic"
      descricao="Grave 10 segundos falando normalmente e ouça a versão original e a tratada, uma depois da outra. Dá para salvar as duas em .wav."
    >
      <Caixa>
        <PainelTesteMic />
      </Caixa>
    </Pagina>
  )
}

export function PaginaDispositivos() {
  return (
    <Pagina
      titulo="Áudio e fones"
      descricao="De onde a voz vem, para onde ela vai e como você se ouve."
    >
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fit, minmax(340px, 1fr))',
          gap: 16,
        }}
      >
        <Caixa titulo="Microfone, saída e monitor">
          <PainelEntrada />
        </Caixa>
        <Caixa titulo="Como o som passa">
          <ol
            style={{
              margin: 0,
              paddingLeft: 18,
              fontSize: 13,
              lineHeight: 1.7,
              color: cores.textoSuave,
            }}
          >
            <li>
              <b style={{ color: cores.texto }}>Microfone</b>: a sua voz entra no MixerX.
            </li>
            <li>
              <b style={{ color: cores.texto }}>Perfil</b>: tira ruído, acerta o volume e o timbre.
            </li>
            <li>
              <b style={{ color: cores.texto }}>Voz</b>: se você escolheu uma, ela entra aqui.
            </li>
            <li>
              <b style={{ color: cores.texto }}>Enviar para “CABLE Input”</b>: o Discord ouve isso
              escolhendo “CABLE Output” como microfone.
            </li>
            <li>
              <b style={{ color: cores.texto }}>Monitor</b> (opcional): a mesma voz nos seus fones,
              para você se ouvir.
            </li>
          </ol>
        </Caixa>
      </div>
    </Pagina>
  )
}

export function PaginaConfiguracoes() {
  return (
    <Pagina
      titulo="Configurações"
      descricao="Como o MixerX abre, atalhos de teclado e o que fazer se o microfone sumir."
    >
      <ConteudoConfiguracoes />
    </Pagina>
  )
}
