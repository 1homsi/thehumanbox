import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  LOCAL_WORLD_RELOAD_EVENT,
  type LocalWorldReloadDetail,
  reloadAppSafely,
  requestOwnWorldRecovery,
  clearOwnWorldResetRequest,
  getOwnWorldSeed,
  hasOwnWorldEmptyRequest,
  hasOwnWorldHeadStartRequest,
  requestOwnWorldReset,
  resolvePlayerWorldKind,
  setOwnWorldSeed,
  resolveWorldSource,
  shouldUseSimulationApi,
} from './worldSource'
import { showNotice } from '../shared/confirm'
import { loadLocale } from '../i18n'

vi.mock('../shared/confirm', () => ({ showNotice: vi.fn(() => Promise.resolve()) }))

afterEach(() => {
  vi.unstubAllGlobals()
})

function memoryStorage(initial: Record<string, string> = {}, failWrites = false): Storage {
  const values = new Map(Object.entries(initial))
  return {
    get length() {
      return values.size
    },
    clear: vi.fn(() => {
      if (failWrites) throw new Error('storage disabled')
      values.clear()
    }),
    getItem: vi.fn((key: string) => values.get(key) ?? null),
    key: vi.fn((index: number) => [...values.keys()][index] ?? null),
    removeItem: vi.fn((key: string) => {
      if (failWrites) throw new Error('storage disabled')
      values.delete(key)
    }),
    setItem: vi.fn((key: string, value: string) => {
      if (failWrites) throw new Error('storage disabled')
      values.set(key, value)
    }),
  }
}

function installReloadWindow(storage: Storage = memoryStorage()) {
  const target = new EventTarget() as EventTarget & {
    location: { reload: ReturnType<typeof vi.fn> }
    alert: ReturnType<typeof vi.fn>
    localStorage: Storage
    thbDesktop?: undefined
  }
  target.location = { reload: vi.fn() }
  target.alert = vi.fn()
  target.localStorage = storage
  vi.stubGlobal('window', target)
  return target
}

describe('resolveWorldSource', () => {
  it('starts the standalone web app in a private local world', () => {
    expect(resolveWorldSource(null, false)).toBe('wasm')
  })

  it('lets the desktop renderer use its native simulation mode', () => {
    expect(resolveWorldSource(null, true)).toBe('native')
  })

  it('ignores legacy source preferences', () => {
    expect(resolveWorldSource('native', false)).toBe('wasm')
    expect(resolveWorldSource('wasm', true)).toBe('native')
  })
})

describe('setOwnWorldSeed', () => {
  it("makes a recovered world seed this browser's own, so the seed read afterwards is the restored one", () => {
    const storage = memoryStorage({ 'thb-wasm-seed': '111' })
    installReloadWindow(storage)
    setOwnWorldSeed('2222')
    expect(getOwnWorldSeed()).toBe('2222')
  })

  it('ignores a seed that is not a number', () => {
    const storage = memoryStorage({ 'thb-wasm-seed': '111' })
    installReloadWindow(storage)
    setOwnWorldSeed('not a seed')
    expect(getOwnWorldSeed()).toBe('111')
  })
})

