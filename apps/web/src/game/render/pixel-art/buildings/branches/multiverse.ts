import { Art, C, finish, flatRoof, isLit, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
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
  a.rect(x, y, 2, 2, lit ? C.gold4 : C.blue2).set(x, y, lit ? C.gold5 : C.blue4)
}

function peak(a: Art, x: number, base: number, w: number, r: Ramp): number {
  const h = (w + 1) >> 1
  for (let j = 0; j < h; j++) {
    const half = Math.max(1, Math.round(((j + 1) * w) / (2 * h)))
    const mid = x + (w >> 1)
    for (let i = -half; i < half; i++) {
      const px = mid + i
      if (px < x || px >= x + w) continue
      a.set(px, base - h + j, j === 0 ? r[0] : j === h - 1 ? r[3] : i < 0 ? r[1] : r[2])
    }
  }
  return h
}

const SAND: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const TEAL: Ramp = [C.blue5, C.blue4, C.blue3, C.blue2]
const MERCHANT_ROOF: Ramp = [C.plum4, C.plum3, C.plum2, C.plum1]
const ELSEWHERE: readonly Ramp[] = [
  [C.red4, C.red3, C.red2, C.red1],
  [C.green4, C.green3, C.green2, C.green1],
  [C.tan5, C.tan4, C.tan3, C.tan2],
  [C.grey9, C.grey8, C.grey7, C.grey6],
]

function portal(a: Art, x: number, g: number, inside: Ramp, frame: number, frameShade: number) {
  a.rect(x, g - 9, 5, 9, frame).vline(x + 4, g - 9, 9, frameShade)
  a.rect(x + 1, g - 8, 3, 8, C.plum1)
  a.rect(x + 1, g - 4, 3, 4, inside[1]).set(x + 3, g - 4, inside[2])
  a.hline(x + 1, g - 6, 3, inside[0]).set(x + 2, g - 7, inside[0])
  a.set(x + 2, g - 2, C.grey1)
}

function portalRow(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, MERCHANT_ROOF)
  const [band, bandShade] = accent(look)
  const rh = clamp(Math.round(w / 5), 3, 6)
  const h = clamp(st * 6 + 4, 7, H - rh - 2)
  const top = g - h
  const half = w >> 1
  wall(a, x, top, half, h, SAND)
  wall(a, x + half, top, w - half, h, TEAL)
  a.vline(x + half, top, h, C.plum4)
  for (let f = 0; f * 6 + 8 < h; f++)
    for (let i = 1; i + 2 < w; i += 5) {
      const wx = x + i
      if (Math.abs(wx - cx) < 3) continue
      pane(a, wx, top + 2 + f * 6, lit)
    }
  a.rect(cx, g - 5, 3, 5, C.plum2)
    .vline(cx + 1, g - 5, 5, C.plum4)
    .set(cx + 2, g - 3, C.gold5)
  slabRoof(a, x - 1, top - rh, w + 2, rh, roof, 2)
  const k = wrap(look.variant >> 1, ELSEWHERE.length)
  portal(a, x - 6, g, ELSEWHERE[k], band, bandShade)
  portal(a, x + w + 1, g, ELSEWHERE[wrap(k + (flip ? 1 : 2), ELSEWHERE.length)], band, bandShade)
  return finish(a)
}

function doorTower(look: Look): Art {
  const { a, w, x, g, st, H, flip } = site(look)
  const roof = roofOf(look, MERCHANT_ROOF)
  const [band] = accent(look)
  const fh = 7
  const n = clamp(st, 1, Math.floor((H - 4) / fh))
  const h = n * fh + 2
  const top = g - h
  const tw = clamp(w, 8, 30)
  const tx = x + ((w - tw) >> 1)
  wall(a, tx, top, tw, h, flip ? TEAL : SAND)
  a.rect(tx + (tw >> 1), top + 1, tw - (tw >> 1), h - 2, flip ? SAND[1] : TEAL[1])
  flatRoof(a, tx - 1, top - 2, tw + 2, 2, roof)
  const doors = Math.max(1, Math.floor((tw - 2) / 6))
  for (let f = 0; f < n; f++) {
    const fy = g - 1 - f * fh
    if (f > 0) a.hline(tx - 1, fy + 1, tw + 2, band)
    for (let d = 0; d < doors; d++) {
      const dx = tx + 2 + d * Math.floor((tw - 4) / doors) + ((Math.floor((tw - 4) / doors) - 3) >> 1)
      const inside = ELSEWHERE[wrap(f + d + (look.variant >> 1), ELSEWHERE.length)]
      a.rect(dx - 1, fy - 5, 5, 6, C.gold3)
        .rect(dx, fy - 4, 3, 5, inside[1])
        .vline(dx + 2, fy - 4, 5, inside[2])
      a.set(dx + 1, fy - 2, C.grey1)
    }
  }
  const lx = flip ? tx - 3 : tx + tw + 1
  for (let y = top; y < g; y++) a.set(lx, y, C.tan1).set(lx + 2, y, C.tan1)
  for (let y = top + 1; y < g; y += 2) a.set(lx + 1, y, C.tan2)
  return finish(a)
}

