import { Art, C, finish } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { spread } from '../house-forms.ts'
import { ground, pick, shell, topOf } from './atomic.ts'
import { cone } from './lunar.ts'
import type { EraHome } from '../home-by-era.ts'

const HALL: Ramp = [C.blue5, C.blue4, C.blue3, C.blue2]
const PANE: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const CANOPY: Ramp = [C.green4, C.green3, C.green2, C.green1]
const SOIL: Ramp = [C.grey3, C.grey2, C.grey1, C.blue0]
const PINE: Ramp = [C.green1, C.green0, C.blue0, C.grey0]
const THRONE: Ramp = [C.blue2, C.blue1, C.blue0, C.plum0]
const SLUM: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const PALE: Ramp = [C.grey9, C.blue5, C.grey8, C.grey7]
const HORN: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const DEAD: Ramp = [C.grey3, C.blue1, C.blue0, C.grey1]
const CHALK: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]

const room = (look: Look) => look.fh * 8 + 22
const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v))

export function orb(a: Art, cx: number, cy: number, r: number, ramp: Ramp) {
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r; i++) {
      if (i * i + j * j > r * r + r * 0.6) continue
      const hx = i + r * 0.4
      const hy = j + r * 0.4
      let c = ramp[1]
      if (hx * hx + hy * hy <= r * r * 0.12) c = ramp[0]
      else if (i + j > r * 0.95) c = ramp[3]
      else if (i + j > r * 0.25) c = ramp[2]
      a.set(cx + i, cy + j, c)
    }
}

function starTree(a: Art, tx: number, base: number, trunk: number, r: number, lit: boolean) {
  a.vline(tx, base - trunk, trunk, C.tan2).vline(tx + 1, base - trunk, trunk, C.tan1)
  const cy = base - trunk - r
  orb(a, tx, cy, r, CANOPY)
  const spots = [
    [-r + 1, 0],
    [r - 1, -1],
    [0, -r + 1],
    [-1, 1],
    [1, r - 2],
    [-r + 2, -r + 2],
  ]
  spots.forEach(([i, j], k) => a.set(tx + i, cy + j, k % 2 || lit ? C.gold5 : C.grey9))
}

function gardenHall(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const bh = tall ? Math.min(h, R - 12) : Math.max(6, h - 1)
  const top = g - bh
  a.rect(x, top, w, bh, HALL[1])
    .vline(x, top, bh, HALL[0])
    .rect(x + w - 2, top, 2, bh, HALL[2])
    .hline(x, g - 1, w, HALL[3])
    .hline(x - 1, top, w + 2, tone[0])
    .hline(x, top + 1, w, tone[1])
  const glass = lit ? C.gold5 : C.grey9
  const n = Math.max(2, Math.floor((w - 2) / 5))
  for (let y = top + 3; y < g - 3; y += 6)
    for (const wx of spread(x + 1, w - 2, n, 2)) {
      if (y + 6 >= g - 3 && Math.abs(wx - cx) < 3) continue
      const wh = Math.min(4, g - 2 - y)
      a.rect(wx, y + 1, 2, wh - 1, lit ? C.gold4 : C.blue5).hline(wx, y + 1, 2, glass)
      a.set(wx, y, HALL[0])
    }
  a.rect(cx, g - 4, 2, 4, C.blue1).set(cx, g - 4, HALL[0])
  const trunk = 3
  const r = clamp(Math.floor((R - bh - trunk - 1) / 2), 2, tall ? 6 : w >= 20 ? 5 : 3)
  const trees = w >= 30 ? [x + (w >> 2), x + w - (w >> 2) - 1] : [cx]
  for (const t of trees) starTree(a, t, top, trunk, r, lit)
  return finish(a)
}

