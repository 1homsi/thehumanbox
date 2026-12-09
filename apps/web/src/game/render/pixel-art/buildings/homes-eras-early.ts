import {
  Art,
  C,
  DOOR,
  ROOF,
  WALL,
  WINDOW,
  finish,
  flatRoof,
  gable,
  isLit,
  legend,
  rows,
  wall,
} from './kit.ts'
import type { Look, Ramp } from './kit.ts'
import { eaveOn, flatOn, plot } from './house-forms.ts'
import { MUD, barkHut, earlyHome, earlyRoof, roundHouse, tent } from './homes-early.ts'
import { cone, dome } from './shapes.ts'
import {
  accent,
  apartments,
  big,
  bungalow,
  capsuleTower,
  columnHouse,
  cubeHouse,
  PORTHOLE,
  ecoHome,
  ecoTower,
  glassTower,
  grand,
  grandVilla,
  logHouse,
  manor,
  mansard,
  mansion,
  modernVilla,
  mudBrickHouse,
  podHome,
  porchHouse,
  roofOf,
  rowhouse,
  side,
  stackHome,
  steppedGable,
  stoneCottage,
  stoneHouse,
  tenement,
  thatchCottage,
  timberCottage,
  timberGable,
  towerH,
  townhouse,
  villa,
  wallW,
  whiteHouse,
} from './homes.ts'
import type { EraHomes } from './home-by-era.ts'

const sizeOf = (look: Look) => (look.fw <= 1 ? 0 : look.fw === 2 ? 1 : 2)
const tallKind = (look: Look) => look.kind === 'Apartment' || look.kind === 'Skyscraper'
const smallKind = (look: Look) => look.kind === 'Hut' || look.kind === 'House' || look.kind === 'Tent'
const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]

const EARTH: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const SAND: Ramp = [C.tan5, C.tan5, C.tan4, C.tan3]
const QUBIT: Ramp = [C.plum3, C.plum2, C.plum1, C.plum0]

function leanTo(look: Look): Art {
  const roof = earlyRoof(look)
  const [w, h] = (
    [
      [9, 6],
      [15, 9],
      [21, 12],
    ] as const
  )[sizeOf(look)]
  const a = new Art(w + 10, h + 8)
  const x = 5
  const g = h + 5
  for (let i = 0; i < w; i++) {
    const top = g - h + Math.floor((i * (h - 1)) / (w - 1))
    a.set(x + i, top - 1, roof[0])
    a.set(x + i, top, i > w * 0.6 ? roof[2] : roof[1])
    for (let y = top + 1; y < g; y++) a.set(x + i, y, C.gold0)
  }
  a.vline(x, g - h - 2, h + 2, C.tan2).set(x, g - h - 3, C.tan3)
  a.vline(x + Math.round(w * 0.45), g - Math.round(h * 0.55), Math.round(h * 0.55), C.tan1)
  if (w >= 15) {
    a.set(x + 3, g - 1, C.red4).set(x + 3, g - 2, isLit(look) ? C.gold5 : C.gold4)
    a.set(x + 2, g - 1, C.grey5).set(x + 4, g - 1, C.grey5)
  }
  return finish(a)
}

function stoneHut(look: Look): Art {
  const s = sizeOf(look)
  const r = [4, 6, 9][s]
  const wh = [2, 3, 5][s]
  const a = new Art(r * 2 + 8, r + wh + 8)
  const cx = (a.w >> 1) - 1
  const top = 3
  const g = top + r + wh
  dome(a, cx, top, r, WALL.stone)
  a.rect(cx - r + 1, top + r, r * 2, wh, C.grey7)
  a.rect(cx + r - (s === 0 ? 1 : 2), top + r, s === 0 ? 1 : 2, wh, C.grey6)
  a.hline(cx - r + 1, g - 1, r * 2, C.grey5)
  if (s > 0) {
    a.hline(cx - r + 3, top + r + 1, 2, C.grey6).hline(cx + 2, top + r - 2, 2, C.grey6)
    a.hline(cx - 2, top + 2, 2, C.grey9).set(cx - r + 3, top + r - 2, C.grey6)
  }
  const cap = earlyRoof(look)
  a.hline(cx, top, 2, cap[1])
    .hline(cx - 1, top + 1, 4, cap[2])
    .set(cx - 1, top + 1, cap[1])
  const dw = s === 2 ? 3 : 2
  const dh = Math.min(wh + 1, s === 0 ? 3 : 5)
  a.rect(cx - (dw >> 1) + 1, g - dh, dw, dh, C.gold0).hline(cx - (dw >> 1), g - dh - 1, dw + 2, C.grey9)
  return finish(a)
}

