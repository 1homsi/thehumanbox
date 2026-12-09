import { Art, C, finish, isLit, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import { dome } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]
const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(v, Math.max(lo, hi)))
const wrap = (v: number, n: number) => ((v % n) + n) % n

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
  return {
    a,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    st: Math.max(1, Math.min(FLOORS[look.kind] ?? 1, Math.floor((H - 16) / 6))),
    H,
    lit: isLit(look),
    flip: side(look) === 0,
  }
}

function pane(a: Art, x: number, y: number, lit: boolean, dead = false) {
  if (dead) {
    a.rect(x, y, 2, 2, C.grey1).set(x, y, C.grey2)
    return
  }
  a.rect(x, y, 2, 2, lit ? C.gold4 : C.blue3).set(x, y, lit ? C.gold5 : C.blue5)
}

function windows(x: number, top: number, w: number, bottom: number, paint: (wx: number, wy: number) => void) {
  for (let f = 0; top + 2 + f * 5 + 2 < bottom; f++)
    for (let i = 2; i + 2 < w; i += 5) paint(x + i, top + 2 + f * 5)
}

const WHITE: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const LIGHT: Ramp = [C.grey9, C.gold5, C.gold4, C.gold3]

function chevron(a: Art, cx: number, base: number, half: number, thick: number, c: number, shade: number) {
  for (let d = 0; d < half; d++)
    for (let t = 0; t < thick; t++) {
      a.set(cx - d, base - half + d + t, c)
      a.set(cx + 1 + d, base - half + d + t, shade)
    }
}

function risingRoof(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, LIGHT)
  const rh = clamp(Math.round(w / 5), 3, 6)
  const gap = clamp(st + 4, 5, 9)
  const h = clamp(st * 6 + 3, 6, H - rh - gap - 1)
  const top = g - h
  wall(a, x, top, w, h, WHITE)
  windows(x, top, w, g - 5, (wx, wy) => pane(a, wx, wy, lit))
  a.rect(cx, g - 5, 3, 5, C.gold3).vline(cx + 2, g - 5, 5, C.gold2)
  for (let i = 2; i + 1 < w - 1; i += 6)
    for (let j = 1; j < gap; j++)
      a.set(x + i, top - j, C.grey9).set(x + i + 1, top - j, j <= gap >> 1 ? C.gold4 : C.gold5)
  slabRoof(a, x - 1, top - gap - rh, w + 2, rh, roof, 2)
  a.hline(x + 1, top - gap, w - 2, C.gold5)
  return finish(a)
}

function chevronStack(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, LIGHT)
  const half = clamp((w >> 1) + 1, 4, 14)
  const n = 3
  const pitch = clamp(Math.round(half * 0.6), 3, 6)
  const h = clamp(st * 6 + 3, 6, H - half - (n - 1) * pitch - 1)
  const bw = Math.min(w, half * 2 - 2)
  const bx = cx + 1 - (bw >> 1)
  wall(a, bx, g - h, bw, h, WHITE)
  windows(bx, g - h, bw, g - 5, (wx, wy) => pane(a, wx, wy, lit))
  a.rect(cx, g - 5, 2, 5, C.gold3)
  const tones: readonly [number, number][] = [
    [roof[0], roof[2]],
    [C.gold5, C.gold4],
    [C.grey9, C.gold5],
  ]
  for (let k = 0; k < n; k++) {
    const hk = Math.max(2, half - k * 2)
    chevron(a, cx, g - h - k * pitch, hk, k === 0 ? 3 : 2, tones[k][0], tones[k][1])
  }
  a.set(cx, g - h - (n - 1) * pitch - half + 3, C.grey9).set(
    cx + 1,
    g - h - (n - 1) * pitch - half + 3,
    C.grey9,
  )
  return finish(a)
}

const BLEACHED: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const DUST = C.tan4

function openHouse(look: Look): Art {
  const { a, w, x, g, cx, st, H, flip } = site(look)
  const roof = roofOf(look, [C.grey8, C.grey7, C.grey6, C.grey5])
  const rh = clamp(Math.round(w / 6), 2, 5)
  const h = clamp(st * 6 + 3, 7, H - rh - 2)
  const top = g - h
  wall(a, x, top, w, h, BLEACHED)
  windows(x, top, w, g - 6, (wx, wy) => pane(a, wx, wy, false, true))
  slabRoof(a, x - 1, top - rh, w + 2, rh, roof, 1)
  for (let i = 3; i < w - 2; i += 7) a.set(x + i, top - rh + 1, 0).set(x + i + 1, top - rh + 1, 0)
  const dx = clamp(cx - 1, x + 1, x + w - 4)
  a.rect(dx, g - 6, 3, 6, C.grey0).hline(dx, g - 6, 3, C.grey2)
  const lx = flip ? dx - 2 : dx + 3
  a.rect(lx, g - 6, 2, 6, C.grey8).vline(lx + (flip ? 0 : 1), g - 6, 6, C.grey6)
  for (let i = -2; i < w + 2; i += 3) a.set(x + i, g - 1, DUST)
  a.vline(x + w - 3, top + 2, 3, C.grey6).set(x + w - 4, top + 5, C.grey6)
  return finish(a)
}

