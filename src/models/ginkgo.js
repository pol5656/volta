// Ginkgo: a narrow upright tree with small fans, for two weeks of November the yellowest thing in the city.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'ginkgo', name: 'Ginkgo', about: 'Ginkgos stood here before there were flowers, and dropped their leaves on dinosaurs.', kind: 'tree' };
const R = { seed: 383, tiles: ['ginkgo'], bark: 'ridged', barkTile: 1.1, tint: [1, 1.02, .9], h: 10.5, girth: .13, stem: [2.5, 3.6], pole: 1, crown: { y: 6.2, r: 2, up: 4.1, down: 3 }, boughs: 20, clumps: 6, spread: .95, cards: 13, size: .68, droop: .05, up: 1, gap: .24, clear: 2.6, low: 1.6, lean: .02, moss: .03, lush: .24 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
