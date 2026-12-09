import { Art, C, ROOF, WALL, finish, gable, isLit, rows, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { roofOf, side } from '../homes.ts'
import { battlements, cone, dome } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const span = (look: Look) => Math.min(5, Math.max(1, look.fw))
const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]
const RADII = [2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16] as const
const fitR = (max: number) => RADII.reduce((best, r) => (r <= max ? r : best), 2)

const TILE: Ramp = [C.blue5, C.blue4, C.blue3, C.blue2]
const CYPRESS: Ramp = [C.green3, C.green2, C.green1, C.green0]
const TAR: Ramp = [C.tan1, C.tan0, C.gold1, C.gold0]
const OAK: Ramp = [C.green3, C.green2, C.green1, C.green0]
const CHAR: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const SANDSTONE: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const FELT: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const PLAGUE: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const SODDEN: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const PLASTERS: readonly Ramp[] = [
  [C.red4, C.red3, C.red2, C.red1],
  [C.gold4, C.gold3, C.gold2, C.gold1],
  [C.plum4, C.plum3, C.plum2, C.plum1],
]

function ground(look: Look) {
  const n = span(look)
  const w = n * 8 - 2
  const a = new Art(w + 16, n * 8 + 36)
  const x = 8
  return { a, n, w, x, g: a.h - 2, cx: x + (w >> 1) - 1 }
}

function smoke(a: Art, x: number, y: number, h: number) {
  for (let j = 0; j < h; j++) a.set(x + ((j >> 1) & 1), y - j, j % 2 ? C.grey6 : C.grey7)
}

function pointedArch(a: Art, x: number, y: number, h: number, fill: number) {
  a.set(x + 1, y, fill).rect(x, y + 1, 3, h - 1, fill)
}

function cypress(a: Art, x: number, g: number, h: number) {
  a.vline(x, g - 2, 2, C.tan1)
  for (let j = 2; j < h; j++) {
    const wide = j > 3 && j < h - 2
    a.set(x, g - j, CYPRESS[1]).set(x + 1, g - j, CYPRESS[2])
    if (wide) a.set(x - 1, g - j, CYPRESS[0])
  }
  a.set(x, g - h, CYPRESS[0])
}

function tileBand(a: Art, x: number, y: number, w: number) {
  for (let i = 0; i < w; i++)
    a.set(x + i, y, i % 2 ? C.blue3 : C.blue4).set(x + i, y + 1, i % 2 ? C.blue4 : C.blue2)
}

function archCourt(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const h = 5 + n
  if (n > 1) {
    const r = fitR(1 + n)
    a.rect(cx - r + 2, g - h - 3, r * 2 - 2, 3, C.grey9)
    dome(a, cx, g - h - 3 - r, r, TILE)
    a.set(cx, g - h - 4 - r, C.gold4)
    dome(a, flip ? x + w - 4 : x + 3, g - h - 3, 3, OAK)
  }
  cypress(a, flip ? x + 1 : x + w - 2, g - h + 1, h + 3 + n)
  wall(a, x, g - h, w, h, WALL.white, false)
  tileBand(a, x, g - h, w)
  for (let i = 1; i + 3 <= w; i += 4) {
    pointedArch(a, x + i, g - h + 3, h - 3, C.gold0)
    a.set(x + i + 1, g - 1, lit ? C.gold4 : C.green2)
    a.set(x + i, g - 1, C.green2)
  }
  return finish(a)
}

function iwanHouse(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const h = 5 + n
  const pw = n >= 3 ? 9 : n === 2 ? 7 : 5
  const ph = h + 3 + (n >> 1)
  wall(a, x, g - h, w, h, WALL.white, false)
  a.hline(x, g - h, w, C.grey8)
  for (let i = 1; i < w - 1; i += 3)
    if (Math.abs(x + i - cx) > pw >> 1) a.vline(x + i, g - h + 2, 2, lit ? C.gold5 : C.blue1)
  const px = cx - (pw >> 1) + 1
  a.rect(px, g - ph, pw, ph, C.blue3)
  for (let j = 0; j < ph; j++)
    for (let i = 0; i < pw; i++) if ((i + j) % 3 === 0) a.set(px + i, g - ph + j, C.blue4)
  a.hline(px, g - ph, pw, C.blue5).vline(px + pw - 1, g - ph, ph, C.blue2)
  const aw = pw - 4
  a.rect(px + 2, g - ph + 4, aw, ph - 4, C.gold0).hline(px + 3, g - ph + 3, Math.max(1, aw - 2), C.gold0)
  if (aw >= 3) a.set(px + 2 + (aw >> 1), g - ph + 2, C.gold0)
  a.rect(px + 2 + (aw >> 1) - (aw > 2 ? 1 : 0), g - 3, aw > 2 ? 2 : 1, 3, lit ? C.gold4 : C.tan1)
  if (n > 1) cypress(a, flip ? x - 2 : x + w + 1, g, h + 4 + n)
  return finish(a)
}

