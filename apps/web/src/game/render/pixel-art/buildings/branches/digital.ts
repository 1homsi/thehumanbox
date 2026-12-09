import { Art, C, finish, gable, isLit } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'

const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]

const BODY: Record<string, number> = {
  Hut: 9,
  House: 12,
  TownHouse: 22,
  Manor: 15,
  Apartment: 34,
  Skyscraper: 42,
}

interface Site {
  a: Art
  w: number
  x: number
  g: number
  cx: number
  room: number
  lit: boolean
  flip: boolean
  tall: boolean
  big: boolean
  kind: string
  v: number
  trim: number
  trimShade: number
}

function site(look: Look): Site {
  const tall = look.kind === 'Apartment' || look.kind === 'Skyscraper'
  const w = Math.max(8, look.fw * 8 - 2 - (tall && look.fw >= 5 ? 8 : 0))
  const a = new Art(w + 22, look.fh * 8 + 44)
  const x = 11
  const [trim, trimShade] = accent(look)
  return {
    a,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    room: look.fh * 8 + 22,
    lit: isLit(look),
    flip: side(look) === 0,
    tall,
    big: look.fw >= 3,
    kind: look.kind,
    v: look.variant,
    trim,
    trimShade,
  }
}

const bodyH = (s: Site, extra: number, own = BODY[s.kind] ?? 12) => Math.max(5, Math.min(own, s.room - extra))

const hash = (i: number, j: number) => ((i * 374761393 + j * 668265263) >>> 7) % 97

const CONC: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]

function cellGrid(s: Site, x: number, y: number, w: number, h: number, salt: number) {
  const { a, lit } = s
  for (let j = 0; j + 2 <= h; j += 3)
    for (let i = 0; i + 2 <= w; i += 3) {
      a.rect(x + i, y + j, 2, 2, C.grey2)
      const k = hash(i + salt, j + s.v)
      const on = lit ? k % 5 !== 0 : k % 4 === 0
      a.set(x + i, y + j, on ? (lit ? C.gold5 : C.grey9) : C.grey3)
    }
}

function slabBlock(s: Site, x: number, y: number, w: number, h: number, salt: number) {
  const { a } = s
  a.rect(x, y, w, h, CONC[1]).vline(x, y, h, CONC[0])
  a.vline(x + w - 2, y, h, CONC[2]).vline(x + w - 1, y, h, CONC[3])
  a.hline(x, y, w, s.trim).hline(x, y + 1, w, CONC[3])
  const cw = w - 4
  const n = Math.floor((cw + 1) / 3)
  const off = (cw - (n * 3 - 1)) >> 1
  cellGrid(s, x + 2 + off, y + 3, n * 3 - 1, Math.max(2, h - 5), salt)
}

function gate(s: Site, cx: number) {
  const { a, g } = s
  a.rect(cx - 1, g - 3, 4, 3, C.grey1).hline(cx - 1, g - 3, 4, C.grey5)
  a.set(cx, g - 4, s.lit ? C.red4 : C.red3)
}

function arcologySlab(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, cx } = s
  const h = bodyH(s, 5)
  slabBlock(s, x, g - h, w, h, 0)
  a.rect(x, g - 3, w, 3, CONC[2]).hline(x, g - 3, w, CONC[3])
  gate(s, cx)
  const mx = s.flip ? x + 1 : x + w - 2
  a.vline(mx, g - h - 4, 4, C.grey5).set(mx, g - h - 5, s.lit ? C.red4 : C.red3)
  a.hline(mx - 1, g - h - 3, 3, C.grey4)
  if (w >= 14) {
    const bx = s.flip ? x + w - 6 : x + 3
    a.rect(bx, g - h - 2, 3, 2, C.grey4).hline(bx, g - h - 2, 3, C.grey6)
  }
  return finish(a)
}

