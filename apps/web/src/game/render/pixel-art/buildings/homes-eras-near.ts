import { Art, C, finish, isLit, legend, rows } from './kit.ts'
import type { Legend, Look, Ramp } from './kit.ts'
import { ROOF, WALL } from '../palette.ts'
import { accent, big, domeHabitat } from './homes.ts'
import { dome, drum } from './shapes.ts'
import type { EraHome, EraHomes } from './home-by-era.ts'

type Form = (look: Look) => Art
type Tones = readonly number[]

interface Pad {
  a: Art
  g: number
  cx: number
}

const HULL: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const GLASS: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const SUN: Ramp = [C.grey9, C.gold5, C.gold4, C.gold3]
const LEAF: Ramp = [C.green4, C.green3, C.green2, C.green1]
const BARK: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const STEM: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const REGO: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]
const FOIL: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const RUST: Ramp = [C.red5, C.red4, C.red3, C.red2]
const DARK: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const NAVY: Ramp = [C.blue2, C.blue1, C.blue0, C.grey1]
const PINK: Ramp = [C.plum5, C.plum4, C.plum3, C.plum2]
const DEEP: Ramp = [C.plum4, C.plum3, C.plum2, C.plum1]
const ICE: Tones = [C.grey9, C.blue5, C.blue4, C.blue3, C.blue2]
const ROSE: Tones = [C.grey9, C.plum5, C.plum4, C.plum3, C.plum2]

const PORT = rows('port', '.uu.', 'uwxu', 'uxxu', '.uu.')
const DISH = rows('dish', 'u...u', '.uuu.', '..v..', '..v..')
const SPROUT = rows('sprout', 'MN...MN', 'MNN.NNn', '.NnInn.', '...I...')
const TREE = rows('tree', '.MNN.', 'MNNNn', 'NNNnn', '.NnnI', '..I..', '..I..')

const pad = (look: Look): Pad => {
  const a = new Art(look.fw * 8 + 48, look.fh * 8 + 64)
  return { a, g: a.h - 4, cx: (a.w >> 1) - 1 }
}
const marks = (look: Look): Legend => legend(ROOF.dark, WALL.white, isLit(look))
const glowOf = (look: Look) => (isLit(look) ? C.gold5 : C.blue4)
const flip = (look: Look) => ((look.variant >> 1) & 1) === 1
const isApt = (look: Look) => look.kind === 'Apartment'
const isSky = (look: Look) => look.kind === 'Skyscraper'
const isManor = (look: Look) => look.kind === 'Manor'

const arc = (n: number, f: (t: number) => number): number[] =>
  Array.from({ length: n }, (_, j) => Math.max(1, Math.round(f((j + 0.5) / n))))

function lathe(a: Art, cx: number, y: number, halves: readonly number[], ramp: Ramp) {
  for (let j = 0; j < halves.length; j++) {
    const half = halves[j]
    for (let i = -half + 1; i <= half; i++) {
      const t = (i + half - 0.5) / (half * 2)
      a.set(cx + i, y + j, t > 0.86 ? ramp[3] : t > 0.62 ? ramp[2] : t < 0.22 ? ramp[0] : ramp[1])
    }
  }
}

function orb(a: Art, cx: number, cy: number, r: number, ramp: Ramp) {
  for (let j = -r; j < r; j++)
    for (let i = -r; i < r; i++) {
      const dx = i + 0.5
      const dy = j + 0.5
      if (Math.hypot(dx, dy) >= r + 0.05) continue
      const e = Math.hypot(dx + r * 0.35, dy + r * 0.35) / r
      const c = e < 0.32 && r >= 3 ? ramp[0] : e < 0.95 ? ramp[1] : e < 1.22 ? ramp[2] : ramp[3]
      a.set(cx + 1 + i, cy + 1 + j, c)
    }
}

function tint(a: Art, x: number, y: number, w: number, lit: number, shade: number, from = 0.62) {
  let first = -1
  let last = -1
  for (let i = 0; i < w; i++)
    if (a.get(x + i, y)) {
      if (first < 0) first = i
      last = i
    }
  if (first < 0) return
  const n = last - first + 1
  for (let i = first; i <= last; i++)
    if (a.get(x + i, y)) a.set(x + i, y, (i - first + 0.5) / n > from ? shade : lit)
}

function shellBox(a: Art, x: number, y: number, w: number, h: number, round = 2) {
  for (let j = 0; j < h; j++) {
    const inset = Math.max(0, round - j)
    for (let i = inset; i < w - inset; i++)
      a.set(x + i, y + j, j === h - 1 ? C.grey7 : i >= w - inset - 3 ? C.grey8 : C.grey9)
  }
  a.vline(x + w - 1, y + round, h - round, C.grey7)
}

function pill(a: Art, x: number, y: number, w: number, h: number) {
  for (let j = 0; j < h; j++) {
    const inset = j === 0 || j === h - 1 ? 2 : j === 1 || j === h - 2 ? 1 : 0
    for (let i = inset; i < w - inset; i++)
      a.set(x + i, y + j, j === h - 1 ? C.grey7 : i >= w - inset - 3 || j === h - 2 ? C.grey8 : C.grey9)
  }
}

function slab(a: Art, x: number, y: number, w: number, h: number, tone: Ramp) {
  a.rect(x, y, w, h, tone[1])
    .hline(x, y, w, tone[0])
    .rect(x + w - 2, y + 1, 2, h - 1, tone[2])
}

function entry(a: Art, x: number, y: number, h: number, look: Look) {
  a.rect(x, y, 2, h, C.blue1).hline(x, y, 2, glowOf(look))
}

function flag(a: Art, x: number, y: number, h: number, look: Look) {
  const [band, bandShade] = accent(look)
  a.vline(x, y, h, C.grey6)
    .rect(x + 1, y, 3, 2, band)
    .hline(x + 1, y + 2, 2, bandShade)
}

function mast(a: Art, x: number, y: number, h: number, tip: number) {
  a.vline(x, y, h, C.grey6).set(x, y - 1, tip)
}

function star(a: Art, cx: number, cy: number, r: number, lit: boolean) {
  orb(a, cx, cy, r, SUN)
  if (!lit) return
  a.hline(cx, cy - r - 1, 2, C.gold4)
    .set(cx - r, cy - r + 1, C.gold4)
    .set(cx + r + 1, cy - r + 1, C.gold4)
}

function cradle(a: Art, cx: number, cy: number, r: number) {
  a.vline(cx - r - 1, cy - 1, r + 3, C.grey8)
    .vline(cx + r + 2, cy - 1, r + 3, C.grey7)
    .hline(cx - r - 1, cy + r + 2, r * 2 + 4, C.grey7)
    .set(cx - r - 1, cy + r + 2, C.grey8)
}

function fusionHearth(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const w = wide ? 22 : 14
  const h = wide ? 10 : 8
  const x = cx - (w >> 1) + 1
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const s = flip(look)
  shellBox(a, x, g - h, w, h)
  a.hline(x, g - h + 2, w, band).hline(x, g - h + 3, w - 2, bandShade)
  const winW = w - 9
  const winX = s ? x + 7 : x + 2
  a.rect(winX, g - 5, winW, 3, lit ? C.gold4 : C.blue3).hline(winX, g - 5, winW, lit ? C.gold5 : C.blue4)
  for (let i = winX + 3; i < winX + winW - 1; i += 4) a.vline(i, g - 5, 3, C.grey9)
  a.rect(s ? x + 2 : x + w - 5, g - 5, 3, 5, C.blue1).hline(s ? x + 2 : x + w - 5, g - 5, 3, glowOf(look))
  const r = wide ? 3 : 2
  const sx = s ? x + w - r - 5 : x + r + 3
  cradle(a, sx, g - h - r - 3, r)
  star(a, sx, g - h - r - 3, r, lit)
  return finish(a)
}

