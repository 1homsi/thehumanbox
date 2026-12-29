import clsx from 'clsx'
import { Tooltip } from '../toolbar/Tooltip'
import { ToolSprite } from '../toolbar/ToolSprite'
import { nextPopulationMilestone } from './population-milestone'
import type { WorldState } from '../../shared/types'
import { formatNumber, t } from '../../i18n'
import { diseaseWord } from '../sim-words'

interface Props {
  /** People alive. */
  population: number
  limit?: number
  /** People who are sick right now. */
  sick: number
  /** Sickness going round; the count joins the chip only while there is some. */
  outbreaks?: WorldState['active_outbreaks']
}

/**
 * People in one header chip: the living count, and the sick count beside it when anyone
 * is ill. The tooltip explains both. Renders nothing when there are no people.
 */
export function PopulationChip({ population, limit, sick, outbreaks }: Props) {
  const kinds = [...new Set((outbreaks ?? []).map((o) => diseaseWord(o.kind)))]
  const showSick = kinds.length > 0
  if (population <= 0 && sick <= 0) return null
  const milestone = nextPopulationMilestone(population)
  const tip = (
    <span className="tip-card">
      {population > 0 && (
        <span className="tip-part">
          <span className="tip-title">{t('panels.population.people')}</span>
          <span className="tip-body">
            {t('panels.population.alive', { count: formatNumber(population) })}
          </span>
          {limit && (
            <span className="tip-how">
              {t('panels.population.naturalLimit', { count: formatNumber(limit) })}
            </span>
          )}
          {milestone && (!limit || milestone <= limit) && (
            <span className="tip-how">
              {t('panels.population.milestone', { count: formatNumber(milestone) })}
            </span>
          )}
        </span>
      )}
      {sick > 0 && (
        <span className="tip-part">
          <span className="tip-title">{t('panels.population.sickness')}</span>
          <span className="tip-body">{t('panels.population.sick', { count: formatNumber(sick) })}</span>
          {showSick && (
            <span className="tip-how">{t('panels.population.outbreak', { kinds: kinds.join(', ') })}</span>
          )}
        </span>
      )}
    </span>
  )
  return (
    <Tooltip tip={tip}>
      <span className={clsx('hdr-chip', 'population-badge', showSick && sick > 0 && 'has-sick')} tabIndex={0}>
        {population > 0 && (
          <>
            <ToolSprite icon="🚶" size={16} />
            {formatNumber(population)}
          </>
        )}
        {showSick && sick > 0 && (
          <span className="pop-sick">
            <ToolSprite icon="🦠" size={16} />
            {formatNumber(sick)}
          </span>
        )}
      </span>
    </Tooltip>
  )
}
