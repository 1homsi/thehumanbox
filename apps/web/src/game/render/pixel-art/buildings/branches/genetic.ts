import { Art, C, ROOF, finish, gable, rows, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { ground, pick, shell, topOf } from './atomic.ts'

const IVORY: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const GILT: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const FLESH: Ramp = [C.red5, C.red4, C.red3, C.red2]
const MAUVE: Ramp = [C.plum5, C.plum4, C.plum3, C.plum2]
const SALLOW: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const MOLD: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const ROT: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const DECAY: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const BLOSSOM: Ramp = [C.grey9, C.plum5, C.plum4, C.plum3]
const CANOPY: Ramp = [C.green5, C.green4, C.green3, C.green2]
const BARK: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const PLASTER: Ramp = [C.tan5, C.tan4, C.tan4, C.tan3]
const JADE: Ramp = [C.blue5, C.blue4, C.blue3, C.blue2]
const CREAM: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const VEIL: Ramp = [C.red4, C.red3, C.red2, C.red1]
const RANKS = [C.grey4, C.tan2, C.red3, C.blue3, C.gold4]
const FEATHERS = [C.red4, C.gold4, C.blue4, C.plum4, C.green4]

const HELIX = rows('helix', 'y.Y', '.y.', 'Y.y', '.Y.')
const HEX = rows('hex', '..ooo..', '.obbbo.', 'obbdbbo', 'obddbbo', '.obbbo.', '..ooo..')
const HORN = [
  [0, 0],
  [0, -1],
  [0, -2],
  [1, -3],
  [1, -4],
  [2, -5],
  [3, -5],
  [4, -4],
]

function egg(a: Art, cx: number, top: number, hw: number, hh: number, r: Ramp, point = 0.3, end = 1) {
  for (let j = 0; j < hh; j++) {
    const t = -1 + ((j + 0.5) / hh) * (1 + end)
    const k = t < 0 ? 1 + point * t : 1
    const half = Math.max(1, Math.round(hw * Math.sqrt(Math.max(0, 1 - t * t)) * k))
    for (let i = -half + 1; i <= half; i++) {
      const u = (i + half - 0.5) / (half * 2)
      a.set(cx + i, top + j, u < 0.22 ? r[0] : u < 0.62 ? r[1] : u < 0.85 ? r[2] : r[3])
    }
  }
}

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

function capsule(a: Art, x: number, y: number, w: number, h: number, r: Ramp) {
  for (let j = 0; j < h; j++) {
    const inset = j === 0 || j === h - 1 ? 2 : j === 1 || j === h - 2 ? 1 : 0
    for (let i = inset; i < w - inset; i++)
      a.set(x + i, y + j, j === 0 ? r[0] : j >= h - 2 ? r[2] : i >= w - inset - 2 ? r[2] : r[1])
  }
}

const room = (look: Look) => look.fh * 8 + 21

function plinth(a: Art, x: number, g: number, w: number) {
  a.rect(x, g - 2, w, 2, C.grey8).hline(x, g - 2, w, C.grey9)
  a.set(x, g - 1, C.gold4).set(x + w - 1, g - 1, C.gold4)
}

function perfectPods(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit } = ground(look)
  const crown = roofOf(look, GILT)
  plinth(a, x, g, w)
  const base = g - 2
  const hw = Math.max(4, Math.round(w * 0.18))
  const ph = Math.min(h + 5, room(look) - 4)
  const sr = Math.max(2, Math.round(hw * 0.6))
  const step = sr * 2 + 2
  const n = tall ? Math.max(1, Math.floor((ph - 2) / step)) : 1
  const D = hw + sr + 2
  for (const s of [-1, 1]) {
    const ox = s < 0 ? cx - D : cx + D
    a.hline(Math.min(cx, ox), base - sr - 1, D + 1, C.grey7)
    for (let k = 0; k < n; k++) {
      const top = base - (k + 1) * step + 2
      egg(a, ox, top, sr, sr * 2, IVORY, 0, 1)
      a.hline(ox, top + sr - 1, 2, lit ? C.gold5 : C.blue3)
      if (k > 0) a.rect(ox, top + sr * 2, 2, 2, C.grey7)
    }
  }
  egg(a, cx, base - ph, hw, ph, IVORY, 0.3, 0.8)
  a.hline(cx - 1, base - ph - 1, 4, crown[1]).hline(cx, base - ph - 2, 2, crown[0])
  a.set(cx - 1, base - ph, crown[2]).set(cx + 2, base - ph, crown[2])
  if (ph >= 12) a.stamp(HELIX, cx - 1, base - ph + 3, { y: C.gold4, Y: C.gold3 })
  a.rect(cx, base - 4, 2, 4, lit ? C.gold5 : C.grey6).hline(cx, base - 5, 2, C.gold4)
  return finish(a)
}

