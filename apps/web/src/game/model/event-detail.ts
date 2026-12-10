import { t, type MessageKey } from '../../i18n'
import type { SimEvent } from '../../shared/types'

export const FIXED_EVENT_DETAILS: Readonly<Record<string, string>> = {
  curse: 'was cursed: bad luck, fear and sickness fell on them',
  disease_death: 'succumbed to illness',
  forsaken: 'feel forsaken by the gods',
  loss: 'the pregnancy ended when the mother could no longer carry it',
  service: 'the priest leads the weekly service at the temple',
  speech: 'the leader gives a speech on the plaza',
}

export function eventDetailText(event: Pick<SimEvent, 'detail'> & { type?: string }): string {
  const detail = event.detail ?? ''
  const type = event.type
  if (!type || !Object.hasOwn(FIXED_EVENT_DETAILS, type) || FIXED_EVENT_DETAILS[type] !== detail.trim())
    return detail
  return t(`panels.eventRow.detail.${type}` as MessageKey)
}
