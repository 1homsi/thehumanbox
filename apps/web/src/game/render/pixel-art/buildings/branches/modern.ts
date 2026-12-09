import { Art, C, ROOF, WALL, finish, flatRoof, gable, isLit, rows, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'

const span = (look: Look) => Math.min(5, Math.max(1, look.fw))
const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]
const STOREYS: Record<string, number> = { Manor: 2, TownHouse: 3, Apartment: 4 }

const OLIVE: Ramp = [C.green3, C.green2, C.green1, C.green0]
const CONC: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const SLAB_ROOF: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const JAZZ: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const BLUSH: Ramp = [C.plum5, C.plum4, C.plum3, C.plum2]
const CANVAS: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const BOARD: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const CRATE: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const TINS: readonly Ramp[] = [
  [C.grey7, C.grey6, C.grey5, C.grey4],
  [C.red4, C.red3, C.red2, C.red1],
  [C.blue3, C.blue2, C.blue1, C.blue0],
  [C.tan3, C.tan2, C.tan1, C.tan0],
]

const tinsOf = (look: Look): readonly Ramp[] => [roofOf(look, TINS[0]), ...TINS.slice(1)]
const stripesOf = (look: Look): readonly [number, number] => (look.roof ? accent(look) : [C.red3, C.red2])

function ground(look: Look) {
  const n = span(look)
  const w = n * 8 - 2
  const a = new Art(w + 16, look.fh * 8 + 40)
  const x = 8
  const s = Math.min(STOREYS[look.kind] ?? 1, Math.max(1, look.fh - 1))
  return {
    a,
    n,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    s,
    lit: isLit(look),
    flip: side(look) === 0,
    room: look.fh * 8 + 20,
  }
}

function sandbags(a: Art, x: number, g: number, w: number, courses: number) {
  for (let r = 0; r < courses; r++) {
    const y = g - 2 - r * 2
    for (let i = 0; i < w; i++) {
      const seam = (i + (r % 2) * 2) % 4 === 3
      a.set(x + i, y, seam ? C.tan2 : r === courses - 1 ? C.tan5 : C.tan4)
      a.set(x + i, y + 1, seam ? C.tan2 : C.tan3)
    }
  }
}

function flagpole(a: Art, x: number, y: number, h: number, c: number, c2: number) {
  a.vline(x, y - h, h, C.grey5)
  a.rect(x + 1, y - h, 3, 2, c).set(x + 3, y - h + 1, c2)
}

function quonset(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, room } = ground(look)
  const rx = w / 2
  const H = Math.min(room - 4, Math.max(7, Math.round(rx) + 2 + s * 2))
  for (let j = 0; j < H; j++)
    for (let i = 0; i < w; i++) {
      const dx = (i + 0.5 - rx) / rx
      const dy = (j + 0.5) / H
      if (dx * dx + dy * dy > 1) continue
      const ix = (i + 0.5 - rx) / (rx - 2)
      const iy = (j + 0.5) / (H - 2)
      const rim = ix * ix + iy * iy > 1
      let c: number = rim ? (i % 2 ? C.grey6 : C.grey7) : dx > 0.45 ? OLIVE[2] : OLIVE[1]
      if (rim && dx > 0.5) c = i % 2 ? C.grey4 : C.grey5
      if (!rim && j === 0) c = OLIVE[3]
      a.set(x + i, g - 1 - j, c)
    }
  const dw = n >= 3 ? 4 : 2
  const dh = Math.min(H - 3, 5)
  a.rect(cx - (dw >> 1) + 1, g - dh, dw, dh, C.gold0).hline(cx - (dw >> 1), g - dh - 1, dw + 2, C.grey5)
  const tiers = Math.max(1, Math.floor((H - 8) / 5) + 1)
  for (let t = 0; t < tiers; t++) {
    const wy = g - dh - 3 - t * 5
    const off = Math.round(rx * (0.45 - t * 0.08))
    if (wy < g - H + 3) break
    for (const wx of [cx - off - 1, cx + off]) a.rect(wx, wy, 2, 2, lit ? C.gold5 : C.blue2)
  }
  const courses = 2
  const [flag, flagShade] = accent(look)
  flagpole(a, cx + 1, g - H, 4, flag, flagShade)
  const gap = (dw >> 1) + 2
  sandbags(a, x - 2, g, cx - gap - x + 2, courses)
  sandbags(a, cx + gap + 1, g, x + w + 2 - (cx + gap + 1), courses)
  return finish(a)
}

