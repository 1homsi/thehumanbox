import { exposeLayer } from '../../voxel/bridge'
import { anchor, hover, unanchor, travel, flatOnly } from '../../voxel/anchors'
import { VillageScenes } from './village-scenes'
import { SPRITE_UNTEXTURED, SpriteLayer, TextLayer } from 'xipjs'
import { TILE } from '../../../model/palette'
import { drawTradeNetwork2D } from '../../base-parts/trade-network'
import { drawShuttle } from '../../roads'
import { drawCart, drawTrain, trainStyle } from '../../era-traffic'
import { eraTier } from '../../../model/era-tier'
import { lineageLife } from '../../../../shared/lineageEras'
import { paintPeopleLabels, type HeldLabel, type PeopleLabelSource } from '../people/people-labels'
import { PeopleNameLayer } from '../people/people-names'
import { atmosphereTints, precipitating, writePrecipitation, type Tint } from './atmosphere'
import { atlasId, makeCanvas } from './atlas-host'
import { packRgba } from './color'
import type { CfFrame } from './frame'
import { GlyphSet } from './glyph-atlas'
import { HeatGrid, type HeatSettings } from './heatmap'
import type { RenderHost } from './host'
import { paintCarcasses } from './paint-carcasses'
import { paintEffects } from './paint-effects'
import { paintPower } from './paint-power'
import { paintEraFlourish } from './paint-era-flourish'
import { EraWatch } from '../../../model/era-flourish'
import { paintArtworks } from './paint-artworks'
import { paintNationBorders } from './paint-nations'
import { paintTownBanners } from './paint-banners'
import {
  paintClouds,
  paintFireGlow,
  paintLines,
  paintOwners,
  paintTerritoryBorders,
  paintWaterShimmer,
  paintWaterStars,
} from './paint-ground'
import { occupiedHomes, paintChimneySmoke } from './chimney-smoke'
import { paintDew, dewLevel } from './dew'
import { paintFallingBlossoms } from './falling-blossoms'
import { paintFallingLeaves } from './falling-leaves'
import { paintCampfireSparks, paintEmbers } from './embers'
import { paintEruption } from './eruption'
import { paintGroundSnow, snowCover } from './ground-snow'
import { paintFloodFront } from './flood-front'
import { paintSkyFlyers } from './sky-flyers'
import { iceCover, paintGroundIce } from './ground-ice'
import { paintPlagueHaze } from './plague-haze'
import { ANIMAL_DUST, FootstepDust } from './footstep-dust'
import { zoomDetailLevel } from '../../character-visuals'
import { paintTornado, tornadoAt } from './tornado'
import { vegetationSeason } from '../../landscape-style'
import { terrainSeason } from '../../terrain-season'
import { paintHud } from './paint-hud'
import { LabelPresence } from '../../label-presence'
import type { PlacedLabel } from '../../settlement-labels'
import { paintFireflies } from './fireflies'
import { nightLevel, paintStars } from './night-sky'
import { SpriteRecorder } from './recorder'
import { ShapeAtlas } from './shape-atlas'
import {
  lightningFlash,
  paintBolt,
  paintPuddles,
  paintSplashes,
  strikeAt,
  wetnessOf,
  type StrikeView,
} from './weather-fx'

/**
 * Draw order of what this renderer adds. The rest of the map: ground detail 2.5 to 5.6, then
 * these, land use 15, huts and buildings 18 to 20, animals 29 to 31, people 39 to 41.5.
 * The tint sits above the ground (terrain, shore, trees, mountains) and under everything built
 * or alive, as the canvas painter laid it.
 */
export const Z = {
  tint: 5,
  precip: 6,
  heat: 10,
  groundStatic: 11,
  groundStill: 11.25,
  ground: 12,
  roads: 15,
  traffic: 25,
  smoke: 25.5,
  labels: 45,
  effects: 50,
  hud: 60,
} as const

export interface SectionTimes {
  atmosphere: number
  heat: number
  ground: number
  roads: number
  effects: number
  hud: number
  total: number
}

export interface UpdateResult {
  times: SectionTimes
  sprites: number
  heatRebuilt: boolean
  unsupported: Record<string, number>
}

/** What the renderer needs besides the world: the people layer, for names and work poses. */
export interface OverlayExtras {
  people: PeopleLabelSource | null
  selectedId: string | null
}

/** The ground effects are rewritten at most this often when nothing else changed. */
const GROUND_INTERVAL_MS = 66
/**
 * The still ground (puddles, snow, shore ice) is drawn over the view widened out to blocks of this
 * many tiles, so panning a little reuses it instead of drawing it all again.
 */
