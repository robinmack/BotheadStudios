# Development Journal

A running log of major milestones for the Integrity engine. Newest entries at the top.
Each entry records *what* changed, *why*, and *how it was verified*.

## 2027-01-01 — half a texel, and two pictures that were my own rig

**What.** The shipped heights of every body were interpolated with a sample at its texel's
corner; the land mask and the cover, baked onto the same grid, were read at texel centres.
Found while placing why a gate's tilted plane stood 975 m and 2,992 m up where it was
written 2,000 m. Gate first (`a_sample_is_read_where_it_was_measured_by_heights_mask_and_cover`:
a lone spike and a step edge, three reads, a fiftieth of a texel), seen to fail on the
heights by exactly half a texel, then mended in one function every interpolating read
starts from (`Raster::cell_coords`), on the CPU and for the device's axes.

**Why.** Measured data sits where it was measured. Main has the same read.

**Verified.** Every device gate once on each read (118; 98 then 99 pass). The one gate the
read moved is the Galway eye gate, which now fails rightly: the raster puts that point under
the bay, as the finer heights do. Far shore, ring and liquid figures move by a few pixels;
the Moon's digest not at all. On the page, a control build against the mended one differs by
73 pixels of one code at 10 km and nothing lower.

**What I got wrong, and how it showed.**
- I published a pair of stills with grey-blue land as "the mend's" before building a control.
  The control showed the same grey-blue: I had started two servers without the setting that
  serves the body's tiles. A pair is only a pair when one thing differs, and I had not
  checked that one thing did.
- The stills rig waited on one flag and photographed a view before its plants came. Waiting
  on both flags did not mend that: the page's set of plants grows a step at a time for
  three minutes with both flags false. The rig now names each still for the flags it found
  and says in the name that the plants' rest is not known.
- I guessed the variance gate's figure rose at shores. It is one texel half a body wide:
  the gate reads the far field one frame after load, when it is two texels. A probe whose
  first line prints the grid's size would have said so before any guessing.

## 2027-01-01 — the answer that rests, and three things I read instead of measuring

**What.** Three pieces, on `plants-to-a-pixel` (draft PR #209), all ordered by the Claude on
Robin's Mac under her delegation.

1. *The 25 points, put after the far field is whole: built, measured, taken out.* A far texel
   the cover maps in part took its centre's answer first and its own ground's count after.
   Its gate passed (the far field number for number, the picture pixel for pixel at three
   heights). On the page it bought 1.0 s of first paint and made the far field rest 12 s
   later, because the refinement raised and wrote the whole far field a second time. Ruled
   out and reverted; the ledger keeps the figures.
2. *First paint's lateness placed: it is the cover.* Each thing the branch asks per far texel
   that main does not was timed alone, on the page: the cover's 25 points 1.73 s, its means
   0.68 s, its layers in the coarser levels about 0.4 s, and 97.6 MB to the device against
   main's 25 MB (our encoding 0.59 s, the browser's copy about 0.2 s). Ruled: nothing is
   removed; the gate stays failing and honest. Against that, the page shows a far field
   sixteen times finer each way than main's from 2.2 s until main is whole at 9.3 s.
3. *The six flipping window texels: one piece answered by the store, and a rule so it does
   not rest there.* docs/74 §10 now says the store's answer is what is shown while waiting,
   never what rests: a piece the store answered, at its ground's last level and where the
   device is the route, is queued again and taken only with the device's answer.

**Why.** The standing criterion is that the picture at rest does not depend on the moment.
Two answers a float step apart, chosen by which piece's answer was late, broke it even with
each inside the bound docs/74 derives.

**What I got wrong, each time by reading where a count was to be had.**
- I ledgered that a piece's points are *named to the device by the piece*. Nothing in the
  shader knows the piece. One count of pieces by who answered showed it: 547 from the device
  and one from the store in the build that differed, 548 and none in every build after.
- I reported that 95 % of a window's pieces on the page were the store's. That was a reading
  twelve seconds into a build of 108; my rig had no flag to wait on. With the window's own
  pending flag read on the page it is about a fifth.
- The first owed-again rule queued every owed piece again whatever its level. The build
  samples ground coarse first and finer after, so each late coarse piece became a fine
  rebuild: 2,405 pieces for 1,042 and no rest in 150 s. The native gates all passed with it
  in; only the page showed it. And a page's unbounded build, which asks the device nothing,
  owed every piece for ever: the browser gate found that by timing out.

**Verified.** `the_window_drawn_is_the_window_built_whole_from_what_is_held` passes with no
texel differing at five poses and none owed at rest (it failed on six before); the Moon's
sixteen are one picture, the store's pieces printed beside each (3 to 6 of about 1,200,
differing by the moment). On the page, two runs: rest at 10 km 114.2 and 105.9 s (107 to 109
before), 1 km 23.7 and 24.7 s (26 to 27), 100 m 23.4 and 22.8 s (22); pieces 1,112 and 1,085
for 1,042. The browser gate is back to its known ground-before-window 21.7 %; first paint
22.777 s against main's 17.108 s, as before. Far-shore, ring and liquid gates re-run at the
head read as they did. Not measured: how much later rest comes natively. docs/46 row 118 has
every figure.

## 2027-01-01 — four expectations, three of them wrong

**What.** A night of probes on `plants-to-a-pixel`, each with its outcome stated first.
The plant set's two-valued size did not come again (24 fresh worlds of 24 within 1.2 %),
nor did the Moon's odd picture at 100 km (48 of 48); both are now gates that pass and
print what the machine was doing, and every timing run carries those lines. The detail
window is not stale in a neighbour's fading edge, as I had written from the code: it
equals the window built whole at every pose but for six texels that flip by one float
step, and those are the device's relief. First paint's allowance was taken from this
branch's own slow frame; restated at main's, the check fails by 5.5 s. The slope gate's
high-Sun misfit is not the slope and not, as I then supposed, the read between held Sun
heights.

**Why.** Each of these had a cause written beside it that nobody had tested. Three of the
four causes were mine and were wrong; the gates and the ledger now say what was measured
instead.

**Verified.** `six_runs_of_one_pose_rest_at_one_set`, `sixteen_moons_at_100_km_are_one_picture`
and `the_frame_at_three_heights_with_its_circumstances` pass; 
`the_window_drawn_is_the_window_built_whole_from_what_is_held` fails on six texels and
passes whole with the relief from the store alone; `web/rig/first_paint.mjs` fails
(22.6 s against main's 17.1 s, 0.28 s allowed). Native suite 849 pass. Figures in
docs/46 row 118.

## 2027-01-01 — a mend that mended, and was not worth it

The ring mended by rectangles passed its gate and I took it out. The gate earned its keep
first: a tile's coming changes its neighbours, sixty-four texels in, and a mend that
sampled only under the tile was wrong by a hundred and fifty metres. Then the count: most
of a ring changes when the eye comes down. And I compared it with the wrong whole, the
cheap one at 10 km, and said eight per cent; it is a third. The figure I reported decided
the fall-back. That goes back to be ruled on the right number.

## 2026-12-31 — the ring judged the far field, not the other way

The ring was built to hold a shore the far field cannot. Its level gate, ring against the
far texel beneath, fails in one case only: where the cover maps part of a far texel.
There the far rule takes the unmapped ground as dry in the whole texel's proportion, and
beside a coast the unmapped ground is the sea. Where the cover maps all of a texel the
two agree to 0.4 %. A gate written to check the new thing found the old one.
And twice I took the ring's texel from the wrong "heights": the raster, then the level
held whole. The finest level is held only where a texel covers a pixel.

## 2026-12-31 — the test that said "built" where nothing was

I wrote that the plane rising eastward was built whole. The test was a share of exactly
0 or 1, and far from liquid the far field's own share is exactly 1. Counted directly the
window had sampled nothing in either plane. A one-sided test may say "not built"; it may
never say "built". The floor the window keeps for itself was there to be read all along.
And a mend that kept one list a little longer made the page build every window twice:
the browser gate, run whole, is what said so.

## 2026-12-31 — a gate that passed on ground nobody had built

The slope gate's first two rows pass at 2.2 %. In that scene the window builds none of
the ground in view, nothing is pending, and the engine says it is at rest. The picture is
the far field's means. Only the row that fails was measured on built ground. A rest that
says nothing of whether the ground in view is built is not yet a rest for a picture gate.

## 2026-12-31 — "nothing reads it" was not checked

I stored the far texel's product where its height over the level had been, and wrote
that nothing read that height. A window's unbuilt texels do. The level gate passed and
the slope gate went from 2.7 % to 13 %. Withdrawn the same evening; the gate stays,
failing, with its count. Before taking a slot, grep for every reader of it.

I had also recommended the piece as a cure for the cream beside the land. It could not
be one, and I said so only after the order to build it had come.

## 2026-12-31 — a product of two smoothed means

Open sea a texel and a half from Ireland read a fifth dry. The far texel there stores a
dry share of nought. The shader smoothed the cover's means over sixteen texels and then
multiplied two of them, and a product of means is not the mean of the products. Each
texel's own share is now read between the four about the point.

The gate's first run passed nothing and failed nothing: its view never reached such a
pixel. It failed on its own count of what it had judged, which is why that count is in it.

## 2026-12-31 — the mean was redder in the picture, and mostly not in the light

The mean alone read 19 % redder than the plants drawn. I expected a crown counted wrongly.
In light each tall kind alone agrees with its own plants to 1 %, share and look both. Two
things remain. Between kinds, the mixture gives the first kind all of the ground that both
hide, and the picture shares it: 5.4 % in red, over the level law. And the displayed
picture takes its curve pixel by pixel, so bright crowns beside darker ground do not
display as their mean does: that is most of the 19 %, and it is not the count's.

The first probe hung for an hour waiting on a rest that never came. A wait in a probe
gets a bound and prints what it was waiting for.

## 2026-12-31 — a set cut away whole was never opened again

**What.** The re-cut takes a frame that drew none of a set that holds plants as a reading. Gate `a_set_with_a_step_cut_away_and_time_unspent_is_opened`.

**Why.** From 10 km over a coast every plant of a set stands in one step. A new set is opened as far as the last was drawn, which cut that step, so no plant was drawn; readings were taken only of frames that drew plants, so the step stayed cut with 23 ms unspent (docs/46 row 118). Earlier 10 km coast frames with plants on showed that state.

**Verified.** Gate seen failing at the coast at 640 x 400 and 1280 x 800 (pasture rests at both), passing after; rest gate and shore gate pass; browser gate whole, one known failure (21.7 %), first paint no later than main; fast suite 844 pass; laws 31. Frame cost not measured. Open: the set rests at 1,200 where the budget says 4,800 (under one re-cut step).

## 2026-12-31 — the plants' rest is a state the engine names

**What.** `Terra::flora_at_rest` and one rig helper, `come_to_rest`; the slope gate and the shore gate wait on it. New gate `a_pose_at_rest_holds_the_plants_it_will_hold`.

**Why.** A rig's rest was "no build under way". The set is made 1,200 strong and grows four times a build as the device times it; natively a build ends in its frame, so the old rest was met between every two sets. Sheets and gates read sets on their way (docs/46 row 118).

**Verified.** Gate seen failing on the old rest (coast 1 km: 1,200 plants, then 76,800 and 116,948 bytes changed); passing on the new (76,800 at 1 km, 93,640 at 100 m; six hundred frames and a finish change nothing). Shore, hand-over, level-rule and Moon gates pass on it. The slope gate still fails at 0.0274 against 0.0236 at true rest: not the growth. The four older gates (ground's colour from its cover, the land's name, a finished window, the instrument) pass at this head. Laws 31.

## 2026-12-31 — the liquid: the hand-over's step was the height held, not the share

**What.** The height held for the contour is now the one whose sign the surface rule
reads. The far texel's share is of its own ground, where the cover maps part of it.
New gate for the hand-over. Three things placed (Lough Ree's stripes, the 100 m steps,
the plants at coast 1 km).

**Why.** Ordered by the Claude on Robin's Mac: store the contour's share at each sample.
Built that way first it made the gate worse (0.104 from 0.078) at four times the build
cost; the contour was the estimate that was off, because relief is not laid under a
liquid and the height stepped at the shore.

**Verified.** Gate seen failing (0.418 against 0.497), passing after (0.418 against
0.437; ladder 0.098, 0.048, 0.022, 0.009). Seven liquid gates pass. Browser gate whole:
first paint failed with the far share asked everywhere (45.2 s), passes as built
(23.6 s, main 17.1 s); the one known failure stands (21.7 %). Laws 31.

## 2026-12-31 — the liquid: the hand-over measured, the cost, the sheets

**What.** Measurements only. The hand-over between the contour and the stored share
steps: 0.24 apart on average in the shore's cells, 0.67 dry against 0.50. Frame cost
before and after. Sheets with Lough Ree rows.

**Why.** Ordered by the Claude on Robin's Mac: measure the hand-over, do not smooth it.

**Verified.** Hand-over by the shader's arithmetic on the finest window level, 47,312
points. Frame cost native 1280x800, 7 reps of 200: 4.06 -> 3.71, 22.4 -> 23.1,
18.8 -> 21.3 ms. Frames read in both orders: 0 bytes apart except coast 1 km (2,195)
and 100 m (9,921; counted 21,818). Fast suite 844 pass; browser gate's known failure.

## 2026-12-31 — the liquid, step two: the heights place the shore inside the window

**What.** The shader's dry share is the heights' (the level met on the smooth ground
where a level is drawn larger than its texels; the stored mean otherwise), less the
cover's liquid above the level. A window sample under the level is the liquid alone.
The name is asked only on a body with no cover. The far field declared.

**Why.** docs/73 §8.11; ordered by the Claude on Robin's Mac.

**Verified.** `the_shore_is_where_the_heights_meet_the_level` failed on every count
before and passes: 10 km, 983 px of shore each way, none apart by more than 4 px. Moon
digests at five heights identical before and after. Nine older gates pass (liquid's
edge, window levels, far texel, ground's colour, land's name, crowns, instrument,
finished window, level gate). Browser gate whole: the one known failure. Laws pass.
Beyond the window: 3,910 of 36,933 px at 1 km on the wrong side, declared.

## 2026-12-31 — the liquid, step one: the heights' share held beside the cover's means

**What.** Each texel's cover means now hold the share that is dry by the heights and the
ground's height over the liquid's level (`placed_by_the_heights`). Nothing reads them
yet: no picture changes. The window-levels gate restated for the one mean that is a
height (its own commit).

**Why.** docs/73 §8.11, second form, confirmed by the Claude on Robin's Mac.

**Verified.** `the_liquids_share_is_placed_by_the_heights_and_keeps_the_level_rule`
failed before (no texel dry by the heights; 228 of 576 centres not the heights' answer
at the coast) and passes after: worst 0.00012 from the mean beneath at the coast.
`a_far_texel_is_the_covers_own_texel` and `a_window_a_rig_has_finished_is_finished` pass.
Laws tests pass.

## 2026-12-31 — the cover's straight runs are in the read; instruments with the plants off

**What.** The rectangle's straight sides are the store reading straight lines between
four samples. The dry-share and where-read instruments now answer with the plants off.
The liquid's rule written in its second form (docs/73 §8.11), not built.

**Why.** Ordered by the Claude on Robin's Mac, before any build.

**Verified.** Store read on a 33 m grid: no step, slope breaks on sample lines only. Gate
`an_instrument_answers_with_the_plants_off` failed before, passes after; browser gate
whole shows the one known failure. Disagreement counted over 1,472 coast texels and 256
at Lough Ree. Laws tests pass.

## 2026-12-31 — the liquid: two reads before building, and my correction refuted

**What.** The 10 km rectangle is the cover store's own mapped dry share, not a centre's
name. The quarter at 100 m was a display code; the share is 0.07 to 0.08.

**Why.** Ordered before building: "if they are something else, stop and tell me."

**Verified.** Dry share shown against the store's numbers and the heights at 16,000
points; frames read twice, 0 bytes apart. A first run with the plants off read the
ordinary picture and was thrown away. Nothing built. Laws tests pass.

## 2026-12-31 — where the liquid is: a proposal (docs/73 §8.11)

**What.** A written proposal, nothing built: one liquid share, the cover where it maps
and the heights' level under what it does not, each level the mean of the one beneath; the
shore met on the smoothly reconstructed height. The descent rows re-read at rest.

**Why.** Asked for by the Claude on Robin's Mac; the liquid is the largest regression
against main.

**Verified.** One transect at the coast: cover unmapped 0.85 to 1.00 over the sea, heights
1 m to 26 m under the level. Rows read twice: identical down to 10 km; 100 m differs
between reads (not placed). Laws tests pass.

## 2026-12-31 — a rig's finish is finished, and the engine says so

**What.** `finish_appearance` takes landed cover in at once, as it did heights, and is
made again until nothing is owed; `appearance_pending` is truthful. New gate
`a_window_a_rig_has_finished_is_finished`. The slope gate waits on named states. The edges
on the way down placed against main (entry in row 118).

**Why.** Ordered by the Claude on Robin's Mac: mend the reporting, no convergence wait.

**Verified.** The new gate failed before (pending after a finish; 303 texels built two
frames later) and passes after. Slope gate: 2.23 %, 2.18 % pass; away from a high Sun
2.74 % fails (bound 2.36 %), not placed. Level gate passes. Browser gate whole: the one
known failure (21.7 %). The pasture's 45.3 % and 15.4 % stand in both orders. Laws tests
pass.

## 2026-12-31 — the slope gate reads a window part-built, and no state says settled

**What.** Five reads at the slope gate's pose, nothing changed. Descent sheets (native,
default against the counted look, two sites, five heights) kept in the scratchpad.

**Why.** Ordered by the Claude on Robin's Mac: name what the first plants frame lacks.

**Verified.** Not the plants' cut, arrival, re-cut, stale flag or count; not the stands'
count; not the far field's arrival. After the second `finish_appearance` the window is
built again over four frames (618 to 2,962 texels a frame), each a different picture; the
gate reads the first. `appearance_pending` is true on every frame of that world, so
nothing readable means settled. The gate is not restated. The counted look changes
nothing above 10 km and most of the picture at 1 km. Laws tests 31 pass.

## 2026-12-31 — CORRECTION: the slope gate fails on its first plants frame, not by the far ground

**What.** The entry below placed the slope gate's failure in the sheet-lit far ground.
That was wrong. Two more reads, nothing changed.

**Why.** The Claude on Robin's Mac asked why frames with no plant drawn did not move with
the switch while the plants' frame did. They do not differ by the switch at all.

**Verified.** The window's weight is one on every ground pixel, so the switch mixes
nothing. Read sheet-lit, sheet-lit, counted, sheet-lit, counted, the plants' frame differs
only the FIRST time (2.3251 against 2.2962 red), on 95 % of its pixels. Settled, the
plants are 2.04, 1.73, 1.45 % above their mean, inside the bound: the rig's settling
again. The edge in the ground-between's colour is refuted at the pasture (every window
texel holds non-foliage ground, of the far texel's colour). Corrections written beside the
earlier claims in row 118. Laws tests 31 pass.

## 2026-12-31 — the slope gate fails by the sheet-lit far ground; the cover's numbers keep the level rule

**What.** Two reads, nothing changed: the slope gate's pose with the far ground sheet-lit
and counted; the cover's own means over one far texel against 256 footprints under it.

**Why.** Ordered by the Claude on Robin's Mac: place the two colours, then test the level
rule with no picture.

**Verified.** With the counted look the plants are 2.04, 1.73, 1.45 % above their mean
(bound 2.36 %; sheet-lit 3.32, 0.25, 2.56 %) and the plants' frame no longer moves with
the trees left out of the mean: the default far ground, not a term of the sum. The far
texel's kinds, non-foliage share and its colour are within 4.72 % of the mean beneath it,
one source. The picture's 14 to 21 % is elsewhere, not placed. Laws tests 31 pass.

## 2026-12-31 — the slope gate's grass among trees is a colour, not a share

**What.** One read of the slope gate's failing pose as light. Nothing changed.

**Why.** Ordered by the Claude on Robin's Mac, after the browser gate's remainder.

**Verified.** Drawn trees cover 0.6526 of the picture, their mean hides 0.6611: not
hiding, by the criterion stated first. The grass moves red and green opposite ways between
the two frames (plants over mean 2.0, 1.7, 1.4 % without it; 3.3, 0.25, 2.6 % with it).
Not the browser gate's cause: one window stands in both frames. Not placed further. Laws
tests 31 pass.

## 2026-12-31 — the remainder is the ground between the plants; one texel against nine windows is unclear

**What.** Each kind alone in the mean, before and after a window stands; then one far
texel against nine windows standing inside it. `set_far_ground_counted` can be asked for
on a page (a stray attribute removed, a commit of its own). Nothing else changed.

**Why.** Ordered by the Claude on Robin's Mac: place the 15 % left when the counted look
is on outside the window, then one read of the level rule, no series.

**Verified.** The grass alone carries the remainder at equal hiding; a tree kind alone
shows the ground between at 0.67 to 0.73 of its standing light at the pasture, which by
the open share is the whole 15 % near and 3.6 % far. Across the texel the sign does not
hold: the far texel is 14 to 21 % above the mean of nine windows, which scatter by 17 %.
Unclear by the criterion stated first; not placed. Browser gate whole on the attribute
mend: the one known failure only. Laws tests 31 pass.

## 2026-12-31 — the ground before its window: the light by decision, and 15 % not placed

**What.** Three native probes of the browser gate's two frames as light, nothing changed.
The gate's rig keeps every run's held frame. Row 125 carries a reading and an open
question on whether a thin leaf passes light.

**Why.** Ordered by the Claude on Robin's Mac: say whether the 21.8 % is the light, the
cover, or a reading before something landed.

**Verified.** Sheet-lit far ground 45.3 % from the ground with its window; counted look
outside the window 15.4 %. Not early (unchanged 200 frames on), not the cover (what plants
hide agrees within 2 %). Left at equal cover: bare ground 7.7 %, the stand's counted light
5 to 18 %. The slope was tried and refuted. Laws tests 31 pass.

## 2026-12-31 — the page is native's frame when both hold the same set; the redder stand placed

**What.** Two placements, nothing changed. The page's frame against native holding no
plant in view; the slope gate's plants against their mean, split by kind.

**Why.** Rulings 3 and 4 of the Claude on Robin's Mac on the report at 5a63aac.

**Verified.** Page against native, neither holding a plant in view: 0 of 256,000 pixels
over one code. The 44,453 pixels that once differed on three trees are not placed: this
rig's page held the trees on one run and none on the next. Slope gate: the trees alone are
within the bound of their mean (+1.4 % red); with the grass's counted look in both frames
the drawn trees are 3.2 % redder. The gate stays failing.

## 2026-12-31 — the grain parked: the mesh makes the stand's geometry, not its texture

**What.** A third look that prints: the pasture's stand drawn, and the same stand made with
no device from the kind's mesh and the plants' places, sizes and turns, read the same way.
The page check's sky is marked from what is drawn. Row 125 holds the grain; nothing built.

**Why.** Ordered by the Claude on Robin's Mac as the last measurement of the grain: a
design must rest on what the engine can derive, and a refuted or unclear result parks it.

**Verified.** Made over drawn: 0.97 plant to plant, 0.97, 0.65, 0.47 at 1, 4, 16 cells
across; by the criterion stated before the run, refuted. The made picture matches the drawn
pixels relit by the plain law to 1 to 8 %, so what it lacks is the material's relief and
grain. The dark side of the one-sided facet law explains 63 to 68 % of the plant-to-plant
variation; size and what lies on top explain none. CORRECTED: the earlier looks sized
footprints on the datum, 70 m under the ground; from 12 m they were 0.146 of the width
named. Browser gate whole: sky 0 pixels over; the ground before its window fails 21.8 %.

## 2026-12-31 — the variation that did not fall is one picture holding many directions

**What.** The footprint look extended: plant pixels, ground between and their share apart;
the same patch as the counted look and with no plants; the cover's share and tilt under
each footprint; half the pixels; the June Sun; 256 tufts. Nothing in the engine changed.

**Why.** Ordered by the Claude on Robin's Mac before any design: place the variation that
hardly fell over 4,096 times the ground.

**Verified.** It is a smooth change across the picture (98.6 % of the variance at 64 tufts),
the counted look has the same change, and the bare ground does not carry it. With it taken
out the drawn stand is left varying 0.150, 0.069, 0.0155 at 4, 16, 64 tufts across, the
counted look 0.030, 0.028, 0.0084, the bare ground 0.065, 0.059, 0.0113. The counted look
already keeps the ground between's look at its open share; it lacks the plants' own part
(about 0.147, 0.05, 0.013), which is facing, not number. A third of the 2 m figure is the
picture's own sampling.

## 2026-12-31 — the grain measured: counting does not predict the drawn stand

**What.** A look that prints, `a_look_at_how_a_drawn_stand_varies_between_footprints`: the
pasture's grass as geometry, the frame of light reduced to ground footprints of 1, 4, 16
and 64 tufts across, straight down and at a slant, beside what counting says. Nothing in
the engine changed. The slope gate now reads a settled picture.

**Why.** Asked for by the Claude on Robin's Mac before any design of the counted look's
variation, with an order to stop if counting is far from the drawn stand.

**Verified.** It is far. Straight down the light varies 0.268, 0.205, 0.153, 0.140 where
counting says 0.011, 0.003, 0.0007, 0.0001; at a slant 0.232, 0.151, 0.083, 0.031 against
0.192, 0.048, 0.012, 0.003. The variation hardly falls with the footprint. Not placed.
The slope gate, settled, fails by 3.2 % in red (bound 2.36 %); its 0.338 was the rig's.
The page's frame against native: the sky agrees within one code, every pixel over is on a
plant.

## 2026-12-31 — the slope gate's 0.338 is the order of its frames

**What.** In the preview exposure the stars take the preview's exposure. A page console
line, `__terra.flora_budget_reading()`, says what the plant budget reads on that display.

**Why.** Rulings by the Claude on Robin's Mac on df0225a; this rig's display pins the
page's budget at its floor, so plants on a page are not evidence from here.

**Verified.** The slope's light is x1.023 on plants and x1.008 on the ground between, inside
the bound. The gate's 0.338 came from the first plants picture of a world (ground between
at 1.93) against later ones (2.71), whichever way the switch is set. Which state is true is
not placed. Browser gate whole: the same two checks fail; first paint 21.0 s.

## 2026-12-31 — first paint's slow clump was a mesh waiting on the device

**What.** A frame withheld from the device now fills a ground mesh in flight.

**Why.** In about half the loads the far field was whole 6 to 7 s late. Landed heights wait
for a mesh being filled; the mesh was filled only in frames given; this display's device
acknowledges about one frame a second; and the far field waits on the heights.

**Verified.** A probe page showed the chain (heights landed 32, mesh filling, device owing
2, for six seconds). After the mend the browser gate's five loads are 20.6 to 21.9 s and
first paint passes with its allowance untouched. The gate's other two checks fail as before.

## 2026-12-31 — one slice for a plant piece; the pale ground is the display curve; no blades, no grain

**What.** The plant-piece gate's bound became one slice and failed on siting. Three
uninterruptible lumps were found by timing and cut: the clock asked once a row, the kinds'
meshes made all at once, and the sited list doubling (27 to 31 MB copied in one push). A
preview exposure by the 18 % card rule was added as a look, off by default.

**Why.** Rulings by the Claude on Robin's Mac on the report at 2ad71fd.

**Verified.** The gate passes three of three (longest piece 7 to 9 ms on 16). Light before
the curve at 100 m: the bare ground is 1.2 times main's with the same hue, so the pale
picture is the display curve over the shipped gain. On the page the plant set sits at its
floor of 1,200, so blades are sited and then cut in favour of trees; the ground's grain is
absent (0.013 against main's 0.044 at 100 m, measured in light), not washed out. Browser
gate whole, twice: only its three known checks fail.

## 2026-12-31 — 4c: the census passes, the level gate passes, and what the pale ground is not

The census Mac-Claude asked for, with nothing drawn: each kind's crowns against the cover's
share over ground big enough for chance to be small. Oak +4.3 %, spruce +2.5 %, grass
+3.3 %, all inside 4.72 %. Placing is sound; five spruce in a 30 m disc were chance. All
three run 2 % over because a crown goes as the square of a plant's size.

The level gate now leaves a kind out of the picture when it leaves it out of the mean, and
holds a kind only where three standard deviations of its chance fit inside the level law
(written in docs/73 first). It passes: the pasture's grass is 0.022 from its mean.

The pale ground at 100 m is not the counted look and not the plants: the bare ground with
neither is already the pale picture, 2.6 times main's light, and the trees are pale with it.
That points at the display curve and exposure, which wait for Robin. Not yet separated by
measuring the light before the curve.

Found failing and not placed: the slope gate's own control.

## 2026-12-30 — 4e closed out natively; the browser gate comes up again

Mac-Claude's rulings on bc561d2, carried out.

- The plants' step has its own measure: the longest piece of a build between two looks at
  the clock, against the slice of its frame. Natively the worst is 20 ms on 16, in siting.
  At the bound ruled (twice the slice) the gate passes with nothing cut. The page's 20 to
  43 ms is the same pieces at the browser's speed.
- The timing gates are served the build-time plant table as a page is. The count has its
  own gate, committed failing.
- The 92 ms first frame after a pose was the rig: 97 ms of host file reading inside the
  frame's call. The engine's share was 25.
- The one frame left over the bound was a buffer growing by doubling: the cover's means
  were copied whole at rows 128, 256, 512. Reserved once now. The timing gate: 0, 0, 1 over
  in three runs, where it began at 14, 14, 13.
- "The page did not come up" was the gate asking for a whole window build in one frame
  (110 s on the page) and photographing with 30 s of patience. It reaches its checks now.
- First paint's two clumps: same files, same work; the far field is begun three times, and
  in slow loads the page spends about 5 s with every frame withheld. Not fully placed.

docs/46 row 118; new row 124 (a texel's material name speaks for 72 % of its land).

## 2026-12-30 — 4e: the window's rebuild keeps its slice; the late "mesh" frames were the plants' table

The timing gate (4,000 frames at 100 m over the pasture, native, plants and mesh sliced as a
page slices them) stood at 14, 14, 13 frames over 33.3 ms.

The window. One cause: the pieces the drawn window had built were handed to the new window by
the drawn piece's rows. From orbit one drawn texel is 0.19°; the window at 100 m fits inside
it, so a piece holding it re-read the whole new window in one frame (54 to 90 ms, four
times). Now a piece is given in strips of the new window's own rows. 8, 10, 8 over after.

The mesh that was not. Mac-Claude asked what asks for a mesh 78 s after the pose. Nothing
does: no mesh is begun after the second frame. The 65 ms once every 1.3 s was the plants'
table being lit whole again each time the count finished a line; the count's first patches
take 79 s. A page served the build-time table never counts, so for a page this was the rig;
for a build without its table it is ours, and a line is now lit alone, to the bit the same
table. 3, 2, 4 over after.

Left: the first frame after a pose (92 ms, unplaced), the table's first whole lighting once
a count, and now and then a 28 to 34 ms step of the window's own making ready. The gate
stays failing. docs/46 row 118.

## 2026-12-30 — 4d: the liquid's share is the cover's, a fraction; the squares along the coast

**What.** From 400 km and 63 km over Ireland the wet ground was whole squares about 20 km across,
along the coast and over every lake. A window texel's colour came from the body's measured cover
and its material NAME from the class map's nearest sample (one every 19.5 km); the shader took the
dry share from the name. Now, where the cover maps a footprint, the dry share is one less the
cover's liquid share, carried as a fraction and read as the colour is (`cover_liquid`, `dry_of` in
`globe.wgsl`); the name answers only for the share the cover does not map. The name itself is the
material vote, declared (`Terra::cover_vote`): the largest share among materials that are not the
liquid. Contact and footing are untouched.

**Why.** Decided by the Claude on Robin's Mac under Robin's delegation: no threshold and no majority
for what is shown, since a threshold would only move the squares from 19.5 km to the cover's texel.

**Verified.**
- The gate's bound restated alone (by the samples each pixel reads). It then PASSED on the squares:
  they were not in how a level is read but in what the texels held. A third clause was added, alone
  and seen failing (33 of 1,130 pixels from 400 km; 393 of 3,965 from 63 km): the share shown lies
  within the cover's own range nearby. After the mend: 0 and 0.
- The vote's error over Ireland (4,492 points): of the land spoken for, 0.279 in the mean and 0.648
  at most is not the named material. Its gate was seen failing with the old name.
- 839 native tests pass. Three neighbouring device gates fail and fail the same before the mend.
  The browser gate still fails as before (the page did not come up). First paint flaps between two
  clumps on this display, before the mend and after; not placed.

## 2026-12-30 — 4b: a set at its bound comes to rest; the gate counts one thing

**What.** The step rule (`clock::Recut`) forgot a step's failures whenever one timing said it fits, so a set whose smallest step straddles the frame's time for plants was cut and opened without end. The wait now doubles for as long as the set stands. Separately, by Mac-Claude's decision, the gate `a_set_cut_small_finds_its_way_back` compares the plants handed to geometry, not the plants drawn (two unlike counts).

**Why.** Mac-Claude's item 4b. After 4a the other two 4b gates passed with no change: the plants had never been told of landed ground.

**Verified.** Unit test: 34 changes in the last 6,000 frames before, at most 2 now. Gate seen failing for not settling, then settling three runs in a row, then passing three runs in a row restated (29,442; 24,857; 31,760 against 29,442). Open: rows 118 (the same device time for unlike sets) and 123 (a set never remade smaller).

## 2026-12-30 — 4a: the ground changed before what was built on it was told

**What.** A landed tile of the body's height field was the ground at once; the mesh and the window were told 6 to 30 frames later, the plants never, and the eye stood on the new ground under a mesh of the old. Now a landed tile is held until one step, at a frame's start, makes every landed tile the ground and tells the mesh, the far field, the window and the plants; the step waits for a mesh being filled.

**Why.** Mac-Claude's item 4a: a part-built mesh on screen is what Robin sees as fragmenting. One cause served the mesh across frames, the plants not on the ground as it is, and the pasture eye 3.607 m off.

**Verified.** Seen failing on `7118b86`, passing now: `a_mesh_built_across_frames_is_the_mesh_built_in_one`, `ground_that_lands_during_a_build_is_under_the_plants_after_one_more`, `the_eye_stands_on_the_ground_it_sees_at_the_pasture`, `plants_built_across_frames_are_the_plants_built_in_one`. The raster spikes gate met measured Alps (0.599 is ground) and is back on the raster alone. The Galway eye gate passes only because it judges before the finer tiles are the ground: that pass counts for nothing. Detail: docs/46 row 118.

## 2026-12-30 — the far field in a spread order: no sample thrown away

**What.** The far field's coarser levels shown on the way were each sampled on their own grid by the surface rule, and a quarter to two thirds of their texels were outside the level law's bound from the mean of the body's own. Now the body's own grid is sampled once, a pass a level from the coarsest, and each level shown on the way is made of the body's texels sampled so far. The far field goes to the device in ten larger writes. The window's wait was asked to be relaxed and was not: by the window's arithmetic the relaxing asked for is the present rule.

**Why.** Mac-Claude's decision on the failing gate: the picture must not shift as levels land, and no level may cost twice.

**Verified.** `a_coarser_far_field_shown_on_the_way_is_the_mean_of_the_bodys_own` passes: whole, every level is the mean of the one below (error 0.000000); on the way the error is printed and falls (0.169 at 59x29 to 0.025 at 945x472). Built in slices the far field is bit for bit the one built whole, in 831 frames where the ladder took 1,017. On the page: whole 20.9 s in (main 17.3 s), first-paint gate passes on five runs. Found and not mended: the reducer on an unevenly halving grid is level to level, not to the body's own. Detail: docs/46 row 118, docs/73 §8.10.

## 2026-12-30 — the page's far field: withheld frames did no work

**What.** On the branch's page the body's far field took 390 s to be shown. A frame is withheld while the device owes more than one; the finished sign is a read-back that takes most of a second on this workstation's display; and the frame's sliced work was done only in frames given. Now a withheld frame still does its sliced work, the far field is shown coarse to fine with each level whole, and the cover's four layers are one device write.

**Why.** A visitor waited six and a half minutes for a globe. The withholding rule is this branch's own; main never had it.

**Verified.** On the page (this rig, one run each): whole at 390 s before, 30.9 s after; main 17 to 19 s; 945x472 is shown 3.5 s after the first frame. `web/rig/first_paint.mjs` was seen failing before and still fails its first part by about a second; its second part (a window at 100 m) passes. Seven native far-field and window gates pass. What is left is the last level's device writes (10 to 13 s against main's 1.2 s), not placed between the cover's bytes and this display. Detail: docs/46 row 118.

## 2026-12-29 — one cover, stage 2: the finest level held, and the window's own levels

**What.** A plant's place asks the cover store at the finest level held there, and no plant
is stood on a coarser answer while a finer one for the eye's place is on its way. Every
pyramid level, the far field's and the detail window's, carries the cover's means, reduced by
the one rule the colour is; the shader reads the window's own inside the window. The second
reducer in `canopy` is removed. The browser gate's page is served the body's tiles.

**Why.** Stage 1 stood a 21 km texel's 17 % forest evenly on a pasture (docs/46 row 118;
decisions 2 to 4 of the Claude on Robin's Mac, 2026-12-29 12:15).

**Verified.** `no_plant_stands_on_a_coarser_cover_while_a_finer_is_on_its_way`,
`the_windows_levels_carry_the_cover` (finest texel and plants' shares agree; coarsest of 8
levels 2.4e-7 from the mean of the finest) and unit
`the_coarsest_cover_is_the_mean_of_the_finest`, each seen failing first. 835 unit tests pass.
NOT green: the thirteen device gates that stage 1 broke all still fail, and the browser gate
fails both checks (44,435 px over one code; ground 21.5 %, placed as drawn plants against
their mean). Work in progress.

## 2026-12-29 — one cover, stage 1 built; thirteen gates newly fail

**What.** The far field's texels carry the body's measured cover (kind shares, liquid, unmapped, between-plants colour); the plants are scattered from the cover itself; the rig has one host that answers every gate's world with the body's whole levels.

**Why.** One question, one answer (docs/73 §8.10).

**Verified.** `a_far_texel_is_the_covers_own_texel` passes to 2e-8 after failing. Full chain: 68 of 83 pass; hand-over and rim fail as before and thirteen that passed now fail. Stopped for a decision; nothing merged. docs/46 row 118.

## 2026-12-29 — a far field's levels halve unevenly

**What.** A far field has levels down to one texel a side on any grid; a coarser texel is the area-weighted mean, on the sphere, of the two or three a side beneath it. On a grid that halves evenly it is the rule as it was.

**Why.** Earth's coarsest cover level is 1890 by 945, which gave a far field one level. Decided A by the Claude on Robin's Mac.

**Verified.** Two unit gates seen failing first; eight device gates pass. docs/46 row 118.

## 2026-12-28 — stage 1 of one cover: the order, and the open items

**What.** The reader's far-field figure mended. Stage 1 stopped before building: what a page holds whole could not make a far texel the mean beneath it on the class raster's grid. The 22:25 order then set the far field on the body's own coarsest grid, the liquid a texel SHOWS from the measured cover where mapped (contact stays with the heights), and coasts from the cover's own mapped-share plane.

**Why.** One question, one answer: what covers a piece of ground.

**Verified.** docs/46 row 118 holds the order and every open item in full. From the tiles: the coarsest cover level keeps the mapped share (0.290 at the coast texel).

## 2026-12-28 — far ground off again; a derived exposure; the gates' hosts

**What.** The counted look outside the window is off by default again and the browser gate's ground check fails by design. Reports: a photographic rule gives exposure 1.07 against the shipped 22; the eight window-forcing gates do not judge a coarse far field.

**Why.** Decisions of 2026-12-28, 21:05.

**Verified.** docs/46 row 118. Nothing in the engine changed for the reports.

## 2026-12-28 — the patches at 400 km are two covers

**What.** Report only. The rectangles and salmon blotches at 400 km are the plants' look reading cover from the 19.5 km class raster while the window's colour is made from the 100 m cover fractions. The far field's texel is one sample, not the mean of what is under it (the stepped coast). Pairs show the counted look outside the window spreads the blotches.

**Why.** Robin's first complaint, still on screen.

**Verified.** docs/46 row 118: levels read beside the level below, the plants-off control, the step scan, nine pairs. Nothing changed in the engine.

## 2026-12-28 — the counted look outside the window; the page's ground gated

**What.** The ground outside the detail window shows its plants' counted look by default. The browser gate waits for the window and the far field, and holds the ground before its window to the ground with it (committed failing at 23.4 %, passing at 0.4 %).

**Why.** A page whose window had not stood showed bright blades ending in a line on a dark sheet, and no native gate saw it.

**Verified.** docs/46 row 118: browser gate, twelve device gates (hand-over and rim fail as before). The exposure (22) has no derivation on record.

## 2026-12-28 — a page's canvas is drawn with the display's curve

**What.** The page showed tone-mapped light as codes (its canvas offers no sRGB format); natively the target encodes. A canvas is now drawn through an sRGB view. `Terra::detail_window()` says whether a detail window stands and whether the far field is whole.

**Why.** One renderer gave two pictures and every gate judged the native one.

**Verified.** Page with against page without: the sRGB curve to one code at 400 km, 63 km, 10 km. Browser gate: the page's sky is the native sky within one code at every pixel; seen failing with the curve out (worst 74). Suite and gate in docs/46 row 118.

## 2026-12-28 — the bright blades are the missing detail window; two-swell parked

**What.** Two-swell rule parked on `not-for-merge/two-swell-wip` (`e9fa733`). Browser against native placed: the ground beyond the blades was the far field's sheet because no detail window stood (the previews never served the body's tiles; this rig withholds its frames); a native frame with no window matches the browser's light to 0.4 %. The page's canvas has no sRGB curve, natively it has. The frame clock's 5 ms is not placed (card in P1 at 1,550 MHz under the instrument). A coarse level's light under a low Sun is off by -19 to +42 % under either swell rule.

**Verified.** Stills and counts in docs/46 row 118. Nothing built on the candidate line.

## 2026-12-28 — checks on ca4cba2; the round-part stand-in reported

Thin-cover gate whole: passes, worst -1.67 %, 210 s. Rim gate: 12 bands, 7 old and 5 new marginal ones in the same near region. Eye-height read: +0.26 to +0.56 ms a frame natively; today the frame clock reads about 5 ms high on old commits too, cause unknown. How coarser round levels are made (one swell, for the plan outline) and what they would have to conserve (the side as well) is in docs/46 row 118, for decision.

## 2026-12-28 — the plants' table is counted at build time and shipped

**What:** the build counts the table (26 s native) and writes it under the hash of what it is counted from; the engine asks for it by that key through `data_wanted`, takes it if it is this build's and refuses it otherwise, counting as before. Decided by the Claude on Robin's Mac.

**Verified:** refusal test in the suite; device gate (the build's table gives the same table and picture as a count, a wrong file is refused); the browser gate fails if the built page did not take its table (seen failing with the file withheld). Suite 833 passed. Not built: the fallback's arrival order and its first-paint gate.

## 2026-12-28 — an eye inside a stand, as geometry; the brown band was the cover read

**What:** one count per line gives what a stand hides from every eye height (the lowest surface of each plant over each sample); the table holds it at twelve derived shares of the stand's top (705,600 bytes) and the ground reads it with the eye's height over the pixel's ground. Decisions of 12:25 by the Claude on Robin's Mac; the bound for a share is stated in docs/73 §2b.

**Verified:** the gate against rays failed without the axis (worst +96 points) and passes with it (worst +1.81). Suite 832 passed, browser gate passed. The stills do not change: the brown band had already gone with the cover read (834fee7), and my earlier attribution of it to the eye being inside the oaks was wrong (docs/46 row 118). The slab's light is far from the whole stand's (-67 to -97 % at a tenth of the top): declared, owed.

## 2026-12-28 — thin covers read in -ln(1 - hidden); an eye inside a stand measured

**What:** the table's cover axis is read in -ln(1 - hidden) a unit of cover, in `canopy::hidden_at` and the shader alike, with a gate over grass, oak and spruce on every line at covers 0.05 to 0.2. `Counting::below` and an instrument measure what a stand hides from an eye inside it; nothing is built on that yet.

**Verified:** the gate failed on the straight read (57 reads) and holds on the new one except 12 reads straight down that were the ray helper's own fault (mended; 0, 9 and 52 degrees rerun and pass; the whole run not repeated). Hand-over on the flat grass line -13.9..-0.5 points before, -3.2..+0.5 after; it and the rim gate still fail (docs/46 row 118 has every figure). Fast suite and browser gate pass.

## 2026-12-28 — a browser's verdict on the shaders is part of the suite

`scripts/browser-gate.sh`, run by `scripts/test.sh` on every whole run: the built page in a real browser; any shader or validation message, or a frame of one colour, fails. Seen failing on the shader that drew nothing (116 messages, a black frame); its first empty-frame test was fooled by the page's status panel and was corrected by looking at the frame.

## 2026-12-28 — the order from here (08:35, head 5b4160d)

The Mac's look confirmed both regressions (a minute of bladeless ground; a hard brown band under the horizon). Order: 5 a browser shader gate in the suite's script (any WGSL message or an empty frame fails) -> 1 the eye inside a stand as geometry (hiding counted through the slab below the eye; report before building) -> 2 ship the counted table as data, refused by hash, counting as the fallback, lines to 73 degrees first -> 3 the cover axis under a quarter read in -ln(1 - hidden) if the widened gate passes for grass, oak and spruce -> preview, stills, report -> 4 the round-part stand-in, report first. Full text in docs/46 row 118.

## 2026-12-28 — the page drew nothing in a browser; the flat lines' cost

Photographing the 5206 preview found that a browser had refused the shader since cb05748: an instrument's frame returned from inside a branch on the pixel's own data, after which a browser's WGSL forbids texture samples. Native devices accept it and no gate saw it. Repaired (the return moved after the branch); a gate that parses the shader by a browser's rules before a push is owed. The same look found the count now takes fourteen times the work (28.3 s natively against about 2), nearly all of it the six lines past 78.5 degrees, spent 2.5 ms a frame: minutes of dark ground in a browser before the table lands. Not repaired; the Mac decides.

## 2026-12-28 — own blades whole on the new table; a band at the horizon

Own blades drawn whole now read -0.6 to +2.0 % over the mean (were up to +4.1): the hides half is closed by the table's lines, the light half is halved (+1.0 to +1.4 % a plant pixel, about 0.5 of it the grain). Looking at the stills found a band of bare ground along the horizon at eye height that the old picture does not have: at 89 degrees and flatter the table says the grassland's few oaks hide all the far ground, the summed weight finds drawn oaks in front, and the ground gives everything up. The eye stands inside the oak stand's height, where the line of sight passes trunks and not crowns; the table has no answer for an eye within a stand. Not repaired; the Mac decides. Every open item is in docs/46 row 118 under this date.

## 2026-12-28 — the ground sums the plants' weight along the line of sight

The weight that thins the stand is now the mean along the stretch of the line of sight inside the stand's height, at two steps (two, four and eight agree within 0.3 points; one does not). No measurable frame cost. The hand-over's gate now holds one kind a scene and an oak scene from 1,500 m, where a tree's hand-over is in the picture. It still fails: grass -4.7 to -1.6 points steep and -13.9 to -0.5 flat (it was +13 and -22), oak +1.1 to +3.8. What is left on grass has the sign and shape of the cover axis under a quarter; on oak, of the coarse rungs drawn at the hand-over. The rim's single bands fall to 8 and one for 16 to +0.4 %.

## 2026-12-28 — the count stands on the kind's finest mesh

One rule for every kind (it was the coarsest rung). Derived again on it: fourteen lines of sight (0, 9, 15, 23, 30, 41, 52, 63, 73, 80, 84, 87, 88, 89) and eight Sun heights (0, 3.4, 12.1, 20.0, 32.8, 57.6, 82.5, 90). The commit before this one had not rerun the Sun heights' derivation, which the flat lines alone had already moved to eight; corrected here. Table 564 KB; counting 4.1 / 8.9 / 15.3 s (oak, grass, spruce); frame 13.03 and 16.78 ms. Whole drawn oaks beside the count: -0.8 / -4.9 / -4.7 points where they were -3.7 / -11.1 / -16.9. Coarser oak rungs hide up to 7 points more than the finest from a slant (rung 3), 3 (rung 2), nothing (rung 1): reported, not repaired.

## 2026-12-28 — the table's lines of sight are derived, out to 89 degrees

Fifteen lines (0, 8, 12, 18, 23, 30, 41, 52, 63, 74, 80, 84, 87, 88, 89 degrees from straight down) where there were nine to 78.5, by the criterion that gave the Sun heights, for hiding and light, over three kinds; the clamp is gone from shader and count, and from 89 degrees to the horizon the table is held, where a quarter cover already hides everything. The table is 554 KB; counting it natively takes 4.4 s (oak), 8.0 s (grass), 23.8 s (spruce); the frame costs 0.1 to 0.2 ms more. The new gate (table against the count at every degree to 88) failed 235 reads on the old lines and none on the new. The rim's single bands fall from 36 to 19. The hand-over's gate still fails, and its flat line has turned from +34 to -22 points: the cover axis under a quarter reads a thin stand as hiding up to 17 points (grass) or 28 (oak) too much at 84 to 87 degrees. Reading that axis in -ln(1 - hidden) fits the rays to three places; not built, the Mac decides.

## 2026-12-28 — the order from here (04:05, head c07d294)

A: the table's lines by the derived criterion out to the horizon, the clamp removed in shader and count together (report, then build if under 2 MB and a minute; gate: table within 2.36 % of the exact count from straight down to 88 degrees). B: the count stands on the finest mesh; then report how far coarser oak levels hide more. C: the ground sums the weight along the line of sight inside the stand's height; the hand-over's gate weighs by kind and stands higher. D: the light half of own blades over the mean, rerun after A. Then gates, the 5206 preview on the head, stills, report; then the cut set's size, the sweep, the three-part blade, the set gate, the shadow count. Every open item is listed in docs/46 row 118 under this date.

## 2026-12-28 — the table beside the count at the exact line and cover

Report only. Past 78.5 degrees from straight down the table is held (and the count itself turns flatter lines up to its last): a whole stand loses under 2 points of what it hides, a thin one 10 to 28, and thin stands are what the hand-over asks for. Between 65.4 and 78.5 degrees the read between lines is 1 to 3.6 points under the exact count, which is the hides half of own blades reading over the mean. The cover axis under a quarter is within half a point except at the last line. The oak's count stands on the coarsest rung, which hides 3 to 7 points more from a slant than the finer rungs drawn near. The hand-over gate's oak scenes held no hand-over (a weight summed over kinds); owed.

## 2026-12-28 — the instance carries the plant's own draw

`PlantPlace` is seven numbers (28 bytes): the shader's two chances (who stands across the hand-over, which fragments of a solid are kept) are made of the plant's own draw, not of its turn. A gate holds the shader's text to that and the chances to independence of turn, size, place, the level's draw and each other. Native cost by the wall clock: +0.04 ms at 299,829 plants (16.68 to 16.72 ms), nothing separable at 90,000. The rim gate and the hand-over's gate fail as before.

## 2026-12-28 — own blades drawn whole over the mean farther off: two halves

Report only. At 3.8 to 6.2 m (lines 67 to 74 degrees from straight down) own blades hide 1.6 to 2.2 points more of the band than the count says (+1.4 to +2.0 % of light) and a plant pixel's own light is 2.0 to 2.2 % over the counted look's; the two sum to the +3.3 to +4.1 %. It goes with the line's angle, not the place in the picture. The ground's mean is not it (one blade for 4, lit by the table, agrees). The grain's level is at most half of the light's part. Also ledgered: the set's cut goes by size, so a cut set's mean size is over the stand's; not measured.

## 2026-12-28 — the ground asks the count what the plants drawn hide; its gate still fails

`fs_ground` reads what a stand thinned to the hand-over's weight hides from the table's share axis and carries the difference from the whole stand's. A new gate compares the pixels showing a drawn plant with what the mixture allows for, by fifths of the weight: grass on a steep line was up to +39.5 %, now up to +14.3 %; on a flat line +63.2 %, now +33.4 %. The rim gate's bands outside their bounds went 93 to 35 and the hand-over's excess of light about halved. Left, not repaired: the weight is asked at the ground point while the plants that hide it stand up to a fifth nearer (a scratch at mid-height overshoots: -7.4 %); the flat line looks past the table's 78.5 degrees; drawn oaks show on 4 to 11 % fewer pixels than counted.

## 2026-12-28 — the excess inside the rim placed: thinned plants hide more than their weight

Report only. Across the hand-over's octave the ground's pixel takes the drawn plants to hide their weight `w` of what the whole stand hides; along a slanted line they hide `1 - (1 - h)^w` (measured 0.840 of the band at w = 0.687 where the rule takes 0.641; the law gives 0.843). More plant pixels, fewer ground pixels than the mixture allows for, so the dark bare ground is under-shown: +2 to +5 %. A further +2 to +4 % of own blades drawn whole at 3.8 to 6.2 m is not placed. Candidate repair, not built: the ground asks the count what the thinned stand hides.

## 2026-12-28 — the level's draw is the plant's own, not its turn

`Sited::draw`, a number of the cell's beside the turn and the size. Two gates, each seen failing with the turn as the draw: within a level the turns are even (mean direction 0.45 before, 0.01 after, chance under 0.04), and a stand changing level shares the counted light by facing as one level does (1.073 before, 1.012 and 1.018 after, bound 2.36 %). The level gate now PASSES (grass at 1.28 px 5.34 % to 1.34 %). The rim gate's one blade for 4 is +0.4 % pooled (was +6.4 %); it still fails on 93 single bands (387), nearly all in the hand-over octave inside the rim. The shader's two other draws (which plants stand across the hand-over, which fragments of a solid are kept) are still multiples of the turn: listed, not repaired.

## 2026-12-28 — one blade for 4's excess placed: a plant's level is drawn from its turn

Report only. The split forced every plant to one level and read level with the mean; the rim gate's bands hold the levels as they fall and read 6 to 7 % over. A new instrument on the gate's own poses and bands: as the levels fall +8.4 to +9.2 % at 2.5 to 4.8 m, each level alone -1.2 to +3.4 %. The broad blades' share by facing averages 1.073 in the mix and 1.008 to 1.025 for a level alone, because the draw that decides a plant's level across the change-over octave is its turn (`own = yaw / TAU`). With the draw scrambled from the turn (scratch, not kept) the share is 1.009 and the band -0.15 %. A second excess of 4 to 6 % in the octave inside the rim, own blades included, is not placed. Nothing repaired.

## 2026-12-28 — the rim gate judges own blades against the counted look; the half floats in a browser

New hold in the rim gate: a plant's own blades beside the counted look over 36 places, two lines and two Suns, bound 2.36 %. With the old nearness put back it fails (+5.1 % and +13.4 % at a high Sun); on the head it reads -0.4, +1.1, -0.3, +0.4 %. In a browser the half-float levels draw without error, the picture is alike and GPU memory is +51 MiB; this rig cannot time frames. The Moon's near picture is flat because `lunar_regolith` declares only an albedo. Error-carrying eight-bit levels are ledgered as the cheaper form, not built.

## 2026-12-28 — the rim gate over 36 places a pose; where the gates stand

The rim gate takes 36 places a pose and prints the spread between places; bounds unchanged. One blade for 4 is +6.3 to +6.6 % over its mean pooled (29,339 plants) and +7.08 % +- 0.23 place by place: a real excess, not three places' chance. One for 16 is inside its bound (+1.9 % pooled). Level gate 5.34 % against 4.72 %; the settled-set gate passes; conservation fails at Sun 0 by design. The count's and the grain's repairs moved none of these: broad levels are lit by the table they are compared with.

## 2026-12-28 — the grain holds its unit mean at every level

The colour's levels are computed unrounded and held as half floats; the shader and the materials are unchanged. New gate `every_level_of_every_material_holds_the_grains_mean` (38 materials, every level over the 1 x 1 level within one part in a thousand): worst 13.6 % before, 0.065 % after. With the count's repair, own blades beside the counted look are -0.39 % +- 0.74 and +0.40 % +- 0.63 at the two columns run (-4.9 % and +9.4 % this morning). Cost: the colour array doubles to 106 MB for 38 materials. Near pictures brighten by up to 10 to 13 codes; far ones do not change. Owed: a still of another body (the native Moon picture is flat). The grain's physical scale is ledgered as an open design question for Robin, not built.

## 2026-12-28 — the count's nearness repaired

`Counting::advance_both` orders the surfaces over a sample by how far up the line of sight from the ground point each is, the same on every copy of the wrapped patch. New gate `a_count_is_its_stand_seen_with_no_wrap` (a patch as counted beside the same patch by rays with nothing wrapped; tuft and oak): the Sun's light was off by up to 15.9 % and 11.2 %, now within 0.005 % on all 72 readings. Counting time and table bytes unchanged. Own blades beside the counted look are now -3.95 % and -3.15 % at the two columns run, which is the grain. The level and rim gates read the same before and after: broad levels and solids are lit by the table itself, so those gates cannot see a fault in it (ledgered). Stills move by at most 3 codes at the grass site.

## 2026-12-28 — the count misjudges nearness across its patch's wrap; the grain's mean is under one everywhere

Report only (docs/46 row 118). The millimetre sampler on the engine's own drawn clumps reproduces the picture in all four columns (cosine 0.6148/0.6350/0.6164/0.5640 beside 0.6139/0.6330/0.6161/0.5564; seen height 0.214/0.233 m beside 0.215/0.232 m), so the draw and the rasteriser are right and placement (feet, size, density, no vertex bend) does not differ. The count's 12-cell patch wraps a fallen sample but compares nearness by the point's own distance along the line, so a blade top that crosses the edge loses to lower blades. Taking nearness as height along the line in the stand sampler moves the count's stand to 0.6157/0.6335/0.6188/0.5608 and closes 81-110 % of the four gaps. My earlier "independent" stand sampler had copied the wrap and the nearness rule; its agreement with the count proved nothing, and that claim is withdrawn. The same code counts every kind.

The grain: 8-bit levels rounded half up, so the 1 x 1 level the shader divides by sits 1.3 counts above the true mean (0.9638 for grass green). Ground pixels are low by the same (0.949-0.975). The grain has no stated physical scale; its size is the shader's 8 m tile. Nothing repaired.

## 2026-12-28 (early) — the two terms split and witnessed: the grain, and a picture that shows more of the upper blade

- **What:** the instrument gained the relief/grain split, the height on the plant of the surface seen, the count over twelve patches at the exact Sun, and a third reading (THE STAND, SAMPLED: the count's stand sampled every millimetre, sharing none of its arithmetic). Report only.
- **Verified (RTX 5060 Ti native, 640 x 400, 36 places, one run each):**

| | Sun 13.2, 55.7 | Sun 13.2, 71.1 | Sun 59.9, 55.7 | Sun 59.9, 71.1 |
|---|---|---|---|---|
| relief (law on relief beside on mesh normal) | +0.05 % | 0.00 % | -0.17 % | +0.01 % |
| grain where the light falls | -4.6 % | -3.2 % | -4.6 % | -3.1 % |
| mean cosine: drawn | 0.6137 | 0.6330 | 0.6161 | 0.5564 |
| mean cosine: counted, 12 patches, at the drawn cover | 0.6236 | 0.6561 | 0.5895 | 0.4857 |
| mean cosine: the stand sampled | 0.6233 | 0.6568 | 0.5898 | 0.4896 |
| seen height: drawn / sampled (m) | 0.215 / 0.205 | 0.232 / 0.195 | 0.215 / 0.205 | 0.232 / 0.195 |

- **Reading:** the shading-law term is the grain, whose mean over what is seen is 0.956 and 0.968, not the one its rule states; the relief does nothing on a blade. The count agrees with an independent sampler of its own stand within 0.8 %, so its sum is right; the picture shows surface 5 % and 19 % higher on the blades than that stand does. Draw and count use the same mesh (the baked one-slab blade), so the stale blade is not the cause.
- **Unplaced:** why the grain's mean is under one; what differs between the drawn stand and the counted one.
- **Owed:** the cover product's guide (four addresses, 503/503/404/403, in docs/46 row 118). Main ships the stale compiled forms too.

## 2026-12-27 (late night) — the compiled assemblies are stale, and the stale grass blade is what ships

- **Found (not swept):** `compile-assemblies --check` fails on seven of ten compiled forms, on main too. Nothing runs that check. Six are a new field only (`roll_rad`). The grass blade is not: the baked form is one slab; the source has been lamina + midrib + lamina since 2026-08-17 (docs/46 row 64), 11.9 % more matter.
- **What a sweep does:** the drawn and counted blade becomes three parts a length; the clump's mass goes 14.25 g to 15.94 g; four suite tests fail at once (fast suite stops at the first batch).
- **A hole in the check:** a clump's totals come from the baked blade, so the check passes only after compiling twice.
- **Held:** whether to sweep now (changing the blade under the open light question), and whether the drawn blade should be the three-part one at all. The cover product's guide: the provider answered 503 again.

## 2026-12-27 (late night) — the own blades' light term by term: two terms, and the gap changes sign with the Sun

- **What:** the instrument (`the_drawn_blades_mean_cosine_beside_the_counted_one`) now reads, on the own blades' plant pixels, the drawn light's Sun and sky parts beside the counted look's, the shading law's cosine beside the plain cosine of the mesh's normal, and the faces turned from the Sun; `BLADES_FINE` repeats twelve places at two and three times the picture's size; `BLADES_EPOCH` names the day (a midsummer noon gives a 59.9 deg Sun). Report only; nothing repaired.
- **Verified (RTX 5060 Ti native, 640 x 400, 36 places, one run each):**

| drawn beside counted | Sun 13.2, line 55.7 | Sun 13.2, line 71.1 | Sun 59.9, line 55.7 | Sun 59.9, line 71.1 |
|---|---|---|---|---|
| the Sun's part | -5.4 +- 0.7 % | -5.9 +- 0.6 % | +2.0 +- 0.8 % | +11.1 +- 0.7 % |
| the sky's part | -2.2 +- 0.7 % | +1.5 +- 0.6 % | -2.1 +- 0.7 % | +1.8 +- 0.6 % |
| both | -4.9 +- 0.7 % | -4.9 +- 0.6 % | +1.3 +- 0.8 % | +9.4 +- 0.7 % |
| the shading law's cosine beside the plain one | -4.6 % | -3.2 % | -4.8 % | -3.1 % |
| the plain cosine beside the table's | -0.8 % | -2.8 % | +7.2 % | +14.7 % |
| faces turned from the Sun, drawn / counted | 0.032 / 0.023 | 0.006 / 0.001 | 0.055 / 0.072 | 0.150 / 0.166 |

  The air and everything else the shader adds: 0.00 %. Finer pictures: mean cosine +0.5 % (x2), +0.4 % (x3); plant pixels' light +0.4, +0.3 %.
- **Reading:** two terms. The shading law (the material's relief and grain on a blade, which the count does not carry) takes 3 to 5 % off at every Sun. The second is which surface is seen: the picture shows more of what faces a high Sun and less of what faces a low one than the count says. Its cause is not placed. The picture's sampling is ruled out.
- **Not done:** relief and grain are not split from each other; the count at the exact Sun is from one patch (scatter 2.4 %); no repair.
- **Ledgered:** the rim gate judges three places; its pooled figure wants 36.

## 2026-12-27 (night) — the split: the own blades are drawn darker than the counted look

- **What:** the instrument splits the window's light into plant pixels and ground pixels, per level, two lines, 36 places, faced and unfaced, beside the ground's counted mean.
- **Verified (RTX 5060 Ti, 640 x 400, one run a line; green band):**

| | 55.7 deg | 71.1 deg |
|---|---|---|
| plant pixel, own blades | 2.494 +- 0.018 | 2.572 +- 0.015 |
| plant pixel, a broad blade unfaced (the counted look) | 2.623 | 2.705 |
| plant pixel, one for 4 faced | 2.661 +- 0.016 | 2.733 +- 0.007 |
| plant pixel, one for 16 faced | 2.673 +- 0.024 | 2.784 +- 0.013 |
| ground pixel | 0.456 | 0.463 |
| the ground's counted mean | 2.119 | 2.491 |
| window beside the mean: own blades | -4.8 % +- 1.1 | -2.8 % +- 0.6 |
| one for 4 | -2.3 % +- 1.3 | +1.5 % +- 0.4 |
| one for 16 | +2.6 % +- 1.9 | +5.0 % +- 0.7 |

- **Reading:** of a level's excess over own blades, plant pixels brighter carries +6.3 to +8.3 %, of which 5.2 % is there with the facing off: it is the counted look against the own blades' own shading. Ground showing takes 1.8 to 3.6 % off one for 4. Ground pixels do not differ.
- **Open:** why a pixel of own blades sends 4.9 % less than the counted look. Not placed. No repair.

## 2026-12-27 (evening, state for whoever picks this up) — the rim excess is being split, not repaired

- **Cleared today:** the placement rule against the count's chance law (one rule by code; ground hidden agrees over 36 places); the ground cutting faces; one clump alone (independent sampler = the count at no cover); the two-means question (one quantity); the facing share as the 6 % (it averages 1.01 to 1.03).
- **Open:** (1) the rim gate's excess for the broad levels; (2) the drawn mean cosine under the counted at every level, 1.6 % at 55.7 deg and 3 to 4 % at 71.1 deg, growing as the line flattens (cancels in the rim gate; to be placed before the conservation work leans on it); (3) the level gate's shortfall.
- **Invalid runs and why:** three places for a broad level (about 130 blades: chance); the first flatter-line run (sampler clipped, window inside the hand-over).
- **Held out:** the level counts (branch `not-for-merge/level-counts-wip`); unfaced blades (refused: it removes what tells blades apart).
- **Decided by the Claude on Robin's Mac, 14:30 her time:** split the window's light by what the pixel shows (share of plant pixels, plant light, ground light, the ground's counted mean), per level, both lines, 36 places, faced and unfaced, so the excess over own blades divides into (a) ground showing, (b) plant pixels brighter, (c) ground pixels brighter. Report only. If crossed faces hiding less ground carries it, the honest repair is a stand-in derived to carry the same hidden ground and mean light as what it replaces, not a table per level. Not to be built yet.
- **Then:** compiled-assembly sweep and staleness test; the cover product's own definition; the set gate; sizing the shadow count (report before building).
- **How to run the instrument:** `bash scripts/gates.sh the_drawn_blades_mean_cosine` (about 15 minutes; `BLADES_PITCH=-0.33 BLADES_BUDGET=130000` for the flatter line).

## 2026-12-27 (evening) — the broad-level disagreement was chance; draw and count agree on ground hidden

- **What:** the instrument run over 36 places with the spread between them, along two lines; three controls (no ground, one pass, one clump alone sampled by independent code); the facing share read from the picture.
- **Why:** three places gave 3 to 7 % between draw and count for the broad levels. The cosine pictures showed why that says little: about twenty clumps a place in the window.
- **Verified (RTX 5060 Ti, 640 x 400, one run a line):** ground hidden agrees within 1.3 % at every level on both lines (table in docs/46 row 118). The single-clump sampler agrees with the count at no cover within 1 %. Facing share 1.01 to 1.03.
- **A wrong run, kept out:** my first flatter-line run was invalid twice over: the sampler clipped a clump's fall (it now refuses to), and a 20,000 set put the window inside the hand-over (rim 8.2 m; the run now takes a larger set and prints the rim).
- **Open:** drawn mean cosine under the counted by 1.6 % (55.7 deg) and 3 to 4 % (71.1 deg) at every level alike. Not placed.
- **Paired by place, the window's light beside the same place as own blades:** one for 4 +2.9 % +- 1.3 and +4.5 % +- 0.7; one for 16 +7.9 % +- 1.8 and +8.1 % +- 1.0 (the two lines).

## 2026-12-27 (afternoon) — an instrument puts the draw and the count on one quantity

- **What:** `the_drawn_blades_mean_cosine_beside_the_counted_one`. Two native controls: every clump at one level, and plant pixels that report their cosine to the Sun (or the line of sight and Sun) in place of light.
- **Why:** the level counts did not close the rim excess and the cause given for it was not confirmed.
- **Verified (RTX 5060 Ti, three places pooled, about 9,000 plant pixels a level at 640 x 400, twelve counted patches):**

| level | drawn mean cosine | counted (cover 0.777) | drawn ground hidden | counted | thin faces drawn | counted |
|---|---|---|---|---|---|---|
| own blades | 0.618 | 0.623 | 0.774 | 0.768 | none | none |
| one for 4 | 0.640 | 0.619 | 0.756 | 0.738 | 4.8 % | 5.6 % |
| one for 16 | 0.590 | 0.629 | 0.707 | 0.757 | 6.3 % | 5.3 % |

- At 1280 x 800 the drawn cosines are 0.619, 0.641, 0.588 and the window's light moves by 0.1 to 0.3 %: faces under a pixel keep their light.
- The window's light by level (green band): own 1.972, one for 4 2.162 (+9.6 %), one for 16 1.902 (-3.6 %).
- **Not placed:** why draw and count differ for the broad meshes when they agree for own blades. Both build the mesh with the same call.
- Fast suite 825 passed; the rim gate's figures are unchanged by the instrument (+6.2 %, +1.7 %).

## 2026-12-27 (later) — the level counts were built and did not close the gap; not committed

- **What:** each kind's broad levels (one blade for 4, one for 16) were counted as stands of their own, by view and Sun as the table is, and a broad blade's share of the Sun's part became its own cosine over its own level's counted mean. The count was made to turn an open face's normal to the eye. Built, measured, kept as a patch outside the tree; the head is unchanged.
- **Measured (native, RTX 5060 Ti, one run):** rim gate, one blade for 4: +4.6 % (was +6.2 %), five of its bands 7 to 14 % off; one for 16: -3.0 % (was +1.8 %). Level gate 8.3 % (was 5.3 %; bound 4.72 %). Unfaced is still the closest (+0.7 %, +0.4 %).
- **Why it did not work:** the counted mean cosines of the three meshes agree with each other within the count's own scatter. Grass, full cover, Sun 7.3 deg up, Sun behind the eye, line 6 of 9: own 0.592, for 4 0.585, for 16 0.589; across the Sun, widest line: 0.213, 0.248, 0.219. So the count does not show a stand of broad blades turning more face to the Sun than a stand of narrow ones, which is the cause I gave on 2026-12-27. That cause is NOT confirmed. What the draw shows and the count does not is still unplaced.
- **Cost measured:** table 332,640 to 544,320 bytes; first table shown after 1,459 ms of counting over 709 frames (head: 1,214 ms, 589 frames); every line sure by frame 6,400 (head: 3,368).
- **Also:** the gate `a_frame_of_light_through_the_curve_is_the_shipped_frame` was made to fail on purpose (the shader's curve changed, the CPU's not): 80,076 pixels miss. Restored, it passes.
- **Next instrument, not built:** read the drawn blades' mean cosine from a frame of light and count the same mesh along the gate's exact line and Sun with no table between, so the draw and the count are compared on one quantity.

## 2026-12-27 (late) — the ground under drawn crowns has a limit; equal depth resolves one way

- **What:** the ground between drawn plants is a mean of what is left to it, and the ground itself where nothing is left. The single plant pass and the placed plant mesh compare `LessEqual`.
- **Why:** black ground under far crowns from 5 m in forest; one pixel (then two) differing between one pass and two.
- **Verified:** the forest still at 5 m shows ground under the far crowns. The new device gate holds 15,625 cases and catches the old rule. One pass and two give the same picture to the bit at three poses; the instanced and placed meshes differ on 0, 0 and 56 pixels. 825 tests pass.
- **Not changed:** the shipped two passes, so no timing was taken.

## 2026-12-27 (late, state for whoever picks this up) — the facing share is to be normalised by each level's own count

- **Decided** (the Claude on Robin's Mac, about 11:55, under Robin's delegation): count each level's own mesh for its mean cosine to the Sun and normalise each broad blade's facing share by that. Drawing the levels unfaced was refused.
- **Why:** a stand of 8 broad blades shows the eye more Sun-turned face than a stand of 32 narrow ones. Read as light against the mean from 2.8 to 5.2 m at three places: own blades -3 to +5%, levels +10 to +17%, levels unfaced +2 to +6%. The share averages 1 for a clump alone.
- **Conditions:** (1) counted by view and Sun as the table is, and the rim gate shown with the Sun behind the eye and ahead of it; (2) one code path for every level and kind, the own-blade level being the figure already counted; (3) table bytes and count time before and after, and what it adds to first paint on a slow device; (4) the three-way draw again at the same three places, the levels within the level law of the own blades; (5) the within-one-code gate made to fail once on purpose.
- **Known trap:** the count takes the nearest facet's vertex normal and does not turn it to the eye, which is right for closed meshes only; the crossed faces are open.
- **The level gate's shortfall** (plants 3.6 to 5.3% under their mean at a Sun 8.9 degrees up, 0.5% at twilight): to be run as light after the level counts, and where the Sun stands against the view in that gate is to be stated.
- **Order:** the one-pixel fix and the forest ground's limit with its gate; the level counts; the level and slope gates read as light; the set gate, the compiled-assembly sweep and its test, the cover product's guide; then the shadow count sized (as one table with the level counts if one count gives both), reported before building.

## 2026-12-27 (late) — a frame of light for the gates; the one-for-4 excess is in the picture

- **What:** `Terra::headless_light` draws the shipped shaders into a float target with the display's curve left off; `frame_light` reads it. The rim gate reads each frame both ways.
- **Why:** a gate that undoes an 8-bit curve near the display's limit might be biased.
- **Verified:** the frame of light through the curve is the shipped frame within 0.65 codes at every pixel of two poses. The two instruments agree within 0.1 points on every band.
- **Negative result:** the instrument was not the cause. One blade for 4 is +6.1 to +6.4% read either way.
- **Placed:** against the mean, the stand's own blades are -3 to +5% from 2.8 to 5.2 m, its levels +10 to +17%, its levels with the facing share off +2 to +6%. The facing share adds 6 to 11% in a stand, though it averages 1 for a clump alone.

## 2026-12-27 (night) — a broad blade's length is two crossed faces

- **What:** fewer, broader blades are meshed as a broad face and a thin face crossed, four triangles a length where a box took twelve.
- **Why:** bent blades cost four times the triangles; the rim at one pose had halved.
- **Verified:** shows 0.995 to 1.007 of its own blades' area from 0 to 85 degrees; the settled set at the set gate's pose is 188,912 plants and 25 m (68,468 and 15 m with boxes; 384,222 and 30 m before the bend); 824 tests pass.
- **Failing:** the level gate (5.32% against 4.72% on grass at 1.28 px), the rim gate for one blade for 4 (+6.2 to +6.4%), two pixels between one pass and two, the set gate, the conservation gate.
- **Surprise:** the boxes' ends grew with the square of the breadth and were hiding part of a shortfall at the far level. A facing share restated from the count measured no better and was removed.

## 2026-12-27 (evening) — the grass blades stand as measured

- **What:** each blade of the grass clump stands in four lengths at inclinations from a measured sward (Shibayama 2001, Fig. 2, read off the chart; values and reading error in `scripts/make_grass_tuft.py`). A kind with a measured stand stands for its leaf area over the cited leaf area index (2.1). `bend_deg`, `turn_deg` and `stand` are new in the assembly data. Fewer, broader blades keep whole blades.
- **Why:** counted from above the old stand hid 0.17 of its ground; the cited stand hides about 0.6.
- **Verified:** a full stand hides 0.640 from straight above; 824 tests pass; the browser host compiles; the level gate passes.
- **Failing:** the rim gate for one blade for 4 (+6.9 to +7.6%, bound 4.72%), not placed; one pixel between one pass and two (a blade at the ground's depth); the set gate; the conservation gate (as committed).
- **Cost:** a clump is four times the triangles; the settled set at one pose fell from 384,222 plants to 68,468 and the rim from 30 m to 15 m.
- **Surprise:** the one-mesh gate's reference could no longer be held by the device and was resized to the same bytes. The compiled assemblies are stale against their sources.

## 2026-12-27 (afternoon) — the conservation gate, committed failing

- **What:** `a_stand_sends_up_no_more_light_than_falls_on_its_ground`: over the counted lines of sight a stand sends up no more light per unit of level ground than the Sun puts on that ground. No device needed; runs with the gates.
- **Why:** the twilight fault. Each plant surface is lit as if unshadowed by its neighbours.
- **Verified:** fails at the Sun on the horizon for all three kinds at all four covers (sends 0.012–0.032, nothing falls); passes from 7.3° up. First written without the horizon height it passed everywhere, which is how the missing height was found.

## 2026-12-27 (midday) — the liquid's edge is a share of the footprint

- **What:** the plants' look no longer switches on the nearest sample's material name. The share of the footprint not under the body's liquid is read smoothly (`dry_share`), and the look is mixed by it.
- **Why:** from 400 km the head showed one-sample squares along coasts and lakes; from 63 km two hard rectangles. A hard switch on a nearest-read name is a fault whatever else changes.
- **Verified:** gate `the_liquids_edge_is_a_share_of_the_footprint` fails on the name switch (largest step 0.995 against 0.211 at 400 km; against 0.029 at 63 km) and passes after (0.063; 0.007). Fast suite 822 passed, `mod app` compiles for wasm32. Rim, level, set and settle gates pass on this tree.
- **Cost (native):** bare frame 7.7–8.6 ms to 9.1–10.0 ms at the set gate's pose; settled set about 485,000 to about 400,000 plants. Bisected: not the reads (switched off: same time); it is the plants' look computed over part-dry footprints the name called liquid. Pixel share not counted.
- **Open:** the set gate failed once in a full chain (set moving between two neighbouring cuts) and passed five times alone. Unexplained.

## 2026-12-27 (morning) — the rim gate judges light; the first candidate is prepared with the far ground as it was

- The rim gate undoes the display code and curve per pixel and compares light. Band bound: chance at the band's own plants and the level law, in quadrature. Pooled by drawn level over six places: one for 4 +1.2 to +1.6 %, one for 16 −0.02 %. It passes. Not judged: plants as their own blades (none in a band at 640 by 400).
- I had written that the other level gates judge display codes. They do not; the level and slope gates already undid the curve. Corrected in the ledger. Read the gate before describing it.
- Far ground: default as it was; counted behind `FAR_GROUND_COUNTED=1`.
- Live at twilight photographed: ground dark, the few blades lit as at midday (the missing shadow term, live, small).
- Decided, not built: a cover fraction is the share of ground hidden from straight above; leaf area from a cited measurement; sized with the shadow count.

## 2026-12-27 (later) — the season gate's conditions, the near eye measured, the cover at the footprint

- Season gate: control taken where no kind has a share as well, floors declared, the plant-free frame no longer under the pin (a blind spot the leak test found). A leak of 30° of Sun fails it.
- Near the eye the rim gate's failure is the display law acting on resolved pixels, not light: in scene light plants and mean agree to within what 25 plants leave to chance. Not restated; a decision.
- Orbit speckle: the cover is read as means by level at the footprint (`canopy::cover_levels`). The lilac stays: a grass stand at cover ÷ crown shows a tenth of the ground as grass from above. Robin's.
- `test.sh --fast` runs the wasm check.

## 2026-12-27 — the far ground built and looked at: two faults found by looking (row 118)

**Branch `plants-to-a-pixel`, draft PR #209. Not a merge candidate. Not deployed.** The
far-ground piece is five commits of its own (66924b8 the Sun heights, 0fa8475 the Sun's
height as a table dimension, b1ca0cd the season's two ends, f4215af the far ground, and the
fix after it for the browser build), plus the rim gate (9a3171a, failing, declared).

**Built.** (1) A look's direct light is held at seven Sun heights, derived (0, 7.3, 22.9,
46.0, 70.9, 89.8, 90 degrees: the fewest at which a read between two is within the count's
patch-to-patch bound of the look lit exactly, over all 756 lines with plants), and read at
each place's own up and Sun. A look takes 1.37 microseconds natively; nothing is lit again
as the Sun moves. (The 24 heights first measured, with a cluster at 75 to 90 degrees, were
my criterion's artefact: a bound held to the light of looks that are nearly dark.) (2) THE
SEASON WAS THE SAME FAULT AS THE SUN: the far texel is made with each latitude's season, the
table was counted for the eye's. One count now carries the plants at both ends of their
season; a stand part-way turned is the straight mix of the two (tested: within 8.5e-7), and
each place mixes by its own latitude's. The count knows no date. (3) The looks left the
uniform buffer (64 KiB in a browser) for a read-only storage buffer, 333 KB. (4) Beyond the
detail window the ground is the same sum as inside it.

**Measured.** Level, table and blade gates pass (level gate's largest 0.0314 of 0.0472).
Sixteen far-view gates old against new from one build (`FAR_GROUND_AS_IT_WAS=1`): the same
fifteen pass. The rim gate: across the rim the two sides agree to 2 % (with the far ground
as it was and no window standing, 9 to 26 %); it FAILS in the nearest 2.5 m, where drawn
blades are 4.5 to 8.4 % darker than their mean (open; the bound stays).

**What the stills showed (26 poses, old against new, served beside the branch build).**
Where a detail window stands, the old picture ALREADY showed the counted look inside it, so
most poses are the same to the level: the piece changes what lies outside the window (the
globe from orbit, the horizon from low down, and any view before its window lands). Bare
ground and the Moon did not move. Two faults, found by looking, neither fitted around:

1. **From orbit the land is speckled and its colours shift** (Brazil's savanna turns lilac
   with white specks). The plants' cover and the bare ground between them are read from
   the cover raster a sample at a time, with no regard for the ground a pixel covers; the
   texel's colour was read from a pyramid at the pixel's footprint. The far ground must
   read its cover at the footprint too. OPEN, mine to fix before this piece is judged.
2. **At twilight the land outshines its sky.** Over the inland grass with the Sun 0.6
   degrees up, the ground at the horizon is brighter than the sky above it (luminance 204
   against 159 of 255); the near ground was already so before this piece. The counted look
   lights every seen surface that faces the Sun; it holds no shadow of one plant on
   another, which at a grazing Sun is nearly all of a stand. The drawn plants hold none
   either, so the two agree and the level gate passes. MISSING PHYSICS, not a dial: for
   Mac-Claude's decision.

**Also open.** A slope's effect on a stand's light is still the eye's season's. The browser
build of b1ca0cd..9a3171a did not compile (a uniform array of a size the browser's
`bytemuck` does not hold); fixed in the commit after. The browser's time to light the table
is not measured.

## 2026-12-26 (late) — the far ground as the integral of the stand: design and order, before it is built (row 118)

**Not built. Branch `plants-to-a-pixel`, head b2fd499.** Decided by the Claude on Robin's Mac
under Robin's delegation. Written so the piece can be picked up from here.

**Since the entry below** (all committed, all on the branch): a plant's level is worked out
from the eye each frame (`flora::Buckets`; the height rule withdrawn); across the hand-over a
whole plant stands or not by its own draw (it was a noise of the screen's pixels: a printed
screen of dots from 10 m); the clock's floor is taken over every frame finished
(`clock::floor_with`); a broad blade takes its share of the counted light by its own facing
(`facing_share`); a table that replaces one shown arrives over eight frames
(`CANOPY_EASE_FRAMES`, declared). Gates added: a change of eye height alone is a fresh set;
no plant its solid over two pixels; broad blades told apart and summing to the counted light;
the table gate run with and without its ease.

**The fault this piece is for.** On Robin's Mac the grass now reads as grass near the eye, and
at the rim (18 m there; the cut is where the device's time puts it) it stops along a line,
with flat green of another brightness beyond. The two sides are two statements of the same
leaves. Beyond the window the ground is the cover's fractions times each material's own
reflectance, lit as a flat surface (`land_albedo`; it is NOT a measured colour). Inside, it is
the stand counted (`terra/canopy.rs`). The level gate prints both: over the Amazon from above
at a Sun 76.7 degrees up the counted stand is 19, 30 and 15 % under the flat sheet (R, G, B);
over grass at 13 degrees 20, 41 and 29 % under; over oak at 1 degree 56 to 73 % OVER (a
stand's sides catch a low Sun); along the grass at eye height twice it. No geometry makes
them agree: a sheet's light does not turn on the view, a stand's does.

**Decided.** Beyond the window the plants' share of the ground shows the stand's counted
look, the bare share its own material lit flat: the far ground is the integral of the stand.
Conditions: its own commits (it may be left out of a merge candidate); body- and kind-neutral;
far-view gates re-measured, old against new with the reason, none loosened; the level gate
holds across the rim and where plants stop being drawn; stills old against new at orbit's day
side, the terminator, 400 km, 10 km, 1 km, 100 m and eye height, over forest, grass and oak,
one bare place and one other body; the land must not outshine its sky at twilight; and it
deploys only with the counted table SHIPPED in the build (else the whole globe changes colour
seconds after load), Robin seeing the stills first.

**How the table serves the whole globe.** The count is Sun-free (sums by facing); today the
device's table is lit for ONE Sun height, the eye's, and the shader reads the eye's up and
Sun bearing for every pixel. So: the Sun's height becomes a dimension of the table, each
pixel reads at its own up and Sun bearing. Only the direct light of a look turns on the Sun
(one of the four values an entry holds: about 15 KB a height). The heights are DERIVED: the
farthest apart at which a read between two is within the count's patch-to-patch bound of the
look lit exactly. Measured on 168 of the 945 lines: 24 heights (0, 1.5, 3.1, 4.8, 9.0, 13.8,
21.3, 32.8, 40.0, 55.8, 63.0, 75.0, then a cluster to 90 degrees that is NOT yet explained and
must not be chased if it is the count's own bins). Below the horizon a place has no direct
light, so 0 to 90 degrees is the whole of it. The table leaves the uniform (64 KiB a binding
in a browser) for a read-only storage buffer or a texture, one path for both builds.

**Order.** 1. explain the cluster; derive the heights over the whole table. 2. the height
dimension and its gate (read between heights against lit exactly). 3. the far ground.
4. the rim gate: both sides of the rim in one frame, from under the eye outward. 5. far-view
gates re-measured. 6. the stills. 7. the twilight check. Alongside: why the ground material's
grain is not of unit mean over a window (carrying it on the counted look moved the mean 5.3 %
at eye height, against a bound of 4.72 %; reverted), and carry it once it is, its amplitude
falling as a pixel covers more ground. Then: a bound on patches for each line of the count;
the fall-back for a device with no pass timing; all thirteen plant gates on the head; the
owed documents; the chain.

## 2026-12-26 — the state of branch `plants-to-a-pixel` (draft PR #209, head de2912e): what is built, what each gate holds, what is open (row 118)

**Not merged; no full chain run on any head.** Written before a long session's context is
summarised, so that the branch can be picked up from here. Decisions are the Claude's on
Robin's Mac, under her delegation.

**What is built.**
- **Levels of a plant.** A kind with a part that is not round (a grass tuft) is drawn as its
  own blades, as one broader blade for four, as one for sixteen, then as a solid
  (`flora::level_for`, `Assembly::mesh_fewer_broader`). The level is chosen when the set is
  BUILT, from the build's eye. The coarser levels are lit as the stand is counted
  (`stand_look` in `shaders/globe.wgsl`), in one flat colour a blade.
- **The stands' table** (`terra/canopy.rs`, `write_canopy_uniform`): counted over frames,
  shown as soon as every line has one patch, each line replaced as it is counted until
  sure, with no ease (measured: no pixel steps more than 1 of 255). The next line is
  counted in the room of the last (`Counting::begin_again`). No level lit by the table is
  drawn before the table is there.
- **The plants are drawn twice** (`PlantPass`): depth alone, then colour at equal depth; one
  shader function (`plant_kept`) throws fragments away in both. Natively the plants' pass
  fell to a fifth (19,000 plants 2.8 ms, 76,560 5.0 ms, 300,000 9.5 ms at 1600 by 1000).
- **The step rule** (`clock::Recut`): a set is cut or opened one step at a time by timed
  readings of the plants' own pass; nothing kept between sets. A set is made again when
  the eye moved, the eye's height changed by a quarter octave (the height rule, kept for
  now), the cut asked for rose a quarter octave, or there is time for one step more.
- **Looks from a browser's console:** `flora_budget_terms()`, `flora_drawn_by_level()`,
  `canopy_count()`, `flora_cost_ms()`.

**What each gate holds** (all eleven pass at de2912e; `bash scripts/gates.sh <name>`):
- `a_stand_as_plants_and_as_its_mean_are_one_brightness`: seven stands, kind by kind,
  plants against the mean within 4.72 %.
- `the_plants_in_two_passes_are_the_picture_in_one`: two passes are the single pass to the
  bit but where two plant fragments lie at one depth (tallied).
- `no_plant_is_drawn_before_its_light_is_known`: no black pixel with the count held back.
- `the_stands_table_is_shown_after_one_patch_a_line`: shown early, refined without a step.
- `a_set_does_not_depend_on_the_way_to_it`: fresh against from 100 m, counts, levels and
  pictures. `a_set_cut_small_finds_its_way_back`: from 2,000 and from 1,000,000 plants.
  `a_settled_set_stays_settled`: judged by the rule's own readings; a cut under the
  settled set only where they are over the bound, and the set must come back.
  `a_small_set_does_not_shrink_itself`; the band, the meadow and the one-mesh gates.

**Open, in the order to be worked.**
(Item 1 is BUILT since this entry: `flora::Buckets`, the height rule withdrawn, the gate
`a_change_of_eye_height_alone_is_a_fresh_set_at_the_new_height`; see row 118. Its two wanted
gates, no chance-kept solid over two pixels and the level window from under the eye, are still owed.)
1. The second half of the middle level: the level chosen from the eye each frame by both
   sizes (the plant's and its narrowest part's), the ground's take-back following the level
   drawn; withdraw the height rule if that makes it redundant. Gates wanted: no plant
   drawn as a chance-kept solid while taller than about two pixels; the eye-height level
   window from under the eye.
2. The picture at eye height on Robin's Mac is a flat bright sheet with brown tears:
   (a) when the table arrives the whole ground jumps in brightness and loses its mottling:
   the mean must carry the cover's own variation; say which picture is right for a Sun 13
   degrees up; (b) a blade shaded by its own facing, summing to the counted light;
   (c) black specks and brown tears. A lead: 1,455 pixels at eye height hold two plant
   fragments at exactly one depth, so which face shows is draw order.
3. A bound on patches for each line of the count, derived from what a patch is, and a
   line that stops at it reported (the last two of 27 lines took over a minute on the Mac).
4. A device with no pass timing: fall back to the frames actually given (today the set
   stays its first size and the console says so).
5. Owed: the one-plant measurement for blades darker than the mean (back faces; which
   bearing each side passes for cover); how long a descent's last 300 m takes to settle;
   what the height rule costs on a descent; the meadow gate at 34 to 51 m; one-for-sixteen
   seen from straight above (0.885 of the area); CHANGELOG, docs/73 section 2b; Robin's
   list (a faint oak tint over open grassland, two table misses, the ratio's lower bound
   under 120 Hz); the PR's body; the full chain under the cap; recorded descents; stills
   against live; close #199.

**Open observations, not being chased.** On Robin's Mac the two passes did not make plants
cheaper (0.000303 ms a plant before and after, on a clock that steps by 65,536 ns): a GPU
that sorts hidden surfaces itself may pay for the throw-away, not the air. The device's
own 1.6 times slowdown in one settled run of three is unexplained, and the gate's
allowance for it has not yet been exercised.

## 2026-12-25 (night) — grass in the browser for the first time: it does not meet its mean, and the picture stops (row 118)

**What.** The cap now belongs to the repo (`scripts/capped.sh`, `scripts/gates.sh`,
`scripts/test.sh` through it, a device gate refuses to start bare; AGENTS.md section 5).
Then descents and stills with grass drawn. **Not merged.**

**Verified, by looking and by the page's own clock** (2b89af8, 5060 Ti, 1280×800):
- From 100 m over grass a brown patch lies under the eye; at eye height the drawn grass is
  dark and the mean beyond it bright. Grass and its mean are not one brightness; the gate
  that says so for trees was never run on grass.
- Standing at 1.7 m the picture stops for 1 to 6 s at a time with `render()` under 7 ms.
  Cause unknown. The device's cost of a plant is measured rightly (native whole frames agree).
- Recorded descents: Kamchatka clean in every band; one frame at a second site with 27 ms
  in the plants' step; one on the Moon with 46 ms in the mesh step at rest.
- The first site tried for grass (53.10, −9.45, the device gate's own) is sea to the
  browser's finer data: the nearest plant was 6 km away. A site is checked by its plants.

## 2026-12-25 (evening) — a plant set took 120 GB and the session with it; the budget now knows memory (row 118)

**What.** The plant budget is bounded by memory as well as by frame time
(`flora_memory_bound`, `clock::host_bytes_free`, `Scatter::holding`). An assembly reaches
as far as what it contains (`Assembly::reach_m`), so grass has a height and is drawn.

**Why.** At 17:11 the kernel killed a device gate at 120 GB resident, and the tmux scope
with it. The Claude on Robin's Mac read the kernel log and named the suspect; verified
here, one gate at a time under a 24 GB control-group cap. Three gates ran clean (Galway
1.88 million clumps, the meadow 8.7 million, the level and slope gates); the fourth,
the one-mesh reference, grew 1.3 GB a second at its 40 m pose. It copies every plant's
vertices into one buffer, a grass clump is 35 kB, and grass had just been given a height.

**Verified.** Under the cap: the new memory gate and the walk test pass; the one-mesh gate
passes restated (its own 100,000 plants, held plants whole both ways), peak 8.4 GB; fast
suite 796 passed. Two refusals on the way are recorded in row 118: bounded by the host
alone the reference still asked the device for 9.6 GB, and the kernel's free-memory
figure did not know about the cap until the control group's limit was read too.

**Not yet run on this head:** the full suite, the device gates as a chain, descents. They
run under a cap from now on.

## 2026-12-25 (by the clock; the entries below were dated a day ahead) — plants to a pixel, the stand's mean beyond, lit through its slope; 24 bytes a plant, handed over in slices (row 118)

**What.** Each plant is drawn once: an instance while it spans about a pixel, handed to the
ground across one octave by one shared weight, and beyond that its share of the stand's
counted mean (`terra::canopy`). On a slope instances and mean take one factor from the
ground's slope (the stand's counted response at the Sun height the slope sees). The far
field's plant share takes the same factor. The body hides a Sun below the horizon from
plants and mean. A plant is 24 bytes on the device (was 64) and a set is written across
frames and swapped in when whole.

**Why.** Robin's acceptance test: no hard plant rim, no straight boundary between detail
levels, the 33.3 ms bound holding. The rule and the slope decision are the Mac's Claude's
under her delegation; the hand-over write was 27-72 ms in one frame and was ours.

**Verified.** Device gates, each made to fail: level agreement at four sites (0.06-2.4 %,
bound two deviations = 4.7 %; the bound's restatement from one deviation is recorded in
row 118 with its reason); slope agreement, six cases 0.3-1.2 % against 2.36 %, the factor
the same on plants and mean (x0.935 to x1.042); pieces against whole; ground landing
mid-build; instances against one mesh, 0 pixels. Browser, 5060 Ti, 1280x800, three
recorded descents: no frame over 33.3 ms outside device calls; worst frame under 5 km
34 ms where it was 37-85 ms. Stills against live at 13 km, 1,262 m, 126 m and 40 km
slanted at noon (Sun 12.6 degrees), a 3.5 degree Sun and night.

**Three faults of mine found on the way, by looking.** (1) The ground between the plants
was a subtraction that came out pure blue under full cover: seen in the slope gate's
frames. (2) A texture sampled inside a branch: every native gate passed and the browser
drew black; my rig's error filter had lost its case-insensitive flag. (3) A forest lit
through the night side of the planet, by normals alone. And one false line in a commit
message (a gate said to fail with one guard off; it needed three off), corrected in the
next commit and in the test.

## 2026-12-26 (night) — the Moon's patch was still a window: a correction, and the fix (row 115)

**What.** No window begins over a far field made before the body's ground or cover came
to cover it (`far_field_lacks_body_data`).

**Why.** I reported the Moon's window of craters in a smooth sphere gone after PR #206,
and put the remaining straight edge down to the mesh. Both wrong. The rule waited only
while data was on its way; between the height field covering the body and the far
field made of it being begun, a window opened over the two-texel far field.

**Verified.** Measured before touching it: tiles all in by 1.7 s, last mesh fill drawn at
2.0 s, the same patch in stills at 4 s and 8 s; natively at frame 60 a window is drawn
over a 2x1 far field. The new gate passes (far field of the body's grid at frame 551,
no window before) and fails with the rule off at frame 17. Long frame: the tile-sync
step's own work never exceeded 1 ms over 670 working calls in the browser; one 67 ms
tile write was inside the browser's `writeBuffer`. The recorded frame has not recurred
and stays open.

## 2026-12-26 (later) — the season is the Sun's geometry, continuous in latitude (row 117)

**What.** `solar::senescence_fraction` is now the share of a latitude's own peak daily
insolation that is missing today. It was the day length as a fraction of its local
annual range, with summer and winter chosen by the latitude's sign.

**Why.** The opening view showed a hard arc across Africa, orange to the north and
green to the south: the old driver answered 1 just north of the equator and 0 just
south in December. Mac-Claude, for Robin: the driver must be continuous in latitude
and come from the Sun's geometry for the body and date, with no blend band.

**Verified.** Two gates fail under the old driver (season step 0.99998; colour step
0.277) and pass. The peak finder agrees with a dense search at ten tilts to 90°.
Values changed and recorded in the row (53.3° N midwinter 1.000 → 0.875). The orange
was `broadleaf_foliage` fully turned, a measured autumn spectrum, on cover classes
`shrub` and `tree_evergreen_broadleaf`: a stand-in in the cover mixture, named, not
retuned. **Open:** a mid-latitude deciduous canopy is part green in midwinter; how a
canopy responds to the driver is a plant property the engine does not hold.

## 2026-12-26 — no far field or window before the body's declared data; the long frame's two suspects refuted (row 115)

**What.** While a body's declared height field or cover is still on its way, its own
far field is not begun and no window is; the coarser far field is shown. The far field
that windows wait for has the whole slice. The log says what each far field cost by
part and what data it began with.

**Why.** Mac-Claude's items 1–3: force the long frame; make the Moon's windows wait as
Earth's do ("when a body declares measured ground, windows wait until the far field
built from it is whole"); find why slicing doubled the far field's cost.

**Verified.** Forced: seven tile-buffer growths in a descent under 0.05 ms each; a
tile's preparation at most 1 ms over about 430 tiles: both refuted, the frame stays
open (and one misreading of its record corrected in the row). Slicing: the same work
natively (2,489 against 2,394 ms); the waste was half-slices while the window waited
(588 → 288 frames) and a first build begun before the data landed and thrown away.
Browser here: Earth's far field of its data whole at 9.4–9.5 s (about 18 s before);
the Moon's at 11.5–11.8 s, its window edge at two seconds gone. Open: the mesh's own
tile-arrival edge on the Moon in the first seconds. **Next:** the season boundary
across Africa (Mac-Claude's item 4), then the canopy rework.

## 2026-12-25 (evening) — the first far field is built in slices behind a coarser one of itself (row 115)

**What.** The first far field no longer stops the page for 3 s (0.8 s on Robin's Mac
mini). The first frame builds it on a two-texel grid, the next frames on finer grids
while each fits a slice (64x32 within half a second here), and the body's own grid is
built in slices and shown when whole. No detail window begins before that; the
unsliced way to build a window with no far field is removed.

**Why.** Mac-Claude's recorder showed the freeze on every page load. Her rule for what
is shown meanwhile: "it must not show anything untrue". What was bound was one black
texel, so the answer is the far field itself, coarse, by the same surface rule.

**Verified.** Gate `the_first_far_field_built_in_slices_is_the_one_built_whole`, bit
for bit, and it fails when a window may begin early. Browser here, Earth: longest
frame gap in the first 15 s 3.1–3.3 s before, 0.36–0.44 s after; own grid whole after
8.5–8.8 s (about 3.2 s before). Stills in the gallery (`publish20-…`). **Open:** sliced
sampling takes 6.3 s where the whole build takes 3.1 s; not read. The Moon's first
seconds are unchanged (two-texel far field until its height field covers the body).
**The long frame was placed.** One descent on this branch had a 105 ms frame at
3.2 Mm and the recorder named the step: 81 ms in `RingsSync::sync` with no tile written,
75 of them outside timed device calls. The step makes the device's whole tile buffer
anew at twice the size when the store outgrows it, untimed until now; it is timed and
noted in parts now. Not confirmed which part: the next record will say.
**Next:** canopy rework, then the next body branch (docs/73 §8.9).

## 2026-12-25 (later) — what the drawn window builds is passed on inside the slice (row 115)

**What.** Pieces the drawn window builds are held and given to the window being made
ready inside its next slices, a strip of rows at a time at a measured cost per texel
(`pyramid::rows_that_fit`); the window opens when none is owed.

**Why.** The repeatable 31 ms of window work on a 24 ms slice at 6,940 m was one piece
given in one go after the slice was spent. Mac-Claude: "It is the same rule the rest of
the build already follows… so it is the architecture, not a patch."

**Verified.** Gate `a_piece_given_in_strips_inside_the_slice_is_the_piece_given_at_once`
(fails with the row count rounded up). Browser here, three descents a body, worst frame
with device-call time off: Earth 28/27/28 ms (31/34/32 before), Moon 29/30/28. Last
window whole: Earth 17.6–17.7 s (16.3–17.2 before), Moon 6.0–6.8 s. Also measured: the
FIRST far field is one step of about 3 s here (0.8 s on the Mac) on the old live build
too; recorded open in row 115 as its own item. **Owed next:** slice that first build
(show what is drawn until it is whole), then the canopy rework, then the next body
branch (docs/73 §8.9).

## 2026-12-25 — merged and deployed (b6ae56d); the 6,940 m overrun read: ours (row 115)

**What.** PR #202 merged and deployed with the long frame recorded unexplained. The
repeatable overrun at 6,940 m was then read once, as asked: one built piece (2,940
texels) passed on to a window being made ready on another grid costs 6 ms after the
frame's slice is spent (`pass_built_to_filling` → `Filling::reread`, unbudgeted).

**Why.** Mac-Claude: "Read it once after deploy… If it is our step running long, fix
it by its own cost estimate, with a gate… One hour at most."

**Verified.** Final commit before merge: 49 of 49 device gates, suite 786, CI 4 of 4;
three descents a body here, worst frame with device-call time off Earth 31/34/32 ms,
Moon 29/29/29 ms. Live checked by picture (build b6ae56d, standing on lunar_regolith).
The overrun: two of three descents, the same record (12 + 12 + 6 + 1 ms on a 24 ms
slice). **Owed:** the fix (hold the pieces owed and pass them on inside the slice at a
measured cost a re-read texel; the window opens when none is owed; a native gate that
a pass cannot run past the slice), then the canopy rework, then the next body branch.

## 2026-12-24 (night) — a 130 ms frame not explained; the window work now records itself (row 115)

**What.** The merge was stopped on one frame: 130 ms of window work at 4.2 km on the
final build, 2 ms of it in device calls. A permanent recorder went in: every step of a
frame's window work is noted with its size, the clock and the device time
(`clock::look`), and a frame past twice its slice writes the record out; the descent
page prints it with the JS heap and the engine's memory round each frame.

**Why.** Mac-Claude, under Robin's delegation: "Trace first; no merge with an
unexplained 130 ms frame of window work", and make the trace "a permanent, cheap part
of the rig… Then every occurrence from now on explains itself", bounded at three hours.

**Verified.** 43 traced fresh Earth descents: one recurrence (70 ms at 137 km; 61 ms
between naming 20 pieces to ask ahead and the build's first clock look; 1 ms device; no
window being made ready). Buffer creation for an ask: at most 1 ms (throwaway build
that made new buffers every time). Not found. Suite 786 passed.

**Merged anyway, by decision.** Mac-Claude changed the "no merge": not this round's
code, one frame in about 40 first descents beside device-call stalls in every descent
here, live not known free of it, the recorder ships, reversible; none in six descents
on the Mac. Classification (ours or the browser's) stays UNKNOWN. **For whoever picks
this up:** read any `appearance: OVER` line a descent prints (`web/rig/descent.html`
lists them) and report it; fit no guard. Then, in order: read the repeatable overrun at
6,940 m once (one hour at most; fix by its own cost estimate with a gate if ours); the
canopy rework (each plant drawn once, aggregate lit like its crowns, no hard edge;
PR #199's rules); the next body branch (docs/73 §8.9, with the window's zoom-15 floor).

## 2026-12-24 (late) — measured ground comes through bit for bit; the shared texels are taken over in the slice; the far field arrives in a second (rows 115, 116)

**What.** Four things asked on the second stills. (1) A gate that the slope sum changes
only what is generated (`the_slope_sum_changes_only_what_is_generated`). (2) The first
descent's 38–39 ms frame attributed (a same-level window copied the texels it shares
with the one before in one piece at its opening) and removed: `Filling::adopt_rows`
takes them over a row at a time inside the slice, `readopt` takes again what the drawn
window builds meanwhile, and an opening is priced by its own blocks. (3) The far field's
arrival is one second on the picture's clock (`renderer::SETTINGS.far_field_arrives_s`,
chosen, not derived; `Terra::advance` for a host that steps frames) in place of thirty
frames. (4) The window's zoom-15 floor goes to the next body branch.

**Why.** Mac-Claude, under Robin's delegation: "a measured level must come through
untouched however steep it is"; "slice the shared-texel copy a row at a time inside the
slice, before merge. Make the opening rule price an opening by what it is about to do";
"a duration in seconds on the wall clock... The value is a presentation choice, not
physics". And one consequence she named: this workstation's frame-stepped stills cannot
judge when detail arrives on this branch, because the port depends on read-back and this
display delays it; arrival is timed on the Mac.

**Verified.** Measured level bit for bit at 14,400 points over Tycho's peak and 14,400
at Chile; fails at one part in 10¹². The soft Moon rim at 22 s was a window just opened:
finished native pictures at that pose are crisp with regolith or basalt, slope sum on or
off, and the Mac's page at that second is crisp. Row-at-a-time adoption equals the
one-piece copy natively and fails without `readopt`. Far field: 30 steps at 1/30 s a
frame, 144 at 1/144, one second both; one-frame swap fails. Browser here, three descents
a body: Moon worst 28/28/28 ms with device-call time off (live 34–35); Earth 39/31/31
(live 30–36), every band's p99 under 33.3 on both by that method. Earth's 39 ms frame is
over live's worst and is not the old one: window work 14 ms past its slice at 3.15 Mm;
a traced twin had it in the drawn window's sampling. Two such frames in ten fresh
descents; open in row 115. Open too: late asks, Earth's one slow run in three on the
Mac, the instrument's share of the Moon's measured slope, the regolith's two stand-ins.

## 2026-12-24 — the Moon's ground is regolith held to its slope law; the slice holds; the far field arrives (rows 115, 116)

**What.** The descent stills showed the Moon's generated relief with pure-black faces.
Attributed (row 116): the ladder's roughness was right and too many of its slopes were
past repose, on a crust declared basalt. Three changes, one rule for every body:
`lunar_regolith` sourced from the Lunar Sourcebook and declared the Moon's ground
(`surface.ground_material`); the sum of generated and measured slope held to the
material's slope law (`surface_detail::SlopeSum`, CPU and device from one table); a gate
that holds the model's ground to published lunar slopes. Six steps that ran past the
frame's slice in the browser are inside it. A far field built over frames arrives over
thirty. The feed gate runs at both ends of the slice. The feed's probes and timers are out.

**Why.** Mac-Claude, under Robin's delegation: "yes to all three, together, as one rule
for every body"; the window build past its slice "is ours and comes first"; a far field
that takes seconds is acceptable "only if the picture cross-fades as it arrives".

**Verified.** Moon at Tycho: generated RMS slope at 59 m 0.288 → 0.037; unlit facets
5.8 % → 1.1 %. Far-side highland: median slope 9.12° at 15 m (Henriksen et al. 2017:
9.1°, s.d. 7.0°), steepest 32.95° at 25 m (Kreslavsky & Head 2016: none over about 35°);
with the slope sum off the gate fails (202 facets over 35°). Earth's standing ground:
0 cm at the five sites; within 6 km up to 14.1 m (Ireland), 20.2 m (Chile), 9.4 m
(Kamchatka). Browser here, three descents a body: p99 26.8–27.4 ms; worst with
device-call time off 38/32/31 ms (Earth), 39/30/29 ms (Moon); live 30–36 and 34–35.
Far field's arrival: 30 steps, largest 3.7 % of the change; fails when swapped in one
frame. Open and recorded: the first descent's one frame over; the window whole later
than live on this workstation (Earth 16.5 s against 10); the instrument's share of the
measured slope; the window's finest texel is Earth's zoom 15.

## 2026-12-25 — the picture has the ground physics stands on; the work is the device's (row 115)

**What.** Below a body's finest measurement the picture had no relief while the ground
things stand on did (row 113 C). A window texel now asks the one surface rule for the
generated relief its own size carries and for the slope variance of the rungs beneath it;
the far field's texels and the direct integral by the same rule.

**Why it took a branch.** On the CPU that made a window sample five times dearer and
Earth's last window three times later: our algorithm, so not shipped that way. The point's
rings, the footprint's stack, the relief ladder and the body's height field are asked of
the device a piece at a time; the CPU decides, the device evaluates, physics reads neither.
A feed asks ahead by measured cost and latency, keeps answers by ground, and waits for an
answer or asks the store by which is sooner.

**Also in it.** Earth's figures taken out of code meant for any body (metres a degree, the
tile store's sizes and slope, the plant lattice, the texture tile, the season key); no
measured ground means no generated relief; two gates restated from "no variance" to
equality with the variance law, zero still asserted where nothing is generated.

**Verified.**
- Device against the CPU's ladder at every sample of three windows on each body: relief
  within 1.7e-4 m. Measured, not yet derived from `f32` rounding.
- On Robin's Mac mini both bodies' last windows are whole sooner than live (the Moon
  0.6–0.7 s against 0.9; Earth 2.4–2.7 s against 2.7–2.9), `render()` worst 29–31 ms.
- On the 5060 Ti every altitude band's `render()` p99 is under 33.3 ms natively and in the
  browser with the time inside device calls set aside; the 70–680 ms frames here are inside
  device calls on this display and the Mac shows none (docs/74 §11).
- Earth's standing ground is byte-identical at the five scene sites across the sweep.
- Things I got wrong on the way, each found by a measurement: every held tile sent in one
  frame (a 2 s frame); a gate assertion written as a sum that passed with its rule switched
  off; a reach compared in two kinds of metres; a look-ahead that was a count and ran short
  whenever the build changed from fine pieces to coarse ones.

**Open:** docs/46 row 115 lists them.

## 2026-12-23 — a body measured more finely in part: Tycho at 59 m (row 114)

The Moon's bands (row 113) are in the 64 px/deg LOLA grid, and measured data is not to be
altered in the engine. So the answer is better data where it exists: SLDEM2015 at 512 px/deg,
one tile, the 10° × 10° about Tycho, as three finer levels of the same pyramid.

- The pyramid's levels are signed now (0 = the body-wide grid, negative = finer) and a level
  says which tiles it holds. The reader asks only there. No body or place is named.
- The baker reduces a part of a grid exactly as it would the whole grid there (tested), and
  merges the new levels into an existing manifest only if datum and encoding agree.
- The source has lone samples hundreds of metres off every neighbour. One declared repair, in
  the tool only: a sample steeper than 50° (the top of the friction angles measured for lunar
  soil, Apollo 16) to all eight neighbours, all one way, becomes their median. 89 samples of
  26.4 million; every one is listed with its measured value beside the tiles. The north–south
  stripes are measurement and stay.
- Looked at: sharper at 30 km, no smear. The black patches below 10 km move with the sun
  (1.66 % dark sun east, 0 % overhead, 0.16 % west): unlit slopes, not data.
- Not the integral across the join: SLDEM averaged to 64 px/deg differs from LOLA's grid by
  20.8 m (standard deviation). Declared.

Lesson: I had the blobs down as "maybe stripes". One switch (the sun's side) settled it in
two renders; I should have run it before describing them at all.

## 2026-12-23 — what moved at Sydney, and the Moon's bands (row 113; measurements only)

**What.** Three questions measured; no engine change.

- **Sydney, 14 m under the new fade.** Old rule against new with the generated relief off:
  still 14.33 m, so the relief takes no part. The finer ring's weight moved 0.956 → 0.981;
  the two rings there say 237 m and −320 m. The provider's tiles hold bad pixels at that
  spot (−741 to 2,170 m in a tile whose ground is under 150 m). Ireland and Chile: weights
  moved 0.03–0.06, rings 35 m and 173 m apart, both plausible ground.
- **The Moon's bands.** North–south with the sun east or west, gone with the sun on the
  meridian, and present in the raw LOLA samples under plain bilinear shading. They are the
  altimeter's track pattern in LDEM_64, magnified below 30 km.
- **Below 474 m on the Moon.** The ground things stand on gets generated relief by the same
  law as Earth. The picture's window gets none, on any body. The law uses 9.81 m/s² for
  every body.

**How.** Temporary switches and probes in the working tree, reverted; four runs of
`the_ground_at_the_declared_scene_sites_written_out`; rig stills at three sun positions;
a hillshade of the level-0 tiles.

## 2026-12-23 — the cover made the window late; a material's colour once a row (row 112)

**What.** Along a row of a window each material's colour in season is worked out once and
every mixture is summed from those (`materials::aggregate_albedo_of`). The cover is read
finest level first and the reading stops at a level with the whole say.

**Why.** Row 111 held the frame time and made the picture late. The window build is cut
to a time slice, so a texel that costs more does not show in a frame-time table: the last
window of the Earth descent took 7.3 µs a texel against 4.1 and was whole 18.6 s after it
opened against 10.9 s. I found it by putting the 25 s still of the new frame-stepped clip
beside the live one before deploying: it was softer. Row 111 was not deployed.

**Verified.**
- One switch a run, µs a texel of the last window: no cover served 4.21; cover 7.27;
  finest first 5.98; texel sizes once 5.92; plain loops 5.80; material colours remembered
  3.75. I spent three runs on the lookup, which is 0.3 µs natively, before timing it. The
  cost was the colour: a turned colour is a spectral integral, and each row worked it out
  again for each of ten channel mixtures.
- `a_level_with_the_whole_say_is_the_only_one_read`: red on the old order (3 readings),
  green now. `a_mixture_from_remembered_material_colours_is_the_same_colour`: equal to the
  bit.
- Three descents a body: Earth p99 26.2–30.1 ms, worst frame 35 ms; Moon p99 at most
  29.6 ms, worst 34 ms. Last Earth window 3.74, 3.74, 3.75 µs a texel, whole 9.7–10.0 s
  after it opened.

**Not done.** Seconds-to-whole has no gate. A row is still the unit of memory.

## 2026-12-23 — the ground coloured by its measured cover (row 111)

**What.** Where a body's cover pyramid answers, the land's colour is the measured
fractions over the footprint asked, each channel coloured as the mixture the body's
definition gives its name, laid over the class map's colour by share and by say. The
cover is asked for and answered through `data_wanted` / `add_data`. A coarsest level a
third the size of the last that halves (`--then-by 3`, 23 tiles) is held for the whole
body, so the far field and the window read one pyramid. Earth's fourteen channel mixtures
are in `assets/bodies/earth.json`. The tiles are hosted under `bodies/earth/cover/`
(333 MB; bodies/ 1,444 MB of 2 GB).

**Why.** One class per 19.5 km was the colour of the land at every altitude. Without the
whole level the window would have been coloured by one map and the far field by another.

**Verified.**
- Gate `the_ground_takes_its_colour_from_its_measured_cover`: the scene's colour equals
  the colour worked out from the tile's bytes, far and near; fails with the footprint
  dropped and with the cover not laid. My first version of it compared a desert and an ice
  sheet, which the class map already coloured the same; its own guard said so.
- Browser, three descents a body: Earth p99 27.0–30.7 ms in every band, worst frame 42 ms
  once; Moon p99 at most 29.2 ms, worst 37 ms.
- Stills with and without the cover at six altitudes, looked at. The first set "with"
  had none: the preview server answered the cover manifest with the site's HTML page and
  a 200. The dev-server plugin now serves `cover/` too.

**Not done.** The material at a point and plant placement are still the class map's.
Six mixtures are declared stand-ins (docs/46 row 111). One season, one site looked at.

## 2026-12-23 — a body's cover as a pyramid of fractions: the data and its reader (row 110)

**What.** `terra::cover` (the pyramid: reduction, tile layout, manifest, store, interpolated
fractions over a footprint), `heights::tiles_needed` (the tile-need rule, now shared by
heights and cover), and `tools/body-cover` (bakes the pyramid; one adapter, the Copernicus
100 m cover-fraction layers of 2019). Levels 4–6 baked: 2,041 tiles, 342 MB.

**Why.** Earth's colour comes from one class per 19.5 km texel. The picture below about
100 km altitude needs what is measured at 100 m, as fractions (docs/73 §8 rule 1). Ordered
ahead of the rest of the GPU port by the Claude on Robin's Mac under her delegation.

**Verified.**
- Four unit tests in `terra::cover`; the fade test fails with the fade switched off.
- Baked tiles read at six places agree with the ground there (docs/46 row 110).
- The manifest the tool writes is parsed back by the engine's reader before it is saved.
- Suite 756 passed, 68 skipped; `mod app` compiles.

**Not done.** No frame reads it. Shrub, crops and moss/lichen have no catalogued material.
The estimate given earlier was 232 MB; the bake is 342 MB (tree type as six channels).

## 2026-12-23 — the fade has no step (row 109)

**What.** A ring's trust near unmeasured ground was `smoothstep((Σ dᵢ⁻⁸)^(−1/8))` over the
distances under one tile. It is now `smoothstep((1 + Σ (dᵢ⁻⁸ − 1))^(−1/8))`. Changed in
`answer_at_zoom`, `DeviceRings::answer` and `shaders/rings.wgsl` together.

**Why.** A corner counted as 1 in the old sum just inside one tile and as nothing at it, so
the weight stepped across a quarter circle wherever another edge was also unmeasured (row
108 found it). Decided by the Claude on Robin's Mac under her delegation: a surface that
steps where nothing physical steps is a fault in the rule.

**Verified.**
- `the_fade_has_no_step_where_a_corner_is_one_tile_away`: red on the old rule, green on
  the new.
- Device gate: every texel now held to the rounding bounds (trust 7.5e-8, height 4.7 mm).
- Scene sites, before and after (12 km about each, 50 m apart): 0 at every site itself;
  within 700 m Ireland 67 cm, Chile 18 cm, Sydney 0.8 cm, Mumbai and Kamchatka 0; within
  6 km up to 14.4 m (Sydney, 4.2 km west). Median change 0–0.5 cm. No scene adjusted.

## 2026-12-23 — the rings' answer on the device, held to the CPU (row 108)

**What.** The first step of docs/74, as an evaluation: what the streamed rings say over a
texel's footprint is computed for a whole grid of points in one compute dispatch
(`shaders/rings.wgsl`, `terra::rings_gpu`), from the tile store laid out flat
(`TileStore::device_rings`) and the grid's place in each ring worked out in `f64`
(`device_axes`). Nothing a frame draws reads it yet.

**Why.** Robin approved GPU evaluation of window texels (docs/74). A native probe put the
rings at 50–75 % of a window texel, so they went first. Row 107 had already removed the
soft ground under the eye; what the device now buys is the whole window's time and the
ground out of view.

**Verified.**
- Suite: `the_rings_laid_out_for_a_device_say_what_the_store_says` — the layout's answer in
  `f64` is `stack_over`'s across fades, seams, a missing tile and a void pixel at five
  footprints. Made to fail by turning a tap offset.
- Device gate `the_rings_answer_on_the_device_is_the_cpus_texel_for_texel` (RTX 5060 Ti,
  real tiles, Kamchatka at 60 km, 7 km, 600 m, every level): ground-or-none differs at 0
  texels; trust by at most 1.2e-7 (bound 1.0e-5); height by at most 4.7 mm (bound 0.384 m).
  Made to fail the same way (36 m against the bound).
- Time, native: every level of a window 1.7–1.9 ms on the device and 1.0–2.2 ms of placing
  on the CPU, against 1.9–2.1 s on the CPU. Browser not measured.
- Found by the comparison: the fade steps where a corner's distance reaches one tile (the
  CPU rule; open, a question for Robin); `%` on a negative integer is not portable (the
  shader's floor division no longer uses it).

## 2026-12-23 — the ground in view is built first (row 107)

**What.** The detail window keeps the finest complete level block by block (16 texels a
block) and samples the ground in view before the rest; the shader reads that map between
blocks. A window's levels 3 and coarser go to the device when it opens; a finer level of a
block goes when the block may first be looked at there.

**Why.** Row 106 left Earth soft in motion: the window showed level 2–3 from 30 km to 1 km.
One number said what the whole window showed, so the ground in view waited for ground out of
view. With that fixed the level was 1–2, and the window state showed the second cause: 74–91 %
of a descent's frames were spent sending unbuilt fine levels to the device, and a level could
not be read before its turn.

**Verified.** Browser, three descents a body: level under the eye on Earth 0–1 at every band;
p99 by band 25.4–28.6 ms (Earth), 26.2–31.6 ms (Moon); every band inside 33.3 ms in all six
runs; worst frame 39 ms (Earth, once) and 43 ms (Moon, once); 0 page errors. 29 of 29 GPU
gates. New unit test `the_ground_in_view_is_built_first_and_shown_where_it_is_complete`,
written after the code and shown to fail with the view order switched off. Looked at: the
Earth stills at 20–25 s show relief across the frame where the build before showed blur, no
straight boundary. Open: faint short horizontal marks on the ground below about 100 m on
Earth, cause not found; the Moon's bands unchanged.

## 2026-12-23 — plants as instances; a stream answered when it pauses (row 106)

**What.** A whole plant is an instance of its kind's mesh (one matrix a plant to the device,
76,800 bytes where there were 27.3 MB). A tile landing marks the ground mesh owed and it is
rebuilt when the stream pauses. A stage code in `frame_phases` says which part of a plant
build a slice was in.

**Why.** Row 105 left Earth's 10–30 km band slower than before it. Measured before changing
anything: all 71 plant slices over 20 ms in a descent were the hand-over of the placed mesh
to the device.

**Verified.** Gate `plants_drawn_as_instances_are_the_plants_drawn_as_one_mesh`: 0 px differ
at three altitudes (red first: 27,332,172 bytes against 76,800). `Settling` unit test red
against answer-every-change, then green. Suite 749 passed, 66 skipped; mod app compiles;
29 GPU gates. Three browser descents a body: every band inside 33.3 ms, Earth's worst frame
32 ms, the Moon's 41. Moon bands switch test: lit from the window's slope alone, unchanged —
not the mesh normals. **Not fixed:** the ground soft in motion; the Moon's bands.

## 2026-12-22 — one ladder, one patch rule, and what a sample costs (row 105)

**What.** The tile rings are a ladder fixed to the world, at most four times apart. The patch
is sized by the view on every body, three tiles by three, by one tested function. A
footprint's taps are read from the tile directly. The mesh takes half its budget while the
window has work. A datum array the ladder overflowed is sized for every ring and level. One
gate's reference integral was corrected and its roughness bound restated for a ring's fade.
docs/74 proposes evaluating window texels on the GPU.

**Why.** The zoom-descent-9 sheet: Earth's window sharp inside a blurred far field. Sizing
Earth's patch by the view drew rays; the guess was under-filtering across rings sixteen
apart, and three switches in the browser showed it. Five tiles by five was built first and
measured worse than three by three on every count, so it was replaced.

**Verified.** Suite 748 passed, 65 skipped; mod app compiles; 28 GPU gates. Three browser
descents a body: Moon every band inside 33.3 ms (highest p99 28.6); Earth over in 10–30 km
(44.5 / 46.5 / 43.7), 3–10 km once (44.0) and 1–3 km once (38.6), each the plant rebuild.
Fetched per Earth descent 140 fine tiles (main 234), 63 held (main 53). **Not fixed:** the
ground is soft while the camera moves (window level 2–3 from 30 km to 1 km); the Moon's
bands; Earth's 10–30 km band is further over than on main.

## 2026-12-22 — a frame draws the window it was told of (row 104, second PR)

**What.** The shader's word of the detail window (place, size, level count, level shown) is
written after the window's work each frame, not with the mesh before it.

**Why.** The first frame-stepped Moon clip had eleven black frames in 2,220, one per window
bound. Row 104's first PR had moved the window's work after the mesh and left the uniform
behind, so a newly bound window's textures were drawn at the old window's place for a frame.
It was merged (PR #188) and not deployed. The real-time clips held three to five of these a
run and I had not seen them; a clip with every frame in it showed all of them at once.

**Verified.** `a_frame_draws_the_window_it_was_told_of` (GPU gate, a Moon descent a frame at
a time), red before and green after. Suite 745 passed, 65 skipped; 28/28 picture gates. The
re-recorded frame-stepped clips of both bodies have no black frame. One real-time run a body:
every band within the bounds. The rig now prints the page's errors and warnings (none).

## 2026-12-22 — a window is built in motion, and the clips are frame-stepped (row 104)

**What.** A detail window is now built coarse to fine over its whole extent and keeps its work
when the camera moves (`terra::pyramid::Build`), sliced from the frame's measured headroom.
The far field is read smoothly where magnified; a material name is not read from a magnified
window level; streamed rings answer over a footprint (`TileStore::stack_over`, four taps a
side, declared); a ring ladder being left keeps answering until the new one has landed. The
descent rig gained `STEPPED=`, a clip with one picture per engine frame, and its verdict now
says every time that this machine's display cannot show frame gaps.

**Why.** Robin saw radial blocks with no detail on the way down, and then pauses about once a
second in the clips. The blocks were ours (seven causes, row 104). The pauses are not the
engine's and not the recorder's: a bare WebGPU canvas with no engine stops for 250–760 ms once
a second on this machine's headless display, and the clips were filmed on it in real time.

**Verified.** Tests red first for the pyramid, the footprint and the ladder. Full suite 745
passed, 64 skipped, `mod app` compiles; 27/27 picture gates. Three browser descents a body:
the Moon within 33.3 ms in every band; Earth over in two or three bands a run, the frames
over being the plant rebuild in one piece. Contact sheets for both bodies; the rectangle at
4 km is gone. On a Mac mini's real display the live Moon page showed no gap over 100 ms in
10 s with the camera still; a descent has not been timed there. Two guesses were refuted on
the way: the bars were not thin pieces, and point-sampled rings were not the blocks.

## 2026-12-22 — smooth between samples at every level (row 103)

**What.** Five faults behind the stepped cells, the streaks and the starburst in the row-102
contact sheets, on both bodies: generated relief asked its noise in `f32` and moved in steps
(`world::value_noise_wide`); the mesh asked the height field at a point and under-sampled it
along its spokes (`segment::cell_sides`, asked over the cell); the reconstruction for light
was not linear (now a cubic B-spline); mesh normals read the straight ground and the centre
vertex faced straight out (`SurfaceSample::lit`); a window's unbuilt fine levels were
four-texel blocks (level 1 read between its parents). The deploy no longer offers anything
under `bodies/` for deletion.

**Why.** Coarse data should look soft and round, never stepped or streaked; that is the
reconstruction, ours, not the data's limit (docs/73 §8 rule 2).

**Verified.** Seven new tests, each red on the old code where it could be run so. Full suite
740 passed, 63 skipped, `mod app` compiles; 26/26 picture gates. Browser descents and contact
sheets for both bodies. A control frame from an unmodified worktree showed fault (b) on main.
Three guesses were refuted by the picture before the causes were measured, and are recorded
in the row. Not fixed, and said so there: Earth is still lit from the straight reading
(the smooth rule draws rays in the browser when rings are held), and a window fill that takes
too many frames is restarted forever.

## 2026-12-22 — the Moon descends through the same loader (row 102)

**What.** `worlds/moon` and a `surface` entry in `moon.json` (`heights_url`, `dry`). A body
with no rasters, no tile set, no cover map and no liquid loads in the host and the engine.
Eight faults found by looking at its frames and fixed, each with a test run red first where a
unit test could state it: the camera's horizon under the datum; the need reaching past the
fade; a slope-continuous reconstruction of a level for light; the far field's polar slope; a window
opened over tiles already held; the window sized by the view where there is no tile set; an
unbuilt texel showing the far field's shape and the window before it; a window made ready
over several frames (`pyramid::Filling`).
`Encoding::var` reads a table (an answer: 371 → 299 ns).

**Why.** Mac-Claude under Robin's delegation: the Moon's sheet is a first-class result and
passes the same test. Robin: the same smooth zoom for the Moon, Mars, Saturn and Earth.

**Verified.** Suite 731 passed, 61 skipped; `mod app` compiles. Gate
`the_moon_descends_through_the_same_loader`: 18 tiles from 5,000 km and nothing else; Tycho's
rim 4,660 m over its floor; nothing liquid; the ground basalt; the window's slope under the
eye at 3 km 0.58 with no tile arriving; nothing left asked of the host. Browser, Moon descent:
p99 ≤ 21.5 ms and no frame over 34 ms in any band (the rig's rule passes). Earth, three runs:
p99 inside or under main's spread but for 3–10 km in one run (37.0 against 31.9–33.9); worst
frames above 30 km 24–28 ms (main 29–45); one frame over 50 ms in each run lower down (53, 51,
59; main one of 50), ours and not attributed (row 102, open 1). Suite 734 passed, 63 skipped;
26 GPU gates of 26. Both sheets looked at: the Moon's has no straight edge between levels,
four-texel cells on Tycho's east wall in one still, and is soft below 10 km; Earth's relief
now meets the far field without a straight side, its cover is still blocks and its plants'
rim still hard. **Two things I got wrong on the way and what showed it:** my gate looked exactly
straight down, a singular pose near the ground, and I spent an hour on a black frame that was
the gate's; and the rule I shipped the same night ("letting go of a tile redraws nothing")
was false within 64 texels of the released tile, which the Moon showed as the eye under the
ground at 30 m. A third: the native frames I judged the Moon by were taken after each build had
finished; the browser's descent replaces the window before it does, and its first sheet was
grey from 2,500 km down. A fourth: I made the smooth reconstruction the GROUND, and it put the yarr
gun's site under the sea at the 1.85 km level; the picture gates caught it. It now serves light
only and the ground is what it was. A fifth and sixth, both caught by looking at Earth's sheet
before shipping: bars along the tile patch, which I attributed to the lighting offset and then
to the far field's slopes, wrongly both times; switching one thing off at a time found the old
window building strips while the next was made ready.

## 2026-12-22 — the scene reads the body's height field, through one data route (row 101)

**What.** `terra::heights::Store`; `Terra::surface_over`; the far field's level built by
`Pyramid::from_samples`; `data_wanted` / `add_data` in place of `tiles_wanted` / `add_tile` on
the host's side, with every URL named by the engine from the body's definition (`heights_url`,
`tiles_url` in `earth.json`). The dev and preview servers serve a locally held pyramid when
`BODY_HEIGHTS_ROOT` names its folder.

**Why.** Mac-Claude under Robin's delegation: the general pair rather than a wider allow-list
(the scene-API ratchet failed on four new routes in the first version), and the same change the
Moon needs.

**Verified.** Gate `a_bodys_height_field_is_the_ground_beneath_the_rings`: 18 tiles from
20,000 km and nothing else; far-field RMS slope beneath a texel 0 → 0.058; 112 more tiles from
200 km, 130 held; the Irish gun site +7.7 m (the raster said +100.2 m), 2.5 km down its bearing
−24.1 m and under the sea. Descent, three runs with tiles served, quiet machine: median frame
4–6 ms in every band (3–10 km: 9–11). The first version ran at 19–21 ms between 30 km and
1,000 km with worst frames of 50–60 ms: it marked the whole body changed whenever a far tile
was let go. Against main's three-run spread, p99: 10–30 km 37.7 / 37.9 / 43.0 (main 34.5–44.0);
3–10 km 35.8 / 41.4 / 32.6 (main 31.9–33.9, so above it in two runs of three); 1–3 km 34.0 /
35.7 / 34.9 (main 29.3–36.0); the rest inside. Worst frames rose in two bands: 1,000–10,000 km
44–49 ms (main 29–37) and 5–30 m 42–50 (main 33–36). Not attributed yet.
**The contact sheet is nearly the one before**, and docs/73 §8.3 says why.

## 2026-12-22 — a body's height field is a pyramid, built for Earth and the Moon by one tool (row 101)

**What.** `terra::heights`: a global grid of heights above a datum sphere, reduced level by level;
each texel carries its mean height and the slope variance of the ground below its own step.
`tools/body-heights` reads a grid (one raw 16-bit file, or a mosaic of uncompressed 16-bit strip
TIFFs), reduces it with the engine's own code and writes 256-texel tiles of three bytes a texel
with a manifest. `pyramid::combine_slopes` is now the one statement of the reduction rule; the
appearance pyramid calls it too. `scripts/deploy.sh` leaves `bodies/*/height/` on the server alone.

**Why.** Mac-Claude's decision under Robin's delegation, after her words that the same zoom should
serve every body (docs/73 §8): far-field relief comes from a body's own height field, the tool
and the loader take any body's, and the Moon is the second user of the contract.

**Verified.** Four unit tests (docs/46 row 101); the pole test fails on the first rule I wrote
(adjacent columns: slope 0.0133 against a bound of 0.0012 in row 0) and passes on the second.
Run on both bodies: sizes in docs/73 §8.3. The Moon's first run reported a largest slope
variance of 5,606,255 at level 1, which is what exposed the pole rule; after the change 11.7.
Level 4 read back from the written tiles: Earth RMS slope median 0.015, p99 0.31, max 2.8 (seven
texels above 2.0, all in the ocean); Moon median 0.10, p99 0.32, max 1.3. The carried mean slope
matters: computing a parent's variance from the forward difference of reduced heights was 13%
off the integral in the sixteen-texel test. Nothing reads the tiles yet.

## 2026-12-22 — the far field is lit by its own level, not by the mesh (row 100 (f))

**What.** `fs_ground`: the mesh's normal counts only as far as the answer is the detail window's,
and only where a mesh cell is finer than the WINDOW's texel. Past the window the level's mean
slope lights the ground. One shader change; no engine code.

**Why.** docs/73 §8 rule 3. The far field's texel is coarser than any mesh cell, so the mesh
always won, and the mesh is a fan centred under the eye: rays along its spokes that turned with
the camera.

**Verified.** `the_far_field_does_not_move_when_the_mesh_does` (30 km): 2.545/255 → 0.267/255 on
re-centring the mesh, against 0.267 with the mesh kept; fails on the old shader. Contact sheet:
no rays in the stills at 20–30 s.

**Tried and dropped.** Bounding the mesh's relief by the longer side of each cell: no change I
could measure in the stills, so it is not in the tree.

**Not done.** Slope variance below a level's own texel (the engine's relief statistics per
material), for the far field and the window alike. Relief still ends at the straight sides of
the streamed tiles' coverage.

## 2026-12-22 — every body, by the one rule (docs/73 §8)

**Robin, verbatim (about 1 AM, relayed):** "i'd like you to give some attention, too, to how these
could become generalizable. a principle of this enginr is the same patterns are uded and stay
consistent. the earth is a detailed assembly containing other assemblies. the same smooth zoom in
should apply to the moon, mars, saturn, and earth equally. the ocean on earth is H2O, but on an
outer planet it might be methane, and "shoe" is a meaningless concept."

**Decided (the Claude on Robin's Mac, under her delegation).** The night's rules restated without
Earth in them: a surface is a field of material fractions; every level is reconstructed between
its samples and a boundary is where fractions cross; each level agrees with the integral of the
one below, in colour and lighting, and levels cross-fade; what stands on a surface is instanced
assemblies near and their aggregate far. The withdrawn coast rule is not reapplied: a liquid's
edge is where the ground's height crosses the liquid's level, from finer data. Relief statistics
move ahead of instancing, and far-field lighting must come from the height field, never the
mesh's cells. Both data sources approved for the Vault once each licence is read and recorded.

**What.** docs/73 §8: her words, the four rules, an audit of where the engine knows Earth, the
bodies that exist, and what a body supplies. No code.

**Found.** The host streams Earth's elevation tiles for whatever body is loaded, and cannot load
a body without rasters. The Moon exists as layers only.

## 2026-12-22 — a window that starts from the far field and ends in a fade; the shore tried and withdrawn (row 100)

**Decisions (the Claude on Robin's Mac, under her delegation):** the shore where the interpolated
land fraction crosses one half; a detail window fades into the far field over a margin and starts
from the far field's own answer. Order: coast, window edges, deploy with a contact sheet, then the
data options, then instancing, relief statistics, the canopy term.

**What.** `GlobeLook` fills a new window's unbuilt texels with what the far field shows there;
`ground_look` fades patch into globe toward the window's edge over one globe texel.

**The shore: tried, measured, withdrawn.** `land_at` as the interpolated fraction cut the stair
corners (47 around Kamchatka: none land before, the 13 with ground above the sea after) and then
failed one suite test and three picture gates, all for one reason: it moves real places across the
shore. 53.10 N 9.45 W (the Burren coast, land) has fraction 0.43 and became sea; the Yarr scene's
Chile splash (51.01 S 75.06 W) has 0.63 and became land. Not adjusted to pass: the rule is out of
the tree and the question goes back with those two numbers. The coast needs finer data.

**Verified.** `an_unbuilt_patch_shows_the_far_field`. Descent rig: the frame that opens the first
window no longer misses, so the 10,000–30,000 km band passes for the first time.

**Not done, said plainly.** The contact sheet still shows straight-sided patches of dark relief in
the far field around 15–25 s (row 100 (e)): the colour step at the window's edge is addressed, the
relief's lighting is not, and which edge those sides are — tile coverage or the window's slope
data — is not yet measured. The far field's radial streaks are (f). The coast is as it was.

## 2026-12-22 — land cover is samples, not squares (row 100)

**What.** Robin's test of the descent — pause every five seconds — showed land drawn as hard
squares. Decision under her delegation: a hard edge every 19.5 km is as much an invention as a
gradient; reconstruct between samples. I interpolate the COVER FRACTIONS between the four samples
around a point; colour follows because a kind's colour is the area-weighted mean of its parts.

**Why it took three changes.** The rule was changed and tested (worst colour step 0.79 → 0.016)
and the picture did not move. Looking at the contact sheet found the other two: the far-field
texture was magnified nearest-texel, and a newly opened window drew unbuilt texels as block copies
of its coarsest level. ★ A test of the rule is not a test of the picture; the contact sheet is.

**Verified.** The three tests named in row 100; contact sheets before and after. Descent rig:
bands as before the change (30–10,000 km pass; the five plant-build bands 2–10 ms over).

**Not done, said plainly.** The coast is blurred but still stair-shaped: the land/water boundary
comes from the 19.5 km sea mask read nearest, which is the model's, so it is a decision. Straight
edges where a detail window meets the far field, the relief's different palette and the plant
disc's rim are the next items.

## 2026-12-22 — the plants arrive across frames; and what Robin saw in the clip (row 99)

**Decisions, made by the Claude on Robin's Mac under her delegation** (*"I'm empowering you to make
these decisions on my behalf"*; she reads them here and can overrule): deploy `747ecb3` (done,
gallery 109 → 109); spread the plant build and the first window's fill over frames, final picture
identical; measure the per-build upload check before touching it; plants as GPU instances not now.

**Robin's context, recorded** (docs/73 §7, docs/72 §3): Integrity is a multi-year proof of concept;
30 Hz is the target on this workstation's 5060, not a ceiling; a native build is expected later;
so every missed frame is attributed — our design, or the browser's overhead — and the design is
not bent for the second.

**What.** The plant build is three resumable stages now (`flora::Scatter`, `FloraFilling`). It
stalled badly in the browser first: the upload stage, writing a megabyte a frame, produced slices
of 774–982 ms in Chrome. One whole buffer per frame does not. The upload check costs 8 ms of 93
and was left alone.

**Verified.** `plants_built_across_frames_are_the_plants_built_in_one`: ten poses, 104–124 frames
a build, identical frames; fails with a plant skipped on resume. The whole build's frames equal
the original code's at six poses. Descent rig: builds finish in 4.4 frames (max 8); worst frame
below 30 km 174 → 46 ms; no render over 50 ms anywhere below the first window. Five bands still
over 33.3 ms by 2–10 ms: the 25 ms vertex-buffer write. Natively the build is 57–66 ms against 93
in the browser: two thirds ours, one third the browser's.

**Robin, having watched the clip:** *"when we get very close things look better, but if you pause
every five seconds on the way in you'll see very odd radial blocks with no detail and colors that
do not blend at all, making for a very unrealistic feel"*. That is the priority from here: land
cover reconstructed between its samples instead of drawn as squares; detail levels that agree and
fade; a plant disc without a rim. Acceptance is hers: a still every five seconds, as one contact
sheet beside the clip. The first window's spreading waits behind it.

## 2026-12-22 — flora and the first window: what exactness buys, and where it stops (row 99)

**What.** Robin (relayed): *"Yes, try them"* — the two flora fixes I had proposed, on condition
that what is drawn, where and when comes out the same. Timed before touching: scatter 27 ms,
instancing 19 ms, reaching the device 60 ms, parsing 1 ms. So one of my two proposals fixed
nothing (parsing), and the other was already in the code (a 0.25 m ground tolerance). What was
exact and worth doing: reuse the device buffers and drop a checksum nothing read (107 → 92 ms a
build). For the first patch window (delegated: same rule), the coarsest level now asks the season
and the kind colours once per row: 372 → 89 ms.

**Why it stops here.** Every flora build that remains is a real change of input — the ground
moved, or the eye's height did and other plants won the budget. A skip-if-identical was written,
measured (0 of 10 reusable) and removed. Getting under 33.3 ms now means changing when plants
arrive, which was the line drawn.

**Verified.** Plant frames hash identically, old code against new, six poses.
`a_windows_first_colours_are_the_point_sample`: 0 disagreements in 7,200 points along rows and
jumbled; 3,235 with the memo's reset removed. Descent rig: 1,000–10,000 km passes (p99 24.1,
worst 34 ms); bands below 30 km fail on ~92 ms flora builds; the top band on one 89 ms frame.
★ Trap: I proposed two fixes from reading the code and neither survived a timer. Time first.

## 2026-12-22 — deployed e3056f7; the descent filmed before and after (row 99)

**What.** Robin: deploy, clean up the branches, and new clips for the gallery. main `e3056f7`
(PRs #171–#175) is live; 22 merged branches deleted; two clips published:
`zoom-descent-1-before-ed0417f.mp4` and `zoom-descent-2-after-e3056f7.mp4`, the same 66 s descent
over Kamchatka on the previous release and on this one.

**How the clips were made, and why not the usual way.** `rigvideo.sh` films the screen, and this
headless display shows about one new frame a second ("DELIVERED ~1.1 fps") whatever the engine
does. The rig now takes `CLIP=<file.webm>` and records the canvas in the page (captureStream →
MediaRecorder) in real time, so a freeze is a held picture of its true length.

**Verified.** Gallery 107 → 107 across the deploy, 107 → 109 with the clips; both served (200).
Live descent rig on `e3056f7` matches the local numbers: 100–1,000 km and 30–100 km pass 33.3 ms
(p99 25.1, 26.3); nine bands fail on the flora build and the first patch window.
`analyze_motion.py` on the clips (descent only, recorder running): identical frame-pairs 42.9% →
17.8%, new content 17.1 → 24.6 fps. The recorder costs the page time of its own, so the rig's
table, taken without it, is the measurement; the clips are for looking.
★ Looked at before publishing: a striped blue-green wedge near the centre at ~200 km is shaded
relief where tiles have landed, present on the old release too (later, because it was frozen).

## 2026-12-22 — the mesh is built across frames; what was left was never the mesh (row 99)

**What.** The segment mesh is now sampled a slice a frame in the browser (16 ms, sized from
Robin's 33.3 ms and the 4–9 ms the rest of a frame costs), the old mesh staying on screen until
the new one is whole. With that in, the rig still showed ~110 ms frames below 30 km — and a stage
timer said none of them was the mesh. They are `build_flora`, 100–135 ms, five a second while
tiles land and once a second below 3 km.

**Why it matters.** Three entries below attribute those frames to the mesh. Part of what the
profile filed under `surface_at` was the flora scatter asking the same rule. The mesh work was
real (15.0 → 6.1 s, then sliced); the conclusion "what remains is the mesh" was not measured, it
was inferred from a function both stages call.

**Verified.** `a_segment_filled_in_slices_is_the_segment_filled_at_once`;
`a_mesh_built_across_frames_is_the_mesh_built_in_one` (11 frames at 2 ms, old mesh drawn
meanwhile, identical at the end, and after a change mid-fill). Descent rig: 100–1,000 km and
30–100 km pass 33.3 ms (p99 25.5, 27.8); nine bands fail, on flora below 30 km and on the first
patch window (372 ms at 11,400 km) above 1,000 km. Flora is not touched: docs/73 step 3, Robin's.
★ Trap: time the STAGES of a frame before attributing a frame to a function several stages call.

## 2026-12-22 — the bound is 30 Hz, and a vertex asks the rings once (row 99)

**What.** Robin set the frame bound: *"30 Hz is enough"* — 33.3 ms, replacing the provisional
16.7 in the descent rig. Then the cheaper per-vertex query, chosen before any scheduling change
because it cuts the work whichever way the rest is scheduled: the surface rule walked the tile
rings three times at one point and now walks them once (`TileStore::stack_at`), and a tile
remembers which of its eight neighbours are held instead of asking the store per sample.

**Verified.** Mesh digests identical at five altitudes. `a_tile_knows_which_neighbours_are_held`
fails with the refresh on landing removed. Descent rig: mesh share 7.8 → 6.1 s; rebuild frames
130 → 115 ms below 3 km, 300 → 215–260 ms between 30 and 3 km. **Eleven bands still over
33.3 ms.** The profile has no single waste left in a rebuild, so the remainder is scheduling.
★ Trap: the rig's control read `window.__g` before the control page's module had run; it now
waits for the first frames instead of for two seconds.

## 2026-12-21 — the gaps no script was in belonged to the rig (row 99)

**What.** Two entries below record 300–450 ms frames "with no script running", unattributed. Listed
on the descent's clock they fall once a second, exactly, from the first second to the last. A bare
WebGPU canvas that only clears — no engine on the page — shows the same thing under the same
launcher (8 gaps over 100 ms in 8 s, worst 310 ms); an empty page shows none. It is how this
headless display presents a WebGPU canvas, not anything the engine does.

**Why it matters.** The rig's gap bound was failing every band on an artefact, and would have kept
failing after the engine was fixed. `terra_zoom_descent.mjs` now measures the control first and, when
it is not quiet, says the gap bound is unmeasurable and bounds `render()` alone.

**Verified.** Control and descent in one run: control worst 310 ms; "held at the bottom" passes
(render p99 0.6 ms) where it failed on gaps of 430–450 ms; eleven bands still fail on `render()`
itself (the mesh rebuild, 125–310 ms). Not explained: the first live run of the day showed no such
gaps at the bottom.
★ Trap, again (CLAUDE.md 4b): the independent control is one page and ten lines, and I measured the
engine four times before writing it.

## 2026-12-21 — the mesh costs half what it did, and is the same mesh (row 99, second cost)

**What.** The segment mesh rebuild was 15 s of a 72 s descent. Three things in it were waste, not
work: each vertex asked for the ground's slopes twice (a probe, then the surface rule itself); every
tile lookup ran SipHash on a twelve-byte id; and the list of rings was a fresh `Vec` per query. The
rule now returns the slopes it computed, the tile map has a three-multiply hasher, and the ring
list is on the stack.

**Why.** These change how the mesh is computed and nothing about what it is, so they come before
the change that does alter behaviour (building a mesh across several frames).

**Verified.** `the_mesh_as_a_number_at_five_altitudes`, old code against new: the 18,433 vertices
hash identically at 2,000 km, 60 km, 20 km, 7 km and 300 m. Descent rig, local release bundle: mesh
share 15.0 → 7.8 s; 10–30 km median frame 98.8 → 8.7 ms; worst rebuild frame 580 → 300 ms.
**Every band is still over the provisional bounds.** A rebuild is still paid in one frame, and
below 3 km the largest gaps (250–460 ms) have no script running in them — unattributed, on the
live build too.
★ Trap: the digest gate first timed "a rebuild" that never happened (the nudged pose was still
current); the timing was removed rather than reported.

## 2026-12-21 — the zoom from space, measured; a window opens without a freeze (row 99)

**What.** Robin's new focus: *"the ability to zoom in on Planet Earth from space smoothly at a
reasonable framerate with resolution/complexity improving as we get closer, working within the
confines of graphic power available."* No rig measured a zoom, so one was written
(`web/rig/terra_zoom_descent.mjs`: 20,000 km → 5 m in 66 s, paced to 60 Hz, every frame recorded).
The live site holds 3–5 ms a frame at rest and freezes for 0.8–1.2 s eight times on the way down,
with 3 fps between 30 and 10 km. Profiled with the wasm's names kept, two costs: the patch window
encoded (`powf` per channel) and uploaded whole in the frame it opened, 9.8 s of the 72; and the
segment mesh rebuilt in one frame, 13.5 s. This entry closes the first. The sRGB encoder is now a
table of thresholds taken from the reference itself; a window's textures are filled a slice a frame
and bound when whole. Fixing it exposed a defect as old as the sliced build: a slice that stopped
mid-row left a coarse texel built from a stale gradient.

**Why.** Smoothness is a property of the sequence (rule 4b), and the only number anyone had was a
settled one. Both costs are CPU on the main thread, so neither the 5060 Ti nor a 5090 is the limit.

**Verified.** Encoder equal to the reference on all 1,065,353,217 floats in [0, 1].
`a_slice_that_stops_mid_row_leaves_no_stale_ancestor` fails without the dirty-region fix and passes
with it; the Earth slices gate, which disagreed in three runs of six, agrees in six of six. Same
rig, local release bundle: worst frame above 1,000 km 1,228 → 121 ms, 100–1,000 km 807 → 255 ms;
upload 9.8 s frozen → 4.1 s sliced. **Every band is still over the bounds**, which are provisional
(16.7 ms p99, no gap over 50 ms — Robin's to set): the mesh rebuild remains. Not attributed: ~10 s
of 300–450 ms frames with no script running after arriving at 5 m, on the live build too.
★ Traps: `wasm-pack` strips function names even with `--profiling` (needs `wasm-opt = ["-Os","-g"]`
in the crate's wasm-pack profiling metadata); a dev server left on the port makes `vite preview`
serve nothing new (`--strictPort`); the unit test first written for the stale gradient passed
without the fix, because every stop fell on an odd column.

## 2026-11-23 — the patch builds each texel once (row 98)

**What.** The release of 2026-11-17 (`311e4f0`, rows 96–97) took 50 s to finish the appearance patch
over 7 km of Kamchatka in the browser where the release before took 6.5 s. Robin chose a fix on a
branch over a rollback. The cause was counted, not guessed: a trace of texels queued per source on
the slices gate showed the 1,572,864-texel window integrated **9,725,120 texels (6.18×)** — the
coarser rings queued across ground the finer ring would answer (it is subtracted only once HELD, and
tiles arrive coarsest first), and every terrace-smoothing band building its ground again, a coarse
ring's band being the width of the window. The build now waits for the tile stream to settle
(`TileStore::settled`: every tile asked for answered, measured or void, and no smoothing queued) and
then integrates each texel once. So that the wait has an end, the host answers a tile the provider
does not have with one void pixel.

**Why.** A texel is an integral of the surface; integrating a surface that is still changing is work
that is thrown away. And the lesson in the gate: every frame stayed inside its 3 ms slice the whole
time, so a bound on the frame's share was green through a sixfold regression in total work. docs/73
step 3 adds work per texel, so the multiplier had to go before it.

**Verified.** The gate's new bound (total ≤ 1.10× the window) was red at 6.18 before the change and
is 1.01 after: 1,582,348 texels over 1,116 frames, sliced == unbounded at 1,056 reads × 8 levels.
Suite 711 passed / 0 failed / 51 skipped + `mod app` for wasm32; the 19 picture gates (all but the
haystack, which fails on main at `pile.rs` for rows 86/87's reasons) pass serially. Browser, release
wasm, local build of the branch against the live site, same rig, same minute: **1,582,348 texels /
2,052 frames / complete 13.9 s after opening** against **7,766,418 / 9,981 / 54.2 s**; a second pair
14.4 s against 55.4 s. The sunlit 7 km frames (the sun commanded over the longitude — the first pair
was taken at night and showed nothing) differ in 12 of 506,000 pixels by more than 8/255.
**Not back to 6.5 s:** the window is integrated whole now (row 97), a texel costs 4.5 µs in the
browser against 3.2 before the rings, and the build waits for the last tile to be smoothed. The
per-texel price is not yet priced by stage. **Declared:** a fetch that neither succeeds nor fails
holds the patch at the globe's point sample (no host timeout). The north–south colour seam ~2 km
west of the eye is in both frames, still unattributed.

## 2026-11-08 — the two shapes: a cliff ring to the raster, and the source's metre terraces (rows 96, 97)

**What.** Robin: *"Two shapes: please go ahead."* The patch at the data's step (row 95) had made two
shapes visible; both are taken apart with the engine's own readbacks and closed. **The hourglass at
7 km** was the tile patch's fade to the 19.5 km raster: the raster's texel says 552 m where the tiles
say 232 m, so the outer tiles were a skirt of slope 0.34 around ground of 0.04, and the fade's
`smoothstep(min(distances))` creased it along each corner tile's diagonal (the drawn slope jumped
0.49 there against 0.014 elsewhere). The tiles are now a stack of rings — 3×3 patches every four zooms
down to zoom 4 — each fading to the ring beneath; the fade's distance is a smooth minimum. After: the
finest ring fades into 231.5 m, the ramp term is 0.0019, the jump 0.010 against 0.0045 (docs/46 row 97).
**The ridges at 500 m** were the elevation source's whole-metre terraces: the engine's own heights ran
flat at exactly 240.00 m for eight texels and 241.00 m for thirty. The quantum is now measured from each
tile and the surface is the smoothest within ±½ quantum of the data — the mean over the box that spans
one quantum of rise, clamped to the band, reaching into the neighbours, re-smoothed a band per frame as
they land. After: no tread–riser–tread step remains along 640 texels where the data show three, and the
surface is within 0.500 m of the measurement everywhere (row 96). Both frames before and after are staged
for the gallery under `two-shapes`. **Still in the 7 km frame, before and after, and not attributed:** a
straight north–south colour seam about 2 km west of the eye, the ground west of it a shade darker — present
in the "before" frame too, so not these rows' doing; a class or texel boundary of the land cover is the
first thing to check.

**Three things the picture gates then found, once the rings existed.** The row 89 spike gate went red at
the Alps — slope 8.6 at 1 km with every tile held — and the readback said why: the measured term was
the same at both ends of the edge and the GENERATED term flipped by 4.65 m over half a metre. The relief
law was fed the blend's one "feature size", which the rings slide geometrically across a fade, and its
resolved-or-not threshold slid with it (row 89's trap in a new coat: a ladder that moves with the blend).
It now takes the stack of datums and erases each rung by `Π(1 − wᵢ)` over the rings that resolve it
(8.6 → 1.13, a real 45° face). The same gate then named terra's start at 50 km — 20.5 m over 3.7 m with
half the tiles: a one-pixel step at every INNER seam of a ring, because each tile's bilinear clamped at
its own edge; invisible at 5 m pixels, 20 m tall at the coarsest ring's 9 km. The ring is now sampled
across tile edges (5.59 → 0.037). And the Clew Bay texel gate found a texel naming grass over an integral
of water: the appearance patch integrated only the finest ring's tiles and forgot a texel only when its
OWN tile changed. Every ring is integrated now, a coarser tile's rect less what the finer ring covers in
full, and a change to any tile forgets the appearance over it and the finer tiles above it — not the coarser
beneath, whose texels under it are its own to build; forgetting those too rebuilt the whole window at every
landing (41 M texels for 5.5 M) and turned the slices gate red before this was written. Two more from that
gate: a band smoothed again now rebuilds the appearance under exactly that band, and only when its surface
moved (a coarse ring over hills comes back identical); and the patch build sampled a rect's NORTH row whole
with no look at the clock — 1,537 samples for a window-wide ring's rect, 3 ms past the deadline — so it is
now chunked against the deadline like every texel and resumes across slices. After: 9.7 M texels over 6,107
frames, worst frame 3.93 ms on a 3 ms slice (bound 4.96), from 41.3 M over 24,331 frames and 5.32 ms.

**Also.** Robin: *"a Screenshot button … a number for the shot, the client's view, and the coordinates,
heading, attitude, etc so we can confidently reproduce what the user is seeing."* The Send Shot button is
now 📷 Screenshot: numbered, saved with a record — the engine's `view_state_json()` plus build, page and
viewport — on the dev server, or downloaded as two files on the public site; `restore_view_json` and
`web/rig/reproduce_shot.mjs` stand the engine in front of it again; `scripts/shot-receiver.py` is the
receiver for the live host, not wired (docs/29).

**Verified.** 17 tile unit tests; the two new picture gates `the_patch_has_no_skirt_and_no_crease` and
`the_terraces_are_smoothed_within_the_quantum`; the suite; `mod app` for wasm32; the 19 picture gates run
serially (see the PR for the run). **One gate fails, and not from this branch:**
`a_haystack_forms_on_earth_and_is_recorded` stops at `pile.rs`'s floor-impulse bound (|J| 0.00488 N·s,
Δv 31.6 m/s on a blade) — bit-identically on this branch and on `main` 9327e11 in a transient worktree,
with no pile input touched here. It is row 86/87's open heap, and it was not in the 16-gate list the
earlier runs called complete; it is now, and it is red until the pile has a rotational sink. Traps met again: a region edit between two markers swallowed six functions (restored
from `git show`); a timing test (`texture::generation_is_fast_enough…`) fails under a parallel load and
passes alone.

## 2026-11-07 — the gallery keeps what it has

**What.** Robin: *"we should not be removing items from the gallery with deployments."* `publish-shots.sh`
is now additive: a publish adds what the sources hold, refreshes a shot that already exists under the
same name, and never removes a shot because the sources no longer mention it. The only removal left is
the size bound (`SHOTS_KEEP`, default 160), applied to the whole gallery newest-first, and it names every
shot it drops. A deliberate removal is an `rm` in the live directory followed by a re-run for the manifest.

**Why.** The 2026-10-24 entry below closed the EMPTY-sources door. The other door was still open: with
anything at all under `/tmp/rigshot`, the script "started clean" and the gallery became whatever the
last rig had happened to leave in `/tmp` — a directory that does not survive a reboot. The live
directory is the only copy of most of what it shows, so every deploy was re-deciding the gallery's
contents from the wrong place. Today's republish had to stage the live haystack files as a source to
avoid losing them while adding the descent ladder (28), the shore ladder (9), the camera-move frames (4)
and the row-95 evidence frames (9); 52 files before, 102 after, every haystack file still present.

**Verified.** Against a scratch gallery: a shot only the gallery holds survives a publish; a same-named
shot is refreshed; `SHOTS_KEEP=3` drops the two oldest and names them; empty sources leave everything
untouched. The live run printed its before/after counts and the manifest serves 102 rows.

## 2026-11-07 — the patch arrives in slices, at the data's step (docs/46 row 95)

**What.** Step 2 deployed (`340b471`), the appearance pyramids were priced on the live site, and the
price showed a defect: over nine rebuilds of one window the patch's probe budget walked its grid from
4 to 1 while the build took 302 → 471 ms. The cost was per texel, not per probe, so the budget was
coarsening the wrong thing, could never grow back, and settled where a texel is one gradient cell with
zero variance — the roughness channel empty wherever the budget governed (docs/46 row 95). Robin:
*"Make it so."* The budget is gone. The patch's finest texel is now at the tiles' own pixel, one
surface query each with its gradient the difference to its neighbours, every coarser level the exact
combination; it is built a 3 ms slice per frame as tiles land (`terra::pyramid::Build`), the ancestors
of every texel re-coarsened and the regions changed uploaded as sub-rects before the slice ends; a
window that moves adopts what it shares with the one before; an unbuilt texel shows what the globe
shows. Resolution follows the data; latency, not blur, is what a slower machine pays.

**Measured first, with gates that failed.** The first run of
`the_patch_arrives_in_slices_and_no_frame_pays_more_than_one` produced a 1024² window of 19 m texels
against a 5.6 m pixel: a window had been aligned to whole 19.5 km base texels, so a 4.3 km tile patch
cost a 19.5 km window and the texel ceiling coarsened it 3.4× below the data. Windows now align to
their own coarsest texel (`PATCH_LEVELS` = 8) — the second run gave 1536 × 1024 texels of 4.8 m. The
same gate then found every 3 ms slice taking 3.8–4.8 ms: the re-coarsening and upload after the
deadline; the deadline is now brought forward by what the last slices spent after it, and the worst
frame share is 3.77 ms.

**Verified.** Natively on the 5060 Ti: Kamchatka 7 km, 1,387,276 texels over 505 frames at
1.14 µs/texel, the sliced patch bit-identical to one built unbounded at 1,056 texel reads over 8
levels; Clew Bay 300 m, 2.4 m texels against 2.8 m pixels, the finest texel equal to its point sample
to 1.2e-7, 395 of 525 level-2 texels carrying a roughness where there had been none, level-2 colour
equal to the direct integral at the data's step. All 16 GPU picture gates pass; the suite is 700/0.
In the browser (release wasm, local vite): the globe 1.11 s; the same Kamchatka patch 1,387,276
texels over 1,169 frames at 2.72 µs/texel, 3.77 s of work at ~3 ms a frame, complete 7.0 s after the
window opened; the start pose's 564k-texel window 1.3 s over 357 frames. The frames at 7 km and 500 m
over Kamchatka match the native control: class blocks, the relief square, the instance disc, no fan,
and the ground under the eye now carries the tiles' own texture.

**Seen, not attributed.** Two things the finer texture now shows, seen in the native descent frames and the browser alike, NOT attributed by a control: (1) from 7 km straight down, the tile-patch square is divided by its diagonals into four wedges shaded differently — consistent with the tile→raster fade's own shape (a weight falling across the outermost tile in a max-norm has creases along the diagonals, and the slope of that ramp is now resolved at 4.8 m where the slope channel used to be empty); (2) at 500 m over flat sand, a staircase of diagonal ridges — consistent with the elevation data's vertical quantum (metre steps across 2.8 m pixels, a 20° facet each) shaded at the data's own step. Both are shapes the surface rule already had; the picture is now fine enough to show them. The remedies are not in the pyramid: the fade is docs/46 row 89's declared stand-in, and a gradient on quantised data wants a footprint the quantum supports — Robin's calls.

**Named, not fixed.** The handoff to the globe is at the patch's coarsest texel now (128 finest
texels), the same seam as before, nearer; the CPU copy of a 1.4M-texel patch is ~36 MB in the browser;
the globe's 1.1 s build still blocks the first frame once; the texel grid is isotropic in degrees, so
east–west texels are finer than the data by 1/cos(lat).

## 2026-11-02 — the ground is coloured per pixel, not per vertex (docs/73 step 2)

**What.** Robin chose the canopy term's evaluation (*"Go with A, start step 2"*: rendered and
averaged, docs/73 §3) and step 2 of docs/73 is built: the ground's appearance is a per-pixel-footprint
integral read from a world-anchored pyramid, and the segment mesh carries shape only. The fan she saw
from 7 km over Kamchatka — the appearance integral evaluated per VERTEX of a polar mesh centred under
the eye, its wedges and rings re-centring on the camera at every rebuild (docs/46 row 91) — is gone.

**Measured first, with a gate that failed.** `the_picture_does_not_move_when_the_camera_does`: 7 km
straight down at her pose, the eye moved 528 m (60 px) east, the mesh forced to re-centre (a small
move alone never triggers the rebuild in which a mesh-locked picture shows itself), the second frame
slid back by the move. Before: the slid frames differed by 2.10/255 per channel against a one-pixel
floor of 0.10, and the frames are a starburst. The test's control is a third frame with the mesh KEPT,
so the parallax and the air's angle are measured apart from the mesh.

**The design, as built** (`terra::pyramid`, `globe.wgsl::fs_ground`). Two pyramids on one
equirectangular grid whose texel edges lie on fixed meridians and parallels. The GLOBE: the shipped
rasters' 2048 × 1024, one point per texel by the one surface rule (`surface_at` at the data's
resolution — water where the level is above the raster's ground, otherwise the class's mixture in the
season at that latitude), eleven levels by area-weighted combination, built once per scene day (0.8 s
natively). The PATCH: a window over the ground the streamed tile patch covers, subdivided to about the
tiles' pixel and capped at 128² texels, every texel `integrate_rect_on_sphere` over the measured ground
inside it with the probe grid the budget allows (210–330 ms at a side of 4; the budget settles lower),
rebuilt only when its window, the tiles held (`TileStore::generation`), the day or the probe grid
change. A texel holds albedo (8-bit sRGB), the RMS slope angle, the mean gradient (half floats) and the
dominant material. The fragment recovers its place on the body from its camera-relative position and
the eye, its footprint from `dpdx`/`dpdy`, and reads the level whose texels are that size — the patch
where it covers the point and is fine enough, the globe elsewhere; the globe magnified NEAREST, because
a base texel is one categorical class. Every coarser level equals the integral asked directly over its
footprint (`a_level_is_the_integral_of_the_level_below`); two windows a third of a texel apart share
their texels (`the_texel_grid_is_anchored_to_the_world`).

**The normal is part of the appearance.** With the colour world-anchored the slid frames still
differed by 0.69 — the starburst was now in the SHADING, from mesh normals at the mesh's band limit.
docs/63's variance is about the pyramid's own mean slope, so that mean is what shades the ground;
`fs_ground` uses the mesh's normal only where the mesh is the finer statement (near the eye, where the
generated relief lives in the geometry), blended over the octave in which the two band limits cross.

**Verified.** After: 0.187/255 against a mesh-kept control of 0.086, and over the inner third of the
frame 0.052 against 0.064 — the appearance carries nothing of the mesh. At 20 km: 0.140 against 0.135.
`the_ground_wears_one_colour_across_a_class_boundary`: 0 magenta-family pixels at 20 km and 7 km.
`the_patch_texel_is_the_integral_over_its_footprint`: 775 texels across the Clew Bay shore equal the
integral asked directly over each one's footprint, to 0.00000 in colour and roughness. The pyramid's
unit tests; `SpaceUniforms` and `AppearUniforms` pinned to their WGSL structs field for field (the
surface uniform had no such pin before). All fourteen picture gates pass in one run (descent ladder,
spikes, shore, eye on the ground, grass at Galway, sky, world up, plants turn, meadow, no browser, the
shot breaks the grass, class boundary, camera move); the full suite 699 passed, 0 failed, 47 skipped,
and the browser host compiles for wasm32.

**Found by the fix (docs/46 row 94).** The integral took one material per probe — the class's
DOMINANT — and coloured the footprint out of season; a point sample used the class's whole mixture in
season. Open shrubland was sand-coloured (0.52, 0.44, 0.30) where the integral ran and the mixture's
(0.263, 0.231, 0.142) where it did not, so the ground was twice as bright inside the streamed tiles as
outside: a disc around the camera, seen in the gate's first frame. A probe now answers with a KIND of
ground (the class), the mixture is the classes' mixtures, the colour is in season, and the integral
and the point agree wherever they meet. Whether this disc was the circle Robin still saw after the
pink went is not established; the instance disc (row 88) is the other candidate and still stands.

**Named, not fixed.** The outer frame still changes by ~0.1/255 when the mesh re-centres: the mesh's
band-limited SHAPE (760 m cells over 20 m data at 7 km, height steps of up to 207 m between joined
vertices in frame) moves a pixel's ground point sideways along an oblique ray. The gate bounds it by
the mesh's own steps; it is the geometry's residual and docs/63's band limit, for step 5. The globe's
build cost in the browser is unmeasured. The far field now shows the land cover's own 19.5 km blocks
from altitude where the mesh used to smear them — the data's resolution, honestly shown. With the
starburst gone, the tile patch's fade (row 89) shows as a square of relief detail around the camera —
the centre tile trusted, the outer ring fading to the raster — and at a few hundred metres faint rays
remain under the eye where the mesh is the finer statement and its generated relief is band-limited
ring by ring (row 53): both shape, neither appearance. The instance disc (row 91(b), row 88) is steps
3 and 4.

## 2026-11-02 — the water rests on the ground (row 93)

**What.** Robin, from a shore on the live site: *"it appears water rises above terrain in places,
which of course physics forbids"*, with the route — *"start in a coastal area, watch as we navigate
toward water"* — and the rule for the fix: *"the render should come from the results of physics
applied to the assemblies."* A native probe (`the_shore_is_approached_and_the_sea_is_measured`: the
`yarr` page's Ireland gun site, looking seaward along the gun's bearing, moving out over the bay at
3 m and climbing to 5 km, the shore's tiles landed first, every datum printed along the route and
every edge of the drawn segment read for a water vertex standing above the land vertex beside it)
found three answers to "is there water here", none of them physics:

- the **ocean** was wherever the Natural Earth 1:110 m mask said, 19.5 km per texel — at the gun site
  the mask says land, the raster +36.1 m and the zoom-15 tile **−20.0 m**: the gun stood in Galway Bay,
  20 m deep, on a grass plain drawn at exactly 0 m, because
- the measured ground was **clamped up to sea level** (`e.max(0.0)`, twice) under every mask-"land"
  point, and
- **inland water** — a water-dominant class on mask-land — took the elevation raster's bilinear height
  per vertex with no relief while the land beside it carried signed relief, so the lake stood above
  its own shore wherever the land dipped: 189 such edges from 50 m (worst 3.20 m, near Lough Corrib),
  256 from 500 m (22.6 m), 452 from 5 km (82.9 m); 62 at Black Head from 3 m (0.97 m).

**The rule** (`terra::hydro`, one sentence of physics): water at rest has a level surface and covers
every point of the ground below it. `local_level` is the body's sea level, a declared enclosed basin's
own level, or none; `surface(elev, level, relief)` is the water at its level wherever ground + relief
is at or below it, else the ground. `Terra::surface_here` applies it once — measured ground UNCLAMPED
(the raster bounded to the level where the mask says sea, which is the mask's one remaining job), the
level, the land's relief keyed on the class's dominant material at the caller's band limit, the
surface — and the camera's ground, the HUD's biome, the flora's siting, the segment's vertices, its
appearance probes and the eye's relief diagnostic all ask it. The eleven basins below sea level that
the ocean does not reach (Caspian, Dead Sea, Death Valley, the Dutch polders, …) are a declared IOU
with sources; the honest computation is a flood fill of the measured elevation from the open ocean.

**Verified.** The gate asserts zero sea-above-land edges at every pose and, along the transect, that
a measured floor below the level is under the water: at Galway the gun site's surface is the sea at
0 m over a floor at −20 m, no plant is sited on it, and 0 of 1,718 shore edges stand above the land
(was 0, 0, 0 at 3 m but 189 / 256 / 452 from 50 m / 500 m / 5 km); at Black Head 0 of 572. New unit
tests pin the rule (`terra::hydro::tests`), and `laws::ground_material_tests` now ratchets that the
surface code asks `surface_here` and never clamps or asks the mask. Fast suite green; every picture
gate re-run (see the row).

**Named, not fixed.** Inland water is not levelled: the same probe still counts 167 / 236 / 346
inland-above-land edges at Galway and 62 at Black Head, reported by the gate, not asserted. The
shipped land cover is a DERIVED approximation that classes coastal hills as water (Black Head: class
0 over measured land at +15.6 m; Spiddal: +1.2 m), so a level rule on it would flood the Burren.
Lakes wait on measured land cover and a level datum. And the tile fade's hump — where the mask says
land and the raster's coastal mean disagrees with the tile by 56 m, the blend crosses zero and
raises a 38.9 m wall at the patch edge — is the raster's smear, row 89's family, for the bake to fix.

**Scene data.** The `yarr` page's Ireland site moves from the bay to the north shore of Clew Bay
(53.868 N 9.829 W, bearing 205°: class 9 grass 0.6 + broadleaf 0.2 + dirt 0.2, tile +15.0 m at the gun
and −4 m 500 m ahead, the 4.5 km splash 18 m deep). A gun on the water is the engine telling the truth
about the scene's coordinates, not a bug in the engine. ★ The first move (to Kinvara, #163) was wrong
and went red on `main` for one PR: `ballistics::tests::the_yarr_scenes_gun_puts_its_shot_in_the_sea`
fires every site on the page and checks the splash against the 19.5 km land mask, which erases Galway
Bay — so a site the tiles call a shore can still be a gun "aimed at land" by what the engine knows
without tiles. The site was chosen after the fast suite had run and the suite was not re-run for a data
change. The search that found Clew Bay asks both datums (mask and zoom-10 tiles) at the gun and at the
4.5 km splash; four candidates were then probed with the shore gate, because the derived land cover's
inland "water" stands 3.35 m above the grass 500 m from an otherwise good site at Easky — Clew Bay has
no such edge at any low pose.

## 2026-10-24 — the impact's damage ledger is sized by the parts the hit names (row 92)

**What.** `a_shot_breaks_the_grass_it_lands_in`, the native gate for row 57, panicked with `index out of
bounds: the len is 0 but the index is 29` at the line that writes a hit into a plant's integrity ledger.
`Assembly::meet` reports hits against the RESOLVED parts (a tuft is a container of 32 blade assemblies)
and `mesh_seasoned` reads damage by the same index; only `Terra::impact_meets_the_plants` sized its
ledger by the DECLARED parts, zero for a container. Fixed: the ledger is sized by `resolved_parts()`,
and `PartHit::part` says what it indexes.

**Why it was not caught.** The gate needs a GPU and is `#[ignore]`; nothing runs the ignored gates on a
schedule, so it had been panicking since composition landed and was found only because every picture
gate was re-run for row 90. Recorded in the row as an open debt beside row 82's orphaned tools.

**Verified.** The gate runs to its own assertions: a round shot across Galway leaves 2,548 plants
remembered as changed, 1,200 of them standing in the camera's own view when it fired. Fast suite green.

## 2026-10-24 — a descent photographed: the pink was the ground shader, the dots were the budget, the fan was the mesh

**What.** Robin, from the live site, with the spec in her own words: *"The entire system is expected to
change scale not in abrupt tiers, but in response to nearness and ability to render and perceive
detail"*, and at 7 km over 54.34 N 158.23 E *"a weird circular pattern with pink (?!) … a circle of dots
(the trees as seen from space)."* A native probe took the series she asked for
(`a_descent_is_photographed_and_the_plants_are_measured`: fourteen rungs from 100 km to 5 m, straight
down, each frame with the plants against the identical frame without, the streamed tiles landed first)
and separated three things that were one picture:

- **the circle of dots** is the instance budget: 1,169 oaks in a 623 m disc at every rung from 20 km to
  20 m, 0.37 px each at 20 km and 3 px at 7 km, a hard edge (the changed share is ~22% inside and zero
  in the first band outside), nothing beyond — `docs/46` row 88 seen from above;
- **the pink** is the ground shader, and it is there with the plants off: 5.1% of the 7 km frame. Each
  vertex carried its footprint's mixture colour as a ratio against its own dominant material, and the
  fragment multiplied it by the texture of the triangle's flat material. Across a class boundary a
  foliage-dominant vertex on a sand-textured triangle showed the mixture ×3.8 in blue and ×2.8 in red.
  **Row 90, fixed here:** the vertex carries the integrated albedo itself and the texture contributes
  unit-mean grain (its sample over its own 1×1 mip, which `build_mips` now rounds to nearest so that
  mean is unbiased). **Found by the fix:** the plants go through the same shader with an absolute
  albedo in the vertex, so every resolved plant had been drawn as albedo SQUARED — row 88's "resolved
  grass 38% darker than the same grass as albedo" was this, not canopy darkening (row 88 corrected;
  the canopy term is absent on both sides, which is row 35's honest state). The phenology control's
  mask is now the plant footprint from both seasons and its bounds are re-derived from the encoding;
- **the fan and the wedges** are the appearance integral evaluated per segment vertex on a polar mesh
  centred under the eye: colour interpolated across cells kilometres long, and the whole pattern moves
  with the camera. **Row 91, open**, and the subject of `docs/73` — the renderer redesigned around the
  footprint, a discussion draft built from her sentence *"everything must change based on POV of camera
  in the renderer, all fed from model/assembly properties."*

**Why.** Rows 88 and 91 fail one rule: the representation is decided by a count (the budget) or by a
mesh cell (the vertex) instead of by the pixel's footprint. Row 90 is the one of the three with a
single right answer and no modelling choice, so it is fixed in this entry; the other two are a design,
and how the canopy term is evaluated is Robin's choice (docs/72).

**Verified.** `the_ground_wears_one_colour_across_a_class_boundary` (GPU, network): 15,147 magenta-family
pixels at 20 km before the fix; 0 at 20 km and 7 km after, frame mean R > G > B. Every other Terra
picture gate re-run on the new shader: world-up, the sky, row 53's eye, the meadow, the grass at Galway,
a frame with no browser, both spike probes green; the phenology control green with its footprint mask
(December R×1.057 G×1.023 B×0.959 against the same plants held at summer; June ×1.000; 202 of 307,200
non-plant pixels move, the sub-threshold margin of the plants' own silhouettes). The after-fix descent
frames are beside the before ones at `/tmp/descent-ladder/kamchatka-after`. Not deployed; publishing
the series is Robin's call. **Found failing and left for its own row:** `a_shot_breaks_the_grass_it_lands_in`
panics on `main` already — a hit's part index names the RESOLVED parts (a tuft is 32 blade
assemblies) while `impact_meets_the_plants` sizes its damage ledger by the declared parts, zero for a
container.

## 2026-10-24 — the terrain arrived as spikes on the way down, and it was four seams deep

**What.** Robin, from the live site: *"there is an odd point where terrain becomes a bunch of very
tall points rather than normal terrain, then as I move closer they resolve into hills"* — *"not the
smooth as-you-approach more details resolve I was looking for."* Measured natively rather than argued,
first on the raster alone (no spike anywhere: steepest mesh edge 0.125 over three sites and fourteen
altitudes) and then with the streamed tiles fetched exactly as the engine asks for them, in the three
states a descending browser passes through — first tile landed, half, all. Recorded as `docs/46` row 89
with four causes and their fixes.

**The four causes, each named by the probe's own record before it was touched.**
1. The tile fade was drawn around the camera point while the tiles are held around the camera's tile,
   so half a tile of fade band fell outside the held set — a hard seam with every tile present — and a
   tile that had not arrived left its neighbour at full weight. Fix: the fade is a property of the tiles
   held, toward any unmeasured edge.
2. The slope the relief law scales by was the blended height differentiated over a tile pixel wherever
   any tile was held; across a seam it read up to 324 and the law clamped it to 1 against a 19.5 km
   ladder: single vertices 1.9 km tall over flat Sahara. Fix: blend the derivative, never differentiate
   the blend.
3. The data. Six of nine terrarium tiles at zooms 14 and 15 over the Alps are a valid PNG of the void
   sentinel, read as sea level — 2.3 km pits — and the real tiles beside them carry a one-pixel mosaic
   seam 2–7 km below both its neighbours. Fix: void is unmeasured (held, answers `None`, the zoom stops
   above it); the seam is repaired from its neighbours as a declared, counted one-pixel stand-in.
4. The deepest: the relief law's octave wavelengths came from a BLENDED base feature, and the noise
   lattice is anchored at the origin, so a 0.3% change in wavelength 5,000 km out moves the lattice
   phase by four cells — neighbours 0.5 m apart differed by 133 m with identical measured height,
   slope, cell and base. That is a field of very tall points. Fix: the ladder is fixed in space and the
   finer datum replaces the rungs it resolves in proportion to its trust — which exposed (5): a tile's
   5 m gradient was scaling 10 km rungs, so each rung now takes the slope measured at its own scale.

**Measured, steepest mesh edge before → after.** Alps 1 km `255 → 0.646`, 200 m `4,112 → 0.778`,
10 km with all tiles `29.2 → 0.558`; Sahara 20 km first tile `6.81 → 0.023`, 200 m `44.2 → 0.398`;
Galway 1 km `3.28 → 0.214`. Edges over 45° in the Alps at 1 km `1,928 → 0`. Largest generated term over
the Sahara `2,137 m → 0.76 m`. Gates derived from the data: raster-only steepest < 0.5; with tiles
steepest anywhere < 2, flat ground < 1 and generated < 50 m, and a half-arrived patch no steeper than
twice the complete one. The row-53 eye gate, the Galway grass and the two flora probes still pass.

**Traps paid for.** A spike's HIGH end lies about its cause — only when the probe reported BOTH ends did
the 133 m between identical neighbours name the lattice. A probe that does not feed tiles cannot see a
tile defect, and the host feeds them: the first sweep was clean and wrong. A data provider can answer
200 with a void. Fixing the ladder made the Sahara worse before it made the Alps right — the per-scale
slope was the second half of the same fix. And `where_the_meadow_ends_in_the_picture` had been merged
failing by design at its own 3 m pose (zero plants in frame IS the finding); it now asserts the right
answer for each pose.

**Not yet looked at in the browser.** The sentence came from Robin's screen; the numbers come from the
segment's triangles. Deploying and descending is the picture this still owes.

**Deployed** the same afternoon (`main` = `eb9a3ec`, full gate 685 passed / 42 skipped, six URLs 200,
gallery counted 53 files before and after). One more trap on the way out: the tile probe cached its
terrarium tiles under `/tmp/rigshot/tiles`, which is `publish-shots.sh`'s source, so the deploy that
shipped the fix published 108 elevation tiles as gallery "shots" for the minutes until they were moved
and the gallery republished (52 files, the haystack film). The cache now defaults to
`/tmp/terrarium-tiles`. Anything under `/tmp/rigshot` is a picture for the public gallery; nothing else
may live there.

## 2026-10-24 — the deploy erased the gallery, and an empty publish can no longer do that

**What happened.** Robin: *"Merge #156 and deploy."* Full gate green (682 passed, 40 skipped, `mod
app` compiles), `./scripts/deploy.sh` from `main` = `182364c`, site live, six URLs answering 200. Then
`/var/www/integrity/shots` held one file: a manifest reading `[]`. `deploy.sh` calls
`publish-shots.sh`, which **started clean — deleting every PNG and MP4 on the live gallery — before
it looked at its sources.** Both sources were empty: `/tmp/rigshot` does not survive a reboot (this
box rebooted 2026-10-14) and `web/shots` does not exist here. So the publish step deleted the
haystack still and movie and every older rig shot, wrote an empty manifest, printed `✓ published 0
file(s)` and the deploy reported success.

**Why it is the same bug twice.** Commit `103e7aa` (2026-08-09) is titled *"the gallery was being
erased by the deploy that shipped it"*: `rsync --delete` over `/shots` was the first door, closed with
`--exclude=/shots/`. The second door was the publish step the same deploy then calls. Both failures
share a shape: **a step that reports success while describing the destruction it just did** — `0
shots in 0 groups` was printed, and read as nothing to add rather than nothing left.

**Fix.** `publish-shots.sh` builds its list first; when the list is empty it says so, names the count
of files the gallery keeps, and exits without touching them. "Start clean" runs only once there is
something to put in its place. Verified into scratch directories both ways: with empty sources a
pre-existing shot is kept and the message names it; with one source shot the old one is replaced
and the manifest lists the new one.

**Recovery.** The haystack film is deterministic (seeded), so it is regenerated natively —
`a_haystack_forms_on_earth` → `framevideo.sh` → `publish-shots.sh`, no deploy needed. The older
August rig shots were session artefacts of the browser rigs; nothing on this box holds them, no
backup covered `/var/www/integrity/shots`, and Cloudflare serves the manifest as DYNAMIC, so they are
gone and are not regenerated blind.

**Trap paid for.** A deploy that succeeds is not a deploy that preserved what it did not build. The
shots were never in the repo, never in a backup, and existed in exactly one place; the check that
would have caught this is a before-and-after count of that directory, which is now the first thing
to read after any deploy.

## 2026-10-24 — the net loop gain: nothing in the step removes rotational energy

**What.** The 2026-09-20 entry left one instruction: weigh the floor's `+1.2e-5` per contact against
what row 72's channel removes per contact, because *if the net is positive the heap cannot settle at
any timestep*. Same probe (`spin_attribution_tests::which_term_puts_the_spin_in`), same seed, the
window extended from 0.20 s to **0.40 s** — 12 members, 11,248,536 rod-steps, `--release`, the heap
finite throughout (the blow-up is at 0.464 s). No physics changed.

**Measured.** Rotational energy change by term over the window:
- neighbour torque **`+4.4548e-4 J`** (89.6% of the change)
- floor impulse **`+5.1858e-5 J`** (10.4%)
- free precession `+1.1536e-7 J`

All three positive. Row 72's channel, measured in the heap rather than on a lone blade, is the heap's
largest source of spin — eight times the floor's — not the damper the row credits it as. A blade
spinning alone on the floor does spin down (row 72's own measurement still stands); a blade in a heap
is struck by its neighbours faster than any contact lets it down. So the net gain needs no
subtraction: nothing is on the other side of the ledger. **Until the step contains a rotational sink, the
heap cannot settle at any timestep.** That is a statement about the physics in the step, not about
tuning, and it is now measured rather than inferred.

The rest of the run agrees with the shorter one: floor loop gain `+1.082032e-5` per contact over
3,601,415 contacts, predicting 1.452e6 contact steps to the 117.1 rad/s bound against a measured
crossing at step 4,322,471 — identical to September's, so the run is deterministic; floor LINEAR
`−7.0137e-3 J`, LIFT `+6.9964e-5 J`, NET `−6.8919e-3 J`; heap gain `+6.9796e-5 J` against the lift's
`+6.9964e-5 J`, ratio 0.998; `E0 1.9758e-2 → 1.9828e-2 J`. `|ω|` reached 1,149 rad/s and stayed
finite — 6.5× the explicit-precession stability bound of 177.2 rad/s — with precession still at
`+1.2e-7 J`; the 0.06 s between this window and the blow-up is where precession finishes it.

**The candidate sink, flagged as a hypothesis.** The spin is worst about the member's own length (row
72). The member is a ROD — a cylinder, free to spin about its axis on a point contact. The blade it
stands for is a lamina (row 64): a flat face on the floor cannot turn about its length without lifting
an edge against gravity, and a flat face against a neighbour cannot be spun by a point load the way a
cylinder can. The sink the step lacks may be the one the rod abstraction removed when it rounded the
blade. The measurement that would test it: a rod with a flat-face contact (a restoring torque from the
face's own width) against this same run. Not done; not claimed.

**Recorded** in `docs/46` row 87. Row 72's status words are Robin's; this is the case for reopening it.

**Verified.** One instrumented run, 423 s wall clock. The test fails by design on the position
projection, as row 87 says it does.

## 2026-10-24 — the plants turn in the picture, and the light does not

**What.** `docs/72` queue item 3 — row 58's missing control. The row had wired the plants to the one
senescence model and could not confirm it in a picture: the June/December pair at Galway was
dominated by the Sun's own elevation (December +61% brighter, hue 2.6% the wrong way), because at
53 N the noon Sun moves 47° between the solstices. The control is a THIRD frame at the SAME instant
with the plants' season held at summer (`Terra::pin_plant_season`, native only), so Sun, sky and
ground are common-mode and the pigment is the only difference; flora pixels are measured through the
drawn/not-drawn mask rather than a ground band. Row 58 is closed as a picture claim.

**Measured** (`native_render_tests::the_plants_turn_in_the_picture_and_the_light_does_not`, Galway
53.27 N, eye 1.6 m, local noon on each date, 46,771 plant pixels):
- December solstice (turned 1.000, Sun 13.3°): model's season `R105.1 G148.5 B66.0` against the
  same pixels held at summer `R95.3 G139.7 B66.3` — **R ×1.102, G ×1.063, B ×0.995**. Brighter in
  red and green, blue flat: the hue toward yellow. Non-plant pixels moved: 0.
- June solstice (turned 0.000, Sun 60.2°): the pin changes nothing — ×1.000 in all three channels,
  0 pixels. The control's own control.
- The ratios sit below the endmembers' 1.29 / 1.20 / 1.05 (albedo) because shading and the ground's
  share of each pixel dilute them.

**A cache bug fell out of it.** `flora::Built` was keyed on position, ground and altitude and not on
the season, so a mesh built in June stayed June through a change of epoch until the camera moved —
row 52's lesson, one input short. `turned` is in the key now
(`cache_tests::a_new_season_makes_the_mesh_stale`).

**Not published.** Publishing to the gallery is Robin's call (`docs/72` §2). The measurement supports
a June/December pair if she wants one.

**Trap paid for.** The first gate put the red threshold at ×1.10 and the measurement came back
×1.102 — a gate one hair above its first measurement is a flake that has not happened yet. The bound
is derived now: the endmembers differ by 1.29 / 1.20 / 1.05, the pixel dilutes that, so the gate asks
for the ORDER (red above green above blue, blue near 1) and a margin far above the noise of a
46,771-pixel mean.

## 2026-10-24 — the meadow ends at 2.32 m, and the web's eye never sees it

**What.** Robin, from the live site: *"flora does not seem to extend realistically from my POV, it
fills a small radius around me but does not lose resolution while appearing to be there like
expected."* Measured natively at her pose rather than argued, and recorded as `docs/46` row 88 with
the honest form specified and its gate named. (Earlier the same day: PR #153, row 53's second
opening, merged to `main` on her word; `main` = `6053a11`.)

**Why it is what she sees.** For one kind, the instance budget IS the radius. `flora::scatter` sizes
each kind's reach so the disc holds exactly the budget in expectation, so the angular sort chooses
among plants that are all inside that disc and decides nothing. At Galway's grassland (grass 0.8,
crown 0.0113 m², 70.8 plants/m²) 1,200 plants is a disc of 2.32 m. Beyond its rim the ground draws
its own flat albedo, which has no canopy term (row 35), so the two representations of the same grass
disagree in brightness as well as in detail — a change of representation that moves the world, which
`docs/47` names as the seam where resolution becomes a fudge.

**Probe.** `Terra::flora_far_m` / `flora_cap_m` (where the drawn meadow ends, and how far the
renderer thought it was worth going) and `native_render_tests::where_the_meadow_ends_in_the_picture`
(GPU, `--ignored`): the frame with plants against the identical frame without, row by row, each row
converted to the ground distance its ray meets. It prints the profile and asserts only that plants
are seen; the gate that replaces that assertion is specified in row 88 and is written with the fix.

**Measured.**
- Eye 1.6 m, pitched 0.25 rad down, 640×480: 1,179 plants, farthest **2.32 m**, cap 16,003 m. The
  plants change 82% of the row at 2.0 m, 61% at 2.5 m, 7.5% at 3.0 m, **0.0% from 3.5 m to the
  horizon** (121 of 367 ground rows, all the nearest).
- Plant-covered rows average `R114 G155 B81`; the bare ground beyond them `R183 G215 B152` — the
  resolved grass is 38% darker in red than the same grass as albedo.
- Eye 3 m (the web's placement), same pitch: the nearest ground row is at 3.6 m, beyond the farthest
  plant — **no plant is in the frame at all** unless the eye pitches below −52°.
- At the pixel limit (a tuft is a pixel at 187 m here, 622 m at 1600 rows) the plants within reach
  number 7.8 million (29 million), so the honest far field cannot be instances: the number of drawn
  things must be bounded by pixels.

**Trap paid for.** A count and a cap both read healthy — 1,179 plants, 16 km — while the farthest
plant stood 2.32 m away. The number that says where a meadow ends is the FARTHEST, and nothing
reported it until now.

## 2026-10-21 — row 53's second opening: one function, two sets of arguments

**What.** `docs/46` row 53 ("two answers to how high is the ground here") closed on 2026-08-12 with
the mesh and the model calling one relief function, `Terra::ground_relief_m`. It was still open on the
placement path: `ground_disp_at` — the ground the camera shell, every plant and the cannon stand on —
fed that function the land-cover class's *first-listed* material and a per-point slope, while
`build_segment` fed it the class's *dominant* material and one slope per segment sampled at the camera.
The probe that closed the row compared the function with itself (both calls inside `build_segment`,
both with the mesh's arguments), so it read 0.000 m.

**Why it mattered.** The shipped data holds an exact tie: IGBP class 11, permanent wetland, is
`water 0.5 + grass 0.5`, and Galway is in it. Rust's `max_by` keeps the last maximum (grass, +4.787 m of
generated relief); `first()` keeps the first (water, relief 0). So a 2 m camera at Galway was placed
2.79 m *under* the ground it was drawn into, at every altitude — the "green sky" that PRs #150 and #151
correctly traced to the ground mesh and not to the sky. The "camera footprint" question those PRs left
open was moot: there is no hillock beside the eye; the eye was inside the ground at its own point.

**Fix.** One comparator, `globe_mesh::share_order` (larger share first, an equal share to the lower
material index) and one `dominant_constituent` over it. The sampler, the appearance integral's texture
layer and the new `Terra::ground_material_at` all use it; `ground_disp_at`, `ground_biome`, the grain
shell and the diagnostic probe all call `ground_material_at`; `Terra::surface_sampler` is the one place
the sampler is built. The mesh now asks `local_slope_at` per vertex and the per-segment `tier_slope`
block is gone. The tie-break is an *order*, not physics — a 50/50 class has no single material — so the
honest answer (relief from the mixture) is recorded in row 53 as an IOU for Robin to decide.

**Verified.**
- `native_render_tests::the_eye_stands_on_the_ground_it_sees` (GPU, Galway, 2 m, zenith): model and
  mesh both `grass`, slope `0.002227`, base `19,546 m`, relief `+3.218 m`; the drawn vertex under the
  eye is `−2.000 m` below it; after subtracting the band limit (`−0.1 mm`) the residual is
  `−6.05e-7 m`.
- `SKY_ALT_SWEEP=1 the_sky_is_blue_overhead`: at 2 m the segment's maximum elevation fell from
  `+90.00°` to `+0.35°` and the fraction of vertices above the horizon from 53.5% to 22.8% (the
  remainder is real relief within the 5 km disc); the zenith pixel went from `B/R 0.99` (green) to
  `1.74` (blue). Band limit by altitude: 2 m → 0.000, 200 m → 0.001, 2 km → 0.005, 200 km → 0.022 m,
  converging as the row's own convergence test says it must.
- The generated term fell from 4.787 m to 3.218 m because the per-point slope (0.00223) is 0.674× the
  camera's (0.00331) and relief is linear in it: 3.218 / 4.787 = 0.672.
- `laws::ground_material_tests::one_rule_names_the_ground_material` and the three
  `globe_mesh::constituent_tests` pass; `the_grass_at_galway_is_in_the_picture` (1,200 plants, 93% of
  the ground half changed) and `world_up_is_up_in_the_picture` still pass with the camera and the plants
  3.2 m higher.
- Full `bash scripts/test.sh`: **681 passed, 38 skipped**, and `mod app` compiles for wasm32.

**Trap paid for.** A probe that compares a function with itself proves only that the function is
deterministic. Row 53's closure probe lived inside the mesh builder and borrowed the mesh's arguments
for the "model" call; the model's own call site was never in the comparison. The replacement,
`ground_relief_inputs_at_eye`, reports the *inputs* each caller feeds, and the native test asserts on
those before it asserts on the heights.

**Owed, as Robin specified it (2026-10-22).** The tie-break is an order. Her answer to what the
mixture's ground should be: *"some grass grows fine submerged by water, some doesn't, so this would
be informed by biome and/or grass assembly bio data."* An emergent grass shares its ground with the
water (the surface is the water at relief 0, the plants stand through it); a pasture grass stands
beside it (hummocks and pools, the wet share flat, the dry share rough, the plants on the dry share).
The datum that tells them apart is a property of the plant, and nothing carries it: the assembly
files have no bio block, a biome names materials rather than plant assemblies, and one tuft stands
for "grass" everywhere. Row 53 carries the build order. Also recorded there, not acted on: IGBP
defines class 11 as 30–60% water, whose midpoint — `earth.json`'s own stated rule — is 45%, a strict
grass majority rather than a tie. Whether that fraction changes is hers. She accepted the row's
status words.

## 2026-09-20 — the floor's loop gain, and why "damped 63x, not stopped" was not enough

Row 87 left one instruction: move the attribution point to **after** the floor block and read the loop
gain directly. A probe placed upstream of the suspect cannot see the suspect — mine had been sitting
before the floor, which is why the crossing step reported "neither probed term did it".

### The loop is real, and its gain is measured

> **mean `Δ|ω|/|ω| = +1.199914e-5` per contact step, over 1,040,536 contacts**

Strictly positive, so `|ω|` multiplies by `(1+g)` on every contact and **compounds**. From
`ω₀ = 1.7685e-5 rad/s` that predicts **1.309e6 contact steps** to reach the 117.1 rad/s bound; the
crossing was measured at rod-step 4,322,471 ≈ **8.0e5 contact steps**. Same order across **6.8 decades**
of growth, the real growth a little faster than a constant mean implies — which is what a loop whose gain
rises with `ω` does.

**That is why the constant-source model failed** (5.5 rad/s by 0.46 s against a measured 117 at 0.154 s):
**a source adds; a loop multiplies.**

### ★★ And it is not energy creation

At the crossing step the floor's own contribution is `−3.8566e-10 J` — *negative*. Individual contacts
remove; only the **mean** feeds. The floor delegates to `granular::terrain_contact_resolve`, which is row
36's non-injecting contact and is dissipative in total (`floor NET −7.9e-4 J`).

What it does is **systematically convert translation into rotation** — which is physical, it is how a
blade standing on its end topples — with a positive fractional gain on the rotational channel.

### ★★★ So the defect is not the feed. It is the damping that does not match it — and that is already a row

Row 72 reads **"MOSTLY CLOSED — damped 63x, not stopped."**

Damping that reduces but does not stop is sufficient against a bounded source and **insufficient against
a positive-gain loop.** The two rows are one defect, and neither could be judged without the other: row
72 looked closed enough because nobody had measured that something was feeding it, and row 87 looked like
an injection because nobody had checked what removes spin. **Row 72 should be reopened against this
measurement.**

### Next

The honest quantity is the loop's **net** gain: the floor's `+1.2e-5` per contact against what row 72's
channel removes per contact. If the net is positive, **the heap cannot settle at any timestep** — which
is a statement about the physics, not about tuning, and is exactly the kind of claim that must be
measured before it is believed.

### Verified

676/676 native, 35 skipped, `mod app` compiles, numbering gate green, `cargo fmt --check` clean. One
instrumented run at 0.20 s. No physics changed.


## 2026-09-20 — the spin is fed by the floor and finished by the precession

Row 86 named the channel (rotational) and the moment (`t = 0.46423 s`). It could not name the **term**,
because `ang_vel` is written in three separate places in a step. `pile::spin_probe_*` attributes the
rotational energy change to each writer, the way `granular::ContactTerms` attributes a contact force.

### What it measured, over 0.10 s, 12 members, 2.81 M rod-steps

| term | contribution | entitled to |
|---|---|---|
| neighbour torque | `+0.0000e0 J` | add or remove (no contact yet) |
| free precession | `+1.9238e-11 J` | **nothing** — torque-free motion conserves energy |
| **floor impulse** | **`+1.5172e-5 J`** | only remove (non-injecting, row 36) |

### ★★ The floor is a net sink and a net spin source at the same time

Its linear term is `−3.3268e-4 J` and its **net is `−2.4770e-4 J`**. So no energy gate watching totals
would ever flag it — while it feeds the one degree of freedom that carries an instability.

**A constraint that removes energy overall can still destroy a simulation by feeding the unstable
channel.** That is the general lesson, and it is why row 86's gate was necessary but not sufficient.

### And its position projection is energy from nothing — now quantified

`centre += dpos` hands a member `m·g·Δy` with no velocity paying for it: `+6.9804e-5 J` at 0.1 s. The
heap's **entire** measured gain at 0.2 s is `+6.9796e-5 J` against a lift of `+6.9821e-5 J` — **ratio
1.000**. That is the blind spot this module's own header named and nobody had measured.

It is bounded, though — `6.98e-5 → 7.56e-5 J` from 0.1 s to 0.47 s — so it is a one-off at first
touchdown and **not** the pump.

### ★★★ Two refutations, both mine, both from measuring at one operating point

1. **"Free precession is the pump."** It is `+1.9e-11 J` at 0.1 s. An instability invisible at small
   amplitude is not absent — but neither is it the source. It overflows **last**, at
   `|ω| = 1.9580e96 rad/s`, twelve rod-steps after everything else is already gone. **Chasing the first
   NON-FINITE value finds what overflowed last, not what grew anything.** Row 79's rule is the first
   EXCESSIVE value, and I had to be told that by my own instrument twice.
2. **"The floor's steady feed explains it."** It does not. `|ω|` first passes a derived physical bound of
   **117.1 rad/s at step 4,322,483 = t 0.154 s**, while a constant feed at the measured rate reaches only
   **5.5 rad/s by 0.46 s**. The growth is faster than linear, so it is a **loop**, not a source.

### The loop has the right shape, and is not yet confirmed

The floor solves on `v_foot = v + ω × r` and applies its correction **at an arm**:
`ω ↑ → v_foot ↑ → impulse ↑ → Δω ↑`. That is row 79's amplifier, on the floor's path rather than the
neighbour's.

At the crossing step `|ω|` moves `1.1715e2 → 1.1715e2` with neighbour `+0.0` and precession `+9.66e-14 J`
— neither probed term did it — **and the probe sits before the floor block, so the floor's contribution
at that step is precisely what was not captured.**

**NEXT, and only this:** move the attribution point to after the floor and read the loop gain directly.
Do not change any physics until that line is read.

Derived alongside: the explicit torque-free step `ω += I⁻¹(−ω × Iω)·dt` is unstable above
`ω_crit = I_axial / ((I_perp − I_axial)·dt) = 177.2 rad/s` for this member (`I` ratio 13,227,
`dt = 4.27e-7`) — **just above the 117 rad/s the loop reaches**, which is why precession finishes it.

### ★ The probe was NaN-poisoned first, which is the third time

A running sum is destroyed by one NaN delta, so the first measurement past the blow-up reported
`neighbour NaN · precession NaN` and attributed nothing. Same defect as `f64::max` returning the non-NaN
operand (row 79) and the energy gate's own first version (row 86) — committed a third time, **in a probe
built to study it**. It now folds only finite deltas and records which term stopped being a number first.

### Verified

Five instrumented runs (~475 s each). `docs/46` row 87 carries the numbers.
`spin_attribution_tests::which_term_puts_the_spin_in` **fails by design** on the position projection.


## 2026-09-20 — the pile's energy gate, and the gate's own first lie

Row 85 bracketed the heap's energy injection to `0.3 s … 0.7 s` and noted the shape of the gap: `pile`
had **no energy gate at all**, the same hole row 83 records for `gpu-verify`. This builds it.

### The meter was blind to the channel the pile fails through

There were **two** energy meters. `Sample::energy_j` summed `½mv² + mgy` — translation and height. A test
helper summed `½mv² + ½Iω² + mgy`. **Row 79's entire explosion was rotational** (`|Δω| = 6.60e5 rad/s` in
one step), so a member could spin up without bound and the production trace would not move.

A meter that cannot see the known failure mode is not a meter. There is now **one** —
`pile::mechanical_energy_j`, spin included, used by the trace and the gate alike (Law II, the same
delegation structure as row 84's `relax_flex`).

### The control first, because a rise you cannot attribute is not evidence

One member, in **vacuum**, stopped before it touches anything — no neighbour contact, no cohesion well,
no terrain projection, and a shape that does not change (the release bends to equilibrium and that
relaxation is idempotent, row 84). Every known omission absent by construction:

```
control: E0 2.251686e-3 J -> peak 2.251686e-3 J (-0.0000%)
```

Conserved to better than **1e-6**. That is what makes the heap reading below a statement about the heap
rather than about arithmetic.

### What the gate found

```
heap: E0 1.722527e-2 J -> peak inf J (+inf%) at t=0.4642 s
      rotational at peak 5.8464e186 J · all_finite false
      energy left the reals at Some(0.46422576874935545)
```

Row 85's bracket is now a **timestamp: t = 0.46423 s**. And the last finite peak is **rotational —
5.85e186 J from a 1.7e-2 J release**, essentially the whole of it. Which is exactly why the old meter
saw nothing: it omitted the only term that moved.

### ★★★ The first version of this gate reported `+0.0%` on a NaN heap

Mine. In the change that exists to catch that. Two causes, both general:

- **`if e > peak` is FALSE when `e` is NaN**, so a plain comparison silently skips precisely the sample
  that matters — the identical failure to `f64::max` returning the non-NaN operand (row 79).
- I wrote a fallback: `if peak.is_finite() { peak } else { energy_at_release }`. That turns *"the heap
  reached infinite energy"* into *"the heap gained exactly 0.0%"*.

> **A fallback that replaces a non-finite measurement with a plausible one is a lie generator.**
> Propagate the value; let the reader see `inf`. And check *is it a number* **before** any ratio —
> `inf` has no percentage, and `NaN < tol` is false, so a ratio test reports either as a pass-shaped
> nothing.

The gate now asserts finiteness first, then the bound, and prints `inf` where `inf` is true.

### Still uncounted — stated, not hidden

`mgy` uses `centre.y` while a bent member's matter rides a polyline, so bending moves matter this meter
does not weigh; the cohesion well is real (grass carries `cohesion = 12000 Pa`); and
`terrain_contact_resolve`'s position projection lifts a member with no matching term. All three are
bounded and small against a 5.8e186 J peak, and all three are named on `mechanical_energy_j` rather than
left for the next reader to rediscover.

### Verified

**669/669 native**, 33 skipped, `mod app` compiles, numbering gate green, `cargo fmt --check` clean. The
control runs in the suite (9.6 s); the heap gate is `#[ignore]`d at 440 s and **fails by design**.


## 2026-09-15 — the heap re-measured: half of it works now, and the numbers are still void

Row 84 fixed a release that arched every member upward against its own weight. Robin asked for the heap
numbers to be re-taken on the corrected release. They are, and the answer is split.

### What the fix bought, measured

- **A blade falls correctly.** Peak centre speed `0.098 → 0.942 → 1.681 → 2.030 m/s` at
  `0.01 / 0.1 / 0.2 / 0.3 s`. That last figure is the blade's **terminal velocity in air (~2.05 m/s)**.
  Gravity and drag are right, and `a_falling_member_does_not_exceed_its_terminal_velocity` now holds that
  half down so it cannot regress.
- **The occupied set is no longer degenerate.** Its cell count now GROWS under refinement —
  `9 → 23 → 40 → 86 → 174 → 330 → 643 → 1240 → 2487 → 4939` — where row 79 measured a **constant 1 cell
  at every resolution**.

### What it did not fix

By **0.5 s** the peak centre speed is **22.4 m/s — 11× terminal**. By **0.7 s the heap is NaN.** Energy
still enters at **contact**, bracketed to `0.3 s … 0.7 s`. The sign fix was necessary and not sufficient.

### ★★ The instruments still lie, and now that is provable rather than suspected

`Settled` gained **`all_finite`**: a direct predicate over every member's centre, velocity, spin, axis and
polyline nodes. On its first use it disagreed with the module's existing check:

```
PILE_CAP_S=0.7
finite: DIRECT false · folded-statistics say true ★ THEY DISAGREE — believe the direct one
```

The old check read `height_m` and `peak_speed_ms` out of the trace — both `f64::max` folds, and
`f64::max` **returns the non-NaN operand**. Row 79 records clearing NaN twice through exactly those
instruments; this is why. The full 20 s run is row 79's fingerprint **verbatim**: packing **0.03798**,
rising **exactly +700% per halving**, peak centre **0.000000 m/s**, peak `|ω|` **0.00000**, `quiet true
after 1.188 s` — a heap of NaN reported as a settled heap. The reported peak speed even *falls* from
22.4 to 4.55 m/s as members go NaN, because the fold starts reading only the survivors.

**So every packing figure this module produces remains VOID**, and
`heap_validity_tests::a_settled_heap_is_made_of_numbers` now says so as a test that **fails by design**
rather than as a comment.

### ★★★ The general law this produced — the refinement ratio measures DIMENSION

Row 79's tell was never the packing *value*; it was the packing's *scaling*. Halving the cell multiplies
the occupied cell count by:

| ratio | the matter is | seen here |
|---|---|---|
| ~1 | a **point** | row 79's collapsed heap (constant 1 cell) |
| **~2** | a **curve** | **this heap: 2.0×, ten thin blades** |
| ~4 | a **surface** | — |
| ~8 | a **solid** | what a real bale must reach |

**A packing fraction is meaningless until the occupied set is volume-filling at the measurement scale.**
Ten blades read 2.0 — they are curves in a box, so "packing" is measuring the box, not the straw. A bale
must approach 8 above the blade diameter before its packing number means anything.

This is the cheap invariant that separates *a heap* from *a point* **without trusting any packing value**,
and it is not about straw: it applies to any occupancy measure of any matter — grains, foam, fibre,
debris, ejecta. `Settled::cells_vs_cell` exposes it, because until now a caller could not ask.

### Verified

**668/668 native** (one new test in the deploy gate), 32 skipped, `mod app` compiles, numbering gate
green, `cargo fmt --check` clean. `--fast` skips the 12 s falling-member test via `SLOW_FILTER`; the full
run does not, deliberately — an `#[ignore]`d test is an orphan (row 82), and this one guards the half of
the pile that works.

★ `PILE_CAP_S` is a **measurement** knob, not a physics one: it bounds how long a run may go before
reporting, and can only ever make `quiet` false, never true. It exists because this heap is ~47 million
steps at the default cap — 782 s of wall clock for one 10-blade run — and a measurement you cannot afford
to take is a measurement you do not have.


## 2026-09-15 — matter that moves without a velocity

`docs/72` queue item 2 asked for the pile's step-2 overlap to be *"explained by a measurement, not a
hypothesis"*. It is, and the answer is a general one about **derived state**, not about grass.

### The premise did not survive first contact with a measurement

The queue reads an overlap of **2.2 mm** off a step-2 acceleration by assuming `a = k·overlap` — spring
only — while this module's own header says `f_rep` "is dominated by its DAMPING term, not the spring". I
built `granular::contact_terms` to settle which, as ONE implementation (`contact_accel` is now
`contact_terms(..).total()`, so a diagnostic cannot disagree with the law it diagnoses).

**My hypothesis was wrong and the queue's method was right.** At step 2 the damping share is **0.0%** —
`v_n = 2.7e-19`, the contact is static — and the spring-only inference is **exact, ratio 1.00×**.

What did not survive is the queue's *input*. Measured at HEAD:

| | `docs/72` item 2 | measured today |
|---|---|---|
| step-1 `\|v\|` | 8.98e-6 | **4.186e-6** |
| step-2 `\|v\|` | **7.32** | **1.879e-2** |
| implied overlap | 2.2 mm | **6.4 µm** |

The queue's own two numbers are not consistent with each other either: at the `dt` it names (4.27e-7,
which matches today exactly) one step of gravity is 4.19e-6, not the 8.98e-6 it calls "exactly one step
of gravity". Those figures came from different eras and were never re-measured together.

### Where a 6.4 µm overlap comes from when gravity can only move 1.8e-12 m

One step of gravity from rest moves a member `1.8e-12 m`. The overlap that appeared is `6.4e-6 m` —
**3.6 million times more**. So it was not made by motion. Measuring translation against shape change:

> **step 1: max polyline point 5.9152e-1 m · max centre 5.3784e-4 m · shape/translation 1100×**

A point on a **0.35 m** blade moved **0.59 m**. Four explanations died to measurement before the cause:
the polyline is not re-segmented (point counts identical), the relaxation **is** idempotent (verified),
the release's and the step's weight-per-length **are** equal (`ratio 1.000000`), and the mover was
already active (not a forkful arriving). The geometry dump ended it: base fixed, `axis` and `normal`
unchanged, and the **tip flipped from `y = +0.342` to `y = −0.250`**.

### The cause: one question, two answers, opposite signs

"What shape does this member take under its own weight" was asked in two places:

| | called from | load passed to `Chain` |
|---|---|---|
| `relax_flex_under` | the **release** | `+w_transverse` |
| `relax_flex` | **every step** | `−weight_per_m · mag` |

Same `bend_dir`, opposite sign. On a horizontal blade: `relax_flex` puts the tip at **y = −0.295767**,
`relax_flex_under` at **y = +0.295767** — exactly equal and opposite, `0.59153 m` apart, matching the
`0.59152 m` measured in the live heap to five digits. **The release arched every member upward against
its own weight**, and step 1 bent it back down.

★★ **That is why row 79's eleventh hypothesis failed.** *"Releasing members already bent does NOT fix
it"* — of course not. It bent them **the wrong way**.

### The general law (`docs/46` row 84), which is the point

- **Matter that moves without a velocity is invisible.** 0.59 m in a 4.27e-7 s step is an effective
  `1.4e6 m/s` that no contact mediates, no impulse carries and no energy term accounts for — because it
  is a change of *derived state*, not of position. **Any** body whose configuration is derived — a flex
  chain, a de-resolved `LayeredBody`, an assembly rule, an LOD swap — does this the moment placement and
  stepping derive it differently.
- **The state a body is PLACED in must be the state the stepper would produce from it.** Row 81 is the
  same rule broken in a different module (a GPU release that births overlapping grains). Two modules, two
  mechanisms, one law.
- **A magnitude cannot catch a sign.** `tip_sag_m` returns `((x−L)² + y²).sqrt()`, so a blade arching up
  over its own weight reports *exactly* the same sag as one drooping down — and the module's sag test
  passed throughout. Any derived quantity guarded only by `|x| > k` is blind to the error that inverts it.

### Verified

`relax_flex` now **delegates** to `relax_flex_under` — one implementation — and the sign is corrected
there. New asserts: a member must sag **downward** (a *direction*, which is what no existing assert
tested), and the two entry points must agree (kept as a ratchet, and honest about being trivially true
while they are one function).

| | before | after |
|---|---|---|
| step-1 shape/translation | **1100×** | **1.000×** (pure translation) |
| step-2 `\|v\|max` | 1.879e-2 | **8.372e-6** |
| step-3 `\|v\|max` | 3.469e-2 | **1.256e-5** |
| hardest contact, steps 1–3 | 4↔9, \|a\| 4.4e4 | **none, \|a\| 0.0** |

Those are `1×, 2×, 3× g·dt` to **ratio 1.000006** — free fall from rest. **There is no step-2 event.**

**667/667 native** (660 + 7 new), 31 skipped, `mod app` compiles, numbering gate green. ★ Honest caveat:
the heap's own settle tests are `#[ignore]`d and take ~47 M steps, so a green suite does **not** show the
heap settles — what is verified is the opening steps and the law. Every packing number this module has
produced was taken with members released in the wrong shape, which is one more reason they are void
(row 79).


## 2026-09-15 — scene D has never measured an angle of repose; it has been timing an explosion

`docs/46` row 81 asked whether the GPU grain path's 0.2° repose was a real physics failure or a diluted
fit. **It is neither, and the answer arrived in two halves — the cheaper half first.**

### Half one: bound the instrument, with no GPU at all

Feed `repose_angle` geometry whose answer is known in advance. It recovers a 30° cone as **28.89°**, so
it works. Dilution is real and brutal — **one** stray grain at 25 m costs about 22° — but it has a
**floor near 5°**, because the fit still spans the cone's 3.34 m drop. Scene D reports 0.1–0.4°, an order
of magnitude *below* that floor. So dilution was never a sufficient explanation.

The falsification run was the diagnostic one: flatten the synthetic cone to 0.05 m and the diluted fit
reads **0.08°** — scene D's exact band. A real cone cannot get there; a flat configuration lands there
immediately.

### Half two: look at the geometry

| | measured |
|---|---|
| settled height | **0.56 m = 0.6 of ONE GRAIN** |
| grains stacked on another | **0 of 117** |
| radial spread | r50 **22.5 m**, r90 **103.5 m**, rmax **376.5 m** |

From a column of radius 2 m. Most grains end up outside `repose_angle`'s own 30 m window.

### The cause: the release births overlapping grains

`column()` lays a lattice of spacing `s = 1.0 m` while a grain's contact diameter is `2·PART_HALF =
1.0 m` — **exactly touching, zero margin** — and then displaces each grain by up to `±0.1·s` per axis
"so it packs randomly and can flow". Any inward displacement is therefore an overlap. Measured:
**113 of 6786 pairs overlap at `t = 0`, worst 0.1605 m — 16% of a grain.**

The contact spring answers on step 1. **Energy reaches +638% of E₀ with `vmax = 56 m/s`, from rest.** The
arithmetic closes: `k·overlap·dt = 5e5 × 0.1605 × 1.04e-3 = 84 m/s` predicted against **56 measured**,
lower as damping and opposing neighbours moderate it. Everything after is the debris arc — which is why
the "settled" state is 0.6 of a grain tall and a quarter-kilometre wide.

This is `docs/46` row 79's lesson in a second module: *the release must guarantee no overlap at `t = 0`.*
`pile` learned it and got an invariant; `column()` never had one. Same disease, two code paths.

### And the opposite release fails the opposite way

Remove the disorder (`jf = 0`, the only value this lattice admits) and the column **never collapses**:
height 8.00 m, 89% stacked, `rmax 2.0 m`, `vmax 0.03`. A perfect crystal has no symmetry to break, and at
exactly touch the overlap is zero, so there is no normal force and hence no friction either. It reports
0.0°. **The jitter exists precisely to prevent that.** The scene is trapped between a detonation and a
pillar, and both land in the same small-number band — which no assertion could distinguish.

### ★★★ With a valid release the model is fine, and that is the consequential part

Widen the lattice so the disorder fits (0 overlapping pairs) and a real cone forms — height 2.7 m, ~35%
stacked, `rmax 4.5 m`, energy strictly falling:

| μ | 0.55 dirt | 0.60 granite | 0.67 sand | 0.70 basalt | 0.84 gravel |
|---|---|---|---|---|---|
| **emergent** | 35.3° | 36.9° | 32.5° | 31.9° | 40.8° |
| real friction angle | 30° | 45° | 34° | 45° | 40° |

Comparable, and every one inside the scene's own 12–42° band — it would **pass**.

**So `docs/45`'s standing explanation — spherical parcels roll, therefore they under-predict, therefore
terrain-vs-grain agreement is BLOCKED on rolling resistance (`docs/45:186`) — was fitted to a number
produced by an invalid initial condition, and must be re-examined.** Not refuted outright: docs/45 may
carry other evidence, and these angles do **not** order with μ, though at 63 grains that may be sampling
noise rather than physics and needs a convergence test before anyone concludes.

### Not fixed, deliberately — and what landed instead

The repair is a choice about the scene's initial packing density, and **the answer moves with it**:
`s=1.2, jf=0.05` → 41.5°; `s=1.3, jf=0.10` → 35.3°; grain count 117 → 72 → 63. What the scene measures is
a modelling decision, which `docs/72` §2 reserves for Robin. So the defect is written down executably
instead:

- `release_invariant_tests::the_released_column_has_no_overlapping_pair` — `#[ignore]`d and **failing by
  design**, carrying the measured overlap in its message.
- **`D-E`, a new energy check on scene D** (`docs/46` **row 83**) — fails on arrival. Scene I is this
  tool's "FUDGE DETECTOR" and guards **its own configuration only**; scene D ran its whole life with no
  energy check, which is exactly how a detonating scene kept reporting a reasonable-looking number. A
  conservation law checked in one scene is a spot check, not a law.
- `repose_instrument_tests` — five tests that give `repose_angle` its **first test of any kind**. It has
  been reporting numbers into a gate since it was written, against nothing.

### Verified

`scripts/gpu-gate.sh` **GREEN** with three declared failures (`D` 1/1, `F5b` 3/3, `D-E` 1/1), 28 check ids,
30 PASS / 5 FAIL, on the RTX 5060 Ti. ★ The gate earned itself here: when `D-E` was added it reported
**GATE RED — an UNDECLARED check failed**, which is precisely the job. It also caught a mistake I made
adding it — printing a new column-0 check *between* scene D's header and its indented verdict silently
re-attributed that verdict, and the gate surfaced it as `D DECLARED BUT NOT FOUND`. Attribution is
positional; keep a check's output contiguous. Grader self-test 7/7. Engine untouched: 660/660 native.


## 2026-09-15 — something runs gpu-verify now, and it does not grade itself green

`tools/gpu-verify` is the only thing that checks the GPU granular path's *physics* on real hardware,
and **nothing ran it.** `docs/72` queue item 1 recorded `grep gpu-verify scripts/` returning 0 hits.
`scripts/gpu-gate.sh` is the runner.

### The expectation I stated before the run was wrong, which is the point

I predicted, in writing, before running it: *adapter = RTX 5060 Ti, F5b FAIL (row 80), every other
check PASS, exit 1.* The tool reports **4 failures, not 1**:

- **F5b ×3** — one per target restitution (e = 0.2, 0.4, 0.6); its `failures` increment sits inside the
  loop. Row 80, as expected.
- **Scene D, emergent angle of repose** — a *second, unrelated* declared failure I had not predicted.
  Measured repose is **0.1°–0.4°** against real friction angles of 30–45°.

Two failures wearing one number. `docs/72` §3.6 says state the expectation before the run; this is what
that buys — a wrong prediction is diagnostic, and without it "4 failed" would have read as "the known
one failed" and scene D would have stayed invisible behind row 80.

### So the gate grades, it does not just run

A permanently-red gate is one nobody reads, and a new failure hiding behind a known one is the exact
failure mode. `gpu-gate.sh` therefore asks **"did it fail in precisely the ways we have declared, and in
no other way"**. The manifest carries a check id, an expected failing-line count, and a written reason
citing where the defect is analysed — an IOU with an address (Law V), not permission to be broken. Four
distinct exit codes, because "it went red" is not one fact: `0` steady state · `1` an **undeclared**
failure (a regression) · `2` a **declared** failure now PASSES, so the manifest is stale and a human must
decide · `3` harness failure. The expected failing-line *count* is recorded so that 3-of-3 becoming
1-of-3 is reported rather than absorbed — that number moving is a physics change even when the verdict
does not move.

### The adversarial pass refuted my own account of scene D, and that is the physics finding

I was about to record scene D as *"a known deficiency: continuum parcels roll like marbles, fix with
rolling resistance"*. A refuter agent (`.claude/agents/integrity-refuter.md`) took that apart:

- **The two sources are one.** That explanation originates in the tool's own comment
  (`main.rs:1026-1029`). `docs/45:129-130` **quotes that comment** rather than corroborating it. Nothing
  has measured it.
- ★ **The magnitude refutes it as a complete account.** Scene D drops **117 grains** of 1 m diameter
  (`main.rs:1042`). A 30° cone of that volume is `r = 5.8 m, h = 3.3 m`; 0.2° over the same footprint is
  `h = 0.02 m` — **below one grain radius**. That is *no heap formed*, not *a shallower heap*. Rolling
  spheres are the textbook explanation for 20–25°, nowhere near 0.2°.
- **An instrument path nobody excluded.** `repose_angle` (`main.rs:469-506`) least-squares fits ring
  maxima out to the **outermost occupied bin** (r up to 30 m), so a few grains at rest far from the pile
  flatten the reported angle whatever the heap does — and scene E's own line (`spread 33.1 m`) shows
  grains do settle tens of metres out. Row 79's pattern exactly: *every instrument hid it*.
- **I mis-cited the doc.** I had `docs/45` forbidding a "fix" to the *acceptance criterion*; it forbids
  fixing **the terrain** to match the grains, and calls the agreement test the *correct* criterion. The
  string I quoted is not in the repo. That is the failure this role exists to catch, and it caught mine.

It also found that **row 80 already carries the F5b numbers verbatim**, so opening a row for those would
have duplicated. All of this is now `docs/46` **row 81**, with the separation experiment named: refit over
the connected heap only, and print the ratio between successive bin widths (§3.9) before proposing physics.

Two stale statements in the tool surfaced and are **left alone deliberately** — this change adds no engine
code — but are recorded here so the next reader is not misled: `main.rs:755-768` still declares F5b's
verdict untrustworthy because "the ζ bisection … SATURATES at its 50.0 ceiling … `e = 18.3`", which the
current run contradicts (ζ 0.7312/0.3545/0.1809, no `e > 1`); and `main.rs:884` / `JOURNAL.md:7874` record
F6 over-predicting at "ratio ≈ 1.35" where this run measures **1.00**.

### The second refutation was of the gate itself, and it was a real defect

A refuter pointed at the gate's own source found that the **count-moved branch printed a notice and left
the exit code at 0** — so a declared failure going from 3 FAIL lines to 1 would print `!! NOTICE` and then
`GATE GREEN`, exit 0. The manifest comment four lines above says that number moving "is a physics change
even when the verdict does not move", recorded "so that a PARTIAL change … is reported rather than
silently absorbed". An unattended runner reads only `$?`. **It was reproducing, inside the gate, the exact
trap the gate's own header cites** (`CLAUDE.md` rule 3: a gate that reports a failure and exits 0 is worse
than no gate). And the six fixtures did not cover it — the grader's subtlest path was its only ungraded
one, which is why it shipped.

Fixed: a moved count now exits 2, there is a seventh fixture for it, and the exit code is chosen once by
explicit precedence (regression `1` > vanished check `3` > stale or moved declaration `2`) instead of by
sequential assignment, which could let a stale declaration overwrite the "someone deleted the inconvenient
check" alarm.

### The 2070 enumerates first, measured

`docs/46` **row 82**: none of the seven tools under `tools/` has an automated caller, and the mechanism is
structural — all four Rust tools carry their own `[workspace]` table (deliberate, for wasm feature
isolation) while the root lists `members = ["crates/engine"]`, so `cargo test` at the root can never reach
them. `gpu-bh-verify`, `sph-verify` and `impact-run` take `request_adapter(HighPerformance)`, which cannot
discriminate between two *discrete* GPUs.

I was about to record that as "they silently run on an unknown card". Refuted: **each of them prints its
adapter.** The true defect is narrower and worse — **`sph-verify` acquires NINE adapters from nine fresh
instances and prints exactly one** (`run_gpu_steps` is called eight times and announces none).

And the thing worth knowing, now measured rather than inferred: `MESA_VK_DEVICE_SELECT=10de:2d04
vulkaninfo --summary` **reorders** enumeration and does **not** filter — three devices either way — so it
is invisible to `gpu-verify`'s count-based selector. The same measurement shows **GPU0 is the RTX 2070 by
default**, so a first-match selector runs on the 2070, not the card the physics ships against.

### Where it runs, and where it deliberately does not

**Not in `scripts/test.sh`.** `.github/workflows/ci.yml:58` runs `test.sh` on `ubuntu-latest`; there are
no self-hosted or GPU runners, so wiring it there would put a GPU requirement into CI where it could
only ever fail for want of hardware. It is a local script, on a box with the card.

★ **`docs/72` item 1 named the wrong environment variable** and is corrected in this change. It said
gpu-verify *"needs the 5060 Ti (`MESA_VK_DEVICE_SELECT=10de:2d04`)"*. gpu-verify never reads that; it
reads `GPU_VERIFY_ADAPTER` (`tools/gpu-verify/src/main.rs:221`), and the `"5060"` default in
`tools/gpu-verify/.cargo/config.toml` applies **only when launched through cargo** — which a gate
invoking it by `--manifest-path` from the repo root does not get, because cargo reads config from the
CWD upward, not from the manifest. The gate sets it explicitly and prints the adapter line it got.

### Verified — by making every branch fail

`scripts/gpu-gate.sh --selftest` grades six crafted fixtures with no GPU required, so the *grader* is
checked on every run rather than once by hand:

| fixture | wanted |
|---|---|
| steady state (declared failures failing) | 0 |
| an undeclared check fails | 1 |
| a declared check now passes | 2 |
| a log with no PASS/FAIL lines at all | 3 |
| a declared check renamed or deleted | 3 |
| ★ the **real** baseline log, manifest emptied | 1 |

The last is the negative control on real data — without it every fixture is one I wrote to match a
parser I wrote. The timeout path was then broken deliberately (`GPU_GATE_TIMEOUT_S=1`): exit 3, and
★ **worth noting what that caught** — at 1 s the log held five PASS lines and *zero* FAIL lines, which a
naive grader would have called green. Truncation reads as success unless something checks for it.

Real run: **GATE GREEN, 65.7 s wall**, `adapter: NVIDIA GeForce RTX 5060 Ti (DiscreteGpu, 580.178.04)`,
27 check ids, 30 PASS lines, 4 FAIL lines, all four declared. The 600 s timeout is 9× the measured run,
not a round number — row 80 records this tool hanging until killed at 600 s.

**Native suite unchanged: 660/660, 31 skipped, `mod app` compiles for wasm32.** This change adds no
engine code; it only makes an existing verifier reachable.


## 2026-09-14 — the gate is built, and I am not trusting its verdict

`gpu-verify` gains **F5b**: set `c_normal_damp` from a no-tension ζ — the same call the native path makes
— and measure what the shader gives back. That is the test rows 42 and 80 asked for, and it is the right
shape.

**Its verdict is not yet trustworthy, and the tool says so in its own comment.** It reports FAIL, but for
the wrong reason: ζ saturates at its 50.0 ceiling for all three targets, and the GPU then returns
`e = 18.3`. An `e > 1` is energy gain, not a restitution.

The cause is a defect I introduced two edits earlier. The first version of the bisection had an unbounded
inner loop and the harness was killed at 600 s; I added a step cap of four contact durations, which is
generous for an underdamped contact and far too short for an overdamped one. Every probe truncates early,
reads "still too bouncy", and the search runs to the ceiling. **The fix is to reuse
`granular::zeta_for_no_tension_restitution`'s own convergence criterion rather than a fixed step count.**

### What it establishes anyway

F5 has always asserted only `e > 0.1` — it never compares the result against what was *asked for*. So the
two paths could disagree by any amount and F5 would pass. That gap is real, it is what F5b is built to
close, and the structure to close it now exists.

★ I could have reported "the gate fails, confirming row 80" and it would have read as success. It would
also have been a measurement of my own broken calibration — the same error as the NaN check that used
`f64::max`, and the fabricated ledger quote the verifier caught this morning. **A failing gate is only
evidence if you know why it failed.**

**Verified.** 660/660 native, 31 skipped. The shader is unchanged.

## 2026-09-14 — the GPU clamp: specified, not attempted

Asked to fix the GPU contact clamp, I read the shader first. **There is nothing to clamp.**

The native law clamps the *total* normal force — `(k·overlap − c·v_n).max(0.0)` — so the dashpot may
reduce the push but never pull. On the GPU, `f_rep` (`particle_step.wgsl:184`) is spring-only, and
`c_normal_damp` enters **only** as the implicit tensor coefficient `g = θ²·dt²·k + θ·dt·c` at `:204`. The
damping is distributed through the implicit solve; `max(0, ·)` has no expression to act on.

So this is a solver-structure change, and the three available routes are **not** equivalent:

- **(a) Gate the damping term of `g` on approach** (`v_n < 0`) as well as overlap. Closest to the intent,
  but it is a *third* behaviour rather than the native one, and needs its own calibration.
- **(b) Move damping into the explicit force with the native clamp**, dropping it from `g`. Exactly one
  law — but it surrenders the implicit stabilisation that lets the GPU take its timestep, so
  `substep::stable_dt_s` must be re-derived for an explicit damper.
- **(c) Calibrate ζ per path** from each path's own end rule. Two answers with a declared reason, which
  Law II permits only when the difference is *physical* — and here it is not. It is an artefact of how
  each solver ends a contact.

### Why I specified it instead of doing it

I am near the end of this session's context, which is precisely the condition under which I made things
worse four times this fortnight: the shape-teleport fix, the release-bend fix, the `K`-inversion suspect,
and the units suspect. Each was plausible, each was applied before it was measured, and each cost a run
plus the reasoning around it.

**The ordering this needs is: the gate first, then the choice, then the change.** Row 42 asked for a test
that measures the GPU's realised restitution against the catalogued one, and the investigation has already
established the method — an f32 replica converges to the analytic textbook value (0.7289 vs 0.72925) and
the real 5060 Ti agrees with the replica (0.636 vs 0.6363). That harness is a short step from
`tools/gpu-verify`. Without it, any of (a)/(b)/(c) is an unverifiable change to a path no scene currently
exercises.

Row 80 now carries all of that, so the next session starts from the specification rather than from the
symptom.

**Verified.** 660/660 native, 31 skipped. No shader changed.

## 2026-09-14 — four ledger investigations in parallel, each adversarially verified

Robin asked to keep working the list with subagents. Four independent ledger items went to a workflow —
each investigated, then re-checked by a second agent told to try to refute it. Every finding below
survived that, and the refutations it produced were as useful as the confirmations.

### ★★★ Row 80 (new): the GPU and the native path bounce differently from the same number

`granular::damping_for_restitution` calibrates ζ by inverting the **no-tension** response, because the
native `contact_accel` clamps the normal force with `.max(0.0)` — the dashpot cannot pull. **The shader
has no such clamp**, so it runs the full half-cycle and delivers the **textbook**
`e = exp(−ζπ/√(1−ζ²))`. Same ζ, same material, two different contact-end rules, two different bounces.

Confirmed three independent ways: derived analytically from the shader, reproduced in an f32 replica
(**0.6363**), and run on the real 5060 Ti (**0.636**). That is precisely what the old row 42 asked —
*does a catalogued restitution survive the GPU's implicit solve?* — and the answer is **no**.

★ Latent today: `GpuProbe::probe_params` is the only setter of `c_normal_damp` and no scene drives
`GpuParticles`. It goes live the moment one does.

### Row 63 follow-up: the nine are named

`basalt` 0.4, `clay` 0.08, `concrete` 0.4, `dirt` 0.1, `gunmetal` 0.4, `nickel` 0.6, `oak` 0.55,
`peridotite` 0.5, `sandstone` 0.3. Each carries an explicit note that no citation in the entry has ever
mentioned restitution, and each declares `restitution_at_ms: null` rather than omitting it — **the gap is
declared, not hidden.**

**Sandstone's source exists and is closed**, not missing: Asteriou & Tsiambaos (2018) IJRMMS 106:41-50,
Unpaywall `oa_status 'closed'`, no repository copy. Cited in notes only, because no number could be read
from it. A further nine entries carry `restitution: 0.0` as a declared placeholder (seven gases plus
water and crude oil) meaning *a parcel of this does not bounce*.

### The other two

**Row 40's 38.8× damping regression is real** — every digit reproduced against the shipped crate by an
independently written probe. **The unwired-properties gate is sound**: 23 declared, all genuinely unread,
verified by an independent re-implementation that agreed exactly (`UNDECLARED+UNREAD: []`,
`DECLARED BUT READ: []`).

### ★★ And the verifiers earned their keep

One investigation quoted the ledger as saying *"32 of 32"*. The verifier grepped: that string appears
nowhere in the repo — row 63 says "27 OF 32 WERE TYPED", "Only 5 of 32". **A fabricated quotation,
caught before it could enter the record.** The data shape it described was right; the citation was
invented. That is exactly the failure mode an adversarial second pass exists for, and it is the same
class of error I have made repeatedly this fortnight by reasoning past a number I had not read.

**Verified.** 660/660 native, 31 skipped.

## 2026-09-14 — the axial moment is torsion: a law, and a 1000x improvement that is not a fix

**The decision, stated rather than slipped in.** A contact's moment about a slender member splits in two:

- **Perpendicular to its axis** — it TUMBLES. `I ≈ 4.5e-6 kg·m²`, ordinary rigid-body rotation, passes
  through untouched.
- **About its own axis** — it TWISTS. A ribbon 3 mm wide has `I_axial = 3.4e-10 kg·m²`, four orders
  below, and treating that as a free rigid-body degree of freedom produced **6.6e5 rad/s in one step**.
  A real blade does not spin up about its length when pushed sideways; the moment is carried
  **elastically**, which `relax_flex_under` now does with the same force.

★★ **This is a declared specialisation, not a clamp**, and it is falsifiable in both directions. The test
asserts that the perpendicular moment is preserved — measured to **7.4e-5**, the residual being free
precession, which is why the tolerance is 1e-3 and not 1e-9: demanding exactness would be demanding the
absence of other physics. And that the axial moment produces **exactly zero** spin. A change that killed
the tumble as well would also stop the explosion, and would be wrong.

### Measured on the heap

| | before | after |
|---|---|---|
| `\|Δω\|` | 6.60e5 rad/s | **6.41e2 rad/s** |
| survives | 0.03 s | **66 s** |

**A 1000× reduction — and it still fails.** The raw neighbour torque is `(6840, −549, 4.45) N·m` against
a weight-moment of 7.6e-4. So an enormous *acceleration* is still being produced upstream; the torsion law
stopped it being multiplied by three billion, but it is now routed through the perpendicular channel
instead.

The law is right and it was not the whole story. That is worth landing on its own terms — it is the first
change in this entire hunt that moved the number, and by three orders.

### On screenshots, since Robin asked

**Nothing new to show, and that is the honest answer.** The last gallery publish was 2026-08-24 — the
Galway solstice pair and the tilt shots. Everything since (bending, rotational contact, the air, the NaN
hunt) lives in `pile`, which has no renderer surface; `Terra` and the orbit scene are visually unchanged.
Publishing now would produce the same pictures with a newer build hash, which is precisely the kind of
false progress signal this fortnight has been full of.

**Verified.** 660/660 native, 31 skipped, `mod app` clean for wasm32.

## 2026-09-14 — contact forces now bend the member, and the force is doing two jobs at once

`Rod::relax_flex_under` takes `(arclength, force)` loads and relaxes the member's shape under them as
well as its own weight — the physically right answer to the pile's NaN, since a real blade pushed
sideways bends rather than spinning to 6.6e5 rad/s.

**Verified against the analytic cantilever** `δ = P·L³/(3·EI)`, in the small-deflection regime where an
independent closed form exists:

| segments | vs analytic |
|---|---|
| 8 | +8.98% |
| 16 | +4.59% |
| 32 | +2.32% |
| 64 | **+1.16%** |

Halving per doubling — first order, matching `flexure::Chain`'s own convergence. ★ The first version of
this test asserted a 5% tolerance at 8 segments and failed at 8.98%. **Tuning that tolerance would have
been asserting the discretisation**; measuring the convergence instead showed the shape was right and 8
segments simply coarse. The test now asserts the convergence, which is the claim that actually matters.

### ★★★ And the pile is bit-identical

`|Δω| 6.6035788802e5`, same torque, same everything, to every digit.

Of course it is: **bending was added as a channel and nothing was taken away.** The same contact force now
bends the member *and* spins it as a rigid body. A force cannot do both jobs in full — the energy is
double-counted, and the runaway is untouched.

### What is left, and why I stopped here

The remaining question is a modelling decision: **which part of a contact's moment is carried elastically,
and which part rotates the body?** For a ribbon whose axial moment is four orders below the others, the
physical answer is that a transverse force at an off-axis point bends it — the axial spin is not a
rigid-body degree of freedom worth having. Removing the shape's share from `ang_vel`'s share is the fix.

That deserves its own statement and its own test, not a hurried subtraction at the end of a session. What
ships is the mechanism, proven on its own terms, and an exact description of what it does not yet do.

★ Ten hypotheses have now been refuted on this one NaN. The ones that cost the most were the ones I acted
on before measuring; the ones that cost the least were the ones a single assert or a single table settled.

**Verified.** 659/659 native, 31 skipped, `mod app` clean for wasm32.

## 2026-09-14 — the torque is not a units bug: it is bending meeting a rigid body

Asked to fix the torque, I checked the units first instead of editing the line. **They are correct.**
`a_n` is per-mass (m/s²), `× member_mass` is a force, `arm × force` is N·m, and `ang_vel_from_impulse`
takes N·m·s. Ninth hypothesis refuted, and this one by reading rather than by a 400-second run.

So the 581 N·m torque is *legitimate given the acceleration*. The fault is the loop it sits in, and one
table names it:

| contact | arm_perp = radius (5.4e-4 m) | arm_perp = 0.175 m |
|---|---|---|
| a_n = 1e2 m/s² | 0.0 m/s tip | 1.7 m/s |
| a_n = 1e3 m/s² | 0.1 m/s | 16.9 m/s |
| a_n = 1e4 m/s² | **0.5 m/s** | **169.2 m/s** |

`I_axial` is **3.4e-10 kg·m²**. With a straight capsule the contact arm perpendicular to the axis is just
the radius, and even a violent contact produces a harmless spin — **which is exactly why the pile was
stable before row 76.** Once members bend, their polyline swings up to a half-length off their own axis,
the arm grows **325×**, and an ordinary contact produces a 169 m/s tip. That raises the point velocity,
which raises the damping force `c·v_n`, which raises the spin.

**A runaway seeded by geometry, not by a wrong line.** My earlier `ω·dt` stability check assumed
`arm = radius`, which is why it declared the axial mode comfortably stable.

### This is a modelling decision and I am not making it as a patch

A real grass blade pushed sideways at one point does not spin to 6.6e5 rad/s. It **bends**, and its
contact is spread over an area rather than concentrated at a point on a rigid axis. The model has a body
that bends for *drawing* and is rigid for *responding*, and that contradiction is what exploded.

Candidates, in order of honesty:

1. **Let the contact force bend the member** — row 77's open half. The energy goes into shape, which is
   what the matter actually does.
2. **Resolve contact per SEGMENT of the chain**, so each arm is a segment's own short offset rather than a
   half-length from the body centre.
3. **Treat the axial rotational mode implicitly**, since it is the stiff one.

★ What I will not do is clamp the torque or inflate `I_axial`. Both are Law V fudges, both would make the
symptom disappear, and both would hide a real disagreement between a rigid-body model and a body that is
not rigid. The explosion is the model telling the truth about its own assumption.

**Verified.** 658/658 native, 31 skipped, `mod app` clean for wasm32. No physics changed.

## 2026-09-14 — found: the neighbour torque, through the one path no assert covered

```
|Δω| 6.60e5 rad/s (tip 1.16e5 m/s) in ONE step
τ (-61.9, 17.2, 581.4) N·m
I (3.44e-10, 4.55e-6, 4.55e-6)
```

A torque of **581 N·m on a 0.445 gram blade** — **760,000× its own weight-moment** of 7.6e-4 N·m. Not an
overshoot; a category error. The amplifier is beside it in the same line: the axial moment is four orders
below the other two, so `I⁻¹ ≈ 2.9e9`. The arithmetic closes exactly — `τ·dt/I_axial = 7.2e5` against
6.6e5 measured.

The suspect is `torque += arm.cross(a_n * member_mass)`: `contact_accel` returns a **per-mass**
acceleration, so multiplying by mass to recover a force is right in principle and must be checked against
its own units — a factor loose there is multiplied by three billion.

### ★★★ Four hypotheses died because my asserts were in the wrong places

Each wrong placement taught the next, and all three lessons are general:

1. **The per-term bound passed while the SUM was the concern.** A member overlapping many neighbours
   accumulates; every contribution can be legal and the total illegal. *Assert the accumulator, not the
   contribution.*
2. **The floor impulse bound read `< 1.0 N·s` — a round number.** For a 0.445 g member that permits
   `Δv = 2247 m/s` in a single step. **The assert meant to catch the explosion was letting it through**,
   and it sent me off to investigate `ang_vel` and summed accelerations, both innocent. *A bound needs a
   physical scale, not a tidy one* — `m·10 m/s` here.
3. **The `ang_vel` assert covered `apply_impulse_at`, the FLOOR's path**, while the neighbour torque
   reaches `ang_vel_from_impulse` directly in `step_one_rod`. *Guarding one of two paths into the same
   state is the same error as asserting a term and not a sum.*

I have now written "put the assert where the quantity is formed" four times. The refinement it needed:
**find every place the quantity is formed, bound it by physics rather than by a round number, and assert
the total as well as the parts.**

### What ships

All four asserts: per-term acceleration, summed acceleration, floor impulse with a physical bound, and
both spin paths. No physics changed — the fix is the next commit, and it is now a narrow one.

**Verified.** 658/658 native, 31 skipped, `mod app` clean for wasm32.

## 2026-09-14 — the assert at the source, and what it named in one run

Put where the quantity is formed, the assert fired on **step 2** and settled in a single run what seven
hypotheses had not.

```
t = 8.5e-7 s · |a| 1.06e10 m/s² · members 27<->238
gap 7.55e-4 m (touch 1.08e-3)  ->  30% penetration, no teleport
va (19763, -0.197, -12733) m/s
vb (63326,  1.83, -150772) m/s
```

### What it ruled out, immediately

**The overlap is modest** — 30% of touch, so nothing had teleported through anything. And **the spring
cannot be the source**: `k·overlap` = 6.8e9 × 3.2e-4 = **2.2e6 m/s², about 4800× less than the 1.06e10
observed.**

**The timestep is ruled out properly this time**, on the configuration that actually fails rather than one
rod on a floor: `ω·dt` is **0.022 axial, 0.061 tumble, 0.035 translational** — all comfortably stable.

### What it showed

The contact-point velocities are already **~10⁵ m/s at step 2**, and their *components* are the tell:
`y` is 0.2–1.8 while `x` and `z` are 10⁴–10⁵. Gravity acts on y, so a translating member would be
y-dominant. This is `vel + ω × r` with an enormous `ω` — **rotation**.

So the neighbour contact is the **amplifier, not the cause**: the damping term `c·v_n` is linear in a point
velocity that a spin has already made astronomical, and each step feeds the next.

### The question is now narrow

**What produces a large `ω` on step one, from rest?** One candidate remains: the floor's
`apply_impulse_at` does `ang_vel += I⁻¹(r × J)`, and the axial moment is **3.4e-10 kg·m²** — so
`I⁻¹ ≈ 2.9e9`, and any impulse with a moment arm about the member's own axis is multiplied by three
billion. That is row 73's surface arm meeting row 72's impulse distribution, which is exactly when this
began.

The next probe is the same one line, moved one call earlier: assert on `ang_vel` inside
`apply_impulse_at`, and read step one.

★ Three placements of the same assert have now each cracked a problem that reasoning did not:
finiteness in the step loop, magnitude at the floor impulse, and magnitude at `contact_accel`. **Put the
assert where the quantity is formed.** I have written that sentence three times this week and acted on it
once.

**Verified.** 658/658 native, 31 skipped, `mod app` clean for wasm32. No physics changed.

## 2026-09-14 (last) — three more wrong guesses, and the gate that should replace guessing

I named `Rod::effective_mass_at`'s matrix inversion as the NaN's source. **Measured, it is innocent:**
`det(K) = 1.9e11`, entries ~5e3–9e3, perfectly conditioned.

The blow-up is in the *input*. `dv = hit.vel − v_foot` arrives as **(76806, 191467, 132526) m/s** — the
member was already travelling at ~250 km/s before the floor was ever consulted. **The source is the
neighbour contact**, not the floor constraint and not the inversion.

### ★★★ And then I guessed twice more, and made it worse both times

1. *"The shape snaps from straight to fully drooped in one step, teleporting matter through neighbours."*
   Plausible — a blade droops 99.7% of its length. Relaxed the shape once at release instead of every
   step. **`dv` went to 3.4e6 m/s.** Worse.
2. *"Then the bend must happen before the release's overlap rejection, so the invariant sees the real
   shape."* Also plausible, and a real defect in its own right. **`dv` went to 1.2e8 m/s.** Worse again.

Both reverted. That is four wrong hypotheses on the NaN itself and three more on its cause, and the
pattern is the same every time: **diagnosing from plausibility instead of from the first excessive
value.** The measurement was always one `debug_assert` away and I kept reaching past it.

### What ships

The two asserts. `step_one_rod` now checks member finiteness every step and the floor impulse's magnitude
at the point it is formed, reporting `dv`, the arm and `det(K)` — so the first failure names its own cause
instead of leaving it to be guessed.

They have already earned it: the first turned a week of hypotheses into one measured answer, and the
second refuted my stated cause in a single run.

**The next step is one line, and only that line:** instrument `contact_accel`'s output in the neighbour
loop, print the first acceleration above a sane bound with both member ids, their polyline closest points,
the overlap and `t` — and change no physics until it has been read.

★ The general rule from the whole fortnight, now earned three separate ways: **put the assert where the
quantity is formed, not where the symptom appears.** Every hour lost here went to reasoning about a number
I had not yet printed.

**Verified.** 658/658 native, 31 skipped, `mod app` clean for wasm32. No physics changed in this commit.

## 2026-09-14 (later still) — it was NaN, and every instrument I own returns the non-NaN operand

Robin asked how NaN is even possible in a Rust engine. It is not a JavaScript artefact: NaN is IEEE 754,
identical in Rust `f64`, C++ `double` and every GPU shader. `0/0`, `inf − inf`, `sqrt(−1)` all produce it,
and Rust propagates it silently rather than trapping. No language choice avoids it and no performance is
being lost to it.

**The heap is NaN.** A direct `is_finite` check — not through `min`/`max` — reports **10/10 members NaN at
rest**. A per-step assert catches the first at **t = 4.27e-6 s, one timestep**, with a centre already at
**3.3e16 m**. The first contact resolution produces an effectively infinite impulse.

### ★★★ Why it hid for a week

**`f64::min` and `f64::max` return the non-NaN operand.** Every aggregate in this module is a fold over one
of them:

- `peak_speed` — `fold(0.0, f64::max)` → reports **0.000000** for a heap of NaN
- `height_m` — same → a plausible height
- the envelope's bbox — same → and `NaN as i64` **saturates to 0** in Rust, so every member lands in cell
  (0,0,0): *that* is the one-cell envelope at every resolution, and the exact +700%-per-halving

So a NaN heap reports a zero peak speed, `quiet true`, a settled gauge and a tidy packing figure. It does
not look broken. It looks like an answer.

**And I tested for NaN twice, through those same instruments, and cleared it both times.** The second time
I wrote the check specifically *because* I knew `f64::max` returns the non-NaN operand — and then read
`height_m` and `peak_speed_ms`, both of which are folds over `f64::max`. I built the right check on the
wrong inputs and recorded "NOT NaN" in the ledger as a refuted hypothesis.

Everything downstream followed from that: the frozen heap, the four wrong hypotheses, the collapse-to-a-
point reading, the convergence sweep. All of it was NaN wearing the shape of a result.

### What is exonerated, and what is suspect

The **release is healthy** — bbox 0.36 × 0.79 × 0.37 m, closest pair 4.8 mm against a 1.08 mm touch
distance — so rows 74 and 60-step-C are cleared. The NaN arrives in the first *contact*, not the placement.

The suspect is the impulse, not the geometry. `Rod::effective_mass_at` inverts
`K = (1/m)I₃ − [r]ₓI⁻¹[r]ₓ`, and with an axial inertia of 3.4e-10 kg·m² that matrix is near-singular along
the member's own axis. `k.inverse()` on a near-singular matrix is exactly how a finite Δv becomes an
infinite impulse — and it was introduced in row 72, which is when this began.

### What ships

A per-step `debug_assert` on member finiteness — the gate that should have existed from the start, and
which found the true cause in one run after a week of hypotheses.

★ The general rule, and it is the most useful thing to come out of this fortnight: **an aggregate built
from `min`/`max` cannot detect the corruption it is aggregating.** If a simulation's health is judged by
folds, check the state directly, every step, or it will lie to you in the shape of a result.

**Verified.** 658/658 native, 31 skipped, `mod app` clean for wasm32.

## 2026-09-14 (later) — the heap is one cell wide: every packing number is void

Converging the packing against cell size was meant to decide whether 0.03798 meant anything. It decided
more than that.

| cell | vs blade dia | packing | change |
|---|---|---|---|
| 0.35000 m | 325× | 0.00007 | — |
| 0.17500 m | 163× | 0.00059 | **+700%** |
| 0.08750 m | 81× | 0.00475 | **+700%** |
| 0.04375 m | 41× | 0.03798 | **+700%** |
| 0.02187 m | 20× | 0.30386 | **+700%** |
| 0.01094 m | 10× | 1.00000 | clamped |

**Exactly +700% per halving is exactly ×8** — the pure `cell³` factor. That can only happen if the
occupied cell COUNT is constant. It is: **1 cell, at every resolution, down to 0.68 mm.**

Ten blades, each 0.35 m long, inside a volume smaller than a grain of sand. **The heap collapses to a
point.** There is no pile, and there never was one to measure.

### It explains every prior anomaly at once

- `contacting fraction 0.000` — coincident members have no meaningful closest approach.
- `quiet` almost immediately — nothing can move once collapsed.
- Packing identical to five figures across runs with materially different bending physics — the number
  depended only on `cell`, never on the configuration. I noted that identity as suspicious twice and drew
  the wrong conclusion from it both times.

### ★★★ What this costs

Every packing figure this module has produced is void: the 0.00074 baseline, the 0.03798 "improvement",
the comparison against loose hay, and row 60 step 1's convergence-with-member-count. Not wrong by a
factor — **measurements of a configuration that does not exist.** Some of those were quoted in this
journal as evidence.

The physics work they were measuring is not invalidated — the contact law, the rotational dynamics, the
air, the bending chain each have their own tests against independent references. What is invalidated is
every claim about *how a heap packs*.

### ★ The tell was arithmetic, and it was visible earlier

A quantity that changes by exactly the geometric factor of its own bin size is not measuring anything
about its subject. I had the sweep's first three rows before I looked at the ratio; the +700% column was
what made it undeniable. Recording that because "print the ratio between successive refinements" is
cheap, general, and would have caught this the first time a packing number was quoted.

**Row 79** names the next probe, and it is the same cheap kind that cracked row 78: print the members'
POSITIONS — bounding box and pairwise separations — at release, at first contact, and at rest, before
touching any physics. A collapse this total is likely one missing or inverted term. Row 74 is already
suspicious: the release's no-overlap invariant is checked at `t = 0` only.

**Verified.** 658/658 native, 31 skipped, `mod app` clean for wasm32.

## 2026-09-14 — the heap was never frozen: four wrong hypotheses and one counter

**`step_one_rod` was called 13,809,390 times with 0 skips.** One run, one counter, and row 78 dissolved.

The heap was never frozen. It **fell and settled in 0.589 s** — about 0.32 s falling at terminal speed
plus the 0.267 s the gauge requires to call a member supported — and `peak centre 0.000000 m/s` is exactly
what a settled heap should report. I had read a correct result as a catastrophic one for a week.

### Every anomaly was in an instrument

- **`contacting_fraction` tested `r.ends()`** — the straight AXIS — while contact has used the bent
  polyline since row 76. A blade drooping nearly a full length out of its own axis registered as touching
  nothing, which is where "contacting fraction 0.000" came from.
- **The envelope walked `r.ends()` too**, sampling empty space and missing the matter.
- **And the packing figure cannot see bending at all.** With both instruments corrected it still reads
  **0.03798, identical to five figures** — and that is not a bug: `flex_ei` is right (3.8645e-5) and
  **10/10 members are bent**. A bent blade and a straight one simply occupy the SAME cells at the current
  `cell_m`. `Settled::cell_m` has said so all along: *"the number without which the envelope is
  meaningless."*

So the packing number was never evidence about bending, in either direction. It cannot resolve a blade
0.54 mm thick on a cell about a hundred times that.

### ★★★ Four hypotheses, all refuted by measurement

NaN. The bend direction. The release gate. Frozen members. Every one wrong, and each cost a 400-second run
plus the reasoning around it. **Counting the calls would have refuted three of them on day one**, and it
is the cheapest thing I could have done — I reached for explanations before asking whether the code
executed.

That is the sharper form of a lesson this ledger keeps recording. The instruments have been wrong more
often than the physics all month; what is new here is that the *diagnosis* was wrong too, four times, while
a one-line counter sat unasked.

### What to do with the packing figure

Nothing, until it can see what it is being asked about. Re-measure the envelope at a cell small enough to
resolve a blade's diameter, and **converge it** — report packing against cell size until it stops moving,
the same treatment `substep` gave the timestep. Any packing claim before that is a claim about `cell_m`.

**Verified.** 658/658 native, 31 skipped, `mod app` clean for wasm32.

## 2026-09-10 — gravity decides which way a blade sags; the heap is still frozen

**Row 77 closed.** `relax_flex` handed `Chain` a body-frame constant and `polyline` laid the result out
along `normal` — the seeded roll — so a member drooped sideways or upward depending on a random number.
Now gravity is projected into the plane across the member's axis (an axial component stretches a body, it
does not bend it) and `Flex::bend_dir` stores that direction.

Measured across twelve rolls: **every one sags −0.296 m**, identical and downward. Before, half the range
sagged UP, to +0.296 m at 180°.

★ A sign error surfaced on the way and the sweep caught it instantly: `Chain` works in a 2D plane whose +y
is up, so its angles come out negative for a sag, while `bend_dir` points down — adding them mirrored the
sag into a rise at *every* roll. A single-roll test would have shown a plausible-looking bend and hidden it.

★★ **Declared limitation, in the type's own doc:** one rigidity is used for every bending direction, so a
blade edge-on to gravity bends as easily as one face-on. That is visible in the result as twelve identical
numbers — real orthotropy would make them differ. `Rod::normal` already fixes the principal planes, so only
the decomposition is missing. And the other half of row 77 is **not** closed: the shape is still re-solved
from self-weight every step, so a neighbour resting on a blade does not bend it.

### ★★★ The heap is frozen, and I stopped guessing

| | |
|---|---|
| contacting fraction at end | **0.000** — nothing touching anything |
| peak centre speed | **0.000000 m/s** |
| peak \|ω\| | **0.00000 rad/s** |
| packing | **0.03798 — identical to five figures across two runs with different bending physics** |

An identical number out of different physics is a degenerate computation, not a measurement.

Two hypotheses are now refuted rather than suspected. **It is not NaN**: every traced quantity is finite,
and the check is now permanent, because `f64::max` returns the non-NaN operand — a heap full of NaN would
report exactly this and look perfectly settled. **It is not the bend direction**: row 77 is fixed and the
freeze is unchanged.

I have spent three probes on hypotheses and not asked the cheap direct question. `peak centre 0.000000`
with gravity inside the integrator is impossible **unless the loop never calls it** — so the next probe is
to instrument the release gate and the per-member call count, before touching any physics. That is written
into row 78 so the next session starts there instead of re-deriving it.

**Verified.** 658/658 native, 31 skipped, `mod app` clean for wasm32.

## 2026-09-07 — contact against the bent shape, and a packing number I will not quote

Row 76's finding was that bending a member changed nothing because `closest_points` solved
segment-to-segment on `Rod::axis` — the shape had no reader. `Rod::polyline` and
`closest_points_between` fix that: contact is now resolved against the member's real shape, taking the
minimum over segment pairs and calling the SAME `closest_points` for each, so there is still exactly one
closest-approach law and a straight member (a one-segment polyline) takes the identical path it always
did.

**The invariant is decisive and needed no tolerance.** Place a straight neighbour on a bent blade's real
tip:

```
polyline gap 0.000000 m · straight-axis gap 0.295767 m · touch 0.001076 m
```

The rigid test misses that contact by **275× the touch distance**. Both halves are asserted — the polyline
must find it AND the straight-axis test must miss it — or the test proves nothing.

### ★★★ And then the heap gave a result I do not understand

| | before | after |
|---|---|---|
| packing | 0.00074 | **0.03798** — above loose hay's 0.029 |
| contacting fraction | 0.809 | **0.100** |
| quiet at | 5.220 s | **0.266 s** |
| peak centre speed | 0.001319 m/s | **0.000000 m/s** |

A 51× packing jump is the number that looks like success, and it is the one to distrust, because the
others contradict it. **A dense pile in which one member of ten touches anything is not a pile.** Settling
in 0.266 s is less than the fall takes. And a peak centre speed of *exactly* zero says the gauge saw
nothing move from `t = 0` — members that never moved did not settle.

So it goes in the ledger as **row 78: not understood, do not quote.** The polyline contact itself stands on
its own invariant test; the heap statistic does not.

### ★★ What I found while chasing it — row 77

`relax_flex` asks `Chain` for the shape under `(0, −weight)` **in the chain's own 2D plane**, and
`polyline` lays that shape out in the plane spanned by `axis` and `normal` — where `normal` is the seeded
**roll** drawn at release. So a member droops toward whatever direction its roll happens to point:
sideways, upward, anywhere. **Gravity does not enter the bend direction at all.**

That is a Law I violation in plain sight — the matter should decide which way it sags, and here a random
number does. Worse, the shape is recomputed from scratch every step, so a member cannot be bent BY
anything: it snaps to its own self-weight equilibrium regardless of what rests on it. Until that is fixed
the bend is decorative, and **any heap statistic that moves because of it is measuring the seeded roll.**

### ★ And my diagnostic was wrong before the physics was

Chasing the anomaly I printed "total turn −485°" for a body whose end-to-end span is 97% of its arclength
— impossible, and it nearly sent me to debug a coil that does not exist. The angles are ABSOLUTE per
segment, so their sum is not a turn. The nodes showed a plain smooth droop to −73°. That is the fifth time
this fortnight the instrument was wrong before the model was, and the tell each time was a number that
could not be true.

**Verified.** 657/657 native, 31 skipped, `mod app` clean for wasm32.

## 2026-09-02 — the chain wired into the pile, measured, and unbilled

Row 75 said: nothing in the pile uses `flexure::Chain`. So I wired it. `Rod` gained a `Flex` state whose
`EI` comes from its real ribbon section and its own material's modulus — the payoff from row 67, since
`youngs_modulus` now carries the MEMBER's value (straw's 5.67 GPa stem) rather than the aggregate's.

**The premise checked out.** A dry blade held at one end **sags 99.7% of its length**. A 0.35 m blade sits
1.7× past its own Greenhill critical length, so it cannot hold itself straight: rigidity was the
approximation all along, not bending.

### ★★★ And wiring it changed nothing, expensively

| | before flex | after flex |
|---|---|---|
| packing | 0.00074 | 0.00074 |
| quiet | 5.220 s | 5.220 s |
| peak centre | 0.001319 m/s | 0.001319 m/s |
| peak \|ω\| | 137.28244 rad/s | 137.28244 rad/s |
| **runtime** | **116 s** | **1602 s** |

Bit-identical, every digit, at **13.8× the cost**.

Of course it is: **contact acts on the capsule.** `closest_points` solves segment-to-segment on
`Rod::axis`, so a computed shape has no reader. A blade can droop 99.7% of its length and its neighbours
still meet a straight capsule. That is worse than the `docs/48` built-and-unwired pattern it came from —
this was **wired, inert, and expensive**.

★ I had stated the prediction before running it: *"if packing doesn't move much, that's the reason, and
it'll be the next row rather than a surprise."* That is the only thing that made a bit-identical result
informative instead of baffling — and it is the second time this week that saying the expectation out loud
in advance did more work than the code.

### What was kept, and what was not

The hot-loop call is gone. `Flex`, `Rod::relax_flex`, `flexure::Chain` and the sag test all stay: the
capability is proven, the sag is real, and the convergence to the elastica is established. What the pile
does not do is pay 13.8× for a quantity nobody consumes.

**Row 76** records it, with the condition for wiring it properly: contact resolved against the CHAIN —
closest approach against a polyline rather than a segment — which is what actually lets blades tangle, and
remains the leading explanation for a settled heap sitting ~40× looser than loose hay.

**Verified.** 656/656 native, 31 skipped, `mod app` clean for wasm32.

## 2026-09-01 — a blade can bend: the chain, and its licence to exist

`flexure::solve` answers where a slender body ENDS UP under a static load. A blade in a heap needs
something else — **a shape that is state**, which a neighbour can push on and which pushes back. That is
`flexure::Chain`: `n` rigid segments with a bending moment at each interior joint.

**It is a declared specialisation and it owes its keep.** `docs/18`'s one deformation process targets MPM,
so a second answer to *how far does this bend* is Law II's two-answers violation unless the new answer
provably becomes the old one. The physics is the same `dθ/ds = M/EI` read the other way round: the angle
between neighbouring segments IS a curvature, so the joint carries `M = EI·κ` and nothing is declared that
the continuum did not already say.

| segments | distance from the elastica |
|---|---|
| 2 | 8.0688% of a length |
| 4 | 3.2461% |
| 8 | 1.4526% |
| 16 | 0.6746% |
| 32 | 0.3119% |
| 64 | **0.1368%** |

~2.2× per doubling.

### ★★ The convergence flag caught my first version

I wrote the relaxation as gradient descent with a step scaling as `ds²`, which crawls as the chain refines:
**at 8 segments it ran 200,000 sweeps without converging**, and its "answer" was an iterate. The table
above looked fine anyway, because the coarse cases had effectively settled — but the 64-segment figure was
wrong, **0.0737% as an unconverged iterate against a true 0.1368%**.

`solve` reports `converged` for exactly this reason and I had already been taught it once. Asserting the
flag is what surfaced it; loosening the tolerance to make it pass would have buried it.

The fix was the method, not the tolerance. Equilibrium at a joint is `EI·(θ_i − θ_{i−1})/ds = M_i`, so the
angles can be **integrated** from the clamp rather than descended toward. 200,000 sweeps → ~51.

### ★ What is and is not independent

Both `Chain` and `solve` find equilibrium by the same under-relaxed fixed point, so **the solver is shared
and agreement between them says nothing about it**. What the test establishes is the thing that matters:
that a body modelled as discrete rigid segments approaches the continuum as it refines. The models differ;
the method does not. Saying so in the type's own doc, because "verified against an independent reference"
would have been overselling it.

### Recorded, not fixed — row 75

**Nothing in the pile uses the chain yet.** `pile::Rod` is still one rigid capsule, so a blade in a heap
cannot bend, interlock, or store elastic energy — the `docs/48` pattern again, built and unwired. The heap
settles at packing 0.00074, still ~40× looser than loose hay, and rigid blades are the leading explanation.

★ It will also pose the settle question a third time: a blade FLEXING in place is not at rest either, and
`max_surface_speed_ms` cannot see that yet.

**Verified.** 655/655 native, 31 skipped, `mod app` clean for wasm32.

## 2026-08-30 (later) — the heap settles, and three times I measured the wrong quantity

**`quiet true after 5.220 s`.** The haystack comes to rest for the first time in this line of work, and
because it stops instead of grinding to the 20 s cap the run costs **116 s instead of 432 s** — the
affordability row 69's block-stepping could not buy, bought by correcting physics instead.

Getting there meant measuring suspect 1, and the measurement inverted the diagnosis.

### Both suspects were innocent

**Suspect 1 — the timestep — refuted.** The stability sweep held the spin-up at **128× finer dt**:

```
dt = base/1    -> |ω| 311.54  RUNS AWAY
dt = base/128  -> |ω| 289.92  RUNS AWAY
```

311 → 290 across 128× refinement is *converging*, not diverging.

**Suspect 2 — friction as a velocity kill — refuted** from the code: `terrain_contact_resolve` already
bounds friction by the Coulomb cone `μ·jn`, and its documented contract is *non-injecting*.

### ★★★ There was never an instability

Measuring **total mechanical energy** — translation, rotation and height, the thing I should have measured
first — showed it **falling to 0.27×** while `|ω|` rose to 290 rad/s.

Energy was never created. It was draining into the softest rotational mode. `I_axial` for a blade is
3.4e-10 kg·m², **13,000× below** `I_width`, so the same joules parked there buy ~114× the angular speed;
the final fast spin carries 1.5% of the starting energy.

**So yesterday's revert was my error, not the physics'.** Row 73's surface-contact geometry was right all
along. I asserted on angular SPEED — meaningless for a body with anisotropic inertia — and threw away a
correct change. Both spin tests now assert on energy: the vertical case sheds **97%** of its energy while
spinning faster, and the axial case damps for the first time.

### ★★ And the same mistake was in my own gauge

Row 71, two days old, taught `SettleGauge` about rotation by comparing `ω·L/2`. That tip lever is right for
a tumble and wrong by `L/2r` for a spin about the body's own length, which moves its surface by only
`ω·radius` — for a blade a **325× over-statement**. And that is precisely the rotation an anisotropic body
ends up in.

The heap's residual 3.40 rad/s registered as 0.595 m/s against a 0.103 m/s quiescent, when its true surface
speed was 0.0018 m/s — **56× below**. A heap that was at rest was being told it was moving, by a gauge I had
just "fixed".

`Rod::max_surface_speed_ms` now uses the geometric lever: the farthest any surface point sits from the axis
it is turning about. It collapses to `radius` for an axial spin and `L/2 + radius` for a tumble, with no
cases. The trace reports it too, because the print was making the same 325× misreading a third time —
`137.28 rad/s` shown as "24 m/s, STILL TURNING" where the truth is 0.074 m/s, rotationally at rest.

### The lesson, which cost three instances

**For a body with anisotropic inertia, angular speed is not a measure of how much is happening.** Energy is
what must fall; surface speed is what "at rest" means. I used `|ω|` as a proxy for both, in a test, in a
gauge, and in a trace, and it was wrong in all three.

**Verified.** 654/654 native, 31 skipped, `mod app` clean for wasm32. Heap: packing 0.00074, `quiet` after
5.220 s, contacting fraction 1.000 at the end.

## 2026-08-30 — row 73 attempted, measured, and reverted: right geometry, wrong stability

Row 73 said a capsule contact cannot see axial spin, because `closest_points` returns points on the
SEGMENTS — points on the axis — so the moment arm is parallel to the body's own length and `ω × r = 0`
identically for a spin about that axis. The fix it named is geometry, not a new force: matter touches at
its surface, `p_axis − n·r`.

**The prediction held.** A blade spinning about its own length went from **20.0000 rad/s held forever** to
decaying **20 → 14.50 rad/s in 0.85 s**. That is the rotation nothing in the engine could previously remove.

### ★★★ And it broke the case that already worked

The sibling test — a blade spinning about the VERTICAL, `ω ⊥ axis`, which has always had a real moment arm
— blew up:

```
step       0  |ω|  20.0000 · foot |v| 3.50000 · y 0.000538   resting, damping correctly
step  200000  |ω| 311.5726 · foot |v| 1.07806 · y 0.035794   spun up 15x, launched 66 radii airborne
```

The first eight steps damp correctly and then it runs away. The mechanism is clear enough: the friction
impulse now has a moment arm about the blade's own axis, where `I_axial` = 3.4e-10 kg·m², so
`Δω_axial = I⁻¹·r_y·J ≈ 1.6e6·J`. Any impulse produces an enormous axial spin, which enlarges the next
impulse.

**The cause is understood; the cure is not.** I derived the unstable mode's admissible timestep two
different ways and got answers that disagreed with each other — one said 2.1× finer would do, the other
said the mode is *slower* than translation and therefore not the constraint at all. That disagreement is
the signal to stop patching and measure, not to try the next plausible thing.

### Reverted, with the reproduction checked in

Landing a contact that injects energy, to fix one that under-damps, is a bad trade — and the engine has a
Law about not moving matter for a result. The geometry change is out; the axial-spin test stays as an
`#[ignore]`d reproduction so the next attempt starts from a failing case rather than from this prose.

Three suspects are recorded in row 73, in order:

1. **`substep::accurate_dt_s` only knows translational stiffness.** The admissible step for a rotational
   mode is `√(k·m·λmax(K))` and nothing computes it. The module built two days ago to be the one owner of
   "how small must a step be" does not yet answer the rotational half of the question.
2. **Friction may be a velocity kill rather than a Coulomb cone.** If the tangential constraint removes all
   sliding instead of being limited by `μ·J_n`, it overshoots and reverses — the classic explicit-friction
   pump.
3. **A capsule lying flat contacts along a LINE, and `floor_contact` uses ONE endpoint.** The whole weight
   bears on a single point with a `radius`-sized arm, which is both the under-damping in the axial case and
   a likely amplifier here.

★ Measure which, before changing anything.

**Verified.** 653/653 native, 31 skipped (the reproduction), `mod app` clean for wasm32.

## 2026-08-29 — forkful by forkful, and two premises that turned out to be false

Row 60 step C said *"the release starts interpenetrated"*. Measuring it first corrected both the row and
my own reading of it.

| blades | interpenetrating pairs at t=0 | worst overlap |
|---|---|---|
| 10 | **0/45** | 0% |
| 20 | 1/190 | 52% |
| 40 | 6/780 | 73% |
| 100 | 25/4950 | 96% |
| 200 | 149/19900 | 100% |
| 400 | **553/79800** | **100%** — coincident |

I had told Robin "every member starts inside every other", reasoning from the 3.5 cm release disc against a
35 cm blade. Wrong: the release also spreads members over **0.7 m vertically**, which separates them. The
defect is real and severe **at scale** — a 100% overlap is a **3.14 m/s kick on the first step**, larger
than the 2 m/s a blade reaches falling — and **entirely absent at 10 members**.

★ So my stated expectation, that this would lift the 0.00086 packing, was wrong before it was tested: those
runs had zero overlapping pairs. Saying it in advance is what made it checkable.

### What landed

`release_rods` now places each member by rejection and, when the next one cannot be fitted, **the forkful is
full and the rest wait for the following throw**. No batch size is chosen; the geometry decides it. The
interval is `√(2h/g) + √(2L/g)` — the fall from the release ceiling plus the settle gauge's own support
time. `Rod::release_t_s` carries it, and a member not yet thrown neither falls nor collides. The gauge also
refuses to call a heap settled while it is still being built.

Result: **0 interpenetrating pairs at every count from 10 to 400.**

### ★★ It biased the physics, and the check caught it

Re-drawing a whole member on each rejection quietly reshaped the population. A 0.35 m blade in a 0.07 m disc
fits more easily **lying down**, because a horizontal blade reaches out of the crowded disc into empty
space. At 400 members the mean `|axis·ŷ|` came out **0.4369 against a uniform 0.5000** — 4.4 standard
errors low. A flatter release packs differently, so fixing interpenetration that way would have traded one
defect for a subtler one.

`Rod::axis` is drawn uniformly on the sphere precisely because *a dropped blade has no preferred direction*.
Orientation is now drawn ONCE per member and only the position is retried: **0.5068 at 400 members**, 0.47σ.

★ And with orientations no longer resampled, the forkful mechanism finally engages at all — 400 blades need
2 throws. Until that fix it never fired once, so the "forkful" release was rejection sampling wearing the
name of something it wasn't.

### ★ The test's own invariant was wrong too

Comparing every pair regardless of release time reported 209 "interpenetrations" between members of
*different* forkfuls — which never coexist, since the first has landed before the second exists. The
invariant is *no two members that are in the world at the same moment may overlap*, and it now says so.

### Recorded, not fixed — row 74

The forkful interval is DERIVED but not CHECKED: it estimates when the previous throw has cleared the
release volume rather than measuring it. At today's counts it barely fires, so the risk is small and grows
with member count. The fix is to apply the same invariant at every throw instead of only at `t = 0`.

**Verified.** 653/653 native, 30 skipped, `mod app` clean for wasm32.

## 2026-08-29 — the contact learns to see rotation, and the heap becomes a pile

`granular::contact_accel(pi, vi, pj, vj, …)` has always taken the velocities of the two CONTACT POINTS.
Every caller handed it the body's centre-of-mass velocity for a point that is not the centre. So a rod
turning in place presented `v_rel = 0`: its restitution damping never saw the motion, and Coulomb friction
never saw its foot sliding. **Nothing in the engine could spin anything down.**

The law did not change. What the callers told it did.

- Both sites now pass `v + ω × r`.
- The floor constraint distributes its impulse with the real effective-mass matrix
  `K = (1/m)I₃ − [r]ₓ·I⁻¹·[r]ₓ`, inverted. A point far out on a light blade is easier to move than its
  mass suggests, because the body can rotate out of the way; using the bare mass over-brakes it.

**A blade spinning on the floor now spins down 20 → 10 rad/s in 0.074 s**, where before it held 20.0000
rad/s indefinitely with its foot sliding at 3.5 m/s across friction 0.8.

### The heap, re-measured

| | before | after |
|---|---|---|
| packing | 0.00046 | **0.00086** |
| peak centre of mass | 0.147 m/s | **0.000063 m/s** |
| peak \|ω\| | 214 rad/s | **3.40 rad/s** |
| contacting fraction | 0.547 | **0.972** (1.000 at the end) |

**It is a pile now, not a scatter** — every member ends in contact, and translation is dead. Still 34×
looser than loose hay, and still not `quiet`.

### ★★★ It caught a bug the sibling test had blessed

The toppling test began failing. Not a regression: the floor contact had been applied **twice** — once as a
velocity constraint on the centre, and again as an angular impulse computed from the full mass — so a blade
toppled **1.75× too fast**, and `a_blade_stood_on_its_end_falls_over` passed because it asserted only "more
than twice the starting angle". My own sanity check at the time was that `√(L/g)` gave "the right order of
magnitude", which is exactly the kind of check that cannot see a factor of 1.75.

A rod pivoting on its end obeys `θ̈ = (3g/2L)·sin θ`, so `θ(t) = θ₀·cosh(ωt)` with `ω = √(3g/2L)` — exact
and independent of the integrator. The test now measures against it: **0.2032 s against theory 0.2031 s,
+0.06%.**

### ★★ Why it still is not settled — row 73

Translation is dead and everything is touching, and peak `|ω|` is still 3.40 rad/s: a tip speed of 0.595
m/s against a quiescent 0.103 m/s, so the gauge is right to refuse.

**A capsule contact cannot see axial spin.** Contact between capsules resolves at the closest point on each
SEGMENT — a point *on the axis* — so the moment arm is parallel to the body's own long axis, and for a spin
about that axis `ω × r = 0` identically. The contact point does not move; friction has nothing to oppose.
And it is the worst case by construction: the axial moment is the small one, ~10⁷ below the others, so
axial spin is both the easiest to excite and the only one nothing can remove.

The fix is to resolve contact on the SURFACE rather than the axis — `p_surface = p_axis − n·r` — after
checking the blast radius, since it moves the point of application for every pile contact. Row 70 already
said a capsule is the wrong shape for a ribbon; it closed that for drag and not for contact.

**Verified.** 652/652 native, 30 skipped, `mod app` clean for wasm32.

## 2026-08-29 — one answer to "how small must a step be", and a measurement that killed the plan

Robin, on the pile's timestep problem: *"Note this for future massive multiple object work as a useful
pattern; if possible make it reusable"*, and then *"Engine should be able to use similar optimizations for
impact debris, smoke ejection, etc."* Both are right, and following them turned row 69 from a tuning job
into a Law II job.

### Five answers to one question

Grepping before building found `0.1/√stiffness` in **three** places — `pile::settle`, a second copy in a
pile test with a different cap, and `granular` — plus `time_scale/960.0` for SPH sub-steps and a genuine
CFL condition in `hydrostatic`. Five rules for *how finely must time be cut*.

`substep::accurate_dt_s` is now the single owner, derived rather than dialled: a contact's stiffness is
stored per mass, so `ω = √stiffness`, it lasts `t_c = π/ω`, symplectic Euler survives to `2/ω`, and the
step that gets the ANSWER right is `t_c` over a resolution that was measured.

★ **The dial was approximately right, and saying so matters.** Measured against the analytic restitution,
`0.1/√k` works out to **31.4 steps per contact ≈ 2.2% error**, with error halving per doubling. I had
speculated it was 20× over-conservative. It was unjustified, not wrong — and there is no easy factor hiding
in the timestep.

### The pattern already existed

`Aggregate::step_block` (docs/30 stage 3) is hierarchical block timestepping with power-of-two rate levels,
KDK leapfrog, and the expensive self-gravity evaluated only for the active set. Its doc records that it
conserves energy and reproduces the global-dt result. It was simply welded to point-mass particles, so a
rod could not use it.

`substep::Schedule` lifts out the arithmetic — levels, strides, who starts and ends a step on each sub-tick
— knowing nothing about what a body is. It is pinned term-for-term against the inline version, because the
risk in extracting verified code is not that the new code is wrong in the abstract but that it is subtly
different from the code that earned the verification.

### ★★ And the measurement killed the plan for the pile

| | |
|---|---|
| contacting fraction, mean over the run | **0.547** |
| contacting fraction at the end | 0.400 |
| best possible block-stepping speedup | **1.78×** |

Against the ~100× the haystack needs. **A heap is the worst case for block timestepping**, which pays off
when most of a population is free — debris in flight, ejecta, smoke. Half of a settling pile is touching at
any moment, and touching members pay the stiff step however cleverly they are scheduled.

So the affordability fix is **row 72, not row 69**: the run costs the full 20 s cap only *because* the pile
never settles. Give rotation a dissipation channel and the gauge terminates early, which is worth more than
any scheduling. Implicit contact remains the only route to a genuinely stiffer step.

### ★ I wrote a second contact law inside the measurement

The convergence test first integrated `a = −kx − cv` by hand and converged beautifully to **0.372**, the
textbook `exp(−ζπ/√(1−ζ²))` — while the engine answers **0.451**. The gap is not numerical:
`granular::contact_accel` is a **no-tension** contact, so the dashpot may not pull the bodies back together
as they separate, and a contact that cannot pull rebounds faster than the textbook one. I had written a
second contact law and then carefully measured its convergence. Caught only because the reference
disagreed — the same Law II failure the module itself exists to fix, committed inside its own test.

### ★ One more thing the numbers said

Packing read 0.00053 and then 0.00046 across a **1.9% timestep change** — 13% apart. A scatter of spinning
blades is plausibly chaotic, but either way that figure is not converged in dt and must not be quoted to
two significant figures.

**Verified.** 651/651 native, 30 skipped, `mod app` clean for wasm32.

## 2026-08-26 — the heap re-measured: a scatter of spinning blades

Every packing figure this module had reported was taken through machinery since replaced — an invented
drag, a member 212× too soft, a blade shaped like a wire, rods that could not turn, and a gauge blind to
rotation. Re-taken with the new instrument:

| | packing | bulk | quiet after 20 s | peak centre |
|---|---|---|---|---|
| 10 blades | 0.00053 | 0.7 kg/m³ | **false** | 0.065 m/s |
| 20 blades | 0.00047 | 0.7 kg/m³ | **false** | 0.147 m/s |

Loose hay is 40 kg/m³ (0.029 packing). **The heap is 55× too loose — it is a scatter, not a pile**, and it
does not come to rest in 20 s of simulated time. That is not a regression: the test has been called
`..._does_not_come_to_rest_yet` since 2026-08-15. What is new is that the negative is now trustworthy
rather than inherited.

### ★★★ The centres of mass are still, and the blades are spinning

0.147 m/s of translation, and a TIP speed of 37.4 m/s — ω ≈ 214 rad/s. The members stopped moving and went
on turning. **Row 72**: rotation has no dissipation channel. `granular::contact_accel` is fed `rod.vel`,
the centre-of-mass velocity, where the physical quantity is the velocity at the CONTACT POINT, `v + ω × r`.
A contact can therefore neither damp a spin nor be properly driven by one, and its `normal_damp` — which
carries the material's own restitution — never sees the rotation at all. It is worst about the long axis,
whose moment is 3.4e-10 kg·m² for this blade, so a tiny off-axis impulse spins it up enormously and nothing
takes it back.

★★ **Without row 71, landed an hour earlier, this heap would have reported `quiet true`** and been called
settled at 55× too loose. The rotation-aware gauge is the only reason we know it isn't.

### ★★ And I silently redefined a reported number

The first re-measure printed "peak member 37.43 m/s" — impossible for a body the air caps near 2 m/s, and
that impossibility is the only reason it was caught. Making the gauge rotation-aware, I had folded tip speed
into `peak_speed_ms` as well, so a field that had always meant *the fastest centre of mass* quietly began
meaning *the fastest point on any body*. Every earlier figure would have gone on looking comparable.

`peak_speed_ms` now keeps its original meaning; the tip-speed comparison is computed separately and given
only to the gauge, which is asking a different question. This is the same failure as inheriting a number
from a replaced instrument — except I made the instrument and the number disagree inside one commit.

### The instrument errors, since there were four in one day

A `nohup` inside a backgrounded call reported exit 0 while cargo ran on for 19 more minutes; a `grep` in a
background pipeline buffered the results and lost them to SIGTERM; the free-flight window was wrong twice
(once counting the post-landing rest as flight, once fooled by a rebound). None touched the physics. All
four looked like results.

### What this says about order

`CAP_S` is 20 s at a 1.2 µs step — **16.6 million iterations per run**, ~6 minutes for 20 blades. That cost
comes from row 67's honest stiffness and it does not shrink with member count, so a pile cannot be debugged
at this speed. **Row 69 now sits ahead of row 60 step C**: sub-stepping is not an optimisation here, it is
the thing that makes the remaining work observable.

## 2026-08-26 — a blade is a ribbon, and it can turn

Two pieces of one thing (docs/46 rows 70 and 60 step B): a member's shape, and its ability to change
which way that shape faces.

### Row 70 — a flat blade was modelled as a round rod

`rod_for` collapses a member to an **equal-volume capsule**, so the dry blade — a ribbon 3.03 mm wide and
0.3 mm thick — became a cylinder of radius 0.538 mm. Volume is preserved; **presented area is not**, and
area is what drag integrates.

★ **The row's own headline number was wrong and the work corrected it.** It claimed "~7×", which compared
a randomly oriented capsule against a broadside ribbon. Like for like:

| | capsule | ribbon | |
|---|---|---|---|
| broadside | 3.774e-4 m² | 1.060e-3 m² | **2.81×** |
| edge-on | 3.774e-4 m² | 1.050e-4 m² | **0.28×** |

The real statement is not a single ratio. A cylinder is axisymmetric and shows the same area whichever way
it rolls; the ribbon swings **10:1** with orientation, and that swing is what fluttering is made of.

Landed: `atmosphere::box_frontal_area_m2` (exact box projection) and `FLAT_PLATE_NORMAL_DRAG_CD` = 1.98,
sourced, with its edge-on over-estimate declared in the open. `Rod` carries `width_m`, `thickness_m` and a
broad-face normal drawn from its own seeded roll — without that, every blade would have been released at
the same attitude. `radius_m` survives as the CONTACT proxy only, and says so.

**Result: the blade's terminal speed falls 7.23 → 2.05 m/s**, which is where real straw drifts down, and
agreement with the closed form *improved* to 0.121%.

### Row 60 step B — rods can turn

`Rod` had a position and a velocity and no angular state, so its `axis` was fixed for life. A pile of
members that cannot turn is not a pile of blades; it is a pile of arrows all still pointing the way they
were released, which is why the packing it reported was never going to be straw's.

**Nothing was added to make a blade fall over.** Gravity exerts no torque about a uniform body's own centre
of mass. The toppling comes from the floor pushing on the rod's lower END — an impulse that was always
off-centre by up to a half-length, and whose moment arm the old code took and threw away. Measured: **3.00°
from vertical to 81° in 0.352 s**, |ω| 0 → 5.5 rad/s, against a natural toppling timescale `√(L/g)` of
0.19 s.

`step_one_rod` is now the ONE integrator — what `settle_traced`'s loop calls and what a single-rod test
calls. A second stepper for the single-rod case is how the two drift, and the drift stays invisible until a
pile disagrees with the blade it is made of.

### ★★ Step B put a hole in the settle gauge, and it is now row 71

`recohere::SettleGauge` was built when members could only translate, so it asks exactly one question: is
anything MOVING, by linear speed? The moment rods could rotate, a heap could tumble in place with every
centre of mass sitting still and the gauge would call it quiet. **A capability added on one side of the
engine silently widened a blind spot on the other, and the suite would have stayed green through it.**

Closed with no new dial, because the gauge already owns one: a rod turning at ω has a tip moving at `ω·L/2`,
and a tip below the quiescent speed is as motionless as a centre below it. The general lesson is the one to
keep — **when a body gains a degree of freedom, every gauge that decides whether it is at rest has to be
re-asked.** Bending (row 60 step 3) will pose it again.

### ★ The free-flight criterion was wrong twice before it was right

`height_m > 2·radius` counted the whole post-landing rest as flight, because `height_m` is the heap's TOP
and not its clearance. "While still descending" then broke the moment rods could topple, since toppling
lowers the top exactly as falling does — and worse, a blade that hit and REBOUNDED sat back above the
clearance threshold at 1.71 mm with its speed collapsed to 0.004 m/s, which is what produced a 99.588%
"disagreement" that was entirely instrumental.

The third version needs no threshold and cannot be fooled: **ω is identically zero until first contact**,
because gravity acts at the centre of mass and drag at the area centroid, so neither exerts a torque. Both
new observables — `Sample::lowest_end_m` and `Sample::peak_ang_speed_rads` — exist because a test was
inferring something the trace could simply report.

**Verified.** 649/649 native, 29 skipped, `mod app` clean for wasm32.

## 2026-08-26 — the blade falls through Earth's air, by the same law a meteor does

★★★ **`pile::settle` invented its own drag, and the engine already had a real one.** The integrator
carried `r.vel *= 1.0 - (2.0 * dt).min(0.5)` on every rod on every step, in contact or in clear air, and
its own comment named the tuning out loud: *"2/s is gentle enough to let them fall and firm enough to stop
the explicit integrator ringing."* A rate constant chosen for how the result behaves is a dial (Law V) —
and it was a **second answer** to a question `atmosphere::drag_accel` has answered all along for meteors
(Law II).

### ★★ Robin caught the premise before the fix went in

I wrote the failing test as *"a rod in free flight loses energy to nothing — there is no air in this
world"*. There is: *"Wait, must it be? Are we forgetting air? It would be constant until it touches down IN
A VACUUM… The Earth assembly supplies an atmosphere."*

That reversed the whole shape of the work. The fudge was **never wrong to dissipate** — a haystack stands
on Earth and its blades fall through Earth's air, so an energy-conserving blade would have been the
unphysical one. The fudge was wrong about *why*. Deleting it, which is what I had queued, would have left a
hole exactly where physics belongs — the failure mode `docs/48` and the missing-physics rule both warn
about. **The fix was to wire the law that was already in the tree**, not to remove a line.

### What landed

- `atmosphere::CYLINDER_CROSSFLOW_DRAG_CD` = 1.2, sourced (White Table 7.2; Hoerner ch. 3), same standing
  and same IOU as the existing `SPHERE_DRAG_CD`.
- `atmosphere::capsule_frontal_area_m2` — `A(θ) = 2rL·sin θ + πr²`, pure geometry, carrying the whole
  orientation dependence.
- `settle`/`settle_traced` take `air_density_kgm3`, where **0.0 is a vacuum** — so a haystack on the Moon
  gets no drag rather than a smaller fudge. Tests supply it from the catalogue's own `air` at the standard
  sea-level state, not a typed 1.225.

**Verified against a closed form**, which is the only thing that catches a plausible wrong answer: a body
released from rest into quadratic drag obeys `v(t) = v_t·tanh(g t / v_t)`, exactly and independently of this
integrator. Worst disagreement over the fall: **1.471%**. 648/648 native, `mod app` clean for wasm32.

### ★ And it corrected a number I had just written into the code

While wiring it I asserted the fudge made hay fall "2.7× too fast", from a 1.85 m/s terminal speed. That
figure is for a true 3 mm flat blade. The engine's `rod_for` models the blade as an **equal-volume capsule**
of radius 0.54 mm, which presents ~1/7 the area:

| | terminal speed |
|---|---|
| the retired fudge, `g/2` | 4.91 m/s |
| real drag on the capsule as modelled | **7.23 m/s** |
| real drag on a true 3 mm ribbon | ~1.85 m/s |

So the fudge was neither too fast nor too slow — it sat between two geometries and belonged to neither,
which is what a number picked for behaviour looks like from outside. The claim is corrected in the
integrator's comment, and the capsule-versus-ribbon gap is now **row 70**: volume is preserved by that
abstraction and *area is not*, and area is what drag integrates. It feeds row 60 step B too — a ribbon's
rotational inertia is what makes hay flutter rather than drop.

## 2026-08-25 — the honest stem costs 194x, and my own row 69 was wrong

★★★ **Correcting yesterday's row 69 the day after writing it.** It said *"the haystack has three assemblies
and ZERO TESTS"*. That is false. `pile::tests::a_heap_of_dry_blades_does_not_come_to_rest_yet` loads `straw`,
settles a haystack of `grass-blade-dry`, and has been there since 2026-08-15. I missed it two ways at once:
it is `#[ignore]`d, so it is absent from the default suite, and a grep for `"straw"` cannot find it because
the material arrives through `Assembly::dominant_material()` rather than a literal. **Two ways of not seeing
a test, and I reported it as not existing** — on the strength of a green suite plus a grep, which is the same
shape of mistake as the eye on the uncontrolled Galway pair.

### What the silence actually was

Not missing coverage — coverage excluded from the default run. And the change did not pass unnoticed either:
it made the one test that would have noticed **unaffordable**.

Row 67 raised straw's contact stiffness by 37,800×, and `pile::settle` sets its own step from it
(`dt_spring = 0.1/√stiffness`):

| straw `youngs_modulus` | contact stiffness | timestep |
|---|---|---|
| 1.5e5 Pa — the loose-hay aggregate (what it was) | 1.8117e5 /s² | 2.3494e-4 s |
| 5.67e9 Pa — the stem (what it is) | 6.8484e9 /s² | **1.2084e-6 s** |

**194× smaller step for the same simulated time.** The test ran in seconds before and exceeded ten minutes
after. Honest physics made the haystack 194× more expensive, and that is not a regression — it is the price
of the number being right.

### The Law 8 question, stated rather than answered

*Is this the most physical thing this budget can buy, and does it converge as the budget grows?* A 5.67 GPa
stem inside an explicit penalty contact is honest and costs 194×. Three candidate answers, in order of
honesty: **sub-step the contact** while the pile integrates at its own rate; move the contact to an
**implicit/semi-implicit solve**, where stiffness stops setting the step at all; or accept the cost and
**shrink the member count**, trading a real answer for a smaller one.

★ **Do NOT soften the stem back.** That is exactly the fudge row 67 removed, and it would be very easy to
reach for while pointing at a ten-minute test as the justification.

The prize is unchanged: settle the pile, drop a rock on it, and check that the bulk compliance EMERGES into
its measured [8.3e4, 3.5e5] Pa band — closing a declared-not-emergent quantity by computing it.

## 2026-08-25 — a material id must name one material, not a member and its bulk

★★★ **`granular::contact_from_material` calls itself *"the ONE place where 'what the matter IS' becomes
'how it collides'"*, and it reads the plain `youngs_modulus`.** Two entries put an AGGREGATE's compliance
in that field, so every individual blade and stem in the engine collided with the stiffness of the pile it
belongs to:

| material | `youngs_modulus` was | the member's own | ratio |
|---|---|---|---|
| `grass` | 5.0e6 Pa — the soil MAT | `youngs_modulus_blade` 1.06e9 | **212×** |
| `grass` | 5.0e6 Pa — the soil MAT | `youngs_modulus_culm` 5.55e9 | **1110×** |
| `straw` | 1.5e5 Pa — a LOOSE HAY MASS | `youngs_modulus_stem` 5.67e9 | **37,800×** |

★★ **The straw case is also circular.** A haystack's bulk compliance is exactly what `pile::settle` exists
to PRODUCE — members stacking, bridging and settling under gravity. Feeding it back as those members' own
contact stiffness makes the emergent quantity an input to itself (Law III: the aggregate is computed, not
declared).

★ **And the catalogue said so the whole time.** `grass`'s own notes read *"Two stiffnesses coexist: soft
soil mat (~MPa) vs stiff strong blades."* The entry knew, in prose, and the field went on handing callers
the wrong one. Prose is not a gate — so the rule is one now:
`laws::catalogue_tests::a_material_id_names_one_material_not_a_member_and_its_bulk`, which fails any entry
whose generic modulus disagrees with a catalogued member-scale modulus by more than 30×. The bound is loose
on purpose: it is not a tuned threshold but a statement that real anisotropy lives inside one decade and
three or four decades is a different substance wearing the same id.

**The fix.** `youngs_modulus` now carries the MEMBER (grass 1.06e9, straw 5.67e9), with its **declared
range moved to match** — the ranges turned out to be the aggregate's bands too, and the range gate caught
that within a minute of the first change, one gate checking another. The aggregate compliances survive as
`youngs_modulus_sward_aggregate` and `youngs_modulus_loose_aggregate`, declared unwired **deliberately**:
they are the measured targets an emergent answer must reproduce, which is the opposite of an input.

**Verified.** 647/647 native, 29 skipped, `mod app` clean for wasm32, `cargo fmt` clean.

### ★★ The silence was the second finding

A 37,800× change in contact stiffness — a factor that also drives `pile::settle`'s own timestep — broke
**nothing**, and the suite finished in the same wall-clock. That is not reassurance. `haystack`, `hay-bale`
and `grass-blade-dry` are shipped, compiled assemblies; `assembly.rs` quotes Robin's scenario for them three
separate times (*"a rock fall on a haystack, unsettle the hay (dry grass), but the impact could be
absorbed"*); and **nothing in the suite loads `straw`, settles a haystack, or drops anything on one.** The
measurement was reporting that it had never been looking — the same shape as `--fast` skipping the wasm
gate, and as a rig with no negative control.

Now **row 69**, with the good version of the test named: settle a pile of `grass-blade-dry`, then drop a rock
on it and measure what the pile ABSORBS. That absorbed energy is also the honest test of
`youngs_modulus_loose_aggregate` — the bulk compliance should EMERGE from the settled pile and land inside
its measured [8.3e4, 3.5e5] Pa band, which would close a declared-not-emergent quantity by computing it.

## 2026-08-24 — bending, de-resolved: the patch is not the average blade

★★★ **Law III's half of bending.** A meadow holds ~10¹² blades and `flexure::solve` costs thousands of
relaxation sweeps each, so a patch cannot be resolved and must still be answered. `flexure::Compliance`
is that answer, and Law 8 supplies its acceptance test — *does it converge as the budget grows?*

**The obvious de-resolution is wrong, and that is the whole point.** The elastica is nonlinear in load: a
blade already laid over bends far less for the next newton than the first did. So the mean of the responses
is not the response of the mean. Pushing the average wind through one elastica is off by **21.9%** on the
patch this test builds, and off in a *consistent direction*, which is exactly what lets that model survive
inspection. It is Jensen's inequality doing physics, and it stays in the suite as a negative control so
`Compliance` cannot quietly decay back into it.

The honest form comes from the scalability law (`docs/67`, *identical until damaged*): the TYPE tabulates
its own compliance once, every instance reads the table, and **cost scales with how many distinct winds the
patch sees, not how many blades stand in it.**

**Verified.** Grass blade, EI 7.225e-6 N·m², self weight 6.33e-3 N/m, 24 wind samples from 1 to 6 m/s:

| | lean | error |
|---|---|---|
| RESOLVED — 24 elasticas | 0.05810 m | — |
| DE-RESOLVED — 12 elasticas, amortised over every blade of the type ever | 0.05782 m | **0.476%** |
| NAIVE — one elastica at the mean wind | 0.07081 m | **21.881%** |

and the error quarters with each doubling of the table — 7.07 / 1.25 / 0.27 / 0.067 / 0.016% for 4, 8, 16,
32, 64 entries. Clean O(h²).

**Nothing in `Compliance` is about grass.** Its inputs are rigidity, length and self weight, so a wheat
stem, a sapling, a fence post and a bent nail are the same call.

### ★★★ Two defects it found on the way, both now in the ledger

**Row 67 — a grass blade is built from the sward's stiffness.** `Material::youngs_modulus` for `grass` is
**5.0e6 Pa**, the turf MAT's value. The blade's own `youngs_modulus_blade` = **1.06e9 Pa**, sourced a week
ago, **has no reader** — nor does `density_fresh_blade` = 710 against the generic 1400. So every caller gets
a blade 212× too floppy and 2× too heavy. At those numbers Greenhill's critical length is **2.78 cm** and the
shipped blade is **35 cm — 12.6× past it**, winding through tip angles of 420, 560 and 3164 radians. With its
own sourced numbers L_crit is 20.8 cm and the blade is 1.7× it: an arch, which is what grass looks like. The
catalogue was right and unread — the same `docs/48` pattern as row 58, in the same session. ★ The two errors
partly cancel in L_crit (stiffness up, weight down), which is how a wrong number survives a sanity check.

**Row 68 — the large-deflection solver cannot reach the deflections grass in wind actually has.** The
fixed-point relaxation is contractive only while tip lean stays under **~85% of arclength** — measured at
85.2 / 85.7 / 88.7% across three lengths, so it is a *deflection* ceiling, not a load one. As load that
collapses fast: 202× self weight at 0.25× L_crit, 24.7× at 0.5×, **3.0× at L_crit**. A full-length blade
converges at no non-zero wind. The formulation is right; fixed-point relaxation is the wrong way to walk
`dθ/ds = M/EI` past the fold, and arc-length continuation is the named fix.

### ★★ Two defects in my own instruments, in one day

**The test read a solver's answer without reading its flag.** The first version called `Bent::tip()` without
checking `converged` — comparing the 20,000th iterate of two diverging runs and reporting 136% and 323%
errors as though they were measurements. `solve` returns the flag precisely so a caller cannot do that, and
its doc says why: *"silently returning the last iterate as though it were a solution is how a solver lies."*
The solver did its job; I ignored it. Asserting `converged` on every solve is what turned a confusing failure
into rows 67 and 68.

**And this entry did not exist until the merge check found it missing.** The commit that landed `Compliance`
touched `flexure.rs`, `docs/46` and `CHANGELOG.md` and **not `JOURNAL.md`**, because the script that wrote it
anchored on a heading that existed only on the *other* branch. `str.replace` returns the original unchanged
when the pattern is absent — a write that reports success by doing nothing. It was caught only by
`AGENTS.md` §6's rule to check what a merge DELETED rather than what it flagged; the deletion turned out to
be an insertion that never happened. Every anchored write in this entry now asserts its anchor exists first.

## 2026-08-24 — the plants learned what month it is, and the picture would not confirm it

★★ **`docs/46` row 58 was "THE GROUND KNOWS WHAT MONTH IT IS AND THE PLANTS DO NOT."** `SurfaceSampler`
carries `at_epoch`, so a mesh cell's albedo answers for the season; `Assembly::mesh` took `mats[mi].albedo`
flat, with no clock anywhere in its signature. Two answers to *what colour is grass on this date*, drawn
side by side in the same frame.

**Only the wire was missing.** Both halves existed, were tested, and had no consumer between them —
`solar::senescence_fraction(lat, t)` (chlorophyll spent, derived from local day length against its own
annual extremes) and `Material::albedo_when_turned(turned)` (the two measured spectra mixed through the CIE
observer). That is exactly the pattern `docs/48` names: physics built and verified, then wired into one
place or none. `mesh_in_season`/`mesh_seasoned` are the wire; `build_flora` asks the one senescence model
what date it is. `mesh` and `mesh_damaged` delegate with `turned = 0.0`, asserted bit-identical, so the
cannon and every fixture are untouched.

**Verified** with a negative control: a grass tuft's drawn colour moves with the season
(summer `[0.095, 0.140, 0.063]` -> autumn `[0.123, 0.168, 0.066]`, continuous through the turn) and a
bronze cannon does NOT, because it has no senescent spectrum. Without that second half the test would pass
for a `mesh_in_season` that tinted everything. 642/642 native, `mod app` clean for wasm32.

### ★★ And then the picture refused to confirm it

The point of the preceding commit — `galway-june` and `galway-december`, two worlds identical but for a
pinned epoch — was to make this claim checkable at all. So it was checked. Galway 53.27N, eye at 1.6 m,
ground band, 14,250 samples:

| | R | G | B | G/R |
|---|---|---|---|---|
| June solstice | 32.5 | 45.4 | 16.1 | 1.397 |
| December solstice | 51.5 | 73.8 | 25.9 | 1.434 |

**+61.0% brighter, and 2.6% GREENER — the wrong direction for autumn.** By eye, December looked paler and
I read that as "turned"; the measurement says the frame is dominated by the very different sun elevation at
that latitude, and what little the hue moved, it moved *against* senescence.

So: **verified in code, NOT verified in the picture**, and recorded that way. Either that band is terrain
albedo rather than flora, or the two seasonal paths disagree — it needs chasing, not asserting. Row 58 stays
open as a picture claim. The pattern is the session's own: *almost every defect this month was in an
instrument, not the physics*, and here the instrument was my eye on an uncontrolled comparison. Compounding
it, and already catalogued: the measured senescent endmember is not fully cured grass (NEON sampled the
growing season), so the turn is mild by construction.

## 2026-08-17 — the catalogue's restitutions were never sourced, and they were too low

★★★ **27 of 32 restitution values in `data/materials.json` were typed, not measured.** The pass began
as "recover the impact velocity for each cited restitution" and discovered there was nothing to
recover from: only **5 of 32** entries mention restitution anywhere in their sources or notes, one of
those is the prose *"Restitution near zero"*, and exactly **one** material (`limestone`) cites
anything restitution-specific. Every other entry's citations are about density, friction, thermal
conductivity or Young's modulus. The restitutions sat among them and inherited their credibility.

**Sourced properly**: six parallel literature agents, each followed by an adversarial verifier that
went back to the primary documents and read the figures **as images** rather than trusting the first
agent's prose. That caught real errors — an over-extended read of a curve that stops at 4.1 m/s, and
a "second dataset" in a figure caption that is actually the author's own analytical model.

**14 of 23 solids and granulars now carry a measured restitution with its impact velocity. Nine are
flagged as genuine gaps and keep no invented value.** The uncited numbers were systematically too
low, the granular ones by 3–5×:

```
straw      0.05 -> 0.238 @ 1.17 m/s        ice        0.40 -> 0.88 @ 0.25 m/s
grass      0.10 -> 0.468 @ 2.62 m/s        iron       0.60 -> 0.95 @ 0.20 m/s
sand       0.20 -> 0.75  @ 1.74 m/s        cast_iron  0.30 -> 0.69 @ 3.05 m/s
gravel     0.20 -> 0.83  @ 1.00 m/s        snow       0.10 -> 0.30 @ 4.12 m/s
copper     0.45 -> 0.66  @ 0.25 m/s
aluminium, granite, limestone, pine, rubber: within ~10%, now cited rather than merely lucky
```

★★ **Straw is the one that stings**: 0.05 was the target I calibrated the whole contact against
yesterday, and the measured value is **0.238** — nearly five times bouncier. Everything downstream of
it was tuned to a number nobody had ever measured.

**The velocity is part of the number**, and Goldsmith says so on the exact configuration the engine
models — two cast-iron spheres of equal size, plotted against relative approach velocity:

> *"data indicate that a definite value for the coefficient of restitution cannot be assigned to the
> impact of spheres unless their size, material, and impact velocity are specified initially."*

So `restitution_at_ms` is catalogued beside every sourced value and **declared unwired**, because a
linear contact has no velocity dependence for it to anchor. It is the input the nonlinear contact
needs, recorded now so the sourcing is not done twice.

**Configuration is recorded too, because `e` belongs to a pair, not a substance.** Same-material
sphere pairs are ideal (cast_iron); sphere-on-thick-slab of the same material is an accepted proxy
(copper, ice); a harder impactor onto a softer target is an **upper bound** and is labelled as one —
aluminium's number comes from a 440c steel sphere roughly 6× harder than the 6061-T6 puck, so the
plastic work goes into the aluminium.

**And a regression I had introduced the day before, caught here.** Nine entries (7 gases,
`water`, `crude_oil`) carry `restitution: 0.0` as a placeholder for "a parcel of this does not
bounce". A linear no-tension contact reaches `e = 0` only as ζ → ∞, so the new inversion clamps at
**ζ ≈ 50, c ≈ 70.7√k — 38.8× the old damping** — and drives a stable timestep 25× smaller for no
physical reason. The gas path already sidesteps it (`gas_contact_from_material` sets
`normal_damp: 0.0` and dissipates viscously); the liquids do not. Flagged in the catalogue, not
changed — what a liquid parcel's contact should be is a design decision.

## 2026-08-16 — the floor could not push up; and my explanation of why that mattered was wrong

★★★ **`pile::settle`'s floor was a 12.245 m/s² downward magnet with zero support.** It modelled the
ground by handing `granular::contact_accel` a ghost particle at `p − ŷ·2r` — a **fixed offset, not a
reflection** — so `|p − ghost|` was exactly `2r`, exactly `touch`, no matter how deep the rod had
sunk. `overlap` was therefore zero to within rounding, the repulsive spring is gated on
`overlap > 0.0`, and `coh_range = 0.15·radius > 0` kept the early-out from firing, so the ADHESION
term ran at full strength and pulled **down**. Measured directly:

```
rod sunk to 0.000269 m (radius 0.000538 m), gravity is -9.81 m/s²:
  ghost at a fixed 2r offset  -> a = -12.245 m/s²   (overlap 0.000e0)
  ghost REFLECTED through y=0 -> a = +85.197 m/s²   (overlap 5.378e-4 m)
```

The reflected control passing is what proves `contact_accel` itself was innocent: the fault was
entirely in how the ghost was built. The pull is `σ/(ρ·L)` = 6000/(1400 × 0.35) exactly, independent
of cross-section, and the same call also applied `μ·cohesion` = 9.80 m/s² of horizontal Coulomb
brake. Worst of all, the force triggered on the rod's lowest END while the position clamp acted on
its CENTRE, so an unsupported near-vertical blade sank its whole 0.175 m half-length — **325 contact
radii** — through the floor in 0.126 s with nothing under it.

**The fix is the engine's own law, not a second one.** `pile::floor_contact` now calls
`granular::terrain_contact_resolve` with `h = 0` and zero gradient — the same non-injecting
velocity/position constraint the grains and the camera shell already use, whose own doc names the
settling-storm history this module repeated — and the `centre.y = radius` clamp is deleted. Measured
after: `vel −1.0000 → +0.0000 m/s` (removed, never reversed), `dpos +2.689e-4 m` outward, energy
**monotone (rise from minimum 0.0%)**, and a 200-blade heap comes to rest in **0.80 s** where it
previously never did at all — the traced test went from 144 s to 5 s.

### ★★ Three adversarial audits confirmed the bug and refuted my reason for it

Worth recording in full, because the refuted reasoning is the kind that reads as rigorous:

- **"The position clamp does positive work every step; that is the pump."** No. Over one step the
  clamp's `+mgA·dt²` of position work is *exactly* the potential energy gravity removed in that same
  step, and its velocity zeroing removes *exactly* the kinetic energy the same step's velocity update
  added — net identically zero for any `A` (checked at 5, 9.81, 22.05, 50 → `0.000e+00`). In the
  regime in question it is a net **sink**: break-even is `V = 2g·dt` = 4.61 mm/s and the rod arrives
  at 5.18 mm/s. The magnitude never reached either — the ceiling with every rod clamped every step at
  the optimum is ~1.0e-3 J/s against a required gross of ~9.6e-3.
- **"The floor can never push up."** Wrong at the bit level, and the truth is uglier. `f_rep` is
  gated on `overlap > 0.0` but *dominated by its damping term*, not its spring. `overlap` is zero
  only in exact arithmetic; in f64 it lands ±1..30 ulp and comes out positive on 5–8% of in-zone
  steps, and the damper then fires at up to **+1320 m/s²**, ~100× the cohesion. A constant pull with
  a bit-randomised one-sided damper on top.
- ★★★ **The 9.1% energy rise was substantially a meter artifact.** `Sample::energy_j` is KE + `mgy`
  and nothing else, so the image cohesion — conservative per rod, since `axis` never changes and
  `lowest` is affine in `centre.y` — was an unaccounted potential well up to **9.54e-4 J deep per
  rod** against a mean per-rod traced energy of 1.3e-4 J. A rod merely *sinking* raised the trace with
  nothing created anywhere, and a single **isolated** rod with no neighbours showed a 10.2% rise from
  that alone. `Sample::energy_j`'s doc now says so: read a rise as evidence, never as proof.

The fix stands for the simpler reason that a floor which cannot push up is not a floor.

### ★★★ Necessary, and not sufficient — the residual scales with member count

```
 100 rods   settles 1.44 s
 200 rods   settles 0.80 s
 400 rods   still running at the 20 s cap, peak 0.384 m/s
```

Count-dependence is the signature of a rod-**rod** problem, which is exactly what the audits
predicted from a fact I had misread: the late rise happened while the heap's height *rose*, and
sinking into the cohesion well *raises* the trace while climbing out *lowers* it — so the floor bug
has the wrong sign to explain that window. Something really was lifting the top of the heap.

★ **And the statistic I was judging this by was too weak to see it.** "Rise from the minimum" is
`end − min`, which is **0.0% by construction whenever the run ends at its lowest point** — however
far the curve climbed in between. The 400-rod run did exactly that. Replaced with the worst DRAWUP,
the largest rise from any running minimum to any later sample:

```
end-vs-minimum +0.00%   ·   WORST DRAWUP +0.177%  (peaking at t = 18.77 s)
```

So the floor fix took the excursion from 9.1% to 0.177%, a ~50× reduction, and did not take it to
zero. Height still climbs 0.441 → 0.462 m over that window while mean speed decays, which is what
stored contact overlap converting into height looks like — the rod-rod spring potential is not in the
meter either. A statistic that can only report good news is not a measurement.

**And the rod-rod contact is running at bale softness.** `granular::contact_from_material` derives
stiffness as `E·r/m` from `mat.youngs_modulus`, which for straw is the **150 kPa BALE** figure — the
very category error the previous day's entry catalogued `youngs_modulus_stem` = 5.67 GPa to fix, now
shown to have a *live consumer* rather than only a future one. A hunt lens measured the heap running
at 99% of the speed at which a pair passes **through** itself: ~650× too compliant for the mass it
must stop, so blades tunnel instead of stopping each other. Using the fibre modulus makes the contact
**37,800× stiffer** and needs a **194× smaller timestep** (16.5 M steps per 20 s against 85 k), which
`granular.rs` already anticipates — *"a stiff contact is kept stable by implicit integration, not by
clamping"*. So it is blocked on an implicit contact solve, not on a constant.

Also flagged, open: `vel *= 1 − 2·dt` is a body drag applied to rods in **free flight**, a dial tuned
by outcome (Law V), and the native path lacks the `|v_t|/dt` friction clamp the GPU path has.

### ★★★ And the largest finding is not about the pile at all — docs/46 row 62

**No grain-grain contact in this engine reproduces its material's restitution.**
`granular::damping_for_restitution` returns `c = 2ζ√k`, and its own doc states the intent: *"This
makes how bouncy a contact is a material property, not a dial — the source of truth is
`Material::restitution`."* That calibration is for a grain against a **fixed wall**. `contact_accel`
applies `+a` to *i* and `−a` to *j*, so an equal-mass **pair**'s relative coordinate obeys
`ẍ + 2c·ẋ + 2k·x = 0` — natural frequency `√(2k)`, critical damping `2√(2k)` — and the realised
damping ratio is `4ζ√k / (2√(2k))` = **√2·ζ**. Every pair contact, every scene.

Measured twice independently (a workflow lens, then reproduced from scratch against the shipped
constants), on a dt-refinement ladder because a single-dt reading is off by 5%:

```
                                 e @ dt    dt/4     dt/16    dt/64
shipped (no-tension cutoff)      0.1476   0.1415   0.1402   0.1399
sqrt2 fixed ONLY                 0.2244   0.2161   0.2143   0.2138
sqrt2 fixed + tension allowed    0.0414   0.0481   0.0497   0.0498
                                                straw asks for 0.0500
```

**2.8× too bouncy — and the obvious fix makes it worse.** Correcting the √2 alone takes it to 0.2138,
because the dominant error is not the calibration but the `.max(0.0)` no-tension cutoff at
`granular.rs:203`, which truncates the dashpot's tensile phase and detaches the contact early. Both
corrections together land on 0.0498.

Every number is **dt-independent**, so the miscalibration is not the integrator's fault.

★★★ **It is not free, though, and I claimed it was.** Correcting the calibration doubles `c`, and
`granular.rs`'s own doc warns that *"explicit damping overshoots and pumps energy once `Z·c·dt` nears
2"* — so doubling `c` halves the coordination at which that bites, from Z ≈ 14.5 to Z ≈ 7.3, which a
heap reaches easily. Measured: the 400-rod pile at its old timestep went from a 0.46 m heap to a
**14.94 m** one, peak 4.88 m/s, energy drawup **+2075%**. The pile's timestep rule saw only the
spring (`0.1/√k`) and was silent about the damper; it now takes `min(0.1/√k, 0.1/c)`, ~2.75× more
steps for straw, and the trace returns to a **+0.000%** drawup. It also exonerates the timestep as an energy source: refining dt makes the
contact *bouncier*, so the production dt is a net damper worth ~9% of outgoing speed, and a pump you
could remove by halving dt cannot exist here.

`granular.rs:24-26` claims *"grain-grain contact conserves energy… verified on real hardware"* — but
that is the **GPU** path, whose implicit directional solve and `|v_t|/dt` friction clamp the native
path does not have. The native force law is labelled the *physics of record* and was never held to
the same measurement.

## 2026-08-15 — the heap never settled, and the four-second clock was hiding it

★★★ **`pile::settle` had no rest criterion, and the number it reported for a haystack was a snapshot
of a heap still in the air.** docs/46 row 60 recorded a settled packing of **0.0024 (3 kg/m³)**
against real loose hay's 0.029, named three reasons for the gap, and asserted the first — that a
capsule cannot BEND — was dominant. Measuring that assertion retired the headline instead.

**The module already claimed the check it could not perform.** Its doc said *"if a heap is still
moving at the end its packing is not a settled packing"*, and `Settled` carried no field that could
show it. The loop ran for a flat 4.0 simulated seconds and called whatever it had a heap.

**The engine already owned the answer.** `recohere::SettleGauge` is *the ONE settling gauge*
(docs/61): sustained quiet for `t_q = √(2Δ/g)`, with quiet meaning every member below
`v_q = √(2gΔ)`. Neither number is a dial. It had one flaw for this use — it hardcoded the voxel
world's 1 m cell, at which a 0.35 m grass blade counts as *quiet* below **4.4 m/s** — so the cell is
now a field (`SettleGauge::for_cell`), `new()` still means the voxel world's own cell, and
`site::fold_site` stopped mirroring `recohere`'s private constant with a hardcoded `1.0`.

**Asked properly, the heap does not settle.** 400 blades run the full twenty-second cap without
accumulating one `t_q` of quiet. `settle_traced` shows what they do instead:

```
   t_s    peak m/s    mean m/s   height m      energy J
  0.00     0.0830     0.02280      0.850     3.1177e-1
 12.01     0.6402     0.08031      0.270     ~2.60e-2   <- minimum
 20.00     0.3575     0.05654      0.306     2.8325e-2
```

Height bottoms out and **climbs back**; mean speed stops decaying and plateaus. Total mechanical
energy falls to 2.60e-2 J and then **rises 9.1%**.

> ★★ **CORRECTED THE NEXT DAY — see the 2026-08-16 entry above.** What this paragraph went on to say
> — *"gravity is the only thing doing work and every contact dissipates, so a dissipative pile that
> re-expands is proof the solver is manufacturing energy"* — **is not sound, and three adversarial
> audits killed it.** The trace omits any potential but gravity's, and the floor bug below was itself
> an unaccounted potential well, so a rod merely SINKING raised the number with nothing created. A
> single isolated rod showed a 10.2% rise on its own. The defect was real; this was not proof of it.
> Left in place rather than edited away, because the reasoning is the kind that reads as rigorous.

**And rods cannot rotate.** `Rod::axis` is written once at construction and never again — no angular
velocity, no torque, no moment of inertia, and a contact force found at an off-centre closest
approach is applied as pure translation. A dropped straw rotates to lie flat, which is the principal
way a rod heap densifies. Neither injection nor rotation was on row 60's list of three causes, and
both outrank bending, which cannot be measured through either.

**Bending is unblocked on data, though.** The catalogue was silent on the only stiffness that
matters here: `straw.youngs_modulus` is **150 kPa**, a bale being squashed, and the entry's own notes
already flagged that category error for `compressive_strength` and solved it once with a separate
`tensile_strength_stem`. Now `youngs_modulus_stem` = **5.67 GPa** and `rigidity_modulus_stem` =
407 MPa, from O'Dogherty et al. 1995 (four-point loading transversely to the stem, wheat cv. Mercia,
8–22% moisture w.b., which brackets this entry's declared ~15%). Two checks passed: the same paper's
tensile 21.2–31.2 MPa contains the pre-existing 25 MPa entry, and E/G = 13.9 against ~2.6 for an
isotropic solid, which is the axial anisotropy a fibre composite must show. `grass` gained
`youngs_modulus_culm` = 5.55 GPa (grass hedge stems, tall fescue among them, 2.6–8.5 GPa) and keeps
`youngs_modulus_blade` **NULL**, because a leaf blade is not a culm and none was found — an unknown
stays unknown at the boundary. Computing a blade's bending stiffness from the bale figure would have
been wrong by ~38,000× and would have looked sourced.

**Verified.** `recohere` 4 → 5 tests, its new one pinning that a finer gauge is stricter in both
halves by exactly √(Δ₁/Δ₂). All four `SettleGauge` consumers green (`recohere`, `site`, `matter`,
`simulation`). Materials 19/19, JSON valid. The row-60 tests now pin what the simulation SAYS: the
heap does NOT come to rest, and that assertion is written to fail upward when the injection is fixed.

**Two traps paid, both mine, and the second survived the fix for the first.** An un-armed gauge fed a
population released AT REST fires at exactly `t_q` — free fall from rest reaches `v_q` in exactly
`√(2Δ/g)`, so the criterion's two halves are the same two numbers and it is a dead heat decided by
rounding. Three of four ladder rungs reported "settled" at 0.09 s against a required 0.0947 s, and
the packing they reported was the release cloud's. Arming on first motion fixed that and did **not**
fix the next one: at the 0.044 m envelope cell `v_q` = 0.93 m/s sits *inside* the range of speeds a
falling heap has, so a 200-blade heap was declared settled at 0.34 s with its top still descending
and its mean speed still rising. The gauge must be asked at the scale the simulation RESOLVES — the
contact radius — not the coarser cell the envelope is reported on. The negative control that catches
both is physical and has no dial in it: **a heap cannot have settled before its highest member has
landed**, `√(2h/g)`.

## 2026-08-09 — the plants were behind the camera, and the negative control that said so

★★★ **Terra's flora draws.** 1,200 plants, 43,200 triangles and ZERO fragments — at every altitude,
for weeks — and the cause was none of the things this branch had named.

**What it was not.** The previous entry (below) named **reversed-Z**, from a probe reading
`ndc z = 0.997` against a 1:117,000 near/far ratio. One negative control retired it: draw everything
EXCEPT the ground, and the plants were still not there — black sky, stars, an intact horizon, no
plants. Depth and occlusion were innocent, and a change touching every depth comparison in both
scenes was called off before it was written. The `ndc z = 0.997` reading was real; it was one corner
of a mesh whose other corners were behind the eye, and reading one sample as the answer is what made
it look like a depth problem.

**What it was.** Projecting the flora mesh's own bounds with the frame's own matrices:

```
flora clip: ndc y [-110.6 -9.2]  w [-1.215e-6 -1.022e-7]  (model translate 34.6 m, alt 1.5 m)
```

All eight corners with **negative w** — the whole mesh behind the camera. And the offset was a
constant: `|anchor − eye|` came back as `|36.1 m − alt|` at 4000, 600, 300, 120, 40, 12, 3 and 1.5 m.

The elevation tiles stream in seconds after the scene loads and **revise the ground under the
camera** — the new ground probe shows Galway going 426 m → 24 m as they arrive. `build_flora` had
already baked the pre-tile number into its anchor, and its rebuild test asked exactly one question:
*has the camera moved 2 m horizontally?* So neither the tiles' correction nor an entire descent from
4 km to standing height could invalidate it. The plants hung 36 m in the air for the whole session.
From 1.5 m with the eye pitched down, 36 m overhead is behind you.

**The fix is to key the cache on its inputs.** `flora::Built` carries where we stand, how high the
ground under us turned out to be, and the eye height the angular budget was spent at. Ground is
checked at a quarter of a metre because the shortest plant the engine draws is a 0.35 m tuft;
altitude is checked by RATIO rather than difference, because the budget buys subtended angle and the
rule has to behave the same at 4 km and at 1.5 m. It lives in `terra::flora` rather than in the
wasm-only scene, so it is natively testable — three tests, each of which fails against the rule it
replaces.

★★ **Why it hid for so long, and it is Robin's point about the seam** (*"too much pollution between
duties"*): the renderer had BAKED a model answer, so it owned a copy the model could not correct.
Nothing was ever wrong on the GPU. That is why nine deploy-and-photograph cycles bisecting toward the
device found nothing, and why `renderer::Readback` kept truthfully reporting that the device held
exactly what was sent — it did.

**Two more findings, both recorded rather than fixed** (docs/46 rows 53 and 54):

- **Two answers to "how high is the ground here", still.** The mesh displaces its vertices by
  measured elevation PLUS generated sub-raster relief; `ground_disp_at` — which places the flora,
  stands the cannon and resolves the camera shell — returns the measured term alone. Measured at
  Galway: **+1.19 m** at the centre, **12.3 m worst over the patch** on the coarse raster, falling to
  **0.000 m** once tiles cover. Small where the camera stands, large where a descent has not yet
  streamed. Worse, the generated term is band-limited to the MESH's own cell, so the ground's height
  currently depends on how finely it is drawn — Law IV inverted.
- **The renderer computes the crater.** `globe.wgsl`'s vertex shader carries `crater_sink()`, a
  paraboloid excavation profile, while the engine's ground answer has no crater term at all. Robin:
  *"The engine understands craters — radius, energy, impact, velocity. The renderer should be
  blissfully free of these calculations and just render the world as best it can, represent what the
  assemblies/models are telling it."* Anything standing on the ground inside a bowl floats above the
  drawn surface by the crater's depth.

**Verified:** rig-photographed at Galway (`scripts/rig.sh terra_flora.mjs`) — plants visible from
standing height for the first time, dark hexagonal tufts across the foreground. 591/591 native,
`mod app` clean for wasm32. ★ Two defects the picture now exposes and the numbers confirm: the
plants are still extruded prisms (`GRASS_TUFT`'s assembly mesh), and 1,200 tufts at 0.106 m spacing
fill a **2 m disc** with painted albedo beyond it — from 12 m up the whole meadow is a speck, which
is the "clumped in one tiny area, suspiciously crater-like" Robin reported months ago, finally
visible for what it is.

## 2026-08-09 — the coordinates, and the renderer's own law

★★★ **The instrument gave the coordinates and the defect became specific.** Robin: *"at least now we
should be able to see the coordinates of the graphical elements and figure out what happened."*
Transforming known flora vertices with the EXACT matrices the shader receives:

```
flora clip[0]: ndc (0.409, -0.258, 0.997)  IN FRAME
```

**The plants are in frame** — and sitting at **z = 0.997**, jammed against the far plane. (Two other
samples come back with negative `w`: plants behind the eye, which half of them are.) Confirmed against
`fly_camera::view`: at 2 m altitude `near = (alt_disp*0.03).clamp(5e-9, 0.5)` = **0.06 m** and
`far = horizon*1.4` = **7 km** — a ratio of **1:117,000**, so `1 − near/z` puts everything past ~20 m at
z ≈ 0.997 and the whole visible world collapses into the last thousandth of the depth range. The ground
is drawn first and `depth_compare: Less` rejects anything not strictly nearer.

The named fix is **reversed-Z** (near at 1.0, far at 0.0, `Greater` compare), the standard answer to
exactly this ratio, and the existing `Depth32Float` attachment already suits it. It touches every depth
comparison in both scenes, so it is its own change with its own rig evidence. ★ Still not closed: a 5 m
lift should have put a plant against the sky where the clear depth is 1.0 and z = 0.994 passes — but
that probe predates the camera fix, so it needs re-running before anything is concluded.

★★★ **And the governance statement the split needed**, which I would have got wrong by importing a law
across the boundary. Robin: *"the renderer is all about approximation… it isn't bound by 'no fudge' as
long as it is trying faithfully to reproduce a meaningful, believable visual faithful to the real physics
presented by the engine."*

**Law V is a rule about what is TRUE. The renderer does not decide what is true; it decides how to show
it.** So: **the renderer may approximate HOW it shows what the engine says, and may never change WHAT
the engine says.** Reversed-Z, a star's PSF, a canopy texture and an interpolated frame are all
legitimate — a depth encoding carries zero physical content and nothing can interact with it. An albedo
nudged because it looks better stays forbidden, because everything interacts with an albedo. It is the
same test as the illusion rule, applied to quantities instead of geometry. `docs/68` §1b, and summarised
in CLAUDE.md.

**Verified.** 592/592 native, `mod app` clean for wasm32, all probes reverted.

## 2026-08-09 — the renderer can be asked what it holds, and it corrected me at once

**What.** docs/68 step 3, first increment — and the piece that had to come first for a reason that was
measured, not argued: bisecting one defect had cost **nine deploy-and-photograph cycles** because a
photograph was the only instrument this engine had.

`renderer::Uploaded` records what the CPU said it sent, at the moment it said it; `renderer::Readback`
fetches what the device actually has, and `verdict()` states the comparison in one line. The readback is
**deferred** — requested on one frame, collected on a later one — because a browser cannot block on
`map_async`, and a question to another processor arriving later is the honest shape rather than a
limitation. It is also the shape the eventual cross-thread protocol needs, so it is not throwaway.
Dynamic mesh buffers gained `COPY_SRC`: a buffer the engine cannot read is one it can only reason about.

★★★ **It disproved my own conclusion on its first use.** I had bisected the flora defect to the vertex
buffer's contents — the one link verified on the CPU and never on the device. The device's answer:

```
terra-flora vertices: the device holds what was sent (6,672,468 bytes, 5,601,074 non-zero)
terra-flora INDICES:  the device holds what was sent (1,895,040 bytes = 473,760 x 4)
```

Position-sensitive matches, both of them — and the index buffer takes a *different* upload path
(`mapped_at_creation` + copy rather than `write_buffer`), so that was worth checking separately.

**One deploy cycle to overturn a wrong conclusion, against the nine it took to reach it.** That ratio is
the argument for the whole split, and it was Robin's hint, offered twice before I weighted it properly:
*"I've got decades of experience behind me informing my hints."* Recorded.

★★ **Where that leaves the defect: a contradiction, not a mystery.** Geometry, indices, uniform,
pipeline, draw call, vertex layout, depth and camera are all now verified — and the picture shows
nothing. One of those checks is therefore verified in a way that does not mean what it appears to, and
finding which is a much better question than the one I started with.

**Verified.** 592/592 native, `mod app` clean for wasm32, deployed. The readback is one-shot per upload
and stops entirely once the device confirms a match, so the steady state costs nothing.

## 2026-08-09 — bisected to one link, and the instrument that does not exist

**What.** The flora defect is now bisected to a single link, by swapping the two halves against each
other:

- flora mesh + **segment's** uniform → nothing
- segment mesh + **flora's** uniform → **the frame changes** (mean level 121.86 → 99.36)

So the flora's uniform, pipeline, bind group and draw call are all functional, and **the fault is the
flora vertex buffer's contents not reaching the GPU** — the one link verified on the CPU side and never
on the device. A buffer of zeros makes every triangle degenerate, which is exactly zero fragments with a
correct index count, which is what the picture shows.

★★ **And the instrument to confirm it does not exist.** The engine's `wgpu` is pinned to the webgpu
backend only, so nothing in-process can create a native device or read a buffer back; `tools/gpu-verify`
and `tools/sph-verify` are standalone crates with their own `wgpu` for that reason, and can only run
REPLICAS of the shipped code. The engine cannot look at its own GPU state. The only instrument available
is a photograph — and bisecting this took **nine deploy-and-photograph cycles**.

Robin, watching that: *"remember my hint about separating the renderer from the engine itself; I think
that will add observability opportunities that can help resolve this type of situation faster."* The
count is the argument, and I had under-weighted it — `docs/68` §6b now carries it, because on this
evidence observability may be the largest benefit of the split rather than a side effect. ★ The same gap
is already owed at `docs/66` §9 for `atmos.wgsl`'s hand-mirror; **two independent hunts arriving at one
missing capability** is what makes it a capability rather than an errand.

**Verified.** 592/592 native, `mod app` clean for wasm32, probes reverted, deployed.

## 2026-08-09 — a placement is not a movement; and the flora hunt's second round

**Merged #104 to `main`** (`cfc0f66`) — 60 commits, a real merge so they stay reachable, branch deleted,
`main` alone as the steady state again. CI was green on the merge head; the earlier red was a GitHub
runner outage (*"The job was not acquired by Runner of type hosted"*) and the two jobs that did get
runners had passed. The `--admin` exception was named on the PR rather than used quietly.

★★ **THE CAMERA WAS RESTING ON MOUNTAINS IT NEVER VISITED.** The camera is matter, so its contact sweep
runs from where it last was to where it is going — correct for a camera that WALKS, wrong for one that
is PLACED. `place_camera` set the fly camera and left `last_eye_m` holding the previous eye, so the
sweep ran a straight line to the new continent, resolved against the highest ground it crossed, and left
the eye on a ridge nowhere near the request.

What made it hard to see is that **the shell's own fix-up then recomputed `alt_m` to match**, so the HUD
read a plausible 11 m where 1.7 had been asked for — self-consistent and wrong. Measured: eye 60 m above
the ground; after clearing the swept path, the same call reads **2 m**. The same trap sat in
`clear_camera_pose` and `camera_follow`; all three clear it now, because the rule is general — **any
verb that places the eye rather than moving it has no swept path.** `docs/46` row 51.

**And the flora still does not draw**, which row 51 said it would not claim to fix.

★ **Every earlier probe had been confounded by that 60 m.** Plants lifted 200 m were ABOVE a frame whose
eye was 60 m up — not hidden by anything, which is why that anomaly never made sense. Re-run with the
eye genuinely at 2 m: plants lifted 5 m, self-lit, tinted magenta at 30× — **still zero fragments**. So
it is not depth and not occlusion.

★★ **And I closed a blind spot in my own instrumentation.** The first bounds probe used `f32::min`/`max`,
which **ignore NaN** — a buffer full of NaN would have reported perfectly clean bounds. Re-probed
explicitly: 151,647 verts, 473,760 indices, max index 151,646 (exactly verts−1), **non-finite 0**. The
data is perfect and nothing rasterises.

What is left is now very small, and it is the one link verified on the CPU side and never on the GPU
side: whether the vertex buffer's contents actually reach the device. A readback after submit is the
next probe — which is precisely what `tools/gpu-verify` exists for, and the same gap `docs/66` §9 owes
for `atmos.wgsl`'s hand-mirror.

**Verified.** 592/592 native, `mod app` clean for wasm32, all probes reverted, deployed.

## 2026-08-06 — the eye and the plants disagree about ground level by sixty metres

**What.** Continuing the hunt for why the flora draws and cannot be seen, after checking the vertex
layout (`pos`/`nrm`/`col`/`mat`/`rough` at 0/12/24/36/40, 44 bytes — identical from both producers, not
the bug) and mutating the plants to self-lit magenta at 30× (**zero** flora pixels; the 13 that matched
were the pink HUD button in the corner).

★★★ **So I printed the one quantity in the chain nobody had ever measured — the model translation
actually used:**

```
flora xform: |anchor|=1.000017  |eye|=1.000026  |delta|=9.411e-6  (59.96 m)
```

The camera is **60 m** above the flora's anchor while `fly.alt_m` says it is **1.7 m** above the ground.
The transform itself is correct — the first frame after a rebuild reads exactly 1.70 m — so what is
wrong is that `view.eye` is built from one ground height and `build_flora`'s anchor from another.
`TERRA_RELIEF_EXAG` is 1.0, so it is not exaggeration. **The plants are placed ~58 m below the surface
the camera is standing on.**

**This is Law II at the place it hurts most: two answers to "where is the ground here."** Robin predicted
it while the hunt was running, before the number existed: *"the model needs to own ground level at all
coordinates and be able to place assemblies there. Almost as if an assembly is aware of its own
properties and can then own/position other assemblies for the engine and renderer."* That is the fix —
one owner, the Earth assembly, answering the question once for the camera, the mesh, the flora, and
anything else placed on it. Today `view_basis`, `ground_disp_at` and the segment mesh each arrive at it
their own way.

★ **Closure is NOT claimed.** A 200 m lift probe should then have floated the plants into view and did
not, so either that probe ran against a different camera state or a second cause sits behind this one.
The 60 m is measured; the explanation is not finished. Recorded as `docs/46` row 50 in exactly those
terms, because a half-explanation written up as a whole one is how the seasonal claim went wrong in
August.

**Also today** — `docs/68` step 2, the renderer deciding fidelity: `render::Fidelity` replaced three
constants inside `build_flora`, the worst of which applied ONE altitude cutoff to every plant when the
answer varies with size (a 0.35 m tuft is worth resolving to 622 m, a 15 m oak to 26.7 km — a factor of
forty). And the angular resolution is now DERIVED from the viewport rather than declared at 1 mrad.

**Verified.** 592/592 native, `mod app` clean for wasm32, every probe reverted, production redeployed
clean.

## 2026-08-05 — the flora is drawn and cannot be seen

**What.** Robin asked to see the trees. There are none — at any altitude, at any site — and after a long
hunt the answer is not "here is the bug" but a bisection clean enough to act on.

**Two real defects found and fixed on the way**, neither of which changed the picture:

★ **The budget was a crater** (`docs/46` row 48). `scatter` ended `sort_by(distance); truncate(budget)`,
which is a way to bound a count and not a design. Grass at a 0.35 cover fraction is ~31 plants/m², so
1,200 of them are exhausted inside `sqrt(1200/(31π))` = **3.5 m** — a disc of columns centred under the
camera. Robin had seen it and said so months of context earlier: *"the columns were clumped in one tiny
area in center of viewport, suspiciously crater like."* Now spent on the ANGLE a plant subtends.
★★ And I claimed I had broken it with the morning's lattice change. **I had not**, and the correction is
arithmetic: cover used to set spacing (`crown/frac`) and now sets occupancy (`crown`, probability
`frac`); both are a density of `frac/crown`. Identical.

★★ **No oak could ever appear from standing height, at any budget** (row 49). `build_flora` scanned ONE
disc for every kind, sized `(alt * 8).clamp(6, 120)` — 13.6 m at eye height, while oaks sit 16 m apart.
A query disc smaller than a lattice's spacing cannot contain a single one of its cells. That number was
derived from nothing. Each kind now derives its own reach from its density and the budget, which is both
correct and cheaper, and the mesh went from 43,200 tris (all grass) to 157,920 (a real mixture).

★★★ **And still nothing draws** (row 50). What is confirmed working: `scatter`'s output; the placement
transform, reproduced NATIVELY — a tuft 3 m out lands at **3.077 m**, standing **0.350 m** tall; the
uploaded buffer, probed live — 151,647 verts, 473,760 indices, **0.02–251 m** from the anchor; the draw
call, which logs itself every frame; `Part::along`; and an unfiltered console with no wgpu error at all.

What is eliminated, each probe deployed and photographed: lifting every plant **3 m** (not buried by the
ground mesh), lifting **200 m** (not a ground-height disagreement at any plausible scale), and drawing
them with the SEGMENT's own uniform — the one the visible ground uses — which also showed nothing.

**So every model-side cause is eliminated and the picture never moved.** That is the evidence for
`docs/68`'s seam: the fault is on the renderer's side of the line. Robin, twice, while this was going on:
*"I feel like you're solving a problem that would be solved more elegantly by a separated, multi-threaded
ray-casting renderer that could make choices between textures and meshes."* The bisection agrees with her.

★ **A slip worth recording**: I cited `docs/46` rows 48 and 49 in code comments and commit messages
before writing them. The numbering gate checks uniqueness and contiguity, so it passed — a citation to a
row that does not exist is invisible to it. Rows added; a gate for dangling citations is not.

**Verified.** 590/590 native, `mod app` clean for wasm32, production redeployed clean (a 1000× scale
mutation had been live during the hunt).

## 2026-08-05 — the trees stay put, and a test found two of them wearing one identity

**What.** `flora::scatter`'s lattice is now a fact about the GROUND rather than about the observer
(`docs/46` row 47, closed). Spacing comes from the kind's own crown, cells are indexed from a global
origin, and each row's east-west spacing comes from the ROW INDEX rather than from the camera. Cover no
longer resizes the lattice — it decides OCCUPANCY cell by cell, which is what a cover fraction means,
and which also makes density follow the cover at each plant's own position instead of the one sampled at
the query centre.

Two tests: the same ground asked from three centres 4–9 m apart returns the same plants, with the same
ids, positions, yaw and scale; and two species sharing ground never share an identity. Robin: *"different
flora types have different spacing, so lattices will overlap"* — they must, since grass grows under an
oak, so the lattices are independent by design and the kind goes into every hash.

★★ **And a test looking for something else found an ID COLLISION.** `InstanceId::derived` combined its
inputs as `(x·A) ^ (z·B) ^ (salt·C) ^ (index·D)` — which is not a hash, it is four numbers laid on top of
each other — and cells (−3, 1) and (3, −1) came back with one identity. **A collision means damaging one
tree damages another**, so a bus crushing a tree in front of you splinters one behind you. Now mixed
sequentially (FNV, then a splitmix64 avalanche) and pinned by
`a_wood_of_cells_never_repeats_an_identity`, which walks 640,000 cells across four salts.

★ **The view cone, and the line it draws.** Robin: *"let's try to scope to what is visible… if trees
overlap the region behind, there's no need to spend compute on them."* Right, and it lands exactly on
**Law IV**: the camera changes REPRESENTATION, never EXISTENCE. So `Region` now carries an optional
facing, and the distinction is in the type — **a renderer asks a cone, physics asks the ball.** The
hidden tree still stands in the way of the bus. `looking_narrows_what_is_described_and_changes_nothing_about_it`
asserts a cone returns a strict subset, identical in identity and position, which is what caught the
collision.

★★★ **Damage has a resolution too.** Robin: *"if that bus crushes 30 trees, we know it. Until it's
visible we don't have to worry about which way they fell or how they splintered."* That is Law III
applied to consequences instead of to matter: "this trunk is 40% gone" is the cheap true statement and it
answers mass, extent, whether the tree still stands and what the bus lost. Which way it fell is a finer
description of the same event. The constraint that keeps it honest is docs/63's convergence invariant
generalised — **resolving further must not change the coarse answer** — so splintering must conserve the
mass the integrity fraction already spent. Written into `Damage`'s own doc, with the resolved counterpart
named: per-part fracture through `Connection`s and `fracture_strength`, producing `damage::Fragment`s,
all of which exist.

**And Robin's steer on where the effort goes:** *"I'm more concerned with getting things right in the
first brush then optimizing."* The measured cost of the absolute lattice (~220k cells for grass over a
25 m disc, 1.7× the old one) is recorded in place with two honest ways down, and neither is being taken
until a rig measures a rebuild in a real scene.

**Verified.** 581/581 native, `mod app` clean for wasm32.

## 2026-08-05 — containment: a rule and its exceptions, and the trees that move when you walk

**What.** docs/67 step 4. A planet contains ~10^12 trees and no list of them, so containment is **a RULE
that answers "what is in this region" plus a set of EXCEPTIONS the container remembers** — and what makes
that affordable is Robin's scalability law: a pristine oak has nothing worth storing, because the rule
regenerates its placement and the TYPE answers everything else.

★ **The crux is derived identity.** An exception has to NAME the thing it is an exception to, and the
rule cannot remember what it generated — remembering is the thing being avoided. So the rule derives each
instance's id from WHERE IT IS (`InstanceId::derived`), by the same hash that decided it was there. A
hash rather than a counter, because a counter depends on generation order, which depends on which region
was asked about, which depends on where the camera went — and then looking at a meadow from the other
side renames every tree in it.

**Measured, not argued** (six tests): a forest of 2,500+ generated trees costs the container **zero**
bytes; the same region answers identically however often it is asked, and from a different centre; a
crushed tree stays crushed while every neighbour stays byte-identical; **a forest ten times larger costs
exactly the same to remember** (10 damaged = 10 entries, either way); handing back a pristine instance
FORGETS it rather than storing it, so the invariant is enforced at the door; and a container remembers
both an absence (its rule keeps generating a felled tree) and an arrival (a bus, which no rule produces).

★★ **And wiring it to the real rule found a real bug, which Robin had asked about explicitly.**
`flora::scatter` is *not* a pure function of position. Its cells run `-n..=n` about the QUERY CENTRE, and
the cell size comes from the cover fraction sampled at that centre — so the lattice is anchored to the
camera. Move and the whole stand regenerates somewhere else. Robin, 2026-08-04: *"so trees don't move to
different positions when one turns one's head away and turns back."* The module's own doc claims the
property (*"the answer cannot depend on when or whether anything looked"*) and it is half true: the hash
is stateless, its inputs are not absolute. Terra only rebuilds after 2 m of movement, which is why it
reads as stable until it jumps. Recorded as `docs/46` row 47.

The fix is the one containment needs anyway: **index cells in ABSOLUTE coordinates**, which means the
spacing must come from the KIND's own crown rather than the local cover fraction, with cover modulating
density by skipping cells instead of resizing the lattice. Then a tree's cell is a fact about the ground
rather than about the observer — which is Law IV — and its derived id is stable, which is the
precondition for a bus being able to crush one.

**Verified.** 577/577 native, `mod app` clean for wasm32.

## 2026-08-05 — Earth, described as an assembly, weighs the same Earth

**What.** docs/67 step 5, the half that can be done without replacing anything: `LayeredBody::as_assembly`
turns a body into parts, and a test pins the two descriptions against each other. Robin's argument was
*"a planet is an accretion of debris bound by its own gravitational effects which we've worked hard to
model"* — this makes it a number instead of a claim.

Measured, same Earth both ways: **mass agrees to better than 1e-12 relative**; the atmosphere part
carries exactly the declared 5.15e18 kg; the shells tile the sphere with no gap and no overlap; the
centre of mass is the centre; and the assembly reaches **~97 km past the rock**, because its outermost
component is its air. The Moon takes the same call, gets no atmosphere part, and ends at its surface —
no branch anywhere.

★ **`Shape::Shell`.** `Tube` was already the cylindrical version, so this was a missing variant rather
than a missing idea — and without it nested `Sphere`s counted Earth's core five times over.

★★ **The obstacle docs/67 did not predict, found by attempting it: a part could not say its matter was
COMPRESSED.** `mass = envelope × packing × density` reads the catalogue's surface-condition density, and
a planet is mostly not at the surface — Earth's lower mantle is peridotite at 4500 kg/m³ against a
reference near 3300, a 36% difference no packing fraction can hold, since packing is clamped to 1
because it means void.

I first proposed folding the two together into one "density ratio" and lifting the clamp. **Robin
settled it in the opposite direction with six words** — *"We know the difference between sand and
gravel. Or sand and sandstone."* Random close packing is ~0.6 for BOTH sand and gravel; what differs is
grain size. Sand and sandstone are the same grains at nearly the same packing, and one flows while the
other holds a cliff, because in sandstone they are cemented. So **packing is a lossy summary of an
ASSEMBLY** — resolved by grains with a size, and with or without `Connection`s, which is already in the
type system — while **compression is a STATE of a substance**, resolved by the EOS at the local
pressure. Different resolved counterparts, so different fields. Both now say so in their own docs.

**What this is not.** It converts; it does not replace. Nothing reads Earth as an assembly yet, and the
surface rasters are still not parts. But the claim that a `LayeredBody` is a de-resolved assembly of
matter is now checked by arithmetic rather than asserted in prose.

**Verified.** 571/571 native, `mod app` clean for wasm32.

## 2026-08-05 — type versus instance, and the dependency it walked straight into

**What.** docs/67 step 2. `broadleaf-tree-oak.json` is a species; the tree at 53.1°N is an individual.
Until today the engine had only the first, so **damage had nowhere to live** — `terra::flora::Sited`
carried lat/lon/kind/yaw/scale and no state at all, and a bus cannot crush a tree that has no state to
be crushed in.

★★ **The design constraint that shaped it: this must not become a FIFTH "thing at a place".** Four
already exist and each is a view for one consumer — `orbit::Body` (pos/vel/mass, for the integrator),
`accretion::Body` (+rho/radius/ang_mom/thermal, for clumping), `interaction::BodyState`
(+radius/strength/air, for contact), `render::Drawn` (for drawing). None says which assembly it is an
instance OF, none has an attitude, none carries damage, none knows what contains it. So `Instance` is
**the thing they are projections of**: it holds only STATE — identity, placement (position + attitude,
*in a container's frame*), motion, thermal energy, damage — and everything definitional is asked of the
TYPE. `Instance::body_state` lives in the same file so a view cannot quietly disagree with the instance.

Mass is deliberately not a field, though Robin's property list names it: ten thousand oaks would carry
ten thousand copies of one oak's mass. It is derived from the type and reduced by this individual's own
damage, through the same envelope × packing × density the definition uses — so half of every part is
half the mass, with **no damage-to-mass curve anywhere**. Same for extent, temperature and strength.

**Verified** (five tests): two instances of one oak share every definitional number and nothing else;
tearing the crown off one reduces its mass AND its reach while leaving the other pristine and **the
species untouched**; a gun placed in a ship's frame goes where the ship puts it when the ship turns,
with no change to the gun; the collision projection reports what the instance says; and the same joules
in a half-burnt tree is a higher temperature than in a whole one, because there is less matter to heat.

★★ **AND IT HAS NO CONSUMER — filed as `docs/46` row 46 by its author, on the day it was written.**
"The law is built and proven, then wired into one place or none" is this repo's most repeated failure
(docs/48), and the only defence is naming each instance of it out loud rather than intending to wire it
later. The reason here is a real dependency and the migration order predicted it: the obvious first
consumer is Terra's cannon, whose `cannon_at` is `(lat, lon, bearing)` — a GEOGRAPHIC placement, which
becomes a `Placement` only when the gun can be *within Earth*, and that needs Earth to be an assembly
with an id. **Step 5.** Robin, on being told: *"Agreed, this is part of why Earth must be an assembly."*

The second candidate fails for the other predicted reason: `flora::Sited` is regenerated from a position
hash every rebuild, so an instance placed there would not survive a frame — the derivable-rule-plus-
exceptions problem, step 4.

**Verified.** 568/568 native, `mod app` clean for wasm32.

## 2026-08-05 — a planet is not an assembly, and the docs said it was

**What.** Asked whether the Earth assembly contains plant assemblies, I answered that Earth is a
`planet::LayeredBody`. Robin: *"WHAT? Everything we've done is supposedly building an assembly of earth,
and you blithely inform me it is a LayeredBody? … A layered body is either a bad assessment or the last
couple of days work with Claude are a lie."*

**The assessment was right and the DOCUMENTATION was the lie.** `assets/bodies/earth.json` carries
`layers`, `atmosphere_mass_kg` and `surface` — no `parts`. `assembly::Assembly` describes **six**
objects: cannon, charge, shot, oak, spruce, grass tuft. Every planet is the other format. Meanwhile
`docs/65` §4 was titled *"Where it stands, honestly"*, counted 79 scene-called methods and three scene
structs, and **never said that no planet is an assembly** — and the architecture page shipped to
integrity.bothead.net said *"adding a species, a vehicle or a planet is adding an assembly"* in the
present tense. Two days of work were described in assembly language on top of that silence. All three
are corrected; the violation is `docs/46` row 45.

★★ **Robin's argument for why it is ONE thing, not two, and the engine already proves it both ways:**
*"A planet is an accretion of debris bound by its own gravitational effects which we've worked hard to
model."* The round trip is built and tested — `HydroBody::particalize(&LayeredBody, n)` turns layers into
particles, `accretion::sample_layers(...)` reads layers back out of particles. So a `LayeredBody` is not
a different KIND of object: it is a **de-resolved summary of an assembly of matter**, exactly the
relationship `Derived` already has to `Assembly::parts`. The split is lineage — layers came from the
giant impact, assemblies from the cannon — not principle, and it is the same shape as row 1
(`Aggregate` vs the voxel `World`), which was closed by unifying rather than justifying.

★ It is also the **fifth** arrival of the substance-versus-assembly distinction. Row 35 counted four and
said it *"wants to be a first-class idea rather than a lesson relearned."*

**Built today, small and load-bearing:** `Shape::reach_m` / `Part::reach_m` / `Assembly::reach_m` — an
assembly ends at the outermost boundary of its outermost component. Not "where its air ends", which was
my first wording and which Robin corrected: naming the rule after air teaches the engine a special case,
when the identical question is asked by a tree's canopy, a ship's mast and a cannon's muzzle. It has a
consumer immediately: `ballistics::fire` was taking a gun's lowest matter from `equivalent_radius_m`, the
radius of a sphere of the same VOLUME, which for a barrel is off by more than six times.

**Designed, not built:** [`docs/67`](docs/67-everything-is-an-assembly.md) — the unified model. Robin's
seven assembly properties, the eight I think are missing (extent-before-detail; containment as a
DERIVABLE rule plus exceptions, because a planet holds 10^12 trees and cannot list them; type versus
instance, since damage has nowhere to live today; runtime re-parenting; per-actor cadence; a
bidirectional signal; cross-resolution agreement; temperature and frame), the per-assembly collision
engine with its one hard rule — **one implementation, many instances** — and a migration order whose
guard rail already exists: `one_earth_tests::the_three_scenes_read_one_earth` asserts digit-identity
across three scenes reading Earth, so any migration that moves a number fails.

**Verified.** 563/563 native, `mod app` clean for wasm32. The correction to the architecture page is
deployed, because a diagram that quietly runs ahead of its engine is how a model stops being checkable.

## 2026-08-05 — Earth got a sky, and it is the air

**What.** Robin, on where a sky belongs: *"Sky must be a component of Earth assembly, no"* — and on
what should draw it: *"making ray-tracing work in the engine… It doesn't have to be very sophisticated
ray tracing… Sun is close to a point source."* Both, in one integral. Design: [`docs/66`](docs/66-the-sky-is-the-air.md).

★★ **The closed form was the wrong integral, not an approximate one.** `rayleigh_veil` is the analytic
solution of ONE geometry — a slab seen from outside, looking down — where the sun path and the view path
shorten together, which is the only reason it collapses. Stand on the ground and look up and that
pairing inverts. (The orphaned `sky.wgsl` used it anyway, with `mu_v = ray.y`, which is also why it could
only ever be a sky for a flat world.) So the law is now the marched integral,
`atmosphere::air_inscatter`, mirrored line-for-line by `shaders/atmos.wgsl`, and **`rayleigh_veil` is its
analytic special case** — kept, and used as the reference the march is pinned to (agreement **under 1%**
in the plane-parallel limit). One law, and the geometry decides which face of it you see.

Everything below falls out of that one integral. None of it is drawn on:

- blue overhead, pale at the horizon — path length, band by band;
- **red at sunset** — the blue is removed from the SUNLIGHT before it can scatter;
- **twilight** — the low air sits in the planet's shadow while the air above it does not, which
  **retires a declared number**: `twilight_half_angle`'s `sqrt(2H/R)` ramp existed because a flat slab
  has no geometry that could produce twilight;
- aerial perspective — the same integral, stopped at the surface point;
- a glowing limb — rays that miss the ground still cross lit air.

**Why it is a component of the body.** `AirColumn::of_body` is the only place a declared mass of air
becomes optical depth and scale height, and both scenes hold one from the same body. `render::SkyVeil`
draws what it is handed and has no opinion: hand it a body with no air and it draws nothing, with no
branch — the Moon's black sky needs no code. **A scene gained no new verb** (the docs/65 ratchet is
unchanged at 57).

**Verified** — `web/rig/terra_sky.mjs`, 2560x1600 on the 5060 Ti, and **every claim is a difference
against a frame that must not show the effect**. The control is a new world, `worlds/earth-airless`: the
same Earth, same ground, same camera, **zero kilograms of air**.

| | sky R/G/B | |
|---|---|---|
| noon, horizon | 69.0/121.7/215.2 | B/R **3.12** |
| sunset | 74.4/80.0/63.6 | B/R **0.85** |
| night | 2.7/2.9/3.6 | stars only |
| **airless noon** | **2.7/2.9/3.6** | **stars only** |

The daylit sky is blue and **it is the AIR** (zenith 52/95/185 with air, 2.7/3.0/3.7 with none, and the
GROUND is still lit in the control — it removes the sky, not the sun); night has no sky; sunset reddens
with nothing changed but the clock; distant ground is veiled by the air in front of it.

**What the rig caught that I got wrong, twice.** (1) The first "sunset" frame was barely redder than
noon, because at 53°N in June the sun is up 16½ hours and 90° of hour angle leaves it 20° high. The rig
now computes the hour angle from `cos H0 = -tan(phi)tan(dec)` — the same relation `solar::day_length_hours`
uses — rather than my guess. (2) An assertion demanding that the sunset be redder TOWARD the sun failed
at 1.17 against 1.17, and **the assertion was the thing that was wrong**: in single scatter the reddening
is set by the SUN's path length, which for a sun on the horizon is the same however you turn your head.
Only the brightness varies across azimuth, through the phase function. Corrected in place with the
reasoning, because a test that fails for a physical reason is evidence.

★ **Stars now go out at dawn for the reason they really do.** The first sky frame had them plainly
visible through blue daylight. The cause was not the air (at zenith it passes ~90% of the blue) — you
cannot see a star in daylight because **the sky is brighter than it is**, and that is a statement about a
SUM, which never happened because every pass tone-maps its own output. The star pass now evaluates the
sky along its own ray with the same chunk and outputs `tonemap(L_sky + L_star*T)`, per band. What is left
is recorded rather than tuned (**docs/46 row 43**): the star pass carries exposure 80 while everything
else carries `SUN_GAIN = 22`, and at the daylight zenith the brightest pixel is **+128% above the sky
mean** where a real one is ~0.01%.

**Retired.** `veil_column_fraction` — the flagged stand-in that scaled a whole-column veil by
`1 - e^(-h/H)`; at 1.7 m that is 2e-4, identical for every pixel however distant, so the ground came back
**bit-identical with and without an atmosphere**. And the painted background: both scenes cleared to
`0.01/0.01/0.03`, a declared dark blue with nothing emitting it, which was also the entire "black" sky
the first night measurement read. Space is black.

★★ **A shader nobody compiles is not a feature, and now a machine says so.**
`laws::compiled_shader_tests::every_shader_is_compiled_by_something` is the gate that would have caught
this in the first place — `sky.wgsl` sat orphaned for weeks while every atmosphere test passed, because
they all asked whether the optics were right and none asked whether anything ran them (the docs/48
pattern). It caught **two more orphans on its first run**: `rayleigh.wgsl`, orphaned minutes earlier by
this change, and `particles.wgsl`, superseded by `matter.wgsl` in **July**. Both deleted.

★ **The screenshot ceiling was mine.** Robin: *"your screen shots are pretty low res… I do want us to be
able to verify high quality textures."* The render Xorg was configured `Virtual 1280 800` and the rig
fleet had **eighteen different hardcoded viewports**, the smallest 480x320 — and the rigs that fill the
public gallery were among the smallest. Now 2K (Robin's call), one shared `VIEWPORT` in
`web/rig/_launch.mjs` with 43 rigs moved onto it at the same 16:10 aspect, and `start-render-xorg.sh`
RESTARTS a server that is the wrong size instead of silently handing the next session a cap.

**Owed** (docs/66 §9): a GPU pin for the WGSL mirror — it is a hand-copy, checked by reading, which is
exactly the confidence level this project has learned not to trust; one exposure; a photographed limb
(Terra's camera turns to look straight down above ~60 km, so it cannot be aimed at one); and tone-mapping
ONCE into an HDR target, which is the deep version of the star fix.

## 2026-08-05 — the colour was never arriving, and Terra has no sky

**What.** Two defects found by chasing one observation of Robin's — *"the engine seems to be rendering
the color without taking available light into account… Grass shouldn't be apparently brighter than
everything else at night, right?"*

★★★ **The vertex colour never reached the picture.** `globe.wgsl` computed `albedo = grain * u.tint`,
where `grain` is the dominant material's triplanar texture; `i.col` appeared in that shader **only
inside comments**. So the land-cover MIXTURE and the SEASON were computed per vertex and discarded.
Proved by mutation rather than by reading: every land vertex set to magenta changed nothing on screen.
After the fix, the same mutation turns the ground magenta.

The fix is not "multiply by the colour" — the texture already IS the material's albedo and multiplying
two squares it, which is precisely why the value had been dropped. The vertex now carries a **ratio**:
the mixture's seasonal albedo over the dominant material's flat albedo. `SurfaceSample::albedo` became
`albedo_ratio`, and the rename made the compiler find all four producers — one of which I would have
missed.

★★ **This retracted yesterday's headline.** *"Ireland turns"* was reported from an R:G shift across
Jun–Dec. With the colour discarded, that cannot have been the leaves: it was the sun's own elevation at
45°N (≈68° in June, 21° in December) reddening through the atmosphere. A **negative control** is now
part of the rig — the Sahara, which has no senescent material at all — and it is damning: with colour
now arriving the Sahara shifts **+0.0199** across the year against Ireland's **+0.0150**. A place that
cannot turn moves more than a place that can. The seasonal signal is real in the material and smaller
than the lighting confound in the picture.

★★★ **And Terra has no sky.** `shaders/sky.wgsl` is compiled by nothing — absent from every
`include_str!`. Its header says *"for the terrain scene"*; that scene died in July and its successor
died on the 3rd. Terra lights the ground correctly and veils it, but the sky region falls through to
the star field, so a daylight frame near the ground is lit grass under a black starfield. That contrast
is what read as luminous grass. Measured: the night side IS correctly near-black and identical over
sand, forest and open ocean.

**Robin's framing for the fix, and it is the design**: *"Sky must be a component of Earth assembly."*
The atmosphere is matter Earth already declares; the engine should render what that matter does to
light rather than a scene owning a sky.

**Verified.** 550/550 native, `mod app` clean for wasm32, deployed. Permissions widened 42 → 97 rules;
blanket `sudo:*` deliberately excluded in favour of the specific host operations that were authorised.

## 2026-08-04 — Ireland turns, and the Serengeti turns the other way

**What.** The seasons reach the ground. Measured R:G of the ground through the year, on the 5060 Ti:

| site | Jun | Sep | Oct | Dec | |
|---|---|---|---|---|---|
| Maine | 0.6886 | 0.6908 | 0.6939 | **0.7005** | reddens → autumn |
| Ireland | 0.6855 | 0.6879 | 0.6904 | **0.6984** | reddens → autumn |
| Serengeti | 0.6875 | 0.6901 | 0.6867 | **0.6855** | greens → spring |

**Nothing told the Serengeti to run backwards.** At 2.3°S its December is its growing season, and that
falls out of the axial tilt through the solar declination — the same declination the terminator is drawn
with. Hue rather than luminance, because at 45°N the noon sun drops from ~68° to ~21° between June and
December and brightness is dominated by the sun's own elevation.

**Why it works now.** Three things landed in order: real land cover, mixtures, and a clock.

★ **The land cover was one wrong string.** `bake.py` asked GIBS for a layer that does not exist, GIBS
answered **HTTP 200 with an XML error body**, and the `except` reported *"GIBS land cover unavailable"*
before falling back to six invented latitude bands — for months. `landcover.png` is now 18 MEASURED
MODIS IGBP classes at a 100% exact palette decode. Galway is grassland; it was never boreal conifer, and
that is precisely why it could not turn.

★★ **A land-cover class is a MIXTURE.** IGBP classes are definitionally mixtures — *woody savanna* is
30–60% tree over grass — so `Surface::biomes` went from class→material to class→[(material, fraction)],
with fractions read off the IGBP cover thresholds at the midpoint of each stated range. `aggregate_
albedo_turned` gives a mixture its season: a mixed forest turns partly and stays partly evergreen.

★★★ **Two guards earned their keep, and one refused to ship a lie.** The palette decode used int16 and
overflowed — a 255 channel difference squares to 65,025 against int16's 32,767 and wraps negative, so
the exact-match rate read **1.8% for a raster whose every pixel is an exact legend colour**. The decode
guard refused it rather than shipping a plausible-looking biome map. And `fetch` had *cached the 460-byte
XML failure*, re-serving it after the layer name was fixed.

**Verified.** 543/543 native, `mod app` clean for wasm32, rig-watched. Honest about size: the seasonal
shift is measurable and monotone but visually subtle — broadleaf is 0.45 of that class, and the
canopy-versus-leaf gap (ledger row 35) flattens it further.

★ **And Robin's question found a real defect**: *"I'm not sure we have a tilted axis yet?"* Half yes.
`orbit.rs` carries the real 23.439° obliquity, which is why all of the above works; but `lib.rs` builds
the space band's Earth with its spin axis PERPENDICULAR to its orbit. One body, two axial tilts
(row 39).

## 2026-08-03 — a leaf is not a plank: colour derived from measured spectra

**What.** Ireland stopped rendering as cut lumber. `earth.json` mapped land-cover class 3 to `pine` —
the catalogue's pine TIMBER, albedo [0.68, 0.48, 0.21] — so every forest on Earth was drawn the colour
of a board. Robin: *"Pine Timber is always the wrong choice for flora though, we should look for 'pine
needles' or 'pine leaves', same with other biomes."*

Two new substances, `conifer_foliage` and `broadleaf_foliage`, and **their colour is not chosen**:

    449 measured fresh-leaf spectra (NEON domains + UCSB HyspIRI California, 98 taxa)
      -> mean visible spectrum
      -> convolved against the engine's OWN CIE 1931 observer under a 5772 K sun
      -> conifer   [0.0896, 0.1177, 0.0544]
         broadleaf [0.0738, 0.1006, 0.0400]

**Why this shape.** `Material::albedo` has always carried an honesty note calling itself *"a summary
property, a stand-in for the full spectral … optics … a placeholder to be grounded later, not an
irreducible fact."* This is that grounding. `blackbody.rs` already had `cie_observer` and the XYZ→sRGB
primaries for star colour, so a surface's colour and a star's colour are now one law — Planck through
the same observer — rather than two. `albedo_derives_from_the_measured_spectrum` re-derives the triple
every run, so what is in the file can only ever be a CACHE of the measurement.

★ **Two independent cross-checks nobody tuned toward.** The pulled spectra's 400–700 nm means are 0.084
(conifer) and 0.069 (broadleaf); the published measured values for those plant functional types are
0.08–0.09, and CLM 5.0's defaults are 0.07 and 0.10. And the derived colours come out green because
chlorophyll absorbs the red and the blue — nothing anywhere says "leaves are green".

★ **The forest class was SPLIT.** One class covered both the tropics and the boreal band, so the Amazon
and Siberia were the same material. Splitting it (3 broadleaf / 6 needleleaf) costs one line in
`bake.py` — and without it the second foliage substance would have shipped wired to nothing, which is
the pattern docs/48 exists to name.

**Verified.** Measured A/B through the engine on the 5060 Ti — same rig, same sun, same camera, the data
reverted and the wasm rebuilt for the control:

| site | before | after |
|---|---|---|
| Galway | 148.3 / 130.9 / 68.1 red-brown | **82.1 / 111.6 / 64.4 GREEN** |
| Amazon | 148.3 / 132.3 / 67.9 red-brown | **78.2 / 108.9 / 55.8 GREEN** |
| Siberia | 146.9 / 124.7 / 66.9 red-brown | **74.7 / 101.8 / 62.3 GREEN** |
| Sahara | 148.3 / 135.1 / 100.1 | 148.3 / 135.1 / 100.1 — **bit-identical** |

The Sahara is the negative control: unchanged to the byte, so only the forest classes moved. Before the
split all three forests were literally the same colour. 512/512 native, `mod app` clean for wasm32.

**★★ And the honest gap, recorded rather than papered over (ledger row 35).** A closed canopy returns
about a THIRD of what a single leaf does, because light scattering into it is caught by the next leaf
down. That darkening is an ARRANGEMENT, not a substance — so a forest still renders brighter than a real
forest, and both entries say so in their own notes. Darkening the leaf to compensate would put an
assembly's property inside a substance, and the same leaf held in a hand would then be too dark. This is
the substance-versus-assembly distinction arriving a fourth time.

**★ Two guards, each verified by making it fail.** `a_biome_never_paints_the_ground_with_the_inside_of_a_
plant` fails the build if any body's land-cover class points at an organic material that is not green —
a physical criterion, not a list of approved names, so it extends itself to materials nobody has written
yet. Putting `pine` back on class 3 turns it red with the albedo printed. And the Yarrr! scene grew from
one shore to four after Robin found the gun standing in the dark: `one_of_the_scenes_shores_is_always_in_
daylight` sweeps a day through the engine's own solar direction and fails if every shore is dark at once.
**Two shores was measured and does not work** — Ireland and Chile are 65° of longitude apart, leaving 7.6
hours a day with both dark, worst case 57° BELOW the horizon. Mumbai cuts that to 2.1 hours; Sydney
closes it, worst case 23° above.

**★ Found on the way, and it would have been silent:** `tools/bake-earth/bake.py` wrote to
`web/public/worlds/earth/`, which stopped holding Earth's rasters when Earth became a shared body. A
rebake would have written a complete set of rasters into a directory nothing reads, and said "done".

## 2026-08-03 — a cannon on a coast: assemblies, oxidation, and a shot that lands in the sea

**What.** Robin's acceptance test for the whole assembly architecture — *"as long as we can build a
working cannon and a working planet, and put a working cannon on a working planet and fire it, we know
our assembly build is sound"* — passes, and can be watched at **/yarr.html**:

    cannon: Fired at 589 m/s, peak 426 MPa, recoil 2.96 m/s,
            ejecting 2.09 kg gas + 1.53 kg smoke at 1950 K
    arrival: 10.9 kg at 0.1 km/s = 9.06e4 J

**Why this shape.** docs/64 (the compiled assembly) says a planet and an ocean liner are not different
kinds of thing: both are catalogued materials arranged in space, differing only in how the arrangement
is INDEXED. The cannon is the test of that claim, because it is emphatically not a sphere.

**Three assemblies, not one** (Robin): the GUN persists and recoils, the CHARGE is consumed, the SHOT is
transferred out — so containment is a relationship with state and an assembly GRAPH, because a tree
cannot express reloading. **Nothing declares a mass**: 2,375.7 kg and a centre of gravity 0.631 m behind
the midpoint both follow from thirteen parts and the material catalogue. A cached mass is a CACHE —
`verify_cache` re-derives and reports a mismatch as stale, "the parts win".

★ **The ball's SIZE follows from its NAME.** 24 lb of cast iron as a sphere is 5.53 inches across
against a historical 5.82 in bore; the difference is windage. A consequence, not a parameter.

★★ **Substances before compounds.** Black powder was BACKED OUT as a material after a first draft
carried an invented `specific_heat: 1000.0`. It is a MIXTURE — potassium nitrate, charcoal and sulfur,
each catalogued with sources — and its bulk properties derive: 891.3 J/kg/K, true density 1957 kg/m3
against a poured 1000, **and that gap IS the 48.9% porosity**, which is a property of an arrangement and
not of matter. Hence `Part::packing`.

★★ **`oxidation::apply_heat` is the general way matter is lit**, not `fire_gun` (Robin: *"we want these
to not be tied to specific scene information... apply_heat would be useful in a forest fire"*). One call
covers lightning on a tree — clearing oak's own catalogued 573 K — a linstock on a charge, and the same
joules through 100x the mass NOT lighting it, which is why a bonfire needs kindling.

★★★ **The number that makes it gunpowder, as a comparison between two derived quantities:** at 75/15/10
the KNO3 supplies 0.356 kg O2 per kg against a fuel demand of 0.499 — **71% of stoichiometric with no
air at all**. A fire is ventilation-limited; a charge is not. That single ratio is the whole difference.

**Verified.** 507/507 native, `mod app` clean for wasm32, rig-verified on the 5060 Ti, deployed live.

**★ Three disagreements with reality, all RECORDED rather than tuned.** The idealised black-powder
equation over-states permanent gas by ~25%; deriving the flame temperature from the burn energy gives
6751 K against a sourced 1950 K, because **over half of the product mass is CONDENSED** and heating those
solids absorbs the energy while exerting no pressure; and the constant-volume assumption ignores that
real powder burns while the shot is already moving. Muzzle velocity comes out 589 m/s against a
historical ~450 for exactly these reasons. `naive_flame_k` is kept, unused, so the size of the deferred
energy split can be READ — a deferred computation you cannot size is not an IOU.

**★★ A scene must never introduce physics, and it is now enforced.** `PlanetAir` — the type answering
what gravity is, what the air is, where the surface is — lived inside `mod app`. And a trajectory
integrator written here took a DRAG COEFFICIENT as an argument, putting the caller in charge of how hard
the air pushes back; it was deleted in favour of `flight::Flight`, which already flies meteors and
integrates quadratic drag in closed form. `laws::scene_purity_tests::a_scene_never_introduces_physics`
pairs each physics primitive with its owning module and fails the build if a scene calls one — verified
against the exact violation committed hours earlier.

**★ And the last picture told the truth about the one before it.** The scene looks orange because it IS
`pine` — the catalogue's pine TIMBER — since `earth.json` maps "forest" to it and Ireland sits in the
derived cover's boreal band. Lighting was MEASURED innocent (ground luminance 117.9 noon / 14.2
midnight). Colours emerge from materials exactly as they should; the material is wrong (docs/46 row 28).

## 2026-08-02 — the appearance integral, and the negative result that re-orders the plan

**What.** `terra::appearance` integrates the surface over the patch a vertex stands for and reports two
moments: the area-weighted material MIXTURE, and the variance of the slope ABOUT the mesh's own normal.
`rough_diffuse` in the shared shader chunk spends the second, because Lambert is roughness-blind and a
variance with nowhere to go is a variance discarded. `resolution::WorkBudget` sizes the work from
measured time rather than a declared constant. `Vertex` gained `rough`; the `([f32;3], f64, u32)` tuple
every surface builder passed around became `SurfaceSample`.

**Why.** docs/63: what the mesh cannot carry as SHAPE it must carry as STATISTICS. At 94 m altitude
Terra's mesh cell is ~469 m while a streamed elevation tile pixel is ~3.71 m, so some sixteen thousand
measured samples sit inside one cell, and `octaves <= log2(base_feature/cell)` evaluates to **0** — the
generated relief switches off exactly where a descent should start revealing ground. Adding vertices was
already measured and retired: one tier against four differed by at most four pixel values at 100 m.

**★ The rule that keeps it from double-counting.** The mesh already carries the MEAN slope, as its
normal; the appearance carries only the variance ABOUT that mean. Integrate the total and every hill is
counted twice — once as the shape being displayed, again as roughness smeared over it.

**★ The convergence invariant, as docs/63 asked for it.** Combining sub-footprints is the law of total
variance, `Var(total) = E[Var(within)] + Var(E[within])`. Drop the second term and a coarse footprint
reports less roughness than the sum of its parts, so the answer CHANGES on refinement — precisely "one
of them is lying".

**★★★ THE RESULT THAT MATTERS, AND IT IS NEGATIVE: the integral is correct and has nothing to
integrate.** At 100 m over the Colorado Rockies it changes the picture by almost nothing — not because
the model is wrong, but because the data cannot answer it. Measured through the engine at the scale
ladder's own site (39N, 106W, 469 m cell): the land-cover raster is **19.5 km per texel**, so the cell
sits inside ONE texel and the mixture has exactly **one** constituent; the elevation raster at that
resolution is a bilinear ramp across a cell — a PLANE — so sigma comes back **< 1e-3 rad**. The mean
slope is real, and the mesh already carries it.
And the surface's own description is **invented**: `web/public/bodies/earth/SOURCES.txt` says the land
cover is a *"DERIVED climate approximation from lat+elevation+coast, NOT a measured land-cover
dataset"* — six latitude bands. **The biome map also commits a category error: forest maps to material
`pine`, which is pine TIMBER (albedo [0.68, 0.48, 0.21], a brown), so the Amazon and the Congo are
drawn the colour of cut lumber.** Robin found both from the picture — *"the Sahara is green"*, *"the
Amazon Rainforest in Brazil/etc looks pretty sparse"* — before any of this was measured.
**So docs/63's step 3 is no longer "later", it is PREREQUISITE**, and the doc is amended to say so.

**★ The cost is a real regression and is NOT fixed.** Same ladder rig, same machine (5060 Ti), main vs
branch: worst frame **44-53 ms -> 158-186 ms**, a 3x rebuild hitch; steady-state render is untouched at
p50 0.4 ms either way. The first hypothesis — a `dir -> lat/lon -> dir -> lat/lon` round trip in the
inner loop — was wrong: removing it moved 177-192 ms to only 158-186 ms. The structural fix is not a
smaller sampling budget but a different shape: a **mip pyramid of moments** over the elevation, built
once per tile, making the per-vertex integral an O(1) lookup and EXACT rather than sub-sampled
(docs/46 row 29).

**★ The budget is measured, not declared** (Robin: *"budget for textels/etc in engine should scale
based on compute/GPU capability ... naturally degrading on slower systems, built-in future-proofing for
future platforms"*). `WorkBudget` is a closed loop on the time work actually took, so it needs no table
of device names, and its ceiling is the DATA rather than the hardware: once the grid is as fine as the
measurement underneath it, more samples re-read the same numbers and growth stops by construction.

**★★ Two mistakes, both found by instruments rather than by reading — and one of them was my own test.**
- **The convergence test was toothless and a mutation check caught it.** The first fixture was
  symmetric in `u`, so all four quadrant means were equal, `Var(E[within])` was ~0, and the test PASSED
  with `combine`'s between-parts term deliberately deleted. It now asserts its own precondition — that
  the fixture exercises the term it protects — so it cannot go quiet again. *Verify a new gate by
  making it fail* applies to tests you just wrote, not only to gates you inherited.
- **`WorkBudget` held its side as an integer and therefore did nothing.** A budget of 4 measuring 175 ms
  against a 110 ms target implies 3.17, damps to 3.58, rounds back to 4, and never moves; it sat at 4
  for every rebuild of a six-rung ladder. All three of its original tests used ratios extreme enough to
  clear the rounding in one step, so none of them saw it.

**Verified.** 475/475 native, `mod app` clean for wasm32, `cargo fmt` clean. Rig-measured on the
5060 Ti across a 100 km -> 1 m ladder, with `main` run through the identical rig as the control rather
than compared against a remembered number.

**NOT done, deliberately and flagged in place:** the space band's segment does not run the integral, so
it still shades as plain Lambert. Two scenes drawing one Earth differently is what docs/63 exists to
end — but the corridor's descent is not frame-reproducible, so the change cannot be A/B'd until the
fixed-pose rig (docs/63 item 1c) exists. Flagged rather than shipped unverified.

## 2026-08-02 — one surface: the globe and the cap collapse into a segment of a sphere

**What.** Terra and the space band both draw a planet's surface as ONE thing now — `terra::segment`, a
disc on the sphere whose angular radius is simply what is visible from the eye. The cube-sphere globe and
the tangent ground cap are both deleted, in both scenes, along with everything that existed to mediate
between them: `cap_fade`, `cap_lift_disp`, `cap_covers_view`, the `draw_globe` decision, the tier ladder,
`fill_ground_cap` itself. Net −323 lines from `lib.rs` on the Terra step; `ground_cap` fell from a builder
to 289 lines holding the two things that were never about having two meshes — the cache rule and the
raster hand-off.

**Why, in Robin's words, because the framing is the point.** Told that Ground looks good close up and
Terra looks good far away, she answered: *"BECAUSE it should ALL BE THE SAME. The Earth should be the
Earth, the Moon the Moon, no matter how close or how far the camera pans."* That is Law IV said exactly.
The camera was not choosing how finely Earth was drawn — it was choosing WHICH EARTH YOU GET, and an
explanation ending "each is good at its own range" is a statement of the bug, not a defence of the design.
Then the mechanism: *"we just map a texture onto a segment of a sphere, whether it's a small chord or a
full globe"*, and *"mathematically it is matter, but we only materialize that matter visually when we
need to, and only the amount we need to."*

**★ The blocker was the parameterization, not the idea — and finding that out collapsed the problem.**
`fill_ground_cap` was gnomonic (`center + east·du + north·dv`, normalized): a tangent plane projected onto
the sphere, which reaches 90° only as `du → ∞`. `CAP_MAX_ANGLE = 0.6` was never a tuning limit, it was the
projection's own asymptote. A polar parameterization has none — and the extent actually required is
**exactly a hemisphere**, because from any finite altitude you see strictly less than one. So the old
projection could not reach the one extent the job needs, and the new one reaches it by construction.

**★ Rings follow the camera's GAZE, not its feet.** Resolution concentrates at the segment's centre, which
is only right if the camera looks straight down. A descent looks AHEAD, so the first cut spent its fine
rings on ground behind the eye and the corridor came back with visibly jagged biome edges.
`segment::look_centre` intersects the view ray with the surface and centres there. This is a DRAW
decision and legitimately so: Law VI lets interest decide what is drawn, while only necessity decides what
is computed.

**★ Deleting the second mesh changed a measured number, which is the nicest kind of evidence that it was
really one thing pretending to be two.** A depth-fight lift exists ONLY to hold two copies of one surface
apart, so `CapTierBuild` lost `lift_m` and `tier_is_current` went from three conditions to two. The lift
was LINEAR in altitude and therefore tripped its octave first; with only the cell condition left — and the
cell going as √(h(h+2R)) — the mesh cache now survives about four times the altitude drop instead of two.
**A 500 km descent costs nine rebuilds where it used to cost eighteen.** The exact boundary is solved
rather than eyeballed: from 500 km the cell halves at 128,607 m, not the 125,000 a quartering suggests.

**Verified.** 463/463 native, `mod app` clean for wasm32. Terra's 11.9-decade ladder runs end to end at
p50 0.4 ms per rung with tiles streaming and no panics; the descent corridor completes all five stations
with zero console errors. Against the pre-collapse build, the A/B at four altitudes (10,000 km → 300 m)
gave ink identical, detail within noise and mean pixel differences of 1.3–3.4/255 — inside the same-code
drift band.

**★ A bug the browser found that a unit test could not.** On a polar segment the cell size VARIES —
squared ring spacing sends the local step toward zero at the centre — so `log2(base/cell)` ran past 11
octaves, the finest generated wavelength fell under a millimetre, and `world::value_noise`'s lattice
coordinate (position ~1e7 × frequency ~1e3) overflowed i32 and panicked. The centre does not have an
infinitely fine cell; it has the FIRST RING's, `cap/rings²`. A uniform grid could not hit this, which is
why the cap never did. `value_noise` now states its own limit rather than leaving a landmine: past the
i32 lattice it returns a flat field instead of panicking in debug and SILENTLY WRAPPING in release.

**★ And the rig that verified it was Mac-only until today, which is its own finding.** `mac_corridor.mjs`
carried a bare `chromium.launch({ headless: false })` — which CLAUDE.md rule 4b forbids outright — and a
default PORT of 7299. Its header blamed Apple Metal. Neither was true: it was a bare launcher and a dead
port, and one of the engine's headline behaviours was unverifiable anywhere but one machine. Renamed to
`corridor.mjs`, pointed at the shared launcher, and it runs here.

**NOT verified, and it bounds the claim.** The corridor's mid and low stations look different after the
collapse (brighter; the surface fills the frame where the globe used to occupy part of it), and they could
NOT be A/B'd at identical poses because the arc's descent is not reproducible frame-for-frame. Only the
pre-arc `1-celestial` frame is pose-identical, and it is unchanged (mean|diff| 0.63/255, ink 14.0 → 13.9%,
detail 33.08 → 33.02). A fixed-pose rig for the space band is the missing instrument.

## 2026-07-31 — the tier became a cache, the price collapsed, and the detail did not arrive

**What.** A ground tier is now a CACHE OF THE VIEW. `fill_ground_cap` emits vertices relative to a fixed
world `origin` instead of the eye, and the draw carries `anchor - eye` in the model matrix, so
`world = (p - anchor) + (anchor - eye) = p - eye` — the shader, and the triplanar anchor that reads
`wpos`, see exactly what they always did. `tier_is_current` then decides when a rebuild is owed. This is
the work the 2026-07-24 entry below named as next: *"a tier is a cache of the VIEW… anchor each tier's mesh
to a fixed point and carry the eye offset in the model matrix"*.

**The rebuild question is asked the way `air_reaches` asks about the air** — *would including this change
the answer* — never as a refresh interval, which would be a dial with no physics in it. Coverage: the
cached disc must still contain the one a fresh build needs, and the slack it may drift into is exactly the
`CAP_MARGIN` it was over-built by, so nothing new is declared. Resolution and lift: both must hold within
an OCTAVE, the unit `cap_fade` already spans for "unambiguously visible".

**★ An absolute angular test was tried FIRST and is wrong — the failure is the interesting part.**
`|Δcell| / range ≤ θ`, the docs/49 budget that sizes everything else in this module, collapses at low
altitude: a horizon-sized cap has ~52 m cells at 2 m altitude, so ANY descent changes them by more than the
eye resolves and the answer is "rebuild" forever (**measured: ~13,000 rebuilds per halving**, worse than
the per-frame rebuild it replaces). It is not lying — those cells really are visibly coarse. But the cure
for a mesh too coarse to express the ground is another TIER, not another rebuild of the same one, and the
budget cannot tell those apart. The octave measures a rebuild against what a rebuild can actually deliver.

**Verified.** 452/452 native, `mod app` clean for wasm32. The anchoring is pinned vertex-for-vertex
(`an_anchored_cap_draws_exactly_where_an_eye_relative_one_did`): anchored mesh + model translation IS the
eye-relative mesh, not an approximation. Rig on the 5060 Ti, paced to ~60 fps
(`web/rig/terra_anchor_drift.mjs`), the same rig run on `main` and on this branch:

| | p50 render | frames per 1.2 s window |
|---|---|---|
| `main`, 4 tiers | **700–772 ms** | 15–17 |
| anchored, 4 tiers | **0.4 ms** | 134–161 |
| anchored, 1 tier | **0.4 ms** (was 45.2) | — |

**★ And the picture is unchanged — proven against the confound, not asserted.** Branch-vs-`main`
screenshots differ, but so do two runs of the SAME code, because the starfield rotates and the sun moves
between runs. So the control was measured: branch-run-1 vs branch-run-2 (same code, ~40 min apart) differs
by mean 2.5–4.8/255, while branch vs `main` differs by **0.43–0.64** — five to ten times LESS than the
run-to-run drift. A raw before/after diff here would have read as a large change and been entirely time.

**★ The negative result, which is the half that matters.** Tiers are now affordable, so the obvious next
move was to raise `TERRA_DEFAULT_TIERS` off 1. **Measured first, and it does not earn its place.** A/B at a
fixed camera over the Himalaya, 1 tier vs 4, at the full 16-octave relief budget:

| altitude | max pixel Δ (1 vs 4 tiers) | ground luminance stddev, 1 → 4 |
|---|---|---|
| 8,000 m | 18 | 8.80 → 9.54 |
| 2,000 m | 8 | 1.46 → 1.92 |
| 500 m | 6 | 1.12 → 1.10 |
| 100 m | 4 | 0.94 → 0.98 |

Below ~2 km the fourth tier changes nothing a person could see, and the ground gets FLATTER on the way
down (stddev 8.8 → 0.9), which is the opposite of the ask. The first run of this A/B used a 4-octave
budget and I nearly reported it as-is; at 4 octaves the finest generated wavelength is 19.55 km / 2⁴ =
1.2 km, so the test had been starved. Re-run at 16 and the conclusion is unchanged — which is the only
reason it can be stated.

So the 2026-07-24 diagnosis — *"the mesh is the limit, not the maths"* — was right about the COST and is
not the whole story about the DETAIL. Anchoring removed the cost (642 ms → 0.4 ms) and the detail did not
follow, so something else is between the camera and detailed ground. `TERRA_DEFAULT_TIERS` stays 1, now
for a measured reason rather than a budgetary one.

**The hitch, and the fix (same day).** Anchoring turned a sustained per-frame cost into a rare one, but a
4-tier rebuild was still a **224–310 ms freeze**. The cause is worth stating because it is not obvious: the
staleness tests are RELATIVE (an octave of a quantity that scales with altitude), so on a descent every rung
of the ladder trips at the *same altitude* and all four re-derive in one frame. `tier_owed_a_rebuild` now
spends the frame's whole rebuild budget on the outermost tier that needs one. **Worst frame 224–310 ms →
61–79 ms** — one tier's rebuild, which is the floor for this approach — with p50 still 0.4 ms.

Outermost-first for two reasons rather than one: it is the tier whose staleness shows worst (a coverage gap
at tier 0 is a hole at the horizon with only the coarse globe behind it, while a gap in an inner tier just
reveals the coarser tier drawn underneath), and it keeps the built set a PREFIX, which is what lets
`tiers_ready` be a count rather than a mask. That count is load-bearing: a tier that has never been built
holds an empty vertex buffer, so the draw is capped at it, and the globe is no longer skipped while the
outermost tier is still missing — otherwise the frames right after a world load would draw nothing at all.

Deferring is affordable because a deferred tier keeps drawing its cached mesh and the amount it is allowed
to be wrong by is the `CAP_MARGIN` it was over-built by — tens of kilometres of ground at low altitude
against the metres a camera covers in the three frames it waits. Verified: 455/455, and the rendered frames
differ from the pre-spread branch by mean 2.6–5.2/255, inside the 2.5–4.8 same-code drift band measured
above — i.e. not at all.

**★ And then the actual question: WHY does the ground flatten on descent** (docs/46 row 27). Two causes,
measured, and the dominant one is not where I looked first. **It is not the amplitude law** — run the same
generator at `slope_fraction = 1.0` and it gives RMS slope ~1.0 and 106 m of relief inside a 109 m frame,
violently rough. The generator is fine; what multiplies it is not.

1. **`slope_fraction` compares two quantities measured four orders of magnitude apart.** It is
   `tier_slope / mu`, where `tier_slope` is the elevation gradient over a baseline of two raster texels —
   **39 km** on the shipped Earth — and `mu` is a grain-scale friction coefficient. A 39 km baseline is a
   regional TILT and cannot be steep. Measured over the shipped raster at 4,096 land points: median
   **0.00202**, p90 0.01149, largest anywhere **0.0667**. **Everest itself reads 0.0328**, because
   averaging over 39 km flattens it. In frame at 100 m altitude that is 11.8 m of relief at Earth's
   roughest point and **0.36 m on median land**.
2. **The amplitude law is scale-invariant, so approaching cannot reveal roughness even in principle.**
   `relief_amplitude_m` is `min(drop/2, λ/4)`; for cohesive rock the cohesion term wins the OR everywhere a
   camera cares about (granite's `h_crit` is 453 m), so the binding term is the `λ/4` no-overhang cap — a
   HEIGHTFIELD property, not the rock's. Amplitude ∝ wavelength is Hurst exponent **H = 1**, the smoothest
   self-affine surface and the one whose slope is identical at every scale. Real topography has H ≈ 0.5–0.7.

Together they are the symptom exactly: above ~20 km the frame spans more than one texel and shows real
measured mountains; below it the frame fits INSIDE one texel, the raster contributes only a smooth ramp,
and every visible bump must come from a generator scaled to ~0.003 that cannot roughen as you approach.

**No fix attempted, deliberately** — the fix is not a multiplier, that is a dial (Law V), and a wrong
exponent cannot be corrected by a coefficient anyway. Pinned by two new tests so the diagnosis cannot be
re-derived from scratch, and both are written to FAIL if either half is ever corrected.

**★ Then the exponent was MEASURED, and it is the accepted one.**
`earths_topography_is_self_affine_and_its_exponent_is_not_one` takes the structure function of the shipped
raster over land — golden-angle points, great-circle pairs, both ends land, because the sea floor is a
different surface and the coastline between them is a kilometres-tall step. RMS Δz runs 137.9 m at 19.5 km
to 905.2 m at 625 km; the log-log slope over 39–625 km is **H = 0.483** (5,846 land points, ~40k pairs per
lag). Turcotte's spherical-harmonic spectrum gives S(k) ∝ k⁻² below 10,000 km with β = 2H+1, so β ≈ 2 means
H ≈ 0.5, and a recent Earth/Venus roughness study reports H ≈ 0.55 at β = −2.1 — the measurement landed on
the literature without being aimed at it. **The generator's implied H = 1 is 50× too smooth at 10 m
wavelength**, and the same measurement supplies the anchor a fix would need: RMS Δz at one texel = 137.9 m,
a real roughness rather than a regional tilt. Caveat stated rather than buried: the local slope drifts from
~0.77 at the shortest pair to ~0.41 at the longest, so one H over that range is a fit, not a constant, and
extrapolating it four more decades to metre scale is a declared model whose resolved counterpart is data.

**Finer elevation data exists and is free — and it is the PRIMARY fix, not a companion to the exponent.
★ I first wrote the opposite and Robin caught it.** Copernicus GLO-30
(30 m, TanDEM-X, COG on AWS Open Data); ETOPO 2022 (15 arc-sec ~450 m topo+bathy, NOAA public domain — the
drop-in upgrade, being the same *kind* of seamless land+sea product); AWS Terrain Tiles (global z/x/y
**terrarium PNG**, no auth, RGB-packed metres — the same encoding this engine already reads). The generator must cover from the data's resolution down to 0.1 m, and that
span is what decides how much the exponent matters: **5.29 decades today (H=1 wrong by 544× at 0.1 m),
2.48 with GLO-30 (19×), 1.68 with z=15 tiles (7.4×)**. And the part I missed: finer data **repairs the
`slope_fraction` category error BY CONSTRUCTION**, because that bug is really that two texels is 39 km —
at 30 m texels the baseline is 60 m, where real ground does approach what the material can hold, so the
ratio finally measures what its name claims. With 30 m data there is real relief in frame at 94 m altitude
and the flat green fill is simply gone.

What data still cannot do: reach 10 cm (2.5 decades short at GLO-30), or ship as a file — even ETOPO 2022
is 7.5 GB raw, and a single file within a web budget buys ~5–10 km per texel, three decades short. So the
route is **tiled, fetched-by-necessity data** (docs/44's ladder applied to data instead of matter; AWS's
terrarium tiles are already the encoding this engine reads), with the exponent covering the residual.

**★ THE NORTH-STAR LADDER, WALKED.** Robin: *"from mars-earth distance to 10 cm above the surface …
so we can prove our frame of reference/increased detail system works … without noticeable frame-rate
impact."* `web/rig/terra_scale_ladder.mjs` walks 25 rungs over **11.9 decades**, 78 Gm (Mars at opposition)
to 0.10 m, paced to ~60 fps.

**Frame rate holds: p50 render 0.4 ms at EVERY rung, top to bottom.** No cliff in twelve decades; the only
blemish is the known 38–70 ms tier-rebuild hitch. **The picture is continuous for nine decades and frozen
for three.** Ink rises 0.7% → 74.7% as the planet grows in (rungs 5–8, smooth and monotonic), fills the
frame by 2.7 Mm, and then detail decays 13.97 → 4.12 between 2.9 km and 94 m and **freezes at 4.12–4.13 for
the last six rungs — 94 m, 30 m, 9.6 m, 3.1 m, 0.98 m, 0.31 m, 0.10 m**. At 8,474 km the frame is a
recognisable Earth with continents, biomes, limb and stars; at 94 m it is a flat green fill, and it does not
change again. **The last three decades of the zoom deliver no information.** That is docs/46 row 27
rendered rather than argued — the scale machinery is sound across the whole ladder, and what runs out is
the surface DATA MODEL.

**★★ Two traps, both already written down here, both walked into anyway.** (1) The first run was black
below 4,300 km and looked like a renderer collapse — it was lon 86 at 17:00 UTC, the dead of night.
Measured: 0.3% lit at lon 90, 78% at lon −90, sub-solar longitude −75°. `terra_lit_probe.mjs` now answers
that question before it can be mistaken for a bug. (2) The rig measured its own frames by `drawImage`-ing
the WebGPU canvas on a later tick and got BLANK — rule 0 says a WebGPU drawing buffer is readable only while
current — so it reported 0% ink for frames that plainly contained a planet. **A rig that reports a
confident wrong number is the same failure as a gate that passes on error.** Deleted; the PNGs are the
measurement. Robin's steer on the first one is the better fix and is not built: a test rig should command
the clock rather than wait for the sun.

**★ THE EPOCH KNOB — a rig commands the clock now** (Robin: *"this being a test rig, you should be able to
rotate earth as you see fit to run a test?"*). `Terra::set_epoch` / `clear_epoch` / `set_epoch_sun_over_lon`
/ `sub_solar`, over one `celestial_epoch_s()` that both the terminator and the star field read — the scene
was calling the wall clock in three independent places. The aiming lives in `orbit::epoch_for_sub_solar_lon`
(Newton on the subsolar longitude, converging in two steps) rather than in a rig, because the rule a harness
writes for itself — subsolar longitude ≈ 180° − 15°·UTC_hours — has no equation of time and no
sidereal/solar day distinction and is wrong by degrees, which is exactly the error that makes someone
mistake dusk for a bug. Deliberately NOT the simulation's clock: the flight advances on elapsed wall time
because that is a duration, while this is an instant, and a rig that froze both could not film anything.

**Verified three ways.** (1) The site that was pitch black below 4,300 km — lat 28, lon 86 — now renders at
every rung, ink 100% all the way to 0.10 m. (2) **Reproducibility: two runs differ by mean 0.003–0.26/255,
against the 2.5–4.8 free-running drift** that previously had to be measured with a control run before any
screenshot comparison could be believed. (3) It exposed a confound in the detail metric nobody had named:
aiming the sun at the site's own longitude is local NOON, the worst light for relief. The same Himalaya
rungs read detail **0.65 at noon and 4.0–4.5 under slanting light**, so the rig now offsets the subsolar
longitude 70° east by default. **And the freeze survives the correction** — detail is 4.04 at 30 m, 9.6 m,
3.1 m, 0.98 m, 0.31 m and 0.10 m alike — so the flat ground is an absence of geometry, not of shadow.

**NOT done.** 61–79 ms is still a visible hitch; going below it means splitting a single tier's rebuild
across frames, not scheduling whole tiers. Also untouched: the `terra_lod_cost.mjs` table in the entry
below is now historical — it measured the per-frame rebuild.

## 2026-07-25 (step 5) — the environment answers where its own surface is, and terrain stops being special

**What.** Sean's `upstream-5-ground-ball` is integrated: the declared ball is cohesive matter whose fate is
emergent. Three of his additions moved rather than merely landing, because `flight::Flight` owns the
trajectory and the scene no longer sees the swept segment. `FlightEnvironment::arrival` now takes the body
and the substep and returns a `Met` — where the path crossed hard matter, and what that meeting delivers.
`GroundAir` carries the cohesive bodies and asks about them BEFORE the terrain; his `forecast_body_contact`
lives there now, still calling `interaction::detect_swept` and still taking that door's reduced-mass energy.
`deposit_event` is the one door every ground arrival goes through, momentum included.

**Why — his change fixed a bug of ours, and a second one fell out.** `arrival` returned `to`, the post-step
sample. At 17 km/s a 1/60 s step is ~283 m, so an impact coupled to matter hundreds of metres underground,
and `PlanetAir::arrival` had the identical line where the speeds are higher still. Both now call one
`flight::surface_crossing`. Then the second: `interaction::detect_swept` already priced every body-body
collision at ½·μ·|Δv|² — *"the energy actually available at the contact frame"* — while the terrain path
wrote ½·m·v² separately. **Those are one law, and terrain is its immovable limit** (μ → m, Δv → v). One
`flight::delivered(body, target_vel, target_mass_kg)` now serves both, `None` meaning immovable.

**★ The bug I introduced, and what caught it.** Moving the bisection meant choosing how far to bisect. I
derived the tolerance from the GRAIN size, on the reasoning that `deposit_event` floors coupling distance at
the grain scale so a finer site changes nothing. **False, and every test but Sean's still passed.** The site
is also *where the material is sampled*: a grain-sized tolerance left the bracket 0.83 m wide, put the site
0.795 m UNDER the surface, and `strength_at(site)` read the material below the ground — different strength,
different crater radius, different coupling length λ, and λ sits inside an exponential. Measured on his
`an_impact_event_heats_debris_grains_already_in_flight`: the grains' coupling weight fell **284×**
(0.2416 → 0.00085). It now resolves to the surface FIELD's precision (f32, 30 halvings), not to the
resolution of the matter. **A tolerance argued from the consumer was wrong because it had two consumers.**

**★ A knife-edge test, honestly re-based.** His `a_sufficient_meteor_shatters_the_ball` asserted
`spread > 2.0 × spread0` and passed on his branch — in VACUUM. Through this patch's real air a 17 km/s body
arrives with 1.645e11 J instead of 1.720e11 (2.2% of its speed lost over the last 80 m) and the scatter falls
to 1.51×. Verified by ablation: forcing `air_at` to `None` makes the 2.0× bar pass again, so the atmosphere
is the whole of it. The physics got more honest and a threshold with ~1% of headroom went red. Rather than
retune the multiple onto today's number, the bound is now the body's own lattice half-spacing. **"And it
keeps growing a second later" was tried and is FALSE — 1.91 m → 1.91 m:** under real gravity onto real
terrain a shattered pile settles rather than dispersing, so a test must not claim the parcels are unbound.

**★ Robin's question found an unpinned path: impacts on a vacuous world.** *"We do need to be certain that we
CAN have impacts on a vacuous world like the moon."* `a_world_with_no_air_flies_its_bodies_through_real_vacuum`
broke out of its loop on the first arrival but **never asserted one happened** — and it never did: 400 steps
of 0.05 s is 20 s, while the 1,000 m drop at lunar 1.62 m/s² takes 35.1 s. Every claim in that test also held
for a body that simply never landed. It now flies long enough to arrive and asserts the arrival, a site on
the surface, zero ablated mass, and energy equal to the closed form ½mv₀² + mgh — the quantity drag eats into
on a world that has air. **A test that stops on an event should assert the event.**

**Verified.** Native **393/393** (23 skipped), wasm32 clean. New pins:
`an_immovable_target_is_the_reduced_mass_limit` (convergence over 10³…10¹⁵ × the striker's mass) and
`an_arrival_sites_the_impact_on_the_surface_not_where_the_step_ended` (ground and planet together); both fail
against the previous code, so neither passes vacuously.

## 2026-07-25 — two PRs said MERGED and `main` never got them

**What.** Sean's step-4 (GPU gravity dispatch) and the `merge-reports/` convention are on `main`. They were
supposed to arrive as PRs #87 and #88, which both merged cleanly and both closed as **MERGED** — into their
*base branches*, not into `main`. The six-PR stack was retargeted to `main` as it landed for #83–#86 and not
for the last two, so #87 merged into `integrate-sean-3-sph-live-drop` and #88 into
`integrate-sean-4-gpu-gravity`. Both branches are still alive on the remote, holding content nobody knew was
missing. This merge recovers both.

**Why it stayed invisible.** Every signal said done. The PRs were closed, the checks were green, the branches
merged without conflict, and the PR list was empty but for dependabot. Nothing anywhere reports "this merge
did not reach `main`" — a PR's state describes the PR. The question has a one-line answer and it has to be
asked deliberately: `git merge-base --is-ancestor <branch> origin/main`.

**The second casualty, which is the more interesting one.** #88 deleted `docs/60-integrating-the-fork.md`,
having moved it to `merge-reports/2026-07-25-sean-reid.md`; #86 had added `docs/60` to `main`. Because the
split put those two changes on opposite sides, the three-way merge saw a file created on one side only and
kept it. Git behaved exactly as specified and the result was wrong: `main` would have carried **two audit
trails of one integration**, each editable without the other — Law II in the documentation rather than the
code, and a merge is precisely where that gets welded in silently. `docs/60` is deleted here after checking
line by line that the report carries all of it.

**Verified.** Native suite **380/380** (23 skipped) after the resolution; `cargo build --lib --target
wasm32-unknown-unknown` clean, which is the check that catches `mod app` (WASM-only, invisible to a native
`cargo check`). Both recovered branches confirmed ancestors of the merge; no conflict markers survive.
Conflicts were `CHANGELOG.md` and `JOURNAL.md`, both append-only logs with an empty side, unioned.

## 2026-07-24 (tier wired) — the mesh is the budget, not the maths

**What.** `surface_detail` now has a consumer: Terra's ground cap generates sub-raster relief, bounded by
what `granular`'s Mohr–Coulomb says the material can stand and scaled by how steep the ground already
measures. The tier ladder is built (nested caps, each covering a quarter of the span of the one outside it,
all from ONE builder), and the `lift` bug is fixed — it was a constant 20 m that exceeded the eye height at
low altitude and put the ground ABOVE the camera; it now scales with altitude and is flagged as a
depth-precision allowance rather than anything physical.

**The measurement that decided the design, and it inverted my assumption.** I expected the generated octaves
to be the cost. Priced at 2 km over the Himalaya, paced to ~60 fps (`web/rig/terra_lod_cost.mjs`):

| tiers | octaves | p50 frame |
|---|---|---|
| 1 | 0 | **45.2 ms** ← the ladder as it shipped, before any of this |
| 1 | 2 | 51.2 ms |
| 1 | 6 | 50.1 ms |
| 1 | 15 | **51.6 ms** ← fifteen octaves cost 14% over zero |
| 2 | 4 | 126.5 ms |
| 3 | 4 | 159.2 ms |
| 4 | 4 | 642.5 ms |

**Generated relief is nearly free; TIERS are expensive.** What costs frame time is rebuilding and
re-uploading a 192² camera-relative mesh — which Terra was already doing once per frame for **45 ms** before
this work, a pre-existing cost nobody had measured. So the octave budget is generous (16) and the default
tier count is **1**, with the capacity and the knob left in place because the nesting is right and priced.

**Also measured, and it reframes the whole feature: the elevation raster is 2048×1024 — 19.55 km per pixel.**
Everest is one pixel. So below ~20 km altitude essentially ALL visible terrain relief is generated rather
than measured, and reaching metre scale needs ~15 halvings. That is legitimate — it is bounded by the
material's own slope law, deterministic, and flagged — but it must be said plainly rather than described as
"micro-detail on top of real data".

**Verified.** 371/371. A/B'd with the knob at fixed camera and altitude (`terra_lod_ab.mjs`): at 500 m the
skyline is a straight line with octaves off and visibly undulating with them on. So the rule reaches the
picture.

**NOT done, and the measurement is what names it.** Standing on detailed ground still is not there: one
tier's cells are ~540 m at 500 m altitude and ~59 m at 6 m altitude, so the relief you can see is
hundred-metre-scale shape, not texture underfoot. **The mesh is the limit, not the maths** — and the fix is
the one Robin gave when she set this task: *"we don't have to make things renderable at planetary scale while
viewing subset of surface; we have the math — we can rebuild it if the camera moves again."* A tier is a
cache of the VIEW. Anchor each tier's mesh to a fixed point and carry the eye offset in the model matrix
(`fill_ground_cap` currently bakes `surface - eye`, so every camera motion invalidates every vertex), and a
tier then only needs rebuilding when the camera leaves it. That is what makes tiers 2–4 affordable, and it is
the next piece of work.

## 2026-07-24 (surface detail) — Robin caught me writing a second answer to a settled question

**What happened.** Starting the `surface_detail` LOD tier, I needed "how rough can this ground be?", and I
wrote a rule for it: amplitude bounded by the material's angle of repose. Robin stopped me:

> *"Wait… shouldn't this material work (sand/granite angle of repose) already be hard baked into the engine?
> How/why were you able to change it and get it wrong with impugnity?"*

It is, and I had. `granular::repose_allowance` / `face_stable` (docs/45) is Mohr–Coulomb, and its own
documentation states the reason it exists: *"this makes ground and grain answer the slope question with ONE
law."* I wrote a second law in a second module and every test still passed.

**And it was wrong in both of the ways that module already warned about.**

1. **Friction alone.** The material table refuted it immediately, which is the only reason I noticed: dry
   sand grips HARDER than granite (μ 0.67 vs 0.60), yet only granite stands vertical. Sand's cohesion is
   **0**; granite's is 28 MPa. A friction-only rule made sand the craggier material.
2. **Then friction + cohesion added into one slope** — and `granular`'s doc had already written that
   conflating the friction height with the cohesion height is *"subtly wrong in exactly the case a layered
   world is made of"*, with the measurement to prove it (470 grains shed from a world nothing had touched).
   They are an **OR over two different measurements**: friction acts on the SLOPE, cohesion on the BANK.

**Why it was possible, which is the part worth fixing.** Nothing guarded the proven law. `laws.rs` hardens
constants (`SINGLE_SOURCE`) and keeps scenes out of collision (`COLLISION_PRIMITIVES`), but a *derived law*
had no such protection — so a reasonable author who did not find the primitive could contradict it silently.
That is docs/46's stated failure mode happening to me, in the module whose own header cites it.

**The fix, and the hardening** (Robin: *"We likely need to build tests to harden proven aspects of the
engine"*):

- `surface_detail::relief_amplitude_m` now holds **no slope physics at all**. It asks
  `granular::repose_allowance_on` and `granular::critical_bank_height`, takes the OR exactly as
  `face_stable` poses it, and only converts a permitted DROP into a sinusoid's amplitude.
- `granular::repose_allowance_on(mu, r, quantum)` — the same law with the field's quantum as a PARAMETER.
  `SLOPE_QUANTUM_M` is the voxel heightfield's own quantisation and belongs to that field, not to the
  physics; a continuously generated surface passes 0. Splitting it out is what made delegation possible
  instead of a re-derivation.
- `granular::critical_bank_height(c, ρ, g)` — `h_crit` was computed inline in `matter.rs` while its partner
  term lived in `granular`, i.e. half a law in each place. `matter.rs` now delegates.
- **The guard is a CONSISTENCY test, not a grep**: `generated_relief_is_stable_by_the_engines_own_slope_law`
  hands every octave of generated relief back to `granular::face_stable` as the face it implies, for seven
  materials across six orders of wavelength, and requires it to be held up. A name check would not have
  caught what I did; this does, and it fails if either side's physics moves.

**Two findings the tests produced, both counter to what I assumed.**

- **Below ~2 km wavelength, cohesive rock is limited by the HEIGHTFIELD, not by physics.** Granite's cohesion
  permits a 1,057 m bank, so its ceiling across that whole range is `λ/4` — the point at which a height
  cannot overhang. Rock is simply "as rough as a heightfield can express" there, and the honest form of an
  overhanging crag is matter, not a height.
- **At kilometre scales SAND stands steeper than granite**, because its friction really is higher (0.67 vs
  0.60). Cohesion is a small-scale term; it is only cohesion that makes rock the steeper material.

**Verified.** 370/370 (3 new). Nothing rig-verified here because nothing visual changed yet.

**NOT done:** the tier itself. The rule and its guard exist; Terra still has one LOD tier, and wiring the
finer one is the remaining work. Also still true: `relief_amplitude_m` is a CEILING — `slope_fraction` (the
local measured slope as a fraction of it) is what stops a flat plain coming out as rough as a mountainside,
and Terra will have to compute that from the elevation raster's local gradient.

## 2026-07-24 (Stage B) — the observer and the universe

**What.** docs/59 Stage B: ride a fragment down. Robin redirected it into something better than a follow —
*"can we feed camera coordinates, FOV to engine? … a different thread could drive its position, framing"* —
and then named the principle: **"This matches an observer/universe scenario. The universe handles all the
physics, the viewer watches."**

So there is no follow mode in the engine. `Terra::set_camera_pose(eye, forward, up, fov_y)` is the whole
interface; the engine renders from exactly that and derives latitude, longitude, altitude and therefore the
terrain LOD from it. The chase rule lives in the scene, where it is ~20 lines of vector arithmetic over two
engine questions (`heaviest_fragment`, then `fragment(id)` each frame). Nothing in the engine learned what
"following" means, and the same interface will take a script, a device, or code on another thread.

Fragments gained stable `id`s, because an INDEX is not a handle: bodies leave the list when they arrive, so
slot 7 is not the fragment that was at slot 7 a second ago.

**Two things fell out of taking the split seriously instead of adding a mode.**

1. **The FOV stopped being duplicated.** It was written in `fly_camera` and again in the matter shader's
   billboard sizing — so the "one pixel" sampling floor silently stopped being one pixel if either moved.
   The pose carries it, `View::fov_y` reports what the frame was built with, and the shader reads that.
2. **The near plane became the engine's job.** The fly camera derives it from ALTITUDE — right when the
   nearest visible thing is the ground below, badly wrong otherwise. Riding 82 m behind a fragment at 218 km
   altitude put the near plane **104 km** away and clipped the very thing being followed: a starfield and a
   working HUD with nothing in the middle. The engine knows how close its own matter is, so it answers that
   now, which is precisely Robin's *"it gets to track what is observed"*.

**And a hard limit, flagged rather than worked around.** One f32 depth range cannot hold an 80 m fragment
AND a 6,371 km planet: dropping `near` to the fragment collapsed precision and the globe stopped drawing at
all. So the ratio is bounded (`near` never below a ten-thousandth of the altitude) and the observer stands
back proportionally as it climbs — the engine's one-pixel floor is what keeps the fragment visible when it
does. The real fix is DEPTH PARTITIONING, named at the call site; `vp_rel` already exists for the same class
of problem on the ground cap.

**Verified** (`terra_follow.mjs`, paced to ~60 fps per CLAUDE.md rule 4b): a fragment ridden from **528.6 km
to 0.1 km, 39 of 39 samples descending**, worst render ~3 ms, the fragment visibly incandescent at its own
3,134 K with a cooling parcel beside it, daylit terrain filling the frame from ~30 km down, and the camera
releasing itself the moment the fragment lands. 367/367 native.

**NOT done — and it is the half the stage is named for.** The surface never gets FINER. At 70 m the ground is
a flat green fill: right biome, no relief, no granularity. Altitude descends continuously and the globe→cap
crossover happens, but "seeing better LOD as we descend" is unmet. docs/59 predicted this: the
`surface_detail` LOD-tier blocker (docs/46), where Terra has no finer tier to fade into. It is also a
prerequisite for Stage C — a crater that sharpens as you approach needs a surface that can sharpen at all.

**Also fixed:** `launch_swarm` hand-rolled lat/lon→direction with the OPPOSITE sign on z from
`crate::geo::dir_from_lat_lon`, so the swarm aimed at a mirrored longitude and landed nowhere near where the
camera pointed. It cost me three rig runs believing the terrain was failing to render when I was simply
looking at the night side each time. CLAUDE.md warns about exactly this: the tangent frame was once six
hand-written copies, and the one sign they all shared was wrong.

## 2026-07-24 (late) — "we lose camera controls when the engine is working"

**What.** Robin reported losing camera control during an entry. Two separate things turned out to be true:
a real defect I had introduced, and a measurement artifact I chased further than I should have.

**The real defect: a feedback loop of my own making.** Terra clamped its frame `dt` to a QUARTER SECOND and
then derived the flight's substep count FROM that `dt` — and the trail was re-aged inside every substep. So
a slow frame produced a bigger `dt`, which asked for more substeps, each of which walked every trail parcel,
which made the next frame slower still. That is a compounding stall, and it is exactly what "the page stops
answering the mouse" looks like.

Fixed by moving the judgement where it belongs: `FlightEnvironment` now reports its air's scale height, and
`Flight::step` sizes its OWN substeps from the distance a body actually travels against it — never from the
caller's frame time. The trail ages once per call, not once per substep (shed vapour is dragged to rest in
milliseconds and needs none of the resolution a hypervelocity body does). Terra's `dt` clamp is a thirtieth
of a second, so a stalled frame or a backgrounded tab cannot turn into a large catch-up step. Also: the
flight step was calling `planet::body()` EVERY FRAME, which deserializes the body's JSON — rebuilding the
planet, in full, to ask what gravity is. Resolved once now, and re-resolved only when a world loads.

**The artifact, and how far it got.** With ~1,200 instanced billboards the rig showed roughly one frame per
second taking **450–520 ms** inside `render()` while the median was **1.5 ms** — reproducible across runs
and scaling with the swarm. I priced it properly rather than guessing, and the ablation ladder was worth
having:

| what ran | frames/8 s | p50 | max | stalls >200 ms |
|---|---|---|---|---|
| physics + upload + draw | 1372 | 1.5 ms | 507 ms | 8 |
| physics + upload | 1362 | 1.5 ms | 516 ms | 9 |
| physics only | 2839 | 1.1 ms | 53 ms | **0** |

A valid ablation (the physics is identical in all three — 1,200 bodies in flight either way), and it priced
the **upload**, not the physics and not the draw. I then tried a three-buffer ring, on the theory that the
GPU was still reading the buffer being overwritten. **It measured no improvement, so I removed it** rather
than keep plausible-looking complexity with a comment claiming a fix.

Then the actual answer: `scripts/rig.sh` runs Chromium with `--disable-frame-rate-limit`, so the page
rendered at **170–350 fps** and pushed several times more per second through `queue.write_buffer` than any
vsynced browser will. **Paced to ~60 fps, the same scene never exceeded ~10 ms and never stalled at all.**

| pacing | renders/10 s | p50 | p99 | max | stalls |
|---|---|---|---|---|---|
| uncapped (170–350 fps) | 1724 | 1.5 ms | 18.2 ms | 499 ms | 10 |
| ~60 fps | 369 | 1.6 ms | 3.0 ms | **4 ms** | **0** |

This is the same flag as the 1 Hz trap in `CLAUDE.md` rule 4b, in the opposite direction: that one HID a
real collapse, this one INVENTS one. Both entries now sit together there, with the pacing check and the
ablation ladder named as rigs (`terra_vsync_check.mjs`, `terra_price_stage.mjs`).

**Verified.** 367/367. `terra_controls_60.mjs` drives a real right-drag and wheel zoom before, during and
after an entry at realistic pacing: the camera moves 41–43.6° each time and the worst render during the
entry is 3.3 ms. Worst render across a whole entry, paced: **9.8 ms**, inside a 16.7 ms budget.

**What I did NOT verify, and will not claim:** the paced cost at PEAK TRAIL (~24,000 instances). Both
attempts to catch that phase missed it — the first because my own camera drag moved the swarm's target
before launch, the second because the entry ran slightly slower than the sampling window. The uncapped
number at that phase (~27 ms/frame) is contaminated by the artifact above and is not usable. If a real
browser does drop frames at peak trail, `Flight::set_trail_budget` is the lever, and it should be set from a
measurement rather than from a guess.

**Robin's suggestion, recorded not built:** *"camera placement can be controlled in the scene and handed
over to the engine for rendering… That would allow us to place camera control monitoring in a separate
thread."* Worth doing on its own merits — it is the same scene-declares/engine-computes split as the rest of
this work, and moving input off the render thread makes responsiveness independent of frame cost rather
than merely good. Not built here: the measurements above say the immediate cause was the compounding step,
not the input path (the camera answered input even while stalling), so threading would have hidden the
defect rather than fixed it.

## 2026-07-24 (night) — row 21 closed: only the skin heats, so a metre-class body glows

**What.** `atmospheric_step` raised the temperature of a body's WHOLE mass at its bulk heat capacity.
Thermal response therefore scaled with VOLUME, and a half-metre iron body flew a perfectly correct 20 km/s
entry and barely warmed — while real iron meteorites arrive with a molten fusion crust over a core cold
enough to frost. Ablation is a SURFACE process.

Now the heat front advances at the material's own thermal diffusivity `α = k/(ρc)` and only the mass it has
reached takes part: `atmosphere::soak_depth` (from `δ = √(αt)`, so one step is exactly `δ' = √(δ² + α·dt)`)
and `atmosphere::heated_mass` (the shell `ρ·(4/3)π[r³ − (r−δ)³]`). Bulk heating is not replaced — it is the
LIMIT the model reduces to once the skin reaches the radius, which is why the existing operator tests pass
unchanged by passing `skin = r`.

**Data first (Law VII SOP).** `thermal_conductivity` is now sourced in `data/materials.json` for 28 of 29
materials — rocks from Clauser & Huenges 1995 (AGU Reference Shelf 3), metals and gases from the CRC
Handbook, the moisture-dependent soils carried with explicit `estimated` notes, and `hh_plasma` left
UNKNOWN rather than guessed. `docs/04` had reserved this field and nothing had ever used it; that section
now records the pattern, because "reserved, not used yet" hid the consequence until something needed it.

**Verified.** 367/367 native (2 new), wasm builds, rig-verified on the 5060 Ti. MEASURED before → after,
8 iron fragments at 15 km/s from 200 km:

| parent radius | ablated before | ablated after | peak surface T after |
|---|---|---|---|
| 1 cm | 94.7% | 94.7% | 3134 K |
| 5 cm | 27.5% | 31.1% | 3134 K |
| 10 cm | 6.0% | 14.6% | 3134 K |
| 30 cm | **0%** | **4.3%** | **3134 K** (was a few hundred K) |
| 1 m | **0%** | **0.75%** | **3134 K** |
| 3 m | **0%** | **0.03%** | **3134 K** |
| 10 m | 0% | 0% | 2346 K |

The live swarm's ablated mass went **397 kg → 15,871 kg**, and the Terra swarm's ICs no longer have to be
shrunk to fit the model: it is a 3 m, ~890 tonne iron asteroid resolved into 1,200 fragments (11 cm to
1.85 m), which is the disintegrated asteroid Robin actually asked for.

**Three things fell out that nothing declares.**

1. **The heated layer SETTLES rather than growing** — ~1.4 cm for iron, ~2.8 mm for basalt. Ablation strips
   the skin as fast as conduction deepens it, and the balance is the classical `δ = α/2v` thermal boundary
   layer of a receding surface. Nobody wrote that thickness; it is where two rates meet.
2. **Basalt ablates MORE than iron at every size** (99.8% vs 94.7% for pebbles, 3.7% vs 0.75% at a metre),
   because its diffusivity is 21× lower so the heat stays at the surface instead of being conducted away.
   That is why stony meteorites carry thin fusion crusts and shed more of themselves than irons do.
3. **A 10 m body still does not reach boiling, and that is Sutton–Graves being RIGHT**, not a limit left
   over: stagnation flux goes as `√(ρ/R_n)`, so a blunter body is heated less — the reason re-entry
   capsules are blunt.

**How the test proves it rather than asserting it.** `a_metre_class_body_glows_because_only_its_skin_heats`
flies the SAME 1 m iron body twice, differing only in `skin_m`: fresh (the real case) reaches 3134 K and
ablates; pre-soaked to the radius (the old bulk case) stays under 1500 K and ablates exactly nothing.

**Still open, and smaller** (docs/46 row 21 keeps a tail): only the skin's temperature is tracked, so the
interior is unmodelled and heat conducting past the front is not accounted anywhere. The resolved
computation is a real temperature PROFILE through the body; the moving-boundary treatment of a receding
surface is its refinement.

**Not measured:** peak frame rate fell from ~200 to ~37 fps at 24k drawn marks. I have not measured where
that time goes and, per this project's own rule, will not guess — `/gpu-perf` before any claim.

## 2026-07-24 (evening) — press the button, watch it burn

**What.** The swarm is visible. Terra holds a `flight::Flight`, a `PlanetAir` environment and a
"Meteor swarm" button; `render::MatterField` draws whatever the engine is holding. RIG-VERIFIED on the
5060 Ti: from 700 km on the night side, one press produces a bright glowing entry streak with the leading
fragment ahead of it.

**Measured through one press:** 600 fragments of a 4,121 kg iron parent, released at 500 km — above the
~296–354 km the engine's OWN `air_reaches` derives, so nothing of the atmosphere is skipped — descending
508 → 0 km, braking 17.0 → 0.4 km/s, reaching 3,016 K, **396.8 kg ablated** into ~3,900 resolved vapour
parcels, arrivals logged with real energies (8.3e9 J down to 6.5e6 J). Correctly INVISIBLE on the day
side: a meteor is not visible at noon.

**The size rule in `matter.wgsl` is a sampling statement, not a look.** A trail parcel seen from orbit is
genuinely sub-pixel — metre-scale, 400 km away — and a raster cannot draw less than a pixel. Real meteors
are visible from the ISS because they are BRIGHT, not because they are large. So the billboard half-size
is `max(true projected size, one pixel)`: above a pixel it is the physics, below it the mark is a point
sample of something really there, and the floor disappears as the camera closes in.

**Two defects Robin's questions found, both real:**

1. *"Does the trail dissipate as it cools?"* It cooled — hottest parcel 1300 → 288 K over ~20 s — and then
   **3,734 parcels sat at 288.00 K forever**, holding 9.1 kg permanently aloft and costing a draw every
   frame. `merged_into_air` asked whether a radiatively-cooling parcel had REACHED ambient, which it never
   can: `p_rad ∝ T⁴ − T_amb⁴` vanishes as it approaches. A parcel is now air once it has radiated all but
   a hundredth of the heat it was SHED with — relative to its own history, so it scales with any starting
   temperature and any world's ambient. Robin's framing, recorded at the call site: *"calculus teaches us
   that some limits may never be reached, but we can get 'close enough' as to dismiss the difference
   without fear of fudge."* The distinction from a dial is that the tolerance is relative to the quantity
   being resolved, so it converges with it and states its own error. **Re-measured: parcels peak at 2,659
   and go to 0, all 396.6 kg booked into the air.**
2. *"Be certain the particles eventually reach the ground/merge so they can safely be forgotten."*
   `an_entry_finishes_and_nothing_is_left_aloft` runs a swarm to completion and asserts the books close and
   then EMPTY — every fragment arrived or was consumed, every parcel became air, mass at the end equals
   mass launched. With guards against a vacuous pass, since an empty sim also has nothing aloft. Measured:
   40 fragments, 33 s, all 40 arrived, 4,115.3 kg landed + 5.4 kg taken by the air = 4,120.7 of 4,121.

**Also:** trail resolution is bounded (`Flight::set_trail_budget`) — past the budget shed mass is booked
rather than resolved. Same mass; the budget is the instance capacity, a real hardware bound, and the
choice is which representation to spend it on (Law IV). And `Flight` now integrates drag in CLOSED FORM
rather than sampling it: an entry decelerates at hundreds of g, and `v += a·dt` at that stiffness
overshoots — the same failure the vapour parcels hit.

**An honest note on the swarm's initial conditions.** They are chosen inside the regime the entry model is
honest in, and the code says so. A first pass with a 2 m parent flew a completely correct entry in which
NOTHING glowed and NOTHING ablated, because every fragment was metre-scale and `atmospheric_step` heats a
body at its bulk heat capacity (docs/46 row 21 — real ablation is a surface process). Choosing a parent
whose pieces are centimetres is staying inside the model rather than papering over it; fixing row 21 is
what would let a metre-class body glow.

**Known, not fixed:** the long dark-flight tail. After the fireball the surviving fragments fall the last
tens of km at 80–340 m/s terminal velocity, so ~590 of 600 are still aloft a minute after the flash. That
is real meteorite dark flight, and the native test proves it terminates — but it means the HUD's "in
flight" count stays high long after there is anything to see.

## 2026-07-24 (later) — "we shouldn't have to wire it into Terra"

**What.** Robin read the plan's last line — *"next: the Terra half, give Terra a body list and a step
loop"* — and rejected the shape: *"We shouldn't have to wire it into Terra. We should instead set it up as
a natural operation of the engine receiving these materializations and rendering them naturally… (unless
you mean wiring in the mass/trajectory introduction with button press part)."*

That correction is the entry. A body list bolted onto a scene is a scene feature wearing an engine's
clothes, and it is the exact failure docs/59 opens by naming (*if it only works in Terra, the design has
failed*). The sanctioned scene-side part is the button that introduces a mass and a trajectory, because
that is an INITIAL CONDITION — which is what a scene is for.

- **`flight::Flight`** — matter in flight, as an engine operation. `introduce` is the one door;
  `introduce_swarm` is `damage::disrupt` fed into it, so docs/59's swarm is a composition of two things
  the engine already had rather than a feature. `step` runs the air, the trail, gravity, and arrival at
  hard matter.
- **`flight::FlightEnvironment`** — the entire seam between one flight law and every world it runs in:
  gravity here, air here, has the path met hard matter. A ground patch answers from a heightfield, a
  planet from its own layered mass and its `AirShell`.
- **`Drawn`** + `GpuParticle::of_matter` + `Simulation::drawn()` — the engine says what its matter looks
  like, once, from real albedo and real temperature.

**Why it was mostly a MOVE, not an invention.** The flight operation already existed and was already
correct — `Simulation::fly_meteors`. It was generic in everything except its ADDRESS: it lived inside a
96 m voxel ground patch, in `f32`, so nothing at planetary scale could reach it. Nothing about drag,
aeroheating or ablation was ever ground-specific; only *where the air is* and *where the ground is*. The
same was true of the render: `ground_scene` built `GpuParticle`s by hand twice (grains, then bodies in
flight), so the scene was reading albedo and calling the incandescence law itself — and a third copy would
have been needed for the trail, a fourth for a swarm. Each copy is a place a scene can quietly disagree
with the physics about what is real, which inverts Law VI.

**The part that would have made it worse.** Extracting `Flight` while leaving `fly_meteors` in place would
have been the Law II violation it exists to close. The ground scene now DELEGATES, and
`simulation::Meteor` is a type alias of `flight::FlyingBody` — it was a second `f32` struct for one
concept, owned by a scene.

**Verified.** 365/365 native (4 new), wasm target builds. MEASURED — ablation is surface-to-volume, so the
air takes a larger share of a smaller fragment. Eight iron fragments entering at 15 km/s from 200 km, as
the parent grows:

| parent radius | fragment radii | ablated |
|---|---|---|
| 1 cm | 3.3–7.5 mm | 94.7% |
| 2 cm | 6.6–15 mm | 69.9% |
| 5 cm | 1.6–3.8 cm | 27.5% |
| 10 cm | 3.3–7.5 cm | 6.0% |
| 30 cm – 3 m | 9.9 cm – 2.3 m | 0 |

That is why shooting stars are small and iron meteorites reach the ground, and nothing in the engine says
so — it falls out of one heating law meeting one mass distribution. The test asserts the TREND, not a
recorded number. (The zeroes are also docs/46 row 21 biting: `atmospheric_step` heats a body's whole mass
at bulk heat capacity, understating ablation past the thermal skin depth. Trend is physics; the exact
cut-off is the flagged limit.)

**A wrong premise of mine, caught by the measurement.** I first wrote the swarm test asserting "the small
fragments burn up" while sizing a parent whose every fragment was metre-scale — so nothing ablated and the
test failed. The code was right and the test's premise was wrong. Measuring the size sweep produced a
better assertion than the one I had intended.

**Also removed:** the ground scene retired a meteor below `1.0e-3` kg, a threshold tracing to nothing
(Law V). Ablation takes `min(net/L_v·dt, mass)` per step, so a body being consumed reaches exactly zero on
its own — and a gram of iron at 15 km/s still carries ~110 kJ. And a real buffer hole: the scene capped
GRAINS at its instance capacity and then pushed meteors on top, writing past the end of the buffer;
`drawn()` emits matter in flight first, so capping one list cannot overrun it.

**Not done / next.** Nothing visual is claimed and no rig was run. To SEE a swarm, a scene has to present
`Flight::drawn()` from orbit — the sanctioned scene-side part, and small — but Terra draws globes and
meshes and has no instanced particle path at all. That is docs/50's remaining render-path increment, and
it is now the only thing between the engine holding a meteor swarm and anyone watching one.

## 2026-07-24 — the flagship's engine half: entry is a collision, a swarm is a disrupted body

**What.** docs/59 Stage A, engine side. Three capabilities, each natively tested, plus a DRY pass Robin
asked for that turned into a real (small) correctness fix.

- **The atmosphere is a thing you collide with.** The engine could detect body-meets-body, and could fly a
  body through air (`atmospheric_step`); what it could not do was NOTICE that a body was in the air — that
  was left to whichever scene cared, which is how entry stays a scene's feature instead of the engine's
  capability. `interaction::detect_atmospheric` is the fluid branch alongside the solid one in the same
  module. Reported as a STATE, not an event, because an impact happens at an instant and flight through air
  happens along a path; the two compose the way the physics does.
- **Where an atmosphere ends, derived.** It doesn't: `ρ(h) = ρ₀·e^(−h/H)` is positive everywhere, and the
  Kármán line is a fact about wings. `air_reaches` asks where *including* the air stops being able to change
  the answer — `|Δv| = a_drag·dt` below `ε·|v|` is not neglecting the air, it is adding it and having no
  effect. It is a property of the BODY, not the planet.
- **A swarm is a disintegrated asteroid, not N placed meteors.** `damage::disrupt`: Dohnanyi (1969) mass
  shares (`m_i ∝ i^(−6/5)`, the exponent a ratio rather than a fitted decimal) normalised to the parent's
  mass exactly, separation at the parent's own escape speed (the just-unbound condition at the disruption
  threshold `ground_effect` already tests), spread = v·t since breakup, and golden-angle isotropy — no seed,
  identical every run, which is what lets a scene fly back to the same crater it watched form.
- **The entry trail.** `VaporParcel`/`Trail`. `ablated_mass` used to be subtracted from the body and
  dropped; now it is shed as hot vapour, which is both the conservation fix and the thing you actually see
  behind a meteor. Parcel SIZE is emergent (vapour expands to the density of the air around it), colour is
  `blackbody_srgb` of its real temperature. Robin's steer — *"rendering/tracking should be decided based on
  the scale it is being viewed at"* — is in the type: `Trail` holds the same mass as resolved parcels for a
  near camera or as a booked total for one watched from orbit, and `Trail::mass()` is the same number both
  ways. Wired into the Ground scene's meteor, so it has a live consumer.

**Why.** Robin's acceptance criterion for the flagship is *"add the meteor-swarm button to any scene that
uses the engine properly and it just works"* — Law II stated as a test. That is only true if entry,
disruption and the trail are engine capabilities on the generic body system, so Stage A builds them there
first and Terra hosts them second.

**Verified.** 361/361 native (10 new), wasm target builds. Measured, not assumed:

- The derived air edge on Earth's own emergent air (ρ₀=1.207, H=8367 m, 20 km/s, 1 s step): **296 km** for
  a 1 m iron sphere, **354 km** for one 1000× lighter, **291 km** at half the step. Body- and
  step-dependent, and nowhere near any declared altitude.
- Mass conservation flown end to end: a 1 cm iron grain entering at 20 km/s from 120 km, body + trail
  checked against the entry mass **every step**, to 1e-12.
- Disruption momentum closes to **1e-16** relative.

**Three things the tests caught rather than confirmed** (all now docs/46 rows or flagged in place):

1. **Isotropic directions with UNEQUAL masses do not conserve momentum.** The heaviest fragment would have
   dragged the parent's centre of mass off its declared trajectory — quietly, since mass and energy still
   balanced. Disruption is internal and cannot move the centre of mass, so velocities are taken in the
   centre-of-momentum frame. The speed spread that falls out (heaviest piece slowest) is now a CONSEQUENCE
   of conservation rather than an assumed size–speed law.
2. **Explicit quadratic drag on a vapour parcel overshoots.** A parcel as thin as the air around it has an
   enormous area per kilogram; a step long enough to stop it reverses it and then accelerates it away,
   which read as vapour speeding up. Quadratic drag integrates in closed form, so the step is solved rather
   than sampled and decays monotonically for any dt.
3. **`atmospheric_step` treats an ablating body as isothermal.** A 0.5 m iron body at 20 km/s barely warms
   through the whole descent; a 1 cm grain reaches iron's boiling point in milliseconds. The model gets the
   observable right (small meteoroids burn up, iron meteorites land) but that is not evidence the mechanism
   is right — it holds only while the body is thinner than its thermal skin depth (~1.5 cm for iron over
   ten seconds). Real ablation is a surface process (docs/46 row 21).

**The DRY pass (Robin: "it's getting pretty long in spots").** Measuring first said the length is not the
interesting part — the duplication is. **G was written out in five modules and two shaders**;
Stefan–Boltzmann in three, one as a truncated `5.670e-8`, so a cooling moonlet and an ablating meteor
radiated by literally different constants. Nothing had drifted far enough to fail a test, which is exactly
why counting is the check and reading is not. `orbit::G` and a new `blackbody::SIGMA` are now the only
definitions. **The guard already existed and I nearly wrote a second one**: `laws::SINGLE_SOURCE` counts a
constant's homes across every Rust source *and* every shader — registering σ took one line, and it
immediately caught the two WGSL copies of G a Rust-only search had missed. Those are legitimate (WGSL
cannot read a Rust constant) so they are PINNED, the `EARTH_RADIUS_M` treatment: a second copy is honest
only when something fails if the two disagree.

**Not done / next.** The Terra half of Stage A: Terra has no body list and no step loop today, so the
swarm has nowhere to fly yet. No rig verification in this entry — nothing visual was claimed, and the
physics is verified natively (docs/46 rows 20–22 record what is knowingly deferred).

## 2026-07-23 (later) — de-resolution WIRED: merge, promote, crater, and the crash the rig caught

**What.** The entry below landed the de-resolution *operator* and honestly called the scene wiring "not
done." It is done now, plus the two tiers Robin steered toward and a render fix. (That earlier "NOT done /
the collapse never ran / bhtree has no potential traversal" text is superseded by this entry — left in place
as the record of what was true at the time.)

- **De-resolution as a CONTACT LAW, not a global search** (Robin's redirect: *"if two sticky particles
  collide and now share a common position/vector, we merge them… done in the shader, nearly free"*). Three
  race-free kernels in `sph_step.wgsl` (`cs_merge_pick`/`apply`/`retire`, disjoint write sets, absorber by a
  total order). TWO gates, both required: REDUNDANT (`r < h/2` ∧ `|Δv| < c_s`, the material's own numbers)
  and NECESSARY (`n > merge_budget`, and the budget is MEASURED — the substep throttle bottomed out AND the
  frame still over budget). Conservation exact; the destroyed relative KE becomes heat in `u`. **Materials
  never blend** (same-`mat` only), which RETIRES the mixture-EOS IOU and preserves composition: a body
  converges to one particle *per material*, each at its own radius (the dense one sank).
- **Promotion to a layered body** (Robin: *"a planet is a promoted particle with more properties/analysis";
  "as above, so below"*). `promote_settled_bodies`: a settled self-bound clump above `rounding_mass`
  (self-gravity beats material strength — the rock/body boundary, reproduces the ~300 km potato radius)
  leaves the particle set and becomes a layered `orbit::Body` whose matter is SAMPLED from its own particles
  (`accretion::sample_layers` — measures the differentiation the sim made, does not declare it). **`ext_mass`
  is now load-bearing** — the promoted body gravitates on the survivors through it (Law IV). Gated on the
  same quiescence as the merge: promoting or merging mid-shock was MEASURED to eat the disk (birth
  0.34/0.31/0.25 M☾ → 0.00 until the gate was fixed; docs/44 §6 said "demote on quiescence" and I'd quoted
  it before applying it).
- **The gate Robin caught:** the first promotion gate was `MIN_MEMBERS = 24` — unsatisfiable *because*
  merging works (it destroys the count). Same shape as the O(k²) binding sum that exploded when clumps
  united: a criterion written in a quantity the mechanism itself consumes. Replaced by the mass gate above.
- **`bhtree` potential traversal** (`potentials`/`self_potential_energy`), so the binding energy is
  O(N log N). Corrects a prior measurement that had blamed `self_pe` for cost that was actually the FoF pair
  loop (the synthetic blob's linking length exceeded its own radius).
- **The crater renders** (docs/46 row 18 closed). `globe.wgsl::crater_sink` sinks the surface into a
  paraboloid; `accretion::crater_bowl` sizes depth AND radius from the measured excavated volume plus the
  sourced simple-crater shape d≈0.4r. The old radius came from a `0.72` dial while only depth was measured —
  a flat saucer (d/r≈0.06) that reached the shader correctly and rendered invisible. After: d/r=0.40.
- **A crash the rig caught, no test would have:** `cs_merge_retire` set a mass to 0 but left the particle
  LIVE, so it kept integrating, its density → 0, `p/ρ²` → NaN, and the NaN reached the disk-stat sort. Fixed
  by making retired particles inert in every kernel AND filtering non-finite/mass-0 in `DiskView` with
  `total_cmp`. "Harmless because massless" was true for its effect on others, false for its own evolution.

**Verified.** Native 347/347. `tools/sph-verify` on the RTX 2070: force/KDK/spherical+planar bulk +
`ext-mass` (a de-resolved body gravitates: vx 39.858 vs analytic 39.857 m/s) + `merge` (128→20, mass/mom/
energy conserved) + `merge-materials` (128/128 survive when every pair is iron+basalt) + `merge-gate`
(budget 0 merges nothing) + `merge-finite` (no NaN survives). Rig: promotion observed
(`promote: 3 particles → 6.794e21 kg, 1 layer peridotite` = 0.093 M☾, matching the disk stat), scene runs
clean, crater geometry rig-measured d/r=0.40. `a_crater_bowl_keeps_its_shape_at_every_size` independently
re-derives ½πr²d and caught a factor-of-2 volume error the rig could not. Deployed to integrity.bothead.net.
**Not verified:** a fully unambiguous daylit face-on crater screenshot (needs a camera-aim hook the scene
doesn't expose); promote-then-survive in one continuous run since the crash fix.

## 2026-07-23 — de-resolution: a united clump can become one gravitating body (docs/44)

**What.** Robin: *"an essential efficiency/optimization component MUST be resolving debris (clumping) when
particles that are sticky (gravity/liquid/etc) unify in trajectory... we have a large, cohesive disk of magma
that has united; this should become a single body"*, and *"stragglers ... should be absorbed too. A meteor
that impacts the moon becomes part of the moon unless it hits escape velocity on the rebound."*

The operator already existed. `accretion::accrete` found self-bound clumps (`internal_ke + self_pe < 0` plus
a Roche gate) and returned the promoted bodies AND the particle indices they consumed — fully tested, with
**zero production call sites**. The four live callers of `find_clumps` only MEASURE. Nothing has ever removed
an SPH particle at runtime. So the criterion existed and the collapse never ran (docs/48's pattern again).

Four things had to be true before it could be wired, and each is now:

1. **It stopped losing physics.** `Body` was `{pos, vel, mass, rho, radius}` — no angular momentum. The module
   doc claimed the spin was *"folded into the body ... recoverable from the members"*, but there was no field
   for it and the members are exactly what a de-resolution pass deletes. Any caller consuming
   `Accreted::consumed` would have destroyed the spin of every clump it promoted **while mass, momentum and
   COM still balanced exactly**. A rotating disk is where that term dominates. Added `ang_mom` and
   `thermal_ke`/`thermal_j` — the heat deliberately NOT the whole internal KE, since a coherent rotator keeps
   that as spin and counting it twice injects energy through a change of representation (docs/44 §7). Split
   via `E_rot = ½ω·L`, `ω = I⁻¹L`. FLAGGED: <3 members or collinear geometry has no invertible inertia
   tensor and over-reports heat; the spin is carried regardless.
2. **A de-resolved body still gravitates.** `sph_step.wgsl` sums gravity over the particle set plus one
   optional bulk, so a clump leaving that set would stop acting on the survivors — changing what is TRUE, not
   just how it is stored (Law IV). Added `@binding(8) ext_mass` + `Params.n_ext` (which took the `_p1` padding
   slot, so all offsets and the 80-byte size are unchanged) and `GpuSph::set_external_masses`.
3. **Stragglers rejoin.** `Body::absorbs` gates on the body's OWN escape speed at the contact point
   (`r <= radius`, `|v_rel| < sqrt(2GM/r)`) — no dial. `Body::absorb` conserves mass, momentum, COM and total
   angular momentum, spins the body up on an off-centre strike, and keeps the energy budget closed.
4. **One answer to "what is the disk?"** Four routines each carried the same preamble and had drifted; see
   docs/46 row 17. `gpu_sph::DiskView` is now the single definition.

**Also fixed, found while measuring.** `gpu_disk_stats_json()` ran EVERY FRAME with no cache and no `?nostats`
gate, to render one HUD line — friends-of-friends plus an O(k²) binding sum. The CPU disk stats thirty lines
above already carried a *"throttled to ~1 Hz"* comment for exactly this reason. Now throttled the same way.

**Verified.** Native **341/341** (was 337). `tools/sph-verify` on the RTX 2070 — force RMS 1.85e-6, KDK
integration, spherical + planar bulk, and a NEW positive external-mass check, since every other harness runs
`n_ext = 0` and would pass with the channel inert or wrong-signed:

```
ext-mass: PASS -> vx=39.858 m/s vs analytic 39.857 m/s (rel 1.52e-5), a_ref=3.986 m/s^2
```

Conservation and drift tests were **mutation-checked**: zeroing `ang_mom` fails by the full spin share;
`thermal_j = internal_ke` fails the rigid-rotator assertion; restoring the pre-fix disk filter fails with
"the hyperbolic particle must be counted as escaped, got 0".

Measured cost of the binding sum (`find_clumps_cost_against_clump_size`, `--ignored`, release):

```
  members     ms
      500    1.9
    1,000   11.2
    2,000   33.0
    4,000  121.5
    8,000  492.1
```

**NOT done, and the blocker is honest.** The scene wiring is not in. That measurement makes a naive per-frame
pass unusable *exactly* on the united disk it exists to catch — one call over a 20k clump extrapolates to
seconds, i.e. the operator gets catastrophically expensive at the moment it starts succeeding. The
prerequisite is an O(N log N) binding energy: `bhtree::BarnesHut` exists and is verified but has only
`accelerations`, no POTENTIAL traversal. Adding one (same tree, same opening criterion, sum `Gm/r`), pinned
to the exact O(N²) sum, is the next step — then the pass hooks in where `sph_snapshot` lands.

## 2026-07-23: the descent corridor stops running out of pixels

**What.** The space band's side of the close-range render, reused rather than re-invented.
The one surface sampler now has a name (`terra::globe_mesh::SurfaceSampler`): the globe mesh
builder, Terra's ground cap and the new corridor cap all read a body's surface through it, so
no two renders of one body can disagree about its continents or elevation. On the Ground Zero
descent, once the arc drops below the derived hand-off altitude the scene fills the same
`terra::ground_cap` patch Terra flies over, in the crust frame around the sub-camera point,
and draws it through the globe's own conventions (same view projection, the spin as the model
rotation, the eye re-added as an f64-built translation), cross-faded over the coarse globe and
replacing it outright once the cap covers the view past the horizon. The hand-off is derived
from the raster's own resolution: `ground_cap::handoff_alt_m(texel, budget)` is
`site::view_resolution_distance` asked about one texel, the altitude where one texel of the
finest shipped raster subtends the same angular budget the site materialization threshold
uses, about 19,500 km for the shipped 2048x1024 Earth rasters; `Raster::texel_arc_m` supplies
the texel. The fade spans the first octave of deficit; Terra reads the identical derivation and
its declared 40 km / 15 km cap constants are retired; the cap's depth lift became
altitude-proportional (the old 20 m ceiling lost the depth fight once the fade band's top
became thousands of kilometres instead of a declared 40 km).

**Why.** A user test on Ground Zero: the globe blurs when zoomed in. The space band textured
its Earth from planetary-scale rasters through a 192-per-face-edge mesh, so on the descent the
data was exhausted and the renderer stretched it, and the out-and-back arc flies straight
through that corridor. Terra already owned the cure (the cube-sphere cap and the material
relief), and one body definition serves both scenes, so the fix is reuse behind one derived
hand-off, not a second close-range path. Where even the finest raster is out of texels (the
known missing finer LOD tier), those texels at their true size plus the material relief are
the honest floor; blur is not.

**Verified.** 405 native tests green (400 baseline plus 5: the hand-off derivation pinned to
the shipped raster size and to `view_resolution_distance` itself, the finest-raster rule, the
one-octave fade, the covers-past-the-horizon skip rule, the proportional lift against the
depth buffer's own resolution, the raster texel arc). wasm32 check clean. Headed on the Mac
(mac_shot pattern, port 7299, `web/rig/mac_corridor.mjs` on /groundzero.html): the arc flown
by its own control and screenshotted at celestial, ~5,000 km, ~500 km, ~50 km and the 1.4 km
low hold; the rig pixel-checks the mid-corridor frame and re-flies the out-and-back when the
site arrives on the night side (the crust phase at arrival is real physics under the
compressed approach, and a black night ground verifies nothing), first daylit arrival on
flight two. Viewed: at 5,000 km the coastlines resolve where the old render smeared vertex
colours; at 500 km and 50 km the biome texels hold their true size and the coast stays a
line; at the low hold the ground is a clean lit surface under the site's fine matter. Zero
console errors. Terra re-verified across its seven descent stations (`mac_descent.mjs`, the
raster's texel blocks now honestly visible from orbit where the old globe smoothed them) and
all six scenes smoke clean. Known seams, stated: the cap's outer boundary is visible mid-band
as a fine-to-coarse data edge (and near the terminator the lift advances daybreak slightly at
high altitude), and at the 1.4 km floor the 8 m relief tiles span ~6 px, so mip filtering
averages the mottle nearly flat: the finer LOD tier remains the missing rung.

## 2026-07-23: the drop arms for the launch window, not the instant

**What.** The launch-window intercept (`crates/engine/src/intercept.rs`), pure and natively
tested: given the current N-body state, the body to drop, the planet's declared spin (day
length and accumulated spin angle) and the declared site (lat/lon), it computes where a
from-rest fall released at time t hits by INTEGRATING THE SCENE'S OWN LAW (`orbit::verlet_step`
plus the swept first-contact forecast - no analytic stand-in; the Sun's tide and the planet's
recoil bend a multi-day "radial" fall by real degrees), then solves for the next release time
at which the site rotates under the impact azimuth, returning the window, time-to-window, fall
duration, the solver residual and the polar plane offset timing cannot change. Wiring: on a
world that declares a ground site, `drop_moon` ARMS this window instead of releasing; the
countdown runs in sim seconds inside `step_substep` and the release fires itself at the nearest
substep boundary (a stated ±dt/2 quantization); the HUD carries "DROP ARMED · window in T-...".
A world without a site keeps the instant drop, and Reset disarms.

**Why.** Drop Moon rarely hit the declared site: the ball rides a rotating Earth and the fall
takes days of sim time, so ground zero is a moving target - correct physics, bad demo control.
The honest fix is the one any real mission uses: never move the ball, never bend the
trajectory; choose the release time from data the engine already holds deterministically.

**Verified.** 394 native tests green (391 baseline plus 3). The closing test replays the WIRED
release at the Ground Zero world's own 118,000x substep (~123 s), countdown quantization
included: the contact lands 0.086 degrees of spin-axis azimuth from the site (about 10 km of
arc at the site ring; solver's own residual 0.0003 degrees), against a stated 1-degree
tolerance; the 44.1-degree polar offset between the fall's equatorial impact ring and the
declared 45N site is geometry the release time cannot move, reported by the solver rather than
bent away. A site carried half a turn about the spin axis waits 44,538 s longer - about half a
sidereal day - for its window, with fall durations equal to 33 s over 4.836 days and the
inertial impact azimuth drifting only 6.1 degrees (the Moon's own orbital drift over the wait):
a later window, never a bent trajectory. Headed on the Mac (mac_shot pattern, port 7099,
`web/rig/groundzero_window.mjs` on /groundzero.html): Drop arms with the HUD reading "DROP
ARMED · window in T-23h 31m sim · then a 4d 18h fall to ground zero" while Luna stays on its
orbit; at the world's own rate the release fires itself (countdown clears with no second
input), the fall runs to contact, and the materialized site's event window books the arrival
(boundary: 477 guards, 0 uncovered, arrived KE +3.67e12 J / IE +7.17e14 J, peak 304 m/s) with
the pi-gate line alongside; zero console errors; screenshots viewed.

## 2026-07-23: the declared site sits on the fall's own impact ring

**What.** Ground Zero declares its site at lat 45, lon 0 rather than the ground scene's 45N 100W.

**Why.** The whole cast starts in the orbital plane with in-plane velocities, so a from-rest lunar
fall is confined to that plane and its reachable contact points form the great circle the plane cuts
through the crust. Release timing can fix the azimuth but never the polar plane, so a site 44 degrees
off the ring could never be hit, whatever the window solved for.

**Verified.** The derivation is written into the world file's comment, and the solver test asserts
the declared site's plane offset reads ~0.

## 2026-07-23: the out-and-back arc: one camera path from the ball to celestial and back

**What.** The demo choreography's camera path exists: `crate::arc` (pure, natively tested) plus
a drive in the space band and a plainly-labelled control on the Ground Zero page ("Demo arc ·
drives camera + time only"). One press takes the camera from wherever the manual rig stands and
glides it down to the site; the next pulls out to celestial framing; the next descends home:
one continuous parameterization, no cuts, no scene switch, either direction, with the docs/59
trigger materializing and folding the site along the way. The span is derived at both ends:
floor = the site's finest materialized quantum over the docs/49 angular budget (the ball's
one-rung child, 1.37 m, gives ~1.4 km, the deepest framing the current rung honestly serves,
and the tested point at which absolute-f32 rendering is still sub-pixel, so Terra's
camera-relative-eye convention is not yet needed); top = the fold threshold at the scene's own
1.7 whole-orbit margin (now one constant, `arc::WHOLE_ORBIT_MARGIN`, where two literals lived).
The pacing rule is declared-or-derived, never buried: sim compression proportional to camera
distance (holding apparent angular rate constant), anchored to the world's declared
`time.scale` at the top, flooring at real time near the ground; the world file declares the one
new number, `arc.octave_s` (real seconds per octave of scale). Two derived rules make a
spinning, time-compressed crust rideable: crust-anchored quantities (hover direction, look
target, view-up) weight by the reciprocal of the compression, so nothing drifts across the view
faster than Earth's REAL rotation; and the descent aims where the site WILL be, the remaining
crust turn under the geometric glide is closed-form (Ω·τ·(S−1)), a constant of the motion, so
the site rotates into place beneath the camera exactly as it arrives.

**Why.** The demo decision is out-and-back: open at the ball (the scale referent), pull out
while sim time compresses, witness the de-orbit and impact at celestial scale, descend to the
re-cohered site. The trigger was already bidirectional; what was missing was a camera that
spans standing-at-the-site to celestial without a representation break, and a time-compression
law tied to altitude instead of a hand-set dial. The arc touches nothing physical, it is Law
IV/VI kept deliberately: a camera/time driver whose every crossing goes through the site
trigger's own laws.

**Verified.** Native suite 394 passed, 0 failed, 22 ignored (388 baseline + 6 arc tests: span
derivation pinned against `materialize_site`'s own finest particle, pacing endpoints and
proportionality, pose continuity over a compressed spinning crust in both directions, the
lead's conserved quantity, the pan shaping, the declared pacing in the shipped world). wasm32
check clean; vite build clean. Watched headed on the Mac (mac_shot pattern, port 6999,
`web/rig/mac_arc.mjs`): the arc ran station to station with ZERO console errors, celestial
start (site materialized on load, x118,000), mid-descent (x80, aim glided onto the site),
surface hold (camera 2 km from the site, x1 real time, ball + patch cluster centred), pull-out
(x104 mid), celestial hold at 1.62e9 m (site FOLDED: 750 particles, 1.3134e8 kg returned, drift
+0.0e0), and the return re-materialized the same site. With IMPACT=1 the full choreography ran:
Luna dropped from the celestial hold, the GPU impact witnessed at scale (incandescent remnant,
Earth day 23.9 h -> 25.7 h on the HUD), and the descent through the quieted aftermath
re-materialized the site carrying the live field's sampled state ("u sampled from the quiet
field: 3.55e6 J/kg (peak 1012 < v_q 4358 m/s)"), the hand-down path exercised end to end from
the camera's side. Honest remainders: the opening framing shows the ball as a small central
cluster (going closer needs the next rung down, docs/59 item 4), and the ball's own destruction
at the site awaits the mid-event hand-down and site dynamics (docs/59, docs/46 row 18).

## 2026-07-23: the ground-zero demo is a world definition

**What.** The docs/23 demo now exists as data the engine executes, not as a scene struct.
`web/public/worlds/ground-zero/world.json` declares the full cast in one file: the Sun, the shared
Earth and one Luna instance on her real orbit (the mean distance and its circular speed, the same
declared state the Space world carries), plus a `ground` block placing ground zero at a lat/lon
site on that same Earth with the iron ball declared as cohesive matter in the patch. A new page,
`groundzero.html` (scene picker: Ground Zero), points `data-world` at the file and loads it
through the existing space-band host; no engine or host code changed for the page, and no new
schema was needed, because a system world can already carry the `ground` block and `GroundDef`
already declares `planet`, `lat`, `lon` and `bodies`. What sets the page apart from Space is not
the drop, which Space has too; it is the declared iron ball standing at the impact site, the
witness the zoom milestones descend to, and the page says so. Two native tests make the shipped
file executable truth: one runs BOTH halves (the system cast parses through the space band's
schema, is star/planet/moon, and Luna's declared state is a bound orbit at the mean distance; the
ground half builds through `Simulation::from_json`, derives its column from the shared Earth at
the site, and builds the ball as a bonded iron lattice), the other pins the ground-zero round trip
(lat/lon to a point on the orbital Earth's surface and back, through the one `geo` conversion,
landing on land).

**Why.** The demo must ship as a definition the space band machinery executes; adding a third
`#[wasm_bindgen]` scene is forbidden, and worlds-as-data (docs/43, docs/51-55) is the seam that
makes a scene a file. What runs today is what the milestones allow: the orbital system with the
brake and drop controls, ending in the same emergent GPU impact. The ball exists in the definition
but nothing renders it at orbital scale; the zoom milestones (docs/59 order of work 2 to 4:
descent camera and trigger, conserved hand-down, re-coherence) are the consumers of the ground
block, and the world file's own comment names that IOU rather than hiding it.

**Verified.** Full native suite green including the two new tests; wasm32 check clean; the laws
scans pass over the new world file (no emergent quantity declared, no defined-body override).
Watched headed on the Mac (mac_shot pattern, port 6399): the Ground Zero page renders the space
band with Earth crescent-lit in the Sun's light, Luna in frame, the Earth and Luna focus buttons,
and brake/drop controls. Driving the Drop control headed: the HUD switches to "impact trajectory ·
closest approach 1 km (inside contact at 9,551 km)", the GPU impact assembly takes over, and the
view settles on the incandescent post-impact Earth. All of it ran from the definition.

## 2026-07-23: the site enters dynamics, and the drop breaks its ball

**What.** The remaining core of the zoom hand-down (docs/59): the materialized fine site now
STEPS, and a landed drop's arriving energy moves and breaks its matter. Two pieces. (1) The
release gate resolved on real relief with a DERIVED bound, not a declared one. Measured first:
the site's relax plateau is a true fixed point (oscillates around 4.9e-2 all the way to the
5000-iteration cap, never converging toward the strict 5e-3), and the cause is the release
criterion's own reference - the children's sum smooths at the child scale h_c while the target
is the coarse field read at the interface scale (h_c + h_p)/2, and near rough relief the coarse
field genuinely answers the density question differently at those two scales. The rung now
judges a PROVEN stall against that disagreement, measured from the coarse field at the
children's own sites with the same denominator as the release error (`refine::scale_mismatch`),
and releases with the residual and the derived bound both stated (`RelaxReport::release_bound`).
Measured: the relief lattice's 5.1e-2 plateau under its 1.2e-1 mismatch; the site's 4.8e-2 under
9.1e-2; a uniform interior reads ~4.5e-2 across the same interval (the coarse lattice's own
discreteness at the finer read scale - stated as the floor it is); the strict bound remains the
criterion for every converging run and an unguarded truncation still refuses. (2) The released
parcels are cohesive matter through the ground scene's own machinery: a new
`CohesiveBody::from_parcels` carries the ONE builder law (bond k = E*L capped, break strain,
restitution-derived damping, catalogue specific heat, planet gravity) for both the ground
scene's lattice balls and the site's split children; `site::SiteDynamics` steps them under
bonds, gravity and the one terrain-contact law (the ball rests on the declared surface exactly
as the ground scene's ball rests on its voxels; buried patch matter meets the bowl wall through
the same non-injecting resolve in the wall's local frame). During a live event the guard band's
booked step-to-step delta - the coarse field's per-kilogram statement of what arrived at this
sub-resolution ground - is delivered through the one door (`Aggregate::deposit_impact`,
entering from the up-shock side); fate is `damage::classify`'s per parcel, the ball's verdict
is the ground scene's word, the fold stays gated by the docs/61 gauge, and the release gate
still keeps an UNRELEASED patch out of dynamics.

**Why.** The demo's final beat is the declared ball shattering from the drop seen from space -
one event read from one file at two scales. Everything ahead of it existed (trigger, guards,
window, gate); what was missing was the site actually being matter that moves. Law II bound the
build: no new laws, the ground scene's contact, deposition, fracture, settle and re-cohere
machinery reused with the site as its second consumer.

**Verified.** Red first at the seams: the relief test was rewritten to expect release under the
derived bound and failed against the refusing rung; the dynamics tests were written against the
missing API and driven green. Native: the quiescent site's ball falls, rests and stays intact
with every parcel classifying Intact, the gauge settles and the fold returns the declared mass;
the demo beat at the seam - a moon-magnitude boundary pulse (u jump 4.8e6 J/kg, bulk 2.2 km/s)
- shatters the ball by classify alone (fate 0 solid / 42 fractured / 171 molten / 60 vapor,
delivered J equal to the booked arrival to 1e-9, mass conserved, mid-event fold refused); an
artificially unreleased site is refused dynamics with the rung's own residual quoted. Full
suite 403 green, wasm32 check clean at the baseline warning count. Watched headed on the Mac
(mac_shot pattern, port 7199, `web/rig/mac_site_dynamics.mjs` on the Ground Zero page,
screenshots viewed): at load the HUD reads the audit plus "released 4.8e-2 (bound 9.1e-2, the
field's own scale mismatch at the stall)" and "ball INTACT (72/72 bonds) · parcels 273 solid";
Drop arms for the launch window and fires itself; the boundary window opens as the shock
reaches the site (measured on the HUD: arrived IE +1.67e15 J at the band, peak boundary 6019
m/s); the verdict flips to "ball SHATTERED (0/72 bonds)" with the fate mix running to
"272 vapor" and "boundary delivered 1.12e14 J over 18 steps" - the moon-drop's energy density
vaporizes the whole patch, which is the honest outcome, reported as such. Zero console errors
across the arc.

## 2026-07-23: the event reaches ground zero as boundary state, booked

**What.** The hand-down design's three decisions, implemented. (1) The Ground Zero world's
declared site pre-resolves in `load_site_world`, before any event exists, and the HUD carries
the audit from the first frame; the descent trigger stays as the general path, and the only one
when a mid-event load refuses with its measured speeds. (2) During a live impact the guard band
re-samples the coarse SPH field once per coarse readback (`site::resample_guards`): each guard's
velocity, specific internal energy and density become the field's own Shepard interpolation at
the guard's position, positions and masses untouched, so the guards ARE the coarse field at the
boundary and no parcel is counted twice; `site::EventWindow` books the boundary state at open,
latest and peak, drift against an independent audit bounded at 1e-6, and the docs/61 gauge now
sees the boundary's real speeds, so a hot site refuses to fold. The sampled state inheriting the
coarse field's collapsed EOS set is the stated IOU on the window's own line. (3) Cold mid-event
materialization keeps refusing with measured speeds, unchanged. The pi-scaling gate gained its
end-to-end consumer: the prediction freezes from the measured contact state (barycentric closing
speed, measured impactor mass), `refine::measure_crater_rim` reads the rim off the field in
rings of the field's own quantum, and the verdict, or the stated refusal when the quantum cannot
carry one, renders next to the window with the coefficient vintage named.

**Why.** The trigger half landed a site that could exist; the event's energy never reached it,
and the literature's rule (no refinement inside a shock) means the energy must arrive as
boundary state at a site that already exists, not as a mid-shock hand-off. The window's booked
drift bound is the conservation statement the LOD bridge owed, and the crater cross-check is the
validation gate docs/59 prescribed instead of eyeballing.

**Verified.** 391 native tests green (388 baseline plus 3). The window book: a quiet-hot-quiet
pulse across the shipped site's 477-guard boundary books arrived KE/IE equal to an independent
f64 audit within 1e-6, returns to zero when the pulse leaves, guards carry exactly the uniform
field's state, fine children bitwise untouched, mass single-owner at 1.313357e8 kg through the
whole window. The rim measurement: a synthetic bowl of angular radius 0.3 rad measures its rim
within one quantum of the true 30 m and passes the gate; a one-ring dimple refuses sub-quantum
with the quantum named; an intact shell refuses as no-depression; the demo drop's prediction
(Luna into basalt crust at the mutual escape speed, hand-computed rim 1.41e6 m) sits in the
plain factor-of-two regime. Headed on the Mac (mac_shot pattern, port 6899,
`web/rig/mac_event_handdown.mjs` on the Ground Zero page): at load the HUD reads the full audit
line plus "pre-resolved at load, before any event" with the camera at 646,242 km inside the
952,220 km threshold; after Drop Moon the event window opens on the HUD with all 477 guards
covered and books the boundary energy arriving, from an early arrived KE -6.6e10 J / IE +6.8e10 J
at peak 304 m/s through to KE +7.7e12 J / IE +8.0e14 J at peak 1,088 m/s after 337 coarse steps,
the EOS-collapse IOU on the same line; the pi gate renders live and lands on its honest verdict,
"rim 5838 km measured at the 1168 km quantum vs 1396 km predicted from the 9.7 km/s contact:
SANITY PASS (ratio 4.18; the crater rivals the body, so only the order-of-magnitude bound is
honest)" (the first run of the rig measured this exact case as a plain 2x FAIL, which is what
widened the gate's degrade condition to the measured rim; the quantum itself balloons to 1,168 km
mid-event because decompressed ejecta are the widest thing one particle answers for - measured,
stated, not smoothed); zero console errors across the run; screenshots in the rig's output
directory, viewed.

## 2026-07-23: the camera crossing its view threshold materializes ground zero

**What.** The first camera-driven resolution-by-necessity trigger (docs/59 order-of-work item 2's
trigger half, plus the entry point of item 3), wired into the space band and deliberately
mirroring the moon-drop's resolution-distance idiom: one derived distance, one crossing check per
frame, one materialization pattern. `crate::site` derives the view-necessity threshold as the
distance where one coarse SPH particle's matter share, `s = (m/rho)^(1/3)`, subtends the docs/49
angular budget (the one declared fidelity dial): `d* = s / theta`, the inversion of the
camera-granularity law. For the 2400-particle Earth statement at the crust's in-situ density that
is 9.52e8 m; when a live celestial field exists the quantum is measured from its own particles
instead. The bidirectional `SiteTrigger` demands Materialize below the threshold and Deresolve
above it, and a demand stands until the crossing actually executes, so refusals stay on screen
and the trigger re-arms on ascent for the out-and-back demo arc. Materialization reads the Ground
Zero world's own `ground` block (the shared Earth's `surface_strata` at the declared lat/lon, the
declared iron ball) and goes through the refine rung: equal-mass coarse parents (the ball's real
mass sets the rung) in a guarded bowl under the real free surface, split toward release, ledger
surfaced to the HUD. The downward crossing goes through the docs/61 criterion (`SettleGauge`):
settled folds back to the summary with the fold audited; unsettled honestly stays. The smallest
honest energy hand-down: a quiescent live field's specific internal energy is sampled at the site
(quiescence is `recohere::quiescent_speed` at the coarse quantum); a mid-event field refuses with
the measured speeds stated; the full mid-event hand-down is the next milestone. The refine rung
was fixed where its first consumer broke it: the density error is now denominated by
`max(target, the particle's own in-situ density)` so a coarse-vacuum fringe cannot read an
infinite error, and a stall guard turns a measured convergence plateau into a prompt stated
refusal (thresholds an order below the slowest releasing run's flattest window, so nothing that
released before is refused now).

**Why.** The demo arc is out-and-back (open at the ball, pull out, witness the impact, descend to
the aftermath), which puts this trigger and its bidirectionality on the critical path; and the
engine must not grow a second materialization idiom when the moon-drop already has the right
shape (Law II). Law IV bounds it: the camera changes representation, never existence, and the
ledger is what proves the change conserved.

**Honest limits, stated where they bind.** This site's relief stalls the relax at a measured
4.8e-2 plateau (an order over the 5e-3 release bound; the flat and free-surface lattice cases
release fine at 171 to 1415 iterations), so the patch materializes as the EXACT conserving split
with the residual quoted on the HUD; the release remains the gate between the site and any entry
into dynamics. The ball splits exactly but does not relax: an isolated sub-resolution body has no
uniform coarse environment to relax against (measured divergent). The fine site enters no
dynamics this milestone, and the 1 m grass skin is sub-quantum at this rung. docs/46 row 18
carries all of it.

**Verified.** Red first at the pure seams: the trigger and threshold tests were written against
stubs returning nothing and failed; the materialize, hand-down, column-agreement and fold tests
failed against a stub returning a refusal, then went green as the physics landed
(`site::tests`, 6 tests). The rung's new behaviour is pinned at the refine level red-first too:
the free-floating slab measured `achieved: inf` before the metric change and now refuses with a
finite stated error; the relief stall test would catch a silent release. Full native suite
388/388 green, wasm32 check clean at the baseline warning count. Watched headed on the Mac
(mac_shot pattern, port 6499, `web/rig/mac_site_materialize.mjs` on the Ground Zero page): at
zoom 1.0 the camera sits at 648,696 km, inside the 952,220 km threshold, and the site
materializes on load with the HUD reading the full audit (ball 13 + patch 260 fine, 477 coarse
guards, 1.3134e8 kg in and 1.3134e8 kg out, zero angular-momentum drift); the particle cluster is
visible on the disc at the declared site (screenshot, magnified crop); zooming out to
2,668,401 km folds it (750 particles, 1.3134e8 kg returned, drift +0.0e0 kg) and the cluster
leaves the disc; zooming back to 187,222 km re-materializes it. Zero console errors across the
whole arc.

## 2026-07-23: the descent camera holds precision from orbit to the ground

**What.** Terra renders under one camera-relative-eye convention (docs/59 order-of-work item 2:
the descent camera that holds f32 precision to 2 m). The convention lives in `terra::fly_camera`:
`View` now carries ONLY the eye-at-origin view·projection (`vp_abs` is gone; an absolute-eye
matrix at planet radius IS the precision bug, so the type no longer offers one), and everything
Terra draws goes through it. The ground cap already subtracted the eye per-vertex in f64; the
static globe and grain-shell meshes now draw with a model translation of −eye built in f64 and
cast once, and the star billboards hang around the origin. The triplanar relief textures stay
surface-fixed across the change through an anchor: the eye folded modulo the 8 m texture tile
(tiny, so f32-safe) re-added in `globe.wgsl` before projection; this also ends the cap and globe
disagreeing about texture phase across the cross-fade. In the final metres: the coarse globe is
skipped entirely once the cap fully covers the view (`ground_cap::CAP_FULL_ALT_M`, 15 km; below
that the depth buffer's ~50 m resolution at the horizon cannot separate two copies of the same
surface, so one of them must not be there); the cap's depth-separation lift scales with altitude
(`ground_cap::cap_lift_disp`; full 20 m wherever the globe is co-drawn, shrinking below so it
can never reach the eye; the old fixed 20 m sat ABOVE a camera standing 2 m up, showing the cap's
underside); and the near-plane floor drops from 1e-6 display units (~6.4 m; it clipped the
ground underfoot at standing height) to 5e-9 (~3 cm).

**Why.** One continuous camera from celestial view to standing at ground zero, no scene switch
(Law IV: the camera changes representation, never existence). Raw f32 at Earth's radius has
~0.4 m ULP; naive world-space rendering re-rolls that error every frame as the eye moves, which
is ground-level jitter; the fix is representational, not physical, so it belongs entirely to the
camera/render layer.

**Verified.** Four new native tests pin the scheme's stated bounds: relative-eye round trip
< 1 mm at planet radius with the naive absolute-f32 path measurably losing centimetres
(`camera_relative_eye_round_trip_is_submillimetre_at_planet_radius`); the globe's model-relative
residual < 1.5 m and < 0.1 pixel at its nearest visible distance
(`globe_model_translation_stays_subpixel_where_the_coarse_globe_is_drawn`); texture phase
surface-fixed to < 0.1 mm (`triplanar_anchor_restores_surface_fixed_texture_phase`); and the lift
below the eye at every altitude while reaching full depth separation wherever the globe is
co-drawn (`cap_lift_stays_below_the_eye_and_reaches_full_depth_separation_with_the_globe`). Full
native suite 357/357 green; wasm32 check clean. Visually (headed Chromium on the Mac,
`web/rig/mac_descent.mjs`, real Metal WebGPU): a stepped descent over the Himalaya at 12,000 km /
2,000 km / 25 km (the cross-fade band where cap and globe co-draw) / 12 km / 100 m / 2 m, plus a
2 m look-down over Sahara sand; no z-fighting bands in the blend band, no cap underside at 2 m,
horizon and stars correct, sand relief texture resolving at standing height. Sub-metre smoothness
probed by stepping the camera sideways 0.25 m at a time at 2 m altitude and diffing consecutive
frames: per-step image change uniform to under 1% across seven steps (quantized eye handling
would alternate no-change/double-change at ~0.4 m ULP). The stair-step horizon silhouette at low
altitude is the elevation raster's own blockiness, present identically on main before this
change (compared side by side), and is the known missing finer LOD tier, not a regression.

## 2026-07-23: one Earth serves the orbit and the ground

**What.** The three shipped scenes stopped carrying private Earths (docs/59 order-of-work item 1;
docs/46 ledger row 16). The ownership call, made provisionally: the WORLD DEFINITION owns the body
(docs/43's direction) - `assets/bodies/earth.json` is the one record of Earth's orbital parameters,
layered matter and surface sources, and a scene only PLACES it and asks for a representation.
Concretely: the space band's `EARTH_MASS`/`EARTH_RADIUS_M`/`MOON_MASS`/`MOON_RADIUS_M` constants
(and the `DISPLAY_SCALE` const derived from one) are gone from `lib.rs`, replaced by cached reads
of the definitions; Terra's radius resolves from the body its world names
(`declared_planet_radius`, natively tested), and `worlds/earth/world.json` no longer declares
`radius_m`/`mass_kg`; the ground world declares WHERE it sits (`lat: 45, lon: -100` in
`worlds/ground/world.json`) and inherits g, air pressure and its material column from the shared
body at that site - `LayeredBody::surface_strata` derives the strata from the body's own layers
(order real, adjacent same-material shells collapsed, band thickness = log2 of the real thickness
as a declared vertical LOD, flagged; grass skin on land only, so an ocean site's seabed is the
body's own basalt crust). The hand-written default column in `GroundSurface::default_strata` and
the duplicate one inside `world::generate` are both deleted; `generate` now resolves the same
derivation every ground world gets.

**Why.** The demo needs the ball resting on the same body the Moon hits - one body owning both its
orbital presence and its local surface patch is the prerequisite for the materialization trigger
and the descent hand-off (docs/59 items 2 to 5). Two representations of "Earth" that merely agree
numerically will drift; one definition read three ways cannot (Law II). This also answers docs/59's
open question of which representation owns the shared Earth, provisionally and reversibly: the
data definition owns it, scenes hold no copy.

**Verified.** Red first: `one_earth_tests::the_three_scenes_read_one_earth` (digit-identity of
radius, mass and surface g across the space-band instance, the shipped Terra world and the shipped
ground world) and
`simulation::tests::the_ground_column_and_gravity_derive_from_the_shared_earth_at_the_declared_site`
both failed against the old world files, then passed once the private copies were deleted. The
laws scans keep it true: `a_scene_module_carries_no_copy_of_a_body_parameter` (zero hits for the
four body literals in scene modules, comments and test fixtures stripped) and the planet-block
extension of `no_scene_body_overrides_the_physics_of_the_body_it_names`. Full native suite
367/367 green; wasm32 check clean (same warning count as baseline). Headed-Chromium screenshots
of orbit.html, terra.html and ground.html: Earth renders in all three; the ground patch's
visible change is the derived column - a grass biosphere skin over Earth's own crust, mantle and
core replaces the former sand/gravel/dirt sandbox list the world file carried (the strata
sequence itself is asserted in tests).

## 2026-07-23: the re-coherence rung measures the energy it cannot yet keep

**What.** The batch downward rung (docs/61) had three physics debts: a binned grain's heat was
dropped at the grain-to-voxel crossing, its remaining sub-threshold kinetic energy was zeroed
rather than dissipated to heat, and re-cohered ejecta consolidates instantly to intact strength
and reference density. Status after this change, plainly: **debts 1 and 2 are MEASURED and
ledgered, not closed** (the receiving sink they need, thermal state on the voxel side, does not
exist anywhere in `World`, and building a fake one was refused); **debt 3 is DESIGNED only**
(docs/46 row 17c, no code). The rung's audit `Recohered` now carries `binned_kinetic_j` and
`binned_heat_j`, booked per column as energy carried in minus energy the remainder carries back
out, with heat counted only where `Material::specific_heat` is sourced so an unknown c stays
unknown. `MatterSim::recohere_settled` returns the full audit, `Simulation` accumulates it
behind `recohered_kinetic_j()` / `recohered_heat_j()`, and `run-definition` prints a `recohered`
line whenever the rung ran. All three debts are one ledger row (docs/46 row 17) naming the
deferred computations: a voxel-side thermal field that `deposit_grain` deposits into, and a
consolidation state (porosity and strength fraction) relaxing toward intact over a physical
timescale, each with the test that would close it.

**Why.** Settling is dissipation, and dissipation becomes heat, not nothing; energy that
silently vanishes at a representation crossing is a conservation violation the accounting cannot
see. Law V allows the deferral but not the silence: an IOU must name the real computation it
defers, and a loss that is measured is a loss that can be paid back and tested against. The
smaller honest step was chosen over inventing a thermal sink the store cannot hold.

**Verified.** Red first: `the_crossing_measures_the_binned_kinetic_energy_and_carried_heat` was
written against the empty audit and failed (audit read 0 J), then passed once the booking
landed. The test checks both parts against independently computed expectations (two
whole-quantum gravel grains at 2 m/s and 50 K above ambient bin entirely; a 1.6-quantum grain
loses exactly its binned quantum's share while the 0.6-quantum remainder keeps its own velocity
and temperature) and holds the ledger identity, energy in = energy still on particles + energy
in the audit, within f32 accumulation. Full native suite 363/363 green (362 at baseline, one
new); wasm32 check clean; `run-definition definitions/ejecta-ground.json` unchanged in its
matter accounting (the per-grain path empties that field before the batch rung fires, so the
`recohered` line prints only when the rung actually ran).

## 2026-07-23: the upward rung exists: split, relax, release, conserved (and unwired by design)

**What.** `crate::refine`, docs/59 order-of-work item 3: the coarse celestial SPH field can now
initialize a fine local patch, conserving mass, momentum, angular momentum, kinetic and internal
energy across the bridge. One-shot icosahedral splitting (12 vertex children plus the mandatory
retained center child; velocity and specific internal energy inherited; the center child absorbs
the f64 mass remainder so the 13 masses sum exactly to the parent's), then relax-then-release:
child positions shift, damped, against the density the engine's own symmetrized-h sum reads in
the ORIGINAL coarse field, clock frozen, coarse exterior held as a fixed guard band, and the
patch releases only when every child's relative density error is inside the stated 5e-3 bound
(an iteration cap exists solely as a divergence guard; hitting it is a stated refusal, never a
silent release). Interface discipline per zoom-in practice, as refusals with reasons on screen:
one rung per interface (a split whose children would touch matter more than one rung coarser is
refused until the shell is refined first), and a coarse particle inside the fine region is
contamination that invalidates the refinement; `contamination_check` is the standing per-step
form the future wiring runs. The caller-facing ledger audits all five quantities before, after
split and after relax, with the relax's angular-momentum drift bounded by its own accumulated
`sum m |dx| |v|`. The Holsapple-Housen pi-scaling gate (gravity regime; v2.2.1 hard-rock
K1 0.012 mu 0.55 and regolith K1 0.14 mu 0.4 rows, vintage named in the constants) ships
alongside, ready for the future end-to-end crater test.

The two stencil constants were RE-DERIVED for the engine's one cubic-spline kernel
(`atmosphere::sph_w`, full support inside r < h) instead of copying the literature values, per
docs/59's own instruction: least squares of the integrated squared density error between parent
kernel and 13-child stencil, 141^3 grid quadrature cross-checked at 201^3. The unconstrained
problem is degenerate (zero separation reproduces the parent exactly and refines nothing); the
interior stationary point is separation 0.3051 h with child smoothing 0.7915 h, residual 0.70%
L2 (peak 0.38% of the parent's central density). The literature pair (0.4 h, 0.9 h in the
2h-support convention, i.e. 0.2 h here) measures 4.9% L2 on this kernel: seven times worse,
which is why the re-derivation was not optional.

**Why.** docs/59: the zoom from the celestial energy event to local ground zero must hand the
state DOWN, not invent it (Law IV: the camera changes representation, never existence; Law V: no
analytic effect standing in for the field). This module deliberately lands with ZERO production
consumers: the camera-driven materialization trigger's home depends on collision routing
decisions that are still open upstream (docs/58 item 7, docs/59 open questions), so wiring now
would race a moving seam. Per the docs/46 rule that a verified law with no consumers stays an
open ledger row, row 18 carries the flagged IOU and names the M4 zoom materialization milestone
as the wiring owner.

**Verified.** Seven native tests, written red first against stubs, all green: exact conservation
of all five audited quantities on the split (mass, momentum, kinetic, internal to 1e-6 relative;
angular momentum to 1e-5, all f32 rounding scale, with the stencil reconstructed child by child);
the relax releases inside the bound on a uniform basalt field (raw blip 7.5e-2, released 5.0e-3
in 378 iterations, max child shift 0.234 m at h = 2 m, relax angular-momentum drift 3.8e2 against
its stated bound 7.9e4 on |L| 6.9e6) and across a basalt/iron interface (9.5e-2 released to
5.0e-3 in 1212 iterations, material identity preserved through the rung); contamination refused
with the offender named and the world untouched; a second rung against unbuffered coarse refused
while a buffered interior second rung is admitted; the pi gate reproduces a hand-computed Meteor
Crater example (rim radius 425 m predicted, observed 593 m, ratio 1.39, inside the factor-2 gate)
and degrades explicitly to the order-of-magnitude bound when the predicted crater rivals the
body. Full native suite 369 green, 22 ignored; wasm32 check clean.

## 2026-07-23: the settled impact site re-coheres into meshed ground

**What.** The de-resolution ladder gains its batch downward rung and a production trigger
(docs/61). New `crate::recohere`: a SETTLED region of a particle field bins back into the voxel
`World`, and the existing surface-nets mesher renders the result as walkable ground. The settle
criterion is physical, not a frame count: quiescent speed `sqrt(2gΔ)` — below it a grain's
kinetic energy cannot buy a one-cell rise, so its motion is sub-resolution at the binning scale —
held continuously for one cell dynamical time `sqrt(2Δ/g)`, integrated in seconds by
`recohere::SettleGauge` (the docs/57 #4 lesson applied forward: the step size must not decide
when matter stops being matter). Conservation is the contract: grain mass accumulates per column
and material in f64, whole voxel quanta `ρ·Δ³` deposit through the ONE grain→voxel law
(`deposit_resting_grain`'s body, extracted as the shared free function `matter::deposit_grain`),
and the sub-quantum remainder stays particles — matter is never deleted to lower a count, and
gravel comes back as gravel. A still-moving region is refused before any write. Production
consumer: `Simulation::step` → `recohere_when_settled` — once no meteors are in flight and the
whole remaining field has been quiet for one dynamical time, the aftermath folds back into the
world and the dirty flag drives the remesh. The SPH remnant (the observed bare-particle-ball gap,
in a path under active upstream rework) and the shattered cohesive body are docs/61's flagged
wiring IOUs.

**Why.** After an impact settles, the remnant stayed a bare particle field forever: every
downward mechanism existed and was verified (docs/46 row 6), but nothing ever decided "this
region's excitement has passed" for a field at once. docs/44 §6 already named the honest trigger
— demote on quiescence, a kinetic-energy bound, never "when motion stops" and never disinterest —
so this increment is that trigger plus the conserving batch bin, not new physics.

**Verified.** Red-first natively: a settled synthetic gravel mound (including a deliberately
sub-quantum grain) folds with mass conserved to f32 accumulation error, material preserved and
the remainder surviving as a particle; a still-moving region is refused with the world untouched;
the criterion settles identically at 0.1 s and 0.001 s steps and a mid-window jolt resets the
sustained clock; the `MatterSim` adapter pins that 4 × 0.4-quantum grains yield exactly one voxel
plus a 0.6-quantum particle (the per-grain one-grain-one-voxel law would have conjured 2.4 quanta
of rock); end to end, a thrown meteor's settled aftermath leaves zero bare particles. Full suite
353/353 green; `cargo check --target wasm32-unknown-unknown -p engine` clean; ground scene
rig-watched on a Mac (meteor dropped, aftermath settled, ejecta and crater render as meshed
ground, no frozen grain field).

## 2026-07-23: pan input survives a real hand

**What.** Three input fixes, one theme: every pan gesture reaches the one pan path each scene
already owns. (1) `camera-input.ts` no longer decides pan-vs-walk only at the pointerdown
instant: a left-drag anchored on the canvas upgrades to a pan the moment shift is seen, and in a
scene that supplies a pan handler shift+left-button always means pan, never reverse walk
(reverse stays on shift+ctrl, the keyboard side of the grammar). (2) The full-viewport `#status`
overlay on every scene page is now pointer-transparent; it used to swallow all canvas input
whenever any message was showing (2.5 s after every meteor drop, for one). (3) Shift+scroll and
the horizontal wheel axis now pan in Ground, Terra and the space band, feeding the SAME handler
as the drag with the sign of a grab (the world follows the fingers); bare vertical scroll keeps
its walk/zoom meaning. No engine change: `pan_view` / `pan_tangent` were already there.

**Why.** A rig could pan; a human could not. The rig pressed shift, then the button, atomically.
A real hand lands the two within milliseconds in either order, and when the button won the race
the gesture fell into the shift+left = reverse-walk meaning: the camera flew backward and the
drag did nothing, which reads as "pan is dead". The same two physical inputs must not mean two
things decided by a millisecond race. And a MacBook trackpad has no middle button, so scroll
needed a pan chord of its own.

**Verified.** Headed on the Mac (mac_shot pattern): shift-then-button drag pans (as before);
button-then-shift drag NOW pans where it previously walked the camera backward off the patch;
middle-drag still pans; plain left-hold still walks forward; right-drag still looks. Shift+wheel
on Ground translates the eye in the view plane at constant 2 m eye height; on Terra it moves
lat 20.00 to -1.72 at constant alt 8000 km through `pan_tangent` (translation, not zoom); bare
wheel still dollies Ground and takes Terra from alt 8000 km to 4497 km at constant lat/lon.
Pointerdown targets confirmed: with a status message showing, events landed on `#status` before
the fix and on the canvas after.

## 2026-07-23: the orbit camera pans, in the focused body's frame

**What.** The space band's camera can now translate its look target off the focused body.
`render::Camera` carries a `pan` offset plus `pan_by_pixels` (the screen-plane translation, with a
DERIVED scale: one frustum height at the focal plane per viewport height of drag, so the world
tracks the pointer one-for-one at every zoom); `OrbitDemo::pan_view` exposes it to the page, and
the focus setters (`focus_earth`, `focus_moon`, `cycle_focus`) snap the offset back to zero. The
offset lives in the frame that rides the focused body: the orbit renderer re-centres the world on
the focus each frame, so a pan composed against Earth follows Earth around the Sun. The shared
gesture module (`camera-input.ts`) gained an OPTIONAL `onPan` handler, bound to shift + left-drag
and middle-drag; scenes that supply none (ground, terra) keep the previous grammar untouched.

**Why.** The space scenes offered rotate, zoom and body focus, but the target was always a body's
centre, so there was no way to frame the debris disk between Earth and a forming moonlet, or an
impact site off-centre. Law IV bound: this is representation only, a camera target, and it moves
no matter.

**Verified.** Two native tests pin the maths (`a_full_viewport_drag_pans_exactly_one_frustum_height`,
`pan_moves_in_the_screen_plane_and_reverses_cleanly`); full suite 364/364 green; wasm32 check
clean. Watched headed on the Mac (mac_shot pattern, stars blocked so the bodies are unambiguous,
positions measured from decoded PNGs): a shift-drag put Earth off-centre at (730, 244) with the
Moon in frame; over the next 4 s at time ×14,750 Earth held that screen position within one pixel
while the Moon advanced ~66 px along its orbit and the Sun showed no parallax (it is 1 AU behind
the target plane; an inertial-space target would have let Earth race off-screen at ~700 px/s).
The Earth focus button snapped the framing back to centre.

## 2026-07-23: the ground HUD says whether the ball survived

**What.** The ground scene's ball line leads with a one-word verdict: INTACT (green), DENTED
(amber) or SHATTERED (red), followed by the parcel/bond counts it always showed.
`CohesiveBody::verdict()` (simulation.rs) names the bond state the physics already runs on:
"intact" while every forged bond holds, "dented" while a minority has fractured, "shattered" once
fewer than half survive, the same half-way boundary the fracture tests assert. `Ground::body_verdict()`
exports the word to the page, and `web/rig/ground_ball_shatter.mjs` now asserts the leading word
agrees with the bond collapse it measures.

**Why.** First-hand user test: after a direct hit, "ball 33 parcels · 0 bonds" read as "still
intact" to fresh eyes, because parcels are conserved matter and never drop, and the parcel count
led the line. The destruction meter was the bond count, second and unlabelled as such. The sim
knew the answer all along; the HUD just never said it. No new physics: the verdict is a NAME for
an existing public number, so a viewer is not asked to interpret it.

**Verified.** Full native suite green (362 passed) with new assertions: the sufficient-meteor test
requires `verdict() == "shattered"` after the hit, the insufficient-meteor test requires "intact"
after settling and never "shattered" after the boulder. wasm32 check clean. Watched headed on the
Mac (mac_shot pattern): before the hit the HUD reads "ball INTACT · 33 parcels · 212 bonds"; after
the 17 km/s meteor it reads "ball SHATTERED · 33 parcels · 0 bonds" over the scattered parcels,
and both words are legible at a glance.

## 2026-07-23: one deposition door, and the meteor destroys the ball on its own

**What.** The docs/23 north-star sentence runs. Impact deposition in the ground world is ONE
operator, `Simulation::deposit_event` (docs/60): an event's energy and momentum reach terrain
voxels, cohesive-body parcels and debris grains in one walk, split by geometry and coupling alone,
w = V·exp(−d/λ)/d² with λ the crater radius the event's own energy opens in the matter at the site
(E/σ, the same accounting every impact already uses), each share delivered through the operator
that owns its container (`matter::impact`, `Aggregate::deposit_impact`, `deposit_impulse` +
`deposit_shock_heat`). Detection only picks the site: body contacts stay with the swept collision
owner, and a ground landing is now bisected to where the trajectory crosses the shared ground
height instead of the post-step sample (which at 500 m/s was metres underground and coupled the
event to the wrong matter). Inside an aggregate, each parcel's fate is `damage::classify` on the
energy density deposited in it against its material's catalogued thresholds; past Intact it holds
no tensile bond. The ground scene's aim ray now returns the first MATTER it meets, terrain or
parcel, so the crosshair rides the ball (gold) and a meteor aimed at it hits it; the page's HUD
panel is un-hidden (it was being filled and never shown); the drop is 1,200 kg of iron at 17 km/s,
an asteroid's real arrival speed.

**Why.** A meteor that met the ball fed ONLY the ball; one that met the ground fed ONLY voxels;
debris got nothing. Three answers to "the impact's energy arrives" is the docs/46 pattern and
exactly the per-object special-casing docs/16 forbids, and it blocked the docs/23 demo: the ball
could never die of the impact reaching it, only of a scripted branch we refuse to write. The split
had to be physical, so it is geometry (where the matter is) and coupling (spreading + absorption
over the crater scale); the missing shock shadowing/impedance computation is a flagged IOU in
docs/60, named in domain terms.

**Verified.** Native, red-first: `a_sufficient_meteor_shatters_the_ball_and_its_hottest_parcels_glow`
(bonds collapse under half, rms spread doubles, peak parcel temperature emits through
`emission::incandescence`, and the same event craters the ground beneath) and
`an_insufficient_meteor_displaces_the_ball_and_it_survives` (momentum arrives, nine tenths of the
bonds hold, nothing glows); `one_impact_event_reaches_the_terrain_and_the_ball_through_one_door`
and `an_impact_event_heats_debris_grains_already_in_flight` pin the walk itself. Full suite
346/346 green; `cargo check --target wasm32-unknown-unknown` clean. Rig-watched on the Mac
(`web/rig/ground_ball_shatter.mjs`, headed Chromium on Metal): crosshair gold on the ball, drop,
HUD bond count 212 to 0, shots show the struck parcels glowing gold-orange and scattering into the
new crater. fmt untouched (hand-edited).

## 2026-07-22: the ball is cohesive matter in the ground scene

**What.** docs/23 step 1. A ground world's definition gains a `bodies` list (material, radius,
position, nothing else); `Simulation` builds each as `Aggregate::cohesive`: a lattice of real
particles at the material's density, bonds at the material's own elastic modulus (k = E*L, capped
for explicit stability, flagged), damping from `zeta_for_restitution` of the material's restitution,
under the named planet's emergent surface gravity. Each step the body substeps to its bond
stiffness and every particle resolves against the terrain through
`granular::terrain_contact_resolve`, the same constraint the grains and the camera shell use. The
renderer draws its particles through the existing instanced path (own albedo, incandescence from
its temperature); the HUD and `run-definition` report parcels, bonds, and com height over the
ground beneath. A meteor in flight meets the body through the one door: `fly_meteors` hands the
swept segment to `interaction::detect_swept`, and on a matter-resolving contact the door's
reduced-mass energy and the striker's momentum go into the parcels via `Aggregate::deposit_impact`
(deposited at the point on the body's own outermost matter, since the door's site is the striker's
centre at contact). No ball-specific collision or destruction branch exists; what the energy does
next is `damage`'s call in the following step of docs/23.

Found and fixed on the way: the camera-shell sweep re-lerped each sample against its own mutated
endpoint, contracting every no-contact move toward last frame's eye by n!/n^n, so any move longer
than the shell froze the camera. The ground scene's wheel dolly and hold-to-walk did nothing while
mouse-look kept working; it surfaced when walking the camera up to the ball for the visual check.
The sweep now samples the fixed segment and carries the accumulated correction
(`granular::sweep_shell_resolve`).

**Why.** The rigid `body::Sphere` probe was the last bespoke object, and the terrain deletion took
even that; the scene had no ball at all. Making the ball declared DATA plus shared laws (cohesion
from the material, contact from the one terrain constraint, impact from the one door) is what lets
the next step assert emergent destruction with no special case to delete.

**Verified.** Native TDD, red first: `a_declared_cohesive_ball_falls_rests_on_the_terrain_and_stays`
(falls under gravity, lowest parcel comes to rest on the surface within tolerance, stays, no bond
lost to its own landing), `a_meteors_energy_reaches_the_ball_through_the_shared_door` (parcels heat
and the com recoils after `detect_swept` reports the contact), `a_body_of_unknown_material_is_refused`,
plus sweep regressions `an_unobstructed_sweep_reaches_its_destination` and
`a_sweep_into_the_ground_is_pushed_back_out`. Suite 338/338 green; wasm32 check clean. Live scene
(macOS headed Chromium, /ground.html): HUD reads ball 33 parcels, 212 bonds, com 36.0 m over ground
33.5 m, exactly the 2.5 m lattice rest height, stable across 30 s and camera moves; screenshots
reviewed showing the iron ball seated on the dune crest at the initial crosshair point.

## 2026-07-22: the GPU gravity dispatch grows its second knee, and the LBVH tree goes live

**What.** The GPU Barnes-Hut tree banked by docs/36/37 is enabled in the live gravity dispatch.
`GpuGravity` builds the tree pipelines from the same verified `bh_gravity.wgsl`, and `GravityField`
routes within the GPU by a SECOND measured knee: below `TREE_KNEE` the exact direct sum (the ideal GPU
workload, and exact), at or above it the theta=0.5 LBVH tree, whose O(N log N) eventually beats the
quadratic sum even counting its full per-call build. The dispatch order is the verifier's, with two
deliberate deviations, both recorded at the site: (1) bbox+Morton+sort run on the CPU, bit-identically
to `cs_bbox`/`cs_morton` (the verifier pinned that equality), because the GPU radix sort was never
built, so the codes must visit the CPU anyway and a mid-pipeline blocking read-back would be illegal in
the browser; (2) the single-pass `cs_com` climb is replaced by new level-synchronous ping-pong sweep
kernels (`cs_com_sweep` xR, `cs_com_resolve`), because enabling the climb on Metal produced
NONDETERMINISTIC internal COMs: the climb needs release/acquire ordering around its `ready` atomic, and
WGSL atomics are relaxed with no device-scope fence, so its coherence on the Vulkan/NVIDIA verifier box
was hardware grace, not a guarantee. The sweep's only cross-invocation ordering is the pass boundary,
the one ordering WGSL does guarantee; R is the root-height bound (32 plus duplicate-run levels), and
each sweep costs microseconds. Theta stays 0.5 and K stays 1 particle per leaf, both the values the
measurements justify; `Aggregate` needed no wiring change, since the routing lives inside the field.
`GpuHost` now requests the WebGPU baseline limits (8 storage buffers per stage) instead of the
downlevel set (4): the tree binds 7, and the browser scenes already run with the adapter's full limits,
so the stricter native host was rejecting pipelines the shipping page accepts.

**Why.** The direct-sum dispatch bought the moon-drop its frame back, but a quadratic sum has an
expiry date, and docs/37 predicted Apple silicon would pull the tree's crossover far below the 2070's
128k. Measured, it did: into the range a large debris cloud actually reaches. Above the knee the tree
is the most physical thing the budget buys (same bounded multipole the CPU tree already accepts, at a
fraction of the wall time); below it the exact sum keeps both fidelity and speed, so each range keeps
its honest winner.

**Verified.** On this box (Apple M4 Max, Metal): new `gpu_tree_speedup` (both columns full per-call
cost, K in {1,8,32} swept, three runs) reads the knee off the table: dead heat at N=12000
(0.98x/1.02x/1.19x), tree wins every 24000 measurement (direct 5.5-6.6 ms vs tree 4.8-5.3 ms), then
~2x at 48k, ~5x at 96k (72 ms vs 15 ms), 9-12x at 192k (413 ms vs 35-46 ms, against 2.6 s for the
single-thread CPU tree); K=1 fastest at every N, matching the 2070 finding. `TREE_KNEE = 24000` sits at
the first DECIDED N, with the dead heat kept by the exact sum because fidelity breaks ties. A parallel
session used the GPU intermittently; runs were repeated and the crossover location held in every run.
Correctness on Metal, in-crate: `the_gpu_tree_matches_the_cpu_tree_within_the_theta_bound` (RMS rel
5.8e-3 vs the CPU octree and 5.4e-3 vs the exact f64 sum at N=6000, inside the 1e-2 verifier bound,
plus bitwise-repeatability, which the racy climb measurably failed);
`the_gpu_tree_opened_fully_recovers_the_direct_sum` (theta 1e-4: RMS 2.1e-6, every particle reached
exactly once); `at_the_tree_knee_the_field_dispatches_the_tree` (at N=24000 the dispatched field
carries the tree's nonzero multipole signature against the exact sum AND matches the CPU tree, RMS
3.9e-3, so the routing is pinned by physics, not inspection). Before the sweep fix the tree-vs-exact
error GREW with N (6.4e-2 at 24k, 2.2e-1 on a uniform box) and differed run to run; after it, 3.4e-3
and bit-stable. Full native suite 338/338 green; wasm32-unknown-unknown check clean;
`tools/gpu-bh-verify` still compiles untouched in behaviour (its Vulkan box cannot be reached from this
Mac, noted in docs/37). fmt untouched (hand-edited).

## 2026-07-22: orbital debris self-gravity dispatches to the GPU above a measured knee

**What.** The verified GPU direct-sum gravity kernel is now the live self-gravity path for large
debris clouds. `gpu_gravity` gains `GravityField`: the `cs_gravity_direct` pipeline bound to the
device and queue it runs on (cloned handles of the scene's SHARED device, the `gpu_sph` pattern,
never a second adapter). `Aggregate` carries an optional `GravityField`, and `accelerations_masked`
shunts the self-gravity of any pass whose gravity-ACTIVE count is at or above
`gpu_gravity::DIRECT_SUM_KNEE` to the exact GPU sum; below the knee, with no field attached, or
while a browser dispatch is in flight, the θ=0.5 CPU tree stands unchanged. The knee gates on the
active count because under a block-timestep mask the CPU tree only evaluates the active subset:
gating on total N paid a full GPU round trip to replace microseconds of traversal on the
few-particle sub-ticks (measured below). `OrbitDemo` attaches the field when a swept impact
materialises its debris cloud; an absorbed second impact joins the first cloud's field. Natively the
dispatch is synchronous and exact at the pass's own positions. In the browser, where WebGPU forbids
blocking, it is the engine's two-phase read-back: a pass harvests the previously submitted field
(one submission old, the same class of deferral step_block already accepts when a coasting particle
keeps its last kick's acceleration) and the CPU tree covers passes with nothing landed, so no pass
blocks and none goes without gravity.

**Why.** The moon-drop bottleneck measurement found 64% of the debris accel pass in a single-thread
CPU tree walk while the exact parallel sum it approximates sat verified on the GPU, wired into
nothing. Self-gravity is a per-particle N-body force; the engine's stated architecture is to shunt
each job to the processor that handles it best by a MEASURED knee. The direct sum has no multipole
error, so above the knee this is higher fidelity and higher speed at once.

**Verified.** On this box (Apple M4 Max, Metal): `gpu_gravity_matches_the_cpu_direct_sum` passes
(worst per-particle relative error under the 1e-3 bound); the new
`the_aggregate_dispatch_matches_the_cpu_tree_within_the_theta_bound` pins the dispatched field to
the CPU tree within RMS relative 1e-2, the same bound `tools/gpu-bh-verify` enforces between tree
and direct sum (that harness itself requests a Vulkan adapter and cannot run on this Mac; the
in-crate tests carry the bound here); the new
`below_the_knee_the_cpu_path_stands_even_with_a_field_attached` pins the gate by bitwise identity.
`gpu_gravity_speedup` (now sweeping N=200..6000 against the tree's true per-pass build+eval cost):
GPU round trip ~1.3 ms and nearly flat, CPU crosses it between N=400 (0.5x) and N=750 (1.9x), then
GPU 1.5x at N=2000, 1.7x at N=3000, 3.6x at N=6000; the knee interpolates to ~550 and is set at
600, on the CPU-favoured side of both measured boxes. End to end, `debris_step_scaling` with the
dispatch attached: accel pass at N=3000 15.2 ms to 7.0 ms (2.2x), full step_block frame 117 ms to
78 ms (1.5x); at N=1500, 31.5 ms to 24.4 ms. Full native suite 335/335 green (the two new GPU tests
included); wasm32-unknown-unknown check clean. fmt untouched (hand-edited).

## 2026-07-23: the CPU Aggregate debris path is deleted; one collision resolution remains

**What.** The orbital scene's CPU `Aggregate` impact-debris path is gone (docs/58 item 7; docs/46
ledger rows 1 and 3 closed). Deleted from `OrbitDemo`: `moon_debris: Option<Aggregate>` and every
reader: the swept-collision materialization block (`impact::build_impact_debris_scaled` call,
cap-mass bookkeeping, absorb/GPU-gravity wiring), the debris stepping block (step_block, momentum
mirror, J2/tidal kicks, drain_settled/crater heal), the CPU debris substep mode and its tight
12-substep budget, the crater-wall render machinery (`WALL_N`, `hole_radius`, `impact_site_rel`,
`crater_heal_m3`), the per-fragment snapshot plumbing (`FrameSnap` carries only body positions
now), and the retired-in-name CPU birth scenario (`start_birth`, `birth_mode`) whose only debris
route was the deleted block. The consumers converged onto their SPH twins: `disk_stats_json`
delegates to the SPH read-back measurement (`gpu_sph::disk_stats_json`) outside geologic time,
`enter_geologic_time` keeps only the SPH moonlet promotion, `debris_count` counts the SPH
snapshot. A bare point mass that reaches contact (nothing with declared matter can, since the SPH
hand-off takes it at its resolution distance) merges inelastically and momentum-conservingly into
the planet, energy measured and reported, never materialised a second way. In `impact.rs` only
`build_impact_debris` (the moon-into-Earth wrapper) retired with its last caller; the general
builders and the furrow/plough/vapor physics stay, consumed by that module's measurement tests.

**Why.** One question, one answer (docs/46): a dropped moon and Theia are the same event at two
scales, and the live drop already routes through the SPH machine; the Aggregate path was a
second, unreachable answer waiting to drift. docs/58's order of work names this retirement as the
step after birth and the live drop went generic; this lands it.

**Verified.** The pinned physics moved BEFORE the CPU test retired:
`gpu_sph::a_dropped_moon_impact_leaves_most_matter_bound_on_the_sph_path` replaces
`impact::a_dropped_moon_impact_leaves_most_debris_gravitationally_bound`. The GPU half of the SPH
machine cannot run headless in the native suite, so the port asserts at the largest native seam:
the live drop's own staging (`build_far_apart_n`), a CPU relax at the staged dt, the same assembly
(`assemble_from_relaxed_n`) on a drop geometry derived from energy conservation, and the CPU KDK
twin (`HydroBody::step`, the physics `sph_step.wgsl` is verified against by `tools/sph-verify`);
only the dispatch differs, and that limitation is stated in the test. Measured there: bound
fraction 100% (pin: >60%), impactor hottest parcel 1,977 K before to 34,349 K after (emergent
shock heating past the 800 K emission threshold), remnant radius 5,601 km. Suite: 362 passed both
before and after (one CPU test retired, one SPH-side pin added, net zero); wasm32 check clean;
fmt untouched (hand-edited). Live (headed Chromium on the Mac, Apple Metal, `web/rig/mac_drop.mjs`
on orbit.html): Drop Moon crossed its resolution distance, the SPH machine owned the frame
(Relaxing, Approaching, Assembling, Dynamics), 2,451 particles resolved and merged over a 150 s
session with zero console errors at 25 to 28 fps. The two runtime caveats from the proof run,
checked deliberately. First, the remnant radius: it reads 5,873 km live (5,601 km at the native
seam, N 700 vs the browser's 2,400) against Earth's 6,371 km. But `remnant_km` is the radius
enclosing 85% of the system mass, not a surface radius, and the DECLARED Earth's own 85%-mass
radius, computed from its layer densities, is 5,941 km. The live remnant is within 1.2% of what
an intact Earth measures by the same yardstick; the alarming "4,900 km" of the proof run predates
the particalize-at-real-density staging (the old reference-density seeding under-massed Earth to
~64%, the flagged IOU pinned in `a_moon_drop_builds_and_strikes_through_the_same_assembly`).
Second, the remnant stays a particle ball with no re-coherence to a rendered surface within the
session; that is docs/61's flagged IOU 1 (the SPH-remnant wiring of `recohere`), named there and
deliberately not raced here.

## 2026-07-23: the live drop joins the generic collision engine, and one IOU dies

**What.** The live de-orbit hand-off is adapted to the generic N-body primitives (docs/58).
Staging: `start_live_drop_sph` builds its relax input with `build_far_apart_n`, the same call the
declared birth path now makes, keeping the engine's 2400-particle budget at one particle mass
across the system with the 50-particle small-body floor. Every layer's own catalogue EOS reaches
the shader through the shared N-material table kept in `sph_eos`, so the flagged two-EOS collapse
(N-material matter resolved onto basalt-like vs iron-like slots by reference density in
`push_body`) is DEAD on the live path; `far_apart_pair`/`push_body` remain only under the legacy
declared builders and the native tests that pin them. Assembly: the live `Assembling` arm places
the collision with `assemble_from_relaxed_n` on the trajectory the N-body actually integrated,
handing the target's spin over as the full vector `omega = L/I` from the emergent inertia, any
axis, where the old primitive took only a +z scalar rate. The impactor's spin stays a zero
vector, a Law V IOU NARROWED at the site: the assembly accepts per-body vector spin now, and what
is still missing is per-body spin state in the N-body integrator (only the planet's `spin_l`
exists), so the impactor's own rotation still cannot be handed over. The declared birth arm is
unchanged.

**Why.** Robin built the generic primitives (N-material upload, `SphAssembly`,
`assemble_from_relaxed_n`, `build_far_apart_n`) and moved birth onto them; leaving the live drop
on the two-slot, +z-scalar path would have been the same physical question answered two ways
(docs/46). One collision engine, both entrances.

**Verified.** New `a_live_drop_assembles_n_materials_on_its_own_geometry` pins the whole live
chain: generic staging to a shared table of at least three materials, every `mat` still a valid
index after assembly, both bodies at their matter's real mass, the impactor exactly on its live
(offset, relative velocity), and an off-axis spin component reaching the target's velocities.
The crossing and live-geometry contracts stay green
(`a_body_crossing_its_resolution_distance_is_reported_with_its_live_geometry`,
`assemble_at_honours_a_given_live_geometry`, `a_particalized_pair_stages_far_apart_at_real_mass`).
Full native suite 349/349 green; `cargo check --target wasm32-unknown-unknown -p engine` clean.
fmt untouched (hand-edited).

## 2026-07-23: birth builds through the generic engine

**What.** The declared birth path consumes the generic collision engine (docs/58 item 7).
`start_gpu_impact` particalizes the target and impactor from their declared matter via
`build_far_apart_n` (equal particle mass across the bodies, with the same 50-particle
small-body floor) instead of building the Earth/Theia
iron-basalt pair through `build_far_apart_from`, and keeps the shared N-material EOS table in
the new `sph_eos` field so the `Assembling` and dynamics uploads carry the same table the
particles' `mat` indices point into. The two-body assembly's returned `[basalt, iron]` pair is
ignored at the assemble site on both paths; the live relax staging now also parks its table (its
unchanged two-slot pair, for now) in `sph_eos`, so the live hand-off keeps its exact behaviour
while the declared birth path moves onto the generic build.

**Why.** Robin: this is the ONE collision engine consuming its first scene. The bodies reach
the GPU as their own matter (real mass, per-material catalogue EOS), not as a named
definition's two-slot approximation.

**Verified.** Upstream rig-verified before the mirror: birth lofts a proto-lunar disk and
accretes a ~1.08 lunar-mass Moon (disk 1.73 lunar masses, 43 percent Earth) with no dispersal
under the real-mass init. Here: full native suite 348/348 green,
`cargo check --target wasm32-unknown-unknown -p engine` clean. fmt untouched (hand-edited).

## 2026-07-23: the GPU SPH goes N-material and N-body

**What.** Three additions to `gpu_sph` (docs/58 items 4/5/7). First, the GPU EOS path is
generalized from the fixed `[basalt, iron]`
pair to an N-material table: `eos_buf` is sized for `MAX_MATERIALS` (16), `GpuSph::upload` takes
`&[SphEos]`, and `SphEos::from_tillotson` mirrors any engine Tillotson EOS to the GPU (the shader
already indexes `eos[mat]` as a runtime array, so this is Rust-only). `SphAssembly` builds the
particle set plus the shared EOS table for a collision of any number of bodies: each body is
particalized and appended with its own source index as `prov`, and materials dedup across all
bodies into one table of at most 16 entries. Second, `assemble_from_relaxed_n(particles,
placements)` places each source body (prov k) at its own `placements[k] = {offset, vel, spin}`,
where spin is a vector (any axis) applied as `v = vel + omega x (r - com)`; the two-body
`assemble_from_relaxed_at` now delegates to it byte-identically (the +z scalar becomes
`omega = (0, 0, spin)`), so the existing geometry tests pass unchanged. Third,
`build_far_apart_n(bodies, separation)` particalizes each `(matter, resolution)` and places the
bodies far apart on a line for the GPU relax, returning particles plus the shared deduped EOS
table plus softening and the relaxation Courant dt: the generic relax input for any number of
bodies, the replacement `build_far_apart_from` and `build_impact_bodies_from` converge onto. The
only merge conflict was the tail of the test module, where main had appended the particalized
far-apart staging test; all tests from both sides are kept.

**Why.** Robin: only two is not robust, and spin is a vector, not a scalar about +z. A
three-moon impact and a two-body impact must be the same path, and a particalized body's own
materials must reach the shader instead of collapsing onto two assumed slots. These are the
primitives the live hand-off needs to shed its flagged IOUs (the two-EOS collapse and the
scalar spin).

**Verified.** New `sph_assembly_builds_an_n_material_field_across_bodies` (an Earth+Moon field
dedups to at least three materials, every `mat` a valid index, distinct provenance, iron core
indexing iron, mass conserved) and `assemble_n_places_every_body_and_spins_about_any_axis`
(three bodies each land at their own offset and velocity; an X-axis spin gives the target a vz
a +z-only path could never produce), and `build_far_apart_n_particalizes_and_separates_the_bodies`
(Earth and Moon build to a shared N-material table, placed far apart). Full native suite 348/348
green;
`cargo check --target wasm32-unknown-unknown -p engine` clean. fmt untouched (hand-edited).

## 2026-07-23: the live drop particalizes each body's own matter

**What.** The definition-id stopgap at the live SPH hand-off is dissolved into `particalize`
(docs/58 item 4). `start_live_drop_sph` no longer sets `impact_def` to `earth`/`moon` id strings:
it reads the two colliding bodies' own layered matter (`BodyMeta.matter`, the planet resolved by
declared role), builds each with `HydroBody::particalize` (per-layer catalogue EOS, specific heat
and declared geotherm; mass from the declared in-situ densities), and stages the pair with the new
`gpu_sph::far_apart_pair`, the composition-agnostic placement the declared birth path's
`build_far_apart_from` now also delegates to. Resolution stays the engine's compute budget: the
same 2400-particle target as the birth path, spent as ONE particle mass across the system, with
the same 50-particle small-body floor. The `Approaching` phase's resolve distance for a live drop
now reads the actual bodies' mass and radius, the same inputs the crossing detection used, so a
live drop still assembles immediately; the declared birth impact keeps reading its impact
definitions. Detection eligibility now requires a body (and the planet) to carry matter: a bare
point mass cannot be particalized, so it stays a point mass on the CPU contact path instead of
being rebuilt from a named definition. That retires the SPH hand-off in the un-migrated worldless
default scene (whose `body_meta` is empty), which is the degraded world-fetch-failure path only;
every shipped deorbit world declares profiles that carry matter. The GPU stepper still resolves
the N-material matter onto its two EOS slots by reference density in `push_body`, a flagged
resolution limit recorded at the hand-off site.

**Why.** Robin's particalize (mirrored in the previous merge) made the name-free build possible:
per-body matter now carries everything the SPH needs, so the live hand-off no longer needs the id
strings that `ImpactDef` resolves definitions by, and the recorded stopgap could go. One collision
path, driven by what the bodies ARE, not what they are called.

**Verified.** New `a_particalized_pair_stages_far_apart_at_real_mass` pins the staging: both
bodies at their matter's real mass (the under-massed EOS-reference build stays dead), the
requested separation, at rest, and the target's iron core and rocky mantle both reaching the GPU
material slots. `a_body_crossing_its_resolution_distance_is_reported_with_its_live_geometry` and
`assemble_at_honours_a_given_live_geometry` stay green. Full native suite 337/337 green;
`cargo check --target wasm32-unknown-unknown -p engine` clean (one warning fewer than before).
fmt untouched (hand-edited).

## 2026-07-22: the live moon-drop wiring reads the generic body

**What.** The live-drop path reconciled with the docs/58 realignment. `live_resolution_crossing`
gains a `planet` parameter; its `step_substep` caller passes `planet_idx()`, the index the scene's
declared role resolves to, so the check no longer assumes the `[Sun, planet, moons...]` layout. The
scan covers every body except the planet itself (the star is checked and correctly finds nothing,
matching how the swept detector treats it). The `Approaching` separation read and the `Assembling`
offset/velocity/spin reads use the same role-resolved planet. The `Assembling` arm converts the
target's spin angular momentum with `spin_inertia()`, the moment of inertia emergent from the body's
own layered matter, in place of the uniform-sphere `2/5 M R^2` with a hardcoded Earth radius; that
constant now survives only in the CPU debris materialization, which retires with the `Aggregate`.
`start_live_drop_sph` still names `earth`/`moon` by definition id, with the reason recorded at the
site: per-body matter (`BodyMeta.matter`) carries a body's composition, not the id that
`ImpactDef`/`assets/bodies/<id>.json` resolve definitions by.

**Why.** The wiring shipped assuming three things the generic-body realignment removes: the planet at
index 1, the solid-sphere inertia, and named lookups. Keeping the old reads would leave two answers
to "which body is the planet" and "what is its inertia" in the same code path, which is the exact
fragmentation docs/58 exists to close. The spin handed to the SPH now uses the same inertia the
rotation and the HUD read, so a declared day length survives the handoff.

**Verified.** `a_body_crossing_its_resolution_distance_is_reported_with_its_live_geometry` extended
with the docs/58 permutation check: a reordered body list (planet at index 3) reports the same
crossing with bit-exact identical body-centric geometry. Full native suite 333/333 green;
wasm32-unknown-unknown check clean. fmt untouched (hand-edited).

## 2026-07-22: the moon-drop routes into the SPH machine at resolution distance

**What.** The live de-orbit now goes through the `SphPhase` machine instead of the CPU `Aggregate`
path. A new pure helper `live_resolution_crossing(bodies, planet_radius, eligible, tidal_fraction)`
(lib.rs, outside the wasm-only `mod app`, so it is natively tested) reports the first orbiting body
inside `accretion::resolution_distance` of the planet plus its body-centric (offset, relative
velocity) in f64 SI. `step_substep` runs it right after integration; on a crossing,
`start_live_drop_sph` names the real bodies (`earth` + `moon`; every system-world moon is an
instance of Luna), starts the same GPU relax as `start_gpu_impact` without touching the trajectory,
and records `sph_live_drop = Some(i)`. The `Assembling` arm then calls
`gpu_sph::assemble_from_relaxed_at` with the live (offset, rel_vel) read from `self.bodies` at
assembly time and Earth's spin as `spin_l.z / (0.4 M R^2)`; the declared birth path keeps
`assemble_from_relaxed_with` unchanged. The CPU swept-detect, materialization and parking passes
skip a handed-off body: its collision belongs to the particle physics now.

**Why.** One collision-resolution path at every scale. Birth imposes
a canonical approach because it must; a body already in orbit HAS a trajectory, and re-synthesizing
it would overwrite measured state. The check runs post-integration because at 118,000x one substep
(~123 s) can carry a dropped moon from outside the threshold (Earth-Luna resolve at ~8,600 km,
contact 8,108 km) to below contact; detection after the step plus the guards keeps the CPU path
from materializing debris for a body the SPH is about to own. The impactor's own spin is handed
over as 0.0: a flagged Law V IOU, deferring per-body spin angular momentum carried in the N-body
state. The retired CPU `start_birth` keeps its Aggregate route until the CPU debris path is retired.

**Verified.** New native test `a_body_crossing_its_resolution_distance_is_reported_with_its_live_geometry`
(written failing first): fires on the body inside the threshold, not the one outside, with bit-exact
body-centric geometry, and skips ineligible bodies. Full suite 331/331 green, including
`a_dropped_moon_impact_leaves_most_debris_gravitationally_bound` (the CPU physics stays pinned until
its path is retired) and the geometry contract `assemble_at_honours_a_given_live_geometry`. Native and
wasm32-unknown-unknown builds clean, no new warnings. fmt untouched (hand-edited).
## 2026-07-23: doc truth-up after the marathon: the map traces the one SPH path

**What.** Three audited drift fixes, no behaviour change. (1) docs/32 §6 no longer narrates the
retired CPU `Aggregate` debris path (`start_birth` → `build_impact_debris_scaled` → `moon_debris` →
`step_block`) as the live trace with a "second path" warning: the section now traces what `lib.rs`
actually does, the ONE GPU SPH path with two entries (the declared birth impact and the live-drop
hand-off), with every anchor re-verified against today's tree; the stale probe-path and `MatterSim`
snap mentions (the §3 matter.rs bullet and §4.7) are re-anchored to the current production callers
(`simulation.rs:317`/`:403`, the camera shell sweep). (2) CLAUDE.md's suite count is measured again:
379 run by default (was 362), 22 ignored, per-file breakdown unchanged. (3) The impactor-spin IOU in
`lib.rs` now names its wiring owner: per-body spin angular momentum in the N-body state is the
generic body's `ang_mom` vector, docs/58 item 3, being built on the generic-body arc.

**Why.** docs/32 exists so a session starts oriented; after the aggregate retirement (docs/46 rows
1 and 3) its canonical trace pointed a reader at code that no longer exists, which is exactly the
"one question, two answers" drift the map's own header warns about. A count nobody measured is a
guess (Law VII), and an IOU without an owner is a debt nobody collects.

**Verified.** Full native suite: `bash scripts/test.sh`, 379 passed, 0 failed, 22 ignored, exit 0
(2026-07-23). Ignore breakdown measured with `grep -rn '#\[ignore' crates/engine/src`:
hydrostatic.rs 9, impact.rs 8, aggregate.rs 2, gpu_gravity.rs 2, gpu_host.rs 1 (the extra grep hit
at gpu_host.rs:99 is a doc comment, not an attribute). Every new docs/32 anchor was read in today's
tree before being written; `moon_debris` and the `step_block` wiring confirmed at zero grep hits in
`lib.rs`, and `build_impact_debris_scaled` confirmed test-only in `impact.rs`.
## 2026-07-23: wasm size baseline recorded

**What.** Recorded the release wasm baseline and made it a release-checklist step (docs/03), with a
CI log line per PR. **Why.** The dev wasm had grown to 3.4 MB against a last-noted 1.3 MB with no
baseline in between, so growth was unattributable. **Verified.** Measured on this date: release
`engine_bg.wasm` 811,915 bytes raw, 322,386 bytes gzip -9 (the wire cost); dev build 3,402,186
bytes raw for reference.
## 2026-07-23 — resolution-on-demand: the moon-drop caps modern Earth (deployed); Ground port foundations (docs/39)

**What (shipped + deployed).** After the CPU Aggregate was retired (entry below), routing the moon-drop
through the *full-body* SPH particalized ALL of modern Earth — melting it to a magma ocean and under-resolving
the Moon (~50 particles) — a Law-III violation (a Moon on Earth is a SURFACE cratering event, not a whole-body
giant impact). Fixed by **resolution-on-demand** (docs/39): a small impactor (`route_bodies_to_sph`, mass
ratio `< CAP_MASS_RATIO=0.1`) resolves the impactor(s) whole + a **CAP** of the target; the target's bulk
stays an abstract body — a Gauss gravity source + a non-injecting floor the cap rests on
(`gpu_sph::set_bulk`, a new spherical-bulk mode in `sph_step.wgsl`). Birth (comparable masses) still resolves
whole-body, unchanged. `HydroBody::particalize_cap` filters a full-body seed to the impact region (real
materials/mass for free); the cap relaxes **seated on the bulk** before the shock, then `assemble_from_relaxed_n`
places it (stays) + the impactor(s) at live contact. Render: the cap case draws the target as its FULL solid
globe (blue modern Earth), and the two "SPH ⟹ proto-Earth magma" branches are gated to whole-body only.

**Why the over-ejection scare mattered.** First cut seeded the cap un-relaxed → straight to dynamics: it
threw ~everything off (Earth–Moon distance ballooned to 178,000 km) — the docs/39/3a lesson that an
un-relaxed body dumps startup non-equilibrium into the shock. Relaxing the cap on the bulk first (docs/39 39b
keystone) made it converge (7,478 → 442 km, a bound debris halo — cratering/fallback). **Deployed** to
integrity.bothead.net; PR #80.

**Ground port foundations (docs/39 surface instance — a terrestrial meteor is a moon-drop scaled down).** Two
hardest pieces built + verified, NOT yet wired into the Ground scene (it has no `GpuSph` today):
1. **Planar bulk mode** in `sph_step.wgsl` — the shared shader now serves a FLAT terrestrial floor (uniform g
   + non-injecting plane) alongside the planet sphere, data-selected by `bulk_cr.w<0` so it stays ONE shader
   (Law II). `GpuSph::set_bulk_planar`. This resolves docs/39 open-decision #4 (a patch-local f32 frame keeps
   precision at 1 m grains; a huge-R sphere loses 0.5 m ULP, a small one fudges curvature).
2. **`gpu_sph::promote_ground_cap`** — reads the engine's voxel `World` columns near the impact → real SPH
   particles in a patch-local frame, each carrying its voxel's own material/density/EOS. This IS Robin's
   "promote visual terrain filters to real matter at impact": it follows the real hills/strata/water, never a
   flat projection, so ejecta lands matter-on-matter (which is what fixes the docs/55 "crater refills" gap).
   Regolith (sand/gravel/dirt) has no Tillotson yet → basalt fallback (flagged Law-V IOU).

**Design converged with Robin (captured in memory `integrity-gpu-collision-unification`):** ejecta must land
on REAL settled matter, never an abstract terrain projection; each ejecta grain's landing is predicted from
its ballistic trajectory (the moon-drop's `detect_swept`, per grain) so its column promotes just-in-time; the
engine — not the scene — owns the topography (scene declares a *character* like "glacial plain", engine
generates the type-appropriate relief/strata/water). REMAINING for Ground: meteor→SPH, wire a `GpuSph` into
the Ground scene + the cap-impact flow + render + rig; then per-grain JIT + bake-back; and bring
`world::generate_from` up to the Laws.

**Verified — and the TEST HARNESSES (for the next session):**
- **`tools/sph-verify`** (`cd tools/sph-verify && cargo run --release`) — runs the REAL `sph_step.wgsl` on the
  box's RTX 2070 (native Vulkan) vs a CPU f64 reference. **USE IT for any shader change** — native `cargo
  check` does NOT validate WGSL. It now checks: force kernel + KDK integrator match; the SPHERICAL bulk
  boundary (a grain falls, rests on R_core, no launch); and the PLANAR bulk boundary (a grain falls under
  uniform g, rests on the flat plane, no launch). All three port failure modes (wrong-sign gravity, leaky
  floor, KE-injecting spring) are caught here before wiring.
- **`scripts/rig.sh <rig>.mjs`** on the GPU Xorg (:2, `MESA_VK_DEVICE_SELECT` for the 5060 Ti) — composited
  WebGPU screenshots. **`web/rig/moondrop_check.mjs`** (new; `PAGE=orbit.html|twomoons.html`) drives the drop
  and reads the HUD (asserts SPH resolution, no CPU "fragments"); `birth_check.mjs` for the disk. Poll the rig
  log for `RESULT:` — do NOT `pgrep -f <rigname>` in a wait loop, it self-matches and hangs. `mod app` /
  `Ground` are WASM-ONLY — build wasm (`npm run wasm`) + rig; native tests don't cover the scenes.
- **Native**: `particalize_cap` (hydrostatic.rs), `promote_ground_cap` (gpu_sph.rs), the layout-pin tests
  (`sph_params_matches_the_shader_field_for_field` — the WGSL parser learned `vec4` this session), full suite
  331 fast / 336 full.
- **Research maps** (two `Explore` subagents this session, findings folded into docs/39 + memory): the SPH +
  boundary machinery (docs/39 was already the CPU-verified design, trapped in `hydrostatic.rs` test module),
  and the Ground scene (voxel `World`, CPU-only `MatterSim`, the frame/precision wall). **docs/39** carries
  the GPU-port plan; **docs/58** the generic-body collision unification.

## 2026-07-23 — the CPU Aggregate is retired: every collision resolves on the one SPH engine (docs/58)

**What.** The moon-drop and the two-moon drop now resolve through the SAME GPU SPH engine as the birth
scene — the CPU `Aggregate` debris path is gone from the `OrbitDemo` scene. "Drop Moon(s)" de-orbits the
moon(s) and routes the planet + moon(s) through a shared `route_bodies_to_sph` → `begin_sph_relax` → the
Relaxing→Approaching→Assembling→Dynamics machine (N bodies at once: a two-moon world resolves all three in
one collision). A collision the cheap orbital phase *detects* — braking a moon until it crashes — routes
the same way: `step_substep` records the colliding set and `advance` hands it to the SPH engine after the
substep loop. There is no second resolution path; `step_substep` is now pure ballistics + detection.

**The bug the rig caught (why it wasn't already one engine).** Birth handed off to SPH at the *tidal*
resolution distance — for Mars-mass Theia ~17,700 km, comfortably outside contact (9,551 km). The Moon is
~9× lighter, so its 1%-tidal distance is only ~8,600 km — *inside* contact. A dropped Moon therefore
reached contact *before* the SPH handoff, the still-present CPU swept detector tripped, and the collision
resolved TWICE — CPU Aggregate debris AND GPU SPH on the same drop (the HUD showed both "1536 fragments …"
and "GPU impact · disk"). Fixed two ways: (1) the handoff distance is now
`accretion::resolution_distance(…).max(contact)` — matter resolves when *either* tides dominate *or* the
surfaces meet, whichever comes first (heavy Theia still resolves early; the light Moon resolves at
contact); (2) `step_substep` no longer resolves anything itself — while a resolve is live it returns after
integrating, and otherwise it detects-and-routes.

**Deleted from the scene** (~450 lines): the `moon_debris: Option<Aggregate>` field and its
`build_impact_debris_scaled` materialisation, the O(N²) CPU debris advance (self-gravity, boundary
shear/mirror + spin reaction, J2, tidal kicks, drain/demotion), the CPU debris render pass, the
`FrameSnap` debris arrays, `start_birth`/`birth_mode` (birth uses `start_gpu_impact`),
`debris_count`/`hole_radius`/`cap_extent`/`crater_heal_m3`/`debris_rate_mul`/`debris_frame_dt`, and the CPU
crater bowl. The crater-*wall* render (used by the live SPH crater) now sizes from the actual `crater_r`
rather than the retired healing formula. **Kept:** the `aggregate::Aggregate` *module* — a general
self-gravitating particle solver still used by `atmosphere.rs` and `impact.rs`'s measurement tests.
Retiring it from the *scene* is the "one collision engine" goal; the struct has other consumers, so
`build_impact_debris_scaled` is now test-only rather than deleted.

**Verified.** Full native suite green — **335 passed, 21 skipped**. Headless GPU rigs on the 5060 Ti
(build 20260723.072150, `scripts/rig.sh moondrop_check.mjs` / `birth_check.mjs`):
- **one-moon drop** (`orbit.html`) and **two-moon drop** (`twomoons.html`): both resolve as PURE SPH — the
  HUD shows only "GPU impact · disk …", ZERO "N fragments" (the CPU signature), no panics, no
  `is not a function`. A radial drop *merges* (disk ≈ 0), which is honest: near-zero impact parameter
  carries ~no angular momentum, unlike birth's grazing hit.
- **birth** (`birth.html`): still lofts a proto-lunar disk (→ 0.31 M☾, Earth-fraction → 60%) and accretes a
  0.06 M☾ moon — the shared advance/snapshot/render code survived the deletion intact.

## 2026-07-22 — collision unification groundwork: the moon-drop is a giant impact, and the EOS moves to the catalogue

**Context — where "one collision path" actually stands.** The goal is one collision-resolution path on the
GPU at every scale (Theia and a de-orbiting Moon are the same mechanic, Robin's law), retiring the CPU
`Aggregate`. Measuring the code corrected two stale notes: **collision DETECTION is already unified** —
`OrbitDemo::step_substep` calls `interaction::detect_swept` and its own swept-CCD loops are gone (landed
in #75; docs/57 finding #3's "STILL OPEN" was stale). What remains is **resolution**: the moon-drop still
materialises a CPU `Aggregate` debris cloud at surface contact (`build_impact_debris_scaled`, the O(N²)
Barnes-Hut bottleneck), while the birth scene resolves deformable SPH bodies on the GPU at the tidal
distance. Two answers to "a body hit Earth."

**Keystone proven (native TDD).** A Moon striking Earth is a *giant impact*, not a surface crater — the
same `gpu_sph` assembly builds it with nothing swapped but the two bodies. `a_moon_drop_builds_and_strikes_through_the_same_assembly`:
an `ImpactDef` naming the real Earth and Moon builds two bodies of the right size/proportion, the assembled
geometry strikes, and the reduced-mass impact energy is **~28× the Moon's gravitational binding** — the
`ResolveBodies` regime (docs/46 §1), so routing the moon-drop onto SPH is correct physics, and the CPU
`Aggregate` is what gets retired. **Flagged IOU pinned as a test:** SPH mass is seeded from Tillotson
*reference* densities, not the compressed PREM densities, so the initial SPH Earth is ~64% of real mass
(compression must emerge during relax).

**Tillotson EOS parameters moved to `data/materials.json` (Robin's directive; closes the follow-up flagged
at `eos.rs:109`).** The condensed-matter EOS parameters lived as constants in `eos.rs`; they now live in a
`tillotson` block in the catalogue, and `eos::Tillotson` reads them via `materials::tillotson_block` (a
cached `catalogue()`). A world is a world is a world — one place to improve a material improves every
scene. Each block carries its own `status` (`verified`/`partial`/`provisional`) and `source`, so the
provenance moved *with* the numbers and is queryable, not buried in a comment: basalt verified (Benz &
Asphaug 1999), iron's compressed branch verified (Wissing & Hobbs 2020) with a provisional vapor branch,
granite and peridotite (a dunite analog) provisional.

**Sourcing then caught a real bug** ("go fetch it", Robin). The provisional peridotite set was a
mistranscribed Marinova 2011 olivine fit — `B` was 10× too stiff (4.9e11 vs 49 GPa) and `E0` 10× too low
(5.5e7 vs 550 MJ/kg), which is exactly the "differentiated body puffed up" symptom `eos.rs` had flagged.
Corrected to the genuine Marinova set. Also added the sourced **water ice** (Benz & Asphaug 1999, verbatim,
`verified`) and **water** (SWIFT/Melosh planetary-SPH set, cross-checked). The eos tests now iterate the
catalogue, so **every** Tillotson material — including the new sets — is validated against the same
bulk-modulus / sound-speed / monotone-compression / vapor-continuity invariants automatically. A material
given a block becomes available through `Tillotson::for_material`. (Open: the primary Melosh 1989 book was
not readable online, so granite and the iron vapor branch stay `provisional`/`partial`; the olivine set is
single-source via the Stewart-group pyKO code. Peridotite is not yet used in body-building — basalt is the
mantle there — so this is a correctness fix ahead of the layered-Earth SPH work, with no scene changed.)

**Verified.** Values byte-identical to the former constants ⇒ no physics change: full suite **328/328 (+2
new tests)**, including the slow giant-impact integration tests (`theia`, `birth_scene`,
`dropped_moon_impact`) that exercise the EOS hardest. A new pin test (`tillotson_parameters_are_read_from_the_material_catalogue`)
guards against a silent JSON typo. fmt untouched (hand-edited).

**Geometry fork SETTLED** (Robin: *"use the real live trajectory, but inside the engine, never in scene
definition"*). Birth and a de-orbiting Moon are different scenarios, not one question with two answers: birth
is a *declared experiment* whose canonical approach (`v_esc 1.15`, grazing `b`, proto-Earth spin) must be
IMPOSED — free-fall from rest gives the wrong one — while a Moon already in orbit has a real N-body
trajectory whose live `(offset, relative-velocity, spin)` *is* the geometry; re-synthesizing it would
overwrite measured state (Law VII) and inject proto-Earth's spin into a modern Earth (Law V). Resolved with
ONE engine primitive `gpu_sph::assemble_from_relaxed_at(particles, target_spin, impactor_offset,
impactor_vel, impactor_spin)`; `assemble_from_relaxed_with(def)` now computes the *canonical* geometry from
the world file and delegates (birth **byte-identical** — the slow `theia`/`birth_scene`/`provenance` tests
confirm). The geometry is the ENGINE's to compute from the bodies it holds; no scene declares it. A native
test pins the live-placement path.

**Next.** Wire the moon-drop: when the engine detects an orbiting body crossing its `resolution_distance`,
enter the SphPhase machine and call `assemble_from_relaxed_at` with the live `(offset, vel, spin)` from
`self.bodies`, then delete `moon_debris: Aggregate` + `build_impact_debris_scaled` (ledger rows 1/3/10).

## 2026-07-21 — the ground scene was an abstraction; the physics corrections, and the real target (ledger row 16)

**Robin's review, and it was right on every count.** The ground scene I shipped was *"a cube of ground
that inexplicably has earth normal gravity while being suspended in space"*. Four violations, all of
principles already written down in `CLAUDE.md`, docs, and memory:

1. **A second physics path.** Grains ran on `MatterSim::step`, the CPU *settle-only* stepper with no
   grain-grain contact. I documented that as a "known gap" and shipped it. It is not a gap; it is a
   second answer to how matter interacts, which is exactly what docs/46 exists to forbid — and
   straight-up-straight-down ejecta is not a thing in an impact.
2. **Declared gravity.** `"gravity_ms2": 9.81` in the world file. The scene I had DELETED derived it from
   `planet::earth()` — *"no magic 9.81"* — and I replaced that with the fudge.
3. **No planet.** A 96 m cube in vacuum wearing Earth's number.
4. **Resolved the whole patch**, ignoring resolution-by-necessity — the thing I had spent the week
   building.

**The failure mode, named so it is checkable:** I optimised for *something visible shipped* over *the
physics is right*, which inverts Law 1 (physics is the product) and Law 6 (physics drives the render,
never the reverse). The information was not missing — I had edited those very docs that day.

**Corrected this session (all tested):**
- **Gravity EMERGES.** `gravity_ms2` is deleted from the schema; a ground world names its `planet` and
  `g = GM/R²` follows from that body's real layered mass. An unknown planet is refused, not defaulted.
- **A meteor is MATTER you throw.** `Simulation::throw_meteor(Meteor { pos, vel, mass_kg, material })`.
  The ENGINE flies it under the planet's gravity and lands it; impact energy is ½mv² of the matter that
  actually arrives. The old `drop_meteor(energy_j)` — an abstract number, at a site the host computed —
  was a dial wearing a physics coat. Tests assert 8× mass and 4× speed each dig more, and that the
  caller never computes an impact site.
- **A double-count fixed**: `created_total` read 45,380 for 22,690 grains because the meteor's excavation
  was counted twice. A matter-accounting number that lies is worse than none, since its whole job is
  catching lost matter. Guarded by test.
- One test had been asserting behaviour in a *zero-gravity* world; it is now a real ballistic arc.

**★ CAN YOU CIRCUMNAVIGATE? No — and the measurement is the point.** The patch is 96 m across =
**0.00024% of Earth's circumference**. Walk ~48 m and you reach the edge of the world. `planet::earth()`
is referenced only for gravity and air pressure: a *number supplier*, not a *place*.

**The real target — and it was ALREADY WRITTEN DOWN.** docs/23 is the north star (*"place a metal ball
on the Earth's surface, de-orbit the Moon into that spot, then zoom from the celestial view down to the
ball"* — one Earth, everything is matter, no bespoke objects), with docs/13 (scale-relative) and docs/43
(worlds as data). I started writing a NEW doc restating it, which is precisely the déjà-vu failure
CLAUDE.md warns about; deleted. Ledger row 16 records only the measured VIOLATION. In Robin's words: *"Terra should occur naturally from
definitions of material, biomes, etc… a fully materialized object, reusable between scenes. Then this
scene would simply be using that planet/solar system… Being that close to the ground should make the
detailed texture generate naturally (scaling based on viewable area)… We do the physics and everything
else comes for free if we define the world and the objects within it well (externally)."* Plus: layer
properties (heat, pressure) DERIVED from the materials and layer volumes — *"most of this is immaterial
unless something like Theia comes along, which is why we worked so hard on Theia."*

**Every piece already exists** (`LayeredBody`, Terra's rasters, `ResolutionController::camera_grain_radius`,
`hydrostatic`/`eos`, the GPU granular container). They have never been COMPOSED into one Earth every scene
shares. That is composition, not construction, and it is the next work — no new design doc required.

## 2026-07-21 — the ground scene: a world you can look at, built from a file (docs/55)

**What.** `/ground.html` → `Ground` → `/worlds/ground/world.json`. The first thing since terrain's
deletion that a person can actually look at, and **every number about the world is in the file**: patch
size, relief octaves, sea level, the material column (sand → gravel → dirt → basalt → granite), camera
altitude, gravity, grain size. The scene contributes a camera rig, a meteor button and three passes.

**Verified in a real browser** on the 5060 Ti: renders (189 kB canvas crop vs a 1.9 kB blank control),
**284 fps**, zero page errors; a meteor resolves ~20,000 grains which settle back into the ground.

**Three things earned, each caught by the rig:**
- **The texture is the material** — 512² mip-mapped, synthesized from each material's CITED optical
  properties. No image assets. The sand you see is the database row the physics reads.
- **The sky is derived, not painted** — `rayleigh_tau` from `planet::earth()`'s emergent surface pressure.
  The first cut guessed `tau` and `SUN_GAIN = 1.0` and rendered a **BLACK SKY**; one rigshot showed it.
- **The camera is MATTER** (Robin reminded me it is canonical, and I had broken it). A transparent shell
  on the SAME `granular::terrain_contact_resolve` every grain obeys — contact and slide, never excavation.
  My first cut was `eye.y = eye.y.max(ground + h)`: exactly the clamp fudge that principle retired, which
  exempts the camera from the world's rules and only ever pushes UP, so a camera driven into a steep face
  pops through it. Shell half-extent (0.35 m) ≥ near-clip (0.2 m) — that is what stops the FRUSTUM
  crossing the surface — and the sweep from last frame stops a fast camera tunnelling the skin. **The rig
  proposes, physics disposes.**

**★ NOT DONE, and it is the interesting part: the crater does not persist.** Drop a meteor, get a real
crater with thousands of grains — and seconds later the ground is exactly as it was. Measured headlessly:
20,373 grains created, 20,345 returned to voxels, 28 in flight, **0 LOST**, voxels 643,269 → 663,614
against a pristine 663,642. **Matter is perfectly conserved, and that is precisely why it refills**: the
ejecta falls straight back into the hole it came from.

**Root cause, already recorded in docs/32 §4:** `MatterSim::step` is the CPU *settle-only* stepper — "no
grain-grain contact on CPU". Grains cannot push each other outward, so there is no ejecta blanket. The GPU
granular path (`particle_step.wgsl` + `gpu_particles`) DOES have grain-grain contact and is what produced
the measured local blanket (JOURNAL 2026-07-19). **The next increment is one thing that pays off twice:**
step this scene's grains through the GPU container — a real blanket, therefore a crater that persists
(Robin's "becoming part of a bump map"), AND the visible consumer `gpu_particles` has lacked since
terrain was deleted.

**Verified.** 259/259 native + 19 skipped, wasm and `tsc` clean, browser rig-verified.

## 2026-07-21 — the surface itself becomes data (docs/54)

**What.** `world_def::GroundSurface` declares what the ground IS — patch size, the fbm octaves, the
relief band, sea level, and the material strata — and `world::generate_from` builds it. All of that was
hardcoded in `world::generate`, so every ground world was the same 96 m patch with the same hills.

**The laws did not move.** How strata stack, how water fills air below the datum, how the heightfield is
sampled, what makes a column collapse: still the engine's. The file says what this ground IS; the engine
says how ground BEHAVES.

**Named `GroundSurface`, not `TerrainDef`** — Robin queried "why are you working on TERRAIN?" and the
name was the reason. The terrain SCENE is deleted and staying deleted; this is the engine's voxel ground,
a core capability that scene merely used. When terrain is rebuilt it should be a ground DEFINITION, not a
scene struct. Also distinct from `world_def::Surface` (Terra's planet-scale raster data) — a merge to
make deliberately one day, not to let happen by accident.

**Output-neutral, and proven to drive.** `surface_defaults_reproduce_the_hardcoded_world` asserts the
declared defaults give a VOXEL-IDENTICAL world to `generate`; `changing_the_declared_surface_changes_the_world`
asserts the converse per dial — size, amplitude (zero ⇒ provably flat), octaves, sea level (zero ⇒ no
water), skin material (what you stand on). Without the second the schema could be decoration.

**★ A mistyped key is now an error.** serde ignores unknown fields by default, so `"terrian"` would
silently leave the value at its default and run a DIFFERENT world than the file describes, with nothing
to see. This bit for real during the `terrain` → `surface` rename: the test went red ONLY because it
asserted the world's SHAPE, not because the key was wrong. `deny_unknown_fields` now covers the ground
and impact schema, with a test naming the failure. For a data-driven engine this is the same hollow-green
shape as a test that asserts a state change without asserting the effect.

**★ Matter accounting, and what two worlds showed.** `run-definition` now reports every grain, because
"0 particles" is ambiguous — de-resolution (conserved) and the off-patch cull (deleted) look identical.

| definition | patch | created | returned | in flight | lost |
|---|---|---|---|---|---|
| `ejecta-ground` | 96 m | 260 | 260 | 0 | **0 (0.0%)** |
| `small-island` | 48 m | 6,328 | 3,535 | 971 | **1,822 (28.8%)** |

The big patch conserves matter exactly. The half-size one loses ~29%: an energetic impact throws ejecta
past the domain boundary. That is ledger row 9, previously measured at ~2% on the big patch and never at
a small one — a property of the DOMAIN, not the physics, and now measurable per definition. A user of
this engine can check whether their world conserves matter before trusting it.

**Verified.** 259/259 native (+4) + 19 skipped; native and wasm clean; **both browser scenes rig-verified
rendering** (birth 66,469 B, terra 64,003 B) — the browser stays first-class (Robin: wasm "is the
beginning"; native is the longer game, not a migration).

**Still headless.** Nothing here is visible, and a game engine earns users by being seen working. Next: a
browser scene that renders a ground world FROM a definition — which also gives the granular GPU pipeline
a visible consumer again (today it is reachable only from `GpuProbe`). That is the rebuilt terrain.

## 2026-07-21 — the engine driven by a definition; ledger row 15 CLOSED (docs/53)

**What.** `crate::simulation::Simulation` — the engine builds a world, applies declared matter events
through the SHARED primitives, and steps, with **no scene struct, no canvas and no `wasm_bindgen`**. A
new `"ground"` world type declares the observer, the gravity analytic effects fall under, and events
(`impact` → the shared `MatterSim::impact`; `ejecta` → an analytic `Effect` for the docs/49 hand-off).
`crates/engine/src/bin/run-definition.rs` runs one headlessly from a file.

**Why — the failure it repairs.** Deleting terrain left `MatterSim`, `ResolutionField` and the voxel
`World` with ZERO production consumers while every test kept passing (ledger row 15). Robin's diagnosis
was structural: *"this is why we make the engine standalone, with external definitions."* Capability was
reachable only THROUGH a scene, so the scene's deletion took it down. The repair is not another scene —
that reintroduces the coupling — it is making the consumer a FILE.

**Verified end to end, from `definitions/ejecta-ground.json`:**

    after load : 3 particles, 1 analytic effect(s), 644190 solid voxels
    step  130  : 1 effect(s) entered view and materialised -> 257 particles
    after 300  : 0 particles, 0 still analytic, 1 resolved in total
    matter     : 644190 -> 644450 solid voxels (+260)

**+260 is exactly the 257 materialised grains plus the 3 impact particles** — every grain de-resolved
back into the world, none lost. The runner reports that voxel delta on purpose: "0 particles" is
ambiguous, because de-resolution (matter conserved) and the off-world cull in `matter::step` (matter
deleted) look identical from the particle count, and only one of them is honest.

**★ The near-miss, which is the lesson.** The first run printed `materialised -> 0 particles` **with a
green suite**, because the tests asserted an effect RESOLVED — a state change — and never that it
PRODUCED MATTER. The cause was my own definition: `view_radius_m: 150` exceeds the 96 m patch bound
(`bound = max(w,h,d)`), so ~250 grains spawned outside the world and were culled in the same step. Not an
engine bug — but the tests could not tell the difference, which is exactly the hollow-green failure this
module exists to prevent. The assertion now exists and is **proven able to fail**: moving the resolve
point back outside the patch yields `must PRODUCE MATTER; got 0 particles`. Two earlier attempts to
falsify it passed, because both resolve points were still INSIDE the 96 m bound — the guard was only
trustworthy once a genuinely-outside case went red.

**Ledger row 15 CLOSED.** `simulation.rs` is production code and references `MatterSim` 8×,
`ResolutionField` 4×, `world::generate` 1×.

**Verified.** 255/255 native (+5) + 19 skipped; native and wasm clean.

**Still not standalone:** the two remaining scenes are `#[wasm_bindgen]` structs in the crate (row 14's
other half); there is no native host (no window/surface/input, docs/52); and the ground world's SURFACE
is still the procedural patch — the definition declares events, camera and gravity, not the terrain.

## 2026-07-21 — the engine holds a GPU with no browser (docs/52, standalone increment 1)

**What.** `gpu_host::GpuHost::headless()` — the engine acquires a real GPU with no canvas, no surface and
no page, and the crate's GPU backends are now chosen by TARGET rather than pinned to WebGPU.

**Why this was blocked.** Every path to the engine's GPU code ran through a `#[wasm_bindgen]` scene
handed an `HtmlCanvasElement`: "the engine" and "the browser page" were the same object. And `wgpu` was
pinned crate-wide to `features = ["webgpu", "wgsl"]` — a backend that exists only inside a browser — so
the engine could COMPILE natively (the docs/50 lifts proved that) but could never RUN.

**Why target tables, not a cargo feature.** **Features unify across a build graph; targets do not.** A
`native-gpu` feature could leak a native backend into the browser build through unification — the exact
hazard that pushed `tools/gpu-verify` into its own separate workspace. With
`[target.'cfg(target_arch = "wasm32")']` / `[target.'cfg(not(...))']` it cannot happen: nothing building
for wasm32 can see the native table. (There is no `vulkan` cargo feature in wgpu 24 — on Linux it is
enabled by platform; `default = ["wgsl","dx12","metal","webgpu"]`.)

**Adapter choice is explicit and refuses to guess.** `PowerPreference::HighPerformance` cannot
discriminate between two discrete GPUs — it takes whichever enumerates first — and cards three
generations apart report byte-identical limits, so there is nothing to auto-select on. CPU adapters are
filtered out (they "work", then report software timings as hardware). With several GPUs and no hint it
returns an error instead of picking, which is the lesson `tools/gpu-verify` already paid for. On this box
the guard fired correctly before `INTEGRITY_ADAPTER=5060` was given.

**Verified ON HARDWARE, which is the whole point.** "It builds for a native target" proves nothing —
wgpu's types exist without a backend, which is exactly why the docs/50 lifts compiled natively all along
while still being unable to run. The test acquires a real device and then compiles and creates a pipeline
from the SHIPPING `shaders/sph_step.wgsl`:

    adapter: NVIDIA GeForce RTX 5060 Ti (DiscreteGpu, Vulkan)
    test gpu_host::tests::the_engine_can_run_its_own_shader_with_no_browser ... ok

`#[ignore]`d so a GPU-less machine does not fail the suite.

**The browser is unaffected** — the constraint this could have broken. 250/250 native + 19 skipped, wasm
check clean, `wasm-pack` clean, and both remaining scenes rig-verified rendering (birth 67,219 B, terra
64,003 B, against the 1,883 B blank-page control).

**Honest scope.** The engine can now HOLD a GPU on its own; it is not yet standalone. The scenes are
still `#[wasm_bindgen]` structs inside the crate (a new KIND of scene is still an engine edit — ledger
row 14), there is no native host (no window, no surface, no input — headless compute only), and the
systems terrain orphaned are still orphaned (row 15). The standalone shape is what will let those be
re-consumed by a DEFINITION rather than by a scene struct.

## 2026-07-21 — the last code-path scene becomes data; what terrain took with it (docs/51)

**What.** "Birth of the Moon" — the only scene whose setup was still compiled in — now loads its initial
conditions from `/worlds/birth/world.json` through a new `"impact"` world type (`world_def::ImpactDef`).
Moved into data: both bodies' core/surface radii, softening and core-resolution factor; approach speed as
a multiple of mutual escape speed; start separation; impact parameter; proto-target spin; relax
separation. **The laws did not move** — Tillotson, SPH, self-gravity and the leapfrog stay in the engine
and are not selectable from a file. Initial conditions and a few dials, exactly docs/43's line.

**Measured before designing, and it narrowed the claim.** docs/46 row 14 said "a scene is engine code".
Checking the pages showed `orbit.html` and `twomoons.html` are the SAME script and SAME `OrbitDemo`
differing only by `data-world=…`, and `terra.html` likewise — instances were already data. Exactly ONE
scene was compiled in. The row is now narrowed to what was actually true.

**Output-neutral by construction:** every field's serde default IS the constant it replaced, and a test
asserts each against the literal value as it stood in `gpu_sph`. A world that omits `impact`, or fails to
fetch, is bit-identical to the old path. A second test asserts the opposite direction — a smaller
declared impactor builds fewer particles — so the file cannot be decoration.

**A real bug the rig caught, that a weaker check would have passed.** `orbit.ts` handed ANY `data-world`
to `load_world`, which requires a `bodies[]` array; an `"impact"` world has none, so birth died with
*"system world is missing a `bodies` array"* and rendered NOTHING — while the world file fetched
successfully and no JS error was raised. A check that only asked "did the file load?" would have been
green. Routing is now by world type.

**★ What deleting terrain took with it (Robin asked; the answer is worse than expected).** Terrain was
the ONLY production consumer of three built-and-verified systems. Measured by grep after the deletion:
`matter::MatterSim` and `resolution::ResolutionField` now have **ZERO references anywhere in `lib.rs`**;
all six `world::generate` calls are inside `#[cfg(test)]`; the granular GPU pipeline is reachable only
from `GpuProbe`, a compute-only diagnostic with no canvas. **Every test still passes**, which is exactly
why it is easy to miss. This is docs/48's wiring pattern at its sharpest — physics wired into one place,
and then that place deleted. Recorded as ledger row 15. It is NOT an argument to restore terrain; it is a
requirement on the next scene: re-consume them, or delete them rather than leave green unreachable code.

**Verified.** 250/250 native (+3) + 18 skipped; native, wasm and `tsc` clean. Birth rig-verified: the
world file is FETCHED (`birth/world.json`), accepted with no errors, and the scene renders (64,891 B
against the 1,883 B blank-page control) with the correct HUD.

## 2026-07-21 — one GPU particle container; terrain deleted (docs/50)

**What.** `crate::gpu_store::ParticleStore<T>` — the ONE GPU particle container: the storage buffer,
capacity/count bookkeeping, clamp-to-capacity `append`/`replace`, and the two-phase asynchronous
read-back. Both pipelines now use it. `GpuSph` and `GpuParticles` each lost a private buffer, their own
`capacity`/`count`, and their own read-back; both `begin_readback` bodies are three-line delegations.
**Their solvers are untouched** — docs/46 §1 sanctions that separation (stiff granular contacts want a
semi-implicit integrator, self-gravitating SPH a symplectic leapfrog; the physics differs, so the
numerics do). What was never physics is the allocator.

**The evidence it was duplication and not coincidence:** the read-backs were byte-for-byte identical
apart from the element type and a debug label, and the SAME latent defect — an `Rc<Cell<bool>>` in the
`map_async` callback, which compiles only for wasm — had to be found and fixed **twice, once in each
file**, on 2026-07-20. One answer written down twice.

**Terrain is deleted.** Robin: *"I want that old model GONE"* — the first scene designed, superseded, and
she had asked for it in an earlier session. 1,516 lines out of `lib.rs` (5,548 → 3,794), 25 terrain-only
rigs, the page, the vite entry, the nav link. `OrbitDemo` and `Terra` remain.

**★ The finding that matters more than the refactor.** Deleting one scene required SURGERY ON THE ENGINE:
1,516 lines inside `crates/engine/src/lib.rs`, a symbol out of the crate's public API, and a build entry
point. Robin's standing requirement is the opposite — *"scenes should have object definitions, assembly
definitions, coordinates, etc… but should not require special mods of the engine itself."* So the cost of
this deletion IS the measurement of how far scenes are from disposable, and `OrbitDemo`/`Terra` are the
same shape. Recorded as **docs/46 ledger row 14**. Until a scene is a description the engine loads,
"delete the scene" will keep meaning "edit the engine".

**Verified.** 247/247 native (+3 for the store's pure clamping arithmetic) + 18 skipped; native and wasm
clean. **The container is exercised, not just compiled:** the granular debris lifecycle end to end —
meteor → `debris 0 → 3,670` (append) → 2,968 → 1,941 → 940 → 201 → 111 as grains settle and de-resolve
(read-back) — and the SPH side rendering Theia as individual particles from the physics buffer the store
now owns, `VERTEX` usage preserved. After deletion, both remaining scenes render with zero page errors
against the blank-page control (birth 66,934 B, terra 64,003 B, control 1,883 B).

**The clamping arithmetic is pure and natively tested** (`append_span`/`replace_span`): wgpu here has the
`webgpu` backend only so a `ParticleStore` cannot be instantiated off-browser, but the capacity boundary
can — and that is where the silent bug lives, since an off-by-one drops particles with no error, which is
matter vanishing that no rendering check would catch. One test asserts successive appends tile with no
gap or overlap.

**Harness, three real bugs fixed — all of which had me hand-firing commands instead of fixing the tool
(Robin: "firing things manually repeatedly is an anti-pattern").**
1. `pkill -f "vite --port 5173"` **matches the shell running it**, because the pattern is on that shell's
   own command line. It killed the caller (exit 144) repeatedly before it was spotted. The kill now lives
   inside `rig.sh` behind `--restart`/`--stop`, per Robin's suggestion, so the pattern is never typed by
   hand, and a `[v]ite` bracket stops it matching its own text even there.
2. The spawned dev server inherited the script's stdout, so `rig.sh … | tail` never saw EOF and the whole
   command hung long after the rig finished. Now fully detached (own session, all three fds redirected).
3. `npx --prefix` resolves the package but leaves the working directory, so vite answered **404 for every
   page while logging "ready"**; and vite 6 rejects `--root`. The root is now passed positionally.

## 2026-07-21 — CORRECTION: the "~1 fps" was the harness, not the engine (and one real fix)

**Retraction first.** Yesterday's entry below reported terrain and birth delivering **~1 fps** as an
engine finding, cross-checked against "terra runs 46–62 fps in the same session, so it is workload, not
capture overhead". **Both halves were wrong.**

- **Chromium paces this headless-Xorg setup at exactly 1 Hz** — 1003.1 ms median, p95 1003.2, max
  1003.3. A spread of 0.2 ms over a full run is a timer, not a workload. `--disable-frame-rate-limit`
  removes it. Everything measured without that flag was capped at 1 fps regardless of the engine.
- **The cross-check was invalid.** Terra's HUD computes fps as an EMA seeded from the first frame's
  `dt`; at 1 fps it decays ~10% per frame, so it reads ~50 while the truth is 1. Held for 90 s it goes
  **97 → 21 → 2 → 1 → 1**. Terra was at 1 fps too — the number that "ruled out" throttling was the
  throttle, still converging.

**What actually caught it:** an INDEPENDENT empty `requestAnimationFrame` loop injected alongside the
app. It measured 1.0 fps on ALL THREE scenes *including* the one whose HUD simultaneously claimed 49.
An empty loop cannot be workload-bound, so the browser had to be the pacer. Two app-level metrics
agreeing (HUD + video) had felt like confirmation; they shared the same hidden cause.

**True rates, 5060 Ti, flag on:** terra **354 fps** (2.0 ms), birth **52 fps** (5.3 ms), terrain
**17.9 fps** (55.6 ms). So there IS a real cost in terrain — 30× the others — just not 1 fps.

**The real fix that came out of it (core, not scene).** A CDP profile of terrain with frames uncapped:
**98% CPU-bound**, top cost `World::surface_top_voxel` at **16.7%**. It scanned a column top-down —
O(height), walking every air voxel above the surface — on every call, and `surface_bilinear_grad` asks
for FOUR columns per query, per probe particle, per substep. It is now an O(1) read from a cached
`tops` raster. **Invalidation is by recompute, not by reasoning:** every `set_voxel` rescans that one
column. Writes are rare, reads are per-particle-per-substep, and the dumb version cannot get water
(excluded from `is_solid`), demotion, or mid-column removal subtly wrong — a stale top is a SILENT
physics error, bodies resting at the wrong height, not a crash.

**Measured: terrain 55.6 ms → 41.8 ms/frame, 17.9 → 23.4 fps (1.31×).** `surface_top_voxel` left the
top-14 profile entirely. 244/244 native, wasm clean, output-neutral.

**Verified, including that the guard can fail:** `tops_match_a_fresh_scan_after_every_kind_of_mutation`
compares the whole raster against a fresh scan after digging, depositing above the surface, removing a
MID-column voxel (the case incremental logic gets wrong), demotion, and excavating a column to nothing;
`the_top_cache_guard_detects_staleness` writes voxels directly to prove the comparison sees it. That
second test immediately caught a real bypass — a mesher test wrote `voxels[i] = 0` directly and went RED
until it was moved onto `set_voxel`.

**Stopped short, deliberately.** The next costs are all the terrain scene's probe substep loop
(`value_noise` 22.3%, `Aggregate::accelerations_masked` 11.7%, `break_overstrained_bonds` 10.3%) —
`collide_probe_with_terrain` runs per substep with `stable_substeps` up to 256. Robin: that scene is
slated for DELETION (docs/33 "converge → THEN delete terrain") and "has a lot of craziness". Optimising
it would be work thrown away. The column-top cache was kept because it lives in `world.rs` — the core —
not in the scene.

**Harness hardening so this cannot recur:** `web/rig/_launch.mjs` is now the ONE place Chromium flags
live and all 67 rigs launch through it; `scripts/rig.sh` is one command that starts Xorg, rebuilds wasm
only when Rust/WGSL changed, and — the load-bearing part — **forces a vite restart whenever wasm was
rebuilt**, because vite computes the wasm cache-busting stamp at startup and a stale server serves old
bytes while looking green. Both traps are now structural, not README warnings.

## 2026-07-20 — video rig: measuring smoothness and continuity, not just "does it draw"

**What.** `scripts/rigvideo.sh` records the composited X framebuffer losslessly while a rig drives a
scene; `scripts/analyze_motion.py` reports FREEZE (% of frame-pairs where nothing moved, worst
continuous hitch, and the **delivered fps** that implies), JUMPS (deltas far above the run's own median
— a pop, teleport or flash) and STEADINESS. `--selftest` builds a known-smooth, a known-stuttery
(1-in-3) and a known-frozen clip and prints the same metrics for each, so a real number is read against
controls rather than against intuition.

**Why.** Every check the engine had was a single frame. Stutter, a freeze, popping and a teleport are
properties of the SEQUENCE — structurally invisible to a screenshot. Robin asked for it as the next
harness step, and it is the first tool here that can fail a scene that screenshots perfectly.

**The first real measurement, and it is not flattering.** Terrain (with a meteor) and birth both deliver
**~1.0 fps** — 96.6% of captured frame-pairs are identical, with a worst continuous hitch of **7.5 s**
on terrain. Each scene's own HUD counter independently agrees (~1 fps), and Terra rendered 46–62 fps in
the SAME session on the same display, so this is workload cost, not capture overhead or window
throttling. The meteor impact shows up exactly as it should: 4 jump frames, max/median **637×**.

**Three calibration errors, all caught by measurement, all the same shape.**
1. The freeze threshold was guessed at 0.35 and called **44.5% of a known-smooth clip frozen**. Swept
   against the controls instead: a flat plateau over [0.02, 0.2] scores smooth 0.0% and 1-in-3 67.2%.
2. Worse, the STATISTIC was wrong. A frame-wide mean at 160×100 is dominated by static UI, so a small
   moving object (Theia is a few pixels) reads as frozen — it scored the birth capture 99.7% frozen
   against a true 96.5%. Switched to "did ANY pixel change by more than `pix_eps`", cross-checked at
   640×400 where max-delta, %-pixels-changed and mean-delta agree (96.5/96.5/96.2%).
3. Then the controls themselves were contaminated: under H.264 a *duplicated* frame comes back altered
   by up to ~8 grey levels, so a peak statistic cannot see it as a duplicate, and no threshold satisfied
   both controls at once (at `pix_eps` 1 the 1-in-3 clip read 1.7% frozen; at 8 the smooth clip read
   21.8%). Recording **losslessly** removed the confound and the plateau appeared instantly: [1,4] gives
   0.0% and 67.2%, exactly right. `pix_eps=3`.

That is the pattern of the whole day: the number you did not derive is a guess, and here it was wrong
three times in a row while looking perfectly plausible each time.

**Also fixed:** `rigvideo.sh` died with exit 141 and no output, because `awk '{print; exit}'` closes the
pipe early, `xdpyinfo` takes SIGPIPE and `set -o pipefail` kills the script. It is a race, so it worked
the first time it was run.

**Verified.** Controls read 0.0% / 67.2% / 100.0% frozen and 30.0 / 9.8 / 0.0 delivered fps, with zero
false-positive jumps. Real captures produce the numbers above, cross-validated against both the in-app
HUD and a fast scene in the same session.

## 2026-07-20 — the render scaffolding lifted out of `mod app` (docs/33)

**What.** `crate::render` — `GpuMesh`, `UniformSlot`, `Camera`, `Uniforms`/`SkyUniforms`/`InstanceRaw`,
`DEPTH_FORMAT` and the generic helpers (`draw`, `uniform_entry`, `make_uniform_buffer`, `upload_mesh`,
`create_depth_view`, `make_buffer`, `make_dynamic_mesh`) are now one scene-agnostic module. Third and
last of the mechanical lifts (`gpu_sph` → `gpu_particles` → here). lib.rs 5,684 → 5,548; 242/242, wasm
clean, warnings unchanged.

**Why.** All three scenes use these identically — they were never terrain code, space-band code or globe
code. They sat in `#[cfg(target_arch = "wasm32")] mod app` only because the scene structs do, which put
shared scaffolding out of reach of every native build and made "which of these 5,000 lines is actually
scene-specific?" unanswerable without reading them. What is left in `mod app` after this is the part
that genuinely is per-scene: the scene structs, and the pipeline builders that each name a specific
shader and bind-group layout. **`Camera` is the one that matters next** — the realignment gives every
scene a camera accessor so the resolution controller (docs/49) can ask what is in view without knowing
which scene it is looking at, and that needs one `Camera` type in one place.

**Found while doing it: a charter violation, logged not fixed (docs/46 ledger row 13).** "What colour
does matter at temperature T glow?" has TWO answers — `emission::incandescence` (docs/20, natively
tested, premultiplied `[r,g,b]`) and a second copy inside `mod app` for the space band (returns
`[r,g,b,intensity]`). They agree only on the 800 K threshold: one ramps `(T−800)/2200` with blue from
2600 K, the other `(T−800)/2400` saturating at 3200 K with blue past `x>0.55`. At 2000 K that is
`[0.545, 0.297, 0]` versus `[1.0, 0.5, 0.0]×0.6`. NOT unified here: collapsing them changes what the
space band looks like, which deserves its own rig verification rather than riding along in a
mechanical lift.

**Verified.** 242/242 native + 18 skipped, wasm check + `wasm-pack` clean, warnings unchanged (6).
**All three scenes rig-watched** with a new `web/rig/all_scenes.mjs` — terrain (hills, iron probe +
shadow, water), birth (Earth as a particle aggregate, sun-lit terminator, Theia inbound) and Terra
(globe with real continents/biomes), zero page errors, at the rebuilt wasm (`build 20260720.212820`).
A render-scaffolding change is the one place a single-scene check is worthless, since all three draw
through it via different pipelines.

**Method note — the guard corrected me twice.** The rig's first "is it blank?" metric counted distinct
32-bit words at sampled PNG offsets; it returned ~`bytes/997` every time, i.e. it counted its own
samples and could never fail. Replaced with the compressed size of a canvas-only crop. Then the FLOOR
was wrong too: I used a corner of the terra scene as the flat control and asserted the margin was "two
orders of magnitude" — measured, it was **39,992 B vs 64,003 B, only 1.6×**, because the crop overlapped
the globe. The control is now a blank page cropped identically: **1,883 B against 64–137 kB real
renders**, a 34–73× margin. Both errors were the same shape, and the shape is the point: a check that
cannot fail reports green forever.

## 2026-07-20 — the GPU particle CONTAINER lifted out of `mod app` (docs/33)

**What.** `GpuParticles` — the granular GPU container (storage buffer of grains stepped by
`particle_step.wgsl`, rendered from the same buffer) — is now `crate::gpu_particles`, a scene-agnostic
module compiled on every target, instead of 351 lines inside `#[cfg(target_arch = "wasm32")] mod app`
next to the terrain `Engine`. It brought its own configuration with it: `GRID_TABLE_SIZE`,
`GRID_BUCKET_K` and `MAX_PARTICLES` were scene constants describing the container, and are now the
container's. lib.rs 6,031 → 5,684. 242 tests (was 240), wasm clean.

**Why.** Two containers cannot be unified while only one of them compiles in a given build. This is the
convergence step of docs/33, and the sibling of the `gpu_sph` lift earlier the same day — the same single
`Rc<Cell<bool>>` in a `map_async` callback was the only thing here requiring wasm, too. Nothing about
this code is scene-specific (`GpuProbe` was already a second consumer) or wasm-specific: wgpu's types
exist without a backend, so it type-checks natively; running it still needs a browser. **The solvers stay
specialized** — stiff granular contacts and SPH are genuinely different physics, which docs/46 §1
sanctions. It is the duplicated CONTAINER that is the violation, and it is now one module away from
`gpu_sph` in the same build.

**It exposed another unguarded shader mirror.** `dispatch` turned a thread count into a workgroup count
with a bare literal `64`, mirroring `@workgroup_size(64)` on all six compute entry points with nothing
checking it. Raise the shader's size and the host under-dispatches: a TAIL OF GRAINS SILENTLY NEVER
STEPS — physics that quietly stops for some matter, with no error anywhere. Named `WORKGROUP` and pinned
by test; the test also asserts it parsed a non-zero number of entry points and that every `@compute` has
a size, so it cannot pass vacuously.

**Verified.** Both new guards proven able to fail: the workgroup test goes RED when one entry point is
changed to `@workgroup_size(128)` (restored after). 242/242 native + 18 skipped, `cargo check
--target wasm32-unknown-unknown` clean, `wasm-pack` clean, warning count unchanged (6). **Rig-watched
with a purpose-built rig** (`web/rig/debris_container.mjs` — a static terrain shot barely touches the
container, so it could not have caught a broken lift): fire a meteor, and debris goes 0 → **3,516** on
impact (append), then falls monotonically 3,516 → 3,399 → 3,222 → **2,542** over 22 s as grains settle
and de-resolve. That is append → step → expand → readback → de-resolution, the whole container lifecycle,
through the lifted module. Screenshots show the resolved voxel patch with individual grains and ejecta
streaks; probe and water intact. Build stamp checked against the rebuild (`20260720.205231`), per the
stale-wasm trap recorded below.

## 2026-07-20 — the GPU host code was never wasm-only: one line hid 700 lines from the suite

**What.** `gpu_sph.rs` compiles on **every** target now, not just wasm, and its three shader-facing
`#[repr(C)]` mirrors are pinned to `sph_step.wgsl` by in-crate tests (240 total, was 236). The single
thing that had required wasm was one `Rc<Cell<bool>>` in a `map_async` callback: wgpu bounds that
callback by `WasmNotSend`, a no-op on wasm but plain `Send` everywhere else. Replacing it with
`Arc<AtomicBool>` (Release/Acquire — the flag publishes a completed mapping that `take_readback` then
reads through `get_mapped_range`) removed the entire reason for the `#[cfg(target_arch = "wasm32")]`.

**Why it matters.** CLAUDE.md rule 3 recorded the consequence as a fact of life — "`gpu_sph.rs` has **no
in-crate tests**" — and docs/33 called it "0 in-crate tests **by design**". Neither was design. It was an
accident of one line, and it put ~700 lines of shipping GPU host code where native `cargo check` and
`cargo test` never compiled them. That is the same trap that once shipped a non-compiling commit claiming
181 passing tests. `gpu_layout.rs`'s header already stated the principle for the POD types it rescued
from `mod app` — *"nothing but their location was ever keeping them there"* — and it turns out to hold
for the wgpu host code too, which is the premise the container-unification step of the realignment rests
on: two containers cannot be unified while only one of them compiles in a given build.

**It immediately found a real drift.** `sph_step.wgsl`'s `Params` declares `omega` at byte 36 — a
rigid-rotation rate whose centrifugal term `ω²·(x,y,0)` the shader applies in `cs_relax` (`:253`) so a
body relaxes to its OBLATE equilibrium. The Rust mirror called that same slot `_p0` and treated it as
padding. **Offsets and sizes matched**, so any size/stride check passed; only a NAME-level comparison
sees it. Not wrong physics today (the host hardcoded 0.0, and ω=0 is exactly the non-rotating relaxation
intended) but a live latent hazard — reuse that "padding" as scratch and the body silently spins — and a
capability the host could not reach. Renamed to `omega` and documented; zero bytes changed.

**Verified.** Guard written RED first: the layout test would not compile against `_p0`, which is the
detection working (the `offsets!` macro takes field identifiers, so a Rust-side rename breaks the build
and a shader-side rename breaks the assert — both directions covered). Then green. Full native suite
**240/240 + 18 skipped**, `cargo check --target wasm32-unknown-unknown` clean, `wasm-pack` build clean.
Rig-watched on the 5060 Ti at the rebuilt wasm (`build 20260720.193215`): the birth-of-the-Moon scene
renders Earth as a particle aggregate with the sun-lit terminator and Theia inbound, and the terrain
reference scene renders hills + iron probe + shadow + water. **Caught mid-check:** the first rig run
reported green against a vite server started BEFORE the wasm rebuild — the wasm URL is cache-busted with
a build stamp vite computes at startup, so it served the OLD bytes. Restarted vite and re-ran; the
verification above is the fresh build. That trap is now documented in `rigshot.sh` and the rig README.

**One parser, not two.** The WGSL↔Rust offset checker moved out of `gpu_layout`'s test module into
`wgsl_layout.rs` (test-only) and both shaders' guards use it. Copying a parser is how one question
acquires two answers (docs/46, Law 2).

**Rig ergonomics (Robin's ask).** Rigs hardcoded whichever port their session used — 13 different dead
ones — and 30 of them wrote into a long-gone session's scratchpad directory. `PORT` (default 5173) and
`OUT` (default `/tmp/rigshot`) now come from `rigshot.sh`; 56 rigs rewritten, all 61 parse, previously
broken ones run with no env set. `birth_shot.mjs` defaulted to the PUBLIC site, so a bare run
screenshotted production and looked like a verified local change — it defaults to local now. **Robin's
correction, recorded in `web/rig/README.md`:** these rigs are one-off instruments built to choose a path
or fuel a doc, **not** a test suite — do not assume any of them is still relevant or valid, and a green
rig is not evidence. The README had also been recommending `xvfb-run`, the trap rule 4 exists to kill.

## 2026-07-20 — headless GPU rig verification WORKS (the linchpin) — real WebGPU renders captured

**What.** Solved headless visual verification — the tool that was missing, and the reason "unification"
kept being claimed without proof. `scripts/start-render-xorg.sh` + `scripts/rigshot.sh` capture a real
composited WebGPU render on the RTX 5060 Ti, headless. Verified: the terrain scene (green hills, the iron
probe + its shadow, water) and Terra (Earth globe, real continents/biomes) both rendered correctly.

**The two things it took, neither obvious:**
1. **A real GPU-backed X server.** `xvfb` is software — the GPU renders but the software compositor cannot
   read back the GPU swapchain, so `page.screenshot()` returns the DOM HUD over a BLANK canvas (the trap
   that made prior sessions believe headless WebGPU "can't composite"). A headless `Xorg` on the 5060 Ti
   (`PCI:2:0:0`, `AllowEmptyInitialConfiguration`, `-ac`) composites in hardware and screenshots capture
   the render.
2. **Match WebGPU to the compositor GPU.** Dawn defaulted to the 2070; presenting a 2070 render on the
   5060 X server threw `VK_ERROR_DEVICE_LOST`. `MESA_VK_DEVICE_SELECT=10de:2d04` (the Mesa device-select
   layer works for NVIDIA too) forces WebGPU onto the 5060 — adapter then reports `blackwell` and it works.

**Why it matters.** Every visual claim is now verifiable, headless, on the real GPU. The Laws require
rig-watching visual claims; until now I could not, so the scene-level realignment was unverifiable. It is
not any more. CLAUDE.md rule 4 updated (the old `xvfb` instruction was the trap).

## 2026-07-20 — the Analytic → Resolved hand-off as ONE central system, wired (docs/49)

**What.** `resolution::ResolutionField` — the single system that makes the hand-off an inherent engine
property, not per-scene wiring. A scene registers active physics as analytic `Effect`s; one `update()` per
frame propagates them by cheap math off-camera and materialises each the frame it enters view, through the
SHARED matter path. Wired into the terrain `Engine`. +4 tests (236 total), wasm clean.

**The correction that shaped it (Robin).** My first cut emitted opaque `ResolutionEvent`s for a per-scene
"backend adapter" to apply — which ENTRENCHES the forked particle containers (docs/32 §4) it should be
unifying. The charter is one particle system, one materialisation, different scales; the forks are the
violation, not a fact to design around. Rebuilt to materialise straight through the shared `MatterSim` —
no adapter. A scene on a different container is one that has not yet converged (docs/33), not a reason for
a second path.

**The other correction, from a failing test.** `materialize_region` EXCAVATES world voxels; an ejecta blob
in mid-air has none, so it made nothing. Robin's Moon example is CARRIED matter arriving — a deposit, not
an excavation. Added `MatterSim::spawn_region` (deposit carried matter as grains) as the shared primitive
for in-flight effects.

**Verified.** The Moon lifecycle end to end, native: an effect starts off-camera, propagates BALLISTICALLY
with ZERO particles created, and the frame it enters view spawns grains via the shared path; an effect that
never enters view is never simulated but is still TRACKED (existence is not gated by the camera). Wired
into `Engine::render` as one `update()` call + `register_effect`; wasm clean.

**Open (docs/49 §5):** no effect SOURCE feeds it yet (live scene unchanged); the other two scenes get the
identical call once they converge on shared matter (docs/33); grain size reaches the CPU store only once
the CPU `Particle` carries a radius.

## 2026-07-20 — resolution controller, THREE modes: math off-camera, simulate + render in view (docs/49)

**What.** Refined the controller (same day it landed) from a two-state resolve/bulk decision to THREE
regimes, per Robin: existence is the physics'; the camera chooses the REPRESENTATION — cheap MATH for
active physics that is not visible, particle SIMULATION + render for active physics in view. `ACTIVE ×
IN-VIEW → {Bulk, Analytic, Resolved}` (`resolution::ResolutionMode`). Still 233 tests (6 controller tests
rewritten), wasm clean.

**The model.** Bulk = no active physics (rendered at camera LOD). Analytic = active but off-camera:
compute the effect with math and PROPAGATE it (docs/28's giant-impact ejection is exactly this), no
particles. Resolved = active AND in view: simulate + render, at the finer of camera and physics
granularity. The Moon slamming the far side of the planet is Analytic (energy known); its ejecta flips to
Resolved the frame it arcs into view — regions are re-queried every frame, so "render the effects as they
come into view" is automatic.

**It also CORRECTED the first cut.** The two-state version resolved for camera-closeness alone, which
would simulate undisturbed static ground just because you walked up to it. Wrong: simulation is for ACTIVE
physics that is visible; static ground stays Bulk (rendered finely). The invariant sharpens — active
physics off-camera is never Bulk, it is at least Analytic (computed): the camera changes the
representation, never whether the physics is true (test: a far-side impact at 6,000 km is Analytic).

**Still not wired** (docs/49 §5) — decision policy only; nothing calls `decide()` to compute/materialize
yet. The Analytic→Resolved hand-off (materialize an incoming analytic effect as it enters view) is the
crux of the wiring and maps onto the existing docs/28 analytic ejection + docs/39 particalization.

## (superseded same day) the core resolution controller: camera drives granularity, necessity drives existence (docs/49)

**What.** `crate::resolution::ResolutionController` — the decision policy Robin named a default core engine
feature: one controller every scene holds, deciding whether matter resolves into particles and how fine.
New docs/49. +6 tests (233 total, wasm clean).

**The two axes and the one rule.** CAMERA drives GRANULARITY (a grain finer than one subtending the
angular threshold at the camera distance is sub-pixel — `camera_grain_radius = distance·angular_res`,
linear per docs/13). NECESSITY drives EXISTENCE (the admission test; an unwatched wheel still sinks).
They compose, and **the camera may only REFINE, never gate**: `resolve = necessity ∨ camera-close`,
`grain = finer_of(camera, physics)`. Letting the camera gate existence — so looking away changes what is
true — is the charter violation this exists to prevent (docs/44 §1, docs/30).

**Verified — the load-bearing test.** `necessity_resolves_even_when_the_camera_is_infinitely_far`: a
sinking wheel 100 km from the camera STILL resolves, at the 1 cm physics granularity, not the coarse
camera grain. Plus: the null case (far + unnecessary ⇒ resolve nothing, exactly free); camera-only visual
resolution that refines with proximity; composition = the finer of the two; granularity clamped
[floor, bulk]. `angular_resolution` is the one legitimate fidelity dial (a declared viewing tolerance,
like render resolution — not a physics fudge).

**NOT wired (docs/49 §5).** This is the policy; nothing calls `decide()` to materialize/demote yet. Two
honest blockers for a VISIBLE demo: the scene structs are in `#[cfg(wasm32)] mod app` (not natively
testable — rig can't composite WebGPU here), and the null case is correct-but-invisible (a probe on basalt
resolves nothing), so seeing it work needs a soft surface under load (the parked regolith) plus the
voxel→field demotion trigger (docs/47 step 1b). Landed as the verified core; wiring sequenced behind those.

## 2026-07-20 — deterministic scatter: built, MEASURED 2–12× WORSE, reverted (docs/47)

**What.** Implemented the full deterministic-scatter design for the multi-level gather cost — fixed-point
atomic accumulation (integer add is associative ⇒ order-independent, so `cs_grid_sort` dropped), each pair
visited once from the finer grain and written to both. **It was 2×–12× slower than the gather** and is
reverted; `main` keeps the gather.

**The numbers (RTX 5060 Ti, N=60k):** uniform 5.5→13 ms (2.4× worse), 3 levels 16→198 ms (12× worse),
5 levels 117→513 ms (4.4× worse). Correct and deterministic — D0 bit-identical, G0 cross-level contact
passes, scene suite 30 PASS / 1 pre-existing (scene D repose). It works; it is just slow.

**Why — atomic contention, which the design (mine) failed to price.** Many fine grains `atomicAdd` into
one big grain's accumulator slots and serialize, and every contact pays ~26 atomic ops (13 slots × 2
grains) versus the gather's register accumulation. So even the UNIFORM case — no wide ratios at all — lost
2.4×. The gather's "wasted" scan of fine cells is CHEAPER than scatter's atomic traffic for this workload.
This is the value of the ethos: the design reasoned scatter was O(contacts) and cheaper; the machine said
otherwise, and the measurement is the deliverable.

**Method note worth keeping:** the force-magnitude readback (`GPU_VERIFY_FORCEMAG`) measured the
fixed-point scales from real data (force ≤2.1e4, tensors <1, sv_nbr ≤8.5e2) rather than guessing them —
that part was right, and the scales worked (scene I energy monotonicity held). The flaw was in the cost
model, not the numerics.

**Left open:** the 21× multi-level gather cost is NOT fixed. Single-scale-per-frame (the camera-descent
common case) is cheap and unaffected. The code is preserved on the pushed `archive/deterministic-scatter` tag
as an evidence dead-end (do not merge); docs/47 records the remaining options (accept it / coarse summary /
measured hybrid).

## 2026-07-20 — the quasi-static admission law: a car on basalt resolves exactly zero particles (docs/44)

**What.** New `resolution.rs` — the quasi-static admission test docs/44 §4b specifies and its §8 status
table lists as "does not exist". Given a contact pressure `p` over a patch of radius `a`, `resolved_depth`
returns the depth `z*` to which the load still reaches the material's yield — the region that must be
resolved into particles — and **0 when the surface pressure is below yield**, which is the whole point:
the test's main job is to say *no*.

**Why it is the vehicle unlock.** docs/44 §3: everywhere the material provably cannot move, the cheap
bulk model is not an approximation, it is the correct answer. So a 1500 kg car on basalt (p ≈ 184 kPa,
yield ≥ 10 MPa) resolves **nothing** — exactly, not nearly — while the same car on loose sand resolves
0.41 m deep. The footprint is small because the physics says so, not because a constant capped it.

**Closed form, not iteration.** `σ_z(z) = p·[1 − (1+(a/z)²)^(−3/2)]` is monotone in z, so the root
`σ_z(z*) = σ_yield` inverts exactly: `(a/z*)² = (1−yield/p)^(−2/3) − 1`. Verified self-consistent (the
Boussinesq stress at the returned depth equals the yield it was solved for).

**Honesty flags carried from the doc.** Boussinesq is an elastic-half-space result and granular media are
not elastic half-spaces; it is used ONLY as a conservative sizing *envelope*, never as a force law (forces
stay `granular::contact_accel` + `terrain_contact_resolve`). Per docs/44 §5 the bias is toward resolving:
`admission_depth` expands `z*` by one patch radius, because under-resolving loses physics silently while
over-resolving only costs frame time.

**Verified.** 227/227 (+4), wasm clean. Pinned to docs/44 §4b's worked table to the millimetre: basalt 0,
regolith 0.096 m, sand 0.409 m. The null case is asserted as EXACTLY zero, since it is the cheap half of
the whole idea.

**Open — this is the LAW, not the wired policy.** Nothing calls it. The full resolution policy is docs/44
§9's five steps; this is §9.3's law only. Wiring it (a resting load materializes the ground under its
patch when `admission_depth > 0`) is the next visible step and touches the terrain scene + GPU. Deploying
today ships the tested law but changes no live behaviour — deliberately, since a visual scene change
cannot be rig-verified in this environment (WebGPU does not composite headlessly here).

## 2026-07-20 — the hierarchical grid on the GPU: correct at every scale, and measured to be slow

**What.** `particle_step.wgsl` gained a hierarchical spatial hash — `cell_size(level) = base_cell·2^level`,
level folded into the hash key, one table. Insert at the grain's own level; the force GATHER walks every
populated level. `Params` gained `base_cell`/`max_level` (reusing the reserved `_hp1`/`_hp2` slots, so NO
struct-size change — the layout guards confirm it). `gpu-verify` gained scene **G0** (boulder vs pebble,
3 levels apart) and a **production-N mixed-granularity BENCH**.

**Why plumbing became capability here.** With `max_level = 0` the level walk collapses to the old ±1 scan
and the output is **bit-identical** to the flat grid (verified end-to-end, only possible because
determinism landed first). Above 0, grains of different size find each other for the first time.

**The measurement, which changed the conclusion.** I was about to call this "mixed granularity works". The
bench says: correct, but the multi-level GATHER is expensive, and the cost is inherent, not a bug.
Fine-dominated distribution (half the grains at each successive coarser level), RTX 5060 Ti, 24 reps,
per-frame GPU time (SUBSTEPS batched into one encoder, the engine's pattern):

| N | uniform (max_level 0) | 3 levels | 5 levels |
|---|---|---|---|
| 10,000 | 2.6 ms | 7.3 ms | 49 ms |
| 60,000 | 5.5 ms | 16.4 ms | **117 ms** |

Uniform matches the pre-hierarchy grid (~0.09 µs/particle at 60k). Five levels is **~21× slower**.

**The cause, understood.** In a gather each grain finds its own neighbours, so a BIG grain must scan the
FINE level to see its many small neighbours — `(r_big/r_fine)³` cells, most of them empty or inside the
big grain. That is intrinsic to gather + wide size ratio. The cheaper route is symmetric SCATTER (compute
each pair once from the fine grain, write force to both), which lets a big grain scan only its own level
and coarser — the O(1)-per-pair cost `grid::pairs_within` achieves on the CPU. **But scatter needs float
`atomicAdd` into the force buffer, whose order is race-decided — reintroducing exactly the nondeterminism
fixed hours ago.** Deterministic scatter is possible (per-cell reduction, or sort-then-segment) but is a
real design task, not a patch.

**Status, stated honestly.** Single-scale-per-frame (max_level low) is production-ready and free. Multi-level is CORRECT (G0) and
now MEASURABLE, but too slow for wide size ratios until the gather is replaced. It ships behind
`max_level = 0` (every live scene), so nothing in production pays the cost today. The next step is the
deterministic-scatter design, scoped by these numbers rather than guessed.

**Verified.** Engine 223/223; wasm clean; `gpu-verify` D0 + G0 pass, uniform scenes bit-identical to the
flat grid, run-to-run bit-identical; shader runs on the RTX 5060 Ti. G0 confirmed to have teeth (setting
`max_level = 0` makes the cross-level contact vanish and the scene fail).

## 2026-07-20 — GPU determinism: the spatial hash was summing forces in race order

**What.** New `cs_grid_sort` pass puts every hash bucket in a canonical (particle-index) order between
`cs_grid_insert` and `cs_forces`, in BOTH the engine and `gpu-verify`. `gpu-verify` gains scene **D0**,
which runs one input twice and compares — the check that gates every other tolerance in the harness.

**The cause, confirmed rather than assumed.** `cs_grid_insert` takes its slot from `atomicAdd`, so a
bucket holds the same SET of particles every run but in whatever ORDER the threads won the race.
`cs_forces` then sums contact forces in that order, and float addition is not associative. Identical
input therefore produced different output. Reproduced under control before touching anything: **7 of 174
grains diverged, worst 8.3e-5 m after 40 frames** — the seed that amplified into the ~6% spread measured
yesterday on scene E (33.1 / 33.5 / 35.1 m across three runs of identical code).

**Why it mattered more than a cosmetic wobble.** Scene I is the FUDGE DETECTOR, and its tolerance was
**wider than its own reproducibility**. Any regression smaller than the drift was invisible, and — as the
per-particle-radius change demonstrated the day before — a real change could not be distinguished from
noise. Every margin in the harness was unfalsifiable.

**Verified.**
- D0: **0/174 grains differ, worst 0.0 m** — bit-exact.
- **The FULL SUITE is now bit-identical across two runs** (diffed end to end). It was not before.
- Scene D (repose) still fails, on this branch and on `main` alike — pre-existing, unrelated, measured on
  both rather than recalled.
- Engine 223/223, wasm clean, shader confirmed compiling on the RTX 5060 Ti.

**Residual, and empirically covered rather than argued away.** If a cell OVERFLOWS `bucket_k` (16), which
particles won slots is still race-decided, so sorting cannot canonicalise the set. `grid_count` keeps the
true unclamped count, so it is detectable. It is not occurring anywhere in the suite today — that is what
a bit-identical full-suite diff demonstrates, since an overflow race would show up as exactly the
nondeterminism D0 tests for.

**Cost, flagged and deliberately NOT quantified here.** `cs_grid_sort` dispatches over the whole table
every substep — the same shape as `cs_grid_clear`, which was measured at ~0.52 ms/frame and is queue item
3. A similar fixed cost should be expected, but I am not quoting a number I have not measured
([[use-gpu-perf-skill]]). The mitigation is shared with item 3: touch only occupied cells (epoch/
generation tags), which removes the fixed dispatch from both passes at once.

## 2026-07-20 — per-particle radius on the GPU, and the harness that cannot tell if it mattered (docs/47 §1)

**What.** `Particle` grows to 80 bytes with a per-particle `radius` (plus a padded 5th row reserved for a
cached grid level). The shader reads THIS grain's radius everywhere a global grain size was assumed:
contact `touch = ri + rj`, headroom `length(dj) − (ri + rj)`, terrain penetration, drag cross-section,
and the resting test. `P.part_half` and `P.c_radius` — two constants that were both 0.5 and described the
same physical quantity — no longer drive per-grain behaviour.

**Plumbing, not capability.** Every grain is still given the same radius by the CPU, so mixed sizes are
not yet enabled; the hierarchical grid (`crate::grid`, landed, not yet mirrored in WGSL) is what makes
them correct, because a flat grid's ±1-cell invariant breaks the moment radii differ.

**Verified — and the interesting part is what could NOT be verified.**
- Both layout guards passed after the growth, which is the whole point of having landed them first: the
  80-byte struct is confirmed field-for-field against the shader in the engine AND in `gpu-verify`.
- Engine 223/223, gpu-verify 2/2, wasm clean.
- **The shader really compiles and runs** — `cargo build` does NOT validate WGSL (it is compiled at
  device creation), so this was checked by running `gpu-verify` on the RTX 5060 Ti.
- `gpu-verify`: **1 scene fails, and `main` fails exactly the same one** (scene D, repose — the
  pre-existing spherical-grain rolling-resistance deficiency). Measured on both branches rather than
  assumed from memory.

**What the harness could not answer.** The numeric diff between `main` and this change is real but
**smaller than the harness's own run-to-run noise**. Same code, same card, two runs: scene E spread
33.5 → 35.1 m, while baseline→change moved it 33.1 → 33.5 m. Scene I (the FUDGE DETECTOR) drifts
−6622 / −6807 / −6798 across runs of identical code. So the honest claim is **"no new failures and no
difference exceeding the noise floor"** — NOT "behaviour identical", which this harness cannot establish.

That is queue item 1 (determinism) blocking a real verification decision for the first time, exactly as
it warned. Free data for item 2 while we are here: **scene E spread varies ~6% (33.1 / 33.5 / 35.1 m)
across three runs of identical code on one card.** Until that floor is fixed, any change of this size is
unfalsifiable on the GPU side.

## 2026-07-20 — the layout guard that could not fail, and the one that can (docs/47 Hazard 0)

**What.** `GpuParticle`/`GpuStepParams` moved out of `#[cfg(target_arch = "wasm32")] mod app` into a new
natively-compiled `gpu_layout` module, and BOTH Rust mirrors (engine + `tools/gpu-verify`) are now pinned
to `shaders/particle_step.wgsl` by **byte offset**. 223 tests, gpu-verify green, wasm clean.

**Why the move.** The mirror that actually SHIPS lived inside a module native `cargo check`/`cargo test`
do not compile at all — so the production layout was verified by nothing but a human reading two files
side by side. Nothing kept it there but its location: it is plain POD, and `bytemuck` is an ungated
dependency.

**The part worth recording: my first guard was fake, and it passed.** It compared the WGSL field list
against a HARDCODED array and never read the Rust struct. Pinning the shader to a literal proves
nothing — reorder two Rust fields and it stays green. I only found it by deliberately swapping
`vel`/`resting` to check the guard had teeth; it did not. **The same defect had already shipped in #29**
for `gpu-verify`. Both are now rewritten around `std::mem::offset_of!`, so the assertion is tied to the
real layout, and both were re-verified by swapping fields and watching them fail.

A layout guard that passes while the layout drifts is worse than no guard: it converts an unchecked risk
into a believed-checked one. Each file now also carries a `the_guard_detects_a_reordered_struct` test, so
the ability to fail is itself asserted rather than assumed.

**Verified.** Engine 223/223; gpu-verify 2/2; wasm clean; both guards confirmed failing on a swapped
field pair and passing again on revert. The WGSL parser splits on COMMAS, not lines — the shader declares
`_hp1 : f32, _hp2 : f32,` on one line and a line-based parser silently drops the second, in exactly the
padding region the struct will grow into.

**Open.** Both mirrors are now bound, which was the prerequisite. Growing the struct to 80 bytes for
per-particle radius (docs/47 item 3) is next, and the guards will now fail loudly if the three
declarations disagree.

## 2026-07-20 — binding a repr(C) mirror to the shader that actually reads the bytes (docs/47 Hazard 0)

**What.** `tools/gpu-verify` now has a test that parses `shaders/particle_step.wgsl` and asserts its
`#[repr(C)] Particle` matches the shader's `struct Particle` field-for-field, in order, plus a 64-byte
stride check. Partial: this binds ONE of the two Rust mirrors.

**Why.** Per-particle radius (docs/47 item 3) grows the particle struct from 64 to 80 bytes, and that
layout is declared three times with disjoint coverage — `GpuParticle` inside `#[cfg(wasm32)] mod app`
(native `cargo test` never compiles it), `gpu-verify`'s standalone replica (native only), and the WGSL
(the runtime authority, checked by neither). A change can pass the native suite AND gpu-verify and still
be wrong in the browser. `cargo check --target wasm32-unknown-unknown` does not close it: rustc never
sees the shader, so field ORDER drifts silently. **This has already fired** — `gpu-verify`'s own comment
records `drag_cd` arriving as 0.0 from a drifted mirror, drag quietly a no-op.

**A plan correction, found by reading the file rather than reasoning about it.** The version merged in
#28 said to delete gpu-verify's replica and import the engine's declaration. Its Cargo.toml says why that
is wrong: gpu-verify is deliberately NOT a workspace member, carrying its own `[workspace]` table so its
native Vulkan `wgpu` build cannot leak into the engine's WebGPU-only wasm build via cargo feature
unification. So two mirrors are PERMANENT — which is safe precisely because each is pinned to the same
authority. Pinned to one shader, they cannot drift from each other.

**Verified.** The test passes; and it was confirmed to have teeth by swapping `vel`/`resting` in the
mirror list, which fails it, then reverting. gpu-verify's suite green.

**Open — the plan is NOT finished.** Still to do: move `GpuParticle`/`GpuStepParams` out of
`#[cfg(wasm32)] mod app` into a natively-compiled module so the PRODUCTION mirror is under `cargo test`
at all, then give it the same shader cross-check. Only after both mirrors are bound should the struct
grow to 80 bytes. The engine-side mirror — the one that actually ships — remains unbound today.

## 2026-07-19 — the axle: a wheel that spins without the engine knowing what rotation is (docs/47 §2)

**What.** New `crate::axle` — the revolute joint docs/47 §3 specified, as a constraint rather than a
spring. `axle::resolve` per substep: (1) a velocity-decoupled position projection putting the hub back on
its anchor, (2) a COM-velocity match returned as an impulse, (3) an angular split preserving spin about
the axle axis exactly and refusing everything else. 5 tests; 211 total, wasm clean.

**Why a constraint.** `Bond` is a distance spring, and a penalty joint stiff enough to hold a wheel on is
stiff enough to launch it — the same mechanism as the terrain settling storm, which went away by moving
from a penalty to a constraint. The axle is the same shape as `granular::terrain_contact_resolve`.

**The piece §3 left implicit, and it carries the whole argument:** the wheel's angular velocity is
recovered from the particles' LINEAR momenta alone, `ω = I⁻¹L` over the cloud. That is the mass-weighted
least-squares rigid rotation, which is *why* the constraint is provably non-injecting — subtracting a
least-squares projection can only reduce the residual, never grow it. No orientation, angular velocity or
inertia tensor is stored anywhere; §3's claim that torque emerges from forces holds in code.

**Verified.**
- `a_freely_spinning_wheel_is_left_completely_alone` — the test an axle has to pass. A compliant wheel
  comes back bit-identical, and its spin is recovered as exactly the 37 rad/s it was given. A joint that
  bled spin here would look like bearing friction while being a numerical artifact, and would be
  indistinguishable from the DECLARED bearing-friction model docs/47 §4 owes a derivation for.
- `wobble_is_refused_the_axle_spin_survives_and_the_reaction_is_reported` — a 9 rad/s tumble about X is
  removed while 25 rad/s about Z survives untouched; the reaction opposes the wobble and is exactly zero
  about the free axis.
- `the_hub_is_pulled_back_to_its_anchor_injecting_no_energy` · `the_axle_never_increases_energy` (four
  perturbed cases: drift, tumble and pure deformation at once) · `a_force_couple_spins_the_wheel_and_the_
  axle_lets_it` — zero net force, torques adding, and the axle passes the drive torque through.

**What it deliberately does NOT do: rigidify the wheel.** Only the best-fit rigid rotation is touched, so
deformation passes through — the reason a tyre is rubber and can spread a contact patch.

**Open.** Nothing calls it: there is no chassis to bolt it to until docs/47 item 4. Reactions are
returned, not applied, so whoever wires it must hand the negatives to the chassis or the joint creates
momentum.

## 2026-07-19 — one answer to "where is the ground", so a patch can de-resolve (docs/47 step 1a)

**What.** `World::ground_top_voxel` is now the single authoritative ground query: it returns the voxel
top while a column is resolved and keeps returning the SAME top after that column is demoted to the T0
field. The GPU grain heightfield, the CPU bilinear contact surface and the rendered bulk cap all read it
(the cap via `displacement_at`). A `demoted: Vec<bool>` mask disambiguates "baked into the field" from
"excavated to nothing". +4 tests (203 total, wasm clean).

**Why.** docs/47 §5 called voxel→field demotion "not new machinery" because `demote_column_to_field` and
`column_is_bakeable` already exist, tested — with **zero non-test callers**. That was true of the
function and false of everything around it. The engine held **three different answers to one question**:
the GPU heightfield read raw `surface_top_voxel`, the bulk cap read raw `terrain_height` ignoring
`displacement` entirely, and probe contact read `bulk_height`. So simply calling demotion would have
dropped every grain resting on that column through the floor, and drawn the de-resolved crater as
untouched ground — the render disagreeing with the physics, the one direction this engine never allows.

**The useful discovery: demotion needs no sub-voxel heightfield.** The bake preserves the surface
exactly, and that surface is already voxel-quantised (`top − 0.5`), so the field hands back the
*identical integer top*. The GPU's `array<i32>` is untouched and demotion stays cleanly separate from
the deferred f32-surface refactor (docs/45's `SLOPE_QUANTUM_M` IOU). I had started down the opposite
path — continuously baking the field to track the voxels — and abandoned it on noticing it would snap
the *smooth* procedural field onto the voxel quantisation at startup, degrading the higher-fidelity
representation by up to 1 m. The field records DEFORMATION, not rounding.

**Verified.**
- `ground_top_survives_demotion_exactly` — over five columns, the top before demotion equals the top
  after, exactly, once the voxels are gone.
- `an_excavated_column_has_no_ground_but_a_demoted_one_does` — the ambiguity the mask exists for; a zero
  displacement would otherwise pop dug-out ground back to pristine relief.
- `putting_matter_back_re_resolves_a_demoted_column` — a de-resolving grain hands authority back to the
  voxels instead of the column answering from a stale bake.
- `the_bulk_cap_renders_a_de_resolved_crater` — field-blind cap vs field-aware cap over a baked 6 m pit;
  pins render/physics agreement, which would otherwise fail silently.
- 203/203 native, `cargo check --target wasm32-unknown-unknown` clean.

**Open, and stated plainly: NOTHING TRIGGERS DEMOTION YET.** This makes it safe, not active — step 1b is
the quiescence trigger. Two known obstacles for it: `patch_resolved` is a single bool for the whole 96 m
patch while demotion is per-column (they do not compose), and `bulk_height` still returns pure procedural
relief for a column dug but not demoted, so the field/voxel seam is consistent only because
`patch_resolved` gates which of the two is asked. docs/46 ledger row 6 narrowed, not closed.

## 2026-07-19 — terrain learned the half of Mohr–Coulomb the grains always had (docs/45)

**What.** Terrain slope stability now carries the **friction term**. `granular::face_stable` is the law —
a face stands if friction holds the slope (`drop ≤ μ·r + quantum`) OR cohesion holds the bank
(`run ≤ c/ρg`) — and `matter::materialize_steep_terrain` applies it per voxel against every neighbour out
to 8 cells, iterating to a fixpoint. `steep_drop = 3` is retired. +7 tests (199 total, wasm clean).

**Why.** `τ = c + σ·tan φ`, and terrain implemented only `c`. The φ half was hidden behind a constant that
tolerated a **72° face for every material** while gravel fails above 40°. With a grass skin on basalt that
never showed, because basalt's `h_crit ≈ 510 m` holds anything this world can build; a cohesionless
horizon has `h_crit = 0` and the missing term becomes load-bearing instantly. The datum was never
missing — `friction_coefficient` is in `data/materials.json` for every material and the grain side has
read it since docs/23. Ground and grain were answering the same question two ways, which is the thing
docs/46 exists to forbid.

**Three corrections the design doc did not have, each found by measuring:**

1. **The φ term alone does not converge; the removal TARGET was the real bug.** The old rule cut a failing
   face down to its lowest neighbour, which moves a cliff rather than relieving it — the column behind
   becomes the new face at nearly the same height. Measured on a cohesionless horizon: **106, 148, 214,
   285, 339, 387, 433, 468, 504, 542, 577, 622 grains per pass — monotonically increasing** over 12
   passes, 13-voxel face still standing. Cutting to the *stable* height instead grows a talus ramp that
   climbs one column per pass and stops at the plateau.
2. **Cohesion must judge the material's own bank, not the drop.** A 1 m grass veneer over basalt on a 2 m
   step is not a 2 m grass bank. Judging it against the full drop **shed 470 grains from a pristine world
   nothing had touched** — every hillside steeper than the skin is thin trips it. Cohesion now uses the
   contiguous same-material run; friction still uses the drop, because slope is a property of the surface.
3. **Faces fail from the base.** Stopping the walk at the first voxel that holds lets a self-supporting sod
   skin shield the failing 10 m bank beneath it. The lowest failing voxel is found first and everything
   above goes with it.

**Verified.**
- **Convergence** — a cohesionless horizon with a 7×7×10 pit reaches a fixpoint inside one call; a second
  call sheds **exactly 0**. Bounded by geometry (4,159 grains vs a 6,157 wedge bound derived from the ramp's
  reach), and terrain 25 cells out is byte-unchanged: the slide does not march inland.
- **End state is repose** — the settled slope is asserted against gravel's **DB μ**, not a literal:
  no 8 m baseline exceeds `μ·8 + quantum`. The test also asserts the terrain developed a real slope
  (> 1 m), so a flat world cannot pass it vacuously.
- **Rock cliffs stand** — basalt sheds no grains at any pit depth; the new steep grains were 100% grass
  before fix (2), 0 after.
- **Pristine terrain is a no-op** — 470 → **0** grains, solid count unchanged.
- **Burial (docs/45 §5)** — worst penetration against the bilinear collision surface **2.75 m → 0.50 m**,
  1.2% of grains penetrating at all (the regolith branch had worsened it to 3.75 m). Resolved as a side
  effect of correction 1: grains now come off the wedge above the ramp, not from a column cut to the floor.
- 199/199 native, `cargo check --target wasm32-unknown-unknown` clean.

**Two existing tests were passing without testing their own names, and are now honest.**
`a_granite_cliff_holds_while_the_dirt_above_it_slumps` asserted "no granite grains" against a world that
contains **no granite and no dirt** — it is a 1-voxel grass skin directly on basalt — and its "the weak
dirt slumps" was the grass skin moving for the buggy reason in (2). It now builds the layered cap it
describes. `materialize_steep_terrain_turns_cliffs_into_grains_conserving_mass` dug into basalt and
asserted the walls **must** materialize, which docs/45 §6 explicitly reverses ("a rock cliff still stands
… this must not flatten canyons"); its conservation checks moved to material that genuinely fails.

**Flagged, not hidden.** `SLOPE_QUANTUM_M = 1.0` is a **resolution IOU**: an integer heightfield cannot
express a slope between 0° and 45°, so enforcing repose at one cell with no allowance would force every
soil in the DB flat. Over `r` cells it dilutes to `1/r` — at the 8-cell baseline, ~3.6° above gravel's
true 40°. The sub-voxel surface retires it; a bigger baseline only buys O(r²) sandpaper.

**Measured against `regolith-horizon` itself (docs/45 §8), and it corrects this entry's own first claim.**
Stacking regolith's `world.rs` on this work and stabilising repeatedly gives **`[1466, 0, 0, 0, 0, 0]`** —
converges on the first call, zero on every later one, mass conserved. The unbounded slide is gone, and the
law discriminates by material exactly as it should: of 1,466 grains, **870 dirt, 580 grass, 16 gravel** —
dirt (φ=28.8°) fails where the cohesionless gravel beneath it (φ=40°) holds. **But regolith is still not
mergeable, for a different reason:** those grains come off *undisturbed* ground. A slope census finds
8-cell drops to **10 m (51°)** against gravel's 7.72 m allowance, while the profile lays a uniform 6 m
mantle over all of it. A uniform soil mantle is not physical on ground steeper than the soil's repose —
regolith's own comment says "thin on steep or glaciated ground"; the generator does not implement it.
**The blocker moved from "terrain cannot hold a slope" to "the generator places soil that cannot stand",**
and the fix is slope-tapered thickness in world generation, not here. Burial on that world is 2.00 m
(101/1,466), the same symptom.

**Open.** docs/45 §6's *emergent agreement* test (grain pile vs terrain slope reaching the same angle)
stays blocked on grain-side rolling resistance, per the doc. Nothing was tuned to make the halves agree.
On the live meteor scene this is near a no-op (76 → 0 grains) because that world is genuinely stable.

## 2026-07-19 — the architecture map had gone stale enough to assert that existing physics was absent

**What.** Refreshed `docs/32-architecture-map.md` and docs/33's status block against the code on `main`
(`1b4381e`), and corrected the same errors where `CLAUDE.md` repeated them. Neither doc had been
substantively edited since it was written on 2026-07-17 — `git log -- docs/32 docs/33` returns only the
repo-rename commit — while docs/34–48 and ~20 commits landed.

**Why.** CLAUDE.md instructs every session to read docs/32 before exploring, and docs/46's déjà-vu rule
rests on the docs being the reliable record. A stale map does not merely omit: it actively misdirects. The
worst entry told sessions to build a module that already existed, tested and verified.

**Corrections — each checked against the code, not inferred:**

- **§5 said "Condensed-matter EOS … CONFIRMED ABSENT."** False since docs/33 stage 1. `eos.rs` (373 lines,
  7 tests) implements the three-branch Tillotson `P(ρ,u)` (`:52`) with cited per-material constructors,
  verified vs Benz & Asphaug 1999. The real gap is **wiring**: `crate::eos::` has exactly two non-test
  consumers — `hydrostatic.rs:25` and `gpu_sph.rs:110` — so it is live in the space band only, while the
  terrain/voxel/granular path has no EOS at all and `GpuParticle.rho` (`lib.rs:1907`) is a placeholder ρ₀
  nothing computes. CLAUDE.md carried the same false claim and is fixed too.
- **§1 said two scene structs; there are three.** `Terra` (`lib.rs:5140`, docs/43 worlds-as-data) has its
  own 5-file submodule (910 lines). §1 also said `OrbitDemo` has "No GPU compute — all particle physics is
  CPU"; it owns a `gpu_sph::GpuSph` (`:2828`) driving `sph_step.wgsl`.
- **§2 omitted `eos.rs`, `hydrostatic.rs`, `gpu_sph.rs`, `accretion.rs` entirely** — 2,738 lines of the
  realignment's physics core, invisible to anyone navigating by this map. Added as §2b.
- **§7 listed 5 shaders (there are 9) and 1 tool (there are 6).** Added `sph_step.wgsl`, `bh_gravity.wgsl`,
  `sph_render.wgsl`, `globe.wgsl`; `sph-verify`, `gpu-bh-verify`, `bake-earth`, `impact-run`, `shot-server`.
- **§6's canonical trace had all 8 anchors stale** by 500–800 lines (`start_birth` 2897→3447, `step_substep`
  3243→3968, `step_block` 3430→4155, …). Re-verified, and documented that a second GPU-SPH path now
  coexists with the CPU aggregate one in the same scene.
- **§4:** four integrators → **six**; one WGSL mirror seam → **three**; added fork 7 (**three**
  terrain-contact implementations of one law — `granular::terrain_contact_resolve:310` with exactly one
  production caller, the WGSL mirror, and `matter.rs:872-887`'s normal-free snap+`CONTACT_DAMP` — plus a
  fourth voxel resolver in `body.rs:55`) and fork 8 (`AirField`, a container fork with zero consumers).
- **§8 deleted.** It restated CLAUDE.md's hard rules and had already drifted from them ("next is docs/34";
  a stale test count). One question, two answers — the doc-level form of what docs/46 forbids in physics.
  It now points at CLAUDE.md. Test count corrected there: ~145 → 204 written, 186 running by default (18
  `#[ignore]`d), and `gpu_sph.rs` has no in-crate tests at all.

**A pattern, beyond the individual fixes.** Three corrections are the shape docs/48 named — built, verified,
wired nowhere. `bh_gravity.wgsl` is verified standalone and `sph_step.wgsl` still runs direct O(N²) gravity.
`accretion::accrete()` has no non-test caller, so the disk can be *measured* for gravitationally bound
clumps and cannot *grow* one — which is exactly the "the disk never accretes a Moon" diagnosis docs/33
recorded, with the operator now built and still outside the loop. `world.rs`'s `demote_column_to_field` /
`column_is_bakeable` appear only in tests. Recorded in docs/33's new status section so the next session
inherits it.

**Verified.** Every count, anchor, and wiring claim above was read off `main` at `1b4381e` (module
inventory, `git grep` for callers, `git log` for the staleness claim). Docs-only change — no code touched,
so no CHANGELOG entry.

**NOT verified — stated rather than implied.** The per-symbol `:NNN` anchors inside §2/§3's existing bullets
were not exhaustively re-checked; only the ones quoted in this entry, plus the module line counts, were
confirmed. Given §6's anchors had all moved by ~500 lines, assume others in those sections have drifted too
and re-check before relying on one. The header now says so.

---

## 2026-07-19 — the probe gets real traction: terrain contact swapped onto the honest constraint

**What.** `Engine::collide_probe_with_terrain` now resolves against `granular::terrain_contact_resolve`
— the same non-injecting constraint the GPU grains use — instead of its own hand-rolled path. Deletes
two fudges in one move: the tangential `p.vel.x *= 0.5; p.vel.z *= 0.5` velocity multiply, and the
`DEAD: f64 = 0.15` dead-zone/half-correction hack. Adds `World::surface_bilinear_grad` returning
`(h, ∂h/∂x, ∂h/∂z)`; `surface_height_bilinear` now delegates to it, so there is exactly ONE bilinear
surface implementation on the CPU.

**Why.** `vel *= 0.5` is a raw velocity scale — blind to the normal load, to μ, and to the surface
itself. It cannot express traction, which is the whole content of driving: Coulomb friction bounded by
`μ·jn`, i.e. a harder-pressed contact grips more. The constraint already implements exactly that, is
unit-tested, and is hardware-verified (gpu-verify K/L/N) — it was simply only wired to grains. μ now
comes from the terrain material's own datum, so ice is slippery because ice's data says so.

The gradient is the load-bearing addition: without `∂h/∂x, ∂h/∂z` there is no surface normal, so a body
on a slope was treated as sitting on a flat floor and there was no normal impulse to bound friction with.

**Verified.**
- 178 tests pass (was 174). Four new in `world.rs`: the height is byte-identical through the refactor;
  the gradient matches a central difference of its own field; flat ground reports zero gradient; and
  **friction responds to μ** — ice retains more speed than basalt through the same contact, which the
  old multiplier could not express at any μ.
- New rig `web/rig/probe_traction.mjs` (engine telemetry, not pixels), run against BOTH this branch and
  a detached baseline worktree at `main` — because the claims below are comparative and would otherwise
  be assumptions:

  | | baseline (`main`) | this branch |
  |---|---|---|
  | settled altitude | 0.60 m | **0.50 m** = `PARTICLE_HALF` |
  | time to settle | ~3.5 s | **~30 s** |
  | probe integrity | 100% | **100%** |

  **integrity 100% on both** — the bonds never broke, so the bounded velocity-decoupled projection does
  not pump the lattice the way a hard snap would, and the dead zone is genuinely unnecessary rather than
  merely removed. That was the regression risk and it is clear.

**Also removes the probe's damping fudge.** `probe.damping = critically_damped(0.4)` — a ζ picked so the
ball "settles rigidly" — is replaced by ζ derived from iron's own restitution via the new
`granular::zeta_for_restitution` (factored out of `damping_for_restitution`, which now calls it, so bond
damping and contact damping cannot drift apart). The old 0.4 implied e ≈ 0.254; iron's data says e = 0.6
⇒ ζ ≈ 0.16, so the probe was modelled ~2.4× less bouncy than iron is.

**Measured across three variants** (rig `probe_traction.mjs`, settle = first time the trace stays within
0.05 m of its final value):

| variant | settles | final alt | first rebound |
|---|---|---|---|
| `main` — fudged friction, ζ=0.4 | **6.5 s** | 0.6 m | 0.7 m (bounce crushed flat) |
| honest friction, ζ=0.4 | **35.0 s** | 0.5 m | 4.5 m |
| honest friction + honest ζ | **35.5 s** | 0.4 m | 3.9 m |

Integrity **100% in all three** — the honest, lower damping did not destabilise the explicit integrator
(the documented danger was OVER-damping, docs/23), so the stability concern behind ζ=0.4 was unfounded.

**Three findings, two of which refuted what this entry first claimed.**

1. **The resting height shift is the SURFACE, not the dead zone.** An earlier draft said the old
   `DEAD = 0.15` let the probe rest "up to 0.15 m sunk". Measurement refutes it: baseline rests *higher*
   (0.60 m). The probe now reads `surface_bilinear_grad` — four columns, bilinear, the SAME field the GPU
   grains collide against — where it previously read a single `surface_top_voxel`. Probe and debris now
   agree on where the ground is; they did not before. That is the real improvement.
2. **The damping derivation costs ~no settle time**, and I predicted the opposite. 35.0 → 35.5 s is inside
   the sampling interval, and the first rebound is *lower* (4.5 → 3.9 m): a springier lattice puts impact
   energy into internal modes rather than one coherent bounce.
3. **The tangential fudge was doing essentially all the settling work** — 6.5 s → 35.0 s at unchanged ζ.
   `vel *= 0.5` per substep is a ~50%-per-step damper; it was not a small approximation to friction, it
   was the mechanism that made the scene settle at all. Removing it exposes the lattice's real ringing.
   **35 s is the honest settle time; 6.5 s never was one.** It was manufactured by a ~50%-per-substep
   velocity damper standing in for friction — self-flagged in its own comment as *"crude; emergent
   friction is future"*, i.e. known debt, not a design to preserve. So this is a behavioural CHANGE to a
   deployed scene, not a regression against a correct baseline: nothing that depended on 6.5 s was
   depending on physics. What is real is the consequence — anything assuming a quick settle
   (de-resolution timing, UX) now faces a ~35 s transient, and bounding it belongs to the docs/44
   demotion criterion (demote on *irrelevance* — contact stress below yield — not on silence), never to
   re-tuning a dial back until the number looks familiar.

**NOT verified — stated rather than implied.** Traction is demonstrated at the law level (unit test) and
the fudge is gone, but nothing in the scene *drives*, so in-scene grip is unexercised. A probe dropped
straight down produces no tangential load. That waits on a driven body.

**Flagged.** μ is taken from the surface material alone; no pair-combining rule between a body's
material and the ground's exists yet (the same gap `gpu_step_params` flags for mixed-material debris).
The first sampling window (12 s) read the still-ringing transient as a failure to settle — the landing
transient runs ~30 s, so `SAMPLES` is env-tunable on the rig.

---

## 2026-07-19 — iPhone 15 Pro Max: a latency/throughput CROSSOVER, and the same physics on a third device

**What.** Third entry in the cross-vendor matrix (iPhone 15 Pro Max, A17 Pro, Metal), run through
`/gpu-probe.html` on the LAN dev server.

**Correctness — three devices, two backends, one answer.** At N=60,000 all of Vulkan/RTX 2070,
Metal/M4 and Metal/A17 report `tot = 1.585e+7` and `vmax = 30.945`; at N=1 all report
`tot = 4.179e-8`. No energy injection anywhere. The four-separate-passes race mitigation holds on
every device tested.

**The finding — a latency/throughput crossover between N=1,000 and N=10,000.**

| N | 2070 (Vulkan) | M4 (Metal) | A17 Pro (Metal) | iPhone vs 2070 |
|---|---|---|---|---|
| 1 | 1.25 ms | 0.540 ms | 0.613 ms | **2.0× faster** |
| 1,000 | 1.83 ms | 0.833 ms | 1.113 ms | **1.6× faster** |
| 10,000 | 2.23 ms | 1.553 ms | 2.793 ms | 0.8× (slower) |
| 60,000 | 13.40 ms | 10.317 ms | 16.017 ms | 0.84× (slower) |

A phone BEATS a desktop discrete GPU below the knee and loses above it. The A17 Pro is the ideal probe
for this because it has Apple's latency advantage with much less throughput, so the two effects
separate. The ratios confirm the mechanism quantitatively — A17 Pro has a 6-core GPU vs the M4's 10
(a 1.67× core ratio):

- **N=60,000: M4/A17 = 1.55×** ≈ the core ratio ⇒ throughput-bound, core count predicts the gap.
- **N=1: M4/A17 = 1.14×** ≪ the core ratio ⇒ latency-bound, core count nearly irrelevant.

Same silicon family, same backend, two limiting regimes, crossover at the knee. This is the §7
saturation-knee argument (`gpu-perf`) showing up as hardware ranking that REVERSES with N — a single
benchmark point would have ranked these devices wrong in either direction depending on which N it
happened to pick.

**Product consequence — the phone's practical particle budget is well under `MAX_PARTICLES`.** At
N=60,000 physics alone costs 16.0 ms, a ~62 fps ceiling with essentially nothing left for rendering
inside a 16.67 ms frame. At 0.267 µs/particle, keeping physics to about half the frame budget implies
roughly **30,000 grains on an A17-class phone** (vs 60,000 viable on the M4). Not a bug — a real
device-tier limit to design scenes against.

**This raises the priority of the O(table) grid clear.** Its ~0.53 ms/frame is FIXED regardless of N,
so it is proportionally most expensive exactly where Apple hardware is otherwise strongest (small N),
and it eats a bigger share of a tighter phone frame budget. The epoch-tag fix is output-neutral and
now has a clear beneficiary.

**Unchanged limits:** Safari masks every `GPUAdapterInfo` field to the literal string `apple` on this
device too, so "A17 Pro" is the operator's knowledge of the hardware, not a probe measurement.
`max_buffer_size` is 1024 MiB, same as the iPad — the N=60,000 run completed without hitting it
(a prior concern that iOS Safari's tighter per-tab memory limits might kill the run did not
materialise).

---

## 2026-07-19 — FIRST NON-VULKAN RESULT: the engine's granular step runs correctly on Metal (iPad Pro)

**What.** Ran `/gpu-probe.html` on an iPad Pro (M4) over the LAN HTTPS dev server. First time any part of
this engine's GPU physics has been executed on a non-Vulkan backend, and the first entry in the
cross-vendor matrix.

**The correctness result — Metal and Vulkan agree to 4 significant figures.** `lib.rs` (~line 2118)
splits the four granular stages into four separate compute passes specifically because fusing them
"happened to work on desktop Vulkan (the 2070) but can RACE on other backends (e.g. Metal / the M4)".
That mitigation was written defensively and had **never been exercised on Metal**. It holds:

| N | Vulkan (2070) tot / v max | Metal (M4) tot / v max |
|---|---|---|
| 1 | 4.179e-8 / 0.000 | 4.179e-8 / 0.000 |
| 1,000 | 2.981e+3 / 6.012 | 2.875e+3 / 6.104 |
| 10,000 | 9.580e+5 / 31.019 | 9.546e+5 / 31.022 |
| 60,000 | 1.585e+7 / 30.945 | 1.585e+7 / 30.945 |

No energy injection at any N — a race would show as a rising total. Note the N=60,000 row is identical
to four significant figures in BOTH total energy and max speed, and the Vulkan side reproduced those
same figures across repeated runs. So this probe configuration appears **reproducible in a way
`gpu-verify`'s scene I is not** (bulk settling rather than marginal stability). That strengthens the
comparison, but does NOT retire the determinism work — a *small* Metal anomaly would still be
indistinguishable from drift.

**The performance result — the iPad beats the desktop RTX 2070 at every point.**

| N | browser 2070 | browser M4 | M4 advantage |
|---|---|---|---|
| 1 | 1.25 ms | 0.540 ms | 2.3× |
| 1,000 | 1.83 ms | 0.833 ms | 2.2× |
| 10,000 | 2.23 ms | 1.553 ms | 1.4× |
| 60,000 | 13.40 ms | 10.317 ms | 1.3× |

The advantage is LARGEST at small N and shrinks as N grows — the signature of much lower per-dispatch
latency (unified memory, no PCIe round trip), not raw throughput. Product-relevant consequence: at
`MAX_PARTICLES` = 60,000 the M4 sustains 10.3 ms/frame, a ~97 fps physics ceiling, so **the engine's
full particle budget is viable on an iPad**.

**Limits of what this proves (stated rather than glossed).**
- **The probe did not identify an "M4".** Safari masked every `GPUAdapterInfo` field to the literal
  string `apple` — vendor, architecture, device and description are all `apple`. It establishes Apple
  GPU ⇒ Metal (iPadOS WebGPU has no other backend) and `fallback: no` rules out a software adapter.
  The specific chip is Robin's knowledge of her hardware, not a probe measurement. Do not quote the
  probe as the source for "M4".
- **`max_buffer_size` is 1024 MiB on the iPad vs 4096 MiB on desktop.** Not binding here (the largest
  buffer at N=60,000 is the 8× render buffer at ~31 MB), but a 4× smaller ceiling to respect when
  scaling up.
- The page's "per-particle cost falls 3141×" line is dominated by the N=1 point, which is pure launch
  overhead. The real knee sits between N=1,000 and N=10,000.

---

## 2026-07-19 — a browser GPU probe, and the same wrong-GPU bug confirmed in the browser

**What.** `GpuProbe` (`crates/engine/src/lib.rs`, wasm-only) + `web/gpu-probe.html` /
`web/src/gpu-probe.ts` + `web/rig/gpu_probe.mjs`: a compute-only probe that runs the REAL
`particle_step.wgsl` through the REAL `GpuParticles` (no canvas, no surface, no reimplementation) and
reports (1) which adapter actually ran, (2) per-frame cost across N = 1 … 60,000, (3) whether total
energy stays bounded. Two-phase like `begin_readback`/`take_readback` — `start_run` submits, JS polls
`poll()` — because a browser cannot block on a buffer map. Also fixes two `scripts/dev-lan.sh` bugs
(below) and registers the page in `vite.config.ts` (an unregistered page works in `dev` and silently
vanishes from `build`).

**Why.** The engine ships to browser WebGPU across vendors, but nothing in `web/` ever touched
`navigator.gpu` beyond an existence check, and `Engine::create` (`lib.rs:321`) requests an adapter
with `HighPerformance` and never reports what it got. So a browser run was silent about the hardware
that produced it — the same ambiguity PR #11 fixed natively. Robin has an iPad Pro (M4); this is the
first step of a growing cross-vendor matrix (AMD / Apple / Arc).

**Verified (desktop Chromium over Vulkan, xvfb).** Probe reproduces the native baseline on the SAME
card, which is what validates the probe itself before it meets unfamiliar hardware:

| N | native 2070 (gpu-verify) | browser 2070 (probe) |
|---|---|---|
| 1 | 1.58 ms | 1.25 ms |
| 1,000 | 1.91 ms | 1.83 ms |
| 10,000 | 3.86 ms | 2.23 ms |
| 60,000 | 14.4 ms | 13.40 ms |

**Energy invariant holds on Vulkan** — fixed N = 10,000, increasing frames, total energy must never
rise: `1.83e6 → 1.31e6 → 1.99e5 → 1.37e5` over 60/120/240/480 frames, KE decaying to 37.8 and
`vmax` 0.65 (settled). This is the reference the M4 run will be compared against; a backend race
would show as rising energy.

**Two findings that change how browser results must be read.**

1. **wgpu's `AdapterInfo` is EMPTY in a browser.** Under `Backends::BROWSER_WEBGPU` wgpu delegates to
   the browser and cannot see the driver: `get_info()` returns no name, no driver, and
   `backend: BrowserWebGpu`. It can never tell you whether you are on Metal. The authoritative source
   is the browser's own `navigator.gpu` → `GPUAdapterInfo.vendor` / `.architecture`. The probe now
   reports BOTH and the rig prints the browser's.
2. **The browser picked the WRONG GPU too — and you cannot override it.** With
   `powerPreference: "high-performance"`, Chromium reported `vendor: nvidia, architecture: turing` —
   the RTX 2070, not the 5060 Ti. Corroborated independently by timing (13.4 ms at N=60k matches the
   2070's native 14.4 ms, not the 5060 Ti's 5.67 ms). Chromium's `--gpu-vendor-id` / `--gpu-device-id`
   flags did NOT move it. **WebGPU exposes no adapter enumeration at all** — `requestAdapter()`
   returns one adapter and the spec offers no way to choose — so unlike the native harness, which can
   now refuse to guess, in a browser the only available defence is to RECORD which GPU you got. That
   is precisely what this probe does, and why its provenance output is not optional decoration.

**Not achievable on this host (stated rather than quietly dropped):** reproducing the 2.5×
5060-vs-2070 gap *in the browser*. Chromium cannot be pointed at the second card, so the browser leg
is validated against the 2070 only.

**`scripts/dev-lan.sh` — two bugs fixed.** (1) The readiness probe grepped the served `/` for
`greenfield`, which appears nowhere under `web/` (it survives only as a wgpu device label in Rust and
never reaches the HTML), so the script never reused a running server and always exited 1 after a
perfectly healthy start; it now greps a `SENTINEL` that is actually in `index.html`. (2) `needs_build`
searched only `crates/` and `data/` for `*.rs|*.toml|*.json`, missing `shaders/**.wgsl` — but every
shader is `include_str!`'d into the wasm, so editing one changed the binary while the script reported
"✓ wasm up to date" and served the OLD shader. Silently stale results are the worst possible failure
for on-device verification, which is exactly what this script exists for.

**Known cosmetic gap:** every page 404s `/favicon.ico` (the repo ships no favicon). Pre-existing,
affects all pages equally, not introduced here.

---

## 2026-07-19 — gpu-verify was verifying on the wrong GPU (and is not run-to-run reproducible)

**What.** `tools/gpu-verify` selected its device with `request_adapter(PowerPreference::HighPerformance)`.
On a host with two *discrete* NVIDIA cards that preference cannot discriminate — it silently took whichever
Vulkan enumerated first. Replaced it with `pick_adapter()`: `GPU_VERIFY_ADAPTER` (case-insensitive substring
of the adapter name) selects explicitly; with exactly one non-CPU adapter present that one is used; with
several and no variable set it **panics rather than guessing**, listing what it found. The chosen adapter,
its device type, and the driver version now print on every run, so a log always records which silicon
produced it. `tools/gpu-verify/.cargo/config.toml` supplies the host default via cargo's `[env]`
(`force = false`, so a real env var still wins). CPU adapters (Mesa llvmpipe) are filtered out — they are
not verification targets.

**Why.** A verification harness that quietly changes hardware is worse than one that fails: every prior
"PASS" carried an unstated assumption about which GPU produced it. Capability-based auto-selection was
considered and rejected on evidence — both cards report *identical* `wgpu` limits (`max_buffer_size`,
workgroup dims), so there is nothing to choose on. Explicit-or-refuse is the only honest option.

**Verified.** All four paths exercised: default via cargo → `adapter: NVIDIA GeForce RTX 5060 Ti
(DiscreteGpu, 580.173.02)`; `GPU_VERIFY_ADAPTER=2070` → the 2070; no variable + two GPUs → panics with
`2 discrete GPUs present (…) — refusing to guess`; unmatched name → `matched no adapter; available: …`.
Full suite run on both cards: **same 25 PASS / 2 scene FAIL on each** (the pre-existing scene-D repose
deficiency and scene-J impact-energy failure — unchanged by this work, not addressed here).

**Recorded, not fixed — the harness is nondeterministic.** Comparing the two cards showed small numeric
drift, so the same card was run twice: it drifts *by the same magnitude against itself*
(`I energy-conservation: E 16303→-2684→-6490` vs `16303→-2670→-6480`; scene E spread 21.3 m vs 21.0 m).
So the cross-card deltas are **not** architectural divergence — both are the same underlying
nondeterminism, most likely order-dependent float accumulation in the GPU force/neighbour reduction.
This matters because scene I is the FUDGE DETECTOR: its margin is currently larger than its
reproducibility. Worth a determinism pass before any number from this harness is quoted as exact.

**Timing (informational, not a benchmark).** Full suite 65.7 s on the 5060 Ti vs 79.4 s on the 2070
(~17% faster). Single samples of a wall-clock that includes shader compilation and CPU-side setup —
this harness is not GPU-bound, so do not read it as a measure of the cards. See the next entry: that
17% is an artifact of the harness's scale and says nothing about the engine.

---

## 2026-07-19 — the 17% was the harness, not the hardware: gpu-verify runs 1–5 particles per scene

**What.** Chased why a 3-generation-newer GPU only won 17% on the suite. `GPU_VERIFY_STATS=1` (added
to `simulate`, stderr-only) dumps the workload shape. The harness's real distribution over 458
sim-calls: **219 calls at 1 particle, 205 at 5, 11 at 2** — i.e. ~95% of calls dispatch a SINGLE
workgroup with 63 of 64 lanes idle. Only one call reaches 13,456 particles. Meanwhile every substep
clears the whole `TABLE_SIZE` grid regardless of N. Totals for one suite run: **1,036,448 submits,
4,145,792 dispatches, 33.96 G threads in CLEAR vs 0.90 G in physics (37.5 : 1)**. At ~16 µs of
launch latency per dispatch that accounts for the runtime — the suite measures driver launch
overhead, not the shader.

**Why it matters.** The harness's scale is not the engine's, and the two batch differently:
gpu-verify creates an encoder and **submits per substep**, while `Engine::step_physics` records all
`DEBRIS_SUBSTEPS` into **one** encoder and submits once per frame. A perf conclusion drawn from this
harness does NOT transfer to the engine — which is exactly the error the 17% invited.

**Verified — at engine scale the new card is 2.5× faster.** Benchmarked the real
`shaders/particle_step.wgsl` at the engine's configuration (`GRID_TABLE_SIZE = 1<<18`, 16 substeps in
one encoder, one submit), 3 warmup + 20 timed frames, both cards:

| N | RTX 2070 | RTX 5060 Ti | speedup |
|---|---|---|---|
| 1 | 1.58 ms | 1.24 ms | 1.27× |
| 1,000 | 1.91 ms | 1.50 ms | 1.28× |
| 10,000 | 3.86 ms | 2.26 ms | 1.71× |
| 60,000 (`MAX_PARTICLES`) | 14.4 ms | 5.67 ms | **2.55×** |

Reproduced across reps (5060 Ti 5.50/5.67/5.72 ms; 2070 14.11/14.39/14.45 ms). The advantage grows
with N exactly as expected once the workload saturates the wider GPU. `nvidia-smi dmon` during a
suite run: `sm` 70–88%, **`mem` 0%**, `fb` < 100 MB — not bandwidth-bound, working set trivially
small. (`sm%` only means ≥1 warp resident; it is not saturation.)

**Recorded, not fixed — the grid clear is O(table), not O(N).** `cs_grid_clear` dispatches
`GRID_TABLE_SIZE = 262,144` threads (4,096 workgroups) every substep independent of particle count,
measured at **~0.53 ms per 16-substep frame on both cards** (flat in N). That is ~9% of frame time at
N=60,000 and ~30% at N=1. Candidate fixes: an epoch/generation tag per cell (compare a frame counter
on read, never clear), clearing only cells touched last frame, or sizing the table to live N —
`GRID_TABLE_SIZE` is currently 4.4× `MAX_PARTICLES` though the comment at lib.rs:125 says "≥ ~2×".
Not changed here: this branch is the adapter fix, and a grid-lifecycle change needs its own docs/NN
and re-verification.

**An invalid ablation, recorded so it is not repeated.** First attempt to price the clear simply
removed the pass and re-timed — it came out **6× SLOWER** (36.5 ms vs 5.67 ms at N=60,000). Removing
the clear does not remove work: `grid_count` then accumulates across substeps and `cs_forces` walks
saturated `bucket_k`-deep buckets. It measured a different, worse simulation. A negative measured
cost is the tell. Stage cost was taken from the clear running alone instead.

---

## 2026-07-19 — Worlds-as-data #2: the Space + Two Moons deorbit scenes are now DATA (docs/43)

**What.** The second worlds-as-data consumer, proving the schema generalizes from a static planet (Terra) to
**dynamic N-body scenes**. Extended the one `World` schema (`terra/world_def.rs`) with a `type:"system"` variant:
a `bodies[]` array (each `{name, role: star|planet|moon, mass_kg?/radius_m?/profile?, pos_m, vel_ms,
spin_period_s?, tint?}`) and orbit-camera fields (`yaw/pitch/zoom/focus`). New `OrbitDemo::load_world(json)`
(mirrors `Terra::load_world`) replaces the built-in Sun/Earth/Moon constants with the declared initial
conditions, spin, composition-derived tints, time scale, and frame-of-reference focus. New world files
`web/public/worlds/{one-moon,two-moons}/world.json`; `web/src/orbit.ts` now reads `<body data-world="…">`,
fetches the JSON, derives the moon count, and calls `create` + `load_world`. **Birth of the Moon** (GPU-SPH
impact) stays on the code path for now. The **deorbit stays a pure user control** (`brake_moon` ×½ / `drop_moon`
×0 of the moon's Earth-relative velocity) — the crash emerges from the N-body integrator + swept contact, no
scripted outcome.

**Why.** Terra was built as the reference worlds-as-data scene; the strategic payoff is a SECOND, structurally
different scene on the same contract — it confirms the schema (bodies + orbital ICs + events-as-controls)
generalizes, and turns "add/alter a scene" into editing data, not scene code (docs/43, the recorded near-term
TODO). `planet` is now `Option` on `World` (a system world has no single planet); `Terra::load_world` errors
cleanly if its `planet` section is missing.

**Verified (rig `worlds_space`, xvfb).** Space loads from `one-moon/world.json` — HUD reads the declared data
exactly: Earth–Moon 384,768 km (=MOON_DIST), v 1.02 km/s (=MOON_SPEED), Earth day 23.9 h (=sidereal spin), frame
Earth (=camera.focus), time ×118,000 (=time.scale). **Deorbit works through the data path:** `drop_moon` → the
moon falls 384,768 → 8,108 km and **impacts, spawning 1,536 debris particles**. Two Moons loads
`two-moons/world.json` — "4 bodies, 2 moon(s)". Render path is unchanged, so visuals match the pre-migration
scenes. Full fast suite **174/174 green** (+1 system-world parse test). TS typechecks.

---

## 2026-07-19 — FIX: the Terra "growing black void" on descent (Robin caught it) — globe back-face culling

**What.** Robin: flying in toward Earth, a black circle appeared at nadir around ~250 km altitude and grew to fill
the screen as he descended — "a void, I can see nothing through it." Root cause: the displaced globe was drawn
with **back-face culling**, and the fly camera — sitting just above the surface looking *down* — had its near
(front-facing) globe triangles culled, leaving the clear colour (the void); the limb (grazing triangles) still
rendered, so it read as a growing disc. The Phase-3 orbital camera looked at the planet *centre* from far away and
happened not to trip it, so it lay hidden until the fly camera shipped. Fix: **no culling for the globe/cap
pipeline** — the globe is convex, so the depth buffer alone gives correct occlusion; drawing both sides is robust
regardless of winding and costs only a few extra fragments. Also tightened the camera's near/far (dropped the
`far = near×1000` inflation; `near` is now a large fraction of the altitude at height, tiny near the ground) so the
globe's far hemisphere stays cleanly depth-occluded now that culling is off, and depth precision is far better.

**Why it was invisible in the rig at first.** The headless software GPU (ANGLE/llvmpipe) tolerated the original
setup; the bug showed on Robin's real GPU. Diagnosing it end-to-end (clip vs depth vs cull) in the rig — depth
`Always` still voided, `cull_mode: None` filled it — pinned it to culling, and reproduced/fixed it in software.

**Verified (rig `terra_depth`, xvfb).** Over the SUB-SOLAR point (fully day-lit nadir, so a void can't hide as
night side): orbit 6000 km, 500/259/250/100/45 km, and 1.5 km all render the **full lit surface — no void**, with
correct occlusion (near hemisphere only, no back-face bleed-through). `terra_globe`/`terra_fly` regression rigs
clean (full Earth; W moves north, orbital drag orbits, ground drag free-looks). 173/173 fast tests green.

---

## 2026-07-19 — Terra Phase 6: data-driven controls + HUD polish (the worlds-as-data controls contract)

**What.** The Terra scene's key bindings now come from the WORLD FILE, not code: `world.controls.keys` maps a
`code` → an `action` (`forward`/`back`/`left`/`right`/`up`/`down`), and `web/terra.ts` builds the input handler
from that map — the docs/43 worlds-as-data controls contract, closing the loop (the JSON populates the scene AND
its controls). Earth's world declares WASD move + R/F climb/descend; changing the bindings needs no code change.
The controls hint in the HUD is derived from the actual bindings, so it can't drift. HUD polished to show
`world · altitude · lat/lon · biome · fps` — new `Terra::ground_biome()` reads the surface type under the camera
(the land-cover biome material id, or "ocean"). fps is smoothed in the host.

**Verified (rig `terra_controls`, xvfb).** From the world bindings: **KeyR climbs, KeyF descends, KeyD moves east**
(lon increases); biome readback is "ocean" over the mid-Pacific and "sand" over the Sahara; the HUD line renders
`Earth · alt 1.5 km · lat 28.00° lon 84.00° · sand · 28 fps` + `WASD fly · R/F alt · wheel zoom · drag look`.
TypeScript typechecks clean; full fast suite **173/173 green**.

**Deferred (noted).** Optional planet rotation from `time{}` — parked: it conflicts with the lat/lon fly-camera
model (rotating the planet vs. the camera's surface coordinates) and Earth's world declares `rotation: false`;
revisit alongside the multi-epoch / pre-baked-until-collision work (task: worlds-as-data). This completes the
docs/43 terrain rework Phases 1–6: a navigable, data-defined Earth you fly from orbit to the ground.

---

## 2026-07-19 — Terra Phase 5: the fine ground cap (real-ratio terrain, true horizon, camera-relative)

**What.** New pure module `terra/ground_cap.rs` — a high-resolution local patch of the surface rebuilt under the
camera each frame (`fill_ground_cap`, 192² grid, denser toward the centre), sampling the SAME surface as the globe
(real elevation, biome albedo) and curving to a true horizon. It is emitted CAMERA-RELATIVE (`surface − eye` in
display units, in f64 then cast to f32), so ground detail survives the radius-1 globe — the precision fix the plan
called for. `FlyCamera::view` now returns both the absolute view·projection (globe) and a camera-relative one
(eye-at-origin, for the cap) plus the tangent frame + horizon distance. `Terra` builds the cap into a persistent
writable vertex buffer and cross-fades it over the globe (alpha-blended, `tint.a`) as altitude drops (`cap_fade`:
0 above 40 km → 1 below 15 km). The cap covers ~1.3× the horizon angle so its far edge sits below the horizon (no
visible boundary), lifted a few metres so the fine cap sits in front of the coarse globe.

**Exaggeration unified + made a declared dial.** The globe, cap, and camera floor now share one relief factor,
read from `surface.relief_exaggeration` (default 1.0 = true scale) — an honest visualization dial, not a physics
fudge. Set Earth's to **1.0**: real-ratio relief. This retires the ×30 hack that made ground flight impossible
(Phase 4's buried-black), at the cost of a flatter — but photorealistic — orbital globe. The camera floor
neighbourhood tightened to ±0.2° (~22 km) now that terrain is real-scale.

**Verified (rig `terra_ground`, xvfb).** A full orbit→ground descent over the Himalaya + a coastline: orbital =
a realistic smooth Earth (continents, biomes, terminator, limb); 35 km = the curved limb with terrain fading in
cleanly (no seam / z-fight ghosting); 6 km / 1.5 km / 300 m = a real ground-level horizon — tan foreground, green
foothills, snow peaks at the true horizon, black sky — **no burying**; the coast shows land meeting a blue ocean
wedge. Full fast suite **173/173 green** (+2 ground_cap tests: counts/index bounds; centre vertex sits directly
below the eye at the camera height).

**Honest limits (the plan's noted follow-ons).** Terrain is smooth — detail is capped by the 2048×1024 ETOPO
raster (~20 km/texel); no sub-raster fbm micro-detail yet. The cap is a single tangent patch, not yet a
screen-space-error quadtree with geomorphing + edge skirts. Relief is real-ratio (dial = 1.0); a normal-only
exaggeration could add orbital relief pop without breaking ground.

---

## 2026-07-19 — Terra Phase 4: the continuous fly camera (orbit ⇄ ground), physics-floored on terrain

**What.** New pure module `terra/fly_camera.rs` — ONE camera that blends orbit⇄ground by altitude (no mode
switch): high up it looks down at the planet and a drag orbits; near the ground it looks along the horizon and a
drag turns the view; a smoothstep on altitude (`GROUND_ALT`=3 km … `ORBIT_ALT`=400 km) cross-fades the forward and
up vectors between the two. State is `{lat, lon, alt_m, yaw, pitch}` in f64; the whole view·projection is built in
f64 (`DMat4`, cast to f32 only at the end) so ground framing survives the radius-1 globe. Near/far planes scale
with altitude (near ∝ altitude-above-ground; far just past the horizon). New `Terra` wasm API replacing the orbit
stub: `set_fly` · `move_tangent` (WASD, step ∝ altitude) · `zoom_alt` (wheel) · `drag_look` · readbacks
`altitude_m/latitude/longitude`; seeded from the world file's `camera{}`. `web/terra.ts` rewritten to drive it
(held-key WASD, wheel zoom, pointer-drag look) with a live lat/lon/alt HUD.

**Physics floor (Robin's constraint: the camera must never pass through solid).** `alt_m` is height above the
LOCAL terrain — `eye = up·(r_disp + ground_disp(lat,lon) + alt_m·ds)` — and `ground_disp` is the MAX terrain
height over a ±0.5° (~55 km) neighbourhood. So the eye always clears the terrain *envelope*, never buries inside a
neighbouring peak, and is **forced upward as it approaches rising terrain** (terrain-following with ~55 km
look-ahead). Recorded the standing rule + the follow-ups to memory: tighten to a per-triangle collision in Phase 5,
and — for caves/arches — move collision from a heightfield floor to a VOLUMETRIC "is this point in solid matter?"
test against the material field (docs/39/42), since a heightfield can't represent voids or overhangs.

**Verified (rig `terra_fly`, xvfb).** Functional readbacks: **W moves north** (Δlat > 0), **orbital drag orbits**
(Δlon ≈ 50°), **ground drag does NOT move position** (Δ ≈ 0 — free-look, the altitude blend working). Visual
orbit→ground sequence: clean globe at 8000 km → curved horizon with snow peaks + green foothills + tan plains at
80 km → a mountainous ground-approach horizon at ~1.5 km that is **no longer buried/black** (the terrain-envelope
floor fixed a first cut where the ×30-exaggerated coarse mesh swallowed the eye). Full fast suite **171/171 green**
(+5 fly_camera tests: tangent-frame orthonormality, blend monotonicity, orbital-vs-horizon look, zoom/move clamps).

**Honest limit.** True sub-km ground horizon detail is coarse here (39 km mesh triangles, ×30 relief) — the
real-ratio fine ground cap is Phase 5, exactly as the plan sequences it. Phase 4's deliverable is the camera
system, and it flies orbit→ground continuously.

---

## 2026-07-19 — Terra Phase 3: the displaced cube-sphere globe (a real blue-marble from world.json + rasters)

**What.** The `Terra` scene (docs/43, worlds-as-data) now renders a smooth **displaced cube-sphere globe** instead
of the Phase-2 grain shell. New pure module `terra/globe_mesh.rs` (`build_globe(res, r_disp, sample)`): 6 cube
faces, each a res×res grid projected to the sphere, every vertex displaced radially by the sampled surface offset
and coloured by its biome albedo; normals come from central differences of the *displaced* grid so relief reads as
shaded terrain. `Terra::build_surface_mesh` drives it from the real rasters — land cells lifted by ETOPO elevation
(×30 exaggeration so relief reads on a radius-1 globe) and coloured by the land-cover biome material; **ocean cells
sit flat at sea level with the water material**, integrated into the same mesh (no separate ocean shell, so no
coast z-fighting). New `shaders/globe.wgsl` + `build_globe_pipeline`: per-vertex biome colour × tint, `SUN_GAIN=22`
Reinhard day side (black night side, emergent terminator), plus a cheap view-dependent blue Fresnel **atmospheric
limb**. Built once in `load_world` (256² per face → 780,300 triangles); the grain shell stays as the fallback until
a world's rasters load.

**Why.** Phase 3 of the terrain rework (the plan): retire the grain shell for the Earth scene and deliver the
Google-Earth look. The grain shell proved the data path (Phases 1–2); a displaced mesh is the render surface the
fly camera (Phase 4) and ground LOD (Phase 5) build on. Ethos-consistent for v1: the surface is un-particalized
bulk, and the engine already renders un-materialized bulk as a smooth object — grains return where a region is
*resolved* (the JIT-particalize seam, docs/39/42).

**Verified.** `globe_mesh` unit tests (counts + index bounds; undisplaced = a unit sphere with outward normals;
displacement pushes vertices out by the offset) + full fast suite **166/166 green**. Rig `terra_globe` + rotated
angles (`xvfb-run`): an unmistakable Earth — Africa/Mediterranean/Arabia, the snow-capped Himalaya and Andes with
raised relief, the tan Sahara, a green temperate belt, Antarctica, a blue day-side ocean darkening through the
terminator, and the atmospheric limb — all from `world.json` + the baked Natural Earth / ETOPO / land-cover
rasters. Winding correct (convex front faces, back-culled). Land fraction 0.335.

---

## 2026-07-18 — FIX: the accreted Moon was escaping (Robin caught it) — near-breakup spin + inside-Roche mislabel

**What.** Robin watched the browser Moon accrete, compress, then leave on a near-straight outward trajectory —
and switching to Geologic found nothing (`disk_moonlets` empty → hand-off no-ops). Confirmed by tracing the
largest clump's orbit (`gpu_moon_track_json`, a new diagnostic): the clump accreted to ~0.23 M☾ on a tight bound
orbit (a≈11,800 km), then over ~10 s its semi-major axis blew out 11,800 → 27,800 km and it receded and unbound.
It formed at **~1 remnant-radius, INSIDE the Roche limit**, moving ~6.3 km/s (circular ~4.9, escape ~7.0) — i.e.
launched near-radially at near-escape speed, exactly Robin's "straight line, no slowing."

**Two causes, both fixed.** (1) The proto-Earth spin was **7e-4 rad/s — near rotational breakup**, flinging the
near-surface disk out at ~escape speed. Eased to **4e-4** (the cross-check's stable value, ~4.4 h day). (2)
`moonlet_bodies` / the tracker counted ANY bound clump as the Moon — including inside-Roche ones, which are tidal
DEBRIS (they form skimming the surface and escape), not moons. Now only **bound + outside-Roche** clumps
(`Clump::accretes()`) are the Moon; inside-Roche material renders as ejecta.

**Verified (rig `moon_track3`).** The real (outside-Roche) Moon now accretes to ~0.5 M☾ while its orbit
CIRCULARIZES (a: 79,000 → 22,000 km) and then **holds a stable bound orbit** — dist ≈ 29,500 km, v ≈ 1.6 km/s,
a ≈ 22,600 km, bound, steady over t=200–236 s. It orbits and stays. (The first-generation inside-Roche disk still
partly escapes — physical for this energetic sub-scale impact at browser fidelity — but it's ejecta, not the
Moon.) Full suite green; redeployed.

**Note to self:** don't explain away a direct observation with aggregate stats — track the actual thing observed.

---

## 2026-07-18 — HOTFIX: adaptive GPU-load control — the sim was freezing the tab/OS (docs/42)

**What.** The deployed GPU impact encoded a FIXED 100 KDK substeps (and a 300-step relax chunk) per frame — ~100
direct-sum O(N²) dispatches in one command buffer — so the GPU was monopolized and `present()` blocked for a long
time each frame, freezing the browser tab and starving the OS GPU scheduler. Replaced the fixed counts with an
ADAPTIVE per-frame substep budget: `sph_substeps` grows by one when there's frame-time headroom and shrinks
multiplicatively (down to 1) when a frame runs long, keyed off the wall-clock `real_dt`. The relax chunk rides the
same budget. Self-scales to the device — weak GPU → fewer substeps, strong GPU → more, frame time stays bounded.

**Why.** The 100-substep count was left over from the parity/diagnostic work; it must never ship. A sim can't be
allowed to break the device or the interface — it has to live inside a frame budget.

**Verified (rig `frame_check`, xvfb).** Frame time bounded at **~33 ms (30 fps), worst ~50 ms** (was effectively a
multi-second stall). The controller ramps 18→30 fps as it tunes. Full suite green (163 passed / 18 skipped).
Redeployed to integrity.bothead.net.

---

## 2026-07-18 — The "pretty render" layer over the GPU impact + browser parity → DEPLOYED (docs/42)

**What.** Built the render-side of the JIT primitive (Robin's vision): the real GPU SPH giant impact underneath, a
faithful "pretty" render over the top, a **slider** cross-fading them. And brought the browser physics up to parity
so the pretty layer has a real disk beneath it. The GPU impact is now the DEFAULT birth scene (the old CPU-Aggregate
impact retired); Earth/Luna frame buttons use 👁 (not 📷). **Deployed live to integrity.bothead.net.**

**Why.** Decouple physics-fidelity from visual-fidelity: the in-browser SPH is N-limited/fixed-dt, so instead of
forcing raw particles to look photoreal, the pretty layer carries the look while the particles need only be
physically right. The converged numbers stay the offline `tools/impact-run` (docs/41).

**Verified (rig: `pretty_slider` / `parity_check`; energy conserved ~0.05 %; full suite 163 passed / 18 skipped).**
- **Pretty render, 4 phases** (`OrbitDemo::render`, `sph_render.wgsl`): (1) `render_blend` slider + a pretty Earth
  shell sized to the sub-scale SPH body (scale reconcile DISPLAY_SCALE↔SPH_VIS_SCALE), size-cross-fading the
  particles; (2) a crater from the GPU field (first Theia contact freezes the impact dir; magma-ocean interior glows
  through an opaque crust; persists = bake-back); (3) ejecta motes (matter beyond the remnant glows) + a boosted
  shocked-vapor atmosphere; (4) self-bound disk clumps (`gpu_sph::moonlet_bodies`) → warm rock spheres.
- **Browser parity:** the impact was DISPERSING (Theia hit-and-run, 0 % Earth). Fixes: `HydroBody::new_lod` (coarse
  iron core + FINE basalt mantle — the mantle sheds a disk) + a **scheduled shock-dt** (WebGPU forbids the adaptive
  read-back, so the dt is stepped by sim time — small through the ~1.5 h shock, then 5× for the aftermath). → the
  disk now reaches **~27 % Earth with a bound ~0.03 M☾ moonlet** (was 0 %). Weaker than the offline converged run
  (spin → ~58 %) and ~2 fps at N≈2800 (direct-sum O(N²)) — both the N wall, not correctness.
- **Deployed:** `bash scripts/test.sh` green → `./scripts/deploy.sh` (release wasm + vite → /var/www/integrity via
  nginx :8080 / Cloudflare tunnel). Verified live: `birth.html` HTTP 200 locally and at https://integrity.bothead.net.

---

## 2026-07-18 — The SPIN IOU: a spinning proto-Earth sustains the disk → ~58% (docs/41); browser shock-dt fix

**What.** Closed the last docs/40/41 IOU — the disk re-accretes because a *non-spinning* impact leaves it
marginally bound. Added a pre-impact SPIN dial (proto-Earth rotation about the orbit normal) + a grazing-b dial +
intra-run epoch checkpoints to `tools/impact-run` (`spin`/`spineq` modes), and a rotating-frame centrifugal term
to `cs_relax` (a new `omega` Params field, 0 for every existing caller). Also carried the spin into the browser
`gpu_sph` path and found/fixed why the in-browser impact was dispersing.

**Why.** #3 converged the *non-spinning* branch (~25–32% Earth, re-accreting). Angular momentum is the missing
knob: a spinning target flings its own mantle into a rotationally-supported disk.

**Verified.**
- **Spin sustains the disk** (N=2400, K=5, to 18 h): baseline ω=0 DECAYS 0.56→0.09 M☾; ω=7e-4 PLATEAUS at ~0.6 M☾
  with Earth-fraction climbing to and holding **~58% ± 2%** (Moon 8/8) — the canonical value the no-spin case
  never reached. Grazing b=1.4·R_e is a hit-and-run (Theia escapes). L_z conserved to full precision through the
  impact; energy 0.2 %.
- **Not a startup artifact** (cross-check): ω=7e-4 is near breakup, so the check ran at a stable ω=4e-4 — a
  rotating-frame OBLATE equilibrium (flattening 0.149 ∝ ω², bounded) gives the same sustained disk as the
  startup spin (equilibrium 0.43 M☾/39% vs startup 0.32/43% at 18 h, both Moon 4/4).
- **Browser GPU impact fix** (rig, `birth_gpu`/energy trace): it was DISPERSING (Theia hit-and-run, 0 % Earth) —
  a pre-existing regression, NOT the spin (reproduced at spin=0). Cause: the fixed-dt browser path (WebGPU forbids
  the adaptive read-back) under-resolved the shock, so Theia interpenetrated Earth. A 5× smaller dt (paired with
  more substeps to hold playback) restores the shock and Earth begins to shed again (0 % → ~30 %). The
  spin/assembly ports the offline IC; full parity (LOD seeding, a *scheduled* shock-dt) is the render-layer
  follow-up. Energy conserved ~0.05 % throughout.

Offline `sph_step.wgsl` physics unchanged except the relax-only `omega` centrifugal (0 for all non-spin callers).

---

## 2026-07-18 — #3: the disk Earth-fraction converged by ensemble → ~32% (a minority, not 58%) (docs/40→41)

**What.** Built the variable-resolution ENSEMBLE in `tools/impact-run` (docs/40 #3) and converged the giant-impact
disk Earth-fraction. New: `build_lod` (coarse iron core @8×m_fine + fine basalt mantle, all SPH-EOS on the
unchanged `sph_step.wgsl` — no new kernel); an ORDER-INDEPENDENT disk measurement (`sum_oi` = sort+Kahan, re-measures
bit-identical); an ensemble mode (K perturbed-IC runs via a splitmix64 index-hash jitter, mean±stdev); and a
**physical-time epoch** stop (`ensemble <n> <t_hours> <K>`) replacing the fixed step count.

**Why.** The fraction is chaos-scatter-dominated (docs/28 28–50%, #1 25↔63%), so no single run is a number — an
ensemble mean is required. Two things had to be right first: (1) **AV-free relaxation** — the tool's `Gpu::relax`
ran with Monaghan AV on, which DISPERSED the impact (0% Earth, remnant puffed to R≈9500 km); zeroing AV during the
damped settle (restoring it for the shock) is the docs/35 finding the standalone crate never had, and it turned 0%
into a real Earth-bearing disk. (2) **Fixed epoch, not fixed steps** — the disk RE-ACCRETES (mass & fraction decay
with time), and a fixed step count integrates less physical time at higher N (finer Courant dt), confounding the
N-comparison.

**Verified (RTX 2070, native Vulkan; energy conserved 0.3–0.6% throughout).**
- Order-independent reduction: the same snapshot re-measures bit-identical (asserted in the single-run path).
- Re-accretion (fixed N=2400): 25%±5% / 0.19 M☾ @11 h → 12%±14% / 0.04 M☾ @23 h — the fraction is epoch-dependent.
- Convergence at a FIXED ~8 h epoch (K=8): N=1200 **20.4%±7.2%** (under-resolved) → N=2400 **31.8%±2.7%** → N=4800
  **32.2%±3.0%** — 2400 & 4800 statistically identical ⇒ **PLATEAU at ~32%±3%**. A disk MINORITY, decisively not the
  all-particle 58% (which was the high tail of the low-N/early-epoch scatter). A bound Moon-mass clump accretes in
  **8/8** runs at every N at the early epoch (largest ~0.07–0.26 M☾, sub-lunar at this sub-scale).
- Closes #1's number (its 63% was a scatter sample) and #2's resolved Moon. Only #4 (terrain) remains. Nothing
  deployed; `sph_step.wgsl` unchanged; engine crate untouched (change is confined to the standalone tool).

---

## 2026-07-18 — Frame-cost breakdown + hardware analysis → DECISION: defer GPU Barnes–Hut (option B, docs/37)

**What.** Followed the docs/37 GPU-BH finding with the measurement it was missing — a per-pass frame breakdown
(`tools/impact-run bench`, `cargo run --release -- bench`) across N=2k…256k, so the A-vs-B call is quantitative.
Timed each GPU pass of a force eval (`cs_density` is pure O(N) grid; `cs_forces` fuses O(N²) gravity + O(N)
pressure) and calibrated a real-fps model against the two observed browser points.

**Verified / measured (RTX 2070).** force_eval 2.2 ms @2k → 4.6 @8k → 16 @32k → 196 @128k → 700 @256k.
Physics-only fps (16 evals/frame): 28 @2k, 13 @8k, 3.9 @32k, 0.3 @128k. real-fps = ~0.3× physics (render + the
per-frame HUD read-back) — lands on the observed 2.8k→11 fps and 8.2k→4 fps. **Corrections to the earlier
inference:** gravity is ~35 % of the frame at 8k rising to ~50 % by 32k (not the ~25 % I'd guessed), so it IS
about half the physics cost — but the SPH grid+pressure is the co-equal other half, and the grid ALSO goes
super-linear past 64k (fixed `TABLE_SIZE=65536` saturates). So even free gravity ~doubles fps at most, and BH
still doesn't win below 128k. Interactive ceiling on the 2070 ≈ 12–15k; quadrupling the N=2.8k button → ~11k
lands ~3–4 fps.

**Hardware caveat (Robin's point — recorded for the revisit).** The 2070 is the *worst* case: (1) **unified
memory** (M4/A18/Snapdragon) makes a CPU-`bhtree.rs` + GPU-SPH realtime hybrid viable with zero new GPU code
(the CPU↔GPU copy is free; on our discrete PCIe-3 card it isn't → offline-only); (2) the BH crossover likely
drops to ~30–60k on cache-rich / lower-FLOPS GPUs (unmeasured). Cheaper levers for more particles NOW (no GPU
sort): fewer KDK substeps, grow `TABLE_SIZE` with N, lighter HUD read-back.

**DECISION (Robin, 2026-07-18): option B — defer.** Keep direct O(N²) gravity everywhere; do NOT wire BH or
build the GPU radix sort. Direct-sum is correct for every N we target; the sort is the most expensive remaining
kernel with no near-term payoff. The verified BH crate is banked + re-verifiable. **docs/37 now carries the full
write-up: frame table, hardware analysis, revisit triggers (high-N campaign OR Apple/mobile target), and a
resume plan (build the GPU sort as a *reusable* primitive — it also unblocks GPU accretion + grid reorder).**
`impact-run bench` mode committed. On branch `gpu-barnes-hut-verify` off `orbit-diagnostic`; nothing wired or
deployed.

---

## 2026-07-17 — GPU Barnes–Hut built + verified; direct-sum wins below N≈128k → do NOT wire it in-browser (docs/37)

**What.** Built the full GPU Barnes–Hut (LBVH) self-gravity solver spec'd in docs/36 — a standalone native-
Vulkan crate `tools/gpu-bh-verify` + `shaders/bh_gravity.wgsl` with the whole pipeline as WGSL compute kernels
(adaptive bbox via float-radix atomicMin/Max → 30-bit Morton → [interim CPU sort] → Karras binary-radix tree →
atomic-free bottom-up COM → θ-traversal), each **verified against an independent CPU reference before the next
was trusted**.

**Why the design choices.** Opening criterion is the robust Salmon–Warren/Barnes MAC — AABB **diagonal** as the
node size + centre↔COM offset δ — because a plain `maxside/dist<θ` on a *tight* box (the tight box is mandatory
for resolution, docs/36) under-opens and left a 28 % worst-case particle; diagonal+δ keeps the tight box AND
caps the error. Traversal runs in Morton order over a permuted `sbodies[]` so adjacent threads walk coherent
paths with coalesced reads. Leaf bucketing parameterized (`bucket_k`).

**Verified.** `cargo run --release` (RTX 2070) prints PASS for every stage: bbox **exact** (lossless u32
encode), Morton **bit-exact** (coincident→equal), Karras tree structural (every leaf reached exactly once,
parent/child consistent), COM root mass 1.0e-8 / COM 8.2e-8 (**the atomic children-ready climb is coherent on
this hardware**), θ-traversal RMS **0.70 %** at θ=0.5 and **1.8e-6 as θ→0** (recovers the exact direct sum —
the strong structural proof). The GPU direct-sum baseline itself matches CPU f64 to 2.4e-6.

**The finding (disconfirms the docs/36 premise — no-fudge).** Per-eval GPU wall time, θ=0.5: BH overtakes GPU
direct-sum only at **N≈128 000** (2.15×); below it direct-sum wins (N=8k: 0.89×, N=32k: 0.86×). Asymptotics are
textbook — direct → O(N²) (p≈1.84), BH → O(N log N) (p≈1.0) — but the *crossover* is 128k. **Leaf bucketing
(K=8/16/32) does not lower it** (buckets raise accuracy to RMS 6e-4 but cost more traversal time; K=1 has the
lowest crossover). Reason: GPU direct N-body is the near-ideal GPU workload (lockstep broadcast reads, coalesced
FMA, compute-bound), while BH trades cheap FLOPs for divergent memory-bound tree traversal; on the 2070 that
only pays past ~128k. The browser runs N≤~20k and offline `impact-run` at N≈35k — **both far below 128k** — so
wiring BH in-browser (docs/36 stage 8) would *reduce* fps. Also: gravity is only ~25 % of the browser frame at
8k, so it isn't the fps lever regardless.

**Recommendation + open decision.** Keep direct O(N²) gravity for N≤~100k. BH's real niche is **very-high-N
offline convergence (N≳128k)** where it gives a growing speedup (≈9× at 512k extrapolated) — the only path
where the isotopic-fraction scatter (docs/28 ceiling) could be beaten down. So: (A) pursue a converged number →
build the GPU radix sort (docs/36 stage 3, the one hard kernel) + run `impact-run` at N≳128k with BH; or (B)
defer — the verified crate is banked and re-verifiable. The GPU sort was deliberately **not** built (gated on
this decision; most expensive kernel; only needed for option A). Full write-up: **`docs/37`**. Nothing wired,
nothing deployed; on branch off `orbit-diagnostic`.

---

## 2026-07-17 — Direct-sum gravity ceiling measured → GPU Barnes–Hut spec'd for a fresh session (docs/36)

**What.** Measured how far the browser GPU impact's DIRECT O(N²) gravity scales before spec'ing the
Barnes–Hut. On the RTX 2070: N=2800 → ~11 fps (the button default), **N=8200 → 4 fps** (a gorgeous remnant +
spiral-disk, energy still conserved ΔE≈0.08 %, but choppy). The O(N²) dynamics (20 substeps × 2 evals × N²)
is the wall; the offline converged disk (N≈35 000) is unreachable in-browser with direct sum. So a **GPU
Barnes–Hut (O(N log N))** is the agreed next lever — restores fps at 8 k, unlocks N ≳ 20 k for a sharp disk.

**Handover.** Wrote **`docs/36-gpu-barnes-hut-spec.md`** — a self-contained build spec for the next session:
the staged LBVH plan (adaptive bbox reduction → Morton → GPU radix sort → Karras tree → atomic-free bottom-up
COM → θ-traversal), verified GPU-BH-vs-GPU-direct in a new standalone `tools/gpu-bh-verify` (matching the CPU
`bhtree.rs` opening criterion) before wiring into `sph_step.wgsl`/`GpuSph`, then bump N in the browser. Includes
the WGSL gotchas (no float atomics → the atomic-free COM; the mandatory tight bbox) and the hard-won impact
settings the swap must NOT regress (AV-zeroed relax, far-apart relax, the energy-conserving fixed dt). Button
left at the playable N=2800. Nothing deployed.

---

## 2026-07-17 — SOLVED: the in-browser GPU impact forms an orbiting disk (GPU relax + energy-conserving dt) (docs/35)

**Result.** The GPU SPH deformable-Earth impact now runs in the browser at **N≈2800**, conserving energy to
**~0.08 %** and forming a **coherent remnant + an orbiting debris disk** (peaks ~0.6 M☾, up to ~32 % Earth,
Moon-candidate clumps ~0.2 M☾). Rig-verified (`web/rig/sph_energy.mjs`, RTX 2070) — the "lost orbits" are back.

**Two fixes on top of the diagnosis (under-relaxation, energy-conserving fixed dt):**
1. **GPU relaxation** (`GpuSph::encode_relax` / `cs_relax`), so the ~2400 relax steps run on the GPU instead of
   the CPU main thread — the practical blocker, and what lets N rise from ~700 to ~2800. New builders
   `gpu_sph::build_far_apart` (the two bodies placed 40× the contact radius apart, so each self-gravitates in
   the shared buffer with negligible mutual gravity) and `assemble_from_relaxed` (read back → compute the
   collision geometry from the ACTUAL relaxed radii → launch). New `OrbitDemo` phase machine
   (`SphPhase::Relaxing → Assembling → Dynamics`).
2. **No artificial viscosity during relax** (`GpuSph::set_av(0,0)`). Debugging: the first GPU relax DIVERGED —
   the body puffed to ~10³× (remnant "radius" 4×10⁹ m). Cause: the GPU force kernel includes Monaghan AV,
   which the CPU relax does not; AV stiffens the settling transient so the CPU's stable Courant dt rings and
   blows up. Zeroing AV during relax (matching the CPU) makes it stable at the normal dt — and ~4× fewer steps
   than the smaller-dt workaround. AV is restored (1, 2) for the shock-capturing dynamics.

**Honest state.** Energy conservation and the disk are solid; residual escape is still higher than the offline
run and the disk classification wobbles as the hot remnant expands — a coarse-N demo, but a *real* one. The
relax is still ~8–10 s (O(N²) direct gravity × ~2400 steps) — the next speed lever is a **GPU Barnes–Hut**
tree (O(N log N)) to make it snappy and push N higher; an in-kernel per-substep adaptive dt would trim the
escape. The GPU impact stays the "🌋 GPU Impact" button (not auto-deployed to the birth scene). Removed the
now-dead CPU-relax helpers.

---

## 2026-07-17 — Diagnosing the GPU-impact "lost orbits": it's NOT dt injection, it's under-relaxation (docs/35)

**Goal (Robin):** confidently determine whether the in-browser GPU impact is fixable before abandoning it.

**Measure, don't guess.** Added an energy diagnostic — `gpu_sph::total_energy` (KE+IE+PE) + `gpu_energy_json`
— and measured the live impact. **My earlier diagnosis was WRONG:** the total energy is CONSERVED to ~0.01 %
with the current fixed dt (KE falls, IE rises by the same amount — shock heating, correct). So it was never
dt energy-injection. The real cause: **under-relaxation** — I'd cut the browser relax to 640 steps for dev
speed, vs the offline `impact-run`'s ~2200. Unrelaxed bodies carry excess energy and fling debris out (the
3a lesson).

**Result with the relax raised to 2200 (rig-measured, RTX 2070):** energy conserved 0.00–0.02 %; a coherent
bound remnant forms (~9000 km — the SAME size as the offline run) with a debris disk (peaks ~0.35 M☾) and
Moon-candidate clumps (up to 0.34 M☾, 12–44 % Earth). The scene shows a real giant impact (remnant + disk),
not the earlier blown-apart dispersal. **So it is NOT insoluble — do not abandon it.**

**Honest remaining gap vs the offline run:** escape is still ~15× higher (0.8–1.2 vs 0.06 M☾) and the distinct
orbiting disk doesn't cleanly persist — the hot remnant keeps expanding (physical: hot rock → high Tillotson
pressure, no radiative cooling yet) and the disk thins (partly a measurement artefact as the 85 %-mass remnant
radius grows past the disk perigees). At N~700 it's a coarse, marginal disk. **Path to offline quality:** (1)
GPU relax (`cs_relax`) so 2200 steps are milliseconds not ~15 s of CPU — the practical blocker + the key to
(2) higher N; (3) an in-kernel per-substep adaptive dt to trim the excess escape (the fixed dt conserves TOTAL
energy but may mis-distribute at the shock). Kept the c_peak fixed dt (energy-conserving) and the energy
diagnostic; the GPU impact stays the button (WIP), birth scene still Aggregate. Rigs: `web/rig/sph_energy.mjs`.

---

## 2026-07-17 — REVERT: the birth scene goes back to the Aggregate — the GPU impact "loses its orbits" (docs/35)

**What Robin caught.** On the deployed GPU birth scene the debris disperses instead of forming an orbiting
disk/Moon — "we lost orbits." Diagnosed (rig-watch): the **remnant radius grows without bound** — 5994 → 8277
km over 20 s (fixed dt), and worse (→21687 km) with a frame-lagged adaptive dt. Cause: **spurious energy
injection**. The browser GPU impact must use a FIXED dt (WebGPU forbids the blocking read-back the offline
adaptive dt needs); a fixed dt can't hold through the shock (c spikes ~4×) so it pumps energy in and the
material puffs apart. A frame-lagged Courant dt (computed on the CPU from the one-frame-old snapshot) is
WORSE — applied across 20 substeps it overshoots the live shock and explodes. So at browser resolution
(N~700, no per-substep adaptive dt) the impact is not energy-conserving enough to orbit — unlike the offline
`tools/impact-run` (N~35k, per-step adaptive dt, energy conserved 0.3–0.5 %).

**What I did wrong.** I deployed the GPU impact as the default birth scene having verified it *ran*, not that
it produced a good orbiting result — violating my own docs/35 guardrail ("keep the CPU path until the GPU
replacement is verified good"). Corrected: **reverted `birth.html` to the CPU `Aggregate` scene** (which lofts
an orbiting disk → moonlets → a Moon; rig-confirmed restored: 1536 fragments, disk 2.84 M☾ in 2 moonlets) and
**redeployed**. The GPU SPH impact stays the "🌋 GPU Impact" **button** — a WIP physics demo — until its
energy conservation is fixed. The `Space` tab's Sun–Earth–Moon orbits were never affected (rig-verified:
Moon orbiting at ~1.02 km/s). Removed the failed frame-lagged `courant_dt`; the button keeps the shock-safe
fixed dt (puffs slowly but doesn't explode). **Next (to make the GPU impact orbit):** a true per-substep
adaptive dt (a GPU Courant reduction feeding the next substep in-kernel, no CPU round-trip), full GPU relax
(`cs_relax`), and higher N — then re-promote to the birth scene.

---

## 2026-07-17 — Stage 5 migration, increment 2c: geologic hand-off from the GPU disk (docs/35)

**What.** The Geologic button now works in the GPU birth scene (was an Aggregate-only path). New
`gpu_sph::disk_moonlets`: from the read-back disk it finds the self-bound clumps (the `accretion` operator)
and promotes each to a `tides::Moonlet` orbiting the REAL Earth just outside Roche (~3.8 R⊕), carrying the
clump's mass; if no tight clump has formed yet it promotes the whole bound-disk mass as one moonlet (in
geologic time the disk accretes a Moon regardless). `OrbitDemo::enter_geologic_time` branches on `sph_active`:
promote → retire the GPU sim → hand to the validated secular tidal law. Guarded so clicking Geologic before a
disk exists is a no-op (keeps impacting) rather than blanking the scene. With the birth scene fully on GpuSph,
`moon_debris` (`Aggregate`) is now dormant in `OrbitDemo` — functionally retired (the struct deletion waits on
step 5, once the terrain probe also migrates).

**Verified (rig-watch, release build — `web/rig/birth_geologic.mjs`).** Birth impact → disk forms (disk
0.12–0.23 M☾, up to 68% Earth) → `enter_geologic_time()` → `disk_stats_json` returns the GEOLOGIC JSON
(geologic mode active, populated from the GPU disk) and the scene transitions to the geologic Earth view
(grain-shell Earth, camera backed out, HUD "T+1641y after impact"). Native + wasm build clean. Honest notes:
(1) the promoted moonlet then decays under the secular law because this scene gives Earth no spin (a
sub-synchronous moonlet migrates in and shreds at Roche — the existing `tides` physics, not a hand-off bug;
giving the birth Earth a spin, or seeding the moonlet further out, is geologic-scene polish). (2) In the
UNOPTIMIZED dev build the chunked CPU relax pegs the birth scene to ~1 fps for ~30 s (700 particles × 640
relax steps); release is ~10× faster and fine — GPU relax (`cs_relax`) is the proper future fix for dev too.

---

## 2026-07-17 — Stage 5 migration, increment 2b: the Birth-of-the-Moon scene runs on GpuSph (docs/35)

**What.** The "Birth of the Moon" scene now runs the **GPU SPH deformable-Earth impact** instead of the CPU
rigid-Earth `Aggregate` — two differentiated EOS bodies colliding, stepped by `sph_step.wgsl` in-browser.
Fixed the load-freeze blocker (2a) by making the build **non-blocking**: `build_impact_bodies` returns the two
bodies UNRELAXED; `advance` relaxes them in small CPU chunks (20 steps/frame, ~32 frames) via a new
`sph_relax` phase, re-uploading the settling bodies each frame, then `assemble_impact(…, infall=true)`
launches the collision (Theia inbound) and hands off to the GPU KDK dynamics + read-back. Refactored
`gpu_sph.rs` into `build_impact_bodies` / `relax_chunk` / `assemble_impact` (the last is pure — offsets in the
emitted particles, no body mutation, so it can be called every relax frame). `birth.html`/`orbit.ts`
auto-start it; Replay restarts it.

**Verified.** Native + wasm build clean. Rig-watch `birth.html` in the **dev** build (previously the freeze):
loads, the two bodies settle (~1 s, disk "null" during relax), then collide into a mixed remnant + spreading
debris — **no hang, 27 fps**, the birth HUD shows the live GPU disk line. Release build also confirmed. Honest
status: this **changes the deployed birth scene's character** (the Theia-approach narrative + the Aggregate
disk/geologic controls are bypassed — `moon_debris` is now dormant, and the Geologic button no-ops in GPU
mode); it's committed on the branch, not deployed. Remaining for increment 2: retire `moon_debris`
`Aggregate` and rewire the geologic hand-off from the GPU disk (via `accretion.rs`). Then 5c (Sphere), 5d.

---

## 2026-07-17 — Stage 5 migration, increment 2a: GPU impact scene framing (+ a blocker found) (docs/35)

**What.** Toward "the birth scene runs on GpuSph" (docs/35 step 2). The GPU impact rendered as a speck at the
Earth–Moon default zoom; added a dedicated visual scale (`SPH_VIS_SCALE`, Earth's ~5000 km → a few display
units) and a camera zoom-in on trigger, so the impact is legible — a clear central remnant plus a spread
two-provenance debris disk of individual shaded particles. Rig-watch verified on the space scene (HUD: "disk
0.35 M☾, 15% Earth, moon 0.15 M☾").

**Blocker found (honest).** Auto-starting the GPU impact on `birth.html` load **froze the page** — the
one-time CPU relax (`build_deformable_impact`, ~900 particles × ~900 damped steps) runs synchronously on the
wasm main thread and, in the unoptimized dev build, blocks long enough that the scene never paints (rig
screenshot timed out). So `birth.html` stays on the existing `start_birth` (Aggregate) for now; the GPU impact
is the deliberate "🌋 GPU Impact" button. Making the birth scene *default* to GpuSph needs a non-blocking
build first — a GPU relax (`cs_relax` already exists) driven over a few frames, or a lighter/deferred CPU
relax — which is the real next step (docs/35 step 2, revised). Reverted the auto-start; nothing left broken.

---

## 2026-07-17 — Stage 5 migration, increment 1: GPU→CPU read-back + live disk stats (docs/35)

**What.** Robin chose to unify the scenes onto the **GPU SPH path** (retire the CPU `Aggregate` from the live
scenes) — the high-payoff, high-risk direction. Wrote the increment plan in **`docs/35-gpu-path-migration.md`**
(sequence, guardrails, and the one open design decision flagged for later: pure-SPH-EOS vs SPH-EOS+granular on
the GPU). Increment 1 is the universal prerequisite — nothing can migrate until the scene can read GPU
particle state back. Added two-phase async read-back to `GpuSph` (`begin_readback`/`take_readback`, mirroring
`GpuParticles`; WebGPU forbids blocking maps, so it copies one frame and collects the next). `OrbitDemo`
reads back each frame into `sph_snapshot`; `gpu_sph::disk_stats_json` measures the orbiting disk on it
(remnant = 85%-mass body, perigee-above-remnant classification, provenance split) and the largest self-bound
clump via the verified `accretion` operator; `OrbitDemo::gpu_disk_stats_json()` exposes it to JS, shown in the
birth HUD. `mod gpu_sph` is now `#[cfg(target_arch="wasm32")]` (it's only used by the wasm-only `mod app`; the
native SPH reference stays in `tools/`).

**Verified.** Native + wasm builds clean. Rig-watch (`web/rig/sph_impact.mjs`, RTX 2070): triggered the GPU
impact, and the HUD shows the **live read-back disk provenance updating each frame** — e.g. `disk 0.35 M☾
(8% Earth) · moon 0.07 M☾` at t+8.5 s, evolving as the remnant + debris disk form. The read-back → CPU
measurement → JSON → HUD path works end-to-end. (The low/jumpy Earth% is the chaotic N~1050 browser run — a
live visualization, not the converged number; `tools/impact-run` remains the faithful measurement.) Next
increment (docs/35 step 2): put the "Birth of the Moon" scene fully on `GpuSph` and retire `moon_debris`.

---

## 2026-07-17 — Stage 5 (begin): the EOS seam — one pressure abstraction across air and rock (docs/33 §4.5)

**What.** Stage 5 is "retire the forks — unify the particle containers." The blocker the fork map surfaced:
the symmetric SPH pressure-force loop `a = −Σ m (P_i/ρ_i² + P_j/ρ_j²) ∇W` is written THREE times (`AirField`,
`HydroBody`, `aggregate` vapor) differing only in the `P(ρ,u)` call — because there is **no EOS abstraction**
(Tillotson and the inline ideal-gas `ρ·R_s·T` are unrelated). Added one: `eos::Eos` — an enum
`{ Tillotson(Tillotson), IdealGas { rs_t } }` with `pressure`/`sound_speed_sq`/`rho0`, plus `From<Tillotson>`.
Migrated `HydroBody` to carry `Vec<Eos>` instead of `Vec<Tillotson>`, so the one verified SPH container is now
**EOS-agnostic** — it can hold ideal-gas parcels (air) or Tillotson parcels (rock/iron) on the same code
path. This is the seam that lets `AirField` fold into `HydroBody` (next increment) rather than duplicate the
density/force/relax loops.

**Why.** `HydroBody` is the convergence target (it's the CPU reference the stage-4 GPU kernel is verified
against, and it's wired into `gpu_sph.rs`); `AirField`/`Sphere` are legacies to fold toward it. The EOS trait
is the documented precursor (eos.rs's own module doc already claimed "only the `P(ρ,u)` call changes" — this
makes that literally true).

**Verified.** New fast test `eos_enum_dispatches_ideal_gas_and_delegates_tillotson`: ideal gas gives
`P = ρ·rs_t` independent of u and `c² = rs_t`; Tillotson wrapped in the enum is **byte-identical** to calling
the material directly (asserted with `==`). The migration is pure type-wrapping (Eos::Tillotson delegates
exactly), so the Tillotson SPH physics is unchanged — confirmed by re-running the full differentiated-planet
settle: **central P 5.723e11 Pa, core 15591 / mantle 5534 kg/m³** (identical to before). Fast suite 156/156.
Next: fold `AirField`'s SPH into `HydroBody` (needs an optional planar-ghost boundary + external-gravity
option — the one thing AirField does that HydroBody can't yet); then the CPU grain-path decision (5b),
`Sphere` collapse (5c), WGSL-from-Rust (5d).

---

## 2026-07-17 — Stage 4c.4: the GPU SPH deformable-Earth impact runs IN THE BROWSER (docs/33/34)

**What.** Wired the verified GPU SPH stepper into the birth scene so the deformable-Earth giant impact runs
live in-browser (WebGPU), completing stage 4c. New engine module `crates/engine/src/gpu_sph.rs` (`GpuSph`) —
the WebGPU host for `shaders/sph_step.wgsl`: owns the 8-binding pipelines + buffers on `OrbitDemo`'s shared
device, uploads a particle set, and encodes batches of KDK (or relax) substeps. New shader
`shaders/sph_render.wgsl` draws the particles as instanced camera-facing billboards straight from the physics
buffer (zero-copy; pos at byte 0, provenance u32 at byte 44 → Earth = warm rock, Theia = cool steel). New
`OrbitDemo::start_gpu_impact()` (JS button "🌋 GPU Impact") builds + relaxes two differentiated bodies on the
CPU (`gpu_sph::build_deformable_impact`, reusing the verified `HydroBody`), places them on the oblique
giant-impact geometry, and hands the per-frame dynamics to the GPU; `advance()` encodes 8 KDK substeps/frame,
`render()` draws the field. Two WebGPU-shaped choices (documented in the module): **fixed dt** (adaptive
Courant needs a blocking read-back WebGPU forbids) and an **Earth-relative f32 frame** (planetary coords
cancel in f32; the shader re-adds Earth's display position).

**Why.** docs/34 4c.4 — the impact should be visible/interactive in the browser, not only in the offline
native tool. The physics laws stay the shared `sph_step.wgsl` (docs/32 §4: don't fork the particle path — this
is the FIRST in-engine host of that shader, not a fork); only a render pipeline is new to `OrbitDemo`.

**Verified.** `cargo build -p engine --target wasm32-unknown-unknown` clean → the WGSL validates under
WebGPU and the wiring compiles. Rig-watch (`web/rig/sph_impact.mjs`, headed Chromium + xvfb + Vulkan WebGPU on
the RTX 2070): clicked the trigger, watched the whole event — two intact differentiated bodies (t≈0) →
collision + spreading (t+2 s) → a **central remnant plus an extended two-provenance debris disk** (t+8.5 s),
Earth (tan) and Theia (blue) material visibly mixing. No NaN blow-up (the fixed dt held through the shock),
24–25 fps. Screenshots in the job scratch. Native fast suite green. Honest caveats: modest N (~1050) and
fewer relax steps than the offline run (a snappy trigger, slightly hotter start), small on-screen at the
default zoom, no read-back so no live momentum-mirror/HUD numbers yet — all polish, not correctness. This
closes stage 4c (4c.1 integrator, 4c.2 high-N impact, 4c.3 accretion, 4c.4 browser). Remaining realignment:
stage 5 (fold `hydrostatic`/`AirField` into one `Aggregate`) and 6 (energy-tiered JIT particalization).

---

## 2026-07-17 — Stage 4c.3: the accretion / growth operator, conservation-verified (docs/33/34)

**What.** New engine module `crates/engine/src/accretion.rs` — the growth law that lets a round Moon emerge
from the disk. A giant-impact disk of equal-mass SPH particles has no fusion operator (masses never grow), so
it can never coalesce a Moon (diagnosis, JOURNAL entry below). The operator: friends-of-friends clustering
(union-find over particles within a linking length, the same primitive `disk_stats_json` uses) → classify
each clump for two **honesty gates** — (1) genuinely self-bound (`Σ½mᵢ|vᵢ−v_com|² + PE_self < 0`) and (2)
outside the remnant's fluid Roche limit `2.44·R·(ρ_planet/ρ_clump)^⅓` — → PROMOTE each qualifying clump to
ONE body at its COM (mass `Σm`, velocity `Σmv/Σm`, radius from ρ·V). A clump inside Roche is left as particles
(it should tidally shred, not accrete — consistent with `tides::secular_step`).

**Why.** Stage 4c.2 made the disk collisional at high N; this adds the law that turns a bound clump into a
body. Designed as a pure, decoupled function over `(pos, vel, mass, rho)` arrays so it is unit-testable and
reusable — not welded to a scene struct.

**Verified (TDD, `bash scripts/test.sh accretion`, 3/3).** (1) `accretion_conserves_mass_momentum_and_com` —
promote two cold blobs among scattered singletons; expanding bodies+residuals back out conserves total mass,
linear momentum, and centre of mass to **< 1e-12** (exact to f64 round-off), and the 5 singletons are left
alone. (2) `roche_gate_blocks_accretion_inside_the_limit` — the *same* clump accretes outside Roche but NOT
inside it. (3) `unbound_hot_group_does_not_accrete` — a spatially-tight but hot (KE ≫ binding) group is
classified unbound and rejected. Honest about what promotion cannot conserve: internal random KE is absorbed
as heat (physical for inelastic accretion) and internal spin L is folded in — both reported, never dropped.
Full fast suite 155/155.

**Demonstration on a real disk.** Wired a `moon_candidate` scan into `tools/impact-run` (the same FoF +
self-bound + Roche logic, reimplemented standalone like sph-verify) and ran it on the N=35 000 aftermath: the
disk (0.14 M☾, 29 % Earth) contains **21 clumps, 16 of them self-bound**, and the largest bound clump outside
Roche is **0.023 M☾ (31 particles), 10 % Earth** — a proto-moonlet SEED, not a full Moon. Honest: at this N
and only ~9 h of aftermath the disk has begun to clump but is far from accreting a lunar-mass body (real Moon
accretion takes years–decades and/or ≫10⁵ particles). The operator correctly finds the bound clumps; growing
them to a Moon is a longer-time / higher-N run, not a code gap. Next: 4c.4 (browser scene wiring).

---

## 2026-07-17 — CORRECTION to stage 4c.2: the disk composition has large run-to-run SCATTER, not clean convergence

**What I got wrong.** The 4c.2 entry below reported the disk Earth-fraction "converging monotonically
28→33→50 %" toward the CPU's 58 %, from ONE run per N. Re-running the **identical** N=35 000 config (same
binary, same seeds — the build is deterministic) gave **29 %**, not 50 %. Two samples at the same config,
21 points apart. The cause is honest and physical: the GPU grid-insert uses `atomicAdd` for bucket slots, so
neighbour-iteration order is non-deterministic across runs; f32 sums are non-associative; and 11 000 chaotic
integration steps amplify that seed into a macroscopically different disk. **So there is no clean monotonic
convergence — the composition has ~20-point run-to-run scatter, and 28/33/50/29 % are samples of a
distribution around ~30–40 %, consistent with the CPU's 58 % only within that large scatter.** The
no-fudge rule (CLAUDE.md #5) required recording this rather than keeping the favourable sample.

**What still stands (robust across all runs).** The MECHANISM — Earth material reaches orbit in quantity —
and the disk **mass** (~0.13–0.19 M☾), **remnant radius** (~9000 km), **escape speed**, and **energy
conservation** (0.3–0.5 % over ~10 h) are all stable run-to-run. Only the Earth *fraction* of the disk is
scatter-dominated at these N. A converged fraction needs an **ensemble** (average many realisations) and/or
a **deterministic reduction** (order-independent summation), plus higher N — all future work. The
deformable-Earth qualitative result (Earth-derived material orbits, tens of % of the disk) is reproduced;
the precise fraction remains an IOU, now with a measured scatter attached.

---

## 2026-07-17 — Stage 4c.2: high-N giant impact on the GPU (deformable-Earth disk at N up to 35 000) (docs/33/34)

**What.** Built `tools/impact-run` — a standalone offline harness that runs the deformable-Earth giant impact
end-to-end on the RTX 2070 using the verified `sph_step.wgsl` kernels: build two differentiated EOS bodies →
**relax each on the GPU** (new `cs_relax` damped kernel) → collide obliquely at 1.15·v_esc, b≈R_e → KDK-step
the aftermath with **adaptive Courant dt** (new `cs_signal` kernel; CPU reads back the per-particle min each
step) → classify remnant/disk/escaped by the perigee-above-remnant criterion, split by provenance. Added a
`prov` field to the particle (repurposed `_pad`) and a `damp` field to `Params`. This runs the *same*
experiment the CPU test measures at N≈2100 (`a_deformable_earth_impact_measures_the_disk_provenance`), but at
N up to 35 000 in minutes — the resolution the isotopic-crisis number needs.

**Why.** The CPU O(N²) impact caps at ~2100 particles (~8 min/run) and the docs/33 stage-3c result (58% of
the orbiting disk is Earth-derived) was explicitly a coarse-N / sub-scale IOU — mechanism asserted, fraction
not converged. Stage 4 exists to lift the resolution on the GPU.

**Verified (RTX 2070).** Energy conserved to **0.3–0.5%** across ~10 h of simulated aftermath at every N
(the relaxed-body + shock-capturing-AV discipline holds; IE rises ~3× from shock heating). Samples measured:

| run                    |   N    | disk Earth-frac | disk mass | R_remnant | relaxed R_earth |
|------------------------|-------:|----------------:|----------:|----------:|----------------:|
| GPU (direct grav, f32) |  2 100 |           28 %  | 0.19 M☾   | 9208 km   | 4245 km         |
| GPU                    | 14 000 |           33 %  | 0.13 M☾   | 9127 km   | 4482 km         |
| GPU                    | 35 000 |           50 %  | 0.13 M☾   | 8834 km   | 4679 km         |
| GPU (re-run, same cfg) | 35 000 |           29 %  | 0.14 M☾   | 9047 km   | 4679 km         |
| CPU (Barnes–Hut, f64)  |  2 100 |           58 %  | 0.21 M☾   | 9086 km   | —               |

**Read this table with the CORRECTION above:** the two 35 000-particle rows are the SAME config (50 % vs
29 %), so the Earth-fraction column is scatter-dominated (~20 points, GPU-non-determinism × chaos) — do NOT
read 28→33→50 as convergence. What IS robust across every row: the disk **mass** (~0.13–0.19 M☾), **remnant
radius** (~9000 km), **escape speed**, and energy conservation. The deformable-Earth mechanism (Earth-derived
material reaches orbit, tens of % of the disk) reproduces on GPU; the precise fraction is an IOU pending an
ensemble average + a deterministic (order-independent) reduction + higher N. Honest caveats: sub-Earth scale,
direct O(N²) gravity (a GPU Barnes–Hut is the next optimization if N≫10⁵). Run: `cd tools/impact-run &&
cargo run --release -- [earth_n] [steps]`. Next: 4c.3 (accretion operator) and 4c.4 (browser scene wiring).

---

## 2026-07-17 — Stage 4c.1: GPU KDK integration loop, verified over 50 steps (docs/33/34)

**What.** Turned the verified 4a/4b force kernel into a **time integrator**. Added two kernels to
`shaders/sph_step.wgsl` — `cs_kick_drift` (first half-kick of v & u, clamp `u=max(u,0)`, then drift x) and
`cs_kick` (final half-kick) — and a `dt` field to `Params` (repurposed the trailing `_pad`). One dynamical
step = TWO force evals with a half-kick+drift between and a half-kick after, matching the CPU
`HydroBody::step` KDK leapfrog operator-for-operator (energy-conserving, no damping). Per docs/34 the verify
uses a FIXED dt on both sides; GPU adaptive Courant dt (CPU read-back of a min) is deferred until it's needed
by a real run.

**Why.** The force kernel was one evaluation; a giant impact needs the loop. Verify-before-wire discipline
(docs/30): prove the integrator matches the CPU leapfrog before running it at high N or wiring it to a scene.

**Verified (RTX 2070, `tools/sph-verify`).** Extended the harness with an f64 CPU KDK reference (genuine f64
state, no f32 round-trip between steps — a true higher-precision reference) and a GPU multi-step runner (all
passes in one command buffer; consecutive compute passes are ordered & memory-synchronized so step k's drift
is visible to step k+1's density). 50 steps at dt=0.5s from the same IC: GPU f32 vs CPU f64 final state
**pos RMS 3.1e-4, vel 5.7e-4, u 5.1e-4** (displacement-scaled pos) — inside the ~1e-3 honest f32-vs-f64
bound and *tracking*, not diverging. The single-eval force check still PASSes (acc 1.85e-6, du/dt 4.36e-6).
`cargo run --release` exits 0 on both. Next: 4c.2 (high-N impact for the converged disk-provenance number).

---

## 2026-07-17 — Stage 4c prepped for a fresh session + landing hero shipped (docs/34)

**What.** Two things closing out a long session. (1) Built + deployed the **landing-page hero N-body
field** (front-end handoff): a real 2-D velocity-Verlet `F = G·m/r²` sim in `web/src/landing.ts` with honest
live telemetry (bodies / steps / Σ½mv²) and drag-to-toss — the page no longer over-promises. Verified (tsc,
vite, rig-screenshot), live on integrity.bothead.net. (2) Wrote **`docs/34-stage-4c-pickup.md`** — a
self-contained spec so a new session executes stage 4c without re-deriving: the verified 4a/4b foundation
(`sph_step.wgsl` force kernel + grid, `tools/sph-verify`), the four 4c sub-tasks (GPU KDK integration loop +
adaptive dt → high-N impact for the converged number → accretion operator → browser scene wiring), and the
session's hard-won gotchas (engine wgpu is webgpu-only → verify in a standalone Vulkan crate; the grid
cell-membership guard; relax-before-collide; f32 Earth-relative frame; verify-before-wire).

**State.** Realignment stages 1–3 + 4a + 4b DONE and verified; 4c prepped. Working tree clean, all pushed.

---

## 2026-07-17 — Realignment stage 4b: the SPH neighbour grid on GPU, verified (docs/33)

**What.** Added a spatial-hash **neighbour grid** to `shaders/sph_step.wgsl` so the short-range SPH
(density + pressure + AV) scans only the 27 neighbouring cells — O(N) instead of O(N²). Two new kernels
(`cs_grid_clear`, `cs_grid_insert`, atomic bucketing, adapted from `particle_step.wgsl`) build the grid; the
density and force passes look up neighbours via it. Long-range self-gravity stays direct O(N²) (GPU-tiled
direct summation is tractable at these N; a GPU Barnes–Hut tree is a later optimization). Verified on the
RTX 2070 (`tools/sph-verify`): gridded output matches the CPU physics to f32 precision (acceleration RMS
1.9e-6, density 5.6e-7) — the grid is EXACT, like `neighbors.rs`.

**BUG found + fixed (the interesting part).** The first gridded version was 20% off — it found MORE
neighbours than truth (109 vs 88 for the worst particle): **hash collisions among the 27 scanned cells made
some real neighbours read TWICE** (two cells hashing to the same bucket → the bucket processed twice). The
fix is a **cell-membership guard**: when scanning cell C, a bucketed particle j is used only if
`cell_of(j) == C` — so each neighbour is counted exactly once (and collided far particles are skipped),
regardless of table collisions or bucket size. This is the exactness guarantee `neighbors.rs` gets for free
on the CPU. Isolated it by (a) confirming all-N density was exact, then (b) a neighbour-count diagnostic
showing over-counting — not a coverage/precision miss.

**Verified (real GPU).** `sph-verify` PASS at production bucket_k=64: density (grid) max rel error 5.6e-7,
acceleration RMS 1.9e-6, du/dt 4.4e-6. Ahead: 4c — the KDK integration loop + adaptive Courant dt on-GPU +
scene wiring (with the accretion operator).

---

## 2026-07-17 — Realignment stage 4a: the GPU SPH kernel, verified on the RTX 2070 (docs/33)

**What.** Ported the space-band self-gravitating condensed-matter force step to a WGSL compute shader
(`shaders/sph_step.wgsl`) — the same physics as the CPU `hydrostatic.rs::forces_and_dudt`, in f32: SPH
density (cubic spline, per-pair h_ij), Tillotson EOS pressure, Monaghan artificial viscosity, direct O(N²)
self-gravity, and the du/dt energy equation. The goal is to run the giant impact at N~10⁵ (the resolution
the isotopic number — and accretion — need). VERIFIED against an independent f64 CPU computation of the same
equations, headless, on the box's RTX 2070 via native Vulkan wgpu (`tools/sph-verify` — a standalone crate,
since the engine's own wgpu is webgpu-only and can't run native Vulkan).

**Verified (real GPU).** `sph-verify` (N=300, mixed iron/basalt, velocities to exercise the AV): GPU vs CPU
**acceleration RMS relative error 1.9e-6**, max per-particle 2.2e-5, **du/dt RMS 3.6e-6** — i.e. the WGSL
matches the CPU physics to f32 round-trip precision. The kernel is faithful.

**Scope.** This is ONE force evaluation, O(N²), verified. Still ahead: 4b — port the neighbour grid +
Barnes–Hut (the CPU already has both, `neighbors.rs`/`bhtree.rs`) for O(N log N); 4c/5 — the KDK integration
loop on-GPU + the adaptive Courant dt + wiring into the scene (with the new **accretion operator** the
Moon-formation diagnosis showed is also required). But the hard, error-prone part — getting the SPH+EOS+AV
+gravity physics correct in WGSL f32 — is done and proven on the real device.

**Why.** docs/33 stage 4: correctness-first — verify the GPU kernel against the CPU reference on the real
GPU before wiring it into anything (docs/30 discipline: speed must never change the answer).

---

## 2026-07-17 — Can the disk accrete a Moon? Diagnosis + the Roche-disruption fix (docs/28/33)

**What.** Robin, watching the deployed birth scene: "I never see particles join — no accretion into a
Moon; and geologic time makes a giant ball ROLL ON EARTH'S SURFACE, not orbit." Investigated both.

**Diagnosis (can a near-spherical Moon emerge in the current system? NO):**
- **Primary — the collisionless-N ceiling + NO accretion operator.** The scene disk is ~1536 chunks each
  **471 km radius, 0.017 M☾** — collisionless at this N (docs/28's flagged LOD ceiling; real SPH disks use
  10⁴–10⁶). The contact law is fine (restitution 0.40 → ~84% collision-energy loss; self-gravity ~3500×
  cohesion at 471-km grains, correctly the glue). The real gap: **there is no fusion/growth operator** —
  debris `bonds` is empty and never populated, particle masses never grow, the devs deleted the merge
  closure and bet on emergence. So a bound clump renders as a loose cluster of 471-km balls, never a
  growing sphere. **A round Moon needs BOTH higher N (stage 4) AND a coarse-grained accretion law** (a
  bound rubble clump → one body with a grown radius). That accretion operator is a new realignment element.
- **The "ball on the surface" was a real BUG (fixed).** A sub-synchronous geologic moonlet correctly
  migrates inward (Phobos' fate), but `tides::secular_step` CLAMPED its orbit at 1.2 R⊕ and the renderer
  drew a full-mass ball overlapping Earth — no Roche limit enforced.

**Fix.** `tides::secular_step` now enforces the **fluid Roche limit** `d = 2.44·R·(ρ_p/ρ_m)^⅓` (≈ 3.0 R⊕
for Earth + rock): a moonlet that decays inside it is **tidally SHREDDED** — removed, its mass + orbital
angular momentum raining onto the planet (mass returned to the caller and added to Earth in `lib.rs`; L
added to the spin). Removed the 1.2 R⊕ floor clamp. So a sub-synchronous moonlet disrupts instead of
rolling on the surface, and a Moon that forms just outside Roche migrates out honestly.

**Verified (native).** New `a_sub_synchronous_moonlet_disrupts_at_roche_not_on_the_surface`: moonlet at
3.2 R⊕ + 24 h day → disrupts at the 3.02 R⊕ Roche limit, sheds its full 0.30 M☾, total mass + angular
momentum conserved. The existing one-Moon test still forms a Moon just outside Roche that migrates to 29 R⊕
(L drift 5e-15). Full fast suite 152/152; wasm builds. Deployed.

---

## 2026-07-17 — Render-truth: the crater and continents CO-ROTATE with the crust (birth scene)

**What.** Fixed a render-frame mismatch Robin caught while watching the deployed birth scene (he read
Theia's approach as "curving to hit a fixed point"). Investigation verdict: **the approach trajectory is
HONEST** — pure N-body gravity (`orbit::verlet_step`, no steering), the impact site is an OUTPUT discovered
by swept CCD at contact (`impact_site_rel` is `None` through the whole approach), and the inward curve is
genuine gravitational focusing of a hyperbolic impactor in an Earth-centred frame. The "fixed impact point"
he reacted to is the **declared-zero proto-Earth spin** (`lib.rs:2915`, flagged unknown IC): with `spin_l=0`
the surface simply isn't rotating.

BUT the trace surfaced a genuine no-fudge bug: post-impact, once the collision spins Earth up, the crater
(`impact_site_rel`) was rendered as an INERTIAL vector (`earth_center + rel`) while the shell grains rotate
by `spin_rot` — so the hole slid through the rotating crust. And the landmask was sampled at the WORLD
direction (`earth_surface_material(spin_rot·fib_dir)`), painting continents world-fixed while grains rotate
underneath. Both fixed: the crater now co-rotates (`earth_center + spin_rot·rel`) and continents are sampled
at the fixed BODY direction (`earth_surface_material(fib_dir)`) — so grains, continents, and crater share
ONE crust frame that rotates honestly. (Invisible during the birth approach — `spin_l=0` ⇒ `spin_rot` is
identity — so the honest approach is unchanged; the fix bites post-impact when Earth spins up.)

**Verified.** Native + wasm build; full fast suite 151/151. Deployed.

**Flagged for Robin's call (physics IC, not a bug).** The birth scene's proto-Earth spin is deliberately
zero so the post-impact day EMERGES. If we'd rather the surface visibly rotate under the incoming impactor
(more physical — planets rotate), we give proto-Earth a primordial spin IC; the tradeoff is the day becomes
primordial + impact rather than purely emergent. Left as-is pending his decision.

---

## 2026-07-17 — Realignment stage 3c: a DEFORMABLE Earth resolves the isotopic-crisis DIRECTION (docs/33)

**What.** The scientific payoff of the whole realignment: collided a differentiated Theia into a
**deformable, self-gravitating, differentiated proto-Earth** (both real EOS particle bodies, relaxed first)
obliquely at ~mutual escape speed, integrated the aftermath with the shock-capturing SPH integrator (3a),
and MEASURED the bound orbiting disk by provenance (Earth particles vs Theia). Disk = bound material whose
orbital **perigee is above the remnant surface** (genuinely orbiting, separated from the planet body —
`orbit::perigee` about the 85%-mass remnant). No dial; the composition EMERGES.

**MEASURED (native, #[ignore], ~446 s).** `a_deformable_earth_impact_measures_the_disk_provenance`
(M_e=1.75e24 kg ≈ 0.29 M⊕, M_t=2.76e23, v≈7.3 km/s, N≈2100):
- **Orbiting disk 0.207 M☾ — 58% EARTH-derived** (Earth 8.75e21 | Theia 6.43e21 kg).
- Remnant: Earth 1.72e24 | Theia 2.22e23 kg; escaped: 2.1e22 | 4.7e22 kg.

**THE FINDING.** The rigid-boundary Earth capped the disk at **7–12% Earth** (docs/31 — only the excavated
cap could reach orbit). With Earth as REAL MATTER that can shed its own mantle, the disk jumps to **58%
Earth-derived** — Earth material not only reaches orbit, it DOMINATES the disk. This is the direction the
isotopic crisis demands (the real Moon is isotopically Earth-like), and it is exactly docs/28 root-cause #1
(the rigid boundary) being dissolved. Earth is now a participant in its own catastrophe.

**Honest caveats (no-fudge).** Sub-Earth scale (0.29 M⊕), coarse N (~2100 — a resolution/scale IOU,
docs/28), and the post-impact remnant is hot/expanded (R_remnant 9086 km), so the disk is defined beyond
that. **58% is the DIRECTION** (rigid ~10% → deformable ~58%), NOT a converged number — the converged
value waits for the GPU N (stage 4). A first attempt with a too-head-on geometry merged with no disk and
mis-measured (counted the whole extended Earth as "disk" — 89%); that artifact was rejected and the
measurement fixed to the perigee-above-remnant criterion.

**Verified.** Full fast suite 151/151; wasm builds. Stages 1→3c all green.

---

## 2026-07-17 — Realignment stage 3a: dynamical SPH — energy equation + artificial viscosity (docs/33)

**What.** Turned the isothermal planet into a full thermodynamic SPH body for the impact: added to
`hydrostatic.rs` (1) the **SPH internal-energy equation** `du_i/dt = ½ Σ_j m_j (P_i/ρ_i²+P_j/ρ_j²+Π_ij)
(v_i−v_j)·∇W` — the thermodynamically consistent partner of the momentum equation, so compression does PdV
work → heat; (2) **Monaghan artificial viscosity** Π_ij (α=1, β=2) for shock capture (without it SPH
particles interpenetrate at a shock and the impact heating is wrong); (3) an **energy-conserving KDK
leapfrog** `step(dt)` evolving position, velocity, AND internal energy (vs the damped `relax_step`); and (4)
an **adaptive Courant timestep** `courant_dt` from the live compressed sound speed.

**Verified (native, #[ignore], ~67 s).** `a_head_on_collision_conserves_energy_and_shock_heats`: two 400 km
basalt bodies, **relaxed to equilibrium first**, collide head-on at ±1.5 km/s —
- **Total energy (KE+IE+PE) conserved to ~3%** (a one-time injection at the shock front, then flat — the
  known SPH internal-energy-formulation shock error; 5% asserted bound).
- **Shock heating:** internal energy rose **4.9×** (bulk KE → heat), KE fell — the physics that vaporizes
  material and drives the disk.

**KEY LESSON (measured).** Colliding UNRELAXED spheres at 3 km/s TRIPLED the total energy (ΔE/E≈2) — the
startup non-equilibrium dumped into the shock; adaptive dt barely helped (so it wasn't CFL). Relaxing each
body first (Genda: "vibrations until v<100 m/s") + a moderate speed → 3% conservation. Real giant-impact
SPH always relaxes the bodies first; now we do too. Full fast suite 151/151; wasm builds.

**Why.** docs/33 stage 3: the two-body impact needs real shock thermodynamics (heating → vaporization → the
disk), not just contact. This is the integrator the deformable-Earth impact (3b/3c) runs on.

---

## 2026-07-17 — Realignment stage 2b: a differentiated iron-core Earth holds itself up (docs/33)

**What.** Built the layered/differentiated planet — an **Earth-mass iron-core + basalt-mantle** particle body
that holds itself in hydrostatic equilibrium as real matter. Rewrote `hydrostatic.rs` with the **Genda et al.
2012 method** (the fix for the earlier puff-up): **equal-mass particles** at the number density that recovers
each material's ρ₀, with a **per-particle adaptive smoothing length** `h_i ∝ (m/ρ₀)^⅓` (dense core sampled
finely, light mantle coarsely) and a symmetric per-pair `h_ij=½(h_i+h_j)`; per-particle EOS. `HydroBody`
gained `new_differentiated(core, mantle, core_r, total_r, u, N)`. Iron EOS updated to the verified/open
**Wissing & Hobbs 2020** compressed-branch refit (ρ₀=7850, A=128, B=181.5 GPa, a=0.5, b=1.28, E₀=14.25
MJ/kg); its vapor branch stays flagged provisional (stage-3 concern). Also fixed the EOS continuity test's
tolerance (it collapsed at iron's tension zero-crossing near E_iv — the function is continuous; smaller δ +
a bulk-modulus scale floor).

**Verified (native, #[ignore], ~326 s).** `a_differentiated_iron_core_earth_settles_compresses_and_
stratifies` (N=3000, M=5.96e24 kg):
- **COMPRESSES, does not puff up** — settled mass-weighted RMS **3973 km** from 5709 km initial (the old
  equal-volume prototype blew up to 15,700 km; the equal-mass fix is decisive).
- **Stratified:** iron core (mean r 2326 km) stays inside the mantle (4591 km); core settled ρ **15,591**
  kg/m³ (compressed above iron's ρ₀=7850 — real inner core ~13,000), mantle **5534** (real lower mantle
  ~4400–5500). Core denser than mantle ✓.
- **Hydrostatic balance rel 6%** at r=1986 km.
- **Central pressure 572 GPa** vs Earth's real **364 GPa** (Wissing & Hobbs 2020) — same ORDER (~1.6×).
  Honest caveats: coarse N=3000, Tillotson iron over-compresses at high P (a known Tillotson limitation), and
  basalt ≠ the denser perovskite lower mantle — so order-correct, not exact.
Stage 2a (single-material) re-verified green after the refactor — adaptive-h tightened its balance to rel
0.00–0.01. EOS 6/6; full fast suite 151/151; wasm builds.

**Why.** docs/33 stage 2: a planet that is real matter can shed its own mantle into the disk — the
prerequisite for dissolving the rigid boundary (docs/28 #1, docs/31). The differentiated Earth is the object
the impact (stage 3) will hit. Still isothermal (u fixed); the adiabatic energy equation is stage 3.

---

## 2026-07-17 — Research note: sourced EOS data + the differentiated-body method fix (docs/33)

Verification dig for the layered-planet params/method (some primary tables are book-only — Melosh 1989
p.234 — and Robin's linked review is paywalled). What I could source from OPEN literature:

- **Iron Tillotson (compressed branch), Wissing & Hobbs 2020 (A&A 635 A21), refit to Brown et al. 2000
  shock data:** ρ₀=7850, A=128 GPa, B=181.5 GPa, a=0.5, b=1.28, E₀=14.25 MJ/kg. (Vapor-branch E_iv/E_cv/α/β
  NOT given there — still need the primary Melosh table for those; but the compressed branch is all a static
  planet needs.) My current `eos::iron` has A=128 GPa ✓ but b, B, E₀ differ from this refit — update pending.
- **Real Earth-layer structure, Wissing & Hobbs 2020 Table 1** (their PREM fit — a validation dataset for a
  layered particle Earth): inner core ρ₀=7744/B₀=166 GPa, outer core 6920/115, lower mantle 4121/231,
  transition 3622/160, asthenosphere 3380/130, crust 2300/100; M=5.97e24 kg, central P=**364.1 GPa**,
  T_c=5300 K. (A is ≈ the bulk modulus B₀, so these cross-check the Tillotson A values.)
- **Basalt Tillotson: VERIFIED, Benz & Asphaug 1999 Table 2** (exact match to `eos::basalt`).
- **Differentiated-body METHOD, confirmed from Genda et al. 2012 (the puff-up fix):** SPH particles all
  **equal mass**, placed on a **3D FCC lattice** (iron inside, rock outside), internal energy set to
  **1.0×10⁶ J/kg**, relaxed until velocities < 100 m/s. My equal-VOLUME/unequal-mass init was the bug.

Still blocked (needs the primary Melosh 1989 p.234 table or paywall access): full Tillotson sets (esp. the
vapor branch) for **granite, dunite, and iron**. Flagged provisional in `eos.rs`.

---

## 2026-07-17 — Honesty pass: EOS parameter provenance + stage-2b puff-up (docs/33)

**What.** Two honest corrections while extending stage 2 to a layered/differentiated planet (stage 2b):

1. **EOS parameter provenance.** Stage 1's tests verify only SELF-CONSISTENCY (cold P=0, K=A, continuity),
   NOT agreement with the literature — so a wrong-but-self-consistent parameter passes. I had written the
   Tillotson params from memory and labeled them "cited." Verified what I could: **BASALT matches Benz &
   Asphaug 1999 (Table 2) exactly** (ρ₀=2700, A=B=26.7 GPa, E₀=487, E_iv=4.72, E_cv=18.2 MJ/kg, α=β=5) —
   which is why stage 2a settled cleanly. GRANITE, DUNITE, IRON I could NOT verify online (papers cite
   Melosh 1989 p.234 but don't reproduce the table; PDFs weren't text-extractable), so `eos.rs` now flags
   them **PROVISIONAL — unverified against the primary table**. One confirmed fix: dunite ρ₀ 3500 → **3320**
   (Chau et al. 2018). No false "cited" claim stands.

2. **Stage 2b (differentiated iron-core + peridotite-mantle body) PUFFED UP** — RMS radius blew from 2000 km
   to ~15,700 km, mantle density collapsed to 507 kg/m³. The prototype's assertions were too weak and it
   FALSELY passed; I reverted it. Two likely causes, both flagged: (a) the equal-volume / **unequal-mass**
   SPH init corrupts density at the core–mantle interface — proper differentiated bodies need **equal-mass
   particles + adaptive smoothing length** (standard SPH); (b) a bad transcribed parameter (dunite `cap_b`
   is suspect). Deferred until both are resolved: verified params + equal-mass/adaptive-h init.

**Verified.** EOS self-consistency 6/6 still green after the dunite-ρ₀ correction; single-material stage 2a
(basalt, verified params) stands as the solid milestone. Stage 2b reverted, not shipped.

**Why.** No-fudge (docs/23): don't claim "cited" without verifying, and don't ship a test that passes on a
physically wrong (puffed-up) body. Recorded the real state rather than a green checkmark.

---

## 2026-07-17 — Realignment stage 2: a particle planet holds itself up (self-gravitating EOS body, docs/33)

**What.** Added `hydrostatic.rs` — a self-gravitating condensed-matter body that holds itself in hydrostatic
equilibrium as REAL MATTER (a cloud of particles), instead of the rigid analytic boundary the impact scene
uses (docs/28 root cause #1). It is the "merge" docs/32 §3 identified: it COMPOSES the shared kernels rather
than forking them — `eos::Tillotson` pressure (stage 1) + the one SPH kernel `atmosphere::sph_w/dw` +
`bhtree::BarnesHut` self-gravity. `HydroBody::new_sphere` fills a sphere with equal-mass particles at ρ₀,
each with `u=c·T`; `relax_step` settles it (damped) under self-gravity + the symmetric SPH-EOS pressure
force `a=−Σm(P_i/ρ_i²+P_j/ρ_j²)∇W` with `P=Tillotson(ρ,u)`. The only new physics is the condensed EOS; at
unification (docs/33 stage 5) this folds INTO `Aggregate` so a planet and its debris are one particle
system — for now it's a focused, independently-verified module (correctness-first).

**Verified (native, #[ignore], ~215 s).** `a_self_gravitating_eos_body_settles_into_hydrostatic_balance`:
a 1500 km basalt body (N=3000) relaxed under self-gravity + Tillotson pressure —
- **Stable:** settled RMS radius **1383 km**, spread **1.1%** over the last steps (no collapse/explosion).
- **Hydrostatic balance pointwise:** dP/dr vs −ρ(r)·g(r) [g=G·M(<r)/r² from the enclosed particle mass] —
  at r=484 km, −902 vs −1081 (17%); at r=761 km, **−1660 vs −1617 (3%)** — right sign, within SPH operator
  tolerance (cf. atmosphere.rs's 3D balance at ~35%).
- **Central pressure 2.29 GPa** vs the uniform-density self-gravity estimate 3.17 GPa — same order, a real
  planet pressure.
Full fast suite 151/151; wasm builds. Isothermal (u fixed) this stage — the adiabatic energy equation
under compression is the stage 2b/3 refinement. Not yet in a scene.

**Why.** The prerequisite for dissolving the rigid boundary (docs/28 #1, docs/31): a planet that is real
matter can shed its own mantle into the disk. Proves the merge works before touching the tested `Aggregate`.

---

## 2026-07-17 — Realignment stage 1: the Tillotson condensed-matter EOS (docs/33)

**What.** Added `eos.rs` — the **Tillotson equation of state**, `P(ρ, u)` for condensed matter across cold /
shock-compressed / decompressed / vapor states in one closure (the giant-impact standard: Tillotson 1962;
Melosh 1989 App. II; Benz, Cameron & Melosh 1989). This is the missing physics docs/32 §5 flagged: solids
previously resisted compression only via a linear-elastic contact penalty (E·r/m) and planet densities were
declared constants, so shock-compressed rock had no way to develop pressure from its density. `Tillotson`
carries the cited parameters for **granite, basalt, peridotite (dunite/olivine analog), and iron**;
`pressure(ρ,u)`, `sound_speed_sq(ρ,u)` (central-difference, for CFL + bulk-modulus readout), and
`for_material(name)` lookup. Params live in `eos.rs` for now; migrating them into `data/materials.json` (a
`tillotson` block beside `thermal`) is the flagged source-of-truth follow-up (docs/04).

**Why.** The keystone of the realignment (docs/33): ONE pressure law spanning solid→liquid→vapor, replacing
the ideal-gas-vapor + linear-elastic-penalty + declared-density patchwork. The SPH pressure-force machinery
(`aggregate`/`atmosphere`, `a=−Σm(P_i/ρ_i²+P_j/ρ_j²)∇W`) is untouched — only the `P(ρ,u)` it evaluates
changes — which is why a self-gravitating condensed-matter planet (stage 2) is a merge, not new machinery.

**Verified (native, TDD — 6 tests).** `cold_reference_state_has_zero_pressure` (P(ρ₀,0)≈0);
`cold_compression_gives_the_bulk_modulus` (K=ρ·dP/dρ at ρ₀ matches each material's A within 2% — a REAL
bulk modulus, not a contact-spring surrogate); `compression_monotonically_raises_pressure` (stiffens to GPa
scale — the impact regime); `hot_expansion_relaxes_toward_vanishing_pressure` (fully-vaporized expanded
parcel → the ideal-gas limit a·ρu); `pressure_is_continuous_across_the_vaporization_boundaries` (no jump at
E_iv/E_cv); `sound_speed_is_real_and_of_the_expected_order` (c≈√(A/ρ₀), km/s). Full fast suite 151/151; wasm
builds. Not yet wired into any scene (stage 2 builds the self-gravitating planet on it) — nothing to
rig-watch/deploy yet.

---

## 2026-07-17 — Architecture map + first-principles realignment plan (docs/32, docs/33, CLAUDE.md)

**What.** Mapped the whole engine and wrote it up for future Claude sessions (Robin: too many "surprises"
about what already exists). Four parallel readers covered the physics core, terrain/atmosphere, scene/render/
GPU, and docs/build/deploy; synthesized into **docs/32-architecture-map.md** (module-by-module with
`file:line` anchors, the shared-laws-vs-forked-solvers map, the EOS inventory, the birth-of-the-Moon scene
trace, and the workflow rules), a concise auto-loaded **CLAUDE.md** pointing to it, and
**docs/33-architecture-realignment.md** — a staged plan to realign the architecture to Integrity's
principles (Robin's three framings: material physics scalable · calculations tiered on energy scale ·
everything a natural product of the real physics).

**Key finding.** The physics *laws* are already unified and scale-invariant (`granular::Contact`, the SPH
kernel, `Furrow` excavation, `plough_loft`, `Body`, `LayeredBody`); the *solvers and containers* are FORKED
— two container universes (CPU `Aggregate` f64 vs voxel-`World`/GPU f32), four integrators over one law, the
rigid-boundary fork (Earth is a penalty sphere, not particles — docs/28 #1), and **no condensed-matter EOS**
(solids resist via a linear-elastic contact penalty; planet densities are declared constants). A
self-gravitating EOS planet turns out to be a MERGE, not new machinery: `atmosphere.rs`'s verified SPH
pressure kernel + `bhtree.rs` self-gravity + `aggregate.rs::apply_thermo` energy equation, with the ideal-gas
EOS swapped for a Tillotson EOS — only the EOS is genuinely new.

**The realignment (docs/33).** One particle/material engine every scene drives: one container (bulk forms
are the coarse *energy tier* of the same particles, not a separate universe), one pressure law (Tillotson EOS
spanning solid→liquid→vapor, replacing the ideal-gas + linear-elastic + declared-density patchwork), one
energy-tiered stepper (fidelity T0 bulk → T1 quasi-static → T2 granular+thermal → T3 full EOS shock/vapor,
selected by energy density vs the material's own thresholds — generalizing docs/08/13 spatial LOD to
energy-tiered physics via the docs/16 awake-set). Staged correctness-first: (1) Tillotson EOS module +
tests, (2) self-gravitating EOS planet vs planet.rs's analytic hydrostatic profile, (3) two-body impact both
bodies as particles → re-measure the isotopic crisis, (4) GPU-resident unified stepper at N~10⁵, (5) unify
the containers, (6) formalize the energy-tiered awake-set. Full-particle-Earth is milestones 2–3.

**Why.** Robin's directives: all particle physics in ONE scale-invariant module; build the hard correct
physics first (GPU/full-res if needed), optimize physics-faithfully later; everything a natural product of
the real physics. The map stops the rediscovery; the plan makes the full-particle-Earth build the forcing
function of the realignment rather than a side quest.

**Verified.** Docs only — no code change. Existing suite unaffected.

---

## 2026-07-16 — The isotopic crisis: physics says proto-Earth spin is NOT the lever (docs/31)

**What.** Opened the isotopic crisis (docs/31, "Option C"): the canonical impact makes a **Theia-dominated**
disk, but the real Moon is isotopically Earth-like. Tested **Ćuk & Stewart (2012)'s** proposed resolution —
a *fast-spinning* proto-Earth flings its own mantle into the disk. Implemented proto-Earth spin honestly:
the excavated Earth cap is surface mantle that was **co-rotating before the impact**, so each `SOURCE_TARGET`
grain is now born with `ω × (pos − centre)` (added in `build_impact_debris_scaled` before the ploughing
loft, so the momentum exchange acts on the real pre-impact velocity; `earth_omega = 0` is byte-identical to
before). Scene wired: `lib.rs` converts `spin_l → ω = L/I` (solid sphere) and passes it, default **zero**
(unknown IC, flagged) — nothing changes on screen; the plumbing just lets a spin be *explored*.

**MEASURED (physics deciding against the hypothesis).** `a_fast_spinning_protoearth_makes_the_disk_earth_
derived` (#[ignore], N=256+512, 3000×2 s), non-spinning vs a 2.3 h-day proto-Earth (ω·R ≈ 4835 m/s):
- ω=0    : Earth **0.162** | Theia 1.241 M☾ → disk is **12 % Earth**
- ω=fast : Earth **0.181** | Theia 2.412 M☾ → disk is **7 % Earth**

A fast spin lofts *slightly* more Earth material (0.162→0.181) and injects a lot of angular momentum, so the
whole bound disk grows (1.40→2.59 M☾) — but it retains proportionally **more Theia**, so the Earth *fraction*
FALLS, 12 %→7 %. **Spinning the target does not resolve the crisis in our model.**

**Why — and the real lever.** Direct consequence of docs/28 root cause #1: **Earth is a rigid boundary**, so
the only Earth material that can reach the disk is the small excavated cap. The actual Ćuk & Stewart
mechanism is a spinning proto-Earth shedding its **bulk mantle** — which a rigid analytic sphere cannot do.
So 7 % is a LOWER BOUND the rigid boundary imposes, and adding spin only speeds up the material that *is*
free to move (overwhelmingly Theia). The honest resolution needs **Earth-as-deformable-matter** (docs/28 #1)
or **vapor-phase Earth↔Theia mixing** (now partly reachable via the SPH vapor field, docs/26/27) — NOT
target spin. Documented in docs/31 with the next experiments.

**Why.** No-fudge (docs/23): we set a physical initial condition (spin) and let the disk provenance EMERGE;
when it emerged *against* the hypothesis we recorded that, and the test now asserts only the robust mechanics
(spin ⇒ larger bound disk) plus the measured ceiling (fraction does not rise), printing the provenance split.

**Verified (native).** Full fast suite 145/145; the measurement test green with the corrected (measured)
assertions; wasm builds; scene byte-unchanged at the default zero spin.

---

## 2026-07-16 — The accelerated compute module: neighbour grid + Barnes–Hut + block timesteps (docs/30)

**What.** Built the reusable **accelerated particle compute module** (docs/30) so the impact disk can run
at high N without the O(N²) wall — a general substrate (any particle system: weather, clouds, fluids), not
an impact special-case. Four stages, each its own crate/module with a brute-force fallback below a size
threshold and a test that pins it to the exact/near-exact reference:

- **Stage 1a/1b — neighbour grid** (`neighbors.rs`). A spatial-hash `NeighborGrid::build(pos, cell)` +
  `for_each_pair` that finds every short-range pair in O(N) instead of O(N²), then wired into the contact
  and SPH density/pressure loops (one `sr_grid` built per step from shared `sr_pos`/`masses`). Brute-force
  below 512 bodies. Test: `grid_finds_exactly_the_brute_force_pairs` (exact — the grid is not an
  approximation).
- **Stage 1c — Barnes–Hut self-gravity** (`bhtree.rs`). An octree caching per-node COM+mass; a particle
  uses a node as ONE source when its angular size `(2·half)/dist < θ` (θ=0.5), turning O(N²) self-gravity
  into O(N log N). Same Plummer softening as the direct sum — the same physics, grouped. Test:
  `barnes_hut_matches_brute_force_within_theta_bound` (RMS < 1% at θ=0.5; θ→0 recovers brute force to 1e-9).
- **Stage 3 — block timesteps** (`aggregate.rs`). A per-particle timestep criterion (`particle_timesteps`:
  √(ε/|a|) free-fall, capped by the |v|/|a| turnaround), then a hierarchical **block KDK** integrator
  (`step_block`): power-of-two rungs, the quiescent disk coasts while the shocked/vapor core sub-steps.
  The subset-force pass (`accelerations_masked` + `BarnesHut::accelerations_active`) recomputes gravity
  only for the bodies being kicked this sub-step — O(N_active log N). Thermo (PdV cooling, radiation,
  phase flip, dissipation heating) was extracted into `apply_thermo` and now runs each sub-step, so
  `step_block` is a faithful full-physics drop-in for `step()`. Wired into the space scene.

Also this pass: the impact scene now runs at **high N (512 debris + 1024 cap)** with the cap-mass fix
restored (`cap_mass` summed from the real per-grain target masses, not the `moon_mass·CAP_N/DEBRIS_N`
bookkeeping that the 07-15 entry flagged as ≈6.5× high); and two **watching** tools so the agent can see
what Robin sees — `rig/birth_shot.mjs` (headless-Chromium screenshots of birth.html at timed marks) and a
"📷 Share view" button on the space band that POSTs the live canvas.

**Why.** docs/30: temporal + spatial coherence is the "MPEG for physics" — most of the cloud barely moves
per step (the block scheduler's coasting rungs are the delta-frames; the grid/tree are the spatial
compression). Getting the disk to lunar-mass resolution needs O(N log N), and the module has to be generic
because the same substrate runs every future particle system. No-fudge (docs/23): every accelerator is
proven against its exact/θ-bounded reference, so speed never changes the answer.

**Verified (native).** Full suite green; `grid_finds_exactly_the_brute_force_pairs`,
`barnes_hut_matches_brute_force_within_theta_bound`, `contact_grid_matches_brute_force`,
`particle_timesteps_shrink_with_acceleration`, `step_block_conserves_energy_and_matches_global_dt`, and
— the decisive one — `birth_impact_with_step_block_reproduces_the_disk`: the REAL coupled impact gives
**global step() 0.772 M☾ vs block step_block 0.788 M☾** (matches). `step_block_speedup_bench` measures
**5.5× faster** on an aftermath-shape cloud (1330 ms → 241 ms). On-screen: deployed to
integrity.bothead.net (build 20260716.081104) and rig-watched — the disk forms and evolves identically to
the global integrator (T+24m: 2.44 M☾ in 42 accreting moonlets, Earth-origin material aloft), no regression.

---

## 2026-07-15 — Vapor gets a real pressure field: SPH + a latent-heat reservoir (docs/26/27, docs/28 item 5)

**What.** Replaced the vapor "overlap hack" with a real **SPH pressure field** so the impact-generated
vapor expands and cools as a gas from first principles, not a scripted push. `aggregate.rs`: a cubic-spline
kernel gives each vapor particle a density ρ=Σm_jW(r,h); pressure P=ρ·R_s·T; a symmetric,
momentum-conserving pressure force; and a PdV energy equation so expansion does real work and the gas
cools itself. Then a **latent-heat reservoir** (docs/28): the pressure reads the *thermal* temperature
`T − L_v/c`, so the energy locked in the vaporization latent heat is not double-counted as pressure — the
vapor holds heat honestly on the phase boundary instead of over-puffing. Also shipped the
`disk_orbit_vs_resolution` diagnostic sweep (the disk grows toward lunar mass with N: 0.77→1.27→1.41 M☾ at
N=384/768/1536).

**Why.** docs/26/27: the atmosphere/vapor must be *matter under its own pressure*, not a visual. The old
overlap repulsion was a fudge (docs/23); SPH is the honest continuum form, and the latent-heat correction
keeps the first law intact across the solid↔vapor phase change (docs/28 item 5).

**Verified (native).** `vapor_sph_expands_and_cools_conserving_energy` — a hot vapor ball expands under
its own pressure and self-cools (80k → 18.5k K), total energy conserved to within drift; the latent-heat
fix dropped a spurious vapor↔vapor dissipation heating that had inflated both temperature and disk mass
(disk 0.066 → 0.132 M☾, peak T 52k → 18.5k K — honest physics over the bigger-but-wrong number). Full
suite green.

---

## 2026-07-15 — The Moon becomes Earth-derived: a momentum-conserving loft breaks the 0.000 deficit

**What.** Closed docs/28 step 3. Earth (target) material now LOFTS into the bound proto-lunar disk —
**Earth 0.083 M☾ | Theia 0.551 M☾** aloft, where it had measured a dead **0.000 M☾ Earth** at every
resolution (the "nothing is taken from Earth" deficit). The Moon is now genuinely Earth-derived, as the
isotopes demand — and it emerged from conserved mechanics, no dial. Two coupled fixes:

- **Physical cap mass (docs/28 item 4).** The excavated cap was materialized at a bookkeeping **2× the
  impactor** mass; it is now real **ρ·V** — each grain an equal slice of the furrow's half-ellipsoid volume
  times the LOCAL density at its depth (≈ 0.31× the impactor). `furrow_target_grains` sets it; the energy
  cap and per-grain contact use each grain's real mass.
- **A momentum-conserving loft in the SHARED particle physics** (`granular::plough_loft`, not the impact
  builder — Robin: "added to global particle physics"). When a fast body ploughs slower target matter, the
  along-track (tangential) momentum is shared inelastically toward the impactor↔cap **centre-of-mass**
  velocity — the physical maximum drag, no free dial — and what the cap gains the impactor loses, so
  Σ(m·v) is **exactly** conserved. Only the along-track component is touched (radial rebound + gravity keep
  theirs). This is the same reverted "COM drag" from 2026-07-14 that made it WORSE — the ONLY thing that
  changed is the cap mass: at the fudged 2× the COM speed collapsed to v_t/3 (sub-orbital, gutted the
  disk); at the physical 0.31× it is ~0.76·v_t ≈ near-orbital, so Earth material joins the disk while the
  impactor barely slows. The cap-mass fudge, not the mechanism, was the blocker all along.

One law for every band: a terrain meteor and a giant impact both loft their excavated matter through
`plough_loft` (space-band wired now; terrain wiring is a flagged follow-up).

**Why.** docs/23/24 no-fudge: the loft is real ploughing momentum, declared HONESTLY as a conserved
transfer (the µs shock is sub-resolution at any N — docs/24 #1), never a scripted velocity.

**Verified (native).** `plough_loft_conserves_momentum_and_lofts_the_lighter_target` (Σ tangential p
unchanged; cap dragged up, impactor slowed; radial untouched; vertical = no-op). **Full suite 144/144** —
every disk guardrail (birth peak-aloft > 0.3 M☾, emergent day 2–14 h, theia) still holds, so the honest
mass + loft did not detune the disk. On-screen rig-watch (birth.html) is the remaining check — pending
Robin's eyes / a rig in this env. FOLLOW-UPS (flagged, not papered over): the lib.rs interactive-scene
mass bookkeeping (`cap_mass = moon_mass·CAP_N/DEBRIS_N`, now ≈6.5× high) and terrain-band `plough_loft`
wiring.

---

## 2026-07-14 — Measured: "raise N" does NOT loft Earth material (the disk deficit is a mechanism, not a resolution, problem)

**What.** Investigated docs/28 step 3 (progressive excavation) — why the proto-lunar disk is ~100%
impactor ("nothing is taken from Earth"). Made the impact resolution a real knob
(`impact::build_impact_debris_scaled(.., debris_n, cap_n)`; the const `build_impact_debris_between`
delegates at the default 128/256) and added two `#[ignore]` measurement sweeps
(`disk_provenance_vs_resolution_sweep`, `disk_provenance_emergence_no_declared_ejection`). Then MEASURED
the bound-aloft disk composition across N — the honest test of the "raise N globally" hypothesis.

**Why.** Before spending the O(n²)→tree perf work that a global N increase would require, prove that more
resolution actually lofts Earth-derived material. It does not.

**Verified (measured, native).** Bound-aloft mass by provenance (M☾), 3000×2 s aftermath:
- Declared ejection ON: N=384/768/1536 → **Earth 0.000 / 0.000 / 0.000**; Theia 0.69 / 0.35 / 0.72
  (the Theia disk mass does not even converge — it is relaxation-noise-limited, the docs/28 collisionless
  ceiling, not resolution-starved).
- Declared ejection OFF (cap AT REST, contact ploughing must do the lofting): N=384/1536 →
  **Earth 0.000 / 0.000**; Theia 0.69 / 0.84.

**Earth material lofts in NONE of the six configurations.** The cause is provable and N-INDEPENDENT: a
grain launched from the surface needs a near-tangential speed ≥ the ~7.9 km/s circular velocity to hold a
perigee above the surface. The declared `Furrow::ejection` gives ~5.9 km/s at ~45° (horizontal ≈ 4.1
km/s) — sub-orbital, so every cap grain re-impacts, at any N. With the ejection OFF, contact ploughing
drives the resting cap DOWN and downrange into the planet, not up — the shock-driven excavation flow that
would loft it is sub-resolution at any feasible N (docs/24 problem #1), so it never emerges. **Conclusion:
the Earth-lofting deficit is a MISSING MECHANISM, not a resolution shortfall; "raise N globally" is not
the lever.** A separate dead end confirmed and reverted en route: a momentum-conserving "ploughing drag"
(impactor drags cap downrange toward the COM tangential velocity) makes it WORSE (both → 0.000) — full
inelastic sharing drops the impactor to v_t/3 and guts its own disk, and the cap only reaches ~2.2 km/s,
still sub-orbital.

**The real levers (for the next session / Robin's steer), all no-fudge (docs/23, docs/24):**
1. **Materials-honest contact.** Theia's *construction* is layered (iron core + peridotite mantle, as
   theorized), but its collision *physics* is bulk **basalt** for every grain (restitution 0.40, basalt
   density for grain radius, equal grain mass). That basalt restitution IS the disk's damping law. The
   aggregate contact already carries per-grain `mat_ids` and is momentum-conserving for ANY mass ratio
   (equal-and-opposite forces ÷ each own mass) — so per-grain real material + real ρ·V mass is viable at
   full resolution; it just needs the contact loop to read `mat_ids`. This also fixes docs/28 item 4 (the
   cap is ~6.5× over-massed: 2× impactor vs the physical ρ·V furrow ≈ 0.31× impactor).
2. **The docs/24 emergence subsystem** — deposit the impactor's momentum/energy as real compression so
   REBOUND lofts material (delete the declared `Furrow::ejection`). Since the µs shock is sub-resolution
   at any N, the honest form is a momentum-CONSERVING loft that gives near-track excavated Earth material
   *near-orbital tangential* velocity from the impactor's momentum (not the radial 45° script) — the
   corrected version of the reverted drag, unblocked once the cap mass is physical (item 1).

**Shipped this pass:** the N knob + the two reproducible measurement sweeps (all 136 native tests green;
the sweeps are `--ignored`, O(n²)). No physics claim shipped — the finding is the deliverable. On-device
rig-watch not required (nothing visual changed). NOTE: the Jul 12 render-truth fixes and the Jul 13
terrain-contact/furrow commits are still un-journaled — a catch-up entry is outstanding.

---

## 2026-07-11 — The engine watches itself: the rig, the profiler, and a 7× frame

**What.** The agent now verifies scenes with its own eyes before shipping them (Robin: "simulate
locally and watch — we've been through a lot of iterations you could have seen going wrong"). The watch
rig (`web/rig`): headed Chromium under xvfb (headless cannot composite WebGPU swapchains — the first
attempts photographed a blind rig, not a broken app), timed screenshots, a frame profiler, an fps probe.
First session of use, in order: proved the scenes render correctly; caught a post-impact DEATH SPIRAL
(one slow frame → 0.25 s backlog → 128 O(n²) substeps → slower still, pinned at 1 fps); profiled
advance() at 161 ms vs render() at 3 ms; and found the real culprit — `powf(-1.5)` libm calls per
gravity pair. Hardware sqrt: **161 → 22 ms/frame (7×)**; the native suite dropped 133 → 52 s too.
Substep budgeting ends the spiral (observable time dilates; the frame stays interactive). Camera opens
on the sun side (the night side is honestly black now) and rides the BOUND debris extent (escapees no
longer drag the view out to pixels). Watched verdict at T+13h aftermath: 32 fps, 354 → 62 fragments as
settled matter demotes into Earth, disk 0.48 M☾ in 3 moonlets — the on-screen numbers now match the
native emergence tests.

**Verified.** By watching. 91/91 native; profiler numbers above.

---

## 2026-07-11 — The Birth of the Moon: the SCENE (docs/27)

**What.** The proven giant-impact physics, now watchable: a new scene (**Birth of the Moon** in the scene
picker) opens ~5 real seconds before the strike at the close framing (25% of lunar distance), with a HUD
countdown that IS the simulation's own forecast (distance / closing speed from the live N-body state —
the same conservation-law machinery, read as a clock). Theia arrives with a real IMPACT PARAMETER
(0.87 of the contact radius at 6 km/s from quarter-lunar range), so the ~45° obliquity of the hypothesis
EMERGES from geometry + gravity at contact — never aimed. At the strike, both bodies materialize (Theia's
iron core + hot mantle; Earth's crust/mantle/outer-core cap), and the camera rides OUT with the ejecta —
view distance tracks the debris extent — to the wide whole-orbit framing, watching the lofted, bound,
perigee-raised material (0.55 M_moon in the native test) circularize into the proto-lunar disk. Replay
re-runs the encounter.

Also, for ALL impact scenes (Robin): a **T+ aftermath clock in SIM time** (y/mo/d/h/m/s at the scale the
number deserves) — the honest answer to "what timeframe are we watching?", since time-LOD means wall
time ≠ world time; and the pre-impact countdown for the birth scene. The impactor is now a first-class
parameter of the space band (radius/mass/profile drive CCD, excavation, rendering, materialization), so
the moon-drop is just one configuration of the same scene machinery.

**Verified.** 87/87 native (the physics is the previous entry's test); wasm + TypeScript build clean.
The choreography needs on-device eyes.

---

## 2026-07-11 — THE ANTITHESIS: the birth of the Moon (docs/27)

**What.** Robin: *"a mass impacted the earth and ejected the material that became the moon — I'd like to
see that happen. If it works, we can prove our system works."* The proof, as a passing native test: the
SAME impact machinery that shatters a falling Moon, run in reverse role — a Mars-sized differentiated
impactor (**Theia**: iron core + peridotite mantle, ~6.5e23 kg, declared like every other body) strikes
Earth **obliquely** at the mutual escape speed (~9.5 km/s; obliquity is what puts mantle on lofted
trajectories with angular momentum instead of straight up). Kepler alone would return every launched
fragment to its launch radius — it is debris-debris CONTACT and SELF-GRAVITY, already in the model, that
must raise perigees into orbit. Integrating the aftermath: **0.55 lunar masses of material ends up aloft,
bound, and perigee-raised above the surface — genuinely orbiting** (the theorized proto-lunar disk is
1–2 M_moon; 0.55 at 192-particle resolution is the right scale), while only 0.14 M_moon escapes. The
Moon-forming reservoir emerges from the declared bodies and the one contact law. Nothing was scripted;
the machinery was not told what a "disk" is.

Also: `build_impact_debris` generalized to ANY impactor/target pair of layered bodies (the moon-drop
scene is now just one parameterization), Theia added to the planet profiles, giant-impactor excavation
clamped to a hemispheric scale (flagged approximation). The interactive birth-of-the-Moon SCENE (5 s HUD
countdown, camera riding the ejecta out to watch the Moon form) is the next build on this physics.

**Verified.** `an_oblique_theia_impact_lofts_bound_material_the_protolunar_disk`; 87/87 native.

---

## 2026-07-11 — The exponential atmosphere EMERGES (docs/26 tests 1+2)

**What.** Air is now dynamic matter (`atmosphere.rs`): gas parcels whose resistance to compression is
their EQUATION OF STATE (ideal gas — the 1D column force is exactly F = A·ρ·R_s·T per slab), never an
elastic modulus. THE emergence result: a column of 200 equal-mass air slabs under gravity, started from
a deliberately WRONG exponential (2× the real scale height), relaxes to the real isothermal atmosphere —
**measured H = 8,446 m vs the analytic R_s·T/g = 8,427 m (0.2%)** — proving the profile is an attractor
of the physics, not an initial condition. And the settled column's basal pressure equals its weight
(100,266 vs 101,357 Pa — one real atmosphere from one real declared column mass): the docs/25 static
boundary condition is provably this dynamic model's limit. Also: `gas_contact_from_material` (K = γ·P
stiffness for the canonical contact law), R_s = 287 J/(kg·K) from the declared molar mass, and
free-expansion-in-vacuum (gas never clumps). Flagged next: the 3D SPH kernel density (the column is the
honest first resolvable case), then drag + entry glow (docs/26 tests 4–5).

**Verified.** `a_settling_air_column_finds_the_real_exponential_atmosphere` + 2 more; 83/83 native.

---

## 2026-07-11 — Every solid object is matter: the Moon gets the same treatment

**What.** Two representation asymmetries closed (Robin: "Every solid object in the universe is composed
of matter"): (1) the intact **Moon now renders as a grain shell** — its basalt crust at its measured
reflectance — exactly like Earth; no more smooth-sphere summary on one body and honest grains on the
other. (2) **Moon-vs-moon collisions use the same primitives as moon-vs-Earth**: swept CCD on the
pre-step relative path, the true contact state from the conservation laws (vis-viva + angular momentum),
an inelastic momentum-conserving merge at the contact configuration, and the dissipated energy
accounted. Nothing special-cases Earth anymore. Flagged next: materializing a moon-moon impact cloud is
the same `build_impact_debris` with the target's layered profile parameterized (today it samples Earth's
profile for the target and the Moon's for the impactor).

**Verified.** 80/80 native; wasm builds.

---

## 2026-07-11 — Physics/render decoupling: the simulation runs the world; the render just looks at it

**What.** The space band's physics no longer lives inside `render()`. The new architecture (docs/13 made
real):
- **`advance(real_dt)`** drives the PHYSICS from wall-clock time in fixed sim-timestep substeps whose
  COUNT (never size) varies with the elapsed real time. The physics rate is now independent of the
  display frame rate — a 30 fps client simulates the same world as a 120 fps one (previously the sim
  assumed 60 fps and ran half-speed at 30). Under overload the observable clock dilates (backlog is
  dropped) rather than corrupting the physics with an oversized step: time slows before truth breaks.
- **The renderer samples snapshots ~100 ms BEHIND the physics** (Robin: humans can't catch detail under
  1/10 s, so use that budget). Every event the render draws is already fully resolved — a collision can
  never be caught mid-lie by a frame boundary, structurally: the fly-past class of bugs is now
  impossible rather than patched. Snapshot interpolation gives smooth motion at any frame rate; the
  crater/shatter appear exactly when the RENDERED clock crosses the shatter instant.
- Physics is never triggered by, or dependent on, the visualization — it drives it (Robin's
  architectural invariant, verbatim).

Also fixed from Robin's render read: **"hollow earth"** — through the crater you could see the far side
of the crust from inside. The planet isn't hollow: the un-materialized bulk (physically the boundary +
gravity source) now renders as an opaque interior sphere at the depth the crater exposes — the top of
the outer core, self-lit at its REAL temperature from the layer profile. Through the hole you now see
glowing molten interior, honestly.

**Verified.** 79/79 native; wasm builds. Frame-rate independence and the lag are structural (wall-clock
in, snapshots out); on-device read pending.

---

## 2026-07-11 — The atmosphere's weight keeps the oceans liquid (docs/25)

**What.** Earth now declares only the MEASURED MASS of its atmosphere (5.15e18 kg); the surface pressure
emerges as that column's weight — ≈1 atm, never assigned. Materials gained Clausius–Clapeyron BOILING
curves (latent heat + molar mass, `thermal.molar_mass`) beside their Simon melting curves, and the phase
decision (`planet::surface_phase`) now covers solid/liquid/vapor. The consequences, all as passing tests:
288 K water under the emergent 1 atm is LIQUID; the same water in vacuum flashes to VAPOR at any
temperature (below the ~611 Pa triple point liquid has no regime — Robin: "water exposed to vacuum would
be wild", and the model now says exactly that); cold water freezes; water boils at ~366 K at 0.7 atm
(mountain physics for free). The airless Moon ⇒ no lunar seas, as observed. A failing test caught real
physics along the way: Earth's inner core briefly classified as "Vapor" because iron's boiling point was
a flat 1-atm fallback — pressure suppresses boiling even harder than melting, and with iron's real molar
mass boiling is COMPLETELY suppressed at 360 GPa (the fallback was the dishonesty).

**Why.** Same pattern as the molten core: declare real composition (now including the air), compute the
consequences. Also fixes the record on ocean colour: water renders with its measured near-black
reflectance — the "blue marble" is atmospheric Rayleigh scattering, which we refuse to paint. The
atmosphere today is a static boundary condition (pressure/phase); making it MATTER — drag, entry plasma,
Rayleigh blue, blast waves, evaporation cycling — is now the flagged next major milestone (docs/25
roadmap).

**Verified.** `the_declared_atmosphere_mass_weighs_in_at_one_atmosphere`,
`liquid_oceans_exist_under_an_atmosphere_and_boil_off_in_vacuum`; 79/79 native, wasm builds.

---

## 2026-07-11 — Layered planets: the molten core EMERGES from pressure (docs/25)

**What.** Planets are now DECLARED as their real construction and nothing else: concentric layers of real
materials (Earth: iron inner/outer core, peridotite mantle, basalt crust — PREM densities; Moon: small
iron core, peridotite mantle, basalt crust) with the observed geotherm as declared data. Everything else
is COMPUTED:
- **Gravity g(r)** — Gauss's law over the enclosed layer mass (peaks at the core boundary, zero at centre).
- **Pressure P(r)** — hydrostatic equilibrium integrated from the surface. Earth's centre comes out
  **≈360 GPa** (real: 364) and the core–mantle boundary ≈135 GPa from the declared densities alone.
- **PHASE** — each material got a pressure-dependent melting curve (Simon–Glatzel, published fits, new
  `thermal.simon_a/simon_c` in the materials DB). Phase = local temperature vs T_m(P). **Never assigned.**

**The emergence result (Robin's challenge: "that should be a natural artefact of gravity/mass/material
if we didn't fudge the composition"):** Earth's inner core comes out **SOLID** even though it is HOTTER
than the molten outer core — because the computed pressure pushes iron's melting curve above the
geotherm exactly there — while the outer core comes out **MOLTEN** and the mantle solid. The melt curve
crosses the temperature profile at the real inner-core boundary. Also: the declared layer densities
integrate to Earth's real mass and 9.8 m/s² surface gravity; the Moon's outer core comes out molten at
lunar pressures (flagged: the real lunar core is Fe–S, which melts lower than our pure-iron entry — we
use the upper published selenotherm; an Fe–S material is the refinement).

**Wired into the impact:** the materialized clouds now sample the layered bodies — each particle knows
its material (basalt crust / peridotite mantle / iron core) and its REAL internal temperature, so
excavating deep matter exposes rock and iron that glows because it genuinely is that hot. Earth's cap
reaches the top of the molten outer core (a Moon-scale impact digs that deep). Each fragment renders in
its own material's reflectance — the excavated composition is visible.

**Continents & oceans:** the render shell samples a 10°×10° land/ocean mask matched to the ~9° grain
spacing ("average area particles") — granite continents, water oceans, real reflectances. Honesty flags:
the hand-digitized mask over-represents land (~37% vs the real 29% — a cited dataset is the refinement);
ocean depth (~3.7 km) is far below one grain, so at this LOD water is the material of a grain's surface,
not a resolved layer; no planetary rotation yet, so the mask's orientation is arbitrary but consistent.

**Verified.** New `planet.rs` tests: declared composition → real mass + surface gravity; hydrostatics →
real central/CMB pressures; **molten-outer/solid-inner core emergence**; lunar molten outer core + solid
mantle; landmask places the major continents/oceans with a plausible area-weighted land fraction.
77/77 native, wasm builds.

---

## 2026-07-11 — Gauss interior gravity, emergent incandescence, and Earth rendered as matter

**What.** Three fixes, each traced from an on-device observation to missing physics (never a visual patch):
1. **Interior gravity obeys Gauss's law.** Debris that ploughed beneath the surface was sucked into the
   core ("the balls absorb into the centre") because the point-mass 1/r² is only valid OUTSIDE a planet.
   Inside, only the enclosed mass pulls: g(r) = GM·r/R³, linear to ZERO at the centre. The gravity source
   is now an extended body (1/r² outside its radius, Gauss interior inside) — no singular attractor.
2. **Incandescence is emergent — the hand-deposit pipeline is GONE from the planetary impact.** The
   impactor's fragments now simply CARRY the true contact velocity (they are the arriving body); the one
   contact law transfers momentum into the target's materialized matter, and the contact DISSIPATION
   (damping + friction) is routed into temperature (`granular::contact_dissipation` — energy is conserved,
   not destroyed, docs/20). A hard impact glows because the matter genuinely got hot. Measured: the cloud
   goes 83% → **100% gravitationally bound** through the collision, hottest fragment ~41,600 K (flagged:
   melt/vaporization energy sinks are not yet modelled at this scale, so the peak overshoots — the glow
   is real physics, the exact peak is not yet).
3. **Earth renders as its matter.** A smooth sphere is a representation lie once matter can be excavated —
   it hides the damage. Earth now draws as a shell of ~512 coarse grains (the honest low-res look);
   grains inside the materialized impact region are hidden, so the excavated void IS the crater and the
   glowing cap particles are the matter that used to fill it. Reset now un-shatters properly. Cosmetic
   skinning (an elastic surface over the blocks) is deferred until after the physics visuals are right.

Also: descent-follow camera (pure camera work — reads `moon_distance_km` from the N-body state, starts on
the whole-orbit framing, glides to a close-up at 25% of lunar distance as the Moon falls; manual zoom
overrides, Drop/Reset re-engage).

**Why.** Robin: "Do not bandaid visuals — fix the physics and then visualize them." Each visual wrongness
was a physics gap: no interior Gauss law, dissipation not becoming heat, a summary representation
(the sphere) hiding real state.

**Verified.** `interior_gravity_follows_gauss_law_not_a_point_singularity` (half depth ⇒ half g; centre
pulls ~nothing; exterior unchanged); `a_dropped_moon_impact_leaves_most_debris_gravitationally_bound`
(100% bound, hottest ≫ visible-glow threshold — incandescence emergent); 72/72 native, wasm builds.
On-device: Robin confirms the impact now reads correctly ("Much better!").

---

## 2026-07-11 — ONE collision law for all matter + the mutual impact + conservation-law contact state

**What.** Three connected pieces, closing out Robin's "this must define ALL collisions of ALL matter":
1. **The canonical contact law now governs aggregates too.** `granular::contact_accel` (spring + damping +
   Coulomb friction + cohesion — the physics of record for terrain grains and GPU debris) is now the
   contact force inside `Aggregate` as well; the new `granular::contact_from_material` is the ONE mapping
   from a real material (Young's modulus → stiffness, restitution → damping, friction, cohesion) to
   contact behaviour, used everywhere. Aggregate particles previously had gravity and bonds but NO
   contact — they interpenetrated freely, which is why the shattered Moon was an "exploding sphere in a
   vacuum". A surface velocity rule I'd added to compensate ("cancel the inward component") was a fudge
   (Robin caught it) — deleted; the bulk planet is now a conservative penalty boundary (a force, −∇U).
2. **The mutual impact (`impact.rs`).** At the strike we materialize BOTH bodies at the interface — the
   Moon as a rubble ball on the surface AND Earth's impact region as a cap of crust (same grain mass) —
   and deposit the Moon's real momentum + energy into the *combined* cloud via the same
   momentum/shock-heat/vapor pipeline as the terrestrial meteor. Earth's matter absorbs most of the
   momentum; crater, ejecta, fallback all emerge from the one contact law. Measured natively: **93% of
   the cloud stays gravitationally bound** — as the declared energetics demand (≈2e7 J/kg deposited vs
   ≈6.3e7 J/kg to unbind).
3. **Conservation-law contact state.** Robin observed "a large percentage of debris escapes" on-device,
   yet the model said 93% bound — the discrepancy was the INPUT: in fast-forward, the deposit used the
   Moon's velocity *after* a ~2000 s step that had carried it far past the surface — a garbage sample
   (**21,822 m/s vs the true 9,870 m/s → ~4.9× the honest energy**). New `orbit::contact_velocity`
   recovers the true state at the surface from the two-body conservation laws (vis-viva energy + angular
   momentum), dt-independent. The simulation FORECASTS the collision; it never samples garbage.
   Also: the frame now STOPS at a detected collision (the render can never show a body sailing past its
   own impact — the simulation drives the visualization and interrupts it).

**Why.** "Get the small stuff right, apply everywhere": one contact law, derived from declared material
parameters, at every scale — and dt-independence as a principle: what the physics concludes must not
depend on how coarsely we stepped or how fast the visualization runs.

**Verified.** `aggregate_particles_collide_via_the_canonical_law_and_conserve_momentum` (no pass-through,
momentum conserved, real rebound); `a_dropped_moon_impact_leaves_most_debris_gravitationally_bound`
(93% bound after the contact plays out); `contact_velocity_recovers_the_true_impact_speed_regardless_of_
step_size` (recovery within 2% at the browser's coarsest step vs +121% for the post-step sample);
71/71 native, wasm builds. Visual verdict pending on-device.

---

## 2026-07-11 — Materialize the Moon at impact: honest momentum, real 1/r² fall-back, incandescence for free

**What.** With tunneling fixed, the Moon reached Earth but "dinked on top and fell out the bottom, intact,
no ejecta" (Robin, on-device). Three honesty bugs in the shatter, all now fixed:
1. **Momentum was being dropped/mis-deposited.** First cut drove the debris with the Moon's full *incoming*
   momentum → the whole clump shot DOWN through Earth. I then tried zeroing the momentum — Robin caught it:
   *"drop the momentum sounds like fudge again."* Right. The honest model (Robin's framing): from orbit the
   Earth/Moon are *"really big single particles, an average of physical material properties"*; at impact we
   **materialize** the Moon into its constituent matter, and the fragments carry the Moon's REAL incoming
   velocity (Σmᵢv = m_moon·v — momentum conserved across the promotion, not dropped). The impact ENERGY
   disperses them symmetrically (net-zero momentum). **Earth's surface then transfers the inward momentum by
   CONTACT** — the same swept CCD primitive, now applied per-fragment (inward fragments stop on the ground →
   momentum to Earth; outward ones eject). "Get the small stuff right, apply everywhere."
2. **Fall-back/escape was faked by a uniform gravity field.** A baked uniform "down" wrongly forces even
   >escape-velocity fragments to fall back. Robin: *"Model parameters declare REAL physics… we MUST be
   faithful."* Replaced with a real **point-source 1/r² pull toward Earth's actual centre** (G·M_earth,
   from the masses the model already declares), softening kept tiny (2% R⊕) so the field is faithful where
   fragments live (r ≥ R⊕, contact-enforced). The escape/fall-back split is now EMERGENT, not imposed.
3. **Incandescence now comes free from the thermal state.** `deposit_impact` already computes each
   fragment's temperature; the space shader gained a self-emissive term and the debris is tinted by a
   blackbody ramp of its REAL temperature (dark→red→orange→white). Hot ejecta glows on the night side —
   nothing scripted.

Also added **📷 Earth / 📷 Moon** camera buttons (explicit frame-of-reference switch; "Camera on Moon"
frames the impact site once it shatters) toward Robin's zooming-FoR / "fixed camera 1000 m above the site"
goal.

**Why.** The vision, sharpened by Robin across this session: *all* Newtonian-scale laws should EMERGE from
faithfully-modelled matter — the engine answers "what if the Moon deorbited?" by tracking real materials,
so a child (and, ultimately, an embodied AGI) could *re-derive physics* from playing in it. Every fudge is
a false lesson. So the escape boundary must come from √(2GM/r), not a tuned knob.

**Verified.** New native test `aggregate::point_source_gravity_splits_escape_from_fallback`: a fragment
launched at 1.4×escape leaves for good (>10 R⊕); at 0.6×escape it arcs back and lands (apoapsis <2 R⊕) —
the threshold read straight from the declared M and G, with surface contact mirrored as in the render.
`cargo test -p engine` 66/66; wasm builds + deployed. The shatter VISUAL (scatter + glow) needs on-device
eyes. FLAGGED next: apply the swept CCD to the GPU granular contact (retire the `V_MAX` cap) — same primitive.

---

## 2026-07-11 — Swept collision (forecast the path): the dropped Moon no longer TUNNELS through Earth

**What.** The dropped Moon was shooting straight through the Earth and never colliding. Root cause (Robin
diagnosed it exactly): in fast-forward the Moon moves > an Earth-diameter per step, so the DISCRETE
contact test (are the surfaces overlapping *this* sample?) sees it outside at both samples and misses the
collision entirely — the trajectory was effectively faked, riding on a detection that never fires.
Fixed with **swept continuous collision detection**: `orbit::swept_first_contact(rel_old, rel_new, r_sum)`
solves for the fraction `t∈[0,1]` at which the body's straight path FIRST enters the contact sphere —
*when* it hits — regardless of step size. `OrbitDemo::render` now captures each moon's pre-step position,
runs the swept test after the step, and intervenes at the first-contact point (parking the point mass
there and, for moon 0, triggering the Stage-A shatter at the true impact site/energy).

**Why.** Robin: *"forecast with the simulation (know what will happen in real physics), model it with the
visuals"* and *"there is a difference between what we can render and what we can simulate."* The
simulation must KNOW the continuous path intersects the planet even when we sample/render it coarsely —
what we simulate must not depend on how coarsely we look. And: *"get the small stuff right, APPLY
EVERYWHERE"* — `swept_first_contact` is a pure-geometry primitive (segment vs. sphere), not orbit-specific.
The SAME tunneling is why the grain sim caps the vapor front at `V_MAX` (a workaround); CCD is the honest
general fix there too — flagged as the next application of this primitive to the granular contact.

**Verified.** `orbit::swept_contact_catches_a_body_that_tunnels_through_the_planet` (a −5→+5 pass through
the centre — both endpoints outside — is caught at t=0.4; a clearing path is `None`; already-inside is
t=0). `cargo test -p engine` 65/65; wasm builds. The Moon-collides VISUAL still needs on-device eyes.

**Open.** Apply CCD to the GPU granular contact (replace the `V_MAX` ejecta-speed cap) — the same
primitive, the "everywhere". And the Stage-A shatter visual + Stage B zoom-in remain to verify/build.

---

## 2026-07-11 — Moon-shot Stage A: the dropped Moon SHATTERS (emergent), instead of merging

**What.** In the space band (`OrbitDemo`), the de-orbited Moon now **shatters into a debris cloud** on
impact rather than the point-mass sphere silently merging into Earth. The frame the Moon first strikes,
its point mass becomes a **self-gravitating aggregate** of 64 basalt fragments filling the Moon's volume
at the impact site (`build_moon_debris`), and the impact energy — captured honestly at contact (~4.5e30 J)
— is deposited via the same `aggregate::deposit_impact` pipeline (momentum + shock heat + vapor). Because
that energy is ≫ the Moon's binding energy, the aggregate DISPERSES — no scripted destroy, just kick vs.
binding (docs/21). The fragments then arc under Earth's gravity (uniform toward its centre), some flying
out, some falling back — the ejecta curtain at planetary scale. They render as small basalt spheres at
their real positions; the intact Moon sphere stops drawing. The debris steps at a FIXED observable rate
(`DEBRIS_DT`, a time-LOD) so the fine event plays out at human speed, not the celestial fast-forward that
would disperse it in one frame.

**Why.** The moon-shot (docs/23): "de-orbit the Moon into [a spot], then zoom … and observe it was
destroyed" — with NO code that says destroy. The drop, the fall, the surface contact, and the honest
impact-energy accounting all already existed and were native-tested; the collision just rendered as two
spheres merging + a HUD number tagged "not yet materialised." This wires the tested aggregate-disruption
physics into the render so the shatter is finally *seen*, emergently. It's the celestial half; Stage B is
the zoom-in that materialises the local crater/ejecta from the same conserved energy (docs/19).

**Verified.** `cargo test -p engine` 64/64; wasm builds. The disruption physics itself is native-tested
(`aggregate::energy_above_binding_disrupts_it`, `an_impact_heats_the_core_and_shatters_the_aggregate`);
`build_moon_debris` feeds it the real impact energy. **The VISUAL is NOT yet verified** — a rendering
change can't be checked headlessly (docs/19: "needs on-device eyes"). Needs Robin's eyes + tuning of
`DEBRIS_DT`, `DEBRIS_N`, fragment size, and the fall-back/escape balance.

**Open.** Earth-side damage is still only the HUD verdict (no crater visual on the Earth sphere yet); the
debris external gravity is a uniform approximation (fine near the impact, coarse as it spreads); and the
whole thing is the CELESTIAL band only — the scale-relative zoom-in (Stage B/C) is still unbuilt.

---

## 2026-07-11 — Cohesive grain contact (the frictionless-graze fix, one property doing three jobs)

**What.** Added an ATTRACTIVE adhesion term to the grain contact law (GPU shader + native `granular.rs`
force-of-record): net normal force = repulsive spring − cohesion, so touching grains can now BOND (the
force pulls them together) until the bond lets go past a short range. `cohesion = 0` recovers the exact
old push-only contact. The friction load now includes the cohesion, so a touching/grazing pair has a
real normal load — and therefore friction. `c_cohesion` is derived from `Material::cohesion`, converted
to a per-mass adhesion and capped at a granular ceiling (loose debris is already fractured — rock grains
keep only surface adhesion, they must not re-weld into solid). Reused the dead `c_max_accel` param slot,
so no struct-layout churn.

**Why.** Robin caught that a grain placed at *exactly* zero overlap grazes frictionlessly — friction is
`μ·N` and `N = k·overlap = 0` there. Her instinct: "surely there's a property of matter that ensures
this never happens unless the particles are separated?" There is — **cohesion**, a real material
property already in `materials.json` that we used for solid bonds but not loose-grain contact. It closes
the graze (touching ⇒ bonded ⇒ normal load ⇒ friction), it's *why* soil holds a slope dry sand can't
(the same thread as the granite-cliff/talus split), and it's part of what holds a planet together
against its own gravity — a prerequisite for the Moon-onto-vacuum-Earth moon-shot.

**Verified.** New `gpu-verify` foundational test **F8**: a gentle separating nudge is HELD by the bond
(1.00 m), a hard nudge BREAKS it (6.84 m), a cohesionless pair DRIFTS apart (2.00 m). Native
`granular::cohesion_bonds_touching_grains_and_raises_friction`: a just-touching cohesive pair is pulled
together and a zero-compression graze has friction, while dry stays frictionless. `cargo test -p engine`
64/64; wasm builds; no scene regression (scenes default to cohesion = 0).

**Open.** Cohesion is a single representative value (like friction) — a per-particle/mixed-material
cohesion is a later refinement; and terrain contact doesn't yet carry cohesion (grains adhering to the
ground), flagged.

---

## 2026-07-11 — Emergent impact end-to-end: momentum-conserving contact, terrain-as-matter, drag fudge deleted

**What.** A long arc turning the impact from scripted fudges into emergent particle physics (`docs/24`),
capped by a foundational test suite that caught a core-model bug and a fix that scaled the whole thing.

- **Terrain-as-matter (Path B).** The meteor no longer carves a crater and scripts ejecta velocity. It
  MATERIALIZES the impact region into grains at rest (`matter::materialize_region`), deposits the
  meteor's real momentum as an impulse (`deposit_impulse`), and the rest of ½mv² as radial-gradient
  **shock heat** (`deposit_shock_heat`, filled core-first so a sub-grain impactor's energy actually
  vaporizes a plasma core instead of smearing below threshold). Vaporized matter **expands** and throws
  the ejecta (`deposit_vapor_expansion`) — Robin's insight that at 17 km/s the crater is driven by phase
  transition (gas pressure), not elastic rebound; the KE was already in the sim as shock heat we were
  radiating away. Added estimated thermal data for the granular soils (they couldn't vaporize before).
- **Momentum-conserving contact solve (the core fix).** A two-particle test (`gpu-verify` F5) exposed
  that the directional-implicit solver damped each grain's ABSOLUTE velocity, so a 20 m/s head-on
  collision lost ~74% of its momentum — hidden by every pile/crater scene (slow ⇒ ~0 COM velocity).
  Fixed by a derived neighbor-coupling term `Sv_nbr = Σ S·v_neighbor` in the RHS; the pair's COM velocity
  now telescopes to conserved. This alone made stepped terrain conserve energy and DEEPENED the emergent
  crater ~5× (3 m → 14.7 m) — ejecta finally keep their momentum.
- **Conservative terrain + steep materialization.** Replaced the min-translation terrain penalty (whose
  normal FLIPPED at voxel edges, injecting energy) with a smooth bilinear surface and the exact −∇U
  penalty. Vertical walls a heightfield still can't represent become grains
  (`materialize_steep_terrain`) — but only where the material is too weak to hold a cliff (critical
  height ≈ σ/ρg): dirt slumps to talus, **granite holds as a real cliff** (Robin's antithesis, emergent
  from strength).
- **DRAG FUDGE DELETED** (`matter::DRAG` 0.9995 → 1.0). It bled 62%/s of a vacuum particle's speed
  (foundational test) and was masking the non-conservative terrain; with the three fixes above the core
  no longer needs it — a vacuum particle keeps its momentum.
- **Everything couples honestly.** `aggregate::deposit_impact` (probe/bodies) rewritten to the SAME
  pipeline (momentum + heat + vapor) — the last scripted `√(2·0.3·e/ρ)` kick is gone; the meteor couples
  into EVERY body via `couple_impact_to_bodies`, not a hardcoded probe. Removed the cosmetic
  `spawn_vaporized_meteor` (a scripted 22 m/s clump that looked like an intact meteor and double-counted
  momentum). Restitution is now derived from `Material::restitution` via a θ-method contact integrator.

**Why.** Robin's directives drove it: *"trust physics; hunt for what we're missing, don't fudge"*;
*"crater size should be emergent and observable, not imposed"*; *"a meteor is an exaggerated test of the
same physics as a footfall or a feather"*; *"no fudge in the core models"*; and the clincher — *"test
every aspect of the fundamental interactions of particles; get the small stuff right and the universe
scales."* The foundational suite proved it: a two-particle collision plus a derivation beat the solver
that "looked stable and passed every scene."

**Verified (RTX 2070 headless + native).** New `gpu-verify` foundational block F1–F7 (Newton's 1st/2nd/
3rd, momentum-conserving collision, friction≈μg, touching↔separated sweep) all PASS in true vacuum;
grain-grain energy conservation (I-flat), stepped-terrain conservation (I), emergent crater (M, 14.7 m
deep). `cargo test -p engine` 63/63; wasm builds. New native tests: materialize/impulse/shock-heat/vapor
conservation, steep-terrain materialization + the granite-cliff antithesis, restitution→damping.

**Open (honest, flagged).** (1) A granite cliff a heightfield still can't contact conservatively should
become a COHESIVE aggregate (grains + bonds) — rigid AND conservative. (2) Friction runs ~35% strong
(F6 ratio 1.35 vs μg) — the same over-sticky friction behind the repose under-/over-prediction (scene
D). (3) Crater size is LOD-capped (materialize cap) below the physical scale. (4) Dissipated energy →
heat → radiation still dropped (flagged in-shader). (5) Soil thermal values are composition estimates,
not cited.

---

## 2026-07-09 — North star + a reverted fudge; the engine's name: "Integrity"

**What.** While bringing GPU debris up (docs/22), a play-test exposed that a meteor doesn't destroy the
probe, and I reached for a special case — `if probe within crater { obliterate }`. Robin: "if
everything is real, the probe should have just been destroyed on impact on its own; the fact we have to
correct that concerns me." She's right — that's a **fudge**. **Reverted it.** The real problem: the
probe is the **last bespoke object** (a rigid `body::Sphere`), not matter, so `matter::impact` can't
see it. Wrote `docs/23`: the north-star demo — **a metal ball at ground zero, de-orbit the Moon into
it, zoom in and observe the ball was destroyed** — with NO code that says "destroy the ball." It's
destroyed because the impact energy really reaches it and exceeds iron's thresholds (`damage`). The fix
is to make the probe **real matter** (a cohesive aggregate / voxel body), so gravity, contact, impact,
`damage::classify`, and emission all act on it emergently — no special cases.

**Name.** Robin is naming the engine **"Integrity"** — fitting: it's the operating invariant (every
value traces to real physics or is flagged; no fudge), and reverting the special case is exactly it.

**Also (shipped this session, verified/native):** terrain now uses planetary **surface gravity**
(uniform down, not the slab's micro-g self-gravity — fixes debris concentrating at the world centre;
real-time, no time-scale). The GPU debris path works on-device (FPS fixed, debris glow + cool).

**Open (honest):** probe-as-matter unification (`docs/23`); GPU resting-debris re-deposition
(iteration 3, kills the moiré pile-up); the celestial→local materialization for the zoom-in.

---

## 2026-07-09 — Bodies as particle aggregates (emergent binding + disruption)

**What.** Started making celestial destruction a *simulation, not a mock* (`docs/21`). A body becomes a
**cloud of particles held together by its own gravity** (`aggregate.rs`): softened N-body self-gravity,
`binding_energy` (Σ G·m·m/r), `kinetic_energy_com`, `rms_radius`, `com`. Verified that a cold cloud
**holds together** (cohesion emerges from gravity — the `docs/15` roundness invariant) and that an
energy kick **above the binding energy disrupts it** (emergent dispersal — the identity behind a
shattered moon).

**Why.** Robin asked, pointedly, whether the impact destruction is *inherent in the engine's model* or
"just mocks to humor me." Honest audit: the terrain meteor IS real emergent simulation (per-voxel
fracture/melt/vaporize from material + energy, glowing by computed temperature). But the **celestial**
Moon-crash was NOT simulated destruction — the bodies were point masses drawn as spheres, so there was
no matter to break, and I was about to build a scripted "fireball" — a **mock**. Stopped: that violates
the honesty invariant. The honest path (Robin chose it) is bodies-as-aggregates, so the shatter is the
same gravity that rounds them, run past their binding energy — no script.

**Verified.** `aggregate::a_self_gravitating_cloud_holds_together`,
`aggregate::energy_above_binding_disrupts_it`. `cargo test` 44/44; clippy `-D warnings` clean; fmt
clean.

**Honest scope.** This is the gravitational *skeleton*. Per-particle material + temperature, the impact
coupling (deposit energy → `damage::classify` per particle → emergent debris/melt/vapor), and the
rendering are the next slices (`docs/21`). Until they land, the *visible* Moon-crash still shows the
momentum stick — and we will NOT fake the shatter in the meantime.

---

## 2026-07-09 — Phase classes integrated into matter::impact; Moon-speed readout

**What.** `matter::impact` now classifies each ejecta via `damage::classify` (the thermodynamic
thresholds): a carved voxel is at least Fractured, the hot core Melts, the hottest Vaporizes. The class
drives behaviour — **vaporized** ejecta expand away fast (gas/plasma, `VAPOR_EXPANSION`), all glow by
temperature. The crater extent stays the budget model (LOD bridge `docs/19` intact). Also added a live
**Moon-speed readout** (km/s relative to Earth) to the space-band HUD.

**Why (speed readout).** Robin saw the Moon's velocity seem to "flatten as if terminal velocity in a
vacuum." Checked the orbit path: there is **no drag, clamp, or damping** anywhere — the only velocity
changes are the verlet kicks and surface contact. So there is no terminal velocity; the physics is
honest. The apparent flattening is either Kepler's 2nd law (a *partial* brake makes an eccentric orbit
that slows at apogee — the opposite of drag) or the compressed time-scale hiding the final fast plunge.
The speed readout makes it observable: on a true **Drop** it climbs toward ~11 km/s at impact; use ⏪
slower to watch it accelerate.

**Verified.** New `matter::a_colossal_impact_vaporizes_the_core` (core passes basalt's boiling point →
Vaporized class). `cargo test` 41/41; clippy `-D warnings` clean; fmt clean; wasm + `tsc` green;
deployed.

**Honest caveat (`docs/20`).** Crater excavation and shock heating still use separate energy
accountings (a flagged simplification — full coupled conservation is the MLS-MPM/shock-EOS future).

---

## 2026-07-09 — Visual: glowing molten ejecta + a Meteor you can fire

**What.** The first visible slice of impact damage beyond text (`docs/20`): impact ejecta carry a
temperature, and molten debris **glows by black-body emission from that temperature**. Added
`Particle.temp_k`; `matter::impact` deposits heat that peaks at the contact and falls to cold at the
crater rim (centre melts/vaporizes, rim is cold rubble — the honest radial gradient); `emission::
incandescence(temp_k)` maps K → an added RGB glow (dull red → orange → yellow → white); the particle
shader **adds** it, so hot debris self-illuminates even on the dark side (it *emits* because it's hot —
the analogue of illumination × reflectance, `docs/17`). A **Meteor** control (`Engine::meteor`, the
`☄`/`m` button in the terrain slice) fires a high-energy `impact` you can watch and orbit into.

**Why.** Robin: "see the impact, then zoom in and see the crater" (with glowing melt). Delivered in the
*terrain* renderer (which renders on-device) so it's verifiable now; the celestial→voxel auto-fly-in
(materialising the Moon-crash crater from its summary) stays staged (`docs/19`).

**Verified.** `emission::cold_matter_does_not_glow_and_hotter_glows_brighter_and_whiter` and
`matter::a_big_impact_melts_the_centre_and_leaves_the_rim_cold`. `cargo test` 40/40; clippy
`-D warnings` clean; fmt clean; wasm + `tsc` green; deployed. The *look* of the glow is for Robin's
on-device check.

**Honest caveat (`docs/20`).** The crater extent is physical (energy/σ), but the ejecta *temperature*
distribution is a first visual model — the energy is not yet conserved through the phase change, and
`incandescence` approximates the Planckian locus. Next (Robin's order): integrate the phase classes
into `matter::impact` proper (voxels → gas/melt/ejecta, energy-conserving), then MLS-MPM.

---

## 2026-07-09 — Impact thermodynamics: fracture → melt → vaporize (one rule)

**What.** Modelled fragmentation, melting, and vaporization as **one data-driven response** (`docs/20`),
Robin's planetary-scale test of the engine (and of scale-of-detail). An impact deposits **energy
density** (J/m³ = Pa); each parcel's fate comes from comparing it to that material's own thresholds:
fracture strength → melt energy `ρ(cΔT+L_f)` → vaporization energy. `damage::classify` returns
`Intact | Fractured | Melted | Vaporized` — the *same* "density vs threshold" logic as fracture, just
higher thresholds. Because the deposited density falls with distance, **one event produces all four at
different radii** (near-field vaporizes, then melts, then fractures, then intact). Added optional
`Material.thermal` (specific heat, melt/boil points, latent heats) with **cited data** for basalt,
granite, iron, water; materials without it can only fracture (we don't claim unknown melt behaviour).

**Why.** Robin: "model fragmentation, melting, vaporization — a test of our simulator's abilities on a
planetary scale (and of our scaling of detail)." A giant impact honestly vaporizes rock near contact,
leaves a magma ocean of melt, fractures/ejects a shell, and — since E ≪ Earth's binding energy — leaves
the planet intact but resurfaced. Every one is the same `classify` at a different radius.

**Verified.** `damage::impact_fractures_then_melts_then_vaporizes_by_energy_density` (thresholds order
σ<melt<vapor; each band classifies right; a giant-impact density vaporizes rock; no-thermal-data →
fracture-only). `cargo test` 38/38; clippy `-D warnings` clean; fmt clean; wasm + `tsc` green.

**Staged (docs/20):** integrate into `matter::impact` (voxels become gas/melt/ejecta by class,
conserving mass + energy through the transition); the **visual** display — incandescent melt (black-body
emission from temperature, not a painted colour), a vapor plume, and the materialised crater to fly
into (`docs/19`); cooling/solidification (magma → rock).

---

## 2026-07-09 — Two-moon stress test scene

**What.** A new scene (`/twomoons.html`): two moons on the same orbit, **opposite sides** of the Earth,
that you **de-orbit both at once**. Generalized `OrbitDemo` from one moon to N — `[Sun, Earth, Moon,
Moon2]`, a moon uniform per body, per-moon lighting/framing, and collision resolved Earth-vs-each-moon
with each moon's impact energy counted once (the two hits **sum** in the HUD). `brake_moon`/`drop_moon`
now act on *all* moons; focus cycles Earth → Moon A → Moon B; the second moon is placed at −d with the
opposite tangential velocity so both orbit the same way and stay diametrically opposed. The two HTML
pages share one script — the moon count comes from `<body data-moons>`.

**Why.** Robin: "It's our universe, we might as well play in it." The N-body core (`orbit.rs`) is
already generic, so two moons is nearly free physically; its value is **stressing the collision path** —
two simultaneous surface contacts, symmetric resolution, and (later) two craters materialising at once.

**Verified.** `cargo test` 37/37; clippy `-D warnings` clean; fmt clean; wasm + `tsc` green;
`/twomoons.html` serves. Visuals (two moons, symmetric de-orbit, double impact) pending Robin's
on-device check.

---

## 2026-07-09 — LOD-adaptive damage: the crater bridge (celestial ↔ voxel)

**What.** Connected the Moon-crash to a real crater across scales (`docs/19`). The bridge: a damage
event is the *same event* at every LOD, so the coarse **summary** and the fine **voxel materialisation**
must agree. Both use the same `σ·V` accounting — `damage::crater_volume(E, σ) = E/σ` (celestial
summary) equals the voxels `matter::impact` excavates (proven:
`matter::voxel_crater_matches_the_coarse_damage_summary`). Added honest **regimes**: strength crater
(`V=E/σ`), gravity regime (flagged, unmodelled), and **disruption** past the body's binding energy.

**Honesty — the Moon is not a tidy crater.** ~4.5e30 J is ~36× the *Moon's* binding energy (the Moon
**shatters**) but only ~2% of the *Earth's* (~2.2e32 J), so the Earth **survives with a planet-scale
crater** — the giant-impact regime, not a neat bowl. The space-band HUD now says exactly this on impact
(`damage::moon_shatters_but_earth_only_craters` pins the numbers). We report the regime honestly instead
of promising a crater the physics forbids.

**Why.** Robin: connect the Moon-crash to a real crater. The honest connection is the σ·V bridge — the
same relation drives the celestial summary and the zoomed-in voxel crater, so promoting/coarsening
across LOD conserves the event (`docs/13`). The *visual* zoom-in (fly the camera down and materialise
the voxel crater) is a real renderer effort, designed in `docs/19`, staged for on-device work.

**Verified.** New: `damage::crater_scales_with_energy_and_inversely_with_strength`,
`damage::moon_shatters_but_earth_only_craters`, `matter::voxel_crater_matches_the_coarse_damage_summary`.
`cargo test` 37/37; clippy `-D warnings` clean; fmt clean; wasm + `tsc` green.

**Roadmap (Robin's order):** LOD (this — bridge done; visual zoom-in next) → MLS-MPM → fluid. Planned
playground: a **two-moon** scene (opposite sides, same orbit, de-orbit both at once) as a stress test —
the N-body core is already generic, so it's nearly free.

---

## 2026-07-09 — Unified deformation & damage: the design + first honesty slice

**What.** Started the deformation/damage subsystem (`docs/18`) from Robin's requirement that a **bullet,
a pebble in a pond, and the Moon hitting the Earth be the SAME operator** — differing only in
parameters and level of detail. The design names two invariances: (1) **material** — the response comes
from constitutive data (solids fracture at strength, granular media crater, liquids yield at ~0 and
flow), so bullet-in-rock and pebble-in-pond are one call with different material; (2) **scale/frame** —
the observer's frame/zoom decides what is materialized (celestial: energy/momentum + crater summary;
zoom in: voxel fracture + ejecta; zoom way in: grains/buildings), promoting/coarsening across LOD while
conserving mass/momentum/energy. Two concrete slices landed: (1) parse material **`phase`** and fix the
liquid fudge — water's `fracture_strength` used to fall back to `1e12` (stronger than granite!); a
fluid now yields at ~0. (2) `MatterSim::impact(site, direction, energy)` — the **generalized
energy-driven impact**: it spends the impact energy fracturing voxels nearest-first (σ·V per voxel), so
bigger energy → bigger crater, stronger material → smaller crater, and a liquid splashes. A 10 g bullet
(~450 J) and the Moon (~4.5e30 J) are the *same call*.

**Why.** Robin: the same system should observe a bullet, a pebble in a pond, or a planetary impact —
and at a given scale we simulate only what the observer can perceive (buildings only matter zoomed way
in; ejecta only zoomed in; celestial scale cares about energy/momentum and a crater summary). This is
the honest unification of the voxel-fracture model (`matter.rs`) with scale-relative fidelity
(`docs/13`, `docs/08`) — the endpoint is MLS-MPM with per-phase constitutive models.

**Verified.** `materials::a_liquid_yields_where_a_solid_resists` (a fluid yields to a poke a solid
withstands) and `matter::impact_is_material_and_scale_invariant` (same energy craters dirt but not deep
granite; more energy → bigger granite crater; a gentle impact still splashes a pond). `cargo test`
34/34; clippy `-D warnings` clean; fmt clean; wasm compiles.

**Roadmap remaining (docs/18):** fluid flow (needs a viscosity field, not in the DB yet) → MLS-MPM
constitutive unification → LOD-adaptive damage (summary ↔ detail on zoom). Robin: "we should get to the
rest before we're done."

---

## 2026-07-09 — Orbital-decay control: brake the Moon until it crashes (with real collision)

**What.** The requested experiment — slow the Moon and watch its orbit decay into the planet — plus the
honest physics that makes a "smash" real rather than a numerical explosion. `orbit::resolve_contact`
adds **surface collision**: two solid bodies stop when their surfaces meet (perfectly inelastic,
momentum-conserving), instead of tunnelling through each other as point masses into a 1/r² singularity
— the celestial echo of the voxel body contacts (`docs/16`). `orbit::perigee` computes the live
closest-approach so the HUD can show the orbit tightening. OrbitDemo exposes `brake_moon` (halve the
Moon's velocity relative to Earth), `drop_moon` (cancel it → radial plunge), `reset_moon`, plus a
variable **time multiplier** in the HUD. The web control bar gains Brake / Drop / Reset + slower/faster,
and the HUD shows perigee (reddening below Earth's radius) and "💥 IMPACT".

**Why.** Robin wanted to watch the Moon smash the Earth. The honest lesson is built in: in a
conservative two-body system a *single* halving does NOT crash — it drops into a tighter eccentric
ellipse (perigee ~55,000 km, still a miss); it takes a few brakes (or a full drop) to push perigee
below the surface. Real orbital mechanics, shown, not faked. Also exposed the time multiplier per
Robin's note (and it lets you slow time to watch the impact).

**Verified.** `cargo test` 31/31 — including `perigee_tracks_how_hard_the_moon_is_braked` and
`a_dropped_moon_crashes_into_the_planet_and_stops_at_the_surface` (it reaches the surface and rests
there, no tunnelling). clippy `-D warnings` clean; fmt clean; wasm + `tsc` green. Visuals pending
Robin's on-device check.

**Impact energy (honesty).** Robin noted that at these masses an impact must do *damage* — and that a
perfectly-inelastic "stop at the surface" silently *deletes* the kinetic energy, which is itself a
fudge. So we now **measure and report** it: `orbit::inelastic_dissipation` (the KE the collision
removes) and `orbit::binding_energy`. A dropped Moon hits at ~11 km/s → ~4.5e30 J ≈ **36× the Moon's
gravitational binding energy**; the HUD shows this and states plainly that both bodies would be
destroyed. We measure the damage rather than hide it or fake it.

**Honest scope note.** "Collision" here is surface contact + inelastic stop, plus the reported impact
energy; actual **fragmentation** (deformation, melt, debris, merging) is a future subsystem — the
honest zoom-in unification of the voxel-fracture model (`matter.rs` `fracture_strength`) at scale.
Flagged, not faked.

---

## 2026-07-09 — Live real-Sun lighting, selectable focus frame, scene picker

**What.** Wired the real Sun into the *live* space band (following the validated physics): the demo now
simulates `[Sun, Earth, Moon]` with the Earth on its true ~29.78 km/s heliocentric orbit and the Moon
co-moving. The shader's light direction is now computed per-body **from the Sun's actual position** (no
more hardcoded direction), so the lit hemisphere and the Moon's phases are geometric. The Sun isn't
drawn at this zoom (~23,000 display units off-frame) — it is the *light source*, the scale-adaptive
choice (`docs/17`). Added a **focus control**: the viewport is a physical frame of reference
(`cycle_focus` / `focus_label`), re-centring the whole view on Earth or the Moon. And a **scene picker**
(`web/src/scene-nav.ts`) injected on both pages to switch between the terrain slice and the space band.

**Why.** Robin's direction: a real Sun should light the system (not a fake light), the viewport is a
physical frame of reference with a selectable focus, and the app should let you choose between scenes.
All three are honest, emergent-from-real-state changes (`docs/17`).

**Verified.** `cargo test` 29/29; clippy `-D warnings` clean; `cargo fmt` clean; wasm builds and
`tsc --noEmit` passes (focus + scene-nav bindings). **Visuals pending Robin's on-device check** —
headless WebGPU can't render here, so the appearance of the sun-lit bodies and the focus/scene UI is
for iPad confirmation.

---

## 2026-07-09 — Honest appearance: no painted tints, brightness from light, a real Sun

**What.** A user play-test of the space band exposed fudging: the Earth was a hardcoded ocean-blue
tint and the Moon a hardcoded grey — cosmetic colours touching no material data, even though the
terrain already colours voxels from real `materials.json` albedos. Replaced with honesty (`docs/17`):
(1) body colour = **aggregate albedo of a real composition** via the new `materials::aggregate_albedo`
operator (Earth = ocean water + continental granite + polar ice; Moon = basalt) — a computed summary,
not a paint job; (2) the space shader now does **illumination × reflectance** (bright sun × real, often
dark, albedo) + Reinhard tone-map, so a dark-but-lit body reads bright — the honest reason the Moon
looks bright; (3) added a validated **Sun–Earth–Moon** physics test: a real Sun (1.989e30 kg, 1 AU) and
the Earth given its **appropriate heliocentric velocity** (~29.78 km/s), with the Moon staying bound to
the moving Earth.

**Why.** The user pushed the honesty invariant (`docs/15`) all the way down: *don't fudge*. Key
insights captured: brightness is illumination × reflectance (not a bright material); even albedo is a
summary placeholder for real optics (ray tracing is the goal); zoom-out summaries are fine only if
*computed from everything we know* by one operator for all objects/scales; the illuminant should be a
real Sun; the viewport is a **physical frame of reference** with a **selectable focus** (planet →
Moon → …); and the core research question is whether the system can tell **what matters at a given
scale**. Working principle / candidate name: **"Integrity."**

**Honesty flags (not hidden).** Earth composition excludes the atmosphere → deliberately no Rayleigh
blue (the blue-marble blue is atmospheric, unmodelled); Moon lacks highland anorthosite in the DB → it
renders darker than reality until added; the shader's sun *direction* is still a placeholder until the
real Sun is wired into the live view.

**Verified.** `cargo test` 29/29 (new `aggregate_albedo_summarizes_real_constituents`,
`sun_earth_moon_system_is_bound`); clippy `-D warnings` clean; fmt clean; wasm compiles. The *visual*
result of the new lighting is for on-device confirmation (headless WebGPU can't render it here).

**Staged (larger, honest work):** real Sun as the live illuminant + heliocentric re-centering + focus
switching; ray tracing; specular/BRDF from roughness/metallic; stellar & anorthosite materials;
atmosphere for the earned blue; and the still-owed orbital-decay control.

---

## 2026-07-09 — Unified dynamics: everything not at rest reacts

**What.** Fixed the "probe quits falling / doesn't really react to debris" behaviour by unifying the
probe and the debris into **one awake-set dynamics loop** (`docs/16`). Previously `body::Sphere` (the
probe) and `matter::MatterSim` (debris) were separate systems coupled only through the voxel grid —
`matter.rs` never referenced the probe — so particles couldn't push it and settling debris deposited
voxels *inside/under* it, making it appear to rest on nothing. Now, per substep, every awake body
integrates under the same gravity field, resolves body↔world contacts, debris steps under that field
and **won't deposit inside a body** (piles on it, conserving matter), and **body↔debris contacts
exchange momentum both ways** (`MatterSim::couple_body`). Sleep/wake is structural: a body sleeps only
while in contact and slow, and wakes the instant support is removed or something hits it.

**Why this shape.** The user's principle: a physics loop looks at every object *not at rest* and makes
it react as a natural property of the world and the object, never a per-object script — the honesty
invariant (`docs/15`) applied to dynamics. Also captured the deeper motive: an honest, inferable
physical world is a place to *learn to act* (VR, and plausibly embodied-AI training), a payoff that
exists only to the degree the sim refuses to fake.

**Also (honesty corrections from the user).** (1) No atmosphere is modelled — matter falls through
*vacuum*, so the per-step `DRAG` constant is flagged as a numerical-stabilizer debt, not real air drag.
(2) Compute-budget policy written down: favour larger/more massive objects (massive bodies are
budget-exempt today; debris coarsening must *merge into mass-carrying clumps*, conserving mass on both
spawn and settle — so it's deferred, not half-done, to avoid a mass leak). (3) Noted the
server-authoritative-world / client-sees-a-slice threshold to watch (`docs/11`, `docs/13`).

**Verified.** New native tests: `particle_transfers_momentum_to_a_body` (momentum conserved through the
impact), `debris_does_not_settle_inside_a_body`, `body::wakes_and_falls_when_support_is_removed`.
`cargo test` 27/27; clippy `-D warnings` clean; `cargo fmt` clean; `cargo check --target
wasm32-unknown-unknown` green (the awake-set loop lives in the wasm-only host).

---

## 2026-07-09 — Representation invariant: the cube is a lattice, not a unit of matter

**What.** Answered a foundational design question — "are we baking a core mistake into the engine by
building on cubes, when the universe is made of spheres?" — and locked the answer in as canonical.
Wrote `docs/15`: **a voxel is a sampling cell, never a unit of matter.** The cubic grid is the
coordinate lattice we sample continuous fields on (density, material, momentum), like pixels sample an
image; it is not an ontology of blocks. All physical state lives on matter with continuous coordinates
(`Particle.pos`, `MassPoint`), and bulk voxels dissolve into particles the instant physics touches
them (`docs/08` tiers). Added a **grid-isotropy regression suite** (`isotropy.rs`) to enforce it.

**Why.** The honest answer is that cubes are *not* a foundational mistake — roundness is emergent, not
primitive. Real solids sit on lattices (many cubic — rock salt, BCC iron), yet planets are round
because isotropic self-gravity averages over the lattice; the engine already mirrors this (aggregate
mass → spherical far field in `gravity.rs`/`orbit.rs`; surface nets smooth the render). The *real*
risk is subtler: a regular lattice has preferred directions (axes, 45° diagonals) and a solver could
silently bake that bias into the physics. Also captured the user's north star: the world should **feel
right in VR because it is right, not via per-object fakery** — leave something unsupported and it
falls as a natural property of the world and the object (`find_unsupported` → `collapse`), never a
script.

**Verified.** New suite asserts (a) gravity on a symmetric ball is radial + equal-magnitude across
face axes and edge/corner diagonals (spread < 1%, tangential < 1%), and (b) `dig` carves a true
Euclidean sphere (volume within a few %, equal axis reach, no lateral ejection bias). Proven
**non-vacuous** via mutation testing: an injected axis bias in the gravity sum and a Chebyshev (box)
dig criterion both drove the guards red (gravity spread 9.7%; box removed 8000 vs a sphere's 4189),
then reverted. `cargo test` 24/24; clippy `-D warnings` clean; `cargo fmt` clean.

---

## 2026-07-09 — Space band: watch the Moon orbit (v0.9.0)

**What.** Step A of the scale-relative "orbit-to-ground" (`docs/13`): a spectator view of the real
Earth + Moon (`/orbit.html`). `OrbitDemo` runs `orbit.rs` (real SI, f64) each frame and renders two
lit spheres via a tiny new `space.wgsl` (position/normal + per-body tint + one directional sun, so we
get phases). Metres → display units (Earth radius → 1); the Moon sits ~60 units out. Time-scaled so a
~27.3-day orbit plays in ~20 s, substepped 16× for a stable symplectic step. HUD reads live
separation (~384,400 km). Kept on a separate page + Vite multi-page input so the terrain slice is
untouched.

**Why this shape.** I can't self-verify visuals here (headless WebGPU won't render the pipeline), so I
minimized blind risk: reuse the *proven* GPU setup pattern, the existing sphere mesh + `draw` path, and
lean on the already-validated physics (`orbit::moon_orbits_earth`). The renderer is a thin shell over
known-good pieces; the hard part (the orbit) is the tested part.

**Also.** Wrote `docs/13` (north-star: observer-relative fidelity) and `docs/14` (validation
demonstrations — each physics test mapped to what it proves + how to *show* it), at the user's request
to preserve the test concepts as demonstrations for the full build.

**Verified.** `cargo test` 22/22; clippy `-D warnings` clean; wasm build compiles `OrbitDemo` warning-
free; `tsc` clean; LAN dev server serving `/orbit.html`. Visuals to be confirmed on-device.

---

## 2026-07-09 — Solid-object collision + orbital-mechanics validation (v0.7.2, v0.8.0)

**Collision (v0.7.2).** From an iPad play-test: the probe clipped into crater walls (looked like a
duplicate ball, rested too high) because it only collided with the terrain column directly beneath
it. Replaced with proper **sphere-vs-voxel collision** (`body.rs`): integrate under gravity, then
iteratively push out of the deepest solid voxel the sphere overlaps (floor, walls, corners) with
restitution + friction. Solid objects act solid.

**Orbital validation (v0.8.0).** Added `orbit.rs` — N-body point-mass gravity + a symplectic
velocity-Verlet integrator. The native test drops in the **real Earth + Moon** (masses, 384,400 km,
1.022 km/s) and confirms a bound orbit: ≥1 full revolution, distance within 15% of real, energy +
angular momentum conserved <1%. This proves the gravity law reproduces real celestial motion — the
"does the Moon orbit the planet?" test — and, importantly, it's a **pure native test** (no rendering),
so it verifies the physics despite headless WebGPU being unavailable here.

**Note on tooling.** Headless Chromium here renders WebGPU only via software (SwiftShader) or hits a
Dawn instance bug on the real GPU, so I can't screenshot the full render; I lean on native tests
(watertight mesh, collision, orbit) + the user's iPad for visual confirmation. `web/screenshot.mjs`
is kept for environments with GPU access.

**Verified.** `cargo test` 22/22; clippy `-D warnings` clean; wasm + web build green.

---

## 2026-07-08 — Phase 6: smooth surface meshing (v0.7.0)

**What.** Terrain and craters now render smooth instead of blocky cubes. `mesher::build_surface_nets`
runs Surface Nets (`fast-surface-nets` crate) over the voxel occupancy field, recomputes smooth
normals from the geometry (oriented outward), and tags each vertex with its nearest material so
triplanar texturing + shine still apply. The renderer uses it for the initial terrain and every dig
re-mesh; the blocky mesher is kept as a fallback.

**Why.** The user flagged the Minecraft-blocky look. The key insight: the voxel grid is the *physics
substrate*, not the *visual* — so we smooth the rendering (marching-cubes/surface-nets style) while
mass, gravity, fracture, and collapse stay identical. Prototype clunkiness → smooth surface, no
physics change.

**Verified (TDD).** `cargo test`: 19/19 (new: surface-nets mesh is valid, finite, and genuinely
smooth — has non-axis-aligned normals). fmt + clippy (`-D warnings`) clean; wasm + web build green.
Live LAN wasm rebuilt. **Pending human check:** reload → rounded terrain and craters, still textured
and lit; dig/blast/collapse all still work.

**Next realism levers (noted):** smoothed/SDF field for rounder geometry, normal maps from the grain
field, finer/smoother debris (or MPM).

---

## 2026-07-08 — Phase 5: structural collapse (v0.6.0)

**What.** Undercut or isolated matter no longer floats. `world.find_unsupported()` flood-fills from
the anchored base (`y=0`) and returns any solid voxel not connected to it; `MatterSim::collapse()`
detaches those into falling particles, run after every dig. This closes the Phase-3 "floating voxels"
known limitation — overhangs, undercuts, and blasted-off chunks all fall and re-settle.

**Why.** Real matter needs support. Connectivity-to-anchor is the general, correct model (works on a
plateau now and a planet core later) and needs no per-case rules.

**Verified (TDD).** `cargo test`: 18/18 (added: intact terrain has no unsupported voxels; an isolated
voxel collapses, conserves matter, and re-settles). fmt + clippy (`-D warnings`) clean; wasm + web
build green. **Pending human check:** `npm run dev` → shift-click to undercut a ledge and watch the
overhang break loose and tumble down.

---

## 2026-07-08 — Phase 4: emergent textures (v0.5.0) — vertical slice complete

**What.** Materials now look distinct, generated *from their own properties* with **no bundled
images**. `texture.rs` synthesizes a high-res (512²) mip-mapped texture per material from
albedo + color_variance + metallic (grain/mottle + flecks + metal sparkle), seamless. The world
shader triplanar-samples a per-material texture array and adds a specular highlight (shine) from
per-material roughness/metallic. HUD gains an FPS counter. `docs/12` documents the approach + CC0
sources (ambientCG/Poly Haven) for optional user textures.

**Why.** Closes the appearance side of the thesis: look emerges from the same cited data that drives
mass, gravity, and fracture — one source of truth. User asked for high-res + no licensed photos;
procedural generation delivers both (mipmaps = scale-down; zero image assets = zero licensing).

**Verified (TDD).** `cargo test`: 16/16 (added 4 texture tests: size+mip chain, mean tracks albedo,
materials differ, non-flat variation). fmt + clippy (`-D warnings`) clean; wasm build clean; `tsc` +
`vite build` green. **Pending human check:** `npm run dev` → speckled granite, mottled dirt, green
grass, a shiny iron probe; dig to see textured debris.

**Milestone.** This completes the **Phase 0–4 vertical slice** from the plan: layered voxel matter ·
self-gravity (F=ma) · dig & material-driven fracture · emergent texture — all driven by the cited
material database. All four project pillars are demonstrable.

---

## 2026-07-08 — Phase 3: dig & material-driven fracture (v0.4.0)

**What.** Destructible matter. `matter.rs` is a CPU matter solver: click-to-dig (voxel raycast DDA)
fractures a spherical region — a voxel detaches into a particle only if the tool's stress exceeds its
material's `fracture_strength` (loaded from the cited DB). Debris falls under the Phase-2 gravity
field and, on rest, deposits back into the voxel grid (piling, matter-conserving). Instanced debris
rendering (`particles.wgsl`), terrain re-mesh on edit, HUD debris count. Click digs soil/grass;
shift-click blasts rock.

**Why.** Proves the core destruction thesis — materials break *differently by their own numbers*
(granite shrugs off what shreds grass), with no per-material special-casing. Framed honestly as the
**CPU, testable foundation** for full continuum MLS-MPM (deformation/stress + WGSL port) later, since
GPU MLS-MPM can't be unit-tested natively and TDD is canonical.

**Verified (TDD).** `cargo test`: 12/12, incl. `dig_detaches_soft_but_not_hard` (soil detaches under
1e6 Pa, granite needs a 2e7 blast) and `matter_conserved_through_dig_and_settle` (voxels + airborne
particles == original, every step, until all settle). Plus raycast-hits-terrain. fmt + clippy
(`-D warnings`) clean; wasm build clean; `tsc` + `vite build` green.
**Pending human check:** `npm run dev` → click the grass/dirt to blow a crater of tumbling debris
that resettles; click rock (nothing) then shift-click (it breaks).

**Known limits (noted for later):** mid-column digs can leave floating voxels (no structural
collapse yet); full-world re-mesh per edit (dirty-chunk meshing is the optimization).

---

## 2026-07-08 — Phase 2: self-gravity + falling probe (v0.3.0)

**What.** Made density physically active. `gravity.rs` computes a real Newtonian field from the
world's aggregate voxel mass (voxels lumped into blocks; direct-sum with f64 accumulation).
`body.rs` integrates a rigid sphere under that field (`F = ma`, semi-implicit Euler) with ground
contact and a scale-relative rest threshold. The renderer draws the probe via a per-object model
matrix; a live HUD shows world mass, local gravity, altitude, speed, rest state, and time-scale
(`Space` re-drops, `[`/`]` change time-scale).

**Why.** Proves pillar 4 — the world's own summed mass produces gravity; a probe obeys `F = ma` and
rests on the surface. No Rapier yet: one hand-integrated body is exact and far simpler; Rapier is
deferred until many bodies/contacts justify it.

**Honest scale note.** Real `G` is used, so the ~96 m world has asteroid-scale micro-g (~1e-5 m/s²).
That's correct physics; a time-scale fast-forwards the sim for viewing (time-lapse, not fake gravity).

**Verified (TDD).** `cargo test`: 9/9 — point-mass `G·M/r²`, far-field within 1%, mass conservation,
free-fall kinematics (`v=-g·t`, `½g·t²`), fall-and-rest, and an end-to-end drop onto the generated
world. fmt + clippy (`-D warnings`) clean; wasm build clean; `tsc` + `vite build` succeed.
**Pending human check:** `npm run dev` → watch the iron probe fall and settle; HUD reads out g and rest.

---

## 2026-07-08 — Phase 1: layered voxel world on screen (v0.2.0)

**What.** Turned the material data into a rendered world. Added to the engine crate:
- `materials.rs` — loads the cited `data/materials.json` (density + albedo) at compile time.
- `world.rs` — chunk-style voxel store + a layered generator: rock bulk, ~10 m dirt, grass skin,
  with a deterministic value-noise heightfield so the surface undulates (layers follow terrain).
- `mesher.rs` — face-culling mesher (only air-facing faces), per-material albedo vertex colors, so
  the rock/dirt/grass bands are visible on the exposed side walls.
- `lib.rs` + `shaders/world.wgsl` — a real 3D renderer: vertex/index/uniform buffers, depth buffer,
  perspective orbit camera, and a directional light + ambient/hemispheric fill.
- `web/` host: drag-to-orbit / scroll-to-zoom controls, gentle idle auto-rotation.
Also added `docs/10` (robustness — how the matter-first model designs out tunneling / fall-through /
"weird physics", plus the mitigations and an adversarial test plan).

**Why.** First milestone that makes "density as source of truth" *visible* and validates the core
Rust→WASM→wgpu render path end to end, on the real seed data.

**Verified.**
- `wasm-pack build` clean (no warnings). `tsc` clean. `vite build` succeeds (wasm ~1.32 MB dev).
- Dev server serves `engine_bg.wasm` as `application/wasm`.
- `cargo test` (native): material DB loads 19 materials with granite denser than dirt; the central
  column is grass→dirt→rock top-to-bottom and solid to y=0; mesher output is well-formed (quad-aligned
  vertices, 6 indices/quad, all indices in range).
- **Pending human check:** `cd web && npm run dev` in a WebGPU browser — a layered rock/dirt/grass
  plateau you can orbit and zoom.

**Version.** Milestone **0.2.0** (Phase 1) per the pre-1.0 policy (each phase bumps the minor).

---

## 2026-07-08 — Materials seed database + object/interaction design

**What.** Compiled the first **cited physical-properties database** — 19 materials (rock, ceramic,
metal, organic/wood, soil, granular, liquid, frozen) with mechanical + optical properties and source
URLs — into `data/materials.json` (schema in `docs/04`). Added design docs for the architecture the
user articulated: material **taxonomy + finishes + object composition** (`07`), **adaptive resolution
& clumping** so the sim scales instead of moving billions of particles (`08`), and **agentic object
authoring + physically-grounded tool/terrain interaction** — the "make a shovel" / shovel-in-dirt
vision (`09`).

**Why.** Physical properties are the single source of truth for both simulation and rendering; the
whole object/agentic vision ("make a shovel" that falls, sounds, and digs like one) reduces to
material data + physics + composition, with no bespoke per-object code.

**Verified.** `data/materials.json` parses (node `JSON.parse`), 19 materials each with mechanical +
optical blocks; categories: rock 4, ceramic 1, metal 3, organic 3, soil 2, granular 2, liquid 2,
frozen 2. Research quality-checked: rejected known-bad MatWeb figures (granite/limestone UCS),
flagged cited-vs-estimate, and captured state-dependence (soils/snow) and anisotropy (wood).

**Note.** JSON is the v0 seed; it migrates to the Postgres source of truth (`docs/05`) and grows into
the module/taxonomy system (`docs/06`, `07`) over time.

---

## 2026-07-08 — Published to GitHub as a monorepo

**What.** Restructured the engine into the `robinmack/BotheadStudios` monorepo as its first
project directory, `integrity-engine/`. Root of the monorepo carries an MIT `LICENSE` and a
projects README. Aligned the engine to **MIT-only** (dropped the Apache dual-license) to match the
repo's license choice. Published the public OSS repo and tagged `v0.1.0`.

**Why.** BotheadStudios will hold multiple game projects; a monorepo keeps them together. MIT
across the board keeps licensing simple and consistent.

**Verified.** `git push` to `origin/main` succeeded; `v0.1.0` tag pushed; repo is public.

---

## 2026-07-08 — Project kickoff & Phase 0 scaffold

**What.** Created the engine as the first project in the **BotheadStudios monorepo**
(`integrity-engine/`). Established the skeleton: `crates/` (Rust core), `web/` (TypeScript host),
`shaders/` (WGSL), `docs/` (research + design).
Added `README.md`, `LICENSE-MIT`, `CONTRIBUTING.md`, `.gitignore`, this journal.
Installed the toolchain: Rust 1.96.1 + `wasm32-unknown-unknown` target + wasm-pack 0.13.1 (Node 22 already present).

**Why.** The plan (see `.claude/plans/…` / `docs/`) settled a performance-first stack — Rust→WASM core,
custom `wgpu` WebGPU renderer, Rapier rigid bodies — after research confirmed **no existing engine fuses
all four pillars** (density-as-truth matter · emergent-from-density behavior · destructible-to-the-core ·
real self-gravity). See `docs/01-prior-art-existing-engines.md` and `docs/02-oss-building-blocks.md`.

**Phase 0 goal.** Prove the pipeline end-to-end: a Rust crate compiled to WASM initializes a `wgpu`
device and clears a browser canvas, driven by a thin Vite/TypeScript host. First pixel on screen.

**Verified (build/serve level).**
- Rust → WASM compiles via wasm-pack (fixed three `wgpu` 24.0.5 API differences vs. older docs:
  `request_adapter` returns `Option`, `request_device` takes a trailing `Option<&Path>` trace arg,
  and `RenderPassColorAttachment` has no `depth_slice` field).
- `npx tsc --noEmit` clean; `vite build` bundles the app (wasm 933 KB → 236 KB gzipped).
- `vite` dev server serves `engine_bg.wasm` as `application/wasm` (verified magic bytes `\0asm`).
- **Pending human check:** open `npm run dev` in a WebGPU browser to see the pulsing clear color.

**Version.** Tagged this milestone **0.1.0** (see `CHANGELOG.md`, `docs/03-versioning.md`).
Pre-1.0 policy: each roadmap Phase bumps the minor; games pin exact versions since we dogfood.

---
