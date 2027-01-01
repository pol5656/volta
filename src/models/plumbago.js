// Plumbago: loose arching stems full of sky blue from June to November.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'plumbago', name: 'Plumbago', about: 'The sticky cups under the flowers hold on to your sleeve: that is how the seeds travel.', kind: 'street' };
const KINDS = [
  { seed: 509, h: 1.3, r: .95, n: 110, size: .38, tiles: ['box', 'laurel'], tint: [1.3, 1.35, 1], up: .6, lobes: 6, thin: .3, bloom: { n: 44, size: .32, tile: 'blossom', tint: [.58, .82, 1.5] } },
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
