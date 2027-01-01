// Hibiscus of warm sheltered gardens. 0: red; 1: pink; 2: the hardy blue one, rose of Sharon.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'hibiscus', name: 'Hibiscus', about: 'Each flower lives for one day.', kind: 'street' };
const KINDS = [
  ...[[1.35, .07, .07], [1.3, .5, .62], [.78, .6, 1.35]].map((tint, i) => ({ seed: 491 + i, h: 1.7, r: .8, n: 98, size: .44, tiles: ['toothed', 'ivy'], tint: [.95, 1, .85], up: .9, lobes: 5, thin: .15, bloom: { n: 24, size: .42, tile: 'bigflower', tint } })),
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
