import { eraLife } from '../../model/era-life'
import { poweredHome } from '../../model/era-life'
import { paintStation, futurePalette } from './era-furniture'
import type { SceneContext } from '../core/types'
import type { RoomPainter } from '../../render/cf/scenes/room-model'
import { TILE_PX, CANVAS_W, CANVAS_H, ROOM_COLS, ROOM_ROWS } from '../shared/room-constants'
import { drawRoomFloor, drawSconce, SCONCE_COLS } from '../shared/room-draw'

const ERA_PALETTE: Record<
  string,
  {
    wall: string
    wallShade: string
    wallHighlight: string
    floor: string
    floorPlank: string
    floorShade: string
    outside: string
  }
> = {
  'pre-stone': {
    wall: '#5a4a2c',
    wallShade: '#3a2e18',
    wallHighlight: '#7a6244',
    floor: '#6b5028',
    floorPlank: '#574020',
    floorShade: '#3e2e16',
    outside: '#2d2014',
  },
  stone: {
    wall: '#7a7068',
    wallShade: '#54493e',
    wallHighlight: '#9a8e83',
    floor: '#76553a',
    floorPlank: '#5e4128',
    floorShade: '#3e2c18',
    outside: '#2a2218',
  },
  bronze: {
    wall: '#8e6a3a',
    wallShade: '#5e4520',
    wallHighlight: '#b58850',
    floor: '#8c6332',
    floorPlank: '#704c20',
    floorShade: '#4a3214',
    outside: '#1f1812',
  },
  iron: {
    wall: '#937048',
    wallShade: '#5e4626',
    wallHighlight: '#b68b5e',
    floor: '#956a3a',
    floorPlank: '#74522c',
    floorShade: '#4a3018',
    outside: '#1c1610',
  },
  classical: {
    wall: '#b89870',
    wallShade: '#806340',
    wallHighlight: '#d6b88b',
    floor: '#a87844',
    floorPlank: '#825a2e',
    floorShade: '#523618',
    outside: '#1a1410',
  },
  medieval: {
    wall: '#7c5a36',
    wallShade: '#523a20',
    wallHighlight: '#a07a4e',
    floor: '#8e6238',
    floorPlank: '#6e4a25',
    floorShade: '#46301a',
    outside: '#181210',
  },
  renaissance: {
    wall: '#a88f6e',
    wallShade: '#705c43',
    wallHighlight: '#c8ad88',
    floor: '#a07254',
    floorPlank: '#7d5638',
    floorShade: '#4f3220',
    outside: '#15110d',
  },
  industrial: {
    wall: '#7a5c44',
    wallShade: '#503a26',
    wallHighlight: '#9a7858',
    floor: '#5a4434',
    floorPlank: '#3e2e22',
    floorShade: '#251a14',
    outside: '#12100d',
  },
  modern: {
    wall: '#b6a08a',
    wallShade: '#7a6857',
    wallHighlight: '#cdbaa3',
    floor: '#7e6c5a',
    floorPlank: '#5c4d3e',
    floorShade: '#3a3127',
    outside: '#0f0d0a',
  },
  information: {
    wall: '#bdb6aa',
    wallShade: '#80796d',
    wallHighlight: '#d4cdc0',
    floor: '#8a8275',
    floorPlank: '#5c574d',
    floorShade: '#3a352d',
    outside: '#0d0c0a',
  },
}

interface FurnSlot {
  x: number
  y: number
  w: number
  h: number
  kind: string
}

function fixturesLayout(era: string): FurnSlot[] {
  const list: FurnSlot[] = []
  list.push({ x: 2, y: ROOM_ROWS - 3, w: 2, h: 2, kind: 'hearth' })

  list.push({ x: ROOM_COLS - 4, y: 2, w: 2, h: 2, kind: 'storage' })
  if (era !== 'pre-stone' && era !== 'stone') {
    list.push({ x: 9, y: ROOM_ROWS - 3, w: 3, h: 1, kind: 'bench' })
  }
  if (era !== 'pre-stone' && era !== 'stone' && era !== 'bronze' && era !== 'iron') {
    list.push({ x: 5, y: ROOM_ROWS - 4, w: 3, h: 2, kind: 'table' })
  }

  return list
}

function eraOf(world: SceneContext['world'], lid: string): string {
  const raw = world.lineage_eras
  if (Array.isArray(raw)) return raw.find((e) => e.lineage_id === lid)?.era_name ?? 'pre-stone'
  return (raw as Record<string, string> | undefined)?.[lid] ?? 'pre-stone'
}

