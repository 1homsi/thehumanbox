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
  return ERA_TIERS[era.toLowerCase().replace(/[-\s]/g, '_')] ?? 8
}

export const ERA_ORDER = [
  'pre_stone',
  'stone',
  'bronze',
  'iron',
  'classical',
  'medieval',
  'renaissance',
  'industrial',
  'modern',
  'information',
  'atomic',
  'space',
  'digital',
  'quantum',
  'solar',
  'fusion',
  'genetic',
  'orbital',
  'lunar',
  'martian',
  'cyber',
  'neural',
  'posthuman',
  'interstellar',
  'singularity',
  'galactic',
  'dyson',
  'kardashev_2',
  'kardashev_3',
  'stellar',
  'nebular',
  'universal',
  'multiverse',
  'transcendent',
  'eldritch',
  'voidborn',
  'chronal',
  'akashic',
  'entropic',
  'oneiric',
  'mythic',
  'demiurge',
  'pantheon',
  'omega',
  'rebirth',
  'bloom',
  'confluence',
  'starweave',
] as const

const ERA_INDEX: Record<string, number> = Object.fromEntries(ERA_ORDER.map((name, i) => [name, i]))

const normalEra = (era: string) => era.toLowerCase().replace(/[-\s]/g, '_')

export function eraIndex(era: string | undefined | null): number {
  if (!era) return 0
  return ERA_INDEX[normalEra(era)] ?? ERA_ORDER.length - 1
}

export const ERA_INDEX_TIER: readonly number[] = ERA_ORDER.map((name) => eraTier(name))

export const TIER_FIRST_ERA: readonly number[] = [0, 1, 2, 3, 4, 5, 6, 7, 8].map((tier) =>
  ERA_INDEX_TIER.indexOf(tier),
)
