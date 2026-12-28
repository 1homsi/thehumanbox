import * as THREE from 'three'
import {
  HUMAN_APPEARANCES,
  HUMAN_ATLAS_CELL as CELL,
  HUMAN_ATLAS_COLS,
  HUMAN_FEET_ROW,
  HUMAN_HAND_ROW,
  HUMAN_HEIGHT,
  HUMAN_SEX_ORDER,
  HUMAN_STAGE_ORDER,
  type AgeStage,
} from '../character-visuals'
import { peopleLabelSource } from '../cf/picking'
import { eraOfColumn } from '../pixel-art/people/atlas'
import { GREY_HAIR, HAIR, INK_HEX, mix, SKIN } from '../pixel-art/people/colours'
import { professionMarks } from '../cf/people/profession-marks'
import { workActivity } from '../activity-visuals'
import { figureCell } from '../pixel-art/people/figure'
import { exposedLayer } from './bridge'
import { pickUniforms, retire, uniforms, COMMON } from './materials'
import { faceCorners, meshVoxels } from './mesher'

/** Rows of the figure, counted from the top of the head (see `PLAN` in `figure.ts`). */
const ROWS: Record<
  Exclude<AgeStage, 'infant'>,
  { face: number; eye: number; chin: number; legs: number; foot: number }
> = {
  adult: { face: 2, eye: 4, chin: 5, legs: 11, foot: 15 },
  teen: { face: 2, eye: 4, chin: 5, legs: 10, foot: 13 },
  elder: { face: 2, eye: 4, chin: 5, legs: 10, foot: 13 },
  child: { face: 2, eye: 3, chin: 4, legs: 7, foot: 9 },
}

const HEAD = 0
const BODY = 1
const ARM_L = 2
const ARM_R = 3
const LEG_L = 4
const LEG_R = 5
/** Held out still in front (a fishing rod), and what bobs on the water at the end of it. */
const HELD = 6
const FLOAT = 7
/** The same, lying on the water however high the fisher stands. */
const AFLOAT = 8
/** How far to the side the rod is held. */
const ASIDE = 3

type Paint = (part: number, x: number, up: number, z: number, c: number) => void
const N = 40

/** Voxels of each part, keyed by place, coloured 0xRRGGBB + 1; `up` counts from the soles, +z is forward. */
class Parts {
  readonly vox: Map<number, number>[] = Array.from({ length: 6 }, () => new Map())
  readonly pivot = [0, 0, 0, 0, 0, 0]
  readonly put: Paint = (part, x, up, z, c) => {
    if (c > 0 && up >= 0) this.vox[part].set((up * N + z + 20) * N + x + 20, c)
  }
  has = (part: number, x: number, up: number, z: number) => this.vox[part].has((up * N + z + 20) * N + x + 20)

  /** `swell` grows it a hair, so clothes and hats sit on the figure rather than in it. */
  geometry(swell = 0): THREE.BufferGeometry {
    const pos: number[] = []
    const nor: number[] = []
    const col: number[] = []
    const joint: number[] = []
    const idx: number[] = []
    this.vox.forEach((vox, part) => {
      if (!vox.size) return
      const get = (x: number, y: number, z: number) =>
        x < 0 || z < 0 || y < 0 || x >= N || z >= N ? undefined : vox.get((y * N + z) * N + x)
      let high = 0
      for (const k of vox.keys()) high = Math.max(high, Math.floor(k / N / N))
      meshVoxels(
        [N, high + 1, N],
        (x, y, z) => get(x, y, z) !== undefined,
        (x, y, z) => get(x, y, z)!,
        (axis, sign, x, y, z, du, dv, key) => {
          const b = pos.length / 3
          const c = key - 1
          for (const p of faceCorners(axis, sign, x, y, z, du, dv).p) {
            pos.push((p[0] - 20.5) * (1 + swell), p[1] + swell, (p[2] - 20.5) * (1 + swell))
            nor.push(axis === 0 ? sign * 127 : 0, axis === 1 ? 127 : 0, axis === 2 ? sign * 127 : 0, 0)
            col.push(c >> 16, (c >> 8) & 255, c & 255, 255)
            joint.push(part, this.pivot[part])
          }
          idx.push(b, b + 1, b + 2, b, b + 2, b + 3)
        },
      )
    })
    const g = new THREE.BufferGeometry()
    g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3))
    g.setAttribute('normal', new THREE.BufferAttribute(new Int8Array(nor), 4, true))
    g.setAttribute('aCol', new THREE.BufferAttribute(new Uint8Array(col), 4, true))
    g.setAttribute('aJoint', new THREE.Float32BufferAttribute(joint, 2))
    g.setIndex(idx)
    return g
  }
}

