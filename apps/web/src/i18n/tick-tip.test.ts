import { afterEach, describe, expect, it } from 'vitest'
import { formatNumber, loadLocale, t } from './index'

afterEach(async () => {
  await loadLocale('en')
})

function tip(days: number): string {
  return t('header.tickTip', {
    tick: formatNumber(days * 600),
    count: formatNumber(days),
    days: formatNumber(days),
  })
}

describe('header tick tooltip', () => {
  it('counts one day in the singular', () => {
    expect(tip(1)).toContain('1 day has passed.')
    expect(tip(3)).toContain('3 days have passed.')
  })

  it('uses the Polish one, few and many forms', async () => {
    await loadLocale('pl')
    expect(tip(1)).toContain('Minął 1 dzień.')
    expect(tip(3)).toContain('Minęły 3 dni.')
    expect(tip(5)).toContain('Minęło 5 dni.')
  })
})