function fusionTorus(look: Look): Art {
  const { a, g, cx } = pad(look)
  const manor = isManor(look)
  const wide = big(look)
  const w = manor ? 38 : wide ? 24 : 16
  const h = manor ? 16 : wide ? 10 : 7
  const base = wide ? 4 : 3
  const r = manor ? 4 : wide ? 3 : 2
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const top = g - base - h
  const bw = Math.round(w * 0.5)
  a.rect(cx - (bw >> 1) + 1, g - base, bw, base, C.grey7)
    .vline(cx + (bw >> 1), g - base, base, C.grey6)
    .hline(cx - (bw >> 1) + 1, g - 1, bw, C.grey5)
  entry(a, cx, g - 3, 3, look)
  lathe(
    a,
    cx,
    top,
    arc(h, (t) => (w / 2) * Math.pow(1 - Math.pow(Math.abs(2 * t - 1), 2.2), 1 / 2.2)),
    HULL,
  )
  for (const k of manor ? [-0.72, -0.4, 0.4, 0.72] : [-0.6, 0.6]) {
    const kx = cx + 1 + Math.round((k * w) / 2)
    for (let j = 0; j < h; j++) {
      if (a.get(kx - 1, top + j)) a.set(kx - 1, top + j, band)
      if (a.get(kx, top + j)) a.set(kx, top + j, bandShade)
    }
  }
  const cy = top + (h >> 1) - 1
  const rim = lit ? C.gold3 : C.grey6
  orb(a, cx, cy, r + 1, [rim, rim, rim, lit ? C.gold2 : C.grey5])
  orb(a, cx, cy, r, SUN)
  const mx = flip(look) ? cx - (w >> 2) : cx + (w >> 2) + 1
  let my = top
  while (!a.get(mx, my)) my++
  mast(a, mx, my - 3, 3, glowOf(look))
  if (manor)
    for (const sx of [cx - 13, cx + 13]) {
      a.rect(sx - 1, g - 3, 4, 3, C.grey6).hline(sx - 1, g - 3, 4, C.grey8)
    }
  return finish(a)
}

function fusionShaft(a: Art, cx: number, g: number, w: number, h: number, look: Look) {
  const x = cx - (w >> 1) + 1
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  drum(a, x, g - h, w, h, HULL)
  for (let y = g - 10; y > g - h + 2; y -= 9) {
    a.hline(x - 1, y, w + 2, band).hline(x - 1, y + 1, w + 2, bandShade)
    if (y - 6 > g - h)
      for (let i = x + 2; i < x + w - 2; i += 3) a.vline(i, y - 5, 3, lit ? C.gold5 : C.blue3)
  }
  a.hline(x - 1, g - 1, w + 2, C.grey6)
}

function fusionTorch(look: Look): Art {
  const { a, g, cx } = pad(look)
  const apt = isApt(look)
  const w = isSky(look) ? 14 : apt ? 16 : 12
  const h = isSky(look) ? 38 : apt ? 40 : 28
  const r = apt ? 5 : 4
  const x = cx - (w >> 1) + 1
  if (apt)
    for (const dx of [-14, 14]) {
      const wh = dx < 0 === flip(look) ? 20 : 26
      fusionShaft(a, cx + dx, g, 8, wh, look)
      dome(a, cx + dx, g - wh - 4, 4, HULL)
      mast(a, cx + dx, g - wh - 7, 3, glowOf(look))
    }
  fusionShaft(a, cx, g, w, h, look)
  entry(a, cx, g - 4, 4, look)
  a.hline(x - 1, g - h, w + 2, C.grey9).hline(x - 1, g - h + 1, w + 2, C.grey7)
  const cy = g - h - r - 3
  cradle(a, cx, cy, r)
  star(a, cx, cy, r, isLit(look))
  return finish(a)
}

function leafDome(a: Art, cx: number, top: number, r: number) {
  dome(a, cx, top, r, LEAF)
  for (let i = -r + 1; i <= r; i++)
    if ((i + r) % 4 < 2) a.set(cx + i, top + r, i > r * 0.3 ? C.green1 : C.green2)
}

function gourd(a: Art, cx: number, g: number, w: number, h: number, look: Look, front = true) {
  const top = g - h
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const halves = arc(
    h,
    (t) => (w / 2) * (t < 0.62 ? 0.26 + 0.74 * Math.sin((Math.PI / 2) * (t / 0.62)) : t > 0.9 ? 0.88 : 1),
  )
  lathe(a, cx, top, halves, LEAF)
  for (let j = 2; j < h - 1; j++) {
    const half = halves[j]
    if (half < 4) continue
    a.set(cx + 1 - Math.round(half * 0.5), top + j, C.green2)
    a.set(cx + Math.round(half * 0.5), top + j, C.green1)
  }
  tint(a, cx - halves[1], top + 1, halves[1] * 2 + 1, band, bandShade)
  a.stamp(SPROUT, cx - 2, top - 4, marks(look))
  if (!front) {
    a.rect(cx, top + (h >> 1), 2, 2, lit ? C.gold5 : C.blue5)
    return
  }
  a.rect(cx, top + Math.round(h * 0.36), 2, 2, lit ? C.gold5 : C.blue5)
  a.hline(cx, g - 5, 2, C.tan2).rect(cx - 1, g - 4, 4, 4, C.tan1)
  a.rect(cx, g - 4, 2, 4, lit ? C.gold4 : C.gold0)
}

function geneGourd(look: Look): Art {
  const { a, g, cx } = pad(look)
  if (isManor(look)) {
    const s = flip(look) ? -1 : 1
    gourd(a, cx - 13 * s, g, 14, 16, look, false)
    gourd(a, cx + 13 * s, g, 12, 12, look, false)
    gourd(a, cx, g, 22, 25, look)
    return finish(a)
  }
  const wide = big(look)
  gourd(a, cx, g, wide ? 18 : 12, wide ? 19 : 13, look)
  return finish(a)
}

function geneCap(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const r = wide ? 10 : 7
  const sw = wide ? 10 : 6
  const sh = wide ? 9 : 7
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const s = flip(look)
  const x = cx - (sw >> 1) + 1
  drum(a, x, g - sh, sw, sh, STEM)
  a.hline(x - 1, g - 1, sw + 2, C.tan3)
  const top = g - sh - r + 2
  leafDome(a, cx, top, r)
  for (let i = -r + 3; i <= r - 2; i += 4) a.set(cx + i, top + (r >> 1) + 1, C.green2)
  a.hline(cx, top - 2, 2, band)
    .hline(cx - 1, top - 1, 4, band)
    .set(cx + 2, top - 1, bandShade)
  const dx = wide ? (s ? x + 1 : x + sw - 4) : cx
  a.rect(dx, g - 4, 2, 4, lit ? C.gold4 : C.gold0).hline(dx, g - 5, 2, C.tan2)
  if (wide) a.rect(s ? x + sw - 4 : x + 2, g - 5, 2, 2, lit ? C.gold5 : C.blue4)
  return finish(a)
}

function geneTree(look: Look): Art {
  const { a, g, cx } = pad(look)
  const apt = isApt(look)
  const sky = isSky(look)
  const tw = apt ? 8 : sky ? 5 : 4
  const bw = apt ? 12 : sky ? 8 : 6
  const th = apt ? 40 : sky ? 42 : 30
  const rc = apt ? 14 : sky ? 9 : 8
  const rs = apt ? 9 : sky ? 6 : 5
  const off = apt ? 13 : sky ? 9 : 8
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const top = g - th
  const halves = arc(th, (t) => tw / 2 + ((bw - tw) / 2) * t * t + (t > 0.93 ? 1.5 : 0))
  lathe(a, cx, top, halves, BARK)
  tint(a, cx - bw, g - 9, bw * 2 + 2, band, bandShade)
  tint(a, cx - bw, g - 8, bw * 2 + 2, bandShade, bandShade)
  a.rect(cx, g - 4, 2, 4, lit ? C.gold4 : C.gold0)
  a.rect(cx, top + (th >> 1), 2, 2, lit ? C.gold5 : C.blue5)
  const yb = top + 4
  for (let y = g - 16, k = flip(look) ? 1 : 0; y > yb + rs + 4; y -= 8, k++) {
    const s = k % 2 ? 1 : -1
    const reach = halves[y - top] + 4
    const px = cx + s * reach
    a.hline(s > 0 ? cx + 1 : px, y, reach, C.tan1)
    orb(a, px, y, 3, LEAF)
    a.rect(px, y, 2, 2, lit ? C.gold5 : C.blue5)
  }
  leafDome(a, cx - off, yb - rs + 2, rs)
  leafDome(a, cx + off, yb - rs + 3, rs)
  const ct = yb - rc - 2
  leafDome(a, cx, ct, rc)
  const fruit = lit ? C.gold5 : C.blue5
  a.rect(cx - Math.round(rc * 0.45), ct + Math.round(rc * 0.55), 2, 2, fruit)
  a.rect(cx + Math.round(rc * 0.2), ct + Math.round(rc * 0.35), 2, 2, fruit)
  if (apt) {
    a.rect(cx - 1, ct + Math.round(rc * 0.75), 2, 2, fruit)
    a.rect(cx - off - 1, yb - 4, 2, 2, fruit).rect(cx + off + 1, yb - 3, 2, 2, fruit)
  }
  a.set(cx - Math.round(rc * 0.25), ct + 1, band).set(cx - Math.round(rc * 0.6), ct + 3, band)
  return finish(a)
}

