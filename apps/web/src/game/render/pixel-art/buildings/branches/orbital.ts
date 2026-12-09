import { Art, C, ROOF, finish, flatRoof, gable, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { ground, pick, topOf } from './atomic.ts'

const HULL: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const RUSTY: Ramp = [C.tan3, C.red3, C.red2, C.red1]
const SCRAP: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const BLACK: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const PLATE: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const MATTE: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const ROCK: Ramp = [C.tan2, C.grey5, C.grey4, C.grey3]
const CHALET: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const ROPE = C.tan3

const room = (look: Look) => look.fh * 8 + 21

function ball(a: Art, cx: number, cy: number, r: number, ramp: Ramp) {
  for (let j = -r; j < r; j++)
    for (let i = -r; i < r; i++) {
      const dx = i + 0.5
      const dy = j + 0.5
      if (Math.hypot(dx, dy) >= r + 0.05) continue
      const e = Math.hypot(dx + r * 0.35, dy + r * 0.35) / r
      a.set(
        cx + 1 + i,
        cy + 1 + j,
        e < 0.35 && r >= 3 ? ramp[0] : e < 0.95 ? ramp[1] : e < 1.22 ? ramp[2] : ramp[3],
      )
    }
}

function line(a: Art, x0: number, y0: number, x1: number, y1: number, c: number) {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1)
  for (let k = 0; k <= n; k++)
    a.set(Math.round(x0 + ((x1 - x0) * k) / n), Math.round(y0 + ((y1 - y0) * k) / n), c)
}

function garden(a: Art, x: number, y: number, w: number, h: number, lit: boolean) {
  a.rect(x, y, w, h, lit ? C.gold4 : C.blue4).hline(x, y, w, lit ? C.gold5 : C.blue5)
  for (let i = 0; i < w; i++) {
    const t = 1 + ((i * 5) % 3 === 0 ? 1 : 0)
    a.vline(x + i, y + h - t, t, i % 2 ? C.green3 : C.green4)
  }
}

function ringArc(look: Look): Art {
  const { a, w, x, g, h, tall, lit } = ground(look)
  const W = w + 2
  const x0 = x - 1
  const bt = tall ? 6 : 5
  const D = Math.max(2, Math.round(w * 0.12))
  const bands = tall ? Math.max(1, Math.min(4, Math.floor((Math.min(h, room(look) - 8) - D) / (bt + 2)))) : 1
  const rim = roofOf(look, HULL)
  const c = (W - 1) / 2
  const top0 = g - 3 - D - bands * (bt + 2)
  for (let k = 0; k < bands; k++)
    for (let i = 0; i < W; i++) {
      const u = (i - c) / c
      const y = top0 + k * (bt + 2) + Math.round(D * (1 - u * u))
      a.vline(x0 + i, y, bt, HULL[1])
        .set(x0 + i, y, rim[1])
        .set(x0 + i, y + bt - 1, HULL[3])
      if (i % 5 !== 0 && i > 0 && i < W - 1) {
        a.set(x0 + i, y + 1, lit ? C.gold5 : C.blue5).vline(x0 + i, y + 2, bt - 4, lit ? C.gold4 : C.blue4)
        a.set(x0 + i, y + bt - 2, (i * 3) % 4 ? C.green4 : C.green3)
      } else a.vline(x0 + i, y + 1, bt - 2, HULL[2])
    }
  for (const i of [1, W - 2]) {
    const y = topOf(a, x0 + i, 0, g)
    a.vline(x0 + i, y, g - y, C.grey6)
  }
  const mid = topOf(a, x0 + Math.round(c), top0, g)
  let low = mid
  while (low < g && a.get(x0 + Math.round(c), low)) low++
  a.rect(x0 + Math.round(c), low, 2, g - low, C.grey5)
  a.hline(x0, g - 1, W, C.grey5)
  return finish(a)
}

