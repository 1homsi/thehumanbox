// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { OpeningGuide } from './OpeningGuide'
import { largestTribe } from './opening-lines'
import { OPENING_TOOL, openingHides, useOpeningGuide } from '../../state/opening-guide'
import { toolById, type SandboxTool } from '../../simulation/sandbox'
import { toolName } from '../toolbar/tool-tips'
import { useCameraFocus } from '../../state/camera-focus'
import { useFirstLook } from '../../state/first-look'
import { t } from '../../i18n'
import type { WorldState } from '../../shared/types'

const track = vi.hoisted(() => vi.fn())
vi.mock('../../shared/observability', () => ({ trackEvent: track }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
const roots: Root[] = []
// happy-dom's localStorage is unavailable here, so the opening would read as already seen.
function memoryStorage(): Storage {
  const data = new Map<string, string>()
  return {
    get length() {
      return data.size
    },
    clear: () => data.clear(),
    getItem: (key) => data.get(key) ?? null,
    key: (i) => [...data.keys()][i] ?? null,
    removeItem: (key) => void data.delete(key),
    setItem: (key, value) => void data.set(key, String(value)),
  }
}
beforeEach(() => {
  vi.useFakeTimers()
  Object.defineProperty(window, 'localStorage', { value: memoryStorage(), configurable: true })
  useOpeningGuide.setState({
    beat: null,
    tribe: null,
    beatSeconds: 0,
    acted: false,
    suggested: null,
    result: null,
  })
  track.mockClear()
  useCameraFocus.setState({ request: null })
  useFirstLook.setState({ tribe: null })
})
afterEach(() => {
  act(() => roots.splice(0).forEach((root) => root.unmount()))
  document.body.innerHTML = ''
  vi.useRealTimers()
})

function person(id: string, lineage: string, x: number, y: number) {
  return { id, lineage_id: lineage, alive: true, x, y, energy: 0.8, hydration: 0.8, health: 1, infection: 0 }
}

const world = {
  tick: 10,
  lineage_names: { a: 'Ash', b: 'Bren' },
  organisms: [person('1', 'a', 1, 1), person('2', 'b', 20, 30), person('3', 'b', 22, 30)],
  settlements: [],
  faith: { by_lineage: {}, blessed: [], despairing: [], answered: 0 },
  prayers: [],
} as unknown as WorldState

function render(
  w: WorldState,
  powers: { armedToolId?: string | null; onPickTool?: (tool: SandboxTool) => void } = {},
): HTMLElement {
  const host = document.createElement('div')
  document.body.appendChild(host)
  const root = createRoot(host)
  roots.push(root)
  act(() => root.render(<OpeningGuide world={w} {...powers} />))
  return host
}

describe('opening guide', () => {
  it('follows the tribe with the most people', () => {
    expect(largestTribe(world)).toBe('b')
  })

  it('runs once: a finished opening does not start again', () => {
    useOpeningGuide.getState().start()
    expect(useOpeningGuide.getState().beat).toBe('meet')
    useOpeningGuide.getState().finish()
    useOpeningGuide.getState().start()
    expect(useOpeningGuide.getState().beat).toBeNull()
  })

  it('keeps the powers and the header dimmed and out of reach until their beats', () => {
    expect(openingHides('meet', 'powers')).toBe(true)
    expect(openingHides('meet', 'header')).toBe(true)
    expect(openingHides('powers', 'powers')).toBe(false)
    expect(openingHides('powers', 'header')).toBe(true)
    expect(openingHides('history', 'header')).toBe(false)
    expect(openingHides(null, 'powers')).toBe(false)
  })

  it('takes the camera close to the tribe, introduces it, and hides what is still to come', () => {
    useOpeningGuide.getState().start()
    const host = render(world)
    expect(useOpeningGuide.getState().tribe).toBe('b')
    expect(useCameraFocus.getState().request).toMatchObject({ x: 21, y: 30, zoom: 3 })
    expect(host.textContent).toContain(t('dialogs.opening.meet', { tribe: 'Bren' }))
    expect(document.body.dataset.opening).toBe('powers header')
  })

  it('stays with the tribe the first look opened on while it lives', () => {
    useFirstLook.setState({ tribe: 'a' })
    useOpeningGuide.getState().start()
    render(world)
    expect(useOpeningGuide.getState().tribe).toBe('a')
    expect(useCameraFocus.getState().request).toMatchObject({ x: 1, y: 1, zoom: 3 })
  })

  it('follows the largest tribe when the one first framed has died out', () => {
    useFirstLook.setState({ tribe: 'gone' })
    useOpeningGuide.getState().start()
    render(world)
    expect(useOpeningGuide.getState().tribe).toBe('b')
  })

  it('reaches the powers beat, where the dock lights up, about 15 seconds in', () => {
    useOpeningGuide.getState().start()
    render(world)
    const seconds = (n: number) => {
      for (let i = 0; i < n; i++) act(() => vi.advanceTimersByTime(1000))
    }
    seconds(14)
    expect(useOpeningGuide.getState().beat).toBe('need')
    expect(document.body.dataset.opening).toBe('powers header')
    seconds(1)
    expect(useOpeningGuide.getState().beat).toBe('powers')
    expect(document.body.dataset.opening).toBe('header')
  })

  it('moves through the beats on its own and pulls back to the whole world at the end', () => {
    useOpeningGuide.getState().start()
    render(world)
    for (let i = 0; i < 200 && useOpeningGuide.getState().beat !== 'world'; i++) {
      act(() => vi.advanceTimersByTime(1000))
    }
    expect(useOpeningGuide.getState().beat).toBe('world')
    expect(useCameraFocus.getState().request).toMatchObject({ kind: 'fit' })
    expect(document.body.dataset.opening).toBeUndefined()
  })

  it('moves on from the powers beat soon after the player acts', () => {
    useOpeningGuide.setState({ beat: 'powers', tribe: 'b', beatSeconds: 0, acted: false })
    render(world)
    act(() => useOpeningGuide.getState().noteAction())
    act(() => vi.advanceTimersByTime(9000))
    expect(useOpeningGuide.getState().beat).toBe('history')
  })

  it('counts the wait after acting from the action, not from the start of the beat', () => {
    useOpeningGuide.setState({ beat: 'powers', tribe: 'b', beatSeconds: 20, acted: false, actedAt: null })
    render(world)
    act(() => useOpeningGuide.getState().noteAction())
    act(() => vi.advanceTimersByTime(5000))
    expect(useOpeningGuide.getState().beat).toBe('powers')
    act(() => vi.advanceTimersByTime(4000))
    expect(useOpeningGuide.getState().beat).toBe('history')
  })

  it('says what the first power did, naming who got the food', () => {
    useOpeningGuide.setState({ beat: 'powers', tribe: 'b', beatSeconds: 0, acted: false })
    const host = render(world, { armedToolId: OPENING_TOOL, onPickTool: vi.fn() })
    act(() => useOpeningGuide.getState().noteResult({ tool: OPENING_TOOL, code: 'gifted_food', name: 'Ivo' }))
    expect(host.textContent).toContain(t('dialogs.opening.powersFed', { name: 'Ivo' }))
    // A second power does not replace the first one's line.
    act(() => useOpeningGuide.getState().noteResult({ tool: 'rain', code: 'applied', name: null }))
    expect(useOpeningGuide.getState().result?.tool).toBe(OPENING_TOOL)
    expect(track).toHaveBeenCalledWith('first_prompt_used', {
      kind: 'tool',
      tool: OPENING_TOOL,
      suggested: true,
      outcome: 'gifted_food',
    })
  })

  it('says a power worked without naming anyone when it did not reach one person', () => {
    useOpeningGuide.setState({ beat: 'powers', tribe: 'b', beatSeconds: 0, acted: false })
    const host = render(world, { onPickTool: vi.fn() })
    act(() => useOpeningGuide.getState().noteResult({ tool: 'rain', code: 'applied', name: null }))
    expect(host.textContent).toContain(t('dialogs.opening.powersDone'))
  })

  it('keeps no result outside the powers beat', () => {
    useOpeningGuide.setState({ beat: 'history', tribe: 'b' })
    useOpeningGuide.getState().noteResult({ tool: OPENING_TOOL, code: 'gifted_food', name: 'Ivo' })
    expect(useOpeningGuide.getState().result).toBeNull()
  })

  it('reports once that the prompt was shown and when its button is used', () => {
    useOpeningGuide.setState({ beat: 'powers', tribe: 'b', beatSeconds: 0, acted: false })
    const host = render(world, { onPickTool: vi.fn() })
    act(() => vi.advanceTimersByTime(3000))
    const shown = track.mock.calls.filter(([name]) => name === 'first_prompt_shown')
    expect(shown).toEqual([['first_prompt_shown', { kind: 'tool', tool: OPENING_TOOL }]])
    act(() => host.querySelector<HTMLButtonElement>('.opening-try')!.click())
    expect(track).toHaveBeenCalledWith('first_prompt_picked', { tool: OPENING_TOOL })
  })

  it('counts a prayer answered during the powers beat as acting, but not one answered before it', () => {
    const answered = (n: number) =>
      ({ ...world, faith: { ...world.faith, answered: n } }) as unknown as WorldState
    useOpeningGuide.setState({ beat: 'powers', tribe: 'b', beatSeconds: 0, acted: false })
    const host = document.createElement('div')
    document.body.appendChild(host)
    const root = createRoot(host)
    roots.push(root)
    act(() => root.render(<OpeningGuide world={answered(4)} />))
    expect(useOpeningGuide.getState().acted).toBe(false)
    act(() => root.render(<OpeningGuide world={answered(5)} />))
    expect(useOpeningGuide.getState().acted).toBe(true)
    expect(track).toHaveBeenCalledWith('first_prompt_used', {
      kind: 'prayer',
      tool: null,
      suggested: false,
      outcome: null,
    })
  })

  it('suggests one power by name, with a button that picks it up, instead of the whole bar', () => {
    useOpeningGuide.setState({ beat: 'powers', tribe: 'b', beatSeconds: 0, acted: false })
    const onPickTool = vi.fn()
    const host = render(world, { onPickTool })
    const food = toolById(OPENING_TOOL)!
    expect(host.textContent).toContain(`Start with “${toolName(food)}”`)
    expect(host.textContent).toContain("click on Bren's people")
    expect(useOpeningGuide.getState().suggested).toBe(OPENING_TOOL)
    act(() => host.querySelector<HTMLButtonElement>('.opening-try')!.click())
    expect(onPickTool).toHaveBeenCalledWith(food)
  })

  it('tells the player holding the suggested power where to use it, and stops suggesting once they act', () => {
    useOpeningGuide.setState({ beat: 'powers', tribe: 'b', beatSeconds: 0, acted: false })
    const host = render(world, { armedToolId: OPENING_TOOL, onPickTool: vi.fn() })
    expect(host.textContent).toContain(t('dialogs.opening.powersHeld', { tribe: 'Bren' }))
    expect(host.querySelector('.opening-try')).toBeNull()
    act(() => useOpeningGuide.getState().noteAction())
    expect(useOpeningGuide.getState().suggested).toBeNull()
  })

  it('suggests no power when the tribe is praying, or when there are no powers to use', () => {
    useOpeningGuide.setState({ beat: 'powers', tribe: 'b', beatSeconds: 0, acted: false })
    const praying = {
      ...world,
      prayers: [{ lineage_id: 'b', kind: 'food', x: 21, y: 30, urgency: 0.8, tick: 9 }],
    } as unknown as WorldState
    const prayed = render(praying, { onPickTool: vi.fn() })
    expect(prayed.querySelector('.opening-try')).toBeNull()
    expect(useOpeningGuide.getState().suggested).toBeNull()
    act(() => roots.splice(0).forEach((root) => root.unmount()))

    const watching = render(world)
    expect(watching.textContent).toContain(t('dialogs.opening.powers', { tribe: 'Bren' }))
    expect(watching.querySelector('.opening-try')).toBeNull()
    expect(useOpeningGuide.getState().suggested).toBeNull()
  })

  it('suggests no power when nobody is left to give it to', () => {
    useOpeningGuide.setState({ beat: 'powers', tribe: 'b', beatSeconds: 0, acted: false })
    const gone = {
      ...world,
      organisms: world.organisms.map((o) => ({ ...o, alive: false })),
    } as WorldState
    const host = render(gone, { onPickTool: vi.fn() })
    expect(host.querySelector('.opening-try')).toBeNull()
    expect(useOpeningGuide.getState().suggested).toBeNull()
  })

  it('can be skipped, which shows everything again for good', () => {
    useOpeningGuide.getState().start()
    const host = render(world)
    act(() => host.querySelector<HTMLButtonElement>('.opening-skip')!.click())
    expect(useOpeningGuide.getState().beat).toBeNull()
    expect(document.body.dataset.opening).toBeUndefined()
    expect(host.querySelector('.opening-caption')).toBeNull()
  })
})