function perfectGate(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit } = ground(look)
  const crown = roofOf(look, GILT)
  plinth(a, x, g, w)
  const base = g - 2
  const tw = Math.max(4, Math.round(w * 0.24) & ~1)
  const th = Math.min(h + 4, room(look) - tw / 2 - 2)
  const tx = cx - (tw >> 1) + 1
  wall(a, tx, base - th, tw, th, IVORY, false)
  shell(a, cx, base - th, tw >> 1, (tw >> 1) + 1, IVORY)
  a.hline(cx, base - th - (tw >> 1) - 1, 2, crown[1]).hline(tx, base - th, tw, crown[2])
  const pw = Math.max(4, ((w - tw) >> 1) - 1)
  const arms = tall ? Math.max(1, Math.floor((th - 4) / 9)) : 1
  for (let k = 0; k < arms; k++) {
    const y = base - th + 2 + k * 9
    for (const s of [-1, 1]) {
      const px = s < 0 ? tx - pw - 1 : tx + tw + 1
      a.hline(s < 0 ? px + pw : tx + tw, y + 2, 1, C.grey7)
      capsule(a, px, y, pw, 5, IVORY)
      a.hline(px + 2, y + 2, pw - 4, lit ? C.gold5 : C.blue3)
      const lx = s < 0 ? px + 1 : px + pw - 2
      if (k === arms - 1) a.vline(lx, y + 5, base - y - 5, C.grey7)
    }
  }
  a.rect(cx, base - 4, 2, 4, lit ? C.gold5 : C.grey6)
  if (th >= 10)
    a.set(cx, base - 7, C.gold4)
      .set(cx + 1, base - 7, C.gold3)
      .hline(cx - 1, base - 6, 4, C.gold3)
  return finish(a)
}

function seam(a: Art, x: number, y0: number, y1: number) {
  for (let y = y0; y < y1; y += 2) if (a.get(x, y)) a.set(x, y, C.tan0).set(x - 1, y, C.grey8)
}

function lumpShack(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, flip } = ground(look)
  const s = flip ? -1 : 1
  const hw = Math.max(3, Math.round(w * 0.26))
  const lumps: [number, number, number, Ramp][] = [
    [cx - s * Math.round(w * 0.22), hw, h, SALLOW],
    [cx + s * Math.round(w * 0.2), hw - 1, Math.max(5, h - 3), MAUVE],
    [cx, hw + 1, h + 3, FLESH],
  ]
  for (const [lx, r, lh] of lumps)
    if (tall) shell(a, lx, g - lh + 6, Math.max(2, r - 2), Math.min(8, lh), MAUVE)
  for (const [lx, r, lh, ramp] of lumps) shell(a, lx, g, r, Math.min(lh, room(look) - 6), ramp)
  for (const [lx, r] of lumps.slice(0, 2)) seam(a, lx + (lx < cx ? r : -r + 1), g - h, g - 1)
  const top = topOf(a, cx, 0, g)
  const patch = roofOf(look, ROOF.hide)
  a.hline(cx - 2, top, 5, patch[1])
    .hline(cx - 1, top + 1, 4, patch[2])
    .set(cx + 2, top, patch[0])
  for (let j = 3; j < Math.min(h, 10); j += 3) a.set(cx - 2 + (j & 1), top + j, C.red2)
  const dx = cx - s * 2
  a.rect(dx, g - 4, 2, 4, C.tan0).set(dx + (s > 0 ? 2 : -1), g - 3, C.tan0)
  const wx = cx + s * Math.round(w * 0.2)
  a.rect(wx, g - Math.max(4, h - 3), 2, 1, lit ? C.gold5 : C.grey2).set(
    wx,
    g - h + 2,
    lit ? C.gold4 : C.grey2,
  )
  return finish(a)
}