const DRAGON_L = rows('dragonL', 'yHH.', '.qHH', '...H')
const DRAGON_R = rows('dragonR', '.HHy', 'HHq.', 'H...')
const DRAGON = { H: C.tan2, y: C.gold4, q: C.red3 }

function staveTiers(look: Look): Art {
  const { a, n, w, g, cx } = ground(look)
  const lit = isLit(look)
  const roof = roofOf(look, ROOF.wood)
  const tiers = n >= 3 ? 3 : 2
  const wh = 2 + (n >> 1)
  const rh = 2 + (n >> 1)
  let y = g
  let tw = w - 2
  for (let t = 0; t < tiers; t++) {
    const tx = cx - (tw >> 1) + 1
    wall(a, tx, y - wh, tw, wh, TAR, false)
    for (let i = 1; i < tw - 1; i += 2) a.vline(tx + i, y - wh, wh, C.tan0)
    if (t === 0) a.rect(cx, y - wh + 1, 2, wh - 1, lit ? C.gold4 : C.gold0)
    else a.set(cx, y - wh + 1, lit ? C.gold5 : C.gold0)
    slabRoof(a, tx - 1, y - wh - rh, tw + 2, rh, roof, 1, false)
    a.hline(tx, y - wh - rh, tw, C.grey9)
    if (t === tiers - 1 || n > 1) {
      a.stamp(DRAGON_L, tx - 4, y - wh - rh - 2, DRAGON)
      a.stamp(DRAGON_R, tx + tw, y - wh - rh - 2, DRAGON)
    }
    y -= wh + rh
    tw = Math.max(4, Math.round(tw * 0.6) & ~1)
  }
  cone(a, cx, y - 3 - n, 3, 3 + n, roof, 1, false)
  return finish(a)
}

function staveGable(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const roof = roofOf(look, ROOF.wood)
  const sw = Math.max(6, (w - 4) & ~1)
  const half = (sw >> 1) + 1
  const wh = 3 + n
  const top = g - wh - half - 3
  const wy = gable(a, cx, top, half, roof, TAR, 2, false, 1)
  wall(a, cx - (sw >> 1) + 1, wy, sw, g - wy, TAR, false)
  for (let i = 1; i < sw - 1; i += 2) a.vline(cx - (sw >> 1) + 1 + i, wy, g - wy, C.tan0)
  for (let d = 0; d < half; d++) a.set(cx - d, top + d, C.grey9).set(cx + 1 + d, top + d, C.grey8)
  a.stamp(DRAGON_L, cx - 3, top - 3, DRAGON)
  a.stamp(DRAGON_R, cx + 1, top - 3, DRAGON)
  const sy = g - wh + 1
  slabRoof(a, x - 1, sy - 2, w + 2, 2, roof, 0, false)
  for (let i = 0; i < w; i += 2) a.set(x + i, sy, C.gold0)
  a.rect(cx, g - 3, 2, 3, lit ? C.gold4 : C.gold0)
  if (n > 1)
    for (const sx of [x, x + w - 3]) {
      a.rect(sx, g - 3, 3, 3, C.red3).set(sx + 1, g - 2, C.gold4)
    }
  return finish(a)
}

