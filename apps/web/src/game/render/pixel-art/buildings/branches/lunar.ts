import { Art, C, finish } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { disc, ground, pick, shell } from './atomic.ts'
import type { EraHome } from '../home-by-era.ts'

const SINTER: Ramp = [C.tan3, C.tan2, C.grey4, C.grey3]
const GRIME: Ramp = [C.tan2, C.grey5, C.grey4, C.gold1]
const RESORT: Ramp = [C.grey9, C.blue5, C.blue5, C.blue4]
const BUNKER: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const CAN: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const BASALT: Ramp = [C.grey4, C.grey3, C.plum1, C.grey1]
const RUBBLE: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]

export function cone(a: Art, cx: number, base: number, hw: number, h: number, r: Ramp, flat = 0) {
  for (let j = 0; j < h; j++) {
    const half = Math.max(1 + flat, Math.round(flat + ((hw - flat) * (j + 1)) / h))
    const y = base - h + j
    for (let i = -half + 1; i <= half; i++)
      a.set(cx + i, y, j === 0 ? r[0] : i <= 0 ? r[1] : i < half - 1 ? r[2] : r[3])
  }
}

export function line(a: Art, x0: number, y0: number, x1: number, y1: number, c: number) {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1)
  for (let k = 0; k <= n; k++)
    a.set(Math.round(x0 + ((x1 - x0) * k) / n), Math.round(y0 + ((y1 - y0) * k) / n), c)
}

export function lights(
  a: Art,
  x: number,
  y: number,
  w: number,
  h: number,
  lit: boolean,
  dark: number,
  dx = 4,
  dy = 5,
) {
  for (let j = y; j + 2 <= y + h; j += dy)
    for (let i = x; i + 2 <= x + w; i += dx) a.rect(i, j, 2, 2, lit ? C.gold5 : dark)
}

function ziggurat(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const ph = tall ? h + 4 : h + 3
  const steps = tall ? Math.max(4, Math.min(7, Math.floor(ph / 5))) : 3
  const sh = Math.max(2, Math.floor(ph / steps))
  for (let k = 0; k < steps; k++) {
    const inset = Math.round((k * (w >> 1)) / (steps + 1))
    const y = g - (k + 1) * sh
    const sw = w - inset * 2
    a.rect(x + inset, y, sw, sh, SINTER[1]).rect(x + inset + (sw >> 1), y, sw - (sw >> 1), sh, SINTER[2])
    a.hline(x + inset, y, sw, SINTER[0])
    for (let i = x + inset + 2 + (k % 2) * 2; i < x + inset + sw - 1; i += 4)
      a.vline(i, y + 1, sh - 1, SINTER[3])
    if (tall && k > 0 && sh >= 4) lights(a, x + inset + 2, y + 1, sw - 4, 2, lit, C.grey2, 5)
  }
  const top = g - steps * sh
  a.hline(cx - 1, top - 1, 4, tone[0])
    .set(cx - 1, top - 2, tone[0])
    .set(cx + 2, top - 2, tone[1])
  a.set(cx, top - 2, C.gold5).set(cx + 1, top - 3, C.gold4)
  a.rect(cx, g - 4, 2, 4, C.grey1).hline(cx - 1, g - 5, 4, tone[1])
  return finish(a)
}

function sinterSpire(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, flip, tone } = ground(look)
  const hw = Math.max(5, (w >> 1) - 3)
  const ph = tall ? h + 6 : h + 4
  cone(a, cx, g, hw, ph, SINTER)
  for (let y = g - ph + 4; y < g - 2; y += 4)
    for (let i = cx - hw; i <= cx + hw; i++) if (a.get(i, y) === SINTER[1]) a.set(i, y, SINTER[0])
  if (tall) for (let y = g - ph + 8; y < g - 6; y += 6) a.rect(cx, y, 2, 2, lit ? C.gold5 : C.grey2)
  const oh = Math.max(5, Math.round(ph * 0.6))
  for (const ox of [x, x + w - 2]) {
    a.rect(ox, g - oh, 2, oh, SINTER[2]).set(ox, g - oh, SINTER[0])
    a.set(ox, g - oh - 1, tone[0]).set(ox + 1, g - oh - 1, tone[1])
  }
  a.rect(cx + (flip ? -1 : 1) - 1, g - 5, 2, 5, C.grey1).set(
    cx + (flip ? -1 : 1) - 1,
    g - 5,
    lit ? C.gold5 : C.gold3,
  )
  a.hline(cx - 2, g - ph - 1, 6, tone[0])
    .set(cx - 2, g - ph - 2, tone[0])
    .set(cx + 3, g - ph - 2, tone[0])
  return finish(a)
}

