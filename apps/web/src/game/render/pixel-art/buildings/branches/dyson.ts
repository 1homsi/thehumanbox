import { C, ROOF, finish, wall } from '../kit.ts'
import type { Art, Look, Ramp } from '../kit.ts'
import { accent, roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { ground, pick, shell } from './atomic.ts'

export const room = (look: Look) => look.fh * 8 + 21

export function line(a: Art, x0: number, y0: number, x1: number, y1: number, c: number) {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1)
  for (let k = 0; k <= n; k++)
    a.set(Math.round(x0 + ((x1 - x0) * k) / n), Math.round(y0 + ((y1 - y0) * k) / n), c)
}

export function disk(
  a: Art,
  cx: number,
  cy: number,
  r: number,
  paint: (d: number, dx: number, dy: number) => number,
) {
  for (let j = -r; j < r; j++)
    for (let i = -r; i < r; i++) {
      const dx = i + 0.5
      const dy = j + 0.5
      const d = Math.hypot(dx, dy)
      if (d >= r + 0.05) continue
      const c = paint(d, dx, dy)
      if (c) a.set(cx + 1 + i, cy + 1 + j, c)
    }
}

export function rays(
  a: Art,
  cx: number,
  cy: number,
  from: number,
  len: number,
  n: number,
  c: readonly number[],
) {
  for (let k = 0; k < n; k++) {
    const t = (k / n) * Math.PI * 2
    for (let s = 0; s < len; s++)
      a.set(
        Math.round(cx + 0.5 + Math.cos(t) * (from + s)),
        Math.round(cy + 0.5 + Math.sin(t) * (from + s)),
        c[(k + s) % c.length],
      )
  }
}

const GOLD: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const CABIN: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]
const STONE: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]
const CREAM: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const CELL: Ramp = [C.blue4, C.blue3, C.blue2, C.blue1]
const FOIL: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const DARK_GOLD: Ramp = [C.gold4, C.grey3, C.gold2, C.gold1]
const ICE = C.blue5
const FROST = C.grey9

function scaffoldArc(look: Look): Art {
  const { a, w, x, g, h, tall, lit } = ground(look)
  const H = Math.min(tall ? h + 2 : h + 4, room(look) - 4)
  const D = Math.max(2, Math.round(w * 0.12))
  const c = (w - 1) / 2
  const trim = roofOf(look, GOLD)
  const tops: number[] = []
  for (let i = 0; i < w; i++) {
    const u = (i - c) / c
    const t = g - H + Math.round(D * u * u)
    tops.push(t)
    a.set(x + i, t, GOLD[0])
      .set(x + i, t + 1, i % 3 === 2 ? GOLD[2] : GOLD[1])
      .set(x + i, t + 2, trim[2])
    for (let y = t + 3; y < g; y++) {
      const gy = g - 1 - y
      if (i === 0 || i === w - 1 || i % 5 === 0 || gy % 5 === 0) a.set(x + i, y, C.grey6)
      else if ((i + gy) % 5 === 0) a.set(x + i, y, C.grey4)
      else a.set(x + i, y, C.blue2)
    }
  }
  let k = 0
  for (let s = g - 1; s - 4 >= g - H + 3; s -= 5, k++)
    for (let px = x + 1 + ((k * 3) % 5); px + 5 <= x + w - 1; px += 9) {
      if (s - 4 <= tops[px - x] + 2 || s - 4 <= tops[px - x + 4] + 2) continue
      a.rect(px, s - 4, 5, 4, CABIN[0])
        .hline(px, s - 4, 5, trim[1])
        .vline(px + 4, s - 3, 3, CABIN[2])
      if (k === 0 && px === x + 1) a.rect(px + 1, s - 2, 2, 2, C.grey3)
      else a.set(px + 1, s - 2, lit ? C.gold5 : C.blue4).set(px + 2, s - 2, lit ? C.gold4 : C.blue3)
    }
  a.hline(x, g - 1, w, C.grey5)
  return finish(a)
}

