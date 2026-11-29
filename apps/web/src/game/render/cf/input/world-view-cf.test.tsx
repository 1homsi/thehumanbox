// @vitest-environment happy-dom
import { act, useEffect, type ComponentProps, type ReactNode } from 'react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { WorldState } from '../../../../shared/types'
import { useCameraFocus } from '../../../../state/camera-focus'
import { useUIStore } from '../../../../state/store'
import { TILE } from '../../../model/palette'
import { orgAnimPhase } from '../../draw-helpers'
import { scatterX, scatterY } from '../people/people-motion'
import { WorldView } from '../../WorldView'
import { setWorldGPUForTests } from '../../world-view/gpu'
import { clearSavedCamera, flushSavedCamera } from '../../../model/saved-camera'
import { useWorldReplaced } from '../../../../state/world-replaced'
import { engineHarness, pointer, wheel, type EngineHarness } from '../engine-harness.test-util'

/**
 * The whole map on xipjs, and the 2D fallback: a tap or click on a person selects them,
 * a drag pans and selects nobody. Runs the real WorldView with the real engine
 * (no GPU), so it covers the hook-up in WorldView as well as the controller.
 */

const WIDTH = 16
const HEIGHT = 10

function world(width = WIDTH, height = HEIGHT): WorldState {
  const matrix = (value: number) => Array.from({ length: height }, () => Array(width).fill(value))
  return {
    grid: {
      width,
      height,
      tiles: matrix(1),
      fertility: matrix(0.7),
      structure: matrix(0),
      fire_intensity: matrix(0),
      food_trail: matrix(0),
      water_trail: matrix(0),
      path_trail: matrix(0),
      hazard: matrix(0),
    },
    tick: 100,
    frame_id: 1,
    organisms: [
      {
        id: 'p1',
        name: 'Ada',
        alive: true,
        x: 12.5,
        y: 6.5,
        home_x: 0,
        home_y: 0,
        age: 20,
        max_age: 80,
        sex: 'female',
        lineage_id: 'L0',
        parent_id: '',
        thought: '',
        action: '',
        generation: 1,
        energy: 80,
        hydration: 80,
        health: 100,
        infection: 0,
        carrying: 0,
        carrying_type: 0,
        discoveries: [],
        traits: {},
      },
    ],
    animals: [],
    buildings: [],
    settlements: [],
    is_day: true,
    day_progress: 0.4,
    season: 'abundance',
    season_progress: 0.5,
    lineage_names: {},
    weather: { kind: 'clear', intensity: 0 },
  } as unknown as WorldState
}

function memoryStorage(): Storage {
  const data = new Map<string, string>()
  return {
    get length() {
      return data.size
    },
    clear: () => data.clear(),
    getItem: (key) => data.get(key) ?? null,
    key: (i) => [...data.keys()][i] ?? null,
    removeItem: (key) => void data.delete(key),
    setItem: (key, value) => void data.set(key, String(value)),
  }
}

let harness: EngineHarness | null = null
beforeEach(() => {
  Object.defineProperty(window, 'localStorage', { value: memoryStorage(), configurable: true })
})
afterEach(async () => {
  await harness?.unmount()
  harness = null
  useUIStore.setState({ selectedOrgId: null, followOrgId: null })
  useCameraFocus.setState({ request: null })
  setWorldGPUForTests(null)
  clearSavedCamera()
})

async function open(
  props: Partial<ComponentProps<typeof WorldView>> = {},
  // `frames`: animation frames to run after mounting; `extra`: rendered beside the map, as App does.
  { frames = 8, extra }: { frames?: number; extra?: ReactNode } = {},
) {
  harness = engineHarness()
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(800)
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(500)
  vi.stubGlobal(
    'ImageData',
    class {
      data: Uint8ClampedArray
      constructor(data: Uint8ClampedArray) {
        this.data = data
      }
    },
  )
  await harness.renderRaw(
    <>
      <WorldView world={world()} {...props} />
      {extra}
    </>,
  )
  await harness.frame(frames)
  return harness
}

