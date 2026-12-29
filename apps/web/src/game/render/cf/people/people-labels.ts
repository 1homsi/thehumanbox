import { anchor, unanchor } from '../../voxel/anchors'
import { isFloatingKind } from '../../../../shared/types'
import type { OrganismState, PrayerInfo, VehicleInfo } from '../../../../shared/types'
import type { ViewFlags } from '../../../../state/store'
import { eraWork } from '../../era-work'
import { drawWorkActivity, poseLift, workActivity } from '../../activity-visuals'
import {
  HUMAN_HEIGHT,
  figureCentreX,
  figureHeadTop,
  resolveAgeStage,
  zoomDetailLevel,
} from '../../character-visuals'
import { LabelPlacer, crowdLabelWinners, labelWidth } from '../../crowd-detail'
import {
  celebrating,
  drawCelebrationGlyph,
  drawPrayingGlyph,
  prayerEffectsActive,
} from '../../prayer-feedback'
import type { PlacedLabel } from '../../settlement-labels'
import { isFocused } from './people-sprites'
import { emitWorkPose, isFastPose, type PoseSink } from './work-poses'
import type { NameStyle } from './people-names'
import type { LabelPresence } from '../../label-presence'

/** Where names and thoughts go instead of the canvas (a `TextLayer`, see `PeopleNameLayer`). */
interface NameSink {
  text(text: string, x: number, y: number, style: NameStyle, alpha: number, slot: number): void
}

/** What the labels need of the people layer: who is drawn where, and how they last moved. */
export interface PeopleLabelSource {
  /** The living people, in slot order. */
  orgs: readonly OrganismState[]
  /** Where each slot is drawn this frame, in map pixels (the tile centre). */
  px: ArrayLike<number>
  py: ArrayLike<number>
  /** 1 for people resting indoors, who are not drawn. */
  hidden: ArrayLike<number>
  phase: ArrayLike<number>
  step: { flipped: ArrayLike<number>; movedAt: ArrayLike<number> }
  /**
   * What the people layer worked out about each slot when it rebuilt (`LABEL_*` bits), so a frame need not open
   * every person to learn they have no name, no thought and no work. Optional: without it the painter reads
   * the people themselves.
   */
  labelFlags?: ArrayLike<number>
  /** The people wearing a crown (see `isChief`). */
  chiefs?: ReadonlySet<string>
  /** `org.x` and `org.y` of each slot, in tiles (what the window test and the crowd thinning read). */
  tileX?: ArrayLike<number>
  tileY?: ArrayLike<number>
  /** The id of each slot. */
  ids?: ArrayLike<string>
  /** Each slot's body radius (what `orgVariant(id).bodyRadius` gives for its id), when the layer has it. */
  radius?: ArrayLike<number>
}

/** Facts about a person that only change with a simulation frame (see `PeopleLabelSource.labelFlags`). */
const LABEL_NAME = 1
const LABEL_THOUGHT = 2
const LABEL_ACTIVITY = 4
const LABEL_SEED_EVEN = 8
const LABEL_CREW = 16

/** Fade names across the overview boundary so the first zoom step does not add every tag at once. */
export function nameVisibilityAlpha(zoom: number): number {
  // Names come in only close up. At the standard zoom a name over every head covered the map (#883): there
  // the settlement names show, and the selected or followed person's name (drawn whatever the zoom).
  return Math.max(0, Math.min(1, (zoom - NAMES_FROM_ZOOM) / 0.2))
}

/** The zoom from which everyone's name fades in (the detail zoom is 2.2). */
const NAMES_FROM_ZOOM = 2.1

export function labelFlagsOf(org: OrganismState): number {
  return labelFlagsFor(org, workActivity(org.thought ?? '', false) !== null)
}

export function labelFlagsFor(org: OrganismState, working: boolean, crew = false): number {
  let f = 0
  if (org.name) f |= LABEL_NAME
  if (org.thought && org.thought !== 'observing') f |= LABEL_THOUGHT
  if (working) f |= LABEL_ACTIVITY
  if (crew) f |= LABEL_CREW
  if (prayerSeed(org.id) % 2 === 0) f |= LABEL_SEED_EVEN
  return f
}

