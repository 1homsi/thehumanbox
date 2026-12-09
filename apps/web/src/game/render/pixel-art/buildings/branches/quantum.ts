import { Art, C, finish, gable, isLit } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import { dome } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]

const BODY: Record<string, number> = {
  Hut: 9,
  House: 12,
  TownHouse: 22,
  Manor: 15,
  Apartment: 34,
  Skyscraper: 42,
}

interface Site {
  a: Art
  w: number
  x: number
  g: number
  cx: number
  room: number
  lit: boolean
  flip: boolean
  tall: boolean
  big: boolean
  kind: string
  v: number
  trim: number
  trimShade: number
}

function site(look: Look, least = 8): Site {
  const tall = look.kind === 'Apartment' || look.kind === 'Skyscraper'
  const w = Math.max(least, look.fw * 8 - 2 - (tall && look.fw >= 5 ? 8 : 0))
  const a = new Art(w + 22, look.fh * 8 + 44)
  const x = 11
  const [trim, trimShade] = accent(look)
  return {
    a,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    room: look.fh * 8 + 22,
    lit: isLit(look),
    flip: side(look) === 0,
    tall,
    big: look.fw >= 3,
    kind: look.kind,
    v: look.variant,
    trim,
    trimShade,
  }
}

const bodyH = (s: Site, extra: number, own = BODY[s.kind] ?? 12) => Math.max(5, Math.min(own, s.room - extra))

const hash = (i: number, j: number) => ((i * 374761393 + j * 668265263) >>> 7) % 97

function pane(a: Art, x: number, y: number, w: number, h: number, lit: boolean) {
  a.rect(x, y, w, h, lit ? C.gold4 : C.blue2).hline(x, y, w, lit ? C.gold5 : C.blue4)
}

const SHACK: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const RUSTY: Ramp = [C.red3, C.red2, C.red1, C.red0]
const SLEEK: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const TIN: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]

function seam(s: Site, sx: number, top: number) {
  const { a, g } = s
  for (let y = top; y < g; y++) {
    const k = (y + s.v) % 3
    a.set(sx + (k === 0 ? -1 : k === 1 ? 0 : 1), y, (y & 1) === 0 ? C.plum5 : C.blue5)
    a.set(sx, y, (y & 1) === 0 ? C.blue5 : C.plum4)
  }
}

function shackHalf(s: Site, look: Look, x: number, w: number, h: number, tin: boolean) {
  const { a, g, lit } = s
  const wall = tin ? TIN : SHACK
  a.rect(x, g - h, w, h, wall[1]).vline(x, g - h, h, wall[0])
  if (tin) for (let i = x + 1; i < x + w; i += 2) a.vline(i, g - h + 1, h - 1, wall[2])
  else for (let j = g - h + 2; j < g; j += 3) a.hline(x, j, w, wall[2])
  a.rect(x + 2, g - h + 3, 2, 2, C.grey1)
  if (lit) a.set(x + 2, g - h + 4, C.gold4)
  for (let f = g - h + 9; f < g - 5; f += 7) pane(a, x + 2, f, 2, 2, lit)
  a.rect(x + w - 4, g - 5, 3, 5, C.gold0).set(x + w - 3, g - 3, C.tan4)
  const roof = roofOf(look, RUSTY)
  for (let j = 0; j < 3; j++)
    a.hline(x - 1, g - h - 3 + j, w + 1 - j, j === 0 ? roof[0] : j === 2 ? roof[3] : roof[1])
  a.set(x + 3, g - h - 3, roof[2]).set(x + 4, g - h - 2, roof[0])
}