const hexOf = (c: string) => parseInt(c.slice(1), 16) + 1
const apart = (a: number, b: number) => {
  const d = (s: number) => (((a - 1) >> s) & 255) - (((b - 1) >> s) & 255)
  return Math.hypot(d(16), d(8), d(0))
}
/** The colour most of these are close to: flat art shades one cloth in three tones, a solid takes one. */
function mainOf(colours: number[], skip = 0): number {
  let best = 0
  let most = 0
  for (const c of colours) {
    if (c <= 0 || (skip && apart(c, skip) < 60)) continue
    let n = 0
    for (const d of colours) if (d > 0 && apart(c, d) < 85) n++
    if (n > most) {
      most = n
      best = c
    }
  }
  return best
}

const stageOf = (row: number) =>
  HUMAN_STAGE_ORDER[Math.floor(row / HUMAN_APPEARANCES) % HUMAN_STAGE_ORDER.length]

/**
 * A person as a small jointed figure, designed from the same drawing the map shows (`figureCell`): the same
 * skin, hair, hat and clothes on a round head, a chest, and arms and legs that swing.
 */
function buildFigure(row: number, era: number): THREE.BufferGeometry {
  const appearance = row % HUMAN_APPEARANCES
  const stage = stageOf(row)
  const sex = HUMAN_SEX_ORDER[Math.floor(row / HUMAN_APPEARANCES / HUMAN_STAGE_ORDER.length)]
  const cell = figureCell(sex, stage, appearance, era, 0, 0)
  const tall = HUMAN_HEIGHT[stage]
  const top = HUMAN_FEET_ROW - tall
  const at = (x: number, r: number) => {
    const c = cell.get((top + r) * CELL + 16 + x)
    return c === undefined ? 0 : c === INK_HEX ? -1 : hexOf(c)
  }
  const parts = new Parts()
  const put = (part: number, x: number, r: number, z: number, c: number) =>
    parts.put(part, x, tall - 1 - r, z, c)
  const skin = hexOf(mix(SKIN[appearance][0], SKIN[appearance][1], 0.45))
  const hairTones = stage === 'elder' ? GREY_HAIR[appearance % 2] : HAIR[appearance]
  const hair = hexOf(mix(hairTones[0], hairTones[1], 0.4))
  const EYE = 0x33241d + 1

  if (stage === 'infant') {
    const wrap = mainOf([-1, 0, 1].flatMap((x) => [at(x, 3), at(x, 4)]))
    for (let r = 0; r < tall; r++)
      for (let x = -1; x <= 1; x++)
        for (let z = -1; z <= 1; z++)
          put(
            BODY,
            x,
            r,
            z,
            r === 0 ? 0 : r === 1 ? hair : r === 2 ? (z === 1 && x !== 0 ? EYE : skin) : wrap,
          )
    return parts.geometry()
  }

  const P = ROWS[stage]
  const hand = HUMAN_HAND_ROW[stage]
  const lean = stage === 'elder' ? 1 : 0
  const h = (x: number, r: number) => at(x + lean, r)
  const across = (r: number, half: number) => {
    const out: number[] = []
    for (let x = -half; x <= half; x++) out.push(h(x, r))
    return out
  }
  // ---- head: skin in front; hair or whatever is worn on top, down the sides and all of the back.
  const crown = mainOf(across(1, 1)) || hair
  const brow = mainOf(across(P.face, 2)) || crown
  const bald = apart(crown, skin) < 60
  const cap = bald ? hair : crown
  const spike = mainOf(across(0, 2))
  if (spike)
    for (const x of [-1, 0, 1]) for (const z of [-1, 0, 1]) if (h(x, 0) > 0) put(HEAD, x, 0, z, spike)
  for (let r = 1; r <= P.chin; r++) {
    const half = 2
    for (let x = -half; x <= half; x++)
      for (let z = -half; z <= half; z++) {
        const rim = Math.max(Math.abs(x), Math.abs(z)) === half
        const corner = Math.abs(x) + Math.abs(z) === half * 2
        if (corner || (r === 1 && rim)) continue
        let c = skin
        if (r === 1) c = bald ? skin : crown
        else if (r === P.face) c = bald && z > -1 ? skin : brow
        else if (z === half) {
          const drawn = h(x, r)
          if (r === P.eye && Math.abs(x) === 1) c = EYE
          else if (drawn > 0 && apart(drawn, skin) > 110 && Math.abs(x) < 2) c = drawn
        } else if (z < 0 || Math.abs(x) === half) {
          const side = h(x < 0 ? -2 : 2, r)
          const worn = side > 0 && apart(side, skin) > 75
          if (z < 0 && (r < P.chin || sex === 'female')) c = worn ? mainOf([side, side]) : cap
          else if (worn && z < 2) c = side
        }
        put(HEAD, x, r, z, c)
      }
  }
  // What sticks out past the head: a brim runs all round, a plait hangs behind, a peak points forward.
  for (let r = 0; r <= P.chin + 1; r++) {
    const l = h(-3, r)
    const rr = h(3, r)
    if (l > 0 && rr > 0 && r <= P.face) {
      for (let x = -3; x <= 3; x++)
        for (let z = -3; z <= 3; z++)
          if (Math.max(Math.abs(x), Math.abs(z)) === 3 && Math.abs(x) + Math.abs(z) < 6) put(HEAD, x, r, z, l)
    } else if (l > 0 && apart(l, skin) > 60) for (const x of [-1, 0, 1]) put(HEAD, x, r, -3, l)
    else if (rr > 0 && r === P.face) for (const x of [-1, 0, 1]) put(HEAD, x, r, 3, rr)
  }
  parts.pivot[HEAD] = tall - P.chin - 1

  // ---- body: one cloth, with what crosses the chest kept in front and what goes round kept all round.
  const chest: number[] = []
  for (let r = P.chin + 1; r < P.legs; r++) for (let x = -2; x <= 2; x++) chest.push(at(x, r))
  const cloth = mainOf(chest, skin) || skin
  const garment = (r: number, main: number, x: number, z: number, front: number) => {
    const rowMain = mainOf([-2, -1, 0, 1, 2].map((k) => at(k, r)))
    const band = rowMain > 0 && apart(rowMain, main) > 85
    if (band) return rowMain
    const drawn = at(x, r)
    return z === front && drawn > 0 && apart(drawn, main) > 95 && Math.abs(x) < 2 ? drawn : main
  }
  for (let r = P.chin + 1; r < P.legs; r++)
    for (let x = -2; x <= 2; x++) for (let z = -1; z <= 1; z++) put(BODY, x, r, z, garment(r, cloth, x, z, 1))
  // Below the belt a filled middle column is a skirt or a robe; otherwise it is the gap between the legs.
  let hem = P.legs
  while (hem < P.foot && at(0, hem) > 0) hem++
  const skirt: number[] = []
  for (let r = P.legs; r < hem; r++) for (let x = -2; x <= 2; x++) skirt.push(at(x, r))
  const drape = mainOf(skirt)
  for (let r = P.legs; r < hem; r++)
    for (let x = -2; x <= 2; x++)
      for (let z = -2; z <= 2; z++)
        if (Math.abs(x) + Math.abs(z) < 4) put(BODY, x, r, z, garment(r, drape, x, z, 2))

  for (const side of [-1, 1]) {
    const arm = side < 0 ? ARM_L : ARM_R
    const leg = side < 0 ? LEG_L : LEG_R
    for (let r = P.chin + 1; r <= hand; r++) {
      const c = r === P.chin + 1 ? cloth : at(side * 3, r)
      for (const z of [-1, 0]) put(arm, side * 3, r, z, r === hand ? skin : c > 0 ? c : cloth)
    }
    parts.pivot[arm] = tall - (P.chin + 1) - 0.5
    const cuts: number[] = []
    for (let r = hem; r < P.foot; r++) cuts.push(at(side, r), at(side * 2, r))
    const trouser = mainOf(cuts) || skin
    const shoe = at(side, P.foot) > 0 ? at(side, P.foot) : trouser
    for (let r = P.legs; r <= P.foot; r++) {
      const c = r === P.foot ? shoe : at(side, r) > 0 && r >= hem ? at(side, r) : trouser
      for (const x of [side, side * 2])
        for (let z = -1; z <= (r === P.foot ? 1 : 0); z++) put(leg, x, r, z, c)
    }
    parts.pivot[leg] = tall - P.legs
  }
  // An elder's stick.
  const stick = at(5, P.foot)
  if (stage === 'elder' && stick > 0) for (let r = hand - 1; r <= P.foot + 1; r++) put(ARM_R, 3, r, 1, stick)
  return parts.geometry()
}

