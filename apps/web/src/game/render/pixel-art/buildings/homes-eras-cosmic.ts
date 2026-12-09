import { Art, C, ROOF, WALL, finish, gable, isLit, rows, wall } from './kit.ts'
import type { Look, Ramp } from './kit.ts'
import { plot, spread } from './house-forms.ts'
import { cone, dome } from './shapes.ts'
import { accent } from './homes.ts'
import type { EraHomes } from './home-by-era.ts'

function pick<T>(look: Look, hut: T, house: T, town: T, manor: T, apt: T, sky: T): T {
  switch (look.kind) {
    case 'Hut':
      return hut
    case 'TownHouse':
      return town
    case 'Manor':
      return manor
    case 'Apartment':
      return apt
    case 'Skyscraper':
      return sky
    default:
      return look.fw <= 2 ? hut : house
  }
}

const isTall = (look: Look) => look.kind === 'Apartment' || look.kind === 'Skyscraper'
const isSmall = (look: Look) => !isTall(look) && look.kind !== 'TownHouse' && look.kind !== 'Manor'
const glowOf = (look: Look) => (isLit(look) ? C.gold5 : C.blue4)
const flip = (r: readonly string[]) => r.map((s) => [...s].reverse().join(''))
const inDisc = (i: number, j: number, r: number) => r >= 0 && i * i + j * j <= r * r + r * 0.6

