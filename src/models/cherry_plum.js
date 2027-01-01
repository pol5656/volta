// Purple-leaved plum, small enough for narrow pavements: pale pink on bare wood, then wine-red leaves until November.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'cherry_plum', name: 'Purple plum', about: 'The first pink of the year: it may flower in the last week of February.', kind: 'tree' };
const R = { seed: 359, tiles: ['cherry'], bark: 'cherry', barkTile: .7, tint: [1.1, .3, 1.15], h: 5.2, girth: .085, stem: [1.9, 2.3], crown: { y: 3.7, r: 1.75, up: 1.6, down: 1.3 }, boughs: 16, clumps: 6, spread: .8, cards: 14, size: .55, droop: .1, up: 1, gap: .1, clear: 2, lean: .05, moss: .03, lush: .24, limbs: 5, bloom: { share: .5, tile: 'blossom', tint: [1.2, .92, .98], size: 1 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
