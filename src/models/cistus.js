// Rock rose of the dry hills, in crumpled paper flowers from April to June. 0: pink; 1: white.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'cistus', name: 'Rock rose', about: 'A fire opens its seeds, so a burnt hill turns pink and white a few springs later.', kind: 'street' };
const KINDS = [
  ...[[1.15, .52, .86], [1.2, 1.18, 1.08]].map((tint, i) => ({ seed: 521 + i, h: .85, r: .68, n: 100, size: .32, tiles: ['mastic', 'holm'], tint: i ? [1.05, .95, .9] : [1.45, 1.25, 1.5], up: .7, lobes: 5, bloom: { n: 24, size: .32, tile: 'bigflower', tint } })),
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
