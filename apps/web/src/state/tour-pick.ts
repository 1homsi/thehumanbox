let pick: string | null = null

/** The automatic tour is about to select and follow this person; the player did not choose them. */
export function noteTourPick(id: string): void {
  pick = id
}

/** The person the tour picked, until the player looks at someone else. */
export function tourPick(selected: string | null, followed: string | null): string | null {
  if (pick !== selected && pick !== followed) pick = null
  return pick
}
