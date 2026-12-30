// Where the browser game is read from: this repository, or the folder in VOLTA_JS, a copy of a newer version (README.md, "New things from the browser game"). Nothing is ever written there.
import path from 'node:path'; import { fileURLToPath, pathToFileURL } from 'node:url';
const dir = process.env.VOLTA_JS ? path.resolve(process.env.VOLTA_JS) + '/' : fileURLToPath(new URL('../../', import.meta.url));
export const ROOT = dir.replaceAll('\\', '/'), BASE = pathToFileURL(dir).href;