function wheel(a: Art, cx: number, cy: number, r: number, look: Look) {
  const thick = r >= 12 ? 4 : 3
  const hub = r >= 12 ? 3 : 2
  a.rect(cx, cy + 1 - r, 2, r * 2, C.grey7).vline(cx + 1, cy + 1 - r, r * 2, C.grey6)
  a.rect(cx + 1 - r, cy, r * 2, 2, C.grey7).hline(cx + 1 - r, cy + 1, r * 2, C.grey6)
  for (let j = -r; j < r; j++)
    for (let i = -r; i < r; i++) {
      const dx = i + 0.5
      const dy = j + 0.5
      const d = Math.hypot(dx, dy)
      if (d >= r + 0.05 || d < r - thick + 0.05) continue
      const n = (-dx - dy) / (d * 1.42)
      a.set(cx + 1 + i, cy + 1 + j, n > 0.25 ? C.grey9 : n > -0.5 ? C.grey8 : C.grey7)
    }
  const count = r >= 12 ? 12 : 8
  for (let k = 0; k < count; k++) {
    const th = ((k + 0.5) * Math.PI * 2) / count
    a.set(
      Math.floor(cx + 1 + (r - thick / 2) * Math.cos(th)),
      Math.floor(cy + 1 + (r - thick / 2) * Math.sin(th)),
      glowOf(look),
    )
  }
  orb(a, cx, cy, hub, HULL)
  a.rect(cx, cy, 2, 2, accent(look)[0])
}

function orbitWheel(look: Look): Art {
  const { a, g, cx } = pad(look)
  const manor = isManor(look)
  const r = manor ? 15 : big(look) ? 10 : 7
  const [band] = accent(look)
  const L = marks(look)
  wheel(a, cx, g - 3 - r, r, look)
  const bw = manor ? 14 : big(look) ? 10 : 8
  const bx = cx - (bw >> 1) + 1
  a.rect(bx, g - 4, bw, 4, C.grey7)
    .hline(bx, g - 4, bw, band)
    .vline(bx + bw - 1, g - 3, 3, C.grey6)
    .hline(bx, g - 1, bw, C.grey5)
  a.rect(cx, g - 3, 2, 3, C.blue1).hline(cx, g - 3, 2, glowOf(look))
  if (manor)
    for (const s of [-1, 1]) {
      const mx = cx + s * 19
      a.rect(s < 0 ? mx + 5 : bx + bw, g - 4, s < 0 ? bx - mx - 5 : mx - 4 - bx - bw, 2, C.grey7)
      pill(a, mx - 4, g - 7, 10, 7)
      a.stamp(PORT, mx - 1, g - 6, L)
      a.rect(mx - 3, g - 10, 8, 2, C.blue2)
        .hline(mx - 3, g - 10, 8, C.blue3)
        .set(mx + 1, g - 8, C.grey6)
    }
  return finish(a)
}

function orbitStation(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const cw = wide ? 12 : 8
  const ch = wide ? 7 : 6
  const pw = wide ? 5 : 3
  const leg = wide ? 6 : 4
  const [band] = accent(look)
  const L = marks(look)
  const y = g - leg - ch
  const x = cx - (cw >> 1) + 1
  a.hline(x - pw - 1, y + (ch >> 1), cw + pw * 2 + 2, C.grey6)
  for (const px of [x - pw - 1, x + cw + 1]) {
    a.rect(px, y - 1, pw, ch + 2, C.blue2)
    for (let j = y + 1; j < y + ch + 1; j += 3) a.hline(px, j, pw, C.blue1)
    a.hline(px, y - 1, pw, C.blue3)
  }
  pill(a, x, y, cw, ch)
  a.hline(x + 1, y + 1, cw - 2, band)
  if (wide) a.stamp(PORT, x + 2, y + 2, L).rect(x + 7, y + 3, 2, 2, L.w)
  else a.rect(x + 3, y + 2, 2, 2, L.w)
  a.rect(cx, y + ch, 2, leg, C.grey7).vline(cx + 1, y + ch, leg, C.grey6)
  a.hline(cx - 1, g - 2, 4, C.grey6).hline(cx - 2, g - 1, 6, C.grey5)
  a.stamp(DISH, flip(look) ? x + cw - 6 : x + 1, y - 4, L)
  mast(a, flip(look) ? x + 2 : x + cw - 3, y - 3, 3, C.red4)
  return finish(a)
}

function saucer(a: Art, cx: number, y: number, hw: number, look: Look, banded: boolean) {
  const halves = [hw - 3, hw - 1, hw, hw - 1, hw - 3]
  const tones = [C.grey9, C.grey9, C.grey8, C.grey7, C.grey6]
  const [band, bandShade] = accent(look)
  for (let j = 0; j < 5; j++)
    for (let i = -halves[j] + 1; i <= halves[j]; i++) {
      const far = i > halves[j] * 0.55
      let c: number = far && j < 3 ? (j === 2 ? C.grey7 : C.grey8) : tones[j]
      if (banded && j === 1) c = far ? bandShade : band
      a.set(cx + i, y + j, c)
    }
  for (let i = -hw + 3; i <= hw - 2; i += 3) a.set(cx + i, y + 2, glowOf(look))
}

function orbitSpindle(look: Look): Art {
  const { a, g, cx } = pad(look)
  const apt = isApt(look)
  const discs = apt ? [10, 16, 18, 14, 9] : isSky(look) ? [8, 12, 13, 10, 7] : [8, 11, 7]
  const gap = apt ? 10 : isSky(look) ? 9 : 10
  const top = g - 9 - (discs.length - 1) * gap
  const aw = apt ? 4 : 2
  const ax = cx - (aw >> 1) + 1
  a.rect(ax, top, aw, g - top, C.grey7)
    .vline(ax + aw - 1, top, g - top, C.grey6)
    .vline(ax, top, g - top, C.grey8)
  a.rect(cx - 2, g - 3, 6, 3, C.grey6).hline(cx - 4, g - 1, 10, C.grey5)
  a.rect(cx, g - 2, 2, 2, glowOf(look))
  const order = flip(look) && !apt ? [...discs].reverse() : discs
  order.forEach((hw, k) => saucer(a, cx, g - 9 - k * gap, hw, look, hw === Math.max(...discs)))
  a.stamp(DISH, cx - 1, top - 4, marks(look))
  mast(a, cx + 2, top - 5, 5, C.red4)
  return finish(a)
}

function crater(a: Art, x: number, y: number, w: number) {
  a.hline(x, y, w, C.grey5).hline(x, y + 1, w, C.grey8)
}

function lunarMound(look: Look): Art {
  const { a, g, cx } = pad(look)
  const r = big(look) ? 10 : 7
  const s = flip(look) ? -1 : 1
  const [band] = accent(look)
  const top = g - r
  dome(a, cx, top, r, REGO)
  crater(a, cx - s * Math.round(r * 0.45) - 1, top + Math.round(r * 0.5), 3)
  crater(a, cx + s * 2, top + 2, 2)
  const ax = s > 0 ? cx + r - 5 : cx - r
  a.rect(ax, g - 6, 7, 6, C.grey9)
    .hline(ax, g - 6, 7, band)
    .vline(ax + 6, g - 5, 5, C.grey8)
    .hline(ax, g - 1, 7, C.grey7)
  entry(a, ax + 2, g - 4, 4, look)
  a.rect(ax + 4, g - 4, 1, 4, C.blue1).set(ax + 4, g - 4, glowOf(look))
  if (big(look)) a.stamp(PORT, cx - s * 3 - 1, top + 3, marks(look))
  flag(a, cx - s * 2, top - 6, 6, look)
  return finish(a)
}

