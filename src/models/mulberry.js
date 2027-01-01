// White mulberry: a short thick trunk, a dense round head of broad shining leaves.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'mulberry', name: 'White mulberry', about: "Children took its leaves home in shoe boxes, to feed silkworms.", kind: 'tree' };
const R = { seed: 501, tiles: ['lime', 'cherry'], bark: 'ridged', barkTile: 1, tint: [1.02, 1.12, .8], h: 7.4, girth: .19, stem: [2, 2.8], crown: { y: 5, r: 3, up: 2.5, down: 2 }, boughs: 20, clumps: 6, spread: 1.15, cards: 13, size: .82, droop: .35, gap: .12, clear: 2.3, lean: .06, moss: .05, lush: .22, limbs: 6, crook: 1.5, knob: 1.4 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