function slumSplit(look: Look): Art {
  const s = site(look, 12)
  const { a, w, x, g, lit, flip } = s
  const h = bodyH(s, 5)
  const lw = w >> 1
  const rw = w - lw
  const sh = Math.max(5, h - 3)
  const left = flip ? x + rw : x
  const right = flip ? x : x + lw
  shackHalf(s, look, left, lw, sh, false)
  a.rect(right, g - h, rw, h, SLEEK[1]).hline(right, g - h, rw, SLEEK[0])
  a.vline(flip ? right : right + rw - 1, g - h, h, SLEEK[3])
  a.hline(right, g - h - 1, rw, s.trim)
  for (let f = g - h + 3; f < g - 3; f += 6) {
    a.rect(right + (rw >> 1) - 1, f, 3, 3, C.blue3).set(right + (rw >> 1), f + 1, lit ? C.gold5 : C.blue5)
  }
  seam(s, flip ? x + rw : x + lw, g - h - 1)
  return finish(a)
}

function slumDome(look: Look): Art {
  const s = site(look, 12)
  const { a, w, x, g, flip } = s
  const h = bodyH(s, 5)
  const lw = w >> 1
  const rw = w - lw
  const left = flip ? x + rw : x
  const right = flip ? x : x + lw
  shackHalf(s, look, left, lw, Math.max(5, h - 2), true)
  const r = Math.min(rw, h)
  const bx = flip ? right + rw : right
  const dir = flip ? -1 : 1
  for (let i = 0; i < r; i++) {
    const hh = Math.round(Math.sqrt(Math.max(0, r * r - i * i)) * (h / r))
    const c = i < r * 0.4 ? SLEEK[1] : i < r * 0.8 ? SLEEK[2] : SLEEK[3]
    a.vline(bx + dir * i, g - hh, hh, c)
    if (hh > 0) a.set(bx + dir * i, g - hh, i < r * 0.5 ? SLEEK[0] : SLEEK[2])
  }
  if (r >= 5) {
    for (let j = g - h + 4; j < g - 3; j += 6)
      a.rect(bx + dir * 2 - (flip ? 1 : 0), j, 2, 2, s.lit ? C.gold5 : C.blue3)
  }
  a.hline(Math.min(bx, bx + dir * (r - 1)), g - 1, r, s.trim)
  seam(s, flip ? x + rw : x + lw, g - h)
  return finish(a)
}

const MIRROR: Ramp = [C.grey9, C.grey8, C.grey7, C.grey5]

function mirror(s: Site, x: number, y: number, w: number, h: number) {
  const { a } = s
  a.rect(x, y, w, h, MIRROR[1])
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      const d = (i + j + s.v * 2) % 9
      if (d === 0) a.set(x + i, y + j, C.blue5)
      else if (d === 1) a.set(x + i, y + j, C.grey9)
      else if (i >= w - 2) a.set(x + i, y + j, MIRROR[2])
    }
  a.vline(x + w - 1, y, h, MIRROR[3])
}

function eye(a: Art, cx: number, y: number, big: boolean, lit: boolean) {
  const pupil = lit ? C.red4 : C.red3
  if (big) {
    a.hline(cx - 1, y, 4, C.grey2)
      .hline(cx - 2, y + 1, 6, C.grey9)
      .hline(cx - 1, y + 2, 4, C.grey2)
    a.set(cx - 3, y + 1, C.grey2).set(cx + 4, y + 1, C.grey2)
    a.set(cx, y + 1, C.grey1).set(cx + 1, y + 1, pupil)
  } else {
    a.hline(cx - 1, y, 4, C.grey9)
      .set(cx, y, C.grey1)
      .set(cx + 1, y, pupil)
  }
}

function mirrorCube(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, cx, lit } = s
  const h = bodyH(s, 2)
  mirror(s, x, g - h, w, h)
  a.hline(x - 1, g - h - 1, w + 2, s.trim).hline(x - 1, g - h - 2, w + 2, MIRROR[3])
  const big = w >= 14 && h >= 10
  eye(a, cx, g - h + 3, big, lit)
  if (h >= 20)
    for (let y = g - h + 9; y < g - 6; y += 6)
      for (let i = x + 3; i + 3 < x + w - 1; i += 6) eye(a, i + 1, y, false, lit)
  a.rect(cx, g - 4, 2, 4, C.grey2).set(cx + 1, g - 2, lit ? C.red4 : C.grey4)
  return finish(a)
}