function oakCrown(a: Art, cx: number, y: number, r: number) {
  const lobe = Math.max(2, r - 2)
  dome(a, cx - r + 1, y + 2, lobe, OAK)
  dome(a, cx + r - 1, y + 3, lobe, OAK)
  dome(a, cx, y, r, OAK)
  for (let j = 1; j < r + 2; j += 2)
    for (let i = -r * 2; i < r * 2; i += 3) if (a.get(cx + i, y + j)) a.set(cx + i, y + j, C.green3)
}

function clamp(a: Art, cx: number, g: number, r: number, lit: boolean) {
  dome(a, cx, g - r, r, CHAR)
  a.hline(cx - r + 2, g - 1, r * 2 - 2, lit ? C.red4 : C.grey2)
  smoke(a, cx, g - r - 1, 3 + r)
}

function crookedHouse(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const lean = flip ? -1 : 1
  const hw = n > 1 ? Math.max(6, Math.round(w * 0.6)) : w - 1
  const hx = flip ? x + w - hw - 1 : x + 1
  const wh = 4 + n
  const rh = 3 + n
  const r = fitR(2 + n)
  const tx = flip ? hx + hw : hx - 2
  a.rect(tx, g - wh - rh - 2, 2, wh + rh + 2, C.tan0)
  oakCrown(a, tx, g - wh - rh - 2 - r, r)
  for (let j = 0; j < wh; j++) {
    const off = Math.floor((wh - 1 - j) / 3) * lean
    a.hline(hx + off, g - 1 - j, hw, j === wh - 1 ? C.tan3 : C.tan4)
    a.set(hx + off, g - 1 - j, C.tan0).set(hx + off + hw - 1, g - 1 - j, C.tan0)
    a.set(hx + off + ((j * 2) % hw), g - 1 - j, C.tan1)
  }
  const roof = roofOf(look, ROOF.wood)
  const off0 = Math.floor((wh - 1) / 3) * lean
  for (let j = 0; j < rh; j++) {
    const half = Math.round(((j + 1) * (hw + 2)) / (2 * rh))
    const mid = hx + off0 + (hw >> 1) + (rh - j > 2 ? lean : 0)
    a.hline(mid - half, g - wh - rh + j, half, j === 0 ? roof[0] : roof[1])
    a.hline(mid, g - wh - rh + j, half, roof[2])
  }
  a.rect(hx + (hw >> 1) - 1, g - 3, 2, 3, C.tan0)
  if (hw > 6) a.set(hx + 1 + (flip ? hw - 4 : 1), g - wh + 1, lit ? C.gold5 : C.gold0)
  if (n > 1) clamp(a, flip ? x + 3 : x + w - 3, g, n >= 3 ? 4 : 3, lit)
  return finish(a)
}

function trunkHut(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const tw = n >= 3 ? 4 : 2
  const th = 8 + n * 2
  const r = fitR(Math.min(w >> 1, 3 + n * 2))
  oakCrown(a, cx, g - th - r + 2, r)
  a.rect(cx - (tw >> 1) + 1, g - th, tw, th, C.tan1).vline(cx + (tw >> 1), g - th, th, C.tan0)
  const hw = Math.max(3, (w >> 1) - 1)
  const hh = 3 + n
  const bx = cx - hw + 1
  wall(a, bx, g - hh, hw * 2, hh, [C.tan4, C.tan3, C.tan2, C.tan1], false)
  for (let i = 0; i < hw * 2; i += 3) a.vline(bx + i, g - hh, hh, C.tan0)
  a.hline(bx, g - hh + 1, hw * 2, C.tan0)
  a.rect(cx - (tw >> 1) + 1, g - th, tw, th - hh, C.tan1).vline(cx + (tw >> 1), g - th, th - hh, C.tan0)
  const rise = 2 + (n >> 1)
  for (let i = 0; i <= hw; i++) {
    const ht = Math.max(1, rise - Math.floor((i * rise) / (hw + 1)))
    const ry = g - hh - ht
    a.vline(cx - (tw >> 1) - i, ry, ht + 1, i % 2 ? C.gold3 : C.gold2)
    a.vline(cx + (tw >> 1) + 1 + i, ry, ht + 1, i % 2 ? C.gold2 : C.gold1)
  }
  const dx = flip ? cx - (tw >> 1) - 3 : cx + (tw >> 1) + 2
  a.rect(dx, g - 3, 2, 3, lit ? C.gold4 : C.gold0)
  if (n > 1) {
    const lx = flip ? x + w - 3 : x
    for (let j = 0; j < 2; j++)
      for (let i = j; i < 3; i += 1) a.set(lx + i, g - 1 - j, (i + j) % 2 ? C.tan3 : C.tan2)
  }
  return finish(a)
}