function pitHouse(look: Look): Art {
  const s = sizeOf(look)
  const [w, h] = (
    [
      [10, 5],
      [18, 8],
      [26, 11],
    ] as const
  )[s]
  const a = new Art(w + 8, h + 10)
  const cx = (a.w >> 1) - 1
  const top = 5
  const g = top + h
  cone(a, cx, top, w, h, EARTH, 4, false)
  const turf = earlyRoof(look)
  for (let i = -1; i <= 2; i++) a.set(cx + i, top, turf[1])
  a.set(cx - 2, top + 1, turf[2]).set(cx + 3, top + 1, turf[3])
  if (s > 0) {
    a.set(cx - (w >> 2), top + (h >> 1), turf[1]).set(cx - (w >> 2) + 1, top + (h >> 1), turf[2])
    a.set(cx + (w >> 2) + 1, top + (h >> 1) + 1, turf[3])
  }
  a.set(cx - 1, top - 2, C.tan2)
    .set(cx, top - 1, C.tan2)
    .set(cx + 1, top - 1, C.tan1)
    .set(cx + 2, top - 2, C.tan1)
  const dw = s === 2 ? 4 : s === 1 ? 3 : 2
  const dh = s === 0 ? 2 : 4
  const dx = cx - (dw >> 1) + 1
  a.rect(dx, g - dh, dw, dh, C.gold0)
  a.hline(dx - 1, g - dh - 1, dw + 2, C.tan3)
    .vline(dx - 1, g - dh, dh, C.tan2)
    .vline(dx + dw, g - dh, dh, C.tan1)
  return finish(a)
}

function stoneAgeHome(look: Look): Art {
  switch (look.land) {
    case 'snow':
    case 'turf':
    case 'adobe':
    case 'stilt':
    case 'longhouse':
      return earlyHome(look)
    default:
      return pick(look, [
        (l: Look) => roundHouse(l, earlyRoof(l)),
        stoneHut,
        pitHouse,
        (l: Look) => roundHouse(l, earlyRoof(l)),
      ])(look)
  }
}

function courtHouse(look: Look): Art {
  const w = wallW(look)
  const { a, g, x } = plot(look, w)
  const [cloth, clothShade] = accent(look)
  const top = flatOn(a, look, x, g, {
    w,
    floors: 1,
    floorH: big(look) ? 9 : 8,
    roof: ROOF.wood,
    wall: MUD,
    window: WINDOW.slit,
    door: DOOR.open,
    bays: big(look) ? 4 : 3,
    doorAt: side(look) ? 0 : 1,
    footing: C.tan1,
  })
  const aw = Math.round(w * 0.5)
  const ax = side(look) ? x + w - aw : x
  a.vline(ax, top - 5, 5, C.tan1).vline(ax + aw - 1, top - 5, 5, C.tan1)
  for (let i = 0; i < aw; i++)
    a.set(ax + i, top - 6, i % 4 < 2 ? cloth : C.tan5).set(ax + i, top - 5, i % 4 < 2 ? clothShade : C.tan4)
  const lx = side(look) ? x - 2 : x + w
  for (let j = 0; j < (big(look) ? 9 : 8); j++) {
    a.set(lx, g - 1 - j, C.tan1).set(lx + 2, g - 1 - j, C.tan1)
    if (j % 2 === 1) a.set(lx + 1, g - 1 - j, C.tan2)
  }
  const jx = side(look) ? x + 2 : x + w - 5
  a.stamp(rows('jar', '.r.', 'rRr', 'rRq'), jx, g - 3, legend(ROOF.tile, MUD))
  return finish(a)
}

function ironRoundhouse(look: Look): Art {
  return roundHouse(look, earlyRoof(look), WALL.stone)
}

function insula(look: Look): Art {
  const w = wallW(look)
  const { a, g, x } = plot(look, w)
  const floorsUp = big(look) ? 3 : 2
  eaveOn(a, look, x, g, {
    w,
    floors: floorsUp,
    floorH: 6,
    roofH: 4,
    hip: 1,
    roof: roofOf(look, ROOF.tile),
    wall: WALL.plaster,
    window: WINDOW.arch,
    door: DOOR.arch,
    bays: big(look) ? 3 : 2,
    doorAt: side(look),
    band: C.red3,
    footing: C.grey6,
  })
  a.hline(x, g - 7, w, C.tan3)
  return finish(a)
}

