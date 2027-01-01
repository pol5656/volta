// Steam Audio, by Valve (Apache 2.0): the library that src/steam.rs loads, so that sounds come from where they are. It is Valve's own build, and too large to keep here.
// Out of the 180 MB of the package only the file for this computer is fetched. Its bytes are checked against what they were when this was written; a game without it has sound all the same.
import fs from 'node:fs'; import zlib from 'node:zlib'; import { createHash } from 'node:crypto';
const URL = 'https://github.com/ValveSoftware/steam-audio/releases/download/v4.8.1/steamaudio_4.8.1.zip', SIZE = 181171027;
const FILES = {
  'win32-x64': ['windows-x64/phonon.dll', 'ca3dbc01dbc24492717011e80f6a51404ca143ae344ca660971d2c983f1e058d'],
  'linux-x64': ['linux-x64/libphonon.so', 'faf7c4d69e0f104366f6553cda38d3f946f761f7db223baf12663f6fbf2387da'],
  'darwin-x64': ['osx/libphonon.dylib', '7cedf26c7e1fdb378971989236c52af6723246226381f14da855a028f142f92c'],
};
FILES['darwin-arm64'] = FILES['darwin-x64'];
const sum = b => createHash('sha256').update(b).digest('hex');
/** Bytes from `a` up to, and without, `b`. Three tries: a download may break off. */
async function part(a, b) {
  for (let i = 0; ; i++) try {
    const r = await (globalThis.webFetch ?? fetch)(URL, { headers: { Range: `bytes=${a}-${b - 1}` }, signal: AbortSignal.timeout(240000) }); if (r.status !== 206) throw new Error('the server answered ' + r.status);
    const d = Buffer.from(await r.arrayBuffer()); if (d.length !== b - a) throw new Error('the download broke off'); return d;
  } catch (e) { if (i > 1) throw e; }
}
/** Returns what there is to say about it; throws if there is no library afterwards. */
export async function steam(out) {
  const f = FILES[`${process.platform}-${process.arch}`]; if (!f) throw new Error(`no Steam Audio for ${process.platform} ${process.arch}`); const [name, want] = f, to = out + name.split('/')[1];
  if (fs.existsSync(to) && sum(fs.readFileSync(to)) === want) return 'there already';
  const end = await part(SIZE - 65536, SIZE), e = end.lastIndexOf(Buffer.from([0x50, 0x4b, 5, 6])); if (e < 0) throw new Error('not a zip file'); const n = end.readUInt32LE(e + 12), at = end.readUInt32LE(e + 16), list = await part(at, at + n);
  for (let o = 0; o + 46 <= list.length && list.readUInt32LE(o) === 0x02014b50;) {
    const len = list.readUInt16LE(o + 28), file = list.toString('utf8', o + 46, o + 46 + len); if (file !== 'steamaudio/lib/' + name) { o += 46 + len + list.readUInt16LE(o + 30) + list.readUInt16LE(o + 32); continue; }
    const from = list.readUInt32LE(o + 42), head = await part(from, from + 30), start = from + 30 + head.readUInt16LE(26) + head.readUInt16LE(28), raw = await part(start, start + list.readUInt32LE(o + 20)), d = list.readUInt16LE(o + 10) ? zlib.inflateRawSync(raw) : raw;
    if (sum(d) !== want) throw new Error('the file is not what it should be'); fs.mkdirSync(out, { recursive: true }); fs.writeFileSync(to + '.new', d); fs.renameSync(to + '.new', to); return `fetched, ${(raw.length / 1e6).toFixed(0)} MB`;
  }
  throw new Error(name + ' is not in the package');
}
