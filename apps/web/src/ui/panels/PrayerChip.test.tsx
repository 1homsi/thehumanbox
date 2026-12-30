// @vitest-environment happy-dom
import { useUIStore } from '../../state/store'
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { PrayerChip } from './PrayerChip'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

const world = {
  tick: 100,
  prayers: [{ id: 1, lineage_id: 'a', tribe: 'Boge', kind: 'hunger', x: 1, y: 1, created: 90, expires: 400 }],
} as unknown as WorldState

describe('PrayerChip', () => {
  it('an Escape that closes the prayer list does not also disarm the held tool', () => {
    // The app's own Escape handler listens on the window and disarms the tool unless something took the key.
    const disarm = vi.fn()
    const app = (event: KeyboardEvent) => {
      if (!event.defaultPrevented) disarm()
    }
    window.addEventListener('keydown', app)
    try {
      const host = document.createElement('div')
      document.body.append(host)
      root = createRoot(host)
      act(() => root?.render(<PrayerChip world={world} onAnswer={() => {}} onOmen={() => {}} />))
      act(() => host.querySelector<HTMLButtonElement>('.prayer-chip')!.click())
      expect(document.querySelector('.prayer-row')).not.toBeNull()

      act(() => {
        document.body.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }),
        )
      })
      expect(document.querySelector('.prayer-row')).toBeNull()
      expect(disarm).not.toHaveBeenCalled()
    } finally {
      window.removeEventListener('keydown', app)
    }
  })

  it('an Escape from a focused prayer row gives focus back to the prayer chip', () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<PrayerChip world={world} onAnswer={() => {}} onOmen={() => {}} />))
    act(() => host.querySelector<HTMLButtonElement>('.prayer-chip')!.click())
    const row = document.querySelector<HTMLButtonElement>('.prayer-row')!
    act(() => row.focus())
    act(() => {
      row.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
    })
    expect(document.querySelector('.prayer-row')).toBeNull()
    expect(document.activeElement).toBe(host.querySelector('.prayer-chip'))
  })
})

it('combines warnings and prayers and keeps each action available', () => {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  const onAnswer = vi.fn()
  const state = {
    ...world,
    organisms: [],
    tribes_in_peril: [
      { lineage_id: 'b', tribe: 'Reed', cause: 'hunger', population: 2, peak: 12, since: 30 },
    ],
  } as WorldState
  act(() => root?.render(<PrayerChip world={state} onAnswer={onAnswer} onOmen={() => {}} />))
  const button = host.querySelector<HTMLButtonElement>('.prayer-chip')!
  expect(button.textContent).toBe('2')
  act(() => button.click())
  const rows = document.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')
  expect(rows).toHaveLength(2)
  expect(rows[0].textContent).toContain('Reed')
  expect(document.activeElement).toBe(rows[0])
  act(() => rows[0].dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true })))
  expect(document.activeElement).toBe(rows[1])
  act(() => rows[1].click())
  expect(onAnswer).toHaveBeenCalledWith(state.prayers![0])
  act(() => button.click())
  act(() => document.querySelector<HTMLButtonElement>('.peril-row')!.click())
  expect(useUIStore.getState().focus).toBe('lineage:b')
  expect(document.querySelector('.prayer-list')).toBeNull()
  useUIStore.setState({ focus: 'all' })
})

it('lists what is coming and who waits for a gift, and hands a clicked omen on', () => {
  const omen = { kind: 'meteor', x: 9, y: 8, radius: 3, since: 0, at: 600 } as const
  const offer = { lineage_id: 'a', age: 'stone', options: ['healers' as const], made: 0, expires: 12_000 }
  const onOmen = vi.fn()
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  const w = { ...world, prayers: [], omens: [omen], gifts: { offers: [offer], held: {} } }
  act(() => root?.render(<PrayerChip world={w} onAnswer={() => {}} onOmen={onOmen} />))
  expect(host.querySelector('.alert-count')?.textContent).toBe('2')
  act(() => host.querySelector<HTMLButtonElement>('.prayer-chip')!.click())
  expect(document.querySelector('.gift-row')).not.toBeNull()
  act(() => document.querySelector<HTMLButtonElement>('.omen-row')!.click())
  expect(onOmen).toHaveBeenCalledWith(omen)
  expect(document.querySelector('.prayer-list')).toBeNull()
})
