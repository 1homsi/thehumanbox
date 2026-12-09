import type { Art } from '../art.ts'
import type { Look } from './kit.ts'
import { branchOf, lookStep } from '../../../model/era-branches.ts'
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

export function home(look: Look): Art {
  return (homeBranch(look) ?? ERA_HOMES[homeEra(look)])(look)
}
