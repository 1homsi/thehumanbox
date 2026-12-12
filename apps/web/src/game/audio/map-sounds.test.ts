import { expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { FX_SPECS, fxForCommand, type FxKind } from '../render/action-fx/fx-kinds'
import { MapEffects, playEffect } from './map-effects'
import { NearbyAudio } from './nearby'
import type { Mixer } from './mixer'

function setup(count = 1) {
  const mock = { ctx: { currentTime: 0 }, tone: vi.fn(), burst: vi.fn(), sweep: vi.fn() }
  const mixer = mock as unknown as Mixer
  const camera = { x: 40, y: 40, zoom: 2 }
  const people = Array.from({ length: count }, (_, i) => ({
    id: String(i),
    x: 102,
    y: 105,
    alive: true,
    health: 1,
  }))
  const grid = { origin_x: 100, origin_y: 100, tiles: Array.from({ length: 10 }, () => Array(10).fill(1)) }
  const world = { tick: 2399, grid, organisms: people, buildings: [] } as unknown as WorldState
  const nearby = new NearbyAudio()
  function sample() {
    mock.ctx.currentTime += 0.5
    nearby.update(mixer, world, camera, world.tick - 1)
    world.tick++
  }
  return { mock, mixer, camera, people, grid, world, sample }
}

it('schedules finite sound parameters for every visual effect', () => {
  for (const kind of Object.keys(FX_SPECS) as FxKind[]) {
    const { mock, mixer } = setup()
    playEffect(mixer, kind, 1, 0)
    const calls = [...mock.tone.mock.calls, ...mock.burst.mock.calls, ...mock.sweep.mock.calls]
    expect(calls.length, kind).toBeGreaterThan(0)
    for (const value of calls.flat()) if (value !== 'effects') expect(Number.isFinite(value), kind).toBe(true)
  }
})
it('staggers five impacts and limits repeated gestures even at overview zoom', () => {
  const { mock, mixer, camera, world } = setup()
  const fx = new MapEffects()
  const command = { cmd: 'meteor_shower', x: 150, y: 105 } as const
  camera.zoom = 0.5
  for (let i = 0; i < 10; i++) fx.play(mixer, { command, fx: fxForCommand(command) }, world, camera)
  expect(mock.burst).toHaveBeenCalledTimes(5)
  mock.burst.mock.calls.forEach((call, i) => {
    expect(call[4]).toBeCloseTo(2.2 * (0.6 * 0.22 + i * 0.12))
    expect(call[5]).toBeGreaterThan(0)
  })
})
it('delays the blast until the bomb animation shakes', () => {
  const { mock, mixer } = setup()
  playEffect(mixer, 'nuke', 1, 0)
  expect(mock.burst.mock.calls[0][4]).toBe(FX_SPECS.nuke.shakeDelay! / 1000)
})
it('tracks mutated snapshots and pans splashes relative to the grid origin', () => {
  const { people, grid, sample, mock } = setup()
  sample()
  sample()
  expect(mock.tone).not.toHaveBeenCalled()
  grid.tiles[5][3] = 2
  people[0].x++
  sample()
  expect(mock.tone).toHaveBeenCalledTimes(2)
  expect(mock.burst.mock.calls[0][5]).toBeLessThan(0)
})
it('limits a crowd to one step and one hurt voice per sample', () => {
  const { people, sample, mock } = setup(500)
  sample()
  for (const person of people) {
    person.x++
    person.health -= 0.2
  }
  sample()
  sample()
  expect(mock.tone).toHaveBeenCalledTimes(4)
  expect(mock.burst).toHaveBeenCalledTimes(3)
})
it('does not replay injuries after zooming back in or crossing the map', () => {
  const { people, sample, mock, camera } = setup()
  sample()
  camera.zoom = 0.3
  people[0].health = 0.5
  sample()
  camera.zoom = 2
  sample()
  people[0].x += 50
  people[0].health = 0.2
  sample()
  expect(mock.tone).not.toHaveBeenCalled()
})
it('plays a nearby spaceport once at launch', () => {
  const { world, sample, mock } = setup()
  Object.assign(world, { buildings: [{ id: 0, kind: 'spaceport', x: 102, y: 102 }] })
  sample()
  expect(mock.sweep).not.toHaveBeenCalled()
  sample()
  sample()
  expect(mock.sweep).toHaveBeenCalledTimes(2)
})

it.each([
  'laughing',
  'crying',
  'sleeping at home',
  'arguing',
  'cheering',
  'coughing',
  'fleeing',
  'praying',
  'chopping wood',
  'inventing',
])('reacts to %s', (thought) => {
  const { sample, people, mock } = setup()
  sample()
  Object.assign(people[0], { thought })
  sample()
  expect(mock.tone.mock.calls.length + mock.sweep.mock.calls.length).toBeGreaterThan(0)
})
it('does not replay an old collapse when panning and responds to new damage', () => {
  const { mock, world, sample, camera } = setup(0)
  const b = { id: 1, x: 104, y: 105, kind: 'hut', ruined: false, damage: 0 }
  world.buildings = [b]
  sample()
  camera.x += 500
  b.ruined = true
  sample()
  camera.x -= 500
  sample()
  expect(mock.sweep).not.toHaveBeenCalled()
  b.ruined = false
  sample()
  b.damage = 0.5
  sample()
  expect(mock.burst).toHaveBeenCalledTimes(5)
  b.ruined = true
  sample()
  expect(mock.sweep).toHaveBeenCalledTimes(1)
})
it('plays feeding after hunger clears and stops on sleep', () => {
  const { mock, world, sample } = setup(0)
  const a = { id: 1, x: 104, y: 105, kind: 'rabbit' as const, hungry: true, sleeping: false }
  world.animals = [a]
  sample()
  a.hungry = false
  sample()
  expect(mock.burst).toHaveBeenCalledTimes(2)
  a.sleeping = true
  a.x++
  sample()
  expect(mock.burst).toHaveBeenCalledTimes(2)
})
it.each(['train', 'cart', 'boat'])('tracks a moving %s', (kind) => {
  const { mock, world, sample } = setup(0)
  const v = { id: 1, x: 104, y: 105, kind }
  world.vehicles = [v]
  sample()
  expect(mock.burst).not.toHaveBeenCalled()
  v.x++
  sample()
  expect(mock.burst).toHaveBeenCalled()
})
it.each(['car', 'plane', 'truck'] as const)(
  'limits %s engine audio across repeated render frames',
  (traffic) => {
    const { mock, mixer, world, camera } = setup(0)
    const fx = new MapEffects()
    for (let i = 0; i < 100; i++) fx.play(mixer, { traffic, x: 3, y: 5, direction: 1 }, world, camera)
    expect(mock.tone).toHaveBeenCalledTimes(1)
    expect(mock.sweep.mock.calls[0][6]).toBeLessThan(0)
  },
)
it('plays new diplomatic events only once', () => {
  const { mock, world, sample } = setup(0)
  Object.assign(world, { events: [{ type: 'treaty_signed', tick: world.tick + 1 }] })
  sample()
  expect(mock.tone).not.toHaveBeenCalled()
  sample()
  sample()
  expect(mock.tone).toHaveBeenCalledTimes(4)
})
