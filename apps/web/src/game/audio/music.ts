import type { WorldState } from '../../shared/types'
import { eraLife } from '../model/era-life'
import { eraTier } from '../model/era-tier'
import type { Mixer } from './mixer'

type Mood = Pick<WorldState, 'current_era' | 'weather' | 'is_day' | 'season'>
// Open fifths beneath a pentatonic melody. All four progressions share pitch
// classes so the previous bar can ring out across a change of scene.
const phrases = [
  [0, 4, 7, 12, 9, 7, 4, 2],
  [7, 9, 12, 16, 14, 9, 7, 4],
  [4, 2, 0, 7, 9, 4, 2, 0],
  [9, 12, 14, 7, 4, 2, 4, 7],
]
const pitch = (semitones: number) => 146.8324 * 2 ** (semitones / 12)

export function score(world: Mood, bar: number, era = world.current_era) {
  const storm = world.weather?.kind === 'storm'
  const quiet = !world.is_day || world.season === 'scarcity'
  const progression = storm
    ? [9, 9, 4, 7]
    : quiet
      ? [9, 4, 7, 0]
      : world.season === 'decline'
        ? [7, 4, 9, 0]
        : [0, 7, 9, 4]
  const tier = eraTier(era)
  const { motif, pace } = eraLife(era)
  return {
    bass: progression[bar % 4],
    beat: pace * (storm ? 0.74 : quiet ? 1.12 : world.season === 'recovery' ? 0.84 : 0.94),
    phrase: [...motif, ...phrases[(Math.floor(bar / 2) + tier) % phrases.length].slice(4)],
    quiet,
    storm,
    tier,
  }
}

export class Music {
  private bar = 0
  private next = 0
  update(m: Mixer, world: Mood, era?: string) {
    const now = m.ctx.currentTime
    // Queue a single bar against the audio clock. After a stall, skip the gap
    // rather than firing a backlog of notes at the player.
    if (this.next > now + 0.4) return
    const start = Math.max(now + 0.035, this.next)
    const { bass, beat, phrase, quiet, storm, tier } = score(world, this.bar, era)
    const play = (offset: number, n: number, gain: number, length: number, pan: number) => {
      const hz = pitch(n)
      m.tone('music', hz, gain, length * beat, start - now + offset * beat, hz, pan)
    }
    play(0, bass - 12, 0.16, 5.6, -0.12)
    play(0.06, bass - 5, 0.085, 4.6, 0.18)
    if (storm) {
      play(2, bass - 12, 0.11, 2, -0.1)
    } else if (this.bar % 8 !== 7) {
      for (let i = 0; i < 4; i++) {
        if ((quiet && i % 2 === 1) || (!quiet && i === 3 && this.bar % 2 === 0)) continue
        const note = phrase[(this.bar % 2) * 4 + i] + 12
        const pan = i % 2 ? 0.22 : -0.22
        play(i, note, quiet ? 0.055 : 0.09, 2.5, pan)
        if (tier >= 3) play(i + 0.015, note + 12, 0.018, 0.9, pan)
        if (tier >= 6 && !quiet && i % 2 === 0) play(i + 0.5, note - 12, 0.042, 1, -pan)
      }
    }
    this.next = start + beat * 4
    this.bar++
  }
}
