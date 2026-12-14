import { drawDoorstep } from './district'
import { PAD, PAD_BOT } from '../building-sprites'
import { finishedSprite } from './finished-sprite'
import { getBuildingState } from '../../model/building-state'
import { normKind, resolveBuildingFootprint } from './footprints'
import type { BuildingLike, BuildingVisualDetail } from './types'
import { drawBuildingShadow } from './primitives'
import { drawConstructionSite } from './construction'
import { drawBuildingDamage, drawRuinedBuilding } from './ruins'

export function drawBuilding(
  ctx: CanvasRenderingContext2D,
  building: BuildingLike,
  ox: number,
  oy: number,
  tileSize: number,
  nightFactor = 0,
  detail: BuildingVisualDetail = 'standard',
) {
  const [fw, fh] = resolveBuildingFootprint(building)
  const px = (building.x - ox) * tileSize
  const py = (building.y - oy) * tileSize
  const w = fw * tileSize
  const h = fh * tileSize
  const structural = getBuildingState(building)
  const k = normKind(building.kind)

  // A finished sprite carries its own cast shadow (see getBuildingSprite); a site or a ruin gets the flat footprint one.
  if (!structural.isComplete || structural.isRuined) drawBuildingShadow(ctx, px, py, w, h, tileSize)

  if (structural.isRuined) {
    const rebuilding = structural.integrity > 0.08
    drawRuinedBuilding(
      ctx,
      building,
      rebuilding ? { ...structural, isRepairing: false } : structural,
      px,
      py,
      w,
      h,
      tileSize,
      rebuilding ? 'overview' : detail,
    )
    // Repair progress persists even between worker visits. Reuse the actual
    // construction stages so restored masonry rises out of the old footprint.
    if (rebuilding) {
      drawConstructionSite(
        ctx,
        building,
        { ...structural, constructionProgress: structural.integrity },
        px,
        py,
        w,
        h,
        tileSize,
        detail,
        nightFactor,
      )
    }
    return
  }

  if (!structural.isComplete) {
    drawConstructionSite(ctx, building, structural, px, py, w, h, tileSize, detail, nightFactor)
    return
  }

  // Every kind has a drawing; one the map does not know yet is drawn as a plain house (see getBuildingSprite).
  const sprite = finishedSprite(
    building,
    k,
    fw,
    fh,
    tileSize,
    nightFactor,
    structural.integrity < 0.45 ? 0 : 1,
  )
  if (sprite) ctx.drawImage(sprite, Math.round(px - PAD), Math.round(py + h + PAD_BOT - sprite.height))
  // The roof palette also selects a local entrance style. These share the
  // existing tinted sprite keys, so the atlas needs no extra variants.
  if (building.district && w >= (building.supper_closed ? 26 : 14))
    drawDoorstep(ctx, building.district, Math.round(px + 1), Math.round(py + h))
  const tint = building.roofTint
  if (sprite && tint && ['House', 'Hut', 'Manor', 'Longhouse', 'TownHouse'].includes(k) && w >= 12) {
    const x = Math.round(px + w / 2),
      y = Math.round(py + h - 1)
    ctx.save()
    if (tint === 'slate' || tint === 'plum') {
      ctx.fillStyle = tint === 'plum' ? '#bc946f' : '#b2b4af'
      ctx.fillRect(x - 4, y - 6, 2, 6)
      ctx.fillRect(x + 3, y - 6, 2, 6)
      ctx.fillRect(x - 5, y - 7, 11, 2)
    } else if (tint === 'moss' || tint === 'straw') {
      ctx.fillStyle = '#684427'
      ctx.fillRect(x - 4, y - 5, 1, 5)
      ctx.fillRect(x + 4, y - 5, 1, 5)
      ctx.fillStyle = tint === 'moss' ? '#63834b' : '#d7ae56'
      ctx.fillRect(x - 5, y - 6, 11, 2)
      ctx.fillRect(x - 3, y - 7, 7, 1)
    } else if (tint === 'tile' || tint === 'copper') {
      ctx.fillStyle = '#ac7550'
      ctx.fillRect(x - 4, y - 1, 9, 2)
      ctx.fillStyle = '#e2b47f'
      ctx.fillRect(x - 2, y - 2, 5, 1)
      ctx.fillRect(x - 2, y - 7, 5, 1)
      ctx.fillRect(x - 3, y - 6, 1, 2)
      ctx.fillRect(x + 3, y - 6, 1, 2)
    }
    ctx.restore()
  }
  if (building.supper_closed && w >= 10) {
    const x = Math.round(px + w / 2),
      y = Math.round(py + h)
    ctx.save()
    ctx.fillStyle = '#372825'
    ctx.fillRect(x - 5, y - 8, 10, 8)
    for (let i = 0; i < 3; i++) {
      ctx.fillStyle = i === 1 ? '#98613d' : '#b57a4e'
      ctx.fillRect(x - 4, y - 7 + i * 2, 8, 1)
    }
    ctx.fillStyle = '#ecbd63'
    ctx.fillRect(x - 1, y - 5, 2, 3)
    ctx.restore()
  }
  drawBuildingDamage(ctx, building, structural, px, py, w, h, tileSize, detail)
}
