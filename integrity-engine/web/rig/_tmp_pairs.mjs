import { chromium } from 'playwright';
import { ARGS } from './_launch.mjs';
const b = await chromium.launch({ headless: false, args: [...ARGS] });
const p = await b.newPage({ viewport: { width: 1280, height: 800 } });
p.on('pageerror', (e) => console.log('PAGE ERROR', String(e).slice(0, 300)));
await p.goto(`http://127.0.0.1:5209/terra.html?sun=-8.5`, { waitUntil: 'load' });
await p.waitForFunction(() => window.__terra, undefined, { timeout: 120000 });
const t0 = Date.now();
await p.waitForFunction(() => window.__terra.far_field_state()[0] > 64, undefined, { timeout: 900000, polling: 2000 });
console.log('far field settled after', (Date.now() - t0) / 1000, 's');
await p.addStyleTag({ content: '#hud, nav, button, .panel, .hud, header, footer { display: none !important; }' });
for (const [name, alt, pitch, wait] of [['1-orbit', 2.0e7, -1.5, 15000], ['2-400km', 4.0e5, -1.5, 30000], ['3-63km', 6.3e4, -1.5, 30000], ['4-10km', 1.0e4, -0.6, 30000], ['5-100m', 100, -0.3, 40000], ['6-eye', 1.7, -0.15, 40000]]) {
  await p.evaluate(([alt, pitch]) => { const t = window.__terra; t.set_epoch_sun_over_lon(-8.5); t.place_camera(53.5, -8.5, alt, 0.0, pitch); }, [alt, pitch]);
  await p.waitForTimeout(wait);
  const n = await p.evaluate(() => { const t = window.__terra; return [t.flora_count(), Array.from(t.detail_window()).map((x) => Math.round(x * 100) / 100)]; });
  console.log(name, 'plants held, window', JSON.stringify(n));
  await p.screenshot({ path: `${process.env.OUT}/${name}-new2-off.png` });
}
await b.close();
