import type { Detail } from './details'

// The Rust wire carries more event names than the UI's SimEvent union.
// Local events require an actor in earshot. Announcements are world-wide.
const announcements: Record<string, Detail> = {
  alarm: 'alarm',
  treaty: 'treaty',
  treaty_signed: 'treaty',
  dawn: 'dawn',
  dusk: 'dusk',
  season: 'season',
  drought: 'drought',
  outbreak: 'outbreak',
  weather: 'weather',
  strategy_complete: 'strategy_complete',
  strategy_failed: 'strategy_failed',
  strategy_redirected: 'strategy_redirected',
  battle_began: 'challenge',
  battle_ended: 'finish',
  war_declared: 'challenge',
  raid_started: 'alarm',
  government_changed: 'signal',
  rebellion: 'revolt',
  trade_route: 'trade',
  religion_founded: 'pray',
  milestone: 'invent',
  era_advance: 'invent',
  era_branch: 'idea',
  tribe: 'signal',
  vassal_state: 'treaty',
  calendar: 'season',
}
const personal: Record<string, Detail> = {
  argument: 'argue',
  artwork_created: 'idea',
  aspiration: 'idea',
  book_written: 'teach',
  construction_started: 'build',
  danger: 'panic',
  discovery: 'idea',
  festival: 'festival',
  gift: 'gift',
  got_sick: 'cough',
  graduated: 'cheer',
  home: 'door',
  hunt: 'hunt',
  inheritance: 'trade',
  marriage: 'love',
  mourn: 'cry',
  murder: 'panic',
  prayer: 'pray',
  reconcile: 'love',
  religion: 'pray',
  service: 'trade',
  signal: 'signal',
  social: 'laugh',
  specialty: 'finish',
  speech: 'teach',
  teach: 'teach',
  theft: 'alarm',
  trade: 'trade',
  wedding: 'love',
  challenge: 'challenge',
  migration: 'run',
  migrate: 'run',
  loss: 'cry',
  generation: 'cheer',
  government_spending: 'trade',
}
export function eventSound(type: string, text: string) {
  if (type === 'build' && /invent|discover|learned/i.test(text))
    return { key: 'idea' as const, global: false }
  if (type === 'milestone' && /revolt|revolution|cast down/i.test(text))
    return { key: 'revolt' as const, global: true }
  if (Object.hasOwn(announcements, type)) return { key: announcements[type]!, global: true }
  if (Object.hasOwn(personal, type)) return { key: personal[type]!, global: false }
  // Life, building, tool and disaster sounds follow their positioned snapshots or animation.
}
