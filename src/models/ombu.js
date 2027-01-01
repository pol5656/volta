// Ombú, called bellaombra for its good shade: a swollen foot as wide as a table and a round heavy crown.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'ombu', name: 'Ombú', about: "A giant herb from the pampas: its trunk is soft and holds no rings.", kind: 'tree' };
const R = { seed: 511, tiles: ['laurel', 'lime'], bark: 'smooth', barkTile: 1.6, tint: [.96, 1.06, .74], h: 9.6, girth: .46, stem: [1.5, 2.6], crown: { y: 6, r: 4, up: 3.5, down: 3 }, boughs: 25, clumps: 6, spread: 1.5, cards: 13, size: .95, droop: .25, gap: .1, clear: 2.4, low: 1.4, lean: .06, moss: .05, lush: .18, limbs: 7, crook: 1.6, flare: 3, knob: 1.8 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
