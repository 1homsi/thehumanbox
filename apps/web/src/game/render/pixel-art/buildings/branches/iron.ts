import { Art, C, ROOF, WALL, finish, gable, isLit, rows, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { earlyRoof } from '../homes-early.ts'
import { accent, side } from '../homes.ts'
import { cone, dome, drum } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const span = (look: Look) => Math.min(5, Math.max(1, look.fw))
const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]
const domeR = (n: number) => [3, 6, 9, 12, 16][n - 1]

const FELT: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const ROT: Ramp = [C.grey7, C.tan3, C.tan2, C.tan1]

function ground(look: Look) {
  const n = span(look)
  const w = n * 8 - 2
  const a = new Art(w + 16, n * 8 + 36)
  const x = 8
  return { a, n, w, x, g: a.h - 2, cx: x + (w >> 1) - 1 }
}

function sandWall(a: Art, x: number, y: number, w: number, h: number) {
  wall(a, x, y, w, h, WALL.sand, false)
  a.hline(x, y, w, C.tan5)
  for (let i = 0; i < w; i += 2) a.set(x + i, y - 1, i >= w - 2 ? C.tan3 : C.tan4)
}

function archGate(a: Art, cx: number, g: number, w: number, h: number, lit: boolean) {
  const x = cx - (w >> 1) + 1
  a.rect(x, g - h + 1, w, h - 1, C.gold0).hline(x + 1, g - h, w - 2, C.gold0)
  a.hline(x + 1, g - h - 1, w - 2, C.tan2)
    .set(x, g - h, C.tan2)
    .set(x + w - 1, g - h, C.tan2)
  a.hline(x, g - 1, w, C.tan2)
  a.set(cx, g - 3, lit ? C.gold5 : C.gold3)
}

function saltStack(a: Art, x: number, g: number) {
  a.rect(x, g - 2, 3, 2, C.grey9)
    .hline(x, g - 1, 3, C.grey8)
    .set(x + 2, g - 2, C.grey8)
  a.hline(x, g - 3, 2, C.grey9)
}

function saltInn(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const [cloth, clothShade] = accent(look)
  const h = 6 + n
  const tw = n >= 3 ? 5 : n === 2 ? 4 : 2
  sandWall(a, x, g - h, w, h)
  if (n > 1) {
    sandWall(a, x - 1, g - h - 3, tw, h + 3)
    sandWall(a, x + w - tw + 1, g - h - 3, tw, h + 3)
    a.vline(x + (tw >> 1) - 1, g - h, 2, C.gold0).vline(x + w - (tw >> 1), g - h, 2, C.gold0)
    a.hline(x - 1, g - h - 2, tw, cloth).hline(x + w - tw + 1, g - h - 2, tw, clothShade)
    a.hline(x + tw + 1, g - 3, 2, C.tan3).hline(x + w - tw - 4, g - h + 3, 2, C.tan3)
  }
  archGate(a, cx, g, n >= 3 ? 6 : n === 2 ? 4 : 2, h - 2, lit)
  if (n > 1) saltStack(a, side(look) ? cx + 5 : cx - 7, g)
  return finish(a)
}

function innYard(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const [cloth, clothShade] = accent(look)
  const flip = side(look) === 0
  const bw = Math.max(4, Math.round(w * 0.46))
  const bh = 8 + n * 2
  const yh = 4 + n
  const bx = flip ? x + w - bw : x
  const yx = flip ? x : x + bw
  const yw = w - bw
  if (n > 1) {
    sandWall(a, yx, g - yh, yw, yh)
    archGate(a, yx + (yw >> 1) - 1, g, 4, yh - 2, lit)
    for (let i = 0; i < yw - 1; i++)
      a.set(yx + i, g - yh - 3, i % 4 < 2 ? cloth : C.grey9).set(
        yx + i,
        g - yh - 2,
        i % 4 < 2 ? clothShade : C.grey8,
      )
    a.set(flip ? yx : yx + yw - 2, g - yh - 1, C.tan1)
    saltStack(a, flip ? yx : yx + yw - 3, g)
  }
  sandWall(a, bx, g - bh, bw, bh)
  for (let y = g - bh + 3; y < g - 5; y += 5)
    for (let i = 2; i < bw - 2; i += 3) a.vline(bx + i, y, 2, lit ? C.gold5 : C.gold0)
  a.rect(bx + (bw >> 1) - 1, g - 4, 2, 4, C.gold0).hline(bx + (bw >> 1) - 2, g - 5, 4, C.tan2)
  a.hline(bx, g - bh + 1, bw, C.tan3)
  return finish(a)
}