function panelHut(look: Look): Art {
  const { a, n, w, x, g, s, lit, flip, room } = ground(look)
  const [flag, flagShade] = accent(look)
  const wh = Math.min(room - 12, 6 + (s - 1) * 6 + (n > 2 ? 1 : 0))
  wall(a, x, g - wh, w, wh, OLIVE, false)
  for (let i = 5; i < w - 1; i += 6) a.vline(x + i, g - wh, wh, OLIVE[2])
  for (let k = 0; k < s; k++) {
    const wy = g - wh + 2 + k * 6
    for (let i = 2; i + 2 < w - 1; i += 6) a.rect(x + i, wy, 2, 2, lit ? C.gold5 : C.grey3)
  }
  flatRoof(a, x - 1, g - wh - 2, w + 2, 2, ROOF.dark)
  sandbags(a, x - 1, g - wh - 1, w + 2, 1)
  const dx = flip ? x + w - 4 : x + 2
  a.rect(dx, g - 5, 2, 5, C.gold0).hline(dx - 1, g - 6, 4, OLIVE[3])
  sandbags(a, flip ? x - 2 : dx + 3, g, flip ? dx - x : x + w + 2 - dx - 3, 2)
  flagpole(a, flip ? x + 1 : x + w - 4, g - wh - 3, 6, flag, flagShade)
  return finish(a)
}

function portrait(a: Art, x: number, y: number, w: number, h: number) {
  a.rect(x, y, w, h, C.gold3)
  a.rect(x + 1, y + 1, w - 2, h - 2, C.red2)
  const fw = Math.max(2, w - 4)
  const fx = x + ((w - fw) >> 1)
  const fy = y + 2
  const fh = Math.max(3, Math.round((h - 2) * 0.5))
  a.hline(fx, fy, fw, C.grey2)
  a.rect(fx, fy + 1, fw, fh - 1, C.tan4).vline(fx + fw - 1, fy + 1, fh - 1, C.tan3)
  if (fw >= 4) a.set(fx + 1, fy + 2, C.gold0).set(fx + fw - 2, fy + 2, C.gold0)
  const sy = fy + fh
  a.rect(x + 1, sy, w - 2, y + h - 1 - sy, C.grey3)
  a.set(x + (w >> 1), sy, C.grey9)
  if (w % 2 === 0) a.set(x + (w >> 1) - 1, sy, C.grey9)
}

const STAR = rows('star', '.r.', 'rrr', 'r.r')

function partySlab(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, room } = ground(look)
  const wh = Math.min(room - 10, 9 + (s - 1) * 7 + n)
  wall(a, x, g - wh, w, wh, CONC, false)
  for (let y = g - wh + 2; y < g - 6; y += 3)
    for (let i = x + 1; i < x + w - 2; i += 3)
      a.hline(i, y, 2, lit && (i * 3 + y) % 7 === 0 ? C.gold5 : C.grey3)
  const pw = Math.max(5, Math.min(13, Math.round(w * 0.42)))
  const ph = Math.min(wh - 8, Math.round(pw * 1.35))
  const px = cx - (pw >> 1) + 1
  portrait(a, px, g - wh + 2, pw, ph)
  if (n > 1) {
    for (const bx of [px - 3, px + pw + 1]) {
      a.rect(bx, g - wh, 2, Math.min(wh - 5, ph + 2), C.red3).vline(
        bx + 1,
        g - wh,
        Math.min(wh - 5, ph + 2),
        C.red2,
      )
    }
  }
  a.rect(cx - 1, g - 4, 4, 4, C.gold0).hline(cx - 2, g - 5, 6, C.grey8)
  flatRoof(a, x - 1, g - wh - 2, w + 2, 2, roofOf(look, SLAB_ROOF))
  a.vline(cx + 1, g - wh - 8, 6, C.grey5)
  a.rect(cx + 2, g - wh - 8, 4, 3, C.red3).set(cx + 3, g - wh - 7, C.gold5)
  return finish(a)
}

