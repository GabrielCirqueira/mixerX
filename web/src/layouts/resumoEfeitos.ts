import type { EfeitosPreset } from '../features/presets/api'

export type LinhaResumo = {
  chave: string
  rotulo: string
  ligado: boolean
  valor: string
}

const numero = (valor: number | null | undefined, unidade: string, casas = 0) =>
  valor === null || valor === undefined
    ? '—'
    : `${valor.toLocaleString('pt-BR', { maximumFractionDigits: casas })} ${unidade}`.trim()

const sinal = (valor: number | null | undefined) =>
  valor === null || valor === undefined
    ? '—'
    : `${valor > 0 ? '+' : ''}${valor.toLocaleString('pt-BR', { maximumFractionDigits: 1 })} dB`

/** Um resumo em português de cada efeito, na ordem em que a voz passa. */
export function resumir(efeitos: EfeitosPreset): LinhaResumo[] {
  const bandasMexidas = efeitos.eq.bandas.filter(
    (banda) => banda.ativa && Math.abs(banda.ganho_db ?? 0) >= 0.5
  ).length
  return [
    {
      chave: 'ganho_entrada',
      rotulo: 'Volume do microfone',
      ligado: true,
      valor: sinal(efeitos.ganho_entrada.ganho_db),
    },
    {
      chave: 'passa_alta',
      rotulo: 'Corte de graves',
      ligado: efeitos.passa_alta.ativo,
      valor: numero(efeitos.passa_alta.frequencia_hz, 'Hz'),
    },
    {
      chave: 'notch',
      rotulo: 'Zumbido da rede',
      ligado: efeitos.notch.ativo,
      valor: `${efeitos.notch.rede_hz} Hz`,
    },
    {
      chave: 'supressao_ruido',
      rotulo: 'Tirar ruído (IA)',
      ligado: efeitos.supressao_ruido.ativo,
      valor: `${numero(efeitos.supressao_ruido.forca_db, '%')}${efeitos.supressao_ruido.pos_filtro ? ' · extra' : ''}`,
    },
    {
      chave: 'gate',
      rotulo: 'Silenciar entre falas',
      ligado: efeitos.gate.ativo,
      valor: `abre em ${numero(efeitos.gate.limiar_db, 'dB')}`,
    },
    {
      chave: 'eq',
      rotulo: 'Equalizador',
      ligado: efeitos.eq.ativo,
      valor:
        bandasMexidas === 0
          ? 'plano'
          : `${bandasMexidas} faixa${bandasMexidas > 1 ? 's' : ''} mexida${bandasMexidas > 1 ? 's' : ''}`,
    },
    {
      chave: 'de_esser',
      rotulo: 'Suavizar “S”',
      ligado: efeitos.de_esser.ativo,
      valor: numero(efeitos.de_esser.limiar_db, 'dB'),
    },
    {
      chave: 'compressor',
      rotulo: 'Volume constante',
      ligado: efeitos.compressor.ativo,
      valor: `${numero(efeitos.compressor.razao, ':1', 1)} em ${numero(efeitos.compressor.limiar_db, 'dB')}`,
    },
    {
      chave: 'ganho_saida',
      rotulo: 'Volume final',
      ligado: true,
      valor: sinal(efeitos.ganho_saida.ganho_db),
    },
    {
      chave: 'limiter',
      rotulo: 'Limite de pico',
      ligado: true,
      valor: numero(efeitos.limiter.teto_db, 'dB', 1),
    },
  ]
}
