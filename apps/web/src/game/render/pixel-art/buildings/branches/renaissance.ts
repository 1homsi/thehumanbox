import { Art, C, WALL, finish, gable, isLit, legend, rows, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { roofOf, side } from '../homes.ts'
import { cone, dome } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]

interface Site {
  a: Art
  w: number
  x: number
  g: number
  cx: number
  st: number
  lit: boolean
  flip: boolean
  big: boolean
  huge: boolean
}

function site(look: Look): Site {
  const w = Math.max(10, look.fw * 8 - 2)
  const a = new Art(w + 22, look.fh * 8 + 44)
  const x = 11
  const st = look.kind === 'Apartment' ? 4 : look.fh >= 4 ? 3 : look.fh >= 3 ? 2 : 1
  return {
    a,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    st,
    lit: isLit(look),
    flip: side(look) === 0,
    big: look.fw >= 3,
    huge: look.fw >= 5,
  }
}

function pane(a: Art, x: number, y: number, w: number, h: number, lit: boolean): Art {
  return a.rect(x, y, w, h, lit ? C.gold4 : C.blue2).hline(x, y, w, lit ? C.gold5 : C.blue4)
}

const ROOF_MOSS: Ramp = [C.green4, C.green3, C.green2, C.green1]
const ROOF_SLATE: Ramp = [C.blue3, C.blue2, C.blue1, C.blue0]
const OCHRE: Ramp = [C.gold5, C.tan5, C.tan4, C.tan3]
const TILE_DOME: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const AWNINGS: readonly (readonly [number, number])[] = [
  [C.red4, C.grey9],
  [C.blue4, C.grey9],
  [C.plum4, C.gold5],
  [C.green3, C.gold5],
]

function arches(a: Art, x: number, g: number, w: number, lit: boolean) {
  const n = Math.max(2, Math.floor((w - 1) / 4))
  const pitch = Math.floor((w - 1) / n)
  for (let i = 0; i < n; i++) {
    const ox = x + 1 + i * pitch
    const ow = pitch - 1
    a.rect(ox, g - 5, ow, 5, C.gold0).hline(ox + 1, g - 6, ow - 2, C.gold0)
    a.set(ox - 1, g - 6, C.grey9)
    if (lit && i % 2 === 0) a.set(ox + (ow >> 1), g - 2, C.gold4)
  }
  a.set(x + w - 1, g - 6, C.grey9)
}

function awning(a: Art, x: number, y: number, w: number, look: Look, alt = 0) {
  const [c1, c2] = AWNINGS[((look.variant >> 1) + alt) % 4]
  a.vline(x, y - 4, 4, C.tan1).vline(x + w - 1, y - 4, 4, C.tan1)
  for (let i = -1; i <= w; i++) {
    const c = (i + 2) % 4 < 2 ? c1 : c2
    a.set(x + i, y - 6, c).set(x + i, y - 5, c)
    if ((i & 1) === 0) a.set(x + i, y - 4, c)
  }
  a.hline(x, y - 7, w, c2)
}

function lattice(a: Art, x: number, y: number, lit: boolean) {
  a.rect(x - 1, y, 4, 4, C.tan1).hline(x - 1, y + 4, 4, C.tan0)
  pane(a, x, y + 1, 2, 2, lit)
  a.set(x, y + 1, C.tan1)
}

function arcadeHouse(look: Look): Art {
  const { a, w, x, g, st, lit, huge } = site(look)
  const h = st * 7
  wall(a, x, g - h, w, h, OCHRE, false)
  arches(a, x, g, w, lit)
  for (let f = 1; f < st; f++) {
    const fy = g - 7 - f * 7
    for (let i = 3; i < w - 3; i += 5) lattice(a, x + i, fy + 1, lit)
  }
  a.hline(x - 1, g - h - 1, w + 2, OCHRE[0]).hline(x - 1, g - h, w + 2, OCHRE[3])
  for (let i = 0; i < w; i += 3) a.set(x + i, g - h - 2, OCHRE[1])
  const aw = huge ? (w >> 1) - 2 : Math.max(6, Math.round(w * 0.6))
  awning(a, side(look) ? x + 1 : x + w - aw - 1, g - h - 1, aw, look)
  if (huge) awning(a, side(look) ? x + w - aw + 1 : x + 1, g - h - 1, aw - 2, look, 1)
  return finish(a)
}