function stack(a: Art, x: number, y: number, h: number, lit: boolean) {
  a.rect(x, y - h, 2, h + 1, C.grey6).vline(x + 1, y - h, h + 1, C.grey5)
  a.hline(x, y - h, 2, C.grey3)
  a.set(x, y - h - 1, lit ? C.gold5 : C.red4).set(x + 1, y - h - 2, C.grey4)
}

const ANVIL = rows('anvil', 'ooo', '.O.', 'OOO')

function forgeMound(look: Look): Art {
  const { a, n, g, cx } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const r = domeR(n)
  dome(a, cx, g - r, r, WALL.turf)
  const snow = Math.max(1, Math.round(r / 5))
  for (let j = 0; j <= snow; j++)
    for (let i = -r; i <= r + 1; i++) {
      if (!a.get(cx + i, g - r + j)) continue
      if (j === snow && (i & 1) === 0) continue
      a.set(cx + i, g - r + j, i > r * 0.4 ? C.grey8 : C.grey9)
    }
  const sx = cx + (flip ? -1 : 1) * Math.round(r * 0.55)
  let sy = g - r
  while (sy < g && !a.get(sx, sy)) sy++
  stack(a, sx, sy, 2 + n, lit)
  const fw = n >= 3 ? 8 : n === 2 ? 6 : 4
  const fh = Math.min(r - 1, 3 + n)
  const fx = cx - (fw >> 1) + 1
  wall(a, fx, g - fh, fw, fh, WALL.stone, false)
  a.hline(fx - 1, g - fh, fw + 2, C.grey9)
  a.rect(fx + 2, g - fh + 2, fw - 4, fh - 2, C.gold0)
  a.hline(fx + 2, g - 1, fw - 4, lit ? C.gold4 : C.red3)
  if (fh > 4) a.hline(fx + 2, g - 2, fw - 4, lit ? C.red4 : C.red2)
  if (n > 1) a.stamp(ANVIL, cx + (flip ? 1 : -1) * (r - 3) - 1, g - 3, { o: C.grey4, O: C.grey3 })
  return finish(a)
}

function forgeBank(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const wh = 2 + n
  wall(a, x, g - wh, w, wh, WALL.darkStone, false)
  a.hline(x - 1, g - wh - 1, w + 2, C.green2)
  a.hline(x + 1, g - wh - 2, w - 2, C.green3)
  a.hline(x + 3, g - wh - 3, w - 6, C.green4)
  for (let i = 3; i < w - 3; i++) {
    if (i % 7 < 4) a.set(x + i, g - wh - 3, i % 7 === 3 ? C.grey8 : C.grey9)
    if (i % 7 === 1 || i % 7 === 2) a.set(x + i, g - wh - 2, C.grey9)
  }
  const q = Math.max(2, w >> 2)
  stack(a, x + q - 1, g - wh - 3, 3 + n, lit)
  if (n > 1) stack(a, x + w - q - 1, g - wh - 3, 1 + n, lit)
  const mw = n >= 3 ? 4 : 2
  const mx = flip ? x + w - q - (mw >> 1) : x + q - (mw >> 1)
  a.rect(mx, g - wh + 2, mw, wh - 2, C.gold0).hline(
    mx + 1 - (mw > 2 ? 0 : 1),
    g - wh + 1,
    Math.max(1, mw - 2),
    C.gold0,
  )
  a.hline(mx, g - 1, mw, lit ? C.gold5 : C.red4).hline(mx, g - 2, mw, lit ? C.gold4 : C.red3)
  if (n > 1) {
    const dx = flip ? x + q - 1 : x + w - q - 1
    a.rect(dx, g - wh + 1, 2, wh - 1, C.gold0).hline(dx - 1, g - wh, 4, C.grey9)
    a.hline(x + (w >> 1) - 2, g - 1, 4, C.grey4).hline(x + (w >> 1) - 1, g - 2, 3, C.grey3)
  }
  return finish(a)
}

