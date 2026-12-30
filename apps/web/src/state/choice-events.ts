import type { GiftName, OmenInfo, WorldState } from '../shared/types'
import { highestEra, worldEpitaph } from '../game/model/world-end'
import type { BestWorld } from '../game/model/best-world'
import type { CommandOutcome } from '../simulation/command-outcome'
import { trackEvent } from '../shared/observability'
import { calendarAt } from '../game/model/calendar'

// Whether players use the choices the world gives them: gifts, omens, faith and what they do when it ends.

type Gifts = NonNullable<WorldState['gifts']>
type Offer = Gifts['offers'][number]

const keyOf = (offer: Offer): string => `${offer.lineage_id}:${offer.made}`

/** The offers of the last frame, or null before the first. */
let waiting: Map<string, Offer> | null = null
let lastTick = 0
/** Offers the player is answering, so the elders are not credited with them. */
const answering = new Set<string>()

/** Call with every frame: tells apart gifts newly offered and gifts the elders took for themselves. */
export function watchGifts(world: Pick<WorldState, 'tick' | 'gifts'>): void {
  const offers = new Map((world.gifts?.offers ?? []).map((offer) => [keyOf(offer), offer]))
  const before = world.tick < lastTick ? null : waiting
  waiting = offers
  lastTick = world.tick
  // What was already waiting when the world opened was offered in an earlier visit.
  if (!before) {
    answering.clear()
    return
  }
  for (const [key, offer] of offers) {
    if (!before.has(key)) trackEvent('gift_offered', { options: offer.options, year: yearOf(world.tick) })
  }
  for (const [key, offer] of before) {
    if (offers.has(key) || answering.delete(key)) continue
    // A tribe that died out took no gift.
    const gift = offer.options.find((g) => world.gifts?.held[offer.lineage_id]?.includes(g))
    if (gift)
      trackEvent('gift_chosen', { gift, by: 'elders', options: offer.options, year: yearOf(world.tick) })
  }
}

/** Sends the player's choice of gift, and notes it when the world accepts. */
export async function givingGift(
  lineage: string,
  gift: GiftName,
  send: () => Promise<CommandOutcome>,
): Promise<boolean> {
  const offer = [...(waiting?.values() ?? [])].find((o) => o.lineage_id === lineage)
  if (offer) answering.add(keyOf(offer))
  let applied = false
  try {
    applied = (await send()).applied
  } finally {
    if (!applied && offer) answering.delete(keyOf(offer))
  }
  if (applied) {
    trackEvent('gift_chosen', { gift, by: 'player', options: offer?.options ?? null, year: yearOf(lastTick) })
  }
  return applied
}

export function noteOmenOpened(omen: OmenInfo, tick: number): void {
  trackEvent('omen_opened', { kind: omen.kind, year: yearOf(tick) })
}

const REFUSAL_GAP_MS = 10_000
const refusedAt = new Map<string, number>()

/** A miracle its tribe had too little faith for. Clicking on in vain counts once. */
export function noteRefusal(cmd: string, outcome: CommandOutcome): void {
  if (outcome.applied || outcome.code !== 'little_faith') return
  const now = Date.now()
  if (now - (refusedAt.get(cmd) ?? -Infinity) < REFUSAL_GAP_MS) return
  refusedAt.set(cmd, now)
  trackEvent('miracle_refused', { miracle: cmd, cost: outcome.faith ?? null })
}

const ENDED_KEY = 'thb:last-ending'

/**
 * The last person died. `witnessed` is whether people were alive earlier in this visit: a silent world
 * that is only opened again has already been counted.
 */
export function noteWorldEnded(
  world: WorldState,
  { seed, toBeat, witnessed }: { seed: string | null; toBeat: BestWorld | null; witnessed: boolean },
): void {
  const end = worldEpitaph(world)
  const ending = `${seed ?? 'shared'}:${end.years}`
  let seen: string | null = null
  try {
    seen = window.localStorage.getItem(ENDED_KEY)
    window.localStorage.setItem(ENDED_KEY, ending)
  } catch {
    /* without storage only endings seen live count for sure */
  }
  if (!witnessed && seen === ending) return
  trackEvent('world_ended', {
    years: end.years,
    peak_people: end.peak,
    tribes: end.tribes,
    age: highestEra(world),
    prayers_answered: end.answered,
    prayers_unanswered: end.forsaken,
    best_before: toBeat?.years ?? null,
    new_record: toBeat ? end.years > toBeat.years : null,
  })
}

const yearOf = (tick: number): number => calendarAt(tick).year
