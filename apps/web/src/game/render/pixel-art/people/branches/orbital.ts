import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const SOFT: readonly Tones[] = [
  ['#b4d8c8', '#94bca8', '#74987f'],
  ['#c8c0e4', '#a8a0c8', '#8a82a8'],
  ['#e8d0b0', '#ccb290', '#a89070'],
]
const MAG: Pair = ['#3c4048', '#2a2d33']
const MAG_PAD = '#e08a34'
const SKIN_SUIT: Tones = ['#7e8a96', '#66717c', '#4e5760']
const PATCHES = ['#c8743a', '#8a9440', '#c8b048', '#5a7ab0']
const TAPE = '#d8d4c4'
const WARDEN: Tones = ['#2c2e33', '#1f2125', '#151619']
const BATON = '#a8a8a0'
const RED_LAMP = '#d8302c'
const ARMOUR: Tones = ['#a4a28a', '#85836c', '#646250']
const SCORCH = '#4a3c30'
const WELD: Pair = ['#d8902c', '#6a4a24']
const WRAPS: Tones = ['#9c9ca0', '#828286', '#68686c']
const BEADS = ['#dce6f0', '#a8b8c8']
const STRAP: Pair = ['#c8a468', '#9a7a48']
const FALL: Tones = ['#2e8c9c', '#24707e', '#1a5460']
const FIN: Pair = ['#f2843a', '#c8602a']
const WINDCOAT: Tones = ['#4a78b0', '#3a6292', '#2c4c72']
const HARNESS = '#f0c83a'
const ROPE_RED = '#c8382c'

const ringCitizens: Make = (w) => {
  const soft = SOFT[w.appearance % SOFT.length]
  return {
    chest: (x, r, waist) => {
      if (waist) return soft[2]
      if (r === 0) return x === 0 ? soft[2] : soft[0]
      return x < 0 ? soft[0] : x === 0 ? soft[2] : soft[1]
    },
    arm: (side) => (side < 0 ? soft[1] : soft[2]),
    hem: 0,
    skirt: (x) => (x < 0 ? soft[0] : soft[1]),
    leg: (x, _r, fromFoot) =>
      fromFoot <= 2 ? (fromFoot === 2 ? MAG_PAD : MAG[x < 0 ? 0 : 1]) : x < 0 ? soft[0] : soft[1],
    shoe: MAG[1],
    head: w.appearance % 2 === 0 ? { kind: 'band', c: soft[2], gem: MAG_PAD } : undefined,
    wrap: [soft[0], MAG_PAD],
  }
}

const tetherSlums: Make = (w) => {
  const patch = PATCHES[w.appearance % PATCHES.length]
  const other = PATCHES[(w.appearance + 2) % PATCHES.length]
  return {
    chest: (x, r, waist) => {
      if (waist) return TAPE
      if (r === 1 && x === -1) return patch
      if (r === 3 && x === 1) return other
      if (r === 2 && x === 0) return TAPE
      return x < 0 ? SKIN_SUIT[0] : SKIN_SUIT[1]
    },
    arm: (side, r) => (r === 1 ? TAPE : side < 0 ? SKIN_SUIT[1] : r === 2 ? patch : SKIN_SUIT[2]),
    hem: 0,
    skirt: (x) => (x < 0 ? SKIN_SUIT[0] : SKIN_SUIT[1]),
    leg: (x, r) => (r === 2 && x > 0 ? other : r === 1 ? TAPE : x < 0 ? SKIN_SUIT[1] : SKIN_SUIT[2]),
    shoe: '#3a3632',
    head: w.small
      ? { kind: 'hood', c: [SKIN_SUIT[0], SKIN_SUIT[2]] }
      : w.appearance % 2
        ? { kind: 'helmet', shell: SKIN_SUIT, glass: '#8ab0a8' }
        : { kind: 'hood', c: [SKIN_SUIT[0], patch] },
    wrap: [SKIN_SUIT[0], TAPE],
  }
}

const stationWardens: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return x === 0 ? '#c8a040' : '#3a3428'
    if (r === 0 && x === -2) return RED_LAMP
    return x < 0 ? WARDEN[0] : WARDEN[1]
  },
  arm: (side) => (side < 0 ? WARDEN[1] : WARDEN[2]),
  hand: (side) => (side > 0 ? BATON : '#2a2a2a'),
  hem: 0,
  skirt: (x) => (x < 0 ? WARDEN[0] : WARDEN[1]),
  leg: (x) => (x < 0 ? WARDEN[1] : WARDEN[2]),
  shoe: '#0e0f10',
  head: w.small
    ? { kind: 'band', c: WARDEN[0], gem: RED_LAMP }
    : w.appearance % 2 === 0
      ? { kind: 'visor', c: RED_LAMP }
      : { kind: 'cap', c: [WARDEN[0], WARDEN[2]] },
  stick: BATON,
  wrap: [WARDEN[0], RED_LAMP],
})

