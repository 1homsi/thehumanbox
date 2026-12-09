import { C, ROOF, finish, wall } from '../kit.ts'
import type { Art, Look, Ramp } from '../kit.ts'
import { accent, roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { disc, ground, pick, puff, shell } from './atomic.ts'
import { room } from './dyson.ts'

const CHAR: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const SPINES = [C.grey4, C.grey3, C.tan1, C.red1, C.grey5, C.tan0] as const
const LEAVES = [C.green4, C.green3, C.green2] as const
const COVERS = [C.red3, C.blue3, C.green2, C.gold3, C.plum3, C.tan2] as const
const PAGE: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const SEALED: Ramp = [C.plum2, C.plum1, C.plum0, C.grey0]
const VAULT: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const INKY: Ramp = [C.blue1, C.blue0, C.grey0, C.grey0]
const KEEP: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const BLANK: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]

const wrap = (n: number, m: number) => ((n % m) + m) % m

function chain(a: Art, x0: number, y0: number, x1: number, y1: number) {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1)
  for (let k = 0; k <= n; k++)
    a.set(
      Math.round(x0 + ((x1 - x0) * k) / n),
      Math.round(y0 + ((y1 - y0) * k) / n),
      k % 2 ? C.grey7 : C.grey5,
    )
}

function chainedShelf(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const trim = roofOf(look, ROOF.dark)
  const H = Math.min(tall ? h + 4 : Math.max(10, h + 2), room(look) - 6)
  wall(a, x, g - H, w, H, CHAR, false)
  a.hline(x - 1, g - H - 2, w + 2, trim[1]).hline(x - 1, g - H - 1, w + 2, trim[3])
  for (let i = 0; i < w; i += 2) a.set(x + i, g - H, C.grey0)
  for (let y = g - H + 2; y + 3 < g - 1; y += 5) {
    a.rect(x + 1, y, w - 2, 4, C.grey0)
    for (let i = x + 1; i < x + w - 1; i++) {
      const k = wrap(i * 3 + y + look.variant, 7)
      if (k === 6) continue
      const top = y + (k % 2)
      a.vline(i, top, y + 4 - top, SPINES[k])
    }
    a.hline(x + 1, y + 4, w - 2, C.grey3)
  }
  chain(a, x + 1, g - H + 1, x + w - 2, g - 2)
  chain(a, x + w - 2, g - H + 1, x + 1, g - 2)
  a.rect(cx, g - 5, 2, 5, C.grey0).set(cx, g - 3, lit ? C.red5 : C.gold3)
  puff(a, x + 2 + wrap(look.variant, 3), g - H - 3, 3)
  return finish(a)
}

function ashPile(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const [band] = accent(look)
  const H = Math.min(tall ? h + 4 : Math.max(9, h + 1), room(look) - 6)
  const layers = Math.max(3, Math.floor(H / 3))
  const lean = flip ? -1 : 1
  let top = g
  let left = x
  for (let k = 0; k < layers; k++) {
    const lw = Math.max(5, Math.round(w - (k * (w - 6)) / layers))
    const lx = x + ((w - lw) >> 1) + lean * Math.round(k * 0.5)
    const y = g - (k + 1) * 3
    const cover = k % 2 ? CHAR[1] : CHAR[2]
    a.rect(lx, y, lw, 3, cover)
    a.hline(lx + 1, y + 1, lw - 2, C.grey5)
    a.set(lx, y + 1, band)
    for (let i = lx + 2; i < lx + lw - 1; i += 3 + wrap(k + i, 2))
      a.set(i, y + 1, wrap(i + k, 3) === 0 ? (lit ? C.gold5 : C.red4) : C.grey4)
    top = y
    left = lx
  }
  chain(a, left + 1, top + 1, x + w - 2, g - 2)
  a.rect(x + (w >> 1) - 1, g - 3, 2, 3, C.grey0)
  puff(a, x + (w >> 1) + lean * 2, top - 2, 3)
  return finish(a)
}

function tree(a: Art, cx: number, base: number, r: number) {
  a.vline(cx, base - r - 1, r + 1, C.tan1)
  disc(a, cx, base - r - 2, r, LEAVES[1])
  disc(a, cx - 1, base - r - 3, Math.max(1, r - 2), LEAVES[0])
}

