import type { WorldState } from '../../shared/types'
import { t, formatNumber } from '../../i18n'
export function SalesChart({ market }: { market: NonNullable<WorldState['labor']>[string] }) {
  if (market.days < 1) return null
  const values = market.sales.slice(-market.days)
  const high = Math.max(1, ...values)
  const label = t('model.territory.dailySales')
  const summary = label + ' ' + values.map((v) => formatNumber(v)).join(' · ')
  return (
    <div title={summary} style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
      {label}
      <svg
        width={68}
        height={20}
        viewBox="0 0 34 10"
        shapeRendering="crispEdges"
        aria-label={summary}
        role="img"
      >
        {values.map((v, i) => {
          const h = Math.max(1, Math.round((v * 10) / high))
          return (
            <rect
              key={i}
              x={(7 - values.length + i) * 5}
              y={10 - h}
              width={4}
              height={h}
              fill={v === 0 ? '#725841' : i === values.length - 1 ? '#ffda88' : '#83b491'}
            />
          )
        })}
      </svg>
      {formatNumber(values[values.length - 1])}
    </div>
  )
}
