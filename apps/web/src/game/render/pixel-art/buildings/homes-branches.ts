import type { EraHome } from './home-by-era.ts'
import { HOMES as preStone } from './branches/pre-stone.ts'
import { HOMES as stone } from './branches/stone.ts'
import { HOMES as bronze } from './branches/bronze.ts'
import { HOMES as iron } from './branches/iron.ts'
import { HOMES as classical } from './branches/classical.ts'
import { HOMES as medieval } from './branches/medieval.ts'
import { HOMES as renaissance } from './branches/renaissance.ts'
import { HOMES as industrial } from './branches/industrial.ts'
import { HOMES as modern } from './branches/modern.ts'
import { HOMES as information } from './branches/information.ts'
import { HOMES as atomic } from './branches/atomic.ts'
import { HOMES as space } from './branches/space.ts'
import { HOMES as digital } from './branches/digital.ts'
import { HOMES as quantum } from './branches/quantum.ts'
import { HOMES as solar } from './branches/solar.ts'
import { HOMES as fusion } from './branches/fusion.ts'
import { HOMES as genetic } from './branches/genetic.ts'
import { HOMES as orbital } from './branches/orbital.ts'
import { HOMES as lunar } from './branches/lunar.ts'
import { HOMES as martian } from './branches/martian.ts'
import { HOMES as cyber } from './branches/cyber.ts'
import { HOMES as neural } from './branches/neural.ts'
import { HOMES as posthuman } from './branches/posthuman.ts'
import { HOMES as interstellar } from './branches/interstellar.ts'
import { HOMES as singularity } from './branches/singularity.ts'
import { HOMES as galactic } from './branches/galactic.ts'
import { HOMES as dyson } from './branches/dyson.ts'
import { HOMES as kardashev2 } from './branches/kardashev-2.ts'
import { HOMES as kardashev3 } from './branches/kardashev-3.ts'
import { HOMES as stellar } from './branches/stellar.ts'
import { HOMES as nebular } from './branches/nebular.ts'
import { HOMES as universal } from './branches/universal.ts'
import { HOMES as multiverse } from './branches/multiverse.ts'
import { HOMES as transcendent } from './branches/transcendent.ts'
import { HOMES as eldritch } from './branches/eldritch.ts'
import { HOMES as voidborn } from './branches/voidborn.ts'
import { HOMES as chronal } from './branches/chronal.ts'
import { HOMES as akashic } from './branches/akashic.ts'
import { HOMES as entropic } from './branches/entropic.ts'
import { HOMES as oneiric } from './branches/oneiric.ts'
import { HOMES as mythic } from './branches/mythic.ts'
import { HOMES as demiurge } from './branches/demiurge.ts'
import { HOMES as pantheon } from './branches/pantheon.ts'
import { HOMES as omega } from './branches/omega.ts'
import { HOMES as rebirth } from './branches/rebirth.ts'

export const BRANCH_HOMES: Record<string, EraHome> = {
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