function arcologyStep(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, cx } = s
  const h = bodyH(s, 3)
  const tiers = h >= 20 ? 3 : 2
  const inset = Math.max(2, w >> 3)
  let y = g
  for (let t = 0; t < tiers; t++) {
    const th = t === tiers - 1 ? y - (g - h) : Math.round(h / tiers) + (t === 0 ? 1 : 0)
    const tw = w - inset * 2 * t
    slabBlock(s, x + inset * t, y - th, tw, th, t * 11)
    y -= th
  }
  for (let j = 0; j < 4; j++) {
    const out = (4 - j) >> 1
    a.hline(x - out, g - 1 - j, out + 1, CONC[1]).hline(x + w - 1, g - 1 - j, out + 1, CONC[3])
  }
  a.rect(x, g - 3, w, 3, CONC[2]).hline(x, g - 3, w, CONC[3])
  gate(s, cx)
  a.vline(cx, y - 2, 2, C.grey5).vline(cx + 1, y - 2, 2, C.grey4)
  a.set(cx, y - 3, s.lit ? C.gold5 : C.grey9).set(cx + 1, y - 3, s.trim)
  return finish(a)
}

const BOXES: readonly Ramp[] = [
  [C.red4, C.red3, C.red2, C.red1],
  [C.green3, C.green2, C.green1, C.green0],
  [C.blue4, C.blue3, C.blue2, C.blue1],
  [C.gold3, C.gold2, C.gold1, C.gold0],
]

function crate(a: Art, x: number, y: number, w: number, h: number, r: Ramp, upright = false) {
  a.rect(x, y, w, h, r[1])
    .hline(x, y, w, r[0])
    .hline(x, y + h - 1, w, r[3])
  if (upright) for (let j = y + 2; j < y + h - 1; j += 2) a.hline(x + 1, j, w - 2, r[2])
  else for (let i = x + 2; i < x + w - 1; i += 2) a.vline(i, y + 1, h - 2, r[2])
  a.vline(x, y, h, r[3]).vline(x + w - 1, y, h, r[3])
}

function droop(a: Art, x0: number, x1: number, y: number, sag: number) {
  for (let i = x0; i <= x1; i++) {
    const t = (i - x0) / Math.max(1, x1 - x0)
    a.set(i, y + Math.round(sag * Math.sin(Math.PI * t)), C.grey1)
  }
}

function antenna(a: Art, x: number, top: number, h: number, lit: boolean) {
  if (h < 2) return
  a.vline(x, top, h, C.grey6)
  if (h >= 4) a.hline(x - 1, top + 1, 3, C.grey5)
  if (h >= 6) a.hline(x - 2, top + 3, 5, C.grey5)
  a.set(x, top - 1, lit ? C.red4 : C.red3)
}

function dish(a: Art, x: number, y: number) {
  a.set(x, y, C.grey7).set(x + 4, y, C.grey7)
  a.hline(x + 1, y + 1, 3, C.grey8)
  a.vline(x + 2, y + 2, 2, C.grey5)
}

function pirateStack(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, lit, flip } = s
  const h = bodyH(s, 8)
  const ch = s.big ? 6 : 5
  const n = Math.max(1, Math.floor(h / ch))
  let top = g
  for (let k = 0; k < n; k++) {
    const lw = k === 0 ? w : Math.max(6, w - 5)
    const lx = k === 0 ? x : (k % 2 === 1) !== flip ? x + w - lw : x
    const ramp = k === n - 1 ? roofOf(look, BOXES[(k + s.v) % 4]) : BOXES[(k + s.v) % 4]
    top = g - (k + 1) * ch
    crate(a, lx, top, lw, ch, ramp)
    const wx = lx + 2 + (hash(k, s.v) % Math.max(1, lw - 6))
    a.rect(wx, top + 2, 2, 2, lit ? C.gold5 : C.blue2)
    if (lw >= 10) droop(a, lx + 1, lx + lw - 2, top + 1, 2)
  }
  const dx = flip ? x + w - 5 : x + 1
  a.rect(dx, g - ch + 1, 3, ch - 1, C.grey1).set(dx + 1, g - 1, lit ? C.gold4 : C.grey3)
  a.vline(dx + 3, g - ch + 1, ch - 2, C.blue4)
  const lx = n > 1 ? (((n - 1) % 2 === 1) !== flip ? x + w - Math.max(6, w - 5) : x) : x
  const lw = n > 1 ? Math.max(6, w - 5) : w
  const mh = Math.min(8, g - s.room > 0 ? top - (g - s.room) - 1 : 8)
  antenna(a, lx + 1, top - mh, mh, lit)
  if (lw >= 9) dish(a, lx + lw - 6, top - 4)
  if (lw >= 14) antenna(a, lx + (lw >> 1), top - Math.min(5, mh), Math.min(5, mh), lit)
  return finish(a)
}