const SICK: Ramp = [C.green5, C.green4, C.green3, C.green2]
const TALLY = C.red2

function clone(
  a: Art,
  x: number,
  base: number,
  ww: number,
  wh: number,
  roof: Ramp,
  body: Ramp,
  lit: boolean,
  n: number,
) {
  wall(a, x, base - wh, ww, wh, body, false)
  const rh = peak(a, x - 1, base - wh, ww + 2, roof)
  const dx = x + (ww >> 1) - 1
  a.rect(dx, base - 3, 2, 3, C.tan1)
  if (wh >= 5 && ww >= 6) pane(a, x + 1, base - wh + 1, lit)
  for (let t = 0; t < Math.min(n, 3); t++) a.vline(x + ww - 2 - t, base - wh + 1, 2, TALLY)
  return rh
}

function cloneRows(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const roof = roofOf(look, [C.grey7, C.grey6, C.grey5, C.grey4])
  const ww = w < 14 ? w - 2 : 6
  const wh = 5
  const unit = wh + ((ww + 3) >> 1) + 1
  const n = Math.max(1, Math.floor((w + 1) / (ww + 2)))
  const rows = clamp(st, 1, Math.floor(H / unit))
  const span = n * (ww + 2) - 2
  const x0 = x + ((w - span) >> 1)
  for (let r = 0; r < rows; r++) {
    const base = g - r * unit
    if (r > 0) a.hline(x0 - 1, base, span + 2, C.grey5)
    for (let k = 0; k < n; k++) clone(a, x0 + k * (ww + 2), base, ww, wh, roof, SICK, lit, k + r + 1)
  }
  return finish(a)
}

function cloneEcho(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.grey7, C.grey6, C.grey5, C.grey4])
  const ww = clamp(w - 6, 6, 24)
  const echoes = 3
  const off = 4
  const rh = (ww + 3) >> 1
  const wh = clamp(st * 6 + 2, 5, H - rh - off * (echoes - 1) - 1)
  const fade: readonly Ramp[] = [
    [C.grey6, C.grey5, C.grey4, C.grey3],
    [C.grey8, C.grey7, C.grey6, C.grey5],
    SICK,
  ]
  const dir = flip ? 1 : -1
  const x0 = x + ((w - ww) >> 1) - dir * off
  for (let e = 0; e < echoes; e++) {
    const back = echoes - 1 - e
    const ex = x0 + dir * off * back
    const base = g - off * back
    wall(a, ex, base - wh, ww, wh, fade[e], false)
    peak(a, ex - 1, base - wh, ww + 2, e === echoes - 1 ? roof : fade[e])
    for (let f = 0; f * 6 + 4 < wh; f++)
      for (let i = 1; i + 2 < ww; i += 5)
        pane(a, ex + i, base - wh + 1 + f * 6, lit && e === echoes - 1, e < echoes - 1)
    a.rect(ex + (ww >> 1) - 1, base - 3, 2, 3, C.tan1)
  }
  const fx = x0
  for (let t = 0; t < Math.min(5, ww - 2); t++) a.vline(fx + 1 + t, g - 3, 2, TALLY)
  if (ww >= 7) a.set(fx + 1, g - 2, TALLY).set(fx + 3, g - 3, TALLY)
  return finish(a)
}

const BRIGHT: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const DARK: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]

function seam(a: Art, x: number, y: number, h: number, lit: boolean) {
  for (let j = 0; j < h; j++) {
    const jag = wrap(j, 4) === 1 ? 1 : wrap(j, 4) === 3 ? -1 : 0
    a.set(x + jag, y + j, C.plum5).set(x + 1 + jag, y + j, lit ? C.grey9 : C.plum4)
  }
}

