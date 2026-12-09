import { Art, C, finish, flatRoof, isLit, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import { dome, steps } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]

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
  tall: boolean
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
  const st = Math.max(1, Math.min(FLOORS[look.kind] ?? 1, Math.floor((H - 16) / 6)))
  return {
    a,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    st,
    H,
    lit: isLit(look),
    flip: side(look) === 0,
    tall: look.kind === 'Apartment' || look.kind === 'Skyscraper',
  }
}

const RADII = [2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 20]
const radius = (n: number) => RADII.filter((r) => r <= Math.max(2, n)).pop() ?? 2

function pane(a: Art, x: number, y: number, w: number, h: number, lit: boolean): Art {
  return a.rect(x, y, w, h, lit ? C.gold4 : C.blue2).hline(x, y, w, lit ? C.gold5 : C.blue4)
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

const GOLD: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const MARBLE: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]

function hovel(a: Art, x: number, g: number, w: number) {
  if (w < 3) return
  a.rect(x, g - 4, w, 4, C.tan1)
    .hline(x, g - 4, w, C.tan2)
    .vline(x + w - 1, g - 3, 3, C.tan0)
    .vline(x + (w >> 1), g - 2, 2, C.grey1)
}

function sunPalace(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const [band, bandShade] = accent(look)
  const hw = w >= 14 ? Math.min(7, Math.max(4, Math.round(w * 0.22))) : 0
  const pw = w - hw * 2
  const px = x + hw
  const rh = w >= 22 ? 5 : 4
  const dr = w >= 22 ? 4 : 3
  const ph = Math.max(7, Math.min(st * 6 + 4, H - rh - dr - 4))
  wall(a, px, g - ph, pw, ph, MARBLE, false)
  for (let f = 0; f < st && g - ph + 3 + f * 6 < g - 7; f++)
    for (let i = 2; i < pw - 3; i += 4) {
      if (Math.abs(px + i - cx) < 2) continue
      pane(a, px + i, g - ph + 3 + f * 6, 2, 4, lit).set(px + i, g - ph + 2 + f * 6, C.gold3)
    }
  a.rect(cx - 1, g - 6, 4, 6, C.gold2)
    .hline(cx - 1, g - 6, 4, C.gold4)
    .vline(cx + 1, g - 5, 5, C.gold1)
  a.hline(px, g - ph, pw, band).hline(px, g - ph + 1, pw, bandShade)
  slabRoof(a, x - 2, g - ph - rh, w + 4, rh, GOLD, 2)
  if (hw) {
    a.vline(x - 1, g - ph, ph, C.gold3).vline(x + w, g - ph, ph, C.gold2)
    hovel(a, x + 1, g, hw - 2)
    hovel(a, x + w - hw + 1, g, hw - 2)
  }
  dome(a, cx, g - ph - rh - dr + 1, dr, GOLD)
  a.vline(cx, g - ph - rh - dr - 2, 3, C.gold5).set(cx + 1, g - ph - rh - dr - 1, band)
  return finish(a)
}

function stiltPalace(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const [band, bandShade] = accent(look)
  const lh = 7
  const rh = 3
  const ph = Math.max(6, Math.min(st * 5 + 3, H - lh - rh - 6))
  const y0 = g - lh - ph
  const cols: number[] = []
  const n = Math.max(2, Math.round(w / 9) + 1)
  for (let k = 0; k < n; k++) cols.push(x + Math.round((k * (w - 2)) / (n - 1)))
  for (let k = 0; k + 1 < n; k++) {
    const gap = cols[k + 1] - cols[k] - 2
    if (gap >= 4) hovel(a, cols[k] + 2 + ((gap - Math.min(gap - 1, 5)) >> 1), g, Math.min(gap - 1, 5))
  }
  for (const c of cols) a.rect(c, g - lh, 2, lh, C.grey8).vline(c + 1, g - lh, lh, C.grey6)
  a.hline(x - 1, g - lh - 1, w + 2, C.gold3).hline(x - 1, g - lh, w + 2, C.gold2)
  wall(a, x, y0, w, ph - 1, MARBLE, false)
  for (let f = 0; f * 5 + 2 < ph - 3; f++)
    for (let i = 2; i < w - 2; i += 3) pane(a, x + i, y0 + 1 + f * 5, 1, 3, lit)
  a.hline(x, y0 + ph - 3, w, band).hline(x, y0 + ph - 2, w, bandShade)
  slabRoof(a, x - 2, y0 - rh, w + 4, rh, GOLD, 1)
  const sx = flip ? x + 2 : x + w - 4
  a.vline(sx, y0 - rh - 4, 4, C.gold4).set(sx, y0 - rh - 5, C.gold5)
  a.vline(cx, y0 - rh - 3, 3, C.gold3).hline(cx - 1, y0 - rh - 4, 3, C.gold5)
  return finish(a)
}

