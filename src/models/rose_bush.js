// Roses, in full flower in May and again in autumn. 0: red; 1: pink; 2: pale yellow; 3: white.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'rose_bush', name: 'Rose bush', about: 'Every May new roses from all over the world are judged in the Parc de Cervantes, among ten thousand bushes.', kind: 'street' };
const KINDS = [
  ...[[1.25, .05, .09], [1.25, .42, .58], [1.3, 1.02, .42], [1.2, 1.16, 1.06]].map(tint => ({ seed: 471, h: 1.05, r: .6, n: 74, size: .36, tiles: ['cherry', 'toothed'], tint: [.95, .98, .85], up: .9, lobes: 5, thin: .35, bloom: { n: 24, size: .34, tile: 'bigflower', tint } })),
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
