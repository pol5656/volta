// Bead tree, a common tree of the narrow streets: an umbrella of fine leaves, lilac in May.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'melia', name: 'Bead tree', about: 'Its hard yellow beads hang all winter on the bare twigs. They were once made into rosaries.', kind: 'tree' };
const R = { seed: 323, tiles: ['toothed', 'feathers'], bark: 'ridged', barkTile: .9, tint: [1, 1.05, .9], h: 8, girth: .13, stem: [2.6, 3.4], crown: { y: 5.9, r: 3.2, up: 2.2, down: 1.7 }, boughs: 17, clumps: 6, spread: 1.2, cards: 10, size: .8, droop: .3, up: 1, gap: .24, clear: 2.8, low: 1.4, lean: .07, moss: .05, lush: .22, limbs: 5, fruit: 46, fruitTint: [.72, .5, .12], bloom: { share: .2, tile: 'panicle', tint: [.9, .72, 1.3], size: .7 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