function orb(a: Art, cx: number, cy: number, r: number, ramp: Ramp, floor = 9999) {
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

function disc(a: Art, cx: number, cy: number, r: number, c: number) {
  for (let j = -r; j <= r; j++) for (let i = -r; i <= r; i++) if (inDisc(i, j, r)) a.set(cx + i, cy + j, c)
}

function hoop(a: Art, cx: number, cy: number, r: number, thick: number, c: number, shade: number, from = -r) {
  for (let j = Math.max(-r, from); j <= r; j++)
    for (let i = -r; i <= r; i++)
      if (inDisc(i, j, r) && !inDisc(i, j, r - thick)) a.set(cx + i, cy + j, i + j > 0 ? shade : c)
}

const SPIRAL = rows('spiral', 'yyyy.', '....y', '.yy.y', 'y...y', '.yyy.')

function galactic(look: Look): Art {
  const w = pick(look, 14, 22, 22, 36, 34, 30)
  const { a, g, x, cx } = plot(look, w)
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const tiers = pick(look, 1, 1, 2, 2, 4, 3)
  const th = pick(look, 7, 9, 12, 10, 11, 12)
  const step = pick(look, 0, 0, 3, 8, 4, 4)
  const wh = pick(look, 2, 3, 5, 4, 4, 5)
  const pylons = look.variant % 2 === 1
  const banner = (bx: number, by: number, len: number) => {
    a.rect(bx, by, 2, len, band)
      .vline(bx + 1, by, len, bandShade)
      .set(bx, by + len, band)
  }
  for (let k = 0; k < tiers; k++) {
    const tw = w - 2 * step * k
    const tx = x + step * k
    const ty = g - th * (k + 1)
    a.rect(tx, ty, tw, th, C.grey9)
      .rect(tx + tw - 2, ty, 2, th, C.grey8)
      .vline(tx + tw - 1, ty, th, C.grey7)
    a.hline(tx - 1, ty, tw + 2, C.gold4).hline(tx, ty + 1, tw, C.grey8)
    if (k === 0) a.hline(tx, g - 1, tw, C.grey7)
    const n = Math.max(2, Math.floor((tw - 4) / 5))
    const xs = spread(tx + 1, tw - 2, n, 2)
    xs.forEach((wx, i) => {
      if (k === 0 && (i === 0 || i === n - 1)) return banner(wx, ty + 2, th - 5)
      if (k === 0 && Math.abs(wx - cx) < 4) return
      a.rect(wx, ty + 3, 2, wh, lit ? C.gold4 : C.blue2).hline(wx, ty + 3, 2, lit ? C.gold5 : C.blue4)
    })
  }
  a.rect(cx - 1, g - 6, 4, 6, C.plum1)
    .set(cx - 1, g - 6, C.grey9)
    .set(cx + 2, g - 6, C.grey9)
    .rect(cx, g - 5, 2, 5, lit ? C.gold5 : C.plum0)
  const top = g - th * tiers
  const topW = w - 2 * step * (tiers - 1)
  const small = isSmall(look)
  const room = small && pylons ? topW - 10 : topW - 4
  const r = Math.max(2, Math.min(pick(look, 5, 7, 6, 8, 4, 5), room >> 1))
  a.rect(cx - r + 1, top - 1, r * 2, 1, C.grey8)
  dome(a, cx, top - 1 - r, r, ROOF.plum)
  a.vline(cx, top - 4 - r, 3, C.gold4).set(cx, top - 5 - r, C.gold5)
  if (r >= 6) a.stamp(SPIRAL, cx - 2, top - r + (r >> 1) - 2, { y: C.gold4 })
  if (pylons) {
    const up = small ? 4 : 6
    const base = small ? top : g - th
    for (const px of [x, x + w - 4]) {
      a.rect(px, base - up, 4, up, C.grey9)
        .rect(px + 2, base - up, 2, up, C.grey8)
        .hline(px, base - 1, 4, C.gold4)
      cone(a, px + 1, base - up - 5, 6, 5, ROOF.plum, 2, false)
      a.set(px + 1, base - up - 6, C.gold5)
    }
  } else if (tiers > 1) {
    const tx = x + step
    const tw = w - 2 * step
    banner(tx + 1, g - th * 2 + 2, th - 4)
    banner(tx + tw - 3, g - th * 2 + 2, th - 4)
  }
  return finish(a)
}

function panelTilt(a: Art, x0: number, y0: number, n: number, dir: number, floor: number) {
  for (let i = 0; i < n; i++) {
    const px = x0 + i * dir
    const py = y0 - (i >> 1)
    const shade = dir < 0
    a.set(px, py, shade ? C.gold4 : C.gold5)
      .set(px, py + 1, i % 4 === 3 ? C.gold2 : shade ? C.gold3 : C.gold4)
      .set(px, py + 2, C.gold2)
    for (let y = py + 3; y < floor; y++) a.set(px, y, C.grey3)
  }
}

function dysonCore(a: Art, cx: number, cy: number, r: number, lit: boolean) {
  orb(a, cx, cy, r, lit ? [C.grey9, C.grey9, C.gold5, C.gold4] : [C.grey9, C.gold5, C.gold4, C.red5])
}

function aFrame(a: Art, cx: number, apex: number, h: number, floor: number) {
  for (let j = 0; j < h; j++) {
    const half = Math.round(j * 0.75)
    const y = apex + j
    if (y >= floor) break
    for (let i = -half; i <= half; i++) {
      const fromL = i + half
      const fromR = half - i
      let c: number = C.grey3
      if (fromL < 3 && i <= 0) c = fromL === 0 ? C.gold5 : j % 4 === 3 ? C.gold2 : C.gold4
      else if (fromR < 3) c = fromR === 0 ? C.gold2 : j % 4 === 3 ? C.gold2 : C.gold3
      a.set(cx + i, y, c)
    }
  }
}

function dyson(look: Look): Art {
  const w = pick(look, 14, 22, 22, 38, 34, 30)
  const { a, g, x, cx } = plot(look, w)
  const lit = isLit(look)
  const glow = glowOf(look)
  const [band] = accent(look)
  if (isTall(look) || look.kind === 'TownHouse') {
    const h = pick(look, 0, 0, 32, 0, 46, 42)
    const reach = pick(look, 0, 0, 7, 0, 13, 10)
    a.rect(cx - 3, g - h, 7, h, C.grey4)
      .vline(cx - 3, g - h, h, C.grey5)
      .rect(cx + 2, g - h, 2, h, C.grey3)
    a.rect(cx - 1, g - h + 3, 3, h - 10, C.gold5).vline(cx, g - h + 3, h - 10, lit ? C.grey9 : C.gold4)
    let k = 0
    for (let y = g - 11; y > g - h + 5; y -= 8, k++) {
      const n = Math.max(4, reach - k * (look.variant % 2 ? 1 : 2))
      panelTilt(a, cx - 4, y, n, -1, 0)
      panelTilt(a, cx + 4, y, n, 1, 0)
      a.hline(cx - 1, y + 2, 3, C.grey3)
    }
    a.rect(cx - 6, g - 6, 13, 6, C.grey3)
      .hline(cx - 6, g - 6, 13, band)
      .rect(cx + 5, g - 5, 2, 5, C.grey2)
      .rect(cx - 1, g - 4, 3, 4, glow)
    a.rect(cx - 2, g - h - 1, 5, 1, C.grey5)
    dysonCore(a, cx, g - h - 5, 3, lit)
    return finish(a)
  }
  if (look.kind === 'Manor') {
    const top = g - 9
    a.rect(x, top, w, 9, C.grey4)
      .rect(x + w - 2, top, 2, 9, C.grey3)
      .hline(x, g - 1, w, C.grey3)
    a.hline(x, top + 2, w, band)
    for (const wx of spread(x, w, 6, 3))
      if (Math.abs(wx + 1 - cx) > 4)
        a.rect(wx, top + 4, 3, 3, lit ? C.gold4 : C.blue2).hline(wx, top + 4, 3, glow)
    a.rect(cx - 1, g - 5, 3, 5, C.blue1).hline(cx - 1, g - 5, 3, glow)
    panelTilt(a, x - 1, top - 3, 12, 1, top)
    panelTilt(a, x + w, top - 3, 12, -1, top)
    aFrame(a, cx, top - 18, 18, top)
    dysonCore(a, cx, top - 7, 3, lit)
    return finish(a)
  }
  if (look.variant % 2 === 0) {
    const h = pick(look, 13, 18, 0, 0, 0, 0)
    aFrame(a, cx, g - h, h, g)
    const half = Math.round((h - 1) * 0.75)
    a.hline(cx - half + 3, g - 6, half * 2 - 5, band)
    a.rect(cx - 1, g - 4, 3, 4, C.blue1).hline(cx - 1, g - 4, 3, glow)
    dysonCore(a, cx, g - h + pick(look, 5, 7, 0, 0, 0, 0), pick(look, 1, 2, 0, 0, 0, 0), lit)
    return finish(a)
  }
  const bh = pick(look, 5, 6, 0, 0, 0, 0)
  const top = g - bh
  a.rect(x, top, w, bh, C.grey4)
    .rect(x + w - 2, top, 2, bh, C.grey3)
    .hline(x, g - 1, w, C.grey3)
    .hline(x, top, w, band)
  const flipX = (look.variant & 2) !== 0
  if (flipX) panelTilt(a, x + w, top - 3, w + 2, -1, top)
  else panelTilt(a, x - 1, top - 3, w + 2, 1, top)
  const hx = flipX ? x + 3 : x + w - 4
  dysonCore(a, hx, top - 2 - (w >> 2), pick(look, 1, 2, 0, 0, 0, 0), lit)
  const dx = flipX ? x + w - 5 : x + 2
  a.rect(dx, g - 4, 3, 4, C.blue1).hline(dx, g - 4, 3, glow)
  a.rect(flipX ? x + 2 : x + 7, top + 2, w - 12, 2, lit ? C.gold4 : C.blue2)
  return finish(a)
}

function lantern(
  a: Art,
  x: number,
  g: number,
  bays: number,
  floors: number,
  fh: number,
  lit: boolean,
  band: number,
  door: boolean,
): number {
  const w = bays * 6 + 2
  const h = floors * fh + 1
  const top = g - h
  a.rect(x, top, w, h, C.grey3)
    .vline(x, top, h, C.grey4)
    .vline(x + w - 1, top, h, C.grey2)
    .hline(x, g - 1, w, C.grey2)
  for (let f = 0; f < floors; f++) {
    const fy = g - 1 - (f + 1) * fh
    if (f < floors - 1) a.hline(x + 1, fy, w - 2, band)
    for (let b = 0; b < bays; b++) {
      const px = x + 2 + b * 6
      const ph = fh - 1
      a.rect(px, fy + 1, 4, ph, lit ? C.grey9 : C.gold5)
        .set(px, fy + 1, C.grey3)
        .set(px + 3, fy + 1, C.grey3)
        .hline(px, fy + ph, 4, lit ? C.gold5 : C.gold4)
      if (lit) a.hline(px + 1, fy + 1, 2, C.gold5)
      else a.rect(px + 1, fy + 2, 2, ph - 3, C.grey9)
      if (door && f === 0 && b === bays >> 1) a.rect(px + 1, g - 5, 2, 4, C.grey2)
    }
  }
  a.hline(x - 1, top - 1, w + 2, C.grey4)
    .hline(x - 1, top - 1, w >> 1, C.grey5)
    .rect(x + 1, top - 3, w - 2, 2, C.grey3)
    .hline(x + 1, top - 3, w - 2, C.grey4)
    .vline(x + w - 2, top - 3, 2, C.grey2)
  return top - 3
}

function obelisk(
  a: Art,
  cx: number,
  g: number,
  wb: number,
  wt: number,
  h: number,
  slits: readonly number[],
  lit: boolean,
  band: number,
) {
  const top = g - h
  for (let j = 0; j < h; j++) {
    const half = Math.round((wt + ((wb - wt) * j) / (h - 1)) / 2)
    const y = top + j
    a.hline(cx - half + 1, y, half * 2, C.grey3)
      .set(cx - half + 1, y, C.grey5)
      .hline(cx + half - 1, y, 2, C.grey2)
  }
  for (let k = 0; k < 3; k++) {
    const half = (wt >> 1) - 1 - k
    if (half < 1) break
    a.hline(cx - half + 1, top - 1 - k, half * 2, k === 0 ? C.gold4 : C.gold5)
    a.set(cx - half + 1, top - 1 - k, C.grey9)
  }
  a.hline(cx - (wb >> 1) + 2, g - 3, wb - 3, band)
  for (const s of slits) {
    const sx = cx + s
    a.rect(sx, top + 2, 2, h - 2, C.gold5).vline(sx, top + 2, h - 2, C.grey9)
    if (lit)
      a.vline(sx + 1, top + 2, h - 2, C.grey9)
        .vline(sx - 1, top + 3, h - 3, C.gold5)
        .vline(sx + 2, top + 3, h - 3, C.gold5)
    for (let y = top + 5; y < g - 6; y += 6)
      for (const px of [sx - 4, sx - 3, sx + 4, sx + 5])
        if (a.get(px, y) === C.grey3 && a.get(px - 1, y) === C.grey3) a.set(px, y, lit ? C.gold5 : C.gold4)
  }
}

function kardashev2(look: Look): Art {
  const { a, g, cx } = plot(look, pick(look, 14, 22, 22, 38, 34, 30))
  const lit = isLit(look)
  const [band] = accent(look)
  if (look.variant % 2 === 1) {
    const wb = pick(look, 14, 20, 18, 38, 30, 24)
    const wt = pick(look, 8, 10, 8, 26, 14, 10)
    const h = pick(look, 12, 16, 38, 22, 54, 46)
    const slits = pick<readonly number[]>(look, [0], [0], [0], [-10, 0, 10], [-6, 6], [0])
    obelisk(a, cx, g, wb, wt, h, slits, lit, band)
    return finish(a)
  }
  const bays = pick(look, 2, 3, 3, 3, 5, 4)
  const floors = pick(look, 1, 2, 4, 2, 5, 5)
  const fh = pick(look, 8, 7, 8, 8, 8, 7)
  const w = bays * 6 + 2
  const x = cx - (w >> 1) + 1
  if (look.kind === 'Manor') {
    lantern(a, x - 12, g, 2, 1, fh, lit, band, false)
    lantern(a, x + w - 2, g, 2, 1, fh, lit, band, false)
  }
  let top = lantern(a, x, g, bays, floors, fh, lit, band, true)
  if (isTall(look)) top = lantern(a, x + 6, top, bays - 2, 1, fh, lit, band, false)
  a.rect(cx, top - 2, 2, 2, C.gold5).set(cx, top - 2, C.grey9)
  return finish(a)
}

const VOIDSTONE: Ramp = [C.blue3, C.blue2, C.blue1, C.blue1]

function galaxy(a: Art, cx: number, cy: number, r: number, turn: number, lit: boolean) {
  const steps = r * 6
  for (let arm = 0; arm < 2; arm++)
    for (let t = 0; t <= steps; t++) {
      const f = t / steps
      const rad = 1 + f * (r - 1.6)
      const ang = turn + arm * Math.PI + f * 4.2
      const c = f < 0.4 ? C.plum5 : f < 0.75 ? C.plum4 : C.plum3
      a.set(Math.round(cx + Math.cos(ang) * rad), Math.round(cy + Math.sin(ang) * rad), c)
    }
  a.set(cx, cy, C.grey9)
  if (r >= 5 || lit) a.set(cx - 1, cy, C.gold5).set(cx + 1, cy, C.gold5)
  if (r >= 5 && lit) a.set(cx, cy - 1, C.gold5).set(cx, cy + 1, C.gold5)
}

function kardashev3(look: Look): Art {
  const lit = isLit(look)
  const glow = glowOf(look)
  const [band] = accent(look)
  const turn = (look.variant >> 1) * 0.8
  if (look.variant % 2 === 0) {
    const hb = pick(look, 5, 8, 8, 16, 11, 9)
    const bh = pick(look, 6, 8, 26, 12, 38, 32)
    const r = pick(look, 6, 8, 8, 10, 13, 11)
    const { a, g, cx } = plot(look, hb * 2 + 1)
    const top = g - bh
    a.rect(cx - hb, top, hb * 2 + 1, bh, C.blue2)
      .vline(cx - hb, top, bh, C.blue3)
      .rect(cx + hb - 1, top, 2, bh, C.blue1)
      .hline(cx - hb, g - 1, hb * 2 + 1, C.blue1)
    a.hline(cx - hb, top + 4, hb * 2 + 1, band)
    for (let y = top + 7; y < g - 6; y += 6)
      for (const wx of spread(cx - hb, hb * 2 + 1, Math.floor((hb * 2 + 1) / 6), 2))
        a.rect(wx, y, 2, 3, lit ? C.gold4 : C.blue1).hline(wx, y, 2, glow)
    if (bh < 12 && hb >= 8) a.vline(cx - hb + 2, g - 4, 2, glow).vline(cx + hb - 3, g - 4, 2, glow)
    a.rect(cx - 1, g - 4, 3, 4, C.blue0).hline(cx - 1, g - 4, 3, glow)
    const cy = top + 3 - r
    orb(a, cx, cy, r, VOIDSTONE)
    disc(a, cx, cy, r - 2, C.blue0)
    galaxy(a, cx, cy, r - 2, turn, lit)
    return finish(a)
  }
  const w = pick(look, 14, 22, 22, 36, 34, 28)
  const vw = pick(look, 8, 14, 14, 16, 22, 18)
  const hb = pick(look, 5, 6, 22, 8, 28, 26)
  const vh = pick(look, 8, 11, 12, 13, 19, 15)
  const { a, g, x, cx } = plot(look, w)
  const pw = (w - vw) >> 1
  const h = hb + vh + 3
  const top = g - h
  a.rect(x, top, w, h, C.blue2)
    .hline(x, top, w, C.blue3)
    .vline(x, top, h, C.blue3)
    .rect(x + w - 2, top + 1, 2, h - 1, C.blue1)
    .hline(x, g - 1, w, C.blue1)
  a.rect(x, top - 2, 2, 2, C.blue3).rect(x + w - 2, top - 2, 2, 2, C.blue1)
  a.hline(cx - 1, top - 1, 4, C.blue3)
  const vx = x + pw
  const vy = top + 3
  a.rect(vx, vy, vw, vh, C.blue0)
  for (const [i, j] of [
    [0, 0],
    [1, 0],
    [0, 1],
  ])
    a.set(vx + i, vy + j, C.blue1).set(vx + vw - 1 - i, vy + j, C.blue1)
  a.vline(vx - 1, vy, vh, C.blue1)
  galaxy(a, vx + (vw >> 1), vy + (vh >> 1), (Math.min(vw, vh) >> 1) - 1, turn, lit)
  a.hline(vx - 1, g - hb, vw + 2, band)
  for (let y = g - hb + 3; y < g - 6; y += 6)
    for (const wx of spread(x, w, Math.floor(w / 6), 2))
      a.rect(wx, y, 2, 3, lit ? C.gold4 : C.blue1).hline(wx, y, 2, glow)
  if (pw >= 4)
    for (let y = vy + 2; y < g - hb - 2; y += 4)
      a.vline(x + (pw >> 1) - 1, y, 2, glow).vline(x + w - (pw >> 1) - 1, y, 2, glow)
  if (hb < 12) a.vline(x + 2, g - 4, 2, glow).vline(x + w - 3, g - 4, 2, glow)
  a.rect(cx, g - 4, 3, 4, C.blue0).hline(cx, g - 4, 3, glow)
  return finish(a)
}

const FORGE: Ramp = [C.red3, C.red2, C.red1, C.red0]
const STARS: readonly Ramp[] = [
  [C.grey9, C.gold5, C.gold4, C.red5],
  [C.grey9, C.blue5, C.blue4, C.blue3],
  [C.grey9, C.plum5, C.plum4, C.plum3],
]

function stellar(look: Look): Art {
  const hb = pick(look, 7, 10, 9, 17, 14, 11)
  const ht = pick(look, 4, 6, 4, 10, 6, 5)
  const h = pick(look, 7, 9, 26, 12, 36, 32)
  const r = pick(look, 3, 4, 4, 5, 6, 5)
  const { a, g, cx } = plot(look, hb * 2 + 1)
  const lit = isLit(look)
  const glow = glowOf(look)
  const [band, bandShade] = accent(look)
  const top = g - h
  for (let j = 0; j < h; j++) {
    const half = Math.round(ht + ((hb - ht) * j) / (h - 1))
    const y = top + j
    a.hline(cx - half, y, half * 2 + 1, FORGE[1])
      .set(cx - half, y, FORGE[0])
      .hline(cx + half - 1, y, 2, FORGE[2])
    if (j === 0 || j === 1) a.hline(cx - half, y, half * 2 + 1, j ? bandShade : band)
    if (j > 3 && j < h - 6 && j % 5 === 4)
      for (let wx = -half + 3; wx <= half - 4; wx += 4) a.rect(cx + wx, y - 1, 2, 2, lit ? C.gold5 : C.blue1)
  }
  a.hline(cx - hb, g - 1, hb * 2 + 1, FORGE[3])
  a.rect(cx - 1, g - 5, 3, 5, C.red0).hline(cx - 1, g - 5, 3, glow)
  if (h < 14) {
    const off = hb - 3
    a.rect(cx - off, g - 5, 2, 2, lit ? C.gold5 : C.blue1).rect(
      cx + off - 1,
      g - 5,
      2,
      2,
      lit ? C.gold5 : C.blue1,
    )
  }
  const star = STARS[(look.variant >> 1) % 3]
  if (look.variant % 2 === 0) {
    const rc = r + 2
    const cy = top - 3 - rc
    a.rect(cx - 1, top - 2, 3, 2, C.grey6).vline(cx - 1, top - 2, 2, C.grey8)
    hoop(a, cx, cy, rc, 1, C.grey8, C.grey6, -1)
    orb(a, cx, cy, r, star)
  } else {
    const rc = r + 3
    const cy = top - 1 - rc
    disc(a, cx, cy, rc, C.blue0)
    hoop(a, cx, cy, rc, 1, C.grey8, C.grey6)
    orb(a, cx, cy, r, star)
    a.set(cx - rc + 1, cy, C.grey8)
      .set(cx + rc - 1, cy, C.grey6)
      .set(cx, cy - rc + 1, C.grey8)
      .set(cx, cy + rc - 1, C.grey6)
  }
  return finish(a)
}

const MIST_PLUM: Ramp = [C.plum5, C.plum4, C.plum4, C.plum3]
const MIST_BLUE: Ramp = [C.blue5, C.blue4, C.blue4, C.blue3]

function nebular(look: Look): Art {
  const r0 = pick(look, 4, 5, 5, 6, 7, 6)
  const { a, g, cx } = plot(look, pick(look, 14, 22, 22, 38, 34, 28))
  const lit = isLit(look)
  const [band] = accent(look)
  const swap = (look.variant & 2) !== 0
  const dir = look.variant & 4 ? -1 : 1
  const puffs: [number, number, number, number][] = []
  if (isTall(look) || look.kind === 'TownHouse') {
    const levels = pick(look, 0, 0, 5, 0, 8, 7)
    for (let i = 0; i < levels; i++) {
      const f = i / (levels - 1)
      const r = r0 - (f > 0.6 ? 1 : 0)
      const reach = Math.round((r0 + 3) * (1 - f * 0.5))
      const xs =
        i === levels - 1 ? [0] : i % 2 === 0 ? [-reach, 0, reach] : [-(reach >> 1) - 1, (reach >> 1) + 1]
      for (const dx of xs) puffs.push([dx * dir, 3 + i * 6, r, f > 0.45 ? 1 : 0])
    }
  } else if (look.variant % 2 === 0) {
    const n0 = look.kind === 'Manor' ? 5 : 3
    const stepX = Math.round(r0 * 1.5)
    for (let i = 0; i < 3; i++) {
      const n = Math.max(1, n0 - i - (look.kind === 'Manor' && i === 2 ? 1 : 0))
      for (let k = 0; k < n; k++)
        puffs.push([
          Math.round((k - (n - 1) / 2) * stepX),
          2 + i * (r0 + 1),
          r0 - (i === 2 ? 1 : 0),
          i ? 1 : 0,
        ])
    }
  } else {
    const wide = look.kind === 'Manor' ? 2 : 1
    for (let k = -wide; k <= wide; k++) puffs.push([k * (r0 + 2) - dir * 2, 2, r0, 0])
    if (wide > 1) puffs.push([-dir * 2 - r0 - 1, r0 + 2, r0 - 1, 1], [-dir * 2 + r0 + 1, r0 + 2, r0 - 1, 1])
    puffs.push([-dir * 2, r0 + 2 + (wide > 1 ? 4 : 0), r0 - 1, 1])
    puffs.push([dir * (r0 + 3 + (wide > 1 ? 8 : 0)), r0 * 2 + 4, wide + 1, 1])
    puffs.push([dir * (r0 - 1 + (wide > 1 ? 14 : 0)), r0 * 3 + 5, wide, 1])
  }
  for (const [dx, up, r, tone] of [...puffs].reverse())
    orb(a, cx + dx, g - 1 - up, r, (tone === 1) !== swap ? MIST_PLUM : MIST_BLUE, g)
  let n = 0
  for (const [dx, up, r] of puffs) {
    if (r < 4 || (Math.abs(dx) < 3 && up < 6) || n++ % 2 === 1) continue
    a.rect(cx + dx - 1, g - 2 - up, 2, 2, lit ? C.gold5 : C.blue1)
    if (!lit) a.set(cx + dx - 1, g - 2 - up, C.blue2)
  }
  a.rect(cx - 1, g - 4, 3, 4, C.plum0)
    .hline(cx - 1, g - 5, 3, band)
    .hline(cx, g - 4, 1, glowOf(look))
  return finish(a)
}

const SPAN: Ramp = WALL.sand

function arcade(
  a: Art,
  x: number,
  y: number,
  w: number,
  h: number,
  n: number,
  pier: number,
  glass: readonly [number, number] | null,
) {
  a.rect(x, y, w, h, SPAN[1])
    .hline(x, y, w, SPAN[0])
    .rect(x + w - 2, y + 1, 2, h - 1, SPAN[2])
    .hline(x, y + h - 1, w, SPAN[2])
  const ow = Math.floor((w - (n + 1) * pier) / n)
  const curve = ow >= 10 ? [3, 2, 1, 1] : ow >= 6 ? [2, 1] : [1]
  for (const ox of spread(x, w, n, ow))
    for (let j = 2; j < h; j++) {
      const inset = curve[j - 2] ?? 0
      for (let i = inset; i < ow - inset; i++) {
        const c = glass ? (i === inset || j === 2 + (inset ? 0 : curve.length) ? glass[0] : glass[1]) : 0
        a.set(ox + i, y + j, glass && j === h - 1 ? SPAN[2] : c)
      }
    }
}

function universal(look: Look): Art {
  const w = pick(look, 14, 22, 22, 38, 36, 28)
  const { a, g, x, cx } = plot(look, w)
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const glass: readonly [number, number] = lit ? [C.gold5, C.gold4] : [C.blue4, C.blue2]
  const roofOn = (rx: number, top: number, rw: number) => {
    a.hline(rx - 1, top - 1, rw + 2, bandShade)
      .hline(rx, top - 2, rw, band)
      .hline(rx + 1, top - 3, rw - 2, band)
      .hline(rx + rw - 3, top - 2, 3, bandShade)
  }
  const turret = (top: number) => {
    arcade(a, cx - 3, top - 7, 8, 7, 1, 2, glass)
    cone(a, cx, top - 12, 10, 5, [band, band, bandShade, bandShade], 2, false)
  }
  if (isSmall(look) && look.variant % 2 === 1) {
    const deck = pick(look, 5, 6, 0, 0, 0, 0)
    const span = w + 6
    const sx = x - 3
    for (let i = 0; i < span; i++) {
      const edge = Math.min(i, span - 1 - i)
      const rise = Math.min(deck, edge + 1)
      a.vline(sx + i, g - rise, rise, i > span - 4 ? SPAN[2] : SPAN[1]).set(sx + i, g - rise, SPAN[0])
    }
    const ow = w - 6
    for (let j = 0; j < deck - 2; j++) {
      const inset = j === 0 ? 2 : j === 1 ? 1 : 0
      a.hline(cx - (ow >> 1) + 1 + inset, g - deck + 2 + j, ow - inset * 2, 0)
    }
    a.set(cx, g - deck + 1, C.gold3).set(cx + 1, g - deck + 1, C.gold3)
    const hw = w - 6
    const hh = pick(look, 5, 6, 0, 0, 0, 0)
    arcade(a, cx - (hw >> 1) + 1, g - deck - hh, hw, hh, pick(look, 2, 3, 0, 0, 0, 0), 2, glass)
    roofOn(cx - (hw >> 1) + 1, g - deck - hh, hw)
    return finish(a)
  }
  const openN = pick(look, 1, 1, 1, 3, 2, 2)
  const openH = pick(look, 7, 9, 14, 11, 15, 13)
  const pier = pick(look, 3, 4, 5, 4, 4, 4)
  const floors = pick(look, 1, 1, 2, 1, 3, 3)
  const fh = pick(look, 6, 7, 10, 9, 9, 9)
  const bays = pick(look, 2, 3, 3, 6, 5, 4)
  arcade(a, x, g - openH, w, openH, openN, pier, null)
  let top = g - openH
  for (let f = 0; f < floors; f++) {
    arcade(a, x, top - fh, w, fh, bays, 2, glass)
    top -= fh
  }
  a.set(cx, g - openH + 1, C.gold3).set(cx + 1, g - openH + 1, C.gold3)
  roofOn(x, top, w)
  if (!isSmall(look) && (look.variant % 2 === 1 || isTall(look))) turret(top - 3)
  return finish(a)
}

const RIFT_WORLDS: readonly (readonly [Ramp, Ramp])[] = [
  [ROOF.plum, WALL.night],
  [ROOF.slate, WALL.ice],
  [ROOF.moss, WALL.darkBrick],
]

function riftHouse(half: number, wh: number, roof: Ramp, wallRamp: Ramp, lit: boolean): Art {
  const a = new Art(half * 2, half + 2 + wh)
  const bottom = gable(a, half - 1, 0, half, roof, wallRamp, 3, false, 2)
  wall(a, 2, bottom, half * 2 - 4, wh, wallRamp, false)
  const glass = lit ? C.gold5 : C.blue2
  a.rect(4, bottom + 1, 2, 2, glass).rect(half * 2 - 6, bottom + 1, 2, 2, glass)
  a.rect(half - 2, a.h - 5, 4, 5, C.gold1)
  a.rect(half - 1, bottom - 5, 2, 2, glass)
  return a
}

function riftTower(w: number, h: number, roof: Ramp, wallRamp: Ramp, lit: boolean): Art {
  const a = new Art(w, h)
  wall(a, 0, 3, w, h - 3, wallRamp, false)
  a.rect(0, 2, w, 2, roof[1])
    .hline(0, 2, w, roof[0])
    .rect(w - 2, 3, 2, 1, roof[2])
  a.rect(3, 0, w - 6, 2, roof[2]).hline(3, 0, w - 6, roof[1])
  for (let y = 6; y < h - 7; y += 5)
    for (let x = 2; x < w - 3; x += 4)
      a.rect(x, y, 2, 2, lit ? C.gold5 : C.blue2).set(x, y, lit ? C.gold5 : C.blue4)
  a.rect((w >> 1) - 2, h - 5, 4, 5, C.gold1)
  return a
}

function copy(dst: Art, src: Art, sx: number, sy: number, w: number, h: number, dx: number, dy: number) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      const c = src.get(sx + i, sy + j)
      if (c) dst.set(dx + i, dy + j, c)
    }
}

