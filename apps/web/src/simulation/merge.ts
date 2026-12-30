import type { WorldState, GridState, OrganismState, AnimalState } from '../shared/types'
import { type IncomingWorldFrame, applyGridWire, forEachOrgSoa, EMPTY_HISTORY, PERSON_FACTS } from './wire'

function mergeDefined<T extends object>(target: T, src: Partial<T>): T {
  let changed = false
  const tgt = target as Record<string, unknown>
  for (const k in src) {
    const v = (src as Record<string, unknown>)[k]
    if (v === undefined) continue
    // `null` is applied as a delete below, so it is a no-op when the key is
    // already absent. A bare `tgt[k] !== v` treated "cleared" and "never
    // set" as different, so every field the wire nulls out looked changed on
    // every frame — reallocating every organism 10x/s and defeating the
    // identity fast path the rest of this module exists to provide.
    const cur = tgt[k]
    const differs = v === null ? cur !== undefined && cur !== null : cur !== v
    if (differs) {
      changed = true
      break
    }
  }
  if (!changed) return target
  const out = { ...target } as Record<string, unknown>
  for (const k in src) {
    const v = (src as Record<string, unknown>)[k]
    if (v === undefined) continue
    // An explicit `null` is the wire's "this was cleared" signal (see
    // `wire.ts`, where a -32768 wander-target sentinel and an absent
    // partner both become null). Skipping it here — as this function
    // previously did — made the merge union-only, so a cleared
    // `partner_id` / `target_x` stayed frozen at its last non-null value
    // until the next cold frame.
    if (v === null) delete out[k]
    else out[k] = v
  }
  return out as T
}

/**
 * Merges a full frame's row. It lists only the facts that are not at their default, so one we hold and
 * the row lacks was cleared: a leader replaced, a sickness over. Other missing keys are merely unsent.
 */
function mergeFullRow(cached: OrganismState, row: OrganismState): OrganismState {
  const held = cached as unknown as Record<string, unknown>
  const sent = row as unknown as Record<string, unknown>
  let cleared: Record<string, null> | undefined
  for (const key of PERSON_FACTS) {
    if (sent[key] === undefined && held[key] !== undefined) (cleared ??= {})[key] = null
  }
  return mergeDefined(cached, cleared ? ({ ...row, ...cleared } as Partial<OrganismState>) : row)
}

function shallowEqRecord<V>(a: Record<string, V> | undefined, b: Record<string, V> | undefined): boolean {
  if (a === b) return true
  if (!a || !b) return false
  const ka = Object.keys(a),
    kb = Object.keys(b)
  if (ka.length !== kb.length) return false
  for (const k of ka) if (a[k] !== b[k]) return false
  return true
}

function reuseIfEqual<T extends Record<string, V> | undefined, V>(incoming: T, cached: T): T {
  return shallowEqRecord(incoming as Record<string, V> | undefined, cached as Record<string, V> | undefined)
    ? cached
    : incoming
}

function reuseArrayIfShallowEqual<T>(incoming: T[] | undefined, cached: T[] | undefined): T[] | undefined {
  if (incoming === cached) return cached
  if (!incoming || !cached) return incoming
  if (incoming.length !== cached.length) return incoming
  for (let i = 0; i < incoming.length; i++) if (incoming[i] !== cached[i]) return incoming
  return cached
}

export interface MergeCaches {
  organisms: Map<string, OrganismState>
  animals: Map<number, AnimalState>
  grid: GridState | null
  prevWorld: WorldState | null
}

export interface MergeResult {
  next: WorldState
  grid: GridState
}

