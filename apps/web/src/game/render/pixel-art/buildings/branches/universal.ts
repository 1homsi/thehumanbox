import { Art, C, ROOF, finish, gable } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { ground, pick } from './atomic.ts'
import { line, orb, room } from './nebular.ts'

const CENSUS: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]
const PEARL: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const CREAM: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const WORN: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const SANDSTONE: Ramp = [C.gold5, C.gold4, C.tan3, C.tan2]
const WATCH: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const RAINBOW = [C.red4, C.gold4, C.green3, C.blue3, C.plum3]

function block(a: Art, x: number, y: number, w: number, h: number, r: Ramp) {
  a.rect(x, y, w, h, r[1])
    .hline(x, y, w, r[0])
    .rect(x + w - 2, y + 1, 2, h - 1, r[2])
    .hline(x, y + h - 1, w, r[3])
}

function arches(a: Art, x: number, y: number, w: number, h: number, ow: number, pier: number, fill: number) {
  for (let ox = x + pier; ox + ow <= x + w - pier + 1; ox += ow + pier)
    for (let j = 1; j < h; j++)
      for (let i = 0; i < ow; i++) {
        if (j === 1 && (i === 0 || i === ow - 1) && ow >= 3) continue
        a.set(ox + i, y + j, fill)
      }
}

function plates(a: Art, x: number, y: number, w: number, ow: number, pier: number, k0: number) {
  let k = k0
  for (let ox = x + pier; ox + ow <= x + w - pier + 1; ox += ow + pier, k++) {
    const px = ox + ((ow - 2) >> 1)
    a.hline(px, y, 2, C.grey9).set(px + (k % 2), y, C.red3)
  }
}

function censusArcade(look: Look): Art {
  const { a, w, x, g, h, lit, tall } = ground(look)
  const [band, shade] = accent(look)
  const H = Math.min(tall ? h : Math.max(7, h - 1), room(look) - 3)
  const rh = tall ? 8 : H
  const tiers = Math.max(1, Math.floor(H / rh))
  const ax = x - 3
  const aw = w + 6
  for (let t = 0; t < tiers; t++) {
    const y = g - (t + 1) * rh
    block(a, ax, y, aw, rh, CENSUS)
    arches(
      a,
      ax,
      y + 2,
      aw,
      rh - 2,
      3,
      2,
      t === 0 ? C.grey2 : lit && (t + look.variant) % 2 ? C.gold4 : C.grey3,
    )
    plates(a, ax, y + 1, aw, 3, 2, t)
  }
  const top = g - tiers * rh
  a.hline(ax, top - 1, aw, band).hline(ax + 1, top - 2, aw - 2, shade)
  return finish(a)
}

function censusTiers(look: Look): Art {
  const { a, w, x, g, h, lit, tall } = ground(look)
  const [band, shade] = accent(look)
  const H = Math.min(tall ? h : h + 2, room(look) - 3)
  const rh = 6
  const tiers = Math.max(2, Math.floor(H / rh))
  let k = 0
  for (let t = 0; t < tiers; t++) {
    const inset = Math.min(t * 3, (w >> 1) - 4)
    const y = g - (t + 1) * rh
    block(a, x + inset, y, w - inset * 2, rh, CENSUS)
    arches(a, x + inset, y + 2, w - inset * 2, rh - 2, 2, 2, t === 0 ? C.grey2 : lit ? C.gold5 : C.grey3)
    plates(a, x + inset, y + 1, w - inset * 2, 2, 2, k++)
    a.hline(x + inset, y, w - inset * 2, t === tiers - 1 ? band : CENSUS[0])
  }
  const top = g - tiers * rh
  const fx = x + (w >> 1) - 1
  a.vline(fx, top - 5, 5, C.grey4)
    .rect(fx + 1, top - 5, 3, 2, band)
    .set(fx + 3, top - 4, shade)
  a.rect(x + (w >> 1) - 2, g - 4, 4, 4, C.grey1)
  return finish(a)
}

