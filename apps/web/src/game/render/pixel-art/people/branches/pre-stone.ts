import type { Wearer } from '../figure.ts'
import { mix } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const bare = (w: Wearer) => (side: number) => (side < 0 ? w.skin[0] : w.skin[1])
const bareLeg = (w: Wearer) => (x: number) => (x < 0 ? w.skin[0] : w.skin[1])
const skinAt = (w: Wearer, x: number) => (x < 0 ? w.skin[0] : x === 0 ? w.skin[1] : w.skin[2])
const even = (n: number) => (n & 1) === 0

const PALE: Tones = ['#f2e3c4', '#dcc79e', '#b39c74']
const DUNE_TRIM = ['#c9824f', '#7f9aa8', '#b56a5a', '#8c8f5a', '#d0a04a', '#9a6f8f'] as const

const duneWanderers: Make = (w) => {
  const trim = DUNE_TRIM[w.appearance]
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => (waist ? trim : x === r - 1 ? PALE[2] : x < r - 1 ? PALE[0] : PALE[1]),
    arm: (side, r) => (r === 1 ? (side < 0 ? PALE[1] : PALE[2]) : bare(w)(side)),
    hem,
    skirt: (x, r) => (r === hem - 1 ? trim : x < 0 ? PALE[0] : x > 0 ? PALE[2] : PALE[1]),
    leg: bareLeg(w),
    shoe: w.skin[2],
    head: { kind: 'hood', c: [PALE[0], mix(PALE[1], trim, 0.35)] },
    wrap: [PALE[0], trim],
  }
}

const SNOW_FUR: Tones = ['#f8faf8', '#dde6e8', '#afbcc2']
const ICE_TRIM = ['#e9d9b4', '#c3d2e6', '#e6c8b4', '#cfe2c8', '#e0cde0', '#ead9a0'] as const
const ICE_BOOT: Pair = ['#8a7a6a', '#6b5a4c']

const iceFollowers: Make = (w) => {
  const trim = ICE_TRIM[w.appearance]
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? trim : x < 0 ? SNOW_FUR[0] : SNOW_FUR[1]
      if (waist) return SNOW_FUR[2]
      return even(x + r) ? SNOW_FUR[0] : SNOW_FUR[1]
    },
    arm: (side) => (side < 0 ? SNOW_FUR[1] : SNOW_FUR[2]),
    hand: () => mix(trim, ICE_BOOT[1], 0.4),
    hem,
    skirt: (x, r) => (r === hem - 1 ? trim : even(x + r) ? SNOW_FUR[1] : SNOW_FUR[0]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? ICE_BOOT[0] : x < 0 ? SNOW_FUR[1] : SNOW_FUR[2]),
    shoe: ICE_BOOT[1],
    head: { kind: 'hood', c: [SNOW_FUR[0], SNOW_FUR[2]] },
    wrap: [SNOW_FUR[0], SNOW_FUR[2]],
  }
}

const LEAFY: readonly Tones[] = [
  ['#9ccf62', '#6fa63f', '#4a7a2c'],
  ['#c4d86a', '#9cb244', '#6f822c'],
  ['#7fc98a', '#55a364', '#377a48'],
]
const VINE = '#3f6b2c'
const BERRY = '#d8483e'

const canopyFolk: Make = (w) => {
  const leaf = LEAFY[w.appearance % 3]
  return {
    chest: (x, r, waist) => {
      if (waist) return even(x) ? leaf[0] : leaf[2]
      if (x === 2 - r) return VINE
      if (w.female && r === 1) return x < 0 ? leaf[0] : leaf[1]
      return skinAt(w, x)
    },
    arm: (side, r) => (r === 2 && side < 0 ? VINE : bare(w)(side)),
    hem: w.small ? 1 : 2,
    skirt: (x, r) => (r === 0 ? (even(x) ? leaf[0] : leaf[1]) : even(x) ? leaf[1] : leaf[2]),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? VINE : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: w.skin[2],
    head:
      w.appearance % 2 === 0
        ? { kind: 'wreath', c: [leaf[0], leaf[1], BERRY] }
        : { kind: 'band', c: VINE, gem: BERRY },
    wrap: [leaf[0], VINE],
  }
}