const STILL_BLOCK = 32
/** Time-driven overlay layers need at most 15 updates per second. */
const ANIMATED_SECTION_INTERVAL_MS = 66
/** While a label fades, the labels repaint at this interval (about 60 times a second). */
const FADE_FRAME_MS = 16
/** The heat map follows new world data at most this often (a setting change is shown at once). */
const HEAT_INTERVAL_MS = 500

const ZERO_TIMES = (): SectionTimes => ({
  atmosphere: 0,
  heat: 0,
  ground: 0,
  roads: 0,
  effects: 0,
  hud: 0,
  total: 0,
})

/**
 * The non-sprite world visuals on xipjs: owns the SpriteLayers, atlases and
 * recorders, and `update()` rewrites them from a frame of world data. No React and no GPU of its
 * own: it talks to the engine through a `RenderHost`.
 */
export class CfOverlayRenderer {
  private readonly village = new VillageScenes()
  readonly shapes: ShapeAtlas
  readonly glyphs: GlyphSet
  private readonly heat: HeatGrid
  private readonly heatCanvas: HTMLCanvasElement
  private readonly heatId = atlasId('heat')
  private readonly heatLayer: SpriteLayer
  private heatShown = false
  private readonly layers: SpriteLayer[] = []
  private readonly tintLayer: SpriteLayer
  private readonly precipLayer: SpriteLayer
  private readonly groundStatic: SpriteRecorder
  /** Ground that holds still between changes of weather, season or tiles: puddles, snow, shore ice. */
  private readonly groundStill: SpriteRecorder
  private readonly ground: SpriteRecorder
  private readonly roads: SpriteRecorder
  private readonly traffic: SpriteRecorder
  private readonly smoke: SpriteRecorder
  private readonly labels: SpriteRecorder
  /** Names and thoughts: text runs above the people (see `PeopleNameLayer`). */
  private readonly names: PeopleNameLayer
  private readonly effects: SpriteRecorder
  private readonly hud: SpriteRecorder
  private readonly contestedScratch: Uint16Array
  private contestedTiles: number[] = []
  /** The settings and world frame the heat map was last computed for, and when (see `updateHeat`). */
  private heatSettings = ''
  private heatFrame = -1
  private heatAt = -Infinity
  private heatPending = false
  private staticKey = ''
  /** The structure grid revision and array the outline was last drawn from (see `updateTerritoryBorders`). */
  private outlineRevision = -2
  private outlineStructure: unknown = null
  private territoryRef: unknown = null
  private nationsRef: unknown = null
  private contestedKey = ''
  private groundKey = ''
  private stillKey = ''
  private stillTiles: unknown = null
  private groundFlags: unknown = null
  private groundAt = -Infinity
  private atmosphereKey = ''
  private roadsKey = ''
  private trafficKey = ''
  private smokeKey = ''
  private effectsKey = ''
  private hudKey = ''
  private labelsKey = ''
  private labelsPeople: PeopleLabelSource | null = null
  private settlementLabels: ReturnType<typeof paintHud>['labels'] = []
  /** Opacity of each name and thought between paints, so they fade rather than pop (see `LabelPresence`). */
  private readonly peopleFade = new LabelPresence<HeldLabel>()
  private readonly settlementFade = new LabelPresence<PlacedLabel>()
  /** Whether a label was part-way through a fade at the last paint: such labels repaint every frame until done. */
  private labelsFading = false
  private hudFading = false
  /** Tribes that entered a new era, marked on the map for a while. */
  private readonly eraWatch = new EraWatch()
  private readonly dust = new FootstepDust()
  private readonly animalDust = new FootstepDust(ANIMAL_DUST)
  lastResult: UpdateResult = { times: ZERO_TIMES(), sprites: 0, heatRebuilt: false, unsupported: {} }

  private readonly host: RenderHost
  readonly gridWidth: number
  readonly gridHeight: number