function gardenDome(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const hw = w >> 1
  const dh = Math.min(hw, R - 8, tall ? 12 : Math.max(7, h))
  let base = g
  if (tall) {
    const th = Math.min(h - dh + 4, R - dh - 8)
    const tx = x + 3
    const tw = w - 6
    base = g - th
    a.rect(tx, base, tw, th, HALL[1])
      .vline(tx, base, th, HALL[0])
      .rect(tx + tw - 2, base, 2, th, HALL[2])
    for (let y = base + 3; y < g - 5; y += 5)
      for (const wx of spread(tx, tw, Math.max(2, Math.floor(tw / 5)), 2))
        a.rect(wx, y, 2, 3, lit ? C.gold4 : C.blue5).set(wx, y, lit ? C.gold5 : C.grey9)
    a.rect(cx, g - 4, 2, 4, C.blue1)
  }
  shell(a, cx, base, hw, dh, PANE)
  for (const rib of [-hw + Math.round(hw * 0.45), Math.round(hw * 0.45)])
    for (let y = base - dh; y < base; y++) if (a.get(cx + rib, y)) a.set(cx + rib, y, C.blue3)
  const ring = base - (dh >> 1)
  for (let i = x - 1; i <= x + w; i++) if (a.get(i, ring)) a.set(i, ring, tone[0])
  a.hline(cx - hw + 1, base - 1, hw * 2, tone[1])
  const r = clamp(R - (g - base) - dh - 1, 2, tall ? 5 : hw >= 10 ? 5 : 3)
  const cy = base - dh + 1
  a.vline(cx, cy, base - cy - 1, C.tan2).vline(cx + 1, cy, base - cy - 1, C.tan1)
  starTree(a, cx, cy + r, 0, r, lit)
  if (!tall) a.rect(cx - hw + 3, g - 4, 2, 3, C.blue1)
  return finish(a)
}

function pine(a: Art, px: number, base: number, ph: number) {
  cone(a, px, base, Math.max(2, (ph >> 2) + 1), ph, PINE)
  for (let j = 2; j < ph - 1; j += 3) a.set(px - 1, base - ph + j, C.green2)
}

function hiddenDoor(a: Art, dx: number, base: number, dh: number, mark: number) {
  a.rect(dx, base - dh, 3, dh, SOIL[1])
    .vline(dx, base - dh, dh, SOIL[2])
    .vline(dx + 2, base - dh, dh, SOIL[2])
    .hline(dx, base - dh, 3, SOIL[2])
    .set(dx + 2, base - (dh >> 1) - 1, mark)
}

function burrow(look: Look): Art {
  const { a, w, x, g, h, cx, tall, tone } = ground(look)
  const R = room(look)
  const hw = w >> 1
  const mh = tall ? Math.min(h, R - 10) : Math.max(5, h - 3)
  shell(a, cx, g, hw, mh, SOIL)
  for (let i = x + 2; i < x + w - 2; i += 5) {
    const y = topOf(a, i, 0, g)
    if (y < g - 2) a.set(i, y + 2, C.grey4)
  }
  hiddenDoor(a, cx - 1, g, 4, tone[1])
  if (tall)
    for (let y = g - 8, k = 0; y > g - mh + 5; y -= 7, k++)
      for (const dx of [cx - 7 - (k % 2) * 2, cx + 5 + (k % 2) * 2]) {
        if (!a.get(dx - 1, y - 5) || !a.get(dx + 3, y - 5)) continue
        hiddenDoor(a, dx, y, 4, tone[1])
      }
  const spots = w >= 20 ? [cx - (hw >> 1) - 1, cx + 2, cx + (hw >> 1) + 2] : [cx - 2, cx + 3]
  spots.forEach((px, k) => {
    const base = topOf(a, px, 0, g) + 2
    const ph = Math.min(tall ? 12 : 7 + (k % 2) * 2, R - (g - base) - 1)
    if (ph >= 4) pine(a, px, base, ph)
  })
  return finish(a)
}

