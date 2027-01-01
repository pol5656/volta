// Glossy privet grown as a street tree: a dense dark ball, cream sprays in June.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'privet_tree', name: 'Glossy privet', about: 'In June the whole street smells of it. In winter the blackbirds eat its berries.', kind: 'tree' };
const R = { seed: 337, tiles: ['laurel'], bark: 'smooth', barkTile: .8, tint: [.92, .98, .9], h: 6.4, girth: .1, stem: [2.1, 2.7], crown: { y: 4.4, r: 2, up: 2, down: 1.7 }, boughs: 17, clumps: 6, spread: .85, cards: 11, size: .6, droop: .15, gap: .1, clear: 2.3, low: 1.6, lean: .05, moss: .05, lush: .14, thick: .24, limbs: 5, bloom: { share: .2, tile: 'panicle', tint: [1.1, 1.08, .86], size: .85 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
