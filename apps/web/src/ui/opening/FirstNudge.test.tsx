// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { t } from '../../i18n'
import { useOpeningGuide } from '../../state/opening-guide'
import { useUIStore } from '../../state/store'
import { useTutorial } from '../../state/tutorial'
import { FIRST_NUDGE_AFTER_SECONDS, FIRST_NUDGE_KEY, FIRST_NUDGE_SECONDS, FirstNudge } from './FirstNudge'

const track = vi.hoisted(() => vi.fn())
vi.mock('../../shared/observability', () => ({ trackEvent: track }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
const roots: Root[] = []
let data: Map<string, string>

beforeEach(() => {
  vi.useFakeTimers()
  track.mockClear()
  data = new Map()
  Object.defineProperty(window, 'localStorage', {
    configurable: true,
    value: {
      getItem: (k: string) => data.get(k) ?? null,
      setItem: (k: string, v: string) => void data.set(k, v),
      removeItem: (k: string) => void data.delete(k),
    },
  })
  useOpeningGuide.setState({ beat: null })
  useTutorial.setState({ step: null })
  useUIStore.getState().closeAllModals()
})
afterEach(() => {
  act(() => roots.splice(0).forEach((root) => root.unmount()))
  document.body.innerHTML = ''
  vi.useRealTimers()
})

const world = {
  tick: 500,
  organisms: [],
  story_history: [{ tick: 400, org_name: 'Ama', lineage_id: 'a', story: 'Ama found a spring.' }],
  headlines: [],
} as unknown as WorldState

function render(props: Partial<Parameters<typeof FirstNudge>[0]> = {}) {
  const host = document.createElement('div')
  document.body.appendChild(host)
  const root = createRoot(host)
  roots.push(root)
  act(() => root.render(<FirstNudge world={world} firstVisit {...props} />))
}

const nudge = () => document.querySelector('.first-nudge')
const play = (seconds: number) => act(() => vi.advanceTimersByTime(seconds * 1000))

describe('FirstNudge', () => {
  it('waits about three minutes of play, then points at the Chronicles once', () => {
    render()
    play(FIRST_NUDGE_AFTER_SECONDS - 1)
    expect(nudge()).toBeNull()
    play(1)
    expect(nudge()?.textContent).toContain(t('panels.firstNudge.title'))
    expect(track).toHaveBeenCalledWith('first_nudge_shown', {
      screen: 'chronicles',
      played_seconds: FIRST_NUDGE_AFTER_SECONDS,
    })
    expect(data.get(FIRST_NUDGE_KEY)).toBe('1')
  })

  it('opens the Chronicles from its button', () => {
    render()
    play(FIRST_NUDGE_AFTER_SECONDS)
    act(() => (nudge()!.querySelector('.update-toast__cta') as HTMLButtonElement).click())
    expect(useUIStore.getState().showChronicles).toBe(true)
    expect(track).toHaveBeenCalledWith('first_nudge_used', { screen: 'chronicles' })
    expect(nudge()).toBeNull()
  })

  it('goes when closed, and by itself after a while', () => {
    render()
    play(FIRST_NUDGE_AFTER_SECONDS)
    act(() => (nudge()!.querySelector('.update-toast__close') as HTMLButtonElement).click())
    expect(nudge()).toBeNull()
    expect(track).toHaveBeenCalledWith('first_nudge_closed', { how: 'close' })

    act(() => roots.splice(0).forEach((root) => root.unmount()))
    data.clear()
    track.mockClear()
    render()
    play(FIRST_NUDGE_AFTER_SECONDS)
    play(FIRST_NUDGE_SECONDS - 1)
    expect(nudge()).not.toBeNull()
    play(1)
    expect(nudge()).toBeNull()
    expect(track).toHaveBeenCalledWith('first_nudge_closed', { how: 'timeout' })
  })

  it('never shows again once seen, nor on a later visit', () => {
    data.set(FIRST_NUDGE_KEY, '1')
    render()
    play(FIRST_NUDGE_AFTER_SECONDS * 2)
    expect(nudge()).toBeNull()

    data.clear()
    render({ firstVisit: false })
    play(FIRST_NUDGE_AFTER_SECONDS * 2)
    expect(nudge()).toBeNull()
    expect(track).not.toHaveBeenCalled()
  })

  it('stays away when the player already opened Chronicles, Stats or Civilization', () => {
    for (const open of ['openChronicles', 'openStats', 'openCiv'] as const) {
      render()
      play(10)
      act(() => {
        useUIStore.getState()[open]()
        useUIStore.getState().closeAllModals()
      })
      play(FIRST_NUDGE_AFTER_SECONDS * 2)
      expect(nudge()).toBeNull()
      act(() => roots.splice(0).forEach((root) => root.unmount()))
      // ... nor after a reload later in the same session.
      expect(data.get(FIRST_NUDGE_KEY)).toBe('1')
      data.clear()
    }
    expect(track).not.toHaveBeenCalledWith('first_nudge_shown', expect.anything())
  })

  it('waits while the opening, the tutorial or another card holds the screen', () => {
    useOpeningGuide.setState({ beat: 'history' })
    render()
    play(FIRST_NUDGE_AFTER_SECONDS + 30)
    expect(nudge()).toBeNull()

    useOpeningGuide.setState({ beat: null })
    useTutorial.setState({ step: 2 })
    play(30)
    expect(nudge()).toBeNull()

    useTutorial.setState({ step: null })
    const toast = document.createElement('div')
    toast.className = 'update-toast prayer-hint'
    document.body.appendChild(toast)
    play(30)
    expect(nudge()).toBeNull()

    toast.remove()
    play(1)
    expect(nudge()).not.toBeNull()
  })

  it('waits until the Chronicles have something to show', () => {
    render({ world: { ...world, story_history: [] } as WorldState })
    play(FIRST_NUDGE_AFTER_SECONDS * 2)
    expect(nudge()).toBeNull()
  })
})