function scrubber(a: Art, x: number, g: number, th: number, tone: readonly [number, number]) {
  a.rect(x, g - th, 4, th, C.grey5).vline(x + 3, g - th, th, C.grey4)
  for (let y = g - th + 2; y < g - 1; y += 2) a.hline(x, y, 3, C.grey3)
  a.rect(x - 1, g - th - 2, 6, 2, tone[0]).hline(x - 1, g - th - 1, 6, tone[1])
  a.set(x + 1, g - th - 4, C.tan2)
    .set(x + 2, g - th - 5, C.tan1)
    .set(x + 1, g - th - 7, C.tan2)
}

function hazard(a: Art, x: number, y: number, w: number) {
  for (let i = 0; i < w; i++) if (a.get(x + i, y)) a.set(x + i, y, (i >> 1) % 2 ? C.grey1 : C.gold4)
}

function sealedDome(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const tx = flip ? x : x + w - 4
  const dw = w - 6
  const dx = flip ? x + 6 : x
  const dc = dx + (dw >> 1) - 1
  if (tall) {
    const n = Math.max(2, Math.floor(h / 9))
    const ch = Math.floor((h - 2) / n)
    for (let k = 0; k < n; k++) {
      const y = g - (k + 1) * ch
      a.rect(dx + 1, y, dw - 2, ch - 1, GRIME[0]).rect(
        dx + (dw >> 1),
        y,
        dw - 1 - (dw >> 1),
        ch - 1,
        GRIME[2],
      )
      hazard(a, dx + 1, y + ch - 2, dw - 2)
      a.rect(dc, y + 2, 2, 2, lit ? C.gold4 : C.grey2)
    }
    shell(a, dc, g - n * ch, (dw >> 1) - 1, 4, GRIME)
    scrubber(a, tx, g, h + 4, tone)
  } else {
    const dh = Math.max(6, h)
    shell(a, dc, g, dw >> 1, dh, GRIME)
    hazard(a, dx, g - 2, dw + 2)
    a.rect(dc, g - 5, 2, 3, C.grey2)
      .hline(dc - 1, g - 6, 4, C.grey7)
      .set(dc + 2, g - 4, C.grey8)
    if (dh >= 8) a.set(dc - 3, g - dh + 3, lit ? C.gold4 : C.grey3)
    scrubber(a, tx, g, dh + 3, tone)
  }
  return finish(a)
}

function lungCluster(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const hw = Math.max(4, (w >> 2) - 1)
  const dh = tall ? h - 6 : Math.max(5, h - 3)
  shell(a, x + hw, g, hw, dh, GRIME)
  shell(a, x + w - hw - 1, g, hw, Math.max(4, dh - 2), GRIME)
  a.rect(x + hw, g - 4, w - hw * 2, 3, C.grey5).hline(x + hw, g - 4, w - hw * 2, C.grey7)
  hazard(a, x, g - 1, w)
  const sh = tall ? h + 4 : dh + 6
  scrubber(a, cx - 4, g - 2, sh - 2, tone)
  scrubber(a, cx + 2, g - 2, sh - 5, tone)
  if (tall) lights(a, x + 2, g - dh + 4, hw * 2 - 4, dh - 7, lit, C.grey3)
  else a.set(x + hw, g - dh + 3, lit ? C.gold4 : C.grey3)
  return finish(a)
}

function earth(a: Art, x: number, y: number) {
  disc(a, x, y, 2, C.blue4)
  a.set(x - 1, y - 1, C.green3)
    .set(x, y, C.green3)
    .set(x + 1, y + 1, C.blue5)
    .set(x - 1, y + 1, C.grey9)
}

