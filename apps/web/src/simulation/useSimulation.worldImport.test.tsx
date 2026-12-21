// @vitest-environment happy-dom
import { act, createElement } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const { askToKeepSaves } = vi.hoisted(() => ({ askToKeepSaves: vi.fn() }))
vi.mock('../shared/observability', () => ({ captureException: vi.fn(), trackEvent: vi.fn() }))
vi.mock('./storageProtection', () => ({ askToKeepSaves }))

class MockWorker {
  static last: MockWorker
  onmessage: ((event: { data: unknown }) => void) | null = null
  onerror: ((event: { message: string }) => void) | null = null
  postMessage = vi.fn()
  terminate = vi.fn()
  constructor() {
    MockWorker.last = this
  }
}

const { useSimulation } = await import('./useSimulation')
const { requestOwnWorldImport } = await import('./worldSource')

const world = { blob: new Uint8Array([1]), seed: '9', tick: 3, savedAt: 1 }
let root: Root | null = null
const reload = vi.fn()

function Harness() {
  useSimulation('wasm')
  return null
}

beforeEach(() => {
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true)
  vi.stubGlobal('Worker', MockWorker)
  reload.mockClear()
  askToKeepSaves.mockClear()
  root = createRoot(document.createElement('div'))
  act(() => root?.render(createElement(Harness)))
  vi.stubGlobal('location', { ...window.location, search: '', reload })
})
afterEach(() => {
  act(() => root?.unmount())
  root = null
  vi.unstubAllGlobals()
})

const fromWorker = (data: unknown) => act(() => MockWorker.last.onmessage?.({ data }))

describe('importing a world through the running worker', () => {
  it('hands the world over and reloads once the worker has swapped it', async () => {
    const importing = requestOwnWorldImport(world)
    expect(MockWorker.last.postMessage).toHaveBeenCalledWith(
      expect.objectContaining({ type: 'import_world', world }),
    )
    expect(reload).not.toHaveBeenCalled()
    fromWorker({ type: 'import_result', ok: true, failure: null })
    expect(await importing).toBeNull()
    expect(reload).toHaveBeenCalledOnce()
  })

  it('passes a failure on without reloading, and can then try again', async () => {
    const importing = requestOwnWorldImport(world)
    expect(await requestOwnWorldImport(world)).toBe('unavailable')
    fromWorker({ type: 'import_result', ok: false, failure: 'quota' })
    expect(await importing).toBe('quota')
    const again = requestOwnWorldImport(world)
    act(() => MockWorker.last.onerror?.({ message: 'gone' }))
    expect(await again).toBe('unavailable')
    expect(reload).not.toHaveBeenCalled()
  })
})

describe('asking the browser to keep saves', () => {
  it('counts play from when the world was ready, on each successful save', () => {
    const clock = vi.spyOn(performance, 'now').mockReturnValue(1_000)
    fromWorker({ type: 'saved', tick: 1, savedAt: 1 })
    expect(askToKeepSaves).toHaveBeenLastCalledWith(-Infinity)
    fromWorker({ type: 'ready', restored: false, tick: 0 })
    clock.mockReturnValue(61_000)
    fromWorker({ type: 'saved', tick: 2, savedAt: 2 })
    expect(askToKeepSaves).toHaveBeenLastCalledWith(60_000)
    clock.mockRestore()
  })
})
