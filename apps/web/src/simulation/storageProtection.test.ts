import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { askToKeepSaves, PLAY_BEFORE_ASKING_MS, savesProtected } from './storageProtection'

const persist = vi.fn(async () => true)
const persisted = vi.fn(async () => false)
let stored: Map<string, string>

function browser(navigator: object, visibilityState = 'visible') {
  vi.stubGlobal('navigator', navigator)
  vi.stubGlobal('document', { visibilityState })
}

beforeEach(() => {
  persist.mockClear()
  persisted.mockReset().mockResolvedValue(false)
  stored = new Map()
  vi.stubGlobal('window', {
    localStorage: {
      getItem: (key: string) => stored.get(key) ?? null,
      setItem: (key: string, value: string) => stored.set(key, value),
    },
  })
  browser({ storage: { persist, persisted } })
})
afterEach(() => vi.unstubAllGlobals())

describe('asking the browser to keep saves', () => {
  it('waits for real play, then asks once', async () => {
    await askToKeepSaves(PLAY_BEFORE_ASKING_MS - 1)
    await askToKeepSaves(-Infinity)
    expect(persist).not.toHaveBeenCalled()
    await askToKeepSaves(PLAY_BEFORE_ASKING_MS)
    await askToKeepSaves(PLAY_BEFORE_ASKING_MS * 2)
    expect(persist).toHaveBeenCalledOnce()
  })

  it('does not ask in a hidden tab or before the player has touched the page', async () => {
    browser({ storage: { persist, persisted } }, 'hidden')
    await askToKeepSaves(PLAY_BEFORE_ASKING_MS)
    browser({ storage: { persist, persisted }, userActivation: { hasBeenActive: false } })
    await askToKeepSaves(PLAY_BEFORE_ASKING_MS)
    expect(persist).not.toHaveBeenCalled()
  })

  it('does not ask when the saves are protected already, or when it could not remember asking', async () => {
    persisted.mockResolvedValue(true)
    await askToKeepSaves(PLAY_BEFORE_ASKING_MS)
    vi.stubGlobal('window', {
      get localStorage() {
        throw new Error('blocked')
      },
    })
    persisted.mockResolvedValue(false)
    await askToKeepSaves(PLAY_BEFORE_ASKING_MS)
    expect(persist).not.toHaveBeenCalled()
  })

  it('copes with browsers that lack the API or reject', async () => {
    browser({})
    await askToKeepSaves(PLAY_BEFORE_ASKING_MS)
    expect(await savesProtected()).toBeNull()
    persisted.mockRejectedValue(new Error('no'))
    persist.mockRejectedValueOnce(new Error('no'))
    browser({ storage: { persist, persisted } })
    expect(await savesProtected()).toBeNull()
    await expect(askToKeepSaves(PLAY_BEFORE_ASKING_MS)).resolves.toBeUndefined()
  })
})