function bridge(a: Art, x0: number, x1: number, y: number, rise: number) {
  const n = x1 - x0
  for (let i = 0; i <= n; i++) {
    const u = (i / n) * 2 - 1
    const yy = y - Math.round(rise * (1 - u * u))
    const c = RAINBOW[Math.floor((i / (n + 1)) * RAINBOW.length)]
    a.set(x0 + i, yy, c)
      .set(x0 + i, yy + 1, C.grey8)
      .set(x0 + i, yy - 1, (i & 1) === 0 ? C.grey6 : 0)
  }
}

function pearlHouse(
  a: Art,
  x: number,
  w: number,
  g: number,
  H: number,
  roof: Ramp,
  lit: boolean,
  door: boolean,
) {
  const half = w >> 1
  const bottom = gable(a, x + half - 1, g - H, half, roof, PEARL, 2, true, 1)
  block(a, x + 1, bottom, w - 2, g - bottom, PEARL)
  for (let y = bottom + 2; y < g - 5; y += 4) a.rect(x + half - 1, y, 2, 2, lit ? C.gold5 : C.blue3)
  if (door) a.rect(x + half - 1, g - 4, 2, 4, C.blue1)
}

function twinBridge(look: Look): Art {
  const { a, w, x, g, h, lit, tall } = ground(look)
  const roof = roofOf(look, ROOF.slate)
  const H = Math.min(tall ? h + 2 : h + 3, room(look) - 1)
  const hw = Math.max(6, Math.round(w * 0.32))
  pearlHouse(a, x, hw, g, H, roof, lit, true)
  const H2 = Math.max(7, H - 3)
  pearlHouse(a, x + w - hw, hw, g, H2, roof, lit, true)
  const spans = tall ? Math.max(1, Math.floor((H2 - 6) / 7)) : 1
  for (let s = 0; s < spans; s++) {
    const y = g - 4 - s * 7 - (tall ? 2 : 0)
    bridge(a, x + hw - 2, x + w - hw + 1, y, Math.min(3, (w - 2 * hw) >> 2) + 1)
  }
  return finish(a)
}

function hubBridges(look: Look): Art {
  const { a, w, g, h, cx, lit, tall } = ground(look)
  const roof = roofOf(look, ROOF.slate)
  const H = Math.min(tall ? h + 2 : h + 4, room(look) - 1)
  const hw = Math.max(7, Math.round(w * 0.4))
  const hx = cx - (hw >> 1) + 1
  const levels = tall ? Math.max(1, Math.floor((H - 8) / 8)) : 1
  for (let s = 0; s < levels; s++) {
    const y = g - 5 - s * 8
    const reach = Math.max(3, ((w - hw) >> 1) + 2 - s)
    for (const sd of [-1, 1]) {
      const from = sd < 0 ? hx : hx + hw - 1
      const to = from + sd * reach
      for (let i = 0; i <= reach; i++) {
        const t = i / reach
        const yy = y + Math.round(t * t * 4)
        const c = RAINBOW[(i + s) % RAINBOW.length]
        a.set(from + sd * i, yy, c).set(from + sd * i, yy + 1, C.grey8)
      }
      a.vline(to, y + 5, g - y - 5, C.grey7).set(to, g - 1, C.grey5)
    }
  }
  pearlHouse(a, hx, hw, g, H, roof, lit, true)
  return finish(a)
}

const NEEDLE: [number, number][] = [
  [0, -1],
  [1, -1],
  [1, 0],
  [1, 1],
  [0, 1],
  [-1, 1],
  [-1, 0],
  [-1, -1],
]

function dial(a: Art, cx: number, cy: number, r: number, k: number) {
  if (r <= 1) {
    a.rect(cx - 1, cy - 1, 3, 3, C.gold3).set(cx, cy, C.grey9)
    const [dx, dy] = NEEDLE[k % 8]
    a.set(cx + dx, cy + dy, C.grey9).set(cx, cy, C.grey1)
    return
  }
  orb(a, cx, cy, r, [C.gold5, C.gold4, C.gold3, C.gold2])
  orb(a, cx, cy, r - 1, [C.grey9, C.grey9, C.grey8, C.grey8])
  const [dx, dy] = NEEDLE[k % 8]
  line(a, cx, cy, cx + dx * (r - 1), cy + dy * (r - 1), C.grey1)
  a.set(cx, cy, C.red3)
}