function craneRig(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const H = Math.min(h + 9, room(look) - 3)
  const tx = flip ? x + w - 4 : x
  for (let y = g - H; y < g; y++) {
    a.set(tx, y, C.grey6).set(tx + 3, y, C.grey5)
    if ((g - y) % 4 === 0) a.hline(tx + 1, y, 2, C.grey6)
    else a.set(tx + 1 + ((g - y) % 2), y, C.grey4)
  }
  const jy = g - H
  const jx0 = flip ? x : x + 4
  const jl = w - 4
  a.hline(jx0, jy, jl, C.grey6)
  for (let i = 0; i < jl; i += 2) a.set(jx0 + i, jy + 1, C.grey5)
  a.rect(tx, jy - 2, 4, 2, GOLD[1]).hline(tx + 1, jy - 2, 2, GOLD[0])
  const cw = w - 5
  const bx = flip ? x : x + 5
  const ch = Math.max(5, Math.round(H * (tall ? 0.6 : 0.4)))
  const roof = roofOf(look, ROOF.dark)
  wall(a, bx, g - ch, cw, ch, CABIN, false)
  a.hline(bx, g - ch - 1, cw, roof[1]).hline(bx, g - ch, cw, roof[2])
  const dx = flip ? bx + cw - 3 : bx + 1
  a.rect(dx, g - 4, 2, 4, C.grey3)
  for (let y = g - ch + 2; y + 1 < g - 1; y += 4)
    for (let i = bx + 1; i + 1 < bx + cw - 1; i += 4)
      if (i + 1 < dx || i > dx + 1) a.rect(i, y, 2, 2, lit ? C.gold5 : C.blue4)
  const space = g - ch - 2 - (jy + 2)
  if (space >= 3) {
    const pw = Math.min(9, cw - 1)
    const hook = flip ? jx0 + 3 : jx0 + jl - 4
    const px0 = Math.max(x, Math.min(x + w - pw, hook - (pw >> 1)))
    const py = jy + 2 + Math.max(1, space - 3)
    a.vline(hook, jy + 1, py - jy - 1, C.grey4)
    for (let i = 0; i < pw; i++) {
      const u = (i - (pw - 1) / 2) / ((pw - 1) / 2)
      const yy = py + Math.round(1.4 * u * u)
      a.set(px0 + i, yy, GOLD[0]).set(px0 + i, yy + 1, GOLD[2])
    }
  }
  return finish(a)
}

function iced(a: Art, x: number, y: number, w: number) {
  for (let i = 1; i < w - 1; i += 3) {
    a.set(x + i, y, ICE)
    if (i % 2) a.set(x + i, y + 1, ICE)
  }
}

function layered(a: Art, x: number, y: number, w: number, h: number) {
  for (let j = 0; j < h; j++) {
    a.hline(x, y + j, w, ((h - j) >> 1) % 2 ? C.grey2 : C.grey1)
    a.set(x + w - 1, y + j, C.grey1)
  }
}

function heatStones(a: Art, x: number, g: number, lit: boolean) {
  a.set(x, g - 1, C.red3)
    .set(x + 1, g - 1, lit ? C.gold5 : C.red5)
    .set(x + 2, g - 1, C.red4)
    .set(x + 1, g - 2, lit ? C.gold4 : C.red4)
}