function palisade(a: Art, x: number, g: number, w: number, h: number, gate: number, gw: number) {
  for (let i = 0; i < w; i++) {
    if (x + i >= gate && x + i < gate + gw) continue
    const ht = h + (i % 2)
    a.vline(x + i, g - ht, ht, i % 2 ? C.tan2 : C.tan1)
    a.set(x + i, g - ht, C.tan3)
    a.set(x + i, g - 3, C.gold1)
  }
  if (gw > 0) {
    a.vline(gate - 1, g - h - 3, h + 3, C.tan1).vline(gate + gw, g - h - 3, h + 3, C.tan0)
    a.hline(gate - 2, g - h - 3, gw + 4, C.tan2)
  }
}

function bank(a: Art, x: number, g: number, w: number) {
  a.hline(x - 1, g - 1, w + 2, C.tan1).hline(x, g - 2, w, C.tan2)
  for (let i = 1; i < w; i += 3) a.set(x + i, g - 2, C.green2)
}

function roundhouse(a: Art, cx: number, g: number, w: number, ch: number, wh: number, roof: Ramp) {
  wall(a, cx - (w >> 1) + 2, g - wh, w - 2, wh, WALL.daub)
  cone(a, cx, g - wh - ch, w + 2, ch, roof)
}

function hillfort(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const roof = earlyRoof(look)
  const hw = Math.max(4, w - 6)
  roundhouse(a, cx, g - 2, hw, 4 + n * 2, 3 + (n >> 1), roof)
  bank(a, x, g, w)
  const gw = n >= 3 ? 4 : 2
  a.rect(cx - (gw >> 1) + 1, g - 5, gw, 3, C.gold0)
  palisade(a, x, g - 1, w, 4 + (n >= 3 ? 1 : 0), cx - (gw >> 1) + 1, gw)
  return finish(a)
}

function twinFort(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const roof = earlyRoof(look)
  const flip = side(look) === 0
  const sw = Math.max(4, Math.round(w * 0.42) & ~1)
  const lw = Math.max(4, Math.round(w * 0.56) & ~1)
  const scx = flip ? x + w - (sw >> 1) - 1 : x + (sw >> 1)
  const lcx = flip ? x + (lw >> 1) : x + w - (lw >> 1) - 2
  if (n > 1) roundhouse(a, scx, g - 2, sw, 2 + n * 2, 3, roof)
  roundhouse(a, lcx, g - 2, lw, 5 + n * 2, 4, roof)
  bank(a, x, g, w)
  const gate = flip ? x + w - 5 : x + 2
  a.rect(gate, g - 5, 3, 3, C.gold0)
  palisade(a, x, g - 1, w, 2 + (n >= 3 ? 1 : 0), gate, 3)
  a.set(gate + 1, g - 2 - (n >= 3 ? 1 : 0) - 5, C.grey9)
  return finish(a)
}

const DRAGON_L = rows('dragon', '..HH', 'HHyH', 'r.HH')
const DRAGON_R = rows('dragon', 'HH..', 'HyHH', 'HH.r')
const DRAGON = { H: C.tan1, y: C.gold5, r: C.red3 }

