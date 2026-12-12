import type { BuildingState } from '../../model/building-state'
import type { BuildingLike, BuildingVisualDetail } from './types'
import { PAD, PAD_BOT } from '../building-sprites'
import { platformLift } from './work-platform'
import { normKind, resolveBuildingFootprint } from './footprints'
import { finishedSprite } from './finished-sprite'
import { C, hexOf } from '../pixel-art/palette.ts'

/** How far through the build the walls start to rise; the cleared plot and foundation come first. */
const RISE_FROM = 0.16
/** Pips in the progress marker over a site seen up close. */
export const PROGRESS_PIPS = 5

const FRAME = hexOf(C.gold2)
const SCAFFOLD = hexOf(C.gold4)
const EARTH = hexOf(C.tan1)
const FOOTING_EDGE = hexOf(C.gold0)
const FOOTING = hexOf(C.grey6)
const FOOTING_LIGHT = hexOf(C.grey8)
const TIMBER = hexOf(C.gold3)
const TIMBER_DARK = hexOf(C.gold1)
const STONE = hexOf(C.grey5)
const STONE_LIGHT = hexOf(C.grey7)
const PIP_ON = hexOf(C.gold5)
const PIP_OFF = hexOf(C.tan4)

export function drawConstructionSite(
  ctx: CanvasRenderingContext2D,
  building: BuildingLike,
  state: BuildingState,
  px: number,
  py: number,
  w: number,
  h: number,
  tileSize: number,
  detail: BuildingVisualDetail,
  nightFactor = 0,
) {
  const progress = Math.max(0, Math.min(1, state.constructionProgress))
  const x = Math.round(px)
  const y = Math.round(py)
  const width = Math.max(3, Math.round(w))
  const height = Math.max(3, Math.round(h))
  const groundY = y + height
  const foundationHeight = Math.max(2, Math.round(tileSize * 0.2))
  const foundationY = groundY - foundationHeight
  const foundationProgress = Math.min(1, Math.max(0.12, progress / 0.2))
  const foundationWidth = Math.max(2, Math.round(width * foundationProgress))
  const foundationX = x + Math.floor((width - foundationWidth) / 2)

  // Cleared earth and a foundation make even a zero-progress reservation
  // distinguishable from an operational building.
  ctx.fillStyle = EARTH
  ctx.fillRect(
    x,
    groundY - Math.max(2, Math.round(tileSize * 0.3)),
    width,
    Math.max(2, Math.round(tileSize * 0.3)),
  )
  ctx.fillStyle = FOOTING_EDGE
  ctx.fillRect(foundationX - 1, foundationY - 1, foundationWidth + 2, foundationHeight + 2)
  ctx.fillStyle = FOOTING
  ctx.fillRect(foundationX, foundationY, foundationWidth, foundationHeight)
  ctx.fillStyle = FOOTING_LIGHT
  ctx.fillRect(foundationX, foundationY, foundationWidth, 1)

  // Material stacks remain visible through the early build and disappear as
  // the shell consumes them.
  if (progress < 0.62) {
    const stackWidth = Math.max(2, Math.min(5, Math.round(tileSize * 0.26)))
    const stackX = x + 1
    const stackY = groundY - foundationHeight - 2
    ctx.fillStyle = TIMBER_DARK
    ctx.fillRect(stackX, stackY, stackWidth, 2)
    ctx.fillStyle = TIMBER
    ctx.fillRect(stackX, stackY - 1, stackWidth, 1)

    const stoneX = x + width - Math.max(3, Math.round(tileSize * 0.3))
    ctx.fillStyle = STONE
    ctx.fillRect(stoneX, groundY - foundationHeight - 2, 3, 2)
    ctx.fillStyle = STONE_LIGHT
    ctx.fillRect(stoneX + 1, groundY - foundationHeight - 3, 2, 1)
  }

  const rise = progress < RISE_FROM ? 0 : Math.min(1, (progress - RISE_FROM) / (1 - RISE_FROM))
  const kind = normKind(building.kind)
  const [fw, fh] = resolveBuildingFootprint(building)
  const sprite = finishedSprite(building, kind, fw, fh, tileSize, nightFactor, 1)
  if (sprite && rise > 0) drawRisingSprite(ctx, sprite, px, py, w, h, rise)
  const deck = groundY - platformLift(height, progress)
  drawScaffold(ctx, x, width, deck, groundY, detail)
  if (detail === 'detail') drawProgressPips(ctx, px, w, Math.min(y, deck - 15), tileSize, progress)
}

function drawRisingSprite(
  ctx: CanvasRenderingContext2D,
  sprite: HTMLCanvasElement,
  px: number,
  py: number,
  w: number,
  h: number,
  rise: number,
): void {
  const dx = Math.round(px - PAD)
  const dy = Math.round(py + h + PAD_BOT - sprite.height)
  const groundRow = sprite.height - PAD_BOT
  const contentTop = Math.min(groundRow - 1, spriteContentTop(sprite))
  const builtRows = rise <= 0 ? 0 : Math.max(1, Math.round((groundRow - contentTop) * rise))
  const builtTopRow = groundRow - builtRows

  // What stands so far, with the shadow it casts below the ground line.
  const below = sprite.height - builtTopRow
  ctx.drawImage(sprite, 0, builtTopRow, sprite.width, below, dx, dy + builtTopRow, sprite.width, below)
  // The course being laid: a timber beam along the top of the walls.
  if (rise < 1) {
    ctx.fillStyle = FRAME
    ctx.fillRect(Math.round(px), dy + builtTopRow, Math.max(1, Math.round(w)), 1)
  }
}

