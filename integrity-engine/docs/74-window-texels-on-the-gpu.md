# 74 — Window texels on the GPU: a design note for Robin

**Status: APPROVED TO BUILD. The first step is built and measured (§9); nothing a frame
draws reads it yet.** Robin, 2026-12-22 about 21:10,
relayed in her words: *"Go ahead with GPU evaluation once the design note is written."*
Written 2026-12-22 with docs/46 row 105. The gate is unchanged: nothing merges or deploys
with a failing check, and section 4's texel-for-texel comparison is part of that gate.

## 1. Why this note exists

Row 105 measured where the descent's sharpness goes. The picture of the ground is a
*detail window* (docs/73 §2a): a texture anchored to the world whose every texel is the
one surface rule asked over that texel's footprint, then lit per pixel. Each texel is
computed on the CPU.

| | Earth (Kamchatka) | Moon (Tycho) |
|---|---|---|
| one window texel, browser | 4.4 µs (was 5.65) | 2.2 µs |
| one window texel, native | 2.5–2.9 µs | not measured |
| a whole window | 1.5–2.1 M texels, 7–9 s of sampling | 1.0 M texels, 2.2 s |
| one octave of the rig's descent | 3 s | 3 s |
| window level shown while moving | 2–3 (4–8 texels wide) | 0–1 |

A window is finished three times slower than the camera makes it stale. No arrangement
of windows changes that: what bounds the picture in motion is texels built per second.
The browser gives one thread; a native build would give several, which is browser
overhead in Robin's sense. But the sampling itself — one CPU evaluation of the surface
rule per texel — is our design, and it is the larger term.

A GPU evaluates a million such texels in a few milliseconds.

## 2. What would move to the GPU

Only the *appearance* of the ground: the texels of the detail window and of the far
field. For each texel:

1. the height of the ground over the texel's footprint — the rings (streamed tiles) and
   the body's height pyramid, blended by the weights they have today;
2. the liquid level there, and so the share of the footprint under it;
3. the generated relief beneath the data, as slope statistics (it is never geometry at
   this scale);
4. the material fractions and their colour by the mixture rule;
5. the mean slope and the slope variance the lighting reads.

The inputs become textures: each held tile as it is held now (heights after terrace
smoothing), the height pyramid's tiles, the cover fractions, a small table of materials.
The rule becomes one shader pass that writes the window's texture; the pass that draws
the frame reads it exactly as it does today.

## 3. What stays exact on the CPU

Everything physics touches. The camera is matter and stands on the ground; plants are
placed on it; a shot lands in it. Those ask `surface_at` on the CPU, in `f64`, and that
does not change. The mesh's shape stays on the CPU for the same reason (it is what the
eye collides with), though its lighting already comes from the window.

So after this change there are two evaluations of one rule: the CPU's, which is the
truth, and the GPU's, which is a picture of it. Law II (one answer to one question) is
the risk, and section 4 is how it is held.

The renderer may approximate *how*, never *what* (Robin, 2026-08-09). The GPU pass is
`f32`; over a window a few kilometres wide, heights relative to the window's own datum
keep sub-millimetre precision, so the approximation is in rounding, not in the rule.

## 4. How the gates compare the two

The CPU window build is not deleted. It becomes the reference:

* **Texel for texel.** A gate builds the same window both ways (the readback that
  `renderer::Readback` already provides) and asserts every texel agrees within a bound
  derived from `f32` rounding of the inputs — stated per quantity (height, fraction,
  slope), not one tolerance for all.
* **The existing gates keep reading the CPU rule.** `the_patch_texel_is_the_integral_
  over_its_footprint`, the terrace gate and the far-field gates assert properties of the
  surface rule; they then hold for the GPU picture by the texel-for-texel gate.
* **A switch.** The CPU build stays selectable at run time, so any picture fault can be
  attributed in one run: same frame, both builds.

The shader source of the rule and the Rust source of the rule would be two texts. To
keep them one rule, the constants (relief law, mixture weights, fade shape) come from
one table both read, and the texel-for-texel gate runs over every scene site.

## 5. What it costs

* The surface rule written a second time, in WGSL: rings blend, fades, the height
  pyramid's levels, liquid level, relief statistics, mixture. Estimated at the size of
  the present window code.
* Tiles and height levels uploaded as textures (they are held on the CPU today): about
  1 MB a tile, 60–90 tiles on Earth.
* A compute or render pass per window refresh; the frame's own cost falls, since the
  CPU slice (up to 25 ms of a 33 ms frame today) is no longer spent.
* Row 105's owed item — material over a footprint as a fraction — is natural here: the
  pass can take sixteen taps a texel for what one costs on the CPU.

## 6. What it does not fix