function dragonPost(a: Art, x: number, g: number, h: number, left: boolean) {
  a.vline(x, g - h, h, C.tan2).vline(x + 1, g - h, h, C.tan1)
  a.stamp(left ? DRAGON_L : DRAGON_R, left ? x - 2 : x, g - h - 3, DRAGON)
}

function prow(a: Art, cx: number, g: number, h: number) {
  a.vline(cx, g - h, h, C.tan3).vline(cx + 1, g - h, h, C.tan2)
  a.hline(cx - 2, g - 1, 6, C.tan2).hline(cx - 1, g - 2, 4, C.tan3)
  a.set(cx, g - h, C.red3).set(cx + 1, g - h, C.red2)
}

function dragonBoathouse(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const roof = earlyRoof(look)
  const bw = Math.max(4, w - 6)
  const bx = cx - (bw >> 1) + 1
  const half = (bw >> 1) + 1
  const wh = 3 + n
  const top = g - wh - half - 2
  const wy = gable(a, cx, top, half, roof, WALL.wood, 3, false, 2)
  wall(a, bx, wy, bw, wh, WALL.wood, false)
  for (let i = 1; i < bw - 1; i += 2) a.vline(bx + i, wy + 1, wh - 2, WALL.wood[1])
  const ow = Math.max(2, Math.round(bw * 0.56) & ~1)
  const oh = wh + 1
  a.rect(cx - (ow >> 1) + 1, g - oh, ow, oh, C.gold0)
  a.hline(cx - (ow >> 1), g - oh - 1, ow + 2, C.tan1)
  if (n > 1) prow(a, cx, g, oh - 1)
  a.set(cx - 1, top - 1, C.tan1)
    .set(cx - 2, top - 2, C.tan1)
    .set(cx - 3, top - 3, C.tan2)
    .set(cx - 4, top - 3, C.red3)
  a.set(cx + 2, top - 1, C.tan1)
    .set(cx + 3, top - 2, C.tan1)
    .set(cx + 4, top - 3, C.tan2)
    .set(cx + 5, top - 3, C.red3)
  if (n > 1) {
    dragonPost(a, x - 1, g, wh + 2 + n, true)
    dragonPost(a, x + w - 1, g, wh + 2 + n, false)
  }
  return finish(a)
}

function shipShed(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const roof = earlyRoof(look)
  const [paint] = accent(look)
  const flip = side(look) === 0
  const rh = 3 + n
  const wh = 3 + n
  wall(a, x, g - wh, w, wh, WALL.wood)
  for (let i = 1; i < w - 1; i += 2) a.vline(x + i, g - wh + 1, wh - 2, WALL.wood[1])
  slabRoof(a, x - 1, g - wh - rh, w + 2, rh, roof, 0)
  if (n > 1) {
    a.vline(x - 1, g - wh - rh - 2, 2, C.tan1).vline(x + w, g - wh - rh - 2, 2, C.tan1)
    a.stamp(DRAGON_L, x - 4, g - wh - rh - 5, DRAGON)
    a.stamp(DRAGON_R, x + w, g - wh - rh - 5, DRAGON)
  }
  const ow = n >= 3 ? 6 : n === 2 ? 4 : 2
  const ox = flip ? x + w - ow - 2 : x + 2
  a.rect(ox, g - wh + 1, ow, wh - 1, C.gold0)
  if (n > 1) prow(a, ox + (ow >> 1) - 1, g, wh - 2)
  const from = flip ? x + 2 : x + ow + 4
  const to = flip ? x + w - ow - 5 : x + w - 3
  for (let i = from, k = 0; i < to; i += 3, k++) {
    const c = [paint, C.gold4, C.red3][k % 3]
    a.rect(i, g - wh + 2, 2, 2, c).set(i, g - wh + 2, C.grey9)
  }
  return finish(a)
}

const JAG = [0, 1, 0, -1, 1, 0, -1]

