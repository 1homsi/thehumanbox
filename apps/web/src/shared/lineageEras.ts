import type { WorldState } from './types'

const ARRAY_CACHE = new WeakMap<object, Record<string, string>>()
const EMPTY_ERAS: Record<string, string> = {}

export function normalizeLineageEras(raw: WorldState['lineage_eras']): Record<string, string> {
  if (!raw) return EMPTY_ERAS
  if (Array.isArray(raw)) {
    const cached = ARRAY_CACHE.get(raw)
    if (cached) return cached
    const out: Record<string, string> = {}
    for (const entry of raw) {
      if (entry && typeof entry === 'object' && typeof entry.lineage_id === 'string') {
        out[entry.lineage_id] = String(entry.era_name ?? 'pre-stone')
      }
    }
    ARRAY_CACHE.set(raw, out)
    return out
  }
  return raw
}

let erasForLife: Record<string, string> | undefined
let lifeProgress: WorldState['lineage_era_progress']
let life: Record<string, string>
export function lineageLife(world: Pick<WorldState, 'lineage_eras' | 'lineage_era_progress'>) {
  const eras = normalizeLineageEras(world.lineage_eras)
  if (eras === erasForLife && lifeProgress === world.lineage_era_progress) return life
  erasForLife = eras
  lifeProgress = world.lineage_era_progress
  life = eras
  for (const row of lifeProgress ?? []) {
    if (eras[row.lineage_id] !== row.era_name) continue
    const key =
      row.supported_era && row.supported_era !== row.era_name ? row.supported_era : row.historical_era
    if (!key) continue
    if (life === eras) life = { ...eras }
    life[row.lineage_id] = key
  }
  return life
}
const EMPTY_BRANCHES: Record<string, string> = {}
let dressEras: Record<string, string> = EMPTY_ERAS
let dressBranches: Record<string, string> = EMPTY_BRANCHES
let dress: Record<string, string> = EMPTY_ERAS

export function lineageDress(
  world: Pick<WorldState, 'lineage_eras' | 'lineage_branches' | 'lineage_era_progress'>,
): Record<string, string> {
  const eras = lineageLife(world)
  const branches = world.lineage_branches ?? EMPTY_BRANCHES
  if (eras === dressEras && branches === dressBranches) return dress
  dressEras = eras
  dressBranches = branches
  dress = eras
  for (const lineage in branches) {
    if (
      eras[lineage] !== normalizeLineageEras(world.lineage_eras)[lineage] ||
      !branches[lineage] ||
      !Object.hasOwn(eras, lineage)
    )
      continue
    if (dress === eras) dress = { ...eras }
    dress[lineage] = branches[lineage]
  }
  return dress
}
