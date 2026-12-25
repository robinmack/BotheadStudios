// **Is the once-a-second pause background throttling?** A control run (2026-12-23). A page holding
// a WebGPU canvas stops for 250-760 ms about once a second on this recording machine (docs/46 row
// 104). On another machine a HIDDEN page gets animation frames 1,000-2,000 ms apart, which is what
// a browser does to a page it believes is not seen. So: launch as every rig does, then again with
// `--disable-background-timer-throttling` added, and for each say what the page believes about
// itself (`visibilityState`, `hasFocus`) and how its animation frames arrived over SECS seconds.
//
//   PAGE=terra.html SECS=20 node rig/raf_gap_control.mjs
import { chromium } from 'playwright';
import { ARGS, VIEWPORT, url } from './_launch.mjs';

const SECS = Number(process.env.SECS || 20);
const PAGE = process.env.PAGE || 'terra.html';
const EXTRA = '--disable-background-timer-throttling';

for (const [name, args] of [['as every rig launches', ARGS], [`with ${EXTRA}`, [...ARGS, EXTRA]]]) {
  const b = await chromium.launch({ headless: false, args });
  const p = await b.newPage({ viewport: VIEWPORT });
  await p.goto(url(PAGE), { waitUntil: 'load' });
  await p.waitForTimeout(8000);
  const r = await p.evaluate((ms) => new Promise((res) => {
    const gaps = []; let last = 0; const t0 = performance.now();
    const tick = (ts) => {
      if (last) gaps.push(ts - last);
      last = ts;
      if (performance.now() - t0 < ms) requestAnimationFrame(tick);
      else {
        const s = [...gaps].sort((a, b) => a - b);
        res({
          frames: gaps.length,
          median: s[Math.floor(s.length / 2)] || 0,
          p99: s[Math.floor(s.length * 0.99)] || 0,
          max: s[s.length - 1] || 0,
          over40: gaps.filter((g) => g > 40).length,
          over250: gaps.filter((g) => g > 250).length,
          visibility: document.visibilityState,
          hidden: document.hidden,
          focus: document.hasFocus(),
        });
      }
    };
    requestAnimationFrame(tick);
  }), SECS * 1000);
  console.log(
    `${name}\n  visibilityState=${r.visibility} hidden=${r.hidden} hasFocus=${r.focus}\n` +
    `  ${r.frames} frames in ${SECS} s: median gap ${r.median.toFixed(1)} ms, p99 ${r.p99.toFixed(1)} ms, ` +
    `largest ${r.max.toFixed(0)} ms; gaps over 40 ms: ${r.over40}, over 250 ms: ${r.over250}`,
  );
  await b.close();
}