/** A name or thought as it was last drawn: what it said and where, so it can hold still while it fades. */
export interface HeldLabel {
  text: string
  x: number
  y: number
  style: NameStyle
}

export interface PeopleLabelInput {
  eras?: Record<string, string>
  people: PeopleLabelSource
  selectedId: string | null
  focus: string
  viewFlags: Pick<ViewFlags, 'names' | 'thoughts' | 'hideUI'>
  zoom: number
  /** Wall clock, the one `step.movedAt` is measured on. */
  now: number
  prayers: readonly PrayerInfo[] | undefined
  vehicles: readonly VehicleInfo[] | undefined
  /** Town names claim their place before people's name tags, so the two never pile on each other. */
  settlementLabels: readonly PlacedLabel[]
  /** Visible window in tiles, to skip everyone off screen. */
  window: { c0: number; c1: number; r0: number; r1: number }
  ox: number
  oy: number
  /**
   * Where work poses may be written as sprites directly, skipping the canvas calls. Without it every pose goes
   * through `ctx` (what the tests compare against).
   */
  poses?: PoseSink
  /**
   * Where names and thoughts may be written as text runs instead of canvas text. Without it they are drawn with
   * `ctx` (what the tests compare against).
   */
  names?: NameSink
  /**
   * Keeps each label's opacity from one paint to the next, so names fade in and out rather than pop (see
   * `LabelPresence`). Without it a label is either drawn at full strength or not at all.
   */
  fade?: LabelPresence<HeldLabel>
}

/** What a person has to draw above their sprite this frame (a bit mask). */
const WORK = 1
const GLYPH_CELEBRATE = 2
const GLYPH_PRAY = 4
const NAME = 8
const THOUGHT = 16

/** Scratch space reused between frames: the painter runs up to 30 times a second over a crowd. */
let onScreenScratch = new Int32Array(0)
let flagsScratch = new Uint8Array(0)
/** Per slot: 1 when the crowd thinning gives this person the name tag of their screen cell. */
let nameWinnerScratch = new Uint8Array(0)
/** The people with something to draw, in draw order: last frame's (`orderPrev`) and this frame's (`orderNext`). */
let orderPrev = new Int32Array(0)
let orderNext = new Int32Array(0)
let orderPrevCount = 0
/** Per slot: the frame it was last flagged in, and the frame it was last put in the order. */
let flaggedAt = new Uint32Array(0)
let placedAt = new Uint32Array(0)
let frameStamp = 0
/** Per candidate (in draw order): whether its name and thought are placed this paint, their opacity, and where they sit. */
let nameOkScratch = new Uint8Array(0)
let thoughtOkScratch = new Uint8Array(0)
let nameAlphaScratch = new Float32Array(0)
let thoughtAlphaScratch = new Float32Array(0)
let anchorXScratch = new Float32Array(0)
let anchorYScratch = new Float32Array(0)
/** Per candidate: 1 when its name or thought was showing before this paint, read once before either pass places anything. */
let stickyScratch = new Uint8Array(0)

/** A person's prayer glyph seed: whether they join in, and where in the dance they start. */
function prayerSeed(id: string): number {
  return id.charCodeAt(0) + id.charCodeAt(id.length - 1)
}

/**
 * Sorts `order[0..n)` into `compareCharacterDepth` order (y, then id) in place. The input is nearly sorted (last
 * frame's order), so an insertion pass is close to linear; if it runs out of budget (a big reshuffle) it falls back
 * to a full sort.
 */
function sortByDepth(
  order: Int32Array,
  n: number,
  orgs: readonly OrganismState[],
  tileY: ArrayLike<number> | undefined,
  ids: ArrayLike<string> | undefined,
): void {
  const y = (j: number) => (tileY ? tileY[j] : orgs[j].y)
  const idOf = (j: number) => (ids ? ids[j] : orgs[j].id)
  let budget = 8 * n + 256
  for (let i = 1; i < n; i++) {
    const v = order[i]
    const yv = y(v)
    let k = i - 1
    while (k >= 0) {
      const u = order[k]
      const yu = y(u)
      if (yu < yv || (yu === yv && idOf(u).localeCompare(idOf(v)) <= 0)) break
      order[k + 1] = u
      k--
      if (--budget < 0) {
        order[k + 1] = v
        order.subarray(0, n).sort((p, q) => y(p) - y(q) || idOf(p).localeCompare(idOf(q)))
        return
      }
    }
    order[k + 1] = v
  }
}

