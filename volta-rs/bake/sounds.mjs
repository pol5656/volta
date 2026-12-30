// The sounds of the game: all that src/sound/cook.js cooks for the browser, and a few that only the Rust game has.
// A sound file: u32 length, JSON head { sounds: [{ name, rate, ch, n, at, gain, loop }] }, padding to 4, then the numbers as i16, one ear after the other.
import { base } from './shim.mjs';
const { RECIPES, bq, dice } = await import(base + 'src/sound/cook.js');
const TAU = Math.PI * 2, R = 32000, F = sec => new Float32Array(Math.round(sec * R));

/** Something struck: a tone that dies away. */
function hit(d, at, f, dec, a) { for (let i = 0, n = Math.min(d.length - (at * R | 0), dec * R * 7 | 0), p = at * R | 0; i < n; i++) d[p + i] += Math.sin(TAU * f * i / R) * Math.exp(-i / (dec * R)) * a; }
/** A short burst of noise, bright (lp near 1) or dull, with a soft or a hard edge. */
function puff(d, at, len, a, r, lp = .5, att = .0006) { let s = 0; for (let i = 0, n = Math.min(d.length - (at * R | 0), len * R * 6 | 0), p = at * R | 0; i < n; i++) { s += (r() * 2 - 1 - s) * lp; d[p + i] += s * a * Math.exp(-i / (len * R)) * Math.min(1, i / (att * R)); } }
const add = (...l) => l[0][0].map((_, i) => l.reduce((t, [d, g]) => t + d[i] * g, 0));
const lo = (d, f) => bq(d, R, 'lp', f, .7, true), hi = (d, f) => bq(d, R, 'hp', f, .7, true), band = (d, f, q = .7) => bq(d, R, 'bp', f, q, true);
/** Several of a kind, so that no two in a row are the same. */
const many = (name, n, f) => Object.fromEntries(Array.from({ length: n }, (_, k) => [name + k, () => f(k, dice(900 + k * 13 + name.length * 101))]));

