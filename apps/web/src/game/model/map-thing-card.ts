import type {
  AnimalState,
  Building,
  CaravanInfo,
  FarmInfo,
  OrganismState,
  VehicleInfo,
  WorldState,
} from '../../shared/types'
import { formatNumber, t, type MessageKey } from '../../i18n'
import { animalKindWord, buildingKindWord, cropWord, goodWord, vehicleKindWord } from '../../ui/sim-words'
import { PLANT_KIND } from '../render/plantings'
import { getBuildingState, type BuildingState } from './building-state'
import { farmStage, type FarmStage } from './farms'
import { animalsInView, type MapThing, type TreeKind } from './map-things'
import { terrainAt, type GroundKey, type GroundNote, groundIsNotable } from './map-terrain'

/** A thing's card: its name, then a few plain lines about it. */
export interface ThingCard {
  title: string
  lines: string[]
}

/** Names shown on a card before the rest are counted. */
const NAMES_SHOWN = 3

/** The card for a thing on the map, read from the world as it is now; null when the thing is gone. */
export function mapThingCard(world: WorldState, thing: MapThing): ThingCard | null {
  switch (thing.kind) {
    case 'animal': {
      const animal = animalsInView(world).find((item) => item.id === thing.id)
      return animal ? animalCard(animal) : null
    }
    case 'building': {
      const building = world.buildings?.find((item) => item.id === thing.id)
      return building ? buildingCard(world, building) : null
    }
    case 'vehicle': {
      const vehicle = world.vehicles?.find((item) => item.id === thing.id)
      return vehicle ? vehicleCard(world, vehicle) : null
    }
    case 'caravan': {
      const caravan = world.caravans?.find((item) => item.id === thing.id)
      return caravan ? caravanCard(world, caravan) : null
    }
    case 'farm': {
      const farm = world.farms?.find((item) => item.id === thing.id)
      return farm ? farmCard(world, farm) : null
    }
    case 'planting':
      return plantingCard(world, thing.x, thing.y)
    case 'tree':
      return { title: capitalise(t(TREE_WORDS[thing.tree])), lines: [] }
    case 'ground': {
      const facts = terrainAt(world, thing.x + 0.5, thing.y + 0.5)
      return facts
        ? {
            title: capitalise(t(GROUND_WORDS[facts.ground])),
            lines: facts.notes.map((note) => t(NOTE_WORDS[note])),
          }
        : null
    }
  }
}

/**
 * The ground under a world point in one line for a tribe's card, for example "shallow water · on fire".
 * Null off the grid, and for plain ground the picture already shows (see groundIsNotable).
 */
export function groundLine(world: WorldState, worldX: number, worldY: number): string | null {
  const facts = terrainAt(world, worldX, worldY)
  if (!facts || !groundIsNotable(facts)) return null
  return [t(GROUND_WORDS[facts.ground]), ...facts.notes.map((note) => t(NOTE_WORDS[note]))].join(' · ')
}

const GROUND_WORDS: Record<GroundKey, MessageKey> = {
  grass: 'model.terrain.ground.grass',
  shallowWater: 'model.terrain.ground.shallowWater',
  deepWater: 'model.terrain.ground.deepWater',
  floodwater: 'model.terrain.ground.floodwater',
  sand: 'model.terrain.ground.sand',
  snow: 'model.terrain.ground.snow',
  ice: 'model.terrain.ground.ice',
  rock: 'model.terrain.ground.rock',
  ash: 'model.terrain.ground.ash',
  scorched: 'model.terrain.ground.scorched',
  lava: 'model.terrain.ground.lava',
  mineral: 'model.terrain.ground.mineral',
  foodGround: 'model.terrain.ground.foodGround',
  fire: 'model.terrain.ground.fire',
  campfire: 'model.terrain.ground.campfire',
}

const NOTE_WORDS: Record<GroundNote, MessageKey> = {
  track: 'model.terrain.note.track',
  rail: 'model.terrain.note.rail',
  canal: 'model.terrain.note.canal',
  bridge: 'model.terrain.note.bridge',
  fertile: 'model.terrain.note.fertile',
  onFire: 'model.terrain.note.onFire',
}

