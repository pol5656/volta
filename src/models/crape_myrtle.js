// Crape myrtle: a small vase with polished bark, crinkled pink from July to September.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'crape_myrtle', name: 'Crape myrtle', about: 'Its trunk is so smooth that the Japanese call it the tree where monkeys slip.', kind: 'tree' };
const R = { seed: 379, tiles: ['box'], bark: 'smooth', barkTile: .9, wood: [1.2, 1.02, .86], tint: [1.25, 1.35, 1], h: 4.6, girth: .07, stem: [1.5, 1.9], crown: { y: 3.3, r: 1.5, up: 1.4, down: 1.1 }, boughs: 15, clumps: 6, spread: .7, cards: 12, size: .48, droop: .1, up: 1.5, gap: .1, clear: 1.7, lean: .05, moss: 0, lush: .24, limbs: 6, knob: .2, flare: .3, bloom: { share: .34, tile: 'panicle', tint: [1.3, .46, .82], size: 1.15 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
