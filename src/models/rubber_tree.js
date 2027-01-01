// Rubber tree, the largest shade of old gardens and squares: a grey fluted trunk and a dome of thick shining leaves.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'rubber_tree', name: 'Rubber tree', about: 'At home in India its branches let down roots that become new trunks.', kind: 'tree' };
const R = { seed: 409, tiles: ['glossy', 'laurel'], bark: 'smooth', barkTile: 1.5, tint: [.68, .76, .66], h: 13, girth: .46, stem: [2, 3.6], crown: { y: 8, r: 5.2, up: 4.8, down: 4 }, boughs: 27, clumps: 6, spread: 1.9, cards: 13, size: 1.05, droop: .1, gap: .1, clear: 2.8, low: 1.6, lean: .06, moss: .05, lush: .12, thick: .2, limbs: 7, crook: 1.6, flare: 2.2, knob: 1.2 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