const MORE = {
  // ---- underfoot. step* and grit* of the browser are the sole; these are the weight that comes down with it, and the soft grounds
  ...many('weight', 4, (k, r) => { const d = F(.22); hit(d, .001, 74 + r() * 16, .020, 1); hit(d, .002, 138 + r() * 30, .011, .5); puff(d, 0, .012, .9, r, .07, .002); puff(d, .075 + r() * .02, .010, .3, r, .06, .003); return lo(d, 900); }),
  ...many('turf', 6, (k, r) => { const d = F(.38), blades = F(.38), roll = .10 + r() * .03; for (let i = 0; i < 170; i++) { const late = r() < .4, t = late ? roll + r() ** 1.3 * .15 : r() ** 1.2 * .10, a = (late ? .30 : .5) * r() ** 1.4; puff(blades, t, .0015 + r() * .005, a, r, .22 + r() * .3, .0012); } hit(d, .002, 66 + r() * 14, .022, .5); puff(d, 0, .018, .8, r, .05, .004); return add([lo(hi(blades, 380), 5200), 1], [d, .55]); }),
  ...many('sand', 4, (k, r) => { const d = F(.36), g = F(.36); for (let i = 0; i < 260; i++) puff(g, r() ** .8 * .22, .0008 + r() * .0018, .3 * r(), r, .3 + r() * .25); for (let i = 0; i < g.length; i++) { const t = i / R; g[i] *= Math.min(1, t / .03) * Math.exp(-t * 9); } puff(d, 0, .022, .7, r, .05, .006); return add([band(g, 1500, .4), 1.5], [d, .5]); }),
  ...many('puddle', 4, (k, r) => { const d = F(.42); puff(d, .002, .030, .8, r, .35, .006); puff(d, .05 + r() * .03, .045, .35, r, .5, .02); for (let i = 0; i < 16; i++) { const at = .02 + r() ** 1.5 * .28, f = 600 + r() * 1900, n = R * .03 | 0, p = at * R | 0; let ph = 0; for (let j = 0; j < n && p + j < d.length; j++) { ph += TAU * f * (1 + j / n * .5) / R; d[p + j] += Math.sin(ph) * Math.exp(-j / n * 5) * .12 * r(); } } return hi(d, 240); }),
  ...many('plank', 4, (k, r) => { const d = F(.26); for (const [f, t, a] of [[128, .022, 1], [246, .015, .6], [431, .009, .4], [870, .004, .25]]) hit(d, .001, f * (.92 + r() * .16), t, a); puff(d, 0, .002, .6, r, .5); hit(d, .085 + r() * .02, 210 + r() * 60, .008, .3); return d; }), // the floor of a tram or a bus
  // ---- hands, doors, bodies
  ...many('cloth', 3, (k, r) => { const d = F(.24); for (let i = 0; i < d.length; i++) { const t = i / R; d[i] = (r() * 2 - 1) * Math.sin(Math.PI * Math.min(1, t / .2)) ** 2 * (.6 + .4 * Math.sin(t * 190 + k)); } return add([band(d, 1100, .6), 1], [band(d, 420, .7), .8]); }),
  ...many('beat', 3, (k, r) => { const d = F(.16), a = F(.16); for (let i = 0; i < d.length; i++) { const t = i / R; d[i] = (r() * 2 - 1) * Math.exp(-(((t - .035) / .022) ** 2)); a[i] = (r() * 2 - 1) * Math.exp(-(((t - .05) / .014) ** 2)); } return add([band(d, 330 + k * 40, .7), 1.6], [band(a, 1800, .6), .35]); }), // one stroke of a pigeon
  ...many('fall', 3, (k, r) => { const d = F(.5); hit(d, 0, 62 + k * 6, .045, 1.2); hit(d, .001, 118, .022, .6); puff(d, 0, .03, 1.4, r, .10, .001); for (let i = 0; i < 3; i++) { const t = .07 + r() * .16; hit(d, t, 80 + r() * 50, .022, .4 * r()); puff(d, t, .02, .5 * r(), r, .16, .002); } return add([d, 1], [band(d, 1500, .5), .3]); }),
  door: () => { const r = dice(31), d = F(.75); puff(d, 0, .0012, .5, r, .8); hit(d, .001, 1240, .006, .25); for (const [f, t, a] of [[92, .05, 1], [171, .03, .6], [318, .016, .4], [640, .008, .2]]) hit(d, .11, f, t, a); puff(d, .11, .018, 1.1, r, .16); puff(d, .16, .0015, .35, r, .8); hit(d, .16, 1750, .005, .2); return d; },
  cardoor: () => { const r = dice(32), d = F(.6); hit(d, 0, 68, .05, 1.2); hit(d, .001, 127, .03, .7); hit(d, .002, 260, .012, .4); puff(d, 0, .014, 1.2, r, .16); for (const [at, f] of [[.012, 1900], [.03, 2600]]) { puff(d, at, .0012, .5, r, .8); hit(d, at, f, .004, .25); } return d; },
  gate: () => { const r = dice(33), d = F(.7), m = F(.7); for (let i = 0; i < m.length; i++) { const t = i / R; m[i] = (Math.sin(TAU * 146 * t) + .5 * Math.sin(TAU * 293 * t + 1) + (r() - .5) * 1.4) * Math.min(1, t / .04) * Math.max(0, 1 - t / .42); } hit(d, .40, 190, .018, 1); hit(d, .40, 1130, .008, .4); puff(d, .40, .006, .9, r, .4); return add([band(m, 700, .5), .8], [d, 1]); }, // the flaps of a metro gate
  clang: () => { const r = dice(34), d = F(1.3); for (const [f, t, a] of [[212, .10, .6], [487, .20, .8], [811, .16, .7], [1396, .11, .6], [2143, .07, .45], [3391, .035, .3]]) { hit(d, 0, f, t, a); hit(d, 0, f * 1.006, t * .9, a * .6); } puff(d, 0, .004, 1.6, r, .6); hit(d, .19, 640, .03, .25); puff(d, .19, .004, .4, r, .5); return d; }, // a bin or a sign knocked over
  boule: () => { const r = dice(35), d = F(.4); for (const [f, t, a] of [[2150, .035, 1], [3480, .022, .7], [5120, .012, .5]]) hit(d, 0, f, t, a); puff(d, 0, .0008, 1, r, .9); return d; },
  shutter: () => { const r = dice(36), d = F(.22); for (const [at, a] of [[0, .7], [.012, .5], [.085, 1]]) { puff(d, at, .0022, a, r, .75); hit(d, at, 1500 + at * 9000, .004, a * .4); hit(d, at, 420, .006, a * .4); } return d; },
  tap: () => { const d = F(.06); hit(d, 0, 1180, .006, .7); hit(d, 0, 2360, .003, .25); return d; }, // a touch on a menu
  // ---- the metro and the tram
  chime: () => { const d = F(1.9); [[0, 659.3], [.26, 523.3], [.52, 784]].forEach(([at, f]) => { for (const [m, a, t] of [[1, 1, .28], [2, .35, .16], [3, .16, .08], [4.2, .07, .04]]) hit(d, at, f * m, t, a); }); return d; },
  doors: () => { const r = dice(38), d = F(2), m = F(2); for (let k = 0; k < 5; k++) for (const [q, a] of [[1480, 1], [2960, .2]]) for (let i = 0; i < .11 * R; i++) { const u = i / (.11 * R); d[(k * .2 * R | 0) + i] += Math.sin(TAU * q * i / R) * a * Math.min(1, u * 14, (1 - u) * 14) * .4; } for (let i = 0; i < m.length; i++) { const t = i / R - .95; m[i] = t < 0 ? 0 : (r() * 2 - 1) * Math.min(1, t / .06) * Math.max(0, 1 - t / .75); } puff(m, 1.68, .02, 1.6, r, .2); hit(m, 1.68, 84, .04, 1.3); return add([d, .8], [band(m, 1300, .4), .9], [lo(m, 400), .8]); },
  // ---- the sky on a night of fire
  ...many('burst', 3, (k, r) => { const d = F(2.6), c = F(2.6); hit(d, 0, 44 + k * 5, .16, 1.3); puff(d, 0, .11, 2.4, r, .05, .002); puff(d, 0, .012, .9, r, .4); puff(d, .12, .42, .7, r, .03, .05); for (let i = 0; i < 150; i++) puff(c, .25 + r() ** 1.4 * 1.7, .0012 + r() * .002, r() ** 2 * .6, r, .6); return add([d, 1], [hi(c, 900), k === 1 ? .7 : .3]); }),
  whizz: () => { const r = dice(37), d = F(1.1); let p = 0; for (let i = 0; i < d.length; i++) { const t = i / d.length; p += TAU * (900 + 1500 * t) / R; d[i] = (Math.sin(p) * .35 + (r() * 2 - 1) * .5) * Math.sin(Math.PI * t) ** .7; } return band(d, 1900, .5); },
  // ---- between two stations of the radio: hiss, whistles that slide past, a scrap of a voice
  tuning: () => { const r = dice(39), d = F(1.1), n = F(1.1); let p = 0, q = 0, s = 0; for (let i = 0; i < d.length; i++) { const t = i / d.length; p += TAU * (300 + 2600 * Math.abs(Math.sin(t * 5.1 + .4))) / R; q += TAU * (170 + 60 * Math.sin(t * 40)) / R; s += (r() - s) * .0007; n[i] = r() * 2 - 1; d[i] = Math.sin(p) * .16 * Math.sin(Math.PI * t) + Math.max(0, s - .5) * 6 * Math.sign(Math.sin(q)) * .25; } const e = i => Math.min(1, i / (R * .02), (d.length - i) / (R * .25)); return add([d, 1], [band(n, 2300, .35), .8]).map((v, i) => v * e(i)); },
};