function decoHouse(look: Look): Art {
  const w = wallW(look)
  const { a, g, x, cx } = plot(look, w)
  const lit = isLit(look)
  const L = legend(ROOF.dark, SAND, lit)
  const [band, bandShade] = accent(look)
  const h = big(look) ? 15 : 12
  wall(a, x, g - h, w, h, SAND, false)
  a.set(x, g - h, 0).set(x + w - 1, g - h, 0)
  a.hline(x + 1, g - h + 1, w - 2, band).hline(x, g - h + 2, w, bandShade)
  a.hline(x, g - 8, w, C.tan3)
  const ww = Math.max(4, Math.round(w * 0.36))
  a.rect(x + 2, g - h + 4, ww, 3, L.x)
    .hline(x + 2, g - h + 4, ww, L.w)
    .vline(x + 2 + (ww >> 1), g - h + 4, 3, C.tan5)
  a.rect(x + w - 2 - ww, g - h + 4, ww, 3, L.x).hline(x + w - 2 - ww, g - h + 4, ww, L.w)
  a.vline(x + w - 2 - ww + (ww >> 1), g - h + 4, 3, C.tan5)
  a.stamp(DOOR.panel, cx - 1, g - 6, L)
  a.stamp(WINDOW.round, side(look) ? x + 2 : x + w - 6, g - 6, L)
  const pw = Math.max(6, Math.round(w * 0.4))
  a.rect(cx - (pw >> 1) + 1, g - h - 2, pw, 2, C.tan5).hline(cx - (pw >> 1) + 1, g - h - 2, pw, C.grey9)
  a.rect(cx - (pw >> 2) + 1, g - h - 4, pw >> 1, 2, C.tan5).hline(
    cx - (pw >> 2) + 1,
    g - h - 4,
    pw >> 1,
    C.grey9,
  )
  a.vline(cx, g - h - 8, 4, C.grey5)
    .set(cx + 1, g - h - 8, band)
    .set(cx + 2, g - h - 8, band)
    .set(cx + 1, g - h - 7, bandShade)
  return finish(a)
}

function decoTower(look: Look): Art {
  const w = Math.min(wallW(look), 26)
  const { a, g, cx } = plot(look, w)
  const lit = isLit(look)
  const [band] = accent(look)
  const total = towerH(look) - 8
  const stages = [
    { sw: w, sh: Math.round(total * 0.5) },
    { sw: w - 6, sh: Math.round(total * 0.3) },
    { sw: w - 12, sh: Math.round(total * 0.2) },
  ].filter((s) => s.sw >= 4)
  let y = g
  stages.forEach((s, n) => {
    const sx = cx - (s.sw >> 1) + 1
    wall(a, sx, y - s.sh, s.sw, s.sh, SAND, false)
    for (let i = sx + 1; i < sx + s.sw - 1; i += 3) {
      for (let j = y - s.sh + 2; j < y - (n === 0 ? 6 : 1); j += 3) {
        const on = lit && (i + j + look.variant) % 4 === 0
        a.vline(i, j, 2, on ? C.gold5 : C.blue2)
      }
    }
    a.hline(sx, y - s.sh, s.sw, C.grey9).hline(sx, y - s.sh + 1, s.sw, n === 0 ? band : C.tan4)
    y -= s.sh
  })
  a.stamp(DOOR.double, cx - 2, g - 7, legend(ROOF.dark, SAND, lit))
  a.hline(cx - 1, y - 1, 4, C.gold4).hline(cx, y - 2, 2, C.gold5)
  a.vline(cx, y - 7, 5, C.grey7)
    .vline(cx + 1, y - 6, 4, C.grey5)
    .set(cx, y - 8, lit ? C.red4 : C.grey8)
  return finish(a)
}