function bunkerBerm(look: Look): Art {
  const { a, w, x, g, h, cx, tall, tone, flip } = ground(look)
  const R = room(look)
  const tiers = tall ? clamp(Math.floor(h / 7), 2, Math.min(4, 1 + Math.floor((w - 10) / 6))) : 1
  const th = tall ? Math.max(5, Math.floor(Math.min(h, R - 12) / tiers)) : Math.max(4, h - 4)
  for (let k = 0; k < tiers; k++) {
    const inset = k * 3
    const base = g - k * th
    for (let j = 0; j < th; j++) {
      const slope = th - 1 - j
      const lx = x + inset + Math.min(slope, 4)
      const rx = x + w - 1 - inset - Math.min(slope, 4)
      a.hline(lx, base - th + j, rx - lx + 1, j === 0 ? SOIL[0] : SOIL[1])
      a.set(lx, base - th + j, SOIL[0]).set(rx, base - th + j, SOIL[2])
    }
    a.hline(x + inset + 4, base - th, w - inset * 2 - 8, SOIL[0])
    const dx = flip ? x + inset + 5 : x + w - inset - 8
    if (th >= 5) hiddenDoor(a, dx, base, Math.min(4, th - 1), tone[1])
  }
  const top = g - tiers * th
  a.hline(cx - 1, top - 1, 3, C.grey4).set(cx + 2, top - 1, C.grey3)
  const left = x + (tiers - 1) * 3 + 5
  const right = x + w - (tiers - 1) * 3 - 6
  for (const px of [left, right]) {
    const ph = Math.min(tall ? 11 : 8, R - (g - top) - 1)
    if (ph >= 4) pine(a, px, top, ph)
  }
  return finish(a)
}

function shack(a: Art, sx: number, base: number, sw: number, sh: number, k: number) {
  a.rect(sx, base - sh, sw, sh, k % 2 ? SLUM[2] : SLUM[1])
    .vline(sx + sw - 1, base - sh, sh, SLUM[3])
    .hline(sx - (k % 3 === 0 ? 1 : 0), base - sh - 1, sw + 1, k % 3 === 1 ? C.tan2 : SLUM[3])
  if (sh >= 3) a.set(sx + (sw >> 1), base - 2, C.grey1).set(sx + (sw >> 1), base - 1, C.grey1)
}

function slums(a: Art, x: number, w: number, g: number, gapL: number, gapR: number, sh: number) {
  let k = 0
  for (let sx = x; sx + 3 <= x + w; sx += 4, k++) {
    if (sx + 3 > gapL && sx < gapR) continue
    shack(a, sx, g - 2, 3, sh + 1, k + 1)
  }
  k = 0
  for (let sx = x + 1; sx + 3 <= x + w; sx += 4, k++) {
    if (sx + 3 > gapL && sx < gapR) continue
    shack(a, sx, g, 3, sh, k)
  }
}

function crown(a: Art, cx: number, top: number) {
  a.hline(cx - 2, top, 6, C.gold4)
  for (const i of [-2, 0, 1, 3]) a.set(cx + i, top - 1, C.gold5)
  a.set(cx, top - 2, C.gold5).set(cx + 1, top - 2, C.gold5)
}