  constructor(host: RenderHost, gridWidth: number, gridHeight: number) {
    this.host = host
    this.gridWidth = gridWidth
    this.gridHeight = gridHeight
    this.shapes = new ShapeAtlas(host)
    this.glyphs = new GlyphSet(host)
    this.heat = new HeatGrid(gridWidth, gridHeight)
    this.contestedScratch = new Uint16Array(gridWidth * gridHeight)
    const shape = (z: number) =>
      this.addLayer(
        new SpriteLayer({
          atlases: [this.shapes.layerAtlas()],
          zIndex: z,
          // Whole pixels, like every sprite: a 128-texel disc or ring shrunk with smooth sampling came out
          // as a soft blurred blob (puddles, ripples, smoke, dust).
          sampling: 'nearest',
          capacity: 512,
        }),
      )
    const text = (z: number) =>
      this.addLayer(
        new SpriteLayer({
          atlases: this.glyphs.layerAtlases(),
          zIndex: z + 0.5,
          sampling: 'linear',
          capacity: 256,
        }),
      )
    // The heat map is a 1 px per tile canvas stretched over the world, nearest-sampled: crisp tile
    // squares, and (unlike a TileLayer) drawn above the trees and below the buildings.
    this.heatCanvas = makeCanvas(gridWidth, gridHeight)
    host.register(this.heatId, this.heatCanvas)
    this.heatLayer = this.addLayer(
      new SpriteLayer({
        atlases: [
          { dynamicSrc: this.heatId, frameWidth: gridWidth, frameHeight: gridHeight, frameColumns: 1 },
        ],
        zIndex: Z.heat,
        sampling: 'nearest',
        capacity: 1,
        visible: false,
      }),
    )
    this.heatLayer.add(
      (gridWidth * TILE) / 2,
      (gridHeight * TILE) / 2,
      gridWidth * TILE,
      gridHeight * TILE,
      0,
    )
    this.tintLayer = shape(Z.tint)
    this.precipLayer = shape(Z.precip)
    this.groundStatic = new SpriteRecorder(
      shape(Z.groundStatic),
      text(Z.groundStatic),
      this.shapes,
      this.glyphs,
    )
    this.groundStill = new SpriteRecorder(shape(Z.groundStill), text(Z.groundStill), this.shapes, this.glyphs)
    this.ground = new SpriteRecorder(shape(Z.ground), text(Z.ground), this.shapes, this.glyphs)
    this.roads = new SpriteRecorder(shape(Z.roads), text(Z.roads), this.shapes, this.glyphs)
    this.traffic = new SpriteRecorder(shape(Z.traffic), text(Z.traffic), this.shapes, this.glyphs)
    this.smoke = new SpriteRecorder(shape(Z.smoke), text(Z.smoke), this.shapes, this.glyphs)
    this.labels = new SpriteRecorder(shape(Z.labels), text(Z.labels), this.shapes, this.glyphs)
    // Just above the label glyphs (zIndex + 0.5), so the names sit over the poses and prayer marks.
    const names = new TextLayer({ zIndex: Z.labels + 0.6 })
    this.host.addTextLayer(names)
    this.names = new PeopleNameLayer(names)
    this.effects = new SpriteRecorder(shape(Z.effects), text(Z.effects), this.shapes, this.glyphs)
    this.hud = new SpriteRecorder(shape(Z.hud), text(Z.hud), this.shapes, this.glyphs)
    const named: Record<string, SpriteRecorder> = {
      still: this.groundStill,
      borders: this.groundStatic,
      ground: this.ground,
      lanes: this.roads,
      traffic: this.traffic,
      smoke: this.smoke,
      poses: this.labels,
      effects: this.effects,
      hud: this.hud,
    }
    for (const [name, r] of Object.entries(named)) {
      this.hide.push(
        exposeLayer(`fx-${name}`, r.shapeSprites, () => this.shapes.bakes, r.shapeAnchors),
        exposeLayer(`fx-${name}-text`, r.textSprites, () => this.glyphs.bakes, r.textAnchors),
      )
    }
  }

  /** Takes this renderer's layers back from the 3D close-up. */
  private readonly hide: (() => void)[] = []

  private addLayer(layer: SpriteLayer): SpriteLayer {
    this.layers.push(layer)
    this.host.addLayer(layer)
    return layer
  }

  /** Sprites currently submitted to the engine across every layer this renderer owns. */
  get spriteCount(): number {
    let n = 0
    for (const l of this.layers) n += l.count
    return n
  }

  dispose(): void {
    for (const hide of this.hide) hide()
    for (const l of this.layers) this.host.removeLayer(l)
    this.host.removeTextLayer(this.names.layer)
    this.host.unregister(this.heatId)
    this.shapes.dispose()
    this.glyphs.dispose()
  }

