// Honey locust: flat light layers of tiny leaves, gold in autumn.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'honey_locust', name: 'Honey locust', about: "In the wild its trunk carries thorns as long as a hand; those in the street were bred without.", kind: 'tree' };
const R = { seed: 521, tiles: ['feathers'], bark: 'ridged', barkTile: 1, tint: [1.16, 1.2, .78], h: 9.4, girth: .15, stem: [2.6, 3.6], crown: { y: 6.5, r: 3.4, up: 2.9, down: 2.3 }, boughs: 18, clumps: 6, spread: 1.35, cards: 10, size: .78, droop: .15, up: 1, gap: .3, clear: 2.9, lean: .07, moss: .05, lush: .26, limbs: 5, crook: 1.3 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