const GOLD = 0xf2c44e + 1

/** What someone wears for their trade (the map's own marks, made round), and a chief's crown. */
function buildHat(trade: string, stage: AgeStage): THREE.BufferGeometry | null {
  const parts = new Parts()
  const tall = HUMAN_HEIGHT[stage]
  const P = ROWS[stage === 'infant' ? 'child' : stage]
  parts.pivot[HEAD] = tall - P.chin - 1
  const put = (part: number, x: number, r: number, z: number, c: number) =>
    parts.put(part, x, tall - 1 - r, z, c)
  if (trade === 'chief') {
    for (let x = -2; x <= 2; x++)
      for (let z = -2; z <= 2; z++) {
        const rim = Math.max(Math.abs(x), Math.abs(z)) === 2
        if (!rim || Math.abs(x) + Math.abs(z) === 4) continue
        put(HEAD, x, 0, z, GOLD)
        if (x === 0 || z === 0) put(HEAD, x, -1, z, GOLD)
      }
    return parts.geometry(0.05)
  }
  const { worn } = professionMarks(trade, 3)
  if (!worn.length) return null
  for (const m of worn) {
    const c = hexOf(m.color)
    for (let y = m.y; y < m.y + m.h; y++)
      for (let x = m.x; x < m.x + m.w; x++) {
        const r = y + 1
        if (m.y > 4) {
          // A vest or an apron.
          for (const z of [-1, 0, 1]) if (r < P.legs) put(BODY, x, r, z, c)
        } else if (m.w >= 5) {
          const half = (m.w - 1) >> 1
          for (let z = -half; z <= half; z++) if (Math.abs(x) + Math.abs(z) < half * 2) put(HEAD, x, r, z, c)
        } else put(HEAD, x, r, parts.has(HEAD, x, tall - 1 - r, 2) ? 2 : 0, c)
      }
  }
  return parts.geometry(0.07)
}

