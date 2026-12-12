import { homePainter } from './home-painter'
import { personName } from '../../../shared/personName'
import { useEffect, useMemo, useRef } from 'react'
import { drawPeopleTile, pickHumanSprite } from '../../../shared/sprites'
import { lineageDress } from '../../../shared/lineageEras'
import type { SceneContext } from '../core/types'
import { deterministicAppearanceIndex, resolveAgeStage } from '../../render/character-visuals'
import { TILE_PX, SCALE, CANVAS_W, CANVAS_H } from '../shared/RoomCanvas'
import {
  drawHostRing,
  drawHoverRing,
  drawNamePlate,
  drawNightLights,
  drawOccupantShadow,
} from '../shared/room-draw'
import { CfRoomView } from '../../render/cf/scenes/CfRoomView'
import { canUseWorldGPU } from '../../render/world-view/gpu'
import { RoomGPUBoundary } from '../shared/RoomGPUBoundary'

interface Props {
  ctx: SceneContext
  selectedOrgId: string | null
  onSelectOrg: (id: string) => void
}

function drawAmbient(ctx: CanvasRenderingContext2D, isDay: boolean) {
  if (isDay) return
  ctx.globalCompositeOperation = 'multiply'
  ctx.fillStyle = 'rgba(40, 32, 50, 0.55)'
  ctx.fillRect(TILE_PX, TILE_PX, CANVAS_W - TILE_PX * 2, CANVAS_H - TILE_PX * 2)
  ctx.globalCompositeOperation = 'source-over'
}

function HomeCanvas2D({ ctx: sceneCtx, selectedOrgId, onSelectOrg }: Props) {
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const rafRef = useRef<number>(0)
  const hitRef = useRef<Array<{ id: string; x: number; y: number; r: number }>>([])
  const hoveredRef = useRef<string | null>(null)

  useEffect(() => {
    const canvas = canvasRef.current
    if (!canvas) return
    const c = canvas.getContext('2d')
    if (!c) return
    c.imageSmoothingEnabled = false

    const { slots, paintBack, nightLights } = homePainter(sceneCtx)
    const paint = (time: number) => {
      paintBack(c, time)

      const hoveredId = hoveredRef.current
      hitRef.current = []
      sceneCtx.occupants.forEach((occ, i) => {
        const [cx, cy] = slots[i] ?? [7, 5]
        const px = cx * TILE_PX
        const py = cy * TILE_PX
        const sex = (occ.org.sex ?? 'male') as 'male' | 'female'
        const sprite = pickHumanSprite(
          sex,
          resolveAgeStage(occ.org),
          0,
          deterministicAppearanceIndex(occ.org.id),
          lineageDress(sceneCtx.world)[occ.org.lineage_id],
        )
        const size = 32
        // Two-frame idle breath, phase-shifted per occupant.
        const bob = Math.sin(time * 0.0035 + i * 1.7) > 0 ? 0 : -1
        const dx = px - size / 2
        const dy = py - 16 + bob
        const isSelected = occ.org.id === selectedOrgId
        const isHovered = occ.org.id === hoveredId

        drawOccupantShadow(c, px, py)

        if (isHovered && !isSelected) {
          drawHoverRing(c, px, py - 2)
        }
        if (isSelected) {
          drawHostRing(c, px, py - 2, time)
        }

        drawPeopleTile(c, sprite, dx, dy, size)

        hitRef.current.push({ id: occ.org.id, x: px, y: py - 2, r: 14 })

        drawNamePlate(c, personName(occ.org), px, py, isHovered || isSelected)
      })

      drawAmbient(c, sceneCtx.isDay)
      if (!sceneCtx.isDay) {
        drawNightLights(c, nightLights)
      }

      rafRef.current = requestAnimationFrame(paint)
    }
    rafRef.current = requestAnimationFrame(paint)

    return () => cancelAnimationFrame(rafRef.current)
  }, [sceneCtx, selectedOrgId])

  const hitTest = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current
    if (!canvas || hitRef.current.length === 0) return null
    const rect = canvas.getBoundingClientRect()
    const sx = ((e.clientX - rect.left) / rect.width) * CANVAS_W
    const sy = ((e.clientY - rect.top) / rect.height) * CANVAS_H
    for (const h of hitRef.current) {
      if ((sx - h.x) ** 2 + (sy - h.y) ** 2 < h.r * h.r) return h.id
    }
    return null
  }

  const onClick = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const id = hitTest(e)
    if (id) onSelectOrg(id)
  }

  const onMouseMove = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const id = hitTest(e)
    hoveredRef.current = id
    const canvas = canvasRef.current
    if (canvas) canvas.style.cursor = id ? 'pointer' : 'default'
  }

  const onMouseLeave = () => {
    hoveredRef.current = null
    const canvas = canvasRef.current
    if (canvas) canvas.style.cursor = 'default'
  }

  return (
    <canvas
      ref={canvasRef}
      width={CANVAS_W}
      height={CANVAS_H}
      onClick={onClick}
      onMouseMove={onMouseMove}
      onMouseLeave={onMouseLeave}
      style={{
        imageRendering: 'pixelated',
        width: `${CANVAS_W * SCALE}px`,
        maxWidth: '100%',
        height: 'auto',
        aspectRatio: `${CANVAS_W} / ${CANVAS_H}`,
        display: 'block',
        margin: '0 auto',
      }}
    />
  )
}

/** A home interior on xipjs; browsers without WebGL2 get the 2D canvas. */
export function HomeCanvas(props: Props) {
  const onxipjs = canUseWorldGPU()
  const painter = useMemo(() => (onxipjs ? homePainter(props.ctx) : null), [onxipjs, props.ctx])
  if (painter)
    return (
      <RoomGPUBoundary fallback={<HomeCanvas2D {...props} />}>
        <CfRoomView
          ctx={props.ctx}
          painter={painter}
          selectedOrgId={props.selectedOrgId}
          onSelectOrg={props.onSelectOrg}
        />
      </RoomGPUBoundary>
    )
  return <HomeCanvas2D {...props} />
}