function mirrorWedge(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, lit, flip } = s
  const h = bodyH(s, 2)
  const drop = Math.min(h - 5, Math.max(3, w >> 1))
  mirror(s, x, g - h, w, h)
  for (let i = 0; i < w; i++) {
    const cut = Math.round(((flip ? i : w - 1 - i) * drop) / Math.max(1, w - 1))
    for (let j = 0; j < cut; j++) a.set(x + i, g - h + j, 0)
    a.set(x + i, g - h + cut, s.trim)
  }
  for (let y = g - h + drop + 3; y < g - 4; y += 4)
    for (let i = x + 2; i + 2 < x + w; i += 4) {
      a.set(i, y, C.grey2).set(i + 1, y, (hash(i, y) % 3 === 0) === lit ? C.red4 : C.grey3)
    }
  const dx = flip ? x + 2 : x + w - 5
  a.rect(dx, g - 4, 3, 4, C.grey2).hline(dx, g - 4, 3, C.grey5)
  return finish(a)
}

const ROSE: Ramp = [C.plum5, C.plum4, C.plum3, C.plum2]
const TEAL: Ramp = [C.blue5, C.blue4, C.blue3, C.blue2]
const ROSE_ROOF: Ramp = [C.plum3, C.plum2, C.plum1, C.plum0]
const TEAL_ROOF: Ramp = [C.blue3, C.blue2, C.blue1, C.blue0]

function thread(s: Site, x0: number, x1: number, y: number) {
  for (let i = x0; i <= x1; i++) s.a.set(i, y, (i + s.v) % 3 === 0 ? C.grey9 : s.lit ? C.gold5 : C.plum5)
}

function twinGables(look: Look): Art {
  const s = site(look, 14)
  const { a, w, g, lit } = s
  const hw = Math.min(16, ((w - Math.max(3, w >> 3)) >> 1) & ~1)
  const gap = Math.max(3, Math.min(w - hw * 2, hw))
  const x = s.x + ((w - hw * 2 - gap) >> 1)
  const w2 = hw * 2 + gap
  const h = bodyH(s, hw >> 1) - (hw >> 1) - 1
  const pair: [Ramp, Ramp][] = [
    [ROSE, ROSE_ROOF],
    [TEAL, TEAL_ROOF],
  ]
  if (s.flip) pair.reverse()
  for (let k = 0; k < 2; k++) {
    const hx = k === 0 ? x : x + w2 - hw
    const hcx = hx + (hw >> 1) - 1
    const half = (hw >> 1) + 1
    const wall = pair[k][0]
    const wy = gable(a, hcx, g - h - half - 1, half, roofOf(look, pair[k][1]), wall, 2, false, 1)
    a.rect(hx, wy, hw, g - wy, wall[1])
      .vline(hx, wy, g - wy, wall[0])
      .vline(hx + hw - 1, wy, g - wy, wall[3])
    for (let f = wy + 2; f < g - 5; f += 6) pane(a, hcx, f, 2, 2, lit)
    a.rect(k === 0 ? hx + 1 : hx + hw - 4, g - 5, 3, 5, wall[3]).set(
      k === 0 ? hx + 3 : hx + hw - 4,
      g - 3,
      C.grey9,
    )
  }
  for (let y = g - 4; y > g - h + 1; y -= 5) thread(s, x + hw, x + w2 - hw - 1, y)
  return finish(a)
}