function dialHouse(look: Look): Art {
  const { a, w, x, g, h, cx, tall } = ground(look)
  const roof = roofOf(look, ROOF.copper)
  const H = Math.min(tall ? h - 4 : h, room(look) - 8)
  block(a, x, g - H, w, H, CREAM)
  a.hline(x, g - 1, w, C.green1)
  let k = look.variant
  for (let y = g - H + 3; y < g - 2; y += 4)
    for (let i = x + 2; i < x + w - 2; i += 4) {
      if (Math.abs(i - cx) < 2 && y > g - 6) continue
      dial(a, i, y, 1, (k += 3))
    }
  a.rect(cx - 1, g - 5, 3, 5, C.green1).set(cx + 1, g - 3, C.gold4)
  const half = (w >> 1) + 1
  gable(a, x + (w >> 1) - 1, g - H - Math.min(half >> 1, 6) - 2, half, roof, null, 2, true)
  return finish(a)
}

function dialTower(look: Look): Art {
  const { a, w, x, g, h, cx, lit, tall } = ground(look)
  const roof = roofOf(look, ROOF.copper)
  const H = Math.min(tall ? h : h + 2, room(look) - 6)
  const tw = Math.max(9, Math.round(w * 0.55))
  const tx = cx - (tw >> 1) + 1
  block(a, x, g - Math.min(6, H - 2), w, Math.min(6, H - 2), CREAM)
  block(a, tx, g - H, tw, H, CREAM)
  const r = Math.max(2, Math.min(5, (tw >> 1) - 1))
  orb(a, cx + 1, g - H, (tw >> 1) - 1, roof, g - H + 1)
  dial(a, cx + 1, g - H + r + 2, r, look.variant + 2)
  let k = look.variant
  for (let i = x + 2; i < x + w - 1; i += 4) if (i < tx - 1 || i > tx + tw) dial(a, i, g - 3, 1, (k += 5))
  if (tall)
    for (let y = g - H + 2 * r + 6; y < g - 8; y += 5)
      for (let i = tx + 2; i < tx + tw - 2; i += 4) dial(a, i, y, 1, (k += 3))
  a.rect(cx, g - 5, 3, 5, C.green1).set(cx + 2, g - 3, lit ? C.gold5 : C.gold4)
  return finish(a)
}

function uprightArcade(look: Look, w: number, H: number) {
  const b = new Art(look.fw * 8 + 34, look.fh * 8 + 34)
  const x = 10
  const g = b.h - 3
  const [band, shade] = accent(look)
  const oh = Math.max(4, Math.min(8, H >> 1))
  block(b, x, g - H, w, H, WORN)
  const ow = w >= 20 ? 4 : 3
  arches(b, x, g - oh, w, oh, ow, 2, 0)
  for (let y = g - H + 2; y < g - oh - 2; y += 4) arches(b, x, y, w, 3, 2, 3, C.tan0)
  b.hline(x - 1, g - H - 1, w + 2, shade).hline(x, g - H - 2, w, band)
  line(b, x + (w >> 1), g - H, x + (w >> 1) + 2, g - H + 4, C.tan0)
  line(b, x + (w >> 1) + 2, g - H + 4, x + (w >> 1), g - oh - 1, C.tan0)
  return { b, bx: x, bg: g }
}

function leaning(look: Look): Art {
  const { a, w, x, g, h, flip, tall } = ground(look)
  const dir = flip ? -1 : 1
  const H = Math.min(tall ? h : h + 2, room(look) - 3)
  const bw = w - 4
  const { b, bx, bg } = uprightArcade(look, bw, H)
  const slope = tall ? 0.12 : 0.22
  const ox = x + 2 - bx
  for (let y = 0; y < b.h; y++)
    for (let i = 0; i < b.w; i++) {
      const c = b.get(i, y)
      if (!c) continue
      a.set(i + ox + Math.round((bg - y) * slope * dir), y + (g - bg), c)
    }
  const px = flip ? x + w + 1 : x - 2
  const reach = Math.round(H * 0.7)
  line(a, px, g - 1, x + 2 + (flip ? bw - 1 : 0) + Math.round(reach * slope * dir), g - reach, C.tan1)
  a.rect(flip ? x + 1 : x + w - 3, g - 2, 3, 2, WORN[2])
  return finish(a)
}