  /** Rewrite every layer from this frame's world. */
  update(f: CfFrame, extras: OverlayExtras = { people: null, selectedId: null }): UpdateResult {
    const times = ZERO_TIMES()
    const t0 = performance.now()
    let mark = t0
    const lap = (k: keyof SectionTimes) => {
      const now = performance.now()
      times[k] += now - mark
      mark = now
    }

    const { c0, c1, r0, r1 } = f.bounds
    const viewKey = [
      c0,
      c1,
      r0,
      r1,
      f.ox,
      f.oy,
      f.cam.x,
      f.cam.y,
      f.zoom,
      f.dpr,
      f.viewport.w,
      f.viewport.h,
      f.W,
      f.H,
    ].join('|')
    const frameKey = `${f.world.frame_id}|${viewKey}`
    const animatedKey = `${frameKey}|${Math.floor(f.t / ANIMATED_SECTION_INTERVAL_MS)}`

    const atmosphereKey = `${f.world.frame_id}|${Math.floor(f.t / ANIMATED_SECTION_INTERVAL_MS)}|${f.W}|${f.H}`
    if (atmosphereKey !== this.atmosphereKey) {
      this.atmosphereKey = atmosphereKey
      this.updateAtmosphere(f)
    }
    lap('atmosphere')

    const heatRebuilt = this.updateHeat(f)
    lap('heat')

    this.updateStillGround(f)

    // Ground effects: clouds, lines, water glints and fire light. They drift slowly, so they are
    // rewritten about 15 times a second, at once when the view or the settings change.
    const gv = { zoom: f.zoom, dpr: f.dpr }
    // The small effects (sea sparkle, mist, birds, petals, leaves, fireflies) are for close zoom: at the
    // overview they read as clutter over the whole map, so they are not drawn there.
    const detailed = zoomDetailLevel(f.zoom) !== 'overview'
    const groundKey = `${c0},${c1},${r0},${r1}|${f.zoom}|${f.world.frame_id}`
    if (
      groundKey !== this.groundKey ||
      f.viewFlags !== this.groundFlags ||
      f.t - this.groundAt >= GROUND_INTERVAL_MS
    ) {
      this.groundKey = groundKey
      this.groundFlags = f.viewFlags
      this.groundAt = f.t
      this.ground.begin(gv)
      const ground = this.ground.asContext()
      paintClouds(ground, f)
      paintLines(ground, f)
      if (detailed) paintWaterStars(ground, f)
      if (detailed) paintWaterShimmer(ground, f)
      paintPlagueHaze(ground, f.organisms, f.bounds, f.ox, f.oy, f.t)
      const vents = { ...f.bounds, ox: f.ox, oy: f.oy }
      flatOnly(ground)
      paintEruption(
        ground,
        f.world.grid.tiles,
        f.world.grid.biomes,
        vents,
        f.t,
        !f.world.is_day,
        f.world.volcanoes,
      )
      unanchor(ground)
      const floodView = { ...f.bounds, ox: f.ox, oy: f.oy }
      paintFloodFront(ground, f.world.grid.tiles, floodView, f.t)
      paintFireGlow(ground, f)
      const emberView = { ...f.bounds, ox: f.ox, oy: f.oy }
      paintEmbers(ground, f.world.grid.fire_intensity, emberView, f.t, f.world.grid.fire_hot)
      paintCampfireSparks(ground, f.world.grid.tiles, emberView, f.t)
      // Stars are 2 px marks: zoomed out to the whole map they shrink to a speckle over everything (#883).
      if (detailed) paintStars(ground, f.bounds, f.ox, f.oy, f.t, nightLevel(f.world))
      const { c0, c1, r0, r1 } = f.bounds
      const win = { x0: c0, y0: r0, x1: c1, y1: r1 }
      hover(ground, 3)
      if (extras.people) this.dust.observeSlots(extras.people, f.t, win)
      this.dust.paint(ground, f.ox, f.oy, f.t)
      const animals = f.world.viewport_animals ?? f.world.animals ?? []
      this.animalDust.observe(
        animals.map((a) => ({ id: String(a.id), x: a.x, y: a.y })),
        f.t,
        win,
      )
      this.animalDust.paint(ground, f.ox, f.oy, f.t)
      hover(ground, 14)
      if (detailed && vegetationSeason(terrainSeason(f.world)) === 'autumn') {
        const { c0, c1, r0, r1 } = f.bounds
        paintFallingLeaves(
          ground,
          { x0: (c0 - f.ox) * TILE, y0: (r0 - f.oy) * TILE, x1: (c1 - f.ox) * TILE, y1: (r1 - f.oy) * TILE },
          f.t,
          1,
        )
      }
      if (detailed && vegetationSeason(terrainSeason(f.world)) === 'spring') {
        const { c0, c1, r0, r1 } = f.bounds
        paintFallingBlossoms(
          ground,
          { x0: (c0 - f.ox) * TILE, y0: (r0 - f.oy) * TILE, x1: (c1 - f.ox) * TILE, y1: (r1 - f.oy) * TILE },
          f.t,
          1,
        )
      }
      unanchor(ground)
      const dew = dewLevel(f.world)
      if (dew > 0 && vegetationSeason(terrainSeason(f.world)) !== 'winter') {
        paintDew(ground, f.bounds, f.ox, f.oy, f.t, dew, f.world.grid.tiles)
      }
      const night = nightLevel(f.world)
      if (detailed && night > 0 && vegetationSeason(terrainSeason(f.world)) === 'summer') {
        hover(ground, 9)
        paintFireflies(ground, f.bounds, f.ox, f.oy, f.t, night, f.world.grid.tiles)
        unanchor(ground)
      }
      this.paintContested(ground, f)
      this.ground.end()
    }
    this.updateTerritoryBorders(f)
    lap('ground')

    // Trade roads, and the railway track the tribes laid along them (the road layer draws the track).
    const showTrade = f.viewFlags.tradeRoutes
    const roadsKey = `${animatedKey}|${showTrade ? 1 : 0}`
    if (roadsKey !== this.roadsKey) {
      this.roadsKey = roadsKey
      this.roads.begin(gv)
      if (showTrade) {
        drawTradeNetwork2D(this.roads.asContext(), f.world, f.bounds, f.t, 'roads')
      }
      // Artworks lie on the ground where their makers stood: under the buildings and the people.
      paintArtworks(this.roads.asContext(), f)
      // Remains of prey lie on the ground too, under the buildings and the people.
      paintCarcasses(this.roads.asContext(), f)
      paintTownBanners(this.roads.asContext(), f)
      this.roads.end()
    }
    // Caravans travel the roads at every zoom; the trade roads and rails above show only with the lens.
    if (animatedKey !== this.trafficKey) {
      this.trafficKey = animatedKey
      this.traffic.begin(gv)
      drawTradeNetwork2D(this.traffic.asContext(), f.world, f.bounds, f.t, 'caravans')
      this.paintTrains(this.traffic.asContext(), f)
      this.traffic.end()
    }
    const homes =
      animatedKey !== this.smokeKey && f.zoom >= 1.2
        ? occupiedHomes(f.world.buildings, f.organisms)
        : undefined
    if (animatedKey !== this.smokeKey) {
      this.smokeKey = animatedKey
      this.smoke.begin(gv)
      paintChimneySmoke(this.smoke.asContext(), f.bounds, f.ox, f.oy, f.world.buildings, f.t, homes)
      this.smoke.end()
    }
    lap('roads')

    this.eraWatch.update(f.world)
    if (animatedKey !== this.effectsKey) {
      this.effectsKey = animatedKey
      this.effects.begin(gv)
      paintEffects(this.effects.asContext(), f)
      this.village.paint(this.effects.asContext(), f, homes)
      paintPower(this.effects.asContext(), f)
      if (f.viewFlags.owners) paintOwners(this.effects.asContext(), f)
      paintEraFlourish(this.effects.asContext(), f, this.eraWatch.active(f.world.tick))
      this.paintWeather(this.effects.asContext(), f)
      hover(this.effects, 46)
      if (detailed) paintSkyFlyers(this.effects.asContext(), f)
      this.effects.end()
    }
    lap('effects')

    const hudKey = `${animatedKey}|${f.viewFlags.grid ? 1 : 0}|${f.viewFlags.hideUI ? 1 : 0}|${this.hudFading ? Math.floor(f.t / FADE_FRAME_MS) : ''}`
    if (hudKey !== this.hudKey) {
      this.hudKey = hudKey
      this.hud.begin(gv)
      const hud = paintHud(this.hud.asContext(), f, { grid: f.viewFlags.grid, fade: this.settlementFade })
      this.settlementLabels = hud.labels
      this.hudFading = this.settlementFade.fading
      this.hud.end()
    }
    const settlementLabels = this.settlementLabels

    // Names, thoughts, work poses and prayer glyphs go above the people; town names claim space first.
    this.names.follow(extras.people)
    const labelsKey = `${animatedKey}|${extras.selectedId ?? ''}|${f.focus}|${f.viewFlags.names ? 1 : 0}|${f.viewFlags.thoughts ? 1 : 0}|${f.viewFlags.hideUI ? 1 : 0}|${this.labelsFading ? Math.floor(f.t / FADE_FRAME_MS) : ''}`
    if (labelsKey !== this.labelsKey || extras.people !== this.labelsPeople) {
      this.labelsKey = labelsKey
      this.labelsPeople = extras.people
      this.labels.begin(gv)
      this.names.begin()
      if (extras.people) {
        paintPeopleLabels(this.labels.asContext(), {
          names: this.names,
          people: extras.people,
          eras: lineageLife(f.world),
          selectedId: extras.selectedId,
          focus: f.focus,
          viewFlags: f.viewFlags,
          zoom: f.zoom,
          now: f.t,
          prayers: f.world.prayers,
          vehicles: f.world.vehicles,
          settlementLabels,
          window: f.bounds,
          ox: f.ox,
          oy: f.oy,
          poses: this.labels,
          fade: this.peopleFade,
        })
      }
      this.labelsFading = this.peopleFade.fading
      this.names.end()
      this.labels.end()
    }
    lap('hud')

    times.total = performance.now() - t0
    const unsupported: Record<string, number> = {}
    for (const r of [
      this.ground,
      this.roads,
      this.traffic,
      this.labels,
      this.effects,
      this.hud,
      this.groundStatic,
      this.groundStill,
    ]) {
      for (const [k, v] of Object.entries(r.stats.unsupported)) unsupported[k] = (unsupported[k] ?? 0) + v
    }
    this.lastResult = { times, sprites: this.spriteCount, heatRebuilt, unsupported }
    this.host.markDirty()
    return this.lastResult
  }

