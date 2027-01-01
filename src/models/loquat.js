// Loquat: long ribbed leaves in rosettes, and orange fruit in spring.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'loquat', name: 'Loquat', about: "It flowers in November and its fruit is ripe in May, before any other.", kind: 'tree' };
const R = { seed: 533, tiles: ['glossy', 'laurel'], bark: 'smooth', barkTile: .8, tint: [.8, .88, .68], h: 4.8, girth: .1, stem: [1.3, 2], crown: { y: 3.3, r: 1.9, up: 1.6, down: 1.5 }, boughs: 16, clumps: 6, spread: .85, cards: 12, size: .68, droop: .15, up: .9, gap: .08, clear: 1.6, lean: .05, moss: 0, lush: .18, thick: .18, limbs: 4, fruit: 34, fruitTint: [.95, .5, .08] };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
