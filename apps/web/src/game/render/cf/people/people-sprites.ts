import { SPRITE_HIDDEN, type SpriteLayer } from 'xipjs'
import {
  isFloatingKind,
  type OrganismState,
  type Building,
  type VehicleInfo,
  type WorldState,
} from '../../../../shared/types'
import type { ViewFlags } from '../../../../state/store'
import { lineageColor } from '../../../../shared/constants'
import { THOUGHT_COLORS, TILE } from '../../../model/palette'
import { isChief } from '../../../model/leadership'
import { orgVariant } from '../../../model/org-variant'
import { orgAnimPhase, pickToolEmoji } from '../../draw-helpers'
import {
  HUMAN_ATLAS_FRAMES,
  HUMAN_ATLAS_COLS,
  HUMAN_ATLAS_CELL,
  HUMAN_FEET_ROW,
  HUMAN_HEIGHT,
  HUMAN_HAND_ROW,
  deterministicAppearanceIndex,
  humanAtlasRow,
  resolveAgeStage,
  zoomDetailLevel,
} from '../../character-visuals'
import {
  BOAT_CELL,
  boatColumn,
  boatFrame,
  boatVariantOf,
  pierColumn,
  DECAL,
  DEGREE_EMOJI,
  SICK_EMOJI,
  emoteFrame,
  CARRY_STONE_GLYPH,
  CARRY_WOOD_GLYPH,
  glyphFrame,
} from '../atlas-bake'
import { EMOTES, emoteFor, type Emote } from '../../activity-emotes'
import { addBadge, badgeCandidates, thinBadges } from './badge-thinning'
import { crewPositions } from '../../building-draw/work-platform'
import { BEAT_ABOVE, BEAT_PERIOD, workActivityCode } from '../../activity-visuals'
import {
  ATTACHED_MIRROR,
  ATTACHED_SNAP,
  ATTACHED_UNTEXTURED,
  AttachedSprites,
  storeF32,
  storeF64,
  storeU32,
  storeU8,
} from '../attached'
import { cssToRgba32, rgba32, withAlpha } from '../colors'
import { MotionStore } from '../motion'
import { labelFlagsFor } from './people-labels'
import {
  BREATH_SHIFT,
  GLANCE_AFTER_MS,
  GLANCE_MS,
  GLANCE_SHIFT,
  GaitStore,
  DRIFT_GLIDE_MS,
  DRIFT_JUMP_TILES,
  DRIFT_TURN_TILES,
  GLIDE_MS,
  JUMP_TILES,
  PEP_CALM,
  TURN_AFTER_TILES,
  aimOf,
  breathDownMs,
  breathPeriod,
  driftWalkFrame,
  glancePeriod,
  glideFactor,
  idleClock,
  paceOf,
  walkingTempo,
  pepOf,
  scatterX,
  scatterY,
  strideOf,
  walkFrame,
} from './people-motion'
import { professionMarks } from './profession-marks'
import { INK, SAND, SHADOW } from '../../art-palette'
import { beginPeoplePass, humanAtlasColumn } from '../../pixel-art/people/atlas'

/** Atlas slots, by layer. */
export const BODY_ATLAS = { people: 0, boats: 1 } as const

/** A boat under way between two simulation frames: its body slot, and the tiles it glides from and to. */
export interface BoatGlide {
  /** The layer the boat sits in (the afloat layer); the body layer when omitted. */
  layer?: SpriteLayer
  bi: number
  fx: number
  fy: number
  tx: number
  ty: number
}

/** Where a boat glides to at `t` (0 to 1 between two simulation frames), in tiles. */
export function glideTile(g: BoatGlide, t: number): [number, number] {
  const k = Math.min(1, Math.max(0, t))
  return [g.fx + (g.tx - g.fx) * k, g.fy + (g.ty - g.fy) * k]
}

export interface PeopleFrameInput {
  /** Everyone on the current frame; the dead are skipped. */
  orgs: readonly OrganismState[]
  /** The frame before, for walking from where each person was. */
  prevOrgs: readonly OrganismState[] | null
  selectedId: string | null
  hoveredId?: string | null
  focus: string
  viewFlags: Pick<ViewFlags, 'health' | 'age' | 'fear' | 'lineageDot' | 'pregnancy'>
  zoom: number
  buildings?: readonly Building[]
  vehicles: readonly VehicleInfo[]
  lineageEras: Record<string, string>
  /** Who heads each tribe: a council shares the rule, but only its head wears the crown. */
  governments?: WorldState['governments']
  ruinedTiles: ReadonlySet<string>
  ox: number
  oy: number
  /** The clock for boats under way (ms): their wake and stroke step with it. Omitted, they stay still. */
  clock?: number
}

export function isFocused(org: OrganismState, focus: string): boolean {
  if (focus === 'all') return true
  if (focus.startsWith('lineage:')) return org.lineage_id === focus.slice(8)
  if (focus === 'sick') return org.infection > 0.15
  if (focus === 'hungry') return org.energy < 0.3
  if (focus === 'elders') return !!org.is_elder
  if (focus === 'builders')
    return !!(org.discoveries ?? []).some((d) =>
      ['shelter', 'fire', 'masonry', 'stone_tools', 'spear'].includes(d),
    )
  if (focus === 'thriving') return org.energy > 0.8 && org.hydration > 0.8
  return true
}

