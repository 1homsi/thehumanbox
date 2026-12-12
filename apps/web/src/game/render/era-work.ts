import { eraLife } from '../model/era-life'
import type { WorkActivity } from './activity-visuals'

// Close-up work props. Use the overlay recorder for both rendering paths.
export function eraWork(
  c: CanvasRenderingContext2D,
  act: WorkActivity,
  era: string | undefined,
  x: number,
  y: number,
  flipped: boolean,
  t: number,
  phase: number,
  alpha: number,
) {
  if (!era || !act || !['study', 'build', 'mine', 'till', 'farm', 'craft', 'cook', 'gather'].includes(act))
    return false
  const { material, accent, station, pace, panel } = eraLife(era)
  const powered = material === 'motor',
    field = material === 'laser' || material === 'crystal'
  const wave = Math.sin(t / (180 * pace) + phase),
    k = Math.round(wave)
  const metal = {
    wood: '#b79265',
    copper: '#e09254',
    steel: '#bfcbd0',
    motor: '#939aa6',
    laser: '#c3ffff',
    crystal: '#efcaff',
  }[material]
  c.save()
  c.globalAlpha = alpha
  c.translate(Math.round(x), Math.round(y))
  if (flipped) c.scale(-1, 1)
  const box = (x: number, y: number, w: number, h: number, color: string) => {
    c.fillStyle = color
    c.fillRect(x, y, w, h)
  }
  const hand = (x: number, y: number) => box(x, y, 2, 2, '#efba85')
  if (act === 'study') {
    // Read a tablet, turn a page, or scroll a floating display.
    const y = field ? -8 + k : -6
    box(4, y, 8, 5, field || powered ? panel : material === 'wood' ? metal : '#fff1c4')
    if (field || powered) {
      box(5, y + 1, 6, 1, accent)
      box(5, y + 3, 3 + k, 1, accent)
    } else {
      box(7 + k, y, 1, 5, panel)
      box(5, y + 1, 2, 1, panel)
    }
    hand(5 + k, y + 4)
  } else if (act === 'craft') {
    // Throw clay, pass the shuttle, turn pages, or adjust an instrument.
    box(4, -2, 8, 2, panel)
    if (station === 'pottery') {
      box(6, -5, 4, 3, accent)
      box(7, -6, 2, 1, metal)
      hand(5 + k, -5)
    } else if (station === 'loom') {
      box(5, -9, 1, 7, metal)
      box(10, -9, 1, 7, metal)
      box(6, -6, 4, 4, accent)
      hand(7 + 2 * k, -7)
    } else if (station === 'archive') {
      box(4, -5, 8, 3, '#ffeaba')
      box(7 + k, -6, 1, 4, panel)
      hand(9, -4)
    } else if (station === 'garden') {
      box(7, -7, 1, 5, '#96ce69')
      box(8, -6, 2, 2, accent)
      hand(5, -5 + k)
    } else if (station === 'orrery' || station === 'portal' || station === 'shrine') {
      box(7, -7 + k, 3, 3, accent)
      box(8 + Math.round(wave * 4), -9 - k, 1, 1, metal)
      hand(4, -4)
    } else {
      box(5, -8, 7, 5, panel)
      box(6, -7, 5, 1, accent)
      box(6, -5, 3 + k, 1, metal)
      hand(6 + k, -3)
    }
  } else if (act === 'cook') {
    box(5, -3, 7, 4, metal)
    box(6, -4, 5, 2, panel)
    box(6, 0, 5, 1, field ? accent : '#ff9945')
    box(7 + k, -5, 1, 3, accent)
    hand(5 + k, -6)
    box(9, -8 - k, 1, 2, '#dddacf')
  } else if (act === 'farm' || act === 'gather') {
    box(5, 0, 6, 3, panel)
    box(5, 0, 6, 1, accent)
    box(7, -1, 3, 1, '#92cc57')
    if (field || powered) {
      box(7, -9 + k, 6, 2, metal)
      box(9, -7 + k, 2, 1, accent)
      box(8, -4 + k, 4, 1, accent)
    }
    hand(4 + k, -3 + k)
  } else if (field || powered) {
    // Motorized tools vibrate at the grip. Field tools sweep across the work.
    box(4, -5, 6, 3, panel)
    box(5, -5, 4, 1, accent)
    hand(3, -4)
    box(9, -3, 2, 2, metal)
    if (field) {
      box(10, -1, 1, 3, accent)
      box(9 + k, 1, 3, 1, metal)
    } else box(10, -1, 1, 2 + k, metal)
    if (act === 'till') box(8, 1, 6, 1, metal)
    if (act === 'mine') box(11, 0, 2, 1, metal)
    if (k > 0) {
      box(13, -1, 1, 1, accent)
      box(8, 0, 1, 1, accent)
    }
  } else {
    c.translate(4, -4)
    c.rotate(-0.8 + wave * 0.85)
    box(0, -7, 1, 8, '#b38b52')
    box(-1, -5, 2, 1, accent)
    if (act === 'build') box(-2, -8, 5, 3, metal)
    if (act === 'mine') {
      box(-3, -8, 7, 1, metal)
      box(3, -7, 1, 2, metal)
    }
    if (act === 'till') box(0, -7, 4, 2, metal)
    if (wave > 0.75) box(3, 2, 1, 1, accent)
  }
  c.restore()
  return true
}
