import { C, ROOF, finish } from '../kit.ts'
import type { Art, Look, Ramp } from '../kit.ts'
import { roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { ground, pick } from './atomic.ts'

export const room = (look: Look) => look.fh * 8 + 20

const inDisc = (i: number, j: number, r: number) => r >= 0 && i * i + j * j <= r * r + r * 0.6

export function orb(a: Art, cx: number, cy: number, r: number, ramp: Ramp, floor = 9999) {
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r; i++) {
      if (!inDisc(i, j, r) || cy + j >= floor) continue
      const hx = i + r * 0.4
      const hy = j + r * 0.4
      let c = ramp[1]
      if (hx * hx + hy * hy <= r * r * 0.1) c = ramp[0]
      else if (i + j > r * 0.95) c = ramp[3]
      else if (i + j > r * 0.25) c = ramp[2]
      a.set(cx + i, cy + j, c)
    }
}

export function line(a: Art, x0: number, y0: number, x1: number, y1: number, c: number) {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1)
  for (let k = 0; k <= n; k++)
    a.set(Math.round(x0 + ((x1 - x0) * k) / n), Math.round(y0 + ((y1 - y0) * k) / n), c)
}

function bank(a: Art, x: number, w: number, bottom: number, top: number, ramp: Ramp, floor = 9999) {
  const r = Math.max(2, Math.min(6, Math.floor((bottom - top) / 2)))
  a.rect(x, top + r, w, bottom - top - r, ramp[1])
  a.rect(x + w - 2, top + r, 2, bottom - top - r, ramp[2])
  const n = Math.max(1, Math.round((w - 2) / (r * 1.6)))
  for (let k = 0; k < n; k++) {
    const px = n === 1 ? x + (w >> 1) : x + r - 1 + Math.round((k * (w - 2 * r + 1)) / (n - 1))
    orb(a, px, top + r, r, ramp, floor)
  }
  for (let y = top + r * 3; y < bottom - r; y += Math.round(r * 1.7)) {
    orb(a, x + r - 2, y, r - 1, ramp, floor)
    orb(a, x + w - r + 1, y, r - 1, ramp, floor)
  }
}

const FLEECE_PINK: Ramp = [C.grey9, C.plum5, C.plum4, C.plum3]
const FLEECE_BLUE: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const DUST: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const STORM: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const THUNDERHEAD: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]
const CRADLE: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const MIST: Ramp = [C.grey9, C.grey8, C.grey8, C.grey7]
const SHRINE: Ramp = [C.blue3, C.blue2, C.blue1, C.blue0]
const BLACK: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]

function sheep(a: Art, sx: number, g: number, r: number, ramp: Ramp, dir: number, bell: number) {
  const cy = g - 2 - r
  a.vline(sx - 1, g - 2, 2, C.grey2).vline(sx + 1, g - 2, 2, C.grey2)
  orb(a, sx, cy, r, ramp)
  for (let j = -r + 1; j < r; j += 2)
    for (let i = -r + 1 + (j & 1); i < r; i += 3) a.set(sx + i, cy + j, ramp[0])
  a.rect(sx + dir * (r + 1) - (dir < 0 ? 1 : 0), cy - 1, 2, 2, C.grey2)
  a.set(sx + dir * (r + 1) + (dir < 0 ? 0 : 1), cy - 1, C.grey3)
  a.set(sx + dir * r, cy + 1, bell)
}

function crook(a: Art, x: number, g: number, top: number, dir: number) {
  a.vline(x, top + 2, g - top - 2, C.tan2)
  a.set(x, top + 1, C.tan2)
    .set(x + dir, top, C.tan2)
    .set(x + dir * 2, top, C.tan2)
    .set(x + dir * 3, top + 1, C.tan2)
    .set(x + dir * 3, top + 2, C.tan1)
}

function cloudCottage(a: Art, cx: number, g: number, r: number, ramp: Ramp, look: Look, lit: boolean) {
  const tone = roofOf(look, ROOF.plum)
  orb(a, cx - r + 1, g - r, r - 1, ramp, g)
  orb(a, cx + r, g - r, r - 1, ramp, g)
  orb(a, cx, g - r - 2, r, ramp, g)
  a.rect(cx - 1, g - 4, 3, 4, C.plum0).hline(cx - 1, g - 5, 3, tone[1])
  a.set(cx, g - 3, lit ? C.gold5 : C.plum1)
}