function crag(
  a: Art,
  x: number,
  g: number,
  w: number,
  peaks: readonly (readonly [number, number, number])[],
) {
  const top = (i: number) => {
    let h = 1
    for (const [at, ht, half] of peaks) h = Math.max(h, Math.round(ht * (1 - Math.abs(i - at) / half)))
    return h <= 1 ? 1 : Math.max(1, h + JAG[((i % 7) + 7) % 7])
  }
  for (let i = -1; i <= w; i++) {
    const h = top(i)
    const falls = top(i + 1) < h
    for (let j = 0; j < h; j++) {
      let c: number = falls ? C.grey4 : C.grey5
      if (j === h - 1) c = falls ? C.grey6 : C.grey7
      else if ((i * 5 + j * 3) % 8 === 0) c = C.grey4
      if (j === 0) c = C.grey4
      a.set(x + i, g - 1 - j, c)
    }
  }
  return top
}

function tower(a: Art, x: number, y: number, w: number, h: number, cap: Ramp | null, lit: boolean) {
  drum(a, x, y - h, w, h, WALL.stone)
  const cx = x + (w >> 1) - 1
  if (cap) {
    const ch = Math.max(2, (w >> 1) + 1)
    cone(a, cx, y - h - ch, w + 2, ch, cap, 2, false)
  } else {
    a.hline(x - 1, y - h, w + 2, C.grey9).hline(x - 1, y - h + 1, w + 2, C.grey6)
    for (let i = -1; i <= w; i += 2) a.set(x + i, y - h - 1, C.grey8)
  }
  for (let wy = y - h + 3; wy < y - 4; wy += 5) a.vline(cx + (w > 3 ? 1 : 0), wy, 2, lit ? C.gold5 : C.gold0)
}

function ropeBridge(a: Art, x1: number, y1: number, x2: number, y2: number) {
  const n = Math.abs(x2 - x1)
  const dir = x2 > x1 ? 1 : -1
  for (let i = 0; i <= n; i++) {
    const t = n ? i / n : 0
    const y = Math.round(y1 + (y2 - y1) * t + 6 * t * (1 - t))
    a.set(x1 + i * dir, y, i % 2 ? C.tan3 : C.tan2)
  }
}

function eyrie(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const ch = 4 + n * 2
  const at = Math.round(w * (flip ? 0.68 : 0.32))
  const far = Math.round(w * (flip ? 0.1 : 0.9))
  const top = crag(a, x, g, w, [
    [at, ch, w * 0.5],
    [far, ch * 0.6, w * 0.17],
  ])
  const tw = 3 + n
  const base = g - top(at) + 2
  const tx = x + at - (tw >> 1)
  tower(a, tx, base, tw, 6 + n * 3, earlyRoof(look), lit)
  a.rect(flip ? tx : tx + tw - 2, base - 4, 2, 3, C.gold0)
  if (n > 1) {
    const py = g - top(far)
    a.vline(x + far, py - 2, 2, C.tan1)
    ropeBridge(a, flip ? tx - 1 : tx + tw, base - 2, x + far + (flip ? 1 : -1), py - 2)
  }
  return finish(a)
}

function twinEyrie(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const ch = 3 + n * 2
  const hi = Math.round(w * (flip ? 0.8 : 0.2))
  const lo = Math.round(w * (flip ? 0.2 : 0.8))
  const top = crag(a, x, g, w, [
    [hi, ch, w * 0.3],
    [lo, ch * 0.7, w * 0.26],
  ])
  const tw = Math.max(3, 2 + n)
  const hb = g - top(hi) + 2
  const lb = g - top(lo) + 2
  const hx = x + hi - (tw >> 1)
  const lx = x + lo - (tw >> 1)
  tower(a, hx, hb, tw, 5 + n * 3, null, lit)
  if (n > 1) {
    tower(a, lx, lb, tw, 3 + n * 2, earlyRoof(look), lit)
    const y1 = hb - 4 - n * 2
    const y2 = lb - 2 - n
    a.rect(flip ? hx : hx + tw - 1, y1 - 2, 1, 2, C.gold0)
    ropeBridge(a, flip ? hx - 1 : hx + tw, y1, flip ? lx + tw : lx - 1, y2)
  }
  return finish(a)
}

