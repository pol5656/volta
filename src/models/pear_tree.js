// Callery pear: a neat egg of a tree, white in March, dark red at the end of autumn.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'pear_tree', name: 'Callery pear', about: 'It keeps its red leaves until Christmas, longer than any other tree of the street.', kind: 'tree' };
const R = { seed: 373, tiles: ['lime', 'cherry'], bark: 'ridged', barkTile: .9, tint: [.96, 1.05, .88], h: 8, girth: .11, stem: [2.3, 3], pole: 1, crown: { y: 5.1, r: 1.9, up: 3, down: 2.3 }, boughs: 18, clumps: 6, spread: .85, cards: 14, size: .64, droop: .05, up: 1.4, gap: .1, clear: 2.3, lean: .03, moss: .03, lush: .22, bloom: { share: .45, tile: 'blossom', tint: [1.22, 1.2, 1.12], size: 1.05 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
