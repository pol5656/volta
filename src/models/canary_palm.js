// Canary Island date palm: a trunk as thick as a column, and a great ball of a hundred arching leaves. 0: grown, as in parks and along avenues; 1: young, with its leaves still near the ground.
import { palm, stand } from '../green/grow.js';
export const meta = { id: 'canary_palm', name: 'Canary palm', about: 'A red beetle from Asia has killed hundreds of them since 2005. The city gives the others injections.', kind: 'tree' };
const B = { bark: 'scaly', barkTint: [1, .9, .78], bump: .06, droop: 1.15, tint: [.92, 1.04, .9], rings: .22 };
const KINDS = [{ ...B, seed: 449, h: 7.4, girth: .4, foot: .35, lean: .15, barkTile: 1, head: .35, fronds: 84, dead: 12, long: 4.7, skirt: .7, dates: 8 }, { ...B, seed: 457, h: 1.3, girth: .34, foot: .2, lean: .02, barkTile: .9, head: .2, fronds: 46, dead: 4, long: 3.1, skirt: .3 }];
export const green = { variants: 2, make: v => palm(KINDS[v]), pic: true };
export const build = (k, detail) => stand(green, detail);
