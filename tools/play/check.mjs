// The sums behind the game, without a browser: the tariff, the chain of tricks, the goals. node tools/play/check.mjs
import assert from 'node:assert/strict'; import { fare, bill } from '../../src/play/fare.js'; import { Score } from '../../src/play/score.js'; import { RUNS, GAPS, SETS } from '../../src/play/spots.js';
// 0.40 for the first half hour, 1.04 for each further one that has begun up to two hours, then 5.75 for each hour that has begun
for (const [min, euros] of [[0, .4], [29, .4], [30, .4], [31, 1.44], [60, 1.44], [61, 2.48], [95, 3.52], [120, 3.52], [121, 9.27], [130, 9.27], [180, 9.27], [181, 15.02]]) assert.equal(fare(min), euros, `${min} minutes`);
assert.equal(fare(31, 15), 16.44); assert.deepEqual(bill(95), [['First 30 minutes', .4], ['3 × 30 minutes more', 3.12]]);
{ const S = new Score(); S.add('high', 'High Hop', 60); S.add('spin', '360', 400); S.add('bars', 'Bar Spin', 200); assert.equal(S.value, 660 * 3); assert.equal(S.bank().points, 1980); assert.equal(S.total, 1980); assert.equal(S.bank(), null); }
{ const S = new Score(); S.add('spin', '360', 400); const d = S.lose(); assert.equal(d.points, 400); assert.equal(S.total, 0); assert.equal(S.items.length, 0); }
{ const S = new Score(), v = [1, 2, 3, 4].map(() => S.add('bars', 'Bar Spin', 200).pts); assert.deepEqual(v, [200, 150, 113, 84]); } // the same again gives less
{ const S = new Score(); let open = 0; S.on(w => open += w === 'special'); for (let i = 0; i < 12; i++) S.add('t' + i, 'x', 1000); assert.equal(open, 1); assert.ok(S.full); S.lose(); assert.ok(!S.full); }
for (const r of RUNS) { assert.equal(r.goals.length, 10, r.id); assert.equal(r.letters.length, 6, r.id); for (const g of r.goals) if (g.k.startsWith('gap:')) assert.ok(GAPS.some(q => 'gap:' + q.id === g.k), g.k); }
assert.equal(new Set(GAPS.map(g => g.id)).size, GAPS.length); assert.ok(GAPS.length >= 10); assert.equal(new Set(SETS.map(s => s.id)).size, SETS.length);
console.log(`good: tariff, chain, special bar, ${RUNS.length} runs of ten goals, ${GAPS.length} gaps, ${SETS.length} things set down`);

// An outing crosses midnight within the same Barcelona service day.
import { schedule, itinerary, localWeek } from '../../src/people/week.js';
import { at, real } from '../../src/transit/clock.js';
import { cue } from '../../src/sound/score.js';
for (const [date, h, place] of [['20261225', 22, 'reial'], ['20261226', 1, 'reial'], ['20261226', 22, 'gracia'], ['20261227', 1, 'gracia'], ['20261227', 22, null]]) {
  at(date, h * 3600);
  assert.equal(itinerary(localWeek(0)).friends, place);
}
real();
assert.equal(schedule(6, 12, true).volleyball, false);
for (let day = 0; day < 7; day++) {
  const w = schedule(day, 17);
  assert.notEqual(w.metro, w.street);
  assert.ok(itinerary(w).visit);
}
const busy = { chase: true, party: true, night: true };
assert.equal(cue(busy, { chase: 'a', party: 'b' }), 'chase');
assert.equal(cue(busy, { jazz: 'c' }), 'jazz');
assert.equal(cue(busy, {}), undefined);
