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

const EMPTY_BRANCHES: Record<string, string> = {}
let dressEras: Record<string, string> = EMPTY_ERAS
let dressBranches: Record<string, string> = EMPTY_BRANCHES
let dress: Record<string, string> = EMPTY_ERAS

export function lineageDress(
  world: Pick<WorldState, 'lineage_eras' | 'lineage_branches'>,
): Record<string, string> {
  const eras = normalizeLineageEras(world.lineage_eras)
  const branches = world.lineage_branches ?? EMPTY_BRANCHES
  if (eras === dressEras && branches === dressBranches) return dress
  dressEras = eras
  dressBranches = branches
  dress = eras
  for (const lineage in branches) {
    if (!branches[lineage] || !Object.hasOwn(eras, lineage)) continue
    if (dress === eras) dress = { ...eras }
    dress[lineage] = branches[lineage]
  }
  return dress
}
