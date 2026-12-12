import { eventSound } from './event-sounds'
import type { OrganismState, WorldState } from '../../shared/types'
import { TILE } from '../model/palette'
import { TILE_ID, isWaterTile, BIOME_ID } from '../model/terrain-ids'
import { emoteFor } from '../render/activity-emotes'
import type { Mixer } from './mixer'
import { position, type Camera } from './position'
import { detail, type Detail } from './details'

type Local = ReturnType<typeof position>
type Candidate = { key: Detail; local: Local; score: number; wait: number }
type Person = { voice?: Detail; home: boolean; discoveries: number; chopping: boolean; joy: boolean }
type Beast = { x: number; y: number; hungry: boolean; hunting: boolean }
type Structure = { stage: number; damage: number; ruin: boolean; occupants: number; repair: boolean }
function voice(p: OrganismState): Detail | undefined {
  const text = p.thought ?? ''
  if (/sleep|snor|napping/i.test(text)) return 'sleep'
  if (/argu|quarrel|shout/i.test(text)) return 'argue'
  if (/laugh|giggl/i.test(text)) return 'laugh'
  if (/crying|sobbing/i.test(text)) return 'cry'
  if (/cheer/i.test(text)) return 'cheer'
  if (/invent/i.test(text)) return 'invent'
  switch (emoteFor(p)) {
    case 'fear':
      return 'panic'
    case 'fight':
      return 'argue'
    case 'sick':
      return 'cough'
    case 'grief':
      return 'cry'
    case 'party':
      return 'cheer'
    case 'idea':
      return 'idea'
    case 'teach':
      return 'teach'
    case 'pray':
      return 'pray'
    case 'love':
      return 'love'
    case 'trade':
      return 'trade'
  }
  if ((p.joy_ticks ?? 0) > 0) return 'laugh'
}

