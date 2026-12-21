import { create } from 'zustand'

export const defaults = { enabled: true, master: 55, ambience: 65, effects: 60, music: 35 }
export type Levels = typeof defaults
export type Channel = Exclude<keyof Levels, 'enabled' | 'master'>
const { ambience, effects, music } = defaults
export const presets = {
  balanced: { ambience, effects, music },
  natureOnly: { ambience, effects: 0, music: 0 },
  musicOnly: { ambience: 0, effects: 0, music },
}
const key = 'thb.audio.v1'

export function levelsFrom(raw: unknown): Levels {
  const levels = { ...defaults }
  if (!raw || typeof raw !== 'object') return levels
  const data = raw as Record<string, unknown>
  if (typeof data.enabled === 'boolean') levels.enabled = data.enabled
  for (const k of ['master', 'ambience', 'effects', 'music'] as const) {
    const v = data[k]
    if (typeof v === 'number' && Number.isFinite(v)) levels[k] = Math.max(0, Math.min(100, v))
  }
  return levels
}

function load() {
  try {
    return levelsFrom(JSON.parse(localStorage.getItem(key) ?? 'null'))
  } catch {
    return defaults
  }
}

export const useAudioSettings = create<Levels>(() => load())

/** Turn all sound off or back on, keeping the volume levels. Returns whether it is on now. */
export function toggleSound(): boolean {
  const enabled = !useAudioSettings.getState().enabled
  useAudioSettings.setState({ enabled })
  return enabled
}

useAudioSettings.subscribe((levels) => {
  try {
    localStorage.setItem(key, JSON.stringify(levels))
  } catch {
    /* Private browsing can disable storage. */
  }
})
