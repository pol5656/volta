// Sweetgum: a neat cone of star-shaped leaves, the reddest tree of the autumn.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'sweetgum', name: 'Sweetgum', about: "It can be yellow, orange, red and purple on the same day.", kind: 'tree' };
const R = { seed: 527, tiles: ['planeC', 'planeB'], bark: 'ridged', barkTile: 1, tint: [.9, 1.06, .78], h: 9.6, girth: .15, stem: [2, 3], pole: 1, crown: { y: 5.4, r: 2.3, up: 4.3, down: 2.9 }, boughs: 22, clumps: 6, spread: .95, cards: 11, size: .66, droop: .2, gap: .14, clear: 2.1, low: 1.7, lean: .02, moss: .05, lush: .22, flare: .8, knob: .3 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
