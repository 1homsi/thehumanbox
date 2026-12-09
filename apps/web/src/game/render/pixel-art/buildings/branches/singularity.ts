import { Art, C, ROOF, WALL, finish, gable, isLit, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { roofOf, side } from '../homes.ts'
import { cone, dome, drum } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]

interface Site {
  a: Art
  w: number
  x: number
  g: number
  cx: number
  st: number
  H: number
  lit: boolean
  flip: boolean
}

const FLOORS: Record<string, number> = {
  Hut: 1,
  House: 1,
  TownHouse: 3,
  Manor: 2,
  Apartment: 5,
  Skyscraper: 7,
}

function site(look: Look): Site {
  const w = Math.max(8, look.fw * 8 - 2)
  const H = look.fh * 8 + 22
  const a = new Art(w + 22, H + 20)
  const x = 11
  const st = Math.max(1, Math.min(FLOORS[look.kind] ?? 1, Math.floor((H - 16) / 6)))
  return { a, w, x, g: a.h - 2, cx: x + (w >> 1) - 1, st, H, lit: isLit(look), flip: side(look) === 0 }
}

const RADII = [2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14]
const radius = (n: number) => RADII.filter((r) => r <= Math.max(2, n)).pop() ?? 2

function pane(a: Art, x: number, y: number, w: number, h: number, lit: boolean): Art {
  return a.rect(x, y, w, h, lit ? C.gold4 : C.blue2).hline(x, y, w, lit ? C.gold5 : C.blue4)
}

function slab(a: Art, x: number, y: number, w: number, h: number) {
  a.rect(x, y, w, h, C.grey0)
    .vline(x, y, h, C.grey2)
    .hline(x, y, w, C.grey2)
    .vline(x + w - 1, y + 1, h - 1, C.blue0)
}

const CELL: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]

function cell(a: Art, x: number, y: number, roof: Ramp, lit: boolean) {
  a.rect(x, y, 4, 4, C.grey9)
    .vline(x + 3, y, 4, C.grey8)
    .hline(x, y + 3, 4, C.grey7)
    .hline(x, y, 4, roof[1])
    .set(x + 1, y + 2, lit ? C.gold5 : C.grey1)
}

function overseerSpire(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, CELL)
  const tw = w >= 20 ? 6 : 4
  const th = Math.max(14, Math.min(H - 3, 14 + st * 5))
  const tx = cx + 1 - (tw >> 1)
  const half = ((w - tw) >> 1) + 3
  const levels = Math.max(1, Math.min(st + 1, Math.floor((th - 8) / 5)))
  for (let k = 0; k < levels; k++) {
    const room = half - k * 5
    const n = Math.max(k === 0 ? 1 : 0, Math.floor((room + 1) / 5))
    for (let i = 0; i < n; i++) {
      cell(a, tx - 5 * (i + 1), g - 5 * (k + 1) + 1, roof, lit)
      cell(a, tx + tw + 1 + 5 * i, g - 5 * (k + 1) + 1, roof, lit)
    }
  }
  slab(a, tx, g - th, tw, th)
  a.hline(tx + 1, g - th + 3, tw - 2, lit ? C.red5 : C.red4)
  a.set(cx, g - th + 3, C.gold5).vline(cx, g - th - 2, 2, C.grey3)
  return finish(a)
}

function panopticon(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, CELL)
  const rows = Math.max(1, Math.min(st + 1, Math.floor((H - 12) / 5)))
  const n = Math.max(2, Math.floor((w + 1) / 5))
  const bx = x + ((w - (n * 5 - 1)) >> 1)
  for (let r = 0; r < rows; r++) {
    const inset = r > 0 && r === rows - 1 && n > 3 ? 1 : 0
    for (let i = inset; i < n - inset; i++) cell(a, bx + i * 5, g - 5 * (r + 1) + 1, roof, lit)
  }
  const th = Math.min(H - 2, rows * 5 + 10)
  const px = flip ? bx + n * 5 - 2 : bx - 3
  a.rect(px, g - th + 4, 2, th - 4, C.grey1).vline(px, g - th + 4, th - 4, C.grey2)
  slab(a, px - 3, g - th, 8, 4)
  a.hline(px - 2, g - th + 2, 6, lit ? C.red5 : C.red3).set(px, g - th + 2, C.gold5)
  return finish(a)
}

const WORN: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const SHADOW: Ramp = [C.tan2, C.tan1, C.tan0, C.gold0]

