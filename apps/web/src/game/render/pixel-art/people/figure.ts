import {
  HUMAN_ATLAS_CELL as CELL,
  HUMAN_FEET_ROW as FEET,
  HUMAN_HAND_ROW,
  HUMAN_HEIGHT,
} from '../../character-visuals.ts'
import type { AgeStage, HumanSex } from '../../character-visuals.ts'
import { DYES, GREY_HAIR, HAIR, INK_HEX, SKIN, STICK } from './colours.ts'
import type { Dye, Pair, Tones } from './colours.ts'
import { historicalOutfit } from './historical-outfit.ts'
import { branchOf, lookStep, historicalLook } from '../../../model/era-branches.ts'
import { OUTFITS } from './outfits.ts'
import { BRANCH_OUTFITS } from './outfits-branches.ts'

export interface Wearer {
  appearance: number
  female: boolean
  stage: AgeStage
  small: boolean
  rows: number
  skin: Tones
  dye: Dye
}

export type Head =
  | { kind: 'cap'; c: Pair }
  | { kind: 'helmet'; shell: Tones; glass: string }
  | { kind: 'dome'; shell: Tones; visor: Pair }
  | { kind: 'hood'; c: Pair }
  | { kind: 'band'; c: string; gem?: string }
  | { kind: 'wreath'; c: readonly string[] }
  | { kind: 'hat'; c: Pair; tall?: boolean; plume?: string }
  | { kind: 'crest'; shell: Pair; c: string }
  | { kind: 'mohawk'; c: string }
  | { kind: 'visor'; c: string }
  | { kind: 'mask'; c: Pair }
  | { kind: 'halo'; c: string }
  | { kind: 'spikes'; c: string }
  | { kind: 'dot'; c: string }
  | { kind: 'nightcap'; c: Pair; tip: string }

export interface Outfit {
  chest: (x: number, r: number, waist: boolean) => string
  arm: (side: number, r: number) => string
  hand?: (side: number) => string | undefined
  hem: number
  skirt: (x: number, r: number) => string
  leg: (x: number, r: number, fromFoot: number) => string
  shoe: string
  head?: Head
  stick?: string | null
  wrap: Pair
}

const PLAN = {
  adult: { face: 2, eye: 4, chin: 5, shoulder: 6, hand: HUMAN_HAND_ROW.adult, legs: 11, foot: 15 },
  teen: { face: 2, eye: 4, chin: 5, shoulder: 6, hand: HUMAN_HAND_ROW.teen, legs: 10, foot: 13 },
  elder: { face: 2, eye: 4, chin: 5, shoulder: 6, hand: HUMAN_HAND_ROW.elder, legs: 10, foot: 13 },
  child: { face: 2, eye: 3, chin: 4, shoulder: 5, hand: HUMAN_HAND_ROW.child, legs: 7, foot: 9 },
}
type Plan = (typeof PLAN)[keyof typeof PLAN]
type Put = (x: number, r: number, color: string) => void

const CHILD_HEADS = new Set<Head['kind']>(['hood', 'band', 'wreath', 'halo', 'dot', 'nightcap'])

export function wearer(sex: HumanSex, stage: AgeStage, appearance: number): Wearer {
  const plan = stage === 'infant' ? PLAN.child : PLAN[stage]
  return {
    appearance,
    female: sex === 'female',
    stage,
    small: stage === 'child',
    rows: plan.legs - plan.shoulder,
    skin: SKIN[appearance],
    dye: DYES[appearance],
  }
}