function patchShack(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, cx } = ground(look)
  const bw = w - 2
  const bx = x + 1
  const bh = tall ? h : Math.max(6, h - 1)
  const tones = [SALLOW, MAUVE, FLESH]
  for (let j = 0; j < bh; j += 3)
    for (let i = 0; i < bw; i += 4) {
      const t = tones[(i * 7 + j * 5 + look.variant) % 3]
      const pw = Math.min(4, bw - i)
      const ph = Math.min(3, bh - j)
      a.rect(bx + i, g - bh + j, pw, ph, t[1]).hline(bx + i, g - bh + j, pw, t[0])
      a.vline(bx + i + pw - 1, g - bh + j, ph, t[2])
      if ((i + j) % 8 === 0) a.set(bx + i, g - bh + j + 1, C.grey8)
    }
  const rf = roofOf(look, ROOF.hide)
  for (let i = -1; i <= bw; i++) {
    const k = flip ? bw - i : i + 1
    const y = g - bh - 1 - Math.min(5, Math.round(k * 0.25))
    a.set(bx + i, y, rf[0]).set(bx + i, y + 1, rf[2])
    for (let yy = y + 2; yy < g - bh; yy++) a.set(bx + i, yy, C.plum2)
  }
  const sx = flip ? bx + 3 : bx + bw - 4
  const sy = topOf(a, sx, 0, g)
  a.vline(sx, sy - 4, 4, C.red3).vline(sx + 1, sy - 3, 3, C.red2)
  ball(a, sx, sy - 6, 2, FLESH)
  a.rect(cx - 1, g - 5, 3, 5, C.tan0).set(cx + 1, g - 5, 0)
  for (let y = g - bh + 2; y < g - 6; y += 6)
    a.rect(flip ? bx + bw - 4 : bx + 2, y, 2, 2, lit ? C.gold5 : C.grey2)
  return finish(a)
}

function spores(a: Art, x: number, y: number, n: number) {
  for (let k = 0; k < n; k++) a.set(x + ((k * 3) % 5) - 2, y - k * 2, k % 2 ? C.grey8 : C.grey7)
}

function blightHouse(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const bh = tall ? h - 2 : Math.max(6, h - 2)
  const bw = w - 2
  const bx = x + 1
  wall(a, bx, g - bh, bw, bh, DECAY, false)
  const half = bw >> 1
  if (half > look.fh * 4 + 6) slabRoof(a, bx - 1, g - bh - 4, bw + 2, 4, roofOf(look, ROOF.dark), 2)
  else
    gable(
      a,
      bx + half - 1,
      g - bh - Math.ceil(half / 2) - 1,
      half,
      roofOf(look, ROOF.dark),
      DECAY,
      2,
      true,
      1,
    )
  for (let y = g - bh + 2; y < g - 4; y += 5)
    for (let i = bx + 2; i < bx + bw - 3; i += 5) {
      a.rect(i, y, 2, 2, C.grey1)
      if (lit && i === bx + 2) a.set(i, y, C.gold2)
    }
  a.rect(bx + half - 1, g - 4, 2, 4, C.grey1).hline(bx + half - 2, g - 3, 4, C.tan1)
  const side = flip ? bx + bw - 1 : bx
  const dir = flip ? -1 : 1
  const r = Math.max(2, Math.round(w * 0.12))
  let y = g - r
  let k = 0
  while (y > g - bh - Math.min(half / 2, 4) - 1) {
    const gx = side + dir * ((k * 3) % 7)
    ball(a, gx, y - r, r + (k % 2), k % 2 ? ROT : MOLD)
    a.hline(gx - r + 1, y - r + 1, r * 2, C.grey4)
    y -= r + 2
    k++
  }
  const ex = side + dir * Math.round(bw * 0.5)
  ball(a, ex, topOf(a, ex, 0, g) - 1, Math.max(2, r - 1), MOLD)
  spores(a, side + dir * 2, topOf(a, side + dir * 2, 0, g) - 2, 3)
  return finish(a)
}

