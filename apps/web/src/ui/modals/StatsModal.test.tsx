// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { formatNumber, t } from '../../i18n'
import { StatsModal } from './StatsModal'
import { useWorldStore } from '../../state/worldStore'
import { useUIStore } from '../../state/store'
import { onFreshFrameRequest } from '../../simulation/fresh-frame'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  useUIStore.setState({ nerdStats: false, statsTab: 'people' })
})

function openTab(id: string) {
  act(() => document.getElementById(`stats-tab-${id}`)?.click())
}

/** A world with nobody alive, just enough history to open the stats modal. */
function emptyWorld(history: Partial<WorldState['history']>): WorldState {
  return {
    tick: 0,
    organisms: [],
    animals: [],
    events: [],
    pop_history: [],
    lineage_names: {},
    history: {
      births: 0,
      deaths_old_age: 0,
      deaths_starvation: 0,
      deaths_dehydration: 0,
      deaths_sickness: 0,
      deaths_combat: 0,
      sickness_events: 0,
      alliances_formed: 0,
      challenges_total: 0,
      gifts_total: 0,
      droughts: 0,
      outbreaks: 0,
      ...history,
    },
  } as unknown as WorldState
}

function renderStats(world: WorldState): HTMLElement {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(<StatsModal world={world} onClose={() => undefined} />))
  return host
}

describe('StatsModal calendar', () => {
  it('dates the header by the day of the season the time tag shows', () => {
    // Tick 3600: year 1, the second day of the second season. The header said day 7 of the year before.
    const world = {
      ...emptyWorld({}),
      tick: 3600,
      cosmos: { year: 0, day_of_year: 6, moon_phase: 'new', moon_illum: 0 },
    }
    renderStats(world as unknown as WorldState)

    const header = document.querySelector('.tree-modal-sub')?.textContent ?? ''
    expect(header).toContain(t('dialogs.stats.yearDay', { year: formatNumber(1), day: formatNumber(2) }))
    expect(header).not.toContain(t('dialogs.stats.yearDay', { year: formatNumber(1), day: formatNumber(7) }))
  })
})

describe('StatsModal story', () => {
  const person = (id: string, curiosity: number) => ({
    id,
    name: id,
    alive: true,
    lineage_id: 'a',
    sex: 'female',
    age: 100,
    max_age: 1000,
    energy: 0.8,
    hydration: 0.8,
    infection: 0,
    generation: 1,
    discoveries: ['fire'],
    traits: {
      curiosity,
      fear: 0.5,
      social_tendency: 0.5,
      resilience: 0.5,
      aggression: 0.5,
      memory_strength: 0.5,
    },
  })

  it('leads with headlines and hides charts that have no data yet', () => {
    renderStats({ ...emptyWorld({}), organisms: [person('Ana', 0.81)] } as unknown as WorldState)
    expect(document.querySelectorAll('.stats-headline')).toHaveLength(4)
    expect(document.body.textContent).toContain('The story has only just begun.')
    expect(document.body.textContent).not.toContain(t('dialogs.stats.accumulating'))
    expect(document.body.textContent).not.toContain(t('dialogs.stats.firstYear'))
  })

  it('in the first year says when the births and deaths chart starts instead of hiding it', () => {
    renderStats({
      ...emptyWorld({ births: 3, births_by_year: [3] }),
      tick: 2580,
      organisms: [person('Ana', 0.5)],
    } as unknown as WorldState)
    expect(document.body.textContent).toContain(t('dialogs.stats.sec.birthsDeaths'))
    expect(document.body.textContent).toContain(
      t('dialogs.stats.sec.birthsDeathsSoon', { year: formatNumber(1) }),
    )
  })

  it('draws the births and deaths chart, not the note, once a second year has begun', () => {
    renderStats({
      ...emptyWorld({ births_by_year: [3, 2], deaths_by_year: [0, 1] }),
      tick: 13000,
      organisms: [person('Ana', 0.5)],
    } as unknown as WorldState)
    expect(document.body.textContent).toContain(t('dialogs.stats.sec.birthsDeaths'))
    expect(document.body.textContent).not.toContain(
      t('dialogs.stats.sec.birthsDeathsSoon', { year: formatNumber(2) }),
    )
  })

  it('draws the population line from the first daily sample up to everyone alive now', () => {
    renderStats({
      ...emptyWorld({}),
      tick: 583,
      pop_history: [[0, 120]],
      organisms: [person('Ana', 0.5), person('Bo', 0.5)],
    } as unknown as WorldState)
    expect(document.body.textContent).toContain(t('dialogs.stats.sec.population'))
    expect(document.querySelector('.stats-chart-wrap svg')).not.toBeNull()
  })

  it('shows traits as words, and the numbers only with Stats for nerds', () => {
    renderStats({ ...emptyWorld({}), organisms: [person('Ana', 0.81)] } as unknown as WorldState)
    expect(document.body.textContent).toContain('very high')
    expect(document.body.textContent).not.toContain(formatNumber(0.81, { minimumFractionDigits: 2 }))
    act(() => root?.unmount())
    useUIStore.setState({ nerdStats: true })
    renderStats({ ...emptyWorld({}), organisms: [person('Ana', 0.81)] } as unknown as WorldState)
    expect(document.body.textContent).toContain(formatNumber(0.81, { minimumFractionDigits: 2 }))
  })
})