/** Ask the map to look at a tile, the way a panel does. */
function commandRefFocus(x: number, y: number) {
  act(() => useCameraFocus.getState().focusTile(x, y))
}

/** The camera the map is showing: the engine's own Camera2D, which the controller keeps clamped. */
function probeCamera() {
  const { engine } = (
    window as unknown as {
      __thbCf: {
        engine: {
          ecs: {
            query(type: string): number[]
            getComponent(id: number, type: string): { x: number; y: number; zoom: number }
          }
        }
      }
    }
  ).__thbCf
  const camera = engine.ecs.getComponent(engine.ecs.query('Camera2D')[0], 'Camera2D')
  return { x: camera.x, y: camera.y, zoom: camera.zoom }
}

/** Where the first person is on screen, from the camera the map is showing. */
function personOnScreen(camera: { x: number; y: number; zoom: number }) {
  return {
    x: (12.5 * TILE - camera.x) * camera.zoom + 400,
    y: (6.5 * TILE - camera.y) * camera.zoom + 250,
  }
}

describe('the map on xipjs', () => {
  it('opens on the whole world, on both cameras', async () => {
    const h = await open()
    expect(document.querySelector('.map2d-world canvas')).not.toBeNull()
    const camera = probeCamera()
    expect(camera.x).toBe((WIDTH * TILE) / 2)
    expect(camera.y).toBe((HEIGHT * TILE) / 2)
    expect(camera.zoom).toBeCloseTo(Math.min(800 / (WIDTH * TILE), 500 / (HEIGHT * TILE)) * 0.95, 9)
    void h
  })

  it('a camera-focus request moves the camera once and is not replayed when the map remounts', async () => {
    // Big enough that centring on a far tile is not clamped back to the middle.
    const bigWorld = world(80, 50)
    useCameraFocus.getState().focusTile(60, 10)
    const h = await open({ world: bigWorld })
    await h.frame(6)
    expect(useCameraFocus.getState().request).toBeNull()
    expect(probeCamera().x).toBeGreaterThan((80 * TILE) / 2)
    const looked = probeCamera()
    await h.unmount()
    harness = null
    // Back from a home interior: the map opens where the player was, and the request is not replayed.
    const reopened = await open({ world: bigWorld })
    await reopened.frame(6)
    expect(probeCamera()).toEqual(looked)
  })

  it('a new visit opens where the player left the camera on that world', async () => {
    const bigWorld = world(80, 50)
    const h = await open({ world: bigWorld })
    commandRefFocus(60, 10)
    await h.frame(6)
    const looked = probeCamera()
    expect(looked.x).toBeGreaterThan((80 * TILE) / 2)
    await h.unmount()
    harness = null
    flushSavedCamera()
    const reopened = await open({ world: bigWorld })
    await reopened.frame(6)
    expect(probeCamera()).toEqual(looked)
  })

  it('another world opens whole, not on the view saved for the last one', async () => {
    window.localStorage.setItem('thb-wasm-seed', '1')
    const bigWorld = world(80, 50)
    const h = await open({ world: bigWorld })
    commandRefFocus(60, 10)
    await h.frame(6)
    await h.unmount()
    harness = null
    flushSavedCamera()
    window.localStorage.setItem('thb-wasm-seed', '2')
    const reopened = await open({ world: bigWorld })
    await reopened.frame(6)
    expect(probeCamera().x).toBe((80 * TILE) / 2)
  })

  it('a world swapped in while playing shows whole, and its view is the one remembered', async () => {
    const bigWorld = world(80, 50)
    const h = await open({ world: bigWorld })
    commandRefFocus(60, 10)
    await h.frame(6)
    act(() => useWorldReplaced.getState().bump())
    await h.frame(6)
    expect(probeCamera().x).toBe((80 * TILE) / 2)
    flushSavedCamera()
    expect(JSON.parse(window.localStorage.getItem('thb-map-camera')!).x).toBe((80 * TILE) / 2)
  })

  it('following a person centres the camera on the sprite, the middle of their tile', async () => {
    const bigWorld = world(80, 50)
    bigWorld.organisms[0] = { ...bigWorld.organisms[0], x: 30, y: 20 }
    const h = await open({ world: bigWorld })
    await act(async () => useUIStore.setState({ followOrgId: 'p1' }))
    await h.frame(6)
    const camera = probeCamera()
    const phase = orgAnimPhase('p1')
    expect(camera.x).toBeCloseTo(30.5 * TILE + scatterX(phase), 3)
    expect(camera.y).toBeCloseTo(20.5 * TILE + scatterY(phase), 3)
  })

  it('a tap on a person selects them', async () => {
    const h = await open()
    const camera = probeCamera()
    const at = personOnScreen(camera)
    const canvas = h.canvas()
    canvas.dispatchEvent(pointer('pointerdown', at.x, at.y))
    canvas.dispatchEvent(pointer('pointerup', at.x, at.y))
    await h.frame(2)
    expect(useUIStore.getState().selectedOrgId).toBe('p1')
  })

  it('a tap on empty ground clears the selection', async () => {
    const h = await open()
    useUIStore.setState({ selectedOrgId: 'p1' })
    const canvas = h.canvas()
    canvas.dispatchEvent(pointer('pointerdown', 120, 120))
    canvas.dispatchEvent(pointer('pointerup', 120, 120))
    await h.frame(2)
    expect(useUIStore.getState().selectedOrgId).toBeNull()
  })

  it('a drag over a person pans and does not select them', async () => {
    const h = await open()
    const camera = probeCamera()
    const at = personOnScreen(camera)
    const canvas = h.canvas()
    // Zoomed in, so there is somewhere to pan to.
    canvas.dispatchEvent(wheel(at.x, at.y, -400))
    await h.frame(3)
    const closer = probeCamera()
    const grabbed = personOnScreen(closer)
    canvas.dispatchEvent(pointer('pointerdown', grabbed.x, grabbed.y))
    canvas.dispatchEvent(pointer('pointermove', grabbed.x + 30, grabbed.y + 5))
    canvas.dispatchEvent(pointer('pointerup', grabbed.x + 30, grabbed.y + 5))
    await h.frame(3)
    expect(useUIStore.getState().selectedOrgId).toBeNull()
    expect(probeCamera().x).toBeLessThan(closer.x)
  })
})