/** Timber uprights, braced bays, a ladder, and a rail behind the working deck. */
function drawScaffold(
  ctx: CanvasRenderingContext2D,
  x: number,
  width: number,
  deck: number,
  ground: number,
  detail: BuildingVisualDetail,
) {
  const left = x - 1,
    right = x + width
  const rail = deck - 5
  const rect = (color: string, px: number, py: number, w: number, h: number) => {
    ctx.fillStyle = color
    ctx.fillRect(px, py, w, h)
  }
  for (const post of [left, right - 1]) {
    rect(FOOTING_EDGE, post, rail - 1, 2, ground - rail + 1)
    rect(TIMBER, post, rail - 1, 1, ground - rail)
    rect(STONE_LIGHT, post, rail, 1, 1)
  }
  if (detail !== 'overview') {
    for (let i = 0; i < ground - deck - 1; i++) {
      rect(TIMBER_DARK, left + 1 + i, ground - i - 1, 2, 1)
      rect(TIMBER, right - 2 - i, ground - i - 1, 1, 1)
    }
    if (width >= 12) {
      for (const post of [right - 6, right - 3]) rect(FOOTING_EDGE, post, deck, 1, ground - deck)
      for (let y = ground - 2; y > deck; y -= 3) rect(SCAFFOLD, right - 5, y, 2, 1)
    }
  }
  rect(TIMBER_DARK, left, rail, width + 2, 2)
  rect(TIMBER, left, rail, width + 2, 1)
  rect(FOOTING_EDGE, left - 1, deck, width + 4, 2)
  rect(SCAFFOLD, left - 1, deck, width + 4, 1)
  for (let i = left + 4; i < right; i += 6) rect(FRAME, i, deck, 1, 1)
}

/** How many of `PROGRESS_PIPS` are lit at `progress`: one per fifth of the work done. */
export function litPips(progress: number): number {
  if (!Number.isFinite(progress)) return 0
  return Math.floor(Math.max(0, Math.min(1, progress)) * PROGRESS_PIPS)
}

/** A short row of square pips centred over the site, apart from each other, lit for each fifth of the work done. */
function drawProgressPips(
  ctx: CanvasRenderingContext2D,
  px: number,
  w: number,
  top: number,
  tileSize: number,
  progress: number,
) {
  const size = Math.max(2, Math.round(tileSize * 0.12))
  const gap = size + 1
  const total = PROGRESS_PIPS * size + (PROGRESS_PIPS - 1) * gap
  const x0 = Math.round(px + (w - total) / 2)
  const y = Math.round(top - size - 3)
  const lit = litPips(progress)
  for (let i = 0; i < PROGRESS_PIPS; i++) {
    const pipX = x0 + i * (size + gap)
    // An ink edge keeps each pip readable on light ground without joining them into a bar.
    ctx.fillStyle = FOOTING_EDGE
    ctx.fillRect(pipX - 1, y - 1, size + 2, size + 2)
    ctx.fillStyle = i < lit ? PIP_ON : PIP_OFF
    ctx.fillRect(pipX, y, size, size)
  }
}

const contentTops = new WeakMap<HTMLCanvasElement, number>()

let scratch: CanvasRenderingContext2D | null = null

/** A sprite's pixels, read through the scratch canvas (the sprite canvases themselves are never read back). */
function spritePixels(sprite: HTMLCanvasElement): Uint8ClampedArray | null {
  if (!scratch) {
    const canvas = document.createElement('canvas')
    scratch = canvas.getContext('2d', { willReadFrequently: true })
  }
  if (!scratch) return null
  const { width, height } = sprite
  if (scratch.canvas.width < width || scratch.canvas.height < height) {
    scratch.canvas.width = Math.max(scratch.canvas.width, width)
    scratch.canvas.height = Math.max(scratch.canvas.height, height)
  }
  scratch.clearRect(0, 0, width, height)
  scratch.drawImage(sprite, 0, 0)
  return scratch.getImageData(0, 0, width, height).data
}

/**
 * The first row of a sprite with any opaque pixel, so a site rises through the building, not the
 * padding above it. Read once per sprite through a scratch canvas kept for pixel reads, so the sprite
 * canvases themselves are never read back.
 */
function spriteContentTop(sprite: HTMLCanvasElement): number {
  const known = contentTops.get(sprite)
  if (known !== undefined) return known
  let top = 0
  try {
    const data = spritePixels(sprite)
    if (data) {
      const { width, height } = sprite
      top = height
      for (let row = 0; row < height && top === height; row++) {
        for (let col = 0; col < width; col++) {
          if (data[(row * width + col) * 4 + 3] > 24) {
            top = row
            break
          }
        }
      }
      if (top === height) top = 0
    }
  } catch {
    top = 0
  }
  contentTops.set(sprite, top)
  return top
}
