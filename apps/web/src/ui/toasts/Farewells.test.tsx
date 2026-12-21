// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import type { OrganismState, OrgDetail, OrgLife, WorldState } from '../../shared/types'
import { SimulationDataProvider } from '../../simulation/SimulationDataProvider'
import { onFreshFrameRequest } from '../../simulation/fresh-frame'
import { useUIStore } from '../../state/store'
import { noteTourPick } from '../../state/tour-pick'
import { useWorldReplaced } from '../../state/world-replaced'
import { useWorldStore } from '../../state/worldStore'
import { FAREWELL_SHOW_SECONDS, FAREWELL_STALE_MS, Farewells } from './Farewells'
import './FarewellCard'
import '../modals/LifeModal'

vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

const person = (id: string, more: Partial<OrganismState> = {}) =>
  ({ id, name: id, alive: true, age: 36_000, generation: 1, lineage_id: 'L', ...more }) as OrganismState

/** What the simulation answers when asked about someone; anyone absent is unknown to it. */
let records: Record<string, Partial<OrgDetail>>
const detailOf = vi.fn(async (id: string) => (records[id] ?? null) as OrgDetail | null)
const lifeOf = vi.fn(
  async (id: string) =>
    ({
      id,
      name: id,
      age_ticks: 36_000,
      generation: 1,
      alive: false,
      sex: 'female',
      children_count: 0,
      friends: [],
      discoveries: [],
      emotional_state: 'stable',
      events: [{ tick: 5, category: 'milestone', text: 'crossed the river' }],
      memories: [],
    }) as unknown as OrgLife,
)

let root: Root
let host: HTMLElement
let tick = 0
const card = () => host.querySelector('.farewell-card')
const buttons = () => [...host.querySelectorAll<HTMLButtonElement>('.farewell-actions button')]
const settle = () => act(async () => void (await vi.advanceTimersByTimeAsync(20)))
const wait = (ms: number) => act(async () => void (await vi.advanceTimersByTimeAsync(ms)))

async function frame(...living: OrganismState[]) {
  tick += 5
  await act(async () => {
    useWorldStore
      .getState()
      .setWorld({ tick, organisms: living, viewport_organisms: living } as unknown as WorldState)
  })
  await settle()
}

async function open(speed = 1) {
  await act(async () =>
    root.render(
      <SimulationDataProvider
        value={{
          apiEnabled: false,
          playerWorldKind: 'local',
          loadLocalOrgDetail: detailOf,
          loadLocalOrgLife: lifeOf,
        }}
      >
        <Farewells speed={speed} />
      </SimulationDataProvider>,
    ),
  )
}

beforeEach(() => {
  vi.useFakeTimers()
  records = {}
  detailOf.mockClear()
  lifeOf.mockClear()
  host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
})
afterEach(() => {
  act(() => root.unmount())
  document.body.replaceChildren()
  vi.useRealTimers()
  useWorldStore.setState({ world: null, byId: new Map() })
  useUIStore.setState((s) => ({
    selectedOrgId: null,
    followOrgId: null,
    starredOrgIds: [],
    starredNames: {},
    viewFlags: { ...s.viewFlags, photoMode: false, hideUI: false },
  }))
})

const other = person('Other')

