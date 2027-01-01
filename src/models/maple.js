// Maple: a round even crown that turns clear yellow.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'maple', name: 'Maple', about: "Its seeds fly with one wing, spinning like a propeller.", kind: 'tree' };
const R = { seed: 517, tiles: ['planeB', 'planeC'], bark: 'ridged', barkTile: .9, tint: [1, 1.12, .84], h: 8, girth: .14, stem: [2.2, 3], crown: { y: 5.4, r: 2.6, up: 2.8, down: 2.3 }, boughs: 19, clumps: 6, spread: 1.05, cards: 12, size: .68, droop: .2, up: .9, gap: .14, clear: 2.3, lean: .03, moss: .1, lush: .22, limbs: 5 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
