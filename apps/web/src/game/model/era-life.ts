import { historicalStyles } from './historical-styles'
import { ERA_ORDER, eraIndex } from './era-tier'

export type Station =
  'pottery' | 'loom' | 'archive' | 'press' | 'radio' | 'console' | 'garden' | 'orrery' | 'portal' | 'shrine'
export type Material = 'wood' | 'copper' | 'steel' | 'motor' | 'laser' | 'crystal'
export interface EraLife {
  station: Station
  material: Material
  accent: string
  panel: string
  motif: readonly number[]
  pace: number
}

// Motifs are semitones above D, shared with the weather-aware score.
// Each station suggests what the household makes or studies.
function life(
  station: Station,
  material: Material,
  accent: string,
  panel: string,
  motif: number[],
  pace: number,
): EraLife {
  return { station, material, accent: '#' + accent, panel: '#' + panel, motif, pace }
}
export const ERA_LIFE = {
  pre_stone: life('pottery', 'wood', 'e9a15e', '69442e', [0, 0, 7, 4], 1.15),
  stone: life('pottery', 'wood', 'ecc77e', '776450', [0, 4, 7, 12], 1),
  bronze: life('loom', 'copper', 'ffb455', '875133', [7, 4, 0, 9], 0.96),
  iron: life('press', 'steel', 'f19156', '57494b', [0, 7, 2, 7], 0.92),
  classical: life('archive', 'copper', 'ffda83', '966c54', [4, 7, 12, 9], 1.05),
  medieval: life('loom', 'steel', 'ecbf56', '793c43', [0, 7, 9, 7], 1.08),
  renaissance: life('orrery', 'copper', 'ffdc80', '426265', [4, 9, 12, 16], 0.94),
  industrial: life('press', 'motor', 'ff9f4c', '4d555c', [0, 7, 0, 4], 0.82),
  modern: life('radio', 'motor', 'ffc774', '805745', [7, 9, 4, 2], 0.93),
  information: life('console', 'motor', '8df399', '455475', [12, 7, 14, 9], 0.87),
  atomic: life('radio', 'motor', 'bbfa79', '476e68', [2, 9, 7, 14], 0.89),
  space: life('orrery', 'laser', '84dfff', '43506c', [0, 12, 7, 16], 1.11),
  digital: life('console', 'laser', '47ffc4', '264e62', [12, 16, 9, 14], 0.8),
  quantum: life('portal', 'laser', 'e3abff', '50447c', [7, 19, 2, 14], 0.98),
  solar: life('garden', 'laser', 'ffe469', '835436', [4, 12, 16, 7], 0.96),
  fusion: life('press', 'laser', 'ff875f', '663e54', [0, 9, 12, 7], 0.78),
  genetic: life('garden', 'crystal', '93ffad', '326352', [9, 4, 12, 2], 1.08),
  orbital: life('orrery', 'laser', 'e3efff', '475979', [7, 12, 19, 14], 1.02),
  lunar: life('garden', 'laser', 'b8dafa', '545a70', [9, 7, 4, 0], 1.2),
  martian: life('garden', 'motor', 'ffad7b', '873e33', [2, 0, 7, 9], 1.09),
  cyber: life('console', 'laser', 'ff75db', '432953', [12, 2, 9, 4], 0.75),
  neural: life('archive', 'laser', '78fff9', '345471', [4, 14, 9, 19], 0.88),
  posthuman: life('shrine', 'laser', 'ffcef6', '564664', [12, 9, 2, 0], 1.12),
  interstellar: life('orrery', 'crystal', '9ecaff', '243968', [0, 7, 16, 19], 1.17),
  singularity: life('portal', 'crystal', 'e7f9ff', '3a3458', [19, 12, 7, 0], 1.23),
  galactic: life('orrery', 'crystal', 'ff98d6', '572f66', [7, 14, 19, 16], 0.97),
  dyson: life('press', 'laser', 'ffcd58', '694425', [0, 12, 4, 16], 0.84),
  kardashev_2: life('orrery', 'laser', 'fff194', '835630', [12, 19, 16, 7], 0.89),
  kardashev_3: life('portal', 'laser', '9deaff', '284368', [7, 14, 4, 16], 0.83),
  stellar: life('shrine', 'crystal', 'ffd48e', '724554', [4, 12, 19, 9], 1.04),
  nebular: life('garden', 'crystal', 'ff97ec', '654078', [9, 16, 14, 7], 1.16),
  universal: life('orrery', 'crystal', 'b5fff0', '265363', [12, 4, 7, 19], 1.1),
  multiverse: life('portal', 'crystal', 'eaa1ff', '583988', [2, 14, 7, 19], 0.97),
  transcendent: life('shrine', 'crystal', 'fff4be', '73687b', [16, 19, 12, 7], 1.22),
  eldritch: life('archive', 'crystal', 'b0ef6e', '424f47', [9, 2, 0, 7], 1.19),
  voidborn: life('portal', 'crystal', '978eff', '282347', [0, 2, 9, 0], 1.27),
  chronal: life('orrery', 'copper', 'ffe5a0', '664e51', [7, 4, 7, 12], 0.91),
  akashic: life('archive', 'crystal', '74e6ff', '38517b', [4, 16, 14, 12], 1.07),
  entropic: life('press', 'crystal', 'ff956b', '643543', [12, 7, 2, 0], 1.21),
  oneiric: life('loom', 'crystal', 'fcbafa', '615184', [9, 14, 16, 12], 1.18),
  mythic: life('shrine', 'copper', 'ffc75d', '824141', [0, 4, 9, 12], 1.03),
  demiurge: life('pottery', 'crystal', 'ffdd90', '795442', [7, 9, 16, 19], 1.07),
  pantheon: life('shrine', 'crystal', 'ffe59d', '4c6285', [0, 7, 12, 19], 1.14),
  omega: life('portal', 'crystal', 'fff6ed', '353344', [19, 16, 7, 0], 1.28),
  bloom: life('garden', 'crystal', '81efa6', '245248', [0, 5, 9, 14], 1.08),
  confluence: life('console', 'laser', '80fbfe', '394987', [0, 3, 10, 15], 1.19),
  starweave: life('orrery', 'crystal', 'ffdf75', '523282', [0, 7, 14, 19], 1.31),
  rebirth: life('garden', 'wood', 'bef47c', '456649', [0, 4, 7, 9], 1.02),
} satisfies Record<(typeof ERA_ORDER)[number], EraLife>

const historicalLife = new Map(
  historicalStyles.map((style) => {
    const parent = ERA_LIFE[ERA_ORDER[style.step]]
    return [
      style.name,
      { ...parent, station: style.station, material: style.material, accent: style.trim, panel: style.cloth },
    ]
  }),
)
export function eraLife(era?: string | null): EraLife {
  return historicalLife.get(era ?? '') ?? ERA_LIFE[ERA_ORDER[era === 'genesis' ? 0 : eraIndex(era)]]
}

export function poweredHome(style: EraLife) {
  return style.material === 'motor' || style.material === 'laser' || style.material === 'crystal'
}