function openDome(look: Look): Art {
  const { a, w, g, cx, st, H, flip } = site(look)
  const [band, bandShade] = accent(look)
  const rr = [3, 4, 5, 6, 7, 8, 9, 10, 12, 14]
  const r = rr.filter((v) => v * 2 <= w + 2 && v <= H - 6).pop() ?? 3
  const drumH = clamp(st * 4, 2, H - r - 4)
  dome(a, cx, g - drumH - r, r, BLEACHED)
  wall(a, cx + 1 - r, g - drumH, r * 2, drumH, BLEACHED, false)
  a.hline(cx + 1 - r, g - drumH - 1, r * 2, band).set(cx + r, g - drumH - 1, bandShade)
  const dw = r >= 5 ? 4 : 2
  const dh = Math.min(drumH + r - 1, r >= 5 ? 7 : 4)
  const dx = cx + 1 - (dw >> 1)
  a.rect(dx, g - dh, dw, dh, C.grey0).hline(dx + 1, g - dh - 1, Math.max(1, dw - 2), C.grey0)
  const lx = flip ? dx - 5 : dx + dw + 1
  a.hline(lx, g - 1, 4, C.grey7).hline(lx, g - 2, 4, C.grey8)
  if (r >= 5) for (const ox of [-r + 2, r - 3]) pane(a, cx + ox, g - drumH - 2, false, true)
  for (let k = 1; k < drumH; k += 4) a.hline(cx + 1 - r, g - drumH + k, 2, DUST)
  return finish(a)
}

const STAIR: Ramp = [C.grey9, C.grey8, C.grey7, C.grey5]
const GUARD = C.gold4
const GUARD_SHADE = C.gold2

function guard(a: Art, x: number, base: number) {
  a.set(x, base - 3, GUARD)
    .set(x, base - 2, GUARD_SHADE)
    .set(x, base - 1, GUARD_SHADE)
  a.set(x + 1, base - 4, C.grey5)
    .set(x + 1, base - 3, C.grey5)
    .set(x + 1, base - 2, C.grey5)
}

function gate(a: Art, cx: number, base: number, h: number, band: number) {
  a.rect(cx - 1, base - h, 4, h, C.gold3).rect(cx, base - h + 1, 2, h - 1, C.grey1)
  a.hline(cx - 2, base - h - 1, 6, band)
  a.vline(cx, base - h + 1, h - 1, C.gold4)
}

function ziggurat(look: Look): Art {
  const { a, w, x, g, cx, st, H } = site(look)
  const [band, bandShade] = accent(look)
  const n = clamp(st + 1, 2, 6)
  const rise = clamp(Math.floor((H - 7) / n), 3, 5)
  const run = clamp(Math.floor(w / (2 * n + 2)), 1, 4)
  for (let s = 0; s < n; s++) {
    const tw = w - s * run * 2
    if (tw < 6) break
    const ty = g - (s + 1) * rise
    a.rect(x + s * run, ty, tw, rise, STAIR[1]).hline(x + s * run, ty, tw, s === n - 1 ? band : STAIR[0])
    a.vline(x + s * run + tw - 1, ty + 1, rise - 1, STAIR[2]).set(x + s * run + tw - 1, ty, bandShade)
    for (let j = 1; j < rise; j += 2) a.hline(cx - 1, ty + j, 4, STAIR[3])
    if (tw >= 10) {
      guard(a, x + s * run + 1, ty)
      guard(a, x + s * run + tw - 3, ty)
    }
  }
  let topS = n - 1
  while (topS > 0 && w - topS * run * 2 < 6) topS--
  gate(a, cx, g - (topS + 1) * rise, 5, band)
  return finish(a)
}