function smartHome(look: Look): Art {
  const w = wallW(look)
  const { a, g, x } = plot(look, w)
  const lit = isLit(look)
  const L = legend(ROOF.dark, WALL.white, lit)
  const [trim] = accent(look)
  const flip = side(look) === 1
  const low = 8
  const rise = big(look) ? 6 : 4
  for (let i = 0; i < w; i++) {
    const t = flip ? w - 1 - i : i
    const top = g - low - Math.round((t * rise) / (w - 1))
    a.vline(x + i, top, g - top, i >= w - 2 ? C.grey8 : C.grey9)
    a.set(x + i, top - 1, C.grey4).set(x + i, top - 2, C.blue1)
    if (i % 3 !== 2) a.set(x + i, top - 2, C.blue3)
  }
  a.hline(x, g - 1, w, C.grey6)
  const gx = flip ? x + 2 : x + 6
  const gw = w - 8
  a.rect(gx, g - 6, gw, 4, L.x).hline(gx, g - 6, gw, L.w)
  for (let i = gx + 3; i < gx + gw - 1; i += 4) a.vline(i, g - 6, 4, C.grey9)
  const dx = flip ? x + w - 5 : x + 1
  a.stamp(DOOR.glass, dx, g - 5, L)
  a.hline(x, g - 8, w, trim)
  const px = flip ? x + 1 : x + w - 4
  const py = g - low - (flip ? rise : rise) - 3
  a.stamp(rows('dish', 'h..h', '.hh.', '.u..'), px, py, L)
  return finish(a)
}

function condoTower(look: Look): Art {
  const w = Math.min(wallW(look), 30)
  const { a, g, x, cx } = plot(look, w)
  const lit = isLit(look)
  const [rail] = accent(look)
  const h = towerH(look) - 6
  wall(a, x, g - h, w, h, WALL.glass, false)
  for (let j = g - h + 3; j < g - 6; j += 4) {
    a.hline(x - 1, j, w + 2, C.grey9).hline(x - 1, j + 1, w + 2, C.grey7)
    for (let i = x + 1; i < x + w - 1; i += 4) {
      if (lit && (i + j + look.variant) % 5 === 0) a.rect(i, j - 2, 2, 2, C.gold5)
    }
    if (((j - g + h) / 4) % 2 < 1) a.hline(x - 1, j, 4, rail)
    else a.hline(x + w - 3, j, 4, rail)
  }
  a.vline(x + (w >> 1), g - h, h - 6, C.blue3)
  a.rect(x, g - 6, w, 6, C.grey8).hline(x, g - 6, w, C.grey9)
  a.stamp(DOOR.glass, cx - 1, g - 5, legend(ROOF.dark, WALL.white, lit))
  flatRoof(a, x - 1, g - h - 2, w + 2, 2, [C.grey9, C.grey8, C.grey7, C.grey6])
  a.rect(x + 2, g - h - 4, 5, 2, C.green2)
    .hline(x + 2, g - h - 5, 5, C.green3)
    .set(x + 4, g - h - 6, C.green4)
  a.stamp(rows('dish', 'h..h', '.hh.', '.u..'), x + w - 7, g - h - 5, legend(ROOF.dark, WALL.white, lit))
  return finish(a)
}

function googieHouse(look: Look): Art {
  const w = wallW(look)
  const { a, g, x } = plot(look, w)
  const lit = isLit(look)
  const L = legend(ROOF.dark, WALL.white, lit)
  const [pop, popShade] = accent(look)
  const wh = 8
  const dip = Math.max(2, Math.round(w * 0.14))
  const mid = Math.round(w * 0.42)
  for (let i = -2; i < w + 2; i++) {
    const d = i < mid ? Math.round(((mid - i) * dip) / mid) : Math.round(((i - mid) * (dip + 2)) / (w - mid))
    const top = g - wh - 1 - d
    a.set(x + i, top - 1, C.grey9).set(x + i, top, i > mid ? C.grey7 : C.grey8)
    if (i >= 0 && i < w) a.vline(x + i, top + 1, g - top - 1, i >= w - 2 ? C.grey8 : C.grey9)
  }
  const sw = Math.max(4, Math.round(w * 0.22))
  const sx = side(look) ? x + w - sw : x
  wall(a, sx, g - wh - dip - 4, sw, wh + dip + 4, WALL.stone, false)
  a.hline(sx, g - wh - dip - 4, sw, C.grey9)
  const gx = side(look) ? x + 1 : x + sw + 1
  const gw = w - sw - 2
  a.rect(gx, g - 7, gw, 5, L.x).hline(gx, g - 7, gw, L.w)
  for (let i = gx + 3; i < gx + gw - 1; i += 4) a.vline(i, g - 7, 5, C.grey9)
  a.rect(gx + gw - 4, g - 6, 3, 6, pop)
    .vline(gx + gw - 2, g - 6, 6, popShade)
    .set(gx + gw - 4, g - 3, C.gold5)
  a.hline(x, g - 1, w, C.grey6)
  const px = side(look) ? x - 3 : x + w + 2
  a.vline(px, g - wh - dip - 9, wh + dip + 9, C.grey6)
  a.stamp(rows('star', '.y.', 'yYy', '.y.'), px - 1, g - wh - dip - 11, L)
  return finish(a)
}

