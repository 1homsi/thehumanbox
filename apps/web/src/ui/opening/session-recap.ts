import { formatNumber, t } from '../../i18n'
import { eraWord } from '../../shared/era-words'
import type { WorldState } from '../../shared/types'
import { EMPTY_HISTORY } from '../../simulation/wire'

const KEY = 'thb-session-recap-v1'
const WRITE_EVERY_MS = 10_000

export interface SessionMark {
  tick: number
  births: number
  deaths: number
}

interface SessionRecord {
  start: SessionMark
  last: SessionMark
}

export interface SessionRecap {
  births: number
  deaths: number
  era: string | null
}

type Store = Pick<Storage, 'getItem' | 'setItem'>
type World = Pick<WorldState, 'tick' | 'history'>

export function sessionMark(world: World): SessionMark | null {
  const h = world.history
  if (!h || h === EMPTY_HISTORY || !Number.isFinite(world.tick)) return null
  const deaths = (h.deaths_by_year ?? []).reduce((n, d) => n + d, 0)
  return { tick: world.tick, births: h.births ?? 0, deaths }
}

function isMark(v: unknown): v is SessionMark {
  const m = v as Partial<SessionMark> | null
  return (
    !!m &&
    typeof m.tick === 'number' &&
    Number.isFinite(m.tick) &&
    typeof m.births === 'number' &&
    Number.isFinite(m.births) &&
    typeof m.deaths === 'number' &&
    Number.isFinite(m.deaths)
  )
}

function read(store: Store): SessionRecord | null {
  try {
    const raw = store.getItem(KEY)
    if (!raw) return null
    const v = JSON.parse(raw) as Partial<SessionRecord>
    return isMark(v.start) && isMark(v.last) ? { start: v.start, last: v.last } : null
  } catch {
    return null
  }
}

function write(store: Store, record: SessionRecord): void {
  try {
    store.setItem(KEY, JSON.stringify(record))
  } catch {
    return
  }
}

export function recapOf(previous: SessionRecord | null, world: World, now: SessionMark): SessionRecap | null {
  if (!previous) return null
  const { start, last } = previous
  if (now.tick < start.tick || now.births < start.births || now.deaths < start.deaths) return null
  const endTick = Math.min(last.tick, now.tick)
  const births = Math.max(0, Math.min(last.births, now.births) - start.births)
  const deaths = Math.max(0, Math.min(last.deaths, now.deaths) - start.deaths)
  const eras = (world.history.era_history ?? []).filter((e) => e.tick > start.tick && e.tick <= endTick)
  const era = eras.length > 0 ? eras[eras.length - 1].era : null
  if (births === 0 && deaths === 0 && !era) return null
  return { births, deaths, era }
}

export interface SessionTracker {
  note(world: World, now: number): void
  flush(): void
  recap(): SessionRecap | null
}

export function createSessionTracker(store: Store | null): SessionTracker {
  let record: SessionRecord | null = null
  let recap: SessionRecap | null = null
  let written = 0
  return {
    note(world, now) {
      if (!store) return
      const mark = sessionMark(world)
      if (!mark) return
      if (!record) {
        recap = recapOf(read(store), world, mark)
        record = { start: mark, last: mark }
        write(store, record)
        written = now
        return
      }
      const restarted =
        mark.tick < record.start.tick ||
        mark.births < record.start.births ||
        mark.deaths < record.start.deaths
      record = restarted ? { start: mark, last: mark } : { start: record.start, last: mark }
      if (now - written >= WRITE_EVERY_MS) {
        write(store, record)
        written = now
      }
    },
    flush() {
      if (store && record) write(store, record)
    },
    recap: () => recap,
  }
}

function localStore(): Store | null {
  try {
    return typeof window === 'undefined' ? null : window.localStorage
  } catch {
    return null
  }
}

export const sessionTracker = createSessionTracker(localStore())

export function sessionRecapLine(recap: SessionRecap): string {
  const births =
    recap.births > 0 ? t('dialogs.returning.recapBirths', { count: formatNumber(recap.births) }) : null
  const deaths =
    recap.deaths > 0 ? t('dialogs.returning.recapDeaths', { count: formatNumber(recap.deaths) }) : null
  const era = recap.era ? eraWord(recap.era) : null
  const counts =
    births && deaths ? t('dialogs.returning.recapPair', { births, deaths }) : (births ?? deaths ?? null)
  if (counts && era) return t('dialogs.returning.recapCountsEra', { counts, era })
  if (counts) return t('dialogs.returning.recapCounts', { counts })
  return t('dialogs.returning.recapEra', { era: era ?? '' })
}
