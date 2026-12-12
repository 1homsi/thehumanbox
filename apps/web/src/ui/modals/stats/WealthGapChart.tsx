import { wealthGapYears } from '../../../game/model/wealth-history'
import { formatNumber, t } from '../../../i18n'
import { PixelChart } from './PixelChart'
export function WealthGapChart({ values }: { values: number[] }) {
  const samples = wealthGapYears(values).map(({ year, gini, word }) => ({
    at: year,
    label: formatNumber(year),
    value: gini,
    description: t('dialogs.stats.yearWealth', {
      year,
      word,
      value: formatNumber(gini, { minimumFractionDigits: 2, maximumFractionDigits: 2 }),
    }),
  }))
  if (!samples.length) return <p className="stats-note">{t('dialogs.stats.firstYear')}</p>
  return <PixelChart samples={samples} kind="wealth" label={t('dialogs.stats.wealthGapAria')} />
}
