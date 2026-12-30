// Runs the browser game's own model code once, in Node, and writes what it draws as plain numbers for the Rust game.
//   node volta-rs/bake/bake.mjs            everything, in parallel
//   node volta-rs/bake/bake.mjs small      only one part: small, people, rigs, walls, icons, marks, city, trains, boats, bird, talks
// A mesh file: u32 length, JSON head { meshes: [{ name, vo, vn, io, in, r, h, leaf }] }, padding to 4, vertices, indices (u32).
// Vertex, 24 bytes: position f32x3, normal i8x3 + material u8, colour u8x4 (square root of linear light; a = sky or gloss), uv u16x2.
import { root, base, decode } from './shim.mjs';
import fs from 'node:fs'; import { spawn } from 'node:child_process';
const OUT = root + 'volta-rs/assets/', job = process.argv[2], [shard, of] = (process.argv[3] || '0/1').split('/').map(Number);
if (!job) {
  fs.mkdirSync(OUT + 'marks', { recursive: true }); const t = Date.now();
  const run = (...a) => new Promise((ok, no) => spawn(process.execPath, [import.meta.filename, ...a], { stdio: 'inherit' }).on('exit', c => c ? no(new Error(a.join(' ') + ' failed')) : ok()));
  await Promise.all([...[0, 1, 2, 3, 4, 5].map(i => run('small', i + '/6')), run('people'), run('rigs'), run('walls'), run('icons'), run('city'), run('trains'), run('bird'), run('talks'), ...[0, 1, 2, 3].map(i => run('boats', i + '/4')), ...[0, 1, 2, 3, 4, 5].map(i => run('marks', i + '/6'))]);
  console.log('baked in', ((Date.now() - t) / 1000).toFixed(1), 's'); process.exit(0);
}
fs.mkdirSync(OUT + 'marks', { recursive: true });
const THREE = await import(base + 'node_modules/three/build/three.module.js'), K = await import(base + 'src/kit.js'), { CAT } = await import(base + 'src/models/index.js');

