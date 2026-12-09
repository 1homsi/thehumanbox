import { BRONZE, FUR, GOLD, LEATHER, NEON, STEEL, deepen } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const wrap = (v: number, n: number) => ((v % n) + n) % n
const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const DAY: Tones = ['#f4f4f0', '#dcdcd6', '#b8b8b2']
const NIGHT: Tones = ['#2e2e34', '#202026', '#141418']
const SCALE_GOLD = '#d8aa3a'

const PLAIN: Tones = ['#fefefc', '#efeeea', '#d6d5d0']

const LAYERS: readonly Tones[] = [
  ['#9c9a96', '#85837f', '#6a6864'],
  ['#7e7c78', '#6a6864', '#54524e'],
  ['#b4b2ac', '#9c9a94', '#7e7c76'],
]
const TRINKETS = ['#d06a3a', '#4ab0c8', '#e0c040', '#c04a8a', '#6ab04a', '#f0f0e0'] as const

const FINERY = [
  FUR,
  GOLD[0],
  '#b4382f',
  NEON[0],
  '#7a3f8e',
  '#3a6ab0',
  NEON[1],
  BRONZE[1],
  '#2f8a5a',
] as const

const SACK: Tones = ['#a48e66', '#8a7652', '#6a5a3e']
const BOARD: Pair = ['#e2cc98', '#c4ac78']
const WARN = '#b8322e'

const finalJudgment: Make = (w) => {
  const blind = w.appearance % 2 === 0 ? NIGHT[2] : DAY[0]
  const hem = w.female && !w.small ? 3 : 0
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (x === 0 && r === 1) return SCALE_GOLD
      if (waist) return x === 0 ? SCALE_GOLD : x < 0 ? NIGHT[1] : DAY[1]
      if (x === 0) return r % 2 ? DAY[2] : NIGHT[0]
      return x < 0 ? DAY[x === -2 ? 0 : 1] : NIGHT[x === 2 ? 2 : 1]
    },
    arm: (side) => (side < 0 ? DAY[1] : NIGHT[1]),
    hem,
    skirt: (x, r) => (r === last ? SCALE_GOLD : x <= 0 ? DAY[1] : NIGHT[1]),
    leg: (x) => (x < 0 ? DAY[2] : NIGHT[0]),
    shoe: w.appearance % 2 ? NIGHT[2] : DAY[2],
    head: { kind: 'visor', c: blind },
    stick: SCALE_GOLD,
    wrap: ['#f4f4f1', '#141419'],
  }
}

const quietEnd: Make = (w) => {
  const clasp = w.rows - 2
  const at = w.appearance % 2 === 0 ? 0 : -1
  const hem = w.small ? 1 : w.female ? 3 : 2
  return {
    chest: (x, r, waist) => {
      if (r === clasp && (x === at || x === at + 1)) return x === at ? w.skin[0] : w.skin[1]
      if (waist) return PLAIN[2]
      return x < 0 ? PLAIN[0] : x === 0 ? PLAIN[1] : PLAIN[2]
    },
    arm: (side) => (side < 0 ? PLAIN[1] : PLAIN[2]),
    hand: (side) => (side < 0 ? PLAIN[1] : PLAIN[2]),
    hem,
    skirt: (x) => (x < 0 ? PLAIN[0] : x > 0 ? PLAIN[2] : PLAIN[1]),
    leg: () => PLAIN[2],
    shoe: PLAIN[2],
    head: w.appearance % 3 === 0 ? { kind: 'hood', c: [PLAIN[0], PLAIN[2]] } : undefined,
    stick: PLAIN[2],
    wrap: ['#fdfdfb', '#e2e1dc'],
  }
}

const lastSurvivors: Make = (w) => {
  const trinket = TRINKETS[w.appearance]
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  const spot = wrap(w.appearance * 2, 5) - 2
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === spot) return trinket
      if (waist) return LAYERS[1][2]
      const layer = LAYERS[wrap(r, 3)]
      return x < 0 ? layer[0] : x === 0 ? layer[1] : layer[2]
    },
    arm: (side, r) => LAYERS[wrap(r + 1, 3)][side < 0 ? 1 : 2],
    hand: (side) => (side > 0 && w.appearance % 2 === 1 && !w.small ? trinket : undefined),
    hem,
    skirt: (x, r) => (r === last ? LAYERS[1][2] : LAYERS[wrap(r + 2, 3)][x < 0 ? 0 : 1]),
    leg: (x, r) => LAYERS[wrap(r, 2)][x < 0 ? 1 : 2],
    shoe: '#3e3c38',
    head:
      w.appearance % 3 === 0
        ? { kind: 'hood', c: [LAYERS[2][1], LAYERS[1][2]] }
        : w.appearance % 3 === 1
          ? { kind: 'cap', c: [LAYERS[0][0], LAYERS[0][2]] }
          : undefined,
    stick: '#5a4a38',
    wrap: ['#8c8a87', '#d06a3b'],
  }
}

