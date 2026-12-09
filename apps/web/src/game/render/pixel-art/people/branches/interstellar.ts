import { deepen, mix } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const SHIP_GREY: Tones = ['#9aa0a8', '#7c828c', '#5c626c']
const DECKS = ['#e0c020', '#e05a20', '#20a0e0', '#40c060', '#c040a0', '#e0e0e0'] as const

const THERMAL: Tones = ['#e4ecf2', '#c2ceda', '#94a4b4']
const QUILT_LINE = '#a8b8c8'
const FROST: Pair = ['#f4fbff', '#9ec8e8']

const COATS: readonly Tones[] = [
  ['#7a1e34', '#5a1428', '#3e0c1c'],
  ['#1e2a5a', '#141e44', '#0c1430'],
]
const BRAID: Pair = ['#f6d860', '#c89a28']

const LEATHER: Tones = ['#9a6a40', '#7a5230', '#563820']
const PATCHES = ['#3a8a8a', '#c8a040', '#8a3a3a', '#5a7a3a', '#6a5a9a', '#c86a3a'] as const
const KHAKI: Pair = ['#8a8460', '#6c6648']

const BLANKET: readonly Tones[] = [
  ['#8a7a68', '#6e604f', '#52463a'],
  ['#6a7a5a', '#536045', '#3c4632'],
  ['#8a6a5a', '#6e5244', '#523c32'],
]
const UNIFORM: Pair = ['#4a5a7a', '#384662']

const SAILCLOTH: Tones = ['#fbfbf6', '#e6e6de', '#c4c6c0']
const STARGOLD = '#f0d060'

const MUTINY: Tones = ['#6a7a92', '#566478', '#404c5e']
const SASH: Pair = ['#e03030', '#a81c1c']

const generationShip: Make = (w) => {
  const deck = DECKS[w.appearance]
  const hem = 0
  return {
    chest: (x, r, waist) => {
      if (r === 1) return deck
      if (waist) return SHIP_GREY[2]
      if (r === 0 && x === 0) return SHIP_GREY[0]
      return x < 0 ? SHIP_GREY[0] : x === 2 ? SHIP_GREY[2] : SHIP_GREY[1]
    },
    arm: (side, r) => (r === 1 ? deck : side < 0 ? SHIP_GREY[1] : SHIP_GREY[2]),
    hem,
    skirt: () => SHIP_GREY[1],
    leg: (x, _r, fromFoot) => (fromFoot === 2 ? deck : x < 0 ? SHIP_GREY[1] : SHIP_GREY[2]),
    shoe: '#3a3e46',
    head: w.appearance % 2 ? { kind: 'cap', c: [SHIP_GREY[1], deck] } : undefined,
    wrap: [SHIP_GREY[0], '#e0c020'],
  }
}

const sleeperFleet: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const quilt = (x: number, r: number) => ((x + r) % 3 === 0 ? QUILT_LINE : x < 0 ? THERMAL[0] : THERMAL[1])
  return {
    chest: (x, r, waist) => (waist ? THERMAL[2] : r === 0 && x === 0 ? w.skin[1] : quilt(x, r)),
    arm: (side, r) => (r % 2 ? QUILT_LINE : side < 0 ? THERMAL[1] : THERMAL[2]),
    hand: () => THERMAL[2],
    hem,
    skirt: (x, r) => (r === last ? THERMAL[2] : quilt(x, r + 1)),
    leg: (x) => (x < 0 ? THERMAL[1] : THERMAL[2]),
    shoe: '#6a7a8a',
    head:
      w.appearance % 2
        ? { kind: 'spikes', c: FROST[0] }
        : w.small
          ? { kind: 'dot', c: FROST[1] }
          : { kind: 'cap', c: FROST },
    wrap: [THERMAL[0], FROST[1]],
  }
}

const starEmpire: Make = (w) => {
  const coat = COATS[w.appearance % 2]
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 0 && Math.abs(x) === 2) return BRAID[0]
      if (waist) return BRAID[1]
      if (x === r - 2 && x < 1) return BRAID[0]
      if (x === 0) return coat[2]
      return x < 0 ? coat[0] : coat[1]
    },
    arm: (side, r) => (r === 3 ? BRAID[0] : side < 0 ? coat[1] : coat[2]),
    hand: () => '#f2f0ea',
    hem,
    skirt: (x, r) => (r === last ? BRAID[1] : x === 0 ? coat[2] : x < 0 ? coat[0] : coat[1]),
    leg: (x) => (x < 0 ? '#1a1a1e' : '#101014'),
    shoe: '#0c0c10',
    head:
      w.appearance % 3 === 0
        ? { kind: 'hat', c: [coat[1], coat[2]], tall: true, plume: BRAID[0] }
        : w.appearance % 3 === 1
          ? { kind: 'band', c: BRAID[1], gem: BRAID[0] }
          : undefined,
    wrap: [coat[1], BRAID[0]],
  }
}

