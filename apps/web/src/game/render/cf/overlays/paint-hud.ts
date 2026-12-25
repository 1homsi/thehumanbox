import { anchor, unanchor } from '../../voxel/anchors'
import { TILE } from '../../../model/palette'
import { prayerTimeLeft } from '../../../model/prayers'
import { drawPrayerBubble, mergedPrayerBubbles, prayerBubbleScale } from '../../prayer-bubbles'
import { drawPrayerFeedback, updatePrayerFeedback } from '../../prayer-feedback'
import type { LabelPresence } from '../../label-presence'
import { drawSettlementLabels, titleFont, type LabelKind, type PlacedLabel } from '../../settlement-labels'
import { drawBlessings, drawFireworks, updateWorldMoments } from '../../world-moments'
import type { CfFrame } from './frame'
import { painterView } from './frame'
import {
  collectSettlementLabels,
  fadeSettlementLabels,
  heldSettlementSlots,
  placeLabels,
} from './settlement-label-list'

type Ctx = CanvasRenderingContext2D

/** Settlement names, world moments, prayer bubbles and effects, and the tile grid (the old `draw_hud`). */
export function paintHud(
  ctx: Ctx,
  f: CfFrame,
  opts: { grid: boolean; fade?: LabelPresence<PlacedLabel> },
): { labels: PlacedLabel[] } {
  const { world, viewFlags, zoom, ox, oy, t, bounds } = f
  let placed: PlacedLabel[] = []
  if (!viewFlags.hideUI) {
    const measure = (text: string, kind: LabelKind) => {
      ctx.font = titleFont(kind, 1)
      return ctx.measureText(text).width
    }
    const labels = collectSettlementLabels(world, bounds, zoom)
    const fade = opts.fade
    // Placement reads who was showing last paint, so it runs before this paint's fades are set.
    const held = fade ? heldSettlementSlots(fade, labels) : undefined
    placed = placeLabels(labels, zoom, measure, f.W, f.H, held)
    if (fade) placed = fadeSettlementLabels(fade, t, labels, placed)
  } else opts.fade?.clear()
  if (placed.length > 0) drawSettlementLabels(ctx, placed)

  updateWorldMoments(world, t)
  const toPx = (x: number, y: number): [number, number] => {
    anchor(ctx, (x - ox) * TILE + TILE / 2, (y - oy) * TILE)
    return [(x - ox) * TILE + TILE / 2, (y - oy) * TILE]
  }
  drawBlessings(ctx, world, toPx, t)
  drawFireworks(ctx, toPx, t)

  updatePrayerFeedback(world.prayers, world.faith, t)
  if (!viewFlags.hideUI) {
    drawPrayerFeedback(ctx, toPx, Math.max(1, 1.6 / Math.max(0.05, zoom)), t)
  }
  if (world.prayers && world.prayers.length > 0 && !viewFlags.hideUI) {
    const bubbleScale = prayerBubbleScale(zoom)
    const merged = mergedPrayerBubbles(
      world.prayers,
      (prayer) => prayerTimeLeft(prayer, world.tick),
      { x: ox, y: oy },
      TILE,
      zoom,
    )
    // A bubble is drawn only where the camera sees it (the merge above is over every prayer, so
    // which bubbles merge does not depend on the view).
    const view = painterView(f, TILE * 6)
    for (const { x, y, prayer, left, count } of merged) {
      if (x < view.x0 || x > view.x1 || y < view.y0 || y > view.y1) continue
      anchor(ctx, Math.round(x), Math.round(y))
      ctx.save()
      ctx.translate(Math.round(x), Math.round(y - 8))
      ctx.scale(bubbleScale, bubbleScale)
      drawPrayerBubble(ctx, 0, 0, prayer.kind, left, t, prayer.x + prayer.y, count)
      ctx.restore()
    }
  }

  unanchor(ctx)
  if (opts.grid) {
    // Only the lines in view: the canvas painter stroked every line of the world and let the clip drop most.
    ctx.fillStyle = 'rgba(255,255,255,0.06)'
    const { c0, c1, r0, r1 } = bounds
    for (let x = c0; x <= c1; x++) ctx.fillRect(x * TILE - 0.25, r0 * TILE, 0.5, (r1 - r0) * TILE)
    for (let y = r0; y <= r1; y++) ctx.fillRect(c0 * TILE, y * TILE - 0.25, (c1 - c0) * TILE, 0.5)
  }
  return { labels: placed }
}
