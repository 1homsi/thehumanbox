import { describe, expect, it } from 'vitest'
import { t } from '../../i18n'
import { eraWord } from '../../shared/era-words'
import type { WorldState } from '../../shared/types'
import { EMPTY_HISTORY } from '../../simulation/wire'
import { createSessionTracker, sessionRecapLine } from './session-recap'

function memoryStore() {
  const items = new Map<string, string>()
  return {
    getItem: (k: string) => items.get(k) ?? null,
    setItem: (k: string, v: string) => void items.set(k, v),
  }
}

function world(
  tick: number,
  births: number,
  deathsByYear: number[],
  eras: { tick: number; era: string }[] = [],
): Pick<WorldState, 'tick' | 'history'> {
  return {
    tick,
    history: { ...EMPTY_HISTORY, births, deaths_by_year: deathsByYear, era_history: eras },
  }
}

describe('session recap', () => {
  it('tells a returning player what happened during their last session', () => {
    const store = memoryStore()
    const first = createSessionTracker(store)
    first.note(world(1_000, 40, [5]), 0)
    first.note(world(5_000, 52, [5, 3]), 1_000)
    first.flush()

    const next = createSessionTracker(store)
    next.note(world(5_000, 52, [5, 3]), 0)
    expect(next.recap()).toEqual({ births: 12, deaths: 3, era: null })
    expect(sessionRecapLine(next.recap()!)).toBe(
      t('dialogs.returning.recapCounts', {
        counts: t('dialogs.returning.recapPair', {
          births: t('dialogs.returning.recapBirths', { count: '12' }),
          deaths: t('dialogs.returning.recapDeaths', { count: '3' }),
        }),
      }),
    )
  })

  it('writes the counts in English with the right plural', () => {
    expect(sessionRecapLine({ births: 12, deaths: 1, era: null })).toBe('Last time: 12 births, 1 death.')
    expect(sessionRecapLine({ births: 1, deaths: 0, era: null })).toBe('Last time: 1 birth.')
    expect(sessionRecapLine({ births: 0, deaths: 0, era: 'bronze' })).toBe(
      `Last time: the world entered the ${eraWord('bronze')} age.`,
    )
    expect(sessionRecapLine({ births: 3, deaths: 2, era: 'bronze' })).toBe(
      `Last time: 3 births, 2 deaths, and the world entered the ${eraWord('bronze')} age.`,
    )
  })

  it('names the last era the world entered during the session, not one from before it', () => {
    const store = memoryStore()
    const first = createSessionTracker(store)
    first.note(world(1_000, 10, [], [{ tick: 500, era: 'stone' }]), 0)
    first.note(
      world(
        3_000,
        10,
        [],
        [
          { tick: 500, era: 'stone' },
          { tick: 2_000, era: 'bronze' },
        ],
      ),
      1,
    )
    first.flush()

    const next = createSessionTracker(store)
    next.note(
      world(
        3_000,
        10,
        [],
        [
          { tick: 500, era: 'stone' },
          { tick: 2_000, era: 'bronze' },
        ],
      ),
      0,
    )
    expect(next.recap()).toEqual({ births: 0, deaths: 0, era: 'bronze' })
  })

  it('says nothing when nothing happened, on a first session, or for a different world', () => {
    const quiet = memoryStore()
    const a = createSessionTracker(quiet)
    a.note(world(1_000, 10, [2]), 0)
    a.note(world(1_200, 10, [2]), 1)
    a.flush()
    const b = createSessionTracker(quiet)
    b.note(world(1_200, 10, [2]), 0)
    expect(b.recap()).toBeNull()

    const fresh = createSessionTracker(memoryStore())
    fresh.note(world(0, 0, []), 0)
    expect(fresh.recap()).toBeNull()

    const reset = memoryStore()
    const c = createSessionTracker(reset)
    c.note(world(9_000, 300, [40]), 0)
    c.note(world(12_000, 320, [40, 9]), 1)
    c.flush()
    const d = createSessionTracker(reset)
    d.note(world(10, 0, []), 0)
    expect(d.recap()).toBeNull()
  })

  it('waits for the world history before marking the session start', () => {
    const store = memoryStore()
    const first = createSessionTracker(store)
    first.note(world(1_000, 40, [5]), 0)
    first.note(world(2_000, 45, [5]), 1)
    first.flush()

    const next = createSessionTracker(store)
    next.note({ tick: 2_000, history: EMPTY_HISTORY }, 0)
    expect(next.recap()).toBeNull()
    next.note(world(2_000, 45, [5]), 1)
    expect(next.recap()).toEqual({ births: 5, deaths: 0, era: null })
  })

  it('counts only up to where the resumed world picks up when the save is behind the last mark', () => {
    const store = memoryStore()
    const first = createSessionTracker(store)
    first.note(world(1_000, 40, [5]), 0)
    first.note(world(4_000, 60, [9]), 1)
    first.flush()

    const next = createSessionTracker(store)
    next.note(world(3_000, 50, [7]), 0)
    expect(next.recap()).toEqual({ births: 10, deaths: 2, era: null })
  })
})