function shade(a: Art, x: number, y: number, w: number, h: number, from: Ramp, to: Ramp) {
  for (let k = 0; k < 4; k++) a.swap(from[k], to[k], x, y, w, h)
}

function cottage(
  a: Art,
  x: number,
  g: number,
  hw: number,
  floors: number,
  roof: Ramp,
  lit: boolean,
  boarded: boolean,
  doorLeft: boolean,
) {
  const wh = floors * 6
  const half = Math.max(3, hw >> 1)
  const top = g - wh - Math.ceil(half / 2) - 2
  gable(a, x + half - 1, top, half, roof, WORN, 3, true, 1)
  wall(a, x, g - wh, hw, wh, WORN)
  for (let f = 0; f < floors; f++) {
    const y = g - wh + f * 6 + 2
    for (let i = 1; i + 2 < hw; i += 4) {
      const door = f === floors - 1 && (doorLeft ? i === 1 : i + 6 >= hw)
      if (door) continue
      if (boarded && (i + f) % 8 === 1)
        a.rect(x + i, y, 2, 2, C.tan1)
          .set(x + i, y, C.tan3)
          .set(x + i + 1, y + 1, C.tan3)
      else pane(a, x + i, y, 2, 2, lit)
    }
  }
  const dx = doorLeft ? x + 1 : x + hw - 4
  a.rect(dx, g - 4, 2, 4, C.tan0).set(dx + 1, g - 2, C.gold4)
}

function shadowCottage(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, ROOF.wood)
  const mw = Math.max(4, Math.min(8, (w >> 2) + 1))
  const mh = Math.min(H - 2, 16 + st * 6)
  const mx = flip ? x - 3 : x + w - mw + 3
  slab(a, mx, g - mh, mw, mh)
  const floors = Math.max(1, Math.min(st, Math.floor((H - 12) / 6)))
  const hw = Math.max(8, Math.min(w, w - mw + 4)) & ~1
  const hx = flip ? x + w - hw : x
  cottage(a, hx, g, hw, floors, roof, lit, false, flip)
  const sw = hw >> 1
  const sx = flip ? hx - 2 : hx + hw - sw
  shade(a, sx, 0, sw + 2, g, WORN, SHADOW)
  shade(a, sx, 0, sw + 2, g, roof, [roof[2], roof[3], roof[3], C.gold0])
  return finish(a)
}

function slabRow(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, ROOF.wood)
  const mw = Math.max(6, Math.min(12, (w >> 1) - 1))
  const mh = Math.min(H - 2, 18 + st * 6)
  slab(a, cx + 1 - (mw >> 1), g - mh, mw, mh)
  a.hline(cx, g - mh + 4, 2, isLit(look) ? C.red5 : C.grey3)
  const floors = Math.max(1, Math.min(st, Math.floor((H - 14) / 6)))
  const hw = Math.max(6, Math.min(12, ((w - 2) >> 1) & ~1))
  cottage(a, x - 1, g, hw, floors, roof, lit, true, true)
  if (w >= 14) cottage(a, x + w - hw + 1, g, hw, Math.max(1, floors - 1), roof, lit, true, false)
  shade(a, cx - (mw >> 1) - 1, 0, mw + 4, g, WORN, SHADOW)
  return finish(a)
}

const CUBE: Ramp = [C.grey8, C.grey6, C.grey5, C.grey4]

function cube(a: Art, x: number, y: number, s = 3) {
  a.rect(x, y, s, s, CUBE[1])
    .hline(x, y, s, CUBE[0])
    .vline(x + s - 1, y + 1, s - 1, CUBE[2])
    .set(x + s - 1, y + s - 1, CUBE[3])
}

function unmadeHouse(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, ROOF.tile)
  const floors = Math.max(1, Math.min(st, Math.floor((H - 16) / 6)))
  const hw = w & ~1
  cottage(a, x, g, hw, floors, roof, lit, false, !flip)
  const b = a.bounds()!
  const top = b.y0
  const cut = Math.max(3, hw >> 1)
  const steps = Math.ceil(cut / 3)
  for (let k = 0; k < steps; k++) {
    const row = top + (k + 1) * Math.max(2, Math.floor((g - top - 4) / (steps + 1)))
    const c0 = hw - cut + 3 * k
    for (let i = 0; i < 3; i++) {
      if (c0 + i >= hw) continue
      const c = flip ? x + hw - 1 - (c0 + i) : x + c0 + i
      for (let y = top - 1; y < row; y++) a.set(c, y, 0)
    }
    const cxk = flip ? x + hw - c0 - 3 : x + c0
    cube(a, cxk, row - 3)
    if (k % 2 === 0 && row - 8 - 2 * k > top - 4) cube(a, cxk + (flip ? -1 : 1), row - 8 - 2 * k, 2)
  }
  const wx = flip ? x - 2 : x + hw + 1
  for (let j = 0; j < 4; j++)
    a.set(wx, g - 1 - j * 2, CUBE[0]).set(wx + (j % 2 ? 1 : -1), g - 2 - j * 2, CUBE[2])
  return finish(a)
}

