// @vitest-environment happy-dom
import { act, createElement } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { captureException, trackEvent } = vi.hoisted(() => ({
  captureException: vi.fn(),
  trackEvent: vi.fn(),
}))
vi.mock('../shared/observability', () => ({ captureException, trackEvent }))

class MockWorker {
  static last: MockWorker | null = null
  onmessage: ((event: { data: unknown }) => void) | null = null
  onerror: ((event: { message: string }) => void) | null = null
  postMessage = vi.fn()
  terminate = vi.fn()
  constructor() {
    MockWorker.last = this
  }
}

const { useSimulation } = await import('./useSimulation')
const { loadLocale } = await import('../i18n')
const { staleBuildCount } = await import('../shared/staleBuild')

type Sim = ReturnType<typeof useSimulation>
let root: Root | null = null
let sim: Sim | null = null

function Harness() {
  sim = useSimulation('wasm')
  return null
}

beforeEach(() => {
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true)
  vi.stubGlobal('Worker', MockWorker)
  captureException.mockClear()
  trackEvent.mockClear()
  window.sessionStorage.clear()
  root = createRoot(document.createElement('div'))
  act(() => root?.render(createElement(Harness)))
})

afterEach(async () => {
  act(() => root?.unmount())
  root = null
  vi.unstubAllGlobals()
  await loadLocale('en')
})

function fromWorker(data: unknown) {
  act(() => MockWorker.last?.onmessage?.({ data }))
}

describe('useSimulation worker errors', () => {
  it('reports a failed start once, to error tracking and as world_startup_failed', () => {
    fromWorker({
      type: 'error',
      fatal: true,
      code: 'engine_failed',
      phase: 'engine',
      detail: 'out of memory',
      message: 'wasm init failed: out of memory',
    })
    fromWorker({ type: 'error', fatal: true, code: 'engine_failed', message: 'again' })
    expect(captureException).toHaveBeenCalledOnce()
    expect(captureException.mock.calls[0][1]).toMatchObject({
      source: 'wasm_worker',
      code: 'engine_failed',
      phase: 'engine',
    })
    expect(trackEvent).toHaveBeenCalledWith(
      'world_startup_failed',
      expect.objectContaining({
        code: 'engine_failed',
        phase: 'engine',
        attempt_id: trackEvent.mock.calls.find(([name]) => name === 'world_startup_attempt')![1].attempt_id,
      }),
      { send_instantly: true },
    )
    expect(sim?.localSaveStatus).toMatchObject({ phase: 'error', fatal: true })
  })

  it.each(['tick', 'serialize'])(
    'captures %s traps before the first playable frame once',
    (operation) => {
      fromWorker({ type: 'ready', restored: false, tick: 0 })
      const trap = {
        type: 'error',
        fatal: true,
        code: 'sim_crashed',
        message: 'the simulation crashed: unreachable',
        operation,
        phase: 'ready',
      }
      fromWorker(trap)
      fromWorker(trap)
      expect(captureException).toHaveBeenCalledOnce()
      expect(captureException.mock.calls[0][1]).toMatchObject({ operation, phase: 'ready' })
      expect(trackEvent.mock.calls.filter(([name]) => name === 'world_startup_failed')).toHaveLength(1)
    },
  )

  it('separates observed exits from failures and ignores bfcache suspension', () => {
    const exit = () => trackEvent.mock.calls.filter(([name]) => name === 'world_startup_exit')
    window.dispatchEvent(Object.assign(new Event('pagehide'), { persisted: true }))
    expect(exit()).toHaveLength(0)
    window.dispatchEvent(new Event('pagehide'))
    window.dispatchEvent(new Event('pagehide'))
    expect(exit()).toHaveLength(1)
  })

  it('reloads once when the engine file belongs to an older build, then asks for a reload', () => {
    const reload = vi.fn()
    vi.stubGlobal('location', { ...window.location, search: '', reload })
    const stale = {
      type: 'error',
      fatal: true,
      code: 'stale_build',
      phase: 'engine',
      message: 'wasm init failed: the engine file came back as text/html (HTTP 200)',
    }
    const before = staleBuildCount()
    fromWorker(stale)
    expect(reload).toHaveBeenCalledOnce()
    expect(staleBuildCount()).toBe(before)
    expect(sim?.localSaveStatus).toMatchObject({
      phase: 'error',
      fatal: true,
      message: 'A new version is ready',
    })
    expect(trackEvent).toHaveBeenCalledWith(
      'world_startup_failed',
      expect.objectContaining({
        code: 'stale_build',
        phase: 'engine',
      }),
      { send_instantly: true },
    )

    fromWorker(stale)
    expect(reload).toHaveBeenCalledOnce()
    expect(staleBuildCount()).toBe(before + 1)
  })

  it('does not reload for an engine that failed for another reason', () => {
    const reload = vi.fn()
    vi.stubGlobal('location', { ...window.location, search: '', reload })
    const before = staleBuildCount()
    fromWorker({
      type: 'error',
      fatal: true,
      code: 'engine_failed',
      phase: 'engine',
      detail: 'out of memory',
      message: 'wasm init failed: out of memory',
    })
    expect(reload).not.toHaveBeenCalled()
    expect(staleBuildCount()).toBe(before)
  })

  it('reports a worker that dies outright', () => {
    act(() => MockWorker.last?.onerror?.({ message: 'script error' }))
    expect(captureException).toHaveBeenCalledOnce()
    expect(captureException.mock.calls[0][1]).toMatchObject({ code: 'worker_stopped' })
  })

  it('shows a save error in the interface language', async () => {
    await loadLocale('de')
    fromWorker({
      type: 'error',
      retryable: true,
      code: 'autosave_failed',
      detail: 'QuotaExceededError',
      message: 'autosave failed: QuotaExceededError',
    })
    expect(sim?.localSaveStatus).toMatchObject({
      phase: 'error',
      message: 'Automatisches Speichern fehlgeschlagen: QuotaExceededError',
    })
    expect(captureException).not.toHaveBeenCalled()
  })

  it('shows a failed engine start in a browser without Object.hasOwn', () => {
    const original = Object.hasOwn
    Reflect.deleteProperty(Object, 'hasOwn')
    try {
      expect(() =>
        fromWorker({
          type: 'error',
          fatal: true,
          code: 'engine_failed',
          phase: 'engine',
          detail: 'invalid value type externref',
          message: 'wasm init failed: invalid value type externref',
        }),
      ).not.toThrow()
    } finally {
      Object.hasOwn = original
    }
    expect(sim?.localSaveStatus).toMatchObject({
      phase: 'error',
      fatal: true,
      message: 'the simulation engine could not load: invalid value type externref',
    })
  })
})