function partyHall(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, room } = ground(look)
  const wh = Math.min(room - 18, 8 + (s - 1) * 5)
  wall(a, x, g - wh, w, wh, CONC, false)
  for (let y = g - wh + 2; y < g - 4; y += 4) {
    a.hline(x + 3, y, cx - x - 6, lit ? C.gold4 : C.grey3)
    a.hline(cx + 5, y, x + w - cx - 9, lit ? C.gold4 : C.grey3)
  }
  a.rect(x + 1, g - wh, 2, wh - 1, C.red3).rect(x + w - 4, g - wh, 2, wh - 1, C.red3)
  a.rect(cx - 1, g - 4, 4, 4, C.gold0)
  a.stamp(STAR, cx, g - 8, { r: C.red4 })
  a.hline(cx - 1, g - 5, 4, C.grey4)
  flatRoof(a, x - 1, g - wh - 2, w + 2, 2, roofOf(look, SLAB_ROOF))
  const pw = Math.max(5, Math.min(13, Math.round(w * 0.45)))
  const ph = Math.max(6, Math.min(room - wh - 6, pw + 2))
  const px = cx - (pw >> 1) + 1
  const legs = 2
  a.vline(px + 1, g - wh - 2 - legs, legs, C.grey3).vline(px + pw - 2, g - wh - 2 - legs, legs, C.grey3)
  portrait(a, px, g - wh - 2 - legs - ph, pw, ph)
  if (n > 2)
    for (const fx of [x + 1, x + w - 3])
      a.vline(fx, g - wh - 6, 4, C.grey5).rect(fx + 1, g - wh - 6, 2, 2, C.red3)
  return finish(a)
}

function boarded(a: Art, x: number, y: number, w = 4) {
  a.rect(x, y, w, 3, C.gold0)
  a.hline(x, y + 1, w, C.tan2)
    .set(x, y, C.tan1)
    .set(x + w - 1, y + 2, C.tan1)
}

function cot(a: Art, x: number, g: number, blanket: number) {
  a.rect(x, g - 4, 2, 2, C.grey9)
    .hline(x, g - 2, 6, C.grey8)
    .rect(x + 2, g - 3, 4, 2, blanket)
  a.set(x, g - 1, C.grey4).set(x + 5, g - 1, C.grey4)
}

function quarantineHouse(look: Look): Art {
  const { a, n, w, x, g, s, flip, room } = ground(look)
  const roof = roofOf(look, ROOF.slate)
  const k = n >= 4 ? 2 : n >= 2 ? 1 : 0
  const hw = Math.max(10, (w - 7 * k + 2) & ~1)
  const hx = flip ? x + w - hw : x
  const hcx = hx + (hw >> 1) - 1
  const half = (hw >> 1) + 1
  const shallow = n >= 4
  const gh = (shallow ? Math.ceil(half / 2) : half) + 2
  const wh = Math.max(5, Math.min(room - gh - 6, 5 + (s - 1) * 5 + (n > 2 ? 1 : 0)))
  const wy = gable(a, hcx, g - wh - gh, half, roof, WALL.plaster, 3, shallow)
  wall(a, hx, wy, hw, g - wy, WALL.plaster, false)
  for (let j = wy + 2; j < g - 1; j += 2) a.hline(hx, j, hw - 1, C.tan3)
  const ww = hw < 14 ? 3 : 4
  for (let f = 0; f < s; f++) {
    const by = wy + 1 + f * 5
    if (by + 3 > g - 1) break
    a.rect(hx + 1, by, ww, 3, C.gold0)
    boarded(a, hx + hw - 1 - ww, by, ww)
    if (f < s - 1) boarded(a, hx + 1, by, ww)
  }
  a.rect(hcx, g - 5, 2, 5, C.tan1)
    .set(hcx, g - 4, C.gold5)
    .set(hcx + 1, g - 4, C.gold4)
  flagpole(a, hcx + 1, g - wh - gh, 4, C.gold5, C.gold4)
  for (let i = 0; i < k; i++) {
    const cxp = flip ? hx - 7 - i * 7 : hx + hw + 1 + i * 7
    cot(a, cxp, g, i % 2 ? C.red3 : C.blue3)
  }
  return finish(a)
}

