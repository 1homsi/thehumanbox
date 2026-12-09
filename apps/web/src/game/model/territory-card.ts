import type { WorldState } from '../../shared/types'
import { currencyWord } from './currency'
import { formatNumber, t, type MessageKey } from '../../i18n'
import { eraWord } from '../../shared/era-words'
import { lineageDress } from '../../shared/lineageEras'
import { wealthGapOf } from './inequality'
import { leadershipOf } from './leadership'
import { townLine, townNear } from './town-role'
import { itemWord } from '../../ui/sim-words'

/** The town a tribe is known for, by its specialty good. Keys, read with t() where they are shown. */
const TOWNS = new Map<string, MessageKey>([
  ['ore', 'model.territory.towns.ore'],
  ['salt', 'model.territory.towns.salt'],
  ['clay', 'model.territory.towns.clay'],
  ['spice', 'model.territory.towns.spice'],
  ['ochre', 'model.territory.towns.ochre'],
  ['fur', 'model.territory.towns.fur'],
])

/** What the hover card says about a tribe whose land the pointer rests on. */
export interface TerritoryCardFacts {
  name: string
  people: number
  leader: string | null
  government: string | null
  era: string | null
  wealthGap: string | null
  trade: string | null
  goods: string | null
  town: string | null
  contested: boolean
}

/**
 * The land goods a tribe holds (clay, salt, ore, ...), most first, in a few words. Null when
 * its people hold none, so a tribe whose ground gives nothing shows nothing.
 */
export function goodsOfTribe(world: Pick<WorldState, 'land_goods'>, lineage: string): string | null {
  const held = world.land_goods?.[lineage] ?? {}
  const parts = Object.entries(held)
    .filter(([, count]) => count > 0)
    .sort(([nameA, countA], [nameB, countB]) => countB - countA || nameA.localeCompare(nameB))
    .map(([good, count]) => `${formatNumber(count)} ${itemWord(good)}`)
  return parts.length > 0 ? t('model.territory.holds', { goods: parts.join(', ') }) : null
}

/**
 * A tribe's trade in a few words: the routes it is on, the goods those routes
 * have carried, the caravans on the road to or from it, and the price of the
 * goods on their way in (a scarce good sells dearer). Null while the tribe has
 * no route, so a tribe that does not trade shows nothing.
 */
/** The town a tribe is known for, in words ("a mining town"), or null when it has no specialty. */
function specialtyOfTribe(world: Pick<WorldState, 'specialties'>, lineage: string): string | null {
  const good = world.specialties?.[lineage]
  if (!good) return null
  const key = TOWNS.get(good)
  return key ? t(key) : null
}

export function tradeOfTribe(
  world: Pick<
    WorldState,
    'trade_routes' | 'caravans' | 'trade_income' | 'trade_barter' | 'lineage_currencies'
  >,
  lineage: string,
): string | null {
  const routes = (world.trade_routes ?? []).filter(
    (route) => route.lineage_a === lineage || route.lineage_b === lineage,
  )
  if (routes.length === 0) return null
  // The coin of the tribe's age ("beads" in the Bronze age, "coins" in the Iron age), when known.
  const unit = world.lineage_currencies?.[lineage]
    ? ` ${currencyWord(world.lineage_currencies[lineage])}`
    : ''
  const goods = routes.reduce((sum, route) => sum + route.volume, 0)
  const caravans = (world.caravans ?? []).filter(
    (caravan) => caravan.sender_lineage === lineage || caravan.receiver_lineage === lineage,
  )
  const inbound = caravans.find((caravan) => caravan.receiver_lineage === lineage)
  const parts = [t('model.territory.routes', { count: formatNumber(routes.length) })]
  if (routes.some((route) => route.embargoed)) parts.push(t('model.territory.embargoed'))
  else if (routes.some((route) => route.agreement)) parts.push(t('model.territory.agreement'))
  // A first caravan still on the road has delivered nothing yet, so no goods are named.
  if (goods > 0) parts.push(t('model.territory.goods', { count: formatNumber(goods) }))
  if (caravans.length > 0) parts.push(t('model.territory.caravans', { count: formatNumber(caravans.length) }))
  if (inbound) {
    parts.push(
      t('model.territory.buying', {
        cargo: itemWord(inbound.cargo),
        price: formatNumber(inbound.unit_price),
        unit,
      }),
    )
  }
  const earned = world.trade_income?.[lineage] ?? 0
  if (earned > 0) parts.push(t('model.territory.earned', { amount: formatNumber(earned), unit }))
  const bartered = world.trade_barter?.[lineage] ?? 0
  if (bartered > 0) parts.push(t('model.territory.bartered', { amount: formatNumber(bartered) }))
  return parts.join(' · ')
}

/** A tribe's era in words, from the simulation's lineage eras (a list of rows or a map). */
export function eraNameOf(
  world: Pick<WorldState, 'lineage_eras' | 'lineage_branches'>,
  lineage: string,
): string | null {
  const raw = lineageDress(world)[lineage]
  return raw ? eraWord(raw) : null
}

/** The facts a tribe's territory card shows: name, people alive, who leads it, its era and wealth gap. */
export function territoryCardFacts(
  world: WorldState,
  lineage: string,
  contested: boolean,
  at?: { x: number; y: number },
): TerritoryCardFacts {
  const leadership = leadershipOf(world, lineage)
  return {
    name: world.lineage_names?.[lineage] ?? lineage,
    people: world.organisms.filter((o) => o.alive && o.lineage_id === lineage).length,
    leader: leadership?.leader?.name ?? null,
    government: leadership?.government ?? null,
    era: eraNameOf(world, lineage),
    wealthGap: wealthGapOf(world.lineage_inequality, lineage),
    trade:
      [specialtyOfTribe(world, lineage), tradeOfTribe(world, lineage)].filter(Boolean).join(' · ') || null,
    goods: goodsOfTribe(world, lineage),
    town: at ? townLine(townNear(world, lineage, at.x, at.y)) : null,
    contested,
  }
}
