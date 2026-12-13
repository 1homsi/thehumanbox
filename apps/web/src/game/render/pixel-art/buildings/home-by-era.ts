import type { Art } from '../art.ts'
import { INK, ROOF } from '../palette.ts'
import type { Look } from './kit.ts'
import { historicalHome } from './historical-homes.ts'
import { branchOf, lookStep, historicalLook } from '../../../model/era-branches.ts'
import { ERA_ORDER, TIER_FIRST_ERA } from '../../../model/era-tier.ts'
import { HOME_KIND_TIER } from './homes.ts'
import { EARLY_ERA_HOMES } from './homes-eras-early.ts'
import { NEAR_ERA_HOMES } from './homes-eras-near.ts'
import { COSMIC_ERA_HOMES } from './homes-eras-cosmic.ts'
import { MYTHIC_ERA_HOMES } from './homes-eras-mythic.ts'
import { BRANCH_HOMES } from './homes-branches.ts'

export type EraHome = (look: Look) => Art
export type EraHomes = Record<number, EraHome>

export const ERA_HOMES: EraHomes = {
  ...EARLY_ERA_HOMES,
  ...NEAR_ERA_HOMES,
  ...COSMIC_ERA_HOMES,
  ...MYTHIC_ERA_HOMES,
}

export const HOME_KIND_ERA: Record<string, number> = Object.fromEntries(
  Object.entries(HOME_KIND_TIER).map(([kind, tier]) => [kind, TIER_FIRST_ERA[tier] ?? 0]),
)

export function homeEra(look: Look): number {
  const asked = lookStep(look.era ?? TIER_FIRST_ERA[look.tier] ?? 0)
  const era = Math.max(HOME_KIND_ERA[look.kind] ?? 0, asked)
  return Math.min(ERA_ORDER.length - 1, Math.max(0, era))
}

export function homeBranch(look: Look): EraHome | undefined {
  const branch = look.era === undefined ? undefined : branchOf(look.era)
  return branch && branch.step === homeEra(look) ? BRANCH_HOMES[branch.name] : undefined
}

function sameArt(a: Art, b: Art): boolean {
  return a.w === b.w && a.h === b.h && a.px.every((c, i) => c === b.px[i])
}

function capInTribeColour(a: Art, roof: NonNullable<Look['roof']>): Art {
  const ramp = ROOF[roof]
  let rows = 0
  for (let y = 0; y < a.h && rows < 2; y++) {
    let painted = false
    for (let x = 0; x < a.w; x++) {
      const c = a.get(x, y)
      if (c === 0 || c === INK) continue
      a.set(x, y, ramp[rows + 1])
      painted = true
    }
    if (painted) rows++
  }
  return a
}

export function home(look: Look): Art {
  const history = historicalLook(look.era ?? -1)
  if (history && history.step === homeEra(look))
    return historicalHome(ERA_HOMES[history.step](look), history, look.variant, look.night)
  const branch = homeBranch(look)
  if (!branch) return ERA_HOMES[homeEra(look)](look)
  const art = branch(look)
  if (!look.roof || !sameArt(art, branch({ ...look, roof: undefined }))) return art
  return capInTribeColour(art, look.roof)
}
