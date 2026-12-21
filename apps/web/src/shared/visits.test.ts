import { describe, expect, it } from 'vitest'
import { continuesFirstSession, markSeen, milestonesCrossed, recordVisit, visitProps } from './visits'

function store(initial: Record<string, string> = {}) {
  const data = new Map(Object.entries(initial))
  return {
    data,
    getItem: (k: string) => data.get(k) ?? null,
    setItem: (k: string, v: string) => void data.set(k, v),
  }
}

const DAY = 86_400_000
const HOUR = 3_600_000
/** Noon UTC on some day, so a few hours either way stays on the same day. */
const NOON = 20_000 * DAY + 12 * HOUR

describe('visits', () => {
  it('reads a browser with no record and no earlier game as a first visit', () => {
    const s = store()
    expect(recordVisit(NOON, s)).toEqual({
      firstVisit: true,
      daysSinceFirst: 0,
      daysSinceLast: null,
      hoursSinceLast: null,
      visitDays: 1,
    })
  })

  it('counts a player who saw the game before the record existed as returning, first day unknown', () => {
    const s = store({ 'thb-welcome-seen-v1': '1' })
    const info = recordVisit(NOON, s)
    expect(info.firstVisit).toBe(false)
    expect(info.daysSinceFirst).toBeNull()
    expect(recordVisit(NOON + 2 * DAY, s)).toMatchObject({
      daysSinceFirst: null,
      daysSinceLast: 2,
      visitDays: 2,
    })
  })

  it('measures the gap from when the last visit ended, in hours and UTC calendar days', () => {
    const s = store()
    recordVisit(NOON, s)
    markSeen(NOON + 3 * HOUR, s)
    const back = recordVisit(NOON + DAY, s)
    expect(back.firstVisit).toBe(false)
    expect(back.hoursSinceLast).toBe(21)
    expect(back.daysSinceLast).toBe(1)
    expect(back.daysSinceFirst).toBe(1)
    expect(back.visitDays).toBe(2)
  })

  it('does not count a second visit on the same day as a new day', () => {
    const s = store()
    recordVisit(NOON, s)
    expect(recordVisit(NOON + 2 * HOUR, s)).toMatchObject({ daysSinceLast: 0, visitDays: 1 })
  })

  it('counts a session that runs past midnight as playing on both days', () => {
    const s = store()
    recordVisit(NOON + 11 * HOUR, s)
    markSeen(NOON + 13 * HOUR, s)
    expect(recordVisit(NOON + 14 * HOUR, s).visitDays).toBe(2)
  })

  it('starts over from a record it cannot read', () => {
    const s = store({ 'thb-visits-v1': '{nope' })
    expect(recordVisit(NOON, s).firstVisit).toBe(true)
  })

  it('stays in the first session through a reload, as the tutorial does, while analytics count a second visit', () => {
    const [s, session] = [store(), store()]
    expect(continuesFirstSession(recordVisit(NOON, s), session)).toBe(true)
    markSeen(NOON + HOUR, s)
    const reloaded = recordVisit(NOON + HOUR + 2000, s)
    expect(continuesFirstSession(reloaded, session)).toBe(true)
    expect(visitProps(reloaded).first_visit).toBe(false)
  })

  it('ends the first session for a returning player, in a new tab or in one restored later', () => {
    const [s, session] = [store(), store()]
    continuesFirstSession(recordVisit(NOON, s), session)
    expect(continuesFirstSession(recordVisit(NOON + 60_000, s), store())).toBe(false)
    expect(continuesFirstSession(recordVisit(NOON + DAY, s), session)).toBe(false)
  })

  it('does not take the first session up again when a returning player reloads', () => {
    const [s, session] = [store(), store()]
    continuesFirstSession(recordVisit(NOON, s), session)
    continuesFirstSession(recordVisit(NOON + DAY, s), session)
    expect(continuesFirstSession(recordVisit(NOON + DAY + 60_000, s), session)).toBe(false)
  })

  it('announces each play-time milestone once, when visible time passes it', () => {
    expect(milestonesCrossed(0, 59_000)).toEqual([])
    expect(milestonesCrossed(45_000, 60_000)).toEqual([1])
    expect(milestonesCrossed(60_000, 75_000)).toEqual([])
    expect(milestonesCrossed(170_000, 185_000)).toEqual([3])
    // One long stretch (a tab left open, then accounted at once) passes several.
    expect(milestonesCrossed(0, 700_000)).toEqual([1, 3, 10])
  })
})
