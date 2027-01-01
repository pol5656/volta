// Silk tree: a flat parasol of fine feathers with pink brushes on top in June and July.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'albizia', name: 'Silk tree', about: 'At dusk its leaves fold together and sleep.', kind: 'tree' };
const R = { seed: 443, tiles: ['feather', 'feathers'], bark: 'smooth', barkTile: .9, tint: [1.08, 1.14, .9], h: 6.2, girth: .12, stem: [1.9, 2.6], crown: { y: 4.9, r: 3.1, up: 1.3, down: .9 }, boughs: 18, clumps: 6, spread: .95, cards: 11, size: .74, droop: .1, up: 1.2, gap: .18, clear: 2.5, low: 1.2, lean: .12, moss: 0, lush: .26, limbs: 6, bloom: { share: .2, tile: 'blossom', tint: [1.3, .6, .8], size: .75 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