const PANEL: Ramp = [C.blue4, C.blue2, C.blue1, C.blue0]

function shack(a: Art, x: number, g: number, w: number, h: number, k: number, roof: Ramp) {
  const tin = k % 2 === 0
  a.rect(x, g - h, w, h, tin ? C.grey6 : C.red3)
    .vline(x + w - 1, g - h, h, tin ? C.grey5 : C.red2)
    .hline(x - 1, g - h - 1, w + 1, roof[1])
    .set(x + w - 1, g - h - 1, roof[2])
  for (let i = x + 1; i < x + w - 1; i += 2) a.set(i, g - h + 1, tin ? C.grey5 : C.red2)
  const d = k % 3 === 1 ? x + 1 : x + w - 3
  if (h >= 4) a.vline(d, g - 3, 3, C.grey1)
}

function canopy(a: Art, x: number, bottom: number, w: number, rise: number, flip: boolean) {
  for (let i = 0; i < w; i++) {
    const lift = Math.round(((flip ? w - 1 - i : i) * rise) / Math.max(1, w - 1))
    const y = bottom - 3 - lift
    for (let j = 0; j < 3; j++)
      a.set(x + i, y + j, j === 0 ? PANEL[0] : i % 4 === 0 ? PANEL[0] : PANEL[j === 1 ? 1 : 2])
    a.set(x + i, y + 3, C.grey5)
  }
}

function arrayCanopy(look: Look): Art {
  const { a, w, x, g, st, flip } = site(look)
  const roof = roofOf(look, ROOF_TIN)
  const lv = Math.max(1, st)
  for (let l = 0; l < lv; l++) {
    const yg = g - l * 6
    if (l > 0) a.hline(x - 1, yg, w + 2, C.tan1).hline(x - 1, yg - 0, w + 2, C.tan1)
    let sx = x + ((l * 3) % 4)
    let k = l
    while (sx + 4 <= x + w) {
      const sw = Math.min(5 + (k % 3), x + w - sx)
      if (sw >= 4) shack(a, sx, yg, sw, 4, k, roof)
      sx += sw + 2
      k++
    }
    if (l > 0) for (const px of [x - 1, x + w]) a.vline(px, yg + 1, 5, C.grey4)
  }
  const bottom = g - lv * 6 - 1
  const rise = Math.min(4, w >> 3)
  for (const px of [x - 2, x + (w >> 1), x + w + 1]) a.vline(px, bottom, g - bottom, C.grey4)
  canopy(a, x - 3, bottom, w + 6, rise, flip)
  return finish(a)
}

function table(a: Art, x: number, g: number, flip: boolean) {
  for (let i = 0; i < 8; i++) {
    const y = g - 4 - ((flip ? 7 - i : i) >> 1)
    a.set(x + i, y - 1, i % 3 === 0 ? PANEL[0] : PANEL[1])
      .set(x + i, y, PANEL[2])
      .set(x + i, y + 1, C.grey6)
  }
  a.vline(x + 3, g - 3, 3, C.grey5).vline(x + 4, g - 3, 3, C.grey4)
}

