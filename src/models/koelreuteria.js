// Golden rain tree: a low round crown, yellow sprays in June, leaves that turn orange.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'koelreuteria', name: 'Golden rain tree', about: 'After the yellow flowers come seed cases like small paper lanterns.', kind: 'tree' };
const R = { seed: 317, tiles: ['toothed'], bark: 'ridged', barkTile: 1, tint: [1.15, 1.12, .95], h: 7.6, girth: .12, stem: [2.3, 3], crown: { y: 5.1, r: 2.9, up: 2.5, down: 2 }, boughs: 17, clumps: 6, spread: 1.15, cards: 10, size: .8, droop: .3, gap: .2, clear: 2.4, lean: .06, moss: .05, lush: .2, limbs: 5, bloom: { share: .24, tile: 'panicle', tint: [1.35, 1, .12], size: .9 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