function standard(a: Art, x: number, g: number, h: number) {
  a.vline(x, g - h, h, C.tan1)
  a.set(x, g - h - 1, C.gold5).hline(x - 1, g - h, 3, C.gold3)
  a.vline(x - 1, g - h + 1, 3, C.grey3)
    .vline(x + 1, g - h + 1, 4, C.grey2)
    .vline(x, g - h + 1, 2, C.grey4)
}

function greatTent(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const flip = side(look) === 0
  const tw = Math.max(4, w - 4)
  const wh = n >= 3 ? 4 : n === 2 ? 3 : 2
  const rh = 3 + n
  const tx = cx - (tw >> 1) + 1
  a.rect(tx, g - wh, tw, wh, FELT[1]).rect(tx + tw - 2, g - wh, 2, wh, FELT[2])
  for (let j = 1; j < wh; j++) for (let i = (j % 2) + 1; i < tw - 2; i += 2) a.set(tx + i, g - wh + j, C.tan4)
  a.hline(tx, g - wh, tw, band).hline(tx + tw - 2, g - wh, 2, bandShade)
  cone(a, cx, g - wh - rh, tw + 2, rh, FELT, 4, false)
  a.hline(cx - 1, g - wh - rh - 1, 4, C.tan1)
  for (let j = 1; j < rh; j += 2)
    a.set(cx - 2 - j, g - wh - rh + j, C.tan3).set(cx + 3 + j, g - wh - rh + j, C.tan2)
  const dw = n >= 3 ? 4 : 2
  a.rect(cx - (dw >> 1) + 1, g - wh, dw, wh, C.red3)
  a.rect(cx - (dw >> 1) + 2, g - wh + 1, Math.max(1, dw - 2), wh - 1, lit ? C.gold4 : C.red1)
  if (n > 1) standard(a, flip ? x - 1 : x + w, g, wh + rh + 5)
  return finish(a)
}

function pavilion(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const wh = 2 + n
  const ph = 4 + n
  const p1 = Math.round(w * 0.26)
  const p2 = Math.round(w * 0.74)
  for (let i = -1; i <= w; i++) {
    const near = Math.min(Math.abs(i - p1), Math.abs(i - p2))
    const h = Math.max(1, ph - Math.round(near * (n >= 3 ? 0.75 : 1)))
    for (let j = 0; j < h; j++) {
      let c: number = i % 4 === 0 ? band : i > w * 0.7 ? FELT[2] : FELT[1]
      if (j === h - 1) c = i % 4 === 0 ? bandShade : FELT[0]
      if (j === 0) c = FELT[3]
      a.set(x + i, g - wh - 1 - j, c)
    }
  }
  a.rect(x, g - wh, w, wh, FELT[2]).rect(x + w - 2, g - wh, 2, wh, FELT[3])
  const ow = Math.max(2, Math.round(w * 0.3) & ~1)
  a.rect(cx - (ow >> 1) + 1, g - wh, ow, wh, lit ? C.gold3 : C.gold0)
  a.set(cx - (ow >> 1) + 1, g - wh, FELT[1]).set(cx + (ow >> 1), g - wh, FELT[1])
  a.vline(cx - (ow >> 1), g - wh, wh, C.tan1).vline(cx + (ow >> 1) + 1, g - wh, wh, C.tan1)
  standard(a, x + p1, g - wh - ph + 1, 4)
  if (n > 1) standard(a, x + p2, g - wh - ph + 1, 3)
  return finish(a)
}

