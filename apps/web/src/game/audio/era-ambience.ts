import type { WorldState } from '../../shared/types'
import { normalizeLineageEras } from '../../shared/lineageEras'
import { eraLife } from '../model/era-life'
import { TILE } from '../model/palette'
import { position, type Camera } from './position'
import type { Mixer } from './mixer'

export function localCulture(w: WorldState, c: Camera) {
  if (c.zoom < 0.8) return
  const eras = normalizeLineageEras(w.lineage_eras)
  let strongest: { volume: number; pan: number; era: string } | undefined
  for (const s of w.settlements ?? []) {
    const era = eras[s.lineage_id]
    if (!era) continue
    const x = s.center[0] - (w.grid.origin_x ?? 0) + 0.5
    if (Math.abs(x - c.x / TILE) > 16) continue
    const source = position(c, x, s.center[1] - (w.grid.origin_y ?? 0) + 0.5)
    if (source.volume > (strongest?.volume ?? 0.1)) strongest = { ...source, era }
  }
  return strongest
}

export class EraAmbience {
  private next = 0
  update(m: Mixer, w: WorldState, c: Camera) {
    const near = localCulture(w, c)
    if (!near || !w.is_day || m.ctx.currentTime < this.next) return near?.era
    const { era, volume, pan } = near
    const { station, motif, pace } = eraLife(era)
    this.next = m.ctx.currentTime + (4 + Math.random() * 3) * pace
    const ring = (hz: number, d: number, at = 0) => m.tone('ambience', hz, volume * 0.041, d, at, hz, pan)
    const tap = (hz: number, at = 0) => m.burst('ambience', hz, volume * 0.17, 0.18, at, pan)
    const root = 220 * 2 ** (motif[0] / 12)
    switch (station) {
      case 'pottery':
        tap(420)
        ring(root, 0.38)
        break
      case 'loom':
        tap(810)
        tap(560, 0.19)
        tap(1420, 0.42)
        break
      case 'archive':
        tap(3800)
        tap(2300, 0.09)
        break
      case 'press':
        tap(380)
        ring(760, 0.47)
        tap(180, 0.33)
        break
      case 'radio':
        tap(1800)
        ring(root, 0.36, 0.1)
        ring(root * 1.5, 0.22, 0.27)
        break
      case 'console':
        ring(root * 2, 0.19)
        ring(root * 3, 0.16, 0.12)
        break
      case 'garden':
        tap(1240)
        ring(610, 0.23)
        ring(780, 0.15, 0.3)
        break
      case 'orrery':
        ring(root, 1.5)
        ring(root * 2.01, 1, 0.16)
        break
      case 'portal':
        ring(root / 2, 2)
        ring(root * 0.505, 2)
        break
      case 'shrine':
        ring(root, 2.3)
        ring(root * 1.5, 1.4, 0.38)
        break
    }
    return era
  }
}