function halves(a: Art, x: number, y: number, w: number, h: number) {
  const half = w >> 1
  a.rect(x, y, half, h, BRIGHT[1]).vline(x, y, h, BRIGHT[0]).hline(x, y, half, BRIGHT[2])
  a.rect(x + half, y, w - half, h, DARK[1])
    .vline(x + w - 1, y, h, DARK[2])
    .hline(x + half, y, w - half, DARK[0])
}

function merlons(a: Art, x: number, y: number, w: number, c: number, shade: number) {
  for (let i = 0; i < w; i++) if (wrap(i, 4) < 2) a.set(x + i, y, i < w >> 1 ? c : shade).set(x + i, y + 1, c)
}

function bastion(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const [band, bandShade] = accent(look)
  const h = clamp(st * 4 + 5, 7, H - 6)
  halves(a, x, g - h, w, h)
  merlons(a, x, g - h - 2, w, band, bandShade)
  for (let i = 2; i + 1 < w; i += 4)
    if (Math.abs(x + i - cx) > 2) a.vline(x + i, g - h + 3, 2, i < w >> 1 ? C.grey4 : C.grey6)
  if (st >= 3 && w >= 14) {
    const kw = clamp(Math.round(w * 0.4), 6, 14)
    const kh = clamp(st * 3, 6, H - h - 4)
    const kx = cx + 1 - (kw >> 1)
    halves(a, kx, g - h - kh, kw, kh)
    merlons(a, kx, g - h - kh - 2, kw, band, bandShade)
  }
  const gx = flip ? x + 1 : x + w - 4
  a.rect(gx, g - 4, 3, 4, C.grey0).hline(gx, g - 4, 3, band)
  seam(a, cx, g - h - 5, h + 5, lit)
  return finish(a)
}

function seamTower(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const [band, bandShade] = accent(look)
  const tw = clamp(Math.round(w * 0.45), 6, 12)
  const th = clamp(st * 6 + 10, 12, H - 3)
  const tx = flip ? x + w - tw : x
  halves(a, tx, g - th, tw, th)
  for (let j = 0; j < 3; j++) a.hline(tx - 1 + j, g - th - 1 - j, tw + 2 - 2 * j, j === 0 ? band : bandShade)
  for (let y = g - th + 4; y + 2 < g - 4; y += 5) a.vline(tx + (tw >> 1) - 1, y, 2, lit ? C.gold5 : C.grey4)
  a.rect(tx + (tw >> 1) - 1, g - 4, 2, 4, C.grey0)
  const rest = w - tw
  if (rest >= 4) {
    const lx = flip ? x : x + tw
    const lh = clamp(Math.round(th * 0.35), 4, 9)
    halves(a, lx, g - lh, rest, lh)
    merlons(a, lx, g - lh - 2, rest, band, bandShade)
  }
  const sx = flip ? tx - 3 : tx + tw + 1
  const sh = clamp(Math.round(th * 0.8), 8, H - 2)
  seam(a, Math.max(x - 4, Math.min(x + w + 2, sx)), g - sh, sh, lit)
  return finish(a)
}

const WORLDS: readonly Ramp[] = [
  [C.red3, C.red2, C.red1, C.red0],
  [C.tan3, C.tan2, C.tan1, C.tan0],
  [C.tan5, C.tan4, C.tan3, C.tan2],
  [C.grey6, C.grey5, C.grey4, C.grey3],
  [C.green3, C.green2, C.green1, C.green0],
]

function slices(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const roof = roofOf(look, [C.grey5, C.grey4, C.grey3, C.grey2])
  const n = clamp(Math.floor(w / 6), 2, 7)
  const gap = 2
  const sw = Math.max(3, Math.floor((w - (n - 1) * gap) / n))
  const span = n * sw + (n - 1) * gap
  const x0 = x + ((w - span) >> 1)
  const base = clamp(st * 6 + 3, 6, H - 9)
  for (let k = 0; k < n; k++) {
    const sx = x0 + k * (sw + gap)
    const ramp = WORLDS[wrap(k + (look.variant >> 1), WORLDS.length)]
    const lift = k % 2 === 1 ? 2 : 0
    const sh = clamp(base + wrap(k * 5 + look.variant, 5) - 2, 5, H - 6)
    const bottom = g - lift
    wall(a, sx, bottom - sh, sw, sh, ramp, false)
    for (let j = bottom - sh; j < bottom; j += 3) a.set(wrap(j, 2) ? sx : sx + sw - 1, j, 0)
    if (sw >= 3)
      for (let y = bottom - sh + 2; y + 2 < bottom - 1; y += 6)
        pane(a, sx + ((sw - 2) >> 1), y, lit && k === 0)
    if (k % 2 === 0) slabRoof(a, sx, bottom - sh - 3, sw, 3, roof, 0, false)
    else a.hline(sx, bottom - sh - 1, sw, roof[1])
    if (lift) a.hline(sx, g - 1, sw, C.grey3)
  }
  return finish(a)
}