function shelfOfBooks(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const roof = roofOf(look, ROOF.moss)
  const H = Math.min(tall ? h + 6 : Math.max(10, h + 2), room(look) - 6)
  const mw = Math.max(6, Math.round(w * 0.36) & ~1)
  const mx = cx - (mw >> 1) + 1
  let i = x
  let k = look.variant
  while (i < x + w) {
    const bw = i === mx ? mw : Math.min(3 + wrap(k, 2), mx > i ? mx - i : x + w - i)
    const bh = i === mx ? H : Math.max(5, Math.round(H * (0.45 + 0.1 * wrap(k * 3, 4))))
    const col = i === mx ? roof : ([COVERS[wrap(k, 6)], COVERS[wrap(k, 6)], C.grey2, C.grey1] as const)
    a.rect(i, g - bh, bw, bh, col[1]).vline(i + bw - 1, g - bh, bh, i === mx ? roof[2] : C.grey2)
    a.hline(i, g - bh + 2, bw, C.gold4).hline(i, g - 3, bw, C.gold4)
    if (i !== mx && bw >= 3) {
      a.hline(i, g - bh - 1, bw, LEAVES[1]).set(i + 1, g - bh - 2, wrap(k, 3) ? LEAVES[0] : C.red5)
    }
    i += bw
    k++
    if (i < mx && i + 3 > mx) i = mx
  }
  a.hline(mx, g - H, mw, PAGE[0])
  for (let y = g - H + 4; y + 2 < g - 5; y += 4) a.rect(cx, y, 2, 2, lit ? C.gold5 : C.blue4)
  a.rect(cx, g - 5, 2, 5, C.tan0)
  tree(a, mx + 1, g - H, Math.max(2, Math.min(4, mw >> 1)))
  return finish(a)
}

function gardenTiers(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const roof = roofOf(look, ROOF.moss)
  const H = Math.min(tall ? h + 4 : Math.max(9, h + 1), room(look) - 8)
  const tiers = tall ? Math.max(2, Math.min(5, Math.floor(H / 7))) : 2
  const th = Math.floor(H / tiers)
  let tw = w
  let top = g
  for (let k = 0; k < tiers; k++) {
    const tx = cx - (tw >> 1) + 1
    const y = g - th * (k + 1)
    wall(a, tx, y, tw, th, PAGE, false)
    a.hline(tx - 1, y, tw + 2, LEAVES[1]).hline(tx - 1, y - 1, tw + 2, LEAVES[0])
    for (let i = tx; i < tx + tw; i += 3) a.set(i, y - 1, wrap(i + k, 2) ? C.red5 : roof[0])
    for (let i = tx + 2; i + 1 < tx + tw - 1; i += 4)
      if (Math.abs(i - cx) > 2 || k > 0) a.rect(i, y + 2, 2, Math.min(2, th - 3), lit ? C.gold5 : C.blue3)
    a.vline(tx + tw - 2, y + 1, Math.max(1, th - 3), roof[1]).set(tx + tw - 2, y + th - 2, roof[2])
    top = y - 1
    tw = Math.max(6, tw - 6)
  }
  a.rect(cx, g - 4, 2, 4, C.tan0)
  tree(a, cx, top, tall ? 3 : 2)
  return finish(a)
}

function pillar(a: Art, cx: number, pw: number, ph: number, g: number, cap: Ramp) {
  const x = cx - (pw >> 1) + 1
  wall(a, x, g - ph, pw, ph, SEALED, false)
  a.rect(x - 1, g - ph - 2, pw + 2, 2, C.grey4).hline(x - 1, g - ph - 2, pw + 2, cap[1])
  a.rect(x - 1, g - 2, pw + 2, 2, C.grey4).hline(x - 1, g - 1, pw + 2, C.grey3)
  for (let y = g - ph + 3; y < g - 3; y += 4) a.hline(x + 1, y, pw - 2, SEALED[1])
}

