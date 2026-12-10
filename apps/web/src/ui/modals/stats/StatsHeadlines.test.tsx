// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../../shared/types'
import { StatsHeadlines } from './StatsHeadlines'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

function worldWith(statuses: string[]): WorldState {
  return {
    tick: 0,
    pop_history: [],
    tribe_losses: {},
    organisms: [],
    history: { births_by_year: [], deaths_by_year: [] },
    battles: [],
    tribal_relations: statuses.map((status, i) => ({ a: `t${i}`, b: `u${i}`, status })),
  } as unknown as WorldState
}

function meaning(world: WorldState): string {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(<StatsHeadlines world={world} />))
  const texts = [...document.querySelectorAll('.stats-headline-meaning')].map((p) => p.textContent ?? '')
  return texts[texts.length - 1]
}

describe('StatsHeadlines ties card', () => {
  it('counts one friendship and one rivalry in the singular', () => {
    expect(meaning(worldWith(['ally']))).toBe('Mostly at peace: 1 friendship, 0 rivalries.')
    expect(meaning(worldWith(['rivals', 'rivals', 'ally']))).toBe('Tense: 2 rivalries against 1 friendship.')
  })
})