The mesh restarting on every tile landing and the plants rebuilt in one piece are
separate (docs/73 step 4 and row 105's order of work). They take the frame today and
would still take it.

## 7. Native

This is the same code a native build keeps: wgpu compiles the same WGSL to Vulkan. It
is not work that a native port would throw away.

## 8. The question that was Robin's, and her answer

Whether the appearance of the ground may be evaluated by a second implementation of the
surface rule, on the GPU, held to the CPU's by a texel-for-texel gate. **Yes** (above).
The CPU build stays as the reference and as a run-time switch; physics never reads the
GPU's answer.

## 9. The first step, measured (docs/46 row 108, 2026-12-23)

**What §1 said has changed.** Row 107 (the ground in view built first) took the level looked
at on Earth's descent from 2–3 to 0–1. The device no longer buys sharpness under the eye in
a straight descent. It buys the time a whole window takes (7–9 s in the browser), the ground
out of view (a pan, an oblique look), and the frame's CPU share.

**Where a texel's cost is** (native probe, a sample over 9.5 m to 2.4 km): the rings 0.58–1.79
µs of a 0.96–2.20 µs surface sample; the appearance 0.2 µs more. So the rings went first.

**What was built.** `TileStore::device_rings` (the store laid out flat), `device_axes` (where
each row and column of a grid falls in each ring, in `f64`), `shaders/rings.wgsl`, and
`terra::rings_gpu`. The rule adopted for every later part: **a decision is made once, on
the CPU, in `f64`, and handed over** — which tile, which rings, how many taps. The device
reads and weighs. A decision made at two precisions is made two ways.

**The comparison** (§4), Kamchatka at 60 km, 7 km and 600 m, every level, real tiles:

| | bound, derived | measured |
|---|---|---|
| ground or none | equal at every texel | 0 differ |
| trust | 1.0e-5 | 1.2e-7 |
| height | 0.384 m (for these tiles) | 4.7 mm |

**The time** (native Vulkan, RTX 5060 Ti; record, submit, wait; median of 20 after 3):

| | CPU | device |
|---|---|---|
| level 0 of a window, 1.5 M texels | 1.2–1.3 s | 0.6–0.8 ms |
| every level of a window | 1.9–2.1 s | 1.7–1.9 ms, and 1.0–2.2 ms placing on the CPU |
| the store laid out and uploaded, 7–17 MB | | 10–28 ms and 58–75 ms |

Below about 25,000 texels a dispatch costs its 0.13 ms floor whatever it computes. The
browser is not measured.

**What the comparison found that was not about the device:** a step in the fade on the CPU
(row 108 open item 1; removed by row 109, in all three texts of the rule), and a backend whose `%` on a negative integer is not the truncated
remainder.

**What is left before a window texel can be made on the device:** the body's height field
with its footprint levels, the liquid's level, the cover fractions and the mixture, the slope
statistics; a tile uploading itself when it lands; the write into the window's textures; the
run-time switch.

## 10. Generated relief in the window: where its cost is, and what goes to the device (docs/46 row 115, 2026-12-23)

**What was measured.** With the window asking the surface rule for generated relief
band-limited to its texel (the same function and lattice as the ground things stand on) and
for the slope variance of the rungs below it, a sample of the surface rule goes from 0.95 to
5.05 µs natively (Kamchatka, 7 km, a sample over 9.5 m). The extra 4.1 µs is:

| part | µs | what it is |
|---|---|---|
| the two slopes the relief law scales by | 2.5 | the raster's gradient over its own step (four raster reads) and the ring stack's gradient over the trusted ring's pixel (four full stack blends at ±1 pixel) |
| the rings at the point | 0.5 | the stack asked at the point, not over the footprint, so the datums are the standing ground's |
| the relief ladder and its variance | 1.0 | one lattice read a rung, and the amplitude law twice more for the variance |

In the browser the whole window texel went from 3.75 to 12.8 µs on Earth and the last window
was whole 31.6 s after it opened, against 10.0 s. Frame times held. This is the algorithm,
not the browser.

**The question asked before porting: can the exact slope be computed once per ring sample
when a ring is built, stored with it, and read by a window texel?**

Partly, and not enough.

* *Where it is exact.* Inside ONE ring believed in full, above the liquid's floor, the
  blended height is that ring's bilinear surface, and the baseline is that ring's pixel. The
  central difference `H(p + px) − H(p − px)` is then linear in the bilinear weights, so its
  north and east COMPONENTS, stored at each ring sample and interpolated bilinearly, are the
  same numbers; the magnitude is taken after interpolating. That is the same quantity stored.
* *Where it is not.* (a) In a fade band the height is a blend of two rings by a weight that
  varies in space, and the baseline is the blended feature size: the difference of blends is
  not the blend of stored differences (docs/46 row 89 is the history of exactly this). (b)
  Heights are floored at the liquid's level AFTER blending; the floor of an interpolation is
  not the interpolation of floors. (c) At a tile's edge the four samples must all be
  measured or the slope falls back to the raster's. Stored slopes there would be a second
  ground unless physics read them too, and then the standing ground itself would move in
  every fade band at every scene site. That is a change of the ground, not a way of
  computing it, and it is not proposed.
* *And it would not reach 10 s.* With the slopes free, the relief ladder and its variance
  alone are 1.0 µs on top of a 0.95 µs sample: a window texel at about twice today's cost,
  about 20 s. The store-with-the-ring route cannot get Earth back to live on the CPU.

**So: the device.** Chosen because the measured remainder (the ladder) is itself over the
budget, and because every text written for it is a text the full port needs anyway.

**What has moved so far (branch `the-picture-has-the-ground-physics-stands-on`, not merged):
the rings at the point and their slope.** The largest part of the extra cost is not the
ladder but the asks behind it: one ask of the rings at a point is about 0.55 µs, and the
stack's slope is four more at ±1 baseline. Fades are the common case in a 3×3 ring (only a
tile with all eight neighbours held has weight 1), so the neighbours' offsets are not
separable; the CPU places each row and column in `f64` (`device_point_axes`: signed cells,
the easting per metre and the Mercator northing series per metre) and the device adds the
baseline's offsets to those. A texel gets back eight `f32`: trust, feature size, slope or
none, which rings answered, and the first four weights. Stacks deeper than four rings and
rows within 0.5° of the Mercator edge stay the CPU's.

* *Held to the store* by `the_rings_at_a_point_and_their_slope_on_the_device_are_the_cpus`
  (Kamchatka at 60 km, 7 km, 600 m; every level): slope-or-none differs at 0 texels,
  |Δweight| ≤ 2.3e-7, |Δslope| ≤ 9.1e-6 against `point_slope_bound`; and by
  `a_window_built_from_the_devices_rings_is_the_stores`: the same window built twice,
  materials equal at every texel, mean slope within 1.8e-5, slope variance within 1.1e-5.
  Those two differences are measured, not yet bounded by derivation: that bound is owed
  before this merges.
* *The store on the device, tile by tile* (`rings_gpu::RingsSync`): a tile has a slot; a
  landing or a band smoothed again writes that tile alone; the small tables go whole when the
  set of tiles changes. Laying the whole store out again was 70–100 ms a landing.
* *A frame never waits.* The build names the pieces it will take next
  (`pyramid::Build::upcoming`), each is asked of the device ahead of time, and a piece whose
  answer is not back is sampled from the store, which is the reference. An unbounded native
  build waits, so a gate's window is the device's throughout.
  **The store's answer is what is shown while waiting, never what rests** (2027-01-01,
  docs/46 row 118): a piece the store answered is owed to the device, queued again once the
  build has nothing else in hand, and then taken only with the device's answer. The two
  answers differ by a step of a 32-bit float, inside the bound derived here, and which one a
  piece got was a matter of the moment; the picture at rest may not be.

**Measured (RTX 5060 Ti).** Native, sliced, Kamchatka at 7 km: 3.72 µs a texel with 811 of
857 pieces from the device, against 7.2–7.4 from the store alone. Browser, Earth descent, last
window, one run each:

| build | µs/texel | whole after |
|---|---|---|
| live (no relief in the window) | 3.75 | 10.0 s |
| relief, the store alone | 12.8 | 31.6 s |
| relief, rings from the device, 160 pieces ahead (fixed) | 6.59 | 17.6 s |
| relief, rings from the device, measured look-ahead, batched | 7.15 | 18.5 s |

One band's p99 was 34.4 ms in the fixed look-ahead run (bound 33.3); with batching none is
over. **Not shippable: Earth is still 1.8 times later than live.**

**The recording machine cannot time a read-back.** A page with no engine, presenting a canvas
every frame and reading one 64 KiB buffer back a frame
(`web/rig/readback_latency_control.mjs`; the same page stands alone at
`/shots/readback-latency.html` for any other machine): median 999 ms, with or without the
vsync flag, 776 ms headless; with no canvas 1.5–4 ms. It is the same once-a-second
presentation this machine has always shown (docs/46 row 104).

**On a display that presents normally the answer is back inside the frame.** The same page on
Robin's Mac mini, built-in browser (Mac-Claude, 2026-12-23, one run, tab visible): with the
canvas presented, 1,441 asked and 1,441 back, median 1.8 ms, p90 2.7, p99 3.8, longest 4 ms,
zero frames; animation frames 6.9 ms apart, p99 8.5. With no canvas, median 1.3 ms. Against
about 46 frames on the recording machine. So the browser numbers in the table above are
mostly this machine's read-back and not the algorithm, and **parity with live is judged on
the Mac**: `web/rig/descent.html` runs the standard descent unattended in any browser and
prints each window's µs a texel, the seconds until it is whole and the frame times by
altitude band; it is copied beside a build of the branch and a build of live, each served
on a local port. The Mac's graphics chip is not the 5060 Ti, so what counts there is branch
against live on the same machine; the 33.3 ms bound is still judged on the 5060 Ti.

**Like for like, natively, the branch is still 1.66 times live.** The native sliced build of
the same window (Kamchatka, 7 km, RTX 5060 Ti, one run each): live ddeac92 **2.27** µs a
texel; the branch with the rings from the device 3.76; the branch from the store alone
7.2–7.4. The browser's 3.75 for live is a browser number and is not to be set beside a
native one. So the remaining 1.5 µs a texel is the algorithm's, wherever it is timed, and it
is what the footprint stack and the ladder on the device are for.

