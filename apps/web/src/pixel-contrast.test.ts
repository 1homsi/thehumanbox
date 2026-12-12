import { readFileSync } from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'

const read = (file: string) => readFileSync(path.join(__dirname, file), 'utf8')

const tokens = new Map(
  [
    ...(read('index.css') + read('styles/text-colors.css')).matchAll(/(--px-[\w-]+):\s*(#[0-9a-f]{6});/gi),
  ].map((m) => [m[1]!, m[2]!]),
)
const theme = read('pixel-theme.css')
const rules = [...theme.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map((m) => ({
  selector: m[1]!.trim().split('\n').pop()!,
  body: m[2]!,
}))

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!
}

function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x)
  return (hi! + 0.05) / (lo! + 0.05)
}

function token(body: string, property: 'color' | 'background'): string | undefined {
  const m = body.match(new RegExp(`(?:^|[;\\s])${property}:\\s*var\\((--px-[\\w-]+)\\)`))
  return m ? tokens.get(m[1]!) : undefined
}

function textOf(selector: string): string {
  const rule = rules.find((r) => r.selector === selector)
  expect(rule, selector).toBeDefined()
  const color = token(rule!.body, 'color')
  expect(color, selector).toBeDefined()
  return color!
}

describe('pixel theme text contrast', () => {
  it('keeps every chip that sets both a raised background and token text readable', () => {
    const raised = rules.filter(
      (r) => /background:\s*var\(--px-raised\)/.test(r.body) && token(r.body, 'color'),
    )
    expect(raised.length).toBeGreaterThan(0)
    for (const rule of raised) {
      expect(
        contrast(token(rule.body, 'color')!, tokens.get('--px-raised')!),
        rule.selector,
      ).toBeGreaterThanOrEqual(4.5)
    }
  })

  it('keeps the shortcut and save status on the ⋯ menu buttons readable, hovered or not', () => {
    for (const selector of ['.more-dropdown-action kbd', '.more-dropdown-status']) {
      const color = textOf(selector)
      expect(contrast(color, tokens.get('--px-raised')!), selector).toBeGreaterThanOrEqual(4.5)
      expect(contrast(color, tokens.get('--px-raised-hover')!), selector).toBeGreaterThanOrEqual(4.5)
    }
  })
})
