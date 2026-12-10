import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { TutorialGuide } from './TutorialGuide'

vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))
vi.mock('../../state/tutorial', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../state/tutorial')>()
  const state = { step: 1, begin: vi.fn(), noteTool: vi.fn(), leave: vi.fn() }
  const useTutorial = Object.assign(<T,>(select: (s: typeof state) => T) => select(state), {
    getState: () => state,
  })
  return { ...actual, useTutorial }
})

const world = {
  tick: 0,
  lineage_names: { a: 'Ash' },
  organisms: [
    { id: '1', lineage_id: 'a', alive: true, x: 313, y: 163, energy: 0.5, hydration: 0.5, health: 1 },
    { id: '2', lineage_id: 'a', alive: true, x: 314, y: 163, energy: 0.5, hydration: 0.5, health: 1 },
  ],
  settlements: [],
} as unknown as WorldState

function buttons(armedToolId: string | null): string[] {
  const html = renderToStaticMarkup(
    <TutorialGuide world={world} armedToolId={armedToolId} onPickTool={() => undefined} />,
  )
  return [...html.matchAll(/<button[^>]*>/g)].map((m) => m[0])
}

describe('TutorialGuide', () => {
  it('offers the step power before Skip tutorial', () => {
    const shown = buttons(null)
    expect(shown).toHaveLength(2)
    expect(shown[0]).toContain('tutorial-action')
    expect(shown[0]).not.toContain('disabled')
    expect(shown[1]).toContain('tutorial-skip')
  })

  it('keeps Skip tutorial where it was once the power is held, so a second click cannot land on it', () => {
    const held = buttons('gift_food')
    expect(held).toHaveLength(2)
    expect(held[0]).toContain('tutorial-action')
    expect(held[0]).toContain('disabled')
    expect(held[0]).toContain('aria-pressed="true"')
    expect(held[1]).toContain('tutorial-skip')
  })
})
