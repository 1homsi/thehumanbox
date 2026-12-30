import { useState } from 'react'
import type { GiftName, WorldState } from '../../shared/types'
import { GIFT_ICON, giftName, giftOfferOf, giftsHeld, giftText } from '../../game/model/gifts'
import { ToolSprite } from '../toolbar/ToolSprite'
import { t } from '../../i18n'

interface Props {
  world: WorldState
  lineage: string
  /** Give the tribe one of the gifts it is offered; false when the world refuses. */
  onGift: (lineage: string, gift: GiftName) => Promise<boolean>
}

/** The gifts a tribe lives by, and the choice of three while it waits for one. */
export function TribeGifts({ world, lineage, onGift }: Props) {
  const [sending, setSending] = useState(false)
  const [refused, setRefused] = useState(false)
  const offer = giftOfferOf(world, lineage)
  const held = giftsHeld(world, lineage)
  const give = (gift: GiftName) => {
    setSending(true)
    setRefused(false)
    const done = (ok: boolean) => {
      setSending(false)
      setRefused(!ok)
    }
    onGift(lineage, gift).then(done, () => done(false))
  }
  return (
    <>
      {offer && offer.options.length > 0 && (
        <div className="tribe-gifts" role="group" aria-label={t('panels.gift.head')}>
          <strong>{t('panels.gift.head')}</strong>
          {offer.options.map((gift) => (
            <button
              key={gift}
              type="button"
              className="tribe-gift"
              disabled={sending}
              onClick={() => give(gift)}
            >
              <ToolSprite icon={GIFT_ICON[gift]} size={18} />
              <span>
                <b>{giftName(gift)}</b>
                <small>{giftText(gift)}</small>
              </span>
            </button>
          ))}
          <small>{t('panels.gift.note')}</small>
          {refused && <small role="alert">{t('panels.gift.refused')}</small>}
        </div>
      )}
      {held.length > 0 && (
        <div className="tribe-card-relations">
          {t('panels.gift.held')}{' '}
          {held.map((gift, i) => (
            <span key={gift} title={giftText(gift)}>
              {i > 0 && ' · '}
              {giftName(gift)}
            </span>
          ))}
        </div>
      )}
    </>
  )
}
