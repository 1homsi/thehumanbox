import type { Art } from '../art.ts'
import type { Look } from './kit.ts'
import { ERA_INDEX_TIER, ERA_ORDER, TIER_FIRST_ERA } from '../../../model/era-tier.ts'
import {
  HOME_KIND_TIER,
  apartments,
  big,
  bungalow,
  capsuleTower,
  columnHouse,
  cubeHouse,
  domeHabitat,
  ecoHome,
  ecoTower,
  glassTower,
  grand,
  grandVilla,
  hoverHome,
  logHouse,
  manor,
  mansard,
  mansion,
  modernVilla,
  mudBrickHouse,
  podHome,
  porchHouse,
  rowhouse,
  shellHome,
  spireHab,
  stackHome,
  steppedGable,
  stoneCottage,
  stoneHouse,
  tenement,
  thatchCottage,
  timberCottage,
  timberGable,
  townhouse,
  villa,
  whiteHouse,
} from './homes.ts'
import { earlyHome } from './homes-early.ts'
import { EARLY_ERA_HOMES } from './homes-eras-early.ts'
import { NEAR_ERA_HOMES } from './homes-eras-near.ts'
import { COSMIC_ERA_HOMES } from './homes-eras-cosmic.ts'
import { MYTHIC_ERA_HOMES } from './homes-eras-mythic.ts'

export type EraHome = (look: Look) => Art
export type EraHomes = Record<number, EraHome>

const LAND_BOUND = new Set(['adobe', 'snow', 'stilt'])

function tierHome(tier: number, look: Look): Art {
  const form = look.variant
  if (tier === 0) return earlyHome(look)
  if (tier === 1 && look.land && (LAND_BOUND.has(look.land) || form % 2 === 0)) return earlyHome(look)
  switch (tier) {
    case 1:
      return [thatchCottage, logHouse, stoneCottage][form % 3](look)
    case 2:
      return [big(look) ? columnHouse : whiteHouse, mudBrickHouse, villa][form % 3](look)
    case 3:
      return grand(look) ? manor(look) : [timberCottage, timberGable, stoneHouse][form % 3](look)
    case 4:
      return grand(look) ? grandVilla(look) : [townhouse, steppedGable, mansard][form % 3](look)
    case 5:
      return grand(look) && look.kind === 'Manor'
        ? mansion(look)
        : [rowhouse, porchHouse, tenement][form % 3](look)
    case 6:
      return look.kind === 'Apartment' || look.kind === 'Skyscraper'
        ? apartments(look)
        : [apartments, grand(look) ? modernVilla : bungalow, cubeHouse][form % 3](look)
    case 7:
      return look.kind === 'Hut' || look.kind === 'House'
        ? [podHome, ecoHome, stackHome][form % 3](look)
        : [glassTower, ecoTower, capsuleTower][form % 3](look)
    default:
      return look.kind === 'Apartment' || look.kind === 'Skyscraper' || look.kind === 'TownHouse'
        ? [spireHab, domeHabitat, spireHab, shellHome][form % 4](look)
        : [shellHome, domeHabitat, shellHome, hoverHome][form % 4](look)
  }
}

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
  const asked = look.era ?? TIER_FIRST_ERA[look.tier] ?? 0
  const era = Math.max(HOME_KIND_ERA[look.kind] ?? 0, asked)
  return Math.min(ERA_ORDER.length - 1, Math.max(0, era))
}

export function home(look: Look): Art {
  const era = homeEra(look)
  const own = ERA_HOMES[era]
  return own ? own(look) : tierHome(ERA_INDEX_TIER[era] ?? 0, look)
}
