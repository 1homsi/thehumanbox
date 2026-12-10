// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { loadLocale } from '../../i18n'
import { compactDate } from '../event-date'
import { CivStatsModal } from './CivStatsModal'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(async () => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  await loadLocale('en')
})

function worldWithHeadline(tick: number): WorldState {
  return {
    tick: tick + 100,
    organisms: [],
    animals: [],
    events: [],
    pop_history: [],
    lineage_names: {},
    lineage_sizes: [],
    governments: [],
    trades: [],
    headlines: [{ tick, text: 'The river flooded' }],
    history: {
      births: 0,
      deaths_old_age: 0,
      deaths_starvation: 0,
      deaths_dehydration: 0,
      deaths_sickness: 0,
      deaths_combat: 0,
      droughts: 0,
      outbreaks: 0,
    },
  } as unknown as WorldState
}

describe('compactDate', () => {
  it('gives the year and the day of the season the calendar tag shows', async () => {
    expect(compactDate(600)).toEqual({ year: 'Y1', day: 'Summer 2' })
    expect(compactDate(12000 + 3 * 3000)).toEqual({ year: 'Y2', day: 'Spring 1' })
    await loadLocale('de')
    expect(compactDate(600)).toEqual({ year: 'J1', day: 'Sommer 2' })
  })
})

describe('CivStatsModal headlines', () => {
  it('dates each headline in years and seasons, not ticks', () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivStatsModal world={worldWithHeadline(600)} onClose={() => {}} />))
    const when = document.querySelector('.civ-headline-tick')
    expect(when?.textContent).toBe('Y1Summer 2')
    expect(when?.getAttribute('title')).toBe('Year 1, Summer · day 2')
    expect(document.body.textContent).not.toContain('tick 600')
  })
})