function bunkerHome(look: Look): Art {
  const s = sizeOf(look)
  const r = [4, 7, 10][s]
  const a = new Art(r * 2 + 12, r + 14)
  const cx = (a.w >> 1) - 1
  const g = a.h - 3
  const top = g - r - 2
  const lit = isLit(look)
  const [mark] = accent(look)
  dome(a, cx, top, r, WALL.concrete)
  a.rect(cx - r + 1, g - 2, r * 2, 2, C.grey6).hline(cx - r + 1, g - 2, r * 2, C.grey8)
  for (let i = -r + 3; i < r - 1; i += 4) a.set(cx + i, top + r - 3, C.grey6)
  const dw = s === 0 ? 2 : 4
  a.rect(cx - (dw >> 1) + 1, g - (s === 0 ? 3 : 5), dw, s === 0 ? 3 : 5, C.grey4)
  a.hline(cx - (dw >> 1), g - (s === 0 ? 4 : 6), dw + 2, C.grey9)
  if (s > 0) a.set(cx + 1, g - 3, lit ? C.gold5 : C.gold3).hline(cx - 1, g - 4, 4, mark)
  a.vline(cx + r - 3, top - 2, 4, C.grey5).hline(cx + r - 4, top - 3, 3, C.grey7)
  a.vline(cx - r + 3, top - 4, 6, C.grey6).set(cx - r + 3, top - 5, lit ? C.red4 : C.red3)
  if (s > 0) a.stamp(rows('slit', 'wx'), cx - r + 4, top + r - 5, legend(ROOF.dark, WALL.concrete, lit))
  return finish(a)
}

function brutalTower(look: Look): Art {
  const w = Math.min(wallW(look), 30)
  const { a, g, x, cx } = plot(look, w)
  const lit = isLit(look)
  const [sign, signShade] = accent(look)
  const h = towerH(look) - 10
  wall(a, x, g - h, w, h, WALL.concrete, false)
  const core = side(look) ? x + w - 4 : x
  a.rect(core, g - h - 3, 4, h + 3, C.grey7)
    .vline(core + 3, g - h - 3, h + 3, C.grey6)
    .hline(core, g - h - 3, 4, C.grey9)
  for (let j = g - h + 2; j < g - 6; j += 2) a.set(core + 1, j, C.grey4)
  const fx = side(look) ? x + 1 : x + 5
  const fw = w - 6
  for (let j = g - h + 2; j < g - 7; j += 5) {
    for (let i = fx; i < fx + fw - 2; i += 4) {
      const on = lit && (i + j + look.variant) % 3 === 0
      a.rect(i, j, 3, 3, on ? C.gold4 : C.grey3).hline(i, j, 3, on ? C.gold5 : C.blue2)
      a.hline(i, j + 3, 3, C.grey9)
    }
  }
  a.rect(cx - 1, g - 5, 4, 5, C.grey3).hline(cx - 2, g - 6, 6, C.grey9)
  const ty = g - h - 1
  const ox = side(look) ? x + 3 : x + w - 9
  a.rect(ox, ty - 4, 6, 4, C.grey6)
    .hline(ox, ty - 4, 6, C.grey8)
    .vline(ox + 5, ty - 3, 3, C.grey5)
  const ax = side(look) ? x + w - 12 : x + 7
  a.stamp(rows('atom', '.pp.', 'p..p', 'pyyp', 'p..p', '.pp.'), ax, ty - 6, {
    p: sign,
    y: lit ? C.gold5 : signShade,
  })
  a.vline(ax + 1, ty - 1, 1, C.grey5).vline(ax + 2, ty - 1, 1, C.grey5)
  return finish(a)
}

