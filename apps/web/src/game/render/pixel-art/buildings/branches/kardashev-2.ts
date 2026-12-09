import { C, ROOF, finish } from '../kit.ts'
import type { Art, Look, Ramp } from '../kit.ts'
import { accent, roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { ground, pick } from './atomic.ts'
import { disk, line, room } from './dyson.ts'

const FLAME = [C.gold5, C.gold4, C.red5, C.red4] as const
const CINDER: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const CHAR: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const WHITE: Ramp = [C.grey9, C.grey9, C.tan5, C.tan4]
const ASH: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const EARTH: Ramp = [C.tan2, C.tan1, C.tan0, C.grey1]

function flames(a: Art, x: number, base: number, w: number, tall: number, seed: number) {
  for (let i = 0; i < w; i++) {
    const fh = Math.max(1, tall - ((i * 5 + seed) % 3) - (i === 0 || i === w - 1 ? 1 : 0))
    for (let j = 0; j < fh; j++) a.set(x + i, base - 1 - j, FLAME[Math.min(3, fh - 1 - j)])
    a.set(x + i, base - 1, C.red4)
  }
}

function frame(a: Art, x: number, y: number, w: number, h: number, body: Ramp) {
  a.rect(x, y, w, h, body[2])
    .vline(x, y, h, body[1])
    .vline(x + w - 1, y, h, body[3])
}

function fireFunnel(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const [band] = accent(look)
  const lw = Math.max(8, w - 4)
  const lx = cx - (lw >> 1) + 1
  const fl = tall ? Math.max(2, Math.min(5, Math.floor((Math.min(h, room(look) - 12) - 2) / 7))) : 1
  const fh = tall ? 7 : Math.max(6, Math.min(8, h - 2))
  const body = g - 2 - fl * fh
  a.rect(lx - 1, g - 2, lw + 2, 2, C.grey3).hline(lx - 1, g - 2, lw + 2, C.grey4)
  for (let f = 0; f < fl; f++) {
    const fy = body + f * fh
    frame(a, lx, fy, lw, fh, CINDER)
    for (let px = lx + 1; px < lx + lw - 1; px++) {
      if ((px - lx) % 4 === 0) continue
      for (let j = 1; j < fh - 1; j++) {
        const t = j / (fh - 1)
        a.set(px, fy + j, lit ? (t < 0.6 ? C.gold5 : C.gold4) : FLAME[Math.min(3, Math.floor(t * 4))])
      }
    }
    a.hline(lx, fy, lw, band)
  }
  a.rect(cx, g - 4, 2, 4, C.grey2)
  for (let k = 0; k < 3; k++) {
    const fw = lw - 4 + 2 * k
    a.hline(cx + 1 - (fw >> 1), body - 1 - k, fw, k === 2 ? band : C.grey4).set(
      cx + (fw >> 1),
      body - 1 - k,
      C.grey3,
    )
  }
  const sTop = Math.max(g - room(look) + 2, body - 12)
  for (let y = sTop; y < body - 3; y++) {
    const o = Math.round(Math.sin(y * 0.9))
    a.set(cx + o, y, C.red4).set(cx + 1 + o, y, y % 3 ? C.gold5 : C.gold4)
  }
  return finish(a)
}

function globeLantern(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const cap = roofOf(look, ROOF.dark)
  const r = Math.max(4, Math.min((w >> 1) - 1, tall ? 8 : look.kind === 'Manor' ? 7 : 6))
  const col = tall ? Math.max(2, Math.min(h - 2 * r, room(look) - 2 * r - 9)) : 0
  const ped = 4
  for (let j = 0; j < ped; j++) {
    const hw = 3 + (ped - j)
    a.hline(cx + 1 - hw, g - ped + j, hw * 2, j === 0 ? C.grey4 : C.grey3).set(cx + hw, g - ped + j, C.grey2)
  }
  a.rect(cx, g - 3, 2, 3, lit ? C.gold5 : C.grey1)
  if (col) {
    a.rect(cx - 1, g - ped - col, 4, col, C.grey3).vline(cx - 1, g - ped - col, col, C.grey4)
    for (let y = g - ped - col + 2; y < g - ped - 1; y += 4) a.hline(cx, y, 2, lit ? C.gold5 : C.red4)
  }
  const cy = g - ped - col - r
  const glow = (d: number, dx: number, dy: number) => {
    if (d >= r - 1) return C.grey4
    if (Math.abs(dx) < 0.6 || Math.abs(dy) < 0.6) return C.grey3
    const t = (Math.atan2(dy, dx) + d * 0.9 + Math.PI) % (Math.PI / 1.5)
    if (lit) return t < 0.9 ? C.grey9 : C.gold5
    return t < 0.7 ? C.gold5 : t < 1.4 ? C.red5 : C.red4
  }
  disk(a, cx, cy, r, glow)
  a.hline(cx - 1, cy - r, 4, cap[1]).hline(cx, cy - r - 1, 2, cap[0])
  if (look.kind === 'Manor' && w >= 30) {
    for (const sx of [x + 3, x + w - 5]) {
      a.rect(sx, g - 4, 2, 4, C.grey3)
      disk(a, sx, g - 7, 3, (d) => (d >= 2 ? C.grey4 : lit ? C.gold5 : C.red5))
      a.hline(sx, g - 11, 2, cap[1])
    }
  }
  return finish(a)
}

function cell(a: Art, x: number, y: number, top: number, lit: boolean) {
  frame(a, x, y, 5, 5, CINDER)
  a.hline(x, y, 5, top)
  a.set(x + 1, y + 2, lit ? C.red4 : C.red2)
    .set(x + 2, y + 2, C.grey6)
    .set(x + 3, y + 2, lit ? C.red4 : C.red2)
    .set(x + 2, y + 3, C.grey1)
}

function blazeTower(a: Art, tx: number, g: number, tw: number, H: number, lit: boolean, band: number) {
  frame(a, tx, g - H, tw, H, CHAR)
  for (let y = g - H + 4; y < g - 3; y += 5) a.vline(tx + (tw >> 1) - 1, y, 2, lit ? C.gold5 : C.red4)
  a.hline(tx, g - H + 2, tw, band)
  a.rect(tx - 1, g - H - 2, tw + 2, 2, C.grey3).hline(tx - 1, g - H - 2, tw + 2, C.grey4)
  flames(a, tx - 1, g - H - 2, tw + 2, 5, tw)
}

function cellsTower(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const top = roofOf(look, ROOF.dark)[1]
  const tw = w >= 20 ? 8 : 6
  const H = Math.min(h + 10, room(look) - 7)
  const tx = flip ? x : x + w - tw
  const rows = tall ? Math.max(1, Math.min(Math.floor((H - 6) / 5), Math.floor((h * 0.7) / 5))) : 1
  const cx0 = flip ? x + tw : x
  const span = w - tw
  const n = Math.max(1, Math.floor(span / 5))
  for (let r = 0; r < rows; r++)
    for (let k = 0; k < n - (r % 2); k++) cell(a, cx0 + k * 5 + (r % 2 ? 2 : 0), g - 5 - r * 5, top, lit)
  blazeTower(a, tx, g, tw, H, lit, top)
  return finish(a)
}

function towerSkirt(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const top = roofOf(look, ROOF.dark)[1]
  const tw = w >= 20 ? 8 : 6
  const H = Math.min(h + 12, room(look) - 7)
  const tx = cx - (tw >> 1) + 1
  const side = (w - tw) >> 1
  const n = Math.max(1, Math.floor(side / 5))
  const tiers = tall ? Math.max(1, Math.min(n, Math.floor((H - 8) / 5))) : 1
  for (let t = 0; t < tiers; t++)
    for (let k = 0; k < n - t; k++) {
      cell(a, tx - 5 - k * 5, g - 5 - t * 5, top, lit)
      cell(a, tx + tw + k * 5, g - 5 - t * 5, top, lit)
    }
  blazeTower(a, tx, g, tw, H, lit, top)
  a.rect(cx, g - 4, 2, 4, C.grey0)
  return finish(a)
}

function drips(a: Art, x: number, y: number, w: number, seed: number, floor: number) {
  for (let i = 0; i < w; i++) {
    const len = (i * 7 + seed) % 4
    if (len === 0) continue
    for (let j = 0; j < len && y + j < floor; j++) a.set(x + i, y + j, j === len - 1 ? C.tan3 : C.tan2)
  }
}

function scorchedLantern(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const cap = roofOf(look, ROOF.dark)
  const lw = Math.max(8, w - 4)
  const lx = cx - (lw >> 1) + 1
  const fl = tall ? Math.max(2, Math.min(5, Math.floor((Math.min(h, room(look) - 10) - 1) / 7))) : 1
  const fh = tall ? 7 : Math.max(6, Math.min(8, h - 2))
  const body = g - fl * fh
  frame(a, lx, body, lw, fl * fh, CHAR)
  for (let f = 0; f < fl; f++) {
    const fy = body + f * fh
    for (let b = 0; b + 4 <= lw - 1; b += 5) {
      const px = lx + 1 + b
      a.rect(px, fy + 1, 4, fh - 3, C.grey0)
      line(a, px, fy + 1, px + 3, fy + fh - 3, C.grey3)
      a.set(px + 2, fy + 2, lit ? C.red5 : C.red3)
      a.hline(px, fy + 1, 4, C.tan2)
      drips(a, px, fy + 2, 4, b + f * 3 + look.variant, fy + fh - 1)
    }
    a.hline(lx, fy + fh - 1, lw, C.grey3)
  }
  a.rect(cx, g - 4, 2, 4, C.grey0)
  for (let i = -1; i <= lw; i++) {
    const sag = i > 1 && i < lw - 2 && i % 3 === 0 ? 1 : 0
    a.set(lx + i, body - 1 + sag, cap[2]).set(lx + i, body - 2 + sag, i % 2 ? cap[1] : C.grey1)
  }
  for (let k = 0; k < 4; k++) a.set(cx + (k % 2), body - 4 - k * 2, k % 2 ? C.grey6 : C.grey5)
  for (const px of [x, x + 1, x + w - 2, x + w - 1]) a.set(px, g - 1, C.grey1)
  return finish(a)
}

function slumpedLantern(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, cx } = ground(look)
  const cap = roofOf(look, ROOF.dark)
  const lw = Math.max(8, w - 6)
  const H = Math.min(tall ? h : Math.max(9, h + 1), room(look) - 6)
  const dir = flip ? -1 : 1
  const lean = Math.min(3, Math.max(1, Math.round(H / 10)))
  const lx = cx - (lw >> 1) + 1 - dir * (lean >> 1)
  for (let j = 0; j < H; j++) {
    const y = g - 2 - j
    const off = dir * Math.round((lean * j) / H)
    const sx = lx + off
    a.hline(sx, y, lw, tall ? C.grey2 : C.grey4)
      .set(sx, y, tall ? C.grey3 : C.grey5)
      .set(sx + lw - 1, y, tall ? C.grey1 : C.grey3)
    if (!tall) {
      if (j % 4 === 2 && j < H - 2)
        for (let i = 2; i + 2 < lw - 1; i += 4)
          a.rect(sx + i, y, 2, 2, C.grey0).set(sx + i + ((i + j) % 2), y + 1, lit ? C.red5 : C.red3)
    } else if (j > 1 && j < H - 2 && j % 6 !== 0)
      for (let i = 2; i < lw - 2; i++)
        if (i % 4 !== 1) a.set(sx + i, y, (i + j) % 5 === 0 ? (lit ? C.red5 : C.red3) : C.grey0)
    if (j % 6 === 0 && j > 0) a.hline(sx + 1, y, lw - 2, C.tan2)
  }
  const ty = g - 2 - H
  const tOff = dir * lean
  for (let i = -1; i <= lw; i++) {
    const u = (i - (lw - 1) / 2) / ((lw + 1) / 2)
    const sag = Math.round(2 * (1 - u * u))
    a.set(lx + tOff + i, ty + sag, cap[1]).set(lx + tOff + i, ty + sag - 1, cap[2])
  }
  for (let i = 0; i < lw + 4; i++) a.set(lx - 2 + i, g - 1, i % 3 ? C.tan2 : C.tan3)
  a.hline(lx + 1, g - 2, lw - 2, C.tan3)
  a.rect(cx, g - 5, 2, 3, C.grey0)
  for (const px of [x, x + w - 1]) a.set(px, g - 1, C.grey1)
  return finish(a)
}

