// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { loadLocale, t } from '../../i18n'
import { WorldImportError } from '../../simulation/worldImport'
import { DesktopSettingsModal } from './DesktopSettingsModal'

const mocks = vi.hoisted(() => ({
  askConfirm: vi.fn<(options: { title: string; body: string }) => Promise<boolean>>(),
  inspect: vi.fn(),
  importWorld: vi.fn(),
  deleteWorld: vi.fn<(id: string) => Promise<void>>(),
  saves: [] as object[],
  protection: false as boolean | null,
}))

vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))
vi.mock('../../shared/confirm', () => ({ askConfirm: mocks.askConfirm }))
vi.mock('../../simulation/storageProtection', () => ({ savesProtected: async () => mocks.protection }))
vi.mock('../../simulation/worldImport', async (original) => ({
  ...(await original<typeof import('../../simulation/worldImport')>()),
  inspectWorldFile: mocks.inspect,
}))
vi.mock('../../simulation/worldSource', () => ({
  getWorldSource: () => 'wasm',
  OWN_WORLD_ID: 'own',
  requestOwnWorldCheckpoint: vi.fn(),
  requestOwnWorldRecovery: vi.fn(),
  requestOwnWorldReset: vi.fn(),
  requestOwnWorldImport: mocks.importWorld,
}))
vi.mock('../../simulation/wasmDb', () => ({
  listRecoveryWorlds: async () => mocks.saves,
  loadWorld: vi.fn(),
  deleteWorld: mocks.deleteWorld,
}))

const imported = { blob: new Uint8Array([1]), seed: '5', tick: 1200, savedAt: 0, population: 1 }
let root: Root | null = null

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
beforeEach(() => {
  mocks.askConfirm.mockReset().mockResolvedValue(true)
  mocks.inspect.mockReset().mockResolvedValue(imported)
  mocks.importWorld.mockReset().mockResolvedValue(null)
  mocks.deleteWorld.mockReset().mockResolvedValue(undefined)
  mocks.saves = []
  mocks.protection = false
})
afterEach(async () => {
  act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  await loadLocale('en')
})

const settle = () => act(async () => new Promise((resolve) => setTimeout(resolve, 0)))
const page = () => document.body.textContent ?? ''
const button = (label: string) =>
  [...document.querySelectorAll('button')].find((el) => el.textContent?.trim().endsWith(label))

async function open() {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  await act(async () => root?.render(<DesktopSettingsModal onClose={() => {}} />))
  await settle()
}

async function click(label: string) {
  await act(async () => button(label)?.click())
  await settle()
}

async function choose(name = 'mine.world.save') {
  const input = document.querySelector<HTMLInputElement>('input[type="file"]')!
  Object.defineProperty(input, 'files', { configurable: true, value: [new File(['x'], name)] })
  await act(async () => input.dispatchEvent(new Event('change', { bubbles: true })))
  await settle()
}

describe('importing a world', () => {
  it('names the file, its date and people, and what happens to the current world, before switching', async () => {
    await open()
    await choose()
    const { title, body } = mocks.askConfirm.mock.calls[0][0]
    expect(title).toBe('Import this world?')
    expect(body).toContain('mine.world.save\n\nYear 1, Summer · day 3 · 1 alive')
    expect(body).toContain('kept in recovery saves')
    expect(mocks.importWorld).toHaveBeenCalledWith(imported)
  })

  it('does nothing when the player cancels', async () => {
    mocks.askConfirm.mockResolvedValue(false)
    await open()
    await choose()
    expect(mocks.importWorld).not.toHaveBeenCalled()
    expect(button(t('settings.web.importSave'))?.disabled).toBe(false)
  })

  it.each(['tooBig', 'notWorld', 'damaged', 'newer', 'refused', 'unreadable', 'engine'] as const)(
    'explains a file turned down as %s and never asks to switch',
    async (reason) => {
      mocks.inspect.mockRejectedValue(new WorldImportError(reason))
      await open()
      await choose()
      expect(page()).toContain(t(`settings.web.importError.${reason}`, { mb: 256 }))
      expect(page()).toContain(t('settings.web.importUnchanged'))
      expect(mocks.askConfirm).not.toHaveBeenCalled()
      expect(mocks.importWorld).not.toHaveBeenCalled()
    },
  )

  it.each(['checkpoint', 'quota', 'storage', 'unavailable'] as const)(
    'explains a switch stopped by %s',
    async (failure) => {
      mocks.importWorld.mockResolvedValue(failure)
      await open()
      await choose()
      expect(page()).toContain(t(`settings.web.importError.${failure}`))
      expect(button(t('settings.web.importSave'))?.disabled).toBe(false)
    },
  )
})

describe('storage protection', () => {
  it.each([
    [true, 'settings.web.protected'],
    [false, 'settings.web.notProtected'],
    [null, 'settings.web.protectionUnknown'],
  ] as const)('says so when the browser answers %s', async (kept, key) => {
    mocks.protection = kept
    await open()
    expect(page()).toContain(t(key))
  })
})

describe('recovery saves', () => {
  const rows = () => document.querySelectorAll('.world-storage-row').length
  const fill = (count: number) => {
    mocks.saves = Array.from({ length: count }, (_, i) => ({
      id: `r${i}`,
      seed: '1',
      tick: i,
      savedAt: 0,
      bytes: 1048576,
    }))
  }

  it('shows how many there are and opens the rest of the list', async () => {
    fill(23)
    await open()
    expect(page()).toContain('23 saves, 23.0 MiB in all')
    expect(rows()).toBe(8)
    await click('show all (23)')
    expect(rows()).toBe(23)
    expect(button('show fewer')?.getAttribute('aria-expanded')).toBe('true')
  })

  it('deletes all of them after asking', async () => {
    fill(23)
    await open()
    mocks.askConfirm.mockResolvedValueOnce(false)
    await click('delete all…')
    expect(mocks.deleteWorld).not.toHaveBeenCalled()
    await click('delete all…')
    expect(mocks.askConfirm.mock.calls[1][0].body).toContain('23 recovery saves are deleted for good')
    expect(mocks.deleteWorld).toHaveBeenCalledTimes(23)
    expect(rows()).toBe(0)
    expect(page()).toContain('all recovery saves deleted')
  })

  it('keeps the ones it could not delete in the list', async () => {
    fill(3)
    mocks.deleteWorld.mockResolvedValueOnce(undefined).mockRejectedValueOnce(new Error('busy'))
    await open()
    await click('delete all…')
    expect(rows()).toBe(2)
    expect(page()).toContain('could not delete the recovery: busy')
  })

  it('counts them with the right plural', async () => {
    await loadLocale('pl')
    const total = (count: number) => t('settings.web.recoveryTotal', { count, size: '1' })
    expect([1, 3, 5, 22].map(total).map((text) => text.split(',')[0])).toEqual([
      '1 zapis',
      '3 zapisy',
      '5 zapisów',
      '22 zapisy',
    ])
  })
})