function cube(a: Art, x: number, y: number, s: number, glow: number) {
  a.rect(x, y, s, s, QUBIT[1])
  a.hline(x, y, s, QUBIT[0])
    .vline(x + s - 1, y + 1, s - 1, QUBIT[2])
    .hline(x, y + s - 1, s, QUBIT[3])
  a.set(x, y, glow)
    .set(x + s - 1, y, glow)
    .set(x, y + s - 1, glow)
    .set(x + s - 1, y + s - 1, glow)
}

function qubitHome(look: Look): Art {
  const s = [6, 9, 13][sizeOf(look)]
  const a = new Art(s + 16, s + 14)
  const cx = (a.w >> 1) - 1
  const g = a.h - 3
  const lit = isLit(look)
  const glow = lit ? C.gold5 : C.blue5
  const [ring, ringShade] = accent(look)
  const x = cx - (s >> 1) + 1
  const y = g - s - 3
  a.hline(x - 1, g - 1, s + 2, C.grey5).hline(x, g - 2, s, C.grey7)
  a.set(x + 1, g - 3, glow).set(x + s - 2, g - 3, glow)
  cube(a, x, y, s, glow)
  const my = y + (s >> 1)
  a.hline(x - 3, my, 3, ring).hline(x + s, my, 3, ringShade)
  a.set(x - 4, my - 1, ring).set(x + s + 3, my - 1, ringShade)
  a.hline(x - 3, my - 2, 2, ring).hline(x + s + 1, my - 2, 2, ringShade)
  if (s >= 9) {
    a.rect(x + 2, y + 2, s - 4, 2, lit ? C.gold4 : C.blue3).hline(x + 2, y + 2, s - 4, glow)
    a.rect(cx, y + s - 4, 2, 3, C.grey1).hline(cx, y + s - 4, 2, glow)
  } else a.rect(x + 2, y + 2, 2, 2, glow)
  a.set(cx, y - 2, glow).set(cx + 1, y - 2, glow)
  return finish(a)
}

function latticeHome(look: Look): Art {
  const s = [4, 6, 8][sizeOf(look)]
  const a = new Art(s * 3 + 12, s * 2 + 14)
  const g = a.h - 3
  const lit = isLit(look)
  const glow = lit ? C.gold5 : C.blue5
  const [line] = accent(look)
  const flip = side(look) === 1
  const x0 = 5
  const xs = flip ? [x0 + s * 2 - 2, x0 + s - 1, x0] : [x0, x0 + s - 1, x0 + s * 2 - 2]
  const ys = [g - s, g - s - (s >> 1) - 1, g - s * 2 - 2]
  a.hline(x0 - 1, g, s * 3, C.grey5)
  for (let n = 0; n < 3; n++) {
    if (n > 0) a.vline(xs[n] + (s >> 1), ys[n] + s, g - ys[n] - s, line)
    cube(a, xs[n], ys[n], s, glow)
    if (s >= 6) a.rect(xs[n] + 2, ys[n] + 2, s - 4, s >= 8 ? 2 : 1, lit ? C.gold4 : C.blue3)
  }
  a.rect(xs[0] + (s >> 1) - 1, g - 3, 2, 3, C.grey1).hline(xs[0] + (s >> 1) - 1, g - 3, 2, glow)
  return finish(a)
}

function latticeTower(look: Look): Art {
  const s = Math.min(18, Math.max(8, wallW(look) - 12))
  const { a, g, cx } = plot(look, s + 8)
  const lit = isLit(look)
  const glow = lit ? C.gold5 : C.blue5
  const [line] = accent(look)
  const n = Math.max(2, Math.floor((towerH(look) - 8) / (s - 2)))
  a.hline(cx - (s >> 1) - 1, g - 1, s + 4, C.grey5)
  let y = g - 1
  for (let k = 0; k < n; k++) {
    const off = k % 2 === 0 ? -2 : 2
    const x = cx - (s >> 1) + 1 + (look.variant % 2 ? -off : off)
    const cs = s - (k === n - 1 ? 2 : 0)
    y -= cs - 1
    cube(a, x, y, cs, glow)
    a.rect(x + 2, y + 2, cs - 4, 2, lit && (k + look.variant) % 2 === 0 ? C.gold4 : C.blue3)
    a.hline(x + 2, y + 2, cs - 4, glow)
    if (k % 2 === 1) a.vline(x + (cs >> 1), y + 5, cs - 7, line)
  }
  a.rect(cx, g - 5, 2, 4, C.grey1).hline(cx, g - 5, 2, glow)
  a.set(cx, y - 3, glow)
    .set(cx + 1, y - 3, glow)
    .set(cx, y - 4, QUBIT[0])
    .set(cx + 1, y - 4, QUBIT[1])
  a.set(cx - 1, y - 3, QUBIT[1])
    .set(cx + 2, y - 3, QUBIT[2])
    .set(cx, y - 2, QUBIT[2])
    .set(cx + 1, y - 2, QUBIT[3])
  return finish(a)
}

