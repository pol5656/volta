// Silk floss tree: a green swollen trunk full of thorns, and pink lilies all over the crown in September and October.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'silk_floss', name: 'Silk floss tree', about: 'Thick thorns guard the trunk, and the seeds fly in balls of silk once used to fill pillows.', kind: 'tree' };
const R = { seed: 401, tiles: ['chestnut'], bark: 'smooth', barkTile: 1.1, wood: [.74, .88, .6], tint: [1.15, 1.2, .95], h: 10.5, girth: .36, stem: [3, 4.4], crown: { y: 7.3, r: 3.7, up: 3.1, down: 2.4 }, boughs: 18, clumps: 6, spread: 1.4, cards: 11, size: .82, droop: .15, up: .8, gap: .24, clear: 3.2, lean: .05, moss: 0, lush: .24, limbs: 5, flare: 1.3, knob: 1.1, bloom: { share: .42, tile: 'bigflower', tint: [1.3, .62, .92], size: .85 } };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