function ringModule(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const bw = Math.max(10, w - 4)
  const bx = flip ? x + w - bw : x
  const bh = Math.min(tall ? h - 4 : Math.max(7, h - 2), room(look) - 10)
  const rim = roofOf(look, HULL)
  for (let i = 0; i < bw; i++) {
    const u = (i - (bw - 1) / 2) / ((bw - 1) / 2)
    const sag = Math.round(2 * (1 - u * u))
    a.vline(bx + i, g - bh - 1 + sag, bh + 1 - sag, i >= bw - 2 ? HULL[2] : HULL[1])
    a.set(bx + i, g - bh - 1 + sag, rim[1]).set(bx + i, g - bh + sag, rim[2])
  }
  for (let y = g - bh + 3; y < g - 4; y += 6) garden(a, bx + 2, y, bw - 4, 4, lit)
  a.rect(bx + (bw >> 1) - 1, g - 4, 2, 4, C.grey5).hline(bx, g - 1, bw, C.grey6)
  const hx = flip ? bx - 2 : bx + bw + 1
  const hy = g - bh - 7
  const sx = flip ? bx + 2 : bx + bw - 3
  line(a, sx, g - bh, hx, hy + 2, C.grey6)
  line(a, sx + 1, g - bh, hx + 1, hy + 2, C.grey7)
  ball(a, hx, hy, 2, HULL)
  a.set(hx, hy, rim[0])
  return finish(a)
}

function pod(a: Art, cx: number, cy: number, r: number, ramp: Ramp, k: number) {
  ball(a, cx, cy, r, ramp)
  a.rect(cx - 1 + (k % 2), cy - (k % 3 === 0 ? 1 : 0), 2, 2, k % 2 ? C.gold3 : C.grey7)
  a.set(cx + 1, cy + r - 1, C.grey1)
}

function cablePods(look: Look): Art {
  const { a, w, x, g, h, tall, lit } = ground(look)
  const ph = Math.min(h + 4, room(look) - 2)
  const patch = roofOf(look, ROOF.tile)
  const lx = x
  const rx = x + w - 1
  line(a, lx + 1, g - 1, lx, g - ph, C.grey3)
  line(a, rx - 1, g - 1, rx, g - ph, C.grey3)
  a.set(lx, g - ph - 1, C.grey5).set(rx, g - ph - 1, C.grey5)
  const lines = tall ? Math.max(2, Math.floor(ph / 11)) : 1
  const sag = Math.max(2, Math.round(w * 0.15))
  for (let L = 0; L < lines; L++) {
    const top = g - ph + L * 11
    const ys: number[] = []
    for (let i = 0; i <= rx - lx; i++) {
      const u = (i / (rx - lx)) * 2 - 1
      const y = top + Math.round(sag * (1 - u * u))
      ys.push(y)
      a.set(lx + i, y, C.grey4)
    }
    const n = Math.max(1, Math.floor((w - 4) / 6))
    for (let k = 0; k < n; k++) {
      const i = Math.round(((k + 1) * (rx - lx)) / (n + 1))
      const r = 2 + ((k + L + look.variant) % 2)
      const drop = 1 + ((k * 3) % 2)
      a.vline(lx + i, ys[i] + 1, drop, ROPE)
      const ramp = (k + L) % 3 === 1 ? patch : (k + L) % 3 === 0 ? RUSTY : SCRAP
      pod(a, lx + i, ys[i] + drop + r, r, ramp, k + L)
      if (lit && k === 0) a.set(lx + i, ys[i] + drop + r, C.gold5)
    }
  }
  a.hline(x + 2, g - 1, 3, C.grey4).hline(x + w - 6, g - 1, 2, C.tan1)
  return finish(a)
}

