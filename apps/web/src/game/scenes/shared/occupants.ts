import { t } from '../../../i18n'
import type { OrganismState, WorldState } from '../../../shared/types'
import { hasRuinedBuildingAtWorldTile } from '../../model/building-state'
import type { OccupantRole, SceneOccupant } from '../core/types'

const INSIDE_RADIUS = 1
const STRUCTURE_MIN = 0.35

function structureAt(world: WorldState, x: number, y: number): number {
  const ix = Math.floor(x - (world.grid.origin_x ?? 0))
  const iy = Math.floor(y - (world.grid.origin_y ?? 0))
  const row = world.grid?.structure?.[iy]
  if (!row) return 0
  const v = row[ix]
  return typeof v === 'number' ? v : 0
}

function hasStandingHome(world: WorldState, x: number, y: number): boolean {
  return !hasRuinedBuildingAtWorldTile(world.buildings, x, y)
}

function isInsideHome(org: OrganismState, world: WorldState): boolean {
  const dx = Math.floor(org.x) - Math.floor(org.home_x)
  const dy = Math.floor(org.y) - Math.floor(org.home_y)
  if (Math.abs(dx) > INSIDE_RADIUS || Math.abs(dy) > INSIDE_RADIUS) return false
  if (!hasStandingHome(world, org.home_x, org.home_y)) return false
  return structureAt(world, org.home_x, org.home_y) >= STRUCTURE_MIN
}

export function hasBuiltHome(
  org: OrganismState | undefined | null,
  world: WorldState | undefined | null,
): boolean {
  if (!org || !world) return false
  if (!hasStandingHome(world, org.home_x, org.home_y)) return false
  return structureAt(world, org.home_x, org.home_y) >= STRUCTURE_MIN
}

function roleFor(host: OrganismState, other: OrganismState): OccupantRole {
  if (other.id === host.id) return 'host'
  if (host.partner_id && host.partner_id === other.id) return 'partner'
  if (other.parent_id === host.id || other.father_id === host.id) return 'child'
  if (other.lineage_id === host.lineage_id) return 'kin'
  return 'guest'
}

function sharesHome(a: OrganismState, b: OrganismState): boolean {
  return Math.floor(a.home_x) === Math.floor(b.home_x) && Math.floor(a.home_y) === Math.floor(b.home_y)
}

export interface HouseholdResolved {
  inside: SceneOccupant[]
  away: SceneOccupant[]
}

export function householdAround(world: WorldState, host: OrganismState): HouseholdResolved {
  const inside: SceneOccupant[] = []
  const away: SceneOccupant[] = []

  const hostInside = isInsideHome(host, world)
  const hostEntry: SceneOccupant = {
    org: host,
    role: 'host',
    activity: host.thought || (hostInside ? t('panels.scene.activity.atHome') : t('panels.scene.out')),
  }
  if (hostInside) inside.push(hostEntry)
  else away.push(hostEntry)

  for (const o of world.organisms) {
    if (!o.alive || o.id === host.id) continue
    const role = roleFor(host, o)
    // Neighbours and people walking past are not of this house, however near they are.
    const household = role === 'partner' || role === 'child' || sharesHome(host, o)
    const visiting =
      Math.floor(o.x) === Math.floor(host.home_x) && Math.floor(o.y) === Math.floor(host.home_y)
    if (!household && !visiting) continue
    const entry: SceneOccupant = { org: o, role, activity: o.thought || t('panels.scene.activity.idling') }
    if (isInsideHome({ ...o, home_x: host.home_x, home_y: host.home_y } as OrganismState, world)) {
      inside.push(entry)
    } else {
      away.push(entry)
    }
  }
  return { inside, away }
}