function panelRows(look: Look): Art {
  const { a, w, x, g, st, flip } = site(look)
  const roof = roofOf(look, ROOF_TIN)
  const tw = Math.max(6, Math.min(w - 4, 10 + st))
  const tx = flip ? x + w - tw : x
  let y = g
  for (let l = 0; l < st; l++) {
    const lw = Math.max(5, tw - ((l * 5) % 7) - (l ? 2 : 0))
    const lx = tx + (l % 2 ? tw - lw : 0)
    shack(a, lx, y, lw, 5, l, roof)
    if (l + 1 < st) a.vline(lx + (l % 2 ? 0 : lw - 1), y - 11, 6, C.tan2)
    y -= 6
  }
  table(a, tx + 1, y + 1, flip)
  for (let px = flip ? x - 2 : tx + tw + 1; flip ? px + 8 <= tx - 1 : px + 8 <= x + w + 3; px += 9)
    table(a, px, g, flip)
  return finish(a)
}

const ROOF_TIN: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const SANDSTONE: Ramp = [C.tan5, C.tan5, C.tan4, C.tan3]
const PLANTER: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]

function drips(a: Art, x: number, y: number, w: number, seed: number) {
  for (let i = 0; i < w; i++) {
    const n = (i * 7 + seed * 5) % 9
    if (n > 3) continue
    a.vline(x + i, y, n === 0 ? 3 : n === 1 ? 2 : 1, n === 0 ? C.green2 : C.green3)
  }
}

function hedge(a: Art, x: number, y: number, w: number, roof: Ramp) {
  a.hline(x, y, w, roof[1]).set(x + w - 1, y, roof[2])
  for (let i = 0; i < w; i++) a.set(x + i, y - 1, i % 3 === 2 ? C.green2 : C.green3)
  for (let i = 1; i < w; i += 3) a.set(x + i, y - 2, C.green4)
}

function terraces(look: Look): Art {
  const { a, w, x, g, st, lit, flip } = site(look)
  const roof = roofOf(look, PLANTER)
  const n = Math.max(2, st + 1)
  const step = Math.max(2, Math.min(5, Math.floor((w - 6) / n)))
  for (let t = 0; t < n; t++) {
    const tw = w - t * step
    const tx = flip ? x + t * step : x
    const y = g - (t + 1) * 5
    wall(a, tx, y, tw, 5, SANDSTONE, false)
    for (let i = 2; i < tw - 3; i += 5) pane(a, tx + i, y + 2, 3, 2, lit)
    hedge(a, tx, y, tw, roof)
    drips(a, tx, y + 1, tw, t + look.variant)
  }
  const topW = w - (n - 1) * step
  const tx = (flip ? x + (n - 1) * step : x) + (topW >> 1)
  const top = g - n * 5
  if (topW >= 6) {
    a.vline(tx, top - 4, 3, C.tan1)
    dome(a, tx, top - 7, 2, [C.green4, C.green3, C.green2, C.green1])
    a.hline(tx - 1, top - 5, 4, C.green2)
  }
  a.rect(flip ? x + w - 4 : x + 2, g - 4, 2, 4, C.tan1).set(flip ? x + w - 3 : x + 3, g - 2, C.gold4)
  return finish(a)
}

function vineVilla(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, PLANTER)
  const bw = Math.max(8, w - 4)
  const bx = x + 2
  const h = Math.min(st * 6 + 5, H - 9)
  wall(a, bx, g - h, bw, h, [C.red5, C.red5, C.red4, C.red3], false)
  for (let f = 0; f * 6 + 2 < h - 4; f++) {
    const y = g - h + 2 + f * 6
    for (let i = 2; i < bw - 2; i += 4) pane(a, bx + i, y, 2, 3, lit)
    a.hline(bx - 2, y + 4, bw + 4, C.tan1)
    for (let i = -2; i < bw + 2; i += 2) a.set(bx + i, y + 3, (i + f) % 4 === 0 ? C.green4 : C.green3)
  }
  a.hline(bx - 1, g - h - 1, bw + 2, roof[1]).hline(bx - 1, g - h, bw + 2, roof[2])
  const r = radius(Math.min(6, (bw >> 1) - 1))
  dome(a, flip ? bx + r + 1 : bx + bw - r - 2, g - h - r - 1, r, [C.green4, C.green3, C.green2, C.green1])
  for (let i = 0; i < bw; i += 2) a.set(bx + i, g - h - 2, C.green2)
  for (let i = 1; i < bw; i += 3) {
    const len = Math.min(h - 3, 3 + ((i * 5 + look.variant) % (h >> 1)))
    a.vline(bx + i, g - h + 1, len, (i * 3) % 2 ? C.green2 : C.green3).set(bx + i, g - h + len, C.green4)
  }
  a.rect(cx, g - 5, 3, 5, C.tan1).hline(cx, g - 5, 3, C.tan2)
  return finish(a)
}