export function figureCell(
  sex: HumanSex,
  stage: AgeStage,
  appearance: number,
  era: number,
  facing: number,
  frame: number,
): Map<number, string> {
  const pixels = new Map<number, string>()
  const put = (x: number, y: number, color: string) => pixels.set(y * CELL + x, color)
  const top = FEET - HUMAN_HEIGHT[stage]
  const dir = facing ? -1 : 1
  const who = wearer(sex, stage, appearance)
  const skin = who.skin
  const hair = stage === 'elder' ? GREY_HAIR[appearance % 2] : HAIR[appearance]
  const history = historicalLook(era)
  const outfit = history
    ? historicalOutfit(who, history)
    : (BRANCH_OUTFITS[branchOf(era)?.name ?? ''] ?? OUTFITS[lookStep(era)])(who)

  if (stage === 'infant') drawInfant(put, top, frame, dir, skin, hair, outfit.wrap, appearance)
  else {
    const plan = PLAN[stage]
    const bob = frame === 2 ? 1 : 0
    const lean = stage === 'elder' ? dir : 0
    const at: Put = (x, r, color) => put(16 + x, top + r, color)
    const body: Put = (x, r, color) => at(x, r + bob, color)
    const head: Put = (x, r, color) => body(x + lean, r, color)
    const gear = outfit.head && (stage !== 'child' || CHILD_HEADS.has(outfit.head.kind)) ? outfit.head : null
    const sealed = gear?.kind === 'helmet' || gear?.kind === 'dome'

    for (let r = 1; r <= plan.chin; r++) {
      const half = r === 1 || r === plan.chin ? 1 : 2
      for (let x = -half; x <= half; x++) head(x, r, x < 0 ? skin[0] : x === 0 ? skin[1] : skin[2])
    }
    head(-1, plan.eye, INK_HEX)
    head(1, plan.eye, INK_HEX)
    if (!sealed) drawHair(head, plan, hair, sex, appearance, stage, dir, outfit.wrap[1])
    if (gear) drawHeadgear(head, plan, gear, dir)

    const swing = (side: number) => (frame === 1 && side > 0) || (frame === 3 && side < 0)
    const lowest = plan.legs - 1
    for (let r = plan.shoulder; r <= lowest; r++) {
      for (const x of [-2, -1, 0, 1, 2]) body(x, r, outfit.chest(x, r - plan.shoulder, r === lowest))
      for (const side of [-1, 1]) {
        const hand = plan.hand - (swing(side) ? 1 : 0)
        if (r > hand || r === plan.shoulder) continue
        const x = side * 3
        if (r === hand) body(x, r, outfit.hand?.(side) ?? (side < 0 ? skin[0] : skin[1]))
        else body(x, r, outfit.arm(side, r - plan.shoulder))
      }
    }

    const footRow = plan.foot
    const legTop = plan.legs + bob
    const fullHem = outfit.hem ? Math.min(outfit.hem, footRow - plan.legs - 1) : 0
    const hem = Math.min(fullHem, footRow - legTop - 1)
    for (let r = 0; r < hem; r++) {
      const row = r === hem - 1 ? fullHem - 1 : r
      for (let x = -2; x <= 2; x++) at(x, legTop + r, outfit.skirt(x, row))
    }
    const legW = stage === 'child' ? 1 : hem ? 1 : 2
    for (const side of [-1, 1]) {
      const lift = (frame === 1 && side < 0) || (frame === 3 && side > 0) ? 1 : 0
      const foot = footRow - lift
      for (let r = legTop + hem; r < foot; r++)
        for (let w = 0; w < legW; w++) {
          const x = side * (1 + w)
          at(x, r, outfit.leg(x, r - legTop, footRow - r))
        }
      for (let w = 0; w < legW; w++) at(side * (1 + w), foot, outfit.shoe)
      if (side === dir) at(side * (1 + legW), foot, outfit.shoe)
    }

    const stick = outfit.stick === undefined ? STICK : outfit.stick
    if (stage === 'elder' && stick) {
      for (let r = plan.shoulder + 1; r <= footRow; r++) at(dir * 5, r, stick)
    }
  }

  const colored = new Map<number, string>()
  for (const key of pixels.keys()) {
    const x = key % CELL
    const y = Math.floor(key / CELL)
    for (const [dx, dy] of [
      [-1, 0],
      [1, 0],
      [0, -1],
      [0, 1],
    ]) {
      const k = (y + dy) * CELL + x + dx
      if (y + dy < FEET && y + dy >= top && !pixels.has(k)) colored.set(k, INK_HEX)
    }
  }
  for (const [key, color] of pixels) colored.set(key, color)
  return colored
}

