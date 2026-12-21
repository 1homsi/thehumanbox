/** The few fields that tell a world save from any other file, read without building the whole world in memory. */
export interface SaveSummary {
  version: number
  tick: number
  /** Exact for a compact save. A JSON save's seed is rounded by JSON.parse, so it is left out. */
  seed: string | null
  people: number
  /** Null when the save has no terrain of its own; the engine then regrows it from the seed. */
  tiles: number | null
}

/** Not a world save at all, as opposed to a damaged one. */
export class NotAWorldError extends Error {
  constructor(message = 'this is not a world save') {
    super(message)
    this.name = 'NotAWorldError'
  }
}

const COMPACT_MAGIC = 'THBSAVE'
const NEWEST_COMPACT_FORM = 2

type Fields = Map<string, bigint | number | null>

class CompactReader {
  private readonly bytes: Uint8Array
  private readonly view: DataView
  private at: number

  constructor(bytes: Uint8Array, start: number) {
    this.bytes = bytes
    this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)
    this.at = start
  }

  private take(size: number): number {
    const from = this.at
    if (from + size > this.bytes.byteLength) throw new Error('the save ends in the middle of a value')
    this.at += size
    return from
  }

  private uint(size: 1 | 2 | 4): number {
    const from = this.take(size)
    if (size === 1) return this.view.getUint8(from)
    return size === 2 ? this.view.getUint16(from) : this.view.getUint32(from)
  }

  /** A list's or record's length, or null (nothing read) when the next value is something else. */
  length(fixed: number, fixedMost: number, wide: number): number | null {
    const tag = this.bytes[this.at]
    if (tag >= fixed && tag <= fixed + fixedMost) {
      this.at += 1
      return tag - fixed
    }
    if (tag !== wide && tag !== wide + 1) return null
    this.at += 1
    return this.uint(tag === wide ? 2 : 4)
  }

  list = () => this.length(0x90, 15, 0xdc)
  record = () => this.length(0x80, 15, 0xde)

  text(): string {
    const tag = this.uint(1)
    let size: number
    if (tag >= 0xa0 && tag <= 0xbf) size = tag - 0xa0
    else if (tag >= 0xd9 && tag <= 0xdb) size = this.uint(([1, 2, 4] as const)[tag - 0xd9])
    else throw new Error('the save has a field without a name')
    const from = this.take(size)
    return new TextDecoder().decode(this.bytes.subarray(from, from + size))
  }

  unsigned(): bigint | null {
    const tag = this.bytes[this.at] ?? 0xc0
    if (tag <= 0x7f) {
      this.at += 1
      return BigInt(tag)
    }
    if (tag < 0xcc || tag > 0xcf) return null
    this.at += 1
    if (tag === 0xcf) return this.view.getBigUint64(this.take(8))
    return BigInt(this.uint(([1, 2, 4] as const)[tag - 0xcc]))
  }

  skip(count = 1): void {
    for (let left = count; left > 0; left -= 1) {
      const tag = this.uint(1)
      if (tag <= 0x7f || tag >= 0xe0 || tag === 0xc0 || tag === 0xc2 || tag === 0xc3) continue
      if (tag <= 0x8f) this.skip((tag - 0x80) * 2)
      else if (tag <= 0x9f) this.skip(tag - 0x90)
      else if (tag <= 0xbf) this.take(tag - 0xa0)
      else if (tag >= 0xc4 && tag <= 0xc6) this.take(this.uint(([1, 2, 4] as const)[tag - 0xc4]))
      else if (tag >= 0xc7 && tag <= 0xc9) this.take(this.uint(([1, 2, 4] as const)[tag - 0xc7]) + 1)
      else if (tag === 0xca) this.take(4)
      else if (tag === 0xcb) this.take(8)
      else if (tag >= 0xcc && tag <= 0xcf) this.take(1 << (tag - 0xcc))
      else if (tag >= 0xd0 && tag <= 0xd3) this.take(1 << (tag - 0xd0))
      else if (tag >= 0xd4 && tag <= 0xd8) this.take((1 << (tag - 0xd4)) + 1)
      else if (tag >= 0xd9 && tag <= 0xdb) this.take(this.uint(([1, 2, 4] as const)[tag - 0xd9]))
      else if (tag === 0xdc || tag === 0xdd) this.skip(this.uint(tag === 0xdc ? 2 : 4))
      else if (tag === 0xde || tag === 0xdf) this.skip(this.uint(tag === 0xde ? 2 : 4) * 2)
      else throw new Error('the save has an unreadable value')
    }
  }

  /** Skips a list and returns how long it was, or null for anything else. */
  skipList(): number | null {
    const length = this.list()
    this.skip(length ?? 1)
    return length
  }
}