function blightMound(look: Look): Art {
  const { a, w, g, h, cx, tall, flip } = ground(look)
  const hw = w >> 1
  const lumps: [number, number, number][] = [
    [-Math.round(hw * 0.55), g - 2, Math.max(3, Math.round(hw * 0.45))],
    [Math.round(hw * 0.55), g - 2, Math.max(3, Math.round(hw * 0.5))],
    [0, g - Math.round(h * 0.45), Math.max(4, Math.round(hw * 0.6))],
  ]
  if (tall) lumps.push([flip ? 2 : -2, g - h, Math.max(4, Math.round(hw * 0.45))])
  lumps.forEach(([dx, cy, big], k) => {
    const r = Math.min(big, look.fh * 4 + 5)
    ball(a, cx + dx, Math.max(cy - r, g - room(look) + r + 2), r, k % 2 ? ROT : MOLD)
  })
  for (let y = g - 3; y > topOf(a, cx, 0, g) + 2; y -= 4)
    a.hline(cx - 3, y, 2, C.grey4).hline(cx + 2, y - 1, 2, C.grey4)
  a.rect(cx, g - 4, 2, 4, C.grey1)
  const px = flip ? cx + hw + 1 : cx - hw - 1
  const ph = Math.min(h + 4, room(look) - 4)
  const flag = roofOf(look, ROOF.tile)
  a.vline(px, g - ph, ph, C.tan1)
  a.rect(flip ? px + 1 : px - 3, g - ph, 3, 2, flag[1]).hline(flip ? px + 1 : px - 3, g - ph + 2, 2, flag[2])
  spores(a, cx + 1, topOf(a, cx + 1, 0, g) - 2, 2)
  return finish(a)
}

function fruit(a: Art, x: number, y: number, k: number, lit: boolean) {
  a.set(x, y, k % 2 ? C.red4 : lit ? C.gold5 : C.gold4)
}

function canopyCabin(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, flip } = ground(look)
  const decks = tall ? 2 : 1
  const gap = tall ? Math.min(14, Math.floor((room(look) - 12) / 2)) : 0
  const th = Math.max(3, Math.min(h - 2, room(look) - 12 - gap))
  a.rect(cx, g - th - gap, 2, th + gap, BARK[1]).vline(cx + 1, g - th - gap, th + gap, BARK[2])
  a.hline(cx - 1, g - 1, 4, BARK[2])
  for (let y = g - 3; y > g - th; y -= 2) a.set(cx - 1, y, C.tan3)
  for (let d = 0; d < decks; d++) {
    const py = g - th - d * gap
    const hw = (w >> 1) + 1 - d * 2
    egg(a, cx, py - 9, hw, 11, CANOPY, 0, 0.6)
    for (let i = -hw + 2; i < hw; i += 3) {
      a.set(cx + i, py - 7 + ((i + 9) % 3), C.plum5)
      fruit(a, cx + i + 1, py - 1, i + d, lit)
    }
    const cw = Math.min(10, Math.max(6, Math.round(w * 0.42)))
    const cxL = cx - (cw >> 1) + (flip ? 2 : -1)
    a.hline(cx - (w >> 2), py, (w >> 1) + 2, C.tan1)
    wall(a, cxL, py - 4, cw, 4, [C.tan4, C.tan3, C.tan2, C.tan1], false)
    const half = cw >> 1
    gable(a, cxL + half - 1, py - 4 - Math.ceil(half / 2) - 1, half, roofOf(look, ROOF.wood), null, 2, true)
    a.rect(cxL + 1, py - 3, 2, 2, lit ? C.gold5 : C.tan0)
  }
  return finish(a)
}

