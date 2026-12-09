import type { Make } from './outfits.ts'
import { OUTFITS as preStone } from './branches/pre-stone.ts'
import { OUTFITS as stone } from './branches/stone.ts'
import { OUTFITS as bronze } from './branches/bronze.ts'
import { OUTFITS as iron } from './branches/iron.ts'
import { OUTFITS as classical } from './branches/classical.ts'
import { OUTFITS as medieval } from './branches/medieval.ts'
import { OUTFITS as renaissance } from './branches/renaissance.ts'
import { OUTFITS as industrial } from './branches/industrial.ts'
import { OUTFITS as modern } from './branches/modern.ts'
import { OUTFITS as information } from './branches/information.ts'
import { OUTFITS as atomic } from './branches/atomic.ts'
import { OUTFITS as space } from './branches/space.ts'
import { OUTFITS as digital } from './branches/digital.ts'
import { OUTFITS as quantum } from './branches/quantum.ts'
import { OUTFITS as solar } from './branches/solar.ts'
import { OUTFITS as fusion } from './branches/fusion.ts'
import { OUTFITS as genetic } from './branches/genetic.ts'
import { OUTFITS as orbital } from './branches/orbital.ts'
import { OUTFITS as lunar } from './branches/lunar.ts'
import { OUTFITS as martian } from './branches/martian.ts'
import { OUTFITS as cyber } from './branches/cyber.ts'
import { OUTFITS as neural } from './branches/neural.ts'
import { OUTFITS as posthuman } from './branches/posthuman.ts'
import { OUTFITS as interstellar } from './branches/interstellar.ts'
import { OUTFITS as singularity } from './branches/singularity.ts'
import { OUTFITS as galactic } from './branches/galactic.ts'
import { OUTFITS as dyson } from './branches/dyson.ts'
import { OUTFITS as kardashev2 } from './branches/kardashev-2.ts'
import { OUTFITS as kardashev3 } from './branches/kardashev-3.ts'
import { OUTFITS as stellar } from './branches/stellar.ts'
import { OUTFITS as nebular } from './branches/nebular.ts'
import { OUTFITS as universal } from './branches/universal.ts'
import { OUTFITS as multiverse } from './branches/multiverse.ts'
import { OUTFITS as transcendent } from './branches/transcendent.ts'
import { OUTFITS as eldritch } from './branches/eldritch.ts'
import { OUTFITS as voidborn } from './branches/voidborn.ts'
import { OUTFITS as chronal } from './branches/chronal.ts'
import { OUTFITS as akashic } from './branches/akashic.ts'
import { OUTFITS as entropic } from './branches/entropic.ts'
import { OUTFITS as oneiric } from './branches/oneiric.ts'
import { OUTFITS as mythic } from './branches/mythic.ts'
import { OUTFITS as demiurge } from './branches/demiurge.ts'
import { OUTFITS as pantheon } from './branches/pantheon.ts'
import { OUTFITS as omega } from './branches/omega.ts'
import { OUTFITS as rebirth } from './branches/rebirth.ts'

export const BRANCH_OUTFITS: Record<string, Make> = {
  ...preStone,
  ...stone,
  ...bronze,
  ...iron,
  ...classical,
  ...medieval,
  ...renaissance,
  ...industrial,
  ...modern,
  ...information,
  ...atomic,
  ...space,
  ...digital,
  ...quantum,
  ...solar,
  ...fusion,
  ...genetic,
  ...orbital,
  ...lunar,
  ...martian,
  ...cyber,
  ...neural,
  ...posthuman,
  ...interstellar,
  ...singularity,
  ...galactic,
  ...dyson,
  ...kardashev2,
  ...kardashev3,
  ...stellar,
  ...nebular,
  ...universal,
  ...multiverse,
  ...transcendent,
  ...eldritch,
  ...voidborn,
  ...chronal,
  ...akashic,
  ...entropic,
  ...oneiric,
  ...mythic,
  ...demiurge,
  ...pantheon,
  ...omega,
  ...rebirth,
}