function ring(a: Art, cx: number, cy: number, r: number, shade: number, lit: boolean) {
  disk(a, cx, cy, r, (d, dx, dy) => {
    if (d < r - 2) return 0
    if (d >= r - 1) return dx + dy > r * 0.8 ? shade : C.grey9
    return lit ? C.gold5 : C.gold4
  })
}

function openRing(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const shade = roofOf(look, ROOF.stone)[2]
  const r = Math.max(5, Math.min(w >> 1, Math.round((Math.min(h + 8, room(look) - 4) - 3) / 2), 15))
  const lift = tall ? Math.max(0, Math.min(h + 6, room(look) - 3) - r * 2 - 3) : 0
  const cy = g - 3 - lift - r
  if (lift) a.rect(cx, g - 3 - lift, 2, lift + 1, C.grey8).vline(cx + 1, g - 3 - lift, lift + 1, C.tan4)
  a.rect(cx - 2, g - 3, 6, 3, WHITE[2])
    .hline(cx - 2, g - 3, 6, WHITE[0])
    .vline(cx + 3, g - 2, 2, WHITE[3])
  ring(a, cx, cy, r, shade, lit)
  const fy = cy + 1 + Math.round(r * 0.35)
  const fw = Math.round(r * 1.5)
  a.hline(cx + 1 - (fw >> 1), fy, fw, C.tan4)
  const hw = Math.min(6, fw - 2)
  const hh = Math.min(4, Math.round(r * 0.6))
  const hx = cx + 1 - (hw >> 1)
  a.rect(hx, fy - hh, hw, hh, WHITE[1]).vline(hx + hw - 1, fy - hh, hh, WHITE[2])
  a.rect(cx, fy - 2, 2, 2, lit ? C.gold5 : C.tan3)
  for (let k = 0; k < 2; k++) a.hline(cx - r + 2 + k * 2, cy - r + 3 + k * 3, 2, C.gold5)
  return finish(a)
}