function flock(look: Look): Art {
  const { a, w, x, g, h, cx, lit, flip, tall } = ground(look)
  const dir = flip ? -1 : 1
  const bell = roofOf(look, ROOF.straw)[1]
  if (tall) {
    const H = Math.min(h + 2, room(look) - 1)
    const sx = cx - dir * Math.max(3, w >> 2)
    crook(a, sx, g, g - H, dir)
    const lines = Math.max(2, Math.floor((H - 8) / 7))
    for (let k = 0; k < lines; k++) {
      const y = g - H + 6 + k * 7
      const ex = sx + dir * (4 + ((k * 5) % 3) * 3 + 4)
      line(a, sx, y - 2, ex, y, C.grey7)
      sheep(a, ex, y + 5, 2, k % 2 ? FLEECE_BLUE : FLEECE_PINK, dir, bell)
    }
    cloudCottage(a, cx + dir * 2, g, 4, FLEECE_PINK, look, lit)
    return finish(a)
  }
  const r = look.fw <= 2 ? 3 : look.kind === 'Manor' ? 5 : 4
  const sr = look.fw <= 2 ? 2 : 3
  if (look.kind !== 'Manor') {
    const hx = flip ? x + w - 2 * r + 1 : x + 2 * r - 2
    cloudCottage(a, hx, g, r, FLEECE_BLUE, look, lit)
    for (let k = 0; ; k++) {
      const off = 2 * r + 1 + sr + k * (sr * 2 + 4)
      if (k > 0 && off + sr + 2 > w - 2 * r + 4) break
      sheep(a, hx + dir * off, g, sr, k % 2 ? FLEECE_BLUE : FLEECE_PINK, dir, bell)
    }
    return finish(a)
  }
  cloudCottage(a, cx, g, r, FLEECE_BLUE, look, lit)
  for (let k = 0; ; k++) {
    const off = r + 5 + sr + k * (sr * 2 + 4)
    if ((k > 0 || look.fw < 2) && off + sr + 3 > (w >> 1) + 2) break
    sheep(a, cx - off, g, sr, k % 2 ? FLEECE_BLUE : FLEECE_PINK, -1, bell)
    sheep(a, cx + 1 + off, g, sr, k % 2 ? FLEECE_PINK : FLEECE_BLUE, 1, bell)
  }
  return finish(a)
}

function fold(look: Look): Art {
  const { a, w, x, g, h, lit, flip, tall } = ground(look)
  const dir = flip ? -1 : 1
  const bell = roofOf(look, ROOF.straw)[1]
  const H = Math.min(tall ? h : h + 1, room(look) - 1)
  const sw = Math.max(7, Math.round(w * 0.45))
  const sx = flip ? x + w - sw : x
  bank(a, sx, sw, g, g - H, FLEECE_PINK, g)
  if (tall)
    for (let y = g - H + 6; y < g - 6; y += 6) a.rect(sx + (sw >> 1) - 1, y, 2, 2, lit ? C.gold5 : C.plum2)
  const dx = sx + (flip ? 2 : sw - 5)
  a.rect(dx, g - 4, 3, 4, C.plum0).set(dx + 1, g - 3, lit ? C.gold5 : C.plum1)
  const fx0 = flip ? x : sx + sw + 1
  const fx1 = flip ? sx - 2 : x + w - 1
  const gate = flip ? fx1 - 3 : fx0 + 2
  for (let px = fx0; px <= fx1; px++) {
    if (px >= gate && px < gate + 3) continue
    a.set(px, g - 4, C.tan3).set(px, g - 2, C.tan2)
    if ((px - fx0) % 3 === 0 || px === fx1 || px === gate - 1 || px === gate + 3)
      a.vline(px, g - 5, 5, C.tan1)
  }
  const pen = Math.abs(fx1 - fx0) - 4
  const n = Math.max(1, Math.floor(pen / 6))
  for (let k = 0; k < n; k++) {
    const px = flip ? fx1 - 6 - k * 6 - 2 : fx0 + 6 + k * 6
    if (px - 3 < Math.min(fx0, fx1) || px + 3 > Math.max(fx0, fx1)) continue
    sheep(a, px, g - 3, 2, k % 2 ? FLEECE_PINK : FLEECE_BLUE, dir, bell)
  }
  crook(a, flip ? fx0 + 1 : fx1 - 1, g, g - Math.min(H, 9), -dir)
  return finish(a)
}