function bubble(a: Art, cx: number, base: number, hw: number, hh: number, lit: boolean, flip: boolean) {
  shell(a, cx, base, hw, hh, RESORT)
  const s = flip ? -1 : 1
  for (let j = 1; j < hh - 1; j++) {
    const i = Math.round(s * (hw - 2) * (j / hh))
    if (a.get(cx + i, base - j)) a.set(cx + i, base - j, C.grey9)
  }
  if (lit) a.rect(cx - s * 2, base - 3, 2, 2, C.gold5)
  a.hline(cx - hw + 1, base, hw * 2, C.grey8)
}

function horizonDome(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, flip, tone } = ground(look)
  a.rect(x, g - 2, w, 2, C.grey9).hline(x, g - 1, w, tone[0])
  if (tall) {
    const sx = cx
    a.rect(sx, g - h - 4, 2, h + 2, C.grey8).vline(sx + 1, g - h - 4, h + 2, C.grey7)
    const n = Math.max(2, Math.floor(h / 8))
    for (let k = 0; k < n; k++) {
      const side = (k + (flip ? 1 : 0)) % 2 ? -1 : 1
      const by = g - 4 - k * Math.floor((h - 2) / n)
      bubble(a, sx + side * 4, by, 5, 6, lit, side < 0)
    }
    earth(a, sx + 1, g - h - 8)
  } else {
    const hw = (w >> 1) - 1
    bubble(a, cx, g - 2, hw, Math.max(6, h), lit, flip)
    const ex = flip ? x + 2 : x + w - 3
    a.vline(ex, g - h - 4, h + 2, C.grey7)
    earth(a, ex, g - h - 6)
  }
  return finish(a)
}

function terraceBubbles(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const n = tall ? 4 : 3
  const step = Math.floor((w - 4) / n)
  for (let k = 0; k < n; k++) {
    const t = flip ? n - 1 - k : k
    const lift = tall ? Math.round((t * (h - 6)) / (n - 1)) : t * 2
    const bx = x + 2 + k * step + (step >> 1)
    if (lift) a.rect(bx - 2, g - 1 - lift, 4, lift, C.grey8).vline(bx + 1, g - 1 - lift, lift, C.grey6)
    bubble(a, bx, g - 1 - lift, Math.max(3, (step >> 1) + 1), Math.max(4, step - 1), lit, flip)
    a.hline(bx - 3, g - 1 - lift, 7, tone[0])
  }
  a.hline(x, g - 1, w, C.grey8)
  return finish(a)
}

function tiltDish(a: Art, cx: number, cy: number, r: number, flip: boolean) {
  const s = flip ? -1 : 1
  disc(a, cx, cy, r, C.grey5)
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r; i++) {
      const di = i - s * 2
      const dj = j + 2
      if (di * di + dj * dj <= r * r) a.set(cx + i, cy + j, 0)
    }
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r; i++)
      if (a.get(cx + i, cy + j) === C.grey5 && (i * s > 0 || j > 1)) a.set(cx + i, cy + j, C.grey4)
  line(a, cx, cy, cx + s * 3, cy - 3, C.grey6)
  a.set(cx + s * 3, cy - 4, C.red4)
}

function dishBunker(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, flip, tone } = ground(look)
  const bh = tall ? h - 4 : Math.max(4, h - 4)
  for (let j = 0; j < bh; j++) {
    const inset = tall ? 0 : Math.max(0, 3 - j)
    a.hline(x + inset, g - bh + j, w - inset * 2, j === 0 ? BUNKER[0] : j % 4 === 3 ? BUNKER[2] : BUNKER[1])
  }
  if (tall) lights(a, x + 2, g - bh + 3, w - 4, bh - 6, lit, C.grey1, 5, 6)
  else for (let i = x + 4; i < x + w - 4; i += 5) a.hline(i, g - bh + 2, 3, lit ? C.red4 : C.grey0)
  a.rect(cx, g - 4, 2, 4, C.grey0).hline(cx - 1, g - 5, 4, tone[0])
  const px = flip ? x + 3 : x + w - 4
  const ph = Math.min(10, 4 + (look.fh << 1))
  a.vline(px, g - bh - ph, ph, C.grey3).vline(px + 1, g - bh - ph, ph, C.grey2)
  tiltDish(a, px + (flip ? 1 : 0), g - bh - ph - 3, Math.min(7, Math.max(4, w >> 2)), !flip)
  a.hline(x, g - 1, w, tone[1])
  return finish(a)
}

