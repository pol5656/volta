// Horse chestnut: a heavy dome of hand-shaped leaves, set with white candles in April.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'horse_chestnut', name: 'Horse chestnut', about: "The candles turn from yellow to red inside once a bee has been.", kind: 'tree' };
const R = { seed: 523, tiles: ['chestnut'], bark: 'scaly', barkTile: 1, tint: [.9, 1, .74], h: 9.4, girth: .22, stem: [2.2, 3], crown: { y: 6, r: 3.3, up: 3.3, down: 2.7 }, boughs: 21, clumps: 6, spread: 1.25, cards: 13, size: .95, droop: .3, up: .8, gap: .08, clear: 2.5, lean: .03, moss: .1, lush: .2, limbs: 5, bloom: { share: .2, tile: 'panicle', tint: [1.2, 1.16, 1.05], size: .8 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