function trunkHouse(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, flip } = ground(look)
  const tw = Math.max(6, Math.round(w * 0.5) & ~1)
  const cr = Math.max(4, Math.min(Math.round(w * 0.3), look.fh * 4 + 5))
  const th = Math.max(5, Math.min(h, room(look) - cr * 2 + 1))
  const tx = cx - (tw >> 1) + 1
  for (let j = 0; j < th; j++) {
    const flare = j >= th - 2 ? (th - 1 - j === 0 ? 2 : 1) : 0
    for (let i = -flare; i < tw + flare; i++) {
      const u = i / tw
      a.set(tx + i, g - th + j, u < 0.2 ? BARK[0] : u < 0.65 ? BARK[1] : u < 0.85 ? BARK[2] : BARK[3])
    }
  }
  for (let i = 2; i < tw - 1; i += 3) a.vline(tx + i, g - th + 1 + (i % 2), th - 3, C.tan1)
  const ctop = g - th - cr * 2 + 3
  const sides = [-1, 1].map((s) => cx + s * Math.round(cr * 0.9))
  for (const sx of sides) ball(a, sx, ctop + cr, cr - 1, BLOSSOM)
  ball(a, cx, ctop + cr - 2, cr, BLOSSOM)
  for (let i = -cr; i <= cr; i += 3) fruit(a, cx + i, ctop + cr * 2 - 1 + ((i + 30) % 2), i, lit)
  a.rect(cx, g - 5, 2, 5, C.tan0).set(cx, g - 5, C.tan1)
  const hood = roofOf(look, ROOF.straw)
  a.hline(cx - 1, g - 6, 4, hood[1])
    .hline(cx - 2, g - 6, 1, hood[0])
    .set(cx + 3, g - 6, hood[2])
  const wx = flip ? tx + tw - 3 : tx + 1
  for (let y = g - th + 2; y < g - 8; y += 6) a.rect(wx, y, 2, 2, lit ? C.gold5 : C.tan0)
  if (tall) a.hline(tx - 2, g - (th >> 1), tw + 4, C.tan4).dots(tx - 2, g - (th >> 1) - 1, tw + 4, 2, C.tan3)
  return finish(a)
}

function horn(a: Art, x: number, y: number, dir: number) {
  HORN.forEach(([dx, dy], k) => {
    a.set(x + dir * dx, y + dy, k < 4 ? C.tan5 : C.tan4)
    if (k < 3) a.set(x + dir * (dx - 1), y + dy, C.tan3)
  })
}

function fan(a: Art, cx: number, base: number, n: number) {
  for (let k = -n; k <= n; k++) {
    const len = 2 + n - Math.abs(k)
    const c = FEATHERS[(k + n) % FEATHERS.length]
    a.vline(cx + k, base - len, len, c).set(cx + k, base - len, C.grey9)
  }
}

function hornVilla(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const bh = Math.min(tall ? h - 4 : Math.max(6, h - 3), room(look) - 12)
  wall(a, x, g - bh, w, bh, PLASTER, false)
  for (let i = x + 1; i < x + w - 1; i += 4) a.vline(i, g - Math.min(bh, 6), Math.min(bh, 6), C.grey9)
  for (let y = g - bh + 2; y < g - 7; y += 6)
    for (let i = x + 3; i < x + w - 3; i += 5) a.rect(i, y, 2, 3, lit ? C.gold5 : C.plum2)
  const rf = roofOf(look, ROOF.tile)
  slabRoof(a, x - 1, g - bh - 3, w + 2, 3, rf, 1, false)
  for (let i = x; i < x + w; i += 2) a.set(i, g - bh - 2, rf[2])
  horn(a, x, g - bh - 4, -1)
  horn(a, x + w - 1, g - bh - 4, 1)
  fan(a, cx, g - bh - 3, w >= 20 ? 3 : 2)
  a.rect(cx, g - 4, 2, 4, C.gold3).set(cx, g - 3, C.gold5)
  return finish(a)
}