function gantryPods(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, cx } = ground(look)
  const mh = Math.min(h + 8, room(look) - 2)
  const dir = flip ? -1 : 1
  const mx = (y: number) => cx + Math.round(((g - y) / mh) * 2) * dir
  for (let y = g - 1; y >= g - mh; y--) {
    a.set(mx(y) - 1, y, C.grey3).set(mx(y) + 2, y, C.grey4)
    const p = (g - y) % 4
    a.set(mx(y) + (p < 2 ? p : 3 - p), y, RUSTY[2])
  }
  const tx = mx(g - mh)
  const ends = [x, x + w - 1]
  const patch = roofOf(look, ROOF.tile)
  ends.forEach((ex, s) => {
    line(a, tx + (s ? 2 : -1), g - mh, ex, g - 1, C.grey4)
    const n = tall ? 3 : 2
    for (let k = 1; k <= n; k++) {
      const t = k / (n + 1)
      const px = Math.round(tx + (ex - tx) * t)
      const py = Math.round(g - mh + (mh - 1) * t)
      const ramp = (k + s) % 3 === 0 ? patch : (k + s) % 3 === 1 ? RUSTY : SCRAP
      pod(a, px, py + 2, 2, ramp, k + s)
      if (lit && k === 1) a.set(px, py + 2, C.gold5)
    }
  })
  a.hline(tx - 1, g - mh - 1, 4, patch[1])
  return finish(a)
}

function hatch(a: Art, cx: number, cy: number, r: number, lit: boolean) {
  ball(a, cx, cy, r, [C.grey6, C.grey5, C.grey4, C.grey3])
  for (let k = 0; k < 8; k++) {
    const t = (k / 8) * Math.PI * 2
    a.set(
      Math.round(cx + 0.5 + Math.cos(t) * (r - 0.5)),
      Math.round(cy + 0.5 + Math.sin(t) * (r - 0.5)),
      k % 2 ? C.red3 : C.grey2,
    )
  }
  a.rect(cx, cy, 2, 2, lit ? C.red4 : C.grey2)
}

function lamp(a: Art, x: number, y: number, lit: boolean) {
  a.vline(x, y, 2, C.grey2).set(x, y - 1, lit ? C.red5 : C.red4)
  if (lit) a.set(x - 1, y - 1, C.red3).set(x + 1, y - 1, C.red3)
}

function airlockBarracks(look: Look): Art {
  const { a, w, x, g, h, tall, lit } = ground(look)
  const bh = Math.min(tall ? h : Math.max(7, h - 1), room(look) - 6)
  wall(a, x, g - bh, w, bh, BLACK, false)
  flatRoof(a, x - 1, g - bh - 2, w + 2, 2, roofOf(look, ROOF.dark))
  const r = bh >= 9 ? 3 : 2
  const fl = tall ? Math.floor(bh / 9) : 1
  for (let f = 0; f < fl; f++) {
    const cy = g - 2 - r - f * 9
    for (let i = x + r + 1; i < x + w - r - 1; i += 10) {
      hatch(a, i, cy, r, lit)
      if (i + r + 5 < x + w - 2) a.hline(i + r + 2, cy, 3, lit ? C.red3 : C.grey1)
    }
  }
  for (let i = x + 1; i < x + w; i += Math.max(6, (w - 2) >> 1)) lamp(a, i, g - bh - 4, lit)
  lamp(a, x + w - 2, g - bh - 4, lit)
  a.hline(x, g - 1, w, C.grey1)
  return finish(a)
}