const EARTH: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const MIRROR: Ramp = [C.grey9, C.blue5, C.grey8, C.grey6]

function mound(a: Art, x: number, g: number, mw: number, mh: number) {
  const r = mw / 2
  for (let i = 0; i < mw; i++) {
    const t = (i + 0.5 - r) / r
    const h = Math.max(1, Math.round(mh * Math.sqrt(Math.max(0, 1 - t * t))))
    for (let j = 0; j < h; j++)
      a.set(x + i, g - 1 - j, j === h - 1 ? (t < 0.2 ? EARTH[0] : EARTH[1]) : t > 0.5 ? EARTH[2] : EARTH[1])
  }
}

function lid(a: Art, x: number, y: number, len: number, up: boolean, roof: Ramp) {
  for (let k = 0; k < len; k++) {
    const yy = y - (up ? Math.floor(k / 2) : 0)
    a.set(x + k, yy, k % 4 === 1 ? MIRROR[0] : MIRROR[1]).set(x + k, yy + 1, roof[1])
  }
}

function dugout(look: Look): Art {
  const { a, w, x, g, st, flip } = site(look)
  const roof = roofOf(look, ROOF_TIN)
  if (st >= 3) {
    const n = Math.min(st, 5)
    steps(a, x, g - n * 5, w, n, 5, Math.max(1, Math.min(3, Math.floor(w / (n * 2 + 2)))), EARTH)
    const run = Math.max(1, Math.min(3, Math.floor(w / (n * 2 + 2))))
    for (let t = 0; t < n; t++) {
      const inset = (n - 1 - t) * run
      const y = g - n * 5 + t * 5
      for (let i = x + inset + 2; i < x + w - inset - 3; i += 6) {
        a.rect(i, y + 2, 2, 3, C.grey1).hline(i - 1, y + 1, 4, C.tan1)
        if (t > 0 || i % 12 < 6) lid(a, i + 2, y, 3, true, roof)
      }
    }
    return finish(a)
  }
  const m = Math.max(1, Math.round(w / 15))
  const mw = Math.floor((w + 2) / m)
  for (let k = 0; k < m; k++) {
    const mx = x - 1 + k * mw
    const mh = mw >= 12 ? 5 : 4
    mound(a, mx, g, mw, mh)
    const c = mx + (mw >> 1)
    a.rect(c - 1, g - 3, 3, 3, C.grey1).hline(c - 2, g - 4, 5, C.tan1)
    const len = Math.max(5, mw - 4)
    const lx = (flip ? k % 2 === 0 : k % 2 === 1) ? mx + 2 : mx + 2
    lid(a, lx, g - mh - 2, len, (k + (flip ? 1 : 0)) % 2 === 0, roof)
  }
  return finish(a)
}

function sandbags(a: Art, x: number, g: number, w: number, rows: number) {
  for (let j = 0; j < rows; j++)
    for (let i = 0; i < w; i++)
      a.set(x + i, g - 1 - j, (i + j * 2) % 4 === 3 ? EARTH[2] : EARTH[j % 2 ? 0 : 1])
}