describe('StatsModal counts', () => {
  it('writes each cause of death with the same grouping', () => {
    useUIStore.setState({ nerdStats: true })
    renderStats(emptyWorld({ deaths_starvation: 2345, deaths_old_age: 1000, droughts: 1200 }))
    openTab('world')
    const values = [...document.querySelectorAll('.stats-bar-value, .hist-val')].map((el) => el.textContent)
    expect(values).toContain(formatNumber(2345))
    expect(values).toContain(formatNumber(1000))
    expect(values).toContain(formatNumber(1200))
    expect(values).not.toContain('2345')
  })

  it('names the tribe of the longest life by the name it had, once that tribe has died out', () => {
    // A snapshot from while the tribe still lived, then one where its name is gone.
    useWorldStore.getState().setWorld({
      tick: 10,
      organisms: [],
      lineage_names: { 'gone-line': 'Gonefolk' },
    } as unknown as WorldState)
    const oldAge = {
      id: 'ada',
      name: 'Ada',
      alive: false,
      death_cause: 'old age',
      age: 9000,
      lineage_id: 'gone-line',
      sex: 'female',
    }
    renderStats({ ...emptyWorld({}), organisms: [oldAge] } as unknown as WorldState)
    openTab('records')

    expect(document.body.textContent).toContain('Gonefolk')
    expect(document.body.textContent).not.toContain('gone-l')
  })
})

describe('StatsModal fresh history', () => {
  const bornCard = () => document.querySelectorAll('.stats-headline-value')[1]?.textContent

  it('asks for a full frame on open and counts the births it brings', () => {
    const asked = vi.fn()
    const stop = onFreshFrameRequest(asked)
    const stale = { ...emptyWorld({}), tick: 2500 } as unknown as WorldState
    renderStats(stale)
    expect(asked).toHaveBeenCalledTimes(1)
    expect(bornCard()).toBe(formatNumber(0))

    act(() => root?.render(<StatsModal world={{ ...stale, tick: 2510 }} onClose={() => undefined} />))
    expect(bornCard()).toBe(formatNumber(0))

    const fresh = { ...emptyWorld({ births: 30, births_by_year: [30] }), tick: 2520 } as unknown as WorldState
    act(() => root?.render(<StatsModal world={fresh} onClose={() => undefined} />))
    expect(bornCard()).toBe(formatNumber(30))
    stop()
  })
})

it('switches from population to civilization inside one dialog and back by keyboard', () => {
  renderStats({
    ...emptyWorld({}),
    lineage_sizes: [{ id: 'cedar', count: 4 }],
    lineage_names: { cedar: 'Cedar' },
  })
  openTab('tribes')
  expect(document.querySelectorAll('[role="dialog"]')).toHaveLength(1)
  expect(document.querySelector('.civilization-panel')?.textContent).toContain('Cedar')
  act(() => {
    document
      .querySelector('#stats-tab-tribes')!
      .dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft', bubbles: true }))
  })
  expect(document.activeElement?.id).toBe('stats-tab-people')
  expect(document.querySelector('.civilization-panel')).toBeNull()
})

it('opens the civilization command in Stats', () => {
  act(() => useUIStore.getState().openCiv())
  expect(useUIStore.getState().showStats).toBe(true)
  expect(useUIStore.getState().statsTab).toBe('tribes')
  act(() => useUIStore.getState().closeStats())
})

it('exposes exact historical values through chart keyboard controls', () => {
  renderStats(emptyWorld({ births_by_year: [9, 16], deaths_by_year: [2, 4] }))
  const chart = document.querySelector<HTMLElement>('[role="slider"]')!
  expect(chart.getAttribute('aria-valuenow')).toBe('2')
  act(() => {
    chart.dispatchEvent(new KeyboardEvent('keydown', { key: 'Home', bubbles: true }))
  })
  expect(chart.getAttribute('aria-valuetext')).toContain(t('dialogs.stats.yearBorn', { count: '9', year: 1 }))
  expect(chart.getAttribute('aria-valuetext')).toContain(t('dialogs.stats.yearDied', { count: '2', year: 1 }))
})