function water(a: Art, x: number, g: number, w: number) {
  a.hline(x - 2, g - 2, w + 4, C.blue3).hline(x - 2, g - 1, w + 4, C.blue2)
  for (let i = 0; i < w + 4; i += 4) a.set(x - 2 + i, g - 2, C.blue5)
}

function gothic(a: Art, x: number, y: number, lit: boolean) {
  a.set(x, y, C.grey9)
    .rect(x, y + 1, 2, 2, lit ? C.gold5 : C.blue1)
    .set(x + 1, y, C.grey8)
}

function mooring(a: Art, x: number, g: number, h: number) {
  for (let j = 0; j < h; j++) a.set(x, g - 2 - j, j % 2 ? C.grey9 : C.red3)
  a.set(x, g - 2 - h, C.gold4)
}

function canalRow(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const k = n >= 3 ? 3 : n === 2 ? 2 : 1
  const hw = Math.floor(w / k)
  const roof = roofOf(look, ROOF.tile)
  for (let i = 0; i < k; i++) {
    const hx = x + i * hw
    const ww = i === k - 1 ? w - i * hw : hw
    const hh = 9 + n * 2 + ((i + look.variant) % 2 ? -2 : 1)
    wall(a, hx, g - 2 - hh, ww, hh, PLASTERS[(i + (look.variant >> 1)) % 3], false)
    slabRoof(a, hx - 1, g - 4 - hh, ww + 2, 2, roof, 0, false)
    for (let y = g - hh; y < g - 7; y += 4) for (let j = 1; j + 1 < ww; j += 3) gothic(a, hx + j, y, lit)
    const dx = hx + (ww >> 1) - 1
    a.rect(dx, g - 5, 2, 3, C.gold0)
      .set(dx, g - 6, C.grey9)
      .set(dx + 1, g - 6, C.grey9)
  }
  water(a, x, g, w)
  if (n > 1) {
    const bx = x + (side(look) ? 1 : w - 8)
    a.hline(bx, g - 2, 7, C.grey2)
      .hline(bx + 1, g - 3, 5, C.grey3)
      .set(bx + 6, g - 3, C.grey2)
    mooring(a, side(look) ? x + w - 2 : x + 1, g, 5 + n)
  }
  return finish(a)
}

function palazzo(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const ramp = PLASTERS[(look.variant >> 1) % 3]
  const ph = 8 + n * 2
  const top = g - 2 - ph
  wall(a, x, top, w, ph, ramp, false)
  for (let i = 0; i < w; i += 2) a.set(x + i, top - 1, C.grey9)
  a.hline(x, top, w, C.grey9)
  const ly = top + 3
  a.rect(x + 1, ly, w - 2, 4, C.gold0)
  for (let i = 1; i < w - 1; i += 2) a.vline(x + i, ly + 1, 3, C.grey9)
  for (let i = 2; i < w - 1; i += 2) a.set(x + i, ly + 3, lit ? C.gold5 : C.gold1)
  a.hline(x, ly + 4, w, C.grey8)
  a.rect(cx - 1, g - 6, 4, 4, C.gold0)
    .hline(cx, g - 7, 2, C.gold0)
    .hline(cx - 1, g - 7, 1, C.grey9)
  water(a, x, g, w)
  mooring(a, x - 1, g, 5 + n)
  if (n > 1) mooring(a, x + w, g, 4 + n)
  return finish(a)
}

function rockColumn(a: Art, x: number, g: number, h: number) {
  for (let j = 0; j < h; j++) a.set(x, g - 1 - j, (j + x) % 4 === 0 ? SANDSTONE[2] : SANDSTONE[1])
}

function cell(a: Art, x: number, base: number, cs: number, roof: Ramp, lit: boolean) {
  wall(a, x, base - cs, cs, cs, WALL.white, false)
  a.hline(x - 1, base - cs - 1, cs + 2, roof[1]).hline(x, base - cs - 2, cs, roof[0])
  a.set(x + 1, base - cs + 1, lit ? C.gold5 : C.gold0)
}