function trench(look: Look): Art {
  const { a, w, x, g, st, flip } = site(look)
  const roof = roofOf(look, ROOF_TIN)
  if (st >= 3) {
    const h = Math.min(st * 6, 40)
    for (let j = 0; j < h; j++) {
      const inset = j < 2 ? 2 - j : 0
      a.hline(x + inset, g - h + j, w - inset * 2, j % 5 === 0 ? EARTH[0] : EARTH[1]).set(
        x + w - 1 - inset,
        g - h + j,
        EARTH[2],
      )
    }
    for (let f = 0; f * 6 + 4 < h; f++)
      for (let i = 2 + (f % 2) * 3; i < w - 4; i += 7) {
        const y = g - h + 3 + f * 6
        a.rect(x + i, y + 1, 3, 3, C.grey1)
        for (let k = -1; k < 4; k++) a.set(x + i + k, y - ((k + 1) >> 1) + 1, k === 0 ? MIRROR[0] : MIRROR[1])
        a.set(x + i + 4, y - 1, roof[1])
      }
    sandbags(a, x - 2, g, w + 4, 2)
    return finish(a)
  }
  sandbags(a, x - 1, g, w + 2, 3)
  const ly = g - 5
  for (let i = 0; i < w; i++)
    a.set(x + i, ly, (i + look.variant) % 5 === 0 ? MIRROR[0] : MIRROR[1]).set(x + i, ly + 1, MIRROR[3])
  a.hline(x - 1, ly + 1, 1, roof[1])
    .hline(x + w, ly + 1, 1, roof[1])
    .hline(x, ly + 2, w, roof[2])
  const vx = flip ? x + 2 : x + w - 3
  a.vline(vx, ly - 5, 5, C.grey5)
    .hline(vx - 1, ly - 6, 3, C.grey6)
    .set(flip ? vx - 1 : vx + 1, ly - 5, C.grey4)
  a.rect(flip ? x + w - 5 : x + 3, g - 3, 3, 3, C.grey1)
  return finish(a)
}

const MIRROR_FACE: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const SUN: Ramp = [C.gold5, C.gold4, C.red5, C.red4]

function glare(a: Art, x: number, y: number, w: number, h: number) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++)
      if ((i + j) % 7 === 0 && a.get(x + i, y + j) === MIRROR_FACE[1]) a.set(x + i, y + j, C.grey9)
}

function ziggurat(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, GOLD)
  const n = Math.max(2, Math.min(st + 2, Math.floor((H - 12) / 4)))
  const run = Math.max(1, Math.min(3, Math.floor((w / 2 - 3) / n)))
  const top = g - n * 4
  steps(a, x, top, w, n, 4, run, MIRROR_FACE)
  glare(a, x, top, w, n * 4)
  for (let j = 0; j < n * 4; j++) a.hline(cx, top + j, 2, j % 2 ? C.gold3 : C.gold4)
  const iw = w - (n - 1) * run * 2
  const sw = Math.min(6, iw)
  a.rect(cx + 1 - (sw >> 1), top - 3, sw, 3, roof[1]).hline(cx + 1 - (sw >> 1), top - 3, sw, roof[0])
  const r = 2
  a.vline(cx, top - 6, 3, C.gold3)
  ball(a, cx, top - 8, r, SUN)
  if (lit)
    a.set(cx - 2, top - 9, C.gold5)
      .set(cx + 3, top - 9, C.gold5)
      .hline(cx, top - 11, 2, C.gold5)
  return finish(a)
}

function pylonTower(a: Art, x: number, g: number, pw: number, h: number) {
  for (let j = 0; j < h; j++) {
    const inset = Math.min(Math.floor((h - 1 - j) / 4), (pw - 3) >> 1)
    const w = pw - inset * 2
    a.hline(x + inset, g - h + j, w, MIRROR_FACE[1])
      .set(x + inset, g - h + j, MIRROR_FACE[0])
      .set(x + inset + w - 1, g - h + j, MIRROR_FACE[2])
  }
}

function sunGate(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, GOLD)
  const pw = Math.max(4, Math.round(w * 0.3))
  const r = radius(Math.min(5, Math.max(2, (w - pw * 2) >> 1)))
  const ph = Math.max(10, Math.min(st * 6 + 7, H - 3))
  pylonTower(a, x, g, pw, ph)
  pylonTower(a, x + w - pw, g, pw, ph)
  glare(a, x, g - ph, w, ph)
  const lh = Math.max(6, ph - r * 2 - 2)
  const gx = x + pw
  const gw = w - pw * 2
  if (gw > 0) {
    a.rect(gx, g - lh, gw, lh, C.blue3).hline(gx, g - lh, gw, C.blue5)
    a.rect(cx, g - 5, 2, 5, C.gold3).set(cx, g - 5, C.gold5)
    a.hline(gx, g - lh + 2, gw, C.gold4)
  }
  for (const tx of [x, x + w - pw]) {
    const inset = Math.min(Math.floor((ph - 1) / 4), (pw - 3) >> 1)
    a.hline(tx + inset - 1, g - ph - 1, pw - inset * 2 + 2, roof[1]).hline(
      tx + inset,
      g - ph - 2,
      pw - inset * 2,
      roof[0],
    )
  }
  const cy = g - lh - r - 1
  ball(a, cx, cy, r, SUN)
  if (lit) a.hline(cx, cy - r - 2, 2, C.gold5)
  return finish(a)
}

