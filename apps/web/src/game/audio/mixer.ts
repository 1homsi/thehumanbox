import type { Channel, Levels } from './settings'

export class Mixer {
  readonly ctx: AudioContext
  private master: GainNode
  private buses: Record<Channel, GainNode>
  private noise?: AudioBuffer
  private beds = new Map<string, { gain: GainNode; stereo?: StereoPannerNode }>()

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

  private route(output: GainNode, channel: Channel, pan: number) {
    if (!this.ctx.createStereoPanner) {
      output.connect(this.buses[channel])
      return
    }
    const stereo = this.ctx.createStereoPanner()
    stereo.pan.value = pan
    output.connect(stereo).connect(this.buses[channel])
    return stereo
  }

  burst(channel: Channel, hz: number, volume: number, duration: number, delay = 0, pan = 0) {
    const t = this.ctx.currentTime + delay
    const source = this.noiseSource()
    const filter = this.ctx.createBiquadFilter()
    filter.type = 'bandpass'
    filter.frequency.value = hz
    const env = this.ctx.createGain()
    env.gain.setValueAtTime(0, t)
    env.gain.linearRampToValueAtTime(volume, t + Math.min(0.04, duration / 5))
    env.gain.exponentialRampToValueAtTime(0.0001, t + duration)
    source.connect(filter).connect(env)
    this.route(env, channel, pan)
    source.start(t, Math.random())
    source.stop(t + duration)
  }

  /** Moving band of noise. The attack can last nearly the full sweep for an incoming object. */
  sweep(
    from: number,
    to: number,
    volume: number,
    seconds: number,
    attack: number,
    delay: number,
    pan: number,
    endPan = pan,
  ) {
    const t = this.ctx.currentTime + delay
    const source = this.noiseSource()
    source.loop = true
    const filter = this.ctx.createBiquadFilter()
    filter.type = 'bandpass'
    filter.Q.value = 1.3
    filter.frequency.setValueAtTime(from, t)
    filter.frequency.exponentialRampToValueAtTime(to, t + seconds)
    const env = this.ctx.createGain()
    env.gain.setValueAtTime(0, t)
    env.gain.linearRampToValueAtTime(volume, t + attack)
    env.gain.exponentialRampToValueAtTime(0.0001, t + seconds)
    source.connect(filter).connect(env)
    const stereo = this.route(env, 'effects', pan)
    stereo?.pan.setValueAtTime(pan, t)
    stereo?.pan.linearRampToValueAtTime(endPan, t + seconds)
    source.start(t, Math.random() * 3)
    source.stop(t + seconds)
  }

  bed(id: string, hz: number, volume: number, pan = 0) {
    let bed = this.beds.get(id)
    if (!bed) {
      if (volume <= 0) return
      const source = this.noiseSource()
      source.loop = true
      const filter = this.ctx.createBiquadFilter()
      filter.type = 'bandpass'
      filter.frequency.value = hz
      filter.Q.value = 0.8
      const gain = this.ctx.createGain()
      gain.gain.value = 0
      source.connect(filter).connect(gain)
      bed = { gain, stereo: this.route(gain, 'ambience', pan) }
      source.start(0, Math.random() * 3)
      this.beds.set(id, bed)
    }
    bed.stereo?.pan.setTargetAtTime(pan, this.ctx.currentTime, 0.18)
    bed.gain.gain.setTargetAtTime(volume, this.ctx.currentTime, 0.55)
  }

  constructor(ctx: AudioContext) {
    this.ctx = ctx
    this.master = ctx.createGain()
    this.master.gain.value = 0
    // Catch coincident impacts without compressing the quiet walking mix.
    const limiter = ctx.createDynamicsCompressor()
    limiter.threshold.value = -8
    limiter.knee.value = 4
    limiter.ratio.value = 16
    limiter.attack.value = 0.002
    limiter.release.value = 0.2
    this.master.connect(limiter).connect(ctx.destination)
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

  tone(channel: Channel, hz: number, volume: number, duration: number, delay = 0, endHz = hz, pan = 0) {
    const t = this.ctx.currentTime + delay
    const source = this.ctx.createOscillator()
    source.frequency.setValueAtTime(hz, t)
    source.frequency.exponentialRampToValueAtTime(endHz, t + duration)
    const env = this.ctx.createGain()
    env.gain.setValueAtTime(0, t)
    env.gain.linearRampToValueAtTime(volume, t + Math.min(0.012, duration / 4))
    env.gain.exponentialRampToValueAtTime(0.0001, t + duration)
    source.connect(env)
    this.route(env, channel, pan)
    source.start(t)
    source.stop(t + duration)
  }
}