function cubeHeap(look: Look): Art {
  const { a, w, x, g, st, H, flip } = site(look)
  const roof = roofOf(look, ROOF.tile)
  const s = w >= 22 ? 4 : 3
  const n = Math.max(2, Math.floor((w - 4) / s))
  const tiers = Math.max(2, Math.min(n, st + 2, Math.floor((H - 12) / s)))
  const hx = flip ? x + w - n * s : x
  let topY = g
  for (let t = 0; t < tiers; t++) {
    const m = n - t
    const ox = hx + ((t * s) >> 1)
    for (let i = 0; i < m; i++) cube(a, ox + i * s, g - (t + 1) * s, s)
    topY = g - (t + 1) * s
  }
  const fx = hx + (((tiers - 1) * s) >> 1)
  for (let i = 0; i < 4; i++) a.hline(fx - 1 + i, topY - 1 - i, 2, i === 0 ? roof[3] : roof[1 + (i % 2)])
  a.rect(hx + 1, g - s * 2 + 1, 2, s * 2 - 1, C.grey1)
  const ph = Math.max(8, Math.min(H - 4, g - topY + 6))
  const px = flip ? hx - 6 : hx + n * s + 1
  a.vline(px, g - ph, ph, C.grey7)
    .hline(px, g - ph, 4, C.grey7)
    .vline(px + 4, g - ph, ph - 2, C.grey7)
  a.vline(px + 2, g - ph + 2, ph - 5, C.grey8).hline(px + 2, g - 3, 3, C.grey7)
  return finish(a)
}

const SOFT: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const LEAF: Ramp = [C.green5, C.green4, C.green3, C.green2]
const BLOOM = [C.red5, C.plum5, C.gold5] as const

function tree(a: Art, x: number, g: number, h: number, r: number, bloom: number) {
  a.rect(x, g - h, 2, h, C.tan1).vline(x, g - h, h, C.tan2)
  dome(a, x, g - h - r - 1, r, LEAF)
  a.hline(x - r + 1, g - h - 1, r * 2, LEAF[2])
  a.set(x - 1, g - h - r + 1, BLOOM[bloom % 3]).set(x + 2, g - h - 2, BLOOM[(bloom + 1) % 3])
}

function whiteDome(a: Art, cx: number, base: number, r: number, roof: Ramp) {
  dome(a, cx, base - r, r, SOFT)
  a.hline(cx - r + 2, base - 1, r * 2 - 2, roof[1])
  a.hline(cx - 1, base - r, 4, roof[0])
}

function gardenDome(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, ROOF.copper)
  const r = radius(Math.min(10, (w >> 1) - 1 + (st > 1 ? 1 : 0)))
  const dh = st >= 3 ? Math.max(0, Math.min(st * 4, H - r - 6)) : 0
  const tr = w >= 20 ? 3 : 2
  const th = Math.min(H - tr * 2 - 4, tr + 3 + (dh >> 1))
  tree(a, x - 1, g, th, tr, 0)
  tree(a, x + w - 1, g, th + 1, tr, 1)
  if (dh) {
    drum(a, cx - r + 3, g - dh, r * 2 - 4, dh, SOFT)
    for (let y = g - dh + 2; y < g - 3; y += 4) a.hline(cx - r + 4, y, r * 2 - 6, lit ? C.gold5 : C.blue4)
  }
  whiteDome(a, cx, g - dh, r, roof)
  if (!dh) for (let i = -2; i <= 3; i += 5) pane(a, cx + i - (i > 0 ? 1 : 0), g - r + 2, 2, 1, lit)
  a.rect(cx, g - 3, 2, 3, lit ? C.gold4 : C.grey6)
    .set(cx, g - 4, C.grey7)
    .set(cx + 1, g - 4, C.grey7)
  return finish(a)
}

