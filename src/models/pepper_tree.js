// Pepper tree from Peru: a knotted trunk and green curtains that sweep the ground, evergreen.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'pepper_tree', name: 'Pepper tree', about: 'Its pink berries are sold as pepper, though it is a cousin of the mango.', kind: 'tree' };
const R = { seed: 421, tiles: ['willow'], bark: 'ridged', barkTile: .9, tint: [1.02, 1.1, .8], h: 7.4, girth: .24, stem: [1.9, 2.8], crown: { y: 5.2, r: 3.3, up: 2.1, down: 1.8 }, boughs: 18, clumps: 6, spread: 1.15, cards: 9, size: .7, droop: .7, gap: .12, clear: 2.5, low: 1.4, lean: .15, moss: .1, lush: .24, limbs: 5, crook: 2, knob: 1.5, hang: 1.8, flare: 1.5 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
