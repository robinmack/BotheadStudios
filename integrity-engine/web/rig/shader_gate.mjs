// ★ THE BROWSER'S OWN VERDICT ON THE SHADERS (docs/46 row 118, 2026-12-28; decided by the Claude
// on Robin's Mac). A native device accepts WGSL a browser refuses (a `return` under a condition
// on per-pixel data leaves every later texture sample in non-uniform control flow), and no native
// gate or wasm compile sees it: the page drew nothing for five commits. This loads the built page
// in a real browser, FAILS ON ANY SHADER OR VALIDATION MESSAGE, photographs one frame of the
// canvas and FAILS IF THE FRAME IS EMPTY (one colour) or IS NOT THE FRAME THE NATIVE DEVICE DRAWS. Run by `scripts/browser-gate.sh`, which
// `scripts/test.sh` runs.
import { chromium } from 'playwright';
import { ARGS } from './_launch.mjs';
import { readFileSync, copyFileSync, mkdirSync } from 'node:fs';
const PORT = process.env.PORT, OUT = process.env.OUT || '/tmp/gf-browser-gate';
const b = await chromium.launch({ headless: false, args: ARGS });
const p = await b.newPage({ viewport: { width: 640, height: 400 } });
// ★ The gate asks for a window's build whole in a frame (`set_appearance_slice_ms(0)`, below), and
// on this page that one frame is 109 to 113 s of work (8.4 million texels at 13 µs each, measured
// 2026-12-30): the page answers nothing meanwhile. A photograph waited 30 s (the tool's own
// default) and the gate said "the page did not come up" of a page that had (docs/46 row 118).
// The gate's patience is for the build it asks for; it bounds nothing of the engine's.
p.setDefaultTimeout(Number(process.env.GATE_PATIENCE_MS || 300000));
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
  // ★ NO GROUND IS READ BEFORE THE PAGE SAYS A DETAIL WINDOW STANDS UNDER THE EYE AND THE FAR
  // FIELD IS WHOLE (`Terra::detail_window`; docs/46 row 118). Both are built over frames, a
  // slice a frame out of what the frame leaves; this display's frames leave nothing (a frame
  // here takes a third of a second), so the gate gives the build an unbounded slice, as a
  // rig may (`set_appearance_slice_ms(0)`).
  const WHOLE_MS = Number(process.env.GATE_WHOLE_MS || 120000);
  const whole = (inside) => p.waitForFunction((inside) => { const w = window.__terra.detail_window(); return w[0] === 1 && w[6] === inside && w[7] === 1; }, inside, { timeout: WHOLE_MS }).then(() => true, () => false);
  await p.evaluate(() => { const t = window.__terra; t.set_appearance_slice_ms(0); t.set_epoch_sun_over_lon(-8.5); t.place_camera(53.5, -8.5, 100.0, 0.0, -0.6); });
  // The page's own furniture is not the frame.
  await p.addStyleTag({ content: '* { visibility: hidden !important; } canvas { visibility: visible !important; }' });
  if (!(await whole(1))) failed.push(`no detail window stood under the eye with the far field whole in ${WHOLE_MS / 1000} s: the ground was not read as a visitor is meant to see it`);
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
  // ★ ONE RENDERER, ONE PICTURE (docs/46 row 118, 2026-12-28; decided by the Claude on Robin's
  // Mac). The page's canvas shows the codes the native device draws for the same frame, within
  // one code at every pixel: `the_frame_a_page_is_held_to` drew it (`PAGE_FRAME_OUT`). A page
  // showed light as codes with no display curve while every gate judged the native picture.
  // The frame is the sky (looking up, away from the Sun): nothing in it waits on what a page
  // builds over time or is served.
  const native = readFileSync(process.env.PAGE_FRAME_OUT);
  await p.evaluate(() => { const t = window.__terra; t.set_epoch_sun_over_lon(-8.5); t.place_camera(53.5, -8.5, 1.7, 0.0, 0.9); });
  let held = null;
  for (let tries = 0, before = ''; tries < 30; tries++) {
    await p.waitForTimeout(3000);
    const now = (await p.locator('canvas').first().screenshot({ path: `${OUT}/held.png` })).toString('base64');
    if (now === before) { held = now; break; }
    before = now;
  }
  // Every run's held frame is kept beside the native one it was held to (docs/46 row 118):
  // the plants a page holds on the workstation's display come and go between runs, and the
  // frame of the one run that held trees was overwritten before it could be placed.
  if (held) {
    try {
      mkdirSync(`${OUT}/kept`, { recursive: true });
      const stamp = new Date().toISOString().replace(/[:.]/g, '-');
      copyFileSync(`${OUT}/held.png`, `${OUT}/kept/held-${stamp}.png`);
      copyFileSync(process.env.PAGE_FRAME_OUT, `${OUT}/kept/native-${stamp}.rgba`);
    } catch (e) { console.log('browser gate: the held frame was not kept: ' + String(e).slice(0, 200)); }
  }
  if (!held) failed.push('the frame held to the native one never came to rest');
  else {
    const off = await p.evaluate(async ([b64, nat]) => {
      const img = new Image();
      img.src = 'data:image/png;base64,' + b64;
      await img.decode();
      const c = document.createElement('canvas');
      c.width = img.width; c.height = img.height;
      const g = c.getContext('2d');
      g.drawImage(img, 0, 0);
      const d = g.getImageData(0, 0, c.width, c.height).data;
      const n = Uint8Array.from(atob(nat), (ch) => ch.charCodeAt(0));
      if (n.length !== d.length) return { sized: [d.length, n.length] };
      // The sky is where the native frame says nothing is drawn in front of it (its
      // fourth byte, 255: the frame with no plant and no ground is the same there). What
      // stands in front of the sky is a set of plants a page builds by its own frame time,
      // and is counted apart (docs/46 row 118, 2026-12-31).
      let worst = 0, over = 0, sky = 0, front = 0, frontOver = 0, frontWorst = 0;
      const sum = [0, 0, 0, 0, 0, 0];
      for (let i = 0; i < d.length; i += 4) {
        let px = 0;
        for (let k = 0; k < 3; k++) { px = Math.max(px, Math.abs(d[i + k] - n[i + k])); sum[k] += d[i + k]; sum[3 + k] += n[i + k]; }
        if (n[i + 3] === 255) {
          sky++;
          worst = Math.max(worst, px);
          if (px > 1) over++;
        } else {
          front++;
          frontWorst = Math.max(frontWorst, px);
          if (px > 1) frontOver++;
        }
      }
      return { worst, over, sky, front, frontOver, frontWorst, pixels: d.length / 4, mean: sum.map((v) => +(v / (d.length / 4)).toFixed(1)) };
    }, [held, native.toString('base64')]);
    if (off.sized) failed.push(`the page's frame is ${off.sized[0]} bytes, the native one ${off.sized[1]}`);
    else {
      console.log(`browser gate: the page's sky against the native one: worst ${off.worst} codes, ${off.over} of ${off.sky} sky pixels over one; in front of the sky (the plants a page holds, counted apart) ${off.frontOver} of ${off.front} pixels over one, worst ${off.frontWorst}; means page ${off.mean.slice(0, 3)} native ${off.mean.slice(3)}`);
      if (off.sky === 0) failed.push('the native frame marks no sky: nothing was held to it');
      if (off.over > 0) failed.push(`the page's frame is not the native one: ${off.over} sky pixels over one code, worst ${off.worst}`);
    }
  }
  // ★ THE GROUND BEFORE ITS WINDOW STANDS IS THE GROUND WITH IT STANDING (docs/46 row 118,
  // 2026-12-28; decided by the Claude on Robin's Mac). Outside a window the ground was its
  // texel lit as a sheet, and inside one the stand's counted look, which is what the blades
  // drawn on it show: on a page whose window had not stood, bright blades ended in a line on
  // dark ground (1.5 times apart in light), and no native gate saw it, because each forces its
  // window whole. Here the grass site is read from 4 m twice from the page's own canvas, as
  // light: with the window left standing somewhere else, then with it standing under the eye.
  // Row band by row band the two are within the level law, 4.72 % (docs/73 section 2b).
  // (The blades themselves are not in these frames: this display's page holds too few.)
  const LEVEL_LAW = 0.0472;
  const rested = async (name) => {
    for (let tries = 0, before = ''; tries < 30; tries++) {
      await p.waitForTimeout(3000);
      const now = (await p.locator('canvas').first().screenshot({ path: `${OUT}/${name}.png` })).toString('base64');
      if (now === before) return now;
      before = now;
    }
    return null;
  };
  const bands = (b64) => p.evaluate(async (b64) => {
    const img = new Image();
    img.src = 'data:image/png;base64,' + b64;
    await img.decode();
    const c = document.createElement('canvas');
    c.width = img.width; c.height = img.height;
    const g = c.getContext('2d');
    g.drawImage(img, 0, 0);
    const d = g.getImageData(0, 0, c.width, c.height).data;
    // The display's curve undone: light.
    const lin = (v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
    const N = 8, out = [];
    for (let k = 0; k < N; k++) {
      const s = [0, 0, 0]; let n = 0;
      for (let y = Math.floor(k * c.height / N); y < Math.floor((k + 1) * c.height / N); y++) for (let x = 0; x < c.width; x++) {
        const i = (y * c.width + x) * 4;
        for (let ch = 0; ch < 3; ch++) s[ch] += lin(d[i + ch]);
        n++;
      }
      out.push(s.map((v) => v / n));
    }
    return out;
  }, b64);
  await p.evaluate(() => window.__terra.place_camera(-25.0, 134.0, 1.0e5, 0.0, -1.5));
  if (!(await whole(1))) failed.push('no window stood at the place the gate leaves one');
  await p.evaluate(() => { const t = window.__terra; t.set_appearance_slice_ms(1e-9); t.place_camera(53.5, -8.5, 4.0, 0.0, -0.8); });
  const beforeShot = await rested('ground-before-window');
  const outside = await p.evaluate(() => Array.from(window.__terra.detail_window()));
  if (outside[6] !== 0) failed.push('the ground meant to be read outside a window was inside one');
  await p.evaluate(() => window.__terra.set_appearance_slice_ms(0));
  if (!(await whole(1))) failed.push('no detail window came to stand under the eye');
  const standingShot = await rested('ground-window-standing');
  if (!beforeShot || !standingShot) failed.push('the ground never came to rest');
  else {
    const [a, b] = [await bands(beforeShot), await bands(standingShot)];
    let worst = 0;
    for (let k = 0; k < a.length; k++) for (let ch = 0; ch < 3; ch++) worst = Math.max(worst, Math.abs(a[k][ch] / b[k][ch] - 1));
    const mid = (x) => x[4].map((v) => v.toFixed(3)).join('/');
    console.log(`browser gate: the ground before its window stands against the ground with it standing: worst band ${(worst * 100).toFixed(1)} % apart in light (bound ${(LEVEL_LAW * 100).toFixed(2)} %); a middle band ${mid(a)} against ${mid(b)}`);
    if (worst > LEVEL_LAW) failed.push(`the ground before its window stands is ${(worst * 100).toFixed(1)} % from the ground with it standing (bound ${(LEVEL_LAW * 100).toFixed(2)} %)`);
  }
} catch (e) {
  failed.push('the page did not come up: ' + String(e).slice(0, 300));
}
await b.close();
for (const t of said) console.log('browser gate: THE BROWSER SAID: ' + t);
if (said.length) failed.push(`${said.length} shader or validation messages`);
if (failed.length) { console.log('browser gate: FAILED: ' + failed.join('; ')); process.exit(1); }
console.log('browser gate: passed (no shader or validation message; the frame is not empty; it is the native frame within one code; the ground before its window is the ground with it)');
