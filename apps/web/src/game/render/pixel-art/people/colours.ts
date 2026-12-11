import { INK, ROCK, SAND, SNOW, hex } from '../../art-palette.ts'

export type Tones = readonly [string, string, string]
export type Pair = readonly [string, string]

export interface Dye {
  cloth: Tones
  legs: Pair
  accent: string
}

export const SKIN: readonly Tones[] = [
  ['#d5a477', '#b77d56', '#81513b'],
  ['#a97752', '#825538', '#593b2c'],
  ['#edc6a0', '#d4a078', '#a27050'],
  ['#c48b60', '#9e6745', '#704732'],
  ['#916344', '#70492f', '#503528'],
  ['#e0b38b', '#bd8c65', '#8d6044'],
]
export const HAIR: readonly Pair[] = [
  ['#7a5438', '#553a28'],
  ['#55463d', '#2f2620'],
  ['#c06a3e', '#934a2b'],
  ['#a87444', '#7a5232'],
  ['#4b3a30', '#2d231d'],
  ['#e2c47c', '#bf9b55'],
]
export const GREY_HAIR: readonly Pair[] = [
  ['#e4e1d6', '#b5b1a5'],
  ['#cfc9bb', '#9c968b'],
]
export const ACCENT = {
  rust: '#d55335',
  teal: '#248b86',
  ochre: '#efb846',
  indigo: '#465795',
  plum: '#994577',
  moss: '#64883e',
  cream: '#f3e8cb',
} as const
export const DYES: readonly Dye[] = [
  { cloth: ['#efe3c3', '#d9c79d', '#ac9872'], legs: ['#8a6f55', '#69523e'], accent: ACCENT.rust },
  { cloth: ['#f2ac78', '#d67146', '#903e32'], legs: ['#7e8aa5', '#5d6884'], accent: ACCENT.cream },
  { cloth: ['#a4d9bf', '#61ae96', '#396f69'], legs: ['#9a8d76', '#766a56'], accent: ACCENT.ochre },
  { cloth: ['#ffe19a', '#e5aa4a', '#9d7b40'], legs: ['#6f7f9b', '#53607a'], accent: ACCENT.indigo },
  { cloth: ['#e8acc3', '#b76f96', '#7e5a6e'], legs: ['#8c826f', '#6b6252'], accent: ACCENT.moss },
  { cloth: ['#aacfe6', '#709bca', '#627495'], legs: ['#8f7458', '#6c553f'], accent: ACCENT.rust },
]
export const HIDES: readonly Tones[] = [
  ['#dcd6c8', '#b5ad9d', '#867e70'],
  ['#efe2c4', '#d6c39c', '#a8956f'],
  ['#cf805a', '#ab623f', '#7c472d'],
  ['#bcab90', '#998a72', '#706452'],
  ['#ece8dc', '#c6c0b1', '#948d80'],
  ['#a87e5a', '#86633f', '#5f462d'],
]
export const HIDE_ACCENT = [
  ACCENT.teal,
  ACCENT.ochre,
  ACCENT.rust,
  ACCENT.indigo,
  ACCENT.cream,
  ACCENT.plum,
] as const
export const SUIT_ACCENT = [
  ACCENT.rust,
  ACCENT.teal,
  ACCENT.ochre,
  ACCENT.indigo,
  ACCENT.plum,
  ACCENT.moss,
] as const
export const NEON = ['#4fe3d6', '#f05cc0', '#b5e04a', '#f59a3c', '#a98bf5', '#f6e04a'] as const

export const FUR = '#f1e7cf'
export const SUIT: Tones = [hex(SNOW.lit), '#d6d9cf', hex(SNOW.shade)]
export const CREAM_SUIT: Tones = ['#f4ecd6', '#ddd2b4', '#b5aa8c']
export const GLASS = '#d9eee9'
export const GLOW = '#fff3b0'
export const EMBER = '#f08a3c'
export const PINK = '#f39ac0'
export const PANEL: Pair = ['#5f82c4', '#3f5f9e']
export const INK_HEX = hex(INK)
export const SHOE = hex(ROCK.deep)
export const SHIRT = hex(SNOW.lit)
export const SANDAL = hex(SAND.dune)
export const CAP_GREY: Pair = [hex(ROCK.mid), hex(ROCK.shade)]
export const STICK = '#6e4c30'