const WOOD = 0x8a5f3a + 1
const STEEL = 0xaeb9c2 + 1
/** Tools by what someone is doing: `[forward, up]` from the hand, handle first. */
const TOOL: Record<string, (put: (z: number, y: number, c: number) => void) => void> = {
  chop: (put) => {
    for (let z = -1; z <= 6; z++) put(z, 0, WOOD)
    for (const z of [5, 6]) for (const y of [-1, -2]) put(z, y, STEEL)
  },
  mine: (put) => {
    for (let z = -1; z <= 6; z++) put(z, 0, WOOD)
    for (const y of [-2, -1, 0, 1, 2]) put(Math.abs(y) === 2 ? 5 : 6, y, STEEL)
  },
  build: (put) => {
    for (let z = -1; z <= 4; z++) put(z, 0, WOOD)
    for (const z of [4, 5]) for (const y of [-1, 0, 1]) put(z, y, STEEL)
  },
  till: (put) => {
    for (let z = -2; z <= 8; z++) put(z, 0, WOOD)
    for (const y of [-1, -2]) put(8, y, STEEL)
  },
  dig: (put) => {
    for (let z = -2; z <= 6; z++) put(z, 0, WOOD)
    for (const z of [7, 8, 9]) for (const y of [0, -1]) put(z, y, STEEL)
  },
  hunt: (put) => {
    for (let z = -6; z <= 8; z++) put(z, 0, WOOD)
    for (const z of [9, 10]) put(z, 0, STEEL)
  },
  study: (put) => {
    for (const z of [1, 2, 3]) for (const y of [0, 1, 2]) put(z, y, y === 1 ? 0xf3ead2 + 1 : 0x8b3f36 + 1)
  },
  drink: (put) => {
    for (const z of [1, 2]) for (const y of [0, 1]) put(z, y, 0xb0713f + 1)
  },
}
TOOL.craft = TOOL.build
TOOL.farm = TOOL.gather = TOOL.till
TOOL.fight = TOOL.hunt
/** How high the working arm goes, 0 to 1 (1 is a full swing). */
const EFFORT: Partial<Record<string, number>> = {
  study: 0.5,
  drink: 0.7,
  eat: 0.7,
  talk: 0.35,
  cook: 0.5,
  dance: 1,
  rest: 0,
}

/** Wood or stone carried on the back. */
function buildPack(stone: boolean, stage: AgeStage): THREE.BufferGeometry | null {
  if (stage === 'infant') return null
  const parts = new Parts()
  const up = HUMAN_HEIGHT[stage] - ROWS[stage].legs
  for (let x = -2; x <= 2; x++)
    for (let y = 0; y < 3; y++)
      for (const z of [-3, -2]) {
        if (stone && Math.abs(x) === 2) continue
        parts.put(
          BODY,
          x,
          up + y,
          z,
          (stone ? [0x9a948a, 0x857f76] : [0x9a6a3e, 0x7c5230])[(y + (stone ? x & 1 : 0)) & 1] + 1,
        )
      }
  return parts.geometry(0.02)
}

/** Arm angle of someone fishing: held out over the water, not swinging (see `POSE`). */
const CAST = 1.15
/** How far out the float lies, in map pixels. */
const REACH = 15

/** Whether a float `d` pixels out from someone facing `yaw` lies on water: the rod is held to one side. */
const overWater = (
  x: number,
  z: number,
  yaw: number,
  d: number,
  heightAt: (x: number, z: number) => number,
) =>
  heightAt(x + Math.sin(yaw) * d + Math.cos(yaw) * ASIDE, z + Math.cos(yaw) * d - Math.sin(yaw) * ASIDE) <
  -2.4

