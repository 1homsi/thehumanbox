import type { Camera } from './position'
import { onMapCue } from './map-events'
import { MapEffects } from './map-effects'
import { Soundscape } from './soundscape'
import type { WorldState } from '../../shared/types'
import type { RefObject } from 'react'
import { useEffect } from 'react'
import { Mixer } from './mixer'
import { useAudioSettings } from './settings'

// Audio belongs to the mounted world. Never request an audio device before a gesture.
export function useGameAudio(world: RefObject<WorldState>, camera: RefObject<Camera>) {
  useEffect(() => {
    let mixer: Mixer | undefined
    let doorEnds = 0
    let timer: number | undefined
    let fx = new MapEffects()
    const stopEvents = onMapCue((cue) => {
      const levels = useAudioSettings.getState()
      if (
        document.hidden ||
        !levels.enabled ||
        !levels.master ||
        !levels.effects ||
        mixer?.ctx.state !== 'running'
      )
        return
      fx.play(mixer, cue, world.current, camera.current)
      if ('click' in cue && cue.click === 'enter-home') doorEnds = performance.now() + 470
    })
    function unlock() {
      const levels = useAudioSettings.getState()
      if (!levels.enabled || document.hidden || !window.AudioContext) return
      if (!mixer) {
        try {
          mixer = new Mixer(new AudioContext())
        } catch {
          return
        }
        mixer.apply(levels)
        fx = new MapEffects()
        const scene = new Soundscape(mixer)
        timer = window.setInterval(() => {
          if (!document.hidden && mixer?.ctx.state === 'running') scene.update(world.current, camera.current)
        }, 250)
      }
      if (mixer.ctx.state !== 'running') void mixer.ctx.resume().catch(() => {})
    }
    function visibility() {
      if (document.hidden) void mixer?.ctx.suspend().catch(() => {})
      else if (mixer || navigator.userActivation?.hasBeenActive) unlock()
    }
    const unsubscribe = useAudioSettings.subscribe((levels, previous) => {
      if (levels.enabled && !previous.enabled) {
        unlock()
        mixer?.tone('effects', 523.25, 0.14, 0.28)
        mixer?.tone('effects', 784, 0.1, 0.36, 0.09)
      }
      mixer?.apply(levels)
      if (!levels.enabled && mixer) {
        window.clearInterval(timer)
        void mixer.ctx.close().catch(() => {})
        mixer = undefined
      }
    })
    // Returning from an interior remounts the map after the Back gesture.
    if (navigator.userActivation?.hasBeenActive) unlock()
    window.addEventListener('pointerdown', unlock)
    window.addEventListener('keydown', unlock)
    document.addEventListener('visibilitychange', visibility)
    return () => {
      window.clearInterval(timer)
      stopEvents()
      unsubscribe()
      window.removeEventListener('pointerdown', unlock)
      window.removeEventListener('keydown', unlock)
      document.removeEventListener('visibilitychange', visibility)
      // Entering an interior immediately unmounts the map. Let its latch finish.
      const ctx = mixer?.ctx
      if (ctx) {
        const remaining = doorEnds - performance.now()
        const close = () => void ctx.close().catch(() => {})
        if (remaining > 0 && doorEnds > 0) window.setTimeout(close, remaining)
        else close()
      }
    }
  }, [world, camera])
}
