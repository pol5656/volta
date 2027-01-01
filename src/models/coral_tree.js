// Coral tree: a gnarled pale trunk and long red flowers, from May into summer.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'coral_tree', name: 'Coral tree', about: "Its flowers are so heavy with nectar that they are said to weep.", kind: 'tree' };
const R = { seed: 529, tiles: ['lime', 'laurel'], bark: 'ridged', barkTile: 1.1, wood: [.9, .84, .74], tint: [1.02, 1.1, .78], h: 7, girth: .26, stem: [1.5, 2.3], crown: { y: 4.7, r: 3.2, up: 2.4, down: 2 }, boughs: 18, clumps: 6, spread: 1.2, cards: 11, size: .8, droop: .2, up: .8, gap: .2, clear: 2.1, lean: .12, moss: 0, lush: .22, limbs: 6, crook: 2.1, knob: 1.8, bloom: { share: .3, tile: 'bracts', tint: [1.2, .12, .09], size: .8 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
