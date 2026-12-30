"""The roads below the street: cuttings, underpasses and tunnels, which public/data/streets.json leaves out. Writes volta-rs/data/below.json.

    curl -A osm-extract --data-urlencode data@volta-rs/bake/below.overpassql https://overpass-api.de/api/interpreter -o ways.json
    python3 volta-rs/bake/below.py ways.json

(c) OpenStreetMap contributors, ODbL. Run again when streets.json or land.json changes: the answer names streets and nodes by their number.
Every road gets a height every 4 m: under all that crosses above it, level with the streets it meets, and nowhere steeper than need be."""
import array, base64, heapq, json, math, os, re, struct, sys, zlib
from collections import defaultdict

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..')
LAT0, LON0, KX, KZ = 41.3870, 2.1700, 83641.0, 111061.0
STEP, DEEP, SLAB, STEEP = 4.0, 6.1, 5.3, .075      # metres between two heights; how deep a road lies under what crosses it; the least that can be roofed; slope
TYPICAL = dict(motorway=11, trunk=11, primary=8, secondary=7, tertiary=6.5, unclassified=6, residential=5.5, living_street=5, busway=6)
RANK = dict(motorway=0, trunk=0, primary=1, secondary=2, tertiary=3, unclassified=4, residential=5, living_street=6, busway=4)

def num(v, d=0):
    m = re.match(r'-?[\d.]+', v or ''); return float(m[0]) if m else d

# ---------- what the game knows
b = b''.join(base64.b64decode(s) for s in json.load(open(ROOT + '/public/data/streets.json'))); n = struct.unpack('<I', b[4:8])[0]; head = json.loads(b[8:8 + n])
def get(k):
    t, off, m = head['sections'][k]; a = array.array(dict(float32='f', int32='i', uint32='I', uint8='B', int16='h')[t]); a.frombytes(b[8 + n + off:8 + n + off + m * a.itemsize]); return a
