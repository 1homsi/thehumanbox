import { DAY_LENGTH } from './constants'
import { formatNumber, t } from '../../../i18n'
import { PixelChart } from './PixelChart'
export function PopChart({ history }: { history: [number, number][] }) {
  if (history.length < 2) return <p className="stats-note">{t('dialogs.stats.accumulating')}</p>
  const samples = history.map(([at, value]) => {
    const label = t('dialogs.stats.dayShort', { day: formatNumber(Math.floor(at / DAY_LENGTH)) })
    return {
      at,
      label,
      value,
      description: label + ' · ' + t('dialogs.stats.aliveCount', { count: formatNumber(value) }),
    }
  })
  return <PixelChart samples={samples} kind="population" label={t('dialogs.stats.sec.population')} />
}
