import { hasMessage, t, type MessageKey } from '../../i18n'

export function currencyWord(unit: string): string {
  const key = `model.territory.currency.${unit}`
  return hasMessage(key) ? t(key as MessageKey) : unit
}
