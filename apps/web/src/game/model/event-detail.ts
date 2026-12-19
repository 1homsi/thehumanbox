import { t, type MessageKey } from '../../i18n'
import type { SimEvent } from '../../shared/types'

export const FIXED_EVENT_DETAILS: Readonly<Record<string, string>> = {
  curse: 'was cursed: bad luck, fear and sickness fell on them',
  disease_death: 'succumbed to illness',
  forsaken: 'feel forsaken by the gods',
  loss: 'the pregnancy ended when the mother could no longer carry it',
  service: 'the priest leads the weekly service at the temple',
}

const speechDetails = new Map([
  ['the leader gives a speech on the plaza', 'speech'],
  ['the assembly granted emergency food aid', 'assemblyAid'],
  ['residents petitioned the leader for food relief', 'assemblyPetition'],
  ['the leader took questions in the plaza', 'assemblyQuestions'],
  ['the leader addressed the town in the plaza', 'speech'],
])

export function eventDetailText(event: Pick<SimEvent, 'detail'> & { type?: string }): string {
  const detail = event.detail ?? ''
  const type = event.type
  if (type === 'speech') {
    const key = speechDetails.get(detail.trim())
    return key ? t(`panels.eventRow.detail.${key}` as MessageKey) : detail
  }
  if (!type || !Object.hasOwn(FIXED_EVENT_DETAILS, type) || FIXED_EVENT_DETAILS[type] !== detail.trim())
    return detail
  return t(`panels.eventRow.detail.${type}` as MessageKey)
}
