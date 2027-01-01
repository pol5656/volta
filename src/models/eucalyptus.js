// Eucalyptus: a tall pale trunk that sheds its bark, and grey sickle leaves that hang and never stop moving.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'eucalyptus', name: 'Eucalyptus', about: 'It was planted to drink marshes dry, and the grey koala eats nothing else.', kind: 'tree' };
const R = { seed: 419, tiles: ['gum'], bark: 'plane', barkTile: 1.6, wood: [1.1, 1.04, .98], tint: [1, 1.04, 1.1], h: 17, girth: .28, stem: [5, 8.5], crown: { y: 12, r: 3.9, up: 4.9, down: 4.4 }, boughs: 20, clumps: 6, spread: 1.5, cards: 9, size: .8, droop: .5, up: 1.3, gap: .28, clear: 5.4, low: 1.5, lean: .14, moss: 0, lush: .26, limbs: 5, crook: 1.5, hang: 1.35 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
