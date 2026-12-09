import { Art, C, WALL, finish, rows, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent } from '../homes.ts'
import { ground, pick, puff, shell } from './atomic.ts'
import type { EraHome } from '../home-by-era.ts'

const ORANGE: Ramp = [C.red5, C.red4, C.red3, C.red2]
const SILVER: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const CREAM: Ramp = [C.tan5, C.tan5, C.tan4, C.tan3]
const STEPPE: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const GLASSY: Ramp = [C.blue5, C.blue4, C.blue3, C.blue2]
const GREY: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]

const STAR = rows('star', '.r.', 'rrr', 'r.r')
const DIGITS = [
  rows('d1', '.h', 'hh', '.h', '.h'),
  rows('d2', 'hh', '.h', 'h.', 'hh'),
  rows('d3', 'hh', '.h', 'hh', 'hh'),
  rows('d4', 'h.', 'hh', '.h', '.h'),
  rows('d7', 'hh', '.h', '.h', '.h'),
]
const SHUTTLE = rows('shuttle', '..hhh..', '.hhjhhh', 'hhhhhho', '..o.o..')

function lattice(a: Art, x: number, top: number, base: number, tw: number, r: Ramp) {
  a.vline(x, top, base - top, r[1]).vline(x + tw - 1, top, base - top, r[2])
  for (let y = top; y < base; y += tw - 1) {
    a.hline(x, y, tw, r[1])
    for (let k = 1; k < tw - 1 && y + k < base; k++)
      a.set(x + k, y + k, r[3]).set(x + tw - 1 - k, y + k, r[2])
  }
}

function portholes(a: Art, x: number, y: number, w: number, h: number, lit: boolean) {
  for (let j = y + 2; j < y + h - 2; j += 4)
    for (let i = x + 2; i < x + w - 2; i += 4)
      a.rect(i, j, 2, 2, lit ? C.gold5 : C.blue4).set(i + 1, j + 1, lit ? C.gold4 : C.blue2)
}

function gantryHome(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const tw = 5
  const gx = flip ? x : x + w - tw
  const gh = h + 10
  lattice(a, gx, g - gh, g - 1, tw, [C.red5, C.red4, C.red3, C.red2])
  a.hline(gx - 1, g - gh - 1, tw + 2, C.grey6).set(gx + 2, g - gh - 2, lit ? C.gold5 : C.red4)
  const bw = w - tw - 2
  const bx = flip ? x + tw + 2 : x
  const bh = tall ? h : Math.max(6, h - 2)
  wall(a, bx, g - 1 - bh, bw, bh, WALL.white, false)
  a.hline(bx, g - 1 - bh, bw, C.grey9).hline(bx, g - bh + 1, bw, tone[0])
  portholes(a, bx, g - bh + 1, bw, bh - 2, lit)
  a.rect(bx + (bw >> 1) - 1, g - 5, 2, 4, C.grey3)
  const ay = g - bh - 3
  a.hline(flip ? gx + tw : bx + bw - 2, ay, flip ? bx - gx - tw + 3 : gx - bx - bw + 2, C.grey5)
  a.hline(x - 1, g - 1, w + 2, C.blue3)
  for (let i = 0; i < w + 2; i += 3) a.set(x - 1 + i, g - 1, C.grey9)
  return finish(a)
}

function crewStack(look: Look): Art {
  const { a, w, x, g, h, lit, flip, tone } = ground(look)
  const tw = 4
  const fh = h + 6
  lattice(a, x, g - fh, g, tw, SILVER)
  lattice(a, x + w - tw, g - fh, g, tw, SILVER)
  const mx = x + tw
  const mw = w - tw * 2
  const n = Math.max(1, Math.floor((fh - 2) / 6))
  for (let k = 0; k < n; k++) {
    const y = g - 6 - k * 6
    const off = (k + (flip ? 1 : 0)) % 2 ? 1 : 0
    a.rect(mx + off, y, mw - 1, 5, ORANGE[1])
      .hline(mx + off, y, mw - 1, ORANGE[0])
      .hline(mx + off, y + 4, mw - 1, ORANGE[3])
    a.vline(mx + off + mw - 2, y + 1, 3, ORANGE[2])
    for (let i = mx + off + 2; i < mx + mw - 3; i += 4) a.rect(i, y + 1, 2, 2, lit ? C.gold5 : C.grey9)
    a.hline(mx, y + 5, mw, tone[1])
  }
  const ax = flip ? x + 1 : x + w - 2
  a.vline(ax, g - fh - 5, 5, C.grey6).set(ax, g - fh - 6, lit ? C.gold5 : C.red4)
  return finish(a)
}

