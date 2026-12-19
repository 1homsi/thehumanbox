import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { expect, it } from 'vitest'
import { historicalLook, lookOfName } from '../game/model/era-branches'
import { eraRank } from '../game/model/era-tier'
import { lineageDress, lineageLife } from './lineageEras'
import { worldEra } from './world-era'
import type { WorldState } from './types'

it('keeps every long age in order across the population label, clothing and homes', () => {
  const catalog = fileURLToPath(new URL('../../../../scripts/long-ages.txt', import.meta.url))
  const rows = readFileSync(catalog, 'utf8').trim().split('\n')
  let slot = 451
  for (const row of rows) {
    const [base, ...names] = row.split('|')
    const era = base.toLowerCase()
    for (const [index, name] of names.entries()) {
      const world = {
        lineage_eras: { oak: era },
        lineage_era_progress: [{ lineage_id: 'oak', era_name: era, historical_era: name, pop: 12 }],
      } as unknown as WorldState
      expect(worldEra(world)).toBe(name)
      expect(lineageLife(world).oak).toBe(name)
      expect(lookOfName(lineageDress(world).oak)).toBe(slot)
      expect(historicalLook(slot)?.name).toBe(name)
      expect(eraRank(name)).toBe(eraRank(era) + index + 1)
      slot++
    }
  }
  expect(slot).toBe(551)
})
