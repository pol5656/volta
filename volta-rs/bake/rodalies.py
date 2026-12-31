"""Rodalies de Catalunya for the game: rails, heights, stations and the real timetable, into data/rodalies.json.

    python3 -I bake/rodalies.py GTFS_DIR RAIL.json PLATFORMS.json

GTFS_DIR: unpacked from https://ssl.renfe.com/ftransit/Fichero_CER_FOMENTO/fomento_transit.zip (Renfe Operadora, data.renfe.com, CC BY 4.0).
RAIL.json: the segments of Overture Maps with subtype rail in the box below, and PLATFORMS.json its infrastructure with subtype transit, both
from bake/overture.py (data of OpenStreetMap contributors, ODbL).
The feed is good for a month; outside it the game takes the same weekday of its last whole week.
The feed draws a line every fifty metres, so each way of a line is laid on the rails that lie nearest, on the right where there are two.
Nobody publishes how deep the rails lie: they go below the street and clear of every metro tunnel they cross, as steep as trains can climb."""
import array, base64, collections, csv, datetime, heapq, json, math, pathlib, sys, zlib

FEED, RAILS = pathlib.Path(sys.argv[1]), sys.argv[2]; ROOT = pathlib.Path(__file__).resolve().parent.parent; PUB = ROOT.parent / 'public' / 'data'; OUT = ROOT / 'data' / 'rodalies.json'
X = lambda lon: (float(lon) - 2.17) * 83641; Z = lambda lat: -(float(lat) - 41.387) * 111061; BOX = (2.052, 41.322, 2.238, 41.473); LONG = 98.0; HALF = LONG / 2
TUNNEL, COVER, SLOPE = 150.0, 4.6, .028   # a shorter tunnel is a bridge over the rails; least from rail to street; steepest rail
WISH, TUBE, HALL = 8.5, 4.4, 6.3          # how deep a tunnel likes to lie; from rail to rail where tunnels cross; the same over a hall
OVER = {'L3': ((-442, -558), 1), 'L4': ((125, -165), 1)}          # where the levels of the map are of no use: 1 over the metro, -1 below it
DEEP = {'78804': 11}   # metres below the street, where passages have to cross over the platforms
LESS = {'79009': 190, '78805': 130}   # a platform a little shorter than it is, where stairs would not find room
def rows(f):
    for r in csv.DictReader(open(FEED / (f + '.txt'), encoding='utf-8-sig')): yield {k.strip(): (v or '').strip() for k, v in r.items() if k}
def sec(t): h, m, s = t.split(':'); return int(h) * 3600 + int(m) * 60 + int(s)
def deltas(v): return [b - a for a, b in zip([0] + v, v)]
def second(v, by): return deltas(deltas([round(q * by) for q in v]))
dist = math.dist

# ---------- the feed, cut to the box
routes = {r['route_id']: r for r in rows('routes') if r['route_id'].startswith('51')}; trips = {t['trip_id']: t for t in rows('trips') if t['route_id'] in routes}
stops = {s['stop_id']: (s['stop_name'], X(s['stop_lon']), Z(s['stop_lat']), BOX[0] < float(s['stop_lon']) < BOX[2] and BOX[1] < float(s['stop_lat']) < BOX[3]) for s in rows('stops')}
times = collections.defaultdict(list)
with open(FEED / 'stop_times.txt', encoding='utf-8-sig') as f:
    next(f)
    for l in f:
        k = l[:l.index(',')].strip()
        if k in trips: p = [q.strip() for q in l.split(',')]; times[k].append((int(p[4]), p[3], sec(p[1]), sec(p[2])))
runs = collections.defaultdict(list)   # (line, shape, stops inside, head) -> trips
for k, v in times.items():
    v.sort(); t = trips[k]; inside = [q for q in v if stops[q[1]][3]]
    if len(inside) > 1: runs[routes[t['route_id']]['route_short_name'], t['shape_id'], tuple(q[1] for q in inside), v[-1][1]].append((t['service_id'], inside))
shapes = collections.defaultdict(list)
for r in rows('shapes'): shapes[r['shape_id']].append((int(r['shape_pt_sequence']), X(r['shape_pt_lon']), Z(r['shape_pt_lat'])))

# ---------- the rails: a point every few metres, joined where they join in the map
STEP = 6.0; pts, ids, out, tun, lev = [], {}, collections.defaultdict(list), [], []
def node(p, key=None):
    if key is not None and key in ids: return ids[key]
    pts.append(p); tun.append(False); lev.append(0)
    if key is not None: ids[key] = len(pts) - 1
    return len(pts) - 1
