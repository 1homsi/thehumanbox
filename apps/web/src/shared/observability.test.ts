// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from 'vitest'

const sdk = vi.hoisted(() => ({
  init: vi.fn(),
  register: vi.fn(),
  capture: vi.fn(),
  captureException: vi.fn(),
  opt_out_capturing: vi.fn(),
  opt_in_capturing: vi.fn(),
}))
vi.mock('posthog-js', () => ({ default: sdk }))
vi.mock('./analytics-host', () => ({ analyticsHost: () => ({}), isAutomationSandbox: () => false }))

const kept = new Map<string, string>()
const store = {
  get length() {
    return kept.size
  },
  key: (i: number) => [...kept.keys()][i] ?? null,
  getItem: (k: string) => kept.get(k) ?? null,
  setItem: (k: string, v: string) => void kept.set(k, v),
  removeItem: (k: string) => void kept.delete(k),
}

let game: typeof import('./observability')
beforeEach(async () => {
  kept.clear()
  vi.clearAllMocks()
  vi.resetModules()
  vi.stubGlobal('localStorage', store)
  Object.defineProperty(window, 'localStorage', { value: store, configurable: true })
  ;(window as unknown as { happyDOM: { setURL: (url: string) => void } }).happyDOM.setURL(
    'https://game.example/',
  )
  vi.stubEnv('VITE_POSTHOG_KEY', 'phc_test')
  game = await import('./observability')
})
afterEach(() => {
  // Its window listeners outlive the test, so leave nothing that would still send.
  game.setAnalytics(false)
  vi.unstubAllEnvs()
  vi.unstubAllGlobals()
})

const started = () => vi.waitFor(() => expect(sdk.init).toHaveBeenCalledTimes(1))
const settle = () => new Promise((resolve) => setTimeout(resolve, 20))

it('never starts the SDK for a player who turned analytics off', async () => {
  kept.set('thb-analytics', 'off')
  kept.set('ph_phc_test_posthog', 'visitor')
  game.initAnalytics()
  game.trackEvent('tool_pick')
  await settle()
  expect(kept.has('ph_phc_test_posthog')).toBe(false)
  expect(sdk.init).not.toHaveBeenCalled()
  expect(sdk.capture).not.toHaveBeenCalled()
})

it('stops at once when turned off, and forgets the visitor id', async () => {
  game.initAnalytics()
  await started()
  kept.set('ph_phc_test_posthog', 'visitor')
  kept.set('thb:best-world', 'mine')
  expect(game.setAnalytics(false)).toBe(true)
  game.trackEvent('tool_pick')
  game.captureException(new Error('x'))
  window.dispatchEvent(new Event('pagehide'))
  expect(sdk.opt_out_capturing).toHaveBeenCalledTimes(1)
  expect(sdk.capture).not.toHaveBeenCalled()
  expect(sdk.captureException).not.toHaveBeenCalled()
  expect(kept.has('ph_phc_test_posthog')).toBe(false)
  expect(kept.get('thb:best-world')).toBe('mine')
  // Whatever the SDK gathers by itself is dropped too.
  const [first] = sdk.init.mock.calls[0]![1].before_send
  expect(first({ event: '$autocapture' })).toBeNull()
})

it('does not start when turned off while the SDK is still loading', async () => {
  game.initAnalytics()
  game.trackEvent('early')
  game.setAnalytics(false)
  await settle()
  expect(sdk.init).not.toHaveBeenCalled()
  expect(sdk.capture).not.toHaveBeenCalled()
})

it('starts again when turned back on, without what was played meanwhile', async () => {
  kept.set('thb-analytics', 'off')
  game.initAnalytics()
  game.trackEvent('while_off')
  game.setAnalytics(true)
  await started()
  game.trackEvent('after')
  expect(sdk.capture.mock.calls.map(([name]) => name)).toEqual(['after'])
  game.setAnalytics(false)
  game.setAnalytics(true)
  expect(sdk.opt_in_capturing).toHaveBeenCalledTimes(1)
  expect(sdk.init).toHaveBeenCalledTimes(1)
})

it('follows a choice made in another tab', async () => {
  game.initAnalytics()
  await started()
  kept.set('thb-analytics', 'off')
  window.dispatchEvent(new StorageEvent('storage', { key: 'thb-analytics', newValue: 'off' }))
  game.trackEvent('tool_pick')
  expect(sdk.capture).not.toHaveBeenCalled()
})

it('leaves the time spent with analytics off out of the play time', async () => {
  vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'] })
  try {
    game.initAnalytics()
    await started()
    vi.advanceTimersByTime(1_000)
    game.setAnalytics(false)
    vi.advanceTimersByTime(200_000)
    game.setAnalytics(true)
    vi.advanceTimersByTime(5_000)
    window.dispatchEvent(new Event('pagehide'))
    const sent = sdk.capture.mock.calls
    expect(sent.map(([name]) => name)).toEqual(['session_summary'])
    expect(sent[0]![1].visible_seconds).toBeCloseTo(5, 1)
  } finally {
    vi.useRealTimers()
  }
})
