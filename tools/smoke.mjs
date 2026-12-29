import { firefox } from 'playwright-core';
const b = await firefox.launch({ executablePath: process.cwd() + '/tools/firefox-wrap.sh', headless: true });
const p = await b.newPage();
const errs = [];
p.on('console', m => { if (m.type() === 'error') errs.push(m.text().slice(0, 200)); });
p.on('pageerror', e => errs.push('PAGEERROR: ' + String(e).slice(0, 300)));
await p.goto('http://127.0.0.1:5200/?q=low', { waitUntil: 'domcontentloaded', timeout: 30000 });
try {
  await p.waitForFunction(() => !!window.LDN, null, { timeout: 180000 });
  console.log('LDN ready');
} catch { console.log('LDN never appeared'); }
await p.waitForTimeout(8000);
const info = await p.evaluate(() => ({
  mode: window.LDN?.mode, q: window.LDN?.ui?.saved?.quality,
  every: window.LDN?.sky?.far?.every, seen: !!window.LDN?.sky?.far?.seen,
  canvas: !!document.querySelector('canvas'),
}));
console.log(JSON.stringify(info));
await p.screenshot({ path: 'volta-smoke.png' });
console.log('errors:', errs.length); for (const e of errs.slice(0, 8)) console.log(' -', e);
await b.close();