function boardedDoor(a: Art, x: number, g: number, mark: number) {
  a.rect(x, g - 5, 4, 5, C.gold1)
  line(a, x, g - 5, x + 3, g - 1, C.tan3)
  line(a, x + 3, g - 5, x, g - 1, C.tan3)
  a.set(x + 1, g - 3, mark).set(x + 2, g - 3, mark)
}

function motes(a: Art, x: number, w: number, y: number, seed: number) {
  for (let k = 0; k < Math.max(2, w >> 3); k++) {
    const mx = x + ((k * 7 + seed * 3) % Math.max(1, w))
    a.set(mx, y - ((k * 5) % 4), k % 2 ? C.tan2 : C.tan3)
  }
}

function heap(look: Look): Art {
  const { a, w, x, g, h, cx, flip, tall } = ground(look)
  const mark = roofOf(look, ROOF.tile)[1]
  const H = Math.min(tall ? h : h, room(look) - 4)
  if (tall) {
    const levels = Math.max(2, Math.floor(H / 8))
    for (let k = 0; k < levels; k++) {
      const lw = Math.max(8, w - k * 3 - (k % 2) * 2)
      const lx = x + ((w - lw) >> 1) + (k % 2 ? 1 : -1)
      bank(a, lx, lw, g - k * 8, g - (k + 1) * 8 - 1, DUST, g)
      if (k > 0) {
        a.rect(lx + (lw >> 1) - 1, g - k * 8 - 4, 3, 3, C.gold1)
        line(a, lx + (lw >> 1) - 1, g - k * 8 - 4, lx + (lw >> 1) + 1, g - k * 8 - 2, C.tan3)
      }
    }
    for (let k = 1; k < levels; k++) a.hline(x + 2, g - k * 8, w - 4, C.tan1)
    boardedDoor(a, cx - 1, g, mark)
    motes(a, x - 2, w + 4, g - levels * 8 - 4, look.variant)
    return finish(a)
  }
  const top = g - H
  for (let i = 0; i < w; i++) {
    const u = (i - (w - 1) / 2) / ((w - 1) / 2)
    const lump = Math.round(Math.sin(i * 0.9 + look.variant) * 1.2)
    const y = top + Math.round((H - 3) * u * u * 0.8) + 1 + lump
    const c = i > w - 3 ? DUST[2] : i < 2 ? DUST[0] : DUST[1]
    a.vline(x + i, y, g - y, c).set(x + i, y, DUST[0])
    if ((i * 5) % 7 === 0) a.set(x + i, y + 2, C.gold2)
  }
  for (let i = 1; i < w - 1; i += 4) a.vline(x + i, g - 2, 2, DUST[3])
  boardedDoor(a, cx - 1, g, mark)
  if (w >= 20) boardedDoor(a, flip ? x + 3 : x + w - 7, g, mark)
  motes(a, x - 2, w + 4, top - 2, look.variant)
  return finish(a)
}

function filterHeap(look: Look): Art {
  const { a, w, x, g, h, cx, flip, lit, tall } = ground(look)
  const mark = roofOf(look, ROOF.tile)[1]
  const H = Math.min(tall ? h - 4 : h - 2, room(look) - 8)
  const bw = Math.max(10, w - 4)
  const bx = x + ((w - bw) >> 1)
  bank(a, bx, bw, g, g - H, DUST, g)
  a.hline(bx + 1, g - (H >> 1), bw - 3, DUST[3])
  const px = flip ? bx + 2 : bx + bw - 5
  const ph = Math.min(H + 6, room(look) - 1)
  a.rect(px, g - ph, 3, ph - 2, C.grey5).vline(px + 2, g - ph, ph - 2, C.grey4)
  a.rect(px - 1, g - ph - 1, 5, 3, C.grey6)
  for (let i = 0; i < 5; i += 2) a.set(px - 1 + i, g - ph, C.grey3)
  a.set(px + 1, g - ph - 1, mark)
  const hx = flip ? bx + bw - 6 : bx + 2
  orb(a, hx + 2, g - 3, 2, [C.grey7, C.grey6, C.grey5, C.grey4])
  a.set(hx + 2, g - 3, mark)
  a.set(hx, g - 5, C.grey3)
    .set(hx + 4, g - 5, C.grey3)
    .set(hx, g - 1, C.grey3)
    .set(hx + 4, g - 1, C.grey3)
  if (tall) for (let y = g - H + 4; y < g - 8; y += 6) a.rect(cx - 1, y, 3, 2, lit ? C.gold3 : C.gold1)
  motes(a, x, w, g - H - 3, look.variant + 1)
  return finish(a)
}

