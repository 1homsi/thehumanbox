// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { t } from '../../i18n'
import { useOpeningGuide } from '../../state/opening-guide'
import { useUIStore } from '../../state/store'
import { useCameraFocus } from '../../state/camera-focus'
import { RETURN_HINT_SECONDS, ReturnHint } from './ReturnHint'
import { sessionRecapLine } from './session-recap'

const track = vi.hoisted(() => vi.fn())
vi.mock('../../shared/observability', () => ({ trackEvent: track }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
const roots: Root[] = []

beforeEach(() => {
  vi.useFakeTimers()
  track.mockClear()
  useOpeningGuide.setState({ beat: null })
  useCameraFocus.setState({ request: null })
})
afterEach(() => {
  act(() => roots.splice(0).forEach((root) => root.unmount()))
  document.body.innerHTML = ''
  vi.useRealTimers()
})

function person(id: string, lineage: string) {
  return {
    id,
    lineage_id: lineage,
    alive: true,
    x: 10,
    y: 20,
    energy: 0.8,
    hydration: 0.8,
    health: 1,
    infection: 0,
  }
}

/** Year one, with its only tribe on the brink. */
const world = {
  tick: 0,
  lineage_names: { a: 'Ash' },
  organisms: [person('1', 'a'), person('2', 'a')],
  settlements: [],
  tribes_in_peril: [{ lineage_id: 'a', tribe: 'Ash', cause: 'hunger', population: 2 }],
} as unknown as WorldState

type Props = Parameters<typeof ReturnHint>[0]

function render(props: Partial<Props> = {}): HTMLElement {
  const host = document.createElement('div')
  document.body.appendChild(host)
  const root = createRoot(host)
  roots.push(root)
  act(() => root.render(<ReturnHint world={world} resumed hoursAway={20} {...props} />))
  return host
}

const settle = () => act(() => vi.advanceTimersByTime(1_600))

describe('ReturnHint', () => {
  it('greets a player back after time away with the year and the one thing worth doing', () => {
    const host = render()
    settle()
    expect(host.textContent).toContain(t('dialogs.returning.title', { year: '1' }))
    expect(host.textContent).toContain('Ash is on the brink')
    expect(track).toHaveBeenCalledWith('return_hint_shown', { kind: 'peril', hours_away: 20, recap: false })
    expect(host.querySelector('.return-hint-recap')).toBeNull()
  })

  it('says how many people live in the world, and leaves it out when nobody is left', () => {
    const host = render()
    settle()
    expect(host.textContent).toContain(t('dialogs.returning.people', { count: '2' }))
    expect(host.textContent).toContain('2 people live in your world.')
    act(() => roots.splice(0).forEach((root) => root.unmount()))

    const gone = { ...world, organisms: world.organisms.map((o) => ({ ...o, alive: false })) } as WorldState
    const empty = render({ world: gone })
    settle()
    expect(empty.textContent).toContain(t('dialogs.returning.empty'))
    expect(empty.textContent).not.toContain('live in your world')
  })

  it('stays away for a fresh world, a first visit, or a reload within the hour', () => {
    for (const props of [{ resumed: false }, { hoursAway: null }, { hoursAway: 0.2 }]) {
      const host = render(props)
      settle()
      expect(host.querySelector('.return-hint')).toBeNull()
    }
    expect(track).not.toHaveBeenCalled()
  })

  it('waits while the opening runs', () => {
    useOpeningGuide.setState({ beat: 'meet' })
    const host = render()
    settle()
    expect(host.querySelector('.return-hint')).toBeNull()
    act(() => useOpeningGuide.setState({ beat: null }))
    settle()
    expect(host.querySelector('.return-hint')).not.toBeNull()
  })

  it('picks up the power that helps a tribe on the brink, at its home', () => {
    const onPickToolAt = vi.fn()
    const host = render({ onPickToolAt })
    settle()
    act(() => host.querySelector<HTMLButtonElement>('.opening-try')!.click())
    expect(onPickToolAt).toHaveBeenCalledWith('harvest', { x: 10, y: 20 })
    expect(useUIStore.getState().focus).toBe('lineage:a')
    expect(track).toHaveBeenCalledWith('return_hint_used', { kind: 'peril' })
    expect(host.querySelector('.return-hint')).toBeNull()
  })

  it('gives way for good when the opening is replayed', () => {
    const host = render()
    settle()
    act(() => useOpeningGuide.setState({ beat: 'meet' }))
    expect(host.querySelector('.return-hint')).toBeNull()
    expect(track).toHaveBeenCalledWith('return_hint_closed', { kind: 'peril', how: 'replaced' })
    act(() => useOpeningGuide.setState({ beat: null }))
    settle()
    expect(host.querySelector('.return-hint')).toBeNull()
  })

  it('picks up no power when the tribe died out before the click, and goes to where they lived', () => {
    const onPickToolAt = vi.fn()
    const host = document.createElement('div')
    document.body.appendChild(host)
    const root = createRoot(host)
    roots.push(root)
    act(() => root.render(<ReturnHint world={world} resumed hoursAway={20} onPickToolAt={onPickToolAt} />))
    settle()
    const gone = { ...world, organisms: world.organisms.map((o) => ({ ...o, alive: false })) } as WorldState
    act(() => root.render(<ReturnHint world={gone} resumed hoursAway={20} onPickToolAt={onPickToolAt} />))
    act(() => host.querySelector<HTMLButtonElement>('.opening-try')!.click())
    expect(onPickToolAt).not.toHaveBeenCalled()
    // They had no village, so the camera goes to where they were when the hint appeared.
    expect(useCameraFocus.getState().request).toMatchObject({ x: 10, y: 20 })
  })

  it('takes the camera to the tribe when there are no powers to pick', () => {
    const host = render()
    settle()
    const button = host.querySelector<HTMLButtonElement>('.opening-try')!
    expect(button.textContent).toBe(t('dialogs.returning.show', { tribe: 'Ash' }))
    act(() => button.click())
    expect(useCameraFocus.getState().request).toMatchObject({ x: 10, y: 20 })
  })

  it('opens the goals when the next step is a goal', () => {
    const goals = {
      ...world,
      tribes_in_peril: [],
      goals: [{ id: 'g', title: 'Grow', progress: 1, target: 5, done: false }],
    }
    const openGoals = vi.spyOn(useUIStore.getState(), 'openGoals')
    const host = render({ world: goals as unknown as WorldState })
    settle()
    expect(host.textContent).toContain(t('dialogs.returning.goal', { goal: 'Grow', progress: '1 of 5' }))
    act(() => host.querySelector<HTMLButtonElement>('.opening-try')!.click())
    expect(openGoals).toHaveBeenCalled()
  })

  it('opens the chronicles so a returning player can catch up on the story', () => {
    useUIStore.setState({ showChronicles: false })
    const host = render()
    settle()
    const button = host.querySelector<HTMLButtonElement>('.return-hint-chronicles')!
    expect(button.textContent).toBe(t('dialogs.chronicles.title'))
    act(() => button.click())
    expect(useUIStore.getState().showChronicles).toBe(true)
    expect(track).toHaveBeenCalledWith('return_hint_used', { kind: 'peril', action: 'chronicles' })
    expect(host.querySelector('.return-hint')).toBeNull()
  })

  it('can be closed, and goes by itself after its time', () => {
    const closed = render()
    settle()
    act(() => closed.querySelector<HTMLButtonElement>('.return-hint-close')!.click())
    expect(closed.querySelector('.return-hint')).toBeNull()
    expect(track).toHaveBeenCalledWith('return_hint_closed', { kind: 'peril', how: 'close' })
    act(() => roots.splice(0).forEach((root) => root.unmount()))

    const timed = render()
    settle()
    for (let i = 0; i < RETURN_HINT_SECONDS; i++) act(() => vi.advanceTimersByTime(1000))
    expect(timed.querySelector('.return-hint')).toBeNull()
    expect(track).toHaveBeenCalledWith('return_hint_closed', { kind: 'peril', how: 'timeout' })
  })

  it('adds one line about what happened during the last session', () => {
    const recap = { births: 12, deaths: 3, era: null }
    const session = { note: vi.fn(), flush: vi.fn(), recap: () => recap }
    const host = render({ session })
    settle()
    expect(session.note).toHaveBeenCalledWith(world, expect.any(Number))
    expect(host.querySelector('.return-hint-recap')?.textContent).toBe(sessionRecapLine(recap))
    expect(track).toHaveBeenCalledWith('return_hint_shown', { kind: 'peril', hours_away: 20, recap: true })
    act(() => window.dispatchEvent(new Event('pagehide')))
    expect(session.flush).toHaveBeenCalled()
  })
})
