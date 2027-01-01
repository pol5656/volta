// Silky oak: tall and narrow, fern leaves with silver backs, orange combs in May.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'grevillea', name: 'Silky oak', about: 'Its flowers hold so much nectar that children in Australia drink it.', kind: 'tree' };
const R = { seed: 439, tiles: ['feathers'], bark: 'ridged', barkTile: 1, tint: [.95, .98, 1.15], h: 12, girth: .16, stem: [2.8, 4.4], pole: 1, crown: { y: 7.6, r: 2.3, up: 4.3, down: 3.7 }, boughs: 21, clumps: 6, spread: 1, cards: 11, size: .76, droop: .15, up: .9, gap: .2, clear: 3, low: 1.6, lean: .03, moss: 0, lush: .22, bloom: { share: .16, tile: 'spikes', tint: [1.5, .62, .05], size: .7 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