function shards(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.grey5, C.grey4, C.grey3, C.grey2])
  const hw = Math.max(4, (w >> 1) - 1)
  const rh = clamp(hw >> 1, 2, 6)
  const lowH = clamp(st * 3 + 3, 4, (H >> 1) - 2)
  const upH = clamp(st * 3 + 2, 3, (H >> 1) - rh - 2)
  const pull = clamp(Math.round(w / 10), 1, 3)
  const k0 = wrap(look.variant >> 1, WORLDS.length)
  const lx = cx + 1 - hw - 1
  const rx = cx + 2
  wall(a, lx, g - lowH, hw, lowH, WORLDS[k0], false)
  wall(a, rx, g - lowH, hw, lowH, WORLDS[wrap(k0 + 1, WORLDS.length)], false)
  const ux = lx - pull
  const vx = rx + pull
  const uy = g - lowH - 2 - pull - upH
  wall(a, ux, uy, hw, upH, WORLDS[wrap(k0 + 2, WORLDS.length)], false)
  wall(a, vx, uy - 1, hw, upH, WORLDS[wrap(k0 + 3, WORLDS.length)], false)
  slabRoof(a, ux - 1, uy - rh, hw + 1, rh, roof, 1, false)
  slabRoof(a, vx, uy - 1 - rh - 1, hw + 1, rh, roof, 1, false)
  pane(a, ux + 1, uy + 1, lit)
  pane(a, vx + hw - 3, uy, lit)
  const dx = flip ? lx + 1 : rx + hw - 4
  a.rect(dx, g - 4, 3, 4, C.grey1)
  for (const [px, py] of [
    [cx, uy - 2],
    [cx + 1, g - lowH - 4],
  ] as const)
    a.set(px, py, C.grey6)
  return finish(a)
}

const MIRROR: Ramp = [C.grey9, C.blue5, C.grey8, C.grey6]
const VIOLET: Ramp = [C.plum4, C.plum3, C.plum2, C.plum1]

function chapel(
  a: Art,
  x: number,
  g: number,
  cw: number,
  h: number,
  body: Ramp,
  roof: Ramp,
  spireRight: boolean,
  lit: boolean,
) {
  wall(a, x, g - h, cw, h, body, false)
  const rh = peak(a, x - 1, g - h, cw + 2, roof)
  const sx = spireRight ? x + cw - 3 : x
  const sh = Math.min(h + rh + 4, h + rh + 8)
  a.rect(sx, g - sh, 3, sh - h, body[2])
    .set(sx + 1, g - sh - 1, roof[0])
    .set(sx + 1, g - sh - 2, roof[0])
  const ax = x + (cw >> 1) - 1
  if (h >= 7) a.rect(ax, g - h + 2, 2, 3, lit ? C.gold5 : C.plum0).set(ax, g - h + 1, body[2])
  a.rect(ax, g - 3, 2, 3, C.grey1)
}

function twinChapels(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const roof = roofOf(look, VIOLET)
  const cw = Math.max(4, (w - 1) >> 1)
  const h = clamp(st * 4 + 5, 5, H - ((cw + 3) >> 1) - 10)
  chapel(a, x, g, cw, h, VIOLET, roof, true, lit)
  chapel(a, x + w - cw, g, cw, h, MIRROR, roof, false, lit)
  for (let y = g - h - 3; y < g; y++) a.set(x + cw, y, C.grey9)
  if (w - 2 * cw > 1) for (let y = g - h - 3; y < g; y++) a.set(x + w - cw - 1, y, C.blue5)
  return finish(a)
}