function bolt(a: Art, x: number, y: number, len: number, dir: number) {
  let bx = x
  for (let k = 0; k < len; k++) {
    a.set(bx, y + k, C.gold5)
    if (k % 3 === 1) bx += dir
    if (k % 3 === 2) a.set(bx, y + k, C.gold4)
  }
}

function rod(a: Art, x: number, top: number, h: number) {
  a.vline(x, top + 1, h - 1, C.grey8).set(x, top, C.gold5)
}

function anvil(look: Look): Art {
  const { a, w, x, g, h, cx, lit, flip, tall } = ground(look)
  const dir = flip ? -1 : 1
  const band = roofOf(look, ROOF.plum)
  const H = Math.min(tall ? h + 2 : h + 4, room(look) - 4)
  const capH = Math.max(3, Math.min(6, Math.round(H * 0.28)))
  const top = g - H
  const baseW = Math.max(6, Math.round(w * 0.45))
  for (let y = top + capH; y < g; y++) {
    const t = (y - top - capH) / Math.max(1, g - top - capH)
    const half = Math.round((baseW + (w - baseW) * (1 - t) * 0.5) / 2)
    for (let i = -half; i <= half; i++)
      a.set(cx + i, y, i > half - 2 ? STORM[2] : i < -half + 2 ? STORM[0] : STORM[1])
  }
  const cw = w + 4
  const r = Math.max(2, capH - 1)
  const puffs = Math.max(2, Math.round((cw - 2 * r) / (r * 1.4)) + 1)
  const puffX = (k: number) => x - 2 + r + Math.round((k * (cw - 1 - 2 * r)) / (puffs - 1))
  const puffY = (k: number) => top + r + (k % 2 ? 1 : 0)
  for (let k = 0; k < puffs; k++) orb(a, puffX(k), puffY(k), r, THUNDERHEAD, top + capH)
  a.hline(x - 2, top + capH - 1, cw, C.plum1)
  a.hline(x - 2, top + capH, cw, band[2])
  const mid = puffs >> 1
  rod(a, puffX(mid), puffY(mid) - r - 4, 4)
  bolt(a, flip ? x : x + w - 1, top + capH + 1, Math.min(7, g - top - capH - 2), dir)
  for (let y = top + capH + 3; y < g - 6; y += 5) a.rect(cx - 1, y, 2, 2, lit ? C.gold5 : C.plum2)
  a.rect(cx - 1, g - 4, 3, 4, C.plum0).set(cx, g - 4, band[1])
  return finish(a)
}

