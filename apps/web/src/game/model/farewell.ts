// Notices when someone the player cares about dies. Frames only list the living, so a death shows up as
// a person who is no longer there: the watch keeps the last snapshot of each person the player follows,
// has selected or has starred, and names the ones who went missing.

import type { LifeEvent, OrganismState, OrgDetail, OrgLife, WorldState } from '../../shared/types'

/** Why the player cares, most first. */
export type Bond = 'followed' | 'selected' | 'starred'
const RANK: Record<Bond, number> = { followed: 0, selected: 1, starred: 2 }

/** Cards kept at once: the one on screen and the ones waiting behind it. */
const MAX_QUEUED = 3

export interface Picks {
  followed: string | null
  selected: string | null
  starred: readonly string[]
}

interface Missing {
  id: string
  bond: Bond
  person: OrganismState
}

export interface Farewell extends Missing {
  events: LifeEvent[]
  /** Read when they died: the simulation clears old life logs, so a later look could find an empty one. */
  life: OrgLife | null
  at: number
}

/**
 * The people alive in this frame. Between complete frames `organisms` still holds whoever died since the
 * last one, while `viewport_organisms` is what the frame itself carried.
 */
export function livingPeople(world: WorldState): OrganismState[] {
  return (world.viewport_organisms ?? world.organisms).filter((o) => o.alive)
}

export class FarewellWatch {
  private cared = new Map<string, Missing>()
  private world: WorldState | null = null
  private key = ''
  private living = new Map<string, OrganismState>()

  /**
   * Looks at the world and at whom the player cares about now. `restarted` means this is another world
   * than the last look's (a reset, a load, another seed): nobody in it is missed. A missing person is
   * reported on every look until settled, under the bond they had when last seen alive.
   */
  look(world: WorldState, key: string, picks: Picks): { restarted: boolean; missing: Missing[] } {
    let restarted = false
    if (world !== this.world) {
      const living = new Map(livingPeople(world).map((o) => [o.id, o]))
      restarted = this.world !== null && this.isAnother(world, key, living)
      if (restarted) this.cared.clear()
      this.world = world
      this.key = key
      this.living = living
    }
    const wanted = new Map<string, Bond>()
    for (const id of picks.starred) wanted.set(id, 'starred')
    if (picks.selected) wanted.set(picks.selected, 'selected')
    if (picks.followed) wanted.set(picks.followed, 'followed')
    for (const id of this.cared.keys()) {
      if (this.living.has(id) && !wanted.has(id)) this.cared.delete(id)
    }
    for (const [id, bond] of wanted) {
      const person = this.living.get(id)
      if (person) this.cared.set(id, { id, bond, person })
    }
    return { restarted, missing: [...this.cared.values()].filter((m) => !this.living.has(m.id)) }
  }

  isAlive(id: string): boolean {
    return this.living.has(id)
  }

  person(id: string): OrganismState | undefined {
    return this.living.get(id)
  }

  settle(id: string): void {
    this.cared.delete(id)
  }

  forget(): void {
    this.cared.clear()
    this.living.clear()
    this.world = null
  }

  /** Ids are unique to one world, so two looks that share nobody are at two worlds. */
  private isAnother(world: WorldState, key: string, living: ReadonlyMap<string, OrganismState>): boolean {
    if (key !== this.key || (this.world !== null && world.tick < this.world.tick)) return true
    if (living.size === 0 || this.living.size === 0) return false
    for (const id of this.living.keys()) if (living.has(id)) return false
    return true
  }
}

/** Adds a farewell, closest bond first. A racing world keeps only one, so deaths cannot pile up. */
export function joinQueue(queue: readonly Farewell[], next: Farewell, racing: boolean): Farewell[] {
  return [...queue.filter((f) => f.id !== next.id), next]
    .sort((a, b) => RANK[a.bond] - RANK[b.bond])
    .slice(0, racing ? 1 : MAX_QUEUED)
}

/** The last snapshot, brought up to date with what the simulation still knows about them. */
export function rememberedPerson(person: OrganismState, detail: OrgDetail | null): OrganismState {
  const known = Object.fromEntries(
    Object.entries(detail ?? {}).filter(([, value]) => value !== null && value !== undefined),
  )
  return { ...person, ...known, alive: false }
}

export interface Heir {
  kind: 'child' | 'partner'
  person: OrganismState
}

/** Who to follow next: the eldest living child, as the family home passes on, else the partner. */
export function heirOf(dead: OrganismState, living: readonly OrganismState[]): Heir | null {
  let child: OrganismState | null = null
  for (const o of living) {
    if (o.parent_id !== dead.id && o.father_id !== dead.id) continue
    if (!child || o.age > child.age) child = o
  }
  if (child) return { kind: 'child', person: child }
  const partner = dead.partner_id ? living.find((o) => o.id === dead.partner_id) : undefined
  return partner ? { kind: 'partner', person: partner } : null
}
