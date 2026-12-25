import type { WorldState } from '../../../shared/types'
import { useUIStore } from '../../../state/store'
import { figureHeadTop, resolveAgeStage } from '../character-visuals'
import { hoveredPerson, peopleLabelSource } from '../cf/picking'
import { collectSettlementLabels } from '../cf/overlays/settlement-label-list'
import { TILE } from '../../model/palette'

/** Where each person's name stands on screen, so that it can be clicked. */
export const nameTags: { id: string; x0: number; y0: number; x1: number; y1: number }[] = []

type Project = (x: number, y: number, up: number) => { x: number; y: number; ahead: boolean }

/** Town and people names over the 3D view, written on a plain canvas; crowded names give way. */
export function drawLabels(
  canvas: HTMLCanvasElement,
  world: WorldState,
  cam: { x: number; y: number; zoom: number },
  dims: { w: number; h: number },
  project: Project,
) {
  const dpr = Math.min(2, devicePixelRatio || 1)
  if (canvas.width !== Math.round(dims.w * dpr) || canvas.height !== Math.round(dims.h * dpr)) {
    canvas.width = Math.round(dims.w * dpr)
    canvas.height = Math.round(dims.h * dpr)
  }
  const ctx = canvas.getContext('2d')!
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  ctx.clearRect(0, 0, dims.w, dims.h)
  ctx.textAlign = 'center'
  ctx.textBaseline = 'alphabetic'
  ctx.lineJoin = 'round'
  nameTags.length = 0
  const taken: { x0: number; y0: number; x1: number; y1: number }[] = []
  const write = (
    text: string,
    x: number,
    y: number,
    px: number,
    bold: boolean,
    colour: string,
    must: boolean,
    id = '',
  ) => {
    ctx.font = `${bold ? 'bold ' : ''}${px}px monospace`
    const w = ctx.measureText(text).width / 2 + 4
    const box = { x0: x - w, y0: y - px, x1: x + w, y1: y + 4 }
    if (!must && taken.some((t) => t.x0 < box.x1 && t.x1 > box.x0 && t.y0 < box.y1 && t.y1 > box.y0)) return
    taken.push(box)
    if (id) nameTags.push({ id, ...box })
    ctx.lineWidth = Math.max(3, px * 0.28)
    ctx.strokeStyle = 'rgba(20,12,8,.85)'
    ctx.strokeText(text, x, y)
    ctx.fillStyle = colour
    ctx.fillText(text, x, y)
  }
  const span = 90
  const bounds = {
    c0: cam.x / TILE - span,
    c1: cam.x / TILE + span,
    r0: cam.y / TILE - span,
    r1: cam.y / TILE + span,
  }
  const { viewFlags, selectedOrgId: selected } = useUIStore.getState()
  for (const s of viewFlags.hideUI ? [] : collectSettlementLabels(world, bounds, cam.zoom)) {
    const p = project(s.x, s.y, 34)
    if (p.ahead && p.x > -80 && p.x < dims.w + 80 && p.y > 0 && p.y < dims.h)
      write(s.title, p.x, p.y, 24, true, '#f0dca6', false)
  }
  const src = peopleLabelSource()
  if (!src) return
  const hovered = hoveredPerson()
  const reach = Math.max(dims.w, dims.h) / cam.zoom
  const near: { i: number; d: number }[] = []
  for (let i = 0; i < src.orgs.length; i++) {
    if (src.hidden[i] === 1 || !src.orgs[i].name) continue
    const d =
      src.orgs[i].id === selected
        ? -2
        : src.orgs[i].id === hovered
          ? -1
          : Math.hypot(src.px[i] - cam.x, src.py[i] - cam.y)
    if (d < reach * 0.7) near.push({ i, d })
  }
  near.sort((a, b) => a.d - b.d)
  for (const { i, d } of near.slice(0, 60)) {
    const org = src.orgs[i]
    const tall = src.py[i] - figureHeadTop(src.py[i], resolveAgeStage(org))
    const p = project(src.px[i], src.py[i], tall + 3)
    if (d === -2) {
      const feet = project(src.px[i], src.py[i], 0)
      ctx.strokeStyle = '#ffe9a8'
      ctx.lineWidth = 2.5
      ctx.beginPath()
      ctx.ellipse(feet.x, feet.y, cam.zoom * 5.5, cam.zoom * 3.4, 0, 0, Math.PI * 2)
      ctx.stroke()
    }
    const low = Math.min(org.energy, org.hydration, org.health) < 0.22
    if (p.ahead && (d === -2 || low)) {
      const bars = [
        [org.energy, '#55dd55'],
        [org.hydration, '#4499ff'],
        [org.health, '#ff665c'],
      ] as const
      const y = p.y - (d < 0 ? 28 : 24)
      ctx.fillStyle = 'rgba(0,0,0,.68)'
      ctx.fillRect(p.x - 17, y - 1, 34, 11)
      bars.forEach(([v, c], k) => {
        ctx.fillStyle = c
        ctx.fillRect(p.x - 16, y + k * 3, 32 * Math.max(0, Math.min(1, v)), 2)
      })
    }
    // As on the flat map: with names turned off only the selected person keeps theirs.
    if ((p.ahead || d < 0) && (viewFlags.names || d === -2))
      write(org.name!, p.x, p.y, d < 0 ? 16 : 13, d < 0, d < 0 ? '#ffffff' : '#f3e8cb', d < 0, org.id)
  }
}