function wardenTower(look: Look): Art {
  const { a, w, x, g, h, lit, flip, cx } = ground(look)
  const tw = Math.max(6, Math.round(w * 0.36) & ~1)
  const th = Math.min(h + 6, room(look) - 8)
  const tx = cx - (tw >> 1) + 1
  a.rect(x + 1, g - 4, w - 2, 4, C.grey3)
    .hline(x + 1, g - 4, w - 2, C.grey4)
    .hline(x + 1, g - 3, w - 2, C.red3)
  wall(a, tx, g - th, tw, th, BLACK, false)
  for (let y = g - th + 4; y < g - 4; y += 6)
    a.hline(tx - 1, y, tw + 2, C.grey5).hline(tx, y + 1, tw, C.grey2)
  hatch(a, cx, g - 4, 2, lit)
  for (let y = g - th + 6; y < g - 8; y += 6) a.hline(cx, y - 2, 2, lit ? C.red4 : C.grey1)
  const cap = roofOf(look, ROOF.dark)
  a.rect(tx - 2, g - th - 3, tw + 4, 3, C.grey2)
    .hline(tx - 2, g - th - 3, tw + 4, cap[1])
    .hline(tx - 2, g - th - 1, tw + 4, cap[3])
  a.rect(cx, g - th - 5, 2, 2, lit ? C.red5 : C.red3)
  const d = flip ? -1 : 1
  for (let k = 1; k <= 4; k++)
    a.set(cx + (d > 0 ? 1 : 0) + d * (k + 1), g - th - 5 + (k >> 1), lit ? C.red4 : C.red2)
  return finish(a)
}

function pocks(a: Art, x: number, y: number, w: number, h: number, seed: number) {
  for (let j = 1; j < h - 1; j += 3)
    for (let i = 1; i < w - 1; i += 3) {
      if ((i * 7 + j * 11 + seed * 5) % 5 !== 0) continue
      const px = x + i + (j % 2)
      if (!a.get(px, y + j) || !a.get(px + 1, y + j)) continue
      a.set(px, y + j, C.grey1)
        .set(px + 1, y + j, C.grey2)
        .set(px, y + j - 1, C.grey8)
    }
}

function shards(a: Art, x: number, g: number, w: number) {
  for (let i = 0; i < w; i += 4)
    a.set(x + i, g - 1, i % 8 ? C.grey5 : C.grey7).set(x + i + 1, g - 1 - (i % 3 === 0 ? 1 : 0), C.grey4)
}

function armouredCan(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, cx } = ground(look)
  const cw = Math.max(8, Math.round(w * 0.6) & ~1)
  const ch = Math.min(tall ? h + 2 : Math.max(8, h), room(look) - 8)
  const x0 = cx - (cw >> 1) + 1
  for (let i = 0; i < cw; i++) {
    const u = i / cw
    a.vline(x0 + i, g - ch, ch, u < 0.18 ? PLATE[0] : u < 0.6 ? PLATE[1] : u < 0.85 ? PLATE[2] : PLATE[3])
  }
  for (let y = g - ch + 4; y < g - 1; y += 5)
    a.hline(x0, y, cw, C.grey4).dots(x0 + 1, y - 1, cw - 1, 3, C.grey8)
  const cap = roofOf(look, PLATE)
  a.hline(x0 + 1, g - ch - 2, cw - 2, cap[1])
    .hline(x0, g - ch - 1, cw, cap[2])
    .set(x0 + 1, g - ch - 2, cap[0])
  pocks(a, x0, g - ch, cw, ch, look.variant)
  a.rect(cx - 1, g - 5, 3, 5, C.grey3).vline(cx - 1, g - 5, 5, C.gold3)
  a.rect(flip ? x0 + cw - 4 : x0 + 2, g - ch + 2, 2, 1, lit ? C.gold5 : C.grey1)
  const ax = flip ? x0 + 2 : x0 + cw - 3
  a.vline(ax, g - ch - 5, 3, C.grey6)
  a.set(ax + (flip ? -1 : 1), g - ch - 6, C.grey6).set(ax + (flip ? -2 : 2), g - ch - 6, C.grey5)
  for (let j = 0; j < 4; j++) a.set(x0 + 2 + j, g - ch + 6 + j, C.grey3)
  shards(a, x, g, w)
  return finish(a)
}