function hangar(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const hh = tall ? h + 2 : h + 3
  shell(a, cx, g - 1, w >> 1, hh, SILVER)
  for (let i = -(w >> 1) + 2; i < w >> 1; i += 3)
    for (let y = g - hh - 1; y < g - 1; y++)
      if (a.get(cx + i, y) && a.get(cx + i, y - 1)) a.set(cx + i, y, C.grey6)
  const dw = Math.max(4, Math.round(w * 0.4) & ~1)
  const dh = Math.max(4, Math.round(hh * 0.6))
  a.rect(cx - (dw >> 1) + 1, g - 1 - dh, dw, dh, C.tan1)
  for (let i = 0; i < dw; i += 2) a.vline(cx - (dw >> 1) + 1 + i, g - 1 - dh, dh, C.tan0)
  a.hline(cx - (dw >> 1) + 1, g - 1 - dh, dw, lit ? C.gold5 : C.grey4)
  a.stamp(STAR, cx, g - dh - 5, { r: C.red4 })
  a.hline(x - 2, g - 1, w + 4, C.grey4)
  for (let i = 0; i < w + 4; i += 2) a.set(x - 2 + i, g - 1, C.tan1)
  a.hline(cx - (dw >> 1) - 1, g - 2 - dh, dw + 4, tone[0])
  return finish(a)
}

function bogie(a: Art, x: number, g: number) {
  a.rect(x, g - 3, 4, 1, C.grey3)
  a.rect(x, g - 2, 2, 2, C.grey2)
    .rect(x + 2, g - 2, 2, 2, C.grey2)
    .set(x, g - 2, C.grey5)
    .set(x + 2, g - 2, C.grey5)
}

function railHut(look: Look): Art {
  const { a, w, x, g, h, tall, lit } = ground(look)
  const [stripe] = accent(look)
  a.hline(x - 2, g - 1, w + 4, C.grey5)
  for (let i = 0; i < w + 4; i += 3) a.set(x - 2 + i, g - 1, C.tan1)
  const k = tall ? 1 : Math.max(1, Math.floor((w + 2) / 12))
  const uw = tall ? w : Math.floor((w - (k - 1) * 2) / k)
  const bh = tall ? h : Math.max(5, h - 3)
  for (let u = 0; u < k; u++) {
    const ux = x + u * (uw + 2)
    const base = g - 3
    wall(a, ux, base - bh, uw, bh, STEPPE, false)
    a.hline(ux, base - (bh >> 1) - 1, uw, stripe)
    a.hline(ux + 1, base - bh - 1, uw - 2, C.grey6).hline(ux + 2, base - bh - 2, uw - 4, C.grey7)
    for (let y = base - bh + 2; y < base - 3; y += 5)
      for (let i = ux + 2; i < ux + uw - 2; i += 4) a.rect(i, y, 2, 2, lit ? C.gold5 : C.grey2)
    a.rect(ux + uw - 4, base - 4, 2, 4, C.tan0)
    for (let b = ux; b <= ux + uw - 4; b += Math.max(5, uw - 4)) bogie(a, b, g - 1)
    if (u === 0) {
      const px = ux + 2
      a.vline(px, base - bh - 5, 4, C.grey3)
      puff(a, px, base - bh - 7, 2)
    }
  }
  if (tall) a.stamp(STAR, x + (w >> 1) - 1, g - 3 - bh + 2, { r: C.red4 })
  return finish(a)
}