function pirateTower(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, lit, flip } = s
  const h = bodyH(s, 9)
  const bh = s.big ? 6 : 5
  const uw = Math.max(4, (w - 1) >> 1)
  const uh = Math.max(5, h - bh)
  const lx = x
  const rx = x + w - uw
  const shortH = Math.max(5, uh - (s.big ? 4 : 2))
  crate(a, lx, g - (flip ? shortH : uh), uw, flip ? shortH : uh, BOXES[(s.v + 1) % 4], true)
  crate(a, rx, g - (flip ? uh : shortH), uw, flip ? uh : shortH, BOXES[(s.v + 2) % 4], true)
  const top = g - uh - bh
  crate(a, x - 1, top, w + 2, bh, roofOf(look, BOXES[s.v % 4]))
  a.hline(x - 1, top + bh, w + 2, C.grey2)
  for (let f = g - 6; f > top + bh + 2; f -= 5) {
    a.rect(lx + 1, f, 2, 2, lit ? C.gold5 : C.blue2)
    if (uw >= 6) a.rect(rx + uw - 3, f - 2, 2, 2, lit && f % 2 ? C.gold5 : C.blue2)
  }
  const dx = flip ? rx + 1 : lx + 1
  a.rect(dx, g - 4, 2, 4, C.grey1).set(dx, g - 1, lit ? C.gold4 : C.grey3)
  droop(a, lx + 1, rx + uw - 2, top + bh + 1, Math.min(4, uh >> 1))
  const ph = Math.max(2, Math.min(9, top - (g - s.room) - 1))
  const px = flip ? x + w - 3 : x + 2
  for (let j = 0; j < ph; j++) a.set(px + (j % 2), top - 1 - j, C.grey6)
  a.set(px, top - 1 - ph, lit ? C.red4 : C.red3)
  if (w >= 10) {
    const qx = flip ? x + 1 : x + w - 7
    a.hline(qx, top - 4, 6, C.grey8)
      .hline(qx + 1, top - 3, 4, C.grey7)
      .set(qx, top - 5, C.grey7)
    a.set(qx + 5, top - 5, C.grey7).vline(qx + 3, top - 2, 2, C.grey5)
  }
  return finish(a)
}

const HIVE: Ramp = [C.plum2, C.plum1, C.plum0, C.grey1]

function slots(s: Site, x: number, y: number, w: number, h: number) {
  const { a, lit } = s
  const nx = Math.max(1, Math.floor((w + 1) / 6))
  const ny = Math.max(1, Math.floor(h / 4))
  const ox = x + ((w - (nx * 6 - 1)) >> 1)
  for (let j = 0; j < ny; j++)
    for (let i = 0; i < nx; i++) {
      const sx = ox + i * 6
      const sy = y + j * 4
      const k = hash(i + 3, j + s.v)
      const glow = k % 3 === 0 ? (lit ? C.blue5 : C.blue4) : lit ? C.plum5 : C.plum4
      a.hline(sx + 1, sy, 3, C.grey7).hline(sx + 1, sy + 2, 3, C.grey5)
      a.set(sx, sy + 1, C.grey7).set(sx + 4, sy + 1, C.grey5)
      a.hline(sx + 1, sy + 1, 3, k % 5 === 1 ? C.grey1 : glow)
    }
}

function minesWall(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, cx, lit } = s
  const h = bodyH(s, 2, (BODY[s.kind] ?? 12) + 4)
  const top = g - h
  a.rect(x, top, w, h, HIVE[1])
    .vline(x, top, h, HIVE[0])
    .vline(x + w - 1, top, h, HIVE[2])
  a.set(x, top, 0).set(x + w - 1, top, 0)
  a.hline(x + 1, top, w - 2, s.trim).hline(x + 1, top + 1, w - 2, HIVE[3])
  slots(s, x + 1, top + 3, w - 2, h - 8)
  a.rect(cx - 1, g - 4, 4, 4, lit ? C.plum5 : C.plum3).hline(cx - 1, g - 4, 4, C.grey6)
  a.hline(x, g - 1, w, HIVE[3])
  if (w >= 14) {
    a.hline(cx - 5, g - 5, 3, s.trimShade).hline(cx + 4, g - 5, 3, s.trimShade)
  }
  return finish(a)
}

