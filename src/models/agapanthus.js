// African lily: strap leaves in a tuft, blue heads in June and July. 0: blue; 1: white.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'agapanthus', name: 'African lily', about: 'Blue balls on long stalks that open for Sant Joan.', kind: 'street' };
const KINDS = [
  ...[[.5, .58, 1.55], [1.2, 1.2, 1.15]].map((tint, i) => ({ seed: 557 + i, h: .45, r: .46, n: 40, size: .5, tiles: ['tall'], tint: [.72, .9, .85], up: 1, lobes: 4, bloom: { n: 12, size: .5, tile: 'panicle', tint, up: 1, from: .35, top: .5 } })),
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
