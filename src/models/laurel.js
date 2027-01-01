// Bay laurel grown to a tree: a dark dense egg that begins low on several stems.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'laurel', name: 'Bay laurel', about: "The same leaf that crowned poets goes into the stew.", kind: 'tree' };
const R = { seed: 507, tiles: ['laurel'], bark: 'smooth', barkTile: .8, tint: [.82, .9, .7], h: 6.4, girth: .1, stem: [.8, 1.7], crown: { y: 3.9, r: 1.9, up: 2.6, down: 2.7 }, boughs: 21, clumps: 6, spread: .8, cards: 12, size: .58, droop: -.3, up: 1.1, gap: .07, clear: .9, low: 1.5, lean: .04, moss: 0, lush: .18, thick: .18, limbs: 4 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