function hourglass(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, VIOLET)
  const cw = clamp(w - 4, 6, Math.min(28, H - 12))
  const rh = (cw + 3) >> 1
  const h = clamp(st * 3 + 4, 4, Math.floor((H - 2 * rh) / 2))
  const bx = cx + 1 - (cw >> 1)
  wall(a, bx, g - h, cw, h, VIOLET, false)
  peak(a, bx - 1, g - h, cw + 2, roof)
  const mid = g - h - rh
  for (let j = 0; j < rh; j++) {
    const yy = mid - j
    const half = Math.max(1, Math.round(((j + 1) * (cw + 2)) / (2 * rh)))
    for (let i = -half; i < half; i++)
      a.set(cx + 1 + i, yy, j === rh - 1 ? MIRROR[3] : i < 0 ? MIRROR[1] : MIRROR[2])
  }
  wall(a, bx, mid - rh - h + 1, cw, h, MIRROR, false)
  const ax = cx
  a.rect(ax, g - 3, 2, 3, C.grey1)
  a.rect(ax, mid - rh - h + 2, 2, 2, lit ? C.gold5 : C.plum1)
  if (h >= 7)
    for (const wx of [bx + 1, bx + cw - 3]) {
      pane(a, wx, g - h + 2, lit)
      a.set(wx, mid - rh - h + 3, C.plum2)
    }
  a.hline(cx - 1, mid, 4, C.grey9)
  return finish(a)
}

const SOOT: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const CUT = C.tan5
const CUT_SHADE = C.tan4

function slantStump(look: Look): Art {
  const { a, w, x, g, st, H, flip } = site(look)
  const roof = roofOf(look, [C.red3, C.red2, C.red1, C.red0])
  const hiH = clamp(st * 6 + 6, 8, H - 4)
  const loH = clamp(Math.round(hiH * 0.35), 3, hiH - 2)
  for (let i = 0; i < w; i++) {
    const t = w === 1 ? 0 : i / (w - 1)
    const hh = Math.round(flip ? loH + (hiH - loH) * t : hiH - (hiH - loH) * t)
    const px = x + i
    a.vline(px, g - hh, hh, i === w - 1 ? SOOT[2] : i === 0 ? SOOT[0] : SOOT[1])
    a.set(px, g - hh, CUT).set(px, g - hh + 1, CUT_SHADE)
  }
  for (let f = 0; f * 6 + 4 < hiH; f++)
    for (let i = 2; i + 2 < w; i += 5) {
      const t = i / (w - 1)
      const hh = Math.round(flip ? loH + (hiH - loH) * t : hiH - (hiH - loH) * t)
      const wy = g - 4 - f * 6
      if (wy - 1 > g - hh + 2) pane(a, x + i, wy - 1, false, true)
    }
  const px = flip ? x - 6 : x + w + 1
  for (let j = 0; j < 3; j++) a.hline(px + j, g - 1 - j, 5 - j, j === 0 ? roof[2] : roof[1])
  a.rect(flip ? x + w - 4 : x + 1, g - 4, 3, 4, C.grey0)
  return finish(a)
}

function stumpRow(look: Look): Art {
  const { a, w, x, g, st, H, flip } = site(look)
  const roof = roofOf(look, [C.red3, C.red2, C.red1, C.red0])
  const [band] = accent(look)
  const n = clamp(Math.floor((w + 2) / 7), 1, 5)
  const sw = Math.max(3, Math.floor((w - (n - 1) * 2) / n))
  const tallest = clamp(st * 5 + 5, 6, H - 3)
  for (let k = 0; k < n; k++) {
    const sx = x + k * (sw + 2)
    const sh = clamp(tallest - wrap(k * 3 + (flip ? 1 : 0), n + 1) * 2, 3, tallest)
    a.rect(sx, g - sh, sw, sh, SOOT[1])
      .vline(sx, g - sh, sh, SOOT[0])
      .vline(sx + sw - 1, g - sh, sh, SOOT[2])
    a.hline(sx, g - sh, sw, CUT).hline(sx, g - sh + 1, sw, CUT_SHADE)
    for (let y = g - sh + 4; y < g - 1; y += 5) a.hline(sx, y, sw, SOOT[3])
    if (sw >= 4) a.rect(sx + 1, g - 3, 2, 3, C.grey0)
    a.set(sx + sw - 2, g - sh + 1, band)
  }
  const rx = flip ? x - 6 : x + w + 1
  peak(a, rx, g, 5, roof)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  branch_merchants: (look) => pick(look, [portalRow, doorTower])(look),
  the_duplicated: (look) => pick(look, [cloneRows, cloneEcho])(look),
  worldline_wardens: (look) => pick(look, [bastion, seamTower])(look),
  lost_between: (look) => pick(look, [slices, shards])(look),
  many_selves: (look) => pick(look, [twinChapels, hourglass])(look),
  pruned_branches: (look) => pick(look, [slantStump, stumpRow])(look),
}