function domeTower(look: Look): Art {
  const { a, w, x, g, st, lit, flip } = site(look)
  const tw = Math.max(6, Math.round(w * 0.42) & ~1)
  const tx = flip ? x + w - tw : x
  const lx = flip ? x : x + tw
  const lw = w - tw
  const lh = st * 7
  wall(a, lx, g - lh, lw, lh, OCHRE, false)
  arches(a, lx, g, lw, lit)
  for (let f = 1; f < st; f++) for (let i = 2; i < lw - 3; i += 5) lattice(a, lx + i, g - 7 - f * 7 + 1, lit)
  a.hline(lx - 1, g - lh - 1, lw + 2, OCHRE[0])
  awning(a, lx + 1, g - lh - 1, Math.max(4, lw - 3), look)
  const th = (st + 1) * 7
  wall(a, tx, g - th, tw, th, OCHRE, false)
  a.vline(tx + tw - 1, g - th, th, OCHRE[3])
  a.rect(tx + (tw >> 1) - 1, g - 6, 2, 6, C.gold0).hline(tx + (tw >> 1) - 1, g - 7, 2, C.tan1)
  for (let f = 1; f < st; f++) pane(a, tx + (tw >> 1) - 1, g - 7 - f * 7 + 2, 2, 3, lit)
  const ly = g - th + 2
  for (let i = 1; i < tw - 1; i += 3) a.rect(tx + i, ly, 2, 4, C.gold0).set(tx + i, ly, OCHRE[1])
  a.hline(tx - 1, g - th, tw + 2, OCHRE[0]).hline(tx - 1, ly + 4, tw + 2, OCHRE[2])
  const r = tw >= 10 ? 5 : tw >= 8 ? 4 : 3
  const dcx = tx + (tw >> 1) - 1
  dome(a, dcx, g - th - r, r, TILE_DOME)
  a.vline(dcx, g - th - r - 2, 2, C.gold4).set(dcx + 1, g - th - r - 1, C.gold3)
  return finish(a)
}

function stepFront(
  a: Art,
  x: number,
  g: number,
  w: number,
  storeys: number,
  r: Ramp,
  lit: boolean,
  hoist: boolean,
) {
  const fh = 6
  const wh = storeys * fh
  const wy = g - wh
  wall(a, x, wy, w, wh, r, false)
  const rise = 4
  let k = 0
  for (; w - 6 * (k + 1) >= 2; k++) {
    const ins = 3 * (k + 1)
    const y = wy - (k + 1) * rise
    a.rect(x + ins, y, w - ins * 2, rise, r[0]).vline(x + w - ins - 1, y, rise, r[1])
  }
  for (let s = 0; s <= k; s++) {
    const y = wy - s * rise
    const ins = 3 * s
    if (s === k) {
      a.hline(x + ins, y, w - ins * 2, C.grey9)
      continue
    }
    a.hline(x + ins, y, 3, C.grey9).hline(x + w - ins - 3, y, 3, C.grey8)
  }
  const cx = x + (w >> 1) - 1
  const apex = wy - k * rise
  a.vline(cx, apex - 2, 2, r[0])
    .vline(cx + 1, apex - 2, 2, r[1])
    .hline(cx, apex - 3, 2, C.grey9)
  for (let f = 0; f < storeys; f++) {
    const fy = wy + f * fh
    const ground = f === storeys - 1
    a.rect(cx, fy + 1, 2, ground ? fh - 1 : 4, ground ? C.tan0 : C.tan1).set(cx + 1, fy + 1, C.tan0)
    if (w >= 10)
      for (const wx of [x + 2, x + w - 4]) {
        if (wx + 2 > cx && wx < cx + 2) continue
        pane(a, wx, fy + 2, 2, 3, lit)
        a.hline(wx, fy + 1, 2, C.grey8)
      }
  }
  if (k >= 2)
    for (let j = 1; j < k * rise - 2; j++) a.set(cx - 2, apex + j + 1, r[3]).set(cx + 3, apex + j + 1, r[3])
  if (!hoist) return
  const by = Math.min(apex + 1, wy - 2)
  a.hline(cx - 1, by, 4, C.tan0).set(cx + 2, by + 1, C.tan0)
  a.vline(cx + 2, by + 2, 3, C.grey5)
  a.rect(cx + 1, by + 5, 3, 2, C.tan3).set(cx + 1, by + 5, C.tan4)
}

function hanseGable(look: Look): Art {
  const { a, w, x, g, st, lit, huge } = site(look)
  if (huge) {
    const fw = Math.floor((w - 2) / 3)
    for (let i = 0; i < 3; i++)
      stepFront(
        a,
        x + i * (fw + 1),
        g,
        fw,
        st + (i === 1 ? 2 : 1),
        i === 1 ? WALL.darkBrick : WALL.brick,
        lit,
        i === 1,
      )
  } else stepFront(a, x, g, w, st + 1, WALL.darkBrick, lit, true)
  a.hline(x - 1, g - 1, w + 2, C.grey8)
  return finish(a)
}