const endFeast: Make = (w) => {
  const k = w.appearance
  const fin = (i: number) => FINERY[wrap(i + k, FINERY.length)]
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return GOLD[1]
      if (r === 0) return x === 0 ? GOLD[0] : FUR
      return fin(x + 2 + (r > 2 ? 4 : 0))
    },
    arm: (side, r) => (r === 0 ? FUR : fin(side < 0 ? 6 : 7)),
    hand: (side) => (side > 0 && !w.small ? GOLD[0] : undefined),
    hem,
    skirt: (x, r) => (r === last ? GOLD[1] : fin(x + 5)),
    leg: (x) => (x < 0 ? fin(3) : fin(1)),
    shoe: GOLD[2],
    head:
      k % 3 === 0
        ? { kind: 'hat', c: [fin(2), deepen(fin(2))], tall: true, plume: fin(4) }
        : k % 3 === 1
          ? { kind: 'spikes', c: GOLD[0] }
          : { kind: 'band', c: fin(5), gem: NEON[2] },
    wrap: ['#e04a8b', '#3ab0d1'],
  }
}

const doomsayers: Make = (w) => {
  const board = !w.small
  const glyph = w.appearance % 2 === 0
  const hem = w.small ? 1 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (board && r >= 1 && r <= 3 && Math.abs(x) <= 1) {
        if (x === 0 && (glyph ? r <= 2 : r !== 2)) return WARN
        if (!glyph && Math.abs(x) === 1 && r === 2) return WARN
        return x < 0 ? BOARD[0] : BOARD[1]
      }
      if (waist) return SACK[2]
      return wrap(x + r, 2) ? SACK[1] : x < 0 ? SACK[0] : SACK[2]
    },
    arm: (side) => (side < 0 ? SACK[1] : SACK[2]),
    hem,
    skirt: (x, r) => (r === last && wrap(x, 2) === 0 ? SACK[2] : wrap(x + r, 2) ? SACK[0] : SACK[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: w.skin[2],
    head:
      w.appearance % 3 === 2
        ? { kind: 'band', c: WARN }
        : { kind: 'hood', c: [SACK[0], w.appearance % 3 ? SACK[2] : WARN] },
    stick: BOARD[1],
    wrap: ['#a48e67', '#b8322f'],
  }
}

const HELMS = [STEEL, BRONZE, LEATHER] as const

const refusal: Make = (w) => {
  const helm = HELMS[w.appearance % 3]
  const mail = (x: number, r: number) => (wrap(x + r, 2) ? '#8a929a' : '#a8b0b8')
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? GOLD[1] : LEATHER[2]
      if (r === 0) return x < 0 ? BRONZE[0] : STEEL[0]
      if (x < 0) return x === -2 ? BRONZE[2] : BRONZE[1]
      if (x === 0) return mail(x, r)
      return x === 2 ? STEEL[2] : STEEL[1]
    },
    arm: (side, r) => (side < 0 ? (r % 2 ? BRONZE[2] : BRONZE[0]) : mail(side, r)),
    hand: (side) => (side < 0 ? LEATHER[1] : STEEL[2]),
    hem: 0,
    skirt: () => LEATHER[2],
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? (x < 0 ? BRONZE[1] : STEEL[1]) : LEATHER[x < 0 ? 1 : 2]),
    shoe: LEATHER[2],
    head:
      w.appearance < 3
        ? { kind: 'helmet', shell: helm, glass: '#3a3a40' }
        : {
            kind: 'crest',
            shell: [helm[0], helm[2]],
            c: ['#b4382f', '#e8c040', '#3a6ab0'][w.appearance - 3],
          },
    stick: STEEL[2],
    wrap: ['#b4bfc7', '#bd7f43'],
  }
}

export const OUTFITS: Record<string, Make> = {
  final_judgment: finalJudgment,
  quiet_end: quietEnd,
  last_survivors: lastSurvivors,
  end_feast: endFeast,
  doomsayers,
  refusal,
}
