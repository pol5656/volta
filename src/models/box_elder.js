// Box elder: a light, quick-growing maple with bright leaves that go pale yellow in October.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'box_elder', name: 'Box elder', about: 'It is a maple, although its leaves look like those of an ash.', kind: 'tree' };
const R = { seed: 431, tiles: ['toothed', 'planeC'], bark: 'ridged', barkTile: 1, tint: [1.3, 1.3, 1], h: 8.5, girth: .14, stem: [2.3, 3.2], crown: { y: 5.6, r: 3.1, up: 2.8, down: 2.3 }, boughs: 17, clumps: 6, spread: 1.3, cards: 11, size: .82, droop: .35, up: .8, gap: .22, clear: 2.5, lean: .1, moss: .1, lush: .22, limbs: 5 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
