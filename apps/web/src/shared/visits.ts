/**
 * When this browser has played before. One small record in localStorage, read once per page load, so the game can
 * greet a returning player and analytics can tell a first visit from a return (issue #1255).
 *
 * Days are UTC calendar days, the same days the PostHog retention numbers use.
 */

const KEY = 'thb-visits-v1'
/** Keys an earlier build left behind once a player had seen the game, so a returning player is not counted new. */
const LEGACY_KEYS = ['thb-welcome-seen-v1', 'thb-opening-done-v1']
const DAY_MS = 86_400_000

interface VisitRecord {
  /** When this browser first played, or null for a player from before the record existed. */
  first: number | null
  /** The last time the game was on screen. */
  last: number
  /** Distinct UTC days with a visit, today included. */
  days: number
}

export interface VisitInfo {
  /** No earlier visit is known on this browser: this page load is the player's first session. */
  firstVisit: boolean
  /** Whole UTC calendar days since the first visit's day; null on a first visit or when it is not known. */
  daysSinceFirst: number | null
  /** Whole UTC calendar days since the last visit's day; null on a first visit. */
  daysSinceLast: number | null
  /** Hours since the game was last on screen; null on a first visit. */
  hoursSinceLast: number | null
  /** Distinct UTC days this browser has played on, today included. */
  visitDays: number
}

type Store = Pick<Storage, 'getItem' | 'setItem'>

const utcDay = (ms: number) => Math.floor(ms / DAY_MS)

function read(store: Store): VisitRecord | null {
  try {
    const raw = store.getItem(KEY)
    if (!raw) return null
    const v = JSON.parse(raw) as Partial<VisitRecord>
    if (typeof v.last !== 'number' || !Number.isFinite(v.last)) return null
    const first = typeof v.first === 'number' && Number.isFinite(v.first) ? v.first : null
    const days = typeof v.days === 'number' && v.days >= 1 ? Math.floor(v.days) : 1
    return { first, last: v.last, days }
  } catch {
    return null
  }
}

function write(store: Store, record: VisitRecord): void {
  try {
    store.setItem(KEY, JSON.stringify(record))
  } catch {
    // Nothing to keep it in: every visit then reads as a first one, which only affects analytics.
  }
}

function playedBefore(store: Store): boolean {
  try {
    return LEGACY_KEYS.some((k) => store.getItem(k) !== null)
  } catch {
    return false
  }
}

/**
 * Reads what is known about earlier visits and records this one. Call once per page load; `visitInfo` returns the
 * same answer afterwards.
 */
export function recordVisit(now: number, store: Store): VisitInfo {
  const before = read(store)
  if (!before) {
    const returning = playedBefore(store)
    write(store, { first: returning ? null : now, last: now, days: 1 })
    return {
      firstVisit: !returning,
      daysSinceFirst: returning ? null : 0,
      daysSinceLast: null,
      hoursSinceLast: null,
      visitDays: 1,
    }
  }
  const newDay = utcDay(now) > utcDay(before.last)
  const days = before.days + (newDay ? 1 : 0)
  write(store, { first: before.first, last: now, days })
  return {
    firstVisit: false,
    daysSinceFirst: before.first === null ? null : Math.max(0, utcDay(now) - utcDay(before.first)),
    daysSinceLast: Math.max(0, utcDay(now) - utcDay(before.last)),
    hoursSinceLast: Math.max(0, (now - before.last) / 3_600_000),
    visitDays: days,
  }
}

/** Moves the "last seen" time forward, so the next visit measures its gap from when this one ended. */
export function markSeen(now: number, store: Store): void {
  const record = read(store)
  if (!record) return
  const newDay = utcDay(now) > utcDay(record.last)
  write(store, { ...record, last: now, days: record.days + (newDay ? 1 : 0) })
}

let current: VisitInfo | null = null

function browserStore(): Store | null {
  try {
    return typeof window === 'undefined' ? null : window.localStorage
  } catch {
    return null
  }
}

function browserFirstSession(info: VisitInfo): boolean {
  try {
    return continuesFirstSession(info, window.sessionStorage)
  } catch {
    return info.firstVisit
  }
}

/** This page load's visit, recorded on first call. With no storage it reads as a first visit. */
export function visitInfo(): VisitInfo {
  if (current) return current
  const store = browserStore()
  current = store
    ? recordVisit(Date.now(), store)
    : { firstVisit: true, daysSinceFirst: 0, daysSinceLast: null, hoursSinceLast: null, visitDays: 1 }
  inFirstSession = browserFirstSession(current)
  if (store && typeof window !== 'undefined') {
    const seen = () => markSeen(Date.now(), store)
    // A page closed while already hidden was last on screen when it was hidden, which the visibility change below
    // already stamped; closing it later must not move that time on.
    window.addEventListener('pagehide', () => {
      if (document.visibilityState === 'visible') seen()
    })
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'hidden') seen()
    })
  }
  return current
}

const FIRST_SESSION_KEY = 'thb-first-session-v1'
/** A tab restored long after the first visit is a return, though it still has that visit's session storage. */
const FIRST_SESSION_GAP_HOURS = 1

/**
 * Whether this page load still belongs to the player's first session. Starting or leaving the tutorial and changing
 * the language reload the page, so the load after that is not a first visit though the player never left.
 */
export function continuesFirstSession(info: VisitInfo, session: Store): boolean {
  try {
    if (info.firstVisit) {
      session.setItem(FIRST_SESSION_KEY, '1')
      return true
    }
    if ((info.hoursSinceLast ?? 0) >= FIRST_SESSION_GAP_HOURS) session.setItem(FIRST_SESSION_KEY, '0')
    return session.getItem(FIRST_SESSION_KEY) === '1'
  } catch {
    return info.firstVisit
  }
}

let inFirstSession = false

/** This page load's answer to `continuesFirstSession`. */
export function firstSession(): boolean {
  visitInfo()
  return inFirstSession
}

/** The visit as properties for every analytics event. */
export function visitProps(info: VisitInfo): Record<string, number | boolean | null> {
  return {
    first_visit: info.firstVisit,
    visit_days: info.visitDays,
    days_since_first_visit: info.daysSinceFirst,
    days_since_last_visit: info.daysSinceLast,
  }
}

/** Visible minutes the session clock announces once each per page load. */
export const PLAY_MILESTONES_MIN = [1, 3, 10] as const

/** The milestones (in minutes) passed when visible time grows from `beforeMs` to `afterMs`. */
export function milestonesCrossed(beforeMs: number, afterMs: number): number[] {
  return PLAY_MILESTONES_MIN.filter((m) => beforeMs < m * 60_000 && afterMs >= m * 60_000)
}