function ringStack(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const tip = roofOf(look, ROOF.stone)
  const H = Math.min(h + 10, room(look) - 3)
  const bw = Math.min(w - 4, 10)
  const bh = 5
  a.vline(cx, g - H, H, C.grey8).vline(cx + 1, g - H, H, C.tan4)
  const n = tall ? Math.max(3, Math.min(6, Math.floor((H - bh - 2) / 5))) : 2
  for (let k = 0; k < n; k++) {
    const y = g - bh - 4 - k * Math.max(4, Math.floor((H - bh - 4) / n))
    const rw = Math.max(4, Math.round((w - 2) * (1 - k / (n + 1))))
    const half = rw >> 1
    a.hline(cx + 1 - half, y + 1, half * 2, lit ? C.gold5 : C.grey9)
      .hline(cx + 2 - half, y, half * 2 - 2, C.gold4)
      .set(cx + 1 - half, y, tip[1])
      .set(cx + half, y, tip[2])
  }
  const bx = cx + 1 - (bw >> 1)
  a.rect(bx, g - bh, bw, bh, WHITE[1])
    .vline(bx + bw - 1, g - bh, bh, WHITE[3])
    .hline(bx, g - bh, bw, tip[1])
  a.rect(cx, g - 3, 2, 3, lit ? C.gold5 : C.tan3)
  a.rect(cx, g - H - 2, 2, 2, C.gold5)
  return finish(a)
}