function keyhole(
  a: Art,
  cx: number,
  base: number,
  bw: number,
  bodyH: number,
  r: number,
  lit: boolean,
  tone: readonly [number, number],
) {
  const top = base - bodyH
  for (let j = 0; j < bodyH; j++) {
    const half = Math.round(r - 1 + ((bw / 2 - r + 1) * (j + 1)) / bodyH)
    a.hline(cx - half + 1, top + j, half * 2, THRONE[1])
      .set(cx - half + 1, top + j, THRONE[0])
      .set(cx + half, top + j, THRONE[2])
  }
  const cy = top - r + 2
  orb(a, cx, cy, r, THRONE)
  for (let j = -r - 1; j <= r + 1; j++)
    for (let i = -r - 1; i <= r + 1; i++) {
      const px = cx + i
      const py = cy + j
      if (!a.get(px, py) || py >= top) continue
      if (!a.get(px - 1, py) || !a.get(px + 1, py) || !a.get(px, py - 1)) a.set(px, py, C.gold4)
    }
  const glow = lit ? C.gold5 : C.plum3
  a.rect(cx, cy, 2, 2, glow).hline(cx - 1, cy + 1, 4, glow)
  a.rect(cx, cy + 2, 2, base - cy - 2, glow)
  if (r >= 4) a.hline(cx - 1, cy - 1, 4, glow)
  const band = top + Math.min(3, bodyH - 2)
  for (let i = cx - bw; i <= cx + bw; i++)
    if (a.get(i, band) && a.get(i, band) !== glow) a.set(i, band, tone[0])
  crown(a, cx, cy - r - 1)
}

function keyholePalace(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const bw = Math.max(6, w - (tall ? 14 : 10))
  const bodyH = tall ? Math.min(h, R - 14) : Math.max(5, h - 1)
  const r = clamp(Math.floor((R - bodyH - 3) / 2) - 1, 2, Math.min(tall ? 6 : 4, bw >> 1))
  slums(a, x - 1, w + 2, g, cx - (bw >> 1) - 1, cx + (bw >> 1) + 2, tall ? 4 : 3)
  keyhole(a, cx, g, bw, bodyH, r, lit, tone)
  return finish(a)
}

function pillarPalace(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const colH = tall ? Math.min(h - 6, R - 18) : Math.max(4, h - 4)
  const bw = Math.max(6, Math.min(w - 4, tall ? 16 : 10))
  const bodyH = tall ? 8 : 4
  const r = clamp(Math.floor((R - colH - bodyH - 3) / 2) - 1, 2, tall ? 5 : 3)
  const base = g - colH
  a.rect(cx - 1, base, 4, colH, THRONE[2]).vline(cx - 1, base, colH, THRONE[1])
  for (let i = 0; i < 3; i++) a.hline(cx - 2 - i, base + i, 6 + i * 2, i ? THRONE[3] : THRONE[1])
  slums(a, x - 1, w + 2, g, cx - 2, cx + 3, tall ? 4 : 3)
  keyhole(a, cx, base, bw, bodyH, r, lit, tone)
  return finish(a)
}

function emptyRooms(a: Art, x: number, w: number, top: number, g: number, lit: boolean) {
  a.rect(x, top, w, g - top, PALE[1])
    .vline(x, top, g - top, PALE[0])
    .rect(x + w - 2, top, 2, g - top, PALE[3])
    .hline(x, top, w, PALE[0])
    .hline(x, g - 1, w, PALE[3])
  const n = Math.max(1, Math.floor((w - 2) / 5))
  for (let y = top + 2; y + 4 <= g - 1; y += 5)
    for (const wx of spread(x + 1, w - 2, n, 3)) {
      if (y + 5 > g - 1 && n > 1 && Math.abs(wx + 1 - (x + (w >> 1))) < 3) continue
      a.rect(wx, y, 3, 3, PALE[2]).rect(wx, y + 1, 3, 2, lit ? C.blue0 : C.grey2)
    }
}

function sideHorn(
  a: Art,
  sx: number,
  roof: number,
  dir: number,
  stem: number,
  len: number,
  flare: number,
  rim: number,
) {
  a.vline(sx, roof - stem, stem, HORN[2]).vline(sx + 1, roof - stem, stem, HORN[3])
  const cy = roof - stem - 1
  for (let k = 0; k < len; k++) {
    const half = 1 + Math.floor((k * k * flare) / (len * len))
    const px = sx + (dir > 0 ? 1 : 0) + dir * k
    for (let j = -half; j <= half; j++) a.set(px, cy + j, j < 0 ? HORN[0] : j === 0 ? HORN[1] : HORN[2])
    if (k === len - 1) {
      a.vline(px, cy - half, half * 2 + 1, rim)
      a.vline(px - dir, cy - half + 1, half * 2 - 1, C.blue1).vline(
        px - dir * 2,
        cy - half + 2,
        half * 2 - 3,
        C.blue1,
      )
    }
  }
}

