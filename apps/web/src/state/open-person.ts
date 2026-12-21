import { personName } from '../shared/personName'
import { useUIStore } from './store'

/** Open what there is to see of a person: the card of someone living, the life story of someone who died. */
export function openPerson(person: {
  id: string
  alive: boolean
  name?: string | null
  custom_name?: string | null
}): void {
  const ui = useUIStore.getState()
  if (person.alive) {
    ui.selectOrg(person.id)
    return
  }
  // Selecting someone ends the random tour; so does opening a life story.
  ui.setViewFlag('randomTour', false)
  ui.openLife(person.id, personName(person))
}
