// The longest this player has kept a world alive, so a world that falls silent can be held against it.

const KEY = 'thb:best-world'

export interface BestWorld {
  years: number
  /** The world it was, so that a world is never measured against itself. */
  seed: string
}

export function readBestWorld(): BestWorld | null {
  try {
    const value: unknown = JSON.parse(window.localStorage.getItem(KEY) ?? 'null')
    if (typeof value !== 'object' || value === null) return null
    const { years, seed } = value as Record<string, unknown>
    return typeof years === 'number' && Number.isFinite(years) && typeof seed === 'string'
      ? { years, seed }
      : null
  } catch {
    return null
  }
}

/** Notes how long a world that fell silent had lasted, and gives back the record it had to beat. */
export function recordWorld(lost: BestWorld): BestWorld | null {
  const best = readBestWorld()
  if (!best || lost.years > best.years) {
    try {
      window.localStorage.setItem(KEY, JSON.stringify(lost))
    } catch {
      /* the record is a nicety: without storage there is none */
    }
  }
  // The same ending seen again (a reload) is not a record to beat.
  return best && !(best.seed === lost.seed && best.years === lost.years) ? best : null
}
