// Lantana, the toughest flowers of the traffic islands, from May to the first cold. 0: orange and yellow; 1: lilac.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'lantana', name: 'Lantana', about: 'One bunch holds three colours: a flower that has been visited changes, and the butterflies know.', kind: 'street' };
const KINDS = [
  ...[[[1.4, .42, .03], [1.4, .95, .08]], [[.95, .5, 1.25], [1.1, .8, 1.2]]].map((c, i) => ({ seed: 499 + i, h: .75, r: .72, n: 96, size: .32, tiles: ['cherry', 'ivy'], tint: [1, 1.02, .85], up: .5, lobes: 6, bloom: { n: 42, size: .24, tile: 'blossom', tint: c } })),
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
