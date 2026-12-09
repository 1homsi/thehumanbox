import type { WorldState } from '../../../shared/types'
import { formatNumber, formatPercent, t } from '../../../i18n'

export function BondStats({ organisms }: { organisms: WorldState['organisms'] }) {
  let partnered = 0,
    pregnant = 0,
    withKids = 0,
    sick = 0,
    hungry = 0,
    thirsty = 0
  for (const o of organisms) {
    if (o.partner_id) partnered++
    if (o.pregnant) pregnant++
    if ((o.children_count ?? 0) > 0) withKids++
    if (o.infection > 0.15) sick++
    if (o.energy < 0.3) hungry++
    if (o.hydration < 0.3) thirsty++
  }
  const n = organisms.length || 1
  const pct = (x: number) => formatPercent(x / n)
  return (
    <div className="stats-death-grid">
      <span className="hist-label">{t('dialogs.life.partnered')}</span>{' '}
      <span className="hist-val">
        {formatNumber(partnered)} ({pct(partnered)})
      </span>
      <span className="hist-label">{t('dock.more.pregnant')}</span>{' '}
      <span className="hist-val">{formatNumber(pregnant)}</span>
      <span className="hist-label">{t('dialogs.stats.withKids')}</span>{' '}
      <span className="hist-val">{formatNumber(withKids)}</span>
      <span className="hist-label">{t('person.card.sick')}</span>{' '}
      <span className="hist-val">{formatNumber(sick)}</span>
      <span className="hist-label">{t('dock.more.hungry')}</span>{' '}
      <span className="hist-val">{formatNumber(hungry)}</span>
      <span className="hist-label">{t('dialogs.stats.thirsty')}</span>{' '}
      <span className="hist-val">{formatNumber(thirsty)}</span>
    </div>
  )
}