function clinicHouse(look: Look): Art {
  const { a, n, w, x, g, s, lit, flip, room } = ground(look)
  const bw = Math.max(10, n > 1 ? w - 8 : w)
  const bx = flip ? x + w - bw : x
  const floors = s + 1
  const wh = Math.min(room - 6, floors * 5 + 1)
  wall(a, bx, g - wh, bw, wh, WALL.white, false)
  flatRoof(a, bx - 1, g - wh - 2, bw + 2, 2, roofOf(look, ROOF.stone))
  const rc = bx + (bw >> 1) - 1
  a.rect(rc, g - wh + 1, 2, 5, C.red3)
    .rect(rc - 2, g - wh + 3, 6, 1, C.red3)
    .hline(rc - 2, g - wh + 2, 6, C.red3)
  for (let k = 1; k < floors; k++) {
    const by = g - wh + 1 + k * 5
    if (by + 3 > g - 1) break
    if (k === floors - 1) {
      if (bw < 16) continue
      boarded(a, bx + 1, by)
      a.rect(bx + bw - 5, by, 4, 3, lit ? C.gold5 : C.blue3)
    } else {
      a.rect(bx + 1, by, 4, 3, lit ? C.gold5 : C.blue3)
      boarded(a, bx + bw - 5, by)
    }
  }
  a.rect(rc, g - 4, 3, 4, C.tan1).set(rc + 1, g - 3, C.gold5)
  if (n > 1) {
    const ax = flip ? x - 2 : bx + bw
    const aw = flip ? bx - ax : x + w + 2 - ax
    for (let i = 0; i < aw; i++)
      a.set(ax + i, g - 7, i % 2 ? C.red3 : C.grey9).set(ax + i, g - 6, i % 2 ? C.red2 : C.grey8)
    a.vline(flip ? ax : ax + aw - 1, g - 5, 5, C.grey5)
    for (let i = 0; i + 6 <= aw; i += 7) cot(a, ax + i + (flip ? 1 : 0), g, C.blue3)
  }
  return finish(a)
}

function decoNeon(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, flip, room } = ground(look)
  const total = Math.min(room - 8, 12 + (s - 1) * 9 + n * 2)
  const stages = [
    { sw: w, sh: Math.round(total * 0.55) },
    { sw: w - 6, sh: Math.round(total * 0.27) },
    { sw: w - 12, sh: total - Math.round(total * 0.55) - Math.round(total * 0.27) },
  ].filter((t) => t.sw >= 4 && t.sh > 1)
  let y = g
  stages.forEach((t, k) => {
    const sx = cx - (t.sw >> 1) + 1
    wall(a, sx, y - t.sh, t.sw, t.sh, JAZZ, false)
    for (let i = sx + 1; i < sx + t.sw - 1; i += 3)
      a.vline(i, y - t.sh + 1, t.sh - (k === 0 ? 6 : 1), C.gold2)
    for (let i = sx + 2; i < sx + t.sw - 1; i += 3)
      for (let j = y - t.sh + 2; j < y - (k === 0 ? 7 : 1); j += 3)
        a.set(i, j, lit && (i + j) % 3 ? C.gold5 : C.blue1)
    a.hline(sx, y - t.sh, t.sw, C.gold4)
    y -= t.sh
  })
  a.vline(cx, y - 6, 6, C.gold4)
    .vline(cx + 1, y - 4, 4, C.gold3)
    .set(cx, y - 7, C.gold5)
  const aw = Math.min(w - 2, 10)
  const ax = cx - (aw >> 1) + 1
  const [awn, awnShade] = accent(look)
  for (let i = 0; i < aw; i++)
    a.set(ax + i, g - 6, i % 2 ? awn : C.grey9).set(ax + i, g - 5, i % 2 ? awnShade : C.grey8)
  a.rect(cx - 1, g - 4, 4, 4, lit ? C.gold4 : C.gold0)
  const bh = Math.min(Math.round(total * 0.45), 12)
  const bx = flip ? x + w : x - 3
  for (let j = 0; j < bh; j++)
    a.hline(
      bx,
      g - 9 - j,
      3,
      j % 3 === 0 ? C.grey1 : lit ? (j % 2 ? C.plum5 : C.blue5) : j % 2 ? C.plum4 : C.blue4,
    )
  return finish(a)
}