const WHITE = 0xffffffff
/** Emotes for a state many people share at once: shown close up only (see rebuild). */
const CLOSE_ONLY_EMOTES = new Set(['fear', 'sick', 'grief'])
const BADGE_SPACING = 2
const RING_SPACING = 2.5
const BLACK = rgba32(...INK)
const CAST_SHADOW = rgba32(...SHADOW.rgb)
const CROWN = rgba32(...SAND.desert)
const CROWN_RECTS = [
  [-4, 0, 8, 2],
  [-4, -2, 2, 2],
  [-1, -3, 2, 3],
  [2, -2, 2, 2],
] as const

/**
 * The population as three SpriteLayers written from typed arrays:
 *  - `soft`  (under the people): shadows, auras and rings
 *  - `body`  (depth-sorted):      people and boats
 *  - `over`  (above the people):  crowns, vitals, emoji
 *  - `emote` (above those, pixel-crisp): emote icons
 * Names and thoughts are text and work poses are free-form strokes: they stay
 * on the canvas painter.
 *
 * Work is split by rate. `rebuild` runs when the simulation delivers a frame or
 * the UI changes (who is selected, zoom detail, view flags): it decides what
 * exists and its static look. `animate` runs every display frame: it only moves
 * things and picks the walk frame.
 */
export class PeopleSprites {
  readonly body: SpriteLayer
  /** Unmanned boats and piers: their own layer under the buildings; the body layer when not given. */
  readonly afloat: SpriteLayer
  readonly soft: AttachedSprites
  readonly over: AttachedSprites
  readonly emotes: AttachedSprites

  n = 0
  ids: string[] = []
  /** The living people of the last rebuild, in slot order (what `ids` names). */
  readonly orgs: OrganismState[] = []
  private platforms = new Map<number, { x: number; y: number; depth: number }>()
  private cap = 0
  fromX = new Float64Array(0)
  fromY = new Float64Array(0)
  toX = new Float64Array(0)
  toY = new Float64Array(0)
  /** Where each person is drawn this frame, in world pixels (tile centre). */
  px = new Float32Array(0)
  py = new Float32Array(0)
  private size = new Uint8Array(0)
  private row = new Uint8Array(0)
  private column = new Uint8Array(0)
  private alpha = new Uint8Array(0)
  /** Each person's walk-cycle offset, from their id. */
  phase = new Uint16Array(0)
  /** Appearance index (from the id) and body radius (from the id), per slot. */
  private appearance = new Uint32Array(0)
  private radius = new Float64Array(0)
  /** Each slot's body radius: `orgVariant(id).bodyRadius` for the id in that slot. */
  get bodyRadius(): Float64Array {
    return this.radius
  }
  private restCandidate = new Uint8Array(0)
  /** Layer index of this rider's boat, or -1. */
  private boatIdx = new Int32Array(0)
  private boatBuilding = new Uint8Array(0)
  /** The rider's boat variant (hull and laden), see `boatVariantOf`. */
  private boatVariant = new Uint8Array(0)
  /** The rider's seat across the boat, in pixels from the middle (passengers of a ferry sit either side). */
  private boatSeat = new Float32Array(0)
  /** Each unmanned boat's tile at the last simulation frame, by vehicle id: where it glides from. */
  private boatTiles = new Map<number, [number, number]>()
  /** Unmanned boats under way: their body slot and the tiles they glide between. */
  private gliding: BoatGlide[] = []
  hidden = new Uint8Array(0)
  /** `LABEL_*` bits of each slot, worked out once per rebuild for the label painter. */
  labelFlags = new Uint8Array(0)
  /** The people wearing a crown. */
  readonly chiefs = new Set<string>()
  private motion = new MotionStore()
  private oldMotion = new MotionStore()
  private gait = new GaitStore()
  private oldGait = new GaitStore()
  private act = new Uint8Array(0)
  private stride = new Float32Array(0)
  private pace = new Float32Array(0)
  private breathMs = new Uint16Array(0)
  private breathDown = new Uint16Array(0)
  private glanceMs = new Uint16Array(0)
  private epoch = NaN
  private aim = new Int8Array(0)
  private offX = new Int8Array(0)
  private offY = new Int8Array(0)
  private facing = new Uint8Array(0)
  private readonly stepView = { flipped: this.facing, movedAt: this.motion.movedAt }
  private lastAnimate = -Infinity
  private still = false
  lively = false
  /** Slot-of-id map, built on demand by `slotOf` (the hot path never hashes ids). */
  private slotMap: Map<string, number> | null = null
  /** The previous rebuild's ids (slot order), swapped with `ids` each rebuild. */
  private spareIds: string[] = []
  private ox = 0
  private oy = 0
  private lastMoved = -Infinity
  moving = false

  /** Every frame touches every sprite (the reference the tests compare the default against). */
  private readonly touchAll: boolean
  /**
   * Always look people up by id in a map and recompute their per-id values (the reference the tests
   * compare the positional lookups and the per-slot caches against).
   */
  private readonly mapLookups: boolean