function antennaBunker(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const bh = tall ? h - 2 : Math.max(4, h - 5)
  const s = flip ? -1 : 1
  for (let j = 0; j < bh; j++) {
    const lean = Math.round(((bh - j) * 6) / bh)
    const x0 = s > 0 ? x + lean : x
    a.hline(x0, g - bh + j, w - lean, j === 0 ? BUNKER[0] : BUNKER[1])
  }
  for (let j = 0; j < Math.min(bh, 5); j++)
    a.hline(s > 0 ? x - 2 : x + w - 2, g - 1 - j, 4 - (j >> 1), RUBBLE[3])
  if (tall) lights(a, x + 3, g - bh + 3, w - 6, bh - 6, lit, C.grey1, 6, 6)
  const dx = s > 0 ? x + w - 6 : x + 3
  a.rect(dx, g - 5, 3, 5, C.grey0).set(dx + 1, g - 5, lit ? C.gold5 : C.red3)
  const n = w >= 24 ? 4 : 3
  for (let k = 0; k < n; k++) {
    const ax = x + 6 + Math.floor((k * (w - 10)) / n)
    const ah = 5 + ((k * 3 + look.variant) % 4)
    const top = g - bh - ah
    a.vline(ax, top, ah, C.grey5).set(ax, top - 1, lit ? C.red5 : C.red3)
    a.set(ax - 1, top + 2, C.grey4).set(ax + 1, top + 2, C.grey4)
  }
  a.hline(x, g - bh, w, tone[0])
  return finish(a)
}

function crewCan(a: Art, x: number, y: number, w: number, lit: boolean, tone: readonly [number, number]) {
  a.rect(x, y, w, 5, CAN[1])
    .hline(x, y, w, CAN[0])
    .hline(x, y + 4, w, CAN[3])
    .vline(x + w - 1, y + 1, 3, CAN[2])
  a.set(x, y, 0)
    .set(x + w - 1, y, 0)
    .set(x, y + 4, 0)
    .set(x + w - 1, y + 4, 0)
  for (let i = x + 2; i < x + w - 2; i += 3) a.set(i, y + 2, lit ? C.gold5 : C.grey2)
  a.hline(x + 1, y + 1, Math.min(3, w - 2), tone[0])
}

function derrick(a: Art, cx: number, g: number, hw: number, dh: number) {
  for (let j = 0; j < dh; j++) {
    const half = Math.max(1, Math.round((hw * (j + 1)) / dh))
    a.set(cx - half + 1, g - dh + j, C.red4).set(cx + half, g - dh + j, C.red3)
    if (j % 4 === 3) a.hline(cx - half + 2, g - dh + j, half * 2 - 2, C.red3)
  }
  a.vline(cx, g - dh - 2, dh + 2, C.grey6).vline(cx + 1, g - dh - 2, 2, C.grey8)
  a.hline(cx - 1, g - dh - 2, 4, C.red5)
  a.set(cx, g - 1, C.grey2).set(cx + 1, g - 1, C.grey2)
}

function drillRig(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const dw = Math.max(8, Math.round(w * 0.45))
  const dxc = flip ? x + w - (dw >> 1) - 1 : x + (dw >> 1) - 1
  derrick(a, dxc, g, dw >> 1, tall ? h + 6 : h + 4)
  const cx0 = flip ? x : x + dw + 1
  const cw = w - dw - 1
  const n = tall ? Math.max(2, Math.floor((h - 2) / 6)) : 1
  for (let k = 0; k < n; k++) crewCan(a, cx0 + (k % 2), g - 6 - k * 6, cw - 1, lit, tone)
  a.hline(x - 1, g - 1, w + 2, C.grey4)
  return finish(a)
}

function canYard(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const s = flip ? -1 : 1
  const cw = Math.max(7, Math.floor((w - 1) / 2))
  const rows = tall ? Math.max(3, Math.floor((h - 2) / 6)) : 2
  for (let r = 0; r < rows; r++) {
    const per = r === 0 ? 2 : r % 2 ? 1 : 2
    for (let k = 0; k < per; k++) {
      const off = per === 1 ? (w - cw) >> 1 : k * (cw + 1)
      crewCan(a, x + off, g - 6 - r * 6, cw, lit, tone)
    }
  }
  const top = g - rows * 6
  const bx = s > 0 ? x + w - 2 : x + 1
  const bt = top - 5
  a.vline(bx, bt, g - bt, C.red4)
  line(a, bx, bt, bx - s * 8, bt - 3, C.red3)
  a.vline(bx - s * 8, bt - 2, 4, C.grey5)
    .set(bx - s * 8, bt + 2, C.grey8)
    .set(bx - s * 8, bt + 3, C.grey6)
  return finish(a)
}

