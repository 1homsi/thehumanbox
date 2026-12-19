// Base sprite slots are append-only, independent of intermediate eras.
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

export const normalEra = (era: string) => era.toLowerCase().replace(/[-\s]/g, '_')

export function baseIndex(era: string | undefined | null): number {
  if (!era) return 0
  return ERA_INDEX[normalEra(era)] ?? ERA_ORDER.length - 1
}
