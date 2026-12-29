// Service days in Barcelona run until 04:00. Friday's outing continues on Saturday at 01:00.
import { now, hour, weekday } from '../transit/clock.js';

export function schedule(day, h, wet = false) {
  const weekend = day === 0 || day === 6;
  const party = (day === 5 || day === 6) && (h >= 21 || h < 3);
  const open = h >= 8 || h < (party ? 2 : 1);
  const playing = h >= 9 && h < 23;
  const train = (day + Math.floor(h / 2)) % 2 ? 'violin' : 'beat';
  return {
    day, h, party, night: h < 7 || h >= 21,
    metro: playing ? train : null,
    street: !wet && playing ? (train === 'beat' ? 'violin' : 'beat') : null,
    tables: wet || !open ? 0 : party ? 10 : h >= 13 && h < 16 || h >= 19 ? (weekend ? 8 : 6) : 2,
    volleyball: !wet && h >= (weekend ? 9 : 16) && h < 20,
    visit: h >= 9 && h < 20,
    morning: !wet && h >= 6 && h < 10,
  };
}
export function localWeek(rain) { return schedule(weekday(now().day), hour(), rain > .25); }

// One destination per half-day for each group, Monday through Sunday.
export const tours = [
  ['arc', 'born'], ['cathedral', 'arc'], ['born', 'sagrada'], ['arc', 'cathedral'],
  ['sagrada', 'born'], ['cathedral', 'sagrada'], ['born', 'arc'],
];
export const stops = {
  arc: [41.38968, 2.18109], born: [41.38372, 2.18235],
  cathedral: [41.38444, 2.17598], sagrada: [41.40393, 2.17515],
  catalunya: [41.38701, 2.17004], reial: [41.38021, 2.17515],
  port: [41.37951, 2.18638], gracia: [41.40145, 2.15672],
};
export function itinerary(w) {
  const i = (w.day + 6) % 7, later = w.h >= 14 ? 1 : 0;
  return {
    visit: tours[i][later],
    stage: ['catalunya', 'arc', 'born', 'reial', 'cathedral', 'port', 'gracia'][(i + 2 * later) % 7],
    friends: w.party ? (w.day === 5 ? 'reial' : 'gracia') : w.morning ? 'port' : null,
  };
}
