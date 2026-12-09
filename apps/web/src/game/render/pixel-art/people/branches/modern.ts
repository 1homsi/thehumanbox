import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const KHAKI: Tones = ['#a89a64', '#8c7f4e', '#6a5f3a']
const ARMBAND = '#b8322a'
const TIN_HAT: Pair = ['#7c8466', '#5c634a']
const PUTTEE = '#7a6e4a'
const BOOT = '#4a3a28'
const BELT = '#5a4630'

const PARTY: Tones = ['#8e9196', '#74777c', '#55585d']
const BADGE = '#d8342c'
const PARTY_SHOE = '#2c2a2a'

const GAUZE: Pair = ['#f4f4ee', '#d6d6cc']
const APRON: Pair = ['#f2f0e8', '#dcd9cc']
const WARD_BLUE = '#9ab8c8'

const FLAPPER: readonly Tones[] = [
  ['#e6c45a', '#c9a23c', '#94742a'],
  ['#3a3640', '#2a2630', '#1c1a22'],
  ['#58b89a', '#3f977c', '#2c6e5a'],
  ['#c8485a', '#a33244', '#742434'],
  ['#e8d8c0', '#cdb998', '#9c8a6c'],
  ['#8a6ac8', '#6c50a8', '#4e3a7c'],
]
const PINSTRIPE: Tones = ['#2f3550', '#252a40', '#1a1e2e']
const STRIPE = '#6a7290'
const FEDORA: Pair = ['#4a4440', '#302c2a']
const FEATHER = '#f0e6d0'
const NIGHT = '#1a1a1a'
const TIE = '#c83a3a'
const SHIRT = '#f2efe6'

const SUNDAY: Tones = ['#3a3638', '#2a2628', '#1c1a1b']
const GLOVE = '#f6f6f2'

const DENIM: Tones = ['#7f9cba', '#5f7d9e', '#45607e']
const CHECK: Pair = ['#c07a60', '#9a5a48']
const GOGGLE = '#c89a4a'
const KERCHIEF: Pair = ['#b04a3a', '#8a3a2e']
const DUST = '#c8b48a'
const WORKBOOT = '#5a4630'

const COAT: Tones = ['#7a6a58', '#5e5040', '#44392e']
const PATCHES = ['#8a7a4a', '#6a5a6a', '#5a6a5a', '#7a4a3e'] as const
const HELD_HAT = '#3a3430'
const WORN_LEGS: Pair = ['#5a5652', '#46423e']
const WORN_SHOE = '#2e2824'

const warEconomy: Make = (w) => {
  const hem = w.female && !w.small ? 2 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? '#b8a46a' : BELT
      if (r === 0) return x === 0 ? KHAKI[2] : x < 0 ? KHAKI[0] : KHAKI[1]
      if (r === 1 && (x === -1 || x === 1)) return KHAKI[2]
      return x < 0 ? KHAKI[0] : KHAKI[1]
    },
    arm: (side, r) => (side < 0 && r === 1 ? ARMBAND : side < 0 ? KHAKI[1] : KHAKI[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 && x === 0 ? KHAKI[2] : x < 0 ? KHAKI[0] : KHAKI[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 && !hem ? PUTTEE : x < 0 ? KHAKI[1] : KHAKI[2]),
    shoe: BOOT,
    head: w.small ? undefined : { kind: 'hat', c: TIN_HAT },
    wrap: [KHAKI[0], ARMBAND],
  }
}

const theParty: Make = (w) => {
  const hem = w.female && !w.small ? 2 : 0
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? PARTY[2] : x < 0 ? PARTY[1] : PARTY[2]
      if (r === 1 && x === -1) return BADGE
      if (x === 0 && !waist) return r % 2 ? PARTY[2] : PARTY[1]
      return x < 0 ? PARTY[0] : PARTY[1]
    },
    arm: (side) => (side < 0 ? PARTY[1] : PARTY[2]),
    hem,
    skirt: (x) => (x < 0 ? PARTY[0] : x > 0 ? PARTY[2] : PARTY[1]),
    leg: (x) => (x < 0 ? PARTY[1] : PARTY[2]),
    shoe: PARTY_SHOE,
    head: !w.female && !w.small ? { kind: 'cap', c: [PARTY[1], PARTY[2]] } : undefined,
    stick: PARTY[2],
    wrap: [PARTY[1], BADGE],
  }
}

const influenza: Make = (w) => {
  const [lit, mid, shade] = w.dye.cloth
  const hem = w.small ? 1 : w.female ? 3 : 1
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? APRON[0] : x < 0 ? lit : mid
      if (waist && x !== 0) return x === -1 || x === 1 ? APRON[1] : shade
      if (x >= -1 && x <= 1) return x < 1 ? APRON[0] : APRON[1]
      return x < 0 ? lit : mid
    },
    arm: (side, r) => (r >= 3 ? APRON[0] : side < 0 ? mid : shade),
    hem,
    skirt: (x) => (x >= -1 && x <= 1 ? (x < 1 ? APRON[0] : APRON[1]) : x < 0 ? lit : shade),
    leg: (x) => (x < 0 ? w.dye.legs[0] : w.dye.legs[1]),
    shoe: '#3c3a38',
    head: w.small ? { kind: 'band', c: GAUZE[0] } : { kind: 'mask', c: GAUZE },
    wrap: [GAUZE[0], WARD_BLUE],
  }
}