function sealedPillars(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const cap = roofOf(look, ROOF.plum)
  const H = Math.min(tall ? h + 6 : Math.max(15, h + 3), room(look) - 3)
  const pw = Math.max(6, Math.round(w * 0.3) & ~1)
  if (w >= 20) {
    const side = Math.round(H * 0.65)
    pillar(a, x + (pw >> 1) - 2, pw - 2, side, g, cap)
    pillar(a, x + w - (pw >> 1), pw - 2, side, g, cap)
  }
  pillar(a, cx, pw, H, g, cap)
  const gy = g - H + 3
  a.rect(cx - 1, gy, 4, 5, C.grey0)
    .vline(cx - 1, gy, 5, C.gold3)
    .vline(cx + 2, gy, 5, C.gold3)
    .hline(cx - 1, gy, 4, C.gold4)
    .hline(cx - 1, gy + 2, 4, C.gold3)
  if (lit) a.set(cx, gy + 1, C.gold5).set(cx + 1, gy + 3, C.gold5)
  a.rect(cx, g - 6, 2, 4, SEALED[3])
  a.hline(cx, g - 7, 2, C.red3)
    .hline(cx - 1, g - 6, 4, C.red4)
    .hline(cx - 1, g - 5, 4, C.red3)
    .hline(cx, g - 4, 2, C.red2)
    .set(cx, g - 6, C.red5)
  return finish(a)
}

function grilleVault(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const cap = roofOf(look, ROOF.plum)
  const H = Math.min(tall ? h + 2 : Math.max(11, h), room(look) - 4)
  wall(a, x, g - H, w, H, VAULT, false)
  a.hline(x + 1, g - H - 1, w - 2, cap[1]).hline(x + 2, g - H - 2, w - 4, cap[0])
  for (let i = x + 1; i < x + w - 1; i += 3) a.set(i, g - H + 1, C.grey6).set(i, g - 2, C.grey6)
  const r = Math.max(4, Math.min(6, Math.floor(Math.min(w, H) / 2) - 1))
  const cy = g - r - 1
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r; i++) {
      const d = Math.hypot(i, j)
      if (d > r + 0.3 || cy + j >= g) continue
      a.set(cx + i, cy + j, d > r - 1 ? C.grey7 : wrap(i, 2) ? C.grey0 : C.grey6)
    }
  a.set(cx, cy, C.gold4).set(cx, cy + 1, C.grey0)
  if (tall)
    for (let y = g - H + 4; y < cy - r - 3; y += 6) {
      a.rect(x + 2, y, 3, 3, C.grey0).vline(x + 3, y, 3, C.grey5)
      if (lit) a.set(x + 2, y + 1, C.gold4)
    }
  return finish(a)
}

function drip(a: Art, x: number, y: number, n: number) {
  a.vline(x, y, n, C.grey0)
    .set(x, y + n, C.blue0)
    .set(x + 1, y + n - 1, C.grey0)
}

function dripHouse(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const roof = roofOf(look, ROOF.wood)
  const half = (w >> 1) + 1
  const rise = Math.max(3, Math.min(Math.ceil(half * 0.6), 9))
  const H = Math.min(tall ? h : Math.max(7, h - 2), room(look) - rise - 2)
  wall(a, x, g - H, w, H, PAGE, false)
  for (let d = 0; d < half; d++) {
    const y = g - H - rise + Math.round((d * rise) / half)
    for (let j = y; j < g - H; j++) {
      const top = j === y
      a.set(cx - d, j, top ? roof[0] : j === g - H - 1 ? roof[3] : roof[1])
      a.set(cx + 1 + d, j, top ? roof[1] : j === g - H - 1 ? roof[3] : roof[2])
    }
  }
  for (let y = g - H + 2; y < g - 2; y += 2)
    for (let i = x + 1; i < x + w - 1; i++)
      if (wrap(i * 5 + y * 3 + look.variant, 7) < 3) a.set(i, y, C.blue1)
  const win = lit ? C.gold5 : C.blue3
  a.rect(x + 2, g - H + 2, 2, 2, win).rect(x + w - 4, g - H + 2, 2, 2, win)
  for (let i = x + 1; i < x + w - 1; i += 2 + wrap(i, 3)) {
    const n = 1 + wrap(i * 7 + look.variant, Math.max(2, H - 3))
    drip(a, i, g - H, Math.min(n, H - 2))
  }
  a.rect(cx, g - 4, 2, 4, C.tan0)
  a.hline(x - 2, g - 1, w + 4, C.grey0).hline(x - 1, g - 2, 3, C.grey0)
  return finish(a)
}

