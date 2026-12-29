import { exposeLayer } from '../../voxel/bridge'
import { peopleAtlasVersion } from '../atlas-hooks'
import { useEffect, useMemo, useRef } from 'react'
import { useGame, useSpriteLayer } from 'xipjs'
import type { WorldState } from '../../../../shared/types'
import type { InterpRefs } from '../../../../simulation/useSimulation'
import type { ViewFlags } from '../../../../state/store'
import { lineageDress } from '../../../../shared/lineageEras'
import { zoomDetailLevel } from '../../character-visuals'
import { ruinedBuildingTiles } from '../../base-parts/terrain-scans'
import { useBoatAtlas, useDecalAtlas, useEmoteAtlas, useGlyphAtlas, usePeopleAtlas } from '../atlas-hooks'
import { useSpriteClock, wakeEngine } from '../frame-clock'
import { wakeRenderLoops } from '../render-loop'
import { hoveredPerson, registerPeopleLayer } from '../picking'
import { PeopleSprites } from './people-sprites'
import { DRIFT_TICKS_PER_SECOND } from './people-motion'
import { paceNow } from '../../world-pace'
import { PEOPLE_Z } from './z-order'
import { OccluderMirror, setOccludersClose, walkerAtlases } from '../depth/occluders'
import { HUMAN_ATLAS_CELL } from '../../character-visuals'
import { BOAT_CELL, DECAL_CELL, EMOTE_CELL, GLYPH_CELL } from '../atlas-bake'

interface Props {
  world: WorldState
  interp?: InterpRefs
  selectedOrgId: string | null
  focus: string
  viewFlags: ViewFlags
  rendererPaused: boolean
  cameraStateRef: React.MutableRefObject<{ x: number; y: number; zoom: number }>
}

/**
 * People drawn by four SpriteLayers instead of the canvas painter's
 * `draw_people`. Mount inside `<World>`; renders nothing itself.
 */
