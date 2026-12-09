import type { Art } from '../art.ts'
import type { Look } from './kit.ts'

export const BRANCH_HOMES: Record<string, (look: Look) => Art> = {}