function blotDome(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const [band, shade] = accent(look)
  const hw = Math.max(5, Math.min(Math.round(w * 0.45), 14))
  const hh = Math.min(tall ? Math.max(hw, h) : Math.max(6, Math.round(hw * 0.9)), room(look) - 6)
  shell(a, cx, g, hw, hh, INKY)
  for (let k = 0; k < 5; k++) {
    const bx = x + wrap(k * 7 + look.variant * 3, w)
    a.set(bx, g - 1, C.grey0).set(bx + 1, g - 1, C.blue0)
  }
  a.hline(cx - hw + 1, g - 2, hw * 2, band).hline(cx - hw + 2, g - 1, hw * 2 - 2, shade)
  a.rect(cx, g - 5, 2, 4, PAGE[1]).hline(cx, g - 6, 2, PAGE[0])
  const win = lit ? C.gold5 : PAGE[0]
  for (let y = g - hh + 3; y < g - 6; y += 4) a.rect(cx - 3, y, 2, 2, win).rect(cx + 3, y, 2, 2, win)
  for (let k = 0; k < 6; k++) {
    const lx = cx - 3 + wrap(k * 5 + look.variant, 8)
    const ly = g - hh - 2 - k
    if (k < 4) a.set(lx, ly, k % 2 ? PAGE[0] : C.grey9)
    a.set(lx + (k % 2), ly + 1, C.grey0)
  }
  return finish(a)
}

function pageBanner(a: Art, x: number, y: number, n: number) {
  a.rect(x, y, 3, n, C.tan5)
  for (let j = 1; j < n - 1; j += 2) a.set(x + 1, y + j, C.grey5)
  a.hline(x, y + n - 1, 3, C.red3).set(x + 1, y + n, C.red3)
}

function scriptKeep(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const cap = roofOf(look, ROOF.tile)
  const H = Math.min(tall ? h + 2 : Math.max(9, h), room(look) - 6)
  wall(a, x, g - H, w, H, KEEP, false)
  for (let i = 0; i < w; i += 3) {
    const mw = Math.min(2, w - i)
    a.rect(x + i, g - H - 2, mw, 2, KEEP[1]).hline(x + i, g - H - 2, mw, cap[1])
  }
  a.hline(x, g - H, w, cap[2])
  const bn = Math.min(6, Math.max(4, H - 6))
  pageBanner(a, x + 1, g - H + 1, bn)
  pageBanner(a, x + w - 4, g - H + 1, bn)
  for (let y = g - H + 3; y + 3 < g - 5; y += 5)
    for (let i = x + 6; i < x + w - 6; i += 4)
      if (Math.abs(i - cx) > 2) a.vline(i, y, 3, lit ? C.gold4 : C.grey2)
  a.rect(cx - 1, g - 5, 4, 5, C.grey1)
  for (let i = 0; i < 4; i += 2) a.vline(cx - 1 + i, g - 5, 5, C.grey4)
  a.hline(cx - 1, g - 6, 4, C.gold3)
  const fy = g - H - 2
  a.vline(cx, fy - 4, 4, C.grey3)
  a.rect(cx + 1, fy - 4, 3, 2, C.tan5).set(cx + 2, fy - 3, C.red3)
  return finish(a)
}