**The footprint's stack from the device as well** (2026-12-23, f571d4d). The same pass
walks the rings OVER each point's footprint, as `cs_rings` does, and folds the feature size;
the surface rule then asks the store nothing about the rings for a texel the device carries.
The fold is linear in what lies beneath the rings, so the device answers over a beneath of
zero and the CPU adds `beneath × (1 − trust)` with the height field's or the raster's own
`f64` reading. Native sliced build, same window: **2.78** µs a texel (live 2.27; 3.76 with
only the point's rings from the device). The window gate still has every texel's material
equal; the mean slope now differs by up to 5.2e-5, the device's heights being `f32` (half a
millimetre at 8 km of height, over a 19 m texel). That bound is owed with the others.

**What a sample costs now, with both stacks in hand** (native, µs, samples over 9.5 m to
2.4 km): 0.34–0.44 with no relief asked, 1.21–1.43 with it; live's sample is 0.95. So the
relief left on the CPU is about 1.0 µs a sample: the raster's own slope 0.32, and the
relief's inputs, ladder and two variance sums the rest. With all of it on the device a
sample would be under half of live's.

**What a change to the store lets go of** (2026-12-23). Every ask and every answer in
hand used to be dropped whenever the store's epoch moved: at each landing, each eviction,
each band smoothed again, anywhere. Robin's Mac mini showed what that cost with an answer
two frames away: 5,530 pieces the device's, 3,911 the store's, 3,741 of 9,511 asks dropped.
Counted by cause on the recording machine (one descent): 3,302 dropped, 337 by a new window,
2,965 by a change to the store. The rule now is the store's own reach:

- the store logs where each change was (`TileStore::surface_changes_since`): a landing or
  an eviction reaches the tile and its eight neighbours (the bilinear read across an edge,
  and the fade toward a neighbour not held, which runs one tile); a band smoothed again
  reaches the band and a pixel around it. Past what the log holds (4,096 changes) the
  answer is "anything may have", so that number is a cost and never a correctness;
- a piece's points ask the rings at themselves, at the ends of their slope's baseline and
  across their footprint. The longest baseline among them is in the answer (the feature
  size the device returns), so once an answer is back its reach is known: an answer is
  dropped where a change lies within that reach of the piece (`PieceGround::reached_by`).
  Before it is back, only where a change lies on the piece itself;
- which ring a footprint starts from is read off the whole list of answering zooms, so an
  answer asked under another list is kept only where that is still the same ring
  (`TileStore::first_ring_over`, the one text `device_axes` uses);
- the device is asked while it is still being brought to the store: it holds the store as
  it stood when last whole except at the tiles changed since, so a piece none of those
  reaches is asked, and its answer is judged against every change since that epoch. While
  the buffer of tiles is being made anew nothing is asked.

Same descent, recording machine, after: 5,237 asked, 3,658 dropped, 742 by a new window,
483 by a change of zooms, 2,423 by a tile landed or gone within reach, 10 by a band. So
here the drops are now real ones: an answer takes about 50 frames on this display, the
tiles under the eye land all through a descent, and a tile that lands within reach of a
piece does change its answer. The share that survives depends on how long an answer is
out, which is why it is to be read on the Mac. Natively (one frame): 0 dropped.

**The relief ladder on the device** (2026-12-24). The same point pass now runs
`micro_relief_stacked_from` and `relief_slope_variances_from` rung for rung, and the
raster's own slope (`coarse_slope_at`). Every DECISION stays the CPU's, made in `f64` when
the piece is asked and handed over as an integer:

- the lattice coordinate (`world::lattice_coord`, 64 bits as two words; along z a row,
  along x a point, since `x = lon · R · cos(lat)` is not separable), and the deepest
  halving at which its cell is still in range (`world::lattice_deepest`): past it the
  noise is the mean, on both sides;
- for each ring and row, how many rungs the ring's pixel measures (the ladder's own
  `wavelength >= 2 pixel`, rung by rung);
- the octaves carried to the piece's texel and those to the model's floor: the whole
  ones, and the fraction of the last (`Terra::relief_octaves`, the one text
  `ground_relief_inputs` uses);
- the land material at the point, and "no relief here" (a liquid, or no friction);
- the raster's cell and place for each column and for each row a step north and south,
  and the step east in texels.

The device hashes the same integer cells (`world::hash2`), so which hills there are is
exact; it blends, sums and takes the raster's bilinear reading in `f32`. Uploaded once
with the world: each material's 25 amplitudes and its friction, and the raster as metres.
A body with no raster (the Moon: its coarse slope is its height field's) is not asked.

*The height field's levels are datums too, and the device does not hold them.* A level's
datum can only measure a rung its texel reaches; a ring wholly believed at the point whose
pixel is no coarser than the field's finest texel already measures every such rung. So the
device answers the ladder exactly where such a ring is in the point's stack, says so in
the answer, and everywhere else the CPU runs the ladder as before. An answer asked before
a height field arrived is not used after.

Checked natively against the CPU's ladder at every sample of three windows (60 km, 7 km,
600 m over Kamchatka, 2.07–2.20 million points each, `RELIEF_DEVICE_CHECK=1`): relief
within 6.8e-5 m, the variance beneath within 3.2e-7, the raster's slope within 1.1e-8.
Those are measured; the derived `f32` bound is owed with the others before merge.

Native sliced build, same window, three runs: **1.60, 1.71, 1.79** µs a texel (live 2.27;
2.78 before the ladder). The point pass binds eight storage buffers, what WebGPU promises
every device: the footprint's tables and the baseline's series moved into the two tables
the point's own rows and columns use.

*The clock is looked at by measured cost.* With most samples now a quarter the cost of
one the store answers, a chunk of 256 store samples ran 2 ms past the deadline while the
gate's bound, derived from the mean, shrank. The first answer (a store piece looks four
times as often) was a constant fitted to this machine and is withdrawn. The build now
times its own samples: a running mean of seconds a sample, by kind (the device's, the
store's) and class of level, taken between two looks at the clock (`pyramid::pace_by_cost`,
`Build::advance_pieces_timed`; a look falls between pieces, so no span mixes kinds). At
each look it takes as many samples as fit in the time left, never more than `BUILD_CHUNK`,
and sixteen of a kind it has not timed yet. So a slice's sampling ends within one sample's
cost of its deadline on any machine (`the_clock_is_paced_by_measured_cost`). The gate's
bound is unchanged. Native sliced, three runs: 1.54, 1.55, 1.58 µs a texel; largest frame
share 3.7–4.4 ms on a 3 ms slice (what is past the deadline now is a piece's upload and
its asks, not sampling).

*Wait for an answer on its way, or ask the store?* (Added with the clock, to be confirmed.)
With both costs measured, a piece whose answer is in flight is built sooner by waiting
when `points × store cost > frames until the answer × slice + points × device cost`; the
build then stands for that frame. An answer later than answers have been taking is
expected as much later again, so a lost one cannot hold the build.

**An answer is keyed by ground, not by window** (2026-12-24). A window that opens over
the same texels of the world's grid asks the same points: `Window::centre_i` now takes a
texel's centre from its index on the world's grid and not from the window's edge, so the
centre is the same to the last bit in every window holding it, and
`Window::same_ground` names a level's rect in another window (the same window slid, or one
twice as fine, where level `l` is level `l + 1`). At a new window an ask or answer is kept
under the new names; let go where the new window does not hold that ground, and after one
window it was carried into and not taken by (so what is held is bounded by two windows'
asks). That "once" is a bound on memory, chosen; it is not a derived quantity, and an
answer let go by it is only asked again.