def rule(q, t, kind): return next((r[kind] for r in q or () if (r.get('between') or [0, 1])[0] <= t <= (r.get('between') or [0, 1])[1]), None)
metro = []
for s in json.load(open(RAILS)):
    g = s['geometry']; m = [0]; p = [(X(a), Z(b)) for a, b in g]
    for a, b in zip(p, p[1:]): m.append(m[-1] + dist(a, b))
    if s['class'] == 'subway': metro += [(a, b, rule(s['level_rules'], (m[i] + m[i + 1]) / 2 / m[-1], 'value') or 0) for i, (a, b) in enumerate(zip(p, p[1:]))]
    if s['class'] not in ('standard_gauge', 'unknown'): continue
    if 'alta velocitat' in str((s['names'] or {}).get('primary', '')).lower(): continue
    last = None
    for i in range(len(p)):
        n = node(p[i], (round(g[i][0], 7), round(g[i][1], 7)))
        if last is not None:
            k = max(1, math.ceil(dist(p[i - 1], p[i]) / STEP)); a = last
            for j in range(1, k + 1):
                b = n if j == k else node((p[i - 1][0] + (p[i][0] - p[i - 1][0]) * j / k, p[i - 1][1] + (p[i][1] - p[i - 1][1]) * j / k)); out[a].append(b); out[b].append(a); t = (m[i - 1] + (m[i] - m[i - 1]) * j / k) / m[-1]
                tun[b] = 'is_tunnel' in (rule(s['rail_flags'], t, 'values') or ()) or (rule(s['rail_flags'], t, 'values') or []) == ['is_covered']; lev[b] = rule(s['level_rules'], t, 'value') or 0; a = b
        last = n
