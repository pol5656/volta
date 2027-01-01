// Kurrajong from Australia, in thousands of pavements: a stout green-grey trunk under a dense bright cone that never goes bare.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'bottle_tree', name: 'Kurrajong', about: 'It keeps water in its trunk, which swells like a bottle.', kind: 'tree' };
const R = { seed: 347, tiles: ['holmB', 'birch'], bark: 'smooth', barkTile: 1, wood: [.86, .9, .76], tint: [1.5, 1.55, 1.05], h: 8.4, girth: .19, stem: [2.4, 3.2], pole: 1, crown: { y: 5.2, r: 2.3, up: 3.1, down: 2.3 }, boughs: 20, clumps: 6, spread: .95, cards: 12, size: .68, droop: .3, gap: .1, clear: 2.5, low: 1.6, lean: .03, moss: 0, lush: .18, thick: .2, flare: .7, knob: .3 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