function twinTowers(look: Look): Art {
  const s = site(look, 14)
  const { a, w, x, g, lit, flip } = s
  const gap = Math.max(4, w >> 2)
  const tw = (w - gap) >> 1
  const h = bodyH(s, 3)
  const lowH = Math.max(6, Math.round(h * 0.6))
  for (let k = 0; k < 2; k++) {
    const tx = k === 0 ? x : x + w - tw
    const th = (k === 0) !== flip ? h : lowH
    const wall = k === 0 ? ROSE : TEAL
    const roof = roofOf(look, k === 0 ? ROSE_ROOF : TEAL_ROOF)
    a.rect(tx, g - th, tw, th, wall[1])
      .vline(tx, g - th, th, wall[0])
      .vline(tx + tw - 1, g - th, th, wall[3])
    a.hline(tx - 1, g - th - 1, tw + 2, roof[1]).hline(tx, g - th - 2, tw, roof[0])
    for (let f = g - th + 2; f < g - 5; f += 4)
      for (let i = tx + 2; i + 2 < tx + tw; i += 3) pane(a, i, f, 1, 2, lit && hash(i, f) % 2 === 0)
    a.rect(tx + (tw >> 1) - 1, g - 4, 2, 4, wall[3])
  }
  for (let y = g - 3; y > g - lowH + 1; y -= 4) thread(s, x + tw, x + w - tw - 1, y)
  const hy = g - lowH - 3
  for (let i = 0; i < gap; i++) {
    const t = i / Math.max(1, gap - 1)
    const yy = (flip ? -1 : 1) * Math.round(t * 2)
    s.a.set(x + tw + i, hy + 2 + (flip ? -yy : yy) - (flip ? 0 : 0), s.lit ? C.gold5 : C.blue5)
  }
  return finish(a)
}

const SAND: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const VIOLET_ROOF: Ramp = [C.plum4, C.plum3, C.plum2, C.plum1]

function chapelDoor(a: Art, x: number, g: number, h: number, lit: boolean) {
  a.rect(x, g - h + 1, 3, h - 1, C.blue2).set(x + 1, g - h, C.blue2)
  a.vline(x + 2, g - h + 1, h - 1, C.blue1).set(x + 2, g - 2, lit ? C.gold5 : C.blue5)
}

function die(a: Art, cx: number, y: number) {
  a.rect(cx - 1, y, 4, 4, C.grey9)
    .vline(cx + 2, y, 4, C.grey7)
    .hline(cx - 1, y + 3, 4, C.grey7)
  a.set(cx - 1 + 0, y, C.grey9)
    .set(cx, y + 1, C.grey1)
    .set(cx + 1, y + 2, C.grey1)
}

function crossChapel(look: Look): Art {
  const s = site(look, 12)
  const { a, w, x, g, cx, lit } = s
  const nw = Math.max(4, Math.min(w - 2 * Math.max(3, Math.round(w * 0.22)), s.room - 14)) & ~1
  const ww = (w - nw) >> 1
  const nx = cx - (nw >> 1) + 1
  const half = (nw >> 1) + 1
  const spire = Math.max(4, Math.min(10, (BODY[s.kind] ?? 12) >> 1))
  const h = bodyH(s, half + spire + 6)
  const wh = Math.max(5, h - 3)
  for (const [wx, right] of [
    [x, false],
    [x + w - ww, true],
  ] as const) {
    a.rect(wx, g - wh + 2, ww, wh - 2, SAND[1]).hline(wx, g - wh + 2, ww, roofOf(look, VIOLET_ROOF)[1])
    a.vline(right ? wx + ww - 1 : wx, g - wh + 2, wh - 2, right ? SAND[3] : SAND[0])
    chapelDoor(a, wx + (ww >> 1) - 1, g, Math.min(5, wh - 3), lit)
  }
  const top = g - h - half - 1
  const wy = gable(a, cx, top, half, roofOf(look, VIOLET_ROOF), SAND, 2, false, 1)
  a.rect(nx, wy, nw, g - wy, SAND[1])
    .vline(nx, wy, g - wy, SAND[0])
    .vline(nx + nw - 1, wy, g - wy, SAND[2])
  chapelDoor(a, cx - 1, g, Math.min(6, h - 2), lit)
  if (h >= 14) chapelDoor(a, cx - 1, g - h + 7, 5, lit)
  a.vline(cx, top - spire, spire, SAND[2]).vline(cx + 1, top - spire, spire, SAND[3])
  a.set(cx, top - (spire >> 1), C.blue2)
  die(a, cx, top - spire - 4)
  return finish(a)
}