function domeCluster(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, ROOF.copper)
  const terrace = st >= 3 ? Math.min(st * 3, H - 16) : 0
  if (terrace) {
    wall(a, x, g - terrace, w, terrace, SOFT, false)
    a.hline(x - 1, g - terrace - 1, w + 2, LEAF[2]).hline(x, g - terrace - 2, w, LEAF[1])
    for (let y = g - terrace + 2; y < g - 2; y += 4)
      for (let i = 2; i + 2 < w; i += 5) pane(a, x + i, y, 2, 2, lit)
  }
  const base = g - terrace - (terrace ? 2 : 0)
  const R = radius(Math.min(8, (w >> 2) + 2))
  const r2 = radius(Math.max(2, R - 2))
  tree(a, flip ? cx + R - 1 : cx - R + 1, base, R + 2, w >= 20 ? 3 : 2, 2)
  whiteDome(a, flip ? x + r2 - 1 : x + w - r2 - 1, base, r2, roof)
  if (w >= 16) whiteDome(a, flip ? x + w - r2 - 1 : x + r2 - 1, base, r2, roof)
  whiteDome(a, cx, base, R, roof)
  a.rect(cx, base - 3, 2, 3, C.grey5).set(cx, base - R + 2, lit ? C.gold5 : C.blue4)
  for (let i = x - 1; i < x + w + 1; i++)
    if (Math.abs(i - cx - 0.5) > 2) a.set(i, g - 1, (i & 1) === 0 ? LEAF[1] : LEAF[2])
  return finish(a)
}

const DOTTED: Ramp = [C.grey2, C.grey1, C.grey0, C.blue0]
const VEIL: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]

function dotted(a: Art, x: number, y: number, w: number, h: number) {
  wall(a, x, y, w, h, DOTTED, false)
  for (let j = 1; j < h - 1; j += 2)
    for (let i = 1 + (j % 4 === 1 ? 0 : 1); i < w - 1; i += 2) a.set(x + i, y + j, C.grey9)
}

function oracleShrine(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, VEIL)
  const mw = Math.max(3, Math.min(6, (w >> 2) + 1))
  const mh = Math.min(H - 2, 14 + st * 5)
  const mx = flip ? x - 2 : x + w - mw + 2
  slab(a, mx, g - mh, mw, mh)
  a.set(mx + (mw >> 1), g - mh + 3, C.grey9)
  const tiers = Math.max(1, Math.min(st, Math.floor((H - 10) / 8)))
  const sw0 = Math.max(6, Math.min(16, w - mw - 2)) & ~1
  const sx0 = flip ? x + w - sw0 : x
  let base = g
  for (let t = 0; t < tiers; t++) {
    const sw = Math.max(4, sw0 - t * 4)
    const sx = sx0 + ((sw0 - sw) >> 1)
    const sh = 5
    dotted(a, sx, base - sh, sw, sh)
    const half = (sw >> 1) + 1
    gable(a, sx + (sw >> 1) - 1, base - sh - (half >> 1) - 3, half, roof, null, 2, true)
    base -= sh + (half >> 1) + 2
  }
  const dx = flip ? sx0 : sx0 + sw0 - 3
  a.rect(dx, g - 4, 3, 4, C.grey0).set(dx + 1, g - 2, lit ? C.gold5 : C.gold3)
  for (let i = 0; i < 3; i++) a.set(flip ? sx0 - 2 - i * 2 : sx0 + sw0 + 1 + i * 2, g - 1, C.grey9)
  return finish(a)
}

function oracleRing(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, VEIL)
  const mw = w >= 20 ? 6 : 4
  const mh = Math.min(H - 6, 12 + st * 5)
  slab(a, cx + 1 - (mw >> 1), g - mh, mw, mh)
  a.set(cx, g - mh + 3, C.grey9).set(cx + 1, g - mh + 3, C.grey9)
  const R = (mw >> 1) + 3
  for (let i = -R; i <= R + 1; i++) {
    const t = Math.abs(i - 0.5) / (R + 0.5)
    if ((i + R) % 2) continue
    a.set(cx + i, g - mh - Math.round(Math.sqrt(Math.max(0, 1 - t * t)) * 3) + 1, C.grey9)
  }
  const sw = Math.max(4, Math.min(8, (w - mw) >> 1))
  const sh = Math.max(4, Math.min(st * 3 + 2, mh - 8))
  for (const s of [-1, 1]) {
    const sx = s < 0 ? x - 1 : x + w - sw + 1
    dotted(a, sx, g - sh, sw, sh)
    cone(a, sx + (sw >> 1) - 1, g - sh - 5, sw + 2, 5, roof, 1, false)
    const dx = s < 0 ? sx + sw - 2 : sx
    a.rect(dx, g - 3, 2, 3, C.grey0).set(dx + (s < 0 ? 0 : 1), g - 2, lit ? C.gold5 : C.gold3)
  }
  return finish(a)
}