/** A thin rod bent up over the water, its line, and a float on it; `end` says what hangs there. */
function buildRod(end: 'dry' | 'float' | 'fish', stage: AgeStage): THREE.BufferGeometry | null {
  if (stage === 'infant') return null
  const tall = HUMAN_HEIGHT[stage]
  const shoulder = tall - (ROWS[stage].chin + 1) - 0.5
  const arm = HUMAN_HAND_ROW[stage] - ROWS[stage].chin - 0.5
  const y0 = shoulder - Math.cos(CAST) * arm
  const z0 = Math.sin(CAST) * arm - 0.5
  const pieces: THREE.BoxGeometry[] = []
  const joints: number[] = []
  const box = (part: number, x: number, y: number, z: number, w: number, h: number, d: number, c: number) => {
    const g = new THREE.BoxGeometry(w, h, d).translate(x, y, z)
    g.userData.c = c
    pieces.push(g)
    joints.push(part)
  }
  const steps = 11
  let tip = 0
  let lower = { piece: -1, part: FLOAT, below: 0 }
  for (let i = -2; i <= steps; i++) {
    const k = i / steps
    const y = y0 + k * 7 - k * k * 1.5
    const thick = 0.8 - Math.max(0, k) * 0.4
    box(
      HELD,
      ASIDE,
      y,
      z0 + k * (REACH - z0),
      thick,
      thick + 0.25,
      (REACH - z0) / steps + 0.05,
      i < 1 ? 0x5d3d24 : 0x8a5f3a,
    )
    tip = y
  }
  if (end !== 'dry') {
    const low = end === 'fish' ? tip - 6 : -2.4
    // The line: its top stays on the rod, its lower end goes with what hangs there.
    box(HELD, ASIDE, (tip + low) / 2, REACH, 0.22, tip - low, 0.22, 0xe9e4d4)
    const line = joints.length - 1
    lower = { piece: line, part: end === 'float' ? AFLOAT : FLOAT, below: (tip + low) / 2 }
    if (end === 'float') {
      box(AFLOAT, ASIDE, -2.1, REACH, 1.5, 0.9, 1.5, 0xd8412f)
      box(AFLOAT, ASIDE, -2.8, REACH, 1.5, 0.7, 1.5, 0xf4efe2)
    } else {
      box(FLOAT, ASIDE, low - 1.6, REACH, 1, 3.4, 1.8, 0x8fb4c4)
      box(FLOAT, ASIDE, low - 3.8, REACH, 0.8, 1, 2.8, 0x6f9fb0)
    }
  }
  const g = new THREE.BufferGeometry()
  const pos: number[] = []
  const nor: number[] = []
  const col: number[] = []
  const joint: number[] = []
  const idx: number[] = []
  pieces.forEach((p, i) => {
    const b = pos.length / 3
    const c = p.userData.c as number
    pos.push(...p.getAttribute('position').array)
    const n = p.getAttribute('normal').array
    for (let v = 0; v < 24; v++) {
      nor.push(n[v * 3] * 127, n[v * 3 + 1] * 127, n[v * 3 + 2] * 127, 0)
      col.push(c >> 16, (c >> 8) & 255, c & 255, 255)
      const hangs = i === lower.piece && p.getAttribute('position').getY(v) < lower.below
      joint.push(hangs ? lower.part : joints[i], 0)
    }
    for (const k of p.getIndex()!.array) idx.push(b + k)
  })
  g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3))
  g.setAttribute('normal', new THREE.BufferAttribute(new Int8Array(nor), 4, true))
  g.setAttribute('aCol', new THREE.BufferAttribute(new Uint8Array(col), 4, true))
  g.setAttribute('aJoint', new THREE.Float32BufferAttribute(joint, 2))
  g.setIndex(idx)
  return g
}

function buildTool(kind: string, stage: AgeStage): THREE.BufferGeometry | null {
  const tool = TOOL[kind]
  if (!tool || stage === 'infant') return null
  const parts = new Parts()
  const tall = HUMAN_HEIGHT[stage]
  const up = tall - 1 - HUMAN_HAND_ROW[stage]
  parts.pivot[ARM_R] = tall - (ROWS[stage].chin + 1) - 0.5
  tool((z, y, c) => {
    parts.put(ARM_R, 3, up + y, z, c)
    if (kind === 'study' || kind === 'drink') parts.put(ARM_R, 2, up + y, z, c)
  })
  return parts.geometry(0.04)
}

/** Swings a figure's limbs. `iGait`: stride angle, how much it is walking, how busy its hands are (from 2 up: fishing,
 * 4 plus the height above the water), a seed. */