grid = collections.defaultdict(list)
for i, p in enumerate(pts): grid[int(p[0] // 20), int(p[1] // 20)].append(i)
def near(p, r): c = (int(p[0] // 20), int(p[1] // 20)); k = int(r // 20) + 1; return [i for a in range(-k, k + 1) for b in range(-k, k + 1) for i in grid.get((c[0] + a, c[1] + b), ()) if dist(pts[i], p) < r]
def unit(a, b): l = dist(a, b) or 1; return ((b[0] - a[0]) / l, (b[1] - a[1]) / l)
beside = {}
def second_right(a, b):
    """Whether another track runs beside this one on the right, seen from a to b."""
    if (a, b) not in beside:
        d = unit(pts[a], pts[b]); r = (-d[1], d[0]); p = pts[b]; hit = False
        for i in near(p, 8):
            v = (pts[i][0] - p[0], pts[i][1] - p[1]); s = v[0] * r[0] + v[1] * r[1]; u = v[0] * d[0] + v[1] * d[1]
            if 2.6 < s < 7 and abs(u) < 4 and any(abs(unit(pts[i], pts[j])[0] * d[0] + unit(pts[i], pts[j])[1] * d[1]) > .97 for j in out[i]): hit = True; break
        beside[a, b] = hit
    return beside[a, b]
def lay(shape, inside, taken=frozenset()):
    """The rails a line runs on: the shortest way near its shape, without sharp bends, and beside those of the other way."""
    g = [q[1:] for q in sorted(shapes[shape])]; fine = []
    for a, b in zip(g, g[1:]):
        k = max(1, math.ceil(dist(a, b) / 10)); fine += [(a[0] + (b[0] - a[0]) * j / k, a[1] + (b[1] - a[1]) * j / k) for j in range(k)]
    lo = min(range(len(fine)), key=lambda i: dist(fine[i], stops[inside[0]][1:3])); hi = min(range(len(fine)), key=lambda i: dist(fine[i], stops[inside[-1]][1:3]))
    if lo > hi: fine.reverse(); lo, hi = len(fine) - 1 - lo, len(fine) - 1 - hi   # the feed gives one line for both ways
    E = lambda p: X(BOX[0]) + 80 < p[0] < X(BOX[2]) - 80 and Z(BOX[3]) + 80 < p[1] < Z(BOX[1]) - 80
    for _ in range(40):
        if lo > 0 and E(fine[lo - 1]): lo -= 1
        if hi + 1 < len(fine) and E(fine[hi + 1]): hi += 1
    fine = fine[lo:hi + 1]; cells = collections.defaultdict(list)
    for p in fine: cells[int(p[0] // 60), int(p[1] // 60)].append(p)
    memo = {}
    def off(i):
        if i not in memo: p = pts[i]; c = (int(p[0] // 60), int(p[1] // 60)); memo[i] = min((dist(p, q) for a in (-1, 0, 1) for b in (-1, 0, 1) for q in cells.get((c[0] + a, c[1] + b), ())), default=999)
        return memo[i]
    way = unit(fine[0], fine[min(6, len(fine) - 1)]); goal = set(near(fine[-1], 40)); q = []; best = {}; prev = {}
    for i in near(fine[0], 40):
        for j in out[i]:
            d = unit(pts[i], pts[j])
            if d[0] * way[0] + d[1] * way[1] > .7: c = off(i) * 3 + 300 * second_right(i, j); heapq.heappush(q, (c, i, j)); best[i, j] = c
    while q:
        c, a, b = heapq.heappop(q)
        if c > best[a, b]: continue
        if b in goal and dist(pts[b], fine[-1]) < 40:
            path = [b, a]; k = (a, b)
            while k in prev: k = prev[k]; path.append(k[0])
            return path[::-1]
        d = unit(pts[a], pts[b])
        for n in out[b]:
            if n == a: continue
            e = unit(pts[b], pts[n]); t = d[0] * e[0] + d[1] * e[1]
            if t < .9: continue
            o = off(n)
            if o > 60: continue
            w = c + dist(pts[b], pts[n]) * (1 + (o / 12) ** 2 * .5 + .8 * second_right(b, n) + 1.5 * (n in taken)) + (1 - t) * 60
            if w < best.get((b, n), 1e18): best[b, n] = w; prev[b, n] = (a, b); heapq.heappush(q, (w, b, n))
    return None

# ---------- one line of rails for every way that is run; the shorter ones are parts of longer ones where they can be
def fits(shape, ss):
    g = [q[1:] for q in sorted(shapes[shape])]; return max(min(dist(stops[s][1:3], (a[0] + (b[0] - a[0]) * k / 4, a[1] + (b[1] - a[1]) * k / 4)) for a, b in zip(g, g[1:]) for k in range(4)) for s in ss)
for k in list(runs):   # some trips are filed under the shape of another branch
    if fits(k[1], k[2]) > 150: q = (k[0], min((c for c in sorted(shapes) if c.startswith('51_')), key=lambda c: fits(c, k[2])), *k[2:]); runs[q] += runs.pop(k)
paths, of, whole = [], {}, []
for k in sorted(runs, key=lambda k: -len(k[2])):
    if (k[1], k[2]) in of: continue
    had = next((i for i, ss in enumerate(whole) if any(ss[j:j + len(k[2])] == k[2] for j in range(len(ss)))), None)
    if had is not None: of[k[1], k[2]] = had; continue
    back = set().union(*(p for p, ss in zip(paths, whole) if any(a in ss and b in ss and ss.index(a) > ss.index(b) for a, b in zip(k[2], k[2][1:])))); w = lay(k[1], k[2], back)
    if not w: sys.exit(f'no rails for {k[0]} {k[1]}')
    of[k[1], k[2]] = len(paths); paths.append(w); whole.append(k[2])
def thin(p):
    """No two points on one spot."""
    q = [p[0]]
    for v in p[1:]:
        if dist(pts[v], pts[q[-1]]) > .4: q.append(v)
    return q
paths = [thin(p) for p in paths]

# ---------- the platforms of the map: middle, length and width
marks = json.load(open(sys.argv[3])); plats = []
for r in marks:
    t = r['source_tags']; t = dict(t) if isinstance(t, list) else t or {}
    if r['class'] != 'platform' or not r['geometry'] or t.get('bus') == 'yes' or t.get('subway') == 'yes' or t.get('tram') == 'yes': continue
    g = [(X(a), Z(b)) for a, b in r['geometry']]; l = max(dist(a, b) for a in g for b in g)
    if l < 120: continue
    plats.append((g, l, abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(g, g[1:] + g[:1]))) / 2 / l, t.get('ref')))
def platform(path, s):
    """The point of a way beside the middle of the platform where it stops, and how long and wide that is."""
    c = stops[s][1:3]; i = min(range(len(path)), key=lambda i: dist(pts[path[i]], c)); best = None
    for g, l, w, ref in plats:
        mid = (sum(p[0] for p in g) / len(g), sum(p[1] for p in g) / len(g))
        if dist(mid, c) > 260: continue
        j = min(range(len(path)), key=lambda j: dist(pts[path[j]], mid)); a, b = pts[path[max(0, j - 2)]], pts[path[min(len(path) - 1, j + 2)]]; d = unit(a, b); t = [((p[0] - pts[path[j]][0]) * d[0] + (p[1] - pts[path[j]][1]) * d[1]) for p in g]; mj = (min(t) + max(t)) / 2; j2 = min(range(max(0, j - 60), min(len(path), j + 60)), key=lambda k: abs((pts[path[k]][0] - pts[path[j]][0]) * d[0] + (pts[path[k]][1] - pts[path[j]][1]) * d[1] - mj)); off = min(dist(pts[path[k]], p) for p in g for k in range(max(0, j - 30), min(len(path), j + 30)))
        if best is None or off < best[0]: best = (off, j2, l, w, ref)
    return best if best and best[0] < 12 else (None, i, 160.0, 4.0, None)
halts = [{} for _ in paths]
for (shape, ss), i in of.items():
    for s in ss:
        if s not in halts[i]: halts[i][s] = platform(paths[i], s)

# ---------- how high they lie
f = json.load(open(PUB / 'land.json')); hq = array.array('H', zlib.decompress(base64.b64decode(f['h']))); nx, nz = f['nx'], f['nz']
for k in range(1, len(hq)): hq[k] = (hq[k] + (hq[k - 1] if k % nx else hq[k - nx])) & 65535
def land(x, z):
    u = min(max((x - f['x0']) / f['step'], 0), nx - 1.001); v = min(max((z - f['z0']) / f['step'], 0), nz - 1.001); i, j = int(u), int(v); p, r = u - i, v - j; k = j * nx + i; a, c = hq[k], hq[k + nx + 1]
    if p > r: m = hq[k + 1]; h = a + (m - a) * p + (c - m) * r
    else: m = hq[k + nx]; h = a + (m - a) * r + (c - m) * p
    return h / 64 - 20
def undo(v, by):
    a = d = 0; o = []
    for q in v: a += q; d += a; o.append(d / by)
    return o
T = json.load(open(PUB / 'transit' / 'track.json')); under = collections.defaultdict(list)   # metro and FGC: (x, z, height of the rail)
for t in T['tracks']:
    for k in t['pieces']:
        x, z, y = (undo(q, 100) for q in T['pieces'][k][:3])
        for i in range(len(x) - 1):
            for h in (0, .5): q = [a[i] + (a[i + 1] - a[i]) * h for a in (x, z, y)]; d = unit((x[i], z[i]), (x[i + 1], z[i + 1])); under[int(q[0] // 20), int(q[1] // 20)].append((*q, t['lines'][0], d))
# At Catalunya the metro runs on both sides at the same height: the two maps differ by a metre or so, and the walls need room.
beside = next((pts[p[q[1]]] for p, h in zip(paths, halts) for s_, q in h.items() if s_ == '78805'), None); push = {}
for p in paths:
    if beside is None: break
    want = []
    for a, v, b in zip(p[:1] + p, p, p[1:] + p[-1:]):
        d = unit(pts[a], pts[b]); o = pts[v]; k = 0.0
        if dist(o, beside) < 420:
            for q in (q for i in (-1, 0, 1) for j in (-1, 0, 1) for q in under.get((int(o[0] // 20) + i, int(o[1] // 20) + j), ()) if q[3] == 'L1' and abs(d[0] * q[4][0] + d[1] * q[4][1]) > .9):
                x, z = q[0] - o[0], q[1] - o[1]; e = z * d[0] - x * d[1]
                if abs(x * d[0] + z * d[1]) < 5 and abs(e) < 5.1 and 5.1 - abs(e) > abs(k): k = (abs(e) - 5.1) * (1 if e > 0 else -1)
        want.append(k)
    for _ in range(12): want = [w if abs(w) > abs(m) else m for w, m in zip(want, [(a + 2 * w + b) / 4 for a, w, b in zip(want[:1] + want, want, want[1:] + want[-1:])])] if _ < 6 else [(a + 2 * w + b) / 4 for a, w, b in zip(want[:1] + want, want, want[1:] + want[-1:])]
    for a, v, b, k in zip(p[:1] + p, p, p[1:] + p[-1:], want):
        if abs(k) > .02: d = unit(pts[a], pts[b]); push[v] = (pts[v][0] - d[1] * k, pts[v][1] + d[0] * k)
for v, q in push.items(): pts[v] = q
# The metro closes in on the west end of those platforms, so they lie a little to the east; and the rails along a platform keep their distance.
MOVE = {'78805': (33, -13)}
for p, h in zip(paths, halts):
    for s_, q in h.items():
        if s_ in MOVE: o = pts[p[q[1]]]; o = (o[0] + MOVE[s_][0], o[1] + MOVE[s_][1]); h[s_] = (q[0], min(range(len(p)), key=lambda k: dist(pts[p[k]], o)), *q[2:])
for s_ in sorted({s_ for h in halts for s_ in h}):
    l = [(p, h[s_][1]) for p, h in zip(paths, halts) if s_ in h]; p0, k0 = l[0]; line = [(pts[a], unit(pts[a], pts[b])) for a, b in zip(p0[max(0, k0 - 60):k0 + 60], p0[max(0, k0 - 60) + 1:k0 + 61])]; mid = pts[p0[k0]]; done = set(p0)
    def side(o):   # how far to the right of the first rail, and which way that is
        a, d = min(line, key=lambda q: dist(q[0], o)); return (o[1] - a[1]) * d[0] - (o[0] - a[0]) * d[1], d
    for p, k in l[1:]:
        if p[k] in done: continue
        want = side(pts[p[k]])[0]; new = {}
        for v in p[max(0, k - 60):k + 60]:
            if v in done: continue
            e, d = side(pts[v]); w = min(1, max(0, (165 - dist(pts[v], mid)) / 60))
            if w and abs(want - e) < 3: new[v] = (pts[v][0] - d[1] * (want - e) * w, pts[v][1] + d[0] * (want - e) * w)
        done |= set(p)
        for v, o in new.items(): pts[v] = o
links = collections.defaultdict(set); flat = set()
for p, h in zip(paths, halts):
    for a, b in zip(p, p[1:]): links[a].add(b); links[b].add(a)
    for _, i, *_ in h.values():
        for k in range(len(p)):
            if abs(k - i) < 30 and dist(pts[p[k]], pts[p[i]]) < 60: flat.add(p[k])
below, ground = set(), {}; hid = lambda v: tun[v] or lev[v] < 0   # a trench is roofed over: the land of the game has no such cuts
for p in paths:
    i = 0
    while i < len(p):
        if not hid(p[i]): i += 1; continue
        j = i
        while j + 1 < len(p) and hid(p[j + 1]): j += 1
        if sum(dist(pts[a], pts[b]) for a, b in zip(p[i:j], p[i + 1:j + 1])) > TUNNEL: below.update(p[i:j + 1])
        i = j + 1
for v in links:
    x, z = pts[v]; ground[v] = land(x, z)
def spread(bound, way):
    """The bound of every point that the steepest rail allows its neighbours. way 1: no higher than, -1: no lower than."""
    o = dict(bound); q = [(way * h, v) for v, h in o.items()]; heapq.heapify(q)
    while q:
        h, v = heapq.heappop(q)
        if h > way * o[v]: continue
        for w in links[v]:
            c = h + dist(pts[v], pts[w]) * (.003 if v in flat and w in flat else SLOPE)
            if w not in o or c < way * o[w] - 1e-6: o[w] = way * c; heapq.heappush(q, (c, w))
    return o

top = {v: ground[v] - COVER - (1.0 if v in flat else 0) for v in below}; bottom = {v: ground[v] + .15 for v in links if v not in below}; notes = {}
for p, h in zip(paths, halts):
    for s_, q in h.items():
        if s_ in DEEP: top.update({v: min(top[v], ground[p[q[1]]] - DEEP[s_]) for v in p[max(0, q[1] - 12):q[1] + 13] if v in top})
net = json.load(open(PUB / 'transit' / 'net.json')); halls = collections.defaultdict(list)
for q in net['stops']:
    if q[6]: halls[int(q[2] // 100), int(q[3] // 100)].append((q[2], q[3]))
def hall(x, z): return any(dist((x, z), h) < 55 for a in (-1, 0, 1) for b in (-1, 0, 1) for h in halls.get((int(x // 100) + a, int(z // 100) + b), ()))
NAVAS = next((q[2], q[3]) for q in net['stops'] if q[1] == 'Navas')
def beside_hall(v, x, z, l): return l == 'L1' and dist(pts[v], NAVAS) < 160 and hall(x, z)
def along(v): return [unit(pts[v], pts[w]) for w in links[v]]
for v in links:   # over or under the metro
    if v not in below: continue
    c = (int(pts[v][0] // 20), int(pts[v][1] // 20))
    for a in (-1, 0, 1):
        for b in (-1, 0, 1):
            for x, z, y, l, d in under.get((c[0] + a, c[1] + b), ()):
                e = dist((x, z), pts[v]); par = any(abs(d[0] * q[0] + d[1] * q[1]) > .96 for q in along(v))
                if beside_hall(v, x, z, l) and par and e < 7.5: top[v] = min(top[v], y - HALL + .6); continue   # no room beside those platforms: below them
                if e > 5.5 or par and e > 2.6: continue
                them = min(((dist(pts[v], ((p[0] + q[0]) / 2, (p[1] + q[1]) / 2)), k) for p, q, k in metro), default=(0, -2))[1]; o = OVER.get(l); side = o[1] if o and dist(o[0], pts[v]) < 80 else (1 if lev[v] >= them else -1)
                up, down = y + (HALL if hall(x, z) and not (o and side > 0) else TUBE), y - (HALL - .6 if v in flat else TUBE)
                if side > 0 and up > top[v] + .3: side = -1
                notes.setdefault((l, side), []).append((v, y))
                if side > 0: bottom[v] = max(bottom.get(v, -99), up)
                else: top[v] = min(top[v], down)
hi, lo = spread(top, 1), spread(bottom, -1); clash = [v for v in links if v in lo and lo[v] > hi[v] + .02]
lo = {v: min(h, hi[v]) for v, h in lo.items()}   # the street, the tunnels and the metro above win over what lies open beside them
y = {v: min(max(ground[v] + .15 if v not in below else ground[v] - WISH, lo.get(v, -99)), hi[v]) for v in links}
twin = {v: [w for w in near(pts[v], 11 if v in flat else 9) if w in links and w != v and abs(y[w] - y[v]) < 5 and lev[w] == lev[v]] for v in links}   # rails side by side lie at one height
for _ in range(300):
    y = {v: min(max((2 * y[v] + sum(y[w] for w in links[v]) * (3 if v in flat else 1) + (sum(y[w] for w in twin[v]) / len(twin[v]) * 2 if twin[v] else 0)) / (2 + len(links[v]) * (3 if v in flat else 1) + (2 if twin[v] else 0)), lo.get(v, -99)), hi[v]) for v in links}

# ---------- what the game reads: the same shape as public/data/transit, with numbers of its own
# Colours of the platforms are not measured: the plain finishes of these stations, under the orange of Rodalies.
STATIONS = {   # stop of the feed: (id in the game, name for a new one, wall, floor, ceiling, vault)
    '71801': ('sants-estacio', None, '#c9c7c0', '#8f8d88', '#8d8d8a', 0), '71802': ('passeig-de-gracia', None, '#dcdad2', '#8b8881', '#c4c3bd', 0), '78805': ('catalunya', None, '#d8d2c2', '#7d7a74', '#b9b7b0', 0),
    '78804': ('arc-de-triomf', None, '#d9d0b8', '#9b968b', '#d3cdbd', 1), '79009': ('clot', None, '#b9b6ae', '#8a8780', '#9c9a94', 0), '78806': ('la-sagrera', None, '#c6c3ba', '#8d8a83', '#a3a19b', 0), '78802': ('fabra-i-puig', None, '#c8c4b8', '#8d8a83', '#a3a19b', 0),
    '79004': ('sant-andreu', None, '#e2e0da', '#a09d96', '#d0cfca', 0), '78801': ('torre-baro-vallbona', None, '#c6c3ba', '#8d8a83', '#a3a19b', 0), '79400': ('estacio-de-franca', 'Estació de França', '#d8cba9', '#a59c8a', '#b9b7b0', 0),
    '72305': ('l-hospitalet-de-llobregat', "L'Hospitalet de Llobregat", *['#c6c3ba', '#8d8a83', '#a3a19b'], 0), '71708': ('bellvitge-gornal', 'Bellvitge | Gornal', *['#c6c3ba', '#8d8a83', '#a3a19b'], 0), '71707': ('el-prat-estacio', None, '#d5d3cc', '#8d8a83', '#a3a19b', 0),
    '72303': ('cornella-centre', None, *['#c6c3ba', '#8d8a83', '#a3a19b'], 0), '72302': ('sant-joan-despi', 'Sant Joan Despí', *['#c6c3ba', '#8d8a83', '#a3a19b'], 0), '78800': ('montcada-bifurcacio', 'Montcada Bifurcació', *['#c6c3ba', '#8d8a83', '#a3a19b'], 0), '79403': ('sant-adria-de-besos', 'Sant Adrià de Besòs', *['#c6c3ba', '#8d8a83', '#a3a19b'], 0)}
used = sorted({s for h in halts for s in h}); lost = [(s, stops[s][0]) for s in used if s not in STATIONS]
if lost: sys.exit(f'stations without a place in the game: {lost}')
def smooth(g, n):
    for _ in range(n): g = [g[0]] + [tuple((a[k] + 2 * b[k] + c[k]) / 4 for k in range(len(b))) for a, b, c in zip(g, g[1:], g[2:])] + [g[-1]]
    return g
def clean(n): return ' '.join(n.replace('Barcelona-', '').replace(' -', ' | ').replace('- ', ' | ').split())
names = sorted({r['route_short_name'] for r in routes.values()} & {k[0] for k in runs}, key=lambda n: int(n[1:])); info = {r['route_short_name']: r for r in routes.values()}
data = dict(lines=[dict(id=n, op='rodalies', kind='rail', name='Rodalies ' + n, color='#' + info[n]['route_color'].lower(), text='#ffffff', limit=120, stock='465', length=LONG) for n in names], stops=[], stations=[], join={}, looks={}, tracks=[], pieces=[[[], [], [], []]], doors=[['estacio-de-franca', 1240.0, 300.0, 270, 3, "Avinguda del Marquès de l'Argentera"]], heads=[], patterns=[], profiles=[], trips=[], days={})
place = []; serve = collections.defaultdict(set); size = {}
for i, (p, h) in enumerate(zip(paths, halts)):
    g = [(*pts[v], y[v], 0 if v in below else 1) for v in p]; m = [0]
    for a, b in zip(g, g[1:]): m.append(m[-1] + dist(a[:2], b[:2]))
    n = round(m[-1] / 5); r = []; j = 0
    for k in range(n + 1):
        q = m[-1] * k / n
        while j + 2 < len(m) and m[j + 1] < q: j += 1
        t = (q - m[j]) / max(1e-6, m[j + 1] - m[j]); r.append(tuple(g[j][c] + (g[j + 1][c] - g[j][c]) * t for c in range(3)) + (g[j][3],))
    s3 = smooth([q[:3] for q in r], 3); at = [0]
    for a, b in zip(s3, s3[1:]): at.append(at[-1] + dist(a[:2], b[:2]))
    kind = [1 if not q[3] else 3 if q[2] > land(q[0], q[1]) + 2.6 else 2 for q in r]; about = []; k = 0
    while k <= n:
        e = k
        while e + 1 <= n and kind[e + 1] == kind[k]: e += 1
        if not about or e - k >= 5 and about[-1][1] != kind[k]: about.append([round(at[k], 1), kind[k]])
        k = e + 1
    data['pieces'].append([second([q[c] for q in s3], 100) for c in range(3)] + [[c for q in about for c in q]]); mine = sorted({k[0] for k in runs if of[k[1], k[2]] == i}); st = []; place.append({})
    for s, q in h.items():
        mid = m[q[1]] / m[-1] * at[-1]; front = min(max(mid + HALF, LONG + 6), at[-1] - 1); k = min(range(n + 1), key=lambda k: abs(at[k] - mid)); place[i][s] = (len(data['stops']), front); st.append([len(data['stops']), round(front, 1)]); data['stops'].append([f'rodalies:{s}.{i}', clean(stops[s][0]), round(s3[k][0], 1), round(s3[k][1], 1), 0, 0, STATIONS[s][0]]); size.setdefault(s, []).append((q[2], q[3], s3[k]))
    data['tracks'].append(dict(lines=mine, dir=0, length=LONG, pieces=[i + 1], tail=0, head=0, stops=sorted(st, key=lambda q: q[1])))
service = collections.defaultdict(set); cal = {r['service_id']: r for r in rows('calendar')}; date = lambda s: datetime.date(int(s[:4]), int(s[4:6]), int(s[6:])); week = 'monday tuesday wednesday thursday friday saturday sunday'.split()
def dates(s): r = cal[s]; a, b = date(r['start_date']), date(r['end_date']); return {a + datetime.timedelta(k) for k in range((b - a).days + 1) if r[week[(a + datetime.timedelta(k)).weekday()]] == '1'}
on = {s: dates(s) for s in {q[0] for v in runs.values() for q in v}}; first, last = min(d for v in on.values() for d in v), max(d for v in on.values() for d in v)
patterns, profiles = {}, {}; days = collections.defaultdict(set)
for (line, shape, ss, end), v in sorted(runs.items()):
    i = of[shape, ss]; serve_ = [place[i][s] for s in ss]
    if any(b[1] <= a[1] for a, b in zip(serve_, serve_[1:])): sys.exit(f'{line} {shape} runs backwards at {ss}')
    head = clean(stops[end][0]); head in data['heads'] or data['heads'].append(head); key = (line, i, ss, head)
    for s in ss: serve[STATIONS[s][0]].add(line)
    if key not in patterns: patterns[key] = len(patterns); data['patterns'].append([names.index(line), 0, i, data['heads'].index(head), deltas([q[0] for q in serve_]), deltas([round(q[1]) for q in serve_])])
    for sv, t in v:
        t = [list(q) for q in t]   # whole minutes: where a train leaves in the minute it comes, it comes half a minute earlier
        for k in range(1, len(t)):
            go = (serve_[k][1] - serve_[k - 1][1]) / 25 + 20; t[k][2] = min(t[k][2], max(t[k][3] - 30, min(t[k][3] - 15, t[k - 1][3] + go)))
        run = tuple(c for k, q in enumerate(t) for c in (0 if k == 0 else q[2] - t[k - 1][3], q[3] - q[2])); p = (patterns[key], run)
        if p not in profiles: profiles[p] = len(profiles); data['profiles'].append([p[0], list(run)])
        days[profiles[p], t[0][2]] |= on[sv]
sets = {}; starts = collections.defaultdict(list)
for (p, t), d in days.items(): starts[p, sets.setdefault(frozenset(d), len(sets))].append(t)
for (p, k), v in sorted(starts.items()): data['trips'].append([p, k, deltas(sorted(v))])
run = [[k for d, k in sets.items() if first + datetime.timedelta(q) in d] for q in range((last - first).days + 1)]; data['days']['rodalies'] = dict(first=first.strftime('%Y%m%d'), sets=run, day=list(range(len(run))))
for s in used:
    id, name, wall, floor, roof, vault = STATIONS[s]; l, w, _ = max(size[s], key=lambda q: q[0]); mine = sorted(serve[id], key=lambda n: int(n[1:])); c = [q[2] for q in size[s]]; data['join'][id] = mine
    if name: data['stations'].append(dict(id=id, name=name, lines=mine, x=round(sum(q[0] for q in c) / len(c), 1), z=round(sum(q[1] for q in c) / len(c), 1), inside=id == 'estacio-de-franca'))
    data['looks'][id] = [dict(line='/'.join(mine), layout='side', shape='vault' if vault else 'box', length=min(LESS.get(s, 200), round(l)), platform=[round(min(max(w, 3), 7), 1)], wall=[dict([('from', 0), ('to', 2.3), ('color', wall), ('gloss', .3)])], ceiling=dict(color=roof, height=3.3), floor=dict(color=floor, edge='#e4e2dc'), band=dict(at=2.25, height=.42, color='#e87511'), bench=dict(color='#9a9c9e'))]
OUT.write_text(json.dumps(data, ensure_ascii=False, separators=(',', ':'))); print(OUT, round(OUT.stat().st_size / 1e6, 2), 'MB', len(paths), 'tracks', len(patterns), 'patterns', len(profiles), 'profiles', sum(len(v) for v in days.values()), 'trips', len(sets), 'services', first, last, 'clash', len(clash), max((round(lo.get(v, 0) - hi[v], 1) for v in clash), default=0))
if len(sys.argv) > 4:
    print(len(paths), 'ways', len(links), 'points', len(below), 'below, clash', len(clash), max((round(lo.get(v, 0) - hi[v], 1) for v in clash), default=0))
    steep = collections.Counter(min(9, int(abs(y[a] - y[b]) / max(1, dist(pts[a], pts[b])) * 100)) for a in links for b in links[a]); print('slope %', sorted(steep.items()))
    for p, h in zip(paths, halts): print([(stops[s][0][10:20], round(y[p[q[1]]], 1), round(ground[p[q[1]]], 1), round(max(y[v] for v in p[max(0, q[1] - 12):q[1] + 12]) - min(y[v] for v in p[max(0, q[1] - 12):q[1] + 12]), 2)) for s, q in h.items()])
    for l, q in notes.items(): print(l, [(round(pts[v][0]), round(pts[v][1]), 'metro', round(m, 1), 'mine', round(y[v], 1), 'street', round(ground[v], 1)) for v, m in q[::max(1, len(q) // 4)]])
    near_ = [(v, x, z, m, l, dist((x, z), pts[v])) for v in links for a in (-1, 0, 1) for b in (-1, 0, 1) for x, z, m, l, d in under.get((int(pts[v][0] // 20) + a, int(pts[v][1] // 20) + b), ()) if dist((x, z), pts[v]) < 3.4 and abs(m - y[v]) < 4.2]; print('too near', len(near_), collections.Counter((q[4], round(q[1], -2), round(q[2], -2), round(q[3] - y[q[0]])) for q in near_).most_common(20))