function shellShadow(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const H = Math.min(h + 7, room(look) - 2)
  const drop = Math.round(H * 0.4)
  for (let i = 0; i < w; i++) {
    const u = i / (w - 1)
    const px = flip ? x + w - 1 - i : x + i
    const t = g - H + Math.round(drop * u * u)
    a.set(px, t, C.grey3)
      .set(px, t + 1, C.grey1)
      .set(px, t + 2, C.grey1)
    if (i % 4 === 1) a.set(px, t + 3, ICE)
  }
  const bx = flip ? x + w - 2 : x
  a.rect(bx, g - H, 2, H, C.grey1).vline(flip ? bx + 1 : bx, g - H, H, C.grey2)
  const hw = w - 4
  const hx = flip ? x : x + 3
  const hh = Math.max(5, Math.round(H * 0.6) - 4)
  const roof = roofOf(look, ROOF.dark)
  layered(a, hx, g - hh, hw, hh)
  a.hline(hx - 1, g - hh - 2, hw + 2, FROST).hline(hx - 1, g - hh - 1, hw + 2, roof[2])
  iced(a, hx, g - hh, hw)
  const dx = flip ? hx + hw - 3 : hx + 1
  a.rect(dx, g - 3, 2, 3, C.grey0)
  heatStones(a, flip ? dx - 3 : dx + 2, g, lit)
  for (let y = g - hh + 2; y + 1 < g - 4; y += tall ? 5 : 4)
    for (let i = hx + 2; i + 1 < hx + hw - 1; i += 5)
      a.rect(i, y, 2, 2, lit ? C.gold5 : C.red4).set(i + 1, y + 1, C.red3)
  if (hh < 9) a.rect(flip ? hx + 1 : hx + hw - 3, g - hh + 2, 2, 2, lit ? C.gold5 : C.red4)
  return finish(a)
}

function driftBlock(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const bh = Math.min(tall ? h : Math.max(7, h - 1), room(look) - 8)
  const bx = x + 1
  const bw = w - 2
  const roof = roofOf(look, ROOF.dark)
  layered(a, bx, g - bh, bw, bh)
  a.hline(bx - 1, g - bh - 2, bw + 2, FROST).hline(bx - 1, g - bh - 1, bw + 2, roof[2])
  iced(a, bx, g - bh, bw)
  const chx = flip ? bx + 2 : bx + bw - 4
  a.rect(chx, g - bh - 5, 2, 3, roof[1])
    .set(chx + 1, g - bh - 4, roof[3])
    .hline(chx, g - bh - 5, 2, lit ? C.red5 : C.red3)
  const mw = Math.round(bw * 0.6)
  const mh = Math.round(bh * 0.55)
  for (let i = 0; i <= mw; i++) {
    const mhi = Math.round(mh * (1 - Math.pow(i / mw, 1.5)))
    if (mhi <= 0) continue
    const px = flip ? bx + bw - 1 - i : bx + i
    a.vline(px, g - mhi, mhi, C.grey8).set(px, g - mhi, FROST)
    if (i % 4 === 2 && mhi > 2) a.set(px, g - 1, ICE)
  }
  for (let y = g - bh + 3; y + 1 < g - 1; y += 5)
    for (let i = bx + 2; i + 1 < bx + bw - 1; i += 5) {
      const c0 = a.get(i, y + 1)
      const c1 = a.get(i + 1, y + 1)
      if ((c0 === C.grey1 || c0 === C.grey2) && (c1 === C.grey1 || c1 === C.grey2))
        a.rect(i, y, 2, 2, lit ? C.gold5 : C.red4).set(i, y + 1, C.red2)
    }
  const dx = flip ? bx + 1 : bx + bw - 4
  a.rect(dx, g - 3, 2, 3, C.grey0)
  heatStones(a, flip ? dx + 2 : dx - 3 < bx ? dx + 2 : dx - 3, g, lit)
  return finish(a)
}

