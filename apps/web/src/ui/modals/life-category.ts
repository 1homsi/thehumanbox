import { hasMessage, t, type MessageKey } from '../../i18n'

export function lifeCategoryWord(category: string): string {
  const key = `dialogs.life.category.${category}`
  return hasMessage(key) ? t(key as MessageKey) : category.replace(/_/g, ' ')
}
