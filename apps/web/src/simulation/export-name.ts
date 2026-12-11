import { calendarAt } from '../game/model/calendar'

// Browser worlds use a seed as their persistent identity. Keep ticks to
// distinguish two exports in the same year, and never parse a 64-bit seed.
export function exportName(seed: string, tick: number, recovery: boolean) {
  const world = /^\d{1,20}$/.test(seed) ? 'world-' + seed : 'my-world'
  return `thehumanbox-${world}-year-${calendarAt(tick).year}-tick-${tick}${recovery ? '-recovery' : ''}.world.save`
}