function mirrorFort(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, cx } = ground(look)
  const fh0 = Math.min(tall ? h - 4 : Math.max(6, h - 3), room(look) - 14)
  const cap = roofOf(look, ROOF.straw)
  wall(a, x, g - fh0, w, fh0, STONE, false)
  a.hline(x, g - fh0 + 1, w, C.gold4)
  for (let i = 0; i < w; i += 3) {
    const mw = Math.min(2, w - i)
    a.rect(x + i, g - fh0 - 2, mw, 2, STONE[1]).hline(x + i, g - fh0 - 2, mw, cap[1])
  }
  for (let y = g - fh0 + 4; y + 2 < g - 1; y += 5)
    for (let i = x + 2; i < x + w - 2; i += 4)
      if (Math.abs(i - cx) > 2 || y + 2 < g - 5) a.vline(i, y, 2, lit ? C.gold5 : C.grey2)
  a.rect(cx - 1, g - 4, 4, 4, C.grey2).hline(cx - 1, g - 5, 4, C.gold4)
  const top = g - fh0 - 2
  a.vline(cx, top - 3, 3, C.grey5).vline(cx + 1, top - 3, 3, C.grey4)
  const dir = flip ? -1 : 1
  const L = Math.min(tall ? 5 : 4, (w >> 1) - 2)
  for (let k = -L; k <= L; k++) {
    const px = cx + k
    const py = top - 6 + Math.round(k * dir * 0.6)
    a.set(px, py - 1, C.grey9)
      .set(px, py, lit ? C.gold5 : ICE)
      .set(px, py + 1, C.gold3)
    if (Math.abs(k) === L) a.set(px, py - 1, C.gold4).set(px, py, C.gold4)
  }
  const by = Math.max(g - room(look) + 2, top - 8 - Math.round(w * 0.2))
  const ex = dir > 0 ? x : x + w - 1
  const n = Math.abs(ex - cx)
  for (let k = 2; k <= n; k += 1)
    if (k % 3 !== 0) a.set(cx - dir * k, Math.round(top - 7 + ((by - (top - 7)) * k) / n), C.gold5)
  return finish(a)
}

function lensKeep(look: Look): Art {
  const { a, w, x, g, h, lit, cx } = ground(look)
  const tw = Math.max(6, Math.round(w * 0.4) & ~1)
  const r = Math.max(3, (tw >> 1) + 1)
  const H = Math.min(h + 6, room(look) - 2 * r - 2)
  const tx = cx - (tw >> 1) + 1
  const cap = roofOf(look, ROOF.straw)
  const span = Math.max(1, tx - x)
  for (let d = 0; d < span; d++) {
    const bh = Math.max(2, Math.round(H * 0.55 * (1 - d / span)))
    for (const px of [tx - 1 - d, tx + tw + d]) {
      if (px < x || px >= x + w) continue
      a.vline(px, g - bh, bh, px < tx ? STONE[1] : STONE[2]).set(px, g - bh, cap[1])
    }
  }
  wall(a, tx, g - H, tw, H, STONE, false)
  for (let y = g - H + 3; y < g - 5; y += 6) {
    a.hline(tx, y, tw, C.gold4)
    a.vline(cx, y + 2, 2, lit ? C.gold5 : C.grey2).vline(cx + 1, y + 2, 2, lit ? C.gold4 : C.grey3)
  }
  a.rect(cx, g - 4, 2, 4, C.grey2).hline(cx - 1, g - 5, 4, C.gold4)
  a.hline(tx - 1, g - H, tw + 2, cap[2])
  disk(a, cx, g - H - r, r, (d, dx, dy) => {
    if (d >= r - 1) return dx + dy > 0 ? C.gold2 : C.gold4
    if (dx + dy < -r * 0.6) return C.grey9
    return lit ? C.gold5 : d < r * 0.45 ? C.blue5 : C.blue4
  })
  return finish(a)
}

function sunDisc(a: Art, cx: number, cy: number, r: number, lit: boolean) {
  disk(a, cx, cy, r, (d) => (d >= r - 1 ? C.gold4 : lit || d < r * 0.5 ? C.grey9 : C.gold5))
  rays(a, cx, cy, r + 1, 2, 8, [C.gold5, C.gold4])
}

