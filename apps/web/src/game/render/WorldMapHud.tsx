import { useEffect, useRef, type MutableRefObject } from 'react'
import type { WorldState } from '../../shared/types'
import { mapToScreen, voxelLive, voxelState } from './voxel/bridge'
import { TILE } from '../model/palette'
import { isMapControl, screenToMap, type MapCamera, type MapSize } from './camera-controls'
import { ToolSprite } from '../../ui/toolbar/ToolSprite'
import './world-map.css'

interface Props {
  world: WorldState
  cameraRef: MutableRefObject<MapCamera>
  viewport: MapSize
  container: HTMLDivElement | null
  toolLabel?: string | null
  toolIcon?: string
  toolId?: string
  toolRadius?: number
}

export function WorldMapHud({
  world,
  cameraRef,
  viewport,
  container,
  toolLabel,
  toolIcon,
  toolId,
  toolRadius = 0,
}: Props) {
  const badge = useRef<HTMLDivElement>(null)
  const brush = useRef<HTMLDivElement>(null)
  const ox = world.grid.origin_x ?? 0,
    oy = world.grid.origin_y ?? 0
  useEffect(() => {
    const ring = brush.current
    if (!container || !ring || !toolLabel) return
    const move = (e: PointerEvent) => {
      if (badge.current) badge.current.style.display = 'none'
      if (isMapControl(e.target) || e.pointerType === 'touch') {
        ring.style.display = 'none'
        return
      }
      const rect = container.getBoundingClientRect()
      const point = { x: e.clientX - rect.left, y: e.clientY - rect.top }
      const position =
        (voxelLive() && voxelState.pick?.(point.x, point.y)) ||
        screenToMap(cameraRef.current, point, viewport)
      const tileX = Math.round(position.x / TILE + ox) - ox
      const tileY = Math.round(position.y / TILE + oy) - oy
      const inside = tileX >= 0 && tileY >= 0 && tileX < world.grid.width && tileY < world.grid.height
      ring.style.display = inside ? 'block' : 'none'
      if (inside && badge.current) {
        const node = badge.current
        node.style.display = 'flex'
        node.style.left =
          point.x + (point.x + node.offsetWidth + 18 > rect.width ? -node.offsetWidth - 14 : 14) + 'px'
        node.style.top = Math.max(0, Math.min(rect.height - node.offsetHeight, point.y + 12)) + 'px'
      }
      const cell = TILE * cameraRef.current.zoom
      const size = (toolRadius * 2 + 1) * cell
      ring.style.backgroundSize = cell >= 5 ? cell + 'px ' + cell + 'px' : '0 0'
      ring.style.width = `${size}px`
      ring.style.height = `${size}px`
      const at = mapToScreen((tileX + 0.5) * TILE, (tileY + 0.5) * TILE, cameraRef.current, viewport)
      ring.style.left = `${at.x}px`
      ring.style.top = `${at.y}px`
      // Up close the ring lies on the tilted, turned ground.
      ring.style.transform = voxelLive()
        ? `translate(-50%, -50%) scaleY(${voxelState.squash}) rotate(${voxelState.yaw}rad)`
        : ''
    }
    const leave = () => {
      if (badge.current) badge.current.style.display = 'none'
      ring.style.display = 'none'
    }
    container.addEventListener('pointermove', move)
    container.addEventListener('pointerleave', leave)
    container.addEventListener('wheel', leave)
    return () => {
      leave()
      container.removeEventListener('pointermove', move)
      container.removeEventListener('pointerleave', leave)
      container.removeEventListener('wheel', leave)
    }
  }, [container, toolLabel, toolRadius, cameraRef, viewport, world.grid.width, world.grid.height, ox, oy])

  const weather = world.weather?.kind
  return (
    <>
      {weather === 'snow' && world.weather.intensity > 0 && (
        <div
          className={'weather-rim ' + weather}
          style={{ opacity: Math.min(0.68, world.weather.intensity) }}
          aria-hidden="true"
        >
          {Array.from({ length: 32 }, (_, i) => (
            <i
              key={i}
              style={{
                left: (i % 2 ? 96 : 0) + ((i * 13) % 4) + '%',
                top: ((i * 37) % 100) + '%',
                animationDelay: -(i % 13) * 0.13 + 's',
              }}
            />
          ))}
        </div>
      )}
      {toolLabel && (
        <>
          <div className="map2d-brush" ref={brush} aria-hidden="true" />
          <div className="power-cursor" ref={badge} data-power={toolId} aria-hidden="true">
            {toolIcon && <ToolSprite icon={toolIcon} size={20} />}
            {toolLabel}
          </div>
        </>
      )}
    </>
  )
}
