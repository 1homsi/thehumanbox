import { yearlySeries } from '../../../game/model/yearly'
import { formatNumber, t } from '../../../i18n'
import { PixelChart } from './PixelChart'
export function YearlyChart({ births, deaths }: { births: number[]; deaths: number[] }) {
  const samples = yearlySeries(births, deaths).map(({ year, births, deaths }) => ({
    at: year,
    label: formatNumber(year),
    value: births,
    below: deaths,
    description: t('dialogs.stats.yearBorn', { year, count: formatNumber(births) }),
    secondary: t('dialogs.stats.yearDied', { year, count: formatNumber(deaths) }),
  }))
  if (!samples.length) return <p className="stats-note">{t('dialogs.stats.firstYear')}</p>
  return <PixelChart samples={samples} kind="years" label={t('dialogs.stats.birthsDeathsAria')} />
}
