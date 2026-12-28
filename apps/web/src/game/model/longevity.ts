// How long the dead of the world lived, for the stats panel. A person who dies of
// old age carries `death_cause` "old age" (sim/simulation/organism_tick/mortality.rs),
// and every age is in ticks.

import { formatNumber, t } from '../../i18n'
import { ageInYears } from './calendar'
import type { WorldHistory } from '../../shared/types'

interface LongestLife {
  name: string
  lineage_id: string
  age: number
}

export interface Longevity {
  /** Old-age deaths counted. */
  deaths: number
  /** The longest life so far, or null while nobody has died of old age. */
  longest: LongestLife | null
  /** The average age at old-age death, in ticks, or null while there are none. */
  averageAge: number | null
}

interface DeadPerson {
  alive: boolean
  age: number
  name: string
  custom_name?: string | null
  lineage_id?: string
  death_cause?: string
}

/**
 * Old-age deaths in the world: how many, the longest life, and the average age at death. The simulation keeps
 * count of them all; a world saved before it did is judged by the dead it still remembers.
 */
export function longevityOf(
  organisms: ReadonlyArray<DeadPerson>,
  all?: WorldHistory['long_lives'],
): Longevity {
  if (all && all.deaths > 0) {
    return {
      deaths: all.deaths,
      longest: { name: all.name, lineage_id: all.lineage_id, age: all.longest },
      averageAge: all.total_age / all.deaths,
    }
  }
  let deaths = 0
  let total = 0
  let longest: LongestLife | null = null
  for (const o of organisms) {
    if (o.alive || o.death_cause !== 'old age') continue
    deaths += 1
    total += o.age
    if (!longest || o.age > longest.age) {
      longest = {
        name: o.custom_name?.trim() || o.name,
        lineage_id: o.lineage_id ?? '',
        age: o.age,
      }
    }
  }
  return {
    deaths,
    longest,
    averageAge: deaths === 0 ? null : total / deaths,
  }
}

/** "longest life 78 yrs (Ara, Sabami)" and "average 61 yrs over 14 old-age deaths". */
export function longevityLines(longevity: Longevity, lineageName: (lineage: string) => string): string[] {
  const { longest, averageAge, deaths } = longevity
  if (deaths === 0 || !longest || averageAge === null) return []
  return [
    t('model.longevity.longest', {
      age: ageInYears(longest.age),
      name: longest.name,
      lineage: lineageName(longest.lineage_id),
    }),
    t('model.longevity.average', {
      age: ageInYears(averageAge),
      deaths: t('model.longevity.deaths', { count: formatNumber(deaths) }),
    }),
  ]
}
