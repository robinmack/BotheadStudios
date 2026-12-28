// ★ THE BROWSER'S OWN VERDICT ON THE SHADERS (docs/46 row 118, 2026-12-28; decided by the Claude
// on Robin's Mac). A native device accepts WGSL a browser refuses (a `return` under a condition
// on per-pixel data leaves every later texture sample in non-uniform control flow), and no native
// gate or wasm compile sees it: the page drew nothing for five commits. This loads the built page
// in a real browser, FAILS ON ANY SHADER OR VALIDATION MESSAGE, photographs one frame of the
// canvas and FAILS IF THE FRAME IS EMPTY (one colour). Run by `scripts/browser-gate.sh`, which
// `scripts/test.sh` runs.
import { chromium } from 'playwright';
import { ARGS } from './_launch.mjs';
const PORT = process.env.PORT, OUT = process.env.OUT || '/tmp/gf-browser-gate';
const b = await chromium.launch({ headless: false, args: ARGS });
const p = await b.newPage({ viewport: { width: 640, height: 400 } });
const said = [];
p.on('console', (m) => {
  const t = m.text();
  if (/wgsl|shadermodule|pipeline|validation|is invalid|uncaptured|panick/i.test(t)) said.push(t.slice(0, 600));
});
p.on('pageerror', (e) => said.push('PAGE ERROR ' + String(e).slice(0, 600)));
let failed = [];
try {
  await p.goto(`http://127.0.0.1:${PORT}/terra.html?sun=-8.5`, { waitUntil: 'load' });
  await p.waitForFunction(() => window.__terra, null, { timeout: 120000 });
  await p.evaluate(() => { const t = window.__terra; t.set_epoch_sun_over_lon(-8.5); t.place_camera(53.5, -8.5, 100.0, 0.0, -0.6); });
  // The page's own furniture is not the frame.
  await p.addStyleTag({ content: '* { visibility: hidden !important; } canvas { visibility: visible !important; }' });
  await p.waitForTimeout(Number(process.env.GATE_WAIT_MS || 20000));
  // ★ The page a visitor is served shows the plants by the table counted at build time, from
  // the frames in which it first shows them: it does not wait for a count (docs/46 row 118).
  const count = await p.evaluate(() => Array.from(window.__terra.canopy_count()));
  console.log(`browser gate: the plants' table: shown ${count[3]}, the build's ${count[6]}, ${count[4].toFixed(0)} ms counted here`);
  if (count[3] !== 1 || count[6] !== 1) failed.push("the page did not take the plants' table counted at its build");
  const shot = await p.locator('canvas').first().screenshot({ path: `${OUT}/frame.png` });
  // How many colours the frame holds, counted in the page (node holds no PNG decoder).
  const colours = await p.evaluate(async (b64) => {
    const img = new Image();
    img.src = 'data:image/png;base64,' + b64;
    await img.decode();
    const c = document.createElement('canvas');
    c.width = img.width; c.height = img.height;
    const g = c.getContext('2d');
    g.drawImage(img, 0, 0);
    const d = g.getImageData(0, 0, c.width, c.height).data;
    const seen = new Set();
    for (let i = 0; i < d.length; i += 4) seen.add((d[i] << 16) | (d[i + 1] << 8) | d[i + 2]);
    return seen.size;
  }, shot.toString('base64'));
  console.log(`browser gate: the frame holds ${colours} colours (${OUT}/frame.png)`);
  if (colours < 2) failed.push('the frame is empty: one colour');
} catch (e) {
  failed.push('the page did not come up: ' + String(e).slice(0, 300));
}
await b.close();
for (const t of said) console.log('browser gate: THE BROWSER SAID: ' + t);
if (said.length) failed.push(`${said.length} shader or validation messages`);
if (failed.length) { console.log('browser gate: FAILED: ' + failed.join('; ')); process.exit(1); }
console.log('browser gate: passed (no shader or validation message; the frame is not empty)');