function roundChapel(look: Look): Art {
  const s = site(look, 12)
  const { a, w, x, g, cx, lit } = s
  const r = Math.min(10, Math.max(4, (w >> 2) + 2))
  const h = bodyH(s, r + 5)
  a.rect(x, g - h, w, h, SAND[1]).vline(x, g - h, h, SAND[0])
  a.vline(x + w - 1, g - h, h, SAND[3]).vline(x + w - 2, g - h, h, SAND[2])
  a.hline(x, g - h, w, SAND[0])
  const n = Math.max(2, Math.floor((w - 1) / 5))
  for (let i = 0; i < n; i++) {
    const dx = x + 1 + Math.round(((w - 4) * i) / Math.max(1, n - 1))
    chapelDoor(a, dx, g, Math.min(5, h - 1), lit)
    if (h >= 16) chapelDoor(a, dx, g - 8, 4, lit)
  }
  const roof = roofOf(look, VIOLET_ROOF)
  const rr = Math.min(r, (w >> 1) - 1)
  if (rr >= 2 && DOMES.has(rr)) dome(a, cx, g - h - rr, rr, roof)
  else a.rect(cx - 1, g - h - 3, 4, 3, roof[1])
  die(a, cx, g - h - rr - 4)
  return finish(a)
}

const HAZE: Ramp = [C.grey8, C.grey7, C.blue5, C.blue4]
const SAFE: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]

function blurBlit(s: Site, src: Art) {
  const { a } = s
  for (let y = 0; y < src.h; y++)
    for (let x = 0; x < src.w; x++) {
      const c = src.get(x, y)
      if (!c || (x + y) % 2) continue
      if (!src.get(x + 2, y - 1) && y - 1 < s.g) a.set(x + 2, y - 1, C.grey8)
    }
  for (let y = 0; y < src.h; y++) {
    const sh = ((hash(y, s.v) % 3) - 1) * (y % 3 === 0 ? 1 : 0)
    for (let x = 0; x < src.w; x++) {
      const c = src.get(x, y)
      if (c) a.set(x + sh, y, hash(x, y) % 4 === 0 ? HAZE[2] : c)
    }
  }
}

function safeRoom(s: Site, x: number, w: number, h: number) {
  const { a, g, lit } = s
  a.rect(x, g - h, w, h, SAFE[1])
    .vline(x, g - h, h, SAFE[0])
    .vline(x + w - 1, g - h, h, SAFE[3])
  for (let i = 0; i < w; i++) a.set(x + i, g - h, ((i >> 1) & 1) === 0 ? C.gold4 : C.grey1)
  a.rect(x + (w >> 1) - 1, g - 4, 3, 4, SAFE[3]).set(x + (w >> 1), g - 3, C.grey6)
  a.set(x + 1, g - h + 2, lit ? C.gold5 : C.gold4)
}

function hazeHouse(look: Look): Art {
  const s = site(look, 12)
  const { a, w, x, g, lit, flip } = s
  const sw = Math.max(5, Math.round(w * 0.35))
  const hw = w - sw + 1
  const hx = flip ? x + sw - 1 : x
  const half = (hw >> 1) + 1
  const h = bodyH(s, half + 4)
  const src = new Art(a.w, a.h)
  const hcx = hx + (hw >> 1) - 1
  const wy = gable(src, hcx, g - h - half - 1, half, roofOf(look, TEAL_ROOF), HAZE, 2, false, 1)
  src.rect(hx, wy, hw, g - wy, HAZE[0]).vline(hx + hw - 1, wy, g - wy, HAZE[2])
  for (let f = wy + 2; f < g - 3; f += 6) pane(src, hcx - 2, f, 2, 2, lit)
  blurBlit(s, src)
  const sh = Math.max(5, Math.min(8, h - 2))
  safeRoom(s, flip ? x : x + w - sw, sw, sh)
  return finish(a)
}