function streamlineClub(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, flip, room } = ground(look)
  const wh = Math.min(room - 10, 7 + (s - 1) * 6 + (n > 2 ? 1 : 0))
  wall(a, x, g - wh, w, wh, BLUSH, false)
  const r = Math.min(5, wh - 2)
  for (let j = 0; j < r; j++) {
    const cut = r - Math.round(Math.sqrt(r * r - (r - j) * (r - j)))
    for (let i = 0; i < cut; i++) a.set(flip ? x + w - 1 - i : x + i, g - wh + j, 0)
  }
  for (let k = 0; k < 3 && g - wh + r + 1 + k * 2 < g - 6; k++)
    a.hline(flip ? x + w - 7 : x + 1, g - wh + r + 1 + k * 2, 6, BLUSH[3])
  for (let i = 0; i < w; i++) {
    if (!a.get(x + i, g - wh)) continue
    a.set(x + i, g - wh, i % 2 ? (lit ? C.gold5 : C.gold4) : lit ? C.blue5 : C.blue4)
  }
  for (let k = 0; k < s; k++) {
    const wy = g - wh + 3 + k * 6
    if (wy + 4 > g - 6) break
    for (let i = flip ? 2 : 8; i + 4 < w - (flip ? 8 : 1); i += 6)
      a.stamp(rows('round', '.ee.', 'ewxe', 'exxe', '.ee.'), x + i, wy, {
        e: C.gold3,
        w: lit ? C.gold5 : C.blue4,
        x: lit ? C.gold4 : C.blue2,
      })
  }
  const aw = Math.min(w - 4, 12)
  const ax = cx - (aw >> 1) + 1
  const [awn, awnShade] = accent(look)
  for (let i = -1; i <= aw; i++)
    a.set(ax + i, g - 6, i % 2 ? awn : C.grey9).set(ax + i, g - 5, i % 2 ? awnShade : C.grey8)
  a.rect(cx - 1, g - 4, 4, 4, lit ? C.gold4 : C.gold0)
  const fx = flip ? x + w - 3 : x + 1
  const fh = Math.min(room - wh - 2, 6 + n)
  a.rect(fx, g - wh - fh, 2, fh, C.grey2)
  for (let j = 1; j < fh; j += 2) a.set(fx, g - wh - fh + j, lit ? C.plum5 : C.plum4)
  return finish(a)
}

function clapboard(a: Art, x: number, y: number, w: number, h: number) {
  wall(a, x, y, w, h, WALL.white, false)
  for (let j = y + 2; j < y + h - 1; j += 2) a.hline(x, j, w - 1, C.grey8)
}

function chapel(look: Look): Art {
  const { a, n, w, g, cx, s, lit, room } = ground(look)
  const roof = roofOf(look, ROOF.dark)
  const hw = Math.max(10, (n > 1 ? w - 4 : w) & ~1)
  const hx = cx - (hw >> 1) + 1
  const half = (hw >> 1) + 1
  const shallow = n >= 4
  const gh = (shallow ? Math.ceil(half / 2) : half) + 2
  const spire = 3 + n
  const wh = Math.min(room - gh - spire - 6, 7 + (s - 1) * 4)
  const apex = g - wh - gh
  const wy = gable(a, cx, apex, half, roof, WALL.white, 3, shallow)
  clapboard(a, hx, wy, hw, g - wy)
  const th = Math.max(3, Math.min(4 + s * 2, apex - spire - (g - room)))
  const tw = n >= 3 ? 4 : 2
  const tx = cx - (tw >> 1) + 1
  a.rect(tx, apex - th, tw, th + 2, C.grey9).vline(tx + tw - 1, apex - th, th + 2, C.grey8)
  a.set(tx + (tw >> 1) - (tw > 2 ? 1 : 0), apex - th + 1, C.gold0)
  for (let j = 0; j < spire; j++) {
    const half2 = Math.max(0, Math.round(((j + 1) * tw) / (spire * 2)))
    a.hline(cx + 1 - half2, apex - th - spire + j, half2 * 2, j === 0 ? C.grey9 : roof[1])
  }
  a.vline(cx, apex - th - spire - 3, 3, C.gold4).hline(cx - 1, apex - th - spire - 2, 3, C.gold4)
  const dw = n >= 3 ? 4 : 2
  a.rect(cx - (dw >> 1) + 1, g - 6, dw, 6, C.tan1).hline(cx - (dw >> 1) + 1, g - 6, dw, C.gold0)
  for (let k = 0; k < s; k++) {
    const wy2 = wy + 2 + k * 4
    if (wy2 + 4 > g - 1) break
    for (const wx of [hx + 2, hx + hw - 4]) {
      a.vline(wx, wy2 + 1, 3, lit ? C.gold5 : C.blue3).vline(wx + 1, wy2 + 1, 3, lit ? C.gold4 : C.blue2)
      a.set(wx, wy2, C.grey7).set(wx + 1, wy2, C.grey7)
    }
  }
  return finish(a)
}

