import type { Farewell, Heir } from '../../game/model/farewell'
import { ageInYears } from '../../game/model/calendar'
import { deathLine } from '../../game/model/death'
import { shortLifeStory } from '../../game/model/life-story'
import { t } from '../../i18n'
import { personName } from '../../shared/personName'
import type { OrganismState } from '../../shared/types'
import { Portrait } from '../panels/person/Portrait'
import './farewell-card.css'

interface Props {
  farewell: Farewell
  living: readonly OrganismState[]
  heir: Heir | null
  onHold: (on: boolean) => void
  onRead: () => void
  onFollow: (id: string) => void
  onClose: () => void
}

export function FarewellCard({ farewell, living, heir, onHold, onRead, onFollow, onClose }: Props) {
  const { person, events } = farewell
  const name = [personName(person), person.surname].filter(Boolean).join(' ')
  const story = shortLifeStory(person, living, events)
  return (
    <div
      className="desktop-toast farewell-card"
      role="status"
      aria-live="polite"
      onPointerEnter={() => onHold(true)}
      onPointerLeave={() => onHold(false)}
      onFocus={() => onHold(true)}
      onBlur={() => onHold(false)}
    >
      <button
        type="button"
        className="desktop-toast-close"
        aria-label={t('panels.farewell.dismiss')}
        onClick={onClose}
      >
        ×
      </button>
      <div className="farewell-head">
        <span className="farewell-portrait">
          <Portrait person={person} size={40} />
        </span>
        <div className="farewell-who">
          <div className="desktop-toast-title">{t('panels.farewell.title', { name })}</div>
          <div className="farewell-end">
            {deathLine(person) ?? t('panels.farewell.age', { age: ageInYears(person.age) })}
          </div>
        </div>
      </div>
      {story.length > 0 && <p className="farewell-story">{story.join(' ')}</p>}
      <div className="desktop-toast-actions farewell-actions">
        <button type="button" className="desktop-toast-secondary" onClick={onRead}>
          {t('panels.farewell.read')}
        </button>
        {heir && (
          <button type="button" className="desktop-toast-primary" onClick={() => onFollow(heir.person.id)}>
            {t(heir.kind === 'child' ? 'panels.farewell.followChild' : 'panels.farewell.followPartner', {
              name: personName(heir.person),
            })}
          </button>
        )}
      </div>
    </div>
  )
}
