import { anchor, unanchor } from '../../voxel/anchors'
import { emblem } from '../../../model/heraldry'
import type { WorldState } from '../../../../shared/types'
import { lineageColor } from '../../../../shared/constants'
import { TILE } from '../../../model/palette'
import { nationColour } from '../../../model/nations'

type Ctx = CanvasRenderingContext2D

const POLE = '#3b2a1a'
const CROWN = '#f2d36b'

export interface TownBanner {
  x: number
  y: number
  colour: string
  capital: boolean
  identity: string
  dedication?: string
}

export function townBanners(
  world: Pick<WorldState, 'towns' | 'nations'>,
  ox: number,
  oy: number,
  bounds: { c0: number; c1: number; r0: number; r1: number },
): TownBanner[] {
  const towns = world.towns ?? []
  if (towns.length === 0) return []
  const nationOf = new Map<string, NonNullable<WorldState['nations']>[number]>()
  for (const n of world.nations ?? []) for (const m of n.members) nationOf.set(m, n)
  const out: TownBanner[] = []
  for (const town of towns) {
    if (!town.planned) continue
    const col = town.center[0] - ox + 2
    const row = town.center[1] - oy - 2
    if (col < bounds.c0 - 1 || col > bounds.c1 + 1 || row < bounds.r0 - 1 || row > bounds.r1 + 2) continue
    const nation = nationOf.get(town.lineage_id)
    out.push({
      x: col,
      y: row,
      colour: nation ? nationColour(nation.colour) : lineageColor(town.lineage_id),
      identity: nation ? 'nation-' + nation.id : town.lineage_id,
      dedication: nation?.capital === town.id ? nation.sovereign?.predecessors?.[0]?.name : undefined,
      capital: nation?.capital === town.id,
    })
  }
  return out
}

export function paintTownBanners(
  ctx: Ctx,
  f: { world: WorldState; ox: number; oy: number; bounds: TownBounds },
): void {
  const u = Math.max(1, Math.round(TILE / 8))
  for (const b of townBanners(f.world, f.ox, f.oy, f.bounds)) {
    const px = Math.round(b.x * TILE + TILE / 2)
    const base = Math.round((b.y + 1) * TILE)
    const top = base - u * 14
    anchor(ctx, px, base)
    ctx.fillStyle = POLE
    ctx.fillRect(px, top, u, u * 14)
    if (b.dedication) {
      // The capital keeps a memorial bust of its last ruler beside the standard.
      ctx.fillStyle = '#443a38'
      ctx.fillRect(px - 12, base - 3, 9, 3)
      ctx.fillStyle = '#958573'
      ctx.fillRect(px - 11, base - 8, 7, 5)
      ctx.fillStyle = '#c0ad8d'
      ctx.fillRect(px - 10, base - 10, 5, 3)
      ctx.fillStyle = '#eed9ac'
      ctx.fillRect(px - 9, base - 13, 3, 4)
      ctx.fillStyle = CROWN
      ctx.fillRect(px - 9, base - 6, 3, 1)
    }
    ctx.fillStyle = b.colour
    ctx.fillRect(px + u, top + u, u * 9, u * 7)
    ctx.fillStyle = POLE
    ctx.fillRect(px + u, top + u * 8, u * 9, u)
    ctx.fillStyle = b.capital ? CROWN : '#fff2cc'
    for (const [x, y] of emblem(b.identity)) ctx.fillRect(px + (x + 3) * u, top + (y + 2) * u, u, u)
    if (b.capital) {
      ctx.fillStyle = CROWN
      ctx.fillRect(px, top - u * 2, u, u)
      ctx.fillRect(px - u, top - u, u * 3, u)
    }
  }
  unanchor(ctx)
}

type TownBounds = { c0: number; c1: number; r0: number; r1: number }