function stormKeep(look: Look): Art {
  const { a, w, x, g, h, cx, lit, flip, tall } = ground(look)
  const band = roofOf(look, ROOF.plum)
  const H = Math.min(tall ? h : h + 1, room(look) - 7)
  const top = g - H
  a.rect(x, top, w, H, STORM[1])
    .rect(x + w - 2, top, 2, H, STORM[2])
    .hline(x, g - 1, w, STORM[3])
  for (let i = 0; i < w; i += 4) orb(a, x + i + 1, top, 2, STORM)
  for (let j = top + 3; j < g - 2; j += 4)
    for (let i = x + 1 + ((j >> 2) % 2) * 2; i < x + w - 2; i += 5) a.set(i, j, STORM[0])
  const tw = 5
  const tx = flip ? x + w - tw - 1 : x + 1
  const th = Math.min(5, room(look) - H - 6)
  a.rect(tx, top - th, tw, th, STORM[2]).hline(tx, top - th, tw, STORM[1])
  rod(a, tx + 2, top - th - 5, 5)
  rod(a, flip ? x + 2 : x + w - 3, top - 6, 4)
  line(a, tx + 2, top - th - 3, flip ? x + 2 : x + w - 3, top - 4, C.grey6)
  const bx = flip ? x + 3 : x + w - 5
  a.rect(bx, top + 2, 2, Math.min(5, H - 6), band[1]).vline(bx + 1, top + 2, Math.min(5, H - 6), band[2])
  const rows = Math.max(1, Math.floor((H - 5) / 5))
  for (let r = 0; r < rows; r++)
    for (let i = x + 3; i < x + w - 4; i += 5) {
      const y = top + 3 + r * 5
      if (y > g - 7) continue
      a.vline(i, y, 2, lit ? C.gold5 : C.plum2)
    }
  a.rect(cx - 1, g - 5, 4, 5, C.plum0).hline(cx - 1, g - 5, 4, band[1])
  bolt(a, flip ? x + w + 1 : x - 2, top + 1, Math.min(6, H - 2), flip ? 1 : -1)
  return finish(a)
}

function star(a: Art, cx: number, cy: number, big: boolean) {
  a.set(cx, cy, C.grey9)
    .set(cx - 1, cy, C.gold5)
    .set(cx + 1, cy, C.gold5)
    .set(cx, cy - 1, C.gold5)
    .set(cx, cy + 1, C.gold4)
  if (big)
    a.set(cx - 2, cy, C.gold4)
      .set(cx + 2, cy, C.gold4)
      .set(cx, cy - 2, C.gold4)
      .set(cx, cy + 2, C.gold3)
      .set(cx - 1, cy - 1, C.grey9)
      .set(cx + 1, cy + 1, C.gold5)
}

function bowl(a: Art, cx: number, y: number, r: number, ramp: Ramp) {
  for (let j = 0; j <= r; j++)
    for (let i = -r - 1; i <= r + 1; i++) {
      if (!inDisc(i * 0.85, j, r)) continue
      if (j === 0 && Math.abs(i) < r - 1) continue
      const c = j === 0 ? ramp[0] : i > r * 0.4 || j === r ? ramp[2] : ramp[1]
      a.set(cx + i, y + j, c)
    }
  a.hline(cx - r + 2, y + 1, 2 * r - 3, ramp[3])
}

function cradle(look: Look): Art {
  const { a, w, g, h, cx, lit, tall } = ground(look)
  const trim = roofOf(look, ROOF.plum)
  if (tall) {
    const H = Math.min(h + 2, room(look) - 1)
    a.rect(cx - 1, g - H + 6, 3, H - 6, CRADLE[1]).vline(cx + 1, g - H + 6, H - 6, CRADLE[2])
    const r = Math.max(3, Math.min(5, w >> 2))
    let y = g - H + 4
    let k = 0
    while (y < g - 6) {
      const off = k === 0 ? 0 : (k % 2 ? -1 : 1) * Math.max(2, r - 1)
      bowl(a, cx + off, y, r, CRADLE)
      star(a, cx + off, y - 2, k === 0)
      a.set(cx + off - r + 1, y + 1, trim[1]).set(cx + off + r - 1, y + 1, trim[1])
      y += r + 4
      k++
    }
    orb(a, cx - 3, g - 3, 3, CRADLE, g)
    orb(a, cx + 4, g - 3, 3, CRADLE, g)
    a.rect(cx - 1, g - 4, 3, 4, C.plum1).set(cx, g - 3, lit ? C.gold5 : C.plum3)
    return finish(a)
  }
  const r = Math.max(4, Math.min(9, (w >> 1) - 2))
  const by = g - r - 2
  orb(a, cx, g - 2, 2, CRADLE, g)
  a.rect(cx - 1, by + r - 1, 3, g - by - r + 1, CRADLE[2])
  bowl(a, cx, by, r, CRADLE)
  const sr = Math.max(1, Math.min(3, (h >> 2) + 1))
  orb(a, cx, by - sr, sr, [C.grey9, C.gold5, C.gold4, C.gold3])
  star(a, cx, by - sr, sr >= 2)
  if (lit) a.set(cx - sr - 2, by - sr, C.gold5).set(cx + sr + 2, by - sr - 1, C.gold5)
  for (let i = -r + 1; i < r; i += 3) a.set(cx + i, by + 2, trim[1])
  a.rect(cx - 1, by + 2, 3, 3, C.plum1).set(cx, by + 3, lit ? C.gold5 : C.plum3)
  return finish(a)
}