function minesPill(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, cx, lit, flip } = s
  const legs = s.big ? 4 : 3
  const h = bodyH(s, 3, (BODY[s.kind] ?? 12) + 4) - legs
  const top = g - legs - h
  const r = Math.min(5, w >> 2, h >> 1)
  for (let j = 0; j < h; j++) {
    const d = j < r ? r - j : j >= h - 2 ? j - (h - 3) : 0
    const inset = d > 0 ? Math.round(r - Math.sqrt(Math.max(0, r * r - d * d))) : 0
    const y = top + j
    a.hline(x + inset, y, w - inset * 2, HIVE[1])
    a.set(x + inset, y, HIVE[0]).set(x + w - 1 - inset, y, HIVE[2])
  }
  a.hline(x + r, top, w - r * 2, s.trim)
  slots(s, x + 2, top + Math.max(2, r - 1), w - 4, h - Math.max(2, r - 1) - 2)
  a.rect(x + 2, g - legs, 2, legs, C.grey3).rect(x + w - 4, g - legs, 2, legs, C.grey3)
  a.rect(cx - 1, g - legs, 4, legs, C.grey4).vline(cx + 2, g - legs, legs, C.grey3)
  a.rect(cx, g - legs + 1, 2, legs - 1, lit ? C.plum5 : C.plum3)
  const ax = flip ? x + w - 3 : x + 2
  a.vline(ax, top - 3, 3, C.grey5).set(ax, top - 4, lit ? C.blue5 : C.blue3)
  return finish(a)
}

const PINK: Ramp = [C.plum5, C.plum4, C.plum3, C.plum2]
const LOFT_ROOF: Ramp = [C.grey9, C.grey7, C.grey6, C.grey5]

function ringWindow(a: Art, x: number, y: number, small: boolean, lit: boolean, k: number) {
  const sz = small ? 5 : 7
  const ih = small ? 5 : 6
  a.rect(x, y, sz, ih, C.grey1)
  a.rect(x + 1, y + 1, sz - 2, ih - 2, lit ? C.plum2 : C.blue1)
  const ring = k % 3 === 0 ? C.gold5 : C.grey9
  if (small) {
    a.hline(x + 1, y + 1, 3, ring)
      .hline(x + 1, y + 3, 3, ring)
      .set(x + 1, y + 2, ring)
      .set(x + 3, y + 2, ring)
  } else {
    a.hline(x + 2, y + 1, 3, ring).hline(x + 2, y + 4, 3, ring)
    a.vline(x + 1, y + 2, 2, ring).vline(x + 5, y + 2, 2, ring)
    a.set(x + 3, y + 3, lit ? C.gold4 : C.grey4)
  }
}

function ringRow(s: Site, x: number, y: number, w: number, row: number) {
  const small = w < 18 || s.kind === 'Hut'
  const sz = small ? 5 : 7
  const n = Math.max(1, Math.floor((w + 2) / (sz + 2)))
  const ox = x + ((w - (n * (sz + 2) - 2)) >> 1)
  for (let i = 0; i < n; i++) ringWindow(s.a, ox + i * (sz + 2), y, small, s.lit, hash(i, row + s.v))
}

