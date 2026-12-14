import type { ReactNode } from 'react'
import { Ajuda } from '../../../shared/components/Ajuda'
import { IndicadorReducao, Interruptor } from '../../../shared/components/audio'
import { cores } from '../../../theme/sistema'
import type { DefEfeito } from '../definicoes'

interface Props {
  definicao: DefEfeito
  ordem: number
  ativo: boolean
  aoAlternar: (ativo: boolean) => void
  children: ReactNode
  largo?: boolean
}

/** Moldura de um efeito: número na cadeia, nome, frase, interruptor e redução de ganho. */
export function CartaoEfeito({ definicao, ordem, ativo, aoAlternar, children, largo }: Props) {
  return (
    <section
      aria-label={definicao.titulo}
      style={{
        gridColumn: largo ? '1 / -1' : undefined,
        background: `linear-gradient(180deg, ${cores.cartao} 0%, ${cores.painel} 100%)`,
        border: `1px solid ${ativo ? cores.bordaForte : cores.borda}`,
        borderRadius: 16,
        padding: 16,
        display: 'flex',
        flexDirection: 'column',
        gap: 14,
        position: 'relative',
        overflow: 'hidden',
      }}
    >
      <span
        aria-hidden="true"
        style={{
          position: 'absolute',
          left: 0,
          top: 16,
          bottom: 16,
          width: 3,
          borderRadius: 3,
          background: ativo ? cores.sinal : cores.bordaForte,
          boxShadow: ativo ? `0 0 12px ${cores.sinal}` : 'none',
        }}
      />
      <header style={{ display: 'flex', alignItems: 'flex-start', gap: 12 }}>
        <span
          style={{
            fontSize: 11,
            color: cores.textoApagado,
            fontVariantNumeric: 'tabular-nums',
            paddingTop: 2,
          }}
        >
          {String(ordem).padStart(2, '0')}
        </span>
        <div style={{ flex: 1, minWidth: 0 }}>
          <h3
            style={{
              margin: 0,
              fontSize: 14,
              fontWeight: 650,
              color: ativo ? cores.texto : cores.textoSuave,
              display: 'flex',
              alignItems: 'center',
              gap: 6,
              position: 'relative',
            }}
          >
            {definicao.titulo} <Ajuda texto={definicao.ajuda} />
          </h3>
          <p style={{ margin: '4px 0 0', fontSize: 12, lineHeight: 1.45, color: cores.textoSuave }}>
            {definicao.descricao}
          </p>
        </div>
        <div style={{ display: 'flex', alignItems: 'center', gap: 12, flexShrink: 0 }}>
          {definicao.alternavel && (
            <Interruptor
              ligado={ativo}
              rotulo={`${ativo ? 'Desligar' : 'Ligar'} ${definicao.titulo}`}
              aoAlternar={aoAlternar}
            />
          )}
        </div>
      </header>
      {definicao.reducao && ativo && (
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 10,
            fontSize: 11,
            color: cores.textoApagado,
          }}
        >
          <span>Redução agora</span>
          <IndicadorReducao campo={definicao.reducao} />
        </div>
      )}
      <div style={{ opacity: ativo ? 1 : 0.55, transition: 'opacity 150ms' }}>{children}</div>
    </section>
  )
}
