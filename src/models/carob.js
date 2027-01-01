// Carob of the dry hillsides: a low twisted trunk under a dark dome of round leathery leaves.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'carob', name: 'Carob', about: "Its seeds all weigh about the same, and gave the carat of the jewellers its name.", kind: 'tree' };
const R = { seed: 503, tiles: ['mastic', 'holm'], bark: 'ridged', barkTile: 1, tint: [.86, .92, .74], h: 6.2, girth: .24, stem: [1, 1.8], crown: { y: 3.9, r: 3.2, up: 2.3, down: 2.2 }, boughs: 23, clumps: 6, spread: 1.15, cards: 13, size: .7, droop: .15, gap: .08, clear: 1.3, low: 1.4, lean: .14, moss: .05, lush: .18, thick: .2, limbs: 6, crook: 2.1, knob: 1.5 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
