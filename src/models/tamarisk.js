// Tamarisk of the sea front: a leaning grey trunk, green smoke for leaves, pink spikes in April.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'tamarisk', name: 'Tamarisk', about: 'Salt does not hurt it: it sweats it out through its leaves.', kind: 'tree' };
const R = { seed: 433, tiles: ['heath', 'cypress'], bark: 'ridged', barkTile: .7, tint: [1.35, 1.45, 1.35], h: 4.8, girth: .12, stem: [1.4, 2.1], crown: { y: 3.3, r: 2.1, up: 1.5, down: 1.3 }, boughs: 17, clumps: 6, spread: .9, cards: 12, size: .66, droop: .5, gap: .16, clear: 1.6, lean: .32, moss: 0, lush: .3, limbs: 5, crook: 2, knob: 1.3, bloom: { share: .4, tile: 'panicle', tint: [1.18, .74, .92], size: .85 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