/**
 * What a sprite cannot carry: work poses (a tool swung from the hand), prayer and celebration
 * glyphs, name tags and thoughts. Written through a recording context so the text and strokes
 * become sprites that draw above the people. Nothing is drawn for people the sprite layer does
 * not show, or when zoomed out with nobody selected.
 *
 * A first pass over everyone on screen only decides who has anything to draw (a handful, even in
 * a crowd of thousands); the depth sort and the drawing then run over those people alone.
 */
export function paintPeopleLabels(ctx: CanvasRenderingContext2D, input: PeopleLabelInput): void {
  const { people, selectedId, focus, viewFlags, zoom, now } = input
  const detail = zoomDetailLevel(zoom)
  const zoomAlpha = nameVisibilityAlpha(zoom)
  const fade = input.fade
  if (detail === 'overview' && selectedId == null && zoomAlpha === 0) {
    fade?.clear()
    return
  }
  const { c0, c1, r0, r1 } = input.window
  const { ox, oy, poses, names } = input
  const orgs = people.orgs
  const n = orgs.length
  if (onScreenScratch.length < n) {
    const cap = Math.max(n, onScreenScratch.length * 2, 256)
    onScreenScratch = new Int32Array(cap)
    flagsScratch = new Uint8Array(cap)
    nameWinnerScratch = new Uint8Array(cap)
    orderPrev = new Int32Array(cap)
    orderNext = new Int32Array(cap)
    flaggedAt = new Uint32Array(cap)
    placedAt = new Uint32Array(cap)
    nameOkScratch = new Uint8Array(cap)
    thoughtOkScratch = new Uint8Array(cap)
    nameAlphaScratch = new Float32Array(cap)
    thoughtAlphaScratch = new Float32Array(cap)
    anchorXScratch = new Float32Array(cap)
    anchorYScratch = new Float32Array(cap)
    stickyScratch = new Uint8Array(cap)
    orderPrevCount = 0
  }
  const stamp = ++frameStamp
  const onScreen = onScreenScratch
  const flags = flagsScratch
  const { tileX, tileY, ids } = people
  fade?.begin(now)

  // Visible, living, drawn people.
  let count = 0
  for (let j = 0; j < n; j++) {
    if (people.hidden[j] === 1) continue
    const lx = (tileX ? tileX[j] : orgs[j].x) - ox
    const ly = (tileY ? tileY[j] : orgs[j].y) - oy
    if (lx < c0 - 8 || lx > c1 + 8 || ly < r0 - 8 || ly > r1 + 8) continue
    onScreen[count++] = j
  }
  // Crowds over 400 show one name per screen cell (`nameWinnerScratch` marks who); smaller ones show all.
  const thinNames =
    zoomAlpha > 0 && viewFlags.names
      ? crowdLabelWinners(orgs, onScreen, count, zoom, nameWinnerScratch, tileX, tileY, ids)
      : false
  const nameWinner = nameWinnerScratch
  const effects = prayerEffectsActive()
  let prayerSpots: Map<string, PrayerInfo> | null = null
  if (input.prayers && input.prayers.length > 0) {
    prayerSpots = new Map()
    for (const p of input.prayers) prayerSpots.set(p.lineage_id, p)
  }
  let riders: Set<string> | null = null
  if (input.vehicles) {
    for (const v of input.vehicles) {
      if (isFloatingKind(v.kind) && v.rider_id) (riders ??= new Set()).add(v.rider_id)
    }
  }

  // Who has something to draw, and what. The per-slot facts come from the people layer when it has them,
  // so a person with nothing to show costs a few typed-array reads and no visit to the person.
  const hideUI = viewFlags.hideUI
  const pre = people.labelFlags
  const movedAt = people.step.movedAt
  for (let k = 0; k < count; k++) {
    const j = onScreen[k]
    const f = pre ? pre[j] : labelFlagsOf(orgs[j])
    const id = ids ? ids[j] : orgs[j].id
    const isSelected = id === selectedId
    const standard = isSelected || detail !== 'overview'
    const full = isSelected || detail === 'detail'
    let mask = 0
    if (standard && f & LABEL_ACTIVITY && (f & LABEL_CREW || !(now - movedAt[j] <= 120)) && !riders?.has(id))
      mask |= WORK
    if (standard && !hideUI) {
      if (effects || (prayerSpots && f & LABEL_SEED_EVEN)) {
        const org = orgs[j]
        if (celebrating(org.lineage_id, org.x, org.y, now)) mask |= GLYPH_CELEBRATE
        else if (prayerSpots && f & LABEL_SEED_EVEN) {
          const spot = prayerSpots.get(org.lineage_id)
          if (spot && Math.hypot(org.x - spot.x, org.y - spot.y) <= 8) mask |= GLYPH_PRAY
        }
      }
    }
    if (
      f & LABEL_NAME &&
      (isSelected || (viewFlags.names && zoomAlpha > 0 && (!thinNames || nameWinner[j] === 1)))
    )
      mask |= NAME
    if (f & LABEL_THOUGHT && (isSelected || (full && viewFlags.thoughts))) mask |= THOUGHT
    flags[j] = mask
    flaggedAt[j] = stamp
  }
  // Those with something to draw, in draw order: last frame's order first (people move slowly, so it is
  // nearly right already), then the newcomers. Then the depth sort fixes what moved.
  const placed = placedAt
  const next = orderNext
  let nc = 0
  for (let p = 0; p < orderPrevCount; p++) {
    const j = orderPrev[p]
    if (flaggedAt[j] === stamp && flags[j] !== 0 && placed[j] !== stamp) {
      placed[j] = stamp
      next[nc++] = j
    }
  }
  for (let k = 0; k < count; k++) {
    const j = onScreen[k]
    if (flags[j] !== 0 && placed[j] !== stamp) {
      placed[j] = stamp
      next[nc++] = j
    }
  }
  sortByDepth(next, nc, orgs, tileY, ids)
  orderNext = orderPrev
  orderPrev = next
  orderPrevCount = nc

  // Where names and thoughts go. A name already showing claims its place before newcomers do, so a newcomer
  // cannot push a visible name out (it fades instead); the rest follow in draw order. Without a fade there is
  // one pass in draw order, as before.
  const placer = new LabelPlacer()
  for (const p of input.settlementLabels) placer.place(p.cx, p.cy + p.h / 2, p.w, p.h, true)
  const nameOk = nameOkScratch
  const thoughtOk = thoughtOkScratch
  const nameAlpha = nameAlphaScratch
  const thoughtAlpha = thoughtAlphaScratch
  const anchorX = anchorXScratch
  const anchorY = anchorYScratch
  // Read once per candidate, before any pass runs: a fade.set in pass 0 can drop a label below visible,
  // and re-reading it in pass 1 would place that candidate twice and advance its fade twice.
  const sticky = stickyScratch
  for (let c = 0; c < nc; c++) {
    const id = orgs[next[c]].id
    sticky[c] = fade !== undefined && (fade.visible(id) || fade.visible(thoughtKeyOf(id))) ? 1 : 0
  }
  for (let pass = fade ? 0 : 1; pass < 2; pass++) {
    for (let c = 0; c < nc; c++) {
      const j = next[c]
      const org = orgs[j]
      const mask = flags[j]
      if (mask === WORK) {
        // A pose alone has no label to place; whatever label it had fades out with the others.
        nameOk[c] = 0
        thoughtOk[c] = 0
        nameAlpha[c] = 0
        thoughtAlpha[c] = 0
        continue
      }
      const thoughtKey = thoughtKeyOf(org.id)
      if ((pass === 0) !== (sticky[c] === 1)) continue
      const isSelected = org.id === selectedId
      // The lift above the figure eases with vitals rather than snapping when one dips under a threshold.
      const vital = isSelected ? 0 : Math.min(org.energy, org.hydration, org.health)
      const lift = 2 + 8 * Math.min(1, Math.max(0, (LIFT_CLEAR_AT - vital) / (LIFT_CLEAR_AT - LIFT_FULL_AT)))
      const labelX = figureCentreX(people.px[j])
      const labelY = figureHeadTop(people.py[j], resolveAgeStage(org)) - lift
      anchorX[c] = labelX
      anchorY[c] = labelY
      const nameFits =
        (mask & NAME) !== 0 &&
        placer.place(labelX, labelY, labelWidth(org.name, isSelected ? 9 : 7), 8, isSelected)
      const thoughtFits =
        (mask & THOUGHT) !== 0 &&
        placer.place(labelX, labelY - (nameFits ? 8 : 0), labelWidth(org.thought ?? '', 7), 8, isSelected)
      nameOk[c] = nameFits ? 1 : 0
      thoughtOk[c] = thoughtFits ? 1 : 0
      if (fade) {
        nameAlpha[c] = fade.set(
          org.id,
          nameFits,
          nameFits
            ? { text: org.name, x: labelX, y: labelY, style: isSelected ? 'nameSelected' : 'name' }
            : undefined,
        )
        thoughtAlpha[c] = fade.set(
          thoughtKey,
          thoughtFits,
          thoughtFits
            ? {
                text: org.thought ?? '',
                x: labelX,
                y: labelY - (nameFits ? 8 : 0),
                style: isSelected ? 'thoughtSelected' : 'thought',
              }
            : undefined,
        )
      }
    }
  }
  if (fade === undefined) {
    // No presence to read: a label is at full strength when it is placed.
    nameAlpha.fill(1, 0, nc)
    thoughtAlpha.fill(1, 0, nc)
  }

  // Back to front, the order the placer should claim space in.
  for (let c = 0; c < nc; c++) {
    const j = next[c]
    const org = orgs[j]
    const mask = flags[j]
    const alpha = isFocused(org, focus) ? 1 : 0.12
    anchor(ctx, people.px[j], people.py[j])

    if (mask & WORK) {
      // The 3D figures swing a tool of their own.
      unanchor(ctx)
      const activity =
        (people.labelFlags?.[j] ?? 0) & LABEL_CREW
          ? 'build'
          : workActivity(org.thought ?? '', now - people.step.movedAt[j] <= 120)
      const poseY = people.py[j] + poseLift(activity, HUMAN_HEIGHT[resolveAgeStage(org)])
      const styled = eraWork(
        ctx,
        activity,
        input.eras?.[org.lineage_id],
        people.px[j],
        poseY,
        people.step.flipped[j] === 1,
        now,
        people.phase[j],
        alpha,
      )
      if (!styled && poses && isFastPose(activity))
        emitWorkPose(
          poses,
          activity,
          people.px[j],
          poseY,
          people.step.flipped[j] === 1,
          now,
          people.phase[j],
          alpha,
        )
      else if (!styled) {
        ctx.globalAlpha = alpha
        drawWorkActivity(
          ctx,
          activity,
          people.px[j],
          poseY,
          people.step.flipped[j] === 1,
          now,
          people.phase[j],
        )
      }
      // A person with only a pose to draw has nothing to place.
      if (mask === WORK) continue
      anchor(ctx, people.px[j], people.py[j])
    }

    ctx.globalAlpha = alpha
    const isSelected = org.id === selectedId
    const nameAlphaZoom = isSelected ? 1 : zoomAlpha
    const px = people.px[j]
    const py = people.py[j]
    const spriteTop = figureHeadTop(py, resolveAgeStage(org))

    if (mask & GLYPH_CELEBRATE) drawCelebrationGlyph(ctx, px, spriteTop, now, prayerSeed(org.id))
    else if (mask & GLYPH_PRAY) drawPrayingGlyph(ctx, px, spriteTop, now, prayerSeed(org.id))

    // Names and thoughts that would sit on top of another label were left out in the placement pass; the
    // selected person's always show. A label that is leaving keeps the place it was drawn at.
    const labelX = anchorX[c]
    const labelY = anchorY[c]
    const nameShown = nameOk[c] === 1
    const thoughtShown = thoughtOk[c] === 1
    const nameFade = nameAlpha[c]
    const thoughtFade = thoughtAlpha[c]

    if (nameShown) {
      if (names)
        names.text(
          org.name,
          labelX,
          labelY,
          isSelected ? 'nameSelected' : 'name',
          alpha * nameAlphaZoom * nameFade,
          j,
        )
      else {
        ctx.font = isSelected ? 'bold 9px monospace' : '7px monospace'
        ctx.textAlign = 'center'
        ctx.textBaseline = 'bottom'
        ctx.lineWidth = 3
        ctx.strokeStyle = 'rgba(0,0,0,0.85)'
        ctx.globalAlpha = alpha * nameAlphaZoom * nameFade
        ctx.strokeText(org.name, labelX, labelY)
        ctx.fillStyle = isSelected ? '#ffffff' : 'rgba(255,255,255,0.95)'
        ctx.fillText(org.name, labelX, labelY)
        ctx.globalAlpha = alpha
      }
    } else if (fade && nameFade > 0) {
      const held = fade.dataOf(org.id)
      if (held) drawHeldLabel(ctx, names, held, alpha * nameAlphaZoom * nameFade)
    }
    if (thoughtShown) {
      const thoughtY = labelY - (nameShown ? 8 : 0)
      if (names)
        names.text(
          org.thought ?? '',
          labelX,
          thoughtY,
          isSelected ? 'thoughtSelected' : 'thought',
          alpha * thoughtFade,
          j,
        )
      else {
        ctx.font = '7px monospace'
        ctx.textAlign = 'center'
        ctx.textBaseline = 'bottom'
        ctx.lineWidth = 2.5
        ctx.strokeStyle = 'rgba(0,0,0,0.85)'
        ctx.globalAlpha = alpha * thoughtFade
        ctx.strokeText(org.thought, labelX, thoughtY)
        ctx.fillStyle = isSelected ? 'rgba(180,220,255,1)' : 'rgba(180,220,255,0.9)'
        ctx.fillText(org.thought, labelX, thoughtY)
        ctx.globalAlpha = alpha
      }
    } else if (fade && thoughtFade > 0) {
      const held = fade.dataOf(thoughtKeyOf(org.id))
      if (held) drawHeldLabel(ctx, names, held, alpha * thoughtFade)
    }
  }

  // Labels that nobody asked about this paint (the person left the screen, or no longer has a name to show)
  // fade out where they were.
  if (fade) {
    fade.leaving((_key, held, a) => {
      const isName = held.style === 'name' || held.style === 'nameSelected'
      drawHeldLabel(ctx, names, held, isName ? a * zoomAlpha : a)
    })
  }
  ctx.globalAlpha = 1
}