function upHorn(a: Art, cx: number, roof: number, stem: number, bh: number, maxHalf: number, rim: number) {
  a.vline(cx, roof - stem, stem, HORN[2]).vline(cx + 1, roof - stem, stem, HORN[3])
  const base = roof - stem
  for (let j = 0; j < bh; j++) {
    const half = 1 + Math.round(((maxHalf - 1) * j * j) / Math.max(1, (bh - 1) * (bh - 1)))
    const y = base - j
    a.hline(cx - half + 1, y, half * 2, HORN[1])
      .set(cx - half + 1, y, HORN[0])
      .set(cx + half, y, HORN[3])
  }
  const lip = base - bh
  const half = maxHalf
  a.hline(cx - half + 1, lip, half * 2, rim).hline(cx - half + 3, lip + 1, half * 2 - 4, C.blue1)
}

function listeningPost(look: Look, upward: boolean): Art {
  const { a, w, x, g, h, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const bw = tall ? w - 4 : Math.max(10, w - 6)
  const bx = flip ? x : x + w - bw
  const bh = tall ? Math.min(h, R - 14) : Math.max(6, h - 2)
  const top = g - bh
  emptyRooms(a, bx, bw, top, g, lit)
  const mid = bx + (bw >> 1) - 1
  a.rect(mid, g - 4, 2, 4, C.grey3)
  const spare = R - bh
  if (upward) {
    const stem = clamp(spare - 12, 2, tall ? 5 : 3)
    const bhorn = clamp(spare - stem - 2, 3, tall ? 9 : 6)
    upHorn(a, mid, top, stem, bhorn, clamp(bw >> 1, 3, tall ? 9 : 6), tone[0])
  } else {
    const dir = flip ? 1 : -1
    const sx = flip ? bx + 1 : bx + bw - 3
    const len = clamp(w - 4, 5, tall ? 16 : 11)
    const stem = clamp(spare - 10, 2, tall ? 6 : 4)
    sideHorn(a, sx, top, dir, stem, len, tall ? 5 : 3, tone[0])
  }
  return finish(a)
}

function husk(a: Art, cx: number, cy: number, r: number, lit: boolean, flip: boolean) {
  orb(a, cx, cy, r, DEAD)
  const bx = cx + (flip ? -1 : 1) * Math.round(r * 0.55)
  const by = cy - Math.round(r * 0.6)
  const br = Math.max(2, Math.round(r * 0.5))
  for (let j = -br; j <= br; j++)
    for (let i = -br; i <= br; i++) if (i * i + j * j <= br * br) a.set(bx + i, by + j, 0)
  for (let j = -br - 1; j <= br + 1; j++)
    for (let i = -br - 1; i <= br + 1; i++) {
      const px = bx + i
      const py = by + j
      if (a.get(px, py) && i * i + j * j <= (br + 1.5) * (br + 1.5)) a.set(px, py, C.grey1)
    }
  const crack = lit ? C.red3 : C.red2
  let px = cx - (flip ? -2 : 2)
  for (let y = cy - 1; y < cy + r - 1; y++) {
    if (a.get(px, y) && a.get(px, y) !== C.grey1) a.set(px, y, crack)
    px += (y & 1 ? 1 : -1) * (flip ? -1 : 1)
  }
  a.set(cx - (flip ? -3 : 3), cy + 1, lit ? C.plum4 : C.plum2)
  a.set(cx + (flip ? -2 : 2), cy + 2, lit ? C.blue4 : C.blue3)
}

function ragFlag(a: Art, px: number, top: number, len: number, tone: readonly [number, number]) {
  a.vline(px, top, len, C.grey4)
  a.rect(px + 1, top, 3, 2, tone[0])
    .set(px + 1, top + 2, tone[1])
    .set(px + 3, top + 2, tone[1])
}

function deadSun(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  let base = g
  if (tall) {
    const ph = Math.min(h - 8, R - 22)
    for (let k = 0, y = g; y > g - ph; k++) {
      const sh = 4 + (k % 2)
      const inset = 2 + k
      const sw = w - inset * 2
      a.rect(x + inset + (k % 2), y - sh, sw - 1, sh, k % 2 ? DEAD[2] : DEAD[1])
        .hline(x + inset + (k % 2), y - sh, sw - 1, DEAD[0])
        .set(x + inset + 2 + ((k * 5) % (sw - 4)), y - 2, lit ? C.red3 : C.red2)
      y -= sh
      base = y
    }
    a.rect(cx, g - 4, 2, 4, C.grey0)
  }
  const r = clamp(Math.min(w >> 1, Math.floor((R - (g - base)) / 2)) - 1, 3, tall ? 8 : w >= 30 ? 10 : 7)
  const cy = base - r + 1
  husk(a, cx, cy, r, lit, flip)
  if (!tall) {
    a.rect(cx - 1, g - 4, 3, 4, C.grey0)
      .hline(cx - 1, g - 4, 3, C.tan1)
      .set(cx + 1, g - 3, C.tan0)
  }
  const fx = flip ? cx + r - 1 : cx - r - 2
  ragFlag(a, fx, Math.max(g - R + 1, cy - r - 2), Math.min(r + 3, base - (cy - r - 2)), tone)
  return finish(a)
}

function shardArc(a: Art, cx: number, base: number, r: number, thick: number, from: number, to: number) {
  for (let j = -r; j <= 0; j++)
    for (let i = -r; i <= r; i++) {
      const d = i * i + j * j
      if (d > r * r + r || d < (r - thick) * (r - thick)) continue
      if (i < from || i > to) continue
      let c: number = i < 0 ? DEAD[0] : DEAD[1]
      if (d < (r - thick + 1) * (r - thick + 1) + r) c = DEAD[2]
      else if (d > (r - 1) * (r - 1) + r) c = i < 0 ? C.grey6 : C.grey5
      a.set(cx + i, base + j, c)
    }
}

function shardTent(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const r1 = clamp(tall ? Math.min((w >> 1) - 1, h - 4) : Math.min((w >> 1) + 1, h + 3), 4, R - 6)
  const r2 = clamp(Math.round(r1 * 0.65), 3, r1)
  const off = flip ? -1 : 1
  shardArc(a, cx - off * 2, g, r1, 3, flip ? -2 : -r1, flip ? r1 : 2)
  shardArc(a, cx + off * Math.round(r1 * 0.5), g, r2, 2, -r2, r2)
  if (tall) {
    const r3 = clamp(Math.round(r1 * 0.45), 3, r1)
    const by = topOf(a, cx, 0, g) + 1
    if (g - by + r3 < R - 2) shardArc(a, cx, by, r3, 2, -r3, r3)
  }
  for (let i = x + 1; i < x + w - 1; i += 3) if (a.get(i, g - 1)) a.set(i, g - 1, C.grey1)
  a.rect(cx - 1, g - 4, 3, 4, C.grey0).hline(cx - 1, g - 4, 3, C.tan1)
  a.set(cx - 4 * off, g - 3, lit ? C.plum4 : C.plum2).set(cx + 5 * off, g - 2, lit ? C.blue4 : C.blue3)
  const top = topOf(a, cx - off * 2, 0, g)
  ragFlag(a, cx - off * 2, Math.max(g - R + 1, top - 5), 5, tone)
  return finish(a)
}

function helix(a: Art, from: number, to: number, x0: number, x1: number, period: number) {
  for (let y = from; y < to; y++)
    for (let i = x0; i <= x1; i++) {
      const c = a.get(i, y)
      if (!CHALK.includes(c)) continue
      const m = (((i - y) % period) + period) % period
      if (m === 0) a.set(i, y, C.plum3)
      else if (m === 1) a.set(i, y, C.plum2)
    }
}

function finial(a: Art, cx: number, top: number, lit: boolean) {
  a.vline(cx, top - 3, 3, C.gold4).set(cx + 1, top - 2, C.gold3)
  a.set(cx - 1, top - 4, lit ? C.gold5 : C.plum4)
    .set(cx, top - 4, C.gold5)
    .set(cx + 1, top - 5, C.plum4)
}

function spiralTower(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const th = tall ? Math.min(h + 6, R - 6) : Math.min(Math.max(10, h + 3), R - 6)
  const hw = Math.min(w >> 1, tall ? 11 : 8)
  cone(a, cx, g, hw, th, CHALK, 1)
  helix(a, g - th, g - 2, cx - hw, cx + hw, tall ? 7 : 6)
  a.hline(cx - hw + 1, g - 1, hw * 2, tone[0]).hline(cx - hw + 2, g - 2, hw * 2 - 2, tone[1])
  a.rect(cx, g - 5, 2, 3, C.plum1).set(cx, g - 5, C.grey9)
  if (tall) for (let y = g - 10; y > g - th + 6; y -= 7) a.rect(cx, y, 2, 2, lit ? C.gold5 : C.plum1)
  finial(a, cx, g - th, lit)
  return finish(a)
}

function nautilus(a: Art, cx: number, cy: number, r: number, lit: boolean) {
  orb(a, cx, cy, r, CHALK)
  const turns = 1.7
  const steps = r * 14
  for (let t = 0; t <= steps; t++) {
    const f = t / steps
    const ang = f * turns * Math.PI * 2
    const rad = 0.6 + f * (r - 0.8)
    a.set(
      Math.round(cx + Math.cos(ang) * rad),
      Math.round(cy + Math.sin(ang) * rad),
      f > 0.6 ? C.plum2 : C.plum3,
    )
  }
  a.set(cx, cy, lit ? C.gold5 : C.gold4)
}

function shellShrine(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const colH = tall ? Math.min(h - 4, R - 20) : 3
  const r = clamp(Math.min((w >> 1) - 2, Math.floor((R - colH - 6) / 2)), 3, tall ? 9 : 7)
  a.rect(x + 1, g - 2, w - 2, 2, CHALK[2])
    .hline(x + 1, g - 2, w - 2, tone[0])
    .hline(x + 2, g - 1, w - 4, CHALK[3])
  if (tall) {
    a.rect(cx - 2, g - colH, 6, colH - 2, CHALK[1]).vline(cx - 2, g - colH, colH - 2, CHALK[0])
    a.vline(cx + 3, g - colH, colH - 2, CHALK[3])
    helix(a, g - colH, g - 2, cx - 2, cx + 3, 5)
  }
  const cy = g - colH - r
  nautilus(a, cx, cy, r, lit)
  a.rect(cx, g - 5, 2, 3, C.plum1)
  if (!tall) for (const px of [x + 2, x + w - 3]) a.rect(px, g - 5, 1, 3, CHALK[1]).set(px, g - 6, C.gold4)
  finial(a, cx, cy - r, lit)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  galaxy_gardeners: (look) => pick(look, [gardenHall, gardenDome])(look),
  dark_forest: (look) => pick(look, [burrow, bunkerBerm])(look),
  supercluster_throne: (look) => pick(look, [keyholePalace, pillarPalace])(look),
  the_great_silence: (look) => listeningPost(look, look.variant % 2 === 1),
  star_eaters: (look) => pick(look, [deadSun, shardTent])(look),
  pilgrims_of_the_arm: (look) => pick(look, [spiralTower, shellShrine])(look),
}