function sagging(look: Look): Art {
  const { a, w, x, g, h, flip, tall } = ground(look)
  const H = Math.min(tall ? h : h + 2, room(look) - 5)
  const bw = w - 2
  const { b, bx, bg } = uprightArcade(look, bw, H)
  const ox = x + 1 - bx
  const breakAt = flip ? 0.3 : 0.7
  for (let i = 0; i < b.w; i++) {
    const u = (i - bx) / Math.max(1, bw - 1)
    const drop = u < 0 || u > 1 ? 0 : Math.round(3 * Math.sin(u * Math.PI))
    const gap = Math.abs(u - breakAt) < 0.06
    for (let y = b.h - 1; y >= 0; y--) {
      const c = b.get(i, y)
      if (!c || (gap && y < bg - 3)) continue
      const yy = Math.min(g - 1, y + (g - bg) + (y < bg - 4 ? drop : 0))
      if (!a.get(i + ox, yy)) a.set(i + ox, yy, c)
    }
  }
  const fx = x + Math.round(breakAt * w)
  a.rect(fx - 2, g - 2, 2, 2, WORN[1])
    .rect(fx + 1, g - 3, 3, 3, WORN[2])
    .set(fx, g - 1, WORN[3])
  return finish(a)
}

function chapel(a: Art, cx: number, base: number, cw: number, roof: Ramp, lit: boolean) {
  const half = cw >> 1
  const bottom = gable(a, cx, base - 5 - half, half, roof, SANDSTONE, 2, false, 1)
  block(a, cx - half + 2, bottom, cw - 2, base - bottom, SANDSTONE)
  a.set(cx, base - 3, lit ? C.gold5 : C.plum2).set(cx + 1, base - 3, lit ? C.gold5 : C.plum2)
  a.set(cx, base - 2, C.tan1).set(cx + 1, base - 2, C.tan1)
  a.set(cx, base - 6 - half, C.gold5).set(cx + 1, base - 6 - half, C.gold5)
}

function viaduct(a: Art, x: number, w: number, top: number, g: number, pier: number) {
  block(a, x, top, w, g - top, SANDSTONE)
  const ow = Math.max(3, Math.min(6, Math.floor((w - pier) / 3) - pier))
  arches(a, x, top + 2, w, g - top - 2, ow, pier, 0)
}

function chapelViaduct(look: Look): Art {
  const { a, w, x, g, h, lit, tall } = ground(look)
  const roof = roofOf(look, ROOF.plum)
  const H = Math.min(tall ? h + 2 : h + 6, room(look) - 1)
  const deck = Math.max(5, H - 9)
  const tiers = tall ? Math.max(1, Math.floor(deck / 9)) : 1
  const th = Math.floor(deck / tiers)
  for (let t = 0; t < tiers; t++) viaduct(a, x - 2, w + 4, g - (t + 1) * th, g - t * th, 2)
  const top = g - tiers * th
  a.hline(x - 3, top, w + 6, C.tan2)
  const n = Math.max(1, Math.floor((w + 2) / 8))
  for (let k = 0; k < n; k++) chapel(a, x + Math.round(((k + 0.5) * w) / n) - 1, top, 6, roof, lit)
  return finish(a)
}

function bellChapel(look: Look): Art {
  const { a, w, x, g, h, cx, lit, tall } = ground(look)
  const roof = roofOf(look, ROOF.plum)
  const H = Math.min(tall ? h + 2 : h + 6, room(look) - 1)
  const deck = Math.max(5, Math.round(H * 0.4))
  block(a, x, g - deck, w, deck, SANDSTONE)
  const ow = Math.max(4, w - 10)
  arches(a, x + ((w - ow) >> 1) - 1, g - deck + 2, ow + 2, deck - 2, ow, 1, 0)
  const cw = Math.max(8, Math.min(14, w - 6))
  chapel(a, cx, g - deck, cw, roof, lit)
  const tx = cx + (cw >> 1) - 1
  const th = Math.max(4, H - deck - 4)
  block(a, tx, g - deck - th, 4, th, SANDSTONE)
  a.rect(tx + 1, g - deck - th + 2, 2, 2, C.gold3)
  gable(a, tx + 1, g - deck - th - 3, 3, roof, null, 2, false)
  a.set(tx + 1, g - deck - th - 4, C.gold5)
  return finish(a)
}

