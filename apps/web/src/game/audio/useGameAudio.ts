import { useEffect } from 'react'
import { Mixer } from './mixer'
import { useAudioSettings } from './settings'

// Audio belongs to the mounted world. Never request an audio device before a gesture.
export function useGameAudio() {
  useEffect(() => {
    let mixer: Mixer | undefined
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
      }
      if (mixer.ctx.state !== 'running') void mixer.ctx.resume().catch(() => {})
    }
    function visibility() {
      if (document.hidden) void mixer?.ctx.suspend().catch(() => {})
      else if (mixer) unlock()
    }
    const unsubscribe = useAudioSettings.subscribe((levels, previous) => {
      if (levels.enabled && !previous.enabled) {
        unlock()
        mixer?.tone('effects', 523.25, 0.14, 0.28)
        mixer?.tone('effects', 784, 0.1, 0.36, 0.09)
      }
      mixer?.apply(levels)
      if (!levels.enabled && mixer) {
        void mixer.ctx.close().catch(() => {})
        mixer = undefined
      }
    })
    window.addEventListener('pointerdown', unlock)
    window.addEventListener('keydown', unlock)
    document.addEventListener('visibilitychange', visibility)
    return () => {
      unsubscribe()
      window.removeEventListener('pointerdown', unlock)
      window.removeEventListener('keydown', unlock)
      document.removeEventListener('visibilitychange', visibility)
      void mixer?.ctx.close().catch(() => {})
    }
  }, [])
}