const POSE = /* glsl */ `
attribute vec2 aJoint;
attribute vec4 iGait;
uniform float uTimeV;
vec3 pose(vec3 p, bool isPoint) {
  float part = floor(aJoint.x + .5), s = sin(iGait.x) * iGait.y, a = 0., turn = 0.;
  if (part > 5.5) a = 0.;
  else if (part > 3.5) a = (part > 4.5 ? s : -s) * .85;
  else if (part > 1.5) {
    a = (part > 2.5 ? -s : s) * .8;
    if (part > 2.5) a = mix(a, -1.35 - .65 * sin(uTimeV * 7. + iGait.w), min(1., iGait.z) * (1. - iGait.y));
    // Fishing: the arm is held out, still.
    if (part > 2.5 && iGait.z > 1.5) a = mix(-s * .8, -1.15 + .03 * sin(uTimeV * 1.3 + iGait.w), 1. - iGait.y);
  } else if (part < .5) turn = sin(uTimeV * .45 + iGait.w * 3.) * .38 * (1. - iGait.y);
  vec3 o = vec3(0., aJoint.y, 0.);
  if (isPoint) p -= o;
  float c = cos(a), n = sin(a);
  p = vec3(p.x, c * p.y - n * p.z, n * p.y + c * p.z);
  c = cos(turn); n = sin(turn);
  p = vec3(c * p.x + n * p.z, p.y, -n * p.x + c * p.z);
  if (isPoint) {
    p += o;
    p.y += abs(cos(iGait.x)) * .7 * iGait.y;
    if (part > 7.5) p.y -= iGait.z - 4.;
    if (part > 6.5) p.y += .35 * sin(uTimeV * 1.9 + iGait.w);
    if (part < 3.5) p.y += .22 * sin(uTimeV * 1.7 + iGait.w * 2.) * (1. - iGait.y) * step(.5, p.y);
  }
  return p;
}
`

type Shader = Parameters<THREE.Material['onBeforeCompile']>[0]

function patch(shader: Shader, lit: boolean) {
  shader.uniforms.uTimeV = uniforms.uTime
  shader.vertexShader =
    POSE +
    (lit
      ? 'attribute vec4 aCol; attribute float iSolid; varying float vSolid; varying vec3 vCol, vCell, vCellN, vWorldP;\n'
      : '') +
    shader.vertexShader
      .replace('#include <beginnormal_vertex>', 'vec3 objectNormal = pose(normal, false);')
      .replace(
        '#include <begin_vertex>',
        `vec3 transformed = pose(position, true);
        ${lit ? 'vSolid = iSolid; vCol = aCol.rgb; vCell = position + .5; vCellN = normal; vWorldP = (instanceMatrix * vec4(transformed, 1.)).xyz;' : ''}`,
      )
}

/** The parts of a figure's geometry that every copy of it draws with. */
const SHARED = ['position', 'normal', 'aCol', 'aJoint']

interface Walker {
  x: number
  z: number
  yaw: number
  stride: number
  walk: number
  seen: number
  /** Where to turn while standing at work, and when that was last looked up. */
  face: number
  faceAt: number
  job: string
  wet: boolean
}

interface Look {
  mesh: THREE.InstancedMesh
  gait: THREE.InstancedBufferAttribute
  id: THREE.InstancedBufferAttribute
  /** 1, or less for someone faded out of the current focus. */
  solid: THREE.InstancedBufferAttribute
  n: number
}