  // ── trains ─────────────────────────────────────────────────────────────────

  /** The trains on the railway lines and the village carts on the roads (`vehicles`), at every zoom. */
  private paintTrains(ctx: CanvasRenderingContext2D, f: CfFrame): void {
    const { world, ox, oy, t, bounds } = f
    for (const v of world.vehicles ?? []) {
      if (v.kind !== 'train' && v.kind !== 'cart' && v.kind !== 'automobile') continue
      const x = (v.x - ox + 0.5) * TILE
      const y = (v.y - oy + 0.5) * TILE
      if (
        v.x - ox < bounds.c0 - 2 ||
        v.x - ox > bounds.c1 + 2 ||
        v.y - oy < bounds.r0 - 2 ||
        v.y - oy > bounds.r1 + 2
      )
        continue
      const heading = v.next ? ([v.next[0] - v.x, v.next[1] - v.y] as const) : null
      const tier = eraTier(v.era)
      const style = trainStyle(tier)
      travel(ctx, {
        kind: v.kind === 'automobile' ? 'bus' : v.kind,
        x,
        y,
        dir: heading ? Math.atan2(heading[1], heading[0]) : 0,
        moving: !!v.sailing,
        loaded: (v.cargo ?? 0) > 0,
        ...(v.kind === 'train' && {
          paint: style.engine,
          load: style.car,
          trim: style.trim,
          steam: tier < 6,
        }),
      })
      if (v.kind === 'automobile') drawShuttle(ctx, x, y, heading)
      else if (v.kind === 'cart') drawCart(ctx, x, y, heading, (v.cargo ?? 0) > 0, !!v.sailing, t)
      else drawTrain(ctx, x, y, heading, tier, !!v.sailing, t)
    }
    unanchor(ctx)
  }