function sawLoft(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, lit, flip } = s
  const th = s.big ? 4 : 3
  const h = bodyH(s, th + 1)
  const top = g - h
  a.rect(x, top, w, h, PINK[1])
    .vline(x, top, h, PINK[0])
    .vline(x + w - 1, top, h, PINK[3])
  a.hline(x, top, w, PINK[3])
  const fh = s.kind === 'Hut' ? 6 : 8
  for (let y = top + 2, r = 0; y + fh <= g - 1; y += fh, r++) {
    ringRow(s, x + 1, y, w - 2, r)
    if (y + fh * 2 > g - 1) break
    a.hline(x, y + fh - 1, w, PINK[2])
  }
  const roof = roofOf(look, LOFT_ROOF)
  const tw = s.big ? 6 : 4
  for (let tx = x; tx < x + w; tx += tw)
    for (let i = 0; i < tw && tx + i < x + w; i++) {
      const col = flip ? tw - 1 - i : i
      const hh = Math.max(1, Math.round(((col + 1) * th) / tw))
      const glass = col === tw - 1
      for (let j = 0; j < hh; j++)
        a.set(tx + i, top - 1 - j, glass ? (lit ? C.gold5 : C.blue4) : j === hh - 1 ? roof[0] : roof[1])
    }
  const sx = flip ? x + w - 1 : x - 2
  for (let j = 0; j < Math.min(8, h - 3); j++)
    a.hline(sx, top + 2 + j, 2, j % 2 ? C.plum5 : lit ? C.gold5 : C.blue5)
  return finish(a)
}

function deckLoft(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, lit, flip } = s
  const h = bodyH(s, 8)
  const top = g - h
  a.rect(x, top, w, h, C.grey9)
    .vline(x + w - 1, top, h, C.grey7)
    .vline(x + w - 2, top, h, C.grey8)
  const mw = Math.max(3, Math.round(w * 0.3))
  const mx = flip ? x : x + w - mw
  const STRIPES = [C.plum4, C.gold4, C.blue4, C.green3]
  for (let j = 0; j < h - 1; j++)
    for (let i = 0; i < mw; i++) a.set(mx + i, top + 1 + j, STRIPES[(((i + j) >> 1) + s.v) % 4])
  const rx = flip ? x + mw + 1 : x + 1
  const fh = s.kind === 'Hut' ? 6 : 8
  for (let y = top + 2, r = 0; y + fh <= g - 2; y += fh, r++) ringRow(s, rx, y, w - mw - 2, r)
  a.hline(x - 1, top - 1, w + 2, s.trim).hline(x - 1, top, w + 2, s.trimShade)
  for (let i = x; i < x + w; i += 3) a.vline(i, top - 3, 2, C.grey6)
  a.hline(x, top - 3, w, C.grey6)
  const lx = flip ? x + w - 6 : x + 1
  a.vline(lx + 2, top - 6, 5, C.grey3)
  a.hline(lx + 1, top - 10, 3, C.grey9).hline(lx + 1, top - 7, 3, C.grey9)
  a.vline(lx, top - 9, 2, C.grey9).vline(lx + 4, top - 9, 2, C.grey9)
  a.hline(lx + 1, top - 9, 3, lit ? C.gold5 : C.grey4).hline(lx + 1, top - 8, 3, lit ? C.gold5 : C.grey4)
  return finish(a)
}

const MARBLE: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const CAP: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]

function scroll(s: Site, y: number, h: number, left: (j: number) => number, right: (j: number) => number) {
  const { a, lit } = s
  for (let j = 0; j < h; j++) {
    const l = left(j)
    const r = right(j)
    if (r - l < 1) continue
    a.hline(l, y + j, r - l + 1, C.green0)
    if (j % 2 === 1 && r - l >= 2) {
      const len = 1 + (hash(j, s.v + l) % (r - l))
      const c = j % 4 === 1 ? (lit ? C.green5 : C.green4) : lit ? C.blue5 : C.green3
      a.hline(l + 1, y + j, Math.min(len, r - l - 1), c)
    }
  }
}

function algoPylon(look: Look): Art {
  const s = site(look)
  const { a, w, g, cx, lit } = s
  const cap = 3
  const h = bodyH(s, cap + 2)
  const bw = w
  const tw = Math.max(4, Math.round(w * 0.45)) & ~1
  const half = (j: number) => Math.round((tw + ((bw - tw) * j) / Math.max(1, h - 1)) / 2)
  for (let j = 0; j < h; j++) {
    const hw = half(j)
    const y = g - h + j
    a.hline(cx + 1 - hw, y, hw * 2, MARBLE[1])
    a.set(cx + 1 - hw, y, MARBLE[0])
      .set(cx + hw, y, MARBLE[3])
      .set(cx + hw - 1, y, MARBLE[2])
  }
  const sy = g - h + 2
  const sh = h - 9
  if (sh >= 2)
    scroll(
      s,
      sy,
      sh,
      (j) => cx + 3 - half(j + 2),
      (j) => cx + half(j + 2) - 3,
    )
  const roof = roofOf(look, CAP)
  for (let j = 0; j < cap; j++) {
    const hw = Math.max(1, Math.round(((j + 1) * (tw >> 1)) / cap))
    a.hline(cx + 1 - hw, g - h - cap + j, hw, roof[0]).hline(cx + 1, g - h - cap + j, hw, roof[2])
  }
  a.set(cx, g - h - 1, lit ? C.green5 : C.green4).set(cx + 1, g - h - 1, lit ? C.blue5 : C.blue4)
  a.rect(cx - 1, g - 5, 4, 5, C.green0).hline(cx, g - 6, 2, C.green0)
  a.hline(cx - 1, g - 1, 4, lit ? C.green5 : C.green3)
  a.hline(cx + 1 - half(h - 1) - 1, g - 1, half(h - 1) * 2 + 2, MARBLE[2])
  return finish(a)
}