function multiverse(look: Look): Art {
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const home: readonly [Ramp, Ramp] = [[band, band, bandShade, bandShade], WALL.plaster]
  const pickWorld = (k: number) => (k % 2 === 0 ? home : RIFT_WORLDS[((look.variant >> 1) + (k >> 1)) % 3])
  const seamA = lit ? C.plum5 : C.plum4
  const seamB = lit ? C.grey9 : C.plum5
  const dir = look.variant & 4 ? -1 : 1
  const slip = look.variant % 2 === 1
  if (isSmall(look)) {
    const half = pick(look, 8, 12, 0, 0, 0, 0)
    const wh = pick(look, 5, 7, 0, 0, 0, 0)
    const { a, g, x } = plot(look, half * 2 + 4)
    if (slip) {
      const low = riftHouse(half, wh, ...pickWorld(0), lit)
      const high = riftHouse(half, wh, ...pickWorld(1), lit)
      const cut = half + 2
      copy(a, low, 0, cut, half * 2, wh, x + 2, g - wh)
      a.hline(x + 3, g - wh - 1, half * 2 - 2, seamB)
      copy(a, high, 0, 0, half * 2, cut, x + 2 + dir * 3, g - wh - 1 - cut)
      return finish(a)
    }
    const rise = pick(look, 3, 4, 0, 0, 0, 0)
    const left = riftHouse(half, wh + (dir < 0 ? rise : 0), ...pickWorld(dir < 0 ? 1 : 0), lit)
    const right = riftHouse(half, wh + (dir > 0 ? rise : 0), ...pickWorld(dir > 0 ? 1 : 0), lit)
    copy(a, left, 0, 0, half, left.h, x, g - left.h)
    copy(a, right, half, 0, half, right.h, x + half + 2, g - right.h)
    const sh = Math.max(left.h, right.h) + 1
    a.vline(x + half, g - sh, sh, seamA).vline(x + half + 1, g - sh, sh, seamB)
    return finish(a)
  }
  const w = pick(look, 0, 0, 20, 38, 34, 26)
  const h = pick(look, 0, 0, 34, 18, 46, 42)
  const { a, g, x } = plot(look, w + 6)
  if (slip) {
    const n = pick(look, 0, 0, 3, 2, 4, 4)
    const sh = Math.floor(h / n)
    for (let k = 0; k < n; k++) {
      const src = riftTower(w, h, ...pickWorld(k), lit)
      const off = k === 0 ? 0 : dir * (k % 2 ? (n === 2 ? 5 : 3) : -2)
      const sy = h - (k + 1) * sh
      copy(
        a,
        src,
        0,
        k === n - 1 ? 0 : sy,
        w,
        k === n - 1 ? sy + sh : sh,
        x + 3 + off,
        g - (k + 1) * sh - k - (k === n - 1 ? sy : 0),
      )
      if (k < n - 1) a.hline(x + 4, g - (k + 1) * sh - k - 1, w - 2, seamB)
    }
    return finish(a)
  }
  const n = pick(look, 0, 0, 2, 3, 3, 2)
  const sw = Math.floor((w - (n - 1) * 2) / n)
  const lifts = dir > 0 ? [0, 6, 3] : [6, 0, 4]
  let tallest = 0
  for (let k = 0; k < n; k++) {
    const src = riftTower(w, h - 6 + lifts[k], ...pickWorld(k), lit)
    copy(a, src, k * (sw + 2), 0, sw, src.h, x + 3 + k * (sw + 2), g - src.h)
    tallest = Math.max(tallest, src.h)
  }
  for (let k = 1; k < n; k++) {
    const sx = x + 3 + k * (sw + 2) - 2
    a.vline(sx, g - tallest - 1, tallest + 1, seamA).vline(sx + 1, g - tallest - 1, tallest + 1, seamB)
  }
  return finish(a)
}