const FISH_SKIN: Tones = ['#cfe0de', '#9fbfc2', '#6e939a']
const SHELL_WHITE = '#fff6ea'
const SHELL_PINK = '#f0b2a2'

const shellGatherers: Make = (w) => {
  const covered = w.female || w.appearance % 3 === 2
  return {
    chest: (x, r, waist) => {
      if (r === 0) return even(x) ? SHELL_WHITE : SHELL_PINK
      if (waist) return FISH_SKIN[2]
      if (covered) return even(x + r) ? FISH_SKIN[0] : FISH_SKIN[1]
      return skinAt(w, x)
    },
    arm: (side, r) => (r === 3 ? SHELL_WHITE : bare(w)(side)),
    hem: w.small ? 1 : w.female ? 3 : 2,
    skirt: (x, r) => (x === 2 ? FISH_SKIN[2] : even(x + r) ? FISH_SKIN[0] : FISH_SKIN[1]),
    leg: (x, _r, fromFoot) =>
      fromFoot === 1 && w.appearance % 2 === 0 ? SHELL_WHITE : x < 0 ? w.skin[0] : w.skin[1],
    shoe: w.skin[2],
    head:
      w.appearance % 2 === 1
        ? { kind: 'band', c: SHELL_WHITE, gem: SHELL_PINK }
        : w.appearance % 3 === 0
          ? { kind: 'dot', c: SHELL_PINK }
          : undefined,
    wrap: [FISH_SKIN[0], SHELL_PINK],
  }
}

const PELTS: readonly Tones[] = [
  ['#6a5446', '#4d3b31', '#33271f'],
  ['#5c5a58', '#43413f', '#2c2a29'],
  ['#6e4a3c', '#50332a', '#35211b'],
]
const OCHRE = '#d98a2b'
const RED_OCHRE = '#c2502c'

const caveKin: Make = (w) => {
  const pelt = PELTS[w.appearance % 3]
  const mark = w.appearance % 2 ? RED_OCHRE : OCHRE
  return {
    chest: (x, r, waist) => {
      if (waist) return pelt[2]
      if (x === 2 && r === 0) return w.skin[2]
      if ((r === 1 && Math.abs(x) === 1) || (r === (w.small ? 0 : 2) && x === 0)) return mark
      return x < 0 ? pelt[0] : x === 0 ? pelt[1] : pelt[2]
    },
    arm: (side, r) => (r === 2 ? mark : bare(w)(side)),
    hem: w.small ? 1 : 2,
    skirt: (x, r) => (r === 1 && !even(x) ? w.skin[1] : x < 0 ? pelt[0] : pelt[1]),
    leg: bareLeg(w),
    shoe: w.skin[2],
    head: w.appearance % 3 === 1 ? undefined : { kind: 'band', c: mark },
    wrap: [pelt[0], OCHRE],
  }
}

const HORSE_HIDE: readonly Tones[] = [
  ['#b8794a', '#935a34', '#683d24'],
  ['#8a6a52', '#6b4f3b', '#4a3527'],
  ['#c9a074', '#a57e55', '#775a3a'],
]
const BONE = '#f4efe0'
const PIEBALD = '#efe6d2'
const BUCKSKIN: Pair = ['#cdaa80', '#a98860']
const HORSE_TAIL = '#2f2622'