export function mergeFrame(parsed: IncomingWorldFrame, caches: MergeCaches): MergeResult {
  const grid = applyGridWire(parsed.grid, caches.grid)

  // parsed.organisms is the full AoS (cold + hot fields). When absent,
  // parsed.organisms_hot is the SoA delta - only hot fields. The SoA
  // type tracks this honestly via ExpandedOrgDelta = Partial<OrganismState>
  // so downstream code can't accidentally read a cold field off a
  // SoA-only record.
  const fullFrameOrgs: OrganismState[] = parsed.organisms ?? []
  const deltaOrgIds = parsed.organisms_hot?.ids ?? []

  // An `organisms_complete` frame is authoritative, including when it is
  // empty (total extinction). The extra `length > 0` guard meant an empty
  // complete frame fell through to the delta branch and left the whole
  // organism cache — and therefore `world.organisms` and the store's
  // `byId` — frozen on the last-known roster. Compare the animals branch
  // below, which rebuilds unconditionally.
  if (parsed.organisms_complete) {
    const next = new Map<string, OrganismState>()
    for (const org of fullFrameOrgs) {
      const existing = caches.organisms.get(org.id)
      next.set(org.id, existing ? mergeFullRow(existing, org) : org)
    }
    caches.organisms = next
  } else {
    // Deltas (SoA) only merge onto an existing cache entry - a brand-
    // new id appearing in a delta would be missing cold fields (name,
    // lineage_id, traits) so we drop it; the next full frame will
    // include it as AoS and seed the cache properly.
    if (parsed.organisms_hot) {
      forEachOrgSoa(parsed.organisms_hot, (org) => {
        const existing = caches.organisms.get(org.id)
        if (existing) {
          caches.organisms.set(org.id, mergeDefined(existing, org as Partial<OrganismState>))
        }
      })
    }
    // Late-arriving cold fields can still come via a non-SoA full
    // frame in the same parsed payload (very rare, but legal).
    for (const org of fullFrameOrgs) {
      const existing = caches.organisms.get(org.id)
      caches.organisms.set(org.id, existing ? mergeFullRow(existing, org) : org)
    }
  }

  if (parsed.animals_complete) {
    caches.animals = new Map(parsed.animals.map((a) => [a.id, a]))
  } else {
    for (const animal of parsed.animals) {
      const existing = caches.animals.get(animal.id)
      caches.animals.set(animal.id, existing ? mergeDefined(existing, animal) : animal)
    }
  }

  // Build the viewport list from whichever stream populated this frame.
  // Always resolve through the cache so cold fields (name, lineage_id,
  // traits) are present.
  const viewportOrgs: OrganismState[] = []
  if (fullFrameOrgs.length > 0) {
    for (const org of fullFrameOrgs) {
      const cached = caches.organisms.get(org.id)
      if (cached) viewportOrgs.push(cached)
    }
  } else {
    for (const id of deltaOrgIds) {
      const cached = caches.organisms.get(id)
      if (cached) viewportOrgs.push(cached)
    }
  }
  const viewportAnimals = parsed.animals.map((a) => caches.animals.get(a.id) ?? a)
  const base = caches.prevWorld

  const incomingLineageNames = parsed.lineage_names ?? base?.lineage_names
  const incomingSexWords = parsed.sex_words ?? base?.sex_words

  const next: WorldState = {
    frame_id: parsed.frame_id,
    server_sent_at_ms: parsed.server_sent_at_ms,
    frame_kind: parsed.frame_kind,
    tick: parsed.tick,
    population_limit: parsed.population_limit ?? base?.population_limit,
    grid,
    events: reuseArrayIfShallowEqual(parsed.events ?? base?.events ?? [], base?.events) ?? [],
    is_day: parsed.is_day ?? base?.is_day ?? true,
    day_progress: parsed.day_progress ?? base?.day_progress ?? 0,
    season: parsed.season ?? base?.season ?? 'equilibrium',
    season_progress: parsed.season_progress ?? base?.season_progress ?? 0,
    drought: parsed.drought,
    weather: parsed.weather,
    history: parsed.history ?? base?.history ?? EMPTY_HISTORY,
    story_history: parsed.story_history ?? base?.story_history ?? [],
    pop_history: parsed.pop_history ?? base?.pop_history ?? [],
    tribal_relations: parsed.tribal_relations ?? base?.tribal_relations ?? [],
    relation_reasons: parsed.relation_reasons ?? base?.relation_reasons,
    wars: parsed.wars ?? base?.wars,
    lineage_unrest: parsed.lineage_unrest ?? base?.lineage_unrest,
    lineage_sizes: parsed.lineage_sizes ?? base?.lineage_sizes ?? [],
    lineage_names: reuseIfEqual(incomingLineageNames, base?.lineage_names),
    labor: parsed.labor ?? base?.labor,
    lineage_inequality: parsed.lineage_inequality ?? base?.lineage_inequality,
    lineage_bread_stores: parsed.lineage_bread_stores ?? base?.lineage_bread_stores,
    lineage_food_stores: parsed.lineage_food_stores ?? base?.lineage_food_stores,
    lineage_words: parsed.lineage_words ?? base?.lineage_words,
    lineage_centroid_history: parsed.lineage_centroid_history ?? base?.lineage_centroid_history,
    lineage_homes: parsed.lineage_homes ?? base?.lineage_homes,
    lineage_lore: parsed.lineage_lore ?? base?.lineage_lore,
    tribe_chronicle: parsed.tribe_chronicle ?? base?.tribe_chronicle,
    goals: parsed.goals ?? base?.goals ?? [],
    difficulty: parsed.difficulty ?? base?.difficulty ?? 'normal',
    lost_tick: 'lost_tick' in parsed ? (parsed.lost_tick ?? null) : (base?.lost_tick ?? null),
    current_era: parsed.current_era ?? base?.current_era,
    featured_org_id: 'lost_tick' in parsed ? parsed.featured_org_id : base?.featured_org_id,
    sex_words: reuseArrayIfShallowEqual(
      incomingSexWords as string[] | undefined,
      base?.sex_words as string[] | undefined,
    ) as [string, string] | undefined,
    territory: parsed.territory ?? base?.territory,
    // Materialise the org / animal arrays from the cache, then reuse
    // the previous frame's array reference when membership *and*
    // identities are unchanged. This is the key to keeping selectors
    // like `s.world?.organisms` from re-firing every tick - zustand
    // selectors short-circuit on Object.is(prev, next).
    organisms: reuseArrayIfShallowEqual(Array.from(caches.organisms.values()), base?.organisms) ?? [],
    viewport_organisms: viewportOrgs,
    organisms_complete: parsed.organisms_complete,
    animals: reuseArrayIfShallowEqual(Array.from(caches.animals.values()), base?.animals) ?? [],
    viewport_animals: viewportAnimals,
    animals_complete: parsed.animals_complete,
    buildings: parsed.buildings ?? base?.buildings,
    religions: parsed.religions ?? base?.religions,
    books: parsed.books ?? base?.books,
    headlines: parsed.headlines ?? base?.headlines,
    battles: parsed.battles ?? base?.battles,
    treaties: parsed.treaties ?? base?.treaties,
    trades: parsed.trades ?? base?.trades,
    trade_routes: parsed.trade_routes ?? base?.trade_routes,
    caravans: parsed.caravans ?? base?.caravans,
    land_goods: parsed.land_goods ?? base?.land_goods,
    trade_income: parsed.trade_income ?? base?.trade_income,
    trade_barter: parsed.trade_barter ?? base?.trade_barter,
    specialties: parsed.specialties ?? base?.specialties,
    governments: parsed.governments ?? base?.governments,
    artworks: parsed.artworks ?? base?.artworks,
    farms: parsed.farms ?? base?.farms,
    plantings: parsed.plantings ?? base?.plantings,
    prayers: parsed.prayers ?? base?.prayers,
    hard_winter: parsed.hard_winter ?? base?.hard_winter,
    hard_winter_ahead: parsed.hard_winter_ahead ?? base?.hard_winter_ahead,
    faith: parsed.faith ?? base?.faith,
    omens: parsed.omens ?? base?.omens,
    gifts: parsed.gifts ?? base?.gifts,
    tribes_in_peril: parsed.tribes_in_peril ?? base?.tribes_in_peril,
    tribe_losses: parsed.tribe_losses ?? base?.tribe_losses,
    wards: parsed.wards ?? base?.wards,
    fallout: parsed.fallout ?? base?.fallout,
    smog: parsed.smog ?? base?.smog,
    foul_water: parsed.foul_water ?? base?.foul_water,
    warming: parsed.warming ?? base?.warming,
    volcanoes: parsed.volcanoes ?? base?.volcanoes,
    settlements: parsed.settlements ?? base?.settlements,
    towns: parsed.towns ?? base?.towns,
    ruins: parsed.ruins ?? base?.ruins,
    migrations: parsed.migrations ?? base?.migrations,
    nations: parsed.nations ?? base?.nations,
    net_edges: parsed.net_edges ?? base?.net_edges,
    vehicles: parsed.vehicles ?? base?.vehicles,
    carcasses: parsed.carcasses ?? base?.carcasses,
    festivals: parsed.festivals ?? base?.festivals,
    lineage_eras: (parsed.lineage_eras as Record<string, string> | undefined) ?? base?.lineage_eras,
    lineage_branches: parsed.lineage_branches ?? base?.lineage_branches,
    lineage_strategies: parsed.lineage_strategies ?? base?.lineage_strategies,
    tribe_work: parsed.tribe_work ?? base?.tribe_work,
    lineage_strategy_history: parsed.lineage_strategy_history ?? base?.lineage_strategy_history,
    lineage_era_progress: parsed.lineage_era_progress ?? base?.lineage_era_progress,
    lineage_currencies: parsed.lineage_currencies ?? base?.lineage_currencies,
    active_outbreaks: parsed.active_outbreaks ?? base?.active_outbreaks,
    cosmos: parsed.cosmos ?? base?.cosmos,
  }

  return { next, grid }
}
