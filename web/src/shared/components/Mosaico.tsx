import { Children, type ReactNode, isValidElement } from 'react'

/**
 * Cartões de alturas diferentes em colunas, sem buracos (como um mural).
 * As colunas têm no mínimo `larguraMinima` px; cabem até `colunasMaximas`.
 */
export function Mosaico({
  larguraMinima,
  colunasMaximas,
  espaco = 14,
  children,
}: {
  larguraMinima: number
  colunasMaximas: number
  espaco?: number
  children: ReactNode
}) {
  return (
    <div style={{ columnWidth: larguraMinima, columnCount: colunasMaximas, columnGap: espaco }}>
      {Children.toArray(children).map((filho) => (
        <div
          key={isValidElement(filho) ? String(filho.key) : String(filho)}
          style={{ breakInside: 'avoid', marginBottom: espaco, display: 'flow-root' }}
        >
          {filho}
        </div>
      ))}
    </div>
  )
}