function stairTower(look: Look): Art {
  const { a, w, x, g, st, H, flip } = site(look)
  const [band, bandShade] = accent(look)
  const tw = clamp(Math.round(w * 0.5), 5, 14)
  const th = clamp(st * 6 + 8, 10, H - 7)
  const tx = flip ? x : x + w - tw
  wall(a, tx, g - th, tw, th, STAIR)
  const fl = 6
  const sx0 = flip ? tx + tw : tx - 1
  const dir = flip ? 1 : -1
  const run = clamp(w - tw, 3, 6)
  for (let k = 0; k * fl < th; k++) {
    const base = g - k * fl
    const outward = wrap(k, 2) === 0
    for (let s = 0; s < Math.min(fl, run + 1); s++) {
      const px = outward ? sx0 + dir * (run - s) : sx0 + dir * s
      const py = base - 1 - s
      if (py < g - th) break
      a.set(px, py, STAIR[0]).set(px, py + 1, STAIR[2])
    }
    const ly = base - Math.min(fl, run + 1)
    if (ly > g - th) {
      a.hline(tx, ly, tw, band)
      guard(a, outward ? sx0 : sx0 + dir * run, ly)
    }
  }
  gate(a, tx + (tw >> 1) - 1, g - th, 5, bandShade)
  return finish(a)
}

function dimmingHouse(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, [C.grey6, C.grey5, C.grey4, C.grey3])
  const rh = clamp(Math.round(w / 5), 3, 6)
  const h = clamp(st * 6 + 3, 7, H - rh - 2)
  const top = g - h
  wall(a, x, top, w, h, WHITE)
  const shades = [C.grey1, C.grey2, C.grey3, C.grey5, C.grey7]
  for (let j = 0; j < h; j++) {
    const t = Math.floor((j * 7) / h)
    if (t >= shades.length) continue
    for (let i = 0; i < w; i++) if (t < 2 || wrap(i + j, 2) === 0) a.set(x + i, top + j, shades[t])
  }
  windows(x, top, w, g - 5, (wx, wy) => pane(a, wx, wy, lit && wy > top + h * 0.6, wy < top + h * 0.6))
  a.rect(cx, g - 5, 3, 5, C.gold3)
  slabRoof(a, x - 1, top - rh, w + 2, rh, roof, 2)
  for (let j = 0; j < rh; j++)
    for (let i = 0; i < w + 2; i++)
      if (wrap(i + j, 2) === 0) a.set(x - 1 + i, top - rh + j, j < 2 ? C.plum0 : C.grey1)
  return finish(a)
}

function eatenTower(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const [band, bandShade] = accent(look)
  const tw = clamp(w - 4, 6, 24)
  const th = clamp(st * 6 + 10, 12, H - 2)
  const tx = cx + 1 - (tw >> 1)
  const top = g - th
  wall(a, tx, top, tw, th, WHITE)
  a.hline(tx, g - 2, tw, band).hline(tx, g - 1, tw, bandShade)
  windows(tx, top, tw, g - 5, (wx, wy) => pane(a, wx, wy, lit))
  const blot = clamp(Math.round(th * 0.45), 5, th - 5)
  for (let i = -1; i <= tw; i++) {
    const drip = wrap(i * 7 + look.variant, 5)
    const len = blot + (drip === 0 ? 4 : drip === 3 ? 2 : 0) - (wrap(i, 3) === 1 ? 1 : 0)
    for (let j = 0; j < len; j++)
      a.set(tx + i, top - 2 + j, j > len - 3 ? C.plum1 : j === 0 ? C.plum2 : C.plum0)
  }
  for (const [ox, oy] of [
    [-3, 1],
    [tw + 1, 3],
    [2, -4],
    [tw - 3, -3],
  ] as const)
    a.set(tx + ox, top + oy, C.plum0).set(tx + ox + 1, top + oy, C.plum1)
  a.rect(cx, g - 5, 3, 3, C.gold3)
  return finish(a)
}

const HALO = C.gold5
const HALO_SHADE = C.gold4

function frameHouse(look: Look): Art {
  const { a, w, x, g, cx, st, H } = site(look)
  const roof = roofOf(look, LIGHT)
  const half = clamp((w >> 1) + 1, 4, 12)
  const rh = half
  const h = clamp(st * 6 + 3, 6, H - rh - 3)
  const top = g - h
  a.vline(x, top, h, C.grey9).vline(x + w - 1, top, h, HALO_SHADE)
  a.hline(x, top, w, HALO).hline(x, g - 1, w, C.grey9)
  for (let d = 0; d < half; d++) {
    const px = Math.round((d * (w >> 1)) / half)
    a.set(cx - px, top - rh + d + 1, HALO).set(cx + 1 + px, top - rh + d + 1, HALO_SHADE)
    if (d > 0) a.set(cx - px + 1, top - rh + d + 1, roof[1]).set(cx + px, top - rh + d + 1, roof[2])
  }
  a.set(cx, top - rh - 1, C.grey9).set(cx + 1, top - rh - 1, C.grey9)
  return finish(a)
}

