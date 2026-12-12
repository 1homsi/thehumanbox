// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { loadLocale } from '../../i18n'
import { compactDate } from '../event-date'
import { CivilizationPanel } from './CivilizationPanel'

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

describe('CivilizationPanel headlines', () => {
  it('dates each headline in years and seasons, not ticks', () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={worldWithHeadline(600)} onClose={() => {}} />))
    const when = document.querySelector('.civ-headline-tick')
    expect(when?.textContent).toBe('Y1Summer 2')
    expect(when?.getAttribute('title')).toBe('Year 1, Summer · day 2')
    expect(document.body.textContent).not.toContain('tick 600')
  })
})

describe('CivilizationPanel trades and campaigns', () => {
  it('dates trade rows and finished campaigns in years and seasons, not ticks', () => {
    const world = {
      ...worldWithHeadline(600),
      organisms: [
        { id: 'p1', name: 'Ada', lineage_id: 'L1' },
        { id: 'p2', name: 'Bo', lineage_id: 'L1' },
      ],
      trades: [{ tick: 1200, buyer_id: 'p1', seller_id: 'p2', good: 'fish', amount: 1, price: 2 }],
      lineage_strategy_history: [
        {
          lineage_id: 'L1',
          lineage_name: 'River folk',
          strategy: 'grow',
          started_tick: 600,
          ended_tick: 21600,
          progress: 3,
          target: 5,
          outcome: 'expired',
        },
      ],
    } as unknown as WorldState
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<CivilizationPanel world={world} onClose={() => {}} />))
    const tradeDate = document.querySelector('.civ-row-tag[title="Year 1, Summer · day 3"]')
    expect(tradeDate?.textContent).toBe('Y1 Summer 3')
    const campaignDate = document.querySelector('.civ-campaign-tick')
    expect(campaignDate?.textContent).toBe('Y2 Spring 2')
    expect(campaignDate?.getAttribute('title')).toBe('Year 2, Spring · day 2')
    expect(document.body.textContent).not.toMatch(/tick 1,200|t21,600/)
  })
})