function starMarket(look: Look): Art {
  const { a, w, x, g, h, cx, lit, tall } = ground(look)
  const trim = roofOf(look, ROOF.plum)
  const H = Math.min(tall ? h - 4 : h - 2, room(look) - 7)
  bank(a, x, w, g, g - H, [C.grey9, C.blue5, C.blue5, C.blue4], g)
  const aw = Math.max(6, w - 6)
  const ax = x + ((w - aw) >> 1)
  for (let i = 0; i < aw; i++) a.vline(ax + i, g - 6, 2, (i >> 1) % 2 ? trim[1] : C.grey9)
  for (let i = 0; i < aw; i += 2) a.set(ax + i, g - 4, (i >> 1) % 2 ? trim[2] : C.grey8)
  a.rect(cx - 1, g - 3, 3, 3, C.plum1)
  const n = Math.max(1, Math.floor(w / 9))
  for (let k = 0; k < n; k++) {
    const sx = x + Math.round(((k + 0.5) * w) / n)
    const sy = g - H - 1 - (k % 2)
    bowl(a, sx, sy, 2, CRADLE)
    star(a, sx, sy - 2, false)
  }
  if (tall)
    for (let y = g - H + 5; y < g - 9; y += 6)
      for (let i = x + 3; i < x + w - 3; i += 5) a.rect(i, y, 2, 2, lit ? C.gold5 : C.plum5)
  return finish(a)
}

function mistBands(a: Art, x: number, w: number, from: number, to: number, seed: number, gap = 2) {
  for (let y = from, k = 0; y < to; y += gap + 3, k++) {
    const ox = ((k * 5 + seed) % 5) - 2
    const len = w - ((k * 3) % 5)
    for (let i = 0; i < len; i++) {
      const px = x + ox + i
      const edge = Math.min(i, len - 1 - i)
      const wy = y + Math.round(Math.sin((i + k * 3) * 0.55))
      if (edge > 1 || (i + wy) % 2 === 0) a.set(px, wy, MIST[0])
      if (edge > 2) a.set(px, wy + 1, (px + wy) % 2 ? MIST[1] : MIST[3])
      if (edge > 4 && (px + wy) % 2 === 0) a.set(px, wy + 2, MIST[1])
    }
  }
}

function veiledSpire(look: Look): Art {
  const { a, w, x, g, h, cx, lit, tall } = ground(look)
  const cap = roofOf(look, ROOF.plum)
  const H = Math.min(tall ? h + 2 : h + 5, room(look) - 1)
  const top = g - H
  const sw = Math.max(5, Math.round(w * 0.4))
  for (let y = top; y < g; y++) {
    const t = (y - top) / H
    const half = Math.max(0, Math.round(t < 0.35 ? (t / 0.35) * (sw >> 1) : sw >> 1))
    for (let i = -half; i <= half + 1; i++) a.set(cx + i, y, i > half - 1 ? SHRINE[2] : SHRINE[1])
    if (t < 0.35) {
      a.set(cx - half, y, cap[1])
      a.set(cx + half + 1, y, cap[2])
    }
  }
  a.set(cx, top - 1, C.gold5).set(cx + 1, top - 1, C.gold4)
  a.rect(cx, top + Math.round(H * 0.4), 2, 2, lit ? C.gold5 : C.blue4)
  a.rect(cx - 1, g - 4, 4, 4, C.blue0)
  mistBands(a, x - 2, w + 4, top + Math.round(H * 0.45), g - 1, look.variant)
  return finish(a)
}