  // ── atmosphere ─────────────────────────────────────────────────────────────

  /**
   * Season, weather and day/night as translucent quads over the whole map, between the ground and
   * everything built or alive (so a night darkens the land but not the people on it), plus rain
   * and snow.
   */
  private updateAtmosphere(f: CfFrame): void {
    const { world, t, W, H } = f
    const tints = atmosphereTints(world, t)
    this.tintLayer.clear()
    for (const tint of tints) this.addTint(tint, W, H)
    const flash = lightningFlash(world, t, this.viewOf(f))
    if (flash > 0) this.addTint({ r: 226, g: 236, b: 255, a: 0.34 * flash }, W, H)
    this.tintLayer.touch()
    if (precipitating(world)) writePrecipitation(this.precipLayer, world, t, W, H)
    else if (this.precipLayer.count > 0) {
      this.precipLayer.clear()
      this.precipLayer.touch()
    }
  }

  /** The camera's view in painter coordinates (grid px, origin removed). */
  private viewOf(f: CfFrame): StrikeView {
    const zoom = Math.max(0.01, f.zoom)
    return {
      cx: f.cam.x - f.ox * TILE,
      cy: f.cam.y - f.oy * TILE,
      hw: f.viewport.w / zoom / 2,
      hh: f.viewport.h / zoom / 2,
    }
  }

