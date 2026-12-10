// The family lines of one tribe: the surnames of its living people, most
// numerous first, with the family that holds the tribe's oldest living member
// marked as the longest-lived. A child takes the father's surname (else the
// mother's), so a surname is a family line the sim already keeps.

import { formatNumber, t } from '../../i18n'

const DAY_TICKS = 600

export interface FamilyLine {
  surname: string
  living: number
  /** Age in whole days of the family's oldest living member. */
  eldestDays: number
  /** True for the family holding the tribe's oldest living member. */
  longestLived: boolean
}

export function familyLines(
  organisms: ReadonlyArray<{ alive: boolean; lineage_id?: string; surname?: string; age: number }>,
  lineageId: string,
  limit = 3,
): FamilyLine[] {
  const byName = new Map<string, { living: number; eldest: number }>()
  for (const o of organisms) {
    if (!o.alive || o.lineage_id !== lineageId || !o.surname) continue
    const f = byName.get(o.surname) ?? { living: 0, eldest: 0 }
    f.living += 1
    f.eldest = Math.max(f.eldest, o.age)
    byName.set(o.surname, f)
  }
  let oldest = -1
  for (const f of byName.values()) oldest = Math.max(oldest, f.eldest)
  const lines = [...byName.entries()].map(([surname, f]) => ({
    surname,
    living: f.living,
    eldestDays: Math.floor(f.eldest / DAY_TICKS),
    longestLived: f.eldest === oldest,
  }))
  lines.sort(
    (a, b) => b.living - a.living || b.eldestDays - a.eldestDays || a.surname.localeCompare(b.surname),
  )
  return lines.slice(0, limit)
}

/** One family as a card line: "Mira ×5, eldest 41 days (longest-lived)". */
export function familyLineText(f: FamilyLine): string {
  return f.longestLived
    ? t('model.family.longestLine', {
        surname: f.surname,
        living: formatNumber(f.living),
        days: t('model.family.dayCount', { count: formatNumber(f.eldestDays) }),
      })
    : t('model.family.line', { surname: f.surname, living: formatNumber(f.living) })
}

/**
 * One sentence on the person's family in their tribe: how many of their
 * surname are alive and how old the eldest is. Null when they have no surname
 * or no living kin of it are counted.
 */
export function familySentence(
  org: { surname?: string; lineage_id?: string },
  organisms: ReadonlyArray<{ alive: boolean; lineage_id?: string; surname?: string; age: number }>,
): string | null {
  if (!org.surname) return null
  const line = familyLines(organisms, org.lineage_id ?? '', Number.MAX_SAFE_INTEGER).find(
    (f) => f.surname === org.surname,
  )
  if (!line) return null
  return t('model.family.sentence', {
    surname: line.surname,
    living: t('model.family.livingCount', { count: formatNumber(line.living) }),
    days: t('model.family.dayCount', { count: formatNumber(line.eldestDays) }),
  })
}
