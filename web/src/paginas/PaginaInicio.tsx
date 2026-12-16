import { ArrowRight, Headphones, Mic2, SlidersHorizontal, Sparkles, Wand2 } from 'lucide-react'
import type { LucideIcon } from 'lucide-react'
import { OuvirMinhaVoz } from '../features/facil/components/OuvirMinhaVoz'
import { useStatusMotor } from '../features/motor/hooks/useMotor'
import { usePresetAtual } from '../features/presets/hooks/usePresets'
import { usePerfilSaidaAtual } from '../features/saida/hooks/usePerfisSaida'
import { infoVoz } from '../features/vozes/catalogo'
import { useVozAtual } from '../features/vozes/hooks/useVozes'
import { Situacao } from '../layouts/PainelAgora'
import { type Pagina as PaginaId, useNavegacao } from '../layouts/navegacao'
import { cores } from '../theme/sistema'
import { Caixa, Pagina } from './Pagina'

function Atalho({
  icone: Icone,
  titulo,
  valor,
  texto,
  pagina,
}: { icone: LucideIcon; titulo: string; valor: string; texto: string; pagina: PaginaId }) {
  const { ir } = useNavegacao()
  return (
    <button
      type="button"
      className="mx-foco mx-cartao-clicavel mx-c3"
      onClick={() => ir(pagina)}
      style={{
        transition: 'background 140ms, border-color 140ms, transform 140ms',
        minHeight: 132,
        display: 'flex',
        flexDirection: 'column',
        gap: 8,
        padding: 16,
        borderRadius: 16,
        textAlign: 'left',
        cursor: 'pointer',
        background: cores.painel,
        border: `1px solid ${cores.borda}`,
        color: cores.texto,
      }}
    >
      <span
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: 8,
          color: cores.textoSuave,
          fontSize: 12,
        }}
      >
        <Icone size={16} color={cores.sinal} />
        {titulo}
        <ArrowRight size={14} style={{ marginLeft: 'auto' }} />
      </span>
      <span style={{ fontSize: 16, fontWeight: 700 }}>{valor}</span>
      <span style={{ fontSize: 12, color: cores.textoSuave, lineHeight: 1.4 }}>{texto}</span>
    </button>
  )
}

function Passo({ numero, titulo, texto }: { numero: number; titulo: string; texto: string }) {
  return (
    <div style={{ display: 'flex', gap: 12, alignItems: 'flex-start' }}>
      <span
        style={{
          display: 'grid',
          placeItems: 'center',
          width: 26,
          height: 26,
          borderRadius: '50%',
          flexShrink: 0,
          background: cores.sinalSuave,
          color: cores.sinal,
          fontSize: 13,
          fontWeight: 700,
        }}
      >
        {numero}
      </span>
      <div>
        <div style={{ fontSize: 14, fontWeight: 600 }}>{titulo}</div>
        <div style={{ fontSize: 12, color: cores.textoSuave, lineHeight: 1.5 }}>{texto}</div>
      </div>
    </div>
  )
}

export function PaginaInicio() {
  const status = useStatusMotor()
  const atual = usePresetAtual()
  const voz = useVozAtual()
  const perfilFones = usePerfilSaidaAtual()
  const rodando = status.data?.estado.tipo === 'rodando'
  const nomeVoz = infoVoz(voz.data?.voz)

  return (
    <Pagina
      titulo="Início"
      descricao={
        rodando
          ? 'O MixerX está tratando a sua voz agora. Escolha um perfil, ouça como ficou e, se quiser, coloque uma voz divertida.'
          : 'O áudio não está rodando. Veja em “Áudio e fones” qual microfone e saída estão escolhidos.'
      }
    >
      <div className="mx-bento">
        <div className="mx-c8">
          <OuvirMinhaVoz />
        </div>
        <div className="mx-c4">
          <Situacao />
        </div>
        <Atalho
          icone={Wand2}
          titulo="Perfil"
          valor={atual.data?.preset.nome.replace(' (personalizado)', '') ?? '—'}
          texto="Ajustes prontos para cada situação: headset, notebook, teclado, ruído forte…"
          pagina="perfis"
        />
        <Atalho
          icone={SlidersHorizontal}
          titulo="Ajustes da voz"
          valor="Volume e ruído"
          texto="Afine o volume, o quanto de ruído sai e o resto, ouvindo ao mesmo tempo."
          pagina="ajustes"
        />
        <Atalho
          icone={Sparkles}
          titulo="Voz"
          valor={nomeVoz.voz === 'nenhuma' ? 'Normal' : nomeVoz.nome}
          texto="34 vozes divertidas: esquilo, robô, zumbi, anjo, catedral, walkie-talkie…"
          pagina="vozes"
        />
        <Atalho
          icone={Mic2}
          titulo="Testar meu mic"
          valor="Antes × depois"
          texto="Grave 10 segundos e compare a voz original com a tratada."
          pagina="teste"
        />
        <Atalho
          icone={Headphones}
          titulo="Equalizador do PC"
          valor={perfilFones.data?.preset.nome ?? 'Equalizador'}
          texto="Mais graves, mais volume e mais clareza em músicas, jogos e vídeos."
          pagina="somfones"
        />
        <div className="mx-c12">
          <Caixa titulo="Como usar no Discord">
            <Passo
              numero={1}
              titulo="Escolha um perfil"
              texto="Em “Perfis”, clique no que mais parece com o seu caso. Na dúvida, use “Padrão”."
            />
            <Passo
              numero={2}
              titulo="Ouça e ajuste"
              texto="Clique em “Ouvir minha voz” e fale. Se algo incomodar, mexa em “Ajustes da voz”."
            />
            <Passo
              numero={3}
              titulo="No Discord"
              texto="Configurações → Voz e vídeo → Dispositivo de entrada: “CABLE Output”. Desligue a supressão de ruído do Discord."
            />
          </Caixa>
        </div>
      </div>
    </Pagina>
  )
}