const jazzAge: Make = (w) => {
  if (w.female) {
    const dress = FLAPPER[w.appearance]
    const hem = w.small ? 1 : 2
    const fringe = (x: number) => ((x & 1) === 0 ? dress[2] : NIGHT)
    return {
      chest: (x, r, waist) => {
        if (r === 0 && (x === -2 || x === 2)) return x < 0 ? w.skin[0] : w.skin[1]
        if (waist) return fringe(x)
        return x < 0 ? dress[0] : x === 2 ? dress[2] : dress[1]
      },
      arm: (side) => (side < 0 ? w.skin[0] : w.skin[1]),
      hem,
      skirt: (x, r) => (r === hem - 1 ? fringe(x + 1) : x < 0 ? dress[0] : dress[1]),
      leg: (x) => (x < 0 ? w.skin[1] : w.skin[2]),
      shoe: NIGHT,
      head: { kind: 'band', c: NIGHT, gem: FEATHER },
      wrap: [FLAPPER[0][0], PINSTRIPE[1]],
    }
  }
  const pin = (x: number, c: string) => ((x & 1) === 0 ? STRIPE : c)
  return {
    chest: (x, r, waist) => {
      if (x === 0) return r === 0 ? SHIRT : waist ? PINSTRIPE[2] : TIE
      return pin(x, x < 0 ? PINSTRIPE[0] : PINSTRIPE[1])
    },
    arm: (side, r) => (r % 2 ? STRIPE : side < 0 ? PINSTRIPE[1] : PINSTRIPE[2]),
    hem: 0,
    skirt: (x) => (x < 0 ? PINSTRIPE[0] : PINSTRIPE[1]),
    leg: (x) => (x < 0 ? STRIPE : PINSTRIPE[1]),
    shoe: w.appearance % 2 ? '#e8e2d4' : NIGHT,
    head: w.small ? undefined : { kind: 'hat', c: FEDORA },
    wrap: [FLAPPER[0][0], PINSTRIPE[1]],
  }
}

const revivalTents: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 0
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 || (w.female && Math.abs(x) === 1) ? GLOVE : x < 0 ? SUNDAY[0] : SUNDAY[1]
      if (waist) return SUNDAY[2]
      return x < 0 ? SUNDAY[0] : SUNDAY[1]
    },
    arm: (side) => (side < 0 ? SUNDAY[1] : SUNDAY[2]),
    hand: () => GLOVE,
    hem,
    skirt: (x) => (x < 0 ? SUNDAY[0] : x > 0 ? SUNDAY[2] : SUNDAY[1]),
    leg: (x) => (x < 0 ? SUNDAY[1] : SUNDAY[2]),
    shoe: SUNDAY[2],
    head: w.small
      ? { kind: 'band', c: GLOVE }
      : w.female
        ? { kind: 'hat', c: [SUNDAY[0], SUNDAY[1]], plume: GLOVE }
        : { kind: 'hat', c: [SUNDAY[1], SUNDAY[2]], tall: true },
    wrap: ['#332e30', '#f3f1ea'],
  }
}

const dustBowl: Make = (w) => {
  const check = (x: number, r: number) => ((x + r) & 1 ? CHECK[1] : CHECK[0])
  return {
    chest: (x, r, waist) => {
      if (waist) return x < 0 ? DENIM[0] : DENIM[1]
      if (r === 0) return x === -1 || x === 1 ? DENIM[2] : check(x, r)
      if (Math.abs(x) <= 1) return r === 1 && x === 0 ? DENIM[2] : x < 0 ? DENIM[0] : DENIM[1]
      return check(x, r)
    },
    arm: (side, r) => check(side, r),
    hem: 0,
    skirt: (x) => (x < 0 ? DENIM[0] : DENIM[1]),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? DUST : x < 0 ? DENIM[1] : DENIM[2]),
    shoe: WORKBOOT,
    head: w.small
      ? { kind: 'band', c: KERCHIEF[0] }
      : w.appearance % 2
        ? { kind: 'mask', c: KERCHIEF }
        : { kind: 'visor', c: GOGGLE },
    wrap: [DENIM[1], DUST],
  }
}

const theCrash: Make = (w) => {
  const hem = w.small ? 1 : 2
  const patch = (x: number, r: number, c: string) =>
    (x * 3 + r * 5 + w.appearance) % 7 === 0 ? PATCHES[(x + r + 8) % PATCHES.length] : c
  return {
    chest: (x, r, waist) => {
      if (r === 0 && x === 0) return '#b8ab94'
      if (waist) return x === 0 ? COAT[2] : patch(x, r, x < 0 ? COAT[0] : COAT[1])
      return patch(x, r, x < 0 ? COAT[0] : x === 0 ? COAT[2] : COAT[1])
    },
    arm: (side, r) => patch(side, r + 2, side < 0 ? COAT[1] : COAT[2]),
    hand: (side) => (side > 0 && !w.small ? HELD_HAT : undefined),
    hem,
    skirt: (x, r) => (r === hem - 1 && x & 1 ? COAT[2] : patch(x, r + 6, x < 0 ? COAT[0] : COAT[1])),
    leg: (x) => (x < 0 ? WORN_LEGS[0] : WORN_LEGS[1]),
    shoe: WORN_SHOE,
    wrap: [COAT[1], PATCHES[0]],
  }
}

export const OUTFITS: Record<string, Make> = {
  war_economy: warEconomy,
  the_party: theParty,
  influenza,
  jazz_age: jazzAge,
  revival_tents: revivalTents,
  dust_bowl: dustBowl,
  the_crash: theCrash,
}
