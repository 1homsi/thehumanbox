import { expect, it, vi } from 'vitest'
import type { SandboxCommand } from '../../simulation/sandbox'
import type { WorldState } from '../../shared/types'
import type { Mixer } from './mixer'
import { MapEffects } from './map-effects'
import { fxForCommand } from '../render/action-fx/fx-kinds'

// The discriminant check makes new sandbox tools part of the audio audit.
const commands = [
  'spawn',
  'smite',
  'heal',
  'paint',
  'ignite',
  'weather',
  'gale',
  'tornado',
  'tsunami',
  'locusts',
  'long_life',
  'courage',
  'wildfire',
  'sunshine',
  'drought',
  'outbreak',
  'sinkhole',
  'black_hole',
  'acid_rain',
  'restore',
  'spawn_animal',
  'poison',
  'meteor',
  'bless',
  'inspire',
  'earthquake',
  'war',
  'peace',
  'harvest',
  'cure',
  'arm',
  'bounty',
  'douse',
  'banish',
  'revive',
  'rename_tribe',
  'teach',
  'choose_gift',
  'ward',
  'blight',
  'frenzy',
  'flood',
  'blizzard',
  'freeze',
  'thunder',
  'paint_biome',
  'plant',
  'volcano',
  'meteor_shower',
  'love',
  'marry',
  'merge_tribes',
  'split_tribe',
  'rename_person',
  'follow',
  'tame',
  'family',
  'teleport',
  'make_leader',
  'heal_one',
  'mutate',
  'curse',
  'teach_nearby',
  'set_difficulty',
  'gift',
  'time_of_day',
  'hail',
  'nuke',
  'eclipse',
  'rain_patch',
  'cure_tribe',
  'guardian',
  'aurora',
  'heat_wave',
  'bless_river',
  'bless_forest',
  'talent',
  'shape_land',
  'bless_soil',
  'spring',
  'bountiful_hunt',
  'era_tribe',
  'tribe_gift',
  'migrate_tribe',
  'trade_gift',
  'clear_region',
  'comet',
  'demolish',
  'repair',
  'road',
  'place_building',
  'place_boat',
  'composite',
  'set_world_mods',
  'guide',
] as const satisfies readonly SandboxCommand['cmd'][]
const complete: Exclude<SandboxCommand['cmd'], (typeof commands)[number]> extends never ? true : false = true
it('gives every sandbox command its own audible signature', () => {
  expect(complete).toBe(true)
  const signatures = new Map<string, string>()
  const duplicates = []
  for (const cmd of commands) {
    const calls: unknown[] = []
    const mixer = {
      ctx: { currentTime: 1 },
      ...Object.fromEntries(
        ['tone', 'burst', 'sweep'].map((k) => [k, (...args: unknown[]) => calls.push([k, ...args])]),
      ),
    } as unknown as Mixer
    const command = {
      cmd,
      phase: 'dawn',
      x: 0,
      y: 0,
      bx: 0,
      by: 0,
      kind: cmd === 'weather' ? 'rain' : cmd === 'spawn_animal' ? 'wolf' : cmd === 'plant' ? 'crop' : 'road',
      tile: 'grass',
      active: true,
      steps: [
        { cmd: 'heal', x: 0, y: 0 },
        { cmd: 'plant', x: 0, y: 0 },
      ],
    } as unknown as SandboxCommand
    const random = vi.spyOn(Math, 'random').mockReturnValue(0.5)
    try {
      new MapEffects().play(mixer, { command, fx: fxForCommand(command) }, { grid: {} } as WorldState, {
        x: 4,
        y: 4,
        zoom: 1,
      })
    } finally {
      random.mockRestore()
    }
    expect(calls.length, cmd).toBeGreaterThan(0)
    const signature = JSON.stringify(calls)
    if (signatures.has(signature)) duplicates.push([cmd, signatures.get(signature)])
    signatures.set(signature, cmd)
  }
  expect(duplicates).toEqual([])
})