function hoodArch(look: Look): Art {
  const { a, w, g, cx, st, H } = site(look)
  const [band, bandShade] = accent(look)
  const half = clamp(w >> 1, 4, 12)
  const h = clamp(st * 6 + half + 4, half + 5, H - 3)
  const legs = h - half
  for (let j = 0; j < legs; j++) {
    a.set(cx - half + 1, g - 1 - j, C.grey9).set(cx - half + 2, g - 1 - j, HALO)
    a.set(cx + half, g - 1 - j, HALO_SHADE).set(cx + half - 1, g - 1 - j, HALO)
  }
  for (let d = 0; d < half; d++) {
    const y = g - legs - 1 - d
    const off = Math.round((half - 1) * (1 - Math.sqrt(1 - ((d + 1) / half) ** 2)))
    a.set(cx - half + 1 + off, y, C.grey9).set(cx - half + 2 + off, y, HALO)
    a.set(cx + half - off, y, HALO_SHADE).set(cx + half - 1 - off, y, HALO)
  }
  a.rect(cx, g - h - 1, 2, 2, C.grey9)
  a.hline(cx - half - 1, g - 1, half * 2 + 4, band)
    .hline(cx - half - 1, g - 2, 2, bandShade)
    .hline(cx + half + 1, g - 2, 2, bandShade)
  return finish(a)
}

const FIELD: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const BOULDER: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const MOUND = C.green2

function longStone(look: Look): Art {
  const { a, w, x, g, st, H, flip } = site(look)
  const roof = roofOf(look, [C.grey5, C.grey4, C.grey3, C.grey2])
  const h = clamp(st * 2 + 4, 5, Math.min(12, H - 8))
  const rh = clamp(Math.round(w / 6) + 1, 3, 6)
  const top = g - h
  wall(a, x, top, w, h, FIELD)
  for (let j = top + 2; j < g - 1; j += 3)
    for (let i = wrap(j, 2) * 2; i < w - 1; i += 4) a.hline(x + i, j, 2, FIELD[2])
  slabRoof(a, x - 2, top - rh, w + 4, rh, roof, 1)
  for (let i = 3; i + 2 < w; i += 6) a.rect(x + i, top + 1, 2, 1, C.grey1)
  a.rect(flip ? x + 1 : x + w - 4, g - 4, 3, 4, C.grey1)
  for (const s of [-1, 1]) {
    const mx = s < 0 ? x - 5 : x + w + 1
    a.hline(mx, g - 1, 4, MOUND).hline(mx + (s < 0 ? 2 : 0), g - 2, 2, MOUND)
  }
  a.rect(flip ? x + w + 1 : x - 4, g - 3, 3, 2, BOULDER[1]).set(flip ? x + w + 1 : x - 4, g - 3, BOULDER[0])
  return finish(a)
}

function tetheredHut(look: Look): Art {
  const { a, w, g, cx, st, H } = site(look)
  const roof = roofOf(look, [C.green3, C.green2, C.green1, C.green0])
  const bw = clamp(w - 2, 6, 40)
  const bx = cx + 1 - (bw >> 1)
  const h = clamp(st * 2 + 4, 4, Math.min(11, H - 10))
  const rh = clamp(Math.round(bw / 4), 3, 7)
  const top = g - h
  wall(a, bx, top, bw, h, BOULDER)
  for (let j = top + 1; j < g - 1; j += 2)
    for (let i = wrap(j, 3); i < bw - 1; i += 3) a.set(bx + i, j, BOULDER[2])
  for (let j = 0; j < rh; j++) {
    const inset = Math.max(0, Math.round(((rh - 1 - j) * bw) / (rh * 3)))
    a.hline(
      bx - 1 + inset,
      top - rh + j,
      bw + 2 - inset * 2,
      j === 0 ? roof[0] : j === rh - 1 ? roof[3] : wrap(j, 2) ? roof[1] : roof[2],
    )
  }
  a.rect(cx, g - 4, 2, 4, C.grey1)
  const ropeTop = top - rh + 1
  for (const s of [-1, 1]) {
    const ax = s < 0 ? bx + 1 : bx + bw - 2
    const sx = s < 0 ? bx - 5 : bx + bw + 4
    const len = g - 1 - ropeTop
    for (let j = 0; j <= len; j++) {
      const px = Math.round(ax + ((sx - ax) * j) / len)
      a.set(px, ropeTop + j, C.tan2)
    }
    a.vline(sx, g - 3, 3, C.tan0).set(sx, g - 4, C.tan3)
  }
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  ascended: (look) => pick(look, [risingRoof, chevronStack])(look),
  the_abandoned: (look) => pick(look, [openHouse, openDome])(look),
  gatekeepers: (look) => pick(look, [ziggurat, stairTower])(look),
  light_eaters: (look) => pick(look, [dimmingHouse, eatenTower])(look),
  hollow_saints: (look) => pick(look, [frameHouse, hoodArch])(look),
  earthbound: (look) => pick(look, [longStone, tetheredHut])(look),
}
