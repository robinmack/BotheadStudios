// ★ FIRST PAINT IS NO LATER THAN MAIN'S (docs/46 row 118). The Earth page is opened on two
// builds, main's and this one, RUNS times each, and two times are taken from each run, both
// from lines the engine itself logs on either build:
//
//   1. from the world loaded to the far field on the body's own grid whole
//      ("appearance: far field WxH whole", the first at least BODY_GRID wide);
//   2. from the eye placed at 100 m to the window wanted there made ready
//      ("appearance: window ... made ready ... this one").
//
// Held: this build's median is no later than main's by more than one frame of this rig for
// each far-field level this build showed on the way (a level is shown in the frame after it
// is whole). The rig's frame is the one measured on MAIN's page in the same session: the
// frames it was called for less the frames it withheld, over the far field's wait. Nothing
// is tuned here: a run that does not get there inside CAP_S fails as "never".
//
// (Restated 2027-01-01, ruled by the Claude on Robin's Mac. The frame was taken on this
// build's own page, where it read 878 to 902 ms against main's 23 to 25 ms: this build drew
// some 25 frames in its wait where main drew some 700, so eleven levels allowed it 9.8 s and
// the lateness excused itself. Each run now also prints the frames the page was called for
// and the frames it withheld, which say whether a slow frame is long or is not given.)
//
// Usage: PORT_MAIN=.. PORT_HEAD=.. [RUNS=5] [CAP_S=120] node rig/first_paint.mjs
import { chromium } from 'playwright';
import { ARGS } from './_launch.mjs';

const RUNS = Number(process.env.RUNS || 5);
const CAP_S = Number(process.env.CAP_S || 120);
const BODY_GRID = 1024;
const SITE = [53.5, -8.5, 100, -0.3];

async function run(port) {
  const b = await chromium.launch({ headless: false, args: [...ARGS] });
  const p = await b.newPage({ viewport: { width: 1280, height: 800 } });
  const seen = { levels: 0, whole: null, ready: null };
  let t0 = null;
  let placed = null;
  p.on('console', (m) => {
    const t = m.text();
    // Every far field shown counts as a level: the body's own ("whole") and each coarser
    // level of it shown on the way.
    const far = /appearance: far field (\d+)x(\d+) (whole|shown on the way)/.exec(t);
    if (far && t0 !== null && seen.whole === null) {
      seen.levels += 1;
      if (far[3] === 'whole' && Number(far[1]) >= BODY_GRID) seen.whole = (Date.now() - t0) / 1000;
    }
    if (placed !== null && seen.ready === null && /appearance: window .* made ready .*this one/.test(t)) {
      seen.ready = (Date.now() - placed) / 1000;
    }
  });
  t0 = Date.now();
  await p.goto(`http://127.0.0.1:${port}/terra.html?sun=${SITE[1]}`, { waitUntil: 'load' });
  await p.waitForFunction(() => window.__terra, undefined, { timeout: 120000 });
  await p.evaluate(() => {
    window.__calls = 0;
    const f = () => { window.__calls += 1; requestAnimationFrame(f); };
    requestAnimationFrame(f);
  });
  const withheld = () => p.evaluate(() => [window.__calls, window.__terra.frames_withheld ? window.__terra.frames_withheld() : 0]);
  const [c0, w0] = await withheld();
  const f0 = Date.now();
  while (seen.whole === null && (Date.now() - t0) / 1000 < CAP_S) await p.waitForTimeout(250);
  const [c1, w1] = await withheld();
  const drawn = Math.max(1, c1 - c0 - (w1 - w0));
  const frame_s = (Date.now() - f0) / 1000 / drawn;
  // Where the build refines its far field after it is whole (its part-mapped texels' own
  // ground counted then, docs/46 row 118), wait for that before the eye is moved: both
  // times are the engine's own, seconds from the first frame it was called for.
  let engine = null;
  if (seen.whole !== null) {
    const refines = await p.evaluate(() => typeof window.__terra.far_field_refined_s === 'function');
    if (refines) {
      while ((Date.now() - t0) / 1000 < CAP_S) {
        engine = await p.evaluate(() => [window.__terra.far_field_whole_s(), window.__terra.far_field_refined_s()]);
        if (engine[1] >= 0) break;
        await p.waitForTimeout(250);
      }
    }
  }
  if (seen.whole !== null) {
    placed = Date.now();
    await p.evaluate(([la, lo, alt, pitch]) => {
      const t = window.__terra;
      t.set_epoch_sun_over_lon(lo);
      t.place_camera(la, lo, alt, 0.0, pitch);
    }, SITE);
    while (seen.ready === null && (Date.now() - placed) / 1000 < CAP_S) await p.waitForTimeout(250);
  }
  await b.close();
  return { ...seen, frame_s, calls: c1 - c0, withheld: w1 - w0, engine };
}

const median = (v) => {
  const s = [...v].sort((a, b) => a - b);
  return s[Math.floor(s.length / 2)];
};
const never = (v) => (v === null ? Infinity : v);

const out = {};
for (const [name, port] of [['main', process.env.PORT_MAIN], ['head', process.env.PORT_HEAD]]) {
  const runs = [];
  for (let i = 0; i < RUNS; i++) {
    const r = await run(port);
    console.log(`${name} run ${i + 1}: far field whole ${r.whole ?? 'never'} s after ${r.levels} levels; window at 100 m ${r.ready ?? 'never'} s; a frame ${(r.frame_s * 1000).toFixed(1)} ms (called for ${r.calls} frames, withheld ${r.withheld})${r.engine ? `; by the engine's clock whole ${r.engine[0].toFixed(2)} s, refined ${r.engine[1].toFixed(2)} s after its first frame` : ''}`);
    runs.push(r);
  }
  out[`${name}_runs`] = runs;
  out[name] = {
    whole: median(runs.map((r) => never(r.whole))),
    ready: median(runs.map((r) => never(r.ready))),
    levels: median(runs.map((r) => r.levels)),
    frame_s: median(runs.map((r) => r.frame_s)),
  };
}
const allow = out.head.levels * out.main.frame_s;
console.log(`medians of ${RUNS}: far field whole main ${out.main.whole} s, head ${out.head.whole} s; window at 100 m main ${out.main.ready} s, head ${out.head.ready} s; allowed ${allow.toFixed(2)} s (${out.head.levels} levels x main's frame ${(out.main.frame_s * 1000).toFixed(1)} ms; this build's frame ${(out.head.frame_s * 1000).toFixed(1)} ms)`);
const fails = [];
// ★ A far field refined after it is whole is refined within as long again as it took to be
// whole (stated before it was run: the refinement's work is part of that work).
for (const r of out.head_runs ?? []) {
  if (r.engine && !(r.engine[1] >= 0 && r.engine[1] - r.engine[0] <= r.engine[0])) {
    fails.push(`the far field was whole ${r.engine[0].toFixed(2)} s in and refined only ${r.engine[1].toFixed(2)} s in`);
  }
}
if (!(out.head.whole <= out.main.whole + allow)) fails.push(`the far field is whole ${out.head.whole} s in, main's ${out.main.whole} s`);
if (!(out.head.ready <= out.main.ready + allow)) fails.push(`a window stands at 100 m after ${out.head.ready} s, main's after ${out.main.ready} s`);
if (fails.length) {
  console.log(`FIRST PAINT FAILS: ${fails.join('; ')}`);
  process.exit(1);
}
console.log('first paint: no later than main');