// Keep scalar snapshots because incoming deltas mutate objects in place.
// Only the strongest transient and background detail compete with footsteps per sample.
export class WorldDetails {
  private people = new Map<string, Person>()
  private animals = new Map<number, Beast>()
  private buildings = new Map<number, Structure>()
  private vehicles = new Map<number, string>()
  private actors = new Map<string, Local>()
  private window?: { x: number; y: number }
  private fires = new Set<string>()
  private cooldown = new Map<Detail, number>()
  private nextBed = 0
  private now = 0
  private transient?: Candidate
  private bed?: Candidate
  private offer(key: Detail, local: Local, priority = 1, wait = 1.5, ambient = false) {
    if (local.volume < 0.095 || this.now < (this.cooldown.get(key) ?? 0)) return
    const slot = ambient ? 'bed' : 'transient'
    const score = priority * local.volume
    if (score > (this[slot]?.score ?? 0)) this[slot] = { key, local, score, wait }
  }
  person(p: OrganismState, l: Local) {
    this.actors.set(p.id, l)
    if (p.name) this.actors.set(p.name, l)
    const prev = this.people.get(p.id)
    const current = {
      voice: voice(p),
      home: p.home_x >= 0 && p.x === p.home_x && p.y === p.home_y,
      discoveries: p.discoveries?.length ?? 0,
      chopping: p.thought === 'chopping wood',
      joy: (p.joy_ticks ?? 0) > 0,
    }
    this.people.set(p.id, current)
    if (current.voice) this.offer(current.voice, l, 1, 4, prev?.voice === current.voice || !prev)
    if (!prev) return
    if (current.home !== prev.home) this.offer('door', l, 1.3, 0.55)
    if (current.discoveries > prev.discoveries) this.offer('invent', l, 2)
    if (current.chopping && !prev.chopping) this.offer('tree', l, 1.7, 2)
    if (current.joy && !prev.joy) this.offer('laugh', l, 1.2, 3)
  }
  begin(now: number) {
    this.now = now
    this.actors.clear()
    this.bed = undefined
    this.transient = undefined
  }
  update(m: Mixer, w: WorldState, c: Camera, last: number, ids: ReadonlyMap<string, unknown>) {
    for (const id of this.people.keys()) if (!ids.has(id)) this.people.delete(id)
    const ox = w.grid.origin_x ?? 0,
      oy = w.grid.origin_y ?? 0
    const local = (x: number, y: number) => position(c, x - ox + 0.5, y - oy + 0.5)
    const centre = { volume: 0.58, pan: 0 }
    const animals = new Map<number, Beast>()
    for (const a of w.viewport_animals?.length ? w.viewport_animals : (w.animals ?? [])) {
      if (a.away || a.sleeping) continue
      const l = local(a.x, a.y)
      if (l.volume < 0.1) continue
      const prev = this.animals.get(a.id)
      animals.set(a.id, { x: a.x, y: a.y, hungry: !!a.hungry, hunting: !!a.hunting })
      if (!prev) continue
      const moved = a.x !== prev.x || a.y !== prev.y
      if (prev.hungry && !a.hungry) this.offer('feed', l, 1.3)
      if (a.hunting) this.offer(!moved ? 'clash' : 'hunt', l, 1.25, 1.4, prev.hunting)
      else if (moved)
        this.offer(
          /bird|owl|eagle|bee|dragon/.test(a.kind)
            ? 'wings'
            : /fish|whale|duck/.test(a.kind)
              ? 'swim'
              : 'paws',
          l,
          0.8,
          0.65,
          true,
        )
    }
    this.animals = animals
    const buildings = new Map<number, Structure>()
    for (const b of w.buildings ?? []) {
      const l = local(b.x, b.y)
      if (l.volume < 0.1 || b.decorative) continue
      const prev = this.buildings.get(b.id)
      const stage = Math.floor((b.construction_progress ?? b.condition ?? 1) * 4)
      const current = {
        stage,
        damage: b.damage ?? 0,
        ruin: !!b.ruined,
        occupants: b.occupants?.length ?? 0,
        repair: !!b.repairing,
      }
      buildings.set(b.id, current)
      if (prev) {
        if (current.ruin && !prev.ruin) this.offer('collapse', l, 5, 0.7)
        else if (current.damage > prev.damage) this.offer('debris', l, 2, 0.62)
        else if (stage > prev.stage) this.offer(stage >= 4 ? 'finish' : 'build', l, 1.6, 0.65)
        if (current.occupants !== prev.occupants) this.offer('door', l, 1.1, 0.6)
        if (current.repair && !prev.repair) this.offer('repair', l)
      }
      if (current.ruin || stage < 4 || !w.is_day) continue
      if (/market|bazaar/i.test(b.kind)) this.offer('market', l, 0.79, 4, true)
      if (/workshop|smith|forge|factory/i.test(b.kind)) this.offer('workshop', l, 0.8, 2.8, true)
    }
    this.buildings = buildings
    const vehicles = new Map<number, string>()
    for (const v of w.vehicles ?? []) {
      const l = local(v.x, v.y)
      if (l.volume < 0.1 || v.building) continue
      const at = v.x + ',' + v.y
      const prev = this.vehicles.get(v.id)
      vehicles.set(v.id, at)
      if (v.sailing || (prev && prev !== at))
        this.offer(v.kind === 'train' ? 'train' : v.kind === 'cart' ? 'cart' : 'boat', l, 1.35, 1, true)
    }
    this.vehicles = vehicles
    for (const f of w.festivals ?? [])
      if (f.x != null && f.y != null && (f.ends == null || f.ends >= w.tick))
        this.offer('festival', local(f.x, f.y), 1.5, 3, true)
    if (last >= 0) {
      for (const e of w.events ?? []) {
        if (e.tick <= last || e.tick > w.tick) continue
        const cue = eventSound(e.type, e.detail)
        if (!cue) continue
        const source = this.actors.get(e.actor) ?? (cue.global ? centre : undefined)
        if (source) this.offer(cue.key, source, 1.4, 3)
      }
      for (const h of w.headlines ?? [])
        if (h.tick > last && /revolt|revolution|overthro|cast down/i.test(h.text))
          this.offer('revolt', centre, 3, 5)
    }
    const fires = new Set<string>()
    const cx = Math.floor(c.x / TILE),
      cy = Math.floor(c.y / TILE)
    const tiles = w.grid.tiles
    for (let y = cy - 7; y <= cy + 7; y++)
      for (let x = cx - 7; x <= cx + 7; x++) {
        const tile = tiles[y]?.[x]
        if (tile == null) continue
        const l = position(c, x + 0.5, y + 0.5)
        if (tile === TILE_ID.FIRE || (w.grid.fire_intensity?.[y]?.[x] ?? 0) > 0) {
          const id = x + ox + ',' + (y + oy)
          fires.add(id)
          if (
            this.window &&
            Math.abs(x + ox - this.window.x) <= 7 &&
            Math.abs(y + oy - this.window.y) <= 7 &&
            !this.fires.has(id)
          )
            this.offer('spread', l, 1.6, 1)
        }
        const biome = w.grid.biomes?.[y]?.[x]
        if (
          (biome === BIOME_ID.FOREST || biome === BIOME_ID.JUNGLE || biome === BIOME_ID.TAIGA) &&
          !isWaterTile(tile)
        )
          this.offer('leaves', l, 0.51, 3.2, true)
        if (isWaterTile(tile)) {
          // Narrow water with opposite banks and a channel along the other axis.
          const wet = (dx: number, dy: number) => isWaterTile(tiles[y + dy]?.[x + dx])
          if (
            (wet(0, -1) && wet(0, 1) && !wet(-2, 0) && !wet(2, 0)) ||
            (wet(-1, 0) && wet(1, 0) && !wet(0, -2) && !wet(0, 2))
          )
            this.offer('river', l, 0.6, 1.9, true)
        }
      }
    this.window = { x: cx + ox, y: cy + oy }
    this.fires = fires
    const pick = this.transient ?? (this.now >= this.nextBed ? this.bed : undefined)
    if (!pick) return
    if (!this.transient) this.nextBed = this.now + 0.8
    this.cooldown.set(pick.key, this.now + pick.wait)
    detail(m, pick.key, pick.local)
  }
}