type Slice = readonly [number, number, number, readonly (readonly [number, number])[]]
const SLICES: readonly Slice[] = [
  [
    1,
    3,
    0,
    [
      [0, 0.55],
      [0.67, 0.33],
    ],
  ],
  [
    2,
    2,
    0.4,
    [
      [0.1, 0.3],
      [0.55, 0.3],
    ],
  ],
  [
    2,
    2,
    0.5,
    [
      [0.3, 0.25],
      [0.75, 0.12],
    ],
  ],
  [3, 2, 0.8, [[0.48, 0.14]]],
  [3, 1, 0.8, [[0.34, 0.06]]],
]

function transcendent(look: Look): Art {
  const w = pick(look, 12, 18, 16, 32, 26, 20)
  const drift = look.variant % 2 === 0
  const h = pick(look, 7, 9, 24, 12, 34, 30)
  const { a, g, x, cx } = plot(look, w)
  const lit = isLit(look)
  const glow = glowOf(look)
  const [band] = accent(look)
  const top = g - h
  a.rect(x, top, w, h, C.grey9)
    .rect(x + w - 2, top, 2, h, C.grey8)
    .hline(x, g - 1, w, C.grey7)
    .hline(x, g - 2, w, band)
  for (let y = top + 3; y < g - 6; y += 5)
    for (const wx of spread(x, w, Math.max(2, Math.floor(w / 6)), 2))
      a.rect(wx, y, 2, 3, lit ? C.gold4 : C.blue3).hline(wx, y, 2, glow)
  if (h < 14) {
    a.rect(x + 2, top + 3, 2, 2, glow).rect(x + w - 5, top + 3, 2, 2, glow)
  }
  a.rect(cx - 1, g - 6, 4, 4, C.blue2).hline(cx - 1, g - 6, 4, glow)
  const tone = (f: number) => (f < 0.34 ? C.grey9 : f < 0.67 ? C.blue5 : C.gold5)
  if (drift) {
    const flipX = (look.variant & 2) !== 0
    const slices = isSmall(look) ? [0, 1, 3] : isTall(look) ? [0, 1, 2, 3, 4] : [0, 1, 2, 3]
    let y = top
    for (const k of slices) {
      const [gap, sh, f, pieces] = SLICES[k]
      y -= gap + sh
      for (const [at, len] of pieces) {
        const pw = Math.max(1, Math.round(len * w))
        const px = flipX ? x + w - Math.round(at * w) - pw : x + Math.round(at * w)
        a.rect(px, y, pw, sh, tone(f))
        if (f < 0.34) a.vline(px + pw - 1, y, sh, C.grey8)
        if (k === 0 && pw >= 6) a.rect(px + 2, y + 1, 2, 1, glow)
      }
    }
    return finish(a)
  }
  const s0 = pick(look, 3, 4, 4, 5, 6, 5)
  const n = pick(look, 3, 3, 4, 4, 4, 4)
  a.rect(x + 2, top - 2, w - 4, 2, C.grey9).rect(x + w - 4, top - 2, 2, 2, C.grey8)
  let y = top - 2
  for (let k = 0; k < n; k++) {
    const s = Math.max(1, s0 - k)
    y -= s + 1 + (k >> 1)
    const sx = cx + 1 - (s >> 1) + (k % 2 && s > 1 ? (look.variant & 2 ? 1 : -1) : 0)
    a.rect(sx, y, s, s, tone(k / n))
    if (s >= 3) a.vline(sx + s - 1, y, s, k / n < 0.34 ? C.grey8 : tone(k / n))
  }
  return finish(a)
}

