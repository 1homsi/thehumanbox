import { expect, it } from 'vitest'
import { worldEra } from './world-era'
import type { WorldState } from './types'

function display(rows: object[]) {
  return worldEra({ current_era: 'space', lineage_era_progress: rows } as WorldState)
}

it('reports the lower population median in three recorded first-Space frames', () => {
  for (const [expected, counts] of [
    [
      'atomic',
      { information: 122, atomic: 110, space: 56, industrial: 22, classical: 8, renaissance: 5, medieval: 5 },
    ],
    ['atomic', { atomic: 119, information: 96, modern: 60, space: 52, industrial: 7 }],
    ['modern', { modern: 182, industrial: 56, information: 37, space: 30, iron: 13, renaissance: 7 }],
  ] as const) {
    expect(display(Object.entries(counts).map(([era_name, pop]) => ({ era_name, pop })))).toBe(expected)
  }
})

it('orders intermediate stages without explicit ranks', () => {
  expect(
    display([
      { era_name: 'space', historical_era: 'Orbital Surveys', pop: 50 },
      { era_name: 'space', historical_era: 'Relay Stations', pop: 50 },
    ]),
  ).toBe('Relay Stations')
})

it('shows the era supported during repairs and ignores extinct tribes', () => {
  expect(
    display([
      { era_name: 'space', pop: 0 },
      { era_name: 'atomic', supported_era: 'industrial', historical_era: 'Deep Sky', era_rank: 28, pop: 50 },
      { era_name: 'modern', pop: 50, era_rank: 32 },
    ]),
  ).toBe('industrial')
  expect(
    display([
      { era_name: 'industrial', historical_era: 'Motor', era_rank: 30, pop: 60 },
      { era_name: 'space', pop: 40, era_rank: 44 },
    ]),
  ).toBe('Motor')
})
