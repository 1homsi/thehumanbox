// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { t } from '../../i18n'
import { eventDate } from '../event-date'
import { DesktopSettingsModal } from './DesktopSettingsModal'

const confirmBodies = vi.hoisted(() => [] as string[])

vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))
vi.mock('../../shared/confirm', () => ({
  askConfirm: vi.fn((options: { body: string }) => {
    confirmBodies.push(options.body)
    return Promise.resolve(false)
  }),
}))
vi.mock('../../simulation/worldSource', () => ({
  getWorldSource: () => 'wasm',
  OWN_WORLD_ID: 'own',
  requestOwnWorldCheckpoint: vi.fn(),
  requestOwnWorldRecovery: vi.fn(),
  requestOwnWorldReset: vi.fn(),
}))
vi.mock('../../simulation/wasmDb', () => ({
  listRecoveryWorlds: () =>
    Promise.resolve([
      { id: 'r1', seed: 's', tick: 1200, savedAt: 0, bytes: 1048576, population: 0, version: '0.10.36' },
      { id: 'old', seed: '2', tick: 15, savedAt: 0, bytes: 500 },
    ]),
  loadWorld: vi.fn(),
  deleteWorld: vi.fn(),
}))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  confirmBodies.length = 0
})

describe('web recovery saves', () => {
  it('name each recovery by its in-game date, not its tick', async () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    await act(async () => {
      root?.render(<DesktopSettingsModal onClose={() => {}} />)
    })
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 0))
    })
    expect(document.body.textContent).toContain('Year 1, Summer · day 3 · ')
    expect(document.body.textContent).not.toContain('tick 1,200')
    expect(document.body.textContent).toContain('0 alive · v0.10.36')
    const button = (label: string) =>
      [...document.querySelectorAll('button')].find((el) => el.textContent?.trim() === label)
    await act(async () => {
      button(t('common.restore'))?.click()
    })
    await act(async () => {
      button(t('common.delete'))?.click()
    })
    expect(confirmBodies[0]).toMatch(/^Restore the recovery from Year 1, Summer · day 3\./)
    expect(confirmBodies[1]).toBe('The recovery from Year 1, Summer · day 3 is deleted for good.')
  })
})

describe('save status', () => {
  it('says when the world was saved in the calendar the player sees', () => {
    expect(t('header.save.saved', { when: eventDate(1200) })).toBe(
      'last saved locally · Year 1, Summer · day 3',
    )
    expect(t('header.save.saving', { when: eventDate(1200) })).toBe('saving Year 1, Summer · day 3…')
    expect(t('header.save.restored', { when: eventDate(1200) })).toBe(
      'world restored to Year 1, Summer · day 3',
    )
  })
})
