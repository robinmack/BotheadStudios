// ★ THE ZOOM FROM SPACE TO THE GROUND, MEASURED (2026-12-21). Robin: "the ability to zoom in on Planet
// Earth from space smoothly at a reasonable framerate with resolution/complexity improving as we get
// closer, working within the confines of graphic power available."
//
// One continuous descent — altitude falls geometrically, a fixed time per decade — with render()
// paced to ~60 Hz as a vsynced browser would (CLAUDE.md rule 4b: an uncapped rig invents stalls).
// Every frame is recorded twice over: render() ms, and the gap between animation frames, which also
// sees work OUTSIDE render (tile decode, add_tile, GC). A settled frame rate cannot see any of this:
// the HUD read 227 fps at 7 km on the day this rig found 0.8–1.2 s freezes at eight altitudes and
// ~3 fps between 30 km and 10 km.
//
// BOUNDS (exit 1 when broken). FRAME_MS = 33.3 is ROBIN'S DECISION of 2026-12-21: asked whether 60 Hz
// is what "a reasonable framerate" means, she said "30 Hz is enough". (It ran at a provisional 16.7
// for one day.) GAP_MS = 50 is the rig author's, kept as it was: no single frame longer than one
// and a half of hers. In every altitude band: p99 of render() <= FRAME_MS, and no frame gap over
// GAP_MS — or, where the control below says this display cannot show gaps, no render() over it.
//
//   scripts/rig.sh terra_zoom_descent.mjs            # local build
//   URL=https://integrity.bothead.net/terra.html scripts/rigshot.sh terra_zoom_descent.mjs
//   NO_STILLS=1 skips the settled stills; STILLS_ONLY=1 takes only them. LAT/LON/TOP/BOTTOM/SECS.
//   STEPPED=<file.mp4> writes the frame-stepped clip (one picture per engine frame) and nothing else.
import { launch, PORT, OUT as RIG_OUT } from './_launch.mjs';
// WORLD=<name> loads another world file (e.g. WORLD=moon); SUN_EAST=<deg> puts the sun that far
// east of the site instead of over it (a low light for a body whose picture is its relief).
const WORLD = process.env.WORLD ? `?world=${process.env.WORLD}` : '';
const URL = (process.env.URL || `http://127.0.0.1:${PORT}/terra.html`) + WORLD;
const SUN_LON = (+(process.env.LON || 158.23)) + (+(process.env.SUN_EAST || 0));
const OUT = process.env.ZOOM_OUT || RIG_OUT;
const FRAME_MS = +(process.env.FRAME_MS || 33.3), GAP_MS = +(process.env.GAP_MS || 50);
let broken = 0;
const [LAT, LON] = [+(process.env.LAT || 54.34), +(process.env.LON || 158.23)];
const TOP = +(process.env.TOP || 2.0e7), BOTTOM = +(process.env.BOTTOM || 5), SECS = +(process.env.SECS || 66);
const STILLS = (process.env.STILLS || '20000000,3000000,500000,100000,30000,7000,2000,500,100,20,5').split(',').map(Number);
const b = await launch();
// ★ THE CONTROL (2026-12-21). This headless display presents about once a second, and a page with a
// WebGPU canvas loses 250–450 ms of animation frames each time it does — a bare canvas that only
// clears, with no engine on the page, shows it; an empty page does not. So a frame gap here is a
// fact about the engine only where the control is quiet. It is measured first, every run; when it
// is not quiet the gap bound is reported as UNMEASURABLE rather than as broken, and render() —
// which the artefact does not touch — carries the verdict alone.
const CONTROL = `<!doctype html><canvas id=c width=1280 height=800 style="width:1280px;height:800px"></canvas><script type=module>
const a = await navigator.gpu.requestAdapter(); const d = await a.requestDevice();
const ctx = document.getElementById('c').getContext('webgpu'); ctx.configure({ device: d, format: navigator.gpu.getPreferredCanvasFormat() });
let k = 0, last = performance.now(); window.__g = [];
const f = () => { const n = performance.now(); window.__g.push(n - last); last = n; const e = d.createCommandEncoder(); e.beginRenderPass({ colorAttachments: [{ view: ctx.getCurrentTexture().createView(), clearValue: { r: (k++ % 100) / 100, g: 0.3, b: 0.5, a: 1 }, loadOp: 'clear', storeOp: 'store' }] }).end(); d.queue.submit([e.finish()]); requestAnimationFrame(f); };
requestAnimationFrame(f);
</script>`;
let controlGap = 0;
{
  const c = await b.newPage({ viewport: { width: 1280, height: 800 } });
  const u = new globalThis.URL('/__control_canvas.html', URL).href;
  await c.route(u, (r) => r.fulfill({ contentType: 'text/html', body: CONTROL }));
  await c.goto(u, { waitUntil: 'load' });
  await c.waitForFunction(() => window.__g && window.__g.length > 30, { timeout: 60000 });
  await c.evaluate(() => { window.__g.length = 0; });
  await c.waitForTimeout(8000);
  const g = await c.evaluate(() => window.__g);
  controlGap = Math.max(0, ...g);
  console.log(`control (a bare WebGPU canvas, no engine, 8 s): ${g.length} frames, ${g.filter((x) => x > 100).length} gaps over 100 ms, worst ${controlGap.toFixed(0)} ms` + (controlGap > GAP_MS ? ' — THE DISPLAY ITSELF BREAKS THE GAP BOUND; gaps below are not the engine\'s alone' : ''));
  await c.close();
}
const gapsMeasurable = controlGap <= GAP_MS;
const p = await b.newPage({ viewport: { width: 1280, height: 800 } });
const t0 = Date.now();
const log = [];
p.on('console', (m) => { const t = m.text(); if (/appearance:/.test(t)) log.push([(Date.now() - t0) / 1000, t.slice(0, 360)]); });
p.on('pageerror', (e) => console.log(`  [pageerror] ${String(e).slice(0, 300)}`));
// Errors and warnings the page prints are part of the run: a WebGPU validation error drops the
// whole frame (the canvas shows black for it) and says so only here.
let peakTiles = 0;
const complaints = [];
p.on('console', (m) => { if (m.type() === 'error' || m.type() === 'warning') complaints.push([(Date.now() - t0) / 1000, m.text().slice(0, 400)]); });
// What the descent asked of the network: tiles of the body's own height pyramid (served from
// this origin under /bodies/) and tiles of a finer set from anywhere else. Counted from the
// first frame of the descent; a tile held is its picture, its heights and its smoothed surface.
const fetched = { body: 0, set: 0, bytes: 0 };
p.on('requestfinished', async (r) => {
  const u = r.url(); if (!/\.png(\?|$)/.test(u)) return;
  if (/\/bodies\//.test(u)) fetched.body++; else if (!u.startsWith(`http://127.0.0.1:${PORT}/`) || /\/tiles\//.test(u)) fetched.set++; else return;
  try { fetched.bytes += (await r.sizes()).responseBodySize; } catch { /* a cached answer has none */ }
});
await p.goto(URL, { waitUntil: 'load' });
await p.waitForFunction(() => !!window.__terra, { timeout: 90000 });
await p.waitForTimeout(10000);

// ★ STEPPED=<file.mp4>: THE FRAME-STEPPED CLIP (2026-12-22, docs/46 row 104). The descent is driven
// by FRAME NUMBER, not by the clock, and the canvas is read after every render(): exactly one
// picture per engine frame, at 30 a second. Its TIMING IS SYNTHETIC — it shows what each frame
// looked like, not how long it took; the real-time intervals come from a run without it and are
// published beside it. Why: the real-time clip (CLIP=) is filmed on this machine's headless
// display, which stops every page with a WebGPU canvas for 250–500 ms once a second (the control
// above measures it with no engine on the page). Those pauses were in every clip published before
// this, and Robin saw them: "there seem to be pauses in the video roughly every second".
if (process.env.STEPPED) {
  const { spawn } = await import('node:child_process');
  const ff = spawn('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'image2pipe', '-framerate', '30', '-c:v', 'mjpeg', '-i', '-',
    '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-crf', '23', '-movflags', '+faststart', process.env.STEPPED], { stdio: ['pipe', 'inherit', 'inherit'] });
  const ffDone = new Promise((r) => ff.on('close', r));
  let written = 0;
  await p.exposeFunction('__frame', async (b64) => { written++; if (!ff.stdin.write(Buffer.from(b64, 'base64'))) await new Promise((r) => ff.stdin.once('drain', r)); });
  await p.evaluate(({ LAT, LON, TOP, SUN_LON }) => { const t = window.__terra; t.set_epoch_sun_over_lon(SUN_LON); t.place_camera(LAT, LON, TOP, 0.0, -1.5); }, { LAT, LON, TOP, SUN_LON });
  await p.waitForTimeout(6000);
  const HOLD = +(process.env.HOLD_SECS || 8);
  const rendered = await p.evaluate(async ({ LAT, LON, TOP, BOTTOM, SECS, HOLD }) => {
    const t = window.__terra, c = document.querySelector('canvas');
    const orig = t.render.bind(t);
    t.render = () => {}; // the page's own loop draws nothing; every frame is one of these
    const n = Math.round(SECS * 30), hold = Math.round(HOLD * 30);
    let k = 0;
    for (let i = 0; i < n + hold; i++) {
      const s = Math.min(1, i / (n - 1));
      t.place_camera(LAT, LON, TOP * Math.pow(BOTTOM / TOP, s), 0.0, -1.5);
      t.advance(1 / 30); // the picture's time: each frame is shown a thirtieth of a second
      orig(); k++;
      await window.__frame(c.toDataURL('image/jpeg', 0.92).slice(23));
      await new Promise((r) => setTimeout(r, 0)); // let what the frame asked for arrive
    }
    delete t.render;
    return k;
  }, { LAT, LON, TOP, BOTTOM, SECS, HOLD });
  ff.stdin.end(); await ffDone;
  console.log(`frame-stepped clip: ${process.env.STEPPED} — ${rendered} engine frames, ${written} pictures written (one each: ${rendered === written ? 'yes' : 'NO'}), 30 a second; TIMING SYNTHETIC`);
  await b.close();
  process.exit(rendered === written ? 0 : 1);
}