Measured natively on the rig's own descent (20,000 km to 5 m over Kamchatka, 1,980
frames, one tile landing a frame, `a_descent_feeds_the_window_from_the_device`, a probe,
not yet a gate):

| slice | pieces device / store | dropped by a new window, before → after |
|---|---|---|
| 12 ms | 3,569 / 216 → 3,637 / 217 | 73 → 10 |
| 24 ms | 5,924 / 632 → 5,885 / 633 | 323 → 271 |

The answers kept are not what the store's share is made of: of the 633 store pieces, 390
had their ask in flight and 243 had nothing asked. Natively those follow tiles landing (a
tile a frame keeps the device's copy behind, and ground a change reaches is not asked
until it is whole). On the Mac the split was different (window 82% of drops), and the
native descent does not reproduce that regime; the browser's feed line now prints the
same split.

**A slope's run is metres on the body it is on** (2026-12-24, decided by Mac-Claude).
The coarse slope's baseline, the ladder's raster step and the feed's reach turned a run in
metres into degrees with 111,320, Earth's figure. On the Moon a degree is 30,323 m: the
coarse slope was taken over 0.27 of the baseline it was divided by, 3.67 times too small,
and the gate that holds the picture to the standing ground could not see it, both using
the one number. Now:

- `world::metres_per_degree(radius)` is the one conversion for a body
  (`Terra::coarse_slope_of`, `Terra::relief_ask`);
- the tile store states every size in the scheme's metres, so its own baseline uses
  `tiles::SCHEME_M_PER_DEG` (exact; it was 111,320 against 111,319.49), and the slope it
  or the device returns, rise over a run in the scheme's metres, is turned into the
  ground's by `Terra::tile_slope_on_body` (`SCHEME_RADIUS_M / radius`; 1.0011 on Earth).
  The device's ladder is handed the same factor;
- gate, no GPU: `body_radius_tests`, the coarse slope of `h = A sin(lat)` from a height
  field and from a raster on bodies of 250 km, the Moon's and Earth's radius, against
  `A cos(lat) / R` within a bound from the sample spacing and the code's quantum. With
  the old number it fails at ratio 0.039 on the smallest.

How far Earth's standing ground moved (57,600 heights a site, 12 km on a side):

| site | greatest | 99th percentile | over 1 cm |
|---|---|---|---|
| Ireland | 1.7 cm | 0.5 cm | 37 |
| Chile | 2.2 cm | 0.5 cm | 50 |
| Mumbai | none | none | 0 |
| Sydney | 1.0 cm | 0.4 cm | 1 |
| Kamchatka | 1.2 cm | 0.1 cm | 3 |

Other Earth figures found in code that serves every body, not changed here:
`terra/flora.rs` places plants and measures a walk with 111,320 (a plant's offset from
the anchor is 0.11% out on Earth); `shaders/globe.wgsl` sizes the ground texture's tile
from `EARTH_RADIUS_M`; `Terra::epoch_day` keys the season's cache on 86,400 s; the
world loader states surface pressure as a ratio to 101,325 Pa; `raster_step_m` answers
90 m for a body with neither raster nor height field; and the store's ring pixels and
feature sizes reach the relief law in the scheme's metres (0.11% from Earth's, the
radius ratio on any other body with tiles).

**How far ahead the build asks is measured at run time, not chosen** (Mac-Claude,
2026-12-23). The feed keeps two running means: the frames a batch took to come back, and the
pieces the build took a frame. Each frame it asks for the pieces the build will take in that
many frames and one more; before any answer is back, the latency is at least the age of
the oldest batch still out, so the rule starts itself. "What the build will take" is the
most it took in any run of that many frames among the frames remembered (twice the run and
two), plus the piece in hand: the mean was too few, because the build takes its small coarse
pieces several a frame and a fine one over several frames (90 of 847 pieces came back late
natively with the mean, about 45 with the most). Asking stops at a third of the build's slice. On this machine an answer takes
about 46 frames and the build asks about 48 pieces ahead; natively an answer takes one frame
and it asks two. Nothing in the rule is fitted to either.

**One dispatch and one read-back a frame.** Every piece asked in a frame goes in one batch:
one pooled set of buffers, each piece's parameters at its own offset of one uniform buffer.
Making six buffers and a bind group for every piece was 2–3 ms of a frame now and then, and
compiling the pipelines inside a window's first slice 3–5 ms once; the pass is now made with
the scene. The native slice gate passes (largest frame share 4.5 ms on a 3 ms slice, bound
6.0), and one browser descent has every band inside 33.3 ms (worst p99 30.9).
The slice gate's "sliced and unbounded agree texel for texel" is asserted on the store's
path: a sliced build takes a piece from the store where the device's answer is not back, so
which pieces are the device's depends on timing.

**What is left on the CPU per sample, with the rings in hand** (native, a 9.5 m sample):
2.05 µs against 0.96 with no relief. Of the 1.1 µs: the raster's own slope 0.31, and the
ladder with its variance the rest. Reading each rung's amplitude from a table per material
(`relief_amplitudes`, bit-equal) bought nothing measurable; the cost is the lattice reads.

**What must move next for Earth to be no later than live:** the ladder itself, and with it
the footprint stack (0.59 µs of the 0.96), so that a texel is the device's whole.

* **The lattice on integers, on both sides** (Mac-Claude, 2026-12-23: exactness before a
  float pair). The hash is integer arithmetic already. The coordinate is restated: a position
  along an axis is the integer `U = round(x / base × 2^44)`, and rung `i`'s cell is `U`
  shifted right by `44 − (i + 1)` with the bits below it the place inside the cell. The CPU
  works `U` out once a point in `f64` (the product `λ · R · cos φ` is not separable, so it is
  handed per point, not per row and column) and the device reads cells and hashes from the
  same integer with shifts, as two `u32`: the cell and the hash agree bit for bit, bound
  zero. Physics asks the same function, so there is still one ground. What is NOT bit for bit
  is the blend between the four hashed corners: `f32` on the device, `f64` on the CPU, and
  WGSL does not promise an order of rounding. Its bound is derived from `f32` rounding of a
  smoothstep and two interpolations per rung, times the rung's amplitude; no tolerance is
  fitted.
* **What the ladder needs at a point besides the lattice:** the material's ladder of
  amplitudes (`relief_amplitudes`, a table per material sent once), the two slope fractions
  (the device has the fine slope; the raster's slope and the material come from the CPU, per
  point), the rungs carried (per level), and the datums: the rings' (the device has them) and
  the height field's levels at the point, which are the CPU's today. Out come the relief the
  texel carries and the slope variance of the rungs it does not.
* The Moon has no rings; its extra cost (5.5 against 1.93 µs a texel) is the height field's
  asks at the point, which this pass does not touch. The same port is needed for the
  pyramid's levels.
* The far field carrying the same variance, and the two gates restated to the variance law,
  follow once the cost is right.

### The derived bound (2026-12-25)

The device's ladder against the CPU's was held to figures that had been measured. It is now
held, at every sample of a window, to what `f32` rounding allows on the inputs in hand
(`Terra::relief_device_check`, where each term is written out; ε = 2⁻²⁴ an operation):

* **coarse slope**: `D = (√2·δh + 2⁻²¹·G) / run`, with `δh = 2⁻²²·G + 2⁻²¹·H` from the raster
  and `2⁻¹⁹·G + 7·2⁻²¹·H` from a height field; `G` the greatest step between neighbouring
  samples the device holds, `H` the greatest height, both read from what was sent.
* **relief at a point**: `ΣA·w·U × (D/μ + 168ε)`, the sum over the rungs that point's ladder
  adds (`surface_detail::relief_ladder_reach`), `μ` the least friction of any material.