function algoTemple(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, cx, lit } = s
  const ph = Math.max(3, (w >> 2) + 1)
  const h = bodyH(s, 2)
  a.hline(x - 2, g - 1, w + 4, MARBLE[2]).hline(x - 1, g - 2, w + 2, MARBLE[1])
  const pw = Math.max(3, Math.round(w / 4))
  const hallW = w - pw * 2
  const hallH = Math.max(4, Math.round(h * 0.55))
  for (const [px, shade] of [
    [x, false],
    [x + w - pw, true],
  ] as const) {
    a.rect(px, g - 2 - h, pw, h, MARBLE[1]).vline(px, g - 2 - h, h, MARBLE[0])
    a.vline(px + pw - 1, g - 2 - h, h, shade ? MARBLE[3] : MARBLE[2]).hline(px, g - 2 - h, pw, MARBLE[0])
    if (pw >= 3)
      scroll(
        s,
        g - h,
        h - 3,
        () => px + 1,
        () => px + pw - 2,
      )
  }
  const hx = x + pw
  a.rect(hx, g - 2 - hallH, hallW, hallH, MARBLE[2]).hline(hx, g - 2 - hallH, hallW, MARBLE[3])
  a.rect(cx - 1, g - 7, 4, 5, C.green0).hline(cx - 1, g - 7, 4, lit ? C.green5 : C.green3)
  const half = (hallW >> 1) + 1
  if (hallW >= 4 && g - 2 - hallH - ph > g - 2 - h - 3) {
    gable(a, cx, g - 2 - hallH - ph, half, roofOf(look, MARBLE), MARBLE, 2, true, 1)
    a.set(cx, g - 1 - hallH - (ph >> 1), lit ? C.blue5 : C.blue4)
  } else {
    a.hline(hx, g - 3 - hallH, hallW, roofOf(look, MARBLE)[1])
  }
  a.hline(x, g - 2 - h, pw, s.trim).hline(x + w - pw, g - 2 - h, pw, s.trim)
  return finish(a)
}

const DEAD: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const TARP: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]

function fireAt(a: Art, x: number, y: number, lit: boolean) {
  a.set(x, y, lit ? C.gold5 : C.gold4)
    .set(x, y + 1, C.red4)
    .set(x + 1, y + 1, lit ? C.gold4 : C.red3)
}