function hanseRow(look: Look): Art {
  const { a, w, x, g, st, lit, flip, huge } = site(look)
  const n = huge ? 4 : 2
  const fw = Math.floor((w - (n - 1)) / n) & ~1
  const left = x + ((w - (fw * n + n - 1)) >> 1)
  for (let i = 0; i < n; i++) {
    const tall = (i % 2 === 0) !== flip
    stepFront(
      a,
      left + i * (fw + 1),
      g,
      fw,
      st + (tall ? 1 : 0),
      tall ? WALL.darkBrick : WALL.brick,
      lit,
      tall,
    )
  }
  a.hline(x - 1, g - 1, w + 2, C.grey8)
  return finish(a)
}

const LODGE: Ramp = [C.tan5, C.tan5, C.tan4, C.tan3]
const BEAM = C.tan0
const ANTLERS = rows('antlers', 'T.T...T.T', 'TT.....TT', '.TT...TT.', '..TTUTT..', '....U....')
const ANTLERS_SMALL = rows('antlersSmall', 'T.T.T.T', '.TT.TT.', '..TUT..', '...U...')
const ANTLER_KEY = { T: C.tan5, U: C.tan4 }

function braces(a: Art, x: number, y: number, w: number, h: number) {
  a.vline(x, y, h, BEAM)
    .vline(x + w - 1, y, h, BEAM)
    .hline(x, y, w, BEAM)
  for (let j = 0; j < h; j++) {
    const d = Math.round((j * (w - 1)) / Math.max(1, h - 1))
    a.set(x + d, y + j, BEAM).set(x + w - 1 - d, y + j, BEAM)
  }
}

function gableLodge(look: Look): Art {
  const { a, w, x, g, st, lit, cx, big } = site(look)
  const roof = roofOf(look, ROOF_MOSS)
  const half = (w >> 1) + 2
  const wh = st * 7
  const top = g - wh - half - 2
  const wy = gable(a, cx, top, half, roof, LODGE, 3, false, 3)
  wall(a, x, wy, w, wh, LODGE, false)
  a.rect(x, g - 2, w, 2, C.grey6).hline(x, g - 2, w, C.grey7)
  a.vline(cx, top + 3, wy - top - 3, BEAM).vline(cx + 1, top + 3, wy - top - 3, BEAM)
  const pw = Math.max(4, (w - 2) >> 2)
  for (let f = 0; f < st; f++) {
    const fy = wy + f * 7
    a.hline(x, fy, w, BEAM)
    for (let px = x; px + pw <= x + w; px += pw + 1) {
      if (f === st - 1 && Math.abs(px + (pw >> 1) - cx) < 3) continue
      if ((px - x) % (2 * (pw + 1)) === 0) braces(a, px, fy, pw, Math.min(7, g - 2 - fy))
      else pane(a, px + (pw >> 1) - 1, fy + 2, 2, 3, lit)
    }
  }
  a.rect(cx - 1, g - 6, 4, 6, C.tan1)
    .vline(cx + 1, g - 6, 6, C.tan0)
    .set(cx + 2, g - 3, C.gold4)
  a.stamp(big ? ANTLERS : ANTLERS_SMALL, cx - (big ? 3 : 2), wy - (big ? 7 : 5), ANTLER_KEY)
  return finish(a)
}

function longLodge(look: Look): Art {
  const { a, w, x, g, st, lit, flip, big } = site(look)
  const roof = roofOf(look, ROOF_MOSS)
  const wh = st * 7
  const lw = big ? w - 5 : w
  const lx = flip ? x + w - lw : x
  wall(a, lx, g - wh, lw, wh, WALL.wood, false)
  for (let j = g - 7 + 1; j < g; j += 2) a.hline(lx, j, lw, C.tan2)
  for (let j = g - 7 + 1; j < g; j += 2) a.set(lx - 1, j, C.tan4).set(lx + lw, j, C.tan4)
  for (let f = 1; f < st; f++) {
    const fy = g - 7 - f * 7
    a.rect(lx, fy, lw, 7, LODGE[0])
      .hline(lx, fy, lw, BEAM)
      .vline(lx, fy, 7, BEAM)
      .vline(lx + lw - 1, fy, 7, BEAM)
    for (let i = 4; i < lw - 4; i += 8) braces(a, lx + i, fy, 5, 7)
  }
  for (let i = 3; i < lw - 3; i += 6) pane(a, lx + i, g - 5, 2, 2, lit)
  const dx = lx + (lw >> 1) - 1
  a.rect(dx, g - 6, 3, 6, C.tan0).set(dx + 2, g - 3, C.gold3)
  const rh = big ? 7 : 5
  const top = g - wh - rh
  slabRoof(a, lx - 2, top, lw + 4, rh, roof, 2)
  a.stamp(ANTLERS_SMALL, lx - 2, top - 4, ANTLER_KEY).stamp(ANTLERS_SMALL, lx + lw - 5, top - 4, ANTLER_KEY)
  a.rect(lx + (lw >> 1) + 3, top - 3, 2, 3, C.grey6).hline(lx + (lw >> 1) + 3, top - 3, 2, C.grey7)
  if (big) {
    const px = flip ? x : x + w - 4
    for (let j = 0; j < 3; j++)
      for (let i = 0; i < 4 - (j >> 1); i++)
        a.rect(px + i + (j >> 1), g - 2 - j * 2, 1, 2, i % 2 ? C.tan2 : C.tan4)
  }
  return finish(a)
}