* **variance beneath at a point**: `2 (2 (D/μ + 112ε) + 30ε) (k + 2|cross|) Σ(P·w·U)²`.

Asserted by `a_window_built_from_the_devices_rings_is_the_stores` (Kamchatka, 60 km, 7 km,
600 m; 2.07–2.20 million points each) and `the_moons_window_with_the_ladder_from_the_device`
(Tycho, the same three; 1.22–1.39 million), with an assertion that something did differ, so
the check is not empty. Measured on the RTX 5060 Ti, native Vulkan, one run each:

| | coarse slope, worst (bound) | relief, worst (of its bound) | variance, worst (of its bound) |
|---|---|---|---|
| Earth | 9.5e-9 (3.1e-7) | 7.4e-5 m | 2.9e-7 |
| Moon | 7.2e-7 (1.3e-4) | 1.7e-4 m (2.9e-4) | 1.2e-6 (1.1e-4) |

The bounds are loose by three to four orders: each counts every operation at its worst and
takes the steepest step anywhere in the field for every point. They are derived, not fitted,
and they catch a real fault: with the device's lattice fraction cut from 24 bits to 12 the
Earth gate fails at 26 times the relief's bound. They would not catch a fault smaller than
their slack; a bound taken from the steps around each point would be tighter and is not
built.

## 11. The body's height field on the device (2026-12-24)

Measured first (`what_a_sample_costs_on_the_moon`, Tycho, native, the store's path): the
field's own answer is 0.13 µs of a sample; the surface rule without relief 0.6–0.7; with
relief 2.2–2.7, of which the coarse slope, five answers of the field on a body with no
raster, is 0.7. So what the Moon paid for relief was the ladder on the CPU and that slope,
and both need the field where the ladder runs.

**What the device holds.** In the ladder's own table buffer (the point pass is at the
eight storage buffers WebGPU promises, so nothing is bound for it): after the materials'
tables and the raster, a header, a lookup of tiles for each level, and the tiles, each
257 × 257 height codes as `f32` (`ReliefOnDevice::sync_field`). A tile that arrives is
written into a free slot; the header and lookups, which say which tiles are beside which,
are written whole at each change (a few thousand floats). The buffer is made again,
larger, when the tiles held outgrow it. A field of more than eight levels, or too large
for one binding, is not put there, and the ladder is then the CPU's as before.

**What the CPU decides and hands over, per piece** (`Terra::relief_ask`): for each level,
each column and each row of the piece's points, the cell of four texel centres and the
place in it, as `Store::cell` decides them in `f64`; for each row, what turns a baseline
in metres into texels east and north on this body (`world::metres_per_degree`); and which
rows lie so near a pole that a baseline would leave the grid (those are the CPU's).
With the header: how many of the ladder's rungs each level's texel measures.

**What the device computes** (`shaders/rings.wgsl`, `field_at`): `Store::answer_at` with no
footprint, level by level, finest first: four codes read linearly, the level's say from
the tile's edges with nothing held beyond, the fold onto the level above. From it the
levels' datums for the ladder, and on a body with no raster the coarse slope: the same
answer a texel north, south, east and west of the point, over the texel that answered.
The neighbours' cells are found on the device, by adding the step in texels to the place
in the cell; a place a rounding away from a cell's edge reads the same height to within
that rounding, the reading being continuous there.

A ladder asked of one copy of the field is used only while the store is still at that
generation; after a tile arrives the pieces already asked fall to the CPU's ladder (not
dropped). That is coarser than it need be and is the next thing to narrow.

**Against the CPU's ladder** at every sample of three Moon windows over Tycho (60 km,
7 km, 600 m; 1.28–1.42 million points each, `RELIEF_DEVICE_CHECK=1`,
`the_moons_window_with_the_ladder_from_the_device`): relief within 1.7e-4 m, the variance
beneath within 1.2e-6, the coarse slope within 7.3e-7. Measured; the derived `f32` bound
is owed with the others. Earth's windows are unchanged (relief within 7.0e-5 m).

**Cost**, native, RTX 5060 Ti, sliced at 3 ms, one run each:

| Moon window | ladder from the device | from the store |
|---|---|---|
| 60 km | 0.95 µs a texel | 3.15 |
| 7 km | 1.06 | 3.32 |
| 600 m | 0.94 | 3.87 |

(117–226 of some 700–875 pieces in those windows were still the store's: asked for
while the field's tiles were on their way to the device.)

**A tile a frame, and the copy grows on the device.** The first build sent every tile the
store held in the frame the copy was made or outgrown: in the browser one frame of 2.0 s
on the Moon (177 tiles) and 1.1 s on Earth. Now a sliced frame sends one tile, as the
rings' tiles go, and an outgrown buffer is copied to the larger one by the device. Until
every tile held is there the copy is not asked.

**Browser overhead on this workstation, not the engine's cost** (the second kind in
Robin's rule; decided 2026-12-24 on the Mac's numbers). Over ten Earth descents here one or
two frames a descent took 70–270 ms, and one Moon frame 402 ms (before the field: none
over 39 ms). Each was timed to ONE call: a single write of 260–350 kB to the device (a
field tile, or a batch's lattice words, which were written before the field too). By
switch: with the buffer made and no tile sent, three descents, worst 33–36 ms; with tiles
sent and the shader not reading them, worst 99, 41, 92 ms. So it follows the bytes
written, not the shader. The same build on Robin's Mac mini, three descents a body:
`render()` worst 30 / 31 / 30 ms on the Moon and 30 / 29 / 29 ms on Earth, the field's
copy at most 1.0 and 2.0 ms of a frame. A native write is a copy and the native gates
show nothing. This display stops a page holding a WebGPU canvas for 250–450 ms about once
a second with the engine idle (docs/46 row 104), and a write that waits on the browser's
GPU process inherits it. The tile writes are NOT shrunk or split for it.

**How the 33.3 ms bound is shown on this card, given that.** Two tables for the merge
record, three descents each. (1) Native, where no browser stands between the engine and
the device: `render()` by altitude band from the native descent. (2) The browser here,
with the time each frame spent INSIDE device writes counted by the engine and shown
beside the frame's whole time, so a frame over the bound is either the engine's (its time
outside the writes is over) or the display's (it is not), and nothing is left out of
either column. The Mac's browser table stands beside them.

**Done (2026-12-25, f3fde44, RTX 5060 Ti).** The engine counts a frame's time inside the
device (`clock::TimedWrites` for writes, `clock::DeviceCall` for the batch ask, the
read-back, the field's growth, the frame's submits and the present) and gives it as the
last of `frame_phases()`. Writes alone were not enough: on the first pass 5–12 long
frames a descent were left, 73–242 ms inside the window build where the native build
overruns by 13 ms at most; they were the ask and the read-back.

*Native* (`a_descent_by_altitude_band`, 1280×720, the page's descent in 3,960 frames and
1,500 held, mesh and plants sliced as in the browser, three descents a body): every
band's `render()` p99 is under 33.3 ms (highest: Earth 32.2–32.6 in the top band, the
Moon 28.8). Frames over, in the descent: Earth 1, 2 and 0 (33.5, 38.1, 34.2 ms), the Moon
0, 0 and 2 (33.4, 35.3). Each is the window build past its slice (24.7–24.9 ms given,
32–38 taken): **ours**. Apart from the descent, at load: Earth's first frame 2.4 s and
its third or fifth 45–47 ms; the Moon's 0.19 s and 4.1 s frames as its height field
arrives. In the window build and the mesh; **not examined**, and the page does not time
them (it waits 16 s before it starts).