function spyglass(a: Art, x: number, y: number, dir: number, len: number) {
  for (let i = 0; i < len; i++) a.set(x + dir * i, y - (i >> 2), i < 2 ? C.gold3 : C.grey2)
  a.set(x + dir * len, y - (len >> 2), C.blue4)
}

function edgeWall(look: Look): Art {
  const { a, w, x, g, h, lit, flip, tall } = ground(look)
  const dir = flip ? -1 : 1
  const cap = roofOf(look, ROOF.slate)
  const H = Math.min(tall ? h + 4 : h + 6, room(look) - 3)
  const wh = Math.max(5, Math.round(Math.min(H, 16) * 0.5))
  block(a, x, g - wh, w, wh, WATCH)
  for (let i = x; i < x + w; i += 3) a.rect(i, g - wh - 2, 2, 2, WATCH[1])
  for (let y = g - wh + 2; y < g - 1; y += 3)
    for (let i = x + 1 + (y % 2) * 2; i < x + w - 1; i += 4) a.set(i, y, WATCH[2])
  const tw = 6
  const tx = flip ? x : x + w - tw
  block(a, tx, g - H, tw, H, WATCH)
  gable(a, tx + 2, g - H - 3, 3, cap, null, 2, false)
  a.rect(tx + 2, g - H + 2, 2, 2, lit ? C.gold5 : C.gold4)
  if (tall) for (let y = g - H + 7; y < g - wh - 2; y += 5) a.set(tx + 2, y, lit ? C.gold4 : C.blue1)
  spyglass(a, flip ? tx - 1 : tx + tw, g - H + 3, -dir * -1 * (flip ? -1 : 1), 4)
  a.rect(flip ? tx + tw + 1 : tx - 4, g - 4, 3, 4, C.blue0)
  return finish(a)
}

function loneTower(look: Look): Art {
  const { a, w, x, g, h, cx, lit, flip, tall } = ground(look)
  const dir = flip ? -1 : 1
  const cap = roofOf(look, ROOF.slate)
  const H = Math.min(tall ? h + 6 : h + 8, room(look) - 4)
  const tw = 5
  const tx = cx - 2 - dir * Math.round(w * 0.15)
  for (let i = -4; i < tw + 4; i++) {
    const rh = 3 - Math.min(3, Math.abs(i - (tw >> 1)) >> 1)
    a.vline(tx + i, g - rh, rh, (i & 1) === 0 ? C.grey4 : C.grey3)
  }
  block(a, tx, g - H, tw, H - 2, WATCH)
  a.rect(tx - 1, g - H - 1, tw + 2, 2, cap[1]).hline(tx - 1, g - H - 1, tw + 2, cap[0])
  a.set(tx, g - H - 2, cap[2]).set(tx + tw - 1, g - H - 2, cap[2])
  a.rect(tx + 1, g - H + 2, 3, 2, lit ? C.gold5 : C.gold4)
  for (let y = g - H + 6; y < g - 4; y += 2) a.set(tx - 1, y, C.tan2)
  const sx = dir > 0 ? tx + tw : tx - 1
  line(a, sx, g - H + 3, sx + dir * 5, g - H, C.grey2)
  line(a, sx, g - H + 4, sx + dir * 5, g - H + 1, C.gold3)
  a.set(sx + dir * 6, g - H, C.blue4)
  const ex = dir > 0 ? x : x + w - 4
  a.rect(ex, g - 5, 4, 5, WATCH[2]).rect(ex + (dir > 0 ? 0 : 2), g - 7, 2, 2, WATCH[2])
  a.rect(tx + 1, g - 5, 3, 3, C.blue0)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  great_census: (look) => pick(look, [censusArcade, censusTiers])(look),
  unified_field: (look) => pick(look, [twinBridge, hubBridges])(look),
  fine_tuners: (look) => pick(look, [dialHouse, dialTower])(look),
  constant_drift: (look) => pick(look, [leaning, sagging])(look),
  cosmic_church: (look) => pick(look, [chapelViaduct, bellChapel])(look),
  edge_watchers: (look) => pick(look, [edgeWall, loneTower])(look),
}