describe('getOwnWorldSeed', () => {
  function installCrypto(fill: (words: Uint32Array) => void) {
    vi.stubGlobal('crypto', {
      getRandomValues: vi.fn((array: ArrayBufferView) => {
        if (!(array instanceof Uint32Array)) throw new DOMException('unsupported', 'TypeMismatchError')
        fill(array)
        return array
      }),
    })
  }

  it('makes a seed on a browser whose random source rejects 64-bit arrays', () => {
    const storage = memoryStorage()
    installReloadWindow(storage)
    installCrypto((words) => words.set([0x12345678, 0x9abcdef0]))
    expect(getOwnWorldSeed()).toBe(0x123456789abcdef0n.toString())
  })

  it('covers the whole unsigned 64-bit range', () => {
    installReloadWindow(memoryStorage())
    installCrypto((words) => words.fill(0xffffffff))
    expect(getOwnWorldSeed()).toBe('18446744073709551615')
  })

  it('keeps the new seed across reloads', () => {
    const storage = memoryStorage()
    installReloadWindow(storage)
    installCrypto((words) => words.set([1, 2]))
    const seed = getOwnWorldSeed()
    installCrypto((words) => words.set([3, 4]))
    expect(getOwnWorldSeed()).toBe(seed)
    expect(storage.getItem('thb-wasm-seed')).toBe(seed)
  })

  it('leaves an existing seed alone without asking for random numbers', () => {
    installReloadWindow(memoryStorage({ 'thb-wasm-seed': '987654321' }))
    installCrypto(() => {
      throw new Error('not needed')
    })
    expect(getOwnWorldSeed()).toBe('987654321')
    expect(crypto.getRandomValues).not.toHaveBeenCalled()
  })
})

describe('resolvePlayerWorldKind', () => {
  it('identifies browser-owned and fallback simulations as local', () => {
    expect(resolvePlayerWorldKind('wasm', { desktop: false, localServer: false })).toBe('local')
    expect(
      resolvePlayerWorldKind('native', {
        desktop: false,
        localServer: false,
        fellBackToLocal: true,
      }),
    ).toBe('local')
  })

  it('identifies the desktop native simulation as local', () => {
    expect(
      resolvePlayerWorldKind('native', {
        desktop: true,
        desktopMode: 'local',
        localServer: true,
      }),
    ).toBe('local')
    expect(resolvePlayerWorldKind('native', { desktop: true, localServer: false })).toBe('local')
  })
})

describe('shouldUseSimulationApi', () => {
  it('keeps a standalone local web world disconnected from the simulation API', () => {
    expect(shouldUseSimulationApi('wasm')).toBe(false)
  })

  it('allows desktop to reach its native simulation', () => {
    expect(shouldUseSimulationApi('native')).toBe(true)
  })

  it('keeps an explicitly selected desktop WASM world on its own data source', () => {
    expect(shouldUseSimulationApi('wasm')).toBe(false)
  })
})

describe('reloadAppSafely', () => {
  it('lets an active local worker checkpoint before any app reload', () => {
    const target = installReloadWindow()
    const details: LocalWorldReloadDetail[] = []
    target.addEventListener(LOCAL_WORLD_RELOAD_EVENT, (event) => {
      details.push((event as CustomEvent<LocalWorldReloadDetail>).detail)
      event.preventDefault()
    })

    expect(reloadAppSafely()).toBe(true)
    expect(target.location.reload).not.toHaveBeenCalled()
    expect(details[0]?.operation).toBe('reload')
  })

  it('reloads native pages immediately when no local worker owns the event', () => {
    const target = installReloadWindow()

    expect(reloadAppSafely()).toBe(true)
    expect(target.location.reload).toHaveBeenCalledOnce()
  })

  it('blocks a destructive local operation when its worker is not ready', () => {
    const target = installReloadWindow()
    const onFailure = vi.fn()

    expect(
      reloadAppSafely({
        operation: 'reset',
        requireLocalWorld: true,
        onFailure,
        unavailableMessage: 'wait for local world',
      }),
    ).toBe(false)
    expect(target.location.reload).not.toHaveBeenCalled()
    expect(onFailure).toHaveBeenCalledOnce()
    expect(showNotice).toHaveBeenCalledWith('World still loading', 'wait for local world')
  })
})