export function sounds() {
  const head = [], parts = []; let at = 0;
  const put = (name, rate, ch, loop) => { const n = ch[0].length, top = Math.max(1e-6, ...ch.map(d => d.reduce((m, v) => Math.max(m, Math.abs(v)), 0))), out = new Int16Array(n * ch.length); ch.forEach((d, c) => { for (let i = 0; i < n; i++) out[c * n + i] = Math.round(d[i] / top * 32767); }); head.push({ name, rate, ch: ch.length, n, at, gain: loop ? top : .5, loop }); parts.push(Buffer.from(out.buffer)); at += out.length; };
  for (const [name, f] of Object.entries(RECIPES)) { const g = f(); let q; do q = g.next(); while (!q.done); if (!q.value.room) put(name, q.value.sr, q.value.ch, q.value.loop); } // the Rust game makes its own echoes
  for (const [name, f] of Object.entries(MORE)) { const d = Float32Array.from(f()), e = Math.min(d.length, R * .01 | 0); for (let i = 0; i < e; i++) d[d.length - 1 - i] *= i / e; const old = head.findIndex(h => h.name === name); if (old >= 0) head[old].name = name + '-web'; put(name, R, [d], false); }
  let h = Buffer.from(JSON.stringify({ sounds: head })); h = Buffer.concat([h, Buffer.alloc((4 - h.length % 4) % 4, 32)]); const l = Buffer.alloc(4); l.writeUInt32LE(h.length); return Buffer.concat([l, h, ...parts]);
}
