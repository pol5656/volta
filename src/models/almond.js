// Almond, left over from the fields on the hills: crooked dark wood, white in February.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'almond', name: 'Almond tree', about: 'Almonds flower in the cold of January and February, and a late frost takes the whole harvest.', kind: 'tree' };
const R = { seed: 367, tiles: ['gum', 'willow'], bark: 'ridged', barkTile: .6, wood: [.66, .6, .56], tint: [1.1, 1.14, .95], h: 4.8, girth: .11, stem: [1.1, 1.8], crown: { y: 3.3, r: 2.1, up: 1.5, down: 1.3 }, boughs: 16, clumps: 6, spread: .9, cards: 13, size: .56, droop: .15, up: 1, gap: .18, clear: 1.5, lean: .18, moss: .1, lush: .28, limbs: 5, crook: 2.4, knob: 1.1, bloom: { share: .5, tile: 'blossom', tint: [1.22, 1.1, 1.12], size: 1 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