function sunAltar(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const steps = tall ? 4 : look.kind === 'Manor' ? 3 : 2
  const r = tall || w >= 20 ? 4 : 3
  const H = Math.min(tall ? h : Math.max(6, h - 2), room(look) - 2 * r - 8)
  const sh = Math.max(3, Math.floor(H / steps))
  const cap = roofOf(look, ROOF.straw)
  const inset = Math.max(2, Math.round(w * 0.1))
  let top = g
  for (let s = 0; s < steps; s++) {
    const sw = w - 2 * inset * s
    if (sw < 6) break
    const sx = x + inset * s
    const sy = g - (s + 1) * sh
    a.rect(sx, sy, sw, sh, CREAM[1])
      .vline(sx + sw - 1, sy, sh, CREAM[2])
      .hline(sx, sy, sw, cap[1])
      .hline(sx, sy + sh - 1, sw, CREAM[3])
    if (s > 0) for (let i = sx + 2; i < sx + sw - 2; i += 4) a.set(i, sy + (sh >> 1), C.gold4)
    top = sy
  }
  a.rect(cx, g - 4, 2, 4, C.gold1)
    .vline(cx - 1, g - 4, 4, C.gold4)
    .vline(cx + 2, g - 4, 4, C.gold4)
  a.vline(cx, top - 3, 3, C.gold3).vline(cx + 1, top - 3, 3, C.gold2)
  sunDisc(a, cx, top - 3 - r, r, lit)
  return finish(a)
}

function bowlAltar(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const hh = Math.max(5, Math.min(Math.round(w * 0.35), 10))
  const P = tall ? Math.max(3, Math.min(h - hh, room(look) - hh - 12)) : 3
  shell(a, cx, g, Math.max(5, Math.round(w * 0.4)), hh, CREAM)
  a.rect(cx, g - 4, 2, 4, C.gold1).hline(cx - 1, g - 5, 4, C.gold4)
  if (w >= 18) {
    a.rect(cx - 5, g - 4, 2, 2, lit ? C.gold5 : C.blue3).rect(cx + 5, g - 4, 2, 2, lit ? C.gold5 : C.blue3)
  }
  const pt = g - hh - P
  a.rect(cx, pt, 2, P + 1, CREAM[2]).vline(cx + 1, pt, P + 1, CREAM[3])
  if (tall) for (let y = pt + 3; y < g - hh - 1; y += 4) a.hline(cx - 1, y, 4, C.gold4)
  const bw = Math.min(w, tall ? 16 : 12)
  const bx = cx + 1 - (bw >> 1)
  const by = pt - 1
  const under = roofOf(look, ROOF.straw)
  for (let i = 0; i < bw; i++) {
    const u = (i - (bw - 1) / 2) / ((bw - 1) / 2)
    const yy = by - Math.round(3 * u * u)
    a.set(bx + i, yy, i < bw / 2 ? C.gold5 : C.gold4)
    for (let j = yy + 1; j <= by; j++) a.set(bx + i, j, j === by ? under[2] : under[1])
  }
  for (let k = 0; k < 3; k++) {
    const sx = bx + 2 + k * Math.max(2, (bw - 4) >> 1)
    a.set(sx, by - 6 - (k % 2), C.gold5).set(sx + 1, by - 5 - (k % 2), C.gold5)
  }
  return finish(a)
}

function panelSlab(a: Art, x: number, w: number, flip: boolean, yAt: (i: number) => number) {
  for (let i = 0; i < w; i++) {
    const px = flip ? x + w - 1 - i : x + i
    const y = yAt(i)
    const next = i + 1 < w ? yAt(i + 1) : y
    const top = Math.min(y, next)
    for (let yy = top; yy < y + 4; yy++) {
      let c: number = yy % 2 ? CELL[1] : CELL[2]
      if (yy === top) c = FOIL[1]
      else if (yy === y + 3) c = C.grey4
      else if (i % 3 === 0) c = C.grey6
      a.set(px, yy, c)
    }
  }
}