const PAINTS: readonly Ramp[] = [
  [C.blue5, C.blue4, C.blue3, C.blue2],
  [C.gold5, C.gold4, C.gold3, C.gold2],
  [C.grey9, C.grey9, C.grey8, C.grey7],
  [C.red5, C.red4, C.red3, C.red2],
]

function narrowHouse(
  a: Art,
  cx: number,
  g: number,
  w: number,
  storeys: number,
  paint: Ramp,
  roof: Ramp,
  lit: boolean,
) {
  const half = (w >> 1) + 1
  const gh = half + 1
  const top = g - storeys * 6 - gh
  const wy = gable(a, cx, top, half, roof, paint, 2, false, 1)
  const x = cx - (w >> 1) + 1
  wall(a, x, wy, w, g - wy, paint, false)
  a.vline(x, wy, g - wy, C.grey9).vline(x + w - 1, wy, g - wy, paint[3])
  for (let f = 0; f < storeys; f++) {
    const fy = wy + f * 6
    if (f === storeys - 1) {
      a.rect(cx, g - 5, 2, 5, C.tan1).set(cx + 1, g - 3, C.gold4)
      continue
    }
    if (w >= 10) pane(a, x + 2, fy + 2, 2, 3, lit).hline(x + 1, fy + 5, 4, C.grey9)
    if (w >= 10) pane(a, x + w - 4, fy + 2, 2, 3, lit)
    else pane(a, cx, fy + 2, 2, 3, lit)
  }
  return top
}

function piles(a: Art, x: number, g: number, w: number) {
  a.hline(x - 1, g - 3, w + 2, C.tan2).hline(x - 1, g - 4, w + 2, C.tan3)
  for (let i = 0; i < w; i += 3) a.vline(x + i, g - 2, 2, C.tan0)
}

function mast(a: Art, cx: number, y: number, h: number, flag: number, yards: number) {
  a.vline(cx, y - h, h, C.tan1)
  a.hline(cx - 3, y - h + 4, 7, C.tan2)
  if (yards > 1) a.hline(cx - 2, y - h + 1, 5, C.tan2)
  for (let i = 0; i < 4; i++) a.set(cx + 1 + i, y - h + (i >> 1), flag)
  a.set(cx + 1, y - h + 1, flag)
  for (let j = 1; j < 4; j++) a.set(cx - 3 - j, y - h + 4 + j * 2, C.grey5)
}

function mastHouse(look: Look): Art {
  const room = look.fh * 8 + 26
  let art = mastHouseOf(look, 0)
  for (let drop = 1; art.h > room && drop <= 3; drop++) art = mastHouseOf(look, drop)
  return art
}

function mastHouseOf(look: Look, drop: number): Art {
  const { a, w, x, g, st, lit, huge } = site(look)
  const roof = roofOf(look, ROOF_SLATE)
  const n = huge ? 3 : 1
  const hw = n === 1 ? Math.max(8, w - 8) & ~1 : Math.floor((w - 2) / 3) & ~1
  const total = hw * n + (n - 1)
  const left = x + ((w - total) >> 1)
  piles(a, x, g, w)
  for (let i = 0; i < n; i++) {
    const hcx = left + i * (hw + 1) + (hw >> 1) - 1
    const storeys = Math.max(1, st + 1 + (i === 1 ? 1 : 0) - drop)
    const top = narrowHouse(a, hcx, g - 4, hw, storeys, PAINTS[(look.variant + i) % 4], roof, lit)
    if (i === n >> 1) mast(a, hcx, top, st >= 3 && drop === 0 ? 12 : 9, C.red4, 1)
  }
  return finish(a)
}