function drawHeadgear(head: Put, plan: Plan, gear: Head, dir: number) {
  const back = -dir
  const crown = (lit: string, mid: string) => {
    for (const x of [-1, 0, 1]) head(x, 1, x < 0 ? lit : mid)
    for (const x of [-2, -1, 0, 1, 2]) head(x, plan.face, x < 0 ? lit : mid)
  }
  const cheeks = (lit: string, mid: string) => {
    for (let r = plan.face + 1; r < plan.chin; r++) {
      head(-2, r, lit)
      head(2, r, mid)
    }
  }
  switch (gear.kind) {
    case 'cap':
      crown(gear.c[0], gear.c[1])
      head(dir * 3, plan.face, gear.c[1])
      break
    case 'helmet':
      for (const x of [-1, 0, 1]) head(x, 1, x < 0 ? gear.shell[0] : x > 0 ? gear.shell[2] : gear.shell[1])
      head(-1, plan.face, gear.glass)
      for (let r = plan.face; r < plan.chin; r++) {
        head(-2, r, gear.shell[0])
        head(2, r, gear.shell[2])
      }
      break
    case 'dome':
      for (const x of [-1, 0, 1]) {
        head(x, 1, x < 0 ? gear.shell[0] : gear.shell[1])
        head(x, plan.chin, x < 0 ? gear.shell[1] : gear.shell[2])
      }
      for (let r = plan.face; r < plan.chin; r++) {
        head(-2, r, gear.shell[0])
        head(2, r, gear.shell[2])
        for (const x of [-1, 0, 1]) head(x, r, x < 0 && r === plan.face ? gear.visor[0] : gear.visor[1])
      }
      break
    case 'hood':
      crown(gear.c[0], gear.c[1])
      cheeks(gear.c[0], gear.c[1])
      break
    case 'band':
      for (const x of [-2, -1, 0, 1, 2]) head(x, plan.face, gear.c)
      if (gear.gem) head(0, plan.face, gear.gem)
      break
    case 'wreath':
      for (const x of [-2, -1, 0, 1, 2]) head(x, plan.face, gear.c[(x + 2) % gear.c.length])
      break
    case 'hat':
      if (gear.tall) for (const x of [-1, 0, 1]) head(x, 0, x < 0 ? gear.c[0] : gear.c[1])
      for (const x of [-1, 0, 1]) head(x, 1, x < 0 ? gear.c[0] : gear.c[1])
      for (const x of [-3, -2, -1, 0, 1, 2, 3]) head(x, plan.face, x < 0 ? gear.c[0] : gear.c[1])
      if (gear.plume) head(back * 2, gear.tall ? 0 : 1, gear.plume)
      break
    case 'crest':
      crown(gear.shell[0], gear.shell[1])
      cheeks(gear.shell[0], gear.shell[1])
      for (const x of [-1, 0, 1]) head(x, 0, gear.c)
      head(back * 2, 1, gear.c)
      break
    case 'mohawk':
      head(0, 0, gear.c)
      head(back, 0, gear.c)
      head(0, 1, gear.c)
      break
    case 'visor':
      for (const x of [-2, -1, 0, 1, 2]) head(x, plan.eye, gear.c)
      break
    case 'mask':
      for (const x of [-1, 0, 1]) head(x, plan.chin, x < 0 ? gear.c[0] : gear.c[1])
      head(-2, plan.eye, gear.c[0])
      head(2, plan.eye, gear.c[1])
      break
    case 'halo':
      for (const x of [-1, 0, 1]) head(x, 0, gear.c)
      break
    case 'spikes':
      for (const x of [-1, 0, 1]) head(x, 1, gear.c)
      head(-1, 0, gear.c)
      head(1, 0, gear.c)
      break
    case 'dot':
      head(0, 0, gear.c)
      break
    case 'nightcap':
      crown(gear.c[0], gear.c[1])
      head(back * 3, plan.face, gear.c[1])
      head(back * 3, plan.face + 1, gear.tip)
      break
  }
}

