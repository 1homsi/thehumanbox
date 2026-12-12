import { useCameraFocus } from '../../state/camera-focus'
import { useUIStore } from '../../state/store'
import type { WorldState } from '../../shared/types'
import { PERIL_HELP, remainingLine, tribeHome } from '../../game/model/tribe-peril'
import { ToolSprite } from '../toolbar/ToolSprite'
import { t } from '../../i18n'

export function PerilRows({ world, onClose }: { world: WorldState; onClose: () => void }) {
  const setFocus = useUIStore((s) => s.setFocus)
  const focusTile = useCameraFocus((s) => s.focusTile)
  return [...(world.tribes_in_peril ?? [])]
    .sort((a, b) => a.population - b.population)
    .map((peril) => (
      <button
        key={peril.lineage_id}
        role="menuitem"
        className="prayer-row peril-row"
        onClick={() => {
          onClose()
          setFocus(`lineage:${peril.lineage_id}`)
          const home = tribeHome(world, peril.lineage_id)
          if (home) focusTile(Math.round(home.x), Math.round(home.y))
        }}
      >
        <ToolSprite icon="⚠️" size={16} />
        <span>
          {t('panels.peril.tipOne', {
            tribe: peril.tribe,
            remaining: remainingLine(peril.population),
            reason: t(PERIL_HELP[peril.cause].reason),
          })}
        </span>
      </button>
    ))
}