  constructor(
    layers: {
      body: SpriteLayer
      afloat?: SpriteLayer
      soft: SpriteLayer
      over: SpriteLayer
      emote: SpriteLayer
    },
    options: { touchAll?: boolean; mapLookups?: boolean } = {},
  ) {
    this.body = layers.body
    this.afloat = layers.afloat ?? layers.body
    this.soft = new AttachedSprites(layers.soft)
    this.over = new AttachedSprites(layers.over)
    this.emotes = new AttachedSprites(layers.emote)
    this.touchAll = options.touchAll ?? false
    this.mapLookups = options.mapLookups ?? false
  }

  private reserve(n: number): void {
    if (n <= this.cap) return
    const cap = Math.max(n, this.cap * 2, 256)
    const grow = <
      T extends Float64Array | Float32Array | Uint8Array | Uint16Array | Uint32Array | Int32Array | Int8Array,
    >(
      old: T,
      make: new (len: number) => T,
    ): T => {
      const next = new make(cap)
      next.set(old)
      return next
    }
    this.fromX = grow(this.fromX, Float64Array)
    this.fromY = grow(this.fromY, Float64Array)
    this.toX = grow(this.toX, Float64Array)
    this.toY = grow(this.toY, Float64Array)
    this.px = grow(this.px, Float32Array)
    this.py = grow(this.py, Float32Array)
    this.size = grow(this.size, Uint8Array)
    this.row = grow(this.row, Uint8Array)
    this.column = grow(this.column, Uint8Array)
    this.alpha = grow(this.alpha, Uint8Array)
    this.phase = grow(this.phase, Uint16Array)
    this.appearance = grow(this.appearance, Uint32Array)
    this.radius = grow(this.radius, Float64Array)
    this.restCandidate = grow(this.restCandidate, Uint8Array)
    this.boatIdx = grow(this.boatIdx, Int32Array)
    this.boatBuilding = grow(this.boatBuilding, Uint8Array)
    this.boatVariant = grow(this.boatVariant, Uint8Array)
    this.boatSeat = grow(this.boatSeat, Float32Array)
    this.hidden = grow(this.hidden, Uint8Array)
    this.labelFlags = grow(this.labelFlags, Uint8Array)
    this.act = grow(this.act, Uint8Array)
    this.stride = grow(this.stride, Float32Array)
    this.pace = grow(this.pace, Float32Array)
    this.breathMs = grow(this.breathMs, Uint16Array)
    this.breathDown = grow(this.breathDown, Uint16Array)
    this.glanceMs = grow(this.glanceMs, Uint16Array)
    this.aim = grow(this.aim, Int8Array)
    this.offX = grow(this.offX, Int8Array)
    this.offY = grow(this.offY, Int8Array)
    this.facing = grow(this.facing, Uint8Array)
    this.motion.reserve(cap)
    this.oldMotion.reserve(cap)
    this.gait.reserve(cap)
    this.oldGait.reserve(cap)
    this.cap = cap
  }

  private glyph(j: number, fa: number, g: string, dx: number, dy: number, px: number, options = 0): void {
    const frame = glyphFrame(g)
    if (frame >= 0) this.over.push(j, dx, dy, px, px, frame, 0, withAlpha(WHITE, fa), options)
  }

  private vitalBar(
    j: number,
    fa: number,
    left: number,
    top: number,
    barW: number,
    value: number,
    dy: number,
    color: string,
  ): void {
    const w = Math.round(barW * Math.max(0, Math.min(1, value)))
    if (w > 0)
      this.over.push(
        j,
        left,
        top + dy,
        w,
        1,
        0,
        0,
        withAlpha(cssToRgba32(color), fa),
        ATTACHED_UNTEXTURED | ATTACHED_SNAP,
      )
  }

  /** Slot of a person by id, or -1. */
  slotOf(id: string): number {
    if (this.slotMap === null) {
      this.slotMap = new Map()
      for (let j = 0; j < this.ids.length; j++) this.slotMap.set(this.ids[j], j)
    }
    return this.slotMap.get(id) ?? -1
  }

  /** Walking state per slot: the last step's direction and time, for names and work poses. */
  get stepState(): { flipped: Uint8Array; movedAt: Float64Array } {
    return this.stepView
  }

  /** The person under a world-pixel point, or null. */
  pick(wx: number, wy: number): string | null {
    const slot = this.body.pick(wx, wy)
    return slot >= 0 && slot < this.n ? this.ids[slot] : null
  }

