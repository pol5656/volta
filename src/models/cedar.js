// Himalayan cedar: a blue-green tower, wide and drooping below and thin at the top.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'cedar', name: 'Himalayan cedar', about: "The young tips of its branches hang like hands, and the top of the tree bows.", kind: 'tree' };
const R = { seed: 513, tiles: ['pine', 'aleppo'], bark: 'scaly', barkTile: 1.2, tint: [.86, 1.02, .96], h: 14, girth: .26, stem: [1.4, 3.2], pole: 1, crown: { y: 6, r: 3.3, up: 8, down: 4.2 }, boughs: 34, clumps: 6, spread: 1.15, cards: 10, size: .85, droop: .7, gap: .1, clear: 1.6, low: 2.2, lean: .01, moss: 0, lush: .18, thick: .16, flare: .8, knob: .2 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
