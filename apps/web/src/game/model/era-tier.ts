import { ERA_ORDER, baseIndex, normalEra } from './era-order.ts'
import { historicalStyle } from './historical-styles.ts'

export { ERA_ORDER }

/**
 * Architectural tiers, from the owning tribe's era. Homes are drawn in their
 * tribe's current style, so a town visibly modernises as it advances: huts
 * become cottages, stone houses, timber, brick, apartments, glass towers.
 */
export const ERA_TIERS: Record<string, number> = {
  pre_stone: 0,
  stone: 0,
  bronze: 1,
  iron: 1,
  classical: 2,
  medieval: 3,
  renaissance: 4,
  industrial: 5,
  modern: 6,
  information: 6,
  atomic: 6,
  space: 7,
  digital: 7,
  quantum: 7,
  solar: 7,
}
/** Tier for an era name; eras past Solar are all the far future. */
export function eraTier(era: string | undefined | null): number {
  if (!era) return 0
  return ERA_TIERS[historicalStyle(era)?.base ?? normalEra(era)] ?? 8
}

export function eraIndex(era: string | undefined | null): number {
  return historicalStyle(era)?.step ?? baseIndex(era)
}

// Match the simulation's eight ranks per base era, including the base itself.
export function eraRank(era: string | undefined | null): number {
  const style = historicalStyle(era)
  return style ? 8 * style.step + style.progress : 8 * baseIndex(era)
}

export const ERA_INDEX_TIER: readonly number[] = ERA_ORDER.map((name) => eraTier(name))

export const TIER_FIRST_ERA: readonly number[] = [0, 1, 2, 3, 4, 5, 6, 7, 8].map((tier) =>
  ERA_INDEX_TIER.indexOf(tier),
)