function lunarLander(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const hw = wide ? 7 : 5
  const ch = wide ? 7 : 6
  const leg = wide ? 5 : 4
  const s = flip(look) ? -1 : 1
  const [band] = accent(look)
  const y = g - leg - ch
  const halves = Array.from({ length: ch }, (_, j) =>
    j === 0 || j === ch - 1 ? hw - 2 : j === 1 || j === ch - 2 ? hw - 1 : hw,
  )
  for (let j = 0; j < leg; j++)
    a.set(cx - hw + 2 - j, y + ch + j, C.grey5).set(cx + hw - 1 + j, y + ch + j, C.grey5)
  a.hline(cx - hw + 2 - leg, g - 1, 3, C.grey4).hline(cx + hw - 2 + leg - 1, g - 1, 3, C.grey4)
  a.rect(cx, y + ch, 2, 1, C.grey5).hline(cx - 1, y + ch + 1, 4, C.grey4)
  lathe(a, cx, y, halves, FOIL)
  a.rect(cx - 1, y + 2, 4, 2, C.blue1).hline(cx - 1, y + 2, 4, glowOf(look))
  a.rect(cx - 2, y - 4, 6, 4, C.grey9)
    .vline(cx + 3, y - 4, 4, C.grey8)
    .hline(cx - 2, y - 4, 6, band)
  a.rect(cx, y - 2, 2, 2, glowOf(look))
  a.stamp(DISH, s > 0 ? cx - hw : cx + hw - 3, y - 4, marks(look))
  flag(a, s > 0 ? cx + hw - 2 : cx - hw + 2, y - 6, 6, look)
  return finish(a)
}

function lunarGarden(look: Look): Art {
  const d = domeHabitat(look)
  const a = new Art(d.w + 20, d.h + 14)
  a.blit(d, 10, 12)
  const g = 12 + d.h - 1
  const wide = isManor(look)
  const lr = wide ? 7 : 4
  const rr = wide ? 5 : 3
  const s = flip(look)
  const lx = 10 + lr - 2
  const rx = 10 + d.w - rr
  dome(a, s ? rx - 2 : lx, g - lr, lr, REGO)
  crater(a, (s ? rx - 2 : lx) - 2, g - lr + 2, 2)
  dome(a, s ? lx - 2 : rx, g - rr, rr, REGO)
  flag(a, 10 + (d.w >> 1) - 1, 6, 8, look)
  return finish(a)
}

function lunarModule(a: Art, c: number, g: number, w: number, h: number, r: number, look: Look) {
  const x = c - (w >> 1) + 1
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  drum(a, x, g - h, w, h, HULL)
  for (let y = g - 9; y > g - h + 3; y -= 9) {
    a.hline(x, y, w, C.grey6)
    for (let i = x + 2; i + 2 <= x + w - 2; i += 4) a.rect(i, y - 5, 2, 2, lit ? C.gold5 : C.blue2)
  }
  a.hline(x, g - h + 2, w, band).hline(x, g - h + 3, w, bandShade)
  const top = g - h - r
  dome(a, c, top, r, GLASS)
  for (let j = Math.round(r * 0.7); j < r; j++)
    for (let i = -r; i <= r; i++)
      if (a.get(c + i, top + j)) a.set(c + i, top + j, j === Math.round(r * 0.7) ? C.green3 : C.green2)
  if (r >= 8) a.stamp(TREE, c - 2, top + r - 7, marks(look))
  a.hline(c - r, g - h, r * 2 + 2, C.grey9).hline(c - r + 1, g - h + 1, r * 2, C.grey7)
}

function lunarStack(look: Look): Art {
  const { a, g, cx } = pad(look)
  const apt = isApt(look)
  const s = flip(look) ? -1 : 1
  const w = apt ? 16 : isSky(look) ? 14 : 12
  const h = apt ? 38 : isSky(look) ? 36 : 26
  const r = apt ? 10 : isSky(look) ? 9 : 8
  const span = apt ? 23 : (w >> 1) + 5
  lathe(a, cx, g - 4, [span - 4, span - 2, span - 1, span], REGO)
  crater(a, cx - span + 4, g - 3, 3)
  if (apt) {
    lunarModule(a, cx - 14 * s, g, 10, 20, 6, look)
    lunarModule(a, cx + 14 * s, g, 10, 26, 6, look)
  }
  lunarModule(a, cx, g, w, h, r, look)
  entry(a, cx, g - 4, 4, look)
  flag(a, cx + 1, g - h - r - 5, 6, look)
  return finish(a)
}

function ogive(a: Art, cx: number, g: number, w: number, h: number, look: Look, door = true) {
  const top = g - h
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const halves = arc(h, (t) => (w / 2) * Math.sin((Math.PI / 2) * Math.pow(Math.min(1, t * 1.2), 0.7)))
  lathe(a, cx, top, halves, RUST)
  for (let j = 4; j < h - 1; j += 4)
    for (let i = -halves[j] + 1; i <= halves[j]; i++) {
      const c = a.get(cx + i, top + j)
      if (c === C.red4) a.set(cx + i, top + j, C.red3)
      else if (c === C.red3) a.set(cx + i, top + j, C.red2)
    }
  tint(a, cx - w, top, w * 2, C.grey9, C.grey8)
  tint(a, cx - w, top + 1, w * 2, C.grey9, C.grey8)
  const jr = Math.round(h * 0.3)
  tint(a, cx - w, top + jr, w * 2, band, bandShade)
  tint(a, cx - w, top + jr + 1, w * 2, bandShade, bandShade, 0.3)
  if (h >= 24)
    for (let y = g - 13; y > top + jr + 3; y -= 8) {
      const reach = Math.round(halves[y - top] * 0.5)
      for (const dx of reach >= 4 ? [-reach, 0, reach] : [0])
        a.rect(cx + dx, y, 2, 3, lit ? C.gold5 : C.blue1)
    }
  else a.rect(cx, top + jr + 3, 2, 2, lit ? C.gold5 : C.blue1)
  if (!door) return
  a.rect(cx - 2, g - 6, 6, 6, C.grey9)
    .vline(cx + 3, g - 6, 6, C.grey8)
    .hline(cx - 2, g - 1, 6, C.grey7)
  entry(a, cx, g - 4, 4, look)
}

function marsOgive(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const h = wide ? 20 : 14
  ogive(a, cx, g, wide ? 16 : 12, h, look)
  mast(a, cx, g - h - 3, 3, C.grey9)
  return finish(a)
}

function marsTube(a: Art, x: number, g: number, w: number, h: number, look: Look) {
  const lit = isLit(look)
  pill(a, x, g - h, w, h)
  for (let i = x + 5; i < x + w - 3; i += 5) a.vline(i, g - h + 1, h - 2, C.grey8)
  const gw = w - 10
  a.rect(x + 3, g - h + 2, gw, 3, C.green2)
    .hline(x + 3, g - h + 2, gw, lit ? C.gold5 : C.blue5)
    .dots(x + 3, g - h + 3, gw, 2, C.green3)
}

function marsHab(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const w = wide ? 22 : 14
  const h = wide ? 8 : 7
  const s = flip(look)
  const [band, bandShade] = accent(look)
  const x = cx - (w >> 1) + 1
  marsTube(a, x, g, w, h, look)
  const dx = s ? x + 3 : x + w - 5
  if (s) {
    a.rect(x + 3, g - h + 2, w - 10, 3, C.grey9)
    marsTube(a, x, g, w, h, look)
    a.rect(x + 3, g - h + 2, 4, 3, C.grey9)
      .rect(x + 7, g - h + 2, w - 10, 3, C.green2)
      .hline(x + 7, g - h + 2, w - 10, isLit(look) ? C.gold5 : C.blue5)
      .dots(x + 7, g - h + 3, w - 10, 2, C.green3)
  }
  entry(a, dx, g - 5, 5, look)
  const mr = wide ? 5 : 4
  dome(a, s ? x + w - 3 : x + 2, g - mr, mr, RUST)
  const px = s ? x + 4 : x + w - 10
  a.rect(px, g - h - 3, 6, 2, C.blue2)
    .hline(px, g - h - 3, 6, C.blue3)
    .set(px + 3, g - h - 1, C.grey6)
  const fx = s ? x + w - 8 : x + 6
  a.vline(fx, g - h - 5, 5, C.grey6)
    .rect(fx + 1, g - h - 5, 3, 2, band)
    .hline(fx + 1, g - h - 3, 2, bandShade)
  return finish(a)
}

