"""The hillside tracks over Barcelona (Carretera and Passeig de les Aigües), into data/trail.json.

python3 -I bake/trail.py OSM.json      Overpass output (`out geom`) with the ways of those names. Data of OpenStreetMap contributors, ODbL."""
import json, math, pathlib, sys
OUT = pathlib.Path(__file__).resolve().parent.parent / 'data' / 'trail.json'; ways = []
for e in json.load(open(sys.argv[1]))['elements']:
    t = e.get('tags', {})
    if e['type'] != 'way' or t.get('name') not in ('Carretera de les Aigües', 'Passeig de les Aigües') or t.get('highway') not in ('track', 'path', 'service', 'residential'): continue
    if t.get('access') == 'private' and t['highway'] != 'track': continue
    g = [((p['lon'] - 2.17) * 83641, -(p['lat'] - 41.387) * 111061) for p in e['geometry']]; bare = int(t['highway'] in ('track', 'path') and t.get('surface') not in ('asphalt', 'concrete', 'wood', 'paving_stones') and t.get('tunnel') != 'yes' and t.get('bridge') != 'yes')
    ways.append([(p, bare) for p in g])
lines = []
while ways:
    l = ways.pop(max(range(len(ways)), key=lambda i: len(ways[i]))); more = True
    while more:
        more = False
        for end in (0, -1):
            tip = l[end][0]; before = l[1 if end == 0 else -2][0]; best = None
            for i, w in enumerate(ways):
                for q in (w, w[::-1]):
                    if math.dist(q[0][0], tip) < .5:
                        a = (tip[0] - before[0], tip[1] - before[1]); b = (q[1][0][0] - tip[0], q[1][0][1] - tip[1]); c = (a[0] * b[0] + a[1] * b[1]) / (math.hypot(*a) * math.hypot(*b) or 1)
                        if best is None or c > best[0]: best = (c, i, q)
            if best and best[0] > -.3: ways.pop(best[1]); l = l + best[2][1:] if end else best[2][::-1][:-1] + l; more = True
    if sum(math.dist(a[0], b[0]) for a, b in zip(l, l[1:])) > 60: lines.append(l)
OUT.write_text(json.dumps([[round(v, 1) for (x, z), b in l for v in (x, z, b)] for l in lines], separators=(',', ':'))); print(len(lines), 'tracks', [round(sum(math.dist(a[0], b[0]) for a, b in zip(l, l[1:]))) for l in lines], OUT.stat().st_size)