export const GOLD: Tones = ['#f2d16b', '#efb846', '#a87428']
export const BRONZE: Tones = ['#e0a868', '#bd7f42', '#8a5a2c']
export const LINEN: Tones = ['#f6efdc', '#e2d6b8', '#b9ab8a']
export const STEEL: Tones = ['#dfe5e8', '#b4bfc6', '#85919a']
export const LEATHER: Tones = ['#b98a5e', '#96693f', '#6c4a2c']
export const LEAF: Tones = ['#a9d27a', '#7fb04f', '#577f34']
export const LILAC: Tones = ['#e1d3f0', '#c2aede', '#9483b4']
export const MOON: Tones = ['#eceae4', '#c9c6bd', '#99968d']
export const PLASMA: Tones = ['#e4f3fb', '#bcdcee', '#8eb3ca']
export const STATION: Tones = ['#d5e0ea', '#adbccb', '#8293a5']
export const TECH: Tones = ['#e6e9ee', '#c3c9d2', '#959daa']
export const FOIL: Tones = ['#f6dc7a', '#ddb24a', '#ac8230']
export const VOID: Tones = ['#9a90cf', '#7469ad', '#51497f']
export const PARCHMENT: Tones = ['#f7edd0', '#e6d7ae', '#bdae84']
export const ASH: Tones = ['#d8d4cc', '#b3aea5', '#87827a']
export const PAPER: Tones = ['#f3f5ee', '#dfe3d6', '#b4baa9']
export const PURE: Tones = ['#ffffff', '#eef0f4', '#cfd4dc']
export const RADIANT: Tones = ['#fffdf0', '#f6ecc8', '#dccf9c']
export const OMEGA: Tones = ['#f1f1f1', '#cfcfd2', '#9a9aa0']
export const FIRE = ['#fff0a8', '#fbd05a', '#f5a23c', '#e56f34', '#c8463a'] as const
export const GALAXY = ['#f4f8ff', '#cfe0fa', '#9fbff0', '#7397dd', '#5672c0'] as const
export const CLOUD = ['#f4b8d8', '#b9a1e0', '#8fd0c9', '#f5d0b0'] as const
export const PASTEL: readonly Tones[] = [
  ['#bfe9e4', '#8fd0c9', '#62a39d'],
  ['#d9c8f2', '#b9a1e0', '#8c76b5'],
  ['#f8dcc4', '#f0bd98', '#c4906c'],
  ['#cdeec2', '#a3d594', '#77a86a'],
  ['#c6def7', '#9cc0ec', '#6f93c2'],
  ['#f7cfe0', '#eca6c4', '#bd7a98'],
]
export const GROWN: readonly Tones[] = [
  LEAF,
  ['#c2d6a0', '#9bb478', '#6f8752'],
  ['#f4b7a0', '#e08f74', '#b0664f'],
  ['#e6e69a', '#c6c66c', '#96964a'],
  ['#a6dcd0', '#79bcae', '#538f83'],
  ['#dcb0e0', '#bb88c2', '#8c6093'],
]
export const STREET: readonly Tones[] = [
  ['#b9a6dc', '#9382c0', '#6b5d94'],
  ['#f0a8d2', '#dd7fb6', '#a85a88'],
  ['#9cc6f4', '#74a4e0', '#5079b0'],
  ['#c8e68a', '#a4c85e', '#789840'],
  ['#f6bc86', '#e69a58', '#b3733a'],
  ['#96dcd2', '#68bcb0', '#458c82'],
]

const channels = (color: string) => [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16))
const toHex = (c: number[]) => '#' + c.map((v) => Math.round(v).toString(16).padStart(2, '0')).join('')

export function mix(a: string, b: string, t: number): string {
  const ca = channels(a)
  const cb = channels(b)
  return toHex(ca.map((v, i) => v + (cb[i] - v) * t))
}

export function deepen(color: string): string {
  return toHex(channels(color).map((v, i) => v + (INK[i] - v) / 3))
}

export function tint(tones: Tones, toward: string | Tones, t: number): Tones {
  const to = typeof toward === 'string' ? [toward, toward, toward] : toward
  return [mix(tones[0], to[0], t), mix(tones[1], to[1], t), mix(tones[2], to[2], t)]
}