function marsTower(look: Look): Art {
  const { a, g, cx } = pad(look)
  const s = flip(look) ? -1 : 1
  if (isManor(look)) {
    marsTube(a, cx - 6, g, 14, 7, look)
    ogive(a, cx - 11 * s, g, 18, 28, look)
    ogive(a, cx + 12 * s, g, 14, 19, look, false)
    mast(a, cx - 11 * s, g - 31, 3, C.grey9)
    return finish(a)
  }
  if (isApt(look)) {
    ogive(a, cx - 15 * s, g, 14, 36, look, false)
    ogive(a, cx + 15 * s, g, 14, 27, look, false)
    pill(a, cx - 12, g - 5, 26, 5)
    ogive(a, cx, g, 20, 54, look)
    mast(a, cx, g - 58, 4, C.grey9)
    return finish(a)
  }
  const h = isSky(look) ? 48 : 38
  ogive(a, cx, g, isSky(look) ? 22 : 16, h, look)
  mast(a, cx, g - h - 4, 4, C.grey9)
  return finish(a)
}

function neon(a: Art, x: number, y: number, h: number) {
  a.rect(x, y, 3, h, C.plum1)
  for (let j = 1; j < h - 1; j++) {
    if (j % 3 !== 0) a.set(x + 1, y + j, C.plum5)
    if (j % 6 === 1) a.set(x, y + j, C.plum4)
    if (j % 6 === 4) a.set(x + 2, y + j, C.plum4)
  }
}

function cells(a: Art, x: number, y: number, w: number, h: number, look: Look) {
  const lit = isLit(look)
  for (let j = y; j + 2 <= y + h; j += 4)
    for (let i = x; i + 2 <= x + w; i += 3) {
      const k = (i * 3 + j * 5 + look.variant) % 7
      const c = lit
        ? k === 0 || k === 4
          ? C.gold5
          : k === 1
            ? C.plum4
            : k === 2
              ? C.blue5
              : C.grey2
        : C.blue2
      a.rect(i, j, 2, 2, c)
      if (!lit && k < 2) a.set(i, j, C.blue4)
    }
}

function billboard(a: Art, x: number, y: number, look: Look) {
  const [band, bandShade] = accent(look)
  a.rect(x, y, 8, 6, C.grey2).rect(x + 1, y + 1, 6, 4, band)
  a.hline(x + 1, y + 4, 6, bandShade)
    .rect(x + 2, y + 2, 2, 2, C.plum5)
    .hline(x + 5, y + 2, 2, C.blue5)
}

function cyberStall(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const w = wide ? 20 : 13
  const h = wide ? 11 : 9
  const s = flip(look)
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const x = cx - (w >> 1) + 1
  slab(a, x, g - h, w, h, DARK)
  const dx = s ? x + 5 : x + w - 9
  a.rect(dx, g - 5, 4, 5, C.grey2).rect(dx + 1, g - 4, 2, 4, lit ? C.gold5 : C.blue1)
  a.hline(dx - 1, g - 7, 6, band).hline(dx - 1, g - 6, 6, bandShade)
  const wx = s ? x + w - 8 : x + 5
  a.rect(wx, g - 6, wide ? 5 : 3, 3, lit ? C.gold4 : C.blue2).hline(
    wx,
    g - 6,
    wide ? 5 : 3,
    lit ? C.gold5 : C.blue5,
  )
  a.hline(x, g - 1, w, C.grey2)
  neon(a, s ? x + w - 4 : x + 1, g - h - 5, h + 3)
  const ux = s ? x + 2 : x + w - 7
  a.rect(ux, g - h - 3, 5, 3, C.grey6)
    .hline(ux, g - h - 3, 5, C.grey7)
    .hline(ux + 1, g - h - 1, 3, C.grey4)
  mast(a, s ? ux + 7 : ux - 2, g - h - 5, 5, C.red4)
  return finish(a)
}

function cyberStack(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const w = wide ? 20 : 13
  const lh = wide ? 8 : 7
  const uh = wide ? 8 : 6
  const s = flip(look)
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const x = cx - (w >> 1) + 1
  const uw = Math.round(w * 0.72)
  const ux = s ? x - 2 : x + w - uw + 2
  slab(a, x, g - lh, w, lh, DARK)
  a.hline(x, g - 1, w, C.grey2)
  const dx = s ? x + w - 5 : x + 2
  a.rect(dx, g - 5, 3, 5, lit ? C.gold5 : C.blue1).hline(dx - 1, g - 6, 5, band)
  a.hline(dx - 1, g - 5, 5, bandShade).rect(dx, g - 5, 3, 1, lit ? C.gold5 : C.blue1)
  slab(a, ux, g - lh - uh, uw, uh, NAVY)
  a.hline(ux, g - lh - 1, uw, C.plum4)
  a.rect(ux + 2, g - lh - uh + 2, uw - 5, 3, lit ? C.gold4 : C.blue3).hline(
    ux + 2,
    g - lh - uh + 2,
    uw - 5,
    lit ? C.gold5 : C.blue5,
  )
  for (let i = ux + 5; i < ux + uw - 4; i += 4) a.vline(i, g - lh - uh + 2, 3, C.blue1)
  a.stamp(DISH, s ? ux + uw - 6 : ux + 1, g - lh - uh - 4, marks(look))
  mast(a, s ? ux + 2 : ux + uw - 3, g - lh - uh - 5, 5, C.red4)
  return finish(a)
}

function megablock(a: Art, x: number, g: number, w: number, h: number, look: Look, tone: Ramp) {
  slab(a, x, g - h, w, h, tone)
  cells(a, x + 2, g - h + 3, w - 5, h - 11, look)
  a.rect(x, g - 6, w, 6, C.grey2).hline(x, g - 7, w, C.plum4)
}

function cyberTower(look: Look): Art {
  const { a, g, cx } = pad(look)
  const s = flip(look)
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  if (isManor(look)) {
    const x = cx - 18
    megablock(a, x, g, 38, 14, look, DARK)
    const ux = s ? x + 14 : x + 2
    megablock(a, ux, g - 14, 22, 12, look, NAVY)
    a.rect(cx, g - 5, 3, 5, lit ? C.gold5 : C.blue1).hline(cx - 2, g - 7, 7, band)
    a.hline(cx - 2, g - 6, 7, bandShade)
    const bx = s ? x + 2 : x + 27
    a.vline(bx + 1, g - 17, 3, C.grey5).vline(bx + 6, g - 17, 3, C.grey5)
    billboard(a, bx, g - 23, look)
    neon(a, s ? ux + 18 : ux + 1, g - 31, 9)
    mast(a, ux + 11, g - 32, 6, C.red4)
    return finish(a)
  }
  if (isApt(look)) {
    const x = cx - 17
    const lh = s ? 36 : 50
    const rh = s ? 50 : 36
    megablock(a, x, g, 17, lh, look, DARK)
    megablock(a, x + 21, g, 15, rh, look, NAVY)
    a.rect(x + 17, g - 22, 4, 4, C.grey5)
      .hline(x + 17, g - 21, 4, lit ? C.gold5 : C.blue5)
      .hline(x + 17, g - 19, 4, C.grey3)
    entry(a, x + 7, g - 4, 4, look)
    a.hline(x + 5, g - 6, 6, band).hline(x + 5, g - 5, 6, bandShade)
    entry(a, x + 7, g - 4, 4, look)
    const tall = s ? x + 21 : x
    const tw = s ? 15 : 17
    neon(a, s ? x - 2 : x + 35, g - 30, 16)
    billboard(a, tall + ((tw - 8) >> 1), g - 44, look)
    a.rect(tall + 3, g - 53, tw - 6, 3, C.grey4).hline(tall + 3, g - 53, tw - 6, C.grey5)
    mast(a, tall + 5, g - 60, 7, C.red4)
    mast(a, tall + tw - 5, g - 57, 4, C.blue5)
    const low = s ? x : x + 21
    a.rect(low + 3, g - 39, 5, 3, C.grey6).hline(low + 3, g - 39, 5, C.grey7)
    mast(a, low + 11, g - 40, 4, C.red4)
    return finish(a)
  }
  const sky = isSky(look)
  const w = sky ? 20 : 16
  const h = sky ? 40 : 36
  const x = cx - (w >> 1) + 1
  megablock(a, x, g, w, h, look, DARK)
  entry(a, cx, g - 4, 4, look)
  a.hline(cx - 2, g - 6, 6, band).hline(cx - 2, g - 5, 6, bandShade)
  entry(a, cx, g - 4, 4, look)
  neon(a, s ? x + w - 1 : x - 2, g - h + 6, 16)
  let top = g - h
  if (sky) {
    billboard(a, s ? x + 2 : x + w - 10, g - 22, look)
    slab(a, x + 3, top - 5, w - 6, 5, NAVY)
    a.hline(x + 3, top - 1, w - 6, C.plum4)
    slab(a, s ? x + 3 : x + w - 11, top - 9, 8, 4, DARK)
    top -= 9
    mast(a, s ? x + 5 : x + w - 6, top - 5, 5, C.red4)
  } else {
    a.rect(s ? x + 2 : x + w - 8, top - 3, 6, 3, C.grey6).hline(s ? x + 2 : x + w - 8, top - 3, 6, C.grey7)
    mast(a, s ? x + w - 4 : x + 3, top - 6, 6, C.red4)
    mast(a, s ? x + w - 7 : x + 6, top - 3, 3, C.blue5)
  }
  return finish(a)
}

