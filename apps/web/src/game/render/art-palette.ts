/**
 * The map's shared palette and light direction. `docs/ART_DIRECTION.md` explains the rules; this module holds
 * the values. Colours are `[r, g, b]` so painters can mix and shade them without parsing strings.
 */
export type Rgb = readonly [number, number, number]

/** Warm dark ink for the outer outline of sprites. Never pure black. */
export const INK: Rgb = [43, 33, 23]

/** Cast shadows: one flat translucent tone, falling to the bottom-right. */
export const SHADOW = { rgb: [28, 20, 12] as Rgb, alpha: 0.32 } as const

/** Sea depth bands, deepest first. Past the edge of the world the sea stays `abyss`. */
export const OCEAN = {
  abyss: [19, 43, 64],
  deep: [24, 59, 85],
  open: [28, 83, 105],
  shelf: [36, 113, 127],
  shallows: [66, 151, 144],
  /** The thin light line where water meets the shore. */
  surf: [207, 231, 197],
} as const satisfies Record<string, Rgb>

/** Rivers and lakes: calmer and greener than the open sea. */
export const FRESH_WATER = {
  deep: [40, 92, 105],
  mid: [49, 118, 125],
  edge: [104, 164, 144],
} as const satisfies Record<string, Rgb>

export const GRASS = {
  lush: [88, 124, 67],
  base: [116, 145, 78],
  light: [148, 169, 91],
  dry: [156, 148, 85],
} as const satisfies Record<string, Rgb>

export const FOREST = {
  dark: [43, 76, 55],
  mid: [65, 105, 63],
  light: [108, 143, 69],
} as const satisfies Record<string, Rgb>

export const SAND = {
  light: [205, 181, 136],
  wet: [169, 148, 112],
  desert: [199, 164, 104],
  dune: [168, 133, 78],
} as const satisfies Record<string, Rgb>

export const BIOME_TONES = {
  savanna: [179, 156, 92],
  tundra: [155, 164, 140],
  wetland: [95, 110, 72],
  badlands: [168, 97, 62],
  volcanic: [74, 63, 58],
} as const satisfies Record<string, Rgb>

/** Stone, from the face turned to the light down to the deepest shade. */
export const ROCK = {
  lit: [176, 164, 139],
  mid: [133, 123, 105],
  shade: [90, 81, 71],
  deep: [60, 53, 46],
} as const satisfies Record<string, Rgb>

export const SNOW = {
  lit: [236, 238, 228],
  shade: [183, 193, 192],
} as const satisfies Record<string, Rgb>

/** `#rrggbb` for a palette colour, for the places that take a CSS colour. */
export function hex([r, g, b]: Rgb): string {
  return '#' + [r, g, b].map((c) => c.toString(16).padStart(2, '0')).join('')
}
