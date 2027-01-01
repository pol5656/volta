// Pomegranate: a small tangled tree of bright little leaves and waxy red flowers.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'pomegranate', name: 'Pomegranate', about: "The crown on the fruit is what is left of the flower.", kind: 'tree' };
const R = { seed: 537, tiles: ['box', 'birch'], bark: 'ridged', barkTile: .7, tint: [1.2, 1.24, .8], h: 3.8, girth: .08, stem: [.7, 1.3], crown: { y: 2.4, r: 1.6, up: 1.4, down: 1.3 }, boughs: 15, clumps: 6, spread: .75, cards: 11, size: .52, droop: .2, up: .8, gap: .14, clear: .9, lean: .1, moss: 0, lush: .26, limbs: 5, crook: 1.9, bloom: { share: .28, tile: 'blossom', tint: [1.25, .2, .08], size: .7 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