function tentHall(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, room } = ground(look)
  const k = n >= 4 ? 3 : n >= 2 ? 2 : 1
  const wh = Math.min(room - 14, 4 + s * 2)
  const ph = Math.min(room - wh - 6, 4 + n + s)
  const [stripe, stripeShade] = stripesOf(look)
  const poles = Array.from({ length: k }, (_, i) => Math.round(((i + 0.5) * w) / k))
  for (let i = -1; i <= w; i++) {
    const near = Math.min(...poles.map((p) => Math.abs(i - p)))
    const h = Math.max(1, ph - Math.round((near * ph) / ((w / k) * 0.6 + 1)))
    for (let j = 0; j < h; j++) {
      let c: number = i % 4 < 2 ? CANVAS[1] : stripe
      if (i > w * 0.66) c = i % 4 < 2 ? CANVAS[2] : stripeShade
      if (j === h - 1) c = i % 4 < 2 ? CANVAS[0] : stripe
      if (j === 0) c = CANVAS[3]
      a.set(x + i, g - wh - 1 - j, c)
    }
  }
  for (let i = 0; i < w; i++) a.vline(x + i, g - wh, wh, i % 4 < 2 ? CANVAS[1] : stripe)
  a.rect(x + w - 2, g - wh, 2, wh, CANVAS[2])
  const ow = Math.max(4, Math.round(w * 0.45) & ~1)
  const ox = cx - (ow >> 1) + 1
  a.rect(ox, g - wh, ow, wh, lit ? C.gold3 : C.gold0)
  for (let j = g - 2; j > g - wh + 1; j -= 2) a.hline(ox + 1, j, ow - 2, C.tan1)
  a.vline(ox - 1, g - wh, wh, CANVAS[2]).vline(ox + ow, g - wh, wh, CANVAS[3])
  for (const p of poles) a.vline(x + p, g - wh - ph - 3, 3, C.tan1)
  const mp = x + poles[k >> 1]
  a.hline(mp - 1, g - wh - ph - 2, 3, C.gold4)
  for (let j = 0; j < Math.min(5, wh + 2); j++) {
    a.set(x - 1 - (j >> 1), g - wh - 1 + j, C.tan2)
    a.set(x + w + (j >> 1), g - wh - 1 + j, C.tan2)
  }
  return finish(a)
}

function drift(a: Art, from: number, g: number, len: number, peak: number, dir: number) {
  for (let i = 0; i < len; i++) {
    const t = i / len
    const h = Math.max(1, Math.round(peak * (1 - t * t)))
    const px = from + i * dir
    for (let j = 0; j < h; j++) {
      let c: number = (px + j * 2) % 5 === 0 ? C.tan4 : C.tan5
      if (j === h - 1) c = C.gold5
      a.set(px, g - 1 - j, c)
    }
  }
}

function fencePosts(a: Art, x: number, w: number, top: (i: number) => number) {
  for (let i = 1; i < w; i += 3) {
    const y = top(i)
    a.vline(x + i, y - 2, 2, C.tan1)
  }
}

function driftFarm(look: Look): Art {
  const { a, n, w, x, g, s, flip, room } = ground(look)
  const roof = roofOf(look, ROOF.wood)
  const hw = Math.max(10, (n > 1 ? w - 6 : w - 2) & ~1)
  const hx = flip ? x + w - hw : x
  const hcx = hx + (hw >> 1) - 1
  const half = (hw >> 1) + 1
  const shallow = n >= 4
  const gh = (shallow ? Math.ceil(half / 2) : half) + 2
  const wh = Math.min(room - gh - 4, 6 + (s - 1) * 5)
  const wy = gable(a, hcx, g - wh - gh, half, roof, BOARD, 3, shallow)
  const small = hw < 14
  wall(a, hx, wy, hw, g - wy, BOARD, false)
  for (let i = 1; i < hw - 1; i += 2) a.vline(hx + i, wy + 1, g - wy - 2, BOARD[2])
  for (let k = 0; k < s; k++) {
    const by = wy + 2 + k * 5
    if (by + 3 > g - 1) break
    const bottom = k === s - 1
    if (!bottom || !small || flip) a.rect(hx + 2, by, 3, 3, C.gold0).set(hx + 3, by + 1, C.grey5)
    if (!bottom || !small || !flip) a.rect(hx + hw - 5, by, 3, 3, C.gold0)
  }
  a.rect(small ? (flip ? hx + hw - 4 : hx + 2) : flip ? hx + hw - 8 : hx + 6, g - 5, 2, 5, C.gold0)
  const peak = Math.max(3, Math.round(wh * 0.7))
  const len = x + w + 4 - (hx + hw) + Math.round(hw * 0.5)
  if (flip) drift(a, hx + Math.round(hw * 0.5), g, len, peak, -1)
  else drift(a, hx + Math.round(hw * 0.5), g, len, peak, 1)
  const fx = flip ? x - 4 : hx + hw + 1
  const fw = flip ? hx - fx : x + w + 4 - fx
  fencePosts(a, fx, fw, (i) => {
    let y = g - 1
    while (a.get(fx + i, y) && y > 0) y--
    return y + 1
  })
  return finish(a)
}

