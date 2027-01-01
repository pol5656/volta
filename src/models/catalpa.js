// Catalpa: a wide low crown of leaves as big as plates, and white bells.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'catalpa', name: 'Catalpa', about: "Its pods are as long as a ruler and hang on all winter.", kind: 'tree' };
const R = { seed: 541, tiles: ['lime'], bark: 'ridged', barkTile: 1, tint: [1.16, 1.22, .72], h: 7.2, girth: .17, stem: [2, 2.8], crown: { y: 5, r: 3, up: 2.3, down: 1.8 }, boughs: 17, clumps: 6, spread: 1.2, cards: 12, size: 1.05, droop: .4, gap: .12, clear: 2.4, lean: .06, moss: .05, lush: .24, limbs: 5, bloom: { share: .2, tile: 'panicle', tint: [1.2, 1.15, 1.15], size: .8 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