  /** Lightning and rain splashes (the effects layer, drawn each frame). */
  private paintWeather(ctx: CanvasRenderingContext2D, f: CfFrame): void {
    const { world, t } = f
    const kind = world.weather?.kind ?? 'clear'
    const view = this.viewOf(f)
    const intensity = Math.max(0, Math.min(1, world.weather?.intensity ?? 0))
    if (kind === 'storm') {
      const strike = strikeAt(t, intensity, view)
      if (strike) {
        anchor(ctx, strike.x, strike.y)
        paintBolt(ctx, strike, view.cy - view.hh)
      }
      const tornado = tornadoAt(t, intensity, view)
      if (tornado) {
        anchor(ctx, tornado.x, tornado.y)
        paintTornado(ctx, tornado, t)
      }
      unanchor(ctx)
    }
    if (kind === 'rain' || kind === 'storm') {
      const { bounds, ox, oy } = f
      paintSplashes(
        ctx,
        {
          x0: (bounds.c0 - ox) * TILE,
          y0: (bounds.r0 - oy) * TILE,
          x1: (bounds.c1 - ox) * TILE,
          y1: (bounds.r1 - oy) * TILE,
        },
        t,
        intensity,
      )
    }
  }

  private addTint(tint: Tint, W: number, H: number): void {
    if (tint.a <= 0) return
    const layer = this.tintLayer
    // The open sea past the map's edge takes the same light, so the edge never shows as a rectangle.
    const reach = 2 * Math.max(W, H)
    const i = layer.add(W / 2, H / 2, W + 2 * reach, H + 2 * reach)
    layer.color[i] = packRgba(tint.r, tint.g, tint.b, tint.a)
    layer.flags[i] = SPRITE_UNTEXTURED
  }

  // ── heat map ───────────────────────────────────────────────────────────────

  /**
   * Puddles, snow and shore ice change only with the weather, the season, the tiles or the view,
   * not with the clock, so they are drawn again only when one of those moves (the cover levels in
   * steps of a hundredth), over the view widened to whole blocks. Thousands of them on a
   * zoomed-out map were most of the main thread when they were drawn with the animated ground.
   */
  private updateStillGround(f: CfFrame): void {
    const cols = Math.round(f.W / TILE)
    const rows = Math.round(f.H / TILE)
    const block = (v: number) => Math.floor(v / STILL_BLOCK) * STILL_BLOCK
    const win = {
      c0: Math.max(f.ox, block(f.bounds.c0)),
      c1: Math.min(f.ox + cols, block(f.bounds.c1 - 1) + STILL_BLOCK),
      r0: Math.max(f.oy, block(f.bounds.r0)),
      r1: Math.min(f.oy + rows, block(f.bounds.r1 - 1) + STILL_BLOCK),
    }
    const season = terrainSeason(f.world)
    const progress = f.world.season_progress
    // Levels in steps of a hundredth, the same steps the key changes in, so the drawing matches it.
    const wetness = Number(wetnessOf(f.world).toFixed(2))
    // A puddle is a few pixels across: at the whole-map zoom it shrinks to a speck, so none are drawn there.
    const puddles = zoomDetailLevel(f.zoom) !== 'overview'
    const key = [
      puddles ? 1 : 0,
      win.c0,
      win.c1,
      win.r0,
      win.r1,
      f.ox,
      f.oy,
      wetness.toFixed(2),
      snowCover(season, progress).toFixed(2),
      iceCover(season, progress).toFixed(2),
    ].join('|')
    const tiles = f.world.grid.tiles
    if (key === this.stillKey && tiles === this.stillTiles) return
    this.stillKey = key
    this.stillTiles = tiles
    this.groundStill.begin({ zoom: f.zoom, dpr: f.dpr })
    const ctx = this.groundStill.asContext()
    const view = { ...win, ox: f.ox, oy: f.oy }
    paintGroundSnow(ctx, tiles, view, season, progress)
    paintGroundIce(ctx, tiles, view, season, progress)
    if (puddles) paintPuddles(ctx, tiles, view, wetness)
    this.groundStill.end()
  }