function hullPlate(a: Art, x: number, y: number, w: number, seed: number) {
  for (let i = 0; i < w; i++) {
    const t = (i - (w - 1) / 2) / ((w - 1) / 2)
    const lift = Math.round((1 - t * t) * 2)
    for (let j = 0; j < 4; j++) {
      const tile = j >= 2 ? (((i >> 1) + j + seed) % 2 ? C.grey2 : C.grey3) : j === 0 ? C.grey9 : C.grey8
      a.set(x + i, y - lift + j, (i * 7 + seed * 5) % 11 === 0 ? C.red2 : tile)
    }
  }
}

function ragWall(a: Art, x: number, y: number, w: number, h: number, seed: number, patch: number) {
  const tones = [C.tan2, C.grey5, C.tan3, patch, C.grey4, C.tan1]
  for (let j = 0; j < h; j += 3)
    for (let i = 0; i < w; i += 3)
      a.rect(
        x + i,
        y + j,
        Math.min(3, w - i),
        Math.min(3, h - j),
        tones[(i * 5 + j * 3 + seed) % tones.length],
      )
}

function hullShack(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const floors = tall ? Math.max(2, Math.floor(h / 8)) : 1
  const fh = tall ? 8 : Math.max(5, h - 2)
  for (let f = 0; f < floors; f++) {
    const inset = f % 2 ? 2 : f > 0 ? 1 : 0
    const sw = w - inset * 2 - (f > 0 ? 2 : 0)
    const sx = x + inset + (flip ? (f > 0 ? 2 : 0) : 0)
    const base = g - f * (fh + 1)
    ragWall(a, sx, base - fh + 2, sw, fh - 2, f + look.variant, tone[1])
    a.rect(sx + 2, base - 4, 2, 4, C.grey1).vline(sx + 2, base - 4, 4, tone[0])
    if (sw > 10) a.rect(sx + sw - 5, base - fh + 4, 2, 2, lit ? C.gold4 : C.grey1)
    hullPlate(a, sx - 1, base - fh, sw + 2, f + look.variant)
  }
  return finish(a)
}

function boosterHome(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  if (tall) {
    const bw = 10
    const bx = x + (w >> 1) - 5
    const bh = h + 2
    for (let i = 0; i < bw; i++) {
      const top = g - 4 - bh + ((i * 3 + look.variant) % 4)
      a.vline(bx + i, top, g - 4 - top, i < 3 ? C.grey9 : i < 7 ? C.grey8 : C.grey6)
    }
    for (let y = g - bh + 4; y < g - 6; y += 7) a.hline(bx, y, bw, tone[1])
    for (let y = g - bh + 7; y < g - 8; y += 7) a.rect(bx + 3, y, 2, 2, lit ? C.gold5 : C.grey1)
    for (let j = 0; j < 4; j++) a.hline(bx + 2 - j, g - 4 + j, bw - 4 + j * 2, C.grey4)
    ragWall(a, x, g - 6, Math.max(4, bx - x - 1), 6, look.variant, tone[1])
    ragWall(a, bx + bw + 1, g - 8, Math.max(4, x + w - bx - bw - 1), 8, look.variant + 2, tone[1])
    return finish(a)
  }
  const ch = Math.max(6, h - 1)
  const cw = w - 4
  const cx0 = flip ? x + 4 : x
  for (let j = 0; j < ch; j++) {
    const c = j === 0 ? C.grey9 : j < ch * 0.45 ? C.grey9 : j < ch * 0.8 ? C.grey8 : C.grey6
    a.hline(cx0, g - ch + j, cw, c)
  }
  for (let i = 5; i < cw - 2; i += 7) a.vline(cx0 + i, g - ch, ch, C.grey2)
  const nx = flip ? cx0 - 4 : cx0 + cw
  for (let j = 0; j < ch; j++) {
    const len = 1 + Math.round((Math.abs(j - (ch - 1) / 2) / ch) * 6)
    a.hline(flip ? nx + 4 - len : nx, g - ch + j, len, C.grey4)
  }
  const jx = flip ? cx0 + cw - 1 : cx0
  for (let j = 0; j < ch; j++) if ((j * 3 + look.variant) % 4 === 0) a.set(jx, g - ch + j, 0)
  const dx = cx0 + (cw >> 1) - 1
  a.rect(dx, g - 5, 3, 5, tone[0]).vline(dx + 2, g - 5, 5, tone[1])
  a.rect(flip ? dx + 5 : dx - 4, g - ch + 2, 2, 2, lit ? C.gold5 : C.grey1)
  return finish(a)
}

