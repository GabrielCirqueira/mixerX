/** Unidades mostradas na interface. */
export type Unidade = 'dB' | 'dBFS' | 'Hz' | 'ms' | ':1' | 'Q' | '%'

const formatoNumero = (casas: number) =>
  new Intl.NumberFormat('pt-BR', { minimumFractionDigits: casas, maximumFractionDigits: casas })

/** `−45 dB`, `80 Hz`, `1,2 kHz`, `5 ms`, `3:1`. */
export function formatarValor(valor: number, unidade: Unidade, casas = 1): string {
  if (!Number.isFinite(valor)) {
    return '—'
  }
  if (unidade === 'Hz') {
    return formatarHertz(valor)
  }
  const texto = formatoNumero(casas).format(valor).replace('-', '−')
  switch (unidade) {
    case ':1':
      return `${texto}:1`
    case 'Q':
      return `Q ${texto}`
    case '%':
      return `${texto} %`
    default:
      return `${texto} ${unidade}`
  }
}

export function formatarHertz(valor: number): string {
  if (valor >= 1000) {
    const casas = valor >= 10_000 ? 1 : 2
    return `${formatoNumero(casas).format(valor / 1000)} kHz`
  }
  return `${formatoNumero(0).format(valor)} Hz`
}

/** Aceita `-45`, `−45,5`, `1.2k`, `1,2 kHz`, `80hz`. Devolve `null` se não der para ler. */
export function lerValor(texto: string, unidade: Unidade): number | null {
  const limpo = texto
    .trim()
    .toLowerCase()
    .replace('−', '-')
    .replace(/\s+/g, '')
    .replace(/(dbfs|db|hz|ms|:1|q|%)$/, '')
  const quilo = unidade === 'Hz' && limpo.endsWith('k')
  const numero = Number.parseFloat((quilo ? limpo.slice(0, -1) : limpo).replace(',', '.'))
  if (!Number.isFinite(numero)) {
    return null
  }
  return quilo ? numero * 1000 : numero
}

export function limitar(valor: number, minimo: number, maximo: number): number {
  return Math.min(maximo, Math.max(minimo, valor))
}

/** Arredonda ao passo do controle (evita `0,30000000004`). */
export function arredondarAoPasso(valor: number, passo: number): number {
  const casas = Math.max(0, -Math.floor(Math.log10(passo)))
  return Number((Math.round(valor / passo) * passo).toFixed(casas))
}
