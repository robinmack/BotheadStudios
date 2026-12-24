// **How long does a buffer read back from the device take on this recording machine?** A control
// (2026-12-23, docs/74 §10). The window build asks the device for the rings at a piece's points
// and takes the answer on a later frame. On this machine the engine saw those answers come back
// after 16-28 frames. This page holds no engine: a WebGPU canvas drawn every animation frame, as
// the descent rig's own display control does, and each frame one 64 KiB buffer is copied and
// mapped for reading. It reports how long each took in milliseconds and in frames, with the
// canvas presented and without one at all.
//
//   SECS=10 node rig/readback_latency_control.mjs
import { chromium } from 'playwright';
import { ARGS, VIEWPORT, url } from './_launch.mjs';

const SECS = Number(process.env.SECS || 10);
// Launch flags to try: EXTRA adds, DROP removes (comma separated), HEADLESS=1 asks for no window.
const EXTRA = (process.env.EXTRA || '').split(',').filter(Boolean);
const DROP = (process.env.DROP || '').split(',').filter(Boolean);
const args = [...ARGS.filter((a) => !DROP.some((d) => a.startsWith(d))), ...EXTRA];
for (const canvas of [true, false]) {
  const b = await chromium.launch({ headless: !!process.env.HEADLESS, args });
  const p = await b.newPage({ viewport: VIEWPORT });
  await p.goto(url('index.html'), { waitUntil: 'load' });
  const r = await p.evaluate(async ({ ms, canvas }) => {
    const a = await navigator.gpu.requestAdapter();
    const d = await a.requestDevice();
    document.body.innerHTML = '';
    let ctx = null;
    if (canvas) {
      const c = document.createElement('canvas'); c.width = 1280; c.height = 800; document.body.appendChild(c);
      ctx = c.getContext('webgpu');
      ctx.configure({ device: d, format: navigator.gpu.getPreferredCanvasFormat() });
    }
    const src = d.createBuffer({ size: 65536, usage: GPUBufferUsage.COPY_SRC | GPUBufferUsage.COPY_DST });
    const took = []; const frames = []; let frame = 0; let k = 0;
    const t0 = performance.now();
    await new Promise((res) => {
      const f = () => {
        frame++;
        const e = d.createCommandEncoder();
        if (ctx) e.beginRenderPass({ colorAttachments: [{ view: ctx.getCurrentTexture().createView(), clearValue: { r: (k++ % 100) / 100, g: 0.3, b: 0.5, a: 1 }, loadOp: 'clear', storeOp: 'store' }] }).end();
        const dst = d.createBuffer({ size: 65536, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
        e.copyBufferToBuffer(src, 0, dst, 0, 65536);
        d.queue.submit([e.finish()]);
        const at = performance.now(); const from = frame;
        dst.mapAsync(GPUMapMode.READ).then(() => { took.push(performance.now() - at); frames.push(frame - from); dst.destroy(); });
        if (performance.now() - t0 < ms) requestAnimationFrame(f); else setTimeout(res, 3000);
      };
      requestAnimationFrame(f);
    });
    const q = (v, x) => { const s = [...v].sort((m, n) => m - n); return s.length ? s[Math.min(s.length - 1, Math.floor(s.length * x))] : NaN; };
    return { asked: frame, back: took.length, ms: [q(took, 0.5), q(took, 0.9), q(took, 0.99), q(took, 1)], fr: [q(frames, 0.5), q(frames, 0.9), q(frames, 1)] };
  }, { ms: SECS * 1000, canvas });
  console.log(`${canvas ? 'with a canvas presented every frame' : 'with no canvas'}: ${r.asked} read-backs asked over ${SECS} s, ${r.back} came back; ` +
    `ms median ${r.ms[0].toFixed(1)}, p90 ${r.ms[1].toFixed(1)}, p99 ${r.ms[2].toFixed(1)}, longest ${r.ms[3].toFixed(0)}; ` +
    `frames median ${r.fr[0]}, p90 ${r.fr[1]}, most ${r.fr[2]}`);
  await b.close();
}