// The table (later eras) spans cols 5-7, rows 6-7; the bench sits at
// cols 9-11 row 7 and the hearth at cols 2-3 rows 7-8. Keep occupants
// on the clear middle band.
function occupantSlots(n: number): Array<[number, number]> {
  if (n === 0) return []
  if (n === 1) return [[7, 5]]
  if (n === 2)
    return [
      [5, 5],
      [9, 5],
    ]
  if (n === 3)
    return [
      [4, 5],
      [7, 5],
      [10, 5],
    ]
  if (n === 4)
    return [
      [4, 5],
      [6, 5],
      [9, 6],
      [11, 5],
    ]
  const out: Array<[number, number]> = []
  for (let i = 0; i < n; i++) {
    const col = 4 + (i % 5) * 2
    const row = i < 5 ? 5 : 8
    out.push([col, row])
  }
  return out
}

function drawWalls(ctx: CanvasRenderingContext2D, p: (typeof ERA_PALETTE)[string], t: number, lamp?: string) {
  ctx.fillStyle = p.wall
  ctx.fillRect(0, 0, CANVAS_W, TILE_PX)
  ctx.fillRect(0, CANVAS_H - TILE_PX, CANVAS_W, TILE_PX)
  ctx.fillRect(0, 0, TILE_PX, CANVAS_H)
  ctx.fillRect(CANVAS_W - TILE_PX, 0, TILE_PX, CANVAS_H)

  ctx.fillStyle = p.wallShade
  ctx.fillRect(0, TILE_PX - 2, CANVAS_W, 2)
  ctx.fillRect(0, CANVAS_H - TILE_PX, CANVAS_W, 2)
  ctx.fillRect(TILE_PX - 2, 0, 2, CANVAS_H)
  ctx.fillRect(CANVAS_W - TILE_PX, 0, 2, CANVAS_H)

  ctx.fillStyle = p.wallHighlight
  for (let c = 0; c < ROOM_COLS; c++) {
    ctx.fillRect(c * TILE_PX, 0, TILE_PX - 2, 2)
    ctx.fillRect(c * TILE_PX, CANVAS_H - 2, TILE_PX - 2, 2)
  }

  for (const col of SCONCE_COLS) {
    const x = col * TILE_PX + 8
    if (!lamp) drawSconce(ctx, x, t)
    else {
      ctx.fillStyle = '#1e2330'
      ctx.fillRect(x - 7, 4, 14, 8)
      ctx.fillStyle = lamp
      ctx.fillRect(x - 5, 6, 10, 4)
    }
  }

  const doorX = Math.floor(ROOM_COLS / 2) - 1
  ctx.fillStyle = p.floorShade
  ctx.fillRect(doorX * TILE_PX, CANVAS_H - TILE_PX, TILE_PX * 2, TILE_PX)
  ctx.fillStyle = p.floor
  ctx.fillRect(doorX * TILE_PX + 2, CANVAS_H - TILE_PX + 2, TILE_PX * 2 - 4, TILE_PX - 4)
  ctx.fillStyle = p.wallShade
  ctx.fillRect(doorX * TILE_PX + 1, CANVAS_H - 2, TILE_PX * 2 - 2, 2)
}

function drawHearth(ctx: CanvasRenderingContext2D, x: number, y: number, t: number) {
  ctx.fillStyle = '#1a0a05'
  ctx.fillRect(x + 2, y + 6, 28, 22)
  ctx.fillStyle = '#3a1e10'
  ctx.fillRect(x + 4, y + 4, 24, 4)
  ctx.fillStyle = '#5a3018'
  ctx.fillRect(x + 4, y + 26, 24, 4)

  ctx.fillStyle = '#2a1408'
  ctx.fillRect(x + 8, y + 14, 16, 12)

  const flick = (Math.sin(t * 0.008) + 1) / 2
  ctx.fillStyle = '#ff6a20'
  ctx.fillRect(x + 10, y + 16, 12, 9)
  ctx.fillStyle = '#ffaa30'
  ctx.fillRect(x + 12, y + 17 - Math.round(flick * 1), 8, 6)
  ctx.fillStyle = '#ffe070'
  ctx.fillRect(x + 14, y + 19 - Math.round(flick * 2), 4, 3)

  ctx.globalCompositeOperation = 'lighter'
  const glow = ctx.createRadialGradient(x + 16, y + 18, 0, x + 16, y + 18, 48)
  glow.addColorStop(0, 'rgba(255, 180, 80, 0.45)')
  glow.addColorStop(0.5, 'rgba(255, 140, 50, 0.20)')
  glow.addColorStop(1, 'rgba(255, 140, 50, 0)')
  ctx.fillStyle = glow
  ctx.fillRect(x - 32, y - 32, 96, 96)
  ctx.globalCompositeOperation = 'source-over'
}