function quayPair(look: Look): Art {
  const { a, w, x, g, st, lit, flip, huge } = site(look)
  const roof = roofOf(look, ROOF_SLATE)
  const n = huge ? 4 : 2
  const room = w - 4
  const hw = Math.floor((room - (n - 1)) / n) & ~1
  const left = flip ? x + 4 : x
  piles(a, x, g, w)
  for (let i = 0; i < n; i++) {
    const hcx = left + i * (hw + 1) + (hw >> 1) - 1
    narrowHouse(
      a,
      hcx,
      g - 4,
      hw,
      st + ((i + (flip ? 1 : 0)) % 2),
      PAINTS[(look.variant + i * 3) % 4],
      roof,
      lit,
    )
  }
  const px = flip ? x + 1 : x + w - 2
  const ph = st * 6 + 16
  a.vline(px, g - 4 - ph, ph, C.tan1)
  a.hline(px - 2, g - 4 - ph + 5, 5, C.tan2).rect(px - 1, g - 4 - ph + 3, 3, 2, C.tan0)
  for (let j = 0; j < 3; j++) {
    const dir = flip ? 1 : -1
    for (let i = 1; i <= 5 - j; i++) a.set(px + dir * i, g - 4 - ph + j, j === 1 ? C.grey9 : C.blue3)
  }
  return finish(a)
}

const CHALET_WOOD: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const CLOCK = rows('clock', '.hhh.', 'hhkhh', 'hhkkh', 'hhhhh', '.hhh.')
const CLOCK_SMALL = rows('clockSmall', 'hhh', 'hkk', 'hhh')

function chaletFloors(a: Art, x: number, g: number, w: number, st: number, lit: boolean) {
  const lower = st >= 2 ? 7 : 4
  a.rect(x, g - lower, w, lower, C.grey9)
    .hline(x, g - 1, w, C.grey7)
    .vline(x + w - 1, g - lower, lower, C.grey8)
  for (let i = 2; i < w - 3; i += 6) {
    if (lower < 7) break
    pane(a, x + i + 1, g - 5, 2, 3, lit)
    a.vline(x + i, g - 5, 3, C.green3).vline(x + i + 3, g - 5, 3, C.green2)
  }
  for (let f = 1; f < st || (st === 1 && f === 1); f++) {
    const fy = g - lower - f * 7 + (st === 1 ? 3 : 0)
    const fh = st === 1 ? 4 : 7
    wall(a, x, fy, w, fh, CHALET_WOOD, false)
    for (let j = fy + 1; j < fy + fh; j += 2) a.hline(x, j, w, C.tan2)
    for (let i = 3; i < w - 3; i += 5) pane(a, x + i, fy + 2, 2, 2, lit)
    a.hline(x - 1, fy + fh - 1, w + 2, C.tan4)
    for (let i = 0; i < w; i += 2) a.set(x + i, fy + fh - 2, i % 4 ? C.red4 : C.tan4)
    if (st === 1) break
  }
  return g - lower - Math.max(1, st - 1) * 7 + (st === 1 ? 3 : 0)
}

function chalet(look: Look): Art {
  const { a, w, x, g, st, lit, cx, big } = site(look)
  const roof = roofOf(look, CHALET_WOOD)
  const half = (w >> 1) + 3
  const wallTop = chaletFloors(a, x, g, w, st, lit)
  const gh = Math.ceil(half / 2) + 1
  const top = wallTop - gh
  gable(a, cx, top, half, roof, CHALET_WOOD, 2, true, 3)
  for (let i = 0; i < 3; i++) a.set(cx - 4 + i * 4, top + 3 + (i === 1 ? -2 : 0), C.grey7)
  const L = legend(roof, CHALET_WOOD)
  if (big) a.stamp(CLOCK, cx - 2, wallTop - 6, L)
  else a.stamp(CLOCK_SMALL, cx - 1, wallTop - 4, L)
  return finish(a)
}

function clockChalet(look: Look): Art {
  const { a, w, x, g, st, lit, cx, big } = site(look)
  const roof = roofOf(look, CHALET_WOOD)
  const wallTop = chaletFloors(a, x, g, w, st, lit)
  for (let i = 0; i < w; i += 2) a.set(x + i, wallTop, C.red4).set(x + i + 1, wallTop, C.grey9)
  const rh = big ? 5 : 4
  slabRoof(a, x - 3, wallTop - rh, w + 6, rh, roof, 3)
  const tw = big ? 7 : 5
  const tx = cx - (tw >> 1) + 1
  const th = big ? 8 : 6
  const ty = wallTop - rh - th + 2
  wall(a, tx, ty, tw, th, WALL.white, false)
  const L = legend(roof, WALL.white)
  if (big) a.stamp(CLOCK, tx + 1, ty + 1, L)
  else a.stamp(CLOCK_SMALL, tx + 1, ty + 1, L)
  cone(a, tx + (tw >> 1), ty - (big ? 5 : 4), tw + 2, big ? 5 : 4, [C.red4, C.red3, C.red2, C.red1], 1, false)
  a.set(tx + (tw >> 1), ty - (big ? 6 : 5), C.gold4)
  if (st >= 2)
    a.rect(x + 2, g - 6, 3, 4, C.blue4)
      .set(x + 3, g - 5, C.red4)
      .set(x + 3, g - 4, C.gold5)
  return finish(a)
}