/** Everyone near the camera as jointed figures: they face the way they walk and swing their limbs as they go. */
export class Folk {
  readonly root = new THREE.Group()
  private readonly looks = new Map<string, Look | null>()
  private readonly walkers = new Map<string, Walker>()
  private readonly material = new THREE.MeshLambertMaterial()
  private readonly depth = new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking })
  private readonly m4 = new THREE.Matrix4()
  private readonly blobs: THREE.InstancedMesh
  /** Who each figure's pick number (from 1) is. */
  readonly ids: string[] = []
  /** Draws each figure as its number, for clicks. */
  readonly pickMaterial = new THREE.ShaderMaterial({
    uniforms: { ...pickUniforms, uTimeV: uniforms.uTime },
    vertexShader:
      POSE +
      `attribute float iId; uniform vec2 uAt; varying vec4 vHit;
      void main() {
        vec4 w = instanceMatrix * vec4(pose(position, true), 1.);
        vec2 at = instanceMatrix[3].xz - uAt;
        vHit = vec4(at, at.y, iId);
        gl_Position = projectionMatrix * viewMatrix * w;
      }`,
    fragmentShader: 'varying vec4 vHit; void main() { gl_FragColor = vHit; }',
  })
  /** Figures still allowed to be built this frame. */
  private budget = 0
  /** Someone is still waiting for their figure. */
  owed = false
  private stamp = 0
  private last = 0

  constructor() {
    this.material.onBeforeCompile = (shader) => {
      Object.assign(shader.uniforms, uniforms)
      patch(shader, true)
      shader.fragmentShader =
        COMMON +
        'varying vec3 vCol; varying float vSolid;\n' +
        shader.fragmentShader
          .replace(
            '#include <color_fragment>',
            'if (screenHash() >= uMorph * vSolid) discard;\ndiffuseColor.rgb = voxelise(vCol, .7);',
          )
          .replace(
            '#include <opaque_fragment>',
            // A little lighter than the land's shade: a face must read even with the sun behind it.
            'outgoingLight = finish(vCol, mix(outgoingLight, vCol, .4), 0., 0.);\n#include <opaque_fragment>',
          )
    }
    this.depth.onBeforeCompile = (shader) => patch(shader, false)
    const disc = new THREE.CircleGeometry(4.2, 10).rotateX(-Math.PI / 2)
    this.blobs = new THREE.InstancedMesh(
      disc,
      new THREE.MeshBasicMaterial({ color: 0x0c1410, transparent: true, opacity: 0.3, depthWrite: false }),
      512,
    )
    this.blobs.frustumCulled = false
    this.blobs.renderOrder = 1
    this.root.add(this.blobs)
  }

  dispose() {
    for (const l of this.looks.values()) {
      if (!l) continue
      l.mesh.geometry.dispose()
      l.mesh.dispose()
    }
    this.blobs.dispose()
    this.material.dispose()
    this.pickMaterial.dispose()
    this.depth.dispose()
  }

  update(
    now: number,
    pop: number,
    shadows: boolean,
    heightAt: (x: number, z: number) => number,
    inView: (x: number, z: number) => boolean,
  ) {
    for (const l of this.looks.values()) if (l) l.n = 0
    const src = peopleLabelSource()
    const body = exposedLayer('people')?.layer
    const dt = Math.min(0.1, (now - this.last) / 1000)
    this.last = now
    this.stamp++
    this.owed = false
    this.ids.length = 0
    this.root.visible = uniforms.uMorph.value > 0
    this.budget = 3
    if (!src || !body) return
    let blobs = 0
    for (let j = 0; j < src.orgs.length && j < body.count; j++) {
      const x = src.px[j]
      const z = src.py[j]
      if (src.hidden[j] === 1 || !inView(x, z)) continue
      const id = src.orgs[j].id
      let w = this.walkers.get(id)
      if (!w)
        this.walkers.set(
          id,
          (w = {
            x,
            z,
            yaw: (src.phase[j] % 7) * 0.2 - 0.6,
            stride: 0,
            walk: 0,
            seen: 0,
            face: NaN,
            faceAt: -Infinity,
            job: '',
            wet: false,
          }),
        )
      const dx = x - w.x
      const dz = z - w.z
      const gone = Math.hypot(dx, dz)
      const fresh = w.seen === this.stamp - 1
      w.seen = this.stamp
      w.x = x
      w.z = z
      const stepping = fresh && gone > 0.004 && gone < 12
      w.walk += ((stepping ? 1 : 0) - w.walk) * Math.min(1, dt * (stepping ? 12 : 7))
      if (stepping) {
        w.stride += Math.min(gone * 0.62, dt * 16)
        let turn = Math.atan2(dx, dz) - w.yaw
        turn = Math.atan2(Math.sin(turn), Math.cos(turn))
        w.yaw += turn * Math.min(1, dt * 9)
      }
      const frame = body.frame[j]
      const row = Math.floor(frame / HUMAN_ATLAS_COLS)
      const era = Math.max(0, eraOfColumn(frame % HUMAN_ATLAS_COLS))
      const org = src.orgs[j]
      const stage = stageOf(row)
      const flags = src.labelFlags?.[j] ?? 0
      const doing =
        (flags & 16) !== 0 ? 'build' : (flags & 4) !== 0 ? (workActivity(org.thought ?? '', false) ?? '') : ''
      const fishing = doing === 'fish' && w.walk < 0.3
      const busy = fishing
        ? 4 + Math.max(-2, heightAt(x, z) * pop - 3 * (1 - pop))
        : doing
          ? (EFFORT[doing] ?? 1)
          : 0
      if (doing !== w.job) Object.assign(w, { job: doing, faceAt: -Infinity })
      if (doing && w.walk < 0.3) {
        if (now - w.faceAt > 1500) {
          w.faceAt = now
          w.face = this.faceFor(doing, w, j, src, heightAt)
          w.wet = doing === 'fish' && w.face === w.face
        }
        if (w.face === w.face) {
          const turn = w.face - w.yaw
          w.yaw += Math.atan2(Math.sin(turn), Math.cos(turn)) * Math.min(1, dt * 5)
        }
      }
      this.m4.makeRotationY(w.yaw)
      const y = heightAt(x, z) * pop
      this.m4.setPosition(x, y, z)
      const num = this.ids.push(id)
      const solid = (body.color[j] & 255) / 255
      const add = (key: string, make: () => THREE.BufferGeometry | null) => {
        const look = this.look(key, make)
        if (!look) return
        const n = look.n++
        look.mesh.setMatrixAt(n, this.m4)
        look.gait.setXYZW(n, w!.stride, w!.walk, busy, src.phase[j] % 97)
        look.id.setX(n, num)
        look.solid.setX(n, solid)
      }
      add(`${row}|${era}`, () => buildFigure(row, era))
      const trade = src.chiefs?.has(id) ? 'chief' : (flags & 16) !== 0 ? 'construction' : org.specialty
      if (trade && stage !== 'infant') add(`hat|${trade}|${stage}`, () => buildHat(trade, stage))
      if (org.carrying > 0) {
        const stone = org.carrying_type === 2
        add(`pack|${stone}|${stage}`, () => buildPack(stone, stage))
      }
      if (doing === 'fish') {
        // Nothing hangs from the rod until it has swung out over the water.
        const out = fishing && w.wet && overWater(x, z, w.yaw, REACH, heightAt)
        const end = !out ? 'dry' : /caught/.test(org.thought ?? '') ? 'fish' : 'float'
        if (fishing) add(`rod|${end}|${stage}`, () => buildRod(end, stage))
      } else if (doing) add(`tool|${doing}|${stage}`, () => buildTool(doing, stage))
      if (!shadows && blobs < 512) {
        this.m4.makeTranslation(x, y + 0.3, z)
        this.blobs.setMatrixAt(blobs++, this.m4)
      }
    }
    this.blobs.count = blobs
    this.blobs.visible = blobs > 0
    this.blobs.instanceMatrix.needsUpdate = blobs > 0
    for (const l of this.looks.values()) {
      if (!l) continue
      l.mesh.count = l.n
      l.mesh.visible = l.n > 0
      if (!l.n) continue
      l.mesh.instanceMatrix.needsUpdate = true
      l.gait.needsUpdate = true
      l.id.needsUpdate = true
      l.solid.needsUpdate = true
    }
    if (this.stamp % 600 === 0)
      for (const [id, w] of this.walkers) if (w.seen < this.stamp - 300) this.walkers.delete(id)
  }

  /** The way someone at work should turn: a fisher to the water, a woodcutter to the tree, talkers to each other. */
  private faceFor(
    doing: string,
    w: { x: number; z: number; yaw: number },
    self: number,
    src: NonNullable<ReturnType<typeof peopleLabelSource>>,
    heightAt: (x: number, z: number) => number,
  ): number {
    if (doing === 'fish') {
      let best = NaN
      let least = Infinity
      for (let k = 0; k < 16; k++) {
        const a = (k * Math.PI) / 8
        const wet = (d: number) => overWater(w.x, w.z, a, d, heightAt)
        if (!wet(REACH)) continue
        const turn = Math.abs(Math.atan2(Math.sin(a - w.yaw), Math.cos(a - w.yaw)))
        // Water right in front of the feet beats a pond across the bank.
        const cost = turn * 0.3 + (wet(9) ? 0 : 1)
        if (cost < least) {
          least = cost
          best = a
        }
      }
      return best
    }
    let near = NaN
    let reach = 26
    const look = (x: number, z: number) => {
      const d = Math.hypot(x - w.x, z - w.z)
      if (d < 1 || d >= reach) return
      reach = d
      near = Math.atan2(x - w.x, z - w.z)
    }
    if (doing === 'talk') {
      for (let k = 0; k < src.orgs.length; k++)
        if (k !== self && src.hidden[k] !== 1) look(src.px[k], src.py[k])
    } else {
      const layer = exposedLayer(doing === 'chop' ? 'trees' : doing === 'build' ? 'buildings' : '')?.layer
      if (layer) for (let k = 0; k < layer.count; k++) look(layer.x[k], layer.y[k] + layer.h[k] / 2)
    }
    return near
  }

  private look(key: string, make: () => THREE.BufferGeometry | null): Look | null {
    const old = this.looks.get(key)
    if (old === null) return null
    if (old && old.n < old.mesh.instanceMatrix.count) return old
    const cap = old ? old.mesh.instanceMatrix.count * 2 : 8
    if (!old && this.budget-- <= 0) {
      this.owed = true
      return null
    }
    const base = old?.mesh.geometry ?? make()
    if (!base) {
      this.looks.set(key, null)
      return null
    }
    const g = new THREE.BufferGeometry()
    for (const name of SHARED) g.setAttribute(name, base.getAttribute(name))
    g.setIndex(base.getIndex())
    const gait = new THREE.InstancedBufferAttribute(new Float32Array(cap * 4), 4)
    g.setAttribute('iGait', gait)
    const id = new THREE.InstancedBufferAttribute(new Float32Array(cap), 1)
    g.setAttribute('iId', id)
    const solid = new THREE.InstancedBufferAttribute(new Float32Array(cap), 1)
    g.setAttribute('iSolid', solid)
    const mesh = new THREE.InstancedMesh(g, this.material, cap)
    mesh.customDepthMaterial = this.depth
    mesh.castShadow = mesh.receiveShadow = true
    mesh.frustumCulled = false
    const next: Look = { mesh, gait, id, solid, n: 0 }
    if (old) {
      ;(mesh.instanceMatrix.array as Float32Array).set(old.mesh.instanceMatrix.array as Float32Array)
      ;(gait.array as Float32Array).set(old.gait.array as Float32Array)
      ;(id.array as Float32Array).set(old.id.array as Float32Array)
      ;(solid.array as Float32Array).set(old.solid.array as Float32Array)
      next.n = old.n
      this.root.remove(old.mesh)
      old.mesh.dispose()
      retire(old.mesh.geometry, SHARED)
    }
    this.root.add(mesh)
    this.looks.set(key, next)
    return next
  }
}
