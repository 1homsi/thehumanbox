import type { Channel, Levels } from './settings'

export class Mixer {
  readonly ctx: AudioContext
  private master: GainNode
  private buses: Record<Channel, GainNode>
  private noise?: AudioBuffer
  private beds = new Map<string, GainNode>()

  // Share a single noise buffer across the continuously filtered layers.
  private noiseSource() {
    if (!this.noise) {
      this.noise = this.ctx.createBuffer(1, this.ctx.sampleRate * 4, this.ctx.sampleRate)
      const data = this.noise.getChannelData(0)
      for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1
    }
    const source = this.ctx.createBufferSource()
    source.buffer = this.noise
    return source
  }

  burst(channel: Channel, hz: number, volume: number, duration: number, delay = 0) {
    const t = this.ctx.currentTime + delay
    const source = this.noiseSource()
    const filter = this.ctx.createBiquadFilter()
    filter.type = 'bandpass'
    filter.frequency.value = hz
    const env = this.ctx.createGain()
    env.gain.setValueAtTime(0, t)
    env.gain.linearRampToValueAtTime(volume, t + Math.min(0.04, duration / 5))
    env.gain.exponentialRampToValueAtTime(0.0001, t + duration)
    source.connect(filter).connect(env).connect(this.buses[channel])
    source.start(t, Math.random())
    source.stop(t + duration)
  }

  bed(id: string, hz: number, volume: number) {
    let gain = this.beds.get(id)
    if (!gain) {
      if (volume <= 0) return
      const source = this.noiseSource()
      source.loop = true
      const filter = this.ctx.createBiquadFilter()
      filter.type = 'bandpass'
      filter.frequency.value = hz
      filter.Q.value = 0.8
      gain = this.ctx.createGain()
      gain.gain.value = 0
      source.connect(filter).connect(gain).connect(this.buses.ambience)
      source.start(0, Math.random() * 3)
      this.beds.set(id, gain)
    }
    gain.gain.setTargetAtTime(volume, this.ctx.currentTime, 0.55)
  }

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