function animalCard(animal: AnimalState): ThingCard {
  const lines: string[] = []
  if (animal.name) lines.push(t('model.thing.animal.named', { name: animal.name }))
  lines.push(t(animal.tame ? 'model.thing.animal.tame' : 'model.thing.animal.wild'))
  if (animal.young) lines.push(t('model.thing.animal.young'))
  if (animal.sleeping) lines.push(t('model.thing.animal.asleep'))
  else if (animal.hunting) lines.push(t('model.thing.animal.hunting'))
  else if (animal.hungry) lines.push(t('model.thing.animal.hungry'))
  return { title: capitalise(animalKindWord(animal.kind)), lines }
}

/** The name a player sees for a person: the one they gave, when they gave one. */
function personName(person: { name: string; custom_name?: string | null }): string {
  return person.custom_name?.trim() || person.name
}

function buildingCard(world: WorldState, building: Building): ThingCard {
  const state = getBuildingState(building)
  const lines: string[] = []
  const owner = building.owner_lineage ?? building.lineage_id
  const tribe = owner ? world.lineage_names?.[owner] : undefined
  if (tribe) lines.push(t('model.thing.building.tribe', { tribe }))
  lines.push(buildingStateLine(state))
  if (building.supper_closed) lines.push(t('model.thing.building.supperClosed'))
  // A finished home lists the people whose home it is. Anything still going up lists its builders, the only
  // people the simulation keeps in `occupants`.
  const lived = building.function === 'housing' && state.isComplete && !state.isRuined
  const people = lived ? residentsOf(world, building) : buildersOf(world, building)
  if (lived && people.length > 0 && people.every((person) => person.wealth != null)) {
    const total = people.reduce((sum, person) => sum + (person.wealth ?? 0), 0)
    lines.push(t('model.territory.houseSavings') + ' ' + formatNumber(total))
  }
  if (people.length > 0) {
    const names = people.slice(0, NAMES_SHOWN).map(personName).join(', ')
    lines.push(t(lived ? 'model.thing.building.lives' : 'model.thing.building.works', { names }))
    const more = people.length - NAMES_SHOWN
    if (more > 0) lines.push(t('model.thing.building.more', { count: more }))
  }
  return { title: capitalise(buildingKindWord(building.kind)), lines }
}

function buildingStateLine(state: BuildingState): string {
  // A ruin is a ruin even before it was finished: it is not being built.
  if (state.isRuined)
    return t(state.isRepairing ? 'model.thing.building.rebuilding' : 'model.thing.building.ruined')
  if (!state.isComplete)
    return t('model.thing.building.construction', {
      percent: Math.min(99, Math.round(state.constructionProgress * 100)),
    })
  if (state.isRepairing) return t('model.thing.building.repairing')
  if (state.isDamaged)
    return t('model.thing.building.damaged', { percent: Math.round(state.integrity * 100) })
  return t('model.thing.building.intact')
}

/** The living people whose home stands on the building's ground. */
function residentsOf(world: WorldState, building: Building): OrganismState[] {
  const width = building.fw ?? 2
  const height = building.fh ?? 2
  return world.organisms.filter((person) => {
    const dx = Math.floor(person.home_x) - building.x
    const dy = Math.floor(person.home_y) - building.y
    return person.alive && dx >= 0 && dx < width && dy >= 0 && dy < height
  })
}

/** The living people at work on a building that is still going up. */
function buildersOf(world: WorldState, building: Building): OrganismState[] {
  if (!building.occupants?.length) return []
  const ids = new Set(building.occupants)
  return world.organisms.filter((person) => person.alive && ids.has(person.id))
}

function vehicleCard(world: WorldState, vehicle: VehicleInfo): ThingCard {
  const lines: string[] = []
  const aboard = [vehicle.rider_id, ...(vehicle.passenger_ids ?? [])]
    .filter((id): id is string => !!id)
    .map((id) => {
      const person = world.organisms.find((org) => org.id === id && org.alive)
      return person ? personName(person) : undefined
    })
    .filter((name): name is string => !!name)
  if (aboard.length > 0)
    lines.push(t('model.thing.vehicle.aboard', { names: aboard.slice(0, NAMES_SHOWN).join(', ') }))
  if (vehicle.building) lines.push(t('model.thing.vehicle.building'))
  else if (vehicle.sailing) lines.push(t('model.thing.vehicle.sailing'))
  else if (vehicle.harbour) lines.push(t('model.thing.vehicle.moored'))
  if (vehicle.cargo && vehicle.cargo > 0)
    lines.push(t('model.thing.vehicle.cargo', { count: formatNumber(vehicle.cargo) }))
  return { title: capitalise(vehicleKindWord(vehicle.kind)), lines }
}

