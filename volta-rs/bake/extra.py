"""What the city's own files leave out, taken from OpenStreetMap (ODbL): python3 volta-rs/bake/extra.py FOLDER
FOLDER holds the answers of bake/extra.overpass, one file a tile (b*.json: buildings; x_land.json: gardens, walls, schools).
Writes volta-rs/data/extra.json: for every cell of 512 m the houses that are missing, churches, lawns and pitches, walls, trees."""
import array, base64, collections, glob, json, math, os, random, re, struct, sys
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'); IN = sys.argv[1]; CELL = 512
TYPE = {'float32': 'f', 'uint32': 'I', 'int32': 'i', 'uint16': 'H', 'int16': 'h', 'uint8': 'B', 'int8': 'b'}
class Pack:
    def __init__(s, p):
        b = open(p, 'rb').read()
        if b[:1] == b'[': b = b''.join(base64.b64decode(x) for x in json.loads(b))
        n = struct.unpack('<I', b[4:8])[0]; s.h = json.loads(b[8:8 + n]); s.b = b; s.o = 8 + n
    def get(s, k):
        q = s.h['sections'].get(k)
        if not q: return []
        a = array.array(TYPE[q[0]]); a.frombytes(s.b[s.o + q[1]:s.o + q[1] + q[2] * a.itemsize]); return a
at = lambda p: ((p['lon'] - 2.17) * 83641, -(p['lat'] - 41.387) * 111061)
def area(r): return sum(r[i - 1][0] * r[i][1] - r[i][0] * r[i - 1][1] for i in range(len(r))) / 2
def inside(r, x, z):
    c = False; j = len(r) - 1
    for i in range(len(r)):
        a, b = r[i], r[j]
        if (a[1] > z) != (b[1] > z) and x < (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0]: c = not c
        j = i
    return c