function shack(a: Art, hx: number, hb: number, roof: Ramp, lit: boolean) {
  a.rect(hx, hb - 3, 5, 3, FOIL[1])
    .vline(hx + 4, hb - 3, 3, FOIL[3])
    .set(hx + 1, hb - 2, lit ? C.gold5 : C.grey3)
    .hline(hx - 1, hb - 4, 7, roof[1])
    .hline(hx, hb - 5, 5, roof[0])
    .set(hx + 5, hb - 4, roof[3])
}

function panelHut(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const rise = Math.min(Math.max(3, Math.round(w * 0.3)), room(look) - 14)
  const wh = tall ? Math.max(6, h - rise) : Math.max(6, Math.round(h * 0.6))
  const yAt = (i: number) => g - wh - 3 - Math.round((rise * i) / (w - 1))
  const roof = roofOf(look, ROOF.wood)
  for (let i = 1; i < w - 1; i++) {
    const px = flip ? x + w - 1 - i : x + i
    const top = yAt(i) + 3
    a.vline(px, top, g - top, i >= w - 3 ? FOIL[2] : FOIL[1])
  }
  a.hline(x + 1, g - 1, w - 2, FOIL[3])
  panelSlab(a, x, w, flip, yAt)
  const dx = flip ? x + w - 5 : x + 2
  a.rect(dx, g - 5, 3, 5, roof[2]).vline(dx + 1, g - 5, 5, roof[1])
  for (let y = g - wh + 1; y + 2 <= g - 2; y += 4)
    for (let i = 6; i + 3 <= w - 2; i += 5) {
      const wx = flip ? x + w - 1 - i - 2 : x + i
      a.rect(wx, y, 3, 2, lit ? C.gold5 : C.blue4).set(wx + 2, y + 1, lit ? C.gold4 : C.blue3)
    }
  return finish(a)
}

function panelSail(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, cx } = ground(look)
  const H = Math.min(h + 8, room(look) - 2)
  const ph = tall ? Math.round(H * 0.55) : Math.max(6, Math.round(H * 0.42))
  const pw = w - 2
  const top = g - H
  a.vline(cx, top - 1, H + 1, C.grey5).vline(cx + 1, top, H, C.grey4)
  for (let j = 0; j < ph; j++)
    for (let i = 0; i < pw; i++) {
      let c: number = (i + j) % 2 ? CELL[1] : CELL[2]
      if (j === 0 || i === 0) c = FOIL[1]
      else if (j === ph - 1 || i === pw - 1) c = FOIL[3]
      else if (i % 4 === 0 || j % 4 === 0) c = C.grey6
      else if (i + j < 5) c = CELL[0]
      a.set(x + 1 + i, top + j, c)
    }
  const hb = g
  const hx = flip ? cx + 2 : cx - 5
  const roof = roofOf(look, ROOF.wood)
  shack(a, hx, hb, roof, lit)
  const lx = flip ? x + 1 : x + w - 2
  line(a, flip ? x + 1 : x + w - 2, top + ph, lx + (flip ? 1 : -1), g - 1, C.grey5)
  if (tall) shack(a, flip ? cx - 5 : cx + 2, top + ph + 6, roof, lit)
  return finish(a)
}

function plated(a: Art, x: number, y: number, w: number, h: number, band: number) {
  for (let j = 0; j < h; j++) {
    const inset = h > 1 ? Math.round(2 * (1 - j / (h - 1))) : 0
    a.hline(x + inset, y + j, w - 2 * inset, DARK_GOLD[1]).set(x + w - 1 - inset, y + j, DARK_GOLD[2])
    if (j % 4 === 3) a.hline(x + inset, y + j, w - 2 * inset, DARK_GOLD[2])
  }
  a.hline(x + 2, y, w - 4, DARK_GOLD[0])
  a.hline(x + 2, y + 1, w - 4, band)
}

