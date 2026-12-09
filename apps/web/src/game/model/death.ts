// How a person's death is worded on their card. The simulation records the
// cause when the person dies (crates/sim-core/src/sim/simulation/organism_tick/
// mortality.rs), as "starvation", "combat", "old age" and so on.

import { t, type MessageKey } from '../../i18n'
import { ageInYears } from './calendar'

const CAUSE_KEYS: Record<string, MessageKey> = {
  beasts: 'model.death.cause.beasts',
  combat: 'model.death.cause.combat',
  dehydration: 'model.death.cause.dehydration',
  disaster: 'model.death.cause.disaster',
  drowning: 'model.death.cause.drowning',
  executed: 'model.death.cause.execution',
  fire: 'model.death.cause.fire',
  murder: 'model.death.cause.murder',
  'old age': 'model.death.cause.oldAge',
  sickness: 'model.death.cause.sickness',
  starvation: 'model.death.cause.starvation',
  war: 'model.death.cause.war',
}

export function deathCauseWord(cause: string): string {
  const key = Object.hasOwn(CAUSE_KEYS, cause) ? CAUSE_KEYS[cause] : undefined
  return key ? t(key) : cause
}

/** The sentence for a dead person's card, or null while they are alive or the cause is unknown. */
export function deathLine(org: { alive: boolean; death_cause?: string; age: number }): string | null {
  if (org.alive || !org.death_cause) return null
  // `age` is in ticks; the card shows it the way every other age is shown.
  return t('model.death.line', { cause: deathCauseWord(org.death_cause), age: ageInYears(org.age) })
}
