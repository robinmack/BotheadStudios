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
