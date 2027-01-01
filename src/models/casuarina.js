// River she-oak from Australia: tall, thin and grey-green, with drooping hair that hisses in the wind.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'casuarina', name: 'River she-oak', about: "What look like needles are green twigs; the leaves are tiny teeth around them.", kind: 'tree' };
const R = { seed: 509, tiles: ['heath', 'pine'], bark: 'ridged', barkTile: 1, tint: [.95, 1.06, .92], h: 13, girth: .2, stem: [2.6, 4.2], pole: 1, crown: { y: 8, r: 2.5, up: 5, down: 4.4 }, boughs: 26, clumps: 6, spread: 1, cards: 12, size: .95, droop: 1, gap: .2, clear: 2.8, low: 1.5, lean: .04, moss: 0, lush: .2, flare: .6, knob: .3 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