function folds(a: Art, cx: number, top: number, r: number) {
  for (let j = 2, band = 0; j < r - 1; j += r >= 10 ? 3 : 4, band++)
    for (let i = -r + 2 + (band % 2) * 3; i < r - 2; i += 6) {
      for (const [dx, dy] of [
        [0, 1],
        [1, 0],
        [2, 0],
        [3, 1],
      ]) {
        const c = a.get(cx + i + dx, top + j + dy)
        if (c === C.plum5 || c === C.plum4) a.set(cx + i + dx, top + j + dy, C.plum3)
        else if (c === C.plum3) a.set(cx + i + dx, top + j + dy, C.plum2)
      }
    }
}

function brain(a: Art, cx: number, top: number, r: number, look: Look) {
  dome(a, cx, top, r, PINK)
  lathe(a, cx, top + r, r >= 10 ? [r - 1, r - 2, r - 4] : [r - 1, r - 3], DEEP)
  folds(a, cx, top, r)
  a.vline(cx + 1, top, Math.round(r * 0.7), C.plum2)
  const glow = isLit(look) ? C.gold5 : C.blue5
  a.set(cx - (r >> 1), top + (r >> 1), glow).set(cx + (r >> 1) + 1, top + (r >> 1) + 2, glow)
}

function twig(a: Art, x: number, y: number, dx: number, n: number, look: Look) {
  for (let k = 0; k < n; k++) a.set(x + dx * k, y - k, C.grey8)
  a.set(x + dx * n, y - n, isLit(look) ? C.gold5 : C.blue5)
}

function neuralCortex(look: Look): Art {
  const { a, g, cx } = pad(look)
  const manor = isManor(look)
  const r = manor ? 14 : big(look) ? 10 : 7
  const sw = manor ? 14 : big(look) ? 8 : 6
  const sh = manor ? 8 : big(look) ? 6 : 5
  const under = r >= 10 ? 3 : 2
  const [band, bandShade] = accent(look)
  const x = cx - (sw >> 1) + 1
  drum(a, x, g - sh, sw, sh, HULL)
  a.hline(x - 1, g - 1, sw + 2, C.grey7)
  a.hline(x, g - sh + under, sw, band).hline(x, g - sh + under + 1, sw, bandShade)
  entry(a, cx, g - 3, 3, look)
  const top = g - sh - r
  brain(a, cx, top, r, look)
  const s = flip(look) ? -1 : 1
  twig(a, cx - s * (r >> 1), top + 1, -s, 2, look)
  twig(a, cx + s * (r - 3), top + 3, s, 2, look)
  if (manor)
    for (const dx of [-20, 20]) {
      const h = dx < 0 === flip(look) ? 12 : 16
      a.rect(cx + dx, g - h, 2, h, C.grey9).vline(cx + dx + 1, g - h, h, C.grey7)
      for (let y = g - 3; y > g - h; y -= 3) a.hline(cx + dx, y, 2, C.plum3)
      orb(a, cx + dx, g - h - 3, 4, PINK)
      a.rect(cx + dx, g - h - 3, 2, 2, isLit(look) ? C.gold5 : C.blue5)
      a.hline(cx + dx - 1, g - 1, 4, C.grey7)
    }
  return finish(a)
}

function neuralNeuron(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const r = wide ? 5 : 4
  const h = wide ? 10 : 6
  const s = flip(look) ? -1 : 1
  const [band, bandShade] = accent(look)
  const glow = isLit(look) ? C.gold5 : C.blue5
  a.rect(cx - 2, g - 4, 6, 4, C.plum4)
    .hline(cx - 1, g - 5, 4, C.plum5)
    .vline(cx + 3, g - 4, 4, C.plum3)
    .hline(cx - 2, g - 1, 6, C.plum2)
  a.rect(cx, g - 3, 2, 3, isLit(look) ? C.gold5 : C.blue1)
  const sy = g - 5 - h
  a.rect(cx, sy, 2, h, C.grey9).vline(cx + 1, sy, h, C.grey7)
  for (let y = g - 8; y > sy; y -= 3) a.hline(cx, y, 2, C.plum3)
  const cy = sy - r
  twig(a, cx - r + 1, cy - r + 3, -1, 3, look)
  twig(a, cx + r, cy - r + 3, 1, 3, look)
  twig(a, cx + (s > 0 ? 1 : 0), cy - r, 0, 3, look)
  for (let k = 0; k < 3; k++) a.set(cx - s * (r + k) + (s > 0 ? 0 : 1), cy + 2 + (k >> 1), C.grey8)
  a.set(cx - s * (r + 3) + (s > 0 ? 0 : 1), cy + 3, glow)
  orb(a, cx, cy, r, PINK)
  a.rect(cx, cy, 2, 2, band).set(cx + 1, cy + 1, bandShade)
  return finish(a)
}

function neuralSpire(look: Look): Art {
  const { a, g, cx } = pad(look)
  const s = flip(look) ? -1 : 1
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const glow = lit ? C.gold5 : C.blue5
  if (isApt(look)) {
    const sw = 12
    const sh = 30
    const r = 16
    const x = cx - (sw >> 1) + 1
    lathe(a, cx, g - 4, [8, 9, 10, 11], HULL)
    drum(a, x, g - sh, sw, sh, HULL)
    for (let y = g - 10; y > g - sh + 6; y -= 6) {
      a.hline(x, y, sw, C.plum3)
      for (let i = x + 2; i < x + sw - 2; i += 3) a.vline(i, y - 4, 3, lit ? C.gold5 : C.blue3)
    }
    a.hline(x, g - sh + 4, sw, band).hline(x, g - sh + 5, sw, bandShade)
    entry(a, cx, g - 4, 4, look)
    const top = g - sh - r
    dome(a, cx + s * 10, top + r - 5, 6, DEEP)
    brain(a, cx, top, r, look)
    twig(a, cx - 8, top + 1, -1, 3, look)
    twig(a, cx + 9, top + 1, 1, 3, look)
    twig(a, cx + (s > 0 ? 0 : 1), top - 1, 0, 3, look)
    return finish(a)
  }
  const radii = isSky(look) ? [7, 6, 5, 4] : [6, 5, 4]
  lathe(a, cx, g - 4, [3, 4, 5, 6], HULL)
  entry(a, cx, g - 3, 3, look)
  let y = g - 4
  const total = radii.reduce((n, r) => n + r * 2 + 1, 0)
  a.rect(cx, y - total, 2, total, C.grey9).vline(cx + 1, y - total, total, C.grey7)
  radii.forEach((r, k) => {
    const cy = y - r - 1
    const out = (k % 2 ? 1 : -1) * s
    twig(a, out > 0 ? cx + r + 1 : cx - r, cy + 1, out, 3, look)
    orb(a, cx, cy, r, PINK)
    for (let i = -r + 2; i < r - 2; i += 4) {
      const c = a.get(cx + i + 1, cy - (r >> 1))
      if (c === C.plum4 || c === C.plum5) a.hline(cx + i + 1, cy - (r >> 1), 2, C.plum3)
    }
    a.rect(cx, cy, 2, 2, k === 0 ? band : glow)
    if (k === 0) a.set(cx + 1, cy + 1, bandShade)
    y -= r * 2 + 1
  })
  twig(a, cx, y, -1, 3, look)
  twig(a, cx + 1, y, 1, 3, look)
  return finish(a)
}