function deadTower(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, lit, flip } = s
  const tw = s.tall || w < 14 ? w : w - 6
  const tx = flip ? x + w - tw : x
  const h = bodyH(s, 5)
  const tops: number[] = []
  for (let i = 0; i < tw; i++) {
    const slope = Math.round(((flip ? tw - 1 - i : i) / Math.max(1, tw - 1)) * Math.min(5, h >> 2))
    const cut = (hash(i, 3) % 3) + slope
    tops.push(g - h + cut)
    const c = i === 0 ? DEAD[0] : i >= tw - 2 ? DEAD[2] : DEAD[1]
    a.vline(tx + i, g - h + cut, h - cut, c)
    if (hash(i, 9) % 5 === 0) a.set(tx + i, g - h + cut - 1, C.grey6)
  }
  let fires = 0
  for (let y = g - 5; y > g - h + 3; y -= 4)
    for (let i = 2; i + 2 < tw; i += 3) {
      if (g - h + (hash(i, 3) % 3) + 6 > y) continue
      if (y < tops[i] + 2 || y < tops[i + 1] + 2) continue
      const k = hash(i, y)
      if (k % 11 === 0 && fires < 2) {
        a.rect(tx + i, y, 2, 2, C.grey0)
        fireAt(a, tx + i, y, lit)
        fires++
      } else {
        a.rect(tx + i, y, 2, 2, C.grey1)
        if (k % 4 === 0) a.set(tx + i + 1, y, C.grey5)
      }
    }
  const dx = tx + (tw >> 1) - 1
  a.rect(dx, g - 4, 3, 4, C.grey0)
  fireAt(a, dx + 1, g - 2, lit)
  const rx = flip ? tx + 1 : tx + tw - 6
  const ry = Math.max(...tops.slice(rx - tx, rx - tx + 5))
  const roof = roofOf(look, TARP)
  if (tw >= 10) {
    a.hline(rx, ry - 3, 5, roof[0])
      .hline(rx, ry - 2, 5, roof[1])
      .hline(rx, ry - 1, 5, roof[2])
    a.set(rx + 2, ry - 1, lit ? C.gold5 : C.red4)
    a.set(rx + 1, ry - 4, C.grey5).set(rx + 2, ry - 5, C.grey6)
  } else {
    a.hline(tx, ry - 1, tw, roof[1])
  }
  return finish(a)
}

function deadGlass(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, lit, flip } = s
  const h = bodyH(s, 3)
  const top = g - h
  a.rect(x, top, w, h, C.grey1)
  const fh = 5
  for (let y = g - 1; y >= top; y -= fh) a.hline(x - 1, y, w + 2, y === g - 1 ? DEAD[2] : C.grey5)
  a.hline(x - 1, top, w + 2, C.grey5)
  const bay = s.big ? 5 : 4
  for (let i = x; i < x + w; i += bay) a.vline(i, top, h, DEAD[1])
  a.vline(x + w - 1, top, h, DEAD[2])
  for (let y = top + 1; y < g - 1; y += fh)
    for (let i = x + 1; i < x + w - 1; i += bay) {
      const k = hash(i, y)
      if (k % 3 === 0) {
        a.set(i, y, C.blue2)
          .set(i + 1, y, C.blue2)
          .set(i, y + 1, C.blue1)
      } else if (k % 7 === 1) {
        a.set(i + 1, y + 1, lit ? C.gold4 : C.red3)
      }
    }
  for (let i = 0; i < w; i++) if (hash(i, 5) % 4 === 0) a.set(x + i, top - 1, C.grey5)
  const lw = Math.min(9, Math.max(5, w >> 1))
  const lx = flip ? x + w - lw : x
  const roof = roofOf(look, TARP)
  for (let j = 0; j < 4; j++) {
    const run = lw - (flip ? 3 - j : j)
    a.hline(flip ? lx + lw - run : lx, g - 5 + j, run, j === 0 ? roof[0] : roof[1])
  }
  a.rect(flip ? lx + 1 : lx + lw - 4, g - 1, 3, 1, roof[2])
  const fx = flip ? lx - 3 : lx + lw + 1
  a.vline(fx - 1, g - 4, 3, C.grey5)
    .vline(fx + 2, g - 4, 3, C.grey5)
    .hline(fx - 1, g - 5, 4, C.grey5)
  a.rect(fx, g - 3, 2, 1, C.grey3)
  fireAt(a, fx, g - 2, lit)
  return finish(a)
}

const CAMO = [C.green2, C.green1, C.tan2, C.tan1, C.green2, C.grey4] as const

function camo(a: Art, x: number, y: number, i: number, j: number, v: number) {
  const base = CAMO[hash((i + v) >> 2, (j + (i >> 3)) >> 1) % CAMO.length]
  const mesh = (i + j) % 4 === 0 || (i - j + 64) % 4 === 0
  a.set(x, y, mesh ? (base === C.tan2 || base === C.tan1 ? C.tan0 : C.green0) : base)
}

