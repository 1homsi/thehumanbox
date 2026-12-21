import { t, type MessageKey } from '../../i18n'

export interface LifeEntry {
  category: string
  text: string
  related_name?: string
}

export const LIFE_ENTRY_TEMPLATES: ReadonlyArray<readonly [string, string, MessageKey]> = [
  ['friendship', 'became close friends with {name}', 'dialogs.life.entry.closeFriends'],
  ['friendship', 'made peace with {name}', 'dialogs.life.entry.madePeace'],
  ['loss', 'lost my beloved {name}', 'dialogs.life.entry.lostBeloved'],
  ['loss', 'witnessed {name} die', 'dialogs.life.entry.witnessedDie'],
  ['inheritance', 'inherited the family home from {name}', 'dialogs.life.entry.inheritedHome'],
  ['love', 'fell in love with {name}', 'dialogs.life.entry.fellInLove'],
  ['birth', 'gave birth to {name}', 'dialogs.life.entry.gaveBirth'],
  ['birth', 'welcomed {name} into the world', 'dialogs.life.entry.welcomed'],
  ['rivalry', 'competing with {name} for the same person', 'dialogs.life.entry.competing'],
  ['household', 'moved in with {name}', 'dialogs.life.entry.movedInWith'],
  ['household', '{name} moved in with me', 'dialogs.life.entry.movedInWithMe'],
  ['care', 'fed by my child {name}', 'dialogs.life.entry.fedByChild'],
  ['religion', 'sat with {name} at the weekly service', 'dialogs.life.entry.weeklyService'],
  ['farewell', 'parted ways with {name}', 'dialogs.life.entry.partedWays'],
  ['care', '{name} brought me water', 'dialogs.life.entry.broughtWater'],
  ['care', '{name} shared food with me', 'dialogs.life.entry.sharedFood'],
]

export function lifeEntryText(entry: LifeEntry): string {
  const name = entry.related_name
  if (!name) return entry.text
  for (const [category, english, key] of LIFE_ENTRY_TEMPLATES) {
    if (category === entry.category && english.replace('{name}', () => name) === entry.text)
      return t(key, { name })
  }
  return entry.text
}