const kesslerAge: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return ARMOUR[2]
    if (r === 2) return x === 0 ? WELD[1] : ARMOUR[2]
    if ((x * 3 + r + w.appearance) % 5 === 0) return SCORCH
    return x < 0 ? ARMOUR[0] : ARMOUR[1]
  },
  arm: (side, r) => (r % 2 ? ARMOUR[2] : side < 0 ? ARMOUR[0] : ARMOUR[1]),
  hand: (side) => (side < 0 ? ARMOUR[2] : '#4e5256'),
  hem: 0,
  skirt: (x) => (x < 0 ? ARMOUR[0] : ARMOUR[1]),
  leg: (x, r) => (r === 1 ? ARMOUR[2] : x < 0 ? ARMOUR[0] : ARMOUR[1]),
  shoe: '#3e4246',
  head: w.small
    ? { kind: 'hood', c: [ARMOUR[0], ARMOUR[2]] }
    : { kind: 'helmet', shell: ARMOUR, glass: WELD[0] },
  stick: null,
  wrap: [ARMOUR[1], WELD[0]],
})

const voidMonks: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (r === 0 && x !== 0) return BEADS[(x + 2) % 2]
      if (waist) return WRAPS[2]
      if (x === r - 2 || x === r - 3) return WRAPS[2]
      return x < 0 ? WRAPS[0] : WRAPS[1]
    },
    arm: (side) => (side < 0 ? WRAPS[1] : WRAPS[2]),
    hand: () => WRAPS[0],
    hem,
    skirt: (x, r) => (r === hem - 1 ? WRAPS[2] : x < 0 ? WRAPS[0] : WRAPS[1]),
    leg: (x) => (x < 0 ? WRAPS[1] : WRAPS[2]),
    shoe: '#545458',
    head:
      w.appearance % 2 === 0 || w.small
        ? { kind: 'hood', c: [WRAPS[0], WRAPS[2]] }
        : { kind: 'dot', c: BEADS[0] },
    wrap: [WRAPS[0], BEADS[0]],
  }
}

const freeFallers: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return STRAP[1]
    if (x === r - 2 || x === 2 - r) return STRAP[0]
    return x < 0 ? FALL[0] : FALL[1]
  },
  arm: (side, r) => (r >= 2 ? FIN[side < 0 ? 0 : 1] : side < 0 ? FALL[1] : FALL[2]),
  hand: (side) => FIN[side < 0 ? 0 : 1],
  hem: 0,
  skirt: (x) => (x < 0 ? FALL[0] : FALL[1]),
  leg: (x, r) => (r === 1 ? STRAP[0] : x < 0 ? FALL[1] : FALL[2]),
  shoe: FIN[1],
  head: w.small || w.appearance % 2 ? { kind: 'mohawk', c: FIN[0] } : { kind: 'visor', c: FALL[2] },
  wrap: [FALL[0], FIN[0]],
})

const elevatorTowns: Make = (w) => {
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return HARNESS
      if ((r === 1 || r === 2) && Math.abs(x) === 1) return HARNESS
      if (r === 0 && x === 0) return ROPE_RED
      return x < 0 ? WINDCOAT[0] : WINDCOAT[1]
    },
    arm: (side) => (side < 0 ? WINDCOAT[1] : WINDCOAT[2]),
    hand: (side) => (side < 0 ? '#5a3a24' : '#4a2e1c'),
    hem,
    skirt: (x, r) => (r === hem - 1 ? (x === 0 ? HARNESS : WINDCOAT[2]) : x < 0 ? WINDCOAT[0] : WINDCOAT[1]),
    leg: (x) => (x < 0 ? '#4a4a42' : '#3a3a34'),
    shoe: '#2c241c',
    head: w.small
      ? { kind: 'hood', c: [WINDCOAT[0], WINDCOAT[2]] }
      : w.appearance % 2 === 0
        ? { kind: 'hat', c: [ROPE_RED, '#9a2a22'] }
        : { kind: 'nightcap', c: [WINDCOAT[0], WINDCOAT[2]], tip: ROPE_RED },
    stick: '#7a5a3a',
    wrap: [WINDCOAT[0], HARNESS],
  }
}

export const OUTFITS: Record<string, Make> = {
  ring_citizens: ringCitizens,
  tether_slums: tetherSlums,
  station_wardens: stationWardens,
  kessler_age: kesslerAge,
  void_monks: voidMonks,
  free_fallers: freeFallers,
  elevator_towns: elevatorTowns,
}