describe('placing a tool on the xipjs map', () => {
  it('with a placing tool armed, a mouse drag lays placements along its path and does not pan', async () => {
    const onSandboxApply = vi.fn()
    // Brush 2 spaces placements 3 tiles apart.
    const h = await open({ sandboxArmed: true, sandboxDragPlaces: true, sandboxBrush: 2, onSandboxApply })
    const camera = probeCamera()
    const canvas = h.canvas()
    const screen = (tileX: number, tileY: number) => ({
      x: (tileX * TILE - camera.x) * camera.zoom + 400,
      y: (tileY * TILE - camera.y) * camera.zoom + 250,
    })
    const start = screen(2.5, 2.5)
    const end = screen(13.5, 2.5)
    canvas.dispatchEvent(pointer('pointerdown', start.x, start.y))
    canvas.dispatchEvent(pointer('pointermove', (start.x + end.x) / 2, start.y))
    canvas.dispatchEvent(pointer('pointermove', end.x, end.y))
    canvas.dispatchEvent(pointer('pointerup', end.x, end.y))
    await h.frame(3)
    // Press at 2.5, then every 3 tiles along the row: 2.5, 5.5, 8.5, 11.5 (the last 14.5 is past the drag).
    const xs = onSandboxApply.mock.calls.map(([x]) => x as number)
    expect(xs).toHaveLength(4)
    xs.forEach((x, i) => expect(x).toBeCloseTo(2.5 + 3 * i, 1))
    for (const [, y] of onSandboxApply.mock.calls) expect(y).toBeCloseTo(2.5, 1)
    // The camera did not pan.
    expect(probeCamera().x).toBeCloseTo(camera.x, 6)
    expect(probeCamera().y).toBeCloseTo(camera.y, 6)
  })

  it('a tap applies the armed tool where it landed; a drag pans and applies nothing', async () => {
    const onSandboxApply = vi.fn()
    const h = await open({ sandboxArmed: true, onSandboxApply })
    const camera = probeCamera()
    const canvas = h.canvas()
    // A point of open ground: tile (3, 2) of the 16 x 10 map.
    const at = {
      x: (3.5 * TILE - camera.x) * camera.zoom + 400,
      y: (2.5 * TILE - camera.y) * camera.zoom + 250,
    }
    canvas.dispatchEvent(pointer('pointerdown', at.x, at.y))
    canvas.dispatchEvent(pointer('pointerup', at.x, at.y))
    await h.frame(2)
    expect(onSandboxApply).toHaveBeenCalledOnce()
    const [x, y] = onSandboxApply.mock.calls[0]
    expect(x).toBeCloseTo(3.5, 6)
    expect(y).toBeCloseTo(2.5, 6)
    onSandboxApply.mockClear()
    canvas.dispatchEvent(wheel(at.x, at.y, -400))
    await h.frame(3)
    const closer = probeCamera()
    canvas.dispatchEvent(pointer('pointerdown', 300, 200))
    canvas.dispatchEvent(pointer('pointermove', 340, 220))
    canvas.dispatchEvent(pointer('pointerup', 340, 220))
    await h.frame(3)
    expect(onSandboxApply).not.toHaveBeenCalled()
    expect(probeCamera().x).not.toBe(closer.x)
  })
})

