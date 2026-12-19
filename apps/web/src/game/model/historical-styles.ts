import type { Station, Material } from './era-life'
import { eraIndex } from './era-tier.ts'

type Cut = 'apron' | 'sash' | 'coat' | 'robe' | 'vest' | 'suit'
type Hat = 'band' | 'hat' | 'hood' | 'cap' | 'visor' | 'dome' | 'crest' | 'wreath'
function style(
  name: string,
  base: string,
  cut: Cut,
  hat: Hat,
  cloth: string,
  trim: string,
  station: Station,
  material: Material,
) {
  return {
    name,
    base,
    step: eraIndex(base),
    cut,
    hat,
    cloth: '#' + cloth,
    trim: '#' + trim,
    station,
    material,
  }
}

// Append-only sprite slots after the existing cultural branches. Match the sim's age names.
export const historicalStyles = [
  style('Cultivation', 'stone', 'sash', 'wreath', '89994a', 'f2cd68', 'garden', 'wood'),
  style('Pottery', 'stone', 'apron', 'band', 'ba603d', 'ffe2a0', 'pottery', 'wood'),
  style('Copper', 'stone', 'vest', 'cap', '59716b', 'ec9653', 'press', 'copper'),
  style('Wheel', 'bronze', 'sash', 'band', 'a16439', 'e6bb5b', 'loom', 'wood'),
  style('Scribes', 'bronze', 'robe', 'hood', 'f6e0b0', '357689', 'archive', 'copper'),
  style('Ironworking', 'bronze', 'apron', 'cap', '704942', 'fd9756', 'press', 'steel'),
  style('Masonry', 'iron', 'apron', 'band', 'a99c82', 'e5c88a', 'press', 'steel'),
  style('Geometry', 'iron', 'sash', 'hood', '457d8c', 'fff3ae', 'archive', 'copper'),
  style('Philosophers', 'iron', 'robe', 'wreath', 'eee3ba', '64875a', 'archive', 'wood'),
  style('Plough', 'classical', 'vest', 'hat', '7d9147', 'efc369', 'garden', 'steel'),
  style('Millers', 'classical', 'apron', 'hood', 'c89058', 'fff1d5', 'loom', 'wood'),
  style('Feudal', 'classical', 'robe', 'crest', '86455f', 'ffc859', 'archive', 'steel'),
  style('Gunpowder', 'medieval', 'coat', 'cap', '454854', 'd57854', 'press', 'steel'),
  style('Printing', 'medieval', 'vest', 'hood', '37405e', 'ecd89b', 'press', 'wood'),
  style('Astronomy', 'medieval', 'robe', 'hat', '51477d', 'f8db68', 'orrery', 'copper'),
  style('Steam', 'renaissance', 'coat', 'hat', '644230', 'dca967', 'press', 'steel'),
  style('Rail', 'renaissance', 'vest', 'cap', '34486f', 'e35945', 'press', 'steel'),
  style('Mechanisation', 'renaissance', 'apron', 'visor', '596d77', 'edab44', 'press', 'motor'),
  style('Electric', 'industrial', 'suit', 'cap', '37598b', 'ffe848', 'radio', 'motor'),
  style('Motor', 'industrial', 'coat', 'visor', '994431', 'fce4a3', 'press', 'motor'),
  style('Antibiotics', 'industrial', 'coat', 'band', 'e8f3e0', '3db49f', 'garden', 'motor'),
  style('Broadcast', 'modern', 'vest', 'hat', '92554b', 'f8cd7d', 'radio', 'motor'),
  style('Computing', 'modern', 'vest', 'visor', '4a5968', '81ed92', 'console', 'motor'),
  style('Networks', 'modern', 'suit', 'hood', '49578c', '62dcff', 'console', 'motor'),
  style('Fission', 'information', 'suit', 'dome', 'e9b837', '4c5356', 'console', 'motor'),
  style('Rocketry', 'information', 'suit', 'band', 'cc6038', 'ecf5ed', 'radio', 'motor'),
  style('Satellites', 'information', 'coat', 'visor', '537499', 'd4f7ff', 'orrery', 'motor'),
  style('Deep Sky', 'atomic', 'robe', 'visor', '3c3860', 'd398ff', 'orrery', 'motor'),
  style('Spaceflight', 'atomic', 'suit', 'dome', 'e1e6ef', 'ff7746', 'console', 'motor'),
  style('Constellations', 'atomic', 'coat', 'dome', '274879', '69e3fd', 'orrery', 'motor'),
  style('Commerce', 'classical', 'vest', 'hat', '9f3746', 'ffc361', 'loom', 'copper'),
  style('Public Works', 'renaissance', 'coat', 'cap', '436d66', 'ffce70', 'archive', 'steel'),
  style('Power Grid', 'industrial', 'suit', 'visor', '243f5e', 'f7e88c', 'console', 'motor'),
  style('Granaries', 'stone', 'apron', 'hat', 'ad703d', 'ffdc80', 'garden', 'wood'),
  style('Caravans', 'bronze', 'coat', 'hood', '903942', 'f4b670', 'loom', 'copper'),
  style('Aqueducts', 'iron', 'vest', 'band', '367c89', 'c5e7da', 'press', 'steel'),
  style('Guilds', 'classical', 'apron', 'crest', '394664', 'efa947', 'loom', 'steel'),
  style('Universities', 'medieval', 'robe', 'cap', '542757', 'f7e0ae', 'archive', 'wood'),
  style('Sanitation', 'renaissance', 'apron', 'hood', '357269', 'cdf0d7', 'garden', 'copper'),
  style('Mass Transit', 'industrial', 'coat', 'cap', '273957', 'eb6541', 'radio', 'motor'),
  style('Telemedicine', 'modern', 'coat', 'visor', 'b9ede0', '267ba7', 'console', 'motor'),
  style('Earth Observation', 'information', 'vest', 'visor', '2b6248', 'f3cc49', 'orrery', 'laser'),
  style('Mission Control', 'atomic', 'suit', 'cap', '243351', '75d8fe', 'console', 'laser'),
]
export type HistoricalStyle = (typeof historicalStyles)[number]
export const historicalIndex = new Map(historicalStyles.map((style, i) => [style.name, i]))

export const futureStyles = [
  style('Bloom', 'bloom', 'robe', 'wreath', '28835d', 'f79392', 'garden', 'crystal'),
  style('Confluence', 'confluence', 'coat', 'visor', '364a97', '80fbfe', 'console', 'laser'),
  style('Starweave', 'starweave', 'suit', 'crest', '752c8f', 'ffdf75', 'orrery', 'crystal'),
]
