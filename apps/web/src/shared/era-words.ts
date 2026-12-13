import { t, type MessageKey } from '../i18n'

// The bare name of each era the simulation sends ("stone", "bronze", ...). Where an age is meant, the
// interface wraps the name in its own phrase ("stone age", "Zeitalter Stein"), so the name stays short.
const ERA_KEYS = new Map<string, MessageKey>([
  ['pre-stone', 'model.words.era.preStone'],
  ['stone', 'model.words.era.stone'],
  ['bronze', 'model.words.era.bronze'],
  ['iron', 'model.words.era.iron'],
  ['classical', 'model.words.era.classical'],
  ['medieval', 'model.words.era.medieval'],
  ['renaissance', 'model.words.era.renaissance'],
  ['industrial', 'model.words.era.industrial'],
  ['modern', 'model.words.era.modern'],
  ['information', 'model.words.era.information'],
  ['atomic', 'model.words.era.atomic'],
  ['space', 'model.words.era.space'],
  ['digital', 'model.words.era.digital'],
  ['quantum', 'model.words.era.quantum'],
  ['solar', 'model.words.era.solar'],
  ['fusion', 'model.words.era.fusion'],
  ['genetic', 'model.words.era.genetic'],
  ['orbital', 'model.words.era.orbital'],
  ['lunar', 'model.words.era.lunar'],
  ['martian', 'model.words.era.martian'],
  ['cyber', 'model.words.era.cyber'],
  ['neural', 'model.words.era.neural'],
  ['posthuman', 'model.words.era.posthuman'],
  ['interstellar', 'model.words.era.interstellar'],
  ['singularity', 'model.words.era.singularity'],
  ['galactic', 'model.words.era.galactic'],
  ['dyson', 'model.words.era.dyson'],
  ['kardashev-2', 'model.words.era.kardashev2'],
  ['kardashev-3', 'model.words.era.kardashev3'],
  ['stellar', 'model.words.era.stellar'],
  ['nebular', 'model.words.era.nebular'],
  ['universal', 'model.words.era.universal'],
  ['multiverse', 'model.words.era.multiverse'],
  ['transcendent', 'model.words.era.transcendent'],
  ['eldritch', 'model.words.era.eldritch'],
  ['voidborn', 'model.words.era.voidborn'],
  ['chronal', 'model.words.era.chronal'],
  ['akashic', 'model.words.era.akashic'],
  ['entropic', 'model.words.era.entropic'],
  ['oneiric', 'model.words.era.oneiric'],
  ['mythic', 'model.words.era.mythic'],
  ['demiurge', 'model.words.era.demiurge'],
  ['pantheon', 'model.words.era.pantheon'],
  ['omega', 'model.words.era.omega'],
  ['bloom', 'model.words.era.bloom'],
  ['confluence', 'model.words.era.confluence'],
  ['starweave', 'model.words.era.starweave'],
  ['rebirth', 'model.words.era.rebirth'],
])

/** An era's bare name in the active language. An era it does not know is shown as its words. */
export function eraWord(era: string | null | undefined): string {
  if (!era) return ''
  const key = ERA_KEYS.get(era.replace(/_/g, '-'))
  return key ? t(key) : era.replace(/[-_]/g, ' ')
}