const COPPER: Ramp = [C.gold3, C.red3, C.red2, C.red1]

function signalWall(a: Art, x: number, g: number, w: number, h: number, gap: number) {
  for (let i = 0; i < w; i++) {
    if (Math.abs(i - gap) <= 1) continue
    for (let j = 0; j < h; j++) {
      const c = j === 0 ? COPPER[0] : (i + j) % 2 === 0 ? COPPER[1] : COPPER[2]
      a.set(x + i, g - 1 - j, c)
    }
  }
  a.vline(x + gap - 2, g - h - 1, h + 1, C.grey3).vline(x + gap + 2, g - h - 1, h + 1, C.grey3)
}

function refuserCottage(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, ROOF.wood)
  const hw = w & ~1
  const half = hw >> 1
  const steep = half <= 10
  const rise = steep ? half + 2 : Math.ceil(half / 2) + 2
  const floors = Math.max(1, Math.min(st, Math.floor((H - rise - 6) / 6)))
  const wh = floors * 6 + 2
  gable(a, x + half - 1, g - wh - rise, half, roof, WALL.stone, 3, !steep, 1)
  wall(a, x, g - wh, hw, wh, WALL.stone)
  for (let f = 0; f < floors; f++)
    for (let i = 2; i + 3 < hw; i += 5) pane(a, x + i, g - wh + 2 + f * 6, 2, 2, lit)
  const ch = flip ? x + 2 : x + hw - 4
  a.rect(ch, g - wh - 5, 2, 4, C.grey6).hline(ch, g - wh - 5, 2, C.grey8)
  const gap = flip ? hw - 4 : 3
  a.rect(x + gap - 1, g - 5, 3, 5, C.tan1).set(x + gap, g - 3, C.grey8)
  signalWall(a, x - 2, g, hw + 4, Math.min(4, wh - 2), gap + 2)
  return finish(a)
}

function refuserTower(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, ROOF.wood)
  const tw = Math.max(6, Math.min(12, w - 6)) & ~1
  const th = Math.max(8, Math.min(st * 6 + 6, H - tw + 1))
  const tx = cx + 1 - (tw >> 1)
  drum(a, tx, g - th, tw, th, WALL.stone)
  for (let y = g - th + 2; y < g - 4; y += 3) a.hline(tx + 1 + (y % 2), y, 2, C.grey5)
  for (let y = g - th + 3; y < g - 6; y += 6) pane(a, cx, y, 2, 2, lit)
  cone(a, cx, g - th - (tw >> 1) - 2, tw + 2, (tw >> 1) + 2, roof, 1, false)
  const gap = (tw >> 1) + (flip ? -3 : 3) + (tx - x) + 2
  a.rect(x + gap - 3, g - 4, 2, 4, C.tan1)
  const ww = w + 4
  for (let i = 0; i < ww; i += 3) {
    if (Math.abs(i - gap + 2) <= 2) continue
    a.vline(x - 2 + i, g - 7, 7, C.grey2).rect(x - 2 + i + 1, g - 6, 1, 4, i % 2 ? C.grey9 : C.grey8)
  }
  a.hline(x - 2, g - 1, ww, C.grey3)
  for (let i = 0; i < ww; i++) if (Math.abs(i - gap + 2) <= 1) a.set(x - 2 + i, g - 1, 0)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  the_overseer: (look) => pick(look, [overseerSpire, panopticon])(look),
  left_behind: (look) => pick(look, [shadowCottage, slabRow])(look),
  paperclip_age: (look) => pick(look, [unmadeHouse, cubeHeap])(look),
  benevolent_garden: (look) => pick(look, [gardenDome, domeCluster])(look),
  oracle_cults: (look) => pick(look, [oracleShrine, oracleRing])(look),
  the_refusers: (look) => pick(look, [refuserCottage, refuserTower])(look),
}
