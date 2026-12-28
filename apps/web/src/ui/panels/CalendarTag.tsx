import clsx from 'clsx'
import type { WorldState } from '../../shared/types'
import { formatNumber, t } from '../../i18n'
import { Tooltip } from '../toolbar/Tooltip'
import { ToolSprite } from '../toolbar/ToolSprite'
import { moonPhaseWord } from '../sim-words'
import { calendarTagParts, DAY_PHASE_ICON, seasonNote } from './calendar-tag'

/**
 * The one readout for the calendar and the light, in the header: "Y15 · SUMMER · night".
 * The season's colour is a dot, not a chip of its own. The tooltip keeps the full
 * date, the day in the season, what the season does and how far through the day it is.
 */
export function CalendarTag({ world }: { world: WorldState }) {
  const parts = calendarTagParts(world)
  const note = seasonNote(world)
  const tip = (
    <span className="tip-card">
      <span className="tip-title">
        {t('panels.calendar.yearTitle', { year: parts.year, season: parts.calendarSeason })}
      </span>
      <span className="tip-body">
        {t('panels.calendar.dayOfSeason', {
          day: parts.dayOfSeason,
          season: parts.calendarWord,
        })}
      </span>
      {note.title && <span className="tip-title">{note.title}</span>}
      <span className="tip-body">{note.body}</span>
      {note.how && <span className="tip-how">{note.how}</span>}
      <span className="tip-how">
        {t('panels.calendar.throughDay', { phase: parts.phaseTitle, percent: parts.dayPercent })}
      </span>
      {(world.warming ?? 0) >= 10 && (
        <span className="tip-how">
          {t('panels.calendar.warming', {
            degrees: formatNumber((world.warming ?? 0) / 100, { maximumFractionDigits: 1 }),
          })}
        </span>
      )}
      {world.cosmos && (
        <>
          <span className="tip-title">
            {t('panels.calendar.moon', { phase: moonPhaseWord(world.cosmos.moon_phase) })}
          </span>
          <span className="tip-how">
            {t('panels.calendar.moonDate', {
              year: parts.year,
              day: parts.dayOfSeason,
            })}
          </span>
        </>
      )}
    </span>
  )
  return (
    <Tooltip tip={tip}>
      <span
        className={clsx(
          'hdr-chip',
          'time-tag',
          `season-${parts.seasonClass}`,
          parts.hardWinter && 'hard-winter',
          `phase-${parts.phase}`,
        )}
        style={{ cursor: 'default' }}
        tabIndex={0}
      >
        <span className="time-tag-year">{t('panels.calendar.year', { year: parts.year })}</span>
        <span className="time-tag-sep" aria-hidden="true">
          ·
        </span>
        <span className="time-tag-season">
          <span className="time-tag-dot" aria-hidden="true" />
          {parts.seasonWord}
          {parts.hardWinterAhead && (
            <span className="time-tag-omen" role="img" aria-label={t('panels.calendar.omen')}>
              ❄
            </span>
          )}
        </span>
        <span className="time-tag-sep" aria-hidden="true">
          ·
        </span>
        <span className="time-tag-phase">
          <ToolSprite icon={DAY_PHASE_ICON[parts.phase]} size={14} />
          {parts.phaseWord}
        </span>
      </span>
    </Tooltip>
  )
}
