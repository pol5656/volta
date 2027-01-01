// False acacia: deep furrowed bark, airy feathers of round leaflets, and white bunches that hang in the first days of May.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'robinia', name: 'False acacia', about: 'The flowers are good to eat, fried in batter. The rest of the tree is poisonous.', kind: 'tree' };
const R = { seed: 311, tiles: ['feathers'], bark: 'ridged', barkTile: 1.1, tint: [1.12, 1.1, .9], h: 10, girth: .16, stem: [2.7, 4], crown: { y: 6.6, r: 3.1, up: 3.6, down: 2.8 }, boughs: 18, clumps: 6, spread: 1.3, cards: 11, size: .85, droop: .45, up: 1, gap: .3, clear: 3, lean: .07, moss: .05, lush: .24, limbs: 4, crook: 1.6, bloom: { share: .2, tile: 'panicle', tint: [1.15, 1.12, .95], size: .8 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