*Browser here* (`descent.html` on the frozen build, three descents a body):

| | frames | over 33.3 ms | of them inside the device | left |
|---|---|---|---|---|
| Earth | 10,099 | 51 | 43 | 8 |
| Moon | 10,313 | 57 | 55 | 2 |

Every band's p99 with the device's time taken off: Earth 31.9 ms at most, the Moon 29.8.
`render()` p99 over a whole descent 27.5–29.8. The ten left, by the engine's phases:
six are the window being made ready or built past its slice (26–36 ms taken, 16–25
given; one near 1.87 Mm in each of Earth's three descents): **ours**, the same frames
the native table has. Three are 41–51 ms after the build, in drawing, which is not
counted: not classified. One is 136 ms in the build with 10 ms in the device: not
classified.

So on this card: the bound holds at p99 in every band, natively and in the browser with
the device's time set aside; a handful of frames a descent pass it by 1–5 ms (the
browser: up to 11) and are the window build overrunning its slice; and what is far over
(70–680 ms) is inside device calls on this display, which the Mac does not show.

### The ladder's tables, made as the manifest arrives (2026-12-24)

On Robin's Mac mini the feed line of frozen build 5991aa7 read "the ladder's tables 33.0 ms"
for the Moon (0.0 for Earth). A body with no raster has no base feature until its height
field's manifest arrives, so its tables could not be made with the world; the first window
build after the manifest found them wanting and made them inside that frame. They are now
made in `set_heights_manifest`, as the data arrives, and the frame takes them
(`Terra::relief_made`). It is still that much work once, at load, outside any frame's
`render()`. The Mac's `render()` worst was 31 ms in the same runs, so the 33 ms frame fell
before the page began counting; that is an inference from the two figures, not a measurement.

### The far field is built in the frame's slice (2026-12-24)

The long frames at load, natively (RTX 5060 Ti, 1280×720, `a_descent_by_altitude_band`):

| frame | what | before | after |
|---|---|---|---|
| Earth 0 | the first far field, the first mesh; nothing presented yet | 2.4 s | 2.4 s: loading |
| Earth 1 to 4 | the first window laid out (one piece) and the mesh's first slices | 45–47 ms | 35 and 46 ms: ours, the window's lay-out past its slice |
| Moon, first ground | the first mesh, whole, because nothing is drawn yet | 0.19 s | the same: loading of the first ground |
| Moon, as its height field comes to cover the body | the far field rebuilt whole | **4.1 s** | 213 frames, the most any one spent on it **27.8 ms** |

The far field was sampled, combined and sent whole in whichever frame found it stale. The
first of all still is. Every later one (a height field or a cover map that has come to cover
the body, a new day's season) is made in the slice the window build is given
(`FRAME_TARGET_MS` less what the frame has spent), the whole of it while the window has no
work and half while it has: the finest level a row of samples at a time, the coarser levels a
row at a time (`pyramid::Raising`, which `Pyramid::from_samples` now is, driven to its end),
then rows to the device, and bound when whole. The far field drawn stays drawn meanwhile. The
cost of the bound: the Moon's relief from orbit arrives over about 7 s of frames natively
instead of in one 4.1 s frame; in the browser it will be longer in proportion to a sample's
cost there (not yet measured).

## 12. The Earth figures in code that is meant for any body (2026-12-24)

One rule: the body's own quantity. What was changed, and what each change moved.

| Where | Was | Now | Moved on Earth |
|---|---|---|---|
| `flora.rs`: the plant lattice and the staleness test | 111,320 m a degree | `world::metres_per_degree` of the body's radius, handed in | every stand is a different draw of the same rule (below) |
| `globe.wgsl`: the 8 m texture tile | a copy of Earth's radius | the scene's metres per display unit (`u.air2.w`), stated by every draw | nothing: the figure was the display unit (one Earth radius on every body), so the tile was 8 m on the Moon already |
| the season key (`Terra::epoch_day`) | 86,400 s | the body's `rotation_period_s` from its world; a world that states none is counted in the unit day | nothing: Earth's world states 86,400 |
| the tile store: ring pixels in a `Stack`, `ring_pixel_m`, the device's rows, `stack_slope` | the scheme's metres (a sphere of 6,378,137 m), the slope converted by the scene | on the body (`TileStore::set_body_radius`); the scene's and the shader's own conversions are gone | standing ground byte for byte the same at the five scene sites (57,600 heights each, to 0.1 mm) |

**The plants.** The lattice is anchored at latitude 0, longitude 0, so a cell is 0.1124 % of
its distance from the equator and from the prime meridian away from where it was: Ireland
6.7 km north-south and 0.7 km east-west, Chile 6.4 and 5.9, Mumbai 2.4 and 8.6, Sydney 4.2
and 15.7, Kamchatka 6.8 and 11.5. No plant "shifts": each site has another draw of the
same stand, with the same spacing in metres and the same cover rule. Counted 3 m above
each site, before and after: Ireland 1200 and 1200, Chile 1180 and 1200, Mumbai 0 and 0,
Sydney 909 and 897, Kamchatka 1169 and 1172.

One test went red and is left red for a decision:
`the_budget_buys_what_can_be_seen_not_what_is_underfoot` asserts more than 20 oaks in a
60 m disc where the rule expects 20.0 ± 3.3 (44 cells at 0.45 cover). The old draw held 22
and the new one 18; in both every oak standing is in the picture, which is what the test
is for.

**The tile slope's own gate**, `a_slope_from_the_tiles_is_the_surfaces_on_a_body_of_any_radius`:
tiles holding `A·sin(latitude)` on radii of 250 km, 1,737.4 km and 6,371 km; the store's
pixel is the body's, and its slope is `A·cos(latitude)/R` within a derived bound (the
difference's third-order term, two interpolated readings, two codes of the encoding).
Made to fail both ways: with the store's sizes left in the scheme's metres, and with only
the slope's baseline left there.

**No measured ground, no generated relief** (decided 2026-12-24). A body with neither
raster nor height field stated Earth's 90 m as its coarsest datum. Now `raster_step_m` is
absent there. Its readers: the relief law's inputs generate nothing where no size is stated;
the ladder is not put on the device and the rings are not asked of it; the store's blend
is handed `NO_DATUM_M` for what lies beneath the rings and takes a ring's own pixel where
a ring answers. Gate `a_body_with_no_measured_ground_is_a_smooth_sphere`: the Moon's
world with no field fed stands on the datum sphere, states no datum, draws and builds its
window; with the field fed its ground over Tycho runs −2,723 to −657 m. (The standing
ground was already the sphere: the law's amplitude goes with the slope and a sphere has
none. What changed is that no size is stated.) Not handled: a body with tiles and nothing
beneath them would lose its relief in one step where a ring's trust reaches zero; no such
body exists.

**The plant test restated** (decided 2026-12-24): `the_budget_buys_what_can_be_seen_not_what_is_underfoot`
read "more than 20 oaks" where the rule expects 20.0; it now asserts that every oak
standing in the disc is in the picture, and that the number standing is within three
standard deviations of a Poisson count of the rule's own expectation.

**Found and NOT changed in this branch** (the next body branch, docs/73 §8.9):

- **Pressure.** 101,325 Pa as a divisor is the unit. But `rayleigh_tau(P/P₀)` is a fit for
  Earth's air under Earth's gravity: optical depth goes with the column's molecules,
  `M/(4πR²)`, not with its weight, so on a body of other gravity the same air is given the
  wrong depth (Mars-like: 2.6 times too little). And a world that declares no atmosphere
  mass is given Earth's pressure (`Terra::load_world`). Shipped worlds all declare a mass.
- **The season and the Sun are Earth's on every body**: `solar::senescence_fraction` and
  `orbit::solar_direction_earth_fixed` read Earth's orbit, tilt and rotation; `sky::gmst_rad`
  turns the stars by Earth's day.
- **The air's temperature** is 288 K for every body (`AIR_TEMP_K`, `AirColumn::of_body`), and
  a body the engine has no definition for is given Earth's matter for its gravity.
- Other scene and shared physics, unexamined here: `gravity: 9.81` (`lib.rs` 617),
  `matter.rs` 779 and `pile.rs` 1154 (9.81), `solar.rs` 92 (a day of insolation),
  `flight.rs` and `ballistics.rs` (288 K), `OrbitDemo`'s 86,164 s.

## 13. The feed in the Mac's regime, natively, and its gate (2026-12-25)

The Mac's browser answers in two frames and builds 7–16 pieces a frame; natively an answer
is back the next frame and the store's share was small for a reason the Mac does not have.
So the native descent (`a_descent_feeds_the_window_from_the_device`: 2e7 m to 5 m over
Kamchatka in 1,980 frames, a tile landing each frame, 16 windows) is given an instrument,
`set_rings_answer_delay(2)`: an answer is taken no sooner than two frames after its ask.
With 24 ms slices the store then answered 870–924 of some 5,650 pieces (15.5–16.3 %,
three runs), which is the Mac's 13 %.

**Why each store piece was the store's** (`RingsFeed::excuse`, counted when the
instrument is on). A piece the store answered is given the first of these that holds, no
longer ago than an answer takes and a frame: its window opened; the answering zooms
changed; a tile within its reach landed, or the device does not hold one yet; the asking
was stopped at its third of the slice; the store no longer remembers. Otherwise none.

