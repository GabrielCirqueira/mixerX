import { ArrowRight, Headphones, Mic2, SlidersHorizontal, Sparkles, Wand2 } from 'lucide-react'
import type { LucideIcon } from 'lucide-react'
import { OuvirMinhaVoz } from '../features/facil/components/OuvirMinhaVoz'
import { useStatusMotor } from '../features/motor/hooks/useMotor'
import { usePresetAtual } from '../features/presets/hooks/usePresets'
import { usePerfilSaidaAtual } from '../features/saida/hooks/usePerfisSaida'
import { infoVoz } from '../features/vozes/catalogo'
import { useVozAtual } from '../features/vozes/hooks/useVozes'
import { type Pagina as PaginaId, useNavegacao } from '../layouts/navegacao'
import { cores } from '../theme/sistema'
import { Pagina } from './Pagina'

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
      className="mx-foco mx-cartao-clicavel"
      onClick={() => ir(pagina)}
      style={{
        transition: 'background 140ms, border-color 140ms, transform 140ms',
        height: '100%',
        minHeight: 128,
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
      <span style={{ fontSize: 12, color: cores.textoSuave, lineHeight: 1.45, marginTop: 'auto' }}>
        {texto}
      </span>
    </button>
  )
}

function Passo({ numero, titulo, texto }: { numero: number; titulo: string; texto: string }) {
  return (
    <div
      style={{
        height: '100%',
        display: 'flex',
        gap: 12,
        alignItems: 'flex-start',
        padding: 16,
        borderRadius: 16,
        background: cores.painel,
        border: `1px solid ${cores.borda}`,
      }}
    >
      <span
        style={{
          display: 'grid',
          placeItems: 'center',
          width: 28,
          height: 28,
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
        <div style={{ fontSize: 14, fontWeight: 650 }}>{titulo}</div>
        <div style={{ marginTop: 4, fontSize: 12, color: cores.textoSuave, lineHeight: 1.5 }}>
          {texto}
        </div>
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
      <div className="mx-inicio">
        <OuvirMinhaVoz />
        <div className="mx-inicio-3">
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
            texto="Homem, mulher, esquilo, robô, zumbi, anjo…"
            pagina="vozes"
          />
        </div>
        <div className="mx-inicio-2">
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
        </div>
        <div>
          <h2
            style={{
              margin: '4px 0 10px',
              fontSize: 11,
              letterSpacing: 0.8,
              textTransform: 'uppercase',
              color: cores.textoApagado,
            }}
          >
            Como usar no Discord
          </h2>
          <div className="mx-inicio-3">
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
          </div>
        </div>
      </div>
    </Pagina>
  )
}