// what the shader does with a surface: see `material` in src/shader.wgsl
const MAT = { matte: 0, cloth: 0, plain: 0, leather: 0, flesh: 0, rubber: 0, timber: 0, canvas: 0, teak: 0, stone: 1, brick: 1, paint: 2, hull: 2, gel: 2, metal: 3, gold: 3, chrome: 3, glass: 4, window: 4, pane: 4, curtain: 4, clear: 4, glow: 5, signal: 6, roof: 7, water: 8, car: 9, tint: 9, extra: 0 };
class Pool {
  constructor() { this.n = 0; this.cap = 1 << 16; this.f = new Float32Array(this.cap * 6); this.u = new Uint32Array(this.f.buffer); this.ix = []; this.ni = 0; this.head = []; }
  grow() { this.cap *= 2; const f = new Float32Array(this.cap * 6); f.set(this.f); this.f = f; this.u = new Uint32Array(f.buffer); }
  open(name) { this.cur = { name, vo: this.n, io: this.ni, r: 0, h: 0, lo: [1e9, 1e9, 1e9], hi: [-1e9, -1e9, -1e9] }; this.map = new Map(); this.head.push(this.cur); }
  v(x, y, z, nx, ny, nz, m, r, g, b, a, uu = 0, vv = 0) {
    if (this.n === this.cap) this.grow(); const o = this.n * 6, { f, u } = this, B = q => Math.max(-127, Math.min(127, Math.round(q * 127))) & 255, C = q => Math.round(Math.sqrt(Math.max(0, Math.min(1, q))) * 255);
    f[o] = x; f[o + 1] = y; f[o + 2] = z; u[o + 3] = (B(nx) | B(ny) << 8 | B(nz) << 16 | m << 24) >>> 0; u[o + 4] = (C(r) | C(g) << 8 | C(b) << 16 | Math.round(Math.max(0, Math.min(1, a)) * 255) << 24) >>> 0; u[o + 5] = (Math.round(Math.max(0, Math.min(1, uu)) * 65535) | Math.round(Math.max(0, Math.min(1, vv)) * 65535) << 16) >>> 0;
    let h = 2166136261; for (let i = 0; i < 6; i++) h = Math.imul(h ^ u[o + i], 16777619) ^ (h >>> 15); let i = this.map.get(h); if (i !== undefined) { const p = i * 6; let same = true; for (let k = 0; k < 6; k++) if (u[p + k] !== u[o + k]) { same = false; break; } if (same) { this.push(i - this.cur.vo); return; } } else this.map.set(h, this.n);
    const c = this.cur; c.lo[0] = Math.min(c.lo[0], x); c.lo[1] = Math.min(c.lo[1], y); c.lo[2] = Math.min(c.lo[2], z); c.hi[0] = Math.max(c.hi[0], x); c.hi[1] = Math.max(c.hi[1], y); c.hi[2] = Math.max(c.hi[2], z); this.push(this.n++ - c.vo);
  }
  push(i) { if (this.ni % 65536 === 0) this.ix.push(new Uint32Array(65536)); this.ix.at(-1)[this.ni++ % 65536] = i; }
  close() { const c = this.cur; c.vn = this.n - c.vo; c.in = this.ni - c.io; if (!c.in) { this.head.pop(); return; } c.h = c.hi[1]; c.r = Math.max(...[0, 2].flatMap(k => [Math.abs(c.lo[k]), Math.abs(c.hi[k])])) * 1.42; }
  save(file, more = {}) {
    let h = JSON.stringify({ ...more, vertices: this.n, indices: this.ni, meshes: this.head }); while ((Buffer.byteLength(h) + 4) % 4) h += ' '; const hb = Buffer.from(h), n = Buffer.alloc(4); n.writeUInt32LE(hb.length);
    const ix = new Uint32Array(this.ni); this.ix.forEach((b, i) => ix.set(i === this.ix.length - 1 ? b.subarray(0, this.ni - i * 65536) : b, i * 65536));
    fs.writeFileSync(file, Buffer.concat([n, hb, Buffer.from(this.f.buffer, 0, this.n * 24), Buffer.from(ix.buffer)])); return this;
  }
}
const pics = new Map();
/** The dots of a material's picture, if it came from a file; a picture painted on a canvas is not here. */
function picture(m) { const im = m.map?.image; if (!im) return null; if (!pics.has(im)) pics.set(im, im.pixels ? { w: im.width, h: im.height, d: im.pixels } : im.data ? { w: im.width, h: im.height, d: im.data } : im.pic?.pixels ? { w: im.pic.width, h: im.pic.height, d: im.pic.pixels } : null); return pics.get(im); }
const lin = v => { v /= 255; return v < .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4; };
/** A painted livery that only a canvas knows: what colour stands for it. */
const LIVERY = { tmb_bus: [.62, .02, .03], tmb_bus_long: [.62, .02, .03], amb_bus: [.75, .55, .02], bus_turistic: [.05, .3, .55], aerobus: [.05, .25, .55] };
function skeleton(c) { const root = new THREE.Object3D(), J = { root }; for (const [n, j] of Object.entries(c.joints)) if (n !== 'root') { const o = J[n] = new THREE.Object3D(); o.position.set(...j.at); if (j.rot) o.rotation.set(...j.rot); } for (const [n, j] of Object.entries(c.joints)) if (n !== 'root') (J[j.parent] || root).add(J[n]); return { root, J }; }
/** Materials that paint themselves in the shader: about what comes out. Those of monument/stone.js keep their colour in aC. */
const PAINTED = { 'amatller-skin': [.56, .47, .33], vela: [.30, .38, .43], 'norrsken skin': [.42, .37, .31], 'port lattice': [.7, .68, .62] };
/** The ground colour of a stone of monument/stone.js, read from what it would send to its shader; aC only tints it. */
const grounds = new Map();
function ground(m) { if (!grounds.has(m)) { const s = { uniforms: {}, vertexShader: '', fragmentShader: '' }; try { m.onBeforeCompile(s, null); } catch { /* the colours were set before it needed the renderer */ } const a = s.uniforms.mA?.value, b = s.uniforms.mB?.value; grounds.set(m, a?.isColor && b?.isColor ? [(a.r + b.r) / 2, (a.g + b.g) / 2, (a.b + b.b) / 2] : a && b ? [(a.x + b.x) / 2, (a.y + b.y) / 2, (a.z + b.z) / 2] : (console.log('no ground colour', m.name), [.4, .35, .27])); } return grounds.get(m); }
/** Adds a compiled model to the open mesh. pose(J) moves its joints first; only(joint) picks some of them. */
function add(P, c, { pose, only, local, id = c.id } = {}) {
  const { root, J } = skeleton(c); pose?.(J); root.updateMatrixWorld(true); const p = new THREE.Vector3(), n = new THREE.Vector3(), N = new THREE.Matrix3(), I4 = new THREE.Matrix4();
  for (const part of c.list) {
    if (only && !only(part.joint)) continue; const g = part.geo, A = g.attributes, m = part.mat, M = local ? I4 : (J[part.joint] || root).matrixWorld; if (!A.position || !A.normal) continue; N.getNormalMatrix(M);
    const green = m.name === 'green', x = part.slot === 'extra', map = x && !green ? picture(m) : null, painted = x && m.map && !map && !green; if (painted && (m.alphaTest > 0 || m.transparent)) continue; if (x && m.transparent && m.opacity < .1) continue;
    const base = x && !green ? m.color || new THREE.Color(1, 1, 1) : new THREE.Color(1, 1, 1), own = LIVERY[id], vc = A.color && (!x || m.vertexColors), flat = (x && PAINTED[m.name]) || (painted ? own || [.55, .55, .52] : null), aC = x && !A.color && A.aC, G = aC && ground(m); let mat = MAT[part.slot] ?? 0; if (x) mat = /sagrada/.test(m.name) ? 1 : m.metalness > .6 ? 3 : m.transparent ? 4 : /skin|stone|plain|site|scan/.test(m.name) ? 1 : m.roughness < .25 ? 2 : 0;
    if (x && part.tint) mat = 9; const ix = g.index, count = Math.min(ix ? ix.count : A.position.count, g.drawRange.count), cut = m.alphaTest > 0 && map;
    for (let q = g.drawRange.start; q + 2 < g.drawRange.start + count; q += 3) {
      const T = [0, 1, 2].map(k => ix ? ix.getX(q + k) : q + k);
      if (part.slot === 'clear' && A.color.getX(T[0]) + A.color.getY(T[0]) + A.color.getZ(T[0]) < .0005) continue; // a soft shadow, not glass
      if (cut) { let see = 0; for (const i of T) see = Math.max(see, map.d[(Math.min(map.h - 1, Math.floor((A.uv.getY(i) % 1 + 1) % 1 * map.h)) * map.w + Math.min(map.w - 1, Math.floor((A.uv.getX(i) % 1 + 1) % 1 * map.w))) * 4 + 3]); if (see < 60) continue; }
      for (const i of T) {
        p.fromBufferAttribute(A.position, i).applyMatrix4(M); n.fromBufferAttribute(A.normal, i).applyMatrix3(N).normalize(); let r = base.r, gg = base.g, b = base.b, a = 1, uu = 0, vv = 0;
        if (green) { const kind = A.aG.getX(i); mat = kind < .5 ? 10 : kind < 6.5 ? 11 : kind < 7.5 ? 0 : 12; r = A.aT.getX(i) ** 2 * 2; gg = A.aT.getY(i) ** 2 * 2; b = A.aT.getZ(i) ** 2 * 2; a = A.aT.getW(i); uu = A.uv.getX(i); vv = A.uv.getY(i); const s = kind < .5 ? .5 : 1; r *= s; gg *= s; b *= s; }
        else { if (vc) { r *= A.color.getX(i); gg *= A.color.getY(i); b *= A.color.getZ(i); } if (aC) { r = G[0] * aC.getX(i) ** 2.2; gg = G[1] * aC.getY(i) ** 2.2; b = G[2] * aC.getZ(i) ** 2.2; } if (flat) { r = flat[0]; gg = flat[1]; b = flat[2]; }
          if (map && A.uv) { const U = A.uv.getX(i), V = A.uv.getY(i), fy = m.map.flipY !== false && m.map.isCanvasTexture ? 1 - V : V, o = (Math.min(map.h - 1, Math.floor((fy % 1 + 1) % 1 * map.h)) * map.w + Math.min(map.w - 1, Math.floor((U % 1 + 1) % 1 * map.w))) * 4, k = [lin(map.d[o]), lin(map.d[o + 1]), lin(map.d[o + 2])];
            if (/^person:/.test(m.name)) { const t = m.normalMap.image, u = (Math.min(t.height - 1, Math.floor(V * t.height)) * t.width + Math.min(t.width - 1, Math.floor(U * t.width))) * 4, w = t.data[u + 3] / 255; r = k[0] * (1 + (r - 1) * w); gg = k[1] * (1 + (gg - 1) * w); b = k[2] * (1 + (b - 1) * w); } else { r *= k[0]; gg *= k[1]; b *= k[2]; } } }
        P.v(p.x, p.y, p.z, n.x, n.y, n.z, mat, r, gg, b, a, uu, vv);
      }
    }
  }
}
const say = (...a) => console.log(`[${job}${of > 1 ? ' ' + shard : ''}]`, ...a), size = f => (fs.statSync(f).size / 1e6).toFixed(1) + ' MB';