function scaleDome(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const hw = (w >> 1) - 1
  const dh = Math.min(hw + 1, 9)
  const bh = Math.max(4, Math.min(tall ? h - dh + 2 : Math.round(h * 0.5), room(look) - dh - 7))
  wall(a, x + 2, g - bh, w - 4, bh, CREAM, false)
  for (let y = g - bh + 2; y < g - 4; y += 5)
    for (let i = x + 4; i < x + w - 5; i += 5) a.rect(i, y, 1, 3, lit ? C.gold5 : C.tan1)
  const rf = roofOf(look, JADE)
  shell(a, cx, g - bh, hw, dh, rf)
  for (let j = 1; j < dh; j += 2)
    for (let i = -hw + ((j >> 1) % 2) * 2; i <= hw; i += 4)
      if (a.get(cx + i, g - bh - dh + j - 1)) a.set(cx + i, g - bh - dh + j, rf[3])
  fan(a, cx, g - bh - dh - 1, 2)
  for (const s of [-1, 1]) {
    const hx = s < 0 ? cx - 3 : cx + 4
    for (let j = 0; j < 5; j++) a.set(hx + s * (j >> 1) * -1, g - 1 - j, j < 3 ? C.tan5 : C.tan4)
  }
  a.rect(cx, g - 4, 2, 4, C.plum1)
  return finish(a)
}

function eggChapel(look: Look): Art {
  const { a, w, g, h, cx, tall, lit } = ground(look)
  const hw = Math.max(5, Math.round(w * 0.36))
  const eh = Math.min(h + 8, room(look) - 3)
  const top = g - eh
  egg(a, cx, top, hw, eh, CREAM, 0.35, 0.75)
  for (let y = top + 3; y < g; y++) {
    let l = -hw - 2
    while (l < hw && !a.get(cx + l, y)) l++
    let r = hw + 2
    while (r > -hw && !a.get(cx + r, y)) r--
    const fold = y > top + 3 + ((eh - 3) >> 1) ? 2 : 1
    for (let k = 0; k < fold; k++)
      a.set(cx + l + k, y, k ? VEIL[1] : VEIL[0]).set(cx + r - k, y, k ? VEIL[2] : VEIL[3])
  }
  a.hline(cx - 2, top + 3, 6, VEIL[1])
  const cap = roofOf(look, VEIL)
  a.hline(cx, top - 1, 2, cap[1])
    .set(cx, top - 2, cap[0])
    .hline(cx - 1, top, 4, cap[2])
  a.rect(cx, g - 6, 2, 6, VEIL[2]).set(cx, g - 7, VEIL[1])
  if (tall) for (let y = top + 8; y < g - 9; y += 6) a.rect(cx, y, 2, 2, lit ? C.gold5 : C.red3)
  else a.set(cx, top + 5, lit ? C.gold5 : C.red3)
  return finish(a)
}

function nestChapel(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, x } = ground(look)
  const ch = tall ? Math.min(h - 8, room(look) - 20) : 0
  if (ch > 0) {
    wall(a, cx - 3, g - ch, 8, ch, CREAM, false)
    for (let y = g - ch + 2; y < g - 3; y += 5) a.rect(cx, y, 2, 2, lit ? C.gold5 : C.red3)
  }
  const base = g - ch
  const hw = Math.max(4, Math.round(w * 0.28))
  const eh = Math.min(hw * 2 + 3, room(look) - ch - 2)
  egg(a, cx, base - eh - 1, hw, eh, CREAM, 0.3, 0.9)
  const nw = hw + 3
  const nh = Math.max(3, Math.round(eh * 0.38))
  for (let j = 0; j < nh; j++) {
    const half = Math.round(nw - (j * j * 2) / (nh * 2))
    for (let i = -half + 1; i <= half; i++)
      a.set(cx + i, base - nh + j, (i + 40) % 3 === 0 ? VEIL[3] : j === 0 ? VEIL[0] : VEIL[1])
  }
  if (!tall && w >= 20)
    for (const s of [-1, 1]) {
      const ox = s < 0 ? x + 2 : x + w - 3
      egg(a, ox, g - 7, 2, 7, CREAM, 0.3, 0.9)
      a.hline(ox - 2, g - 1, 6, VEIL[2])
    }
  const cap = roofOf(look, VEIL)
  a.set(cx, base - eh - 2, cap[0])
    .set(cx + 1, base - eh - 2, cap[1])
    .hline(cx, base - eh - 1, 2, cap[2])
  const ry = base - eh + Math.round(eh * 0.3)
  a.rect(cx, ry, 2, 2, lit ? C.gold5 : C.red3)
    .set(cx - 1, ry, C.red2)
    .set(cx + 2, ry + 1, C.red2)
  if (!tall) a.rect(cx, g - 3, 2, 3, C.red1)
  return finish(a)
}

