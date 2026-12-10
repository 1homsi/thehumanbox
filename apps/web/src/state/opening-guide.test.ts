// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'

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

async function load() {
  vi.resetModules()
  return (await import('./opening-guide')).useOpeningGuide
}

beforeEach(() => {
  Object.defineProperty(window, 'localStorage', { value: memoryStorage(), configurable: true })
})

describe('opening guide across reloads', () => {
  it('resumes at the start of the beat it reached', async () => {
    const guide = await load()
    guide.getState().start()
    guide.getState().advance()
    guide.getState().advance()
    guide.getState().tick()
    expect(guide.getState().beat).toBe('need')
    const reloaded = await load()
    expect(reloaded.getState().beat).toBe('need')
    expect(reloaded.getState().beatSeconds).toBe(0)
    reloaded.getState().start()
    expect(reloaded.getState().beat).toBe('need')
  })

  it('does not come back after a skip', async () => {
    const guide = await load()
    guide.getState().start()
    guide.getState().advance()
    guide.getState().finish()
    const reloaded = await load()
    expect(reloaded.getState().beat).toBeNull()
    reloaded.getState().start()
    expect(reloaded.getState().beat).toBeNull()
  })

  it('does not come back after it runs to the end', async () => {
    const guide = await load()
    guide.getState().start()
    while (guide.getState().beat) guide.getState().advance()
    expect(window.localStorage.getItem('thb-opening-done-v1')).toBe('1')
    expect(window.localStorage.getItem('thb-opening-beat-v1')).toBeNull()
    expect((await load()).getState().beat).toBeNull()
  })

  it('ignores a saved beat it does not know', async () => {
    window.localStorage.setItem('thb-opening-beat-v1', 'nope')
    expect((await load()).getState().beat).toBeNull()
  })
})