function lyingCan(a: Art, x: number, y: number, w: number, h: number, cap: Ramp, seed: number) {
  for (let j = 0; j < h; j++) {
    const inset = j === 0 || j === h - 1 ? 1 : 0
    const v = j / h
    a.hline(
      x + inset,
      y + j,
      w - inset * 2,
      v < 0.25 ? PLATE[0] : v < 0.6 ? PLATE[1] : v < 0.85 ? PLATE[2] : PLATE[3],
    )
  }
  a.vline(x, y + 1, h - 2, cap[1])
    .vline(x + w - 1, y + 1, h - 2, cap[2])
    .vline(x + 1, y + 1, h - 2, cap[2])
  for (let i = x + 5; i < x + w - 3; i += 5) a.vline(i, y + 1, h - 2, C.grey4)
  pocks(a, x + 1, y, w - 2, h, seed)
}

function sideCans(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const ch = tall ? 7 : Math.max(6, Math.min(8, h - 2))
  const tiers = tall ? Math.max(2, Math.min(5, Math.floor(Math.min(h, room(look) - 4) / ch))) : 1
  const cap = roofOf(look, PLATE)
  for (let t = 0; t < tiers; t++) {
    const inset = t * 3 * (flip ? -1 : 1)
    const cw = w - 2 - t * 2
    lyingCan(
      a,
      x + 1 + Math.max(0, inset) + (inset < 0 ? 0 : 0) + (flip ? t * 1 : 0),
      g - 2 - (t + 1) * ch + 1,
      cw,
      ch,
      cap,
      look.variant + t,
    )
  }
  a.rect(x + (w >> 1) - 1, g - 5, 3, 4, C.grey2).hline(x + (w >> 1) - 1, g - 5, 3, lit ? C.gold4 : C.grey4)
  for (let i = -1; i < w + 1; i++) a.set(x + i, g - 1, (i * 3) % 5 === 0 ? C.grey6 : C.grey4)
  a.set(x - 1, g - 2, C.grey5)
    .set(x + w, g - 2, C.grey6)
    .set(x + w, g - 3, C.grey5)
  return finish(a)
}

function oneSphere(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, flip } = ground(look)
  const r = Math.max(5, Math.min(w >> 1, Math.round((Math.min(h, room(look) - 6) + 6) / 2), tall ? 14 : 12))
  const stem = tall ? Math.max(0, Math.min(h + 4, room(look) - 4) - r * 2 - 3) : 0
  a.rect(cx - 2, g - 2, 6, 2, C.grey4).hline(cx - 3, g - 1, 8, C.grey3)
  if (stem) a.rect(cx, g - 2 - stem, 2, stem, C.grey4).vline(cx + 1, g - 2 - stem, stem, C.grey3)
  const cy = g - 3 - stem - r
  ball(a, cx, cy, r, MATTE)
  const cap = roofOf(look, MATTE)
  a.hline(cx - 1, cy - r, 4, cap[1]).hline(cx, cy - r - 1, 2, cap[0])
  const wx = cx + (flip ? -Math.round(r * 0.4) : Math.round(r * 0.4))
  a.rect(wx, cy, 2, 2, lit ? C.gold5 : C.blue5)
    .set(wx, cy - 1, C.grey2)
    .set(wx + 1, cy - 1, C.grey2)
  return finish(a)
}

function ringedSphere(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, cx } = ground(look)
  const r = Math.max(4, Math.min((w >> 1) - 3, Math.round(Math.min(h + 6, room(look) - 6) / 2), 13))
  const lift = tall ? Math.max(0, Math.min(h + 6, room(look) - 4) - r * 2 - 4) : 0
  const cy = g - 4 - lift - r
  if (lift) a.rect(cx - 2, g - 4 - lift, 6, lift + 1, C.grey4).vline(cx + 3, g - 4 - lift, lift + 1, C.grey3)
  wall(a, x + 1, g - 4, w - 2, 4, [C.grey6, C.grey5, C.grey4, C.grey3], false)
  ball(a, cx, cy, r, MATTE)
  const ring = roofOf(look, ROOF.stone)
  const rw = r + 3
  for (let i = -rw + 1; i <= rw; i++) {
    const front = Math.abs(i) <= r - 1
    const yy = cy + 1 + (Math.abs(i) > rw - 3 ? 0 : 1)
    a.set(cx + i, yy, front ? ring[1] : ring[2])
    if (!front) a.set(cx + i, yy - 1, ring[3])
  }
  const wy = cy - Math.round(r * 0.45)
  a.rect(cx + (flip ? 1 : -1), wy, 2, 2, lit ? C.gold5 : C.blue5)
  return finish(a)
}