nodes = get('nodes'); nodes = [(nodes[i], nodes[i + 1]) for i in range(0, len(nodes), 2)]; e = get('edges'); at, xy = get('edge.at'), get('edge.xy'); fast, layer = get('nobike'), get('layer')
edges = [dict(net=i, a=e[i * 8], b=e[i * 8 + 1], rank=e[i * 8 + 3], one=e[i * 8 + 4], w=e[i * 8 + 5] / 10, layer=layer[i], fast=fast[i], tunnel=False, pts=[(xy[k * 2], xy[k * 2 + 1]) for k in range(at[i], at[i + 1])]) for i in range(len(e) // 8)]; NET = len(edges)
f = json.load(open(ROOT + '/public/data/land.json')); q = array.array('H', zlib.decompress(base64.b64decode(f['h']))); nx, nz = f['nx'], f['nz']
for k in range(1, len(q)): q[k] = (q[k] + (q[k - 1] if k % nx else q[k - nx])) & 65535
def land(x, z):
    u = min(max((x - f['x0']) / f['step'], 0), nx - 1.001); v = min(max((z - f['z0']) / f['step'], 0), nz - 1.001); i, j = int(u), int(v); p, r = u - i, v - j; k = j * nx + i; a, c = q[k], q[k + nx + 1]
    if p > r: m = q[k + 1]; h = a + (m - a) * p + (c - m) * r
    else: m = q[k + nx]; h = a + (m - a) * r + (c - m) * p
    return h / 64 - 20
dist = lambda a, b: math.hypot(a[0] - b[0], a[1] - b[1])

# ---------- the tunnels, cut where they meet
ways = []
for w in json.load(open(sys.argv[1]))['elements']:
    t = w['tags']
    if t.get('tunnel', 'no') in ('no', 'building_passage') or t.get('access') in ('no', 'private') or t['highway'].replace('_link', '') not in RANK: continue
    p = [((g['lon'] - LON0) * KX, -(g['lat'] - LAT0) * KZ) for g in w['geometry']]; ways.append((t, p[::-1] if t.get('oneway') == '-1' else p))
key = lambda p: (round(p[0], 1), round(p[1], 1)); count = defaultdict(int)
for _, p in ways:
    for i, c in enumerate(p): count[key(c)] += 2 if i in (0, len(p) - 1) else 1
near = defaultdict(list); used = {v for d in edges if d['rank'] < 8 for v in (d['a'], d['b'])}
for i in used: near[int(nodes[i][0] // 8), int(nodes[i][1] // 8)].append(i)
ids = {}
def node(p):
    if key(p) not in ids:
        c = [i for a in (-1, 0, 1) for b in (-1, 0, 1) for i in near[int(p[0] // 8) + a, int(p[1] // 8) + b]]; c = min(c, key=lambda i: dist(nodes[i], p), default=None)
        if c is None or dist(nodes[c], p) > 3: nodes.append(p); c = len(nodes) - 1
        ids[key(p)] = c
    return ids[key(p)]
OLD = len(nodes)
for t, p in ways:
    h = t['highway'].replace('_link', ''); link = h != t['highway']; lanes = num(t.get('lanes')) or (1 if link else 2); one = t.get('oneway') in ('yes', '-1') or h == 'motorway' or t.get('junction') == 'roundabout'; quick = h in ('motorway', 'trunk'); s = 0
    for i in range(1, len(p)):
        if i == len(p) - 1 or count[key(p[i])] > 1:
            edges.append(dict(net=-1, a=node(p[s]), b=node(p[i]), rank=RANK[h], one=int(one), w=max(TYPICAL[h] * (.55 if link else .8), min(22, lanes * (3.5 if quick else 3.1) + (2 if quick else .8))), layer=int(num(t.get('layer'), -1)) or -1, fast=1, tunnel=True, pts=p[s:i + 1], name=t.get('name') or t.get('tunnel:name') or '', speed=num(t.get('maxspeed'), 60 if quick else 40))); s = i
# a tunnel that ends in nothing the game has is left out, with all that leads only there
while True:
    deg = defaultdict(int)
    for d in edges: deg[d['a']] += 1; deg[d['b']] += 1
    keep = [d for d in edges if d['net'] >= 0 or d['a'] != d['b'] and all(deg[v] > 1 for v in (d['a'], d['b']))]
    if len(keep) == len(edges): break
    edges = keep
print(len(ways), 'tunnel ways,', len(edges) - NET, 'edges that lead somewhere,', round(sum(dist(*q) for d in edges[NET:] for q in zip(d['pts'], d['pts'][1:]))), 'm')

# ---------- which roads can go down
by = defaultdict(list)
for i, d in enumerate(edges):
    if d['rank'] < 8: by[d['a']].append(i); by[d['b']].append(i)
low = {i for i, d in enumerate(edges) if d['tunnel'] or d['layer'] < 0 and (d['fast'] or d['rank'] < 4)}
length = lambda d: sum(dist(*q) for q in zip(d['pts'], d['pts'][1:]))
passes = lambda v: len(by[v]) == 2 or all(edges[i]['fast'] or i in low for i in by[v])
def crossings(some):
    """where the lines of `some` cross others they do not meet: (edge, metres along it, other, metres along that, sine of the angle)"""
    grid = defaultdict(list); out = []
    for i, d in enumerate(edges):
        if d['rank'] > 7: continue
        s = 0
        for a, c in zip(d['pts'], d['pts'][1:]):
            l = dist(a, c)
            for gx in range(int(min(a[0], c[0]) // 40), int(max(a[0], c[0]) // 40) + 1):
                for gz in range(int(min(a[1], c[1]) // 40), int(max(a[1], c[1]) // 40) + 1): grid[gx, gz].append((i, a, c, s, l))
            s += l
    seen = set()
    for i in some:
        d = edges[i]; s = 0
        for a, c in zip(d['pts'], d['pts'][1:]):
            l = dist(a, c)
            for gx in range(int(min(a[0], c[0]) // 40), int(max(a[0], c[0]) // 40) + 1):
                for gz in range(int(min(a[1], c[1]) // 40), int(max(a[1], c[1]) // 40) + 1):
                    for j, p, r, s2, l2 in grid[gx, gz]:
                        o = edges[j]
                        if j == i or {d['a'], d['b']} & {o['a'], o['b']} and min(s, s2) < 1e9 and (d['a'] in (o['a'], o['b']) or d['b'] in (o['a'], o['b'])): continue
                        k = (c[0] - a[0]) * (r[1] - p[1]) - (c[1] - a[1]) * (r[0] - p[0])
                        if abs(k) < 1e-6: continue
                        t = ((p[0] - a[0]) * (r[1] - p[1]) - (p[1] - a[1]) * (r[0] - p[0])) / k; u = ((p[0] - a[0]) * (c[1] - a[1]) - (p[1] - a[1]) * (c[0] - a[0])) / k
                        if 0 <= t <= 1 and 0 <= u <= 1 and (i, j, round(s + t * l)) not in seen: seen.add((i, j, round(s + t * l))); out.append((i, s + t * l, j, s2 + u * l2, abs(k) / max(l * l2, 1e-6)))
            s += l
    return out
# a fast road that something crosses without meeting it goes under it, even where the map has the other one on a bridge: the game has no bridges over roads
fastest = [i for i, d in enumerate(edges) if d['fast'] or i in low]; cross = crossings(fastest); under = defaultdict(list)
for i, s, j, s2, a in cross:
    d, o = edges[i], edges[j]
    if d['layer'] < o['layer'] or d['layer'] == o['layer'] and o['layer'] >= 0 and d['fast'] and not o['fast']:
        if not d['tunnel']: under[i].append((s, j, s2, a))
# the ways down: 110 m of the roads that lead there, as far as nothing else joins them
ramp = {}; todo = [(0, v) for i in low | set(under) for v in (edges[i]['a'], edges[i]['b'])]; heapq.heapify(todo); far = {}
while todo:
    s, v = heapq.heappop(todo)
    if v in far or s > 110: continue
    far[v] = s
    if not passes(v): continue
    for i in by[v]:
        d = edges[i]; ramp[i] = 1; heapq.heappush(todo, (s + length(d), d['b'] if d['a'] == v else d['a']))
work = sorted(low | set(under) | set(ramp))

def dots(some):
    """points every STEP m along open roads: (x, z, edge, direction, metres along it)"""
    out = []
    for i in some:
        s = 0
        for a, c in zip(edges[i]['pts'], edges[i]['pts'][1:]):
            l = dist(a, c); m = max(1, round(l / STEP))
            if l > .05: out += [(a[0] + (c[0] - a[0]) * u / m, a[1] + (c[1] - a[1]) * u / m, i, ((c[0] - a[0]) / l, (c[1] - a[1]) / l), s + l * u / m) for u in range(m + 1)]
            s += l
    return out
def cells(l):
    g = defaultdict(list)
    for k, p in enumerate(l): g[int(p[0] // 12), int(p[1] // 12)].append(k)
    return g
def close(l, g, p, r): return [k for a in range(int((p[0] - r) // 12), int((p[0] + r) // 12) + 1) for b in range(int((p[1] - r) // 12), int((p[1] + r) // 12) + 1) for k in g.get((a, b), ()) if dist(l[k], p) < r]
beside = lambda p, q: p[2] != q[2] and abs(p[3][0] * q[3][0] + p[3][1] * q[3][1]) > .8 and dist(p, q) < (edges[p[2]]['w'] + edges[q[2]]['w']) / 2 - .3   # their asphalt touches
apart_ = {(i, j) for i, s, j, s2, a in cross if edges[i]['layer'] != edges[j]['layer']}; apart_ |= {(j, i) for i, j in apart_}
# whatever lies against a road that goes down goes with it
D = dots([i for i, d in enumerate(edges) if d['rank'] < 8 and not d['tunnel']]); G = cells(D); more = set(work)
for p in D:
    if p[2] in more: more |= {D[k][2] for k in close(D, G, p, 24) if edges[D[k][2]]['fast'] and beside(p, D[k])}
print(len(more) - len(work), 'more roads lie against those'); work = sorted(more)

# ---------- the ground under wide roads: the hills come in steps of 8 m, which a ring road does not have
wide = [i for i, d in enumerate(edges) if not d['tunnel'] and d['fast'] and d['rank'] < 4]; D = dots(wide); G = cells(D); Z = [land(p[0], p[1]) for p in D]
mates = [[(j, 1 / (1 + (dist(p, D[j]) / 6) ** 2)) for j in close(D, G, p, 18) if abs(p[3][0] * D[j][3][0] + p[3][1] * D[j][3][1]) > .8] for p in D]
for r in range(6): Z = [sum(Z[j] * w for j, w in l) / sum(w for _, w in l) for l in mates]
best = {}
for k, p in enumerate(D):
    r = edges[p[2]]['w'] / 2 + 9
    for i in range(int((p[0] - r - 14 - f['x0']) // 8), int((p[0] + r + 14 - f['x0']) // 8) + 2):
        for j in range(int((p[1] - r - 14 - f['z0']) // 8), int((p[1] + r + 14 - f['z0']) // 8) + 2):
            if not (0 <= i < nx and 0 <= j < nz): continue
            d = dist(p, (f['x0'] + i * 8, f['z0'] + j * 8)); h = min(1, max(0, 1 - (d - r) / 14))
            if h <= 0: continue
            w = 1 / (4 + d * d) ** 2; b = best.setdefault(j * nx + i, [0, 0, 0]); b[0] += w; b[1] += w * Z[k]; b[2] = max(b[2], h)
patch = []
for k, (w, v, h) in sorted(best.items()):
    if q[k] <= 20 * 64 + 20: continue   # the sea and the shore stay
    m = round(min(1.5, max(-1.5, v / w - (q[k] / 64 - 20))) * h * 64)
    if m: q[k] += m; patch.append((k, m))
print(len(patch), 'spots of the ground moved, most', max(abs(m) for _, m in patch) / 64, 'm, usually', sorted(abs(m) for _, m in patch)[len(patch) // 2] / 64)

# ---------- heights
P, L, C, link, tag, spot, hold = [], [], [], [], [], {}, set(); lines = {}
def add(p, t): P.append(p); L.append(land(*p)); C.append(L[-1]); link.append([]); tag.append(t); return len(P) - 1
for i in work:
    d = edges[i]
    for v in (d['a'], d['b']):
        if v not in spot: spot[v] = add(d['pts'][0 if v == d['a'] else -1], None); (None if passes(v) and all(j in work or edges[j]['rank'] > 7 for j in by[v]) else hold.add(spot[v]))
    row, s = [(spot[d['a']], 0)], 0; total = length(d); pts = d['pts']
    for k, (a, c) in enumerate(zip(pts, pts[1:])):
        l = dist(a, c); m = max(1, round(l / STEP))
        for u in range(1, m + 1):
            if k == len(pts) - 2 and u == m: row.append((spot[d['b']], total))
            elif l > .3: row.append((add((a[0] + (c[0] - a[0]) * u / m, a[1] + (c[1] - a[1]) * u / m), i), s + l * u / m))
        s += l
    lines[i] = row
    for (x, s0), (y, s1) in zip(row, row[1:]): link[x].append((y, max(s1 - s0, .05))); link[y].append((x, max(s1 - s0, .05)))
# where a slip road leaves another, both lie at one height until they no longer overlap
for v, l in by.items():
    l = [i for i in l if i in lines]
    for i in l:
        for j in l:
            if i >= j: continue
            far = (edges[i]['w'] + edges[j]['w']) / 2 - .2; rows = [lines[q] if edges[q]['a'] == v else lines[q][::-1] for q in (i, j)]
            if len(rows[0]) < 3 or len(rows[1]) < 3: continue
            a, b = (P[r[min(2, len(r) - 1)][0]] for r in rows); o = P[spot[v]]
            if (a[0] - o[0]) * (b[0] - o[0]) + (a[1] - o[1]) * (b[1] - o[1]) < .7 * dist(a, o) * dist(b, o): continue
            for (x, _), k in zip(rows[0][1:60], range(1, 60)):
                y = min((r[0] for r in rows[1][max(1, k - 6):k + 7]), key=lambda y: dist(P[x], P[y]), default=None)
                if y is None or dist(P[x], P[y]) > far: break
                if x not in hold and y not in hold: link[x].append((y, 1.5)); link[y].append((x, 1.5))
sunk = lambda x: min(L[x] - DEEP, -6.95) if L[x] < .85 else L[x] - DEEP   # by the sea the roof lies under the water
roof = {}   # samples of open roads with a street above them
for i, l in under.items():
    for s, j, s2, a in l:
        r = (edges[j]['w'] / 2 + 3.2) / max(a, .2)
        for x, sx in lines[i]:
            if abs(sx - s) <= r + STEP / 2: roof[x] = j
        for v, left in ((edges[i]['a'], r - s), (edges[i]['b'], r - (lines[i][-1][1] - s))):   # the roof goes on over the next edge
            if left <= 0 or not passes(v): continue
            for e in by[v]:
                if e == i or e not in lines or not edges[e]['fast'] and e not in low: continue
                row = lines[e]; end = row[-1][1]
                for x, sx in row:
                    if (sx if edges[e]['a'] == v else end - sx) <= left + STEP / 2: roof[x] = j
# roads whose asphalt touches lie at one height
def way(i, k):
    r = lines[i]; a, c = P[r[max(0, k - 1)][0]], P[r[min(len(r) - 1, k + 1)][0]]; l = max(dist(a, c), 1e-3); return ((c[0] - a[0]) / l, (c[1] - a[1]) / l)
own = [(*P[x], i, way(i, k), s0, x) for i in lines for k, (x, s0) in enumerate(lines[i])]; G = cells(own); tied = 0; ties = []
for p in own:
    for k in close(own, G, p, 24):
        o = own[k]
        if o[5] <= p[5] or p[5] in hold or o[5] in hold or not beside(p, o) or (p[2], o[2]) in apart_ or edges[p[2]]['tunnel'] != edges[o[2]]['tunnel'] or edges[p[2]]['layer'] != edges[o[2]]['layer'] and edges[p[2]]['tunnel'] or not (edges[p[2]]['fast'] and edges[o[2]]['fast']) or (p[5] in roof) != (o[5] in roof): continue
        along = abs((o[0] - p[0]) * p[3][0] + (o[1] - p[1]) * p[3][1])
        if along < STEP * .8: link[p[5]].append((o[5], .3 + along)); link[o[5]].append((p[5], .3 + along)); ties.append((p[5], o[5], p[2], o[2], .3 + along)); tied += 1
print(tied, 'places where two roads lie side by side')
for i in low:
    d = edges[i]
    for x, _ in lines[i]:
        if x not in hold: C[x] = min(C[x], sunk(x) if d['tunnel'] else max(L[x] - DEEP, min(-1.3, L[x])))
for x in roof:
    if x not in hold: C[x] = min(C[x], sunk(x))
def spread(start, sign, g):
    """the highest (or lowest) line that keeps to what is given and nowhere climbs more than g"""
    y = dict(start); h = [(sign * v, x) for x, v in y.items()]; heapq.heapify(h)
    while h:
        v, x = heapq.heappop(h)
        if v > sign * y[x] + 1e-9: continue
        for o, l in link[x]:
            c = y[x] + sign * g(x, o) * l
            if o not in y or sign * c < sign * y[o] - 1e-6: y[o] = c; heapq.heappush(h, (sign * c, o))
    return y
steep = lambda x, o: STEEP + abs(L[x] - L[o]) / max(dist(P[x], P[o]), 1) * .45
pairs = [(i, s, j, s2, a) for i, s, j, s2, a in cross if j in lines and i in lines and edges[i]['layer'] < edges[j]['layer'] and (edges[i]['layer'] < 0)]
loose = set()   # roads that cannot keep level with their neighbours
for turn in range(7):
    Y = spread({x: C[x] for x in range(len(P))}, 1, steep); up = spread({x: L[x] for x in hold}, -1, lambda x, o: .095 + steep(x, o) - STEEP) if hold else {}
    for x in range(len(P)): Y[x] = min(L[x], max(Y[x], up.get(x, -1e9)))
    # under a hill: straight from one mouth to the other
    inner = [x for x in range(len(P)) if tag[x] is not None and edges[tag[x]]['tunnel'] and L[x] - Y[x] > SLAB + .3 or tag[x] is None and x not in hold and len(link[x]) > 1 and L[x] - Y[x] > SLAB + .3]; cap = {x: min(C[x], sunk(x)) for x in inner}; inner = [x for x in inner if all(L[o] - Y[o] > SLAB for o, _ in link[x])]
    for r in range(1500):
        for x in inner if r % 2 else reversed(inner):
            w = sum(1 / l for _, l in link[x]); v = sum(Y[o] / l for o, l in link[x]) / w; Y[x] = min(cap[x], Y[x] + 1.9 * (v - Y[x]) if r < 1300 else v)
    def height(i, s): return min((abs(sx - s), Y[x]) for x, sx in lines[i])[1]
    bad = 0
    for i, s, j, s2, a in pairs:   # two roads below, one over the other
        top = height(j, s2)
        if top < height(i, s) + DEEP - .4:
            r = (edges[j]['w'] / 2 + 2) / max(a, .35); bad += 1
            for x, sx in lines[i]:
                if abs(sx - s) <= r + STEP and x not in hold: C[x] = min(C[x], top - DEEP)
    flat = {x for x in roof if L[x] - Y[x] < SLAB - .6 and tag[x] is not None}   # no room to go under: they stay level, as before
    for x in flat: C[x] = L[x]; roof.pop(x)
    # a road that a neighbour pulls out of line is let go
    new = {i for i in work for (x, s0), (y, s1) in zip(lines[i], lines[i][1:]) if abs(Y[x] - Y[y]) > .17 * max(s1 - s0, 2) + .1} | ({e for i, s, j, s2, a in pairs if height(j, s2) < height(i, s) + DEEP - .4 for e in (i, j)} if turn > 0 else set()); new -= loose; loose |= new; gone = 0
    # and so is one that a neighbour pulls open right under a road in the street
    if turn > 1: more = {e for q in own if L[q[5]] - Y[q[5]] > .9 and L[q[5]] - Y[q[5]] < SLAB for k in close(own, G, q[:2], edges[q[2]]['w'] / 2) for e in (q[2], own[k][2]) if own[k][2] != q[2] and Y[own[k][5]] - Y[q[5]] > .75} - loose; new |= more; loose |= more
    for x, y, i, j, l in ties:
        if i in new or j in new:
            if (y, l) in link[x]: link[x].remove((y, l)); link[y].remove((x, l)); gone += 1
    print('round', turn, 'crossings too tight', bad, 'given up', len(flat), 'ties let go', gone)
    if not bad and not flat and not gone and turn > 2: break

# ---------- out
out = []; names = sorted({d['name'] for d in edges[NET:]}); new = [list(map(lambda v: round(v, 2), p)) for p in nodes[OLD:]]; tight = 0
for i in work:
    d = edges[i]; row = lines[i]; deep = [L[x] - Y[x] for x, _ in row]
    if d['net'] >= 0 and max(deep) < .04: continue
    cover = [int(v > SLAB - .65 and (d['tunnel'] or x in roof)) for (x, _), v in zip(row, deep)]
    if d['tunnel'] and not any(cover): tight += 1
    o = dict(e=d['net'], y=[round(Y[x], 2) for x, _ in row], xy=[round(v, 2) for x, _ in row for v in P[x]], cover=''.join(map(str, cover)))
    if d['net'] < 0: o.update(a=d['a'], b=d['b'], name=names.index(d['name']), rank=d['rank'], one=d['one'], w=round(d['w'], 1), speed=d['speed'])
    else: o['w'] = d['w']
    out.append(o)
os.makedirs(ROOT + '/volta-rs/data', exist_ok=True); json.dump(dict(about='Roads below the street. (c) OpenStreetMap contributors, ODbL. Written by volta-rs/bake/below.py', net=NET, nodes=OLD, names=names, new=new, land=[v for p in patch for v in p], roads=out), open(ROOT + '/volta-rs/data/below.json', 'w'), separators=(',', ':'), ensure_ascii=False)
grade = sorted(abs(p - r) / max(dist(o['xy'][k * 2:k * 2 + 2], o['xy'][k * 2 + 2:k * 2 + 4]), 1) for o in out for k, (p, r) in enumerate(zip(o['y'], o['y'][1:])))
print(len(out), 'roads,', sum(o['e'] < 0 for o in out), 'of them tunnels,', tight, 'too short for a roof; slope: middle %.3f, 99 of 100 under %.3f, most %.3f' % (grade[len(grade) // 2], grade[len(grade) * 99 // 100], grade[-1]), '; deepest', round(max(land(*o['xy'][k * 2:k * 2 + 2]) - y for o in out for k, y in enumerate(o['y'])), 1), 'm')

near_ = [abs(Y[p[5]] - Y[own[k][5]]) for p in own for k in close(own, G, p, 24) if own[k][5] > p[5] and beside(p, own[k]) and (p[2], own[k][2]) not in apart_ and edges[p[2]]['tunnel'] == edges[own[k][2]]['tunnel'] and abs((own[k][0] - p[0]) * p[3][0] + (own[k][1] - p[1]) * p[3][1]) < 2]
near_.sort(); print('steps between roads side by side: middle %.2f, 90 of 100 under %.2f, 99 under %.2f m' % tuple(near_[len(near_) * k // 100] for k in (50, 90, 99)))