describe('the 2D fallback map (no WebGL2)', () => {
  it('a click on a person selects them', async () => {
    setWorldGPUForTests(false)
    const h = await open()
    // The own camera does not publish itself; the opening view is the fit of the world.
    const zoom = Math.min(800 / (WIDTH * TILE), 500 / (HEIGHT * TILE)) * 0.95
    const at = personOnScreen({ x: (WIDTH * TILE) / 2, y: (HEIGHT * TILE) / 2, zoom })
    const container = document.querySelector('.map2d-world') as HTMLElement
    container.dispatchEvent(pointer('pointerdown', at.x, at.y))
    container.dispatchEvent(new MouseEvent('click', { bubbles: true, clientX: at.x, clientY: at.y }))
    await h.frame(2)
    expect(useUIStore.getState().selectedOrgId).toBe('p1')
  })
})

describe('a look asked for as the 2D fallback map mounts', () => {
  // A new world's first look (ui/opening/FirstLook) asks from an effect in the same commit that mounts
  // the map. The map must open on it, not on the whole world for a frame and then jump.
  function AskOnMount({ x, y }: { x: number; y: number }) {
    useEffect(() => useCameraFocus.getState().focusTile(x, y, 3), [x, y])
    return null
  }
  /** The camera the 2D fallback is showing (WorldView's dev-build hook). */
  function fallbackCamera() {
    return (window as unknown as { __thbCamera: { current: { x: number; y: number; zoom: number } } })
      .__thbCamera.current
  }

  it('is the view the map opens on, before any frame runs', async () => {
    setWorldGPUForTests(false)
    const bigWorld = world(80, 50)
    await open({ world: bigWorld }, { frames: 0, extra: <AskOnMount x={60} y={10} /> })
    const opened = { ...fallbackCamera() }
    expect(opened.zoom).toBe(3)
    expect(opened.x).toBeGreaterThan((80 * TILE) / 2)
    expect(opened.y).toBeLessThan((50 * TILE) / 2)
    expect(useCameraFocus.getState().request).toBeNull()
    // Spent on the opening: the frames that follow do not move the camera again.
    await harness!.frame(6)
    expect(fallbackCamera()).toEqual(opened)
  })
})