function veiledDome(look: Look): Art {
  const { a, w, x, g, h, cx, lit, tall } = ground(look)
  const cap = roofOf(look, ROOF.plum)
  const H = Math.min(tall ? h : h + 2, room(look) - 3)
  const r = Math.max(4, Math.min((w >> 1) - 1, 9))
  const bodyH = Math.max(2, H - r)
  a.rect(cx - r, g - bodyH, 2 * r + 1, bodyH, SHRINE[1]).rect(cx + r - 1, g - bodyH, 2, bodyH, SHRINE[2])
  orb(a, cx, g - bodyH, r, cap, g - bodyH + 1)
  a.vline(cx, g - bodyH - r - 3, 3, C.gold4).set(cx, g - bodyH - r - 3, C.gold5)
  for (let y = g - bodyH + 2; y < g - 4; y += 4) a.rect(cx - 1, y, 3, 2, lit ? C.gold5 : C.blue4)
  for (let y = g - H; y < g; y++)
    for (let i = x - 3; i < x + w + 3; i++)
      if ((i + y) % 2 === 0 && a.get(i, y) && y > g - H + 2) a.set(i, y, MIST[1])
  for (let i = x - 2; i < x + w + 3; i += 4) orb(a, i, g - 2, 2 + (i % 3 === 0 ? 1 : 0), MIST, g)
  return finish(a)
}

function blackMound(look: Look): Art {
  const { a, w, x, g, h, cx, lit, flip, tall } = ground(look)
  const hood = roofOf(look, ROOF.dark)
  const H = Math.min(tall ? h : h + 1, room(look) - 2)
  if (tall) {
    const cw = Math.max(8, Math.round(w * 0.6))
    for (let y = g - H + 4, k = 0; y < g; y += 5, k++) {
      const r = Math.max(3, (cw >> 1) - (k % 2))
      orb(a, cx + (k % 2 ? 1 : -1), y, r, BLACK, g)
    }
  } else bank(a, x + 1, w - 2, g, g - H, BLACK, g)
  const ly = tall ? g - H + 4 : g - Math.max(5, H - 3)
  const lx = flip ? cx - 3 : cx + 2
  a.rect(lx, ly, 2, 2, lit ? C.gold5 : C.gold4).set(lx, ly, lit ? C.grey9 : C.gold5)
  a.hline(lx - 1, ly - 1, 4, hood[1])
  if (lit) a.set(lx - 1, ly + 1, C.gold3).set(lx + 2, ly + 1, C.gold3)
  a.rect(cx - 1, g - 4, 3, 4, C.grey0)
  return finish(a)
}

function lanternCloud(look: Look): Art {
  const { a, w, x, g, h, lit, flip, tall } = ground(look)
  const hood = roofOf(look, ROOF.dark)
  const dir = flip ? -1 : 1
  const H = Math.min(tall ? h - 2 : h, room(look) - 4)
  const bw = Math.max(9, Math.round(w * 0.7))
  const bx = flip ? x + w - bw : x
  bank(a, bx, bw, g, g - H, BLACK, g)
  for (let i = bx + 2; i < bx + bw - 2; i += 3) a.set(i, g - H + 3 + (i % 2), C.plum0)
  const px = flip ? bx - 2 : bx + bw + 1
  const ph = Math.min(H + 4, room(look) - 1)
  a.vline(px, g - ph, ph, C.grey2)
  a.hline(Math.min(px, px - dir * 4), g - ph, 5, C.grey2)
  const lx = px - dir * 4
  a.vline(lx, g - ph + 1, 2, C.grey3)
  a.hline(lx - 1, g - ph + 3, 3, hood[1])
  a.rect(lx - 1, g - ph + 4, 3, 3, lit ? C.gold5 : C.gold4).set(lx, g - ph + 5, lit ? C.grey9 : C.gold5)
  a.hline(lx - 1, g - ph + 7, 3, C.grey2)
  a.rect(bx + (bw >> 1) - 1, g - 4, 3, 4, C.grey0)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  cloud_shepherds: (look) => pick(look, [flock, fold])(look),
  choking_dust: (look) => pick(look, [heap, filterHeap])(look),
  storm_lords: (look) => pick(look, [anvil, stormKeep])(look),
  star_nursery: (look) => pick(look, [cradle, starMarket])(look),
  veil_mystics: (look) => pick(look, [veiledSpire, veiledDome])(look),
  dark_nebula: (look) => pick(look, [blackMound, lanternCloud])(look),
}