function barrel(a: Art, x0: number, y0: number, dx: number, len: number, lit: boolean) {
  for (let k = 0; k < len; k++) {
    const px = x0 + dx * k
    const py = y0 - k
    a.set(px, py, C.grey3).set(px + 1, py, C.grey1)
  }
  a.set(x0 + dx * len, y0 - len, lit ? C.red5 : C.red4)
}

function finGuns(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const [band] = accent(look)
  const tiers = tall ? Math.max(2, Math.min(4, Math.floor(Math.min(h, room(look) - 10) / 7))) : 1
  const th = tall ? 7 : Math.max(5, h - 4)
  let tw = w
  let tx = x
  let top = g
  for (let k = 0; k < tiers; k++) {
    top = g - th * (k + 1)
    plated(a, tx, top, tw, th, band)
    if (k < tiers - 1) {
      barrel(a, tx + 1, top - 1, -1, 2, lit)
      barrel(a, tx + tw - 3, top - 1, 1, 2, lit)
    }
    tx += 3
    tw -= 6
  }
  const L = Math.min(5, room(look) - (g - top) - 2)
  barrel(a, cx, top - 1, 0, L, lit)
  barrel(a, cx - 3, top, -1, L - 1, lit)
  barrel(a, cx + 3, top, 1, L - 1, lit)
  a.rect(cx, g - 3, 2, 3, C.grey1)
  for (let i = x + 2; i < x + w - 2; i += 5) if (Math.abs(i - cx) > 2) a.set(i, g - 3, lit ? C.red4 : C.grey1)
  return finish(a)
}

function eclipseCrown(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const [band, shade] = accent(look)
  const r = tall || w >= 20 ? 5 : 4
  const hh = Math.min(tall ? h - 4 : Math.max(5, h - 3), room(look) - 2 * r - 5)
  const hw = w - 2
  const hx = x + 1
  for (let j = 0; j < hh; j++)
    a.hline(hx, g - hh + j, hw, DARK_GOLD[1]).set(hx + hw - 1, g - hh + j, DARK_GOLD[2])
  for (let i = hx + 3; i < hx + hw - 1; i += 4) a.vline(i, g - hh, hh, DARK_GOLD[2])
  a.hline(hx - 1, g - hh - 1, hw + 2, band).hline(hx, g - hh, hw, shade)
  for (let y = g - hh + 3; y + 1 < g - 4; y += 5)
    for (let i = hx + 1; i + 1 < hx + hw; i += 4) a.hline(i, y, 2, lit ? C.red5 : C.grey1)
  a.rect(cx, g - 4, 2, 4, C.grey1)
  const cy = g - hh - 1 - r
  disk(a, cx, cy, r, (d, dx, dy) => (d >= r - 1 ? (dx + dy > 0 ? C.gold3 : C.gold5) : C.grey1))
  for (const t of [-0.25, -0.5, -0.75, 0, -1]) {
    const ang = t * Math.PI
    for (let s = 0; s < 3; s++) {
      const px = Math.round(cx + 0.5 + Math.cos(ang) * (r + s))
      const py = Math.round(cy + 0.5 + Math.sin(ang) * (r + s))
      if (py < g - hh - 1) a.set(px, py, s === 2 ? DARK_GOLD[0] : DARK_GOLD[1])
    }
  }
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  shell_builders: (look) => pick(look, [scaffoldArc, craneRig])(look),
  shadow_worlds: (look) => pick(look, [shellShadow, driftBlock])(look),
  sun_wardens: (look) => pick(look, [mirrorFort, lensKeep])(look),
  light_tithe: (look) => pick(look, [sunAltar, bowlAltar])(look),
  swarm_drift: (look) => pick(look, [panelHut, panelSail])(look),
  eclipse_war: (look) => pick(look, [finGuns, eclipseCrown])(look),
}