function bankedLantern(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const cap = roofOf(look, ROOF.dark)
  const lh = Math.min(tall ? h - 2 : Math.max(9, h + 1), room(look) - 6)
  const lw = tall ? w - 2 : Math.min(w - 2, Math.max(8, Math.round(w * 0.6)))
  const lx = tall ? x + 1 : cx + 1 - (lw >> 1)
  frame(a, lx, g - lh, lw, lh, CINDER)
  for (let y = g - lh + 2; y + 1 < g - 1; y += 4)
    for (let i = lx + 2; i + 2 < lx + lw - 1; i += 4)
      a.rect(i, y, 2, 2, lit ? C.red4 : C.red2).set(i, y, lit ? C.red5 : C.red3)
  a.rect(lx - 1, g - lh - 2, lw + 2, 2, cap[2]).hline(lx - 1, g - lh - 2, lw + 2, cap[1])
  a.rect(cx, g - lh - 4, 2, 2, C.grey3)
  const bank = Math.round(lh * (tall ? 0.6 : 0.4))
  for (let i = 0; i < w; i++) {
    const d = Math.min(i, w - 1 - i)
    const bh = Math.max(0, Math.min(bank, bank - Math.round((Math.max(0, w / 2 - 3 - d) * bank) / (w / 2))))
    const hh = Math.round(bank * Math.max(0.2, 1 - d / (w * 0.35)))
    const top = Math.max(bh, hh)
    if (top <= 0) continue
    for (let j = 0; j < top; j++)
      a.set(x + i, g - 1 - j, j === top - 1 ? ASH[0] : (i + j) % 4 ? ASH[1] : ASH[2])
  }
  a.rect(cx, g - 3, 2, 3, C.grey1).set(cx, g - 3, lit ? C.red4 : C.red2)
  return finish(a)
}