if (job === 'small') {
  const { loadArt } = await import(base + 'src/art/library.js'); await loadArt().catch(e => say('art:', e.message));
  await (await import(base + 'src/green/mat.js')).load();
  const { KINDS } = await import(base + 'src/clutter/index.js'), { KINDS: TREES, PLANTS, SIZE } = await import(base + 'src/green/place.js'), P = new Pool(), no = []; let turn = 0; const mine = () => turn++ % of === shard, t0 = Date.now(), slow = [];
  const compile = (m, d) => { const t = Date.now(); return Promise.race([K.compile(m, d), new Promise((_, r) => setTimeout(r, 8000, new Error('took too long')))]).finally(() => { if (Date.now() - t > 1500) slow.push(m.meta?.id + '/' + d + ' ' + (Date.now() - t) + ' ms'); }); };
  const both = async (name, mod) => { for (const d of [0, 1]) try { const c = await compile(mod, d); if (c.list.length > 1 && c.list.every(p => p.mat.name === 'green')) for (const [i, p] of c.list.entries()) { P.open(`${name}/${i}/${d}`); add(P, { ...c, list: [p] }); P.close(); } else { P.open(`${name}/${d}`); add(P, c); P.close(); } } catch (e) { no.push(`${name}/${d}: ${e.message.slice(0, 60)}`); } };
  for (const m of Object.values(CAT)) if (m.meta && ['vehicle', 'street', 'animal'].includes(m.meta.kind) && !m.green && mine()) await both(m.meta.id, m);
  const plants = new Set([...['aleppo_pine', 'wood_oak', 'arbutus', 'olive_tree', 'scrub', 'wild_grass', 'garrigue', 'agave', 'prickly_pear', 'hill_stones'], ...TREES, ...PLANTS.filter(Boolean), 'tree_pit/0', 'tree_pit/1', 'tree_pit/2'].map(k => k.split('/')[0]));
  for (const id of plants) { const m = CAT[id]; if (!m || !mine()) continue; if (!m.green) { await both(id, m); continue; }
    Array.from({ length: m.green.variants || 1 }, (_, v) => m.green.make(v)).forEach((g, v) => { for (const d of [0, 1]) { P.open(`${id}/${v}/${d}`); const u = g.userData, G = g.clone(); const w = d ? u.b : u.a; if (w) G.setDrawRange(w[0], w[1]); add(P, { id, joints: { root: {} }, list: [{ joint: 'root', slot: 'extra', geo: G, mat: { name: 'green' } }] }); P.close(); } }); }
  for (const Q of Object.values(KINDS)) for (let v = 0; v < Q.n; v++) if (mine()) for (const d of [0, 1]) try { const c = await compile({ meta: { id: Q.id, kind: 'street' }, build: k => Q.build(k, !!d, v) }, d); P.open(`${Q.id}/${v}/${d}`); add(P, c); P.close(); } catch (e) { no.push(`${Q.id}/${v}/${d}: ${e.message.slice(0, 60)}`); }
  // the bike that is ridden: the frame with its wheels, and what turns with the bars
  if (shard === 0) { const c = await K.compile(CAT.bicing_bike, 0), f = new Set(['fork']); for (const [n, j] of Object.entries(c.joints)) if (j.parent === 'fork') f.add(n); for (const n of ['front', 'rear', 'crank']) f.delete(n); say('bike joints', JSON.stringify(c.joints)); for (const [name, only] of [['body', j => j === 'root'], ['fork', j => f.has(j)], ['front', j => j === 'front'], ['rear', j => j === 'rear'], ['crank', j => j === 'crank']]) { P.open('ride:' + name); add(P, c, { only, local: true }); P.close(); } P.joints = c.joints;
    try { const R = await import(base + 'src/rider.js'), H = R.hands(), S = R.sleeves(); await R.load(H, S, 'jacket'); for (const [name, m] of [['hands', H], ['arms', S]]) { P.open('ride:' + name); add(P, { id: name, joints: { root: {} }, list: [{ joint: 'root', slot: 'extra', geo: m.geometry, mat: m.material }] }); P.close(); say(name, m.material.name, Object.keys(m.geometry.attributes).join(), JSON.stringify(P.head.at(-1))); } } catch (e) { no.push('arms: ' + e.stack.slice(0, 300)); } }
  if (shard === of - 1) { const c = await K.compile(CAT.hire_cyclist, 0), far = await K.compile(CAT.hire_cyclist, 1); for (let i = 0; i < 16; i++) { P.open(`cyclist/${i}/0`); add(P, c, { pose: J => c.animate?.(J, 0, { roll: 0, crank: i / 16 * Math.PI * 2 }) }); P.close(); P.open(`cyclist/${i}/1`); add(P, far, { pose: J => far.animate?.(J, 0, { roll: 0, crank: i / 16 * Math.PI * 2 }) }); P.close(); } }
  P.save(OUT + `small-${shard}.bin`, { joints: P.joints, trees: TREES, plants: PLANTS, size: SIZE }); say(P.head.length, 'meshes', P.n, 'vertices', size(OUT + `small-${shard}.bin`)); if (no.length) say('left out:', no.join('; '));
  if (shard === 0) { const { createRequire } = await import('node:module'), sharp = createRequire(root + 'package.json')('sharp'), L = await sharp(root + 'public/data/green-leaf.webp').resize(1024, 1792, { fit: 'fill' }).ensureAlpha().raw().toBuffer(); fs.writeFileSync(OUT + 'leaf.rgba', L); }
}
if (job === 'people') {
  const { loadArt } = await import(base + 'src/art/library.js'); await loadArt().catch(e => say('art:', e.message)); const { statue } = await import(base + 'src/people/statue.js'), { CAST } = await import(base + 'src/people/cast.js'), P = new Pool(), who = [], no = [];
  for (const id of Object.keys(CAST)) { if (/beach|guardia/.test(id)) continue; try { for (let pal = 0; pal < Math.min(2, CAST[id].pal.length); pal++) { const name = `${id}.${pal}`; for (const d of [1, 2]) for (let i = 0; i < 9; i++) { if (d === 2 && i % 2 && i < 8) continue; const v = CAST[id].speed, L = await statue(id, { detail: d, pal, pose: i < 8 ? { v, go: 1, ph: i / 8 } : { v: 0, go: 0 } }); P.open(`${name}/${i}/${d}`); add(P, { id, joints: { root: {} }, list: L.map(q => ({ joint: 'root', slot: 'extra', geo: q.geo, mat: q.mat })) }); P.close(); } who.push({ name, speed: CAST[id].speed }); } } catch (e) { no.push(id + ': ' + e.message.slice(0, 80)); } }
  P.save(OUT + 'people.bin', { who }); say(who.length, 'people', P.n, 'vertices', size(OUT + 'people.bin'), 'triangles each', P.head[0]?.in / 3, P.head.find(m => m.name.endsWith('/2'))?.in / 3); if (no.length) say('left out:', no.join('; '));
}
/** The same people with their bones: the shape at rest, up to four bones a corner, and the poses that src/people/pose.js gives them, for whoever is close by, falls, jumps or waves. */
if (job === 'rigs') {
  const { loadArt } = await import(base + 'src/art/library.js'); await loadArt().catch(e => say('art:', e.message)); const { loadBody, unpack } = await import(base + 'src/people/crowd.js'), { solve, NB } = await import(base + 'src/people/pose.js'), { bodyMaps } = await import(base + 'src/people/statue.js'), { CAST, palette } = await import(base + 'src/people/cast.js');
  const P = new Pool(), W = [], rigs = [], no = [], MAP = i => i < 22 ? i : i === 22 ? 13 : i === 23 ? 9 : i < 28 ? i - 2 : 5, PAR = [-1, 0, 1, 2, 3, 4, 3, 6, 7, 8, 3, 10, 11, 12, 0, 14, 15, 16, 0, 18, 19, 20, 9, 22, 13, 24], FROM = [...Array(22).keys(), 24, 25, 26, 27];
  const M = new Float32Array(NB * 12), m4 = new THREE.Matrix4(), q = Array.from({ length: 26 }, () => new THREE.Quaternion()), l = new THREE.Quaternion(), hips = new THREE.Vector3();
  for (const id of Object.keys(CAST)) { if (/beach|guardia/.test(id)) continue; try {
    const b = await loadBody(id), n = b.n, G = { p: new Float32Array(n * 3), n: new Int8Array(n * 4), uv: new Uint16Array(n * 2), b: new Uint8Array(n * 4), w: new Uint8Array(n * 4) }; unpack(b, G, 0); b.maps = bodyMaps(b); const [col, nor] = b.maps.map(t => t.image), v = CAST[id].speed;
    const J = FROM.map(i => i < 22 ? [...b.J[i]] : b.fing ? [...b.fing[i > 25 ? 1 : 0][i & 1]] : [...b.J[i > 25 ? 13 : 9]]), clips = {};
    const clip = (name, count, f) => { const out = []; for (let k = 0; k < count; k++) { solve(b, { ph: 0, v: 0, go: 0, t: 1, seed: 3, scale: 1, gait: 1, stoop: CAST[id].stoop, ...f(k) }, M); FROM.forEach((i, j) => { const o = i * 12; m4.set(M[o], M[o + 1], M[o + 2], 0, M[o + 4], M[o + 5], M[o + 6], 0, M[o + 8], M[o + 9], M[o + 10], 0, 0, 0, 0, 1); q[j].setFromRotationMatrix(m4); }); hips.set(...[0, 4, 8].map(r => M[r] * J[0][0] + M[r + 1] * J[0][1] + M[r + 2] * J[0][2] + M[r + 3])); const row = [hips.x, hips.y, hips.z]; for (let j = 0; j < 26; j++) { if (PAR[j] >= 0) l.copy(q[PAR[j]]).invert().multiply(q[j]); else l.copy(q[j]); row.push(l.x, l.y, l.z, l.w); } out.push(row.map(x => +x.toFixed(4))); } clips[name] = out; };
    clip('walk', 16, k => ({ v: Math.min(v, 1.6), go: 1, ph: k / 16 })); clip('run', 16, k => ({ v: 4.6, go: 1, run: 1, ph: k / 16 })); clip('idle', 4, k => ({ t: 1 + k * 7 })); clip('talk', 8, k => ({ t: 1 + k * .45, gest: 1 })); clip('phone', 2, k => ({ t: 1 + k * 3, R: 'phone', nod: .35 })); clip('call', 2, k => ({ t: 1 + k * 3, R: 'call' })); clip('wave', 1, () => ({ R: 'ring' })); clip('folded', 2, k => ({ t: 1 + k * 5, L: 'folded', R: 'folded' })); clip('hip', 2, k => ({ t: 1 + k * 5, L: 'hip', R: 'hip' })); clip('sit', 1, () => ({ sit: .45 })); clip('push', 1, () => ({ L: 'push', R: 'push', lean: .25 })); clip('pocket', 2, k => ({ t: 1 + k * 5, L: 'pocket', R: 'pocket' })); clip('table', 1, () => ({ L: 'table', R: 'table' })); clip('sardana', 1, () => ({ L: 'ring', R: 'ring' }));
    for (let pal = 0; pal < Math.min(2, CAST[id].pal.length); pal++) { const C = palette(id, pal, 0), [a, c] = b.idx, parts = [];
      for (const ix of [b.i.slice(0, a), b.i.slice(a, a + c)]) { const map = new Map(), vo = P.n, io = P.ni; const at = k => Math.min(1, Math.max(0, k));
        for (let k = 0; k < ix.length; k += 3) { const T = [ix[k], ix[k + 1], ix[k + 2]]; let see = 0; const dot = (im, i) => (Math.min(im.height - 1, Math.floor(at(G.uv[i * 2 + 1] / 65535) * im.height)) * im.width + Math.min(im.width - 1, Math.floor(at(G.uv[i * 2] / 65535) * im.width))) * 4; for (const i of T) see = Math.max(see, col.data[dot(col, i) + 3]); if (see < 60) continue;
          for (const i of T) { let o = map.get(i); if (o === undefined) { if (P.n === P.cap) P.grow(); o = P.n - vo; map.set(i, o); const d = dot(col, i), w = nor.data[dot(nor, i) + 3] / 255, s = G.n[i * 4 + 3] * 4, k3 = [0, 1, 2].map(r => lin(col.data[d + r]) * (1 + (C[s + r] - 1) * w)); const nl = Math.hypot(G.n[i * 4], G.n[i * 4 + 1], G.n[i * 4 + 2]) || 1; const e = P.n * 6, B = q => Math.max(-127, Math.min(127, Math.round(q * 127))) & 255, K = q => Math.round(Math.sqrt(at(q)) * 255); P.f.set([G.p[i * 3], G.p[i * 3 + 1], G.p[i * 3 + 2]], e); P.u[e + 3] = (B(G.n[i * 4] / nl) | B(G.n[i * 4 + 1] / nl) << 8 | B(G.n[i * 4 + 2] / nl) << 16) >>> 0; P.u[e + 4] = (K(k3[0]) | K(k3[1]) << 8 | K(k3[2]) << 16 | 255 << 24) >>> 0; P.u[e + 5] = 0; W.push(...[0, 1, 2, 3].map(r => MAP(G.b[i * 4 + r])), ...[0, 1, 2, 3].map(r => G.w[i * 4 + r])); P.n++; } P.push(o); } }
        parts.push([vo, P.n - vo, io, P.ni - io]); }
      rigs.push({ name: `${id}.${pal}`, parts, J, H: b.H, clips: pal ? null : clips }); } } catch (e) { no.push(id + ': ' + e.stack.slice(0, 200)); } }
  P.save(OUT + 'rigs.bin', { rigs, parents: PAR }); fs.writeFileSync(OUT + 'rigs-weights.bin', Uint8Array.from(W)); say(rigs.length, 'people with bones', P.n, 'corners', JSON.stringify(rigs[0]?.parts), size(OUT + 'rigs.bin')); if (no.length) say('left out:', no.join('; '));
}
/** The grain of the walls: brick, cut stone and wear, four pictures in the four channels of each: shade, which stone, joints, height; for wear: streaks, clouds, cracks, grain. */
if (job === 'walls') {
  const { createRequire } = await import('node:module'), sharp = createRequire(root + 'package.json')('sharp'), w = 1024, h = 512, out = Buffer.alloc(w * h * 4 * 3);
  for (const [k, [name, n, order]] of [['brick', 5, [4, 1, 3, 0]], ['stone', 5, [4, 1, 3, 0]], ['wear', 4, [0, 1, 2, 3]]].entries()) { const d = await sharp(root + `public/data/wall-${name}.webp`).resize(w, h * n, { fit: 'fill' }).greyscale().raw().toBuffer(); order.forEach((o, c) => { for (let i = 0; i < w * h; i++) out[(k * w * h + i) * 4 + c] = d[o * w * h + i]; }); }
  fs.writeFileSync(OUT + 'walls.rgba', out); say('walls', size(OUT + 'walls.rgba'));
}
/** The signs of the maps and the bars, as src/play/blips.js draws them, 64 dots each, one after the other. */
if (job === 'icons') {
  const { createRequire } = await import('node:module'), sharp = createRequire(root + 'package.json')('sharp'); const src = fs.readFileSync(root + 'src/play/blips.js', 'utf8'), all = {}; for (const m of src.matchAll(/^ {2}(\w+): \{[^\n]*? d: '([^']+)'/gm)) all[m[1]] = m[2];
  Object.assign(all, { car: 'M-8 3V-1L-5.500-6H5.500L8-1V3ZM-8-1H8M-5.500 3V6M5.500 3V6M-5 1H-3.500M3.500 1H5', walker: 'M0-7m-2 0a2 2 0 1 0 4 0a2 2 0 1 0-4 0M0-5V2L-3 9M0 2 3.500 9M-4 1 0-3 4 1', bird: 'M-9-3C-5-6-2-4 0 0 2-4 5-6 9-3M0 0C-2 3-1 6 2 7', boat: 'M-8 3H8L5 8H-5ZM0 3V-9L6 0H0', heart: 'M0 8C-10 1-8-7-3.500-7-1.500-7 0-5 0-3.500 0-5 1.500-7 3.500-7 8-7 10 1 0 8Z', bolt: 'M2-9-5 2H0L-2 9 5-2H0Z', pin: 'M0 9C-4 3-6 0-6-3A6 6 0 0 1 6-3C6 0 4 3 0 9M0-3m-2 0a2 2 0 1 0 4 0a2 2 0 1 0-4 0', ahead: 'M0 9V-8M-6-2 0-8 6-2', right: 'M-5 9V0C-5-3-3-4 0-4H7M2-9 7-4 2 1', left: 'M5 9V0C5-3 3-4 0-4H-7M-2-9-7-4-2 1', back: 'M6 9V-2C6-9-5-9-5-2V6M-9 2-5 6-1 2', people: 'M-3-5m-2.500 0a2.500 2.500 0 1 0 5 0a2.500 2.500 0 1 0-5 0M-8 7C-8 1 2 1 2 7M4-4m-2 0a2 2 0 1 0 4 0a2 2 0 1 0-4 0M5 0C8 0 9 3 9 6', music: 'M-4 6V-7L6-9V4M-4 6m-3 0a3 2.500 0 1 0 6 0a3 2.500 0 1 0-6 0M6 4m-3 0a3 2.500 0 1 0 6 0a3 2.500 0 1 0-6 0', sun: 'M0 0m-4 0a4 4 0 1 0 8 0a4 4 0 1 0-8 0M0-9V-7M0 7V9M-9 0H-7M7 0H9M-6.500-6.500-5-5M5 5 6.500 6.500M-6.500 6.500-5 5M5-5 6.500-6.500', moon: 'M4 6A8 8 0 1 1 1-8 6.500 6.500 0 0 0 4 6Z', rain: 'M-6-1A4 4 0 0 1-3-7 5 5 0 0 1 6-5 3 3 0 0 1 6-1ZM-4 3-5 6M1 3 0 6M6 3 5 6', check: 'M-7 0-2 5 7-6' });
  const names = Object.keys(all), out = []; for (const n of names) { const s = `<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="-12 -12 24 24"><rect x="-12" y="-12" width="24" height="24" fill="#000"/><path d="${all[n]}" fill="none" stroke="#fff" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/></svg>`; out.push(await sharp(Buffer.from(s)).greyscale().raw().toBuffer()); }
  fs.writeFileSync(OUT + 'icons.a8', Buffer.concat(out)); fs.writeFileSync(OUT + 'icons.json', JSON.stringify(names)); say(names.length, 'icons', out[0].length);
}
if (job === 'marks') {
  const L = Object.values(CAT).filter(m => m.meta?.kind === 'landmark' && m.meta.at), F = new Pool(), no = []; const { loadArt } = await import(base + 'src/art/library.js'); await loadArt().catch(() => {}); await (await import(base + 'src/green/mat.js')).load();
  for (const [i, m] of L.entries()) { if (i % of !== shard) continue; const id = m.meta.id; try { const c = await K.compile(m, 1); F.open(id); add(F, c, { pose: J => { try { c.animate?.(J, 0, {}); } catch { /* wants the live game */ } } }); F.close(); } catch (e) { no.push(id + '/1: ' + e.message.slice(0, 70)); }
    try { const c = await K.compile(m, 0), P = new Pool(); P.open(id); add(P, c, { pose: J => { try { c.animate?.(J, 0, {}); } catch { /* wants the live game */ } } }); P.close(); P.save(OUT + `marks/${id}.bin`); K.scans.clear(); pics.clear(); } catch (e) { no.push(id + '/0: ' + e.message.slice(0, 70)); } }
  F.save(OUT + `marks-far-${shard}.bin`); say(F.head.length, 'landmarks far', F.n, 'vertices'); if (no.length) say('left out:', no.join('; '));
}
if (job === 'city') {
  const { loadLand } = await import(base + 'src/land.js'); await loadLand(); const { levelOf } = await import(base + 'src/footing.js'), { landmarks, covered: cov } = await import(base + 'src/world.js'), { loadPack, project } = await import(base + 'src/data.js'), { STARTS, SIGHTS } = await import(base + 'src/places.js');
  const marks = landmarks().map(m => { const [x, z] = project(...m.meta.at); return { id: m.meta.id, name: m.meta.name, about: m.meta.about, x, z, y: levelOf(m.meta), solid: m.meta.solid || [], covers: m.meta.covers || [] }; }), hidden = {}, { HIDDEN } = await import(base + 'src/hidden.js'), named = [...HIDDEN, 95813, 95921, ...landmarks().flatMap(m => m.meta.replaces || [])]; let n = 0;
  for (const f of fs.readdirSync(root + 'public/data/cells').filter(f => /^-?\d+_-?\d+\.json$/.test(f))) { const p = await loadPack('./data/cells/' + f), h = named, gid = p.get('gid'), count = p.get('h').length; const set = new Set(h), covered = new Set(); for (const i of cov(p)) covered.add(i); const L = []; for (let i = 0; i < count; i++) if (covered.has(i) || set.has(gid[i])) L.push(i); if (L.length) { hidden[f.slice(0, -5)] = L; n += L.length; } }
  fs.writeFileSync(OUT + 'city.json', JSON.stringify({ marks, hidden, starts: STARTS.map(([name, la, lo, b]) => { const [x, z] = project(la, lo); return { name, x, z, yaw: b * Math.PI / 180 }; }), sights: SIGHTS.map(([name, la, lo, r, about]) => { const [x, z] = project(la, lo); return { name, x, z, r, about }; }) })); say(marks.length, 'landmarks', n, 'houses they replace');
}
/** Trains: every series with its cars, doors shut (0), open to the left (1) or to the right (2), and a plain shape for afar. */
if (job === 'trains') {
  const { SERIES, ON, train } = await import(base + 'src/transit/stock/facts.js'), { shapes } = await import(base + 'src/transit/stock/index.js'), P = new Pool(), series = {}, no = [];
  const lay = (g, open = 0, wide = 0) => { const A = g.attributes, ix = g.index, V = A.position; for (let q = 0; q < ix.count; q++) { const i = ix.getX(q), k = Math.round(A.aK.getY(i) * 255 / 40), lamp = Math.round(A.aK.getX(i) * 255 / 20), c = [A.aC.getX(i), A.aC.getY(i), A.aC.getZ(i)].map(v => v * v), ao = A.aC.getW(i), me = A.aS.getY(i), ro = A.aS.getX(i); let z = V.getZ(i), x = V.getX(i); const left = k === 1 || k === 2, moves = k && (open === 1 && left || open === 2 && !left); if (moves) { z += (k % 2 ? -1 : 1) * wide / 2 * .94; x += left ? -.045 : .045; } const mat = lamp === 1 || lamp === 2 || lamp === 7 || lamp === 3 ? 6 : me > .6 ? 3 : ro < .3 ? 2 : 0, d = lamp ? 1 : .35 + .65 * ao; P.v(x, V.getY(i), z, A.normal.getX(i), A.normal.getY(i), A.normal.getZ(i), mat, c[0] * d, c[1] * d, c[2] * d, 1); } };
  for (const id of new Set(Object.values(ON).flatMap(l => l.map(q => q[0])))) try { const F = SERIES[id], S = await shapes(id), info = train(F); series[id] = { cars: F.cars, at: info.at, length: info.length, w: F.w, floor: F.floor, kinds: {} };
    for (const kind of new Set(F.cars)) { const K = S.kinds[kind]; for (const o of [0, 1, 2]) { P.open(`train:${id}/${kind}/${o}`); lay(K.body, o, F.door.wide); P.close(); } P.open(`train:${id}/${kind}/far`); lay(K.far); P.close(); series[id].kinds[kind] = { seats: K.seats.map(s => [s.x, s.y, s.z, s.yaw]), doors: K.doors, half: K.half }; } } catch (e) { no.push(id + ': ' + e.stack.slice(0, 200)); }
  P.save(OUT + 'trains.bin', { series, on: ON }); say(Object.keys(series).length, 'series', P.head.length, 'shapes', P.n, 'vertices', size(OUT + 'trains.bin')); if (no.length) say('left out:', no.join('; '));
}
if (job === 'boats') {
  const { catalogue } = await import(base + 'src/harbour/ships/index.js'), P = new Pool(), no = [], hulls = {}, all = [...Object.values(CAT).filter(m => m.meta?.kind === 'boat'), ...Object.values(catalogue)]; const { loadArt } = await import(base + 'src/art/library.js'); await loadArt().catch(() => {});
  for (const [i, m] of all.entries()) { if (i % of !== shard) continue; const id = m.meta.id, ship = catalogue[id] === m; hulls[id] = m.meta.hull || m.meta.size || null; for (const d of [0, 1]) try { const c = await K.compile(ship ? { meta: m.meta, build: () => m.build(!!d) } : m, d); P.open(`${id}/${d}`); add(P, c); P.close(); } catch (e) { no.push(`${id}/${d}: ${e.message.slice(0, 90)}`); } }
  P.save(OUT + `boats-${shard}.bin`, { hulls }); say(P.head.length, 'boats', P.n, 'vertices', size(OUT + `boats-${shard}.bin`)); if (no.length) say('left out:', no.join('; '));
}
/** The pigeon that is flown, feather by feather: eight beats of the wing, gliding, diving, braking, eight steps and a peck. Its origin is the middle of the body. */
if (job === 'bird') {
  const { loadArt } = await import(base + 'src/art/library.js'); await loadArt().catch(() => {}); const { Model } = await import(base + 'src/pigeon/model.js'), P = new Pool(), scene = new THREE.Scene(), v = new THREE.Vector3(), I = new THREE.Matrix4(), W = new THREE.Matrix4(), N = new THREE.Matrix3(), c = new THREE.Color();
  const frame = (name, b, F) => {
    const m = new Model(scene), B = { pos: new THREE.Vector3(), pitch: 0, yaw: 0, roll: 0, mode: 'air', ...b }, S = { beat: 0, flap: 0, v: 9, brake: 0, fold: 0, x: 0, fan: 0, paces: 0, walk: 0, peck: 0, ...F }; m.show(true); for (let i = 0; i < 90; i++) m.pose(1 / 30, B, S, 0); m.root.updateMatrixWorld(true); P.open(name);
    m.root.traverse(o => { if (!o.isMesh || !o.visible || o === m.own) return; let g = o.geometry.clone(); if (o.isSkinnedMesh) { o.skeleton.update(); const A = g.attributes.position; for (let i = 0; i < A.count; i++) { o.getVertexPosition(i, v); A.setXYZ(i, v.x, v.y, v.z); } g.computeVertexNormals(); }
      const A = g.attributes, ix = g.index, n = ix ? ix.count : A.position.count, nor = A.normal || (g.computeVertexNormals(), g.attributes.normal); for (let k = 0; k < (o.isInstancedMesh ? o.count : 1); k++) { W.copy(o.matrixWorld); c.set(1, 1, 1); if (o.isInstancedMesh) { o.getMatrixAt(k, I); W.multiply(I); if (o.instanceColor) o.getColorAt(k, c); } if (o.material.color) c.multiply(o.material.color); N.getNormalMatrix(W);
        for (let q = 0; q < n; q++) { const i = ix ? ix.getX(q) : q, C = A.color; v.fromBufferAttribute(A.position, i).applyMatrix4(W); const x = v.x, y = v.y, z = v.z; v.fromBufferAttribute(nor, i).applyMatrix3(N).normalize(); P.v(x, y, z, v.x, v.y, v.z, 0, c.r * (C ? C.getX(i) : 1), c.g * (C ? C.getY(i) : 1), c.b * (C ? C.getZ(i) : 1), 1); } } }); P.close(); scene.remove(m.root); };
  for (let i = 0; i < 8; i++) frame(`bird:fly/${i}`, {}, { beat: i / 8, flap: 1, v: 7 }); frame('bird:glide', {}, { v: 13 }); frame('bird:dive', {}, { v: 24, fold: 1 }); frame('bird:brake', {}, { v: 5, brake: 1, fan: 1 }); for (let i = 0; i < 8; i++) frame(`bird:walk/${i}`, { mode: 'ground' }, { v: 0, walk: .4, paces: i / 8 * .23 }); frame('bird:peck', { mode: 'ground' }, { v: 0, peck: .27 });
  P.save(OUT + 'bird.bin'); say(P.head.length, 'shapes', P.n, 'vertices', size(OUT + 'bird.bin'), JSON.stringify(P.head[0]), JSON.stringify(P.head[8]));
}
/** Every company's interview, put together by the game itself, for the first of its jobs. */
if (job === 'talks') {
  const { make, kitOf } = await import(base + 'src/play/interview/make.js'), { check } = await import(base + 'src/play/interview/rules.js'), { AS } = await import(base + 'src/play/interview/families.js'), firms = JSON.parse(fs.readFileSync(root + 'public/data/companies.json')), out = [], no = [];
  for (const f of firms) try { const q = JSON.parse(fs.readFileSync(`${root}public/data/interviews/${f.id}.json`)), J = q.jobs[0] || { title: AS[q.open[0]], family: q.open[0] }, s = make(q, J, await kitOf(J.family)), e = check(s).errors; if (e.length) throw new Error(e[0]); out.push({ ...s, x: f.x, z: f.z, what: f.what, address: f.address }); } catch (e) { no.push(f.id + ': ' + e.message.slice(0, 80)); }
  fs.writeFileSync(OUT + 'talks.json', JSON.stringify(out)); say(out.length, 'interviews', size(OUT + 'talks.json')); if (no.length) say('left out:', no.join('; '));
}
process.exit(0);