function arcade(a: Art, x: number, y: number, w: number, ah: number, lit: boolean) {
  a.rect(x, y, w, ah, lit ? C.gold3 : C.grey0)
  for (let i = x; i < x + w; i += 4) {
    a.vline(i, y + 1, ah - 1, C.grey9)
    a.set(i + 1, y, C.grey9)
      .set(i + 2, y, C.grey9)
      .set(i + 3, y, C.grey9)
    a.set(i + 1, y + 1, C.grey8).set(i + 3, y + 1, C.grey8)
  }
  a.vline(x + w - 1, y, ah, C.grey9)
  a.hline(x, y + ah - 1, w, C.grey8)
}

function lavaTube(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const hw = w >> 1
  const th = tall ? h + 2 : Math.max(8, h + 1)
  for (let j = 0; j < th; j++) {
    const dy = (th - j - 0.5) / th
    const half = Math.max(2, Math.round(hw * Math.sqrt(1 - dy * dy)))
    for (let i = -half + 1; i <= half; i++)
      a.set(
        cx + i,
        g - th + j,
        j === 0 ? BASALT[0] : (i * 3 + j * 5) % 11 === 0 ? BASALT[2] : i < 0 ? BASALT[1] : BASALT[3],
      )
  }
  if (tall) {
    const n = Math.max(2, Math.floor((th - 6) / 7))
    for (let k = 0; k < n; k++) {
      const y = g - 6 - k * 7
      const half = Math.round(hw * Math.sqrt(1 - ((g - y) / th) ** 2)) - 2
      if (half >= 4) arcade(a, cx - half + 1, y, half * 2 - 1, 4, lit)
    }
  } else arcade(a, cx - hw + 4, g - 5, w - 8, 5, lit)
  const top = g - th
  a.rect(cx, top - 4, 2, 4, C.grey9).vline(cx + 1, top - 4, 4, C.grey8)
  a.set(cx - 1, top - 6, tone[0])
    .set(cx + 2, top - 6, tone[0])
    .hline(cx, top - 7, 2, tone[0])
    .hline(cx, top - 5, 2, tone[1])
  return finish(a)
}

function tubeCloister(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const th = tall ? h : Math.max(6, h - 2)
  for (let j = 0; j < th; j++) {
    const round = j < 3 ? 3 - j : 0
    a.hline(x + round, g - th + j, w - round * 2, j === 0 ? BASALT[0] : j < th >> 1 ? BASALT[1] : BASALT[3])
  }
  const rows = tall ? Math.max(2, Math.floor((th - 2) / 6)) : 1
  for (let r = 0; r < rows; r++) {
    const y = g - 5 - r * 6
    for (let i = x + 2; i + 3 <= x + w - 2; i += 4) {
      a.rect(i, y, 3, 4, C.grey9).rect(i + 1, y + 1, 1, 3, lit ? C.gold5 : C.grey1)
    }
  }
  const bx = flip ? x + 2 : x + w - 5
  a.rect(bx, g - th - 5, 3, 5, C.grey9).vline(bx + 2, g - th - 5, 5, C.grey7)
  a.set(bx + 1, g - th - 6, tone[0]).set(bx + 1, g - th - 3, lit ? C.gold5 : tone[1])
  a.hline(x, g - th, w, tone[0])
  return finish(a)
}

function craterRim(a: Art, x: number, g: number, w: number, rh: number) {
  for (let j = 0; j < rh; j++) {
    const reach = Math.max(1, Math.round(((rh - j) * 5) / rh))
    const y = g - 1 - j
    a.hline(x, y, reach, j === rh - 1 ? RUBBLE[0] : RUBBLE[1]).hline(
      x + w - reach,
      y,
      reach,
      j === rh - 1 ? RUBBLE[1] : RUBBLE[2],
    )
  }
  a.hline(x, g - 1, w, RUBBLE[3])
}

const PATCHES = [C.tan3, C.blue3, C.grey6, C.tan2, C.red2, C.grey5]

