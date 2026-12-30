// The sign of a disaster on its way, drawn on the ground it will strike: birds wheeling over earth about to
// shake, a red star growing over the place it falls to, rats and a sour haze where a sickness gathers. A ring
// closes in as the time runs out, so a player can see how long is left.

import type { OmenInfo } from '../../shared/types'
import { omenTimeLeft } from '../model/omens'

type Ctx = CanvasRenderingContext2D

const RING: Partial<Record<OmenInfo['kind'], string>> = {
  sickness: '170, 200, 70',
  earthquake: '214, 160, 92',
  meteor: '255, 92, 60',
}

export function drawOmen(
  ctx: Ctx,
  omen: OmenInfo,
  cx: number,
  cy: number,
  tile: number,
  tick: number,
  t: number,
) {
  const rgb = RING[omen.kind]
  if (!rgb) return
  const left = omenTimeLeft(omen, tick)
  const near = 1 - left
  const r = Math.max(1, omen.radius) * tile
  const px = Math.max(2, Math.round(tile * 0.25))
  ctx.save()

  // The ground that will be struck, and the ring closing on it.
  ctx.fillStyle = `rgba(${rgb}, ${(0.08 + near * 0.12).toFixed(3)})`
  ctx.beginPath()
  ctx.ellipse(cx, cy, r, r * 0.7, 0, 0, Math.PI * 2)
  ctx.fill()
  ctx.lineWidth = Math.max(2, tile * 0.2)
  ctx.strokeStyle = `rgba(${rgb}, ${(0.45 + 0.25 * Math.sin(t * 0.004)).toFixed(3)})`
  ctx.stroke()
  const closing = r * (1 + left * 1.2)
  ctx.lineWidth = Math.max(1, tile * 0.12)
  ctx.beginPath()
  ctx.ellipse(cx, cy, closing, closing * 0.7, 0, 0, Math.PI * 2)
  ctx.stroke()

  if (omen.kind === 'meteor') drawRedStar(ctx, cx, cy - r * 0.7 - tile * (3 + left * 9), tile, near, t)
  else if (omen.kind === 'earthquake') drawBirds(ctx, cx, cy, r, px, t)
  else drawRats(ctx, cx, cy, r, px, t)
  ctx.restore()
}

function drawRedStar(ctx: Ctx, x: number, y: number, tile: number, near: number, t: number) {
  const size = Math.max(3, Math.round(tile * (0.5 + near * 1.2)))
  const flicker = 0.75 + 0.25 * Math.sin(t * 0.011)
  ctx.fillStyle = `rgba(255, 80, 40, ${(0.25 * flicker).toFixed(3)})`
  ctx.fillRect(Math.round(x - size * 1.5), Math.round(y - size * 0.5), size * 3, size)
  ctx.fillRect(Math.round(x - size * 0.5), Math.round(y - size * 1.5), size, size * 3)
  ctx.fillStyle = `rgba(255, 110, 60, ${flicker.toFixed(3)})`
  ctx.fillRect(Math.round(x - size / 2), Math.round(y - size / 2), size, size)
  const core = Math.max(1, Math.round(size / 2))
  ctx.fillStyle = '#fff0c8'
  ctx.fillRect(Math.round(x - core / 2), Math.round(y - core / 2), core, core)
}

function drawBirds(ctx: Ctx, cx: number, cy: number, r: number, px: number, t: number) {
  ctx.fillStyle = 'rgba(34, 30, 38, 0.9)'
  for (let i = 0; i < 9; i++) {
    const a = t * 0.0011 + i * 0.7
    const d = r * (0.45 + ((i * 37) % 10) / 18)
    const x = Math.round(cx + Math.cos(a) * d)
    const y = Math.round(cy - r * 0.6 + Math.sin(a) * d * 0.45)
    const wing = Math.sin(t * 0.014 + i) > 0 ? -px : 0
    ctx.fillRect(x, y, px, px)
    ctx.fillRect(x - px, y + wing, px, px)
    ctx.fillRect(x + px, y + wing, px, px)
  }
}

function drawRats(ctx: Ctx, cx: number, cy: number, r: number, px: number, t: number) {
  for (let i = 0; i < 8; i++) {
    // Each runs out from the middle, over and over.
    const run = (t * 0.00022 + i * 0.37) % 1
    const a = i * 2.4
    const x = Math.round(cx + Math.cos(a) * r * run)
    const y = Math.round(cy + Math.sin(a) * r * 0.7 * run)
    const face = Math.cos(a) < 0 ? -1 : 1
    ctx.fillStyle = 'rgba(66, 54, 44, 0.95)'
    ctx.fillRect(x - px, y, px * 2, px)
    ctx.fillStyle = 'rgba(196, 140, 128, 0.95)'
    ctx.fillRect(face > 0 ? x - px * 2 : x + px, y, px, Math.max(1, px >> 1))
  }
}