function banners(a: Art, x: number, y: number, w: number, len: number) {
  const nb = w >= 30 ? 3 : w >= 20 ? 2 : 1
  const bw = w >= 20 ? 4 : 3
  const gap = Math.floor((w - nb * bw) / (nb + 1))
  for (let k = 0; k < nb; k++) {
    const bx = x + gap + k * (bw + gap)
    a.rect(bx, y, bw, len, C.red4)
      .vline(bx + bw - 1, y, len, C.red3)
      .hline(bx - 1, y, bw + 2, C.gold3)
    a.set(bx + (bw >> 1), y + 2, C.gold5).set(bx + (bw >> 1) - 1, y + 3, C.gold4)
    a.set(bx + (bw >> 1), y + len - 1, 0)
  }
}

function bannerBlock(look: Look): Art {
  const { a, w, x, g, h, tall, lit, tone } = ground(look)
  const bh = tall ? h + 2 : h + 1
  wall(a, x, g - bh, w, bh, CREAM, false)
  a.hline(x - 1, g - bh - 1, w + 2, tone[1]).hline(x - 1, g - bh, w + 2, C.grey9)
  for (let y = g - bh + 3; y < g - 3; y += 4)
    for (let i = x + 1; i < x + w - 1; i += 3) a.vline(i, y, 2, lit ? C.gold4 : C.tan2)
  banners(a, x, g - bh + 1, w, Math.max(4, Math.round(bh * 0.7)))
  a.rect(x + (w >> 1) - 2, g - 5, 4, 5, C.tan1).hline(x + (w >> 1) - 3, g - 6, 6, C.tan3)
  a.vline(x + 1, g - bh - 4, 3, C.grey6).vline(x + w - 2, g - bh - 4, 3, C.grey6)
  a.set(x + 2, g - bh - 4, C.red4).set(x + w - 1, g - bh - 4, C.red4)
  return finish(a)
}

function flagPodium(look: Look): Art {
  const { a, w, x, g, h, tall, flip, tone } = ground(look)
  const tiers = 3
  const th = Math.max(2, Math.round((tall ? h : h + 2) / tiers))
  let top = g
  for (let k = 0; k < tiers; k++) {
    const inset = k * Math.max(2, Math.round(w * 0.12))
    const tw = w - inset * 2
    top = g - th * (k + 1)
    wall(a, x + inset, top, tw, th, CREAM, false)
    a.hline(x + inset, top, tw, C.grey9)
    if (k === 0)
      for (let i = x + inset + 1; i < x + inset + tw - 1; i += 2) a.vline(i, top + 1, th - 1, C.tan4)
    else a.hline(x + inset + 1, top + (th >> 1), tw - 2, tone[0])
  }
  const mx = x + (w >> 1) - 1
  const mh = tall ? 12 : 8
  a.vline(mx, top - mh, mh, C.grey6).set(mx, top - mh - 1, C.gold5)
  const fw = Math.min(10, (w >> 1) + 2)
  const fh = tall ? 6 : 4
  const dir = flip ? -1 : 1
  for (let i = 0; i < fw; i++) {
    const wave = (i >> 2) % 2
    for (let j = 0; j < fh; j++)
      a.set(mx + dir * (i + 1), top - mh + wave + j, j === 0 ? C.red5 : i > fw * 0.7 ? C.red3 : C.red4)
  }
  a.set(mx + dir * 2, top - mh + 1, C.gold5)
  return finish(a)
}