const STRAW: Ramp = [C.gold4, C.gold3, C.tan2, C.tan1]
const KHATA = rows('khata', 'jj', 'jj')

function thatch(a: Art, x: number, y: number, w: number, h: number) {
  for (let j = 0; j < h; j++) {
    const ins = Math.max(0, Math.round((h - 1 - j) * 1.5) - 1)
    for (let i = x + ins; i < x + w - ins; i++) {
      let c: number = i - x < w * 0.35 ? STRAW[0] : i - x < w * 0.7 ? STRAW[1] : STRAW[2]
      if ((i + j * 2) % 5 === 0) c = STRAW[2]
      if (j === h - 1) c = (i & 1) === 0 ? STRAW[3] : STRAW[2]
      a.set(i, y + j, c)
    }
  }
}

function khataBody(a: Art, x: number, g: number, w: number, look: Look, wh: number, lit: boolean) {
  wall(a, x, g - wh, w, wh, WALL.white, false)
  a.hline(x, g - 1, w, C.blue3)
  const L = legend(STRAW, WALL.white, lit)
  for (let i = 2; i < w - 3; i += 6) {
    a.stamp(KHATA, x + i + 1, g - wh + 2, L)
    if (lit) a.rect(x + i + 1, g - wh + 2, 2, 2, C.gold4)
    a.vline(x + i, g - wh + 2, 2, C.blue4).vline(x + i + 3, g - wh + 2, 2, C.blue4)
  }
  a.rect(x + (side(look) ? w - 5 : 2), g - 5, 3, 5, C.tan1)
  const rh = 4 + Math.round(w / 8)
  thatch(a, x - 2, g - wh - rh + 1, w + 4, rh)
}

function wattle(a: Art, x: number, g: number, w: number, h: number) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) a.set(x + i, g - 1 - j, (i + j) % 2 ? C.tan2 : C.tan3)
  for (let i = 0; i < w; i += 3) a.vline(x + i, g - h - 1, h + 1, C.tan0)
  for (let i = 0; i < w; i += 6) a.rect(x + i, g - h - 3, 2, 2, C.red3).set(x + i, g - h - 3, C.red4)
}

function khata(look: Look): Art {
  const { a, w, x, g, st, lit, flip } = site(look)
  const hw = Math.max(10, w - 4)
  const hx = flip ? x + w - hw : x
  khataBody(a, hx, g - 1, hw, look, 4 + st * 2, lit)
  const fw = w + 2
  wattle(a, x - 1, g, flip ? 6 : fw, 3)
  if (flip) wattle(a, x + 9, g, fw - 10, 3)
  else wattle(a, x - 1, g, fw - 10, 3)
  return finish(a)
}

function stakeRing(a: Art, x: number, g: number, w: number, h: number, gate: number) {
  for (let i = 0; i < w; i++) {
    if (i >= gate && i < gate + 3) continue
    const ht = h + (i % 3 === 1 ? 1 : 0)
    a.vline(x + i, g - ht, ht, i % 2 ? C.tan1 : C.tan2).set(x + i, g - ht - 1, C.tan3)
  }
  a.hline(x, g - h + 2, w, C.tan0)
}

function watchKhata(look: Look): Art {
  const { a, w, x, g, st, lit, flip } = site(look)
  const tw = 5
  const tx = flip ? x : x + w - tw
  const th = 12 + st * 5
  a.vline(tx, g - th, th, C.tan1).vline(tx + tw - 1, g - th, th, C.tan0)
  for (let j = 4; j < th - 3; j += 4)
    for (let i = 0; i < tw; i++) a.set(tx + i, g - j - Math.round(i * 0.75), C.tan2)
  a.rect(tx - 1, g - th - 3, tw + 2, 3, C.tan2).hline(tx - 1, g - th - 1, tw + 2, C.tan1)
  cone(a, tx + (tw >> 1), g - th - 7, tw + 4, 4, STRAW, 1)
  const hw = Math.max(10, w - tw - 2)
  const hx = flip ? x + w - hw : x
  khataBody(a, hx, g - 1, hw, look, 4 + st * 2, lit)
  stakeRing(a, x - 1, g, w + 2, 4 + st, flip ? w - 4 : 3)
  return finish(a)
}