const STEEL: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const AMBER_DAY: Ramp = [C.gold4, C.gold3, C.red5, C.red4]

function lattice(a: Art, cx: number, g: number, h: number, base: number, top: number) {
  for (let j = 0; j < h; j++) {
    const t = j / Math.max(1, h - 1)
    const half = Math.round(top + (base - top) * t)
    const y = g - h + j
    a.hline(cx - half, y, half * 2 + 2, C.grey3)
    a.set(cx - half, y, C.grey7).set(cx + 1 + half, y, C.grey5)
    const k = j % 6
    if (k === 0) a.hline(cx - half + 1, y, half * 2, C.grey6)
    else {
      const off = Math.round((k / 6) * (half * 2 + 1))
      a.set(cx - half + off, y, C.grey6).set(cx + 1 + half - off, y, C.grey5)
    }
  }
}

function cable(a: Art, x0: number, y0: number, x1: number, y1: number, sag: number) {
  const n = Math.abs(x1 - x0)
  for (let k = 0; k <= n; k++) {
    const t = k / Math.max(1, n)
    const y = Math.round(y0 + (y1 - y0) * t + sag * 4 * t * (1 - t))
    a.set(x0 + Math.sign(x1 - x0) * k, y, C.grey2)
  }
}

function penthouse(a: Art, x: number, y: number, w: number, h: number, lit: boolean, roof: Ramp) {
  a.rect(x, y, w, h, C.grey7).vline(x + w - 1, y, h, C.grey6)
  for (let f = 0; f + 3 < h; f += 4) {
    a.rect(x + 1, y + 1 + f, w - 2, 2, lit ? C.gold5 : AMBER_DAY[1]).hline(
      x + 1,
      y + 1 + f,
      w - 2,
      lit ? C.gold5 : AMBER_DAY[0],
    )
    for (let i = x + 3; i < x + w - 2; i += 3) a.set(i, y + 2 + f, C.grey6)
  }
  flatRoof(a, x - 1, y - 2, w + 2, 2, roof)
  a.hline(x, y + h - 1, w, C.grey5)
}

function pylonPenthouse(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, AMBER_DAY)
  const ph = st >= 3 ? 9 : 5
  const pw = Math.max(8, Math.min(w, 10 + st * 2))
  const h = Math.max(8, Math.min(st * 5 + 8, H - ph - 4))
  const base = Math.max(3, Math.min((w >> 1) - 1, 3 + (h >> 3)))
  lattice(a, cx, g, h, base, 1)
  const ay = g - h + 3
  a.hline(cx - Math.min(base + 2, (w >> 1) + 1), ay, Math.min(base + 2, (w >> 1) + 1) * 2 + 2, STEEL[1])
  const ends = [cx - Math.min(base + 2, (w >> 1) + 1), cx + 1 + Math.min(base + 2, (w >> 1) + 1)]
  for (const ex of ends) a.vline(ex, ay + 1, 2, C.grey5).set(ex, ay + 3, C.blue5)
  penthouse(a, cx + 1 - (pw >> 1), g - h - ph, pw, ph, lit, roof)
  a.vline(flip ? cx - (pw >> 1) + 2 : cx + (pw >> 1) - 2, g - h - ph - 5, 3, C.grey4)
  return finish(a)
}