| run (24 ms slices) | store | window | zooms | tile | share cut | forgotten | none |
|---|---|---|---|---|---|---|---|
| before, one run | 870 | 108 | 16 | 61 | 0 | 42 | **643** |
| after, four runs | 442–539 | 87–92 | 15–23 | 69–77 | 36–60 | 40–41 | **190–250** |

Of the 708 with no cause in one run before, none had had an answer let go in the two
answers' time before; 577 lay further ahead of the build than had been asked an answer's
time earlier. The look-ahead was a count: the most pieces taken in any run of frames as
long as an answer takes. The build goes from one fine piece over several frames to coarse
ones several a frame, and the count was then short.

**The look-ahead by measured cost** (the change). The pieces next in order are walked and
each one's samples priced at the device's measured cost a sample (`SampleCosts`, the
clock's own); the walk stops when the sum passes the slices of as many frames as an
answer takes and one more. The count stays as the least asked. Latency is still the one
the feed measures. Store's share after: 7.0–8.4 % natively at two-frame answers.

**What is left with no cause** (190–250): about a quarter lay further ahead than the
price said (a running mean is not the next piece's cost), the rest lay within what was
asked and were still not asked, which is the order changing as the view moves:
`Build::upcoming` is the order "while the view stands", and in a descent it does not.

**Also read off:** the "zooms" drops (492 on the Mac, 2 before answers were keyed by
ground) are not carried answers (none of them was; counted). They are answers whose
footprint starts from a different ring than when asked, because a ring began answering in
between; before keying by ground the same answers were let go a frame earlier under the
window's name.

### The gate (`the_store_answers_only_what_its_events_allow`, native, ignored: needs the device)

Decided by the Claude on Robin's Mac, 2026-12-25: classification and the bounds that can
be derived; "none" printed and recorded, not bounded by an invented number. The same
descent, answers held two frames, 24 ms slices. It holds:

1. every piece the store answered has one reason;
2. each reason that is an event excuses no more pieces than the events of its kind times
   the most pieces the build took in the frames one event reaches (an answer's frames and
   two). Derived and loose: what the events allow, not what they cost;
3. no piece taken from the store with its ask in flight cost the build more time, over
   the device's, than the frames of slice the wait rule set against it.

One run: 5,746 device, 564 store (8.9 %); reasons [window 92, zooms 17, tile 79, share 32,
forgotten 41, **none 303**]; events [16 windows, 22 zoom changes, 410 tiles, 64 share cuts,
40 forgetting frames]; most taken in an event's reach 50; in flight 2.6 s over the
device's against 11.2 s of slice. "None" over five runs since the look-ahead change:
190–303. It goes in the ledger row for the build.

Made to fail two ways: the wait rule switched off (a piece 70 ms over what the rule set
against it), and one reason left unrecorded (454 reasons for 493 pieces). The third
assertion was first written as a sum and PASSED with the rule switched off (a few long
pieces under the slack of many short ones); it is held a piece at a time.

### Known routes, not taken (both bodies are ahead of live on the Mac)

- **Ask by ground in view, not by predicted order**, so a change of order cannot leave a
  piece unasked. It is what most of "none" is.
- **Narrow the height field's invalidation**: its ladders are made invalid as a whole when
  any of its tiles lands; only pieces a landed tile reaches need be.

## 14. The slope law, the frame's slice, and the far field's arrival (2026-12-24)

Decided by the Claude on Robin's Mac under her delegation, after the descent stills showed
the Moon's generated relief with unlit faces (docs/46 row 116).

### The slope sum on the device

`surface_detail::SlopeSum` is made once on the CPU from the ground's material (which rungs
are friction-held, and μ) and handed to `rings.wgsl` as two more floats of the relief table
(27 a table: 25 amplitudes, μ, the count of held rungs). The device does what the CPU does:
one loop for the steepest the held rungs can be together, the cap (μ − s)/S on their slope
fractions, then the ladder. The derived bound carries the cap's own rounding as a third
term (`SurfaceHere::relief_reach` of five: reach and slope sum of all rungs and of the held
ones, and S): the held rungs' relief may differ by reach × (slack of s over the cap's
divisor + 40 ε). Device against CPU at Earth's window: relief within 7.3e-5 m (0.8 % of
the bound); at the Moon's: 1.05e-4 m (0.02 % of it).

### What ran past the slice, and what was done

Each was found by timing the steps of one frame in the browser, since none shows natively.

| step | was | now |
|---|---|---|
| a new window's storage, made whole and zeroed | 2–20 ms natively before the slice's clock began | the clock starts first; a row is made as it is reached |
| opening a window made ready | 3–12 ms natively, 21 in the browser, after the slice was spent | the texels shared with the window drawn are taken over a row at a time inside the slice while the window is made ready; what is left opens in the same frame only if the slice covers what THIS opening will take (its blocks of the map of levels, at a block's measured cost); else put off one frame, once, and the far field takes the floor in that frame |
| the far field's storage | 34–39 ms of its first frame in the browser | a row as it is reached |
| the finished far field's finest level, copied for the engine, and two sums over it for a diagnostic | about 50 ms of one frame in the browser | handed over, not copied; the sums are made when asked |
| a sample's measured cost, carried to a window on another grid | a chunk planned from the old cost | measured again on each new grid |
| several device answers back in one frame | 10–15 ms of copying in the browser | one always; the rest wait once a third of the slice is spent |

This workstation, browser, three descents a body, `render()` over the whole descent
(f426526; live = ddeac92 by the same page):

| | p99 | worst frame with device-call time off | live p99 | live worst |
|---|---|---|---|---|
| Earth | 27.1, 27.2, 27.4 ms | 38, 32, 31 ms | 27.0–27.2 | 30–36 |
| Moon | 26.8, 26.9, 27.2 ms | 39, 30, 29 ms | 27.3–27.6 | 34–35 |

The one frame over in each body's first descent (38 and 39 ms: 30–31 ms of window work on
a 17 ms slice, at 9.8 Mm and 2.4 Mm) was ours and not warm-up: a window opening on the
level of the one before, over ground they share, copied the shared texels across in one
piece (`Build::adopt` 15 ms and the map of levels 6 ms in a first descent; 7–10 and 3–4 ms
in later ones, where the memory has been touched before), and the opening rule set the
LAST opening's cost against the slice, which was under a millisecond. Now the shared
texels are taken over a row at a time inside the slice while the window is made ready
(`Filling::adopt_rows`), what the drawn window builds meanwhile is taken again
(`Filling::readopt`), and an opening is priced by what it is about to do: its blocks of
the map of levels at what a block was measured to cost. The native test
`a_window_adopting_a_row_at_a_time_holds_the_same_texels` holds the result to the
one-piece copy, with the old window building on between rows.

