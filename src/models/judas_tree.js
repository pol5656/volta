// Judas tree: for three weeks around Easter bare wood covered in magenta, then round leaves.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'judas_tree', name: 'Judas tree', about: 'The flowers come straight out of the old wood, even out of the trunk, before any leaf.', kind: 'tree' };
const R = { seed: 353, tiles: ['lime'], bark: 'cherry', barkTile: .8, wood: [.72, .68, .66], tint: [1.08, 1.12, 1], h: 5.8, girth: .1, stem: [1.5, 2.2], crown: { y: 3.9, r: 2.3, up: 1.9, down: 1.6 }, boughs: 17, clumps: 6, spread: .95, cards: 14, size: .62, droop: .15, up: .9, gap: .14, clear: 1.9, lean: .12, moss: .05, lush: .26, limbs: 5, crook: 1.7, bloom: { share: .5, tile: 'blossom', tint: [1.15, .26, .74], size: 1 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
