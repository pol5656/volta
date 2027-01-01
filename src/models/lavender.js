// Lavender in a row: a grey cushion, and violet spikes in June and July.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'lavender', name: 'Lavender', about: 'A field of it hums: nearly every insect of the garden is there.', kind: 'street' };
const KINDS = [
  { seed: 481, h: .48, r: .46, n: 62, size: .36, tiles: ['heath'], tint: [1.35, 1.3, 2], up: 1.5, lobes: 4, bloom: { n: 24, size: .62, tile: 'spikes', tint: [.66, .42, 1.5], up: 1 } },
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
