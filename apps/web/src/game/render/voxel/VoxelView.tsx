import { useEffect, useRef, type MutableRefObject } from 'react'
import type { WorldState } from '../../../shared/types'
import type { InterpRefs } from '../../../simulation/useSimulation'
import { drawLabels, nameTags } from './labels'
import { VoxelScene } from './scene'
import { uncover, voxelState, Z_LOAD } from './bridge'
import type { MapCamera } from '../camera-controls'

export interface VoxelViewProps {
  world: WorldState
  interp?: InterpRefs
  cameraStateRef: MutableRefObject<MapCamera>
  dims: { w: number; h: number }
  container: HTMLDivElement | null
  /** The map is covered (a sheet over it on a phone): draw nothing. */
  paused: boolean
}

/** The close-up: a 3D canvas over the map that fades in as the player zooms past the switch. */
export function VoxelView({ world, interp, cameraStateRef, dims, container, paused }: VoxelViewProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const namesRef = useRef<HTMLCanvasElement>(null)
  const shadeRef = useRef<HTMLDivElement>(null)
  const worldRef = useRef(world)
  worldRef.current = world
  const dimsRef = useRef(dims)
  dimsRef.current = dims
  const pausedRef = useRef(paused)
  pausedRef.current = paused

  useEffect(() => {
    const canvas = canvasRef.current!
    let scene: VoxelScene
    try {
      scene = new VoxelScene(canvas)
    } catch {
      voxelState.off = true
      return
    }
    const lost = () => (voxelState.off = true)
    canvas.addEventListener('webglcontextlost', lost)
    voxelState.probe = (sx, sy, reach) => {
      const hit = scene.probe(sx, sy, reach)
      if (!hit) return hit
      // A name is written over the picture and stands for its owner, whoever or whatever is behind it.
      const tag = nameTags.find((t) => sx >= t.x0 && sx <= t.x1 && sy >= t.y0 && sy <= t.y1)
      return tag ? { ...hit, person: tag.id } : hit
    }
    voxelState.project = (x, y, up) => scene.project(x, y, up, dimsRef.current)
    const hidden = () => scene.quality.rest()
    document.addEventListener('visibilitychange', hidden)
    let raf = 0
    const loop = (now: number) => {
      raf = requestAnimationFrame(loop)
      if (pausedRef.current) return scene.quality.rest()
      const cam = cameraStateRef.current
      if (cam.zoom < Z_LOAD || voxelState.off) {
        uncover()
        scene.quality.rest()
        if (canvas.style.visibility !== 'hidden') {
          canvas.style.visibility = 'hidden'
          shadeRef.current!.style.opacity = '0'
          namesRef.current!.style.opacity = '0'
        }
        voxelState.pop = 0
        container?.classList.remove('voxel-close')
        return
      }
      const w = interp?.current.current ?? worldRef.current
      const fade = scene.frame(w, cam, dimsRef.current, now)
      if (fade >= 1) voxelState.covers = true
      else uncover()
      canvas.style.visibility = fade > 0 ? 'visible' : 'hidden'
      canvas.style.opacity = String(fade)
      shadeRef.current!.style.opacity = String(voxelState.pop)
      const names = namesRef.current!
      names.style.opacity = String(fade)
      if (fade > 0)
        drawLabels(names, w, cam, dimsRef.current, (x, y, up) => {
          const p = scene.project(x, y, up, dimsRef.current)
          return { ...p, ahead: p.ahead && !scene.hidden(x, y, up) }
        })
      container?.classList.toggle('voxel-close', fade > 0.5)
    }
    raf = requestAnimationFrame(loop)
    return () => {
      cancelAnimationFrame(raf)
      document.removeEventListener('visibilitychange', hidden)
      canvas.removeEventListener('webglcontextlost', lost)
      container?.classList.remove('voxel-close')
      voxelState.pop = 0
      voxelState.yaw = voxelState.userYaw = 0
      voxelState.squash = 1
      voxelState.pick = null
      voxelState.probe = null
      voxelState.project = null
      uncover()
      scene.dispose()
    }
  }, [interp, cameraStateRef, container])

  // Right-drag turns the camera; it swings back to north on the way out to the map.
  useEffect(() => {
    if (!container) return
    let from: { x: number; yaw: number } | null = null
    const down = (e: PointerEvent) => {
      if (e.button === 2 && voxelState.pop > 0.2) from = { x: e.clientX, yaw: voxelState.userYaw }
    }
    const move = (e: PointerEvent) => {
      if (from) voxelState.userYaw = from.yaw - (e.clientX - from.x) * 0.006
    }
    const up = () => (from = null)
    const menu = (e: Event) => {
      if (voxelState.pop > 0.2) e.preventDefault()
    }
    container.addEventListener('pointerdown', down)
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', up)
    container.addEventListener('contextmenu', menu)
    return () => {
      container.removeEventListener('pointerdown', down)
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', up)
      container.removeEventListener('contextmenu', menu)
    }
  }, [container])

  return (
    <>
      <canvas
        data-voxel="world"
        ref={canvasRef}
        style={{ position: 'absolute', inset: 0, pointerEvents: 'none', visibility: 'hidden' }}
      />
      <div
        ref={shadeRef}
        style={{
          position: 'absolute',
          inset: 0,
          pointerEvents: 'none',
          opacity: 0,
          background: 'radial-gradient(ellipse at 50% 52%, transparent 55%, rgba(8,10,18,.42) 100%)',
        }}
      />
      <canvas
        ref={namesRef}
        style={{
          position: 'absolute',
          inset: 0,
          width: '100%',
          height: '100%',
          pointerEvents: 'none',
          opacity: 0,
        }}
      />
    </>
  )
}