function windmillShack(look: Look): Art {
  const { a, n, w, x, g, s, flip, room } = ground(look)
  const roof = roofOf(look, ROOF.wood)
  const sw = Math.max(8, (n > 1 ? w - 8 : w - 4) & ~1)
  const sx = flip ? x + w - sw : x
  const sh = Math.min(room - 16, 4 + (s - 1) * 4 + (n > 2 ? 1 : 0))
  wall(a, sx, g - sh, sw, sh, BOARD, false)
  for (let i = 1; i < sw - 1; i += 2) a.vline(sx + i, g - sh + 1, sh - 2, BOARD[2])
  slabRoof(a, sx - 1, g - sh - 3, sw + 2, 3, roof, 0, false)
  a.rect(sx + (sw >> 1), g - sh + 1, 2, sh - 1, C.gold0)
  drift(a, sx + 2, g, sw + 4, Math.max(2, sh - 1), 1)
  drift(a, sx + sw - 3, g, sw + 4, Math.max(2, sh - 2), -1)
  const mx = flip ? x - 2 : x + w - 3
  const mh = Math.min(room - 6, sh + 8 + s * 3)
  for (let j = 0; j < mh; j++) {
    const spread = Math.round(((mh - j) * 2) / mh)
    a.set(mx - spread, g - 1 - j, C.grey4).set(mx + 2 + spread, g - 1 - j, C.grey5)
    if (j % 4 === 2) a.hline(mx - spread, g - 1 - j, spread * 2 + 3, C.grey4)
  }
  const hy = g - mh - 3
  for (let d = -3; d <= 3; d++) {
    a.set(mx + 1 + d, hy, C.grey7).set(mx + 1, hy + d, C.grey7)
    if (Math.abs(d) < 3) a.set(mx + 1 + d, hy + d, C.grey6).set(mx + 1 + d, hy - d, C.grey6)
  }
  a.set(mx + 1, hy, C.grey3)
  a.hline(flip ? mx + 2 : mx - 4, hy, 3, C.grey5).rect(flip ? mx + 5 : mx - 6, hy - 1, 2, 3, C.red3)
  return finish(a)
}

function crate(a: Art, x: number, y: number, w: number, h: number, mark: number) {
  wall(a, x, y, w, h, CRATE, false)
  for (let j = y + 1; j < y + h - 1; j += 2) a.hline(x, j, w - 1, CRATE[2])
  if (w >= 4 && h >= 3) a.set(x + 1, y + 1, mark).set(x + 2, y + 1, mark)
}

function tinRoof(a: Art, x: number, y: number, w: number, tin: Ramp, rise: number, dir: number) {
  for (let i = 0; i < w; i++) {
    const t = dir > 0 ? i : w - 1 - i
    const top = y - Math.round((t * rise) / Math.max(1, w - 1))
    a.set(x + i, top, i % 2 ? tin[0] : tin[1]).set(x + i, top + 1, i % 2 ? tin[2] : tin[3])
    for (let j = top + 2; j <= y + 1; j++) a.set(x + i, j, tin[2])
  }
}