/**
 * A name sits 2px above the head, and 10px when the person's lowest vital (energy, hydration, health) is low enough to
 * show it. The lift eases between the two across vitals from `LIFT_CLEAR_AT` down to `LIFT_FULL_AT`, so a dip past a
 * threshold does not snap the label up and down.
 */
const LIFT_CLEAR_AT = 0.3
const LIFT_FULL_AT = 0.22

/** The presence key of a person's thought (their name is keyed by the id itself). */
function thoughtKeyOf(id: string): string {
  return `thought ${id}`
}

/** Draws a label that is fading out where it was last shown. */
function drawHeldLabel(
  ctx: CanvasRenderingContext2D,
  names: NameSink | undefined,
  held: HeldLabel,
  alpha: number,
): void {
  if (names) {
    names.text(held.text, held.x, held.y, held.style, alpha, -1)
    return
  }
  const selected = held.style === 'nameSelected' || held.style === 'thoughtSelected'
  const isName = held.style === 'name' || held.style === 'nameSelected'
  ctx.font = isName ? (selected ? 'bold 9px monospace' : '7px monospace') : '7px monospace'
  ctx.textAlign = 'center'
  ctx.textBaseline = 'bottom'
  ctx.lineWidth = isName ? 3 : 2.5
  ctx.strokeStyle = 'rgba(0,0,0,0.85)'
  ctx.globalAlpha = alpha
  ctx.strokeText(held.text, held.x, held.y)
  ctx.fillStyle = isName
    ? selected
      ? '#ffffff'
      : 'rgba(255,255,255,0.95)'
    : selected
      ? 'rgba(180,220,255,1)'
      : 'rgba(180,220,255,0.9)'
  ctx.fillText(held.text, held.x, held.y)
}