const BLACK_BOARD: Ramp = [C.grey4, C.grey3, C.grey3, C.grey2]
const PITCH: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const CROSS = rows('cross', '.V.', 'VVV', '.V.')
const SHOE = rows('horseshoe', 'u.u', 'u.u', '.u.')
const CHARM_KEY = { V: C.tan3, u: C.grey7 }

function charmHouse(a: Art, cx: number, g: number, w: number, storeys: number, lit: boolean) {
  const half = (w >> 1) + 1
  const top = g - storeys * 7 - half - 3
  const wy = gable(a, cx, top, half, PITCH, BLACK_BOARD, 2, false, 1)
  const x = cx - (w >> 1) + 1
  wall(a, x, wy, w, g - wy, BLACK_BOARD, false)
  for (let i = x + 1; i < x + w - 1; i += 2) a.vline(i, wy + 1, g - wy - 2, C.grey2)
  a.rect(cx, g - 6, 2, 6, C.tan0).set(cx + 1, g - 4, C.grey6)
  a.stamp(SHOE, cx, g - 10, CHARM_KEY)
  a.stamp(CROSS, cx, wy - 4, CHARM_KEY)
  for (let f = 0; f < storeys - 1; f++) {
    const fy = wy + f * 7 + 2
    a.rect(x + 1, fy, 2, 3, lit ? C.gold3 : C.gold0).vline(x + 1, fy, 3, C.tan0)
    if (w >= 10)
      a.rect(x + w - 3, fy, 2, 3, C.gold0)
        .set(x + w - 3, fy + 1, C.tan1)
        .set(x + w - 2, fy, C.tan1)
  }
  a.set(x - 1, wy, C.green2).vline(x - 1, wy + 1, 2, C.tan2)
  return top
}

function stake(a: Art, x: number, g: number, h: number) {
  a.vline(x, g - h, h, C.tan1).vline(x + 1, g - h, h, C.tan0)
  a.hline(x - 1, g - h + 3, 4, C.grey5)
  for (let j = 0; j < 4; j++) {
    const half = 4 - j
    for (let i = -half; i <= half + 1; i++) a.set(x + i, g - 1 - j, (i + j) % 2 ? C.tan2 : C.tan3)
  }
}

function charmRow(look: Look): Art {
  const { a, w, x, g, st, lit, flip, huge } = site(look)
  const sw = 6
  const hw = Math.max(8, w - sw - 2) & ~1
  const hx = flip ? x + w - hw : x
  if (huge) {
    const each = Math.floor((hw - 1) / 2) & ~1
    charmHouse(a, hx + (each >> 1) - 1, g, each, st + 1, lit)
    charmHouse(a, hx + each + 1 + (each >> 1) - 1, g, each, st, lit)
  } else charmHouse(a, hx + (hw >> 1) - 1, g, hw, st + 1, lit)
  stake(a, flip ? x + 2 : x + w - 4, g, 10 + st * 3)
  return finish(a)
}

function pyreSquare(look: Look): Art {
  const { a, w, x, g, st, lit, cx, huge } = site(look)
  const n = huge ? 3 : 2
  const hw = Math.max(6, Math.floor((w - 8) / n)) & ~1
  for (let i = 0; i < n; i++) {
    const left = i < n / 2
    const base = left ? x + i * (hw + 1) : x + w - (n - i) * (hw + 1) + 1
    charmHouse(a, base + (hw >> 1) - 1, g, hw, st + (i === 0 ? 1 : 0), lit)
  }
  a.rect(cx - 3, g - 2, 8, 2, C.grey6).hline(cx - 3, g - 2, 8, C.grey8)
  stake(a, cx, g - 2, 12 + st * 3)
  for (let j = 0; j < 8; j += 2)
    a.set(cx + 4 + (j >> 2), g - 3 - j, C.tan2).set(cx + 3 + (j >> 2), g - 4 - j, C.tan1)
  return finish(a)
}

const CANVAS: Ramp = [C.tan5, C.tan5, C.tan4, C.tan3]
const SCORCH: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const JAG = [0, 2, 1, 3, 0, 1, 4, 2, 0]

