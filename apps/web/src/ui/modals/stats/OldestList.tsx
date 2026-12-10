import { useMemo } from 'react'
import { oldestLiving } from '../../../game/model/oldest-living'
import type { OrganismState } from '../../../shared/types'
import { formatNumber, t } from '../../../i18n'

/** The five oldest living people in the world, with their tribe and age in days. */
export function OldestList({
  organisms,
  lineageNames,
}: {
  organisms: OrganismState[]
  lineageNames?: Record<string, string>
}) {
  const rows = useMemo(() => oldestLiving(organisms), [organisms])
  if (rows.length === 0) {
    return (
      <div style={{ color: 'var(--px-muted)', fontSize: 11, textAlign: 'center', padding: '12px 0' }}>
        {t('dialogs.stats.nobodyAlive')}
      </div>
    )
  }
  return (
    <ol style={{ margin: 0, paddingLeft: 18, fontSize: 11, lineHeight: 1.6 }}>
      {rows.map((r, i) => (
        <li key={`${r.name}-${i}`}>
          <span style={{ color: '#e8c46a' }}>{r.name}</span>
          <span style={{ color: 'var(--px-muted)' }}>
            {' '}
            · {lineageNames?.[r.lineage_id] ?? r.lineage_id.slice(0, 6)} ·{' '}
            {t('dialogs.stats.ageDays', { count: formatNumber(r.days) })}
          </span>
        </li>
      ))}
    </ol>
  )
}
