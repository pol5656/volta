// Siberian elm: a wide loose crown of many small leaves on thin hanging twigs.
import { tree, stand } from '../green/grow.js';
export const meta = { id: 'elm', name: 'Siberian elm', about: 'Planted when a disease killed the old elms, because this one from Asia can live with it.', kind: 'tree' };
const R = { seed: 331, tiles: ['birch', 'cherry'], bark: 'ridged', barkTile: 1.2, tint: [1.06, 1.1, .9], h: 11.5, girth: .2, stem: [2.8, 4.2], crown: { y: 7.4, r: 4, up: 4, down: 3.6 }, boughs: 21, clumps: 6, spread: 1.6, cards: 13, size: .85, droop: .6, up: .9, gap: .24, clear: 2.9, lean: .07, moss: .1, limbs: 5, crook: 1.3 };
export const green = { make: () => tree(R), pic: true };
export const build = (k, detail) => stand(green, detail);
