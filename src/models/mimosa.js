// Silver wattle: grey-green feathers that vanish under yellow powder puffs in February.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'mimosa', name: 'Mimosa', about: 'It comes from Australia and still keeps the seasons of home: it flowers in our winter.', kind: 'tree' };
const R = { seed: 397, tiles: ['feather'], bark: 'smooth', barkTile: .9, wood: [.8, .84, .74], tint: [1.02, 1.1, 1.35], h: 7, girth: .11, stem: [1.5, 2.6], crown: { y: 4.7, r: 2.6, up: 2.3, down: 2.1 }, boughs: 18, clumps: 6, spread: 1.05, cards: 12, size: .74, droop: .35, gap: .16, clear: 1.8, lean: .15, moss: 0, lush: .24, limbs: 5, bloom: { share: .42, tile: 'panicle', tint: [1.45, 1.06, .06], size: .9 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