function dish(a: Art, cx: number, cy: number, r: number, lit: boolean) {
  for (let i = -r + 1; i <= r; i++) {
    const t = (i - 0.5) / r
    const depth = Math.max(1, Math.round((1 - t * t) * (r * 0.5)))
    a.set(cx + i, cy - 1, C.grey7)
    for (let j = 0; j < depth; j++) a.set(cx + i, cy + j, t < 0.3 ? C.grey9 : t < 0.7 ? C.grey8 : C.grey7)
  }
  a.hline(cx - r + 2, cy - 1, r * 2 - 2, C.grey6)
  a.vline(cx, cy - 5, 4, C.grey5).vline(cx + 1, cy - 5, 4, C.grey4)
  a.set(cx, cy - 6, lit ? C.plum5 : C.plum4).set(cx + 1, cy - 6, C.plum3)
}

function violet(a: Art, x: number, y: number, w: number, h: number, lit: boolean) {
  for (let j = y; j < y + h - 1; j += 5)
    for (let i = x; i < x + w - 1; i += 4)
      a.rect(i, j + 1, 2, 3, lit ? C.plum5 : C.plum3).set(i, j, lit ? C.plum4 : C.plum2)
}

function dishChapel(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const bw = tall ? 8 : Math.max(8, Math.round(w * 0.55) & ~1)
  const bh = tall ? h - 4 : Math.max(5, h - 3)
  const bx = cx - (bw >> 1) + 1
  wall(a, bx, g - bh, bw, bh, WALL.white, false)
  violet(a, bx + 1, g - bh + 1, bw - 1, bh - 4, lit)
  a.hline(bx, g - bh, bw, tone[0])
  a.rect(cx, g - 4, 2, 4, lit ? C.plum5 : C.plum2).hline(cx - 1, g - 5, 4, tone[0])
  a.vline(cx, g - bh - 2, 2, C.grey6).vline(cx + 1, g - bh - 2, 2, C.grey5)
  dish(a, cx, g - bh - 4, Math.min(14, (w >> 1) - 1), lit)
  return finish(a)
}

function bowl(a: Art, cx: number, top: number, hw: number, bh: number, lit: boolean) {
  for (let j = 0; j < bh; j++) {
    const t = j / bh
    const half = Math.max(2, Math.round(hw * Math.sqrt(1 - t * t)))
    for (let i = -half + 1; i <= half; i++) {
      const u = (i + half - 0.5) / (half * 2)
      a.set(cx + i, top + j, j === 0 ? C.grey7 : u < 0.3 ? C.grey9 : u < 0.7 ? C.grey8 : C.grey6)
    }
  }
  for (let i = -hw + 3; i < hw - 1; i += 3) a.set(cx + i, top + 2, lit ? C.plum5 : C.plum3)
}

function bowlChapel(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const hw = w >> 1
  const n = tall ? 3 : 1
  const bh = tall ? 5 : Math.max(4, h >> 1)
  const step = tall ? Math.floor((h - bh) / (n - 1)) : 0
  const top = g - h - 2
  a.rect(cx, top, 2, g - top, C.grey8).vline(cx + 1, top, g - top, C.grey6)
  a.hline(cx - 2, g - 1, 6, tone[0])
  for (let k = n - 1; k >= 0; k--) bowl(a, cx, top + k * step, hw - k * 3, bh, lit)
  a.rect(cx, g - 5, 2, 4, lit ? C.plum5 : C.plum2)
  a.vline(cx, top - 6, 6, C.grey7).set(cx, top - 7, lit ? C.plum5 : C.plum4)
  return finish(a)
}

function wire(a: Art, x: number, y: number, w: number) {
  for (let i = 0; i < w; i++) a.set(x + i, y - (i % 2), C.grey5)
}

