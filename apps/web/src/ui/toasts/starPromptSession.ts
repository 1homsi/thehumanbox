import type { StarPromptTrigger } from './StarToast'

export const STAR_PROMPT_SESSION_KEY = 'thb-star-prompt-session-trigger'

const TRIGGERS: readonly StarPromptTrigger[] = [
  'first_settlement',
  'first_word',
  'first_war',
  'first_coup',
  'timer',
  'panel_closed',
]

let remembered: StarPromptTrigger | null = null

function isTrigger(value: unknown): value is StarPromptTrigger {
  return TRIGGERS.some((trigger) => trigger === value)
}

function stored(): StarPromptTrigger | null {
  try {
    const value = window.sessionStorage.getItem(STAR_PROMPT_SESSION_KEY)
    return isTrigger(value) ? value : null
  } catch {
    return null
  }
}

export function rememberStarPromptTrigger(trigger: StarPromptTrigger): void {
  remembered = trigger
  try {
    window.sessionStorage.setItem(STAR_PROMPT_SESSION_KEY, trigger)
  } catch {
    return
  }
}

export function afterPromptProps(): { after_prompt_trigger?: StarPromptTrigger } {
  const trigger = remembered ?? stored()
  return trigger ? { after_prompt_trigger: trigger } : {}
}

export function forgetStarPromptTrigger(): void {
  remembered = null
  try {
    window.sessionStorage.removeItem(STAR_PROMPT_SESSION_KEY)
  } catch {
    return
  }
}
