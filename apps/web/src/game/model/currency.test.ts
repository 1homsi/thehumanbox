import { readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { afterEach, describe, expect, it } from 'vitest'
import { hasMessage, loadLocale } from '../../i18n'
import { currencyWord } from './currency'
import { tradeOfTribe } from './territory-card'

describe('currency words', () => {
  afterEach(async () => {
    await loadLocale('en')
  })

  it('names every currency the simulation hands out', () => {
    const file = path.join(
      path.dirname(fileURLToPath(import.meta.url)),
      '../../../../../crates/sim-core/src/sim/civ/society/economy.rs',
    )
    const body = readFileSync(file, 'utf8').split('fn currency_unit_for_era')[1]!.split('\n}\n')[0]!
    const units = [...body.matchAll(/=> "([a-z]+)"/g)].map((m) => m[1]!)
    expect(units.length).toBeGreaterThan(5)
    expect(units.filter((unit) => !hasMessage(`model.territory.currency.${unit}`))).toEqual([])
  })

  it('names a currency in the active language and an unknown one as sent', async () => {
    await loadLocale('de')
    expect(currencyWord('coins')).toBe('Münzen')
    expect(currencyWord('cowries')).toBe('cowries')
  })

  it('counts trade earnings in the tribe currency, in the active language', async () => {
    await loadLocale('de')
    const line = tradeOfTribe(
      {
        trade_routes: [{ lineage_a: 'red', lineage_b: 'blue', volume: 0 }],
        trade_income: { red: 7 },
        lineage_currencies: { red: 'beads' },
      } as unknown as Parameters<typeof tradeOfTribe>[0],
      'red',
    )
    expect(line).toContain('Perlen')
    expect(line).not.toContain('beads')
  })
})
