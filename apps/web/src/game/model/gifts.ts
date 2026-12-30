import type { GiftName, GiftOffer, WorldState } from '../../shared/types'
import { t } from '../../i18n'

export const GIFT_ICON: Record<GiftName, string> = {
  healers: '❤️',
  big_families: '👪',
  hardy: '🛡️',
  lore_keepers: '📖',
  seafarers: '🐟',
  farmers: '🌾',
  hunters: '🏹',
  builders: '🔨',
  feared: '⚔️',
  peacemakers: '🕊️',
  traders: '🪙',
  devout: '🙏',
}

const known = (gift: string): gift is GiftName => Object.hasOwn(GIFT_ICON, gift)

export const giftName = (gift: GiftName): string => t(`panels.gift.${gift}.name`)
/** What the gift gives, and what it asks for in return. */
export const giftText = (gift: GiftName): string => t(`panels.gift.${gift}.text`)

/** The gifts a tribe is waiting to be given one of. */
export function giftOfferOf(world: Pick<WorldState, 'gifts'>, lineage: string): GiftOffer | null {
  const offer = world.gifts?.offers.find((o) => o.lineage_id === lineage)
  return offer ? { ...offer, options: offer.options.filter(known) } : null
}

/** The gifts a tribe already lives by, oldest first. */
export function giftsHeld(world: Pick<WorldState, 'gifts'>, lineage: string): GiftName[] {
  return (world.gifts?.held[lineage] ?? []).filter(known)
}

export function giftTimeLeft(offer: GiftOffer, tick: number): number {
  return Math.max(0, Math.min(1, (offer.expires - tick) / Math.max(1, offer.expires - offer.made)))
}