function hazeTower(look: Look): Art {
  const s = site(look, 12)
  const { a, w, x, g, cx, lit } = s
  const h = bodyH(s, 4)
  const src = new Art(a.w, a.h)
  src
    .rect(x, g - h, w, h, HAZE[1])
    .vline(x, g - h, h, HAZE[0])
    .vline(x + w - 1, g - h, h, HAZE[3])
  const roof = roofOf(look, TEAL_ROOF)
  src.hline(x - 1, g - h - 1, w + 2, roof[1]).hline(x, g - h - 2, w, roof[0])
  for (let y = g - h + 2; y < g - 8; y += 5)
    for (let i = x + 2; i + 2 < x + w; i += 4) pane(src, i, y, 2, 2, lit)
  blurBlit(s, src)
  const sw = Math.max(6, Math.min(12, w >> 1))
  safeRoom(s, cx - (sw >> 1) + 1, sw, Math.min(7, h - 2))
  return finish(a)
}

const DOMES = new Set([2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16])
const ICE: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const CABIN: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]

function frost(a: Art, x: number, y: number, w: number) {
  for (let i = 0; i < w; i++) a.set(x + i, y, i % 3 === 1 ? C.blue5 : C.grey9)
}

function cabin(s: Site, look: Look, x: number, w: number, h: number) {
  const { a, g, lit } = s
  a.rect(x, g - h, w, h, CABIN[1])
    .vline(x, g - h, h, CABIN[0])
    .vline(x + w - 1, g - h, h, CABIN[3])
  const roof = roofOf(look, ICE)
  a.hline(x - 1, g - h - 1, w + 2, roof[1]).hline(x - 1, g - h - 2, w + 2, roof[0])
  frost(a, x, g - h - 2, w)
  pane(a, x + 1, g - h + 2, 2, 2, lit)
  a.rect(x + w - 3, g - 4, 2, 4, CABIN[3])
}

function canister(look: Look): Art {
  const s = site(look, 12)
  const { a, w, x, g, flip } = s
  const cw = Math.max(6, Math.round(w * 0.55)) & ~1
  const qw = w - cw
  const r = cw >> 1
  const h = bodyH(s, r + 2)
  const kx = flip ? x + qw : x
  const kcx = kx + r - 1
  a.rect(kx, g - h, cw, h, ICE[1]).vline(kx, g - h, h, ICE[0])
  a.rect(kx + cw - Math.max(1, cw >> 2), g - h, Math.max(1, cw >> 2), h, ICE[2]).vline(
    kx + cw - 1,
    g - h,
    h,
    ICE[3],
  )
  if (DOMES.has(r)) dome(a, kcx, g - h - r + 1, r, ICE)
  for (let y = g - h + 3; y < g - 2; y += 5) frost(a, kx, y, cw)
  a.rect(kx - 1, g - 2, cw + 2, 2, C.grey5)
  if (qw >= 4) cabin(s, look, flip ? x : x + cw, qw, Math.min(7, Math.max(5, h >> 1)))
  else a.hline(kx, g - h - r, cw, accent(look)[0])
  return finish(a)
}

function chandelier(look: Look): Art {
  const s = site(look, 12)
  const { a, w, x, g, cx } = s
  const h = bodyH(s, 2, (BODY[s.kind] ?? 12) + (s.tall ? 0 : 6))
  const ch = Math.max(4, Math.min(7, h >> 2))

  const fh = h - ch
  a.vline(x, g - h, h, C.grey4).vline(x + w - 1, g - h, h, C.grey3)
  a.hline(x, g - h, w, C.grey5).hline(x, g - h + 1, w, C.grey4)
  const tiers = Math.max(2, Math.min(5, Math.floor((fh - 4) / 3)))
  let pw = w - 4
  for (let t = 0; t < tiers; t++) {
    const y = g - h + 3 + t * 3
    a.vline(cx - (pw >> 2), y - 2, 2, C.blue4).vline(cx + 1 + (pw >> 2), y - 2, 2, C.blue4)
    a.hline(cx - (pw >> 1) + 1, y, pw, t % 2 ? C.blue5 : C.grey9)
    a.set(cx - (pw >> 1) + 1, y, C.grey9).set(cx + (pw >> 1), y, C.blue4)
    pw = Math.max(2, pw - 4)
  }
  const by = g - h + 3 + tiers * 3
  a.rect(cx - 1, by - 2, 4, 3, ICE[1]).hline(cx - 1, by, 4, ICE[2])
  cabin(s, look, x + 1, w - 2, ch)
  return finish(a)
}