On that code, by the same page, three descents a body:

| | p99 | worst frame with device-call time off | every band's p99, device-call time off |
|---|---|---|---|
| Earth | 27.3, 27.0, 27.3 ms | 39, 31, 31 ms | under 33.3 (at most 30.9) |
| Moon | 27.0, 27.0, 27.0 ms | 28, 28, 28 ms | under 33.3 (at most 28.0) |

With device calls counted, the Moon's bands below 3 km have a p99 of 36–108 ms on this
display (the frames of the next section) and Earth's are at most 33.3.

Earth's 39 ms frame is over live's worst (36). It is not the old one: at 3.15 Mm, 26 ms
of window work on a 12 ms slice. Over ten fresh first descents on this code there were
two frames over live's worst (the other 37 ms at 4.9 Mm: 17 ms in the mesh's slice and
11 ms after the window's work) and none at 9.8 Mm. A traced frame of the first kind
(30 ms of window work on a 16 ms slice, itself under the bound) had the overrun in the
drawn window's sampling: a chunk that ran 14 ms past its share. In six traced descents
the make-ready stage never ran 5 ms past its own share and no opening took over 7 ms.
So: ours, a sampling chunk planned from a measured cost a sample that ran past the
slice; open in row 115. **The branch's window is whole later than live's on this workstation**: Earth
16.1–16.9 s against 9.8–10.2, the Moon 6.3–6.8 s against 3.0–3.2; a texel costs 5.8–6.3 µs
against 3.7 (Earth) and 3.8–4.1 against 2.0 (Moon). The slope sum and the row-at-a-time
storage together added about 0.7 µs a texel on Earth (5.2 → 5.9, 14.5 s → 16.5 s).

### A frame's window work explains itself

One Earth first descent on 5a081bc had a frame of 130 ms at 4.2 km that was neither a
device call (2 ms) nor any step then named. So the window work keeps a record
(`clock::looks_begin`, `clock::look`, `clock::looks_line`): each step it passes notes its
name, a number that sizes it, the clock and the time inside device calls so far, and a
frame whose window work passes twice the slice the frame gave writes the whole record
as one `appearance: OVER …` line. `web/rig/descent.html` prints those lines, and round
every frame the JS heap and the engine's memory (`window.__wasm_memory`), so a frame
that coincides with a collection or a growth says so. A look is a clock read and a push;
the record is begun again each frame.

What it has shown, in 43 fresh Earth descents on this workstation: every stall of
100–600 ms is inside a named device call; the long frame recurred once (70 ms at 137 km),
with 61 ms between naming 20 pieces to ask ahead and the build's first clock look, no
piece taken and no window being made ready; making the ask's buffers costs at most 1 ms.
The cause is not found. Collections and memory growth occur in ordinary frames at no
cost. A repeatable 10 ms overrun at 6,940 m (window work 32–34 ms on 23–24) is not read
yet.

**The branch was merged with that frame unexplained.** Not accepted and not closed: the
Claude on Robin's Mac, deciding under her delegation, changed an earlier "no merge with
an unexplained 130 ms frame" because the frame is not this round's new code, its rate is
one in about 40 first descents on a display whose every descent already stalls 100–600 ms
inside device calls, live has not had enough traced descents to be known free of it, the
recorder ships with the merge, and a merge can be undone. Six Earth descents of the same
build on Robin's Mac mini showed none. Whether the frame is the engine's or the
browser's is unknown until a record names the step. Nothing is to be fitted round it.

### The frames inside device calls on this workstation

Frames of 100–500 ms inside device calls are in every branch descent here and in none of
live's; on the Mac no `render()` is over 31 ms. Timed by step, they sit in three calls that
live never makes during a descent: the writes of a far field rebuilt after load (139–366 ms
in the write step, three to five a descent on Earth), the copy of the body's height field
to the device (80–289 ms), and the submission of the asks to the device with the read-back
they start (62–331 ms). Live builds its window on the CPU and writes its far field once,
while loading. So the stall is this display's answer to large texture writes and read-backs
made while it is presenting, and the change of ours that brings it is the port itself: the
device is asked and written to in mid-descent.

### The far field arrives over one second

A far field built in slices (§11) was bound whole in the frame it finished: the body's
picture changed in one frame. It now stays bound beside the one before it (three more
bindings in the ground's appearance group, same grid) and the picture is a straight mix
of the two over `renderer::SETTINGS.far_field_arrives_s` = 1 s. **That second is chosen,
not derived**: a presentation setting of the renderer (docs/68), named once in
`renderer::Settings`, decided by the Claude on Robin's Mac under her delegation
(2026-12-24). Nothing in the model reads it. It is counted on the picture's own clock:
the wall clock between frames, or the host's word for how long a frame is shown
(`Terra::advance(real_dt)`), which the frame-stepped rig gives as 1/30 s a frame so its
clips are the same on any machine. (It was a count of thirty frames, which is a second
only at 30 Hz.) A material, being a kind, changes at half way. One built whole in a
frame, or on another grid, is shown at once. The engine had no rule in time for a level
arriving to reuse: a window's levels are blended in space, through the map of levels.
Gate `a_far_field_built_over_frames_arrives_over_frames`: at 1/30 s a frame 30 steps, the
largest 3.7 % of the whole change; at 1/144 s a frame 144 steps, the largest 0.9 %; one
second both; swapped in one frame it fails.

### What this workstation's stills can and cannot show

The branch's detail arrives when the device's answers are read back, and this display
returns them tens of frames late, frame-stepped or not. A frame-stepped still made here
therefore shows what is drawn once a window is whole, and cannot be used to judge WHEN
detail arrives: the Moon's soft rim at 22 s in the stills of f426526 was a window twice
as fine caught in its first frames, and on Robin's Mac mini the same build at the same
second is crisp. Arrival is timed on the Mac (f426526, three runs: Earth's last window
whole after 2.5, 2.5, 2.4 s against live's 2.7–2.9; the Moon's 0.6, 0.7, 0.7 against
0.9; no `render()` over 30 ms).

### The feed gate at both ends

`the_store_answers_only_what_its_events_allow` runs at the slice's floor (1 ms) and at the
frame target (25 ms), the two constants the engine has, in place of one slice chosen to
resemble a machine. At 1 ms: 396–470 pieces the device's, 7–13 % the store's; at 25 ms:
5,600–5,950, 8–11 %. Every excused class is within events × reach at both. Margin on
record: at a build rate like the Mac's (11.5 pieces a frame natively), 523 of 530 store
pieces with their ask in flight had been asked less than one answer-time before; the
look-ahead is short at high build rates.