function pitLantern(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const cap = roofOf(look, ROOF.dark)
  const mh = Math.min(tall ? h - 4 : Math.max(5, h - 3), room(look) - 10)
  const c = (w - 1) / 2
  for (let i = 0; i < w; i++) {
    const u = (i - c) / (c + 1)
    const th = Math.max(1, Math.round(mh * Math.sqrt(1 - u * u)))
    for (let j = 0; j < th; j++)
      a.set(
        x + i,
        g - 1 - j,
        j === th - 1 ? EARTH[0] : (i * 3 + j) % 7 === 0 ? ASH[2] : i > c + 2 ? EARTH[2] : EARTH[1],
      )
  }
  const wr = Math.max(2, Math.min(4, Math.round(mh * 0.3)))
  const wy = g - 1 - Math.round(mh * 0.45)
  disk(a, cx, wy - wr + 1, wr, (d) => (d >= wr - 1 ? C.grey3 : lit ? C.red5 : d < wr * 0.5 ? C.red3 : C.red2))
  for (let k = 0; k < 3; k++) {
    const hw = 1 + k
    a.hline(cx + 1 - hw, g - mh - 3 + k, hw * 2, k === 2 ? cap[2] : cap[1])
  }
  a.set(cx, g - mh - 4, C.grey3)
  for (let k = 0; k < 3; k++) a.set(cx + (k % 2), g - mh - 6 - k * 2, C.grey6)
  return finish(a)
}

function seamed(a: Art, x: number, y: number, w: number, h: number, lit: boolean, slits: boolean) {
  a.rect(x, y, w, h, C.grey1)
    .vline(x + w - 1, y, h, C.grey0)
    .vline(x, y, h, C.red3)
  if (!slits) return
  for (let j = 2; j < h - 1; j += 3) a.hline(x + 2, y + j, Math.max(1, w - 4), lit ? C.red5 : C.red4)
}

function slitSpire(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const [band] = accent(look)
  const tiers = tall ? 4 : look.kind === 'Manor' ? 3 : 2
  const H = Math.min(tall ? h + 6 : h + 2, room(look) - 6)
  const th = Math.max(3, Math.floor(H / tiers))
  let tw = w
  let top = g
  for (let k = 0; k < tiers && tw >= 4; k++) {
    const tx = cx + 1 - (tw >> 1)
    top = g - th * (k + 1)
    seamed(a, tx, top, tw, th, lit, true)
    a.hline(tx, top, tw, k === 0 ? band : C.red3)
    tw -= Math.max(2, Math.round(w / (tiers + 1)))
  }
  const sh = Math.min(5, room(look) - (g - top) - 1)
  for (let j = 0; j < sh; j++) {
    const hw = Math.max(0, Math.round(((sh - j) / sh) * 2))
    a.hline(cx - hw, top - 1 - j, hw * 2 + 2, C.grey1).set(cx - hw, top - 1 - j, C.red3)
  }
  a.set(cx, top - sh - 1, C.red5).set(cx + 1, top - sh - 1, C.red4)
  a.rect(cx, g - 3, 2, 3, C.grey0).hline(x + 1, g - 1, w - 2, C.grey2)
  return finish(a)
}

function twinSpires(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const [band] = accent(look)
  const H = Math.min(h + 10, room(look) - 3)
  const sw = w >= 20 ? 5 : 4
  for (const sx of [x, x + w - sw]) {
    for (let j = 0; j < H; j++) {
      const y = g - 1 - j
      const nar = j > H - 4 ? (H - j <= 1 ? 2 : 1) : 0
      const ww = Math.max(1, sw - nar * 2 + (nar ? 0 : 0))
      a.hline(sx + nar, y, ww, C.grey1)
      if (j % 4 === 2 && j < H - 4) a.hline(sx + 1, y, sw - 2, lit ? C.red5 : C.red4)
      a.set(sx + nar + ((j >> 1) % 2 ? 0 : ww - 1), y, C.red3)
    }
    a.set(sx + (sw >> 1), g - H - 1, C.red5)
  }
  const bh = Math.min(tall ? Math.round(H * 0.5) : Math.max(5, h - 3), H - 6)
  const bx = x + sw
  const bw = w - sw * 2
  seamed(a, bx, g - bh, bw, bh, lit, tall)
  a.hline(bx, g - bh, bw, band)
  if (!tall) for (let i = bx + 2; i < bx + bw - 2; i += 3) a.set(i, g - bh + 2, lit ? C.red5 : C.red4)
  const by = g - H + 3
  a.hline(x + sw, by, w - sw * 2, C.grey2).hline(x + sw, by + 1, w - sw * 2, C.red3)
  a.rect(cx, g - 3, 2, 3, C.grey0)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  star_lifters: (look) => pick(look, [fireFunnel, globeLantern])(look),
  ember_serfs: (look) => pick(look, [cellsTower, towerSkirt])(look),
  flare_years: (look) => pick(look, [scorchedLantern, slumpedLantern])(look),
  corona_choir: (look) => pick(look, [openRing, ringStack])(look),
  cold_fire: (look) => pick(look, [bankedLantern, pitLantern])(look),
  nova_bombers: (look) => pick(look, [slitSpire, twinSpires])(look),
}