function herdRack(a: Art, x: number, g: number, w: number, h: number, hides: boolean) {
  a.vline(x, g - h, h, C.tan1).vline(x + w - 1, g - h, h, C.tan0)
  a.hline(x - 1, g - h, w + 2, C.tan2)
  for (let i = 1, k = 0; i < w - 1; i += hides ? 4 : 2, k++) {
    if (hides) {
      a.rect(x + i, g - h + 1, 3, 4, C.tan4).vline(x + i + 2, g - h + 1, 4, C.tan3)
      a.hline(x + i, g - h + 4, 3, C.red2).set(x + i + 1, g - h + 2, C.red1)
      continue
    }
    const len = 2 + (k % 3)
    a.set(x + i, g - h + 1, C.tan1)
    a.vline(x + i, g - h + 2, len, k % 2 ? C.tan5 : C.red2)
    a.set(x + i, g - h + 1 + len, k % 2 ? C.grey9 : C.red1)
  }
  a.rect(x - 1, g - h - 2, 2, 2, C.grey9).set(x, g - h - 1, C.gold0)
  a.set(x - 2, g - h - 3, C.grey8).set(x + 1, g - h - 3, C.grey8)
}

function famineHouse(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const flip = side(look) === 0
  const hw = n > 1 ? Math.max(6, Math.round(w * 0.6) & ~1) : w
  const hcx = flip ? x + w - (hw >> 1) - 1 : x + (hw >> 1) - 1
  const ch = 3 + n * 2
  const wh = 2 + (n >> 1)
  wall(a, hcx - (hw >> 1) + 2, g - wh, hw - 2, wh, WALL.darkStone)
  cone(a, hcx, g - wh - ch, hw + 2, ch, ROT)
  for (const [dx, t] of [
    [-2, 0.45],
    [-1, 0.55],
    [2, 0.7],
    [3, 0.7],
    [-4, 0.8],
    [1, 0.3],
  ] as const) {
    const y = g - wh - ch + Math.round(ch * t)
    if (a.get(hcx + dx, y) && a.get(hcx + dx, y - 1)) a.set(hcx + dx, y, C.gold0)
  }
  a.rect(hcx, g - wh, 2, wh, C.gold0)
  if (n > 1) herdRack(a, flip ? x + 1 : x + hw + 2, g, w - hw - 3, 5 + n, false)
  return finish(a)
}

function boneYard(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const flip = side(look) === 0
  const hw = n > 1 ? Math.max(6, Math.round(w * 0.5) & ~1) : w
  const hcx = flip ? x + (hw >> 1) : x + w - (hw >> 1) - 2
  const ch = 3 + n * 2
  const wh = 3 + (n >> 1)
  wall(a, hcx - (hw >> 1) + 2, g - wh, hw - 2, wh, WALL.darkStone)
  a.hline(hcx - (hw >> 1) + 2, g - wh, hw - 2, C.grey8)
  const half = hw >> 1
  for (let j = 0; j < ch; j++) {
    const d = Math.round(((j + 1) * half) / ch)
    a.set(hcx + 1 - d, g - wh - ch + j, C.tan2).set(hcx + d, g - wh - ch + j, C.tan1)
    if (j > 1) a.set(hcx + 1 - (d >> 1), g - wh - ch + j, C.tan1)
    if (j > ch - 3) for (let i = 2 - d; i < 0; i += 2) a.set(hcx + i, g - wh - ch + j, ROT[2])
  }
  a.set(hcx, g - wh - ch - 1, C.tan1).set(hcx + 1, g - wh - ch - 1, C.tan0)
  a.rect(hcx, g - wh + 1, 2, wh - 1, C.gold0)
  if (n > 1) herdRack(a, flip ? x + hw + 2 : x + 1, g, w - hw - 3, 6 + n, true)
  return finish(a)
}

function stakes(a: Art, x: number, g: number, w: number, h: number) {
  for (let i = 0; i < w; i++) {
    const ht = h - (i % 2)
    a.vline(x + i, g - ht, ht, [C.tan0, C.tan1, C.gold1][i % 3])
    a.set(x + i, g - ht, C.tan2)
  }
  a.hline(x, g - h + 3, w, C.gold0).hline(x, g - 2, w, C.gold0)
}

