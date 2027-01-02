// Three stills at the coast site (53.35, -6.08): 10 km, 1 km and 100 m, each taken at the
// page's REST and named for it.
//
//   PORT=5208 OUT=/some/dir node rig/coast_stills.mjs      (OUT must exist)
//   node rig/coast_stills.mjs --selftest                   (no browser: the naming rule)
//
// REST here is what the page's two flags say, read every quarter second:
//   window_pending() false and appearance_pending() false
//   for REST_READS reads in a row, after work was seen (or SEEN_BY_S with none seen).
//
// ★ THE PLANTS' REST IS NOT KNOWN TO THE PAGE, and a still says so in its name
// (`plants-N-rest-not-known`). Measured 2027-01-01 at the 1 km pose: both flags false
// from 40 s, and the set of plants went 1,200 -> 4,800 -> 19,200 with its drawn share
// still rising at 180 s; the set grows a step at a time by the page's frame readings,
// which on this display come about once a second. The engine's own `flora_at_rest` is
// native, and answers "at rest" between two such steps where no device times the plants.
// Standing rule (docs/46 row 118): no picture of plants on the page from this rig is
// evidence about the plants. These stills are evidence about the ground and the shore.
//
// ★ A still taken with either flag true is NAMED so (`NOT-AT-REST-...`) and the rig exits
// 1 (also where the limit of LIMIT_S runs out first). On 2027-01-01 this rig's first form waited on the window's flag alone and gave three
// coast stills with no plant in them, 26 s after the pose; the plants came by 150 s
// (docs/46 row 118). A still that does not say what it waited for is not evidence.
import { writeFileSync } from 'node:fs';

const REST_READS = 12;
const SEEN_BY_S = 15;
const LIMIT_S = 300;

/** The still's label from the flags read as it was taken. */
export function restLabel(flags) {
  const owing = [];
  if (flags.window_pending !== false) owing.push('window');
  if (flags.appearance_pending !== false) owing.push('appearance');
  const plants = `plants-${flags.plants}-rest-not-known`;
  return owing.length === 0 ? `flags-at-rest.${plants}` : `NOT-AT-REST-${owing.join('-')}.${plants}`;
}

function selftest() {
  const eq = (a, b, what) => {
    if (a !== b) {
      console.error(`SELFTEST FAILED: ${what}: ${a} against ${b}`);
      process.exit(1);
    }
  };
  const rest = { window_pending: false, appearance_pending: false, plants: 1200 };
  const tail = 'plants-1200-rest-not-known';
  eq(restLabel(rest), `flags-at-rest.${tail}`, 'both flags still');
  eq(restLabel({ ...rest, window_pending: true }), `NOT-AT-REST-window.${tail}`, 'the window owing');
  eq(restLabel({ ...rest, appearance_pending: true }), `NOT-AT-REST-appearance.${tail}`, 'the appearance owing');
  eq(
    restLabel({ ...rest, window_pending: true, appearance_pending: true }),
    `NOT-AT-REST-window-appearance.${tail}`,
    'both owing',
  );
  // A flag the page does not have is not a flag that says rest.
  eq(restLabel({ ...rest, appearance_pending: undefined }), `NOT-AT-REST-appearance.${tail}`, 'a flag absent');
  // And no name claims the plants are at rest.
  for (const f of [rest, { ...rest, window_pending: true }]) {
    if (!restLabel(f).endsWith('rest-not-known')) {
      console.error('SELFTEST FAILED: a name that does not say the plants are not known');
      process.exit(1);
    }
  }
  console.log('selftest: the naming rule holds');
}

async function main() {
  const { chromium } = await import('playwright');
  const { ARGS } = await import('./_launch.mjs');
  const out = process.env.OUT;
  const port = process.env.PORT;
  if (!out || !port) throw new Error('PORT and OUT are required');
  const b = await chromium.launch({ headless: false, args: [...ARGS] });
  const p = await b.newPage({ viewport: { width: 1280, height: 800 } });
  await p.goto(`http://127.0.0.1:${port}/terra.html?sun=-8.5`, { waitUntil: 'load' });
  await p.waitForFunction(() => window.__terra && window.__terra.far_field_whole_s() >= 0, undefined, {
    timeout: 180000,
  });
  const read = () =>
    p.evaluate(() => {
      const t = window.__terra;
      return {
        window_pending: t.window_pending(),
        appearance_pending: t.appearance_pending(),
        plants: t.flora_count(),
      };
    });
  let bad = 0;
  for (const [name, alt, pitch] of [
    ['10km', 1e4, -1.2],
    ['1km', 1e3, -0.5],
    ['100m', 100, -0.3],
  ]) {
    const t0 = Date.now();
    await p.evaluate(
      ([alt, pitch]) => {
        const t = window.__terra;
        t.set_epoch_sun_over_lon(-6.08);
        t.place_camera(53.35, -6.08, alt, 0.0, pitch);
      },
      [alt, pitch],
    );
    let quiet = 0;
    let seen = false;
    let r = await read();
    while (quiet < REST_READS && Date.now() - t0 < LIMIT_S * 1000) {
      await p.waitForTimeout(250);
      r = await read();
      if (r.window_pending || r.appearance_pending) {
        seen = true;
        quiet = 0;
      } else if (seen || Date.now() - t0 > SEEN_BY_S * 1000) {
        quiet++;
      }
    }
    // Read again AS the still is taken: the label is of this moment, not of the loop's end.
    const at = await read();
    const flags = {
      window_pending: at.window_pending || quiet < REST_READS,
      appearance_pending: at.appearance_pending,
      plants: at.plants,
    };
    const label = restLabel(flags);
    if (!label.startsWith('flags-at-rest')) bad++;
    const stem = `${out}/coast-${name}.${label}`;
    await p.locator('canvas').first().screenshot({ path: `${stem}.png` });
    const side = {
      site: [53.35, -6.08],
      alt_m: alt,
      heading_rad: 0,
      pitch_rad: pitch,
      sun_over_lon: -6.08,
      seconds_after_the_pose: (Date.now() - t0) / 1000,
      work_seen: seen,
      quiet_reads: quiet,
      flags,
      plants: at.plants,
      label,
      note: "the page cannot tell the plants' rest: the set may still grow; not evidence about the plants",
    };
    writeFileSync(`${stem}.json`, JSON.stringify(side, null, 1));
    console.log(`${name}: ${label}; ${side.seconds_after_the_pose.toFixed(1)} s after the pose; ${at.plants} plants`);
  }
  await b.close();
  if (bad > 0) {
    console.error(`${bad} still(s) NOT at rest`);
    process.exit(1);
  }
}

if (process.argv.includes('--selftest')) selftest();
else await main();