function twinPylon(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const roof = roofOf(look, AMBER_DAY)
  const ph = st >= 3 ? 9 : 5
  const h = Math.max(7, Math.min(st * 5 + 6, H - ph - 3))
  const base = Math.max(2, Math.min(3, w >> 3))
  const lx = x + base
  const rx = x + w - base - 2
  lattice(a, lx, g, h, base, 1)
  lattice(a, rx, g, h, base, 1)
  cable(a, lx + 2, g - h + 2, rx - 1, g - h + 2, Math.max(2, (rx - lx) >> 3))
  cable(a, lx + 2, g - h + 5, rx - 1, g - h + 5, Math.max(2, (rx - lx) >> 3))
  penthouse(a, x, g - h - ph, w, ph, lit, roof)
  for (let i = x + 2; i < x + w - 2; i += 3) a.set(i, g - h - ph - 3, C.grey5)
  return finish(a)
}

const NOIR: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const NOIR_ROOF: Ramp = [C.grey3, C.grey2, C.blue0, C.grey0]

function cell(a: Art, x: number, y: number, lit: boolean) {
  a.rect(x, y, 2, 2, lit ? C.green5 : C.green3).set(x + 1, y + 1, lit ? C.green4 : C.green2)
}

function blackBlock(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, NOIR_ROOF)
  const h = Math.max(7, Math.min(st * 6 + 2, H - 6))
  wall(a, x, g - h, w, h, NOIR, false)
  for (const bx of [x + 1, x + w - 3]) for (let y = g - h + 2; y < g - 2; y += 3) cell(a, bx, y, lit)
  for (let f = 0; f * 6 + 4 < h - 2; f++)
    for (let i = 5; i < w - 6; i += 4) a.rect(x + i, g - h + 2 + f * 6, 1, 3, lit ? C.green4 : C.blue1)
  const dx = flip ? x + 4 : x + w - 7
  a.rect(dx, g - 5, 3, 5, C.grey0).hline(dx, g - 6, 3, lit ? C.green5 : C.green3)
  slabRoof(a, x - 1, g - h - 3, w + 2, 3, roof, 1)
  a.vline(flip ? x + w - 3 : x + 2, g - h - 6, 3, C.grey3).set(
    flip ? x + w - 3 : x + 2,
    g - h - 7,
    lit ? C.green5 : C.green3,
  )
  return finish(a)
}

function blackDome(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, NOIR_ROOF)
  const r = radius(Math.min(w >> 1, 10))
  const bh = st >= 2 ? Math.max(0, Math.min(st * 6 - 4, H - r - 7)) : 0
  if (bh) {
    const bw = Math.min(w, r * 2)
    wall(a, cx + 1 - (bw >> 1), g - bh, bw, bh, NOIR, false)
    for (let y = g - bh + 2; y < g - 3; y += 4)
      a.hline(cx + 1 - (bw >> 1) + 1, y, bw - 2, lit ? C.green4 : C.green2)
  }
  dome(a, cx, g - bh - r, r, NOIR)
  for (let i = -r + 2; i < r; i += 3) a.set(cx + i, g - bh - r + 1 + Math.max(0, 3 - Math.abs(i)), roof[1])
  a.hline(cx - r + 1, g - bh - 1, r * 2, roof[2])
  for (let i = x - 1; i + 2 <= x + w + 1; i += 4) if (i < cx - 2 || i > cx + 2) cell(a, i, g - 2, lit)
  a.rect(cx, g - 4, 2, 4, C.grey0).hline(cx, g - 5, 2, lit ? C.green5 : C.green3)
  a.vline(cx, g - bh - r - 4, 4, C.grey2)
  a.rect(cx - 1, g - bh - r - 7, 3, 3, lit ? C.green5 : C.green3).set(
    cx + 1,
    g - bh - r - 5,
    lit ? C.green4 : C.green2,
  )
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  sun_kings: (look) => pick(look, [sunPalace, stiltPalace])(look),
  panel_serfs: (look) => pick(look, [arrayCanopy, panelRows])(look),
  garden_cities: (look) => pick(look, [terraces, vineVilla])(look),
  scorched_belt: (look) => pick(look, [dugout, trench])(look),
  helio_temples: (look) => pick(look, [ziggurat, sunGate])(look),
  grid_barons: (look) => pick(look, [pylonPenthouse, twinPylon])(look),
  night_side: (look) => pick(look, [blackBlock, blackDome])(look),
}