function gem(a: Art, cx: number, top: number, w: number, up: number, down: number, tones: Tones) {
  const hw = w >> 1
  for (let j = 0; j < up + down; j++) {
    const upper = j < up
    const half = Math.max(1, Math.round(upper ? ((j + 1) / up) * hw : (1 - (j - up + 1) / (down + 1)) * hw))
    for (let i = -half + 1; i <= half; i++) {
      const t = (i + half - 0.5) / (half * 2)
      const k = (t < 0.25 ? 0 : t < 0.5 ? 1 : t < 0.75 ? 2 : 3) + (upper ? 0 : 1)
      a.set(cx + i, top + j, tones[k])
    }
  }
}

function halo(a: Art, cx: number, y: number, hw: number, look: Look) {
  const [band, bandShade] = accent(look)
  a.hline(cx - hw - 2, y, 3, band).hline(cx + hw, y, 3, bandShade)
  a.hline(cx - hw, y + 1, hw * 2 + 1, band).hline(cx + Math.round(hw * 0.3), y + 1, hw, bandShade)
}

function anchor(a: Art, cx: number, g: number, look: Look, w = 6) {
  const x = cx - (w >> 1) + 1
  a.hline(x, g - 1, w, C.grey6)
    .hline(x + 1, g - 2, w - 2, C.grey8)
    .set(x + w - 2, g - 2, C.grey7)
  a.hline(cx, g - 2, 2, isLit(look) ? C.gold5 : C.blue5)
}

function frame(a: Art, cx: number, cy: number, r: number, thick: number, tones: Tones) {
  for (let j = -r; j < r; j++)
    for (let i = -r; i < r; i++) {
      const dx = i + 0.5
      const dy = j + 0.5
      const m = Math.abs(dx) + Math.abs(dy)
      if (m > r || m <= r - thick) continue
      const k = (dy < 0 ? (dx < 0 ? 0 : 2) : dx < 0 ? 1 : 3) + (m <= r - thick + 1 ? 1 : 0)
      a.set(cx + 1 + i, cy + 1 + j, tones[k])
    }
}

function core(a: Art, cx: number, cy: number, look: Look) {
  const lit = isLit(look)
  a.rect(cx, cy - 1, 2, 4, lit ? C.gold4 : C.plum4)
    .rect(cx - 1, cy, 4, 2, lit ? C.gold4 : C.plum4)
    .rect(cx, cy, 2, 2, lit ? C.gold5 : C.plum5)
    .set(cx, cy - 1, lit ? C.grey9 : C.plum5)
}

function postGem(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const w = wide ? 14 : 10
  const up = wide ? 9 : 6
  const down = wide ? 11 : 8
  const s = flip(look) ? -1 : 1
  anchor(a, cx, g, look)
  const top = g - 4 - up - down
  gem(a, cx, top, w, up, down, ICE)
  halo(a, cx, top + up, w >> 1, look)
  gem(a, cx + s * ((w >> 1) + 3), top + 1, 4, 3, 3, ROSE)
  return finish(a)
}

function postFrame(look: Look): Art {
  const { a, g, cx } = pad(look)
  const manor = isManor(look)
  const r = manor ? 15 : big(look) ? 10 : 7
  const s = flip(look) ? -1 : 1
  anchor(a, cx, g, look, manor ? 10 : 6)
  const cy = g - 4 - r
  frame(a, cx, cy, r, manor ? 5 : 4, ICE)
  core(a, cx, cy, look)
  const [band] = accent(look)
  a.hline(cx - 1, cy + 1 - r - 2, 4, band)
  if (manor) {
    for (const dx of [-21, 21]) {
      const lift = dx * s < 0 ? 6 : 12
      anchor(a, cx + dx, g, look, 4)
      gem(a, cx + dx, g - lift - 16, 8, 8, 8, dx * s < 0 ? ICE : ROSE)
    }
  } else gem(a, cx + s * (r + 1), cy - r + 2, 4, 3, 3, ROSE)
  return finish(a)
}

function postShards(look: Look): Art {
  const { a, g, cx } = pad(look)
  const apt = isApt(look)
  const sky = isSky(look)
  const s = flip(look) ? -1 : 1
  const w = apt ? 14 : sky ? 12 : 10
  const up = apt ? 42 : sky ? 38 : 28
  const down = apt ? 12 : sky ? 10 : 8
  anchor(a, cx, g, look, apt ? 8 : 6)
  if (apt) {
    anchor(a, cx - 15 * s, g, look, 4)
    anchor(a, cx + 15 * s, g, look, 4)
    gem(a, cx - 15 * s, g - 42, 10, 28, 9, ICE)
    gem(a, cx + 15 * s, g - 30, 8, 18, 7, ROSE)
  } else {
    gem(a, cx + s * ((w >> 1) + 5), g - 22, 6, 10, 5, ROSE)
    gem(a, cx - s * ((w >> 1) + 4), g - 34, 4, 5, 4, ICE)
  }
  const top = g - 4 - up - down
  gem(a, cx, top, w, up, down, ICE)
  halo(a, cx, top + up, w >> 1, look)
  if (sky || apt) {
    const j = Math.round(up * 0.45)
    halo(a, cx, top + j, Math.round(((j + 1) / up) * (w >> 1)), look)
  }
  return finish(a)
}

function fin(a: Art, x: number, g: number, reach: number, h: number, dir: number, c: number) {
  for (let j = 0; j < h; j++) {
    const n = Math.max(1, Math.round(reach * (1 - j / h)))
    a.hline(dir < 0 ? x - n + 1 : x, g - 1 - j, n, c)
  }
}

function rocket(a: Art, cx: number, g: number, w: number, h: number, look: Look, hatch = true) {
  const top = g - 3 - h
  const nose = Math.round(w * 1.1)
  const [band, bandShade] = accent(look)
  const x = cx - (w >> 1) + 1
  fin(a, x - 1, g, Math.round(w * 0.45), w, -1, band)
  fin(a, x + w, g, Math.round(w * 0.45), w, 1, bandShade)
  a.rect(cx - 1, g - 3, 4, 1, C.grey5).rect(cx - 2, g - 2, 6, 2, C.grey4)
  a.hline(cx - 2, g - 2, 3, C.grey5)
  const halves = arc(h, (t) => {
    const j = t * h
    return j < nose ? (w / 2) * Math.sin((Math.PI / 2) * Math.pow(j / nose, 0.7)) : w / 2
  })
  lathe(a, cx, top, halves, HULL)
  for (let j = 0; j < Math.round(nose * 0.4); j++) tint(a, cx - w, top + j, w * 2, band, bandShade)
  a.hline(x, g - 4, w, C.grey5).hline(x, g - 5, w, C.grey7)
  a.hline(x, top + nose + 1, w, C.grey7)
  for (let y = top + nose + 4; y < g - (hatch ? 12 : 8); y += 5) a.rect(cx, y, 2, 2, glowOf(look))
  if (hatch) entry(a, cx, g - 9, 4, look)
}

function shipRocket(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const h = wide ? 24 : 16
  rocket(a, cx, g, wide ? 10 : 8, h, look)
  mast(a, cx, g - h - 5, 2, C.grey6)
  return finish(a)
}

function shipShuttle(look: Look): Art {
  const { a, g, cx } = pad(look)
  const manor = isManor(look)
  const wide = big(look)
  const len = manor ? 40 : wide ? 24 : 15
  const hh = manor ? 10 : wide ? 7 : 6
  const leg = 3
  const dir = flip(look) ? -1 : 1
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const x0 = cx - (len >> 1) + 1
  const top = g - leg - hh
  const nl = hh + 1
  const at = (c: number) => (dir > 0 ? x0 + c : x0 + len - 1 - c)
  if (manor) dome(a, cx - dir * 2, top - 4, 5, GLASS)
  const fw = manor ? 7 : wide ? 5 : 4
  const fh = manor ? 8 : wide ? 6 : 4
  for (let j = 1; j <= fh; j++)
    for (let c = 0; c < Math.max(1, Math.round(fw * (1 - (j - 1) / fh))); c++)
      a.set(at(c), top - j + 1, c === 0 && dir > 0 ? band : dir < 0 && c === 0 ? bandShade : band)
  for (let c = 0; c < len; c++) {
    const k = c - (len - 1 - nl)
    const taper = k > 0 ? Math.sqrt(Math.max(0, 1 - (k / nl) * (k / nl))) : c === 0 ? 0.8 : 1
    const colH = Math.max(2, Math.round(hh * taper))
    const off = Math.round((hh - colH) * 0.65)
    for (let r = 0; r < colH; r++)
      a.set(
        at(c),
        top + off + r,
        r === colH - 1 ? C.grey5 : r >= colH - 2 ? C.grey7 : r >= colH - 4 ? C.grey8 : C.grey9,
      )
  }
  const body = len - nl - 2
  a.rect(Math.min(at(-2), at(-1)), top + 2, 2, hh - 4, C.grey4).hline(
    Math.min(at(-2), at(-1)),
    top + 2,
    2,
    C.grey5,
  )
  for (let c = 3; c < body; c += 3) a.set(at(c), top + 2, glowOf(look))
  for (let c = 1; c <= body; c++)
    a.set(at(c), top + (hh >> 1) + 1, c > body * 0.6 === dir > 0 ? bandShade : band)
  const wx = Math.min(at(body + 1), at(body + 3))
  a.rect(wx, top + 2, 3, 2, lit ? C.gold4 : C.blue2).hline(wx, top + 2, 3, lit ? C.gold5 : C.blue4)
  for (const c of [3, body - 1]) {
    a.vline(at(c), top + hh, leg, C.grey5).hline(at(c) - 1, g - 1, 3, C.grey4)
  }
  const dx = Math.min(at(body >> 1), at((body >> 1) + 1))
  a.rect(dx, top + hh - 4, 2, 3, C.blue1).hline(dx, top + hh - 4, 2, glowOf(look))
  if (manor) {
    const tx = Math.min(at(6), at(9))
    a.rect(tx, top - 3, 4, 3, C.grey8).hline(tx, top - 3, 4, C.grey9)
    mast(a, tx + 1, top - 7, 4, C.red4)
  }
  return finish(a)
}