function mesh(
  a: Art,
  x: number,
  y: number,
  w: number,
  h: number,
  knot: number,
  inside: (i: number, j: number) => boolean,
) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      if (!inside(i, j)) continue
      const p = (i + j) % 5 === 0
      const q = (i - j + 400) % 5 === 0
      if (p && q) a.set(x + i, y + j, knot)
      else if (p || q) a.set(x + i, y + j, ROPE)
    }
}

function bundle(a: Art, x: number, y: number, k: number, lit: boolean) {
  const c = [C.blue3, C.gold3, C.red3, C.green3][k % 4]
  if (k % 2) a.rect(x, y, 3, 2, c).set(x + 2, y, C.grey9)
  else
    a.set(x, y, c)
      .set(x + 1, y + 1, c)
      .set(x + 2, y + 2, c)
      .set(x + 1, y, c)
      .set(x + 2, y + 1, lit ? C.gold5 : c)
}

function netCube(look: Look): Art {
  const { a, w, x, g, h, lit, tall } = ground(look)
  const nh = Math.min(h + 2, room(look) - 4)
  const knot = roofOf(look, ROOF.straw)[1]
  for (const px of [x, x + w - 1]) a.vline(px, g - nh - 2, nh + 2, C.grey5).set(px, g - nh - 3, C.grey7)
  const top = g - nh - 1
  mesh(a, x + 1, top, w - 2, nh - 1, knot, (i, j) => {
    const u = (i - (w - 3) / 2) / ((w - 2) / 2)
    return j >= Math.round(2 * u * u) && j < nh - 1 - Math.round(1.5 * (1 - u * u))
  })
  a.hline(x + 1, top, w - 2, ROPE)
  const n = Math.max(2, Math.floor((w * nh) / 60)) + (tall ? 2 : 0)
  for (let k = 0; k < n; k++)
    bundle(
      a,
      x + 2 + ((k * 7) % Math.max(1, w - 6)),
      top + 2 + ((k * 5) % Math.max(1, nh - 6)),
      k + look.variant,
      lit && k === 0,
    )
  return finish(a)
}

function netSphere(look: Look): Art {
  const { a, w, x, g, h, lit, cx, tall } = ground(look)
  const r = Math.max(5, Math.min((w >> 1) - 1, Math.round(Math.min(h + 6, room(look) - 6) / 2), 15))
  const cy = g - 4 - r
  const knot = roofOf(look, ROOF.straw)[1]
  mesh(a, cx - r + 1, cy - r + 1, r * 2, r * 2, knot, (i, j) => Math.hypot(i - r + 0.5, j - r + 0.5) < r)
  for (let k = 0; k < 24; k++) {
    const t = (k / 24) * Math.PI * 2
    a.set(
      Math.round(cx + 0.5 + Math.cos(t) * (r - 0.5)),
      Math.round(cy + 0.5 + Math.sin(t) * (r - 0.5)),
      ROPE,
    )
  }
  for (const s of [-1, 1]) {
    const sx = s < 0 ? x : x + w - 1
    line(a, cx + (s > 0 ? 1 : 0) + s * Math.round(r * 0.7), cy + Math.round(r * 0.7), sx, g - 1, C.tan2)
    a.vline(sx, g - 2, 2, C.tan1)
  }
  const n = tall ? 4 : 2
  for (let k = 0; k < n; k++)
    bundle(
      a,
      cx - 3 + ((k * 5) % 6),
      cy - r + 3 + k * Math.max(2, Math.floor((r * 2 - 6) / n)),
      k + look.variant,
      lit && k === 0,
    )
  return finish(a)
}

