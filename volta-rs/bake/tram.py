"""The tram of Barcelona for the game: rails, stops and real timetable, into data/tram.json.

python3 -I bake/tram.py GTFS_DIR OSM_TRAM.json

GTFS_DIR holds TBX/ and TBS/, unpacked from https://opendata.tram.cat/GTFS/zip/TBX.zip and TBS.zip (TRAM open data).
OSM_TRAM.json is Overpass output (`out geom`) with every way railway=tram in the area. Data of OpenStreetMap contributors, ODbL."""
import collections, csv, datetime, json, math, pathlib, sys

GTFS, OSM = pathlib.Path(sys.argv[1]), sys.argv[2]; OUT = pathlib.Path(__file__).resolve().parent.parent / 'data' / 'tram.json'
X = lambda lon: (float(lon) - 2.17) * 83641; Z = lambda lat: -(float(lat) - 41.387) * 111061; CELL = 512; LONG = 32.0; PAD = 45.0
def rows(op, f): return csv.DictReader(open(GTFS / op / (f + '.txt'), encoding='utf-8-sig'))
def sec(t): h, m, s = t.split(':'); return int(h) * 3600 + int(m) * 60 + int(s)
def deltas(v): return [b - a for a, b in zip([0] + v, v)]
def second(v, by): d = deltas([round(q * by) for q in v]); return deltas(d)

def full(n):
    """The feed shortens names; signs do not."""
    n = n.replace('_', ' ').replace('|', ' | ')
    for a, b in {'St.Adrià': 'de Sant Adrià', 'St.Adria': 'de Sant Adrià', 'C.C.': 'Consell Comarcal', 'V.O.': 'Vila Olímpica', 'L.Planes': 'Les Planes', 'Llevant-': 'Llevant | '}.items(): n = n.replace(a, b)
    return ' '.join(n.split())