function shipArk(look: Look): Art {
  const { a, g, cx } = pad(look)
  const apt = isApt(look)
  const sky = isSky(look)
  const s = flip(look) ? -1 : 1
  const w = apt ? 14 : sky ? 14 : 12
  const h = apt ? 54 : sky ? 48 : 40
  const x = cx - (w >> 1) + 1
  if (apt) {
    rocket(a, cx - 11, g, 8, 34, look, false)
    rocket(a, cx + 11, g, 8, 34, look, false)
  } else {
    const tx = s > 0 ? x + w + 4 : x - 5
    const th = Math.round(h * 0.7)
    a.vline(tx, g - th, th, C.grey5).vline(tx + (s > 0 ? 2 : -2), g - th, th, C.grey6)
    for (let y = g - 4; y > g - th; y -= 4) a.set(tx + (s > 0 ? 1 : -1), y, C.grey5)
    for (let y = g - 12; y > g - th; y -= 12)
      a.hline(s > 0 ? x + w : tx, y, s > 0 ? tx - x - w : x - tx, C.grey6)
    a.set(tx, g - th - 1, C.red4)
  }
  rocket(a, cx, g, w, h, look)
  for (const y of sky || apt ? [g - 18, g - 30] : [g - 18]) {
    a.hline(x - 1, y, w + 2, C.grey9)
      .hline(x - 1, y + 1, w + 2, C.grey8)
      .hline(x - 1, y + 2, w + 2, C.grey6)
    for (let i = x + 1; i < x + w - 1; i += 3) a.set(i, y + 1, glowOf(look))
  }
  mast(a, cx, g - h - 6, 3, C.grey6)
  return finish(a)
}

function mono(a: Art, x: number, y: number, w: number, h: number) {
  a.rect(x, y, w, h, C.grey1)
    .vline(x, y, h, C.blue1)
    .hline(x, y, w, C.blue1)
    .vline(x + w - 1, y + 1, h - 1, C.grey0)
    .set(x, y, C.blue2)
}

function eye(a: Art, x: number, y: number, look: Look) {
  const lit = isLit(look)
  a.hline(x, y, 2, lit ? C.gold5 : accent(look)[0])
  if (lit) a.set(x, y - 1, C.gold3).set(x + 1, y + 1, C.gold3)
}

function voidSlab(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const w = wide ? 9 : 7
  const h = wide ? 22 : 14
  const s = flip(look) ? -1 : 1
  const x = cx - (w >> 1) + 1
  mono(a, x, g - h, w, h)
  eye(a, x + (w >> 1) - 1, g - h + Math.round(h * 0.3), look)
  mono(a, s > 0 ? x + w - 2 : x - 2, g - h - 7, 4, 4)
  return finish(a)
}

function voidWedge(look: Look): Art {
  const { a, g, cx } = pad(look)
  const manor = isManor(look)
  const wide = big(look)
  const w = manor ? 44 : wide ? 20 : 14
  const h = manor ? 22 : wide ? 16 : 11
  const s = flip(look) ? -1 : 1
  const top = g - h
  for (let j = 0; j < h; j++) {
    const half = Math.max(1, Math.round((w / 2) * (1 - j / h)))
    for (let i = -half + 1; i <= half; i++)
      a.set(
        cx + i,
        top + j,
        j === 0 ? C.blue1 : i === -half + 1 ? C.blue1 : i >= half - 1 ? C.grey0 : C.grey1,
      )
  }
  a.set(cx - (w >> 1) + 1, top, C.blue2)
  eye(a, cx, top + (manor ? 5 : 3), look)
  const bw = manor ? 12 : wide ? 8 : 6
  mono(a, cx - s * (w >> 2) - (bw >> 1) + 1, top - 6, bw, 3)
  if (manor) mono(a, cx + s * 12 - 2, top - 11, 5, 8)
  return finish(a)
}

function voidGate(look: Look): Art {
  const { a, g, cx } = pad(look)
  const wide = big(look)
  const w = wide ? 16 : 12
  const h = wide ? 18 : 13
  const s = flip(look) ? -1 : 1
  const x = cx - (w >> 1) + 1
  mono(a, x, g - h, 4, h)
  mono(a, x + w - 4, g - h + 3, 4, h - 3)
  mono(a, x - 1 + (s > 0 ? 0 : 1), g - h - 7, w + 1, 4)
  eye(a, cx, g - (h >> 1) - 1, look)
  return finish(a)
}

function voidTower(look: Look): Art {
  const { a, g, cx } = pad(look)
  const s = flip(look) ? -1 : 1
  if (isApt(look)) {
    const tiers = [10, 16, 22, 28, 36]
    tiers.forEach((w, k) => {
      const y = g - (k + 1) * 10
      const x = cx - (w >> 1) + 1 + (k === 4 ? s * 2 : 0)
      mono(a, x, y, w, 10)
      if (k > 0) a.hline(x, y + 9, w, C.grey0)
    })
    eye(a, cx + s * 2, g - 45, look)
    mono(a, cx - s * 9 - 2, g - 58, 6, 5)
    return finish(a)
  }
  const sky = isSky(look)
  const w = sky ? 12 : 8
  const parts = sky ? [22, 15, 9] : [20, 12, 7]
  const shifts = [0, 3 * s, -2 * s]
  const x = cx - (w >> 1) + 1
  let y = g
  parts.forEach((h, k) => {
    mono(a, x + shifts[k], y - h, w, h)
    if (k === 2) eye(a, x + shifts[k] + (w >> 1) - 1, y - h + 3, look)
    y -= h + 3
  })
  return finish(a)
}

const pickHome =
  (small: readonly Form[], town: Form, manor: Form, tall: Form): EraHome =>
  (look) => {
    if (isApt(look) || isSky(look)) return tall(look)
    if (isManor(look)) return manor(look)
    if (look.kind === 'TownHouse') return town(look)
    return small[look.variant % small.length](look)
  }

export const NEAR_ERA_HOMES: EraHomes = {
  15: pickHome([fusionHearth, fusionTorus], fusionTorch, fusionTorus, fusionTorch),
  16: pickHome([geneGourd, geneCap], geneTree, geneGourd, geneTree),
  17: pickHome([orbitWheel, orbitStation], orbitSpindle, orbitWheel, orbitSpindle),
  18: pickHome([lunarMound, lunarLander, lunarGarden], lunarStack, lunarGarden, lunarStack),
  19: pickHome([marsOgive, marsHab], marsTower, marsTower, marsTower),
  20: pickHome([cyberStall, cyberStack], cyberTower, cyberTower, cyberTower),
  21: pickHome([neuralCortex, neuralNeuron], neuralSpire, neuralCortex, neuralSpire),
  22: pickHome([postGem, postFrame], postShards, postFrame, postShards),
  23: pickHome([shipRocket, shipShuttle], shipArk, shipShuttle, shipArk),
  24: pickHome([voidSlab, voidWedge, voidGate], voidTower, voidWedge, voidTower),
}
