import type { OmenInfo, WorldState } from '../../shared/types'
import { useCameraFocus } from '../../state/camera-focus'
import { useUIStore } from '../../state/store'
import { knownTribeName } from '../../state/worldStore'
import { giftTimeLeft } from '../../game/model/gifts'
import { knownOmens, OMEN_KINDS, omenTimeLeft } from '../../game/model/omens'
import { tribeHome } from '../../game/model/tribe-peril'
import { ToolSprite } from '../toolbar/ToolSprite'
import { TimeBar } from './TimeBar'
import { t } from '../../i18n'

/** Disasters on their way. A click looks at the place and picks up the power that turns it aside. */
export function OmenRows({ world, onHelp }: { world: WorldState; onHelp: (omen: OmenInfo) => void }) {
  return knownOmens(world.omens).map((omen) => (
    <button
      key={`${omen.kind}:${omen.since}`}
      role="menuitem"
      className="prayer-row omen-row"
      onClick={() => onHelp(omen)}
    >
      <ToolSprite icon={OMEN_KINDS[omen.kind].icon} size={16} />
      <span>{t(OMEN_KINDS[omen.kind].text)}</span>
      <TimeBar left={omenTimeLeft(omen, world.tick)} />
    </button>
  ))
}

/** Tribes in a new age, waiting for a gift. A click opens the tribe's card, where the three are. */
export function GiftRows({ world, onClose }: { world: WorldState; onClose: () => void }) {
  const setFocus = useUIStore((s) => s.setFocus)
  const focusTile = useCameraFocus((s) => s.focusTile)
  return (world.gifts?.offers ?? []).map((offer) => (
    <button
      key={`gift:${offer.lineage_id}`}
      role="menuitem"
      className="prayer-row gift-row"
      onClick={() => {
        onClose()
        setFocus(`lineage:${offer.lineage_id}`)
        const home = tribeHome(world, offer.lineage_id)
        if (home) focusTile(Math.round(home.x), Math.round(home.y))
      }}
    >
      <ToolSprite icon="🎁" size={16} />
      <span>
        {t('panels.gift.row', {
          tribe: knownTribeName(world.lineage_names, offer.lineage_id) ?? offer.lineage_id.slice(0, 6),
        })}
      </span>
      <TimeBar left={giftTimeLeft(offer, world.tick)} />
    </button>
  ))
}