function landerHome(look: Look): Art {
  const w = wallW(look)
  const { a, g, x, cx } = plot(look, w)
  const lit = isLit(look)
  const L = legend(ROOF.slate, WALL.white, lit)
  const [flag, flagShade] = accent(look)
  const bh = big(look) ? 8 : 6
  const by = g - 4 - bh
  const bx = x + 2
  const bw = w - 4
  a.rect(bx, by, bw, bh, C.gold4).hline(bx + 1, by, bw - 2, C.gold5)
  a.rect(bx + bw - 3, by + 1, 3, bh - 1, C.gold3).hline(bx + 1, by + bh - 1, bw - 2, C.gold2)
  for (let i = bx + 3; i < bx + bw - 4; i += 4) a.vline(i, by + 2, bh - 4, C.gold3)
  a.set(bx, by, 0)
    .set(bx + bw - 1, by, 0)
    .set(bx, by + bh - 1, 0)
    .set(bx + bw - 1, by + bh - 1, 0)
  const cw = Math.max(6, Math.round(bw * 0.55))
  const ch = big(look) ? 6 : 5
  const cl = cx - (cw >> 1) + 1
  wall(a, cl, by - ch, cw, ch, WALL.white, false)
  a.set(cl, by - ch, 0).set(cl + cw - 1, by - ch, 0)
  a.stamp(PORTHOLE, cx - 1, by - ch + 1, L)
  for (let j = 0; j < 4; j++) {
    a.set(bx + 1 - j, by + bh + j, C.grey6).set(bx + bw - 2 + j, by + bh + j, C.grey5)
  }
  a.hline(bx - 4, g - 1, 4, C.grey4).hline(bx + bw, g - 1, 4, C.grey4)
  a.rect(cx, by + bh - 4, 2, 4, C.blue1).hline(cx, by + bh - 4, 2, lit ? C.gold5 : C.blue4)
  for (let j = 0; j < 4; j++) a.set(cx + (j % 2), by + bh + j, C.grey7)
  a.stamp(rows('dish', 'h..h', '.hh.', '.u..'), cl + cw - 3, by - ch - 3, L)
  a.vline(cl, by - ch - 5, 5, C.grey6)
    .hline(cl + 1, by - ch - 5, 3, flag)
    .hline(cl + 1, by - ch - 4, 3, flagShade)
  return finish(a)
}

const PANEL: Ramp = [C.blue4, C.blue2, C.blue1, C.blue0]

function sunHome(look: Look): Art {
  const w = wallW(look)
  const half = (w >> 1) + 1
  const a = new Art(w + 22, half + 14)
  const cx = (a.w >> 1) - 3
  const top = 4
  const lit = isLit(look)
  const L = legend(PANEL, WALL.white, lit)
  const [mark] = accent(look)
  const g = gable(a, cx, top, half, PANEL, WALL.white, 3, false, 1)
  for (let d = 2; d < half; d += 3) a.set(cx - d, top + d + 1, C.blue5).set(cx + 1 + d, top + d + 1, C.blue3)
  a.hline(cx - half + 2, g - 1, half * 2 - 2, C.grey7)
  const wh = Math.max(3, Math.round(half * 0.4))
  for (let j = 0; j < wh; j++) {
    const hw = j + 1
    a.hline(cx - hw + 1, g - 6 - wh + j, hw * 2, j === 0 ? L.w : L.x)
  }
  a.hline(cx - wh + 1, g - 6, wh * 2, C.grey8)
  a.rect(cx, g - 5, 2, 4, C.gold2)
    .set(cx + 1, g - 3, C.gold5)
    .hline(cx - 1, g - 6, 4, mark)
  const px = cx + half + 3
  a.vline(px + 2, g - 6, 6, C.grey6)
  a.stamp(rows('tracker', 'ljl..', 'jljl.', '.jljl', '..jlj'), px, g - 10, L)
  a.rect(cx - half - 3, g - 3, 3, 3, C.grey8)
    .hline(cx - half - 3, g - 3, 3, C.grey9)
    .set(cx - half - 2, g - 2, lit ? C.gold5 : C.green4)
  return finish(a)
}