const CARAVAN_KINDS: Record<'relief' | 'tribute' | 'supply', MessageKey> = {
  relief: 'model.thing.caravan.kind.relief',
  tribute: 'model.thing.caravan.kind.tribute',
  supply: 'model.thing.caravan.kind.supply',
}

function caravanCard(world: WorldState, caravan: CaravanInfo): ThingCard {
  const name = (lineage: string) => world.lineage_names?.[lineage] ?? lineage
  const kind = caravan.kind && caravan.kind !== 'trade' ? CARAVAN_KINDS[caravan.kind] : undefined
  const lines = [
    t('model.thing.caravan.load', { amount: caravan.amount, cargo: goodWord(caravan.cargo) }),
    t('model.thing.caravan.route', {
      from: name(caravan.sender_lineage),
      to: name(caravan.receiver_lineage),
    }),
  ]
  if (caravan.kind === 'supply') lines.push(t('model.thing.caravan.need'))
  return {
    title: capitalise(t(kind ?? 'model.thing.caravan.title')),
    lines,
  }
}

function farmCard(world: WorldState, farm: FarmInfo): ThingCard {
  const lines: string[] = []
  const tribe = farm.lineage_id ? world.lineage_names?.[farm.lineage_id] : undefined
  if (tribe) lines.push(t('model.thing.farm.tribe', { tribe }))
  lines.push(t(farm.withered ? 'model.thing.stage.withered' : STAGE_WORDS[farmStage(farm, world.tick)]))
  const title = farm.crop ? capitalise(cropWord(farm.crop)) : capitalise(t('model.thing.farm.field'))
  return { title, lines }
}

/** The stage of a farm plot, in words. A plot that is fallow has nothing sown. */
const STAGE_WORDS: Record<FarmStage, MessageKey> = {
  fallow: 'model.thing.stage.fallow',
  seeded: 'model.thing.stage.sown',
  growing: 'model.thing.stage.growing',
  mature: 'model.thing.stage.ready',
  harvested: 'model.thing.stage.fallow',
}

/** A planting the player made: its kind, and whether it is ripe. Stage 4 is ripe; 0 to 3 are growing. */
function plantingCard(world: WorldState, x: number, y: number): ThingCard | null {
  const flat = world.plantings ?? []
  for (let i = 0; i + 3 < flat.length; i += 4) {
    if (flat[i] !== x || flat[i + 1] !== y) continue
    const kind = flat[i + 2] ?? -1
    const stage = flat[i + 3] ?? 0
    const word = PLANTING_WORDS[kind]
    if (!word) return null
    return {
      title: capitalise(t(word)),
      lines: [t(stage >= 4 ? 'model.thing.stage.ready' : 'model.thing.stage.growing')],
    }
  }
  return null
}

const PLANTING_WORDS: Record<number, MessageKey> = {
  [PLANT_KIND.CROP]: 'model.words.plant.crop',
  [PLANT_KIND.ORCHARD]: 'model.words.plant.orchard',
  [PLANT_KIND.SAPLING]: 'model.words.plant.sapling',
  [PLANT_KIND.FLOWER]: 'model.words.plant.flower',
  [PLANT_KIND.BERRY]: 'model.words.plant.berry',
  [PLANT_KIND.MUSHROOM]: 'model.words.plant.mushroom',
  [PLANT_KIND.OAK]: 'model.words.plant.oak',
  [PLANT_KIND.PINE]: 'model.words.plant.pine',
  [PLANT_KIND.PALM]: 'model.words.plant.palm',
}

const TREE_WORDS: Record<TreeKind, MessageKey> = {
  tree: 'model.words.plant.tree',
  conifer: 'model.words.plant.conifer',
  bush: 'model.words.plant.bush',
  dead: 'model.words.plant.deadTree',
  cactus: 'model.words.plant.cactus',
  acacia: 'model.words.plant.acacia',
}

function capitalise(word: string): string {
  return word.charAt(0).toLocaleUpperCase() + word.slice(1)
}