  rebuild(input: PeopleFrameInput): void {
    beginPeoplePass()
    const { orgs, selectedId, focus, viewFlags, zoom, ox, oy } = input
    const hoveredId = input.hoveredId ?? null
    const focusTribe = focus.startsWith('lineage:') ? focus.slice(8) : null
    this.ox = ox
    this.oy = oy
    // Swap the motion stores: the old ones feed the new order. The previous ids (slot order) are
    // kept in `oldIds`, so a person usually finds their old slot at the same index without hashing.
    const tmp = this.oldMotion
    this.oldMotion = this.motion
    this.motion = tmp
    const spareGait = this.oldGait
    this.oldGait = this.gait
    this.gait = spareGait
    const oldIds = this.ids
    this.ids = this.spareIds
    this.spareIds = oldIds
    this.slotMap = null
    let oldLookup: Map<string, number> | null = null
    const prevList = input.prevOrgs
    let prevLookup: Map<string, number> | null = null
    let prevCursor = 0

    let alive = 0
    for (const o of orgs) if (o.alive) alive++
    this.reserve(alive)
    this.stepView.flipped = this.facing
    this.stepView.movedAt = this.motion.movedAt
    const detail = zoomDetailLevel(zoom)
    const crowded = alive > 400
    const crew = crewPositions(input.buildings ?? [])
    this.platforms.clear()
    this.chiefs.clear()
    const boats = new Map<string, VehicleInfo>()
    const seats = new Map<string, number>()
    for (const v of input.vehicles) {
      if (!isFloatingKind(v.kind)) continue
      if (v.rider_id) boats.set(v.rider_id, v)
      // A ferry's passengers sit in it too, one either side of the rider, further out as more board.
      const pax = v.passenger_ids ?? []
      pax.forEach((id, k) => {
        boats.set(id, v)
        seats.set(id, (k % 2 === 0 ? 1 : -1) * (Math.floor(k / 2) + 1) * 5)
      })
    }

    const body = this.body
    const afloat = this.afloat
    const { soft, over, emotes } = this
    body.clear()
    if (afloat !== body) afloat.clear()
    soft.begin()
    over.begin()
    emotes.begin()
    this.ids.length = 0
    this.orgs.length = 0

    const riders: number[] = []
    const badges = badgeCandidates()
    const badgeSlots: number[] = []
    const badgeEmotes: Emote[] = []
    const rings = badgeCandidates()
    const ringSlots: number[] = []
    let j = 0
    for (const org of orgs) {
      if (!org.alive) continue
      const id = org.id
      this.ids.push(id)
      this.orgs.push(org)
      this.toX[j] = org.x
      this.toY[j] = org.y
      // The previous frame's copy of this person: the next one in its list if the lists agree (the
      // usual case: the sim keeps its order), else a lookup by id.
      let p: OrganismState | undefined
      if (prevList) {
        if (!this.mapLookups && prevCursor < prevList.length && prevList[prevCursor].id === id) {
          p = prevList[prevCursor++]
        } else {
          if (prevLookup === null) {
            prevLookup = new Map()
            for (let k = 0; k < prevList.length; k++) prevLookup.set(prevList[k].id, k)
          }
          const k = prevLookup.get(id)
          if (k !== undefined) {
            p = prevList[k]
            prevCursor = k + 1
          }
        }
      }
      if (p && p.alive) {
        this.fromX[j] = p.x
        this.fromY[j] = p.y
      } else {
        this.fromX[j] = org.x
        this.fromY[j] = org.y
      }
      let old: number | undefined
      if (!this.mapLookups && j < oldIds.length && oldIds[j] === id) {
        old = j
      } else {
        if (oldLookup === null) {
          oldLookup = new Map()
          for (let k = 0; k < oldIds.length; k++) oldLookup.set(oldIds[k], k)
        }
        old = oldLookup.get(id)
      }
      if (old !== undefined) {
        this.motion.copyFrom(this.oldMotion, old, j)
        this.gait.copyFrom(this.oldGait, old, j)
      } else {
        this.motion.init(j, this.fromX[j], this.fromY[j])
        this.gait.init(j, this.fromX[j], this.fromY[j])
      }
      // Per-id values (walk phase, appearance, body radius) hash the id: a person still in the same slot
      // keeps last frame's values, which were computed for this id.
      if (old !== j || this.mapLookups) {
        this.phase[j] = orgAnimPhase(id)
        this.appearance[j] = deterministicAppearanceIndex(id)
        this.radius[j] = orgVariant(id).bodyRadius
        this.offX[j] = scatterX(this.phase[j])
        this.offY[j] = scatterY(this.phase[j])
      }
      const platform = boats.has(id) ? undefined : crew.get(id)
      if (platform) this.platforms.set(j, platform)
      const activity = workActivityCode(platform ? 'building' : (org.thought ?? ''))
      this.labelFlags[j] = labelFlagsFor(org, activity !== 0, !!platform)

      const isSelected = id === selectedId
      const focused = isFocused(org, focus)
      const fa = focused ? 1 : 0.12
      const standard = isSelected || detail !== 'overview'
      const full = isSelected || detail === 'detail'
      const bodyR = this.radius[j] * (org.sex === 'male' ? 1.05 : 0.95)
      const size = HUMAN_ATLAS_CELL
      const stage = resolveAgeStage(org)
      const sex = org.sex === 'female' ? 'female' : 'male'
      this.size[j] = size
      this.row[j] = humanAtlasRow(sex, stage, this.appearance[j])
      const era = input.lineageEras[org.lineage_id]
      this.column[j] = humanAtlasColumn(era)
      this.alpha[j] = Math.round(255 * fa)

      // Resting indoors: not drawn unless they moved a moment ago (checked per frame).
      let rest = 0
      if (org.home_x != null && org.home_y != null) {
        const ruined =
          input.ruinedTiles.size > 0 &&
          input.ruinedTiles.has(`${Math.floor(org.home_x)},${Math.floor(org.home_y)}`)
        const ddx = org.x - org.home_x
        const ddy = org.y - org.home_y
        if (
          !ruined &&
          ddx * ddx + ddy * ddy < 2 &&
          ((org.sleep_debt ?? 0) > 0.4 || org.energy < 0.1 || org.health < 0.15)
        )
          rest = 1
      }
      this.restCandidate[j] = platform ? 0 : rest

      const i = body.add(0, 0, size, size, this.row[j] * HUMAN_ATLAS_COLS + this.column[j], j)
      body.atlas[i] = BODY_ATLAS.people
      body.color[i] = withAlpha(WHITE, fa)
      body.flags[i] = 0
      body.sortKey[i] = org.y
      this.boatIdx[j] = -1
      const boat = boats.get(id)
      const vigour = pepOf(stage, org.energy, org.health)
      const pep = activity !== 0 ? PEP_CALM : vigour
      this.act[j] = activity
      const tempo = walkingTempo(org)
      this.pace[j] = paceOf(this.phase[j]) * tempo
      this.stride[j] = strideOf(stage, vigour) * (tempo < 1 ? 1.12 : 1 / tempo)
      this.breathMs[j] = breathPeriod(this.phase[j], pep)
      this.breathDown[j] = breathDownMs(this.phase[j], pep)
      this.glanceMs[j] = activity !== 0 ? 0 : glancePeriod(this.phase[j], pep)
      this.aim[j] = activity !== 0 ? 0 : aimOf(org.x, org.target_x)
      const working = activity !== 0 && this.fromX[j] === org.x && this.fromY[j] === org.y
      this.boatBuilding[j] = boat?.building ? 1 : 0
      this.boatVariant[j] = boatVariantOf(boat?.era, boat?.cargo)
      this.boatSeat[j] = seats.get(id) ?? 0

      const headTop = -HUMAN_HEIGHT[stage]
      const handTop = headTop + HUMAN_HAND_ROW[stage]
      // Shadows only when the world is close enough to see them.
      if (detail !== 'overview' && !crowded) {
        soft.push(
          j,
          1,
          0,
          6,
          2,
          0,
          0,
          withAlpha(CAST_SHADOW, SHADOW.alpha * fa),
          ATTACHED_UNTEXTURED | ATTACHED_SNAP,
        )
      }

      const thought = org.thought ?? ''
      const signalling = thought.startsWith('"') || thought.startsWith("'")
      // Signal rings, sickness glows and tribe rings under every figure turned a crowd into overlapping
      // coloured circles at the standard zoom: they show close up (detail) and on the selected person only.
      const pinned = isSelected || id === hoveredId
      if (full && (signalling || thought === 'sounding alarm')) {
        const hot = thought.includes('!') || thought === 'sounding alarm'
        addBadge(rings, org.x, org.y, (hot ? 0 : 1) + (focused ? 0 : 4), pinned)
        ringSlots.push(j, fa, hot ? 0 : 1)
      } else if (standard && (thought === 'challenging' || thought === 'challenging alone')) {
        const hot = thought === 'challenging'
        addBadge(rings, org.x, org.y, (hot ? 2 : 3) + (focused ? 0 : 4), pinned)
        ringSlots.push(j, fa, hot ? 2 : 3)
      }
      if (full && org.infection > 0.15) {
        soft.push(j, 0, 0, 16, 16, DECAL.disc, 0, withAlpha(rgba32(187, 255, 68), org.infection * 0.3 * fa))
      }
      if (isSelected) {
        // a warm ring, then white dashes over it: whole pixels, so it holds still rather than turning
        soft.push(j, 0, 2, 16, 9, DECAL.selectRing, 0, withAlpha(rgba32(255, 210, 138), 0.6 * fa))
        soft.push(j, 0, 2, 16, 9, DECAL.selectDashed, 0, withAlpha(WHITE, 0.95 * fa))
      }
      const tribeRing = isSelected || id === hoveredId || (full && !crowded && org.lineage_id === focusTribe)
      if (tribeRing && org.lineage_id) {
        soft.push(j, 0, 3, 13, 6, DECAL.footRing, 0, withAlpha(cssToRgba32(lineageColor(org.lineage_id)), fa))
      }

      // Simulation state as a restrained aura behind the character art.
      let bodyFill: string
      if (org.infection > 0.38) bodyFill = 'hsl(85,60%,48%)'
      else if ((org.fear_level ?? 0) > 0.72) bodyFill = 'hsl(10,70%,48%)'
      else if ((org.grief_ticks ?? 0) > 12) bodyFill = 'hsl(220,50%,50%)'
      else if ((org.joy_ticks ?? 0) > 30) bodyFill = 'hsl(45,80%,62%)'
      else if (org.energy < 0.12) bodyFill = 'hsl(38,55%,38%)'
      else bodyFill = THOUGHT_COLORS[org.thought] ?? '#cccccc'
      if (viewFlags.health) {
        const h = Math.max(0, Math.min(1, org.health))
        bodyFill = `rgb(${Math.round(220 * (1 - h) + 80 * h)},${Math.round(80 * (1 - h) + 200 * h)},${Math.round(80 * (1 - h) + 100 * h)})`
      } else if (viewFlags.age) {
        bodyFill =
          stage === 'elder' ? '#e9c87a' : stage === 'infant' || stage === 'child' ? '#8db5d6' : '#b8b8a8'
      }
      // The mood glow is for the health and age views; at play it only muddied the ground under people.
      if (viewFlags.health || viewFlags.age) {
        const k = 0.3
        const d = 2 * (bodyR + 1.5)
        soft.push(j, 0, 0, d, d, DECAL.disc, 0, withAlpha(cssToRgba32(bodyFill), k * fa))
      }
      if (standard && viewFlags.fear && (org.fear_level ?? 0) > 0.25) {
        const d = 2 * (bodyR + 4)
        const a = Math.min(0.55, (org.fear_level ?? 0) * 0.8)
        soft.push(j, 0, 0, d, d, DECAL.disc, 0, withAlpha(rgba32(220, 70, 70), a * fa))
      }
      if (standard && viewFlags.lineageDot && org.lineage_id) {
        soft.push(
          j,
          0,
          bodyR * 0.4,
          3.2,
          3.2,
          DECAL.disc,
          0,
          withAlpha(cssToRgba32(lineageColor(org.lineage_id)), fa),
        )
      }
      if (standard && viewFlags.pregnancy && org.pregnant) {
        const d = 2 * (bodyR + 2.5)
        soft.push(j, 0, 0, d, d, DECAL.dashed, 0, withAlpha(rgba32(255, 220, 120), 0.9 * fa))
      }

      // A boat under a rider is drawn over the character's feet; added after the loop.
      if (boat) riders.push(j, fa)

      if (standard) {
        // A fright or a fever is shown on everyone it touches, so in a raid or a plague a whole crowd wore red
        // marks; at the standard zoom only what someone is doing shows (praying, trading, fighting).
        const found = emoteFor(org)
        const emote = found && (full || isSelected || !CLOSE_ONLY_EMOTES.has(found)) ? found : null
        if (emote) {
          addBadge(badges, org.x, org.y, EMOTES.indexOf(emote) + (focused ? 0 : EMOTES.length), pinned)
          badgeSlots.push(j, fa, headTop)
          badgeEmotes.push(emote)
        }
      }

      if (isChief(org, input.governments)) {
        this.chiefs.add(id)
        const top = headTop - 2
        for (const [dx, dy, w, h] of CROWN_RECTS)
          over.push(j, dx, top + dy, w, h, 0, 0, withAlpha(CROWN, fa), ATTACHED_UNTEXTURED | ATTACHED_SNAP)
      }
      // The trade shows on the figure: a hat on the head, a tool at hand height (see profession-marks).
      const trade = platform ? 'construction' : org.specialty
      if (standard && trade && (platform || this.column[j] < 32) && stage !== 'infant') {
        const { worn, held } = professionMarks(trade, 3)
        for (const [marks, top, side] of [
          [worn, headTop, 0],
          [working || platform ? [] : held, handTop, ATTACHED_MIRROR],
        ] as const) {
          for (const m of marks) {
            over.push(
              j,
              m.x,
              top + m.y,
              m.w,
              m.h,
              0,
              0,
              withAlpha(cssToRgba32(m.color), fa),
              ATTACHED_UNTEXTURED | ATTACHED_SNAP | side,
            )
          }
        }
      }
      // Close up or on the selected person, like the sick badge above: a cold going round marks a crowd.
      if (full && org.diseases && org.diseases.length > 0)
        this.glyph(j, fa, SICK_EMOJI, -bodyR - 1, -bodyR * 0.4, 8)
      if (full && org.tools) {
        const tool = pickToolEmoji(org.tools)
        if (tool) this.glyph(j, fa, tool, bodyR + 4, bodyR * 0.6, 8)
      }
      if (full && org.degrees && org.degrees.length > 0)
        this.glyph(j, fa, DEGREE_EMOJI, -bodyR - 4, bodyR * 0.6, 8)

      // A bundle of wood or a lump of stone at the hip, drawn like the sprites rather than a flat patch of colour.
      if (standard && org.carrying > 0)
        this.glyph(
          j,
          fa,
          org.carrying_type === 2 ? CARRY_STONE_GLYPH : CARRY_WOOD_GLYPH,
          -3,
          -4,
          8,
          ATTACHED_MIRROR,
        )

      const showVitals = isSelected || org.energy < 0.22 || org.hydration < 0.22 || org.health < 0.22
      if (showVitals) {
        const barW = Math.max(8, Math.round(size * 0.55))
        const left = -barW / 2
        const top = headTop - 5
        over.push(
          j,
          left - 1,
          top - 1,
          barW + 2,
          6,
          0,
          0,
          withAlpha(BLACK, 0.68 * fa),
          ATTACHED_UNTEXTURED | ATTACHED_SNAP,
        )
        this.vitalBar(j, fa, left, top, barW, org.energy, 0, '#55dd55')
        this.vitalBar(j, fa, left, top, barW, org.hydration, 2, '#4499ff')
        this.vitalBar(j, fa, left, top, barW, org.health, 4, '#ff665c')
      }
      j++
    }
    this.n = j

    const spread = detail === 'detail' ? 1 : 1.5
    const shownBadges = thinBadges(badges, BADGE_SPACING * spread)
    for (let b = 0; b < shownBadges.length; b++) {
      if (!shownBadges[b]) continue
      const k = badgeSlots[b * 3]
      emotes.push(
        k,
        -8.5,
        badgeSlots[b * 3 + 2] - 13,
        16,
        16,
        emoteFrame(badgeEmotes[b]),
        0,
        withAlpha(WHITE, badgeSlots[b * 3 + 1]),
        ATTACHED_SNAP,
        0,
        this.phase[k],
      )
    }
    const shownRings = thinBadges(rings, RING_SPACING * spread)
    for (let b = 0; b < shownRings.length; b++) {
      if (!shownRings[b]) continue
      const k = ringSlots[b * 3]
      const ka = ringSlots[b * 3 + 1]
      const rank = ringSlots[b * 3 + 2]
      if (rank < 2)
        soft.push(
          k,
          0,
          0,
          20,
          20,
          DECAL.ring,
          0,
          withAlpha(rank === 0 ? rgba32(255, 68, 136) : rgba32(255, 255, 68), 0.6 * ka),
        )
      else
        soft.push(
          k,
          0,
          0,
          22,
          22,
          DECAL.diamond,
          0,
          withAlpha(rank === 2 ? rgba32(255, 34, 0) : rgba32(204, 68, 34), (rank === 2 ? 0.85 : 0.7) * ka),
        )
    }

    // Rider boats follow the people in the layer, so a person's layer index is its slot.
    for (let r = 0; r < riders.length; r += 2) {
      const owner = riders[r]
      const bi = body.add(0, 0, BOAT_CELL.width, BOAT_CELL.height, 0, owner)
      body.atlas[bi] = BODY_ATLAS.boats
      body.color[bi] = withAlpha(WHITE, riders[r + 1])
      body.flags[bi] = 0
      body.sortKey[bi] = this.toY[owner] + 0.0004
      this.boatIdx[owner] = bi
    }

    // Boats nobody is in sit on the water, under the buildings and beneath the people. A boat under way
    // glides from the tile it had at the last simulation frame (a step or two at most; a new boat or a
    // jump is not gliding).
    const tiles = new Map<number, [number, number]>()
    this.gliding = []
    for (const v of input.vehicles) {
      if (!isFloatingKind(v.kind) || v.rider_id) continue
      const x = Math.round((v.x - ox) * TILE + TILE / 2)
      const y = Math.round((v.y - oy) * TILE + TILE / 2)
      const variant = boatVariantOf(v.era, v.cargo)
      const bi = afloat.add(
        x,
        y + 3,
        BOAT_CELL.width,
        BOAT_CELL.height,
        boatColumn(variant, boatFrame(!!v.sailing, !!v.building, input.clock ?? 0)),
        -1,
      )
      afloat.atlas[bi] = BODY_ATLAS.boats
      afloat.sortKey[bi] = -10000 + v.y
      tiles.set(v.id, [v.x, v.y])
      const before = this.boatTiles.get(v.id)
      if (v.sailing && before && Math.abs(before[0] - v.x) + Math.abs(before[1] - v.y) <= 2) {
        this.gliding.push({ layer: afloat, bi, fx: before[0], fy: before[1], tx: v.x, ty: v.y })
      }
    }
    this.boatTiles = tiles
    // A pier where boats are moored: two tiles of plank from the dry land out over the water. A harbour has one
    // pier per berth (a town's growth adds more, a tile apart along the shore), and one at each landing of a ferry.
    const piers = new Set<string>()
    const pierAt = (hx: number, hy: number, shore: [number, number] | null | undefined, count = 1) => {
      const column = shore ? pierColumn(shore[0], shore[1]) : -1
      if (column < 0) return
      for (let k = 0; k < Math.min(count, 4); k++) {
        // Piers fan out along the shore: 0, +1, -1, +2 tiles from the harbour.
        const side = k === 0 ? 0 : (k % 2 === 1 ? 1 : -1) * Math.ceil(k / 2)
        const key = `${hx},${hy},${side}`
        if (piers.has(key)) continue
        piers.add(key)
        const alongX = shore && shore[0] === 0 ? side : 0
        const alongY = shore && shore[0] !== 0 ? side : 0
        const pi = afloat.add(
          Math.round((hx - ox) * TILE + TILE / 2 + alongX * TILE),
          Math.round((hy - oy) * TILE + TILE / 2 + alongY * TILE),
          BOAT_CELL.width,
          BOAT_CELL.height,
          column,
          -1,
        )
        afloat.atlas[pi] = BODY_ATLAS.boats
        // Behind the boats moored at it.
        afloat.sortKey[pi] = -10000 + hy - 0.5
      }
    }
    for (const v of input.vehicles) {
      if (!isFloatingKind(v.kind)) continue
      if (v.harbour && v.shore) pierAt(v.harbour[0], v.harbour[1], v.shore, v.piers ?? 1)
      for (const l of v.ferry ?? []) pierAt(l.at[0], l.at[1], l.shore)
    }
    this.lastMoved = -Infinity
    this.moving = true
    this.still = detail === 'overview'
  }

