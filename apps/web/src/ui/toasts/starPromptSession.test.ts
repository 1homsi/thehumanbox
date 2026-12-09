// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  afterPromptProps,
  forgetStarPromptTrigger,
  rememberStarPromptTrigger,
  STAR_PROMPT_SESSION_KEY,
} from './starPromptSession'

beforeEach(() => {
  window.sessionStorage.clear()
  forgetStarPromptTrigger()
})
afterEach(() => vi.restoreAllMocks())

describe('star prompt session trigger', () => {
  it('adds nothing when no prompt was shown this session', () => {
    expect(afterPromptProps()).toEqual({})
  })

  it('tags later clicks with the trigger of the prompt shown this session', () => {
    rememberStarPromptTrigger('first_settlement')
    expect(afterPromptProps()).toEqual({ after_prompt_trigger: 'first_settlement' })
    expect(window.sessionStorage.getItem(STAR_PROMPT_SESSION_KEY)).toBe('first_settlement')
  })

  it('still knows the trigger after a reload in the same tab', () => {
    window.sessionStorage.setItem(STAR_PROMPT_SESSION_KEY, 'first_word')
    expect(afterPromptProps()).toEqual({ after_prompt_trigger: 'first_word' })
  })

  it('ignores a stored value that is not a prompt trigger', () => {
    window.sessionStorage.setItem(STAR_PROMPT_SESSION_KEY, 'toString')
    expect(afterPromptProps()).toEqual({})
  })

  it('keeps the trigger for the page when session storage is unavailable', () => {
    vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
      throw new Error('denied')
    })
    vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
      throw new Error('denied')
    })
    expect(afterPromptProps()).toEqual({})
    expect(() => rememberStarPromptTrigger('timer')).not.toThrow()
    expect(afterPromptProps()).toEqual({ after_prompt_trigger: 'timer' })
  })
})
