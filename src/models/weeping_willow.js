// Weeping willow of the ponds: a curtain of long thin leaves that reaches the water.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'weeping_willow', name: 'Weeping willow', about: "All of them descend from cuttings of a few trees, passed from garden to garden.", kind: 'tree' };
const R = { seed: 543, tiles: ['willow', 'weeds'], bark: 'ridged', barkTile: 1.1, tint: [1.14, 1.2, .74], h: 8.4, girth: .22, stem: [1.8, 2.8], crown: { y: 5.2, r: 3.5, up: 3, down: 3.3 }, boughs: 24, clumps: 6, spread: 1.3, cards: 13, size: 1.05, droop: 1.35, gap: .12, clear: 1.2, low: 1.3, lean: .08, moss: .1, lush: .26, limbs: 6, crook: 1.4 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