  /**
   * Walk everyone to `t` (0..1 between the previous frame and this one) at wall time `now` (ms). With
   * `drifting` (the world is racing, see `DRIFT_TICKS_PER_SECOND`) they follow that path slowly instead.
   */
  animate(now: number, t: number, drifting = false): boolean {
    const n = this.n
    const body = this.body
    const { fromX, fromY, toX, toY, px, py, size, row, column, phase, restCandidate, hidden, boatIdx } = this
    const motion = this.motion
    const ox = this.ox
    const oy = this.oy
    const bx = body.x
    const by = body.y
    const bf = body.frame
    const bflags = body.flags
    const bkey = body.sortKey
    const touchAll = this.touchAll
    const { gait, act, stride, pace, breathMs, breathDown, glanceMs, aim, offX, offY, facing, still } = this
    const glide = glideFactor(now - this.lastAnimate, drifting ? DRIFT_GLIDE_MS : GLIDE_MS)
    const jump = drifting ? DRIFT_JUMP_TILES : JUMP_TILES
    const turnAfter = drifting ? DRIFT_TURN_TILES : TURN_AFTER_TILES
    this.lastAnimate = now
    if (this.epoch !== this.epoch) this.epoch = now
    const clock = idleClock(now, this.epoch)
    let anyMoved = false
    // Slots whose drawn values changed this frame: the body is touched from the first to the last of them,
    // so a person standing still costs no write and no repack.
    let lo = n
    let hi = -1
    for (let j = 0; j < n; j++) {
      const ph = phase[j]
      const turn = gait.glide(
        j,
        fromX[j] + (toX[j] - fromX[j]) * t,
        fromY[j] + (toY[j] - fromY[j]) * t,
        glide >= 1 ? 1 : 1 - Math.pow(1 - glide, pace[j]),
        jump,
      )
      const x = gait.x[j]
      const y = gait.y[j]
      if (motion.step(j, x, y, now)) anyMoved = true
      gait.face(j, turn, turnAfter)
      const rider = boatIdx[j]
      const shiftY = rider < 0 ? offY[j] : 0
      const platform = this.platforms.size ? this.platforms.get(j) : undefined
      const cx = platform ? platform.x - ox * TILE : (x - ox) * TILE + TILE / 2 + (rider < 0 ? offX[j] : 0)
      const cy = platform ? platform.y - oy * TILE : (y - oy) * TILE + TILE / 2 + shiftY
      px[j] = cx
      py[j] = cy
      const s = size[j]
      const idleFor = now - motion.movedAt[j]
      const recent = !platform && idleFor <= 120
      const resting = restCandidate[j] === 1 && !recent
      hidden[j] = resting ? 1 : 0
      let flip = gait.flipped[j]
      let walk = 0
      if (rider < 0) {
        if (recent)
          walk = drifting
            ? driftWalkFrame(now, ph, HUMAN_ATLAS_FRAMES)
            : walkFrame(motion.distance[j], stride[j], ph, HUMAN_ATLAS_FRAMES)
        else if (!still) {
          const period = BEAT_PERIOD[act[j]]
          if (period > 0) {
            if (Math.sin(now / period + ph) > BEAT_ABOVE[act[j]]) walk = 2
          } else {
            if ((clock + ph * BREATH_SHIFT) % breathMs[j] < breathDown[j]) walk = 2
            if (aim[j] !== 0) flip = aim[j] < 0 ? 1 : 0
            if (
              glanceMs[j] !== 0 &&
              idleFor > GLANCE_AFTER_MS &&
              (clock + ph * GLANCE_SHIFT) % glanceMs[j] < GLANCE_MS
            )
              flip ^= 1
          }
        }
      }
      facing[j] = flip
      // Every figure has the same cell (`s`), so this is figureCentreX, which names and glyphs follow.
      let changed = storeF32(bx, j, Math.round(cx - s / 2) + s / 2)
      changed = storeF32(by, j, Math.round(cy - HUMAN_FEET_ROW) + s / 2) || changed
      changed =
        storeU32(bf, j, row[j] * HUMAN_ATLAS_COLS + column[j] + (flip ? HUMAN_ATLAS_FRAMES : 0) + walk) ||
        changed
      changed = storeU8(bflags, j, resting ? SPRITE_HIDDEN : 0) || changed
      changed = storeF64(bkey, j, platform?.depth ?? y + shiftY / TILE) || changed
      if (changed || touchAll) {
        if (j < lo) lo = j
        if (j > hi) hi = j
      }
      if (rider >= 0) {
        const moving = !this.boatBuilding[j] && recent
        let riderChanged = storeF32(bx, rider, Math.round(cx) + this.boatSeat[j])
        riderChanged = storeF32(by, rider, Math.round(cy) + 3) || riderChanged
        const column = boatColumn(this.boatVariant[j], boatFrame(moving, this.boatBuilding[j] === 1, now))
        riderChanged = storeU32(bf, rider, column) || riderChanged
        riderChanged = storeU8(bflags, rider, resting ? SPRITE_HIDDEN : 0) || riderChanged
        riderChanged = storeF64(bkey, rider, y + 0.0004) || riderChanged
        if (riderChanged || touchAll) {
          if (rider < lo) lo = rider
          if (rider > hi) hi = rider
        }
      }
    }
    // Boats under way glide between simulation frames (a few per world, so this is cheap).
    for (const g of this.gliding) {
      const [gx, gy] = glideTile(g, t)
      const layer = g.layer ?? body
      const moved = storeF32(layer.x, g.bi, Math.round((gx - ox) * TILE + TILE / 2))
      const turned = storeF32(layer.y, g.bi, Math.round((gy - oy) * TILE + TILE / 2) + 3)
      if (moved || turned) layer.touchRange(g.bi)
    }
    if (touchAll) body.touch()
    else if (hi >= lo) body.touchRange(lo, hi)
    if (touchAll && this.afloat !== body) this.afloat.touch()
    this.soft.place(px, py, hidden, now, touchAll)
    this.over.place(px, py, hidden, now, touchAll, facing)
    this.emotes.place(px, py, hidden, now, touchAll)
    if (anyMoved) this.lastMoved = now
    // Keep animating a moment after the last step so the walk settles on frame 0.
    this.moving = now - this.lastMoved < 400
    this.lively = !still && n > 0
    return this.moving
  }
}