function stackedCells(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const roof = roofOf(look, ROOF.tile)
  const ch = 6 + n * 3
  const prof = (i: number) =>
    Math.max(1, Math.round((ch * (flip ? w - 1 - i : i)) / (w - 1)) + ((i * 7) % 3) - 1)
  for (let i = 0; i < w; i++) {
    const h = prof(i)
    rockColumn(a, x + i, g, h)
    a.set(x + i, g - h, SANDSTONE[0])
    if (i > 0 && prof(i - 1) > h) a.set(x + i, g - h, SANDSTONE[3])
  }
  const cs = n >= 2 ? 4 : 3
  const k = n + 1
  for (let c = 0; c < k; c++) {
    const i = Math.min(w - cs, Math.round((c * (w - cs)) / Math.max(1, k - 1)))
    const base = g - Math.max(prof(i), prof(i + cs - 1)) + 1
    cell(a, x + i, base, cs, roof, lit)
    if (c > 0) for (let j = 1; j < 4; j++) a.set(x + i + (flip ? cs : -1), base + j, j % 2 ? C.tan1 : C.tan2)
  }
  return finish(a)
}

function pinnacle(look: Look): Art {
  const { a, n, w, g, cx } = ground(look)
  const lit = isLit(look)
  const roof = roofOf(look, ROOF.tile)
  const pw = Math.max(4, Math.round(w * 0.4) & ~1)
  const ph = 6 + n * 2
  for (let j = 0; j < ph; j++) {
    const half = (pw >> 1) + Math.max(0, j - ph + 4)
    for (let i = -half + 1; i <= half; i++) {
      const edge = i === half || i === half - 1
      a.set(cx + i, g - ph + j, edge ? SANDSTONE[2] : (i + j) % 5 === 0 ? SANDSTONE[2] : SANDSTONE[1])
    }
    a.set(cx - half + 1, g - ph + j, SANDSTONE[0])
  }
  const bw = pw + 4
  const bh = 4 + n
  const bx = cx - (bw >> 1) + 1
  const base = g - ph
  wall(a, bx, base - bh, bw, bh, WALL.white, false)
  slabRoof(a, bx - 1, base - bh - 2, bw + 2, 2, roof, 0, false)
  for (let i = 1; i < bw - 1; i += 2) a.set(bx + i, base - bh + 2, lit ? C.gold5 : C.gold0)
  a.rect(cx, base - bh - 5, 2, 3, WALL.white[0])
    .set(cx, base - bh - 4, C.gold4)
    .set(cx + 1, base - bh - 4, C.gold3)
  a.set(cx, base - bh - 6, WALL.white[1]).set(cx + 1, base - bh - 6, WALL.white[1])
  const rx = bx + bw
  for (let j = base - bh + 2; j < g - 3; j++) a.set(rx, j, C.tan3)
  a.rect(rx - 1, g - 3, 3, 2, C.tan1)
  return finish(a)
}

const HUB = rows('hub', '.H.', 'HyH', '.H.')
const WHEEL = rows('wheel', '.HH.', 'HIIH', 'HIIH', '.HH.')

function cart(a: Art, x: number, g: number, w: number, k: number, big: boolean) {
  const py = g - (big ? 5 : 4)
  a.hline(x - 1, py, w + 2, C.tan2).hline(x - 1, py + 1, w + 2, C.tan0)
  for (let i = 0; i < k; i++) {
    const wx = x + Math.round(((i + 0.5) * w) / k) - (big ? 2 : 1)
    a.stamp(big ? WHEEL : HUB, wx, g - (big ? 4 : 3), { H: C.tan1, I: C.tan3, y: C.gold3 })
  }
  for (let j = 0; j < 3; j++) a.set(x - 2 - j, py + 1 + j, C.tan1)
  return py
}

