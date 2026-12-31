"""Rails or platforms of an area, from Overture Maps (data of OpenStreetMap contributors, ODbL), for bake/rodalies.py. Needs pyarrow; reads only what lies in the box, a few minutes.

    python3 bake/overture.py transportation segment rail 2.05,41.32,2.24,41.475 RAIL.json
    python3 bake/overture.py base infrastructure transit 2.05,41.32,2.24,41.475 PLATFORMS.json"""
import json, re, struct, sys, time, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor
import pyarrow.compute as pc, pyarrow.parquet as pq

THEME, TYPE, SUB, BOX, OUT = sys.argv[1:6]; BOX = [float(v) for v in BOX.split(',')]; HOME = 'https://overturemaps-us-west-2.s3.us-west-2.amazonaws.com/'; RELEASE = '2026-12-16.0'
def files(prefix):
    out, more = [], ''
    while True:
        x = urllib.request.urlopen(HOME + '?list-type=2&prefix=' + prefix + more).read().decode(); out += [(k, int(n)) for k, n in re.findall(r'<Key>([^<]+)</Key>.*?<Size>(\d+)</Size>', x)]; m = re.search('<NextContinuationToken>([^<]+)', x)
        if not m: return out
        more = '&continuation-token=' + urllib.parse.quote(m[1], safe='')
class Far:
    """A file on the server, read a range at a time; its last megabytes at once, where the table of contents is."""
    mode, closed = 'rb', False
    def __init__(self, key, n): self.key, self.n, self.p, self.end = key, n, 0, None
    def seek(self, o, how=0): self.p = o if how == 0 else self.p + o if how == 1 else self.n + o; return self.p
    def tell(self): return self.p
    def size(self): return self.n
    def readable(self): return True
    def seekable(self): return True
    def writable(self): return False
    def flush(self): pass
    def close(self): self.closed = True
    def fetch(self, a, b):
        for k in range(4):
            try: return urllib.request.urlopen(urllib.request.Request(HOME + self.key, headers={'Range': f'bytes={a}-{b - 1}'}), timeout=90).read()
            except OSError:
                if k == 3: raise
                time.sleep(1 + k)
    def read(self, n=-1):
        if n < 0: n = self.n - self.p
        if self.end is None: a = max(0, self.n - 4_000_000); self.end = (a, self.fetch(a, self.n))
        a, b = self.end; s = self.p; self.p += n
        return b[s - a:s - a + n] if s >= a else self.fetch(s, s + n) if n else b''
def take(file):
    f = pq.ParquetFile(Far(*file)); m = f.metadata; col = {m.row_group(0).column(i).path_in_schema: i for i in range(m.num_columns)}; out = []
    for i in range(m.num_row_groups):
        s = lambda k: m.row_group(i).column(col['bbox.' + k]).statistics
        if s('xmin').min > BOX[2] or s('xmax').max < BOX[0] or s('ymin').min > BOX[3] or s('ymax').max < BOX[1]: continue
        t = f.read_row_group(i); b = t['bbox'].combine_chunks(); a = pc.and_
        t = t.filter(a(a(pc.less_equal(b.field('xmin'), BOX[2]), pc.greater_equal(b.field('xmax'), BOX[0])), a(pc.less_equal(b.field('ymin'), BOX[3]), pc.greater_equal(b.field('ymax'), BOX[1])))); out += t.filter(pc.equal(t['subtype'], SUB)).to_pylist()
    return out
def points(b):
    k = struct.unpack('<I', b[1:5])[0]; at = {1: 5, 2: 9, 3: 13}.get(k); n = 1 if k == 1 else struct.unpack('<I', b[at - 4:at])[0] if at else 0
    return [struct.unpack('<2d', b[at + 16 * i:at + 16 * i + 16]) for i in range(n)]
with ThreadPoolExecutor(12) as ex: rows = [r for l in ex.map(take, files(f'release/{RELEASE}/theme={THEME}/type={TYPE}/')) for r in l]
for r in rows: r['geometry'] = points(r['geometry'])
json.dump(rows, open(OUT, 'w'), default=str); print(len(rows), SUB)