function quillTower(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx, flip } = ground(look)
  const cap = roofOf(look, ROOF.tile)
  const tw = Math.max(8, Math.round(w * 0.5) & ~1)
  const Q = Math.max(5, Math.min(10, tw + 1))
  const H = Math.min(tall ? h + 4 : Math.max(9, h + 1), room(look) - Q - 1)
  const tx = cx - (tw >> 1) + 1
  wall(a, x + 1, g - 4, w - 2, 4, KEEP, false)
  for (let i = x + 1; i < x + w - 1; i += 2) a.set(i, g - 5, KEEP[1])
  wall(a, tx, g - H, tw, H, KEEP, false)
  a.vline(tx, g - H, H, KEEP[0]).vline(tx + 1, g - H, H, C.grey8)
  a.hline(tx - 1, g - H, tw + 2, cap[1]).hline(tx - 1, g - H + 1, tw + 2, cap[2])
  for (let y = g - H + 4; y + 3 < g - 6; y += 5) a.vline(cx, y, 3, lit ? C.gold4 : C.grey2)
  a.rect(cx, g - 4, 2, 4, C.grey1)
  if (tw >= 10) {
    const sx = flip ? tx + 1 : tx + tw - 4
    a.rect(sx, g - H + 4, 3, 4, C.red3)
      .hline(sx, g - H + 7, 3, C.red2)
      .set(sx + 1, g - H + 5, C.tan5)
  }
  const d = flip ? -1 : 1
  const by = g - H - 1
  a.set(cx, by, C.gold2).set(cx, by - 1, C.gold3)
  for (let k = 0; k < Q - 2; k++) {
    const px = cx + Math.round(k * 0.35) * d
    const py = by - 2 - k
    const span = Math.max(0, Math.round(Math.sin((Math.PI * (k + 1)) / (Q - 1)) * 2))
    a.set(px, py, C.grey7)
    for (let s = 1; s <= span; s++) a.set(px - d * s, py, C.grey9).set(px + d * s, py + 1, C.grey8)
  }
  return finish(a)
}

function paperTent(look: Look): Art {
  const { a, w, x, g, h, tall, cx } = ground(look)
  const [band] = accent(look)
  const R = room(look) - 2
  const half = (w >> 1) + 1
  const H = tall ? Math.min(h + 4, R) : Math.min(Math.max(8, half), R)
  const folds = tall ? Math.max(2, Math.min(5, Math.floor(H / 7))) : 1
  const fh = Math.floor(H / folds)
  for (let k = 0; k < folds; k++) {
    const base = g - k * fh
    const top = base - fh
    const hw0 = Math.max(3, half - k * 2)
    for (let j = 0; j < fh; j++) {
      const y = top + j
      const span =
        folds === 1 ? Math.max(1, Math.round(((j + 1) * hw0) / fh)) : hw0 - (j % 2 && k % 2 ? 1 : 0)
      a.hline(cx - span + 1, y, span, k % 2 ? BLANK[1] : BLANK[0]).hline(
        cx + 1,
        y,
        span,
        k % 2 ? BLANK[0] : BLANK[1],
      )
    }
    if (folds > 1) a.hline(cx - hw0 + 1, base - 1, hw0 * 2, BLANK[2])
  }
  a.rect(cx, g - 4, 2, 3, BLANK[3])
  a.hline(x, g - 1, w, band)
  return finish(a)
}

function blankReam(look: Look): Art {
  const { a, w, x, g, h, tall, flip } = ground(look)
  const [band] = accent(look)
  const H = Math.min(tall ? h + 4 : Math.max(8, h), room(look) - 3)
  const n = Math.max(3, Math.floor(H / 2))
  for (let k = 0; k < n; k++) {
    const off = wrap(k * 3 + look.variant, 3) - 1
    const y = g - 2 - k * 2
    a.hline(x + 1 + off, y, w - 2, BLANK[0]).hline(x + 1 + off, y + 1, w - 2, BLANK[1])
    a.set(x + w - 2 + off, y + 1, BLANK[2])
  }
  const top = g - 2 - (n - 1) * 2
  const cx = flip ? x + 2 : x + w - 4
  a.set(cx, top - 1, BLANK[0])
    .set(cx + 1, top - 1, BLANK[1])
    .set(cx + 1, top - 2, BLANK[0])
  const dx = x + (w >> 1) - 1
  a.rect(dx, g - 5, 2, 4, BLANK[3])
  a.hline(x, g - 1, w, band)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  book_burners: (look) => pick(look, [chainedShelf, ashPile])(look),
  living_library: (look) => pick(look, [shelfOfBooks, gardenTiers])(look),
  forbidden_stacks: (look) => pick(look, [sealedPillars, grilleVault])(look),
  ink_plague: (look) => pick(look, [dripHouse, blotDome])(look),
  scripture_wars: (look) => pick(look, [scriptKeep, quillTower])(look),
  the_unwritten: (look) => pick(look, [paperTent, blankReam])(look),
}