function tent(a: Art, cx: number, g: number, w: number, h: number, pennant: number) {
  for (let j = 0; j < h; j++) {
    const half = Math.max(1, Math.round(((j + 1) * w) / 2 / h))
    for (let i = -half + 1; i <= half; i++)
      a.set(cx + i, g - h + j, i <= 0 ? CANVAS[0] : i === half ? CANVAS[3] : CANVAS[2])
  }
  for (let j = 0; j < h >> 1; j++) a.hline(cx - (j >> 1), g - (h >> 1) + j, (j >> 1) * 2 + 1, C.gold0)
  a.vline(cx, g - h - 3, 3, C.tan1)
    .set(cx + 1, g - h - 3, pennant)
    .set(cx + 2, g - h - 3, pennant)
    .set(cx + 1, g - h - 2, pennant)
}

function ruin(a: Art, x: number, g: number, w: number, h: number, gapAt: number, gapW: number) {
  for (let i = 0; i < w; i++) {
    const ht = Math.max(2, h - JAG[(i * 5 + w) % JAG.length] * (i > w * 0.4 ? 2 : 1))
    for (let j = 0; j < ht; j++) {
      if (i >= gapAt && i < gapAt + gapW && j < h - 4) continue
      let c: number = i >= w - 2 ? SCORCH[2] : SCORCH[1]
      if (j >= ht - 2) c = (i + j) % 3 === 0 ? C.grey1 : C.grey2
      else if (j === 0) c = SCORCH[3]
      else if ((i * 3 + j * 5) % 11 === 0) c = SCORCH[0]
      a.set(x + i, g - 1 - j, c)
    }
  }
}

function burntShell(look: Look): Art {
  const { a, w, x, g, st, lit, cx, big } = site(look)
  const h = 6 + st * 5
  const tw = big ? 10 : 8
  tent(a, cx + 1, g, tw, big ? 9 : 7, C.red4)
  const gapW = big ? 8 : 6
  ruin(a, x, g, w, h, (w >> 1) - (gapW >> 1), gapW)
  for (let k = 0; k < 3; k++) {
    const rx = x + 2 + k * Math.max(3, (w - 4) >> 2)
    for (let j = 0; j < 4 + k; j++) a.set(rx + j, g - h - 1 - j, C.grey1)
  }
  for (let f = 0; f < st - 1; f++)
    for (const wx of [x + 2, x + w - 4])
      a.rect(wx, g - h + 3 + f * 5, 2, 3, C.gold0).set(wx, g - h + 2 + f * 5, C.grey1)
  if (lit) a.set(cx + 1, g - 2, C.gold4).set(cx, g - 2, C.red4)
  return finish(a)
}

function campRuin(look: Look): Art {
  const { a, w, x, g, st, lit, flip, big, huge } = site(look)
  const rw = Math.max(5, Math.round(w * 0.35))
  const rx = flip ? x + w - rw : x
  const h = 8 + st * 5
  for (let i = 0; i < rw; i++) {
    const ht = Math.max(3, h - Math.round((flip ? i : rw - 1 - i) * (h / rw)) - JAG[i % JAG.length])
    a.vline(rx + i, g - ht, ht, i % 3 ? SCORCH[1] : SCORCH[2]).set(rx + i, g - ht, C.grey2)
  }
  a.rect(rx + (rw >> 1) - 1, g - h + 4, 2, 3, C.gold0)
  const free = w - rw
  const fx = flip ? x : x + rw
  const n = huge ? 3 : big ? 2 : 1
  for (let i = 0; i < n; i++) {
    const tw = i === 0 ? 10 : 8
    const tcx = fx + Math.round(((i + 0.5) * free) / n)
    tent(a, tcx, g, tw, i === 0 ? 8 + st : 6 + st, i % 2 ? C.gold4 : C.red4)
  }
  const px = flip ? fx + free - 2 : fx + 1
  for (let j = 0; j < 10; j++)
    a.set(px - 1 + (j >> 2), g - 1 - j, C.grey4).set(px + 1 - (j >> 2), g - 1 - j, C.grey5)
  a.set(px, g - 11, C.grey8)
  if (lit) a.set(px + (flip ? -2 : 2), g - 1, C.gold5).set(px + (flip ? -2 : 2), g - 2, C.red4)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  spice_ports: (look) => pick(look, [arcadeHouse, domeTower])(look),
  hanse_towns: (look) => pick(look, [hanseGable, hanseRow])(look),
  hunting_lodges: (look) => pick(look, [gableLodge, longLodge])(look),
  galleon_harbours: (look) => pick(look, [mastHouse, quayPair])(look),
  alpine_guilds: (look) => pick(look, [chalet, clockChalet])(look),
  cossack_marches: (look) => pick(look, [khata, watchKhata])(look),
  witch_trials: (look) => pick(look, [charmRow, pyreSquare])(look),
  thirty_years: (look) => pick(look, [burntShell, campRuin])(look),
}
