// Norfolk Island hibiscus of the sea front: a narrow grey-green cone that minds neither salt nor wind.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'lagunaria', name: 'Norfolk Island hibiscus', about: "Its pods are full of fine hairs that itch: do not open one.", kind: 'tree' };
const R = { seed: 539, tiles: ['holm', 'laurel'], bark: 'ridged', barkTile: .8, tint: [1, 1.1, .96], h: 7.6, girth: .14, stem: [1.5, 2.4], pole: 1, crown: { y: 4.4, r: 1.7, up: 3.3, down: 2.5 }, boughs: 20, clumps: 6, spread: .75, cards: 12, size: .58, droop: .1, gap: .08, clear: 1.6, low: 1.7, lean: .03, moss: 0, lush: .18, thick: .18, flare: .6, knob: .3 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