function crateShanty(look: Look): Art {
  const { a, n, w, x, g, s, lit, flip, room } = ground(look)
  const tins = tinsOf(look)
  const levels = Math.min(s, Math.max(1, Math.floor((room - 6) / 7)))
  const bw = n >= 3 ? 8 : 7
  const count = Math.max(1, Math.floor((w + 1) / (bw + 1)))
  let base = g
  for (let L = 0; L < levels; L++) {
    const here = Math.max(1, count - L)
    const span2 = here * (bw + 1) - 1
    const off = x + ((w - span2) >> 1) + (L % 2 ? (flip ? -2 : 2) : 0)
    for (let i = 0; i < here; i++) {
      const bx = off + i * (bw + 1)
      const hh = 4 + ((i + L + look.variant) % 2)
      crate(a, bx, base - hh, bw, hh, (i + L) % 2 ? C.red3 : C.grey3)
      tinRoof(
        a,
        bx - 1,
        base - hh - 2,
        bw + 2,
        i + L === 0 ? tins[0] : TINS[(i + L * 2 + look.variant) % TINS.length],
        1,
        (i + L) % 2 ? 1 : -1,
      )
      a.rect(bx + (i % 2 ? 1 : bw - 3), base - 3, 2, 3, lit && L === 0 ? C.gold4 : C.gold0)
      if (i === 0 && L === levels - 1) {
        const px = bx + (bw >> 1)
        a.vline(px, base - hh - 6, 4, C.grey4)
          .set(px + 1, base - hh - 8, C.grey8)
          .set(px, base - hh - 9, C.grey9)
      }
    }
    if (L > 0) {
      const lx = flip ? off + span2 : off - 2
      for (let j = 0; j < 7; j++)
        a.set(lx, base - 1 + j, C.tan1).set(lx + 1, base - 1 + j, j % 2 ? C.tan2 : 0)
    }
    base -= 7
  }
  return finish(a)
}

function tinRow(look: Look): Art {
  const { a, n, w, x, g, s, lit, flip, room } = ground(look)
  const tins = tinsOf(look)
  const rowsN = Math.min(s, 3)
  const bw = n >= 3 ? 9 : 7
  const step = Math.min(7, Math.floor((room - 10) / rowsN))
  for (let r = rowsN - 1; r >= 0; r--) {
    const base = g - r * step
    const count = Math.max(1, Math.floor((w + 1 - r * 4) / (bw + 1)))
    const off = x + ((w - count * (bw + 1) + 1) >> 1) + (r % 2 ? 2 : 0)
    for (let i = 0; i < count; i++) {
      const bx = off + i * (bw + 1)
      const k = i * 3 + r + look.variant
      const tin = TINS[k % TINS.length]
      const lid = i + r === 0 ? tins[0] : TINS[(k + 1) % TINS.length]
      const hh = 4 + ((i + r) % 2) * 2
      const dir = (i + r) % 2 ? 1 : -1
      wall(a, bx, base - hh, bw, hh, tin, false)
      for (let c = 1; c < bw - 1; c += 2) a.vline(bx + c, base - hh + 1, hh - 2, tin[2])
      for (let c = -1; c <= bw; c++) {
        const t = dir > 0 ? c + 1 : bw - c
        const top = base - hh - 1 - Math.round((t * 2) / (bw + 1))
        a.set(bx + c, top, lid[0])
        for (let j = top + 1; j < base - hh; j++) a.set(bx + c, j, lid[2])
        a.set(bx + c, base - hh, lid[3])
      }
      if (k % 2 === 0) a.rect(bx + 1, base - hh + 1, 2, 2, C.tan4)
      const dx = dir > 0 ? bx + bw - 3 : bx + 1
      a.rect(dx, base - 3, 2, 3, r === 0 && lit && i % 2 ? C.gold4 : C.gold0)
    }
  }
  const bx = flip ? x + w + 1 : x - 4
  a.rect(bx, g - 4, 3, 4, C.grey4).hline(bx, g - 3, 3, C.grey3)
  a.set(bx + 1, g - 5, lit ? C.gold5 : C.red4)
    .set(bx, g - 5, C.red3)
    .set(bx + 1, g - 6, lit ? C.gold4 : C.grey7)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  war_economy: (look) => pick(look, [quonset, panelHut])(look),
  the_party: (look) => pick(look, [partySlab, partyHall])(look),
  influenza: (look) => pick(look, [quarantineHouse, clinicHouse])(look),
  jazz_age: (look) => pick(look, [decoNeon, streamlineClub])(look),
  revival_tents: (look) => pick(look, [chapel, tentHall])(look),
  dust_bowl: (look) => pick(look, [driftFarm, windmillShack])(look),
  the_crash: (look) => pick(look, [crateShanty, tinRow])(look),
}
