import type { OmenInfo } from '../../shared/types'
import type { MessageKey } from '../../i18n'

/** Each disaster's sign: its icon, the power that turns it aside, and what the list says to do. */
export const OMEN_KINDS: Record<OmenInfo['kind'], { icon: string; tool: string; text: MessageKey }> = {
  drought: { icon: '🏜️', tool: 'rain', text: 'panels.omen.drought' },
  sickness: { icon: '🦠', tool: 'ward', text: 'panels.omen.sickness' },
  earthquake: { icon: '⚠️', tool: 'ward', text: 'panels.omen.earthquake' },
  meteor: { icon: '☄️', tool: 'ward', text: 'panels.omen.meteor' },
}

/** How much of the warning is left: 1 when the sign appears, 0 as the disaster strikes. */
export function omenTimeLeft(omen: OmenInfo, tick: number): number {
  return Math.max(0, Math.min(1, (omen.at - tick) / Math.max(1, omen.at - omen.since)))
}

/** The omens this client can word, the soonest first. */
export function knownOmens(omens: OmenInfo[] | undefined): OmenInfo[] {
  return (omens ?? []).filter((o) => Object.hasOwn(OMEN_KINDS, o.kind)).sort((a, b) => a.at - b.at)
}