function numbered(a: Art, x: number, y: number, k: number) {
  a.stamp(DIGITS[k % DIGITS.length], x, y, { h: C.grey9 })
}

function barracks(
  a: Art,
  x: number,
  base: number,
  w: number,
  bh: number,
  lit: boolean,
  seed: number,
  band: number,
) {
  wall(a, x, base - bh, w, bh, GREY, false)
  a.hline(x - 1, base - bh - 1, w + 2, C.grey4).hline(x, base - bh, w, C.grey7)
  a.hline(x, base - bh + 1, w, band)
  let k = seed
  for (let i = x + 2; i < x + w - 3; i += 6, k++) {
    a.rect(i, base - 4, 2, 4, C.grey2)
    if (bh >= 7) numbered(a, i + 2, base - bh + 3, k)
    else a.set(i + 2, base - 4, lit ? C.gold4 : C.grey8)
  }
}

function walledPad(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const bh = tall ? h : Math.max(5, h - 3)
  const tw = 4
  const tx = flip ? x + 2 : x + w - 6
  const th = bh + 9
  lattice(a, tx, g - th, g - 2, tw, [C.red3, C.red2, C.red1, C.red0])
  a.set(tx + 1, g - th - 1, C.red2).set(tx + 2, g - th - 2, C.red2)
  const ww = tall ? Math.round(w * 0.45) : w
  const wx = flip ? x : x + w - ww
  const wh = Math.min(bh + 3, tall ? bh - 4 : bh + 3)
  a.rect(wx, g - wh, ww, wh, C.grey6).hline(wx, g - wh, ww, C.grey8)
  for (let i = wx + 3; i < wx + ww; i += 6) a.vline(i, g - wh + 1, wh - 1, C.grey5)
  wire(a, wx, g - wh - 1, ww)
  const brw = tall ? w - ww - 1 : w - 4
  const brx = tall ? (flip ? x + ww + 1 : x) : x + 2
  barracks(a, brx, g, brw, tall ? bh : Math.min(bh, 6), lit, look.variant, tone[1])
  if (tall)
    for (let y = g - bh + 10; y < g - 5; y += 7)
      for (let i = brx + 2; i < brx + brw - 2; i += 4) a.rect(i, y, 2, 2, lit ? C.gold4 : C.grey3)
  return finish(a)
}

function watchtower(a: Art, x: number, g: number, th: number, lit: boolean) {
  a.vline(x, g - th, th, C.grey4).vline(x + 3, g - th, th, C.grey3)
  for (let y = g - th + 2; y < g; y += 3) a.set(x + 1, y, C.grey4).set(x + 2, y + 1, C.grey4)
  a.rect(x - 1, g - th - 3, 6, 3, C.grey5).hline(x - 1, g - th - 4, 6, C.grey3)
  a.set(x, g - th - 2, lit ? C.gold5 : C.grey8).set(x + 1, g - th - 2, lit ? C.gold5 : C.grey8)
}

function barracksYard(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const tx = flip ? x + w - 4 : x
  const rest = w - 6
  const rx = flip ? x : x + 6
  watchtower(a, tx, g - 1, tall ? h + 4 : h + 2, lit)
  if (tall) {
    barracks(a, rx, g - 1, rest, h, lit, look.variant, tone[1])
    for (let y = g - h + 10; y < g - 6; y += 6) {
      a.hline(rx, y + 3, rest, C.grey3)
      numbered(a, rx + 2, y - 1, (y >> 1) + look.variant)
      for (let i = rx + 6; i < rx + rest - 2; i += 4) a.rect(i, y, 2, 2, lit ? C.gold4 : C.grey2)
    }
  } else {
    const k = Math.max(1, Math.floor((rest + 2) / 11))
    const uw = Math.floor((rest - (k - 1) * 2) / k)
    const bh = Math.max(7, h - 2)
    for (let u = 0; u < k; u++) barracks(a, rx + u * (uw + 2), g - 1, uw, bh, lit, u + look.variant, tone[1])
  }
  a.hline(x - 1, g - 1, w + 2, C.grey5)
  return finish(a)
}

