// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { useAudioSettings } from '../../game/audio/settings'
import { AppHeader } from './AppHeader'

vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
beforeEach(() => {
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: false, json: async () => ({}) }))
})

let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  delete (window as { thbDesktop?: unknown }).thbDesktop
})

const world = {
  tick: 0,
  cosmos: { moon_phase: 'full_moon' },
  current_era: 'bronze',
  prayers: [],
  tribes_in_peril: [],
  headlines: [],
  story_history: [],
} as unknown as WorldState

async function mount(w: WorldState | null) {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() =>
    root?.render(<AppHeader world={w} connected sickOrgs={0} onAnswerPrayer={() => {}} onOmen={() => {}} />),
  )
  await act(async () => {})
  return host
}

describe('AppHeader accessibility', () => {
  it('names the moon and era chips a keyboard can reach', async () => {
    const host = await mount(world)
    const moon = host.querySelector('.moon-badge')!
    expect(moon.getAttribute('role')).toBe('img')
    expect(moon.getAttribute('aria-label')).toBe('moon: full moon')
    const era = host.querySelector('.era-badge')!
    expect(era.tagName).toBe('BUTTON')
    expect(era.getAttribute('aria-label')).toBe('era: bronze')
  })

  it('mutes from the header, and the button then offers the sound back', async () => {
    useAudioSettings.setState({ enabled: true, master: 40 })
    const host = await mount(world)
    act(() => host.querySelector<HTMLButtonElement>('button[aria-label="mute sound"]')!.click())
    expect(useAudioSettings.getState()).toMatchObject({ enabled: false, master: 40 })
    act(() => host.querySelector<HTMLButtonElement>('button[aria-label="unmute sound"]')!.click())
    expect(useAudioSettings.getState()).toMatchObject({ enabled: true, master: 40 })
  })

  it('announces the result of a Mac update check in a status region', async () => {
    let finish: (value: { status: string }) => void = () => {}
    const checkForUpdates = vi.fn(() => new Promise<{ status: string }>((r) => (finish = r)))
    ;(window as { thbDesktop?: unknown }).thbDesktop = { platform: 'darwin', app: { checkForUpdates } }
    const host = await mount(null)
    const status = host.querySelector('[role="status"]')!
    expect(status.textContent).toBe('')
    act(() => host.querySelector<HTMLButtonElement>('.mac-update-btn')!.click())
    expect(status.textContent).toBe('checking…')
    await act(async () => finish({ status: 'up-to-date' }))
    expect(status.textContent).toBe('up to date')
  })
})