const herdTrackers: Make = (w) => {
  const cape = HORSE_HIDE[w.appearance % 3]
  const pied = w.appearance % 2 === 0
  return {
    chest: (x, r, waist) => {
      if (waist) return x < 0 ? BUCKSKIN[0] : BUCKSKIN[1]
      if (x === 0) return even(r) ? BONE : BUCKSKIN[1]
      if (r > 2 && Math.abs(x) < 2) return x < 0 ? BUCKSKIN[0] : BUCKSKIN[1]
      if (pied && ((x === 1 && r === 0) || (x === 2 && r === 1) || (x === -2 && r === 2))) return PIEBALD
      return x < 0 ? cape[0] : cape[1]
    },
    arm: (side) => (side < 0 ? cape[1] : cape[2]),
    hem: w.female && !w.small ? 2 : 0,
    skirt: (x, r) => (r === 1 ? (even(x) ? BUCKSKIN[1] : cape[2]) : x < 0 ? BUCKSKIN[0] : BUCKSKIN[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? cape[2] : x < 0 ? BUCKSKIN[0] : BUCKSKIN[1]),
    shoe: cape[2],
    head:
      w.appearance % 3 === 0
        ? { kind: 'mohawk', c: HORSE_TAIL }
        : w.appearance % 3 === 1
          ? { kind: 'band', c: cape[2], gem: BONE }
          : undefined,
    wrap: [cape[0], PIEBALD],
  }
}

const RAGS: readonly Pair[] = [
  ['#9a917f', '#6f675a'],
  ['#8f8676', '#645c50'],
  ['#a39884', '#7a705f'],
]

const theHungry: Make = (w) => {
  const rag = RAGS[w.appearance % 3]
  const hollow = mix(w.skin[2], '#3a2a2a', 0.3)
  return {
    chest: (x, r, waist) => {
      if (waist) return even(x) ? rag[0] : rag[1]
      if (w.female && r === 1) return x < 2 ? (x < 0 ? rag[0] : rag[1]) : w.skin[2]
      const rib = w.small ? r === 0 : w.female ? r === 2 : r % 2 === 1
      if (rib && x !== 0) return Math.abs(x) === 2 ? hollow : w.skin[2]
      return x < 0 ? w.skin[0] : w.skin[1]
    },
    arm: (side) => (side < 0 ? w.skin[1] : w.skin[2]),
    hem: 1,
    skirt: (x) => (x === 2 ? w.skin[1] : x === -2 || x === 1 ? rag[1] : rag[0]),
    leg: (x) => (x < 0 ? w.skin[1] : w.skin[2]),
    shoe: hollow,
    wrap: rag,
  }
}

const MUD = '#5e5140'
const DRAB: Pair = ['#5a5540', '#454231']

const theHunted: Make = (w) => {
  const smear = (c: string, t: number) => mix(c, MUD, t)
  return {
    chest: (x, r, waist) => {
      if (waist) return x < 0 ? DRAB[0] : DRAB[1]
      if (w.female && r === 1) return x < 0 ? DRAB[0] : DRAB[1]
      if ((x * 2 + r * 3 + w.appearance + 12) % 3 === 0) return smear(w.skin[1], 0.75)
      return smear(x < 0 ? w.skin[0] : w.skin[1], 0.3)
    },
    arm: (side, r) => smear(side < 0 ? w.skin[0] : w.skin[1], r === 2 ? 0.7 : 0.3),
    hand: (side) => smear(side < 0 ? w.skin[0] : w.skin[1], 0.5),
    hem: w.small ? 1 : 2,
    skirt: (x, r) => (r === 1 && !even(x) ? smear(w.skin[1], 0.3) : x < 0 ? DRAB[0] : DRAB[1]),
    leg: (x, _r, fromFoot) =>
      fromFoot <= 2 ? smear(w.skin[1], 0.7) : smear(x < 0 ? w.skin[0] : w.skin[1], 0.25),
    shoe: smear(w.skin[2], 0.6),
    head: { kind: 'mask', c: [smear(w.skin[0], 0.65), smear(w.skin[1], 0.75)] },
    wrap: ['#6b5f49', DRAB[1]],
  }
}

export const OUTFITS: Record<string, Make> = {
  dune_wanderers: duneWanderers,
  ice_followers: iceFollowers,
  canopy_folk: canopyFolk,
  shell_gatherers: shellGatherers,
  cave_kin: caveKin,
  herd_trackers: herdTrackers,
  the_hungry: theHungry,
  the_hunted: theHunted,
}
