// Narrow-leaved ash: an airy upright crown of fine leaves.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'ash', name: 'Ash', about: "Handles of tools and oars were made of its wood, which bends before it breaks.", kind: 'tree' };
const R = { seed: 519, tiles: ['feathers', 'tall'], bark: 'ridged', barkTile: 1, tint: [.92, 1.02, .8], h: 10, girth: .16, stem: [2.6, 3.8], crown: { y: 6.6, r: 2.8, up: 3.6, down: 3 }, boughs: 20, clumps: 6, spread: 1.15, cards: 11, size: .8, droop: .35, up: 1, gap: .2, clear: 2.8, lean: .04, moss: .1, lush: .2, limbs: 5 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