function cabin(a: Art, x: number, base: number, cw: number, roof: Ramp, lit: boolean) {
  wall(a, x, base - 4, cw, 4, CHALET, false)
  const half = cw >> 1
  gable(a, x + half - 1, base - 4 - Math.ceil(half / 2) - 1, half, roof, null, 2, true)
  a.rect(x + 1, base - 3, 2, 2, lit ? C.gold5 : C.blue3)
}

function rock(a: Art, x: number, g: number, w: number, rh: number, peak: number) {
  for (let i = 0; i < w; i++) {
    const d = Math.abs(i - peak) / Math.max(peak, w - 1 - peak, 1)
    const hh = Math.max(1, Math.round(rh * (1 - d * 0.8)))
    for (let j = 0; j < hh; j++)
      a.set(
        x + i,
        g - 1 - j,
        j === hh - 1
          ? i < peak
            ? ROCK[0]
            : C.grey6
          : (i + j) % 5 === 0
            ? ROCK[3]
            : i < peak
              ? ROCK[1]
              : ROCK[2],
      )
  }
}

function cableStack(look: Look): Art {
  const { a, w, x, g, h, lit, cx } = ground(look)
  const rh = Math.max(3, Math.round(h * 0.3))
  rock(a, x, g, w, rh, w >> 1)
  const top = g - Math.min(h + 14, room(look))
  a.rect(cx, top, 2, g - rh - top, C.grey8).vline(cx + 1, top, g - rh - top, C.grey6)
  const roof = roofOf(look, ROOF.wood)
  const cw = Math.max(6, Math.min(8, (w >> 1) - 1))
  let base = g - rh + 1
  let k = 0
  while (base - 8 > top + 2) {
    const s = k % 2 ? 1 : -1
    cabin(a, s < 0 ? cx - cw : cx + 2, base, cw, roof, lit)
    a.hline(s < 0 ? cx - 1 : cx + 2, base - 1, 1, C.grey4)
    base -= 6
    k++
    if (k >= 2 && base - 8 < top + 6) break
  }
  a.rect(cx - 1, top + 1, 4, 3, C.grey5).hline(cx - 1, top + 1, 4, C.red3)
  return finish(a)
}

function slopeTown(look: Look): Art {
  const { a, w, x, g, h, lit, flip, tall } = ground(look)
  const rh = Math.max(5, Math.min(tall ? h - 4 : h, room(look) - 12))
  const peak = flip ? 1 : w - 2
  rock(a, x, g, w, rh, peak)
  const roof = roofOf(look, ROOF.wood)
  const cw = 6
  const n = Math.max(1, Math.floor((w - 4) / 8))
  for (let k = 0; k < n; k++) {
    const i = flip ? w - 3 - cw - k * 8 : 1 + k * 8
    const mid = i + 3
    const surface = topOf(a, x + mid, 0, g)
    cabin(a, x + i, surface + 1, cw, roof, lit)
  }
  const px = x + peak
  const py = topOf(a, px, 0, g)
  a.rect(px - 1, py - 3, 3, 3, C.grey4).hline(px - 1, py - 3, 3, C.grey6)
  const reach = Math.min(10, room(look) - (g - py) - 2)
  line(a, px, py - 4, px + (flip ? -3 : 3), py - 4 - reach, C.grey8)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  ring_citizens: (look) => pick(look, [ringArc, ringModule])(look),
  tether_slums: (look) => pick(look, [cablePods, gantryPods])(look),
  station_wardens: (look) => pick(look, [airlockBarracks, wardenTower])(look),
  kessler_age: (look) => pick(look, [armouredCan, sideCans])(look),
  void_monks: (look) => pick(look, [oneSphere, ringedSphere])(look),
  free_fallers: (look) => pick(look, [netCube, netSphere])(look),
  elevator_towns: (look) => pick(look, [cableStack, slopeTown])(look),
}
