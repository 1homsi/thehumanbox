import type { Building, WorldState } from '../../../shared/types'
export type District = 'garden' | 'patched'
export function districtLook(people: WorldState['organisms']) {
  const blocks = new Map<string, number[]>()
  const key = (id: string, x: number, y: number) => id + '@' + Math.floor(x / 12) + ',' + Math.floor(y / 12)
  for (const o of people ?? []) {
    if (!o.alive || o.wealth == null || !Number.isFinite(o.home_x) || !Number.isFinite(o.home_y)) continue
    const k = key(o.lineage_id, o.home_x, o.home_y)
    const row = blocks.get(k) ?? []
    row.push(o.wealth)
    blocks.set(k, row)
  }
  const looks = new Map<string, District>()
  for (const [k, coins] of blocks) {
    if (coins.length < 3) continue
    coins.sort((a, b) => a - b)
    const median = coins[Math.floor((coins.length - 1) / 2)]
    if (median <= 1) looks.set(k, 'patched')
    else if (median >= 12) looks.set(k, 'garden')
  }
  return (id: string, x: number, y: number) => looks.get(key(id, x, y))
}

export function storefrontLook(b: Building, at?: ReturnType<typeof districtLook>) {
  if (b.decorative || b.ruined || (b.condition ?? b.construction_progress ?? 1) < 1) return
  if (b.supper_closed) return 'patched'
  if (b.function !== 'Commerce' && !['cafe', 'restaurant', 'market', 'market_stall'].includes(b.kind)) return
  return at?.(b.owner_lineage ?? b.lineage_id ?? '', b.x, b.y)
}

export function drawDoorstep(ctx: CanvasRenderingContext2D, look: District, x: number, y: number) {
  ctx.save()
  if (look === 'garden') {
    ctx.fillStyle = '#5a3729'
    ctx.fillRect(x, y - 3, 7, 3)
    ctx.fillStyle = '#bc7047'
    ctx.fillRect(x, y - 3, 7, 1)
    ctx.fillStyle = '#517544'
    ctx.fillRect(x + 1, y - 5, 5, 2)
    ctx.fillStyle = '#ffe093'
    ctx.fillRect(x + 1, y - 6, 2, 2)
    ctx.fillStyle = '#ee9483'
    ctx.fillRect(x + 4, y - 5, 2, 2)
  } else {
    ctx.fillStyle = '#573a30'
    ctx.fillRect(x, y - 5, 6, 5)
    ctx.fillStyle = '#99704d'
    ctx.fillRect(x, y - 4, 6, 1)
    ctx.fillRect(x + 1, y - 2, 6, 1)
    ctx.fillStyle = '#d1aa73'
    ctx.fillRect(x + 1, y - 4, 1, 1)
    ctx.fillRect(x + 5, y - 2, 1, 1)
  }
  ctx.restore()
}