  private updateHeat(f: CfFrame): boolean {
    const { world, viewFlags } = f
    const settings: HeatSettings = { overlay: f.overlay, viewFlags, focus: f.focus }
    const g = world.grid
    // A setting change is shown at once. New frames of data (worn paths, claims, the crowd's
    // moods) refresh the map at most every HEAT_INTERVAL_MS: the map is a slow field, and the
    // full-grid recompute and texture upload are the costliest part of it.
    const settingsKey = [
      f.overlay ?? '',
      f.focus,
      viewFlags.territory ? 1 : 0,
      viewFlags.fertility ? 1 : 0,
      viewFlags.hazard ? 1 : 0,
      viewFlags.trails ? 1 : 0,
      g.width,
      g.height,
    ].join('|')
    if (settingsKey === this.heatSettings && world.frame_id === this.heatFrame) {
      this.heatPending = false
      return false
    }
    const changed = settingsKey !== this.heatSettings
    if (!changed && f.t - this.heatAt < HEAT_INTERVAL_MS) {
      // Newer data is waiting: the renderer stays awake until the interval has passed (see `pending`).
      this.heatPending = true
      return false
    }
    this.heatSettings = settingsKey
    this.heatFrame = world.frame_id
    this.heatAt = f.t
    this.heatPending = false
    const shown = this.heat.compute(world, settings, f.organisms)
    this.heatShown = shown > 0
    this.heatLayer.visible = this.heatShown
    if (this.heatShown) {
      const ctx = this.heatCanvas.getContext('2d')
      if (ctx) {
        const image = new ImageData(new Uint8ClampedArray(this.heat.rgba), g.width, g.height)
        ctx.putImageData(image, 0, 0)
        this.host.dirty(this.heatId, 0, 0, g.width, g.height)
      }
    }
    return true
  }

  /** True while a heat map refresh is waiting for its interval, so the overlay loop must keep running. */
  get pending(): boolean {
    return this.heatPending
  }

  /** The contested border pulses white over the tiles two tribes both claim. */
  private paintContested(ctx: CanvasRenderingContext2D, f: CfFrame): void {
    const { world, viewFlags } = f
    if (!viewFlags.territory || !world.territory || world.territory.contested.length === 0) return
    const key = `${world.frame_id}|${f.focus}`
    if (key !== this.contestedKey) {
      this.contestedKey = key
      this.contestedTiles.length = 0
      this.heat.contestedTiles(world, f.ox, f.oy, this.contestedScratch)
      const { width } = this.heat
      for (let i = 0; i < this.contestedScratch.length; i++)
        if (this.contestedScratch[i]) this.contestedTiles.push(i % width, Math.floor(i / width))
    }
    ctx.fillStyle = `rgba(255,255,255,${0.12 + Math.abs(Math.sin(f.t / 420)) * 0.16})`
    for (let i = 0; i < this.contestedTiles.length; i += 2)
      ctx.fillRect(this.contestedTiles[i] * TILE, this.contestedTiles[i + 1] * TILE, TILE, TILE)
  }

  /**
   * Territory borders and, with the structures view, a thin outline on every built-up tile. The outline
   * is redrawn when the structure grid changes (its revision, or a new grid array), not on every
   * simulation frame: the grid is mutated in place and most frames leave it as it was.
   */
  private updateTerritoryBorders(f: CfFrame): void {
    const { world, viewFlags } = f
    const outline = viewFlags.structures && !!world.grid.structure
    const key = `${viewFlags.territory ? 1 : 0}|${f.focus}|${outline ? 1 : 0}`
    // Grids that do not count their revisions are read once per frame, as before.
    const structureRevision = world.grid.structure_revision ?? world.frame_id
    if (
      key === this.staticKey &&
      world.territory === this.territoryRef &&
      world.nations === this.nationsRef
    ) {
      if (
        !outline ||
        (this.outlineRevision === structureRevision && this.outlineStructure === world.grid.structure)
      )
        return
    }
    this.staticKey = key
    this.territoryRef = world.territory
    this.nationsRef = world.nations
    this.outlineRevision = structureRevision
    this.outlineStructure = world.grid.structure ?? null
    this.groundStatic.begin({ zoom: f.zoom, dpr: f.dpr })
    const ctx = this.groundStatic.asContext()
    paintNationBorders(ctx, world)
    if (viewFlags.territory) paintTerritoryBorders(ctx, world, f.focus)
    if (outline) {
      const structure = world.grid.structure!
      ctx.fillStyle = 'rgba(255,210,140,0.7)'
      for (let row = 0; row < structure.length; row++) {
        const r = structure[row]
        if (!r) continue
        for (let col = 0; col < r.length; col++) {
          if (!(r[col] > 0.1)) continue
          const x = col * TILE
          const y = row * TILE
          ctx.fillRect(x, y, TILE, 1)
          ctx.fillRect(x, y + TILE - 1, TILE, 1)
          ctx.fillRect(x, y + 1, 1, TILE - 2)
          ctx.fillRect(x + TILE - 1, y + 1, 1, TILE - 2)
        }
      }
    }
    this.groundStatic.end()
  }
}