const EYE = rows('eye', '.ooo.', 'oyKyo', '.ooo.')
const BIG_EYE = rows('bigeye', '..ooo..', '.oyyyo.', 'oyyKyyo', '.oyyyo.', '..ooo..')
const TENDRIL = rows('tendril', '.Pp...', 'P..p..', 'p.....', 'p.....', '.pp...', '...ppp')
const TENDRIL_SMALL = rows('tendrilsmall', '.Pp.', 'p...', '.p..', '..pp')
const HORN = rows('horn', '.a.', 'a..', 'ab.', 'abb', '.bb')

function eldritch(look: Look): Art {
  const w = pick(look, 12, 16, 14, 30, 22, 18)
  const h = pick(look, 8, 10, 26, 13, 34, 30)
  const dir = look.variant & 4 ? -1 : 1
  const horned = look.variant % 2 === 1
  const lean = pick(look, 2, 3, 5, 3, 6, 6) * dir * (horned ? 0.5 : 1)
  const taper = pick(look, 1, 1, 2, 2, 3, 3)
  const hat = pick(look, 8, 10, 12, 14, 14, 14)
  const { a, g, x } = plot(look, w)
  const lit = isLit(look)
  const [band] = accent(look)
  const L = {
    o: C.grey2,
    y: lit ? C.gold5 : C.green4,
    K: lit ? C.red3 : C.gold0,
    p: C.plum2,
    P: C.plum4,
    a: C.grey5,
    b: C.grey3,
  }
  const left = (j: number) => x + Math.round((lean * j) / h) + Math.floor((j * taper) / h)
  const width = (j: number) => w - 2 * Math.floor((j * taper) / h)
  for (let j = 0; j < h; j++) {
    const x0 = left(j)
    const wj = width(j)
    const y = g - 1 - j
    a.hline(x0, y, wj, C.grey4)
      .set(x0, y, C.grey5)
      .hline(x0 + wj - 2, y, 2, C.grey3)
  }
  a.hline(left(0), g - 1, w, C.grey3)
  const small = isSmall(look)
  const tendril = small && w < 16 ? TENDRIL_SMALL : TENDRIL
  const tw = tendril[0].length
  a.stamp(tendril, x - tw, g - tendril.length, L)
  a.stamp(flip(tendril), x + w, g - tendril.length, L)
  if (!small)
    for (let j = 9; j < h - 6; j += 11) {
      const wj = width(j)
      for (let i = -1; i <= wj; i++) {
        const y = g - 1 - j - (i >> 1) * dir
        if (y + 1 < g) a.set(left(j) + i, y, C.plum2).set(left(j) + i, y + 1, C.plum1)
      }
    }
  const mid = (j: number) => left(j) + (width(j) >> 1)
  a.rect(mid(0) - 1, g - 4, 3, 4, C.gold0)
    .set(mid(0) - 1, g - 4, C.grey9)
    .set(mid(0) + 1, g - 4, C.grey9)
    .hline(mid(0) - 2, g - 5, 5, band)
  const topX = left(h - 1)
  const topW = width(h - 1)
  const topY = g - h
  if (horned) {
    a.stamp(BIG_EYE, mid(h - 5) - 3, g - h + (small ? 1 : 2), L)
    if (!small)
      for (let j = h - 14; j > 8; j -= 9) a.stamp(EYE, mid(j) - 2 + ((j >> 1) % 2 ? 2 : -2), g - 1 - j, L)
    if (look.kind === 'Manor') {
      a.stamp(EYE, x + 3, g - 9, L).stamp(EYE, x + w - 7, g - 9, L)
    }
    a.stamp(HORN, topX - 1, topY - 5, L)
    a.stamp(flip(HORN), topX + topW - 2, topY - 5, L)
    a.hline(topX + 2, topY - 1, topW - 4, C.grey5).dots(topX + 3, topY - 2, topW - 6, 3, C.grey4)
    return finish(a)
  }
  a.stamp(EYE, mid(h - 4) - 2, g - h + (small ? 1 : 3), L)
  if (!small)
    for (let j = h - 13; j > 8; j -= 9) a.stamp(EYE, mid(j) - 2 + ((j >> 1) % 2 ? 2 : -2), g - 1 - j, L)
  if (look.kind === 'Manor') {
    a.stamp(EYE, x + 3, g - 9, L).stamp(EYE, x + w - 7, g - 9, L)
  }
  const bend = Math.round(hat * 0.6)
  const c0 = topX + (topW >> 1)
  for (let k = 0; k < hat; k++) {
    const hw = Math.round(((topW >> 1) + 1) * (1 - k / hat)) + (k === 0 ? 1 : 0)
    const shift = k < bend ? Math.round(k * 0.35 * dir) : Math.round((bend * 0.35 - (k - bend) * 0.9) * dir)
    const y = topY - 1 - k
    const c = c0 + shift
    a.hline(c - hw, y, hw * 2 + 1, k === 0 ? band : C.green1)
    if (k > 0) {
      a.set(c - hw, y, C.green2)
      if (hw > 0) a.set(c + hw, y, C.green0)
    }
  }
  return finish(a)
}

export const COSMIC_ERA_HOMES: EraHomes = {
  25: galactic,
  26: dyson,
  27: kardashev2,
  28: kardashev3,
  29: stellar,
  30: nebular,
  31: universal,
  32: multiverse,
  33: transcendent,
  34: eldritch,
}