function jammer(s: Site, x: number, top: number, h: number) {
  const { a, lit } = s
  if (h < 3) return
  a.vline(x, top, h, C.grey5)
  a.hline(x - 2, top + 1, 5, C.grey4)
    .set(x - 2, top, C.grey4)
    .set(x + 2, top, C.grey4)
  if (h >= 5) a.hline(x - 1, top + 3, 3, C.grey4)
  a.set(x, top - 1, lit ? C.red4 : s.trim)
}

function netMound(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, cx, flip, tall } = s
  const H = bodyH(s, 6, s.tall ? 30 : (BODY[s.kind] ?? 12))
  const W = w + 4
  const X = x - 2
  const p = tall ? 6 : s.kind === 'Manor' ? 3 : 2
  const tops: number[] = []
  for (let i = 0; i < W; i++) {
    const t = (i - (W - 1) / 2) / ((W - 1) / 2)
    const bump = hash(i >> 2, s.v) % 2
    const hh = Math.max(2, Math.round(H * (1 - Math.pow(Math.abs(t), p))) + bump)
    tops.push(g - hh)
    for (let j = 0; j < hh; j++) camo(a, X + i, g - hh + j, i, j, s.v)
  }
  const dx = flip ? X + Math.round(W * 0.62) : X + Math.round(W * 0.28)
  const dh = Math.min(5, H - 2)
  a.rect(dx, g - dh, 3, dh, C.grey1).hline(dx - 1, g - dh - 1, 5, C.tan0)
  a.set(dx + 1, g - 2, s.lit ? C.gold4 : C.grey3)
  const jx = cx + (flip ? -2 : 3)
  const jt = Math.min(...tops.slice(jx - X - 1, jx - X + 2))
  jammer(s, jx, jt - 5, 5)
  return finish(a)
}

function netBox(look: Look): Art {
  const s = site(look)
  const { a, w, x, g, flip, lit } = s
  const h = bodyH(s, 9)
  const top = g - h
  a.rect(x, top, w, h, C.grey6)
    .vline(x + w - 1, top, h, C.grey4)
    .vline(x, top, h, C.grey7)
  const fh = s.kind === 'Hut' ? h : 7
  for (let y = top + 3; y < g - 4; y += fh)
    for (let i = x + 2; i + 3 < x + w - 1; i += 6) {
      a.rect(i, y, 3, 3, C.grey2).hline(i - 1, y + 1, 5, C.tan1)
      if (lit) a.set(i + 1, y + 2, C.gold3)
    }
  const dx = flip ? x + w - 5 : x + 2
  a.rect(dx, g - 5, 3, 5, C.grey1).set(dx + 2, g - 3, lit ? C.gold4 : C.grey4)
  for (let i = x - 1; i < x + w + 1; i += 2) {
    if (i >= dx - 1 && i <= dx + 3) continue
    a.hline(i, g - 2, 2, C.tan4).hline(i, g - 1, 2, C.tan3)
  }
  const drape = Math.min(w >> 1, Math.max(4, h))
  for (let i = 0; i < w + 3; i++) {
    const col = flip ? x + w - 1 - i : x + i
    const sag = 1 + Math.round(1.5 * Math.abs(Math.sin((i * Math.PI) / 5)))
    for (let j = 0; j < sag + 1; j++) camo(a, col, top - 1 + j, i, j, s.v)
  }
  for (let j = 0; j < drape; j++) {
    const run = Math.round(((j + 1) * 4) / Math.max(1, drape) + 1)
    for (let k = 0; k < run; k++) {
      const col = flip ? x - k : x + w - 1 + k
      camo(a, col, top + j, k + 40, j, s.v)
    }
  }
  const jx = flip ? x + w - 4 : x + 3
  a.rect(jx - 1, top - 3, 3, 2, C.grey3)
  jammer(s, jx, top - 7, 4)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  arcology_blocks: (look) => pick(look, [arcologySlab, arcologyStep])(look),
  pirate_mesh: (look) => pick(look, [pirateStack, pirateTower])(look),
  attention_mines: (look) => pick(look, [minesWall, minesPill])(look),
  creator_boom: (look) => pick(look, [sawLoft, deckLoft])(look),
  the_algorithm: (look) => pick(look, [algoPylon, algoTemple])(look),
  blackout: (look) => pick(look, [deadTower, deadGlass])(look),
  drone_war: (look) => pick(look, [netMound, netBox])(look),
}