describe('Farewells', () => {
  it('says who died, of what, how old and a little of their life, without taking the focus', async () => {
    records.Ada = {
      alive: false,
      death_cause: 'starvation',
      children_count: 2,
      specialty: 'healer',
      life_log: [],
    }
    const refreshed = vi.fn()
    const stop = onFreshFrameRequest(refreshed)
    await open()
    await frame(person('Ada', { custom_name: 'Queen' }), other)
    act(() => useUIStore.getState().followOrg('Ada'))
    const field = document.body.appendChild(document.createElement('input'))
    field.focus()
    await frame(other)
    stop()
    expect(card()?.textContent).toContain('Farewell, Queen')
    expect(card()?.textContent).toContain('Died of starvation at age')
    expect(card()?.textContent).toContain('Took up the trade of healer. Parent of 2 children.')
    expect(document.activeElement).toBe(field)
    expect(refreshed).toHaveBeenCalled()
  })

  it('says nothing about a person the simulation says is alive', async () => {
    records.Ada = { alive: true }
    await open()
    await frame(person('Ada'), other)
    act(() => useUIStore.getState().selectOrg('Ada'))
    await frame(other)
    expect(detailOf).toHaveBeenCalledWith('Ada')
    expect(card()).toBeNull()
  })

  it('still says goodbye, without a cause, when the simulation has already dropped them', async () => {
    await open()
    await frame(person('Ada'), other)
    act(() => useUIStore.getState().selectOrg('Ada'))
    await frame(other)
    expect(card()).toBeNull()
    await wait(2_500)
    await frame(other)
    expect(card()?.textContent).toContain('Died at age')
  })

  it('offers to follow a living child, and follows them', async () => {
    records.Ada = { alive: false }
    const child = person('Kid', { parent_id: 'Ada' })
    await open()
    await frame(person('Ada'), child, other)
    act(() => useUIStore.getState().selectOrg('Ada'))
    await frame(child, other)
    const follow = buttons()[1]
    expect(follow.textContent).toBe('Follow their child Kid')
    act(() => follow.click())
    expect(useUIStore.getState().followOrgId).toBe('Kid')
    expect(card()).toBeNull()
  })

  it('opens the life as it was read at the time of death, and holds the card meanwhile', async () => {
    records.Ada = { alive: false }
    await open()
    await frame(person('Ada'), other)
    act(() => useUIStore.getState().selectOrg('Ada'))
    await frame(other)
    await act(async () => buttons()[0].click())
    await settle()
    expect(document.querySelector('.life-modal')?.textContent).toContain('crossed the river')
    expect(lifeOf).toHaveBeenCalledTimes(1)
    await wait((FAREWELL_SHOW_SECONDS + 5) * 1000)
    expect(card()).not.toBeNull()
  })

  it('goes away on its own, then shows the next one', async () => {
    records.Ada = { alive: false }
    records.Bo = { alive: false }
    useUIStore.setState({ starredOrgIds: ['Bo'] })
    await open()
    await frame(person('Ada'), person('Bo'), other)
    act(() => useUIStore.getState().followOrg('Ada'))
    await frame(other)
    expect(host.querySelectorAll('.farewell-card')).toHaveLength(1)
    expect(card()?.textContent).toContain('Ada')
    await wait((FAREWELL_SHOW_SECONDS + 1) * 1000)
    expect(card()?.textContent).toContain('Bo')
    await wait((FAREWELL_SHOW_SECONDS + 1) * 1000)
    expect(card()).toBeNull()
  })

  it('shows one card, not a stream, when many starred people die while the world races', async () => {
    const names = ['A', 'B', 'C', 'D', 'E']
    for (const id of names) records[id] = { alive: false }
    useUIStore.setState({ starredOrgIds: names })
    await open(50)
    await frame(...names.map((id) => person(id)), other)
    await frame(person('D'), person('E'), other)
    expect(card()).not.toBeNull()
    await frame(other)
    await wait((FAREWELL_SHOW_SECONDS + 1) * 1000)
    expect(card()).toBeNull()
  })

  it('ignores the picks of the automatic tour, but not a star on the same person', async () => {
    records.Ada = { alive: false }
    records.Bo = { alive: false }
    const tour = (id: string) =>
      act(() => {
        noteTourPick(id)
        useUIStore.getState().selectOrg(id)
        useUIStore.getState().followOrg(id)
      })
    await open()
    await frame(person('Ada'), person('Bo'), other)
    tour('Ada')
    await frame(person('Bo'), other)
    expect(card()).toBeNull()
    act(() => useUIStore.setState({ starredOrgIds: ['Bo'] }))
    tour('Bo')
    await frame(other)
    expect(card()?.textContent).toContain('Bo')
  })

  it('drops the card and a lookup under way when the world is replaced', async () => {
    records.Ada = { alive: false }
    await open()
    await frame(person('Ada'), other)
    act(() => useUIStore.getState().followOrg('Ada'))
    await frame(other)
    expect(card()).not.toBeNull()
    act(() => useWorldReplaced.getState().bump())
    expect(card()).toBeNull()

    let answer: (detail: OrgDetail) => void = () => undefined
    detailOf.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    await frame(person('Ada'), other)
    act(() => useUIStore.getState().selectOrg('Ada'))
    await frame(other)
    act(() => useWorldReplaced.getState().bump())
    await act(async () => answer({ alive: false } as OrgDetail))
    await settle()
    expect(card()).toBeNull()
  })

  it.each(['photoMode', 'hideUI'] as const)(
    'stays out of sight in %s and comes back after it',
    async (flag) => {
      records.Ada = { alive: false }
      await open()
      await frame(person('Ada'), other)
      act(() => useUIStore.getState().followOrg('Ada'))
      act(() => useUIStore.getState().setViewFlag(flag, true))
      await frame(other)
      expect(card()).toBeNull()
      act(() => useUIStore.getState().setViewFlag(flag, false))
      await settle()
      expect(card()).not.toBeNull()
    },
  )

  it('waits behind another toast', async () => {
    records.Ada = { alive: false }
    await open()
    await frame(person('Ada'), other)
    act(() => useUIStore.getState().followOrg('Ada'))
    const toast = document.body.appendChild(document.createElement('div'))
    toast.className = 'desktop-toast'
    await frame(other)
    expect(card()).toBeNull()
    toast.remove()
    await wait(1_000)
    expect(card()).not.toBeNull()
  })

  it('lets a starred farewell go stale behind a prompt nobody answers, but not a followed one', async () => {
    records.Ada = { alive: false }
    records.Bo = { alive: false }
    useUIStore.setState({ starredOrgIds: ['Bo'] })
    await open()
    await frame(person('Ada'), person('Bo'), other)
    act(() => useUIStore.getState().followOrg('Ada'))
    const prompt = document.body.appendChild(document.createElement('div'))
    prompt.className = 'desktop-toast'
    await frame(other)
    await wait(FAREWELL_STALE_MS + 1_000)
    prompt.remove()
    await wait(1_000)
    expect(card()?.textContent).toContain('Ada')
    await wait((FAREWELL_SHOW_SECONDS + 1) * 1000)
    expect(card()).toBeNull()
  })

  it('keeps the names of starred people, and looks up those it never saw', async () => {
    records.Old = { alive: false, name: 'Olden' }
    useUIStore.setState({ starredOrgIds: ['Ada', 'Old', 'Lost'] })
    await open()
    await frame(person('Ada', { custom_name: 'Queen' }), other)
    expect(useUIStore.getState().starredNames).toEqual({ Ada: 'Queen', Old: 'Olden' })
    await frame(person('Ada', { custom_name: 'Empress' }), other)
    expect(useUIStore.getState().starredNames.Ada).toBe('Empress')
    expect(detailOf).toHaveBeenCalledTimes(2)
    expect(card()).toBeNull()
  })
})