function ger(a: Art, cx: number, base: number, gw: number, gh: number, lit: boolean) {
  const r = fitR(Math.min(gw >> 1, gw >> 1))
  const gx = cx - (gw >> 1) + 1
  dome(a, cx, base - gh - r, r, FELT)
  for (let i = -r + 2; i < r; i += 3) a.set(cx + i, base - gh - 2, C.blue3)
  a.set(cx, base - gh - r - 1, C.gold4)
    .set(cx + 1, base - gh - r - 1, C.gold3)
    .set(cx, base - gh - r - 2, C.gold5)
  a.rect(gx, base - gh, gw, gh, C.grey9)
  for (let i = 0; i < gw; i++) {
    a.set(gx + i, base - gh, C.blue3)
    if (gh > 2) a.set(gx + i, base - 2, i % 2 ? C.red3 : C.gold4)
  }
  a.vline(gx + gw - 1, base - gh + 1, gh - 1, C.grey8)
  a.rect(cx, base - Math.min(gh, 3), 2, Math.min(gh, 3), lit ? C.gold4 : C.red3)
}

function gerCart(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const py = cart(a, x, g, w, n + 1, n >= 3)
  ger(a, cx, py, Math.max(6, w - 2), 2 + n, lit)
  return finish(a)
}

function twinGer(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const py = cart(a, x, g, w, Math.max(2, n + 2), false)
  if (n === 1) {
    ger(a, x + 2, py, 4, 2, lit)
    a.vline(x + w - 1, py - 9, 9, C.tan1)
      .set(x + w, py - 8, C.grey3)
      .set(x + w, py - 7, C.grey3)
    return finish(a)
  }
  const bw = Math.round(w * 0.58) & ~1
  const sw = w - bw - 1
  const bx = flip ? x + w - bw : x
  const sx = flip ? x : x + bw + 1
  ger(a, bx + (bw >> 1) - 1, py, bw, 2 + n, lit)
  ger(a, sx + (sw >> 1) - 1, py, sw, 1 + n, lit)
  return finish(a)
}

function deathCart(a: Art, x: number, g: number) {
  a.hline(x, g - 4, 7, C.tan1).hline(x, g - 3, 7, C.tan0)
  a.hline(x + 1, g - 5, 2, C.grey8)
    .hline(x + 4, g - 5, 2, C.grey9)
    .set(x + 2, g - 6, C.grey8)
  a.set(x + 3, g - 5, C.grey7)
  a.stamp(HUB, x + 2, g - 3, { H: C.tan1, y: C.grey4 })
  a.set(x + 7, g - 3, C.tan1).set(x + 8, g - 2, C.tan1)
}

function boards(a: Art, x: number, g: number, h: number) {
  a.rect(x, g - h, 2, h, C.gold0)
  for (let j = 0; j < h; j += 2) a.hline(x, g - h + j, 2, C.tan2)
  a.set(x, g - h + 1, C.tan1).set(x + 1, g - 2, C.tan1)
}

function redCross(a: Art, x: number, y: number) {
  a.vline(x + 1, y, 3, C.red3).hline(x, y + 1, 3, C.red3)
}

function boardedHouse(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const flip = side(look) === 0
  const hw = n > 1 ? Math.max(6, Math.round(w * 0.62) & ~1) : w
  const hx = flip ? x + w - hw : x
  const hcx = hx + (hw >> 1) - 1
  const half = (hw >> 1) + 1
  const wh = 4 + n
  const top = g - wh - half - 1
  const wy = gable(a, hcx, top, half, ROOF.dark, PLAGUE, 3, false, 2)
  wall(a, hx, wy, hw, g - wy, PLAGUE, false)
  for (let i = 0; i < hw; i += 3) a.vline(hx + i, wy, g - wy, C.grey2)
  a.hline(hx, wy + 2, hw, C.grey2)
  boards(a, hcx, g, Math.min(4, g - wy - 1))
  redCross(a, hcx, top + half)
  if (n > 1) deathCart(a, flip ? x : x + w - 8, g)
  return finish(a)
}

