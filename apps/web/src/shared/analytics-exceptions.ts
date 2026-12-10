import type { CaptureResult } from 'posthog-js'

const EXTENSION_SCHEMES = [
  'chrome-extension:',
  'moz-extension:',
  'safari-extension:',
  'safari-web-extension:',
  'webkit-masked-url:',
]

interface Frame {
  filename?: unknown
}

interface ExceptionEntry {
  value?: unknown
  stacktrace?: { frames?: Frame[] } | null
}

function frameFiles(entry: ExceptionEntry): string[] {
  const frames = entry.stacktrace?.frames
  if (!Array.isArray(frames)) return []
  return frames
    .map((frame) => frame?.filename)
    .filter((name): name is string => typeof name === 'string' && name !== '')
}

function isMaskedCrossOriginError(entry: ExceptionEntry): boolean {
  const value = typeof entry.value === 'string' ? entry.value.trim() : ''
  return (value === 'Script error.' || value === 'Script error') && frameFiles(entry).length === 0
}

function isFromExtension(entry: ExceptionEntry): boolean {
  const files = frameFiles(entry)
  return (
    files.length > 0 && files.every((file) => EXTENSION_SCHEMES.some((scheme) => file.startsWith(scheme)))
  )
}

export function dropForeignExceptions(event: CaptureResult | null): CaptureResult | null {
  if (!event || event.event !== '$exception') return event
  const list = event.properties?.$exception_list as ExceptionEntry[] | undefined
  if (!Array.isArray(list) || list.length === 0) return event
  if (list.every((entry) => isMaskedCrossOriginError(entry) || isFromExtension(entry))) return null
  return event
}