function glassBox(a: Art, x: number, y: number, w: number, h: number, lit: boolean) {
  a.rect(x, y, w, h, GLASSY[1]).rect(x + (w >> 1), y, w - (w >> 1), h, GLASSY[2])
  a.hline(x, y, w, C.grey9).hline(x, y + h - 1, w, C.grey7)
  for (let i = x + 3; i < x + w - 1; i += 4) a.vline(i, y + 1, h - 2, C.grey8)
  if (lit) for (let i = x + 1; i < x + w - 2; i += 8) a.rect(i, y + 2, 2, Math.max(1, h - 4), C.gold5)
}

function pad(a: Art, cx: number, y: number, pw: number, lit: boolean, ship: boolean, flip: boolean) {
  a.hline(cx - (pw >> 1), y, pw, C.grey9).hline(cx - (pw >> 1), y + 1, pw, C.grey6)
  a.set(cx - (pw >> 1), y, lit ? C.gold5 : C.gold4).set(cx + pw - (pw >> 1) - 1, y, lit ? C.gold5 : C.gold4)
  if (ship)
    a.stamp(flip ? SHUTTLE.map((r) => [...r].reverse().join('')) : SHUTTLE, cx - 3, y - 4, {
      h: C.grey9,
      j: C.blue4,
      o: C.grey4,
    })
}

function glassVilla(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const cw = 4
  const cxp = x + (w >> 1) - 2
  const top = g - h - 2
  a.rect(cxp, top, cw, g - top, C.grey8).vline(cxp + cw - 1, top, g - top, C.grey6)
  const n = tall ? Math.max(2, Math.floor(h / 8)) : 1
  const bh = tall ? 6 : Math.max(5, h - 3)
  for (let k = 0; k < n; k++) {
    const y = top + k * (tall ? 8 : 0)
    const off = ((k + (flip ? 1 : 0)) % 2) * 4 - 2
    glassBox(a, x + 1 + off, y + 1, w - 2, bh, lit)
  }
  a.rect(cxp - 1, g - 4, cw + 2, 4, tone[1]).rect(cxp, g - 3, 2, 3, lit ? C.gold5 : C.blue3)
  pad(a, x + (w >> 1) + (flip ? -3 : 3), top - 1, Math.max(10, w >> 1), lit, true, flip)
  return finish(a)
}

function padVilla(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const vw = Math.round(w * 0.62)
  const vx = flip ? x + w - vw : x
  const vh = tall ? h : Math.max(5, h - 3)
  wall(a, vx, g - vh, vw, vh, WALL.white, false)
  for (let y = g - vh + 2; y < g - 2; y += 5) glassBox(a, vx + 1, y, vw - 2, 3, lit)
  for (let i = -1; i <= vw; i++) a.set(vx + i, g - vh - 1 - Math.round((flip ? vw - i : i) / 8), C.grey8)
  a.hline(vx - 1, g - vh, vw + 2, C.grey9)
  const px = flip ? x + 2 : x + w - 3
  const ph = tall ? h - 4 : vh + 3
  a.vline(px, g - ph, ph, C.grey7).vline(px + 1, g - ph, ph, C.grey5)
  pad(a, px, g - ph - 2, Math.max(10, w - vw + 4), lit, (look.variant & 2) === 0, !flip)
  a.hline(x - 1, g - 1, w + 2, tone[0])
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  launch_coast: (look) => pick(look, [gantryHome, crewStack])(look),
  cosmodrome_steppe: (look) => pick(look, [hangar, railHut])(look),
  debris_age: (look) => pick(look, [hullShack, boosterHome])(look),
  flag_planters: (look) => pick(look, [bannerBlock, flagPodium])(look),
  star_pilgrims: (look) => pick(look, [dishChapel, bowlChapel])(look),
  grounded: (look) => pick(look, [walledPad, barracksYard])(look),
  orbital_rich: (look) => pick(look, [glassVilla, padVilla])(look),
}
