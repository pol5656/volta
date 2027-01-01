// Bird of paradise flower: stiff grey paddles in a clump, orange crests from autumn to spring.
import { shrub, stand } from '../green/grow.js';
export const meta = { id: 'strelitzia', name: 'Bird of paradise', about: 'It opens like a beak, and a bird that stands on it gets pollen on its feet.', kind: 'street' };
const KINDS = [
  { seed: 547, h: 1.15, r: .5, n: 40, size: .8, tiles: ['glossy', 'laurel'], tint: [1.05, 1.1, 1.4], up: 2.4, lobes: 4, thin: .2, bloom: { n: 12, size: .42, tile: 'spikes', tint: [1.6, .55, .02], up: 1 } },
];
export const green = { variants: KINDS.length, make: v => shrub(KINDS[v], v), see: 70, max: 60, maxMid: 260 };
export const build = (k, detail) => stand(green, detail);