function readCompact(bytes: Uint8Array): SaveSummary {
  const reader = new CompactReader(bytes, COMPACT_MAGIC.length + 1)
  if (reader.list() !== 2) throw new Error('the save has an unknown layout')
  reader.skip()
  const count = reader.record()
  if (count === null) throw new Error('the save has no world in it')
  const fields: Fields = new Map()
  for (let i = 0; i < count; i += 1) {
    const key = reader.text()
    if (key === 'version' || key === 'tick_count' || key === 'world_seed') {
      const value = reader.unsigned()
      if (value === null) throw new Error(`the save has an invalid ${key}`)
      fields.set(key, value)
    } else if (key === 'organisms') {
      fields.set(key, reader.skipList())
    } else if (key === 'grid') {
      const gridFields = reader.record()
      if (gridFields === null) throw new Error('the save has unreadable terrain')
      for (let g = 0; g < gridFields; g += 1) {
        if (reader.text() === 'tiles') fields.set('tiles', reader.skipList())
        else reader.skip()
      }
    } else {
      reader.skip()
    }
  }
  const seed = fields.get('world_seed')
  return summary(fields, seed === undefined || seed === null ? null : String(seed))
}

function readJson(bytes: Uint8Array): SaveSummary {
  let text: string
  try {
    text = new TextDecoder('utf-8', { fatal: true }).decode(bytes)
  } catch {
    throw new NotAWorldError()
  }
  let parsed: unknown
  try {
    parsed = JSON.parse(text)
  } catch (error) {
    if (/^\s*\{\s*"version"\s*:\s*\d+\s*,\s*"tick_count"/.test(text)) throw error
    throw new NotAWorldError()
  }
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) throw new NotAWorldError()
  const save = parsed as Record<string, unknown>
  const fields: Fields = new Map()
  for (const key of ['version', 'tick_count']) {
    const value = save[key]
    if (typeof value === 'number' && Number.isInteger(value) && value >= 0) fields.set(key, value)
  }
  if (Array.isArray(save.organisms)) fields.set('organisms', save.organisms.length)
  const tiles = (save.grid as { tiles?: unknown } | null | undefined)?.tiles
  if (Array.isArray(tiles)) fields.set('tiles', tiles.length)
  return summary(fields, null)
}

function summary(fields: Fields, seed: string | null): SaveSummary {
  const tick = fields.get('tick_count')
  const people = fields.get('organisms')
  // The engine reads any JSON object as a brand-new world, so a file without these must be stopped here.
  if (tick === undefined || tick === null || people === undefined || people === null) {
    throw new NotAWorldError()
  }
  if (!Number.isSafeInteger(Number(tick))) throw new Error('the save has an impossible date')
  const tiles = fields.get('tiles')
  return {
    version: Number(fields.get('version') ?? 0),
    tick: Number(tick),
    seed,
    people: Number(people),
    tiles: tiles === undefined || tiles === null ? null : Number(tiles),
  }
}

/** Whether the payload is in the compact form, and in one this build does not know yet. */
function compactForm(bytes: Uint8Array): number | null {
  for (let i = 0; i < COMPACT_MAGIC.length; i += 1) {
    if (bytes[i] !== COMPACT_MAGIC.charCodeAt(i)) return null
  }
  return bytes[COMPACT_MAGIC.length] ?? 0
}

export function fromNewerBuild(payload: Uint8Array): boolean {
  return (compactForm(payload) ?? 0) > NEWEST_COMPACT_FORM
}

/** Reads the summary of an unpacked save. Throws NotAWorldError for another kind of file, any other error for damage. */
export function readSaveSummary(payload: Uint8Array): SaveSummary {
  return compactForm(payload) === null ? readJson(payload) : readCompact(payload)
}