function cell(a: Art, x: number, y: number, fill: number, hole: boolean, lit: boolean) {
  const core = lit && fill === RANKS[4] ? C.gold5 : fill === RANKS[0] ? C.grey3 : C.grey9
  a.stamp(HEX, x, y, {
    o: hole ? C.grey3 : C.gold2,
    b: hole ? C.grey2 : fill,
    d: hole ? C.grey1 : core,
  })
}

function combRows(
  a: Art,
  look: Look,
  cx: number,
  g: number,
  nr: number,
  width: (r: number) => number,
  lean: (r: number) => number,
  lit: boolean,
) {
  let top = g
  for (let r = 0; r < nr; r++) {
    const n = width(r)
    const rx = cx - ((n * 6 + 1) >> 1) + 1 + lean(r)
    const y = g - 6 - r * 4
    const rank = RANKS[Math.min(RANKS.length - 1, Math.floor((r * RANKS.length) / nr))]
    for (let k = 0; k < n; k++)
      cell(a, rx + k * 6, y, rank, r > 0 && r < nr - 1 && (k * 5 + r * 3 + look.variant) % 7 === 0, lit)
    top = y
  }
  return top
}

function hexComb(look: Look): Art {
  const { a, w, x, g, h, lit, flip, cx } = ground(look)
  const nr = Math.max(2, Math.floor((Math.min(h + 3, room(look) - 4) - 2) / 4))
  const base = Math.max(2, Math.floor((w + 1) / 6))
  const width = (r: number) =>
    r === nr - 1 ? 1 + ((base + r) % 2) : Math.max(1 + ((base + r) % 2), base - r)
  const top = combRows(a, look, cx, g, nr, width, () => 0, lit)
  const crown = roofOf(look, GILT)
  a.rect(cx, top - 2, 2, 2, crown[1]).set(cx, top - 2, crown[0])
  a.rect(cx, g - 4, 2, 4, C.grey1)
  const cr = flip ? x + 1 : x + w - 2
  for (let j = 0; j < 4; j++) a.set(cr + (j & 1) * (flip ? 1 : -1), g - 3 - j * 2, C.grey1)
  return finish(a)
}

function hiveSpire(look: Look): Art {
  const { a, w, g, h, cx, lit, flip, tall } = ground(look)
  const cols = w >= 20 ? 2 : 1
  const nr = Math.max(3, Math.floor((Math.min(h + 8, room(look) - 4) - 2) / 4))
  const dir = flip ? -1 : 1
  const lean = (r: number) => Math.floor(r / (tall ? 5 : 2)) * dir
  const width = (r: number) => (r === nr - 1 ? 1 : cols + (r % 2))
  const top = combRows(a, look, cx, g, nr, width, lean, lit)
  const crown = roofOf(look, GILT)
  const lx = cx + lean(nr - 1)
  a.hline(lx, top - 1, 2, crown[2])
    .set(lx - 1, top - 2, crown[1])
    .set(lx + 2, top - 2, crown[0])
  if (w >= 14) cell(a, cx - dir * (cols * 3 + 8) - 3, g - 6, RANKS[0], true, lit)
  a.rect(cx, g - 4, 2, 4, C.grey1)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  the_perfected: (look) => pick(look, [perfectPods, perfectGate])(look),
  unlicensed: (look) => pick(look, [lumpShack, patchShack])(look),
  blight: (look) => pick(look, [blightHouse, blightMound])(look),
  orchard_age: (look) => pick(look, [canopyCabin, trunkHouse])(look),
  chimera_courts: (look) => pick(look, [hornVilla, scaleDome])(look),
  womb_church: (look) => pick(look, [eggChapel, nestChapel])(look),
  caste_hives: (look) => pick(look, [hexComb, hiveSpire])(look),
}