export function PeopleSpriteLayers({
  world,
  interp,
  selectedOrgId,
  focus,
  viewFlags,
  rendererPaused,
  cameraStateRef,
}: Props) {
  const engine = useGame()
  const peopleAtlas = usePeopleAtlas()
  const boatAtlas = useBoatAtlas()
  const decalAtlas = useDecalAtlas()
  const glyphAtlas = useGlyphAtlas()
  const emoteAtlas = useEmoteAtlas()

  const bodyAtlases = useMemo(
    () =>
      walkerAtlases([
        { dynamicSrc: peopleAtlas, frameWidth: HUMAN_ATLAS_CELL, frameHeight: HUMAN_ATLAS_CELL },
        { dynamicSrc: boatAtlas, frameWidth: BOAT_CELL.width, frameHeight: BOAT_CELL.height },
      ]),
    [peopleAtlas, boatAtlas],
  )
  const softAtlases = useMemo(
    () => [{ dynamicSrc: decalAtlas, frameWidth: DECAL_CELL, frameHeight: DECAL_CELL }],
    [decalAtlas],
  )
  const overAtlases = useMemo(
    () => [{ dynamicSrc: glyphAtlas, frameWidth: GLYPH_CELL, frameHeight: GLYPH_CELL }],
    [glyphAtlas],
  )
  const emoteAtlases = useMemo(
    () => [{ dynamicSrc: emoteAtlas, frameWidth: EMOTE_CELL, frameHeight: EMOTE_CELL }],
    [emoteAtlas],
  )
  // Nearest keeps the pixel art crisp, the decals and glyphs included: they are pixel shapes too.
  const body = useSpriteLayer({
    atlases: bodyAtlases,
    sortByKey: true,
    zIndex: PEOPLE_Z.body,
    sampling: 'nearest',
  })
  // Unmanned boats and piers: on the water, under the buildings.
  const afloat = useSpriteLayer({
    atlases: bodyAtlases,
    sortByKey: true,
    zIndex: PEOPLE_Z.afloat,
    sampling: 'nearest',
  })
  const soft = useSpriteLayer({ atlases: softAtlases, zIndex: PEOPLE_Z.soft, sampling: 'nearest' })
  const over = useSpriteLayer({ atlases: overAtlases, zIndex: PEOPLE_Z.over, sampling: 'nearest' })

  const emote = useSpriteLayer({ atlases: emoteAtlases, zIndex: PEOPLE_Z.emote, sampling: 'nearest' })

  exposeLayer('people', body, peopleAtlasVersion)
  exposeLayer('afloat', afloat)
  exposeLayer('people-soft', soft)
  exposeLayer('people-over', over)
  exposeLayer('people-emote', emote)
  const sprites = useMemo(
    () => new PeopleSprites({ body, afloat, soft, over, emote }),
    [body, afloat, soft, over, emote],
  )
  const mirror = useMemo(() => new OccluderMirror(body), [body])
  const walkers = useRef(0)

  const ox = world.grid.origin_x ?? 0
  const oy = world.grid.origin_y ?? 0
  const ui = useRef({ selectedOrgId, focus, viewFlags })
  ui.current = { selectedOrgId, focus, viewFlags }
  const lastAnimate = useRef(0)
  const last = useRef<{
    orgs: unknown
    prev: unknown
    ui: unknown
    selected: string | null
    hovered: string | null
    focus: string
    detail: string
    vehicles: unknown
    buildings: unknown
    eras: unknown
  } | null>(null)

  useEffect(() => {
    const pick = (wx: number, wy: number) => sprites.pick(wx, wy)
    const unregister = registerPeopleLayer(pick, {
      get orgs() {
        return sprites.orgs
      },
      get px() {
        return sprites.px
      },
      get py() {
        return sprites.py
      },
      get hidden() {
        return sprites.hidden
      },
      get phase() {
        return sprites.phase
      },
      get step() {
        return sprites.stepState
      },
      get labelFlags() {
        return sprites.labelFlags
      },
      get tileX() {
        return sprites.toX
      },
      get tileY() {
        return sprites.toY
      },
      get ids() {
        return sprites.ids
      },
      get radius() {
        return sprites.bodyRadius
      },
    })
    // Force the next frame to rebuild: the buffer is new.
    last.current = null
    return unregister
  }, [sprites])

  useSpriteClock(interp, world, rendererPaused, (frame) => {
    const w = frame.world
    const zoom = cameraStateRef.current.zoom
    const orgs =
      w.viewport_organisms && w.viewport_organisms.length > 0 ? w.viewport_organisms : (w.organisms ?? [])
    const prevOrgs = frame.prev
      ? frame.prev.viewport_organisms && frame.prev.viewport_organisms.length > 0
        ? frame.prev.viewport_organisms
        : (frame.prev.organisms ?? [])
      : null
    const { selectedOrgId: selected, focus: foc, viewFlags: flags } = ui.current
    const detail = zoomDetailLevel(zoom)
    const hovered = hoveredPerson()
    const l = last.current
    const stale =
      !l ||
      l.orgs !== orgs ||
      l.prev !== prevOrgs ||
      l.ui !== flags ||
      l.selected !== selected ||
      l.hovered !== hovered ||
      l.focus !== foc ||
      l.detail !== detail ||
      l.vehicles !== w.vehicles ||
      l.buildings !== w.buildings ||
      l.eras !== lineageDress(w)
    if (stale) {
      sprites.rebuild({
        orgs,
        prevOrgs,
        selectedId: selected,
        hoveredId: hovered,
        focus: foc,
        viewFlags: flags,
        zoom,
        vehicles: w.vehicles ?? [],
        buildings: w.buildings,
        lineageEras: lineageDress(w),
        governments: w.governments,
        ruinedTiles: ruinedBuildingTiles(w.buildings),
        ox,
        oy,
        clock: (w.tick ?? 0) * 100,
      })
      last.current = {
        orgs,
        prev: prevOrgs,
        ui: flags,
        selected,
        hovered,
        focus: foc,
        detail,
        vehicles: w.vehicles,
        buildings: w.buildings,
        eras: lineageDress(w),
      }
      walkers.current = body.count
    }
    setOccludersClose(detail !== 'overview')
    const mirrored = mirror.sync(walkers.current, oy, detail !== 'overview', stale)
    if (mirrored && !stale) wakeEngine(engine, 30)
    // A quiet world needs no more frames. Only the selected person's turning ring keeps going,
    // and not while the simulation is paused.
    // The clock sleeps until a frame, a camera move or a UI change wakes it.
    if (
      !stale &&
      frame.t >= 1 &&
      !sprites.moving &&
      (frame.settled || (selected === null && !sprites.lively))
    )
      return false
    // Zoomed out, a person moves a few pixels a second: 20 updates a second are as smooth as 60.
    if (!stale && detail === 'overview' && frame.now - lastAnimate.current < 50) return true
    lastAnimate.current = frame.now
    sprites.animate(frame.now, frame.t, paceNow() > DRIFT_TICKS_PER_SECOND)
    wakeEngine(engine, detail === 'overview' ? 20 : 60)
    return true
  })

  // Who is selected, the focus and the view flags are read by the clock from refs.
  useEffect(() => wakeRenderLoops(), [selectedOrgId, focus, viewFlags])

  return null
}
