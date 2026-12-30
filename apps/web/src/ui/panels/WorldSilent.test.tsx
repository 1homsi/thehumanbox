// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { WorldSilent } from './WorldSilent'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

/** A world whose last person has died: nobody alive, but people once lived here. */
function silentWorld(answered: number, tribes: number): WorldState {
  const lineage_names = Object.fromEntries(Array.from({ length: tribes }, (_, i) => [`L${i}`, `Tribe ${i}`]))
  return {
    tick: 90000,
    organisms: [],
    pop_history: [[0, 200]],
    lineage_names,
    faith: { by_lineage: {}, answered, forsaken: 0, blessed: [], despairing: [] },
    cosmos: { year: 4 },
  } as unknown as WorldState
}

describe('WorldSilent', () => {
  it('groups a long world’s count of answered prayers and tribes like the rest of the interface', async () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() =>
      root?.render(<WorldSilent world={silentWorld(1234, 1500)} onSeed={() => {}} onNewWorld={null} />),
    )
    // The modal is lazy-loaded, so poll until it is on screen.
    await vi.waitFor(() => expect(document.querySelector('.world-silent')).not.toBeNull())
    const stats = document.querySelector('.world-silent-stats')!.textContent ?? ''
    expect(stats).toContain('1,234')
    expect(stats).toContain('1,500')
  })

  it('holds the ending against the longest world and says how close the goals were', async () => {
    const kept = new Map([['thb:best-world', JSON.stringify({ years: 3, seed: '1' })]])
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => kept.get(key) ?? null,
      setItem: (key: string, value: string) => kept.set(key, value),
    })
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    const goal = { id: 'reach_iron_age', title: 'Reach the Iron Age', progress: 0, target: 1, done: false }
    const world = { ...silentWorld(0, 2), goals: [{ ...goal, best: 2, best_target: 3 }] }
    const again = vi.fn()
    act(() =>
      root?.render(
        <WorldSilent world={world} onSeed={() => {}} onNewWorld={null} onSameWorld={again} seed="2" />,
      ),
    )
    await vi.waitFor(() => expect(document.querySelector('.world-silent')).not.toBeNull())
    const text = document.querySelector('.world-silent')!.textContent!
    expect(text).toContain('5 years · a new recordyour longest before this3 years')
    expect(text).toContain('Reach the Iron Age2 of 3')
    expect(JSON.parse(kept.get('thb:best-world')!)).toEqual({ years: 5, seed: '2' })
    const retry = [...document.querySelectorAll('button')].find(
      (b) => b.textContent === 'try this land again',
    )!
    act(() => retry.click())
    expect(again).toHaveBeenCalled()
  })
})