const VAULT: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]

function code(s: Site, x: number, y: number, w: number) {
  for (let i = 0; i < w; i++) {
    const k = hash(i, y + s.v)
    s.a.set(x + i, y, k % 3 === 0 ? (s.lit ? C.green5 : C.green4) : k % 3 === 1 ? C.grey2 : C.grey3)
  }
}

function vaultDoor(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, cx, lit } = s
  const h = bodyH(s, 2, Math.round((BODY[s.kind] ?? 12) * 0.85))
  const top = g - h
  for (let j = 0; j < h; j++) {
    const inset = j < 2 ? 2 - j : 0
    a.hline(x + inset, top + j, w - inset * 2, VAULT[1])
    a.set(x + inset, top + j, VAULT[0]).set(x + w - 1 - inset, top + j, VAULT[3])
  }
  a.hline(x + 2, top, w - 4, s.trim)
  code(s, x + 2, top + 2, w - 4)
  const r = Math.max(2, Math.min(6, (h - 5) >> 1, w >> 2))
  const dcx = cx
  const dcy = g - r - 2
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r + 1; i++) {
      const d = Math.hypot(i - 0.5, j)
      if (d > r + 0.3) continue
      a.set(dcx + i, dcy + j, d > r - 0.9 ? C.grey8 : (i + j) % 2 === 0 ? VAULT[2] : VAULT[3])
    }
  a.hline(dcx - r + 1, dcy, r * 2, C.grey8).vline(dcx, dcy - r + 1, r * 2 - 1, C.grey8)
  a.rect(dcx, dcy, 2, 1, lit ? C.green5 : C.red3)
  for (let f = top + 5; f < g - 4; f += 5) {
    a.rect(x + 2, f, 2, 2, C.grey2)
    a.rect(x + w - 4, f, 2, 2, C.grey2)
  }
  a.hline(x - 1, g - 1, w + 2, VAULT[3])
  return finish(a)
}

function turnTower(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, cx, lit } = s
  const h = bodyH(s, 4)
  const sh = s.big ? 6 : 5
  const n = Math.max(1, Math.floor(h / sh))
  for (let k = 0; k < n; k++) {
    const off = ((k + s.v) % 3) - 1
    const sx = x + off * 2
    const y = g - (k + 1) * sh
    a.rect(sx, y, w, sh, VAULT[1])
      .hline(sx, y, w, VAULT[0])
      .vline(sx + w - 1, y, sh, VAULT[3])
    a.vline(sx, y, sh, VAULT[0])
    for (let j = 1; j < sh - 1; j++)
      for (let i = 1; i < w - 1; i++) {
        const diag = off >= 0 ? (i + j) % 4 === 0 : (i - j + 64) % 4 === 0
        if (diag) a.set(sx + i, y + j, VAULT[3])
      }
    if (sh >= 5 && k > 0) code(s, sx + 2, y + 2, Math.max(1, w - 4))
    if (k > 0 && lit) a.set(sx + 2 + (hash(k, 1) % Math.max(1, w - 4)), y + 3, C.green5)
  }
  a.rect(cx - 1, g - 4, 4, 4, C.grey2).set(cx, g - 2, lit ? C.green5 : C.grey5)
  const top = g - n * sh
  a.hline(cx - 2, top - 1, 6, s.trim).vline(cx, top - 3, 2, C.grey6)
  a.hline(cx - 1, top - 4, 4, C.grey8)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  probability_slums: (look) => pick(look, [slumSplit, slumDome])(look),
  observer_state: (look) => pick(look, [mirrorCube, mirrorWedge])(look),
  entangled_towns: (look) => pick(look, [twinGables, twinTowers])(look),
  uncertain_church: (look) => pick(look, [crossChapel, roundChapel])(look),
  decoherence: (look) => pick(look, [hazeHouse, hazeTower])(look),
  cold_labs: (look) => pick(look, [canister, chandelier])(look),
  cipher_war: (look) => pick(look, [vaultDoor, turnTower])(look),
}
