// The world's calendar, derived from the tick count. Mirrors
// crates/sim-core/src/sim/calendar.rs and cosmos.rs (DAY_LENGTH, SEASON_LENGTH
// and the four-season year); keep the two in step.

import { formatNumber, t } from '../../i18n'

export const DAY_TICKS = 600
export const SEASON_TICKS = 3000
export const YEAR_TICKS = 4 * SEASON_TICKS

/** Simulation season names in the order a year runs through them. */
const SEASON_ORDER = ['abundance', 'decline', 'scarcity', 'recovery'] as const

const SEASON_NAMES: Record<string, string> = {
  abundance: 'Summer',
  decline: 'Autumn',
  scarcity: 'Winter',
  recovery: 'Spring',
}

export interface CalendarDate {
  /** Year, counted from 1. */
  year: number
  /** Name people use for the season: Spring, Summer, Autumn or Winter. */
  season: string
  /** Day within the season, counted from 1 (a season is five days). */
  dayOfSeason: number
}

export function calendarAt(tick: number): CalendarDate {
  const t = Math.max(0, Math.floor(tick))
  const intoYear = t % YEAR_TICKS
  const seasonIndex = Math.floor(intoYear / SEASON_TICKS) % SEASON_ORDER.length
  return {
    year: Math.floor(t / YEAR_TICKS) + 1,
    season: SEASON_NAMES[SEASON_ORDER[seasonIndex]],
    dayOfSeason: Math.floor((t % SEASON_TICKS) / DAY_TICKS) + 1,
  }
}

const YEAR_DAYS = YEAR_TICKS / DAY_TICKS

export function durationWords(ticks: number): string {
  const span = Math.max(0, Number.isFinite(ticks) ? ticks : 0)
  if (span < DAY_TICKS) return t('model.duration.lessThanDay')
  const days = Math.round(span / DAY_TICKS)
  if (days < YEAR_DAYS) return t('model.duration.days', { count: formatNumber(days) })
  if (span >= 2 * YEAR_TICKS) {
    return t('model.duration.aboutYears', { count: formatNumber(Math.round(span / YEAR_TICKS)) })
  }
  const years = Math.floor(days / YEAR_DAYS)
  const restDays = days - years * YEAR_DAYS
  const yearsText = t('model.duration.years', { count: formatNumber(years) })
  if (restDays === 0) return yearsText
  return t('model.duration.yearsAndDays', {
    years: yearsText,
    days: t('model.duration.days', { count: formatNumber(restDays) }),
  })
}

/**
 * An age in ticks, as years: one decimal while young ("1.4 yrs", "1,4 J." in German), whole years after.
 * The decimal mark comes from the active language, so it is never written with `toFixed`.
 */
export function ageInYears(ageTicks: number): string {
  const years = ageTicks / YEAR_TICKS
  const shown =
    years < 10
      ? formatNumber(Math.floor(ageTicks / (YEAR_TICKS / 10)) / 10, {
          minimumFractionDigits: 1,
          maximumFractionDigits: 1,
        })
      : formatNumber(Math.floor(years))
  return t('model.age.years', { years: shown })
}