function patchTent(
  a: Art,
  cx: number,
  base: number,
  hw: number,
  th: number,
  seed: number,
  tone: readonly [number, number],
) {
  for (let j = 0; j < th; j++) {
    const half = Math.max(1, Math.round((hw * (j + 1)) / th))
    for (let i = -half + 1; i <= half; i++) {
      const p = PATCHES[(((i + 20) >> 2) + (j >> 2) * 3 + seed) % PATCHES.length]
      a.set(cx + i, base - th + j, i === 0 || i === 1 ? C.grey4 : p)
    }
  }
  a.hline(cx - 2, base - (th >> 1), 2, C.grey9).hline(cx + 1, base - (th >> 1) + 1, 2, C.grey9)
  a.rect(cx, base - 3, 2, 3, C.grey0)
  a.set(cx - hw + 2, base - 2, tone[0])
}

function craterTents(look: Look): Art {
  const { a, w, x, g, h, cx, tall, flip, tone } = ground(look)
  if (tall) {
    const n = Math.max(2, Math.floor(h / 8))
    for (let k = 0; k < n; k++) {
      const y = g - k * 8
      const inset = k * 2
      a.rect(x + inset, y - 2, w - inset * 2, 2, RUBBLE[k % 2 ? 1 : 2]).hline(
        x + inset,
        y - 2,
        w - inset * 2,
        RUBBLE[0],
      )
      patchTent(a, x + inset + 5, y - 2, 4, 6, k + look.variant, tone)
      patchTent(a, x + w - inset - 6, y - 2, 4, 5, k + 2, tone)
    }
    return finish(a)
  }
  craterRim(a, x - 1, g, w + 2, Math.max(4, h - 3))
  patchTent(a, cx + (flip ? -1 : 1), g - 1, Math.max(4, (w >> 1) - 5), Math.max(6, h - 1), look.variant, tone)
  return finish(a)
}

function saggingDome(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const tw = 4
  const tx = flip ? x : x + w - tw
  const dw = w - tw - 2
  const dx = flip ? x + tw + 2 : x
  const dh = tall ? h - 2 : Math.max(5, h - 3)
  for (let i = 0; i < dw; i++) {
    const t = (i - (dw - 1) / 2) / ((dw - 1) / 2)
    const top = Math.round(dh * (1 - t * t) * 0.85 + 1 + ((i >> 2) % 2))
    a.vline(dx + i, g - top, top, PATCHES[((i >> 2) + look.variant) % PATCHES.length])
    if (((i >> 2) + 1) % 3 === 0) a.set(dx + i, g - top, C.grey9)
  }
  for (let j = 2; j < dh - 1; j += 3) {
    const mid = dx + (dw >> 1)
    if (a.get(mid - j + 2, g - j)) a.set(mid - j + 2, g - j, C.grey9)
    if (a.get(mid + j - 2, g - j)) a.set(mid + j - 2, g - j, C.grey9)
  }
  if (tall) lights(a, dx + 3, g - dh + 4, dw - 6, dh - 8, lit, C.grey2, 5, 6)
  a.rect(dx + (dw >> 1) - 1, g - 3, 2, 3, C.grey0)
  a.rect(tx, g - 7, tw, 7, C.grey6)
    .vline(tx + tw - 1, g - 7, 7, C.grey4)
    .hline(tx, g - 7, tw, tone[0])
  for (let i = 0; i < 3; i++) a.set(flip ? tx + tw + i : tx - 1 - i, g - 2 - (i % 2), C.grey3)
  for (let i = 0; i < 3; i++) a.set(flip ? tx + tw + i : tx - 1 - i, g - 4 + (i % 2), C.gold2)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  regolith_dynasty: (look) => pick(look, [ziggurat, sinterSpire])(look),
  dust_lung: (look) => pick(look, [sealedDome, lungCluster])(look),
  earthrise_resorts: (look) => pick(look, [horizonDome, terraceBubbles])(look),
  far_side: (look) => pick(look, [dishBunker, antennaBunker])(look),
  helium_rush: (look) => pick(look, [drillRig, canYard])(look),
  tranquil_order: (look) => pick(look, [lavaTube, tubeCloister])(look),
  airless_poor: (look) => pick(look, [craterTents, saggingDome])(look),
}