function barredGate(a: Art, x: number, g: number, w: number, h: number) {
  a.rect(x, g - h, w, h, C.gold0)
  for (let i = 0; i < w; i += 2) a.vline(x + i, g - h, h, C.grey4)
  a.hline(x - 1, g - h - 1, w + 2, C.grey5).hline(x, g - (h >> 1), w, C.grey3)
}

function stockadeRows(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const sh = 5 + n
  const k = Math.max(1, n)
  const hw = Math.floor(w / k)
  const rh = Math.max(2, Math.min(4, hw >> 1))
  for (let i = 0; i < k; i++) {
    const hx = x + i * hw + ((w - k * hw) >> 1)
    const mid = hx + (hw >> 1)
    a.rect(hx + 1, g - sh - 2, hw - 2, 3, C.tan2).vline(hx + hw - 2, g - sh - 2, 3, C.tan1)
    a.set(mid, g - sh - 1, C.gold0)
    for (let j = 0; j < rh; j++) {
      const d = Math.round(((j + 1) * (hw >> 1)) / rh)
      a.hline(mid - d + 1, g - sh - 2 - rh + j, d, j === 0 ? ROOF.dark[0] : ROOF.dark[1])
      a.hline(mid + 1, g - sh - 2 - rh + j, d - 1, ROOF.dark[2])
    }
    a.hline(hx, g - sh - 2, hw, ROOF.dark[3])
  }
  stakes(a, x, g, w, sh)
  const gw = n >= 3 ? 5 : 3
  barredGate(a, cx - (gw >> 1) + 1, g, gw, sh - 2)
  return finish(a)
}

function barracksYard(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const wh = 4 + n
  const rh = 2 + n
  const bw = n > 1 ? w - 5 : w
  const bx = flip || n === 1 ? x : x + 5
  wall(a, bx, g - wh, bw, wh, [C.tan3, C.tan2, C.tan1, C.tan0], true)
  for (let i = 2; i < bw - 2; i += 4)
    a.vline(bx + i, g - wh + 2, 2, C.gold0).set(bx + i + 1, g - wh + 2, C.grey4)
  slabRoof(a, bx - 1, g - wh - rh, bw + 2, rh, ROOF.dark, 1, false)
  if (n > 1) {
    const px = flip ? x + w - 4 : x
    const ph = wh + rh + 3
    a.vline(px, g - ph, ph, C.tan1).vline(px + 3, g - ph, ph, C.tan0)
    a.rect(px - 1, g - ph - 3, 6, 3, C.tan2).hline(px - 1, g - ph - 1, 6, C.tan1)
    a.rect(px, g - ph - 3, 4, 2, lit ? C.gold4 : C.gold0)
    a.hline(px - 2, g - ph - 4, 8, ROOF.dark[1]).hline(px - 1, g - ph - 5, 6, ROOF.dark[0])
    for (let j = 2; j < ph; j += 3) a.hline(px + 1, g - j, 2, C.tan1)
  }
  stakes(a, x, g, w, 3 + (n >= 3 ? 1 : 0))
  const gx = flip ? x + 2 : x + w - 5
  barredGate(a, gx, g, 3, 3 + (n >= 3 ? 1 : 0))
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  salt_caravans: (look) => pick(look, [saltInn, innYard])(look),
  frost_smiths: (look) => pick(look, [forgeMound, forgeBank])(look),
  hillfort_tribes: (look) => pick(look, [hillfort, twinFort])(look),
  reef_raiders: (look) => pick(look, [dragonBoathouse, shipShed])(look),
  eyrie_clans: (look) => pick(look, [eyrie, twinEyrie])(look),
  horse_lords: (look) => pick(look, [greatTent, pavilion])(look),
  iron_famine: (look) => pick(look, [famineHouse, boneYard])(look),
  the_enslaved: (look) => pick(look, [stockadeRows, barracksYard])(look),
}