def edge(r, x, z):
    m = 1e9
    for i in range(len(r)):
        a, b = r[i - 1], r[i]; dx, dz = b[0] - a[0], b[1] - a[1]; t = max(0, min(1, ((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz or 1))); m = min(m, math.hypot(a[0] + dx * t - x, a[1] + dz * t - z))
    return m
def box(r):
    """The narrowest box round an outline: middle, direction of its long side, half length, half width."""
    best = None
    for i in range(len(r)):
        a, b = r[i - 1], r[i]; l = math.hypot(b[0] - a[0], b[1] - a[1])
        if l < .5: continue
        d = ((b[0] - a[0]) / l, (b[1] - a[1]) / l); u = [p[0] * d[0] + p[1] * d[1] for p in r]; v = [p[1] * d[0] - p[0] * d[1] for p in r]; q = (max(u) - min(u), max(v) - min(v))
        if best is None or q[0] * q[1] < best[0]: best = (q[0] * q[1], d, (max(u) + min(u)) / 2, (max(v) + min(v)) / 2, q[0] / 2, q[1] / 2)
    _, d, u, v, a, b = best; m = (d[0] * u - d[1] * v, d[1] * u + d[0] * v)
    return (m, d, a, b) if a >= b else (m, (-d[1], d[0]), b, a)
cells = {tuple(map(int, os.path.basename(f)[:-5].split('_'))) for f in glob.glob(ROOT + '/public/data/cells/*.json') if re.match(r'^-?\d+_-?\d+\.json$', os.path.basename(f))}
cell = lambda x, z: (int(x // CELL), int(z // CELL))
grid = collections.defaultdict(list); homes = {}
for k in cells:
    p = Pack(f'{ROOT}/public/data/cells/{k[0]}_{k[1]}.json'); a, xy, rs, h, year = p.get('ring.at'), p.get('ring.xy'), p.get('rings'), p.get('h'), p.get('year')
    for i in range(min(len(h), p.h.get('own', 1 << 30))):
        R = [[(xy[2 * j], xy[2 * j + 1]) for j in range(a[q], a[q + 1])] for q in range(rs[i], rs[i + 1])]
        if not R or len(R[0]) < 3: continue
        xs, zs = [q[0] for q in R[0]], [q[1] for q in R[0]]; H = homes[(k, i)] = (min(xs), min(zs), max(xs), max(zs), R, year[i])
        for u in range(int(H[0] // 32), int(H[2] // 32) + 1):
            for v in range(int(H[1] // 32), int(H[3] // 32) + 1): grid[(u, v)].append((k, i))
def home(x, z):
    for q in grid.get((int(x // 32), int(z // 32)), ()):
        b = homes[q]
        if b[0] <= x <= b[2] and b[1] <= z <= b[3] and inside(b[4][0], x, z) and not any(inside(r, x, z) for r in b[4][1:]): return q
def samples(r, s):
    xs, zs = [p[0] for p in r], [p[1] for p in r]; x = min(xs) + s / 2
    while x < max(xs):
        z = min(zs) + s / 2
        while z < max(zs):
            if inside(r, x, z): yield x, z
            z += s
        x += s
marks = [(m['x'], m['z'], [[(p[0] + m['x'], p[1] + m['z']) for p in r] for r in m['covers'] + m['solid']]) for m in json.load(open(ROOT + '/volta-rs/assets/city.json'))['marks']]
known = lambda x, z: any(any(inside(r, x, z) for r in R) for mx, mz, R in marks if abs(mx - x) < 400 and abs(mz - z) < 400)
out = collections.defaultdict(lambda: collections.defaultdict(list)); r1 = lambda r: [round(v * 10) for p in r for v in p]
shapes = {}
for f in glob.glob(IN + '/b*.json'):
    for e in json.load(open(f))['elements']:
        t = e.get('tags', {})
        if e['type'] == 'way' and 'geometry' in e: shapes[e['id']] = ([at(p) for p in e['geometry']], t)
        elif e['type'] == 'relation':
            for k, m in enumerate(m for m in e.get('members', []) if m.get('role') == 'outer' and len(m.get('geometry', [])) > 3 and m['geometry'][0] == m['geometry'][-1]): shapes[(e['id'], k)] = ([at(p) for p in m['geometry']], t)
land = [([at(p) for p in e['geometry']], e.get('tags', {})) for e in json.load(open(IN + '/x_land.json'))['elements'] if e['type'] == 'way' and 'geometry' in e]
land += [([at(p) for p in m['geometry']], e.get('tags', {})) for e in json.load(open(IN + '/x_land.json'))['elements'] if e['type'] == 'relation' for m in e.get('members', []) if m.get('role') == 'outer' and len(m.get('geometry', [])) > 3 and m['geometry'][0] == m['geometry'][-1]]
num = lambda s, d: float(re.match(r'[\d.]+', s).group()) if s and re.match(r'\d', s) else d
SKIP = {'ruins', 'construction', 'roof', 'no', 'demolished', 'canopy', 'carport', 'tent', 'bridge'}; new = []; HOLY = re.compile('Esgl|Parr|Capel|Santua|Bas[ií]l|Conv|Monest|Orator|Ermita|Templ|Caputx|Sant|Nuestra|Nostra|Mare de D|Iglesia')
n = collections.Counter(); done = []
# churches first: they take the place of the plain block the land register knows
for key, (r, t) in shapes.items():
    holy = t.get('building') in ('church', 'cathedral', 'chapel', 'basilica') or (t.get('amenity') == 'place_of_worship' and t.get('religion', 'christian') == 'christian' and HOLY.search(t.get('name', '')))
    if not holy or len(r) < 4 or abs(area(r)) < 60 or t.get('building') == 'apartments': continue
    m, d, a, b = box(r)
    if cell(*m) not in cells or known(*m) or any(math.hypot(m[0] - q[0], m[1] - q[1]) < 14 for q in done): continue
    under = collections.Counter(filter(None, (home(x, z) for x, z in samples(r, max(1.5, b / 6))))); year = 0
    if under: year = homes[under.most_common(1)[0][0]][5]
    for q, c in under.items():
        if sum(inside(r, x, z) for x, z in samples(homes[q][4][0], 2.5)) > .5 * max(1, sum(1 for _ in samples(homes[q][4][0], 2.5))): out[q[0]]['hide'].append(q[1])
    fill = abs(area(r)) / max(1, 4 * a * b); b = b * (max(.62, min(1, fill * 1.12)))
    if b > 16: b = 16
    done.append(m); out[cell(*m)]['church'].append([round(m[0], 1), round(m[1], 1), round(d[0], 3), round(d[1], 3), round(a, 1), round(b, 1), year, num(t.get('height'), 0), t.get('name', '')]); n['churches'] += 1
for key, (r, t) in shapes.items():
    A = abs(area(r)) if len(r) > 3 else 0
    if A < 30 or t.get('building') in SKIP or t.get('location') == 'underground' or t.get('layer', '0').startswith('-'): continue
    m = (sum(p[0] for p in r) / len(r), sum(p[1] for p in r) / len(r))
    if cell(*m) not in cells or known(*m) or any(math.hypot(m[0] - q[0], m[1] - q[1]) < 9 for q in done): continue
    l = list(samples(r, max(2, math.sqrt(A) / 8)))
    if not l or sum(home(x, z) is not None for x, z in l) > .12 * len(l) or sum(known(x, z) for x, z in l[::5]): continue
    kind = t.get('building'); big = kind in ('industrial', 'warehouse', 'retail', 'hangar') or A > 9000; fl = num(t.get('building:levels'), 0)
    h = num(t.get('height'), 0) or (fl * 3.1 + 1 if fl else 11 if big else 13 if kind in ('apartments', 'residential') and A > 160 else 9 if kind in ('school', 'hospital', 'public', 'office', 'commercial') else 3.2 if kind in ('garage', 'garages', 'service', 'shed', 'hut') else 6.5)
    if r[0] == r[-1]: r = r[:-1]
    out[cell(*m)]['house'].append([round(h, 1), 5 if big else 2, 1 if kind in ('retail', 'commercial', 'apartments') else 0] + r1(r)); new.append(r); n['houses'] += 1; n['m2'] += A
taken = collections.defaultdict(list)
for r in new:
    for u in range(int(min(p[0] for p in r) // 32), int(max(p[0] for p in r) // 32) + 1):
        for v in range(int(min(p[1] for p in r) // 32), int(max(p[1] for p in r) // 32) + 1): taken[(u, v)].append(r)
free = lambda x, z: home(x, z) is None and not any(inside(r, x, z) for r in taken.get((int(x // 32), int(z // 32)), ())) and not known(x, z)
rnd = random.Random(7); lawns = {'garden': 0, 'grass': 0, 'park': 0, 'pitch': 1, 'swimming_pool': 2, 'playground': 3}; pitches = []
for r, t in land:
    k = t.get('leisure') if t.get('leisure') in lawns else 'grass' if t.get('landuse') == 'grass' else None
    if k is None or len(r) < 4 or r[0] != r[-1]: continue
    A = abs(area(r)); m = (sum(p[0] for p in r) / len(r), sum(p[1] for p in r) / len(r))
    if A < (8 if k == 'swimming_pool' else 25) or A > 60000 or cell(*m) not in cells or known(*m): continue
    s = t.get('surface', ''); kind = lawns[k]
    if k == 'pitch': kind = 0 if s in ('grass', 'artificial_turf') or t.get('sport') == 'soccer' else 4 if t.get('sport') in ('tennis', 'padel') or s == 'clay' else 1; pitches.append(r)
    if k != 'park': out[cell(*m)]['lawn'].append([kind] + r1(r[:-1])); n[k] += 1
    if k in ('garden', 'park'): # trees where the city's own list has none is left to the game, which knows them
        for _ in range(min(60, int(A / 95) + 1)):
            x, z = m[0] + rnd.uniform(-1, 1) * 60, m[1] + rnd.uniform(-1, 1) * 60
            b = (min(p[0] for p in r), min(p[1] for p in r), max(p[0] for p in r), max(p[1] for p in r)); x, z = rnd.uniform(b[0], b[2]), rnd.uniform(b[1], b[3])
            if inside(r, x, z) and edge(r, x, z) > 1.2 and all(free(x + a, z + c) for a, c in ((0, 0), (2.2, 0), (-2.2, 0), (0, 2.2), (0, -2.2))): out[cell(x, z)]['tree'].append([round(x, 1), round(z, 1)]); n['trees'] += 1
for r, t in land: # school yards: trees along the edge and here and there, never on a pitch
    if t.get('amenity') not in ('school', 'college', 'kindergarten') or len(r) < 4: continue
    m = (sum(p[0] for p in r) / len(r), sum(p[1] for p in r) / len(r)); A = abs(area(r))
    if cell(*m) not in cells or A > 90000: continue
    n['schools'] += 1; P = [p for p in pitches if abs(p[0][0] - m[0]) < 250 and abs(p[0][1] - m[1]) < 250]
    for x, z in samples(r, 7.5):
        x += rnd.uniform(-2, 2); z += rnd.uniform(-2, 2); near = edge(r, x, z)
        if rnd.random() < (.7 if near < 7 else .16) and near > 1.4 and all(free(x + a, z + c) for a, c in ((0, 0), (2.4, 0), (-2.4, 0), (0, 2.4), (0, -2.4))) and not any(inside(p, x, z) for p in P): out[cell(x, z)]['tree'].append([round(x, 1), round(z, 1)]); n['trees'] += 1
    a = list(r); L = [a[i] for i in range(len(a))]
    out[cell(*m)]['wall'].append([3] + r1(L))
KIND = {'wall': 0, 'retaining_wall': 0, 'city_wall': 0, 'fence': 1, 'hedge': 2}; H = {0: 2.0, 1: 1.7, 2: 1.5}
for r, t in land:
    k = KIND.get(t.get('barrier'))
    if k is None or len(r) < 2: continue
    m = r[len(r) // 2]
    if cell(*m) in cells and not known(*m): out[cell(*m)]['wall'].append([k] + r1(r)); n[t['barrier']] += 1
os.makedirs(ROOT + '/volta-rs/data', exist_ok=True); f = ROOT + '/volta-rs/data/extra.json'
json.dump({f'{k[0]}_{k[1]}': v for k, v in sorted(out.items())}, open(f, 'w', encoding='utf-8'), separators=(',', ':'), ensure_ascii=False); print(dict(n), round(os.path.getsize(f) / 1e6, 2), 'MB')