const freeTraders: Make = (w) => {
  const patch = PATCHES[w.appearance]
  const patch2 = PATCHES[(w.appearance + 3) % 6]
  const hem = 0
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? w.skin[1] : '#d8c8a8'
      if (waist) return LEATHER[2]
      if (r === 1 && x === -1) return patch
      if (r === 3 && x === 1) return patch2
      if (x === 0) return '#c8b070'
      return x < 0 ? LEATHER[0] : LEATHER[1]
    },
    arm: (side, r) => (r === 2 && side > 0 ? patch : side < 0 ? LEATHER[1] : LEATHER[2]),
    hem,
    skirt: () => KHAKI[0],
    leg: (x, r) => (r === 2 && x > 0 ? patch2 : x < 0 ? KHAKI[0] : KHAKI[1]),
    shoe: '#3a2a1a',
    head: w.appearance % 2 ? { kind: 'visor', c: '#2a3a3a' } : { kind: 'cap', c: [LEATHER[0], LEATHER[2]] },
    wrap: [LEATHER[1], '#3a8a8a'],
  }
}

const exileFleets: Make = (w) => {
  const blanket = BLANKET[w.appearance % 3]
  const hem = 0
  const over = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (r <= over) return (x + r) % 3 === 0 ? blanket[2] : x < 0 ? blanket[0] : blanket[1]
      if (waist) return '#2a3040'
      if (x === 1 && r === over + 1) return '#c8a040'
      return x < 0 ? UNIFORM[0] : UNIFORM[1]
    },
    arm: (side, r) => (r <= over ? (side < 0 ? blanket[1] : blanket[2]) : side < 0 ? UNIFORM[0] : UNIFORM[1]),
    hem,
    skirt: () => UNIFORM[1],
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? '#2a2a2a' : x < 0 ? UNIFORM[0] : UNIFORM[1]),
    shoe: '#222428',
    head: w.appearance % 2 ? { kind: 'hood', c: [blanket[0], blanket[2]] } : undefined,
    wrap: [blanket[1], UNIFORM[0]],
  }
}

const pilgrimsOfLight: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const seam = (x: number, r: number) => (x === -1 && r > 0) || (x === 2 && r > 1)
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === 0) return STARGOLD
      if (waist) return SAILCLOTH[2]
      if (seam(x, r)) return SAILCLOTH[2]
      return x < 0 ? SAILCLOTH[0] : SAILCLOTH[1]
    },
    arm: (side) => (side < 0 ? SAILCLOTH[1] : SAILCLOTH[2]),
    hem,
    skirt: (x, r) =>
      r === last
        ? mix(STARGOLD, SAILCLOTH[1], 0.4)
        : x === -1
          ? SAILCLOTH[2]
          : x < 0
            ? SAILCLOTH[0]
            : SAILCLOTH[1],
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: '#d8cfb0',
    head:
      w.appearance % 2 === 0
        ? { kind: 'hood', c: [SAILCLOTH[0], SAILCLOTH[2]] }
        : w.small
          ? { kind: 'dot', c: STARGOLD }
          : { kind: 'halo', c: STARGOLD },
    stick: '#c8b080',
    wrap: [SAILCLOTH[0], STARGOLD],
  }
}

const theMutiny: Make = (w) => {
  const hem = 0
  const torn = (x: number, r: number) => (x * 2 + r * 3 + w.appearance) % 7 === 0
  return {
    chest: (x, r, waist) => {
      if (x === r - 2 || x === r - 1) return x === r - 2 ? SASH[0] : SASH[1]
      if (waist) return MUTINY[2]
      if (torn(x, r)) return w.skin[1]
      return x < 0 ? MUTINY[0] : MUTINY[1]
    },
    arm: (side, r) => (r === 3 && side < 0 ? w.skin[0] : side < 0 ? MUTINY[1] : MUTINY[2]),
    hem,
    skirt: () => MUTINY[1],
    leg: (x, r) => (r === 1 && x > 0 ? w.skin[1] : x < 0 ? MUTINY[1] : deepen(MUTINY[1])),
    shoe: '#24262c',
    head: w.appearance % 3 === 2 ? undefined : { kind: 'band', c: SASH[0] },
    wrap: [MUTINY[0], SASH[0]],
  }
}

export const OUTFITS: Record<string, Make> = {
  generation_ship: generationShip,
  sleeper_fleet: sleeperFleet,
  star_empire: starEmpire,
  free_traders: freeTraders,
  exile_fleets: exileFleets,
  pilgrims_of_light: pilgrimsOfLight,
  the_mutiny: theMutiny,
}