function deadRow(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const flip = side(look) === 0
  const k = n > 1 ? 2 : 1
  const hw = Math.floor(w / k)
  for (let i = 0; i < k; i++) {
    const hx = x + i * hw
    const ww = i === k - 1 ? w - i * hw : hw
    const h = 6 + n * 2 - i
    wall(a, hx, g - h, ww, h, PLAGUE, false)
    slabRoof(a, hx - 1, g - h - 3, ww + 2, 3, ROOF.dark, 1, false)
    if (i === (flip ? 1 : 0) || k === 1) {
      const hole = Math.max(2, ww >> 1)
      a.rect(hx + 1, g - h - 3, hole, 3, 0)
      a.rect(hx + 1, g - h, hole, 2, C.gold0)
      a.set(hx + 2, g - h - 1, C.tan1).set(hx + hole, g - h - 2, C.tan1)
    }
    for (let y = g - h + 3; y < g - 4; y += 4) a.hline(hx + ww - 3, y, 2, C.tan1)
    boards(a, hx + 1, g, 3)
    redCross(a, hx + ww - 4, g - 4)
  }
  if (n >= 3) deathCart(a, x + (w >> 1) - 4, g)
  return finish(a)
}

function hovel(a: Art, cx: number, g: number, hw: number, hh: number, lit: boolean) {
  cone(a, cx, g - hh, hw, hh, SODDEN, 2, true)
  for (let j = 0; j < Math.max(1, hh >> 2); j++)
    for (let i = -hw; i <= hw; i++) if (a.get(cx + i, g - hh + j)) a.set(cx + i, g - hh + j, C.grey9)
  a.rect(cx, g - 2, 2, 2, lit ? C.red3 : C.gold0)
}

function keep(a: Art, x: number, g: number, kw: number, kh: number, lit: boolean) {
  wall(a, x, g - kh, kw, kh, WALL.night, false)
  battlements(a, x - 1, g - kh - 2, kw + 2, ROOF.dark)
  a.hline(x, g - kh, kw, C.grey4)
  a.vline(x + (kw >> 1) - 1, g - kh + 3, 2, lit ? C.gold5 : C.gold0)
  for (let y = g - kh + 8; y < g - 4; y += 5) a.vline(x + (kw >> 1) - 1, y, 2, C.gold0)
}

function keepHovels(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const kw = Math.max(4, Math.round(w * 0.4) & ~1)
  const kh = 10 + n * 3
  const kx = flip ? x + w - kw : x
  keep(a, kx, g, kw, kh, lit)
  const k = Math.max(1, n - 1)
  const rest = w - (kw >> 1)
  const hw = Math.max(5, Math.floor(rest / k))
  for (let i = 0; i < k; i++) {
    const hx = flip ? x + i * hw : x + (kw >> 1) + i * hw
    hovel(a, hx + (hw >> 1), g, hw + 2, 4 + (n >> 1), lit && i === 0)
  }
  return finish(a)
}

function keepShadow(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const kw = Math.max(4, Math.round(w * 0.34) & ~1)
  const kh = 11 + n * 3
  const wh = 3 + n
  wall(a, x, g - wh, w, wh, WALL.darkStone, false)
  battlements(a, x, g - wh - 2, w, ROOF.dark)
  keep(a, cx - (kw >> 1) + 1, g, kw, kh, lit)
  const lw = Math.max(3, ((w - kw) >> 1) - 1)
  for (const [lx, dir] of [
    [x, 1],
    [x + w - lw, -1],
  ] as const) {
    if (n === 1 && dir < 0) continue
    for (let i = 0; i < lw; i++) {
      const ht = 2 + Math.floor(((dir > 0 ? i : lw - 1 - i) * (wh - 1)) / lw)
      a.vline(lx + i, g - ht, ht, i % 2 ? SODDEN[1] : SODDEN[2]).set(lx + i, g - ht, C.grey9)
    }
    a.set(lx + (lw >> 1), g - 1, C.gold0)
  }
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  caliphate_gardens: (look) => pick(look, [archCourt, iwanHouse])(look),
  fjord_holds: (look) => pick(look, [staveTiers, staveGable])(look),
  charcoal_burners: (look) => pick(look, [crookedHouse, trunkHut])(look),
  merchant_lagoon: (look) => pick(look, [canalRow, palazzo])(look),
  cloister_peaks: (look) => pick(look, [stackedCells, pinnacle])(look),
  khanate: (look) => pick(look, [gerCart, twinGer])(look),
  the_black_death: (look) => pick(look, [boardedHouse, deadRow])(look),
  serf_winter: (look) => pick(look, [keepHovels, keepShadow])(look),
}
