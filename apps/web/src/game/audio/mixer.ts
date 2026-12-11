import type { Channel, Levels } from './settings'

export class Mixer {
  readonly ctx: AudioContext
  private master: GainNode
  private buses: Record<Channel, GainNode>
  constructor(ctx: AudioContext) {
    this.ctx = ctx
    this.master = ctx.createGain()
    this.master.gain.value = 0
    this.master.connect(ctx.destination)
    const bus = () => {
      const node = ctx.createGain()
      node.connect(this.master)
      return node
    }
    this.buses = { ambience: bus(), effects: bus(), music: bus() }
  }

  apply(levels: Levels) {
    const now = this.ctx.currentTime
    this.master.gain.setTargetAtTime(levels.enabled ? levels.master / 100 : 0, now, 0.02)
    for (const ch of ['ambience', 'effects', 'music'] as const)
      this.buses[ch].gain.setTargetAtTime(levels[ch] / 100, now, 0.02)
  }

  tone(channel: Channel, hz: number, volume: number, duration: number, delay = 0, endHz = hz) {
    const t = this.ctx.currentTime + delay
    const source = this.ctx.createOscillator()
    source.frequency.setValueAtTime(hz, t)
    source.frequency.exponentialRampToValueAtTime(endHz, t + duration)
    const env = this.ctx.createGain()
    env.gain.setValueAtTime(0, t)
    env.gain.linearRampToValueAtTime(volume, t + Math.min(0.012, duration / 4))
    env.gain.exponentialRampToValueAtTime(0.0001, t + duration)
    source.connect(env).connect(this.buses[channel])
    source.start(t)
    source.stop(t + duration)
  }
}
