// Spanish broom: bare green rushes, and in May whole slopes of yellow.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'broom', name: 'Broom', about: 'People threw its yellow petals in the streets for the Corpus Christi procession.', kind: 'street' };
const KINDS = [
  { seed: 523, h: 1.75, r: .8, n: 66, size: .9, tiles: ['heath', 'tall'], tint: [1.05, 1.15, .95], up: 2.2, lobes: 5, thin: .5, bloom: { n: 46, size: .46, tile: 'panicle', tint: [1.45, 1.1, .04], up: 1 } },
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