function drawHair(
  head: Put,
  plan: Plan,
  [lit, mid]: Pair,
  sex: HumanSex,
  appearance: number,
  stage: AgeStage,
  dir: number,
  scarf: string,
) {
  const back = -dir
  if (stage === 'elder' && appearance % 3 === 2) {
    head(-2, plan.face, lit)
    head(2, plan.face, mid)
    head(-2, plan.face + 1, lit)
    head(2, plan.face + 1, mid)
    return
  }
  for (const x of [-1, 0, 1]) head(x, 1, x < 0 ? lit : mid)
  if (stage !== 'elder' && appearance % 3 === 1) {
    head(back, 0, lit)
    head(0, 0, mid)
  }
  for (const x of [-2, -1, 0, 1, 2]) head(x, plan.face, x < 0 ? lit : mid)
  if (stage === 'child') {
    if (sex === 'female') head(back * 3, plan.face + 1, mid)
    return
  }
  const sides = (rows: number) => {
    for (let r = plan.face + 1; r < plan.face + 1 + rows; r++) {
      head(-2, r, lit)
      head(2, r, mid)
    }
  }
  if (sex === 'male') {
    switch (appearance) {
      case 2:
        break
      case 3:
        sides(1)
        head(back * 3, plan.face + 1, mid)
        break
      case 5:
        sides(1)
        head(-2, plan.eye, lit)
        head(2, plan.eye, mid)
        for (const x of [-1, 0, 1]) head(x, plan.chin, x < 0 ? lit : mid)
        break
      default:
        sides(1)
        break
    }
    return
  }
  const down = plan.chin - plan.face - 1
  switch (appearance) {
    case 0:
      sides(down)
      break
    case 1:
      sides(1)
      head(back * 3, plan.face + 1, mid)
      head(back * 3, plan.eye, mid)
      head(back * 3, plan.chin, mid)
      break
    case 2:
      sides(1)
      head(0, 0, mid)
      head(back, 0, mid)
      break
    case 3:
      for (const x of [-1, 0, 1]) head(x, 1, scarf)
      for (const x of [-2, -1, 0, 1, 2]) head(x, plan.face, scarf)
      for (let r = plan.face + 1; r < plan.chin; r++) {
        head(-2, r, scarf)
        head(2, r, scarf)
      }
      break
    case 4:
      sides(down)
      head(back * 3, plan.eye, mid)
      head(back * 3, plan.chin, mid)
      head(back * 3, plan.chin + 1, mid)
      break
    default:
      sides(1)
      break
  }
}

function drawInfant(
  put: (x: number, y: number, color: string) => void,
  top: number,
  frame: number,
  dir: number,
  skin: Tones,
  [hairLit, hairMid]: Pair,
  wrap: Pair,
  appearance: number,
) {
  const at: Put = (x, r, color) => put(16 + x, top + r, color)
  at(-1, 1, skin[0])
  at(0, 1, hairMid)
  at(1, 1, skin[2])
  if (appearance % 2) at(-1, 1, hairLit)
  at(-1, 2, INK_HEX)
  at(0, 2, skin[1])
  at(1, 2, INK_HEX)
  for (const x of [-1, 0, 1]) {
    at(x, 3, x < 0 ? wrap[0] : x > 0 ? wrap[1] : wrap[0])
    at(x, 4, x === 0 ? wrap[1] : x < 0 ? wrap[0] : wrap[1])
  }
  at(-2, frame === 1 || frame === 2 ? 2 : 3, skin[0])
  at(2, frame === 2 || frame === 3 ? 2 : 3, skin[1])
  at(-1, 5, frame === 1 ? wrap[0] : skin[0])
  at(1, 5, frame === 3 ? wrap[1] : skin[1])
  if (frame === 0) at(dir * 2, 5, skin[2])
}
