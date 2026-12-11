// @vitest-environment happy-dom
import { expect, it, vi, afterEach } from 'vitest'
import { recentTools, rememberTool } from './recent-tools'
afterEach(() => {
  vi.unstubAllGlobals()
})
it('keeps the latest five distinct picks', () => {
  let stored = '[]'
  vi.stubGlobal('localStorage', {
    getItem: () => stored,
    setItem: (_key: string, v: string) => {
      stored = v
    },
  })
  for (const id of 'abcdefc') rememberTool(id)
  expect(recentTools()).toEqual(['c', 'f', 'e', 'd', 'b'])
})
