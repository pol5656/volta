// Southern magnolia of parks and old villas: a dark shining pyramid with huge white flowers in June.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'magnolia', name: 'Southern magnolia', about: 'A flower as large as a dinner plate, older in design than the bees: beetles carry its pollen.', kind: 'tree' };
const R = { seed: 389, tiles: ['glossy'], bark: 'smooth', barkTile: 1, tint: [.6, .68, .6], h: 9.5, girth: .17, stem: [1.5, 2.6], pole: 1, crown: { y: 5.3, r: 2.8, up: 4, down: 3.5 }, boughs: 23, clumps: 6, spread: 1.15, cards: 11, size: .88, droop: 0, gap: .08, clear: 1.5, low: 1.75, lean: .03, moss: .03, lush: .14, thick: .2, bloom: { share: .07, tile: 'bigflower', tint: [1.2, 1.17, 1.02], size: .8 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
