import { describe, expect, it } from 'vitest'
import { loadLocale } from '../../i18n'
import type { WorldState } from '../../shared/types'
import { everLived, livingCount, worldEpitaph } from './world-end'

const world = (over: Partial<WorldState>): WorldState =>
  ({ tick: 5000, organisms: [], pop_history: [], ...over }) as unknown as WorldState

describe('world end', () => {
  it('counts the living and only mourns a world that had people', () => {
    expect(livingCount(world({ organisms: [{ alive: true }, { alive: false }] as never }))).toBe(1)
    expect(everLived(world({}))).toBe(false)
    expect(
      everLived(
        world({
          pop_history: [
            [100, 0],
            [200, 12],
          ],
        }),
      ),
    ).toBe(true)
  })

  it('sums up what the world achieved', () => {
    const e = worldEpitaph(
      world({
        // The calendar has run on over the empty land; it does not count.
        cosmos: { year: 9 } as never,
        pop_history: [
          [72_100, 40],
          [72_200, 212],
          [72_300, 0],
        ],
        lineage_names: { a: 'Ashari', b: 'Bel' },
        lineage_eras: [
          { lineage_id: 'a', era_name: 'stone' },
          { lineage_id: 'b', era_name: 'medieval' },
        ],
        faith: { by_lineage: {}, answered: 4, forsaken: 2, blessed: [], despairing: [] },
      }),
    )
    expect(e).toEqual({ years: 7, peak: 212, tribes: 2, era: 'medieval', answered: 4, forsaken: 2 })
  })

  it('keeps the age the world reached after the era pass has dropped the dead tribes', () => {
    expect(worldEpitaph(world({ lineage_eras: [], current_era: 'pre_stone' })).era).toBe('pre stone')
    expect(worldEpitaph(world({ lineage_eras: [], current_era: 'genesis' })).era).toBeNull()
  })

  it('names the furthest age in the active language', async () => {
    await loadLocale('de')
    try {
      expect(worldEpitaph(world({ lineage_eras: [{ lineage_id: 'a', era_name: 'iron' }] })).era).toBe('Eisen')
    } finally {
      await loadLocale('en')
    }
  })
})
