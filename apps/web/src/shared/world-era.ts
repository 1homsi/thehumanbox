import { eraIndex } from '../game/model/era-tier'
import type { WorldState } from './types'

type Progress = NonNullable<WorldState['lineage_era_progress']>[number]

export function supportedEra(row: Progress) {
  if (row.supported_era && row.supported_era !== row.era_name) return row.supported_era
  return row.historical_era ?? row.era_name
}

// Use the lower population median across complete tribe counts, independent of the camera.
// A technical leader can still unlock its own sprites without setting the whole map's label.
export function worldEra(world: Pick<WorldState, 'current_era' | 'lineage_era_progress'> | null) {
  const rows = world?.lineage_era_progress
  if (!rows?.length) return world?.current_era
  const rank = (row: Progress) => row.era_rank ?? 5 * eraIndex(row.era_name)
  const population = (r: Progress) => r.lineage_population ?? r.pop
  const sorted = rows.filter((r) => population(r) > 0).sort((a, b) => rank(a) - rank(b))
  let remaining = sorted.reduce((total, row) => total + population(row), 0)
  for (const row of sorted) {
    remaining -= 2 * population(row)
    if (remaining <= 0) return supportedEra(row)
  }
  return undefined
}