function drawStorage(ctx: CanvasRenderingContext2D, x: number, y: number) {
  ctx.fillStyle = '#3a2410'
  ctx.fillRect(x + 2, y + 4, 28, 28)
  ctx.fillStyle = '#5e3e1c'
  ctx.fillRect(x + 4, y + 6, 24, 24)
  ctx.fillStyle = '#3a2410'
  ctx.fillRect(x + 4, y + 6, 24, 3)
  ctx.fillStyle = '#8a6230'
  ctx.fillRect(x + 6, y + 12, 4, 12)
  ctx.fillRect(x + 22, y + 12, 4, 12)
  ctx.fillStyle = '#d8b270'
  ctx.fillRect(x + 14, y + 18, 4, 2)
}

function drawBench(ctx: CanvasRenderingContext2D, x: number, y: number, w: number) {
  ctx.fillStyle = '#3a2410'
  ctx.fillRect(x, y + 4, w, 8)
  ctx.fillStyle = '#7a5a3a'
  ctx.fillRect(x + 1, y + 5, w - 2, 4)
  ctx.fillStyle = '#3a2410'
  ctx.fillRect(x + 2, y + 12, 3, 4)
  ctx.fillRect(x + w - 5, y + 12, 3, 4)
}

function drawTable(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number) {
  ctx.fillStyle = '#3a2410'
  ctx.fillRect(x, y + 2, w, 12)
  ctx.fillStyle = '#9c7448'
  ctx.fillRect(x + 1, y + 3, w - 2, 8)
  ctx.fillStyle = '#5a3a1e'
  ctx.fillRect(x + 1, y + 9, w - 2, 2)
  ctx.fillStyle = '#3a2410'
  ctx.fillRect(x + 3, y + 14, 3, h * TILE_PX - 14)
  ctx.fillRect(x + w - 6, y + 14, 3, h * TILE_PX - 14)
}

function drawFixtures(ctx: CanvasRenderingContext2D, fixtures: FurnSlot[], t: number, powered: boolean) {
  ctx.fillStyle = 'rgba(23, 16, 12, 0.24)'
  for (const f of fixtures) {
    if (f.kind === 'hearth') continue
    ctx.fillRect(f.x * TILE_PX + 2, (f.y + f.h) * TILE_PX - 2, f.w * TILE_PX, 3)
  }
  for (const f of fixtures) {
    const x = f.x * TILE_PX
    const y = f.y * TILE_PX
    const w = f.w * TILE_PX
    switch (f.kind) {
      case 'hearth':
        if (!powered) drawHearth(ctx, x, y, t)
        break
      case 'storage':
        drawStorage(ctx, x, y)
        break
      case 'bench':
        drawBench(ctx, x, y, w)
        break
      case 'table':
        drawTable(ctx, x, y, w, f.h)
        break
    }
  }
}

/** The look of a home for the xipjs room view: era palette, fixtures, hearth and sconce light. */
export function homePainter(sceneCtx: SceneContext): RoomPainter {
  const host = sceneCtx.world.organisms.find(
    (o) => o.id === (sceneCtx.scene.kind === 'home' ? sceneCtx.scene.orgId : ''),
  )
  const era = (host ? eraOf(sceneCtx.world, host.lineage_id) : 'pre-stone').toLowerCase().replaceAll('_', '-')
  const style = eraLife(era)
  const palette = ERA_PALETTE[era] ?? futurePalette(style)
  const fixtures = fixturesLayout(era).sort((a, b) => a.y + a.h - (b.y + b.h))
  // Hearth + sconces punch warm light back through the night dim.
  const nightLights = [{ cx: 3 * TILE_PX + TILE_PX, cy: (ROOM_ROWS - 3) * TILE_PX + TILE_PX, radius: 50 }]
  for (const col of SCONCE_COLS) nightLights.push({ cx: col * TILE_PX + TILE_PX / 2, cy: 6, radius: 18 })
  return {
    slots: occupantSlots(sceneCtx.occupants.length),
    nightLights,
    paintBack(c, time) {
      c.fillStyle = palette.outside
      c.fillRect(0, 0, CANVAS_W, CANVAS_H)
      drawRoomFloor(c, palette)
      drawFixtures(c, fixtures, time, poweredHome(style))
      paintStation(c, style, time, sceneCtx.isDay)
      drawWalls(c, palette, time, poweredHome(style) ? style.accent : undefined)
    },
  }
}