describe('local-world storage transitions', () => {
  it('restores the seed and prior recovery intent when reset cannot checkpoint', () => {
    const storage = memoryStorage({
      'thb-wasm-seed': '12345',
      'thb-wasm-recovery-pending': 'browser-own:recovery:older',
    })
    const target = installReloadWindow(storage)

    expect(requestOwnWorldReset()).toBe(false)
    expect(storage.getItem('thb-wasm-seed')).toBe('12345')
    expect(storage.getItem('thb-wasm-reset-pending')).toBeNull()
    expect(storage.getItem('thb-wasm-recovery-pending')).toBe('browser-own:recovery:older')
    expect(target.location.reload).not.toHaveBeenCalled()
  })

  it('asks for an empty world, opens it on the Nature tab and forgets the ask once the reset is done', () => {
    const storage = memoryStorage({ 'thb-wasm-seed': '12345' })
    const target = installReloadWindow(storage)
    target.addEventListener(LOCAL_WORLD_RELOAD_EVENT, (event) => event.preventDefault())

    expect(requestOwnWorldReset(undefined, { empty: true })).toBe(true)
    expect(hasOwnWorldEmptyRequest()).toBe(true)
    expect(storage.getItem('thb-sandbox-category')).toBe('nature')
    expect(storage.getItem('thb-wasm-seed')).toBeNull()

    clearOwnWorldResetRequest()
    expect(hasOwnWorldEmptyRequest()).toBe(false)
    expect(storage.getItem('thb-wasm-reset-pending')).toBeNull()
  })

  it('asks for a head-start world without opening the empty-world tab, and a plain reset clears that ask', () => {
    const storage = memoryStorage({ 'thb-wasm-seed': '12345' })
    const target = installReloadWindow(storage)
    target.addEventListener(LOCAL_WORLD_RELOAD_EVENT, (event) => event.preventDefault())

    expect(requestOwnWorldReset(undefined, { headStart: true })).toBe(true)
    expect(hasOwnWorldHeadStartRequest()).toBe(true)
    expect(hasOwnWorldEmptyRequest()).toBe(false)
    expect(storage.getItem('thb-sandbox-category')).toBeNull()

    clearOwnWorldResetRequest()
    expect(hasOwnWorldHeadStartRequest()).toBe(false)

    expect(requestOwnWorldReset(undefined, { empty: true, headStart: true })).toBe(true)
    expect(hasOwnWorldEmptyRequest()).toBe(true)
    expect(hasOwnWorldHeadStartRequest()).toBe(false)
  })

  it('starts a plain new world without the empty ask, and restores the ask when an empty reset fails', () => {
    const storage = memoryStorage({ 'thb-wasm-reset-empty': '1' })
    const target = installReloadWindow(storage)
    target.addEventListener(LOCAL_WORLD_RELOAD_EVENT, (event) => event.preventDefault())

    expect(requestOwnWorldReset()).toBe(true)
    expect(hasOwnWorldEmptyRequest()).toBe(false)

    const failing = memoryStorage({})
    installReloadWindow(failing)
    expect(requestOwnWorldReset(undefined, { empty: true })).toBe(false)
    expect(failing.getItem('thb-wasm-reset-empty')).toBeNull()
    expect(failing.getItem('thb-wasm-reset-pending')).toBeNull()
  })

  it('restores a pending reset when recovery cannot checkpoint', () => {
    const storage = memoryStorage({ 'thb-wasm-reset-pending': '1' })
    installReloadWindow(storage)

    expect(requestOwnWorldRecovery('browser-own:recovery:123')).toBe(false)
    expect(storage.getItem('thb-wasm-reset-pending')).toBe('1')
    expect(storage.getItem('thb-wasm-recovery-pending')).toBeNull()
  })
})

describe('checkpoint failures in the active language', () => {
  it('gives the reason a reset was cancelled, in German', async () => {
    await loadLocale('de')
    try {
      const target = installReloadWindow()
      const details: LocalWorldReloadDetail[] = []
      target.addEventListener(LOCAL_WORLD_RELOAD_EVENT, (event) => {
        details.push((event as CustomEvent<LocalWorldReloadDetail>).detail)
        event.preventDefault()
      })

      requestOwnWorldReset()
      expect(details[0]?.failureMessage).toBe(
        'Die aktuelle Welt konnte nicht gesichert werden; das Zurücksetzen wurde sicher abgebrochen',
      )
    } finally {
      await loadLocale('en')
    }
  })
})
