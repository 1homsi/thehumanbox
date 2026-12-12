import type { SandboxCommand } from '../../simulation/sandbox'
import type { PlannedFx } from '../render/action-fx/fx-kinds'

export type MapCue =
  | { command: SandboxCommand; fx: PlannedFx | null }
  | { traffic: 'plane' | 'car' | 'cart' | 'truck'; x: number; y: number; direction: number }
  | { gesture: 'pan' | 'zoom-in' | 'zoom-out' | 'hover' | 'target' }
  | { click: 'select' | 'clear' | 'territory' | 'prayer' | 'enter-home' }
type Listener = (cue: MapCue) => void
const listeners = new Set<Listener>()

export function onMapCue(fn: Listener) {
  listeners.add(fn)
  return () => listeners.delete(fn)
}

// Audio is optional. A failing device must never prevent the command from reaching the simulation.
export function emitMapCue(cue: MapCue) {
  for (const listener of listeners) {
    try {
      listener(cue)
    } catch {
      listeners.delete(listener)
    }
  }
}