function screenHome(look: Look): Art {
  const w = wallW(look)
  const { a, g, x } = plot(look, w)
  const lit = isLit(look)
  const [neon, neonShade] = accent(look)
  const h = big(look) ? 12 : 10
  wall(a, x, g - h, w, h, WALL.night, false)
  a.hline(x - 1, g - h - 1, w + 2, C.grey6).hline(x - 1, g - h, w + 2, C.grey3)
  const flip = side(look) === 1
  const sw = w - 8
  const sx = flip ? x + 6 : x + 2
  const sy = g - h + 2
  const sh = h - 5
  a.rect(sx, sy, sw, sh, C.blue1).hline(sx, sy, sw, C.blue2)
  for (let j = 1; j < sh - 1; j += 2) {
    const len = 2 + ((j * 5 + look.variant * 3) % Math.max(2, sw - 4))
    a.hline(sx + 1, sy + j, Math.min(sw - 2, len), j % 4 === 1 ? (lit ? C.gold5 : C.blue5) : neon)
  }
  const dx = flip ? x + 1 : x + w - 5
  a.rect(dx, g - 6, 3, 6, C.grey2)
    .hline(dx, g - 6, 3, lit ? C.gold5 : C.blue4)
    .set(dx + 2, g - 3, neon)
  a.hline(x, g - 1, w, neonShade).hline(x + 1, g - 2, w - 2, neon)
  const mx = flip ? x + w - 6 : x + 2
  a.vline(mx, g - h - 6, 5, C.grey6)
    .vline(mx + 2, g - h - 4, 3, C.grey5)
    .vline(mx + 4, g - h - 8, 7, C.grey6)
  a.set(mx + 4, g - h - 9, lit ? C.red4 : C.red3).set(mx, g - h - 7, neon)
  return finish(a)
}

export const EARLY_ERA_HOMES: EraHomes = {
  0: (look) => pick(look, [(l: Look) => barkHut(l, earlyRoof(l)), tent, leanTo])(look),
  1: stoneAgeHome,
  2: (look) => pick(look, [mudBrickHouse, thatchCottage, courtHouse])(look),
  3: (look) => pick(look, [logHouse, stoneCottage, ironRoundhouse])(look),
  4: (look) => pick(look, [big(look) ? columnHouse : whiteHouse, villa, insula])(look),
  5: (look) => (grand(look) ? manor(look) : pick(look, [timberCottage, timberGable, stoneHouse])(look)),
  6: (look) => (grand(look) ? grandVilla(look) : pick(look, [townhouse, steppedGable, mansard])(look)),
  7: (look) =>
    grand(look) && look.kind === 'Manor' ? mansion(look) : pick(look, [rowhouse, porchHouse, tenement])(look),
  8: (look) =>
    tallKind(look)
      ? pick(look, [apartments, decoTower])(look)
      : smallKind(look)
        ? pick(look, [bungalow, decoHouse])(look)
        : pick(look, [decoHouse, apartments])(look),
  9: (look) =>
    tallKind(look) || look.kind === 'TownHouse'
      ? condoTower(look)
      : look.kind === 'Manor'
        ? pick(look, [modernVilla, cubeHouse])(look)
        : pick(look, [cubeHouse, smartHome])(look),
  10: (look) =>
    tallKind(look) || look.kind === 'TownHouse'
      ? brutalTower(look)
      : look.kind === 'Manor'
        ? pick(look, [googieHouse, brutalTower])(look)
        : pick(look, [googieHouse, bunkerHome])(look),
  11: (look) => (smallKind(look) ? pick(look, [podHome, landerHome])(look) : capsuleTower(look)),
  12: (look) => (smallKind(look) ? pick(look, [stackHome, screenHome])(look) : glassTower(look)),
  13: (look) => (smallKind(look) ? pick(look, [qubitHome, latticeHome])(look) : latticeTower(look)),
  14: (look) => (smallKind(look) ? pick(look, [ecoHome, sunHome])(look) : ecoTower(look)),
}
