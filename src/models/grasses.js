// Tall grasses of the new dry gardens. 0: fountain grass, knee high; 1: pampas grass, taller than a man.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'grasses', name: 'Garden grasses', about: 'Gardeners plant them now because they need neither water nor mowing, and they show every breath of wind.', kind: 'street' };
const KINDS = [
  { seed: 563, h: .8, r: .42, n: 22, size: .95, tiles: ['plumes'], tint: [1.15, 1.05, 1], up: 2.4, lobes: 3, sway: .6 },
  { seed: 569, h: 2, r: .8, n: 34, size: 2, tiles: ['plumes'], tint: [1.02, 1.04, 1], up: 2.6, lobes: 3, sway: .6 },
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 90, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