if (!process.env.STILLS_ONLY) {
  await p.evaluate(({ LAT, LON, TOP, SUN_LON }) => { const t = window.__terra; t.set_epoch_sun_over_lon(SUN_LON); t.place_camera(LAT, LON, TOP, 0.0, -1.5); }, { LAT, LON, TOP, SUN_LON });
  await p.waitForTimeout(6000);
  // CLIP=<file.webm>: film the canvas IN THE PAGE (captureStream → MediaRecorder), in real time, so
  // a freeze is a held picture of its true length. Not the screen: this headless display shows
  // about one new frame a second (rigvideo.sh on this rig: "DELIVERED ~1.1 fps"), which films a
  // slideshow whatever the engine does. The recorder costs the page some time of its own, so read
  // frame times from a run WITHOUT it.
  if (process.env.CLIP) {
    await p.evaluate(() => {
      const c = document.querySelector('canvas');
      const rec = new MediaRecorder(c.captureStream(30), { mimeType: 'video/webm;codecs=vp9', videoBitsPerSecond: 6_000_000 });
      window.__clip = []; rec.ondataavailable = (e) => { if (e.data.size) window.__clip.push(e.data); };
      window.__clipDone = new Promise((r) => { rec.onstop = r; });
      rec.start(1000); window.__rec = rec;
    });
  }
  const tStart = Date.now();
  await p.evaluate(({ LAT, LON, TOP, BOTTOM, SECS }) => {
    const t = window.__terra;
    const orig = t.render.bind(t);
    window.__f = []; // [t_s, alt_m, render_ms, raf_gap_ms, tiles]
    let last = 0, lastRaf = performance.now(), worstGap = 0;
    const start = performance.now();
    const tick = () => { const n = performance.now(); worstGap = Math.max(worstGap, n - lastRaf); lastRaf = n; requestAnimationFrame(tick); };
    requestAnimationFrame(tick);
    t.render = () => {
      const now = performance.now();
      if (now - last < 16.6) return;
      last = now;
      const s = Math.min(1, (now - start) / (SECS * 1000));
      const alt = TOP * Math.pow(BOTTOM / TOP, s);
      t.place_camera(LAT, LON, alt, 0.0, -1.5);
      const a = performance.now(); orig(); const ms = performance.now() - a;
      // Where the engine says the frame's time went (docs/46 row 104): [before, housekeeping, mesh, window build, after, slice given, level shown].
      const ph = t.frame_phases ? Array.from(t.frame_phases()) : null;
      window.__f.push([(now - start) / 1000, alt, ms, worstGap, window.__tiles ? window.__tiles() : -1, ph]);
      worstGap = 0;
    };
  }, { LAT, LON, TOP, BOTTOM, SECS });
  await p.waitForTimeout((SECS + 25) * 1000);
  const f = await p.evaluate(() => window.__f);
  peakTiles = Math.max(...f.map((x) => x[4]));
  if (process.env.CLIP) {
    const { writeFileSync, appendFileSync } = await import('node:fs');
    const n = await p.evaluate(async () => { window.__rec.stop(); await window.__clipDone; window.__blob = new Blob(window.__clip, { type: 'video/webm' }); return window.__blob.size; });
    writeFileSync(process.env.CLIP, '');
    for (let o = 0; o < n; o += 4 << 20) {
      const b64 = await p.evaluate(async ({ o }) => { const b = new Uint8Array(await window.__blob.slice(o, o + (4 << 20)).arrayBuffer()); let s = ''; for (let i = 0; i < b.length; i += 0x8000) s += String.fromCharCode.apply(null, b.subarray(i, i + 0x8000)); return btoa(s); }, { o });
      appendFileSync(process.env.CLIP, Buffer.from(b64, 'base64'));
    }
    console.log(`clip: ${process.env.CLIP} (${(n / 1e6).toFixed(1)} MB, the canvas at 30 fps in real time; ON THIS MACHINE'S DISPLAY IT HOLDS THE DISPLAY'S ONCE-A-SECOND PAUSES — publish STEPPED= instead)`);
  }
  const q = (a, x) => a.length ? a.slice().sort((m, n) => m - n)[Math.min(a.length - 1, Math.floor(a.length * x))] : NaN;
  console.log(`descent ${TOP} m → ${BOTTOM} m in ${SECS} s over (${LAT}, ${LON}); ${f.length} paced frames`);
  console.log('  altitude band        frames  render p50   p99    max |  frame gap p50   p99    max | >33ms >100ms | tiles');
  const bands = [[1e7, 3e7], [1e6, 1e7], [1e5, 1e6], [3e4, 1e5], [1e4, 3e4], [3e3, 1e4], [1e3, 3e3], [300, 1e3], [100, 300], [30, 100], [5.01, 30]];
  const row = (name, fr) => {
    if (!fr.length) return;
    const r = fr.map((x) => x[2]), g = fr.map((x) => x[3]);
    const bad = q(r, .99) > FRAME_MS || (gapsMeasurable ? Math.max(...g) : Math.max(...r)) > GAP_MS; if (bad) broken++;
    console.log(`${bad ? '✗' : ' '} ${name.padEnd(20)} ${String(fr.length).padStart(5)}  ${q(r, .5).toFixed(2).padStart(9)} ${q(r, .99).toFixed(1).padStart(6)} ${Math.max(...r).toFixed(0).padStart(6)} | ${q(g, .5).toFixed(1).padStart(12)} ${q(g, .99).toFixed(0).padStart(6)} ${Math.max(...g).toFixed(0).padStart(6)} | ${String(g.filter((x) => x > 33).length).padStart(5)} ${String(g.filter((x) => x > 100).length).padStart(6)} | ${fr[fr.length - 1][4]}`);
  };
  const named = (lo, hi) => `${lo >= 1000 ? lo / 1000 + ' km' : lo + ' m'} – ${hi >= 1000 ? hi / 1000 + ' km' : hi + ' m'}`;
  for (const [lo, hi] of bands) row(`${lo >= 1000 ? lo / 1000 + ' km' : lo + ' m'} – ${hi >= 1000 ? hi / 1000 + ' km' : hi + ' m'}`, f.filter((x) => x[1] >= lo && x[1] < hi));
  row('held at the bottom', f.filter((x) => x[1] <= BOTTOM * 1.001));
  // The window build's share of the frame, per band, and the slice it was given.
  if (f.some((x) => x[5])) {
    console.log('  altitude band        build share of render() | build ms p50   p99 | slice given p50   min | mesh ms p50   p99 | level shown (first → last)');
    for (const [lo, hi] of bands) {
      const fr = f.filter((x) => x[1] >= lo && x[1] < hi && x[5]);
      if (!fr.length) continue;
      const b = fr.map((x) => x[5][3]), sl = fr.map((x) => x[5][5]), me = fr.map((x) => x[5][2]);
      const share = 100 * b.reduce((a, c) => a + c, 0) / fr.reduce((a, c) => a + c[2], 0);
      console.log(`  ${named(lo, hi).padEnd(20)} ${share.toFixed(0).padStart(22)}% | ${q(b, .5).toFixed(1).padStart(12)} ${q(b, .99).toFixed(1).padStart(5)} | ${q(sl, .5).toFixed(1).padStart(15)} ${Math.min(...sl).toFixed(1).padStart(5)} | ${q(me, .5).toFixed(1).padStart(11)} ${q(me, .99).toFixed(1).padStart(11)} | ${fr[0][5][6]} → ${fr[fr.length - 1][5][6]}`);
    }
  }
  // Where a frame's time goes at the median and the mean, per band: everything the window's
  // slice is what is left after.
  if (f.some((x) => x[5])) {
    console.log('  altitude band        mean ms: before  housekeeping  mesh  window  after | render | frames with mesh work, with plant work | window: made ready, handed over, building, waiting for tiles, done');
    for (const [lo, hi] of bands) {
      const fr = f.filter((x) => x[1] >= lo && x[1] < hi && x[5]);
      if (!fr.length) continue;
      const mean = (k) => fr.reduce((a, x) => a + x[5][k], 0) / fr.length;
      const plants = fr.filter((x) => x[5][8] > 0.5).length, mesh = fr.filter((x) => x[5][2] > 0.5).length;
      console.log(`  ${named(lo, hi).padEnd(20)} ${mean(0).toFixed(1).padStart(15)} ${mean(1).toFixed(1).padStart(13)} ${mean(2).toFixed(1).padStart(5)} ${mean(3).toFixed(1).padStart(7)} ${mean(4).toFixed(1).padStart(6)} | ${(fr.reduce((a, x) => a + x[2], 0) / fr.length).toFixed(1).padStart(6)} | ${(100 * mesh / fr.length).toFixed(0)}%, ${(100 * plants / fr.length).toFixed(0)}% | ${[1, 2, 3, 4, 0].map((k) => (100 * fr.filter((x) => x[5][11] === k).length / fr.length).toFixed(0) + '%').join(', ')}`);
    }
  }
  const slow = f.slice().sort((m, n) => n[2] - m[2]).slice(0, 8);
  {
    const pl = f.filter((x) => x[5] && x[5][8] > 20).sort((a, b) => b[5][8] - a[5][8]);
    const by = {};
    for (const x of pl) { const k = String(x[5][12]); (by[k] ||= []).push(x[5][8]); }
    console.log('plant slices over 20 ms, by stage (began x10 + ended; 1 siting, 2 placing, 3 to the device, 0 done): ' +
      Object.entries(by).map(([k, v]) => `${k}: ${v.length} frames, worst ${Math.max(...v).toFixed(1)} ms`).join(' | '));
  }
  if (slow[0][5]) console.log('slowest render() calls, where the time went (before / housekeeping / mesh / window build / after; slice given): ' + slow.slice(0, 5).map((x) => `${x[2].toFixed(0)} ms @ ${x[1] >= 1000 ? (x[1] / 1000).toFixed(2) + ' km' : x[1].toFixed(0) + ' m'} = ${x[5].slice(0, 5).map((v) => v.toFixed(1)).join(' / ')}; ${x[5][5].toFixed(1)}; of 'before' (camera / plants / sun and sky / asking for tiles): ${x[5].slice(7, 11).map((v) => v.toFixed(1)).join(' / ')}`).join(' · '));
  console.log('slowest render() calls: ' + slow.map((x) => `${x[2].toFixed(0)} ms @ ${x[1] >= 1000 ? (x[1] / 1000).toFixed(2) + ' km' : x[1].toFixed(0) + ' m'} (+${x[0].toFixed(1)} s, ${x[4]} tiles)`).join(' · '));
  const worst = f.slice().sort((m, n) => n[3] - m[3]).slice(0, 8);
  console.log('worst frame gaps: ' + worst.map((x) => `${x[3].toFixed(0)} ms @ ${x[1] >= 1000 ? (x[1] / 1000).toFixed(1) + ' km' : x[1].toFixed(0) + ' m'} (render ${x[2].toFixed(0)})`).join(' · '));
  // Gaps the engine did not spend: a long frame with a short render(). When they happen is the
  // first clue to what they are, so they are listed on the descent's own clock.
  const idle = f.filter((x) => x[3] > 100 && x[2] < 30);
  console.log(`gaps over 100 ms with render() under 30 ms: ${idle.length}` + (idle.length ? ' (s/ms) at +' + idle.map((x) => `${(x[0] - f[0][0]).toFixed(1)}s/${x[3].toFixed(0)}`).join(' ') : ''));
  const off = (tStart - t0) / 1000;
  for (const [t, line] of log) if (t > off) console.log(`  +${(t - off).toFixed(1)} s  ${line}`);
  await p.screenshot({ path: `${OUT}/zoom-end-of-descent.png` });
  await p.evaluate(() => { delete window.__terra.render; });
}
if (!process.env.NO_STILLS) {
  await p.evaluate((L) => window.__terra.set_epoch_sun_over_lon(L), SUN_LON);
  for (const alt of STILLS) {
    await p.evaluate(({ LAT, LON, alt }) => window.__terra.place_camera(LAT, LON, alt, 0.0, -1.5), { LAT, LON, alt });
    await p.waitForTimeout(alt < 60000 ? 22000 : 7000);
    const name = `${OUT}/zoom-still-${String(Math.round(alt)).padStart(8, '0')}m.png`;
    await p.screenshot({ path: name });
    const hud = (await p.locator('#stats').innerText().catch(() => '')).replace(/\s+/g, ' ').slice(0, 110);
    console.log(`still ${alt} m → ${name} | ${hud}`);
  }
}
const TILE_BYTES = 256 * 256 * (4 + 4 + 4);
console.log(`fetched: ${fetched.set} tiles of the finer set, ${fetched.body} of the body's height pyramid, ${(fetched.bytes / 1e6).toFixed(1)} MB over the wire; most tiles of the finer set held at once: ${peakTiles} (about ${(peakTiles * TILE_BYTES / 1e6).toFixed(0)} MB held)`);
console.log(`page errors and warnings: ${complaints.length}`);
for (const [t, line] of complaints.slice(0, 12)) console.log(`  [console] +${t.toFixed(1)} s  ${line}`);
await b.close();
// The verdict says which bound it could test, every time: on a display whose control fails, the
// gap between frames is not the engine's to answer for and was NOT tested.
const gapVerdict = gapsMeasurable ? `no gap > ${GAP_MS} ms` : `no render() > ${GAP_MS} ms; DISPLAY CONTROL FAILED, GAPS UNMEASURABLE ON THIS MACHINE (a bare canvas with no engine paused ${controlGap.toFixed(0)} ms)`;
if (broken) { console.log(`✗ ${broken} altitude band(s) over the bounds (render p99 <= ${FRAME_MS} ms, ${gapVerdict})`); process.exit(1); }
console.log(`✓ every band inside the bounds (render p99 <= ${FRAME_MS} ms, ${gapVerdict})`);
