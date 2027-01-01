// Photinia hedge: every spring the new shoots come out as red as flowers.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'photinia', name: 'Photinia', about: 'The red leaves are the young ones. It is a sunscreen.', kind: 'street' };
const KINDS = [
  { seed: 541, h: 1.35, r: .8, n: 150, size: .4, tiles: ['laurel'], tint: [1, 1.02, .9], up: 1.1, lobes: 5 },
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
