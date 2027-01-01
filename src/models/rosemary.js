// Rosemary, in beds and wild on the hills: dark needles, pale blue from autumn to spring.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'rosemary', name: 'Rosemary', about: 'It flowers in the middle of winter, and the bees of the hills live on it then.', kind: 'street' };
const KINDS = [
  { seed: 487, h: .95, r: .62, n: 92, size: .46, tiles: ['heath'], tint: [1.05, 1, 1.15], up: 1.5, lobes: 5, thin: .2, bloom: { n: 26, size: .4, tile: 'spikes', tint: [.62, .72, 1.5] } },
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