ways = [(e.get('tags', {}), [(X(p['lon']), Z(p['lat'])) for p in e['geometry']]) for e in json.load(open(OSM))['elements'] if e['type'] == 'way' and e.get('tags', {}).get('railway') == 'tram']
grid = collections.defaultdict(list)
for t, g in ways:
    for a, b in zip(g, g[1:]):
        n = int(math.dist(a, b) // 10) + 1
        for k in {(int((a[0] + (b[0] - a[0]) * k / n) // 30), int((a[1] + (b[1] - a[1]) * k / n) // 30)) for k in range(n + 1)}: grid[k].append((a, b))
def snap(p, d):
    """The rail under a point, best one that runs its way."""
    best = (9e9, p)
    for i in (-1, 0, 1):
        for j in (-1, 0, 1):
            for a, b in grid.get((int(p[0] // 30) + i, int(p[1] // 30) + j), ()):
                ux, uz = b[0] - a[0], b[1] - a[1]; l = math.hypot(ux, uz)
                if l < .05: continue
                c = (ux * d[0] + uz * d[1]) / l
                if abs(c) < .8: continue
                t = max(0, min(1, ((p[0] - a[0]) * ux + (p[1] - a[1]) * uz) / l / l)); q = (a[0] + ux * t, a[1] + uz * t); e = math.dist(p, q) + (3.5 if c < 0 else 0)
                if e < best[0]: best = (e, q)
    return best[1] if best[0] < 8 else p
def free(p, d, s):
    """Whether a platform fits on one side of a track: no other rail runs through it."""
    for k in range(-14, 15, 2):
        q = (p[0] - d[1] * s * 2.8 + d[0] * k, p[1] + d[0] * s * 2.8 + d[1] * k)
        for i in (-1, 0, 1):
            for j in (-1, 0, 1):
                for a, b in grid.get((int(q[0] // 30) + i, int(q[1] // 30) + j), ()):
                    ux, uz = b[0] - a[0], b[1] - a[1]; l = ux * ux + uz * uz or 1; t = max(0, min(1, ((q[0] - a[0]) * ux + (q[1] - a[1]) * uz) / l))
                    if math.hypot(q[0] - a[0] - ux * t, q[1] - a[1] - uz * t) < 1.5: return False
    return True
def resample(g, step):
    m = [0]
    for a, b in zip(g, g[1:]): m.append(m[-1] + math.dist(a, b))
    n = max(1, round(m[-1] / step)); out = []; i = 0
    for k in range(n + 1):
        s = m[-1] * k / n
        while i + 2 < len(m) and m[i + 1] < s: i += 1
        t = (s - m[i]) / max(1e-6, m[i + 1] - m[i]); out.append((g[i][0] + (g[i + 1][0] - g[i][0]) * t, g[i][1] + (g[i + 1][1] - g[i][1]) * t))
    return out
def smooth(g, n):
    for _ in range(n): g = [g[0]] + [((a[0] + 2 * b[0] + c[0]) / 4, (a[1] + 2 * b[1] + c[1]) / 4) for a, b, c in zip(g, g[1:], g[2:])] + [g[-1]]
    return g
def track(g):
    g = smooth(resample([p for i, p in enumerate(g) if i == 0 or p != g[i - 1]], 4), 3); d = [(b[0] - a[0], b[1] - a[1]) for a, b in zip(g, g[1:] + [g[-1]])]; d[-1] = d[-2]
    g = smooth([snap(p, (u / math.hypot(u, w), w / math.hypot(u, w))) for p, (u, w) in zip(g, d)], 4)
    def on(a, b): l = math.dist(a, b) or 1; return (a[0] + (a[0] - b[0]) / l * PAD, a[1] + (a[1] - b[1]) / l * PAD)
    return smooth(resample([on(g[0], g[4])] + g + [on(g[-1], g[-5])], 5), 2)

out = dict(lines=[], stops=[], heads=[], patterns=[], paths=[], profiles=[], trips=[], days={}, cells=collections.defaultdict(lambda: collections.defaultdict(list)))
halts = {}
for op in ('TBX', 'TBS'):
    lines = {}
    for r in rows(op, 'routes'): lines[r['route_id']] = len(out['lines']); out['lines'].append(dict(id=r['route_short_name'], name=r['route_long_name'].replace('_', ' | '), op=op, color=r['route_color'], text=r['route_text_color'], limit=52, length=LONG))
    stops = {r['stop_id']: (r['stop_name'], X(r['stop_lon']), Z(r['stop_lat'])) for r in rows(op, 'stops')}; ids = {}
    shapes = collections.defaultdict(list)
    for r in rows(op, 'shapes'): shapes[r['shape_id']].append((int(r['shape_pt_sequence']), X(r['shape_pt_lon']), Z(r['shape_pt_lat'])))
    path = {}
    for k, v in shapes.items(): path[k] = (len(out['paths']), track([p[1:] for p in sorted(v)])); g = path[k][1]; out['paths'].append([second([p[0] for p in g], 100), second([p[1] for p in g], 100)])
    times = collections.defaultdict(list)
    for r in rows(op, 'stop_times'): times[r['trip_id']].append((int(r['stop_sequence']), r['stop_id'], sec(r['arrival_time']), sec(r['departure_time'])))
    days = collections.defaultdict(set); services = {}
    for r in rows(op, 'calendar_dates'):
        if r['exception_type'] == '1': days[r['date']].add(services.setdefault(r['service_id'], len(services)))
    date = lambda s: datetime.date(int(s[:4]), int(s[4:6]), int(s[6:])); first, last = min(days), max(days); sets = []; which = []
    for k in range((date(last) - date(first)).days + 1):
        s = sorted(days.get((date(first) + datetime.timedelta(k)).strftime('%Y%m%d'), ()))
        if s not in sets: sets.append(s)
        which.append(sets.index(s))
    out['days'][op] = dict(first=first, sets=sets, day=which)
    patterns, profiles, starts = {}, {}, collections.defaultdict(list)
    for r in rows(op, 'trips'):
        t = sorted(times[r['trip_id']])
        if len(t) < 2 or r['service_id'] not in services: continue
        key = (r['route_id'], r['shape_id'], tuple(q[1] for q in t))
        if key not in patterns:
            g = path[r['shape_id']][1]; m = [0]
            for a, b in zip(g, g[1:]): m.append(m[-1] + math.dist(a, b))
            at = []; lo = 0
            for _, s, *_ in t:
                p = stops[s][1:]; near = [math.dist(p, q) for q in g[lo:]]; floor = min(near[:max(12, len(near))]); i = lo + next(i for i, d in enumerate(near) if d < max(9, floor + 1)); 
                while i + 1 < len(g) and math.dist(p, g[i + 1]) < math.dist(p, g[i]): i += 1
                lo = i; at.append(round(m[i] + LONG / 2))
                if s not in ids:
                    ids[s] = len(out['stops']); a, b = g[max(0, i - 2)], g[min(len(g) - 1, i + 2)]; l = math.dist(a, b); d = ((b[0] - a[0]) / l, (b[1] - a[1]) / l); side = (p[0] - g[i][0]) * -d[1] + (p[1] - g[i][1]) * d[0]; side = 1 if side > 0 else -1; side = side if free(g[i], d, side) or not free(g[i], d, -side) else -side; name = full(stops[s][0]); out['stops'].append([name, round(g[i][0] - d[1] * side * 3, 1), round(g[i][1] + d[0] * side * 3, 1), side]); halts[(op, s)] = [round(g[i][0], 2), round(g[i][1], 2), round(d[0], 4), round(d[1], 4), side, name]
            assert all(b > a for a, b in zip(at, at[1:])), (op, key, at)
            head = full(stops[t[-1][1]][0]); head in out['heads'] or out['heads'].append(head)
            patterns[key] = len(out['patterns']); out['patterns'].append([lines[r['route_id']], 0, path[r['shape_id']][0], out['heads'].index(head), deltas([ids[q[1]] for q in t]), deltas(at)])
        run = tuple(v for i, q in enumerate(t) for v in (0 if i == 0 else q[2] - t[i - 1][3], q[3] - q[2])); p = (patterns[key], run)
        if p not in profiles: profiles[p] = len(out['profiles']); out['profiles'].append([p[0], list(run)])
        starts[(profiles[p], services[r['service_id']])].append(t[0][2])
    for (p, s), v in sorted(starts.items()): out['trips'].append([p, s, deltas(sorted(v))])
    print(op, len(lines), 'lines', len(patterns), 'patterns', len(profiles), 'profiles', sum(map(len, starts.values())), 'trips', first, last)
key = lambda x, z: f'{math.floor(x / CELL)}_{math.floor(z / CELL)}'
for t, g in ways:
    if t.get('service') == 'yard': continue
    wire = int('contact_line' in t.get('electrified', '') and t.get('tunnel') != 'yes')
    g = smooth(resample(g, 6), 1); run = [g[0]]
    for a, b in zip(g, g[1:]):
        run.append(b)
        if key(*a) != key(*b): out['cells'][key(*a)]['rail'].append([wire] + [round(q * 10) for p in run for q in p]); run = [a, b]
    out['cells'][key(*g[-1])]['rail'].append([wire] + [round(q * 10) for p in run for q in p])
for h in halts.values(): out['cells'][key(h[0], h[1])]['halt'].append(h)
OUT.write_text(json.dumps(out, ensure_ascii=False, separators=(',', ':'))); print(OUT, round(OUT.stat().st_size / 1e6, 2), 'MB', len(halts), 'platforms', sum(len(c['rail']) for c in out['cells'].values()), 'rails')
