// Fig tree: many smooth grey stems from the ground and big lobed leaves.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'fig_tree', name: 'Fig tree', about: "It comes up by itself in old walls and along the railway.", kind: 'tree' };
const R = { seed: 531, tiles: ['planeA'], bark: 'smooth', barkTile: 1, tint: [.84, .98, .68], h: 4.6, girth: .12, stem: [.6, 1.3], crown: { y: 2.8, r: 2.4, up: 1.7, down: 1.7 }, boughs: 16, clumps: 6, spread: 1, cards: 11, size: .85, droop: .25, up: .8, gap: .14, clear: .9, lean: .16, moss: 0, lush: .22, limbs: 6, crook: 1.8 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
