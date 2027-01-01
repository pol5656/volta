// What the gardeners set out between two summers, in the soil where flower_bed stands from May to October. 0 and 1: pansies and cyclamens for the winter; 2 and 3: tulips and marguerites for the spring.
import { Green, TILE, stand } from '../green/grow.js';
export const meta = { id: 'bedding', name: 'Winter and spring beds', about: 'Pansies may freeze at night and flower on at noon.', kind: 'street' };
const COL = [[[.5, .2, 1.1], [1.35, 1, .1], [1.1, 1.05, 1.05]], [[1.2, .2, .55], [1.15, 1.05, 1.1], [1.1, .5, .8]], [[1.35, .1, .05], [1.35, .95, .08], [1.3, .4, .5]], [[1.15, 1.13, 1.05], [1.3, .55, .75], [1.3, 1, .25]]];
const make = v => { const b = new Green(587 + v), L = 4.4, W = 1.9, C = COL[v], late = v > 1, S = (L - W) / 2; for (const s of [-1, 0, 1]) b.turn([[W / 2 * .97, .015], [W / 2 * .93, .06], [W * .34, .11], [.001, .14]], s * S, 0, 0, [.05, .032, .02], { seg: 18, foot: 1 });
  for (let i = 0; i < 380; i++) { const x = b.r(-L / 2, L / 2), z = b.r(-W / 2, W / 2), k = Math.hypot(Math.max(0, Math.abs(x) - S), z) / (W / 2); if (k > .92) continue; const c = C[k < .36 ? 2 : k < .68 ? 0 : 1], h = (late ? .44 : .2) * b.r(.8, 1.2) * (1.15 - k * .3), a = b.r(0, 6.283), w = b.r(-.1, .1); b.card([x, .05, z], [Math.cos(a) * .25, 1, Math.sin(a) * .25], [Math.cos(a), .5, Math.sin(a)], h, { tile: late ? TILE.tall : TILE.ivy, n: [Math.cos(a) * .3, 1, Math.sin(a) * .3], tint: [.95, 1.05, .9], sky: .55, sway: .2 });
    b.card([x - .08, h * .78, z], [Math.cos(a), .35, Math.sin(a)], [b.r(-.4, .4), 1, b.r(-.4, .4)], b.r(.16, .26), { tile: v === 3 ? TILE.daisies : TILE.bigflower, n: [0, 1, 0], tint: c.map(q => q * (1 + w)), sky: 1, sway: .22 }); }
  return b.done({ h: .5, girth: .8 }); };
export const green = { variants: 4, make, see: 90, max: 16, maxMid: 60, shadow: false };
export const build = (k, detail) => stand(green, detail);
