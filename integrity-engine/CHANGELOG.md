# Changelog

All notable changes to `Integrity engine` are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
See [`docs/03-versioning.md`](docs/03-versioning.md) for our versioning policy — it matters
because **we are our own first customers** and pin exact engine versions in our games.

## [Unreleased]

- The ring of liquid about the eye is sampled again only where the heights or the cover under it changed, not whole; the ring drawn is unchanged, texel for texel.
- Gate (committed failing, no mend): a finer source of height, meaned over a coarser source's texel, is that texel. The streamed elevation tiles against the body's own height field fail at 45 of 55 places; the stepped shore by Howth is in the tiles' own data, and off some coasts the fine tiles write the sea as a flat zero (docs/46 row 118).
- A body's shipped height raster is now read where it was measured. Heights were interpolated with each sample at its texel's corner while the land mask and the land cover, on the same grid, were read at texel centres, so shipped heights stood half a texel north-west of them (9.8 km at Earth's equator) wherever no finer height field answers. On the Earth page nothing visible changes at the coast site, because Earth's own height field answers there; a body drawn from its shipped raster alone moves by that half texel (docs/46 row 118).
- The detail window at rest no longer depends on which of its pieces were late: a piece answered from the tile store while the GPU's answer was on its way is sampled again from the GPU before the window rests (docs/74 §10, docs/46 row 118).

- The page can say whether the detail window still has work in hand and who answered for its pieces: `__terra.window_pending()` and `__terra.window_pieces()`, read-only (docs/46 row 118).

- Terra: a ring of finer information about the eye, between the detail window and the far field, holds where the liquid is at the step of the body's finest heights; beyond the window a shore is placed by the heights as it is inside it. A far texel the cover maps part of no longer counts its unmapped ground dry in the whole texel's proportion.
- Terra: over a body whose host holds no height field, the detail window is now built from the body's own surface. It stood on the far field's first answer for good, with nothing pending.
- Terra: beyond the detail window, open liquid more than a far texel from dry ground is no longer read part dry (each far texel's own dry share is read between the four texels about a point, in place of a product of smoothed means). Not a sharp far shore: beside the land the far field still cannot place it.
- Terra: inside the detail window a shore is drawn where the body's heights meet its liquid's level, sharp at any height of eye; what is under the level shows the liquid alone, and the cover's mapped ground no longer reaches into the sea in straight-sided blocks. A lake the cover maps above the level is still a soft share. Beyond the window the far field's coast is as it was.

- Rigs: `Terra::finish_appearance` leaves nothing owed (landed cover is taken in at once and the pass repeats while the host answers), and `Terra::appearance_pending` no longer reads true for ever in a world whose host answers no ring tile. No picture changes.

- The first picture of a body is whole at the same time every load (a ground mesh no longer waits on the device to be filled).
- A plant build no longer holds a frame past its slice while siting (the list of plants has its room from the start; the clock is asked at each cell). A preview exposure exists as a look for rigs, off by default.
- A level's cover means have their room set aside once (the window's build no longer copies them at each doubling), and the browser gate waits out the whole build it asks for (docs/46 row 118, 4e).
- The window's rebuild under landed tiles keeps its slice (a built piece is given in strips of the new window's rows), and a line of the plants' count is lit alone instead of the whole table (docs/46 row 118, 4e).
- **Liquid along a coast and over lakes follows the body's measured cover** (docs/46 row 118, 4d):
  the share of each pixel that is dry is one less the cover's liquid share, a fraction, where the
  cover maps the ground. It was the class map's name, and showed as squares about 20 km across from
  400 km and 63 km over Ireland. A texel's material name is now the cover's largest non-liquid share.

### Changed (work in progress, branch `plants-to-a-pixel`)
- The far field arrives coarse to fine on a page, each level shown when whole; a frame withheld from the device still builds. A first-paint gate times the page against main's (docs/46 row 118).
- The far field's coarser levels shown on the way are made of the body's own texels, sampled once in a spread order; when the body's level is whole the levels above are its reduction (docs/73 §8.10).
- A landed height tile becomes the ground in one step with everything built on it (mesh, window, plants), at a frame's start; no mesh is part one ground and part another (docs/46 row 118, 4a).
- A set of plants at its frame bound comes to rest: a closed step's wait doubles for as long as the set stands (docs/46 row 118, 4b).

- Changed (work in progress, docs/46 row 118): plants stand by the finest cover level held at
  their place and wait for a finer one that is on its way; the detail window's levels carry
  the body's cover as the far field's do.

- **Changed:** a body's far field has coarser levels on any grid (the Moon's gains five below 90 by 45), each texel the mean by area of those beneath it.
- **Fixed:** the page shows the picture the native renderer draws: its canvas is drawn with the display's (sRGB) curve. Every scene is brighter with gentler contrast than before.
- **Added:** `Terra::detail_window()` says whether a detail window stands, where, and whether the far field is whole.
- **Changed:** the plants' appearance table is counted when the site is built and shipped with it; the page no longer waits (a minute or more on some devices) before grass and trees appear. A table from another build is refused and the page counts for itself.
- **Fixed:** from an eye inside a stand of plants (under trees), the far ground was taken to be hidden by the whole stand, crowns included; it is now hidden only by the part of the stand below the eye.
- **Fixed:** thin stands seen along a flat line were taken to hide 3 to 28 points more of the ground than they do; the cover between counted points is now read in -ln(1 - hidden).
- **Fixed:** on this branch a browser refused the ground's shader (a native device did not): an instrument's frame returned from inside a branch on per-pixel data, leaving the texture samples after it in non-uniform control flow.
- **Fixed:** where plants thin out toward the rim, the ground asked how many were drawn at the ground point itself; on a flat line of sight the plants in front of a point stand nearer the eye than it. The ground now sums the plants' weight along the stretch of the line of sight that lies inside the stand's height.
- **Fixed:** the plants' counted table stopped at 78.5 degrees from straight down and was held beyond, so from standing height (lines of 75 to 88 degrees) a thin stand was taken to hide far less ground than it does. Its lines of sight are now placed by the same derived criterion as its Sun heights, fifteen of them out to 89 degrees.
- **Fixed:** a band of grass a few metres from the eye, where drawn plants give way to the ground's own picture of them, was up to 5% too bright; the ground now asks the counted stand how much the plants still drawn hide. About half of that excess is gone; the rest is recorded as open.

- **Fixed:** grass a few metres off was up to 9% too bright where it changes from one level of detail to the next, because which level a plant took was decided by which way it was turned.

- **Fixed:** every surface was drawn slightly too dark, most on dark materials (grass about 4%, deep foliage more), because the texture levels were rounded upward one after another. The levels now keep their true mean. Near views brighten a little; views from high up do not change.

- **Fixed:** the light on distant grass and forest seen at a slant was counted from the wrong surfaces (blade and crown tops that crossed the edge of the counted patch lost to lower ones). The counted light was up to 16% off at steep slants; pictures change by a few display steps.

- **Fixed:** standing under trees, the ground beneath distant crowns is no longer drawn black.

- **Changed:** grass blades lean as measured in a real sward (Shibayama 2001) where they stood near upright, and a clump stands for the ground its leaf area covers at the measured leaf area index. Seen from above, a full stand of grass now hides about two thirds of the soil where it hid a sixth. A clump costs four times the triangles, so fewer are drawn at a given frame time.

- **Fixed:** along coasts and lakes seen from hundreds of kilometres up, the plants' look ended in squares one terrain sample wide. Whether ground is under the liquid is now read smoothly at the pixel's footprint, like the colour beside it.

- **Changed:** plants no longer end in a disc around the camera. Each is drawn as geometry while it spans about a pixel on screen and fades over one octave of size into the ground, which beyond that shows the stand's own counted average look (lit the way its crowns are, including on mountain slopes) instead of a flat tint. How many are drawn comes from the device's measured frame time, not a fixed number. Forests are no longer lit by a Sun that is below the horizon. A plant whose blades are thinner than a pixel is drawn as fewer, broader blades and then as one solid, so grass no longer shimmers or thins with distance. The stand's average look follows the Sun's height and the season at each place rather than at the camera, and is read over the ground each pixel covers. Inside the detailed area around the camera the ground now shows grass as separate tufts with soil between them where it was a uniform green; seen from high above this reads greyer than before (a known disagreement between the cover data and the tuft's leaf area, recorded in docs/46 row 118).

- **Fixed:** near the ground a new set of plants reached the graphics device in one 27-72 ms write, a visible hitch. A plant is now 24 bytes instead of 64 and a set is written across frames and swapped in when complete; the worst frame under 5 km in recorded descents went from 37-85 ms to 34 ms.

- **Fixed:** on the Moon a straight-edged patch of craters no longer appears over a featureless sphere in the first seconds; detail waits until the whole-body picture made from the measured ground is ready (docs/46 row 115).

- **Changed:** the season that colours vegetation now follows the Sun's geometry continuously with latitude (how much of a place's peak daily sunlight is missing today) instead of flipping at the equator. The hard orange-and-green arc across Africa in the opening view is gone. Mid-latitude winters read as less fully turned than before (docs/46 row 117).

- **Changed:** a body's whole-planet picture and its detail windows now wait for the body's own height and cover data to arrive instead of being built once without it and again with it. On Earth the finished far field arrives about twice as soon after the page opens; on the Moon no detail patch appears over a featureless sphere (docs/46 row 115).

- **Fixed:** the Earth page froze for most of a second to three seconds shortly after opening while the whole-planet far field was built in one step. It is now built over frames, with a coarser version of itself shown from the first frame (docs/46 row 115).

- **Fixed:** a repeatable frame of 33–36 ms near 7 km on an Earth descent. What the drawn detail window builds is now handed to the next window inside the frame's time slice instead of after it (docs/46 row 115).

- **The picture shows the ground things stand on, below a body's finest measurement**
  (`docs/46` row 115, `docs/74` §10–§13): generated relief in the detail window and the
  far field, each texel lit with the roughness of what it is too coarse to show. The rings,
  the relief ladder and a body's height field are evaluated on the GPU; physics still reads
  the CPU's ground only. Both bodies' detail arrives sooner than before on the Mac it was
  timed on.
- **The Moon's ground is lunar regolith, and generated slopes keep the slope law**
  (`docs/46` row 116): a body may declare its ground (`surface.ground_material`); the sum
  of generated and measured slope is held to the material's friction on every body, which
  removes the unlit faces from the Moon's generated relief and moves Earth's generated
  ground near steep measured slopes (not at the scene sites). The Moon draws brighter and
  neutral grey (albedo 0.12, the midpoint of the published range).
- **A far field rebuilt during a descent fades in** over one second instead of
  replacing the body's picture in one frame (`docs/74` §14). The second is a declared
  renderer setting (`renderer::SETTINGS.far_field_arrives_s`), the same at any frame
  rate; a host that steps frames says how long each is shown with `Terra::advance`.
- **A window that opens beside the one before no longer stalls a frame**: the texels the
  two share are taken over a row at a time inside the frame's slice (`docs/46` row 115).
- **Shared code takes a body's own radius and day** (`docs/74` §12): plants stand in a
  different arrangement at every Earth site (same rule, same density). A body with no
  measured ground is a smooth sphere with no generated relief.
- **A frame's time inside device calls is counted** (`Terra::frame_phases`, last value)
  and `web/rig/descent.html` reports frame times with it set aside.
- **A body can be measured more finely in part** (`docs/46` row 114): a height pyramid may
  hold finer levels over a region, and the engine uses them where they are. `tools/body-heights`
  bakes a regional measurement into an existing pyramid, with one declared, listed repair for
  lone samples no ground could be. Built for the Moon about Tycho (59 m in place of 474 m).
- **Detail arrives as soon with measured cover as without** (`docs/46` row 112): colouring
  the land from measured cover had made each texel of a detail window cost 1.8 times as
  much, so the ground sharpened later on a descent. A material's colour in season is now
  worked out once a row. A texel costs 3.75 µs (4.1 before cover, 7.3 with it).
- **Earth's land is coloured from measured cover fractions** (`docs/46` row 111): the
  Copernicus 100 m survey, at 21 km a texel from orbit down to 1.8 km near the ground, in
  place of one class per 19.5 km. Still inside 33.3 ms a frame on the descent. Plant
  placement is unchanged.
- **A body's surface cover can be supplied as a pyramid of measured fractions** (`docs/46`
  row 110, `docs/73` §8.8): `terra::cover` reads it and `tools/body-cover` bakes it (Earth:
  Copernicus 100 m cover fractions, 2019, CC BY 4.0). Not yet used by any frame.
- **The ground no longer steps at the edge of streamed detail** (`docs/46` row 109): the
  blend between a ring of elevation tiles and the one beneath it had a small step along
  a quarter circle near a missing corner tile. The ground at each scene's own site is
  unchanged; ground hundreds of metres to kilometres from the camera moves, typically by
  centimetres, at most by metres.
- **The rings' answer can be computed on the GPU** (`docs/46` row 108, `docs/74` §9): an
  evaluation step, not yet used by any frame. It agrees with the CPU to 5 mm of height at
  every texel checked and computes a whole detail window's rings in about 2 ms natively
  (2 s on the CPU).
- **The ground in view is built first** (`docs/46` row 107): on a descent the detail under
  the camera is at the window's finest or second-finest level at every altitude (it was the
  third or fourth from 30 km to 1 km), still inside 33.3 ms a frame. Regions built to
  different levels blend into each other.
- **Plants are drawn as instances; the ground mesh waits for a stream of tiles to pause**
  (`docs/46` row 106): Earth's descent is inside 33.3 ms a frame in every altitude band
  (10–30 km: 44–47 ms → 27 ms at the 99th percentile), worst frame 32 ms. The picture of
  the plants is unchanged, pixel for pixel.
- **One patch rule for every body, sized by the view; rings four times apart on a ladder
  fixed to the world** (`docs/46` row 105): Earth's detail no longer sits as a sharp island
  inside the far field between 30 km and 1 km, and a descent fetches 140 fine tiles instead
  of 234. A surface sample over a footprint is cheaper (window build 5.65 → 4.4 µs a texel
  in the browser). Earth's frames between 30 km and 1 km still exceed 33.3 ms where the
  plants are rebuilt, and the ground there is still soft while the camera moves.
- `docs/74`: a design note on evaluating window texels on the GPU. A proposal; not built.
- **A frame draws the window it was told of** (`docs/46` row 104): the shader's window
  uniform is written after the window's work. Written before it, the frame a window was
  bound was black on the Moon (introduced and fixed within row 104; never deployed).
- **Ground is built while the camera moves** (`docs/46` row 104): a detail window is built
  coarse to fine over its whole extent, a piece of ground arriving whole at each level, and
  keeps its work when the camera moves; the slice comes from the frame's measured headroom.
  The far field is read smoothly where magnified, a material is not read from a magnified
  window level, streamed rings answer over a footprint (`TileStore::stack_over`), and a ring
  ladder being left answers until the new one has landed.
- **Frame-stepped clips** (`web/rig/terra_zoom_descent.mjs`, `STEPPED=`): one picture per
  engine frame, timing synthetic and labelled so. The real-time clips were filmed on a
  headless display that stops once a second. The rig's verdict names an unmeasurable frame
  gap every time.
- **Smooth between samples, at every level, on every body** (`docs/46` row 103): no starburst
  under the eye, no rays of relief from altitude, no stepped cells where a detail window has
  just opened. Generated relief is exact to the millimetre anywhere on a body (it moved in
  steps of up to two metres on Earth). A deploy can no longer delete anything under `bodies/`.
- **A body's height field has one form, for any body** (`docs/46` row 101, `docs/73` §8.3):
  `terra::heights` and `tools/body-heights` turn a global grid of heights into levels of tiles
  with slope statistics. Built for Earth (GEBCO 2026) and the Moon (LOLA).
- **The Moon can be descended to, from space to 5 m** (`terra.html?world=moon`, `docs/46`
  row 102): real LOLA relief through the same loader as Earth's. A body may now supply a
  height field and nothing else.
- **Fixed: a black frame when the eye is below a body's datum** (land below sea level, a
  crater floor), and the ground shifting under the eye when a far height tile was released.
- **A height level is lit from a reconstruction with a continuous slope**: no stripe at each
  sample when coarse heights are seen close. The ground itself is unchanged.
- **A new detail window starts from the one before it** and is made ready over several
  frames: no grey or blocky ground while it builds, and no long frame when it opens.
- **The scene streams its body's height field by distance** and takes the liquid's edge from it.
  The host has one data route, `data_wanted` / `add_data`; `tiles_wanted` / `add_tile` are no
  longer called by it, and the tile set's address moved into the body's definition.
- **The rays in the far field during a descent are gone** (`docs/46` row 100 (f)): ground past
  the detail window is lit from its own level's slopes, no longer from the mesh.
- **A detail window starts from what the far field shows and fades into it at its edge**
  (`docs/46` row 100), so its colour no longer steps at a straight line. Dark relief patches with
  straight sides remain. The first window of a descent no longer costs a missed frame.
- **Land cover is no longer drawn as hard squares** (`docs/46` row 100): cover is interpolated
  between its 19.5 km samples, the far field is magnified smoothly, and a newly opened detail
  window starts smooth instead of as blocks. Coasts are softened but still stepped (open).
- **Plants no longer stop the picture when they are rebuilt** (`docs/46` row 99): the build is
  spread over 4–8 frames while the plants already drawn stay drawn. Worst frame below 30 km on
  the descent: 174 → 46 ms.
- **The first appearance window of a descent opens in a quarter of the time** (`docs/46` row 99;
  372 → 89 ms), and a plant build costs ~15% less (device buffers reused). Pictures unchanged.
- **The surface mesh is built across frames** (`docs/46` row 99): the terrain no longer freezes
  the picture when it refines; the coarser mesh stays on screen for a fraction of a second while
  the finer one is sampled. Between 30 and 1,000 km the zoom now holds 30 Hz. Below 30 km the
  plant build still costs ~0.1 s a time.
- **A surface query asks the elevation tiles once per point** (`docs/46` row 99), unchanged bit
  for bit; mesh rebuild frames fall a further 10–25%. The zoom rig's frame bound is now 33.3 ms
  (30 Hz).
- **The surface mesh rebuilds in about half the time** (`docs/46` row 99), unchanged bit for bit:
  between 30 and 10 km on the way down the median frame falls from ~100 ms to ~9 ms. Rebuild
  frames of 130–300 ms remain.
- **A patch window opens without freezing the frame** (`docs/46` row 99): its textures are filled
  a slice a frame and shown when whole, and the sRGB encode no longer calls `powf` per channel
  (bit-identical). Zooming in from space, the 0.8–1.2 s freezes above 1,000 km fall to ~0.1 s; the
  mesh rebuild's freezes remain. New rig `terra_zoom_descent.mjs` measures the whole descent.
  Fixed: a coarse patch texel could keep a stale roughness when a build slice stopped mid-row.
- **The appearance patch is built once, after the tiles have landed** (`docs/46` row 98): the
  patch waits for every tile it asked for to be answered and smoothed, then integrates each texel
  once. Over 7 km of Kamchatka in the browser: 7.8 M texels and 54 s to a finished patch → 1.58 M
  and 14 s, the same picture. Hosts: answer a tile the provider does not have with
  `add_tile(z, x, y, [0,0,0], 1)` — one void pixel — or the patch waits for it.
- **The ground is coloured per pixel, not per vertex** (`docs/73` step 2, `docs/46` row 91(a)):
  Terra's segment mesh now carries shape only. Its colour, roughness, grain layer and — where the
  pyramid is the finer statement — its slope are read per fragment from a world-anchored appearance
  pyramid (`terra::pyramid`): the globe, the shipped rasters' own grid with eleven levels; the
  patch, a window over the streamed tiles' ground with every texel the appearance integral over the
  measured ground inside it. The starburst of colour wedges that re-centred on the camera at every
  mesh rebuild is gone (`the_picture_does_not_move_when_the_camera_does`: 2.10/255 → 0.19 against a
  mesh-kept control of 0.09); from altitude the far field shows the land cover's own 19.5 km texels
  rather than the mesh's smear of them. The appearance integral's mixture is now the land-cover
  classes' mixtures in season rather than their dominant materials in summer, which had drawn the
  ground twice as bright inside the streamed tiles as outside (`docs/46` row 94). The canopy term's
  evaluation is decided: rendered and averaged (`docs/73` §3). New native-only diagnostics:
  `Terra::{rebuild_surface, appearance_patch_at, appearance_integral_at, segment_height_step_m}`;
  `Terra::appearance_cost` for the HUD.
- **The water rests on the ground** (`docs/46` row 93): a surface is water wherever the water's
  level is above the measured ground — the body's sea level, or a declared enclosed basin's own
  (`terra::hydro`) — and the ground is never clamped up to sea level. The sea is no longer wherever
  the 19.5 km land mask says: a sea floor a streamed tile measures is under the sea, nothing grows
  on it, and no water vertex stands above the land beside it. `Terra::surface_here` is the one rule
  for the camera's ground, the mesh, the flora and the appearance probes. Inland water still takes
  the raster's surface (named, open: it needs measured land cover and a level datum). The `yarr`
  page's Ireland gun site, which its own tile puts 20 m under Galway Bay, moves to the north shore
  of Clew Bay (a first move to Kinvara fired into what the land mask calls land; corrected).
- **The impact's damage ledger is sized by the parts the hit names** (`docs/46` row 92):
  `impact_meets_the_plants` sized it by the declared parts — zero for a container such as a tuft —
  while `meet` indexes the resolved parts, so the row-57 gate had been panicking since composition
  landed. Fixed; `PartHit::part` documents its index space.
- **The ground wears one colour across a class boundary** (`docs/46` row 90): a surface vertex carries
  its footprint's integrated albedo (`SurfaceSample::albedo`, every producer) and `globe.wgsl`
  multiplies it by the material texture's unit-mean grain (the sample over its own 1×1 mip;
  `build_mips` rounds to nearest). The pink wedges along a mesh ring from 7 km over Kamchatka (5.1% of
  the frame) are gone. GPU gate `the_ground_wears_one_colour_across_a_class_boundary`. **The plants
  were being drawn as albedo squared** through the same shader; they are now the albedo the model
  states (row 88's "38% darker resolved grass" corrected — it was this, not canopy darkening). The
  phenology control masks the plant footprint from both seasons; bounds re-derived from the encoding.
- `a_descent_is_photographed_and_the_plants_are_measured`: the 100 km → 5 m series with the plants
  measured at every rung (native, GPU, writes the frames). Opens row 91 — the appearance is baked per
  vertex on a camera-centred mesh and the plants are a budget-sized disc at every altitude — and
  `docs/73`, the renderer around the footprint (discussion draft).
- **The terrain no longer arrives as spikes on the way down** (`docs/46` row 89): the tile fade follows
  the tiles actually held; the relief slope is each datum's own, blended; void terrarium tiles are
  unmeasured (the zoom stops above them) and the provider's one-pixel mosaic seam is repaired and
  counted; the relief law's octave ladder is fixed in space with the tile replacing the rungs it
  resolves, each rung scaled by the slope at its own scale. Steepest mesh edge in the Alps at 200 m:
  4,112 → 0.78. Native GPU gates: `the_ground_does_not_arrive_as_spikes{,_when_tiles_do}`.
- `Terra::segment_spikes` and a per-vertex record of what built each segment vertex (native probes).
- `where_the_meadow_ends_in_the_picture` asserts the right answer at each pose (zero plants in frame at
  3 m is the finding, not a failure).
- **Row 58 is closed as a picture claim**: the plants' autumn reaches the picture, measured against
  the same instant with the pigment held at summer (`Terra::pin_plant_season`, native only; at
  Galway's December noon R ×1.102, G ×1.063, B ×0.995, 0 non-plant pixels moved; in June the pin
  changes nothing). The flora mesh is keyed on the season too now, so a change of epoch rebuilds it
  without the camera moving.
- **Where the drawn meadow ends is now a number** (`docs/46` row 88): `Terra::flora_far_m` /
  `flora_cap_m`, and the native GPU probe `where_the_meadow_ends_in_the_picture`. Measured at Galway:
  the plants end 2.32 m from the eye and are out of frame entirely from the web's 3 m placement. The
  honest far field (a footprint ladder that converges, with row 35's canopy term) is specified, not
  yet built.
- ★★★ **A 2 m camera at Galway no longer stands 2.79 m under the ground it sees** (`docs/46` row 53,
  reopened and closed again). One rule now names a land-cover class's single material
  (`globe_mesh::share_order` / `dominant_constituent`; `Terra::ground_material_at`), and the ground mesh
  takes the model's per-point slope instead of one slope per segment. The shipped wetland class is an
  exact `water 0.5 + grass 0.5` tie that the two old pickers broke in opposite directions. Consequence:
  cameras, flora and the cannon placed in a tied class rise to the drawn surface (+3.218 m at Galway);
  the zenith sky from 2 m is blue (`B/R 1.74`, was 0.99). The tie-break is an order, not physics —
  relief from the mixture is an IOU for Robin.

- ★★★ **The floor's loop gain, measured** (`docs/46` row 87, confirmed). Mean `Δ|ω|/|ω| = +1.199914e-5`
  per contact step over 1,040,536 contacts — strictly positive, so `|ω|` **compounds**. Predicts 1.31e6
  contact steps to reach the 117 rad/s bound against ~8.0e5 measured: same order over **6.8 decades**.
  **A source adds; a loop multiplies** — which is why the constant-feed model gave 5.5 rad/s and reality
  gives 117.

- **It is not energy creation.** The floor is dissipative in total (`NET −7.9e-4 J`) and individual
  contacts remove (`−3.86e-10 J` at the crossing). It **converts translation into rotation** — physical,
  it is how a blade topples — with a positive fractional gain on the rotational channel.

- ★★ **So the defect is the damping, and it is already a row.** Row 72 is *"MOSTLY CLOSED — damped 63x,
  not stopped"*. That is sufficient against a bounded source and **insufficient against a positive-gain
  loop**. The two rows are one defect; row 72 should be reopened.

- **A probe placed upstream of the suspect cannot see the suspect** — the attribution point had been
  sitting before the floor block, which is why the crossing step reported "neither probed term did it".

- ★★★ **The spin is fed by the floor and finished by the precession** (`docs/46` row 87). New
  `pile::spin_probe_*` / `SpinBudget` attributes rotational energy to each of the three writers of
  `ang_vel`. Measured over 0.10 s: neighbour torque `+0.0e0`, free precession `+1.9e-11 J`, **floor
  impulse `+1.5172e-5 J` — 100%, and positive.**

- ★★ **A constraint that removes energy overall can still destroy a simulation by feeding the unstable
  channel.** The floor's linear term is `−3.3e-4 J` and its NET is `−2.5e-4 J`, so a gate watching totals
  would never flag it — while it feeds the one DOF carrying an instability.

- **The position projection is energy from nothing, quantified:** `+6.98e-5 J` at 0.1 s, and the heap's
  entire gain at 0.2 s matches it to **ratio 1.000**. Bounded (`6.98e-5 → 7.56e-5 J` by 0.47 s), so a
  one-off at touchdown and **not** the pump.

- **Two refutations, both mine:** free precession is *not* the pump (it overflows **last**, at
  `|ω| = 1.96e96`) — **chasing the first non-finite value finds what overflowed last, not what grew
  anything**; and the floor's *steady* feed cannot explain the timing (117 rad/s at t = 0.154 s vs 5.5
  rad/s from a constant feed), so the growth is a **loop**, not a source.

- Derived: the explicit torque-free step is unstable above `ω_crit = 177.2 rad/s` for this member — just
  above the 117 rad/s the loop reaches.

- ★★★ **`pile` has an energy gate** (`docs/46` row 86). It had none — the same hole row 83 records for
  `gpu-verify` — and the meter it did have was **blind to the channel it fails through**: `Sample::energy_j`
  summed `½mv² + mgy` while row 79's explosion was entirely **rotational**. There is now one
  `pile::mechanical_energy_j` (spin included) used by both the trace and the gate, with `heap_energy_j`,
  `heap_rotational_energy_j`, and `Settled::{energy_j_at_release, peak_energy_j, peak_energy_t_s,
  peak_rotational_energy_j, first_non_finite_energy_t_s}` sampled **every step**.

- **The control passes, so the gate is readable:** one member in vacuum, untouched, conserves energy to
  better than **1e-6** (`E0 2.251686e-3 J → peak 2.251686e-3 J`). **The gate fails by design:** the heap's
  energy **leaves the reals at t = 0.46423 s**, last finite peak **5.8464e186 J and rotational** from a
  1.7e-2 J release. Row 85's `0.3 s … 0.7 s` bracket is now a timestamp.

- ★★ **The first version of this gate reported `+0.0%` on a NaN heap.** `if e > peak` is false when `e` is
  NaN, and a fallback `if peak.is_finite() { peak } else { e0 }` turned "reached infinite energy" into
  "gained exactly zero". **A fallback that replaces a non-finite measurement with a plausible one is a lie
  generator** — propagate, never substitute, and check *is it a number* before any ratio, because `inf`
  has no percentage and `NaN < tol` is false.

- **`Sample::energy_j` changed meaning** (loudly, not silently): it is now the complete mechanical energy
  including rotation. The old value was not a different convention, it was an incomplete one.

- ★★★ **The heap re-measured on the corrected release** (`docs/46` row 85). **What works now:** a blade
  falls to **2.030 m/s at 0.3 s** against its ~2.05 m/s terminal velocity, and the occupied set is no
  longer degenerate — cell count `9 → … → 4939` under refinement where row 79 measured a constant 1.
  **What does not:** by 0.5 s the peak is **22.4 m/s (11× terminal)** and by **0.7 s the heap is NaN**.
  Energy still enters at contact, bracketed to `0.3 s … 0.7 s`. **Every packing figure remains void.**

- **`Settled::all_finite`** — a DIRECT predicate over every member's centre, velocity, spin, axis and
  polyline nodes. On first use it disagreed with the module's existing check, which read `f64::max` folds:
  `finite: DIRECT false · folded-statistics say true ★ THEY DISAGREE`. `f64::max` returns the non-NaN
  operand, so a heap of NaN reports peak speed `0.000000` and a tidy packing — row 79's fingerprint, now
  caught instead of believed.

- ★★ **`Settled::cells_vs_cell` and the dimension invariant.** Halving the measurement cell multiplies the
  occupied count by ~1 for a **point**, ~2 for a **curve**, ~4 for a **surface**, ~8 for a **solid**. Ten
  blades read **2.0** — curves in a box — so **a packing fraction is meaningless until the occupied set is
  volume-filling at the measurement scale.** General to any occupancy measure of any matter.

- **`PILE_CAP_S`** — a measurement cap (not physics: it can only make `quiet` false, never true), because
  one 10-blade run is ~47 million steps and 782 s of wall clock.

- New gates: `a_settled_heap_is_made_of_numbers` (**fails by design**, row 85) and
  `a_falling_member_does_not_exceed_its_terminal_velocity` (**passes**, and runs in the deploy gate rather
  than being `#[ignore]`d into an orphan — it guards the half of the pile that works).

- ★★★ **Fixed: the release bent every member the wrong way** (`docs/46` row 84, `docs/72` item 2). "What
  shape does this body take under load" was answered by two functions — `Rod::relax_flex_under` from the
  release, `Rod::relax_flex` from every step — with **opposite signs**. On a horizontal blade they put the
  tip at `y = −0.2958` and `y = +0.2958`: exactly equal and opposite, 169% of the member's own length
  apart. The release arched every member **upward against its own weight**, and step 1 bent it back down,
  **moving 0.59 m of matter in a 4.27e-7 s step with no velocity** — an effective 1.4e6 m/s that no
  contact mediates and no energy term accounts for. `relax_flex` now delegates to `relax_flex_under`: one
  question, one implementation. **Measured after:** shape/translation `1100× → 1.000×`, and `|v|max` grows
  as `1×, 2×, 3× g·dt` (ratio 1.000006) — free fall from rest, with zero contacts. There is no step-2 event.

- **The general law, not a grass fix:** any body whose configuration is *derived* — a flex chain, a
  de-resolved `LayeredBody`, an assembly rule, an LOD swap — teleports its matter the moment placement and
  stepping derive it differently. **The state a body is placed in must be the state the stepper would
  produce from it.** Row 81 is the same law broken in another module (a GPU release that births
  overlapping grains).

- **`granular::contact_terms`** — the contact law reported term by term (spring, dashpot, `c_damp`,
  `f_rep`, `f_coh`), with `contact_accel` now `contact_terms(..).total()` so a diagnostic cannot disagree
  with the law it diagnoses. Built to settle whether a step-2 acceleration was spring or damping; the
  answer was **spring, 0.0% damping share**, and the queue's inference method was sound — its *input* was
  stale (measured step-2 `|v|` is 1.879e-2, not the 7.32 recorded).

- **New assert: a member must sag DOWNWARD.** `tip_sag_m` returns a magnitude (`sqrt(..)`), so a blade
  arching up over its own weight reported exactly the same sag as one drooping down and every sag test
  passed. **A magnitude cannot catch a sign** — any derived quantity guarded only by `|x| > k` is blind to
  the error that inverts it.

- **`PILE_STEP_TRACE=<n>`** — per-step diagnostic: the hardest contact decomposed into its terms, plus
  translation measured against shape change, with a guard that refuses to diff across a re-segmentation.

- ★★★ **`gpu-verify` scene D has never measured an angle of repose** (`docs/46` rows 81, 83). Its release
  births overlapping grains — the lattice spacing is exactly one grain diameter, so the 0.1-of-a-spacing
  disorder it adds for flow cannot fit — and **113 of 6786 pairs overlap at `t = 0`, worst 0.1605 m**. The
  contact spring answers on step 1: **energy +638% of E₀, `vmax 56 m/s` from rest**, grains scattered to
  **376 m** from a 2 m column, **0 of 117 stacked**, settled height 0.6 of one grain. The 0.2° was the
  debris field of a detonation. Removing the disorder fails the opposite way — a perfect crystal that never
  collapses (0.0°). **With a valid release the model gives 31.9–40.8° against real friction angles of
  30–45°**, so `docs/45`'s "spherical parcels roll, therefore under-predict, therefore blocked on rolling
  resistance" was fitted to an invalid initial condition and needs re-examination. **Not fixed** — the
  repair is a choice about initial packing density and the answer moves with it (41.5° vs 35.3°), which
  `docs/72` §2 reserves.

- **New: `D-E`, an energy check on scene D**, and `release_invariant_tests` — both **fail by design**, both
  declared in `scripts/gpu-gate.sh`'s manifest, so the defect is executable rather than prose. Scene I is
  the "fudge detector" and guards only its own configuration; a conservation law checked in one scene is a
  spot check, not a law (row 83).

- **`repose_angle` has its first tests of any kind** (`repose_instrument_tests`, no GPU required): it
  recovers a known 30° cone as 28.89°, one stray grain at 25 m costs ~22°, and dilution has a floor near 5°
  — which is what proved dilution could not explain 0.2°.

- **`scripts/gpu-gate.sh` — something runs `gpu-verify` now.** The only check of the GPU granular path's
  physics on real hardware had **no caller at all** (docs/72 item 1). The gate runs it on the pinned card
  and grades the result against a **declared-failure manifest**, so a new failure is distinguishable from
  a known one: exit `0` steady state · `1` an undeclared failure (regression) · `2` a declared failure now
  passes (manifest stale, needs a human) · `3` harness failure, including a timeout and a log with nothing
  in it. Local-only by design — CI has no GPU runner, and `ci.yml` runs `test.sh`, so `test.sh` is the
  wrong home. `--selftest` grades six fixtures with no GPU, including a negative control on the real log.
  ★ **Two declared failures, not one**: F5b ×3 (row 80) and **scene D's angle of repose** — measured
  0.1°–0.4° against real friction angles of 30–45°, now **docs/46 row 81**. The second one was invisible
  while nothing graded the tool's output. ★ Its *cause* is explicitly NOT established: 0.2° over scene D's
  117-grain footprint is a heap `0.02 m` high, below one grain radius, so it reads as "no heap formed"
  rather than the shallower heap that rolling parcels would give — and `repose_angle` fits out to the
  outermost occupied bin, so scattered at-rest grains flatten it regardless. Declared, not explained.

- **docs/72 item 1 corrected**: it named `MESA_VK_DEVICE_SELECT`, which `gpu-verify` never reads. The
  variable is `GPU_VERIFY_ADAPTER`, and its `.cargo/config.toml` default applies only through `cargo run`.

- **`gpu-verify` F5b — the gate rows 42/80 asked for**: sets `c_normal_damp` from a no-tension ζ and
  measures what the shader returns. **Its verdict is explicitly not yet trustworthy** — the ζ bisection
  saturates and the GPU reports `e = 18.3` (energy gain), because a step cap added to stop an earlier
  hang truncates overdamped contacts. Recorded in the tool. What it does establish: F5 asserts only
  `e > 0.1` and never compares against what was asked.

- **The GPU restitution fix is specified, not applied** (docs/46 row 80). There is no expression to
  clamp: the shader's normal force is spring-only and damping enters solely as the implicit tensor
  coefficient. Three non-equivalent routes are recorded with their costs, and the required ordering —
  **build row 42's measurement gate first, then choose, then change.** No shader changed.

- ★★★ **docs/46 row 80 (new): the GPU realises a different restitution than the native path** from the
  same catalogued number. `particle_step.wgsl` has no no-tension clamp, so it delivers the textbook
  `e = exp(−ζπ/√(1−ζ²))` while `damping_for_restitution` calibrates ζ against the native path's
  no-tension cutoff. Verified analytically, by independent replica (0.6363) and on real hardware (0.636).
- **docs/46 row 63 follow-up**: the nine unsourced restitutions are named, and sandstone's source is
  shown to exist but be closed-access.

- ★★★ **A contact's axial moment is torsion, not rigid spin** (docs/46 row 79). Perpendicular moments
  tumble a member as before; the component about its own axis — where a ribbon's inertia is four orders
  smaller — is carried elastically by `relax_flex_under` instead. A declared specialisation with a
  two-sided test: the tumble is preserved (to 7.4e-5, residual free precession) and the axial spin is
  exactly zero. **Heap `|Δω|` falls 6.60e5 → 6.41e2 rad/s and the run survives 66 s instead of 0.03 s —
  a 1000× improvement that does not yet fully fix it.**

- ★★ **`Rod::relax_flex_under` — contact forces bend the member they push on** (docs/46 row 79), taking
  `(arclength, force)` loads alongside self-weight. Verified against the analytic cantilever
  `δ = PL³/3EI` with a convergence ladder: 8.98% at 8 segments → **1.16% at 64**, halving per doubling.
- **Known incomplete:** wiring it into the pile leaves the heap bit-identical, because bending was added
  as a channel without removing the rigid-body torque — the same contact force now bends *and* spins.
  Which share of a contact's moment is elastic is a modelling decision, recorded rather than guessed.

- **The torque is not a units bug** (docs/46 row 79): `a_n · mass · arm` is dimensionally correct. The
  real mechanism is geometric — `I_axial` is 3.4e-10 kg·m², and once members bend their contact arm
  grows from a radius (5.4e-4 m) to a half-length (0.175 m), **325×**, so an ordinary contact produces a
  169 m/s tip speed instead of 0.5. That feeds the damping term and runs away. **This is why the pile
  was stable before polyline contact.** A modelling decision, not a patch; no physics changed.

- ★★★ **The pile's NaN is located** (docs/46 row 79): the neighbour torque produces `|Δω| = 6.6e5 rad/s`
  in one step, from a torque **760,000× the member's own weight-moment**, amplified by an axial inertia
  four orders below the others. Suspect: `torque += arm.cross(a_n * member_mass)` against
  `contact_accel`'s per-mass units.
- `pile` now carries four diagnostic asserts — per-term acceleration, **summed** acceleration, floor
  impulse bounded by `m·10 m/s` (it previously read `< 1.0 N·s`, permitting `Δv = 2247 m/s` for a 0.445 g
  member), and **both** spin paths. **No physics changed.**

- **The neighbour contact is the amplifier, not the cause** (docs/46 row 79). A `debug_assert` at
  `contact_accel` catches the first excessive acceleration on step 2: overlap is a modest 30% of touch
  and the spring accounts for only 1/4800th of it, but contact-point velocities are already ~1e5 m/s
  with y-components near zero — the signature of `ω × r`, not translation. The damping term amplifies
  a spin that already exists. Timestep ruled out on the failing configuration (`ω·dt` ≤ 0.06).
  **No physics changed.**

- **The `effective_mass_at` inversion is exonerated** (docs/46 row 79): measured `det(K) = 1.9e11` and
  well-conditioned entries. The NaN's input `dv` already exceeds 250 km/s, so the source is the
  neighbour contact. Two further candidate fixes were tried and both made it worse; both reverted.
- `pile::step_one_rod` gains a second `debug_assert` on the floor impulse, reporting `dv`, the arm and
  `det(K)` at the point the impulse is formed. **No physics changed.**

- ★★★ **The pile was producing NaN on the first timestep** (docs/46 row 79), and every aggregate
  instrument hid it: `f64::min`/`f64::max` return the non-NaN operand, so `peak_speed`, `height_m` and
  the envelope all reported healthy values, and `NaN as i64` saturating to 0 put every member in cell
  (0,0,0) — the "one-cell heap". A per-step `debug_assert` on member finiteness now ships. The
  suspected source is `Rod::effective_mass_at` inverting a near-singular matrix along the member's
  low-inertia axis.

- ★★★ **The settled heap occupies ONE CELL at every resolution** (docs/46 row 79) — ten 0.35 m blades
  inside a volume smaller than a grain of sand. Packing rose by exactly the `cell³` factor (+700% per
  halving), which is the signature of a constant cell count. **Every packing figure this module has
  reported is void**, including the 0.00074 baseline and the 0.03798 "improvement".
- `pile::envelope_m3_at` measures the heap's envelope at a stated cell, walking members' real bent
  shapes; `Settled::packing_vs_cell` carries the sweep, so a packing number now ships with the evidence
  for or against it meaning anything.

- ★★★ **The heap was never frozen** (docs/46 row 78). `step_one_rod` ran 13,809,390 times with 0 skips;
  the pile falls and settles in 0.589 s and `peak centre 0.000000 m/s` is a correct report. The
  anomalies were instruments: `contacting_fraction` and the ENVELOPE both walked the straight axis while
  contact has used the bent polyline since row 76. Both now walk `Rod::polyline`.
- **The packing figure cannot resolve bending** and must not be used to judge it: it reads 0.03798 to
  five figures whether members are bent or straight, because a bent blade occupies the same `cell_m`
  cells as a straight one. Needs a converged cell-size sweep before any packing claim.

- ★★ **A blade sags toward gravity, not toward its seeded roll** (docs/46 row 77). `relax_flex`
  projects gravity into the plane across the member's axis and `Flex::bend_dir` stores it. Twelve rolls
  now sag −0.296 m identically; before, half the range sagged **upward**. Declared limitation: one
  rigidity for all bending directions, so edge-on bends as easily as face-on.
- **Still not understood** (docs/46 row 78): the polyline heap is frozen — contacting fraction 0.000,
  peak speed 0.000000, packing identical to five figures across runs with different physics. Ruled out:
  NaN (checked, and the check is permanent) and the bend direction. Not quoted as a result.

- ★★ **Contact is resolved against a member's bent shape** (docs/46 row 76). `Rod::polyline` and
  `closest_points_between` take the minimum over segment pairs, calling the same `closest_points` for
  each — a straight member is a one-segment polyline and is unaffected. Proven by invariant: a straight
  neighbour on a bent blade's tip reads a **0.000000 m** gap where the straight-axis test reads 0.295767 m.
- **Not understood, not quoted** (docs/46 row 78): the 10-blade heap now reports packing 0.03798, but
  its contacting fraction *fell* to 0.100 and its peak centre speed is exactly 0.000000 m/s — a dense
  pile in which nothing touches or moves. The packing improvement is withheld pending explanation.
- **Recorded** (docs/46 row 77): a member bends toward its seeded roll rather than toward gravity, and
  re-solves its own self-weight shape every step, so nothing can bend it.

- ★★ **`pile::Rod` can bend** — a `Flex` state governed by `flexure::Chain`, with `EI` from the
  member's real ribbon section and its own material's modulus. A dry blade sags **99.7% of its
  length**, which is what a body 1.7× past its Greenhill critical length does.
- **Measured and unbilled** (docs/46 row 76): relaxing that shape every step leaves the heap
  **bit-identical** (packing 0.00074, quiet at 5.220 s, peak `|ω|` 137.28244) at **13.8× the runtime**,
  because contact still acts on the capsule and nothing reads the shape. The hot-loop call is removed;
  the capability stays.

- ★★ **`flexure::Chain` — a body that bends while things happen to it** (docs/46 row 60 step 3). `n`
  rigid segments with `M = EI·κ` at each joint, so a blade's shape becomes state a contact can act on.
  A **declared specialisation** of docs/18's one deformation process, admissible only because it
  converges to the continuum elastica: 8.07% of a length at 2 segments, **0.1368% at 64**, ~2.2× per
  doubling. `Chain::curvature_per_m` feeds the existing `yielding`/`fails` ladder.
- **Recorded, not fixed** (docs/46 row 75): nothing in `pile` uses it yet — `Rod` is still one rigid
  capsule, which is the leading explanation for the settled heap being ~40× looser than loose hay.

- ★★★ **The haystack settles** — `quiet true after 5.220 s`, where it had never settled at all, and the
  run costs 116 s instead of 432 s because it stops rather than grinding to the cap.
- ★★ **`SettleGauge`'s rotational lever was wrong and is fixed** (docs/46 row 71). It compared `ω·L/2`
  for every rotation; an axial spin moves a blade's surface by only `ω·radius`, a **325×**
  over-statement, so a resting heap was reported as moving. `Rod::max_surface_speed_ms` uses the
  geometric lever — the farthest surface point from the axis of rotation. `pile::Sample` gains
  `peak_surface_speed_ms`.
- **Row 73's surface-contact geometry is restored** — the revert in the previous release was based on
  measuring angular speed rather than energy. Total mechanical energy *fell* to 0.27× while `|ω|` rose;
  energy drains into the soft axial mode, where the same joules buy ~114× the angular speed. Both spin
  tests now assert on energy.

- **Attempted and reverted** (docs/46 row 73): resolving pile contacts on the capsule SURFACE rather than
  its axis does make axial spin damp (20 → 14.50 rad/s where it had held 20.0000 forever), but it
  destabilises the resting contact — a blade spinning about the vertical ran to 311 rad/s and was
  launched off the floor. The reproduction ships `#[ignore]`d with three measured suspects; no contact
  behaviour changes in this release.

- ★★ **The release is forkful by forkful** (docs/46 row 60 step C). Members are placed by rejection;
  when the next cannot be fitted, that forkful is full and the rest wait for the following throw, at an
  interval of `√(2h/g) + √(2L/g)`. `Rod::release_t_s` carries it, and an unthrown member neither falls
  nor collides. **0 interpenetrating pairs at every count from 10 to 400**, against 553/79800 at 400
  before — where the worst overlap was a 3.14 m/s kick on the first step.
- **Orientation is drawn once per member**; only position is retried. Re-drawing on rejection biased the
  population toward horizontal (mean `|axis·ŷ|` 0.4369 vs a uniform 0.5, 4.4σ) because a long blade fits
  a narrow disc more easily lying down.
- **Recorded, not fixed** (docs/46 row 74): the forkful interval estimates when the previous throw has
  cleared rather than measuring it.

- ★★★ **Contacts see rotation** (docs/46 row 72). `contact_accel` always took contact-point velocities;
  every caller passed the centre of mass, so nothing could ever spin down. Both sites now pass
  `v + ω × r`, and the floor constraint distributes its impulse via the effective-mass matrix
  `K = (1/m)I₃ − [r]ₓI⁻¹[r]ₓ`. A blade spinning on the floor decays 20 → 10 rad/s in 0.074 s; the heap's
  peak `|ω|` falls 63×, translation dies to 6.3e-5 m/s, and every member ends in contact — a pile rather
  than a scatter. New: `Rod::velocity_at`, `Rod::effective_mass_at`, `Rod::inv_inertia_world`,
  `Rod::apply_impulse_at`.
- **Fixed a double-applied floor contact** that made a toppling blade fall 1.75× too fast; the test now
  checks the analytic pivot `θ₀cosh(√(3g/2L)·t)` and agrees to +0.06%.
- **Recorded, not fixed** (docs/46 row 73): a capsule contact resolves on the axis, so `ω × r = 0` for
  axial spin — the one rotation nothing can damp, and the reason the heap still is not `quiet`.

- ★★★ **`substep` — one answer to "how small must a step be"** (docs/46 row 69). `0.1/√stiffness`
  appeared in three places plus a magic `960` for SPH; `substep::accurate_dt_s` derives it from the
  contact's own `ω = √stiffness` and duration `π/ω`, at a resolution measured against the analytic
  restitution (the retired dial was 31.4 steps/contact ≈ 2.2% error — approximately right, but
  unjustified). `substep::Schedule` lifts the block-timestep arithmetic out of
  `Aggregate::step_block` body-agnostically, for debris, ejecta and smoke as well as rods, pinned
  term-for-term against the inline original.
- **Measured, and it reorders the queue**: block-stepping can save at most **1.78×** on a settling
  heap (contacting fraction 0.547), so row 72's missing rotational dissipation — not scheduling — is
  the haystack's affordability fix.
- `pile::Sample` gains `contacting_fraction`.

- **The haystack re-measured with the new instrument** — and it is a scatter, not a heap: packing 0.0005
  (0.7 kg/m³ against loose hay's 40), not quiet after 20 s. Centres of mass nearly still at 0.147 m/s
  while tips move at 37.4 m/s: **rotation has no dissipation channel** (docs/46 row 72), because
  `contact_accel` is fed centre-of-mass velocity rather than the velocity at the contact point.
- `pile::Sample::peak_speed_ms` keeps its original meaning (fastest CENTRE OF MASS); the rotation-aware
  tip-speed comparison is given only to the settle gauge.

- ★★★ **A blade is a ribbon, and it can turn** (docs/46 rows 70, 60 step B). `Rod` gains its real
  `width_m`/`thickness_m`, a broad-face normal, and `ang_vel`; drag now uses
  `atmosphere::box_frontal_area_m2` with the sourced `FLAT_PLATE_NORMAL_DRAG_CD`. A blade's presented
  area swings **10:1** with orientation where the old equal-volume capsule was isotropic, and its
  terminal speed falls **7.23 → 2.05 m/s**. A blade stood on its end now falls over — from the floor's
  own off-centre impulse, not from anything added. New: `pile::step_one_rod` (one integrator),
  `pile::release_rods` (one release), `Rod::principal_inertia_kgm2`.
- **`recohere::SettleGauge` now sees rotation** (docs/46 row 71). It measured linear speed only, so a
  heap given the new rotational freedom could tumble in place and read as settled. Closed with the
  gauge's own quiescence — a tip moving at `ω·L/2` is compared against the same threshold as a centre.
- `pile::Sample` gains `lowest_end_m` and `peak_ang_speed_rads`.

- ★★★ **A falling rod feels Earth's air, by the same law a meteor does** (docs/46 row 60 step A3).
  `pile::settle`'s `vel *= 1 - 2·dt` — a rate constant its own comment admitted was tuned for behaviour —
  is replaced by `atmosphere::drag_accel`, which the meteor path already used. New:
  `atmosphere::CYLINDER_CROSSFLOW_DRAG_CD` (1.2, sourced) and `atmosphere::capsule_frontal_area_m2`.
  **Breaking:** `pile::settle` and `settle_traced` take an `air_density_kgm3` argument; `0.0` is a vacuum.
  Verified against the closed form `v(t) = v_t·tanh(g t / v_t)` to **1.471%**.
- **Recorded, not fixed** (docs/46 row 70): `rod_for` models a flat blade as an equal-volume capsule, which
  preserves volume but not presented area — and area is what drag integrates.

- **Corrected** (docs/46 row 69): the haystack does have a test — `#[ignore]`d, so outside the default
  suite. The real finding is that row 67's honest stem stiffness shrinks `pile::settle`'s timestep
  **194×** (2.3494e-4 s → 1.2084e-6 s), taking that test from seconds to over ten minutes. Recorded with
  the three candidate fixes; softening the stem back is explicitly not one of them.

- ★★★ **A material id must name one material — the member or the bulk, never both** (docs/46 row 67).
  `granular::contact_from_material` reads `youngs_modulus`, and two entries had an AGGREGATE's compliance
  there: `grass` gave every blade the soil mat's 5.0e6 Pa (**212× too soft**) and `straw` gave every stem a
  loose hay mass's 1.5e5 Pa (**37,800×**, and circular — that bulk compliance is what `pile::settle` exists
  to produce). `youngs_modulus` now carries the member, with declared ranges moved to match; the aggregate
  values survive as `youngs_modulus_sward_aggregate` / `youngs_modulus_loose_aggregate`, deliberately
  unwired as targets an emergent answer must reproduce. Enforced by a new gate at a 30× bound.
  **Breaking for anyone reading `grass`/`straw` `youngs_modulus` as a bulk value.**
- **Recorded, not fixed** (docs/46 row 69): the haystack has three shipped assemblies and zero tests — the
  37,800× change above broke nothing because nothing measures it.

- ★★ **The plants know what month it is** (docs/46 row 58). `Assembly::mesh_in_season` /
  `mesh_seasoned` hand a mesh the season, and `build_flora` gets it from `solar::senescence_fraction`
  — so a leaf and the ground it stands on can no longer disagree about the date. `mesh` and
  `mesh_damaged` delegate with `turned = 0.0` and are bit-identical, so existing callers are
  unaffected. **The colour change is verified in test and NOT yet visible in a rig shot**: at Galway
  the two solstices differ by +61% brightness (sun elevation) and only 2.6% in hue, in the wrong
  direction — recorded rather than claimed.
- **Pinned-epoch worlds** `galway-june`, `galway-december` and `earth-solstice`, so a seasonal or
  celestial claim can be photographed under a fixed clock instead of `now`.
- ★★★ **`flexure::Compliance` — the de-resolved form of bending** (Law III). A type tabulates its own
  load→deflection response once; every instance reads the table, so cost scales with how many distinct
  loads a patch sees rather than how many bodies stand in it. **0.476% off the resolved answer with 12
  elasticas, against 21.9% for the obvious "one elastica at the mean load"** — the elastica is nonlinear,
  so the mean of the responses is not the response of the mean. Error quarters with each doubling of the
  table (O(h²)). Material-agnostic: a stem, a sapling, a fence post and a bent nail are the same call.
- **Two limits now stated rather than latent** (docs/46 rows 67, 68): a grass blade is currently built
  from the sward's modulus (5.0e6 Pa) because the sourced `youngs_modulus_blade` (1.06e9) has no reader,
  making it 212× too floppy; and `flexure::solve` is contractive only to ~85% tip lean, so a full-length
  blade in wind is outside what it can answer.

- ★★★ **The catalogue's restitutions were never sourced, and they were too low** (docs/46 row 63).
  Only **5 of 32** entries mentioned restitution anywhere in their sources or notes; exactly one
  (`limestone`) cited anything restitution-specific. The rest were typed alongside citations about
  density, friction and thermal conductivity, and inherited their credibility. **14 of 23 solids and
  granulars now carry a MEASURED restitution with the impact velocity it was measured at; 9 are
  flagged as genuine gaps and keep no invented value.** The uncited numbers were systematically too
  low — the granular ones by 3–5×: `straw` 0.05 → **0.238 @ 1.17 m/s**, `grass` 0.10 → **0.468**,
  `sand` 0.20 → **0.75**, `gravel` 0.20 → **0.83**, `ice` 0.40 → **0.88**, `iron` 0.60 → **0.95**,
  `cast_iron` 0.30 → **0.69**, `snow` 0.10 → **0.30**, `copper` 0.45 → 0.66.
  - **New field `restitution_at_ms`**, declared unwired: a linear contact has no velocity dependence
    for a reference velocity to anchor, so it is the input the nonlinear contact needs, recorded now
    so the sourcing is not repeated. Goldsmith 1960, on the equal-mass sphere pair the engine
    models: *"a definite value for the coefficient of restitution cannot be assigned … unless their
    size, material, and impact velocity are specified initially."*
  - Each sourced entry records its **configuration**, because `e` belongs to a pair: same-material
    sphere pairs are ideal, sphere-on-same-material-slab is a stated proxy, and a harder impactor on
    a softer target is labelled an **upper bound**.

- ★★★ **No grain-grain contact reproduced its material's restitution** (docs/46 row 62, OPEN).
  `granular::damping_for_restitution` calibrates `c = 2ζ√k` for a grain against a FIXED WALL, but
  `contact_accel` applies `+a` to one body and `−a` to the other, so an equal-mass pair's relative
  coordinate rings at `√(2k)` and realises **√2·ζ**. Straw asks for `e = 0.05`; the shipped contact
  delivers **0.1399** dt-converged — 2.8× too bouncy — in every scene, not just the pile. Correcting
  the √2 *alone* makes it worse (0.2138); the dominant error is the `.max(0.0)` no-tension cutoff
  truncating the dashpot's tensile phase — which stays, because a dry surface genuinely cannot pull.
  Both corrections together give 0.0498, gated by a dt-refinement ladder.
  - ★★ **It is not free.** Correct damping is ~2× the old value, which halves the coordination at
    which explicit damping pumps (Z ≈ 14.5 → 7.3). The pile promptly exploded from a 0.46 m heap to a
    **14.94 m** one (+2075% energy drawup), because `pile::settle` picked its timestep from the SPRING
    alone. It now takes `min(0.1/√k, 0.1/c)`, ~2.75× more steps. The GPU pays this with its implicit
    solve; the native path pays it in dt.
  - ★ Verified on the NATIVE explicit path only. `particle_step.wgsl` integrates the same coefficient
    through a different scheme, so its realised restitution has shifted and is **not re-measured**.

- ★★ **The pile's floor could not push up** (docs/46 row 60). It handed `contact_accel` a ghost
  particle at a FIXED `2r` offset instead of reflecting through the floor plane, so `overlap` was zero
  to within rounding, the repulsive spring never fired, and the adhesion term ran at full strength —
  a **12.245 m/s² downward magnet**, 1.248× gravity, plus 9.80 m/s² of horizontal Coulomb brake. An
  unsupported near-vertical rod sank its whole 0.175 m half-length through the ground. `floor_contact`
  now uses `granular::terrain_contact_resolve` (the engine's existing non-injecting constraint) and
  the `centre.y` position clamp is deleted. Energy went monotone and a 200-blade heap now comes to
  rest in 0.80 s where it never did before — but 400 still runs the cap, and the residual scales with
  member count, which is a rod-rod signature.

- ★★★ **A settled heap must now PROVE it settled, and the haystack does not** (docs/46 row 60).
  `pile::settle` ran for a flat 4.0 simulated seconds and reported whatever it had, while its own module
  doc claimed *"if a heap is still moving at the end its packing is not a settled packing"* and `Settled`
  carried no field that could show it. It now runs against `recohere::SettleGauge` — the ONE settling
  gauge — and reports `quiet`, `elapsed_s` and `peak_speed_ms`. Asked properly, **400 blades never come to
  rest**, so the previously recorded 0.0024 packing was a snapshot of a heap still in the air.
  - **`recohere::SettleGauge::for_cell(Δ)`** — the gauge carries the scale it is asked at instead of
    hardcoding the voxel world's 1 m, at which a 0.35 m grass blade counts as quiet below **4.4 m/s**.
    `new()` is unchanged for existing consumers; `needed_s`/`moving_above`/`cell_m` are new, and
    `site::fold_site` now asks the gauge for its own interval instead of mirroring a private constant.
  - **`pile::settle_traced` + `pile::Sample`** — a heap can be asked what it did on the way down (peak and
    mean speed, height, accumulated quiet, and total mechanical energy).
  - ★★ **Two defects it found, neither of them on row 60's list.** Total mechanical energy falls and then
    **rises 9.1%** while the heap re-expands — with gravity the only external work and every contact
    dissipative, the solver is manufacturing energy, the same defect fixed once on the terrain path and
    never unified. And **`Rod::axis` is written once at construction and never again**: rods have no
    angular degree of freedom at all, so they cannot rotate to lie flat, which is the principal way a rod
    heap densifies. Both outrank the bending term the row had named dominant.
  - **The fibre's own stiffness is catalogued** — `straw.youngs_modulus_stem` 5.67 GPa and
    `rigidity_modulus_stem` 407 MPa (O'Dogherty et al. 1995, four-point bending transverse to the stem),
    against the 150 kPa BALE figure that was the entry's only stiffness; `grass.youngs_modulus_culm`
    5.55 GPa, with `youngs_modulus_blade` deliberately NULL because a leaf blade is not a culm and none
    was sourced. All three are declared in `laws::UNWIRED_MATERIAL_PROPERTIES` until a blade can bend.

- ★★★ **Terra's flora draws.** It was uploaded, indexed, drawn and invisible at every altitude; the cause
  was a renderer cache the model could not correct. `build_flora` baked the ground elevation into its mesh
  anchor and asked only *has the camera moved 2 m?* before reusing it — so the elevation tiles that stream
  in seconds later and revise the ground (36 m at Galway) never invalidated anything, and neither did an
  entire descent from 4 km to standing height. Every plant hung 36 m in the air; from standing height with
  the eye pitched down, that is behind the camera. `flora::Built` now keys the cache on its INPUTS —
  position, the ground under it, and the eye height the angular budget was spent at — and lives in the
  model, so it is natively testable (`flora::cache_tests`).
  - The previously named fix, **reversed-Z, was wrong and is not being done**: a negative control (draw
    everything except the ground) showed the plants still absent, so depth was innocent.
  - `Terra::build_segment` now reports the two answers to "how high is the ground here" on every rebuild
    (the mesh adds generated relief that no other caller sees — 12.3 m worst before tiles land), and the
    flora log reports the NEAREST plant, which is the number that decides whether any of it can be seen.

- ★★ **The sky, and it is the air** (docs/66). `atmosphere::air_inscatter` — one marched single-scatter
  integral through a body's DECLARED atmosphere — replaces the plane-parallel closed form in every render
  path. The closed form (`rayleigh_veil`) is now its analytic special case, pinned to it under 1% and kept
  as a test reference. From it, none of them drawn on: a blue zenith and a pale horizon, red sunsets,
  aerial perspective over distant ground, a glowing limb, and **twilight that emerges from the planet's
  own shadow** — which retires `twilight_half_angle`'s declared ramp from the ground path.
  - `render::SkyVeil` draws whatever `AirColumn` it is handed and has no opinion: a body with no declared
    air draws no sky, with no branch. **The sky is a component of the body, not of the scene** — no scene
    gained a verb (the docs/65 ratchet is unchanged).
  - New world `worlds/earth-airless` and a `?world=` parameter on `terra.html`: the same Earth with zero
    kilograms of air, so a sky that claims to be scattered sunlight can be *shown* to vanish without it.
  - The star pass now sums with the sky (`tonemap(L_sky + L_star*T)`, per band) instead of punching
    through it, so daylight drowns stars for the physical reason. The residual exposure mismatch is
    recorded, not tuned (docs/46 row 43).
  - **Removed:** `veil_column_fraction` (a flagged stand-in worth 2e-4 at head height, identical for every
    pixel however distant), `shaders/rayleigh.wgsl`, `shaders/particles.wgsl` (orphaned since July), and
    the painted `0.01/0.01/0.03` background in both scenes — space is black.
- **A shader nobody compiles is not a feature.** `laws::compiled_shader_tests` fails the build on any
  `shaders/*.wgsl` that no `include_str!` names. `sky.wgsl` was one for weeks while every atmosphere test
  passed; the gate found two more orphans on its first run.
- **Rig captures are 2K.** One shared `VIEWPORT` in `web/rig/_launch.mjs` (`RIG_W`/`RIG_H` to override)
  replaces eighteen hardcoded viewport sizes across the fleet, and `scripts/start-render-xorg.sh` now
  restarts a render X server that is the wrong size instead of capping every screenshot after it.

- **The appearance integral (`terra::appearance`).** A surface footprint's area-weighted material
  MIXTURE and the variance of its slope about the mesh normal — the two moments docs/63 asks for.
  `Appearance::combine` is the law of total variance, so refining a footprint does not change its
  answer; `rough_diffuse` in the shared shader chunk spends the variance, and at `sigma = 0` returns
  bit-identical Lambert, so ground the mesh fully resolves looks exactly as before.
  ★ **Measured negative result:** at Terra's 469 m mesh cell the shipped rasters have nothing to
  integrate — the land cover is 19.5 km/texel (and DERIVED from latitude bands, not measured), so a
  cell holds one material and the elevation is a plane across it. The data is what the ground was
  missing, not the appearance function (docs/46 rows 28-29).
  ★ **Costs 3x the mesh-rebuild hitch** as written (44-53 ms -> 158-186 ms on a 5060 Ti); steady-state
  render is unchanged at p50 0.4 ms. Structural fix named: a mip pyramid of moments per tile.
- **`resolution::WorkBudget`** — how much work this machine can afford, MEASURED from the time work
  actually took rather than read off a table of device names, so it degrades on slow hardware and
  scales up on hardware that does not exist yet. Its ceiling is the DATA: once the sample grid is as
  fine as the measurement underneath it the integral is complete, and growth stops by construction.
- **`mesher::Vertex` gained `rough`** (RMS slope angle the mesh is not showing) and the
  `([f32;3], f64, u32)` surface tuple became **`terra::globe_mesh::SurfaceSample`**. BREAKING for any
  caller building a `Vertex` literal or a `fill_segment`/`build_globe` sampler.
- **`clock::now_seconds` is public** — measuring how long work took is a second legitimate caller, and
  a module that could not reach it would write a second clock.
- **`terra::raster::shipped::earth_landcover`** (test-only) so a test can read the land cover the scene
  reads, together with the biome map that decodes it.

- **ONE surface geometry: `terra::segment`.** A planet's surface is a disc on the sphere — centre
  direction plus angular radius, from a chord underfoot to a hemisphere — and both scenes draw it. This
  REMOVES the cube-sphere globe mesh and the tangent ground cap, and with them `ground_cap::fill_ground_cap`,
  `cap_fade`, `cap_angle`, `cap_covers_view`, `cap_lift_disp`, `cap_lift_m`, `cap_indices`, `tiers_ready`,
  `tier_owed_a_rebuild`, `Terra::set_cap_ladder` (now `set_octave_budget`) and the whole tier ladder.
  `CapTierBuild` loses `lift_m`; `tier_is_current` drops to two conditions. New: `segment::visible_angle`
  (the extent — what is not over the horizon), `segment::look_centre` (the centre — what the camera looks
  at), `View::forward`, `Terra::set_alt_bounds`.
- **Measured elevation streams (`terra::tiles`).** `Terra::tiles_wanted()` / `add_tile()` / `tile_count()`:
  the engine names the tiles it needs, the host fetches them. AWS terrarium PNG, bounded 3×3 patch.
- **Materials wear their own texture.** `surface_albedo_triplanar` joins `surface_normal_triplanar` in the
  shared shader chunk; `globe.wgsl` sampled neither before. The Rayleigh veil is scaled by the air actually
  between the eye and the surface (`1 − e^(−h/H)`) instead of the full column at every altitude.
- **The sky can be pinned.** `Terra::set_epoch` / `clear_epoch` / `set_epoch_sun_over_lon` / `sub_solar`,
  over one `celestial_epoch_s()` that the terminator and the star field share;
  `orbit::epoch_for_sub_solar_lon` solves for the instant that lights a given longitude.

- **A ground tier is a cache of the view, not a per-frame rebuild.** `ground_cap::fill_ground_cap`'s
  `eye` parameter is now `origin`: the mesh is emitted relative to any fixed world point, and the caller
  puts `anchor - eye` in the model matrix, so the draw stays camera-relative (`world = (p - anchor) +
  (anchor - eye) = p - eye`) while the eye moving no longer touches a vertex. New:
  `ground_cap::CapTierBuild` (what a tier was built with) and `ground_cap::tier_is_current` (whether a
  rebuild would change anything), plus `ground_cap::cap_lift_m` — the lift law in metres, with
  `cap_lift_disp` delegating to it. Terra rebuilds a tier only when it is owed one: **p50 render 0.4 ms
  at four tiers, against 642.5 ms before, and 0.4 ms at one tier against 45.2 ms.**
- **At most one ground tier is rebuilt per frame.** The staleness tests are relative, so on a descent every
  rung of the ladder trips at the same altitude and all four used to be re-derived in one frame — a measured
  224–310 ms freeze. `ground_cap::tier_owed_a_rebuild` spends the frame's whole rebuild budget on the
  outermost tier that needs it, and `ground_cap::tiers_ready` keeps a never-filled vertex buffer out of the
  pass while the ladder fills in. **Worst frame 224–310 ms → 61–79 ms**, one tier's rebuild, p50 unchanged
  at 0.4 ms.
- **Measured, and it did not go the hoped-for way: the tier ladder buys no visible detail below ~2 km.**
  Now that tiers are affordable they were A/B'd 1-vs-4 at a fixed camera over the Himalaya, at the full
  16-octave relief budget: max pixel difference 6 at 500 m and 4 at 100 m, with ground-region luminance
  structure unchanged (stddev 1.1 vs 1.1). So `TERRA_DEFAULT_TIERS` STAYS 1 — no longer because tiers cost
  too much, but because they are measurably not the thing standing between the camera and detailed ground.

- **An impact is sited where the trajectory crossed the surface, not where the step ended.**
  `FlightEnvironment::arrival` returned the post-step sample, so at entry speed (a ~283 m step at 17 km/s
  and 1/60 s) an impact coupled to matter hundreds of metres underground; `PlanetAir::arrival` had the
  identical defect at planetary scale, where the speeds are higher. Both now bisect through one
  `flight::surface_crossing`, resolved to the surface field's own f32 precision. The trait's signature
  changed: `arrival(&self, body, from, to, dt) -> Option<flight::Met>`, where `Met` carries the site, the
  energy and the momentum — the environment prices the meeting because only it knows what was met.
- **Impact energy has ONE formula, and bare terrain is its immovable limit.**
  `flight::delivered(body, target_vel, target_mass_kg)` computes ½·μ·|Δv|² with the reduced mass, which is
  the law `interaction::detect_swept` already applied to every body-body collision; passing `None` for the
  target mass means matter too massive to move and reduces it exactly to the ½mv² and mv the terrain path
  wrote out separately. `Arrival` gained a `momentum` field, and every ground arrival now goes through the
  one `deposit_event` door — terrain voxels, cohesive-body parcels and debris grains in a single walk.
- **A declared solid body is hard matter a flight can meet.** `GroundAir` carries the scene's cohesive
  bodies, so a meteor meeting the ball is forecast on the swept segment by `interaction::detect_swept` (the
  one collision owner) and reported through the same door as a ground landing. Cohesive bodies also report
  through `Simulation::drawn()` as `crate::Drawn` now, so a scene no longer hand-writes `GpuParticle`
  literals to draw them. Integrated from Sean Reid's `upstream-5-ground-ball`; see
  `merge-reports/2026-07-25-sean-reid.md` for every decision made in his code.
- **The ground generates sub-raster relief (docs/08 tiers, docs/46 `surface_detail`).** Terra's cap adds
  detail below the elevation raster, bounded by `granular`'s Mohr-Coulomb and scaled by the locally measured
  slope, so a plain stays flat. Nested tier capacity (`TERRA_CAP_TIERS`) plus `Terra::set_cap_ladder(tiers,
  octaves)` for pricing it; **one tier by default**, because 2 tiers measured 126 ms/frame and 4 measured
  642 ms while 15 octaves cost 14% over zero — the mesh is the budget, not the maths.
- **Fixed:** the cap's `lift` was a constant 20 m, which at low altitude exceeded the eye height and put the
  ground above the camera. It now scales with altitude.
- **PROCESS (CLAUDE.md):** the repo is no longer single-developer — merges go through review, `--admin` is
  retired, and branches that are not yours are not yours to prune.

- **The engine renders from a camera POSE it is handed (docs/59 Stage B).** New
  `Terra::set_camera_pose(eye, forward, up, fov_y)` / `clear_camera_pose` — the observer decides where to
  stand and how wide to look; the universe holds the matter and renders what is observed. New
  `FlyCamera::view_from_pose`, `fly_camera::DEFAULT_FOV_Y`, and `View::fov_y` so the field of view has ONE
  definition (it was duplicated into the matter shader's billboard sizing). The near plane is now derived
  from the closest matter the engine is holding rather than from altitude, bounded so one f32 depth range
  can still hold the planet.
- **New `Terra::heaviest_fragment()` / `Terra::fragment(id)`** and stable `FlyingBody::id`s, so something
  outside the engine can keep hold of one particular body across time. `Flight::introduce` returns the id;
  new `Flight::body(id)` and `Flight::heaviest()`.
- **A "Follow fragment" button** on the Earth scene: rides the largest surviving fragment down and releases
  the camera when it lands. The chase rule is entirely scene-side.
- **Fixed:** `launch_swarm` computed its target direction with the opposite sign on z from
  `geo::dir_from_lat_lon`, aiming the swarm at a mirrored longitude.

- **Fixed: the engine could stall a scene's frame loop into unresponsiveness.** `Flight::step` now sizes its
  own substeps from the air's scale height (new `FlightEnvironment::air_scale_height_m`) instead of the
  caller doing it from frame time, which was a compounding loop — a slow frame asked for more substeps,
  which made the next frame slower. The trail ages once per call rather than once per substep. Terra clamps
  its frame `dt` to 1/30 s and resolves the placed body's matter and air ONCE instead of deserializing the
  body's JSON every frame. New `Flight::drawn_into` fills a caller-owned buffer so a render loop need not
  allocate the whole list per frame. **Breaking:** `FlightEnvironment` has a new required method.
- **New `Terra::launch_swarm_n(count)`** — the swarm at a given fragment count (the resolution the
  disruption is divided at), and `Terra::set_draw_matter(mode)`, a rig knob for pricing the physics, upload
  and draw stages separately. Simulation is unaffected by the latter.

- **Only a body's SKIN heats on atmospheric entry, so metre-class bodies glow (docs/46 row 21, CLOSED).**
  New `atmosphere::soak_depth` and `atmosphere::heated_mass`; `atmospheric_step` gains a `skin_m` parameter
  and returns the updated depth, and `flight::FlyingBody` carries it (`FlyingBody::fresh` builds an unheated
  body). Bulk heating remains the limit the model reduces to when the skin reaches the radius, so passing
  `skin = r` reproduces the old behaviour exactly. **Breaking:** `atmospheric_step` takes 9 arguments;
  `FlyingBody`/`simulation::Meteor` has a new `skin_m` field.
  Measured: a 30 cm iron parent went from 0% ablated at a few hundred K to 4.3% at its 3134 K boiling point;
  the live swarm's ablated mass went 397 kg → 15,871 kg.
- **`thermal_conductivity` is now sourced in `data/materials.json`** for 28 of 29 materials (rocks: Clauser
  & Huenges 1995; metals and gases: CRC Handbook; soils flagged `estimated`; `hh_plasma` left unknown).
  New `Material::thermal_conductivity()` and `Material::thermal_diffusivity()`. `docs/04` had reserved the
  field since the schema was written and nothing had used it.
- **Terra's swarm is now a 3 m, ~890 tonne iron asteroid** resolved into 1,200 fragments (11 cm–1.85 m). It
  was a half-metre bolide only because the old bulk-heating model could not make anything larger glow.

- **A meteor swarm you can watch (docs/59 Stage A).** `Terra::launch_swarm()` and a "Meteor swarm" button:
  the scene declares initial conditions, the engine flies the entry. New `render::MatterField` — a
  scene-agnostic renderer for whatever the engine is holding — and `shaders/matter.wgsl`, whose billboard
  half-size is `max(true projected size, one pixel)` so a genuinely sub-pixel trail is point-sampled rather
  than lost. New Terra readouts for HUDs and rigs: `flight_count`, `drawn_count`, `trail_mass_kg`,
  `trail_parcels`, `trail_hot_k`, `trail_mean_k`, `trail_merged_kg`, `swarm_min_alt_km`, `swarm_speed_kms`.
- **Fixed: shed vapour never finished cooling.** `VaporParcel::merged_into_air` tested whether a
  radiatively-cooling parcel had reached ambient, which is unreachable (`p_rad ∝ T⁴ − T_amb⁴` → 0), so
  parcels accumulated forever — measured at 3,734 stuck at 288.00 K holding 9.1 kg. A parcel is now air
  once it has radiated all but a hundredth of the heat it was shed with. `VaporParcel` gains
  `shed_temp_k`; new `Trail::temperature_range_k`.
- **New `Flight::set_trail_budget` / `Trail::set_resolve_budget`** — resolve at most N parcels; beyond that
  shed mass is booked into the air. Identical mass, coarser representation.
- **`Flight` integrates drag in closed form** rather than sampling it, so a body decelerating at hundreds
  of g cannot overshoot.

- **Matter in flight is an engine operation, at any scale (docs/59).** New `crate::flight` —
  `Flight::introduce` (a mass, a material, a place, a velocity: the one door a scene uses),
  `introduce_swarm` (a disrupted body's fragments, from `damage::disrupt`), `step` (air, trail, gravity,
  arrival) and `drawn`. New `flight::FlightEnvironment` — the trait a world implements to say what gravity
  and air are here and whether a path has met hard matter; one flight law, any geometry.
  **Breaking:** `simulation::Meteor` is now a type alias of `flight::FlyingBody` and is `f64`/`DVec3`
  throughout (it was a separate `f32` struct owned by the ground scene). `Simulation::fly_meteors`
  delegates to `Flight` rather than re-implementing entry.
- **The engine says what its matter looks like (docs/50 render path).** New public `crate::Drawn` — one
  piece of matter as it must be drawn, physical facts only — plus `Simulation::drawn()` and
  `Flight::drawn()`. Scenes map over that list instead of building GPU instances by hand, so a scene that
  can draw any of the engine's matter can draw all of it, including matter the engine starts holding later.
- **Removed a threshold that traced to nothing:** the ground scene retired a meteor below `1.0e-3` kg.
  Ablation reaches exactly zero on its own; a gram of iron at 15 km/s carries ~110 kJ.
- **Fixed:** the ground scene capped grains at its instance capacity and then appended meteors, writing
  past the end of the instance buffer when the grain buffer was full.
- **Fixed:** `atmosphere::Trail::step` took one `&Material` and cooled every parcel as whatever the first
  body in flight was made of; parcels now carry their own material (`VaporParcel::material`, and
  `Trail::shed` takes it).

- **Atmospheric entry is an engine capability, not a scene's feature (docs/59 Stage A).** New
  `interaction::detect_atmospheric` — the FLUID branch of "two things met", alongside the existing solid
  branch: the engine sweeps every (body-with-air, body) pair and reports who is flying through what, so any
  scene that hands the engine its bodies gets entry physics without writing any. `interaction::BodyState`
  gains `air: Option<AirShell>` (a breaking change to a public struct literal). New
  `atmosphere::AirShell` — a body's air as two emergent numbers; `air_density_at` now delegates to it, so
  the barometric profile has one implementation. New `atmosphere::air_reaches` — where an atmosphere ends,
  derived from where including the air stops being able to change the answer rather than from a declared
  altitude. New `orbit::swept_min_distance`, so a body cannot skim an atmosphere between two frames.
- **The entry trail, and ablated mass stops vanishing.** New `atmosphere::VaporParcel`, `vapor_step` and
  `Trail`. `atmospheric_step` reported `ablated_mass` and callers dropped it; shed vapour is now held at
  whichever resolution the view needs — individual parcels near the camera, a booked total from orbit —
  with `Trail::mass()` identical either way. Wired into `Simulation` (the ground scene's meteor), which
  gains `Simulation::trail()`.
- **`damage::disrupt` — what a disrupted body leaves**, i.e. a meteor swarm's initial conditions: Dohnanyi
  mass shares normalised to the parent exactly, separation at the parent's own escape speed, spread from
  the time since breakup, isotropic directions with no seed, and Σm·v = 0 by construction. Plus
  `damage::isotropic_directions` and `damage::Fragment`.
- **One G and one σ.** `blackbody::SIGMA` is new and public; `orbit::G` is now the sole definition of
  Newton's constant. `gravity::G`, `planet`, `damage` and `accretion` delegate instead of re-declaring, and
  `aggregate`'s truncated `5.670e-8` is corrected to the CODATA value (a 7e-5 change). `laws::SINGLE_SOURCE`
  counts both, and the shaders' necessary copies of G are pinned to the engine's.

- **De-resolution physics (docs/44) — a united clump can become one gravitating body.** `accretion::Body`
  now carries `ang_mom` and `thermal_j`, so promoting a clump conserves angular momentum and the energy
  budget instead of silently dropping the spin (mass/momentum/COM balanced either way, which is why it hid).
  New `Body::absorbs`/`Body::absorb` — a straggler that cannot reach escape velocity joins the body,
  conserving momentum and spinning it up on an off-centre strike. New `GpuSph::set_external_masses` +
  `sph_step.wgsl` `ext_mass` channel (`@binding(8)`, `Params.n_ext` in the former `_p1` slot — layout
  unchanged) so a de-resolved body keeps gravitating on the remaining particles. New `gpu_sph::DiskView`
  replaces four duplicated disk-selection copies; three of them silently counted escaping matter as disk,
  and now inherit the fix. **Behaviour change** for `moonlet_bodies`, `largest_moonlet_orbit` and
  `disk_moonlets`.
- **De-resolution is now WIRED and runs in the space scene (docs/44/58).** The `SphPhase::Dynamics` loop
  coarsens and promotes matter live: (a) a shader-side pairwise **merge** (`cs_merge_pick/apply/retire` in
  `sph_step.wgsl`, `GpuSph::set_merge_budget`/`encode_merge`) collapses redundant SAME-MATERIAL neighbour
  pairs under measured budget pressure — different materials never merge, which RETIRES the mixture-EOS IOU;
  and (b) a settled self-bound clump above its material's `rounding_mass` (self-gravity beats strength, the
  rock/body boundary) **promotes** into a layered `orbit::Body` whose matter is sampled from its own
  particles (`accretion::sample_layers`), keeping the differentiation the sim produced. `ext_mass` is now
  load-bearing (promoted bodies act on the survivors through it). Both gate on quiescence — coarsening during
  the shock was measured to eat the disk.
- **A merged particle keeps its constituents' energy budget.** The relative KE an inelastic merge destroys
  becomes heat in `u`; a retired (mass-0) particle is made INERT in every kernel — leaving it live sent its
  density to zero, `p/ρ²` to NaN, and crashed the disk-stat sort (found and fixed via the rig, not a test).
- **`bhtree::BarnesHut` gained a potential traversal** (`potentials`, `self_potential_energy`), so the clump
  binding energy is O(N log N) instead of the O(N²) all-pairs sum that exploded exactly when clumps united.
- **The crater is rendered (docs/46 row 18 closed).** `globe.wgsl` sinks the surface into a paraboloid bowl
  whose depth AND radius come from the measured excavated volume (`accretion::crater_bowl`), not a dial —
  fixing the long-standing "Earth never craters" report. Depth:radius holds the sourced simple-crater 0.4.
- **The orbit HUD no longer runs an O(k²) clump search every frame.** `gpu_disk_stats_json()` is throttled
  to ~1 Hz and honours `?nostats`, matching the CPU disk stats beside it.

- **The descent corridor picks up Terra's close-range render (the space band).** Below a
  hand-off altitude the Ground Zero descent now builds the same fine ground cap Terra flies
  over (the `terra::ground_cap` patch, filled through the one shared
  `terra::globe_mesh::SurfaceSampler` the globe mesh itself is built from) and cross-fades it
  over the coarse globe, so the corridor resolves the surface rasters at the camera's own
  angular density instead of stretching planetary texels across the view. The hand-off is
  DERIVED, never declared: `ground_cap::handoff_alt_m` is the altitude where one texel of the
  finest shipped raster subtends the angular budget (the same budget the site materialization
  threshold uses, via the same `view_resolution_distance` law), about 19,500 km for the shipped
  2048x1024 Earth rasters, and the cross-fade spans the first octave of deficit below it. Terra
  reads the same derivation (its declared 40 km / 15 km cap constants are retired), the coarse
  globe is skipped only where the cap genuinely covers the view past the horizon
  (`ground_cap::cap_covers_view`; skipping higher would cut the limb), and the cap's depth lift
  is now altitude-proportional so it clears the depth buffer's own altitude-proportional
  resolution at every height. Where even the finest raster is exhausted (the known missing
  finer LOD tier), its texels render at their true size with the material relief as the floor:
  the degradation is honest, never a blur pretending to be data.

- **The drop arms for the launch window, not the instant.** On a world that declares a ground
  site, the Drop control now solves the intercept and ARMS: the new `intercept` module
  integrates the same fall the scene will run (verlet plus the swept first-contact forecast,
  never an analytic stand-in) from the current N-body state, and picks the next release time at
  which the site rotates under the impact azimuth - the ball never moves and the trajectory is
  never bent; only the release time is chosen. The HUD carries the countdown in sim time
  ("DROP ARMED · window in T-...") and the release fires itself at the window, quantized to the
  live substep (a stated ±dt/2). Measured end to end at the Ground Zero world's own
  fast-forward: the contact lands 0.086° of spin-axis azimuth from the site; the fall's fixed
  44.1° polar offset from the 45N site ring is reported by the solver, not hidden. A site on
  the far side of the spin waits about half a sidereal day for its window with the same
  trajectory. Worlds without a site keep the instant drop; Reset disarms.

- **One continuous camera path, surface to celestial and back (`crate::arc`).** The Ground Zero
  page carries a demo-arc control, labelled as the camera/time driver it is: one press glides
  the space band's camera from wherever it stands down to standing over the declared site, the
  next pulls out past the fold threshold, the next descends home, no cuts, no scene switch,
  either direction, with the site trigger materializing and folding along the way. Both ends of
  the path are derived: the floor is the view-resolution distance of the site's finest
  materialized quantum (about 1.4 km for the declared ball's one-rung child, as deep as the
  current representation honestly serves the view), and the top clears the fold threshold at
  the scene's own whole-orbit framing margin. Sim-time compression is tied to camera distance
  by a derived pacing law, proportional to distance (constant apparent angular rate), anchored
  at the world's declared celestial `time.scale`, real time at the surface. The world file
  declares the one pacing number the arc adds (`arc.octave_s`, real seconds per octave of
  scale). Riding the spinning crust under compression uses two derived rules: crust-anchored
  quantities weight by the reciprocal of the compression (their drift never exceeds Earth's
  real rotation rate), and the descent leads the spin by the closed-form remaining crust turn,
  so the site rotates into place beneath the arriving camera. Dropping Luna from the celestial
  hold is witnessed at scale, and the descent through a quiescent aftermath re-materializes the
  site carrying the live field's sampled internal energy; the arc itself drives only the camera
  and the observable clock, never matter.

- **The ground-zero demo is a world definition (docs/23 as data).** `worlds/ground-zero/world.json`
  declares the whole demo in one file: the Sun, the shared Earth, one Luna instance on her real
  orbit, and the iron ball as declared cohesive matter at a ground-zero lat/lon site on that same
  Earth. A new Ground Zero page (`groundzero.html`, listed in the scene picker) loads it through
  the space band: the same system as Space, plus the declared iron ball standing at the impact
  site, the witness the zoom milestones descend to. Braking or dropping Luna into the Earth runs
  today from this definition, through the same N-body integrator, swept contact and GPU impact
  assembly the Space scene uses. The ground block is the surface placement the zoom milestones
  (docs/59 order of work 2 to 4) will materialize; nothing renders the ball at orbital scale yet,
  and the file says so itself. No new schema was needed: a system world may carry the existing
  `ground` block, whose `planet`, `lat` and `lon` anchor it to the body the orbital cast places.
  Native tests execute both halves of the shipped file (the system cast parses and is bound; the
  ground half builds and runs through the definition-driven `Simulation`) and pin the ground-zero
  round trip onto the orbital Earth's surface through the one `geo` conversion.

- **The declared site sits on the fall's own impact ring.** Ground Zero declares its site at
  lat 45, lon 0, by derivation rather than taste: the whole cast starts in the orbital plane, so a
  from-rest lunar fall stays in it and the reachable contact points are the great circle that plane
  cuts through the crust. Release timing can fix the azimuth but never the polar plane, so a site
  off the ring can never be hit whatever the timing. The derivation is in the world file's comment
  and the solver test asserts the declared site's plane offset reads ~0.

- **The materialized site enters dynamics: the event's arriving energy moves and breaks the
  site's matter (docs/59).** Two pieces. The release gate resolved on real relief: a stalled
  relax plateau is a true fixed point caused by the release criterion's own two smoothing
  scales, so the rung now judges a PROVEN stall against the coarse field's measured
  disagreement across exactly those scales and releases with the residual and the derived bound
  both stated (`RelaxReport::release_bound`; the shipped site releases at 4.8e-2 under its own
  9.1e-2 mismatch; the strict 5e-3 stays the criterion for every converging run, and an
  unguarded truncation still refuses). The released parcels then step (`site::SiteDynamics`):
  cohesive matter through the ground scene's own builder (`CohesiveBody::from_parcels`, one law
  for the site's ball and the ground scene's), bonds, gravity and the one terrain-contact law,
  driven during an event by the guard band's booked step-to-step delta through the one door
  (`Aggregate::deposit_impact`), fate by `damage::classify` per parcel, the ball's verdict the
  ground scene's word, the fold still gated by the docs/61 gauge and the release gate still
  standing between an UNRELEASED patch and any stepping. The demo beat is a native test at the
  seam: a moon-magnitude boundary pulse shatters the site's ball by classify alone (measured
  fate 0 solid / 42 fractured / 171 molten / 60 vapor; mass conserved; a mid-event fold
  refuses). The HUD's site line now carries the verdict word, the fate mix, the delivered
  energy and the site's own clock.

- **The impact's energy reaches ground zero as boundary state (docs/59).** The Ground Zero
  world's declared site now pre-resolves at world load, before any event exists, with the
  conservation audit on the HUD from the first frame; the descent trigger stays as the general
  path, and the only one when a mid-event load refuses with its measured speeds. During a live
  impact the site's guard band re-samples the coarse SPH field once per coarse step: the guards
  are the coarse field at the boundary, so the event's energy arrives as real boundary state,
  and an event window books it on the HUD (arrived kinetic and internal energy, peak boundary
  speed, uncovered guards counted, drift against an independent audit bounded at 1e-6). Ownership
  stays single: guards mirror state, never matter, and the fine patch stays out of dynamics
  behind the release gate. The stated fidelity IOU rides the same line: the sampled state
  inherits the coarse field's collapsed EOS material set until the N-material upload reaches the
  guards. The pi-scaling gate gained its end-to-end consumer: the prediction freezes from the
  measured contact state (barycentric closing speed, measured impactor mass), the crater rim is
  measured from the field at the field's own quantum, and the verdict, or the honest sub-quantum
  refusal, renders next to the window with the coefficient vintage named.

- **The hand-down is designed (docs/59).** The demo site pre-resolves at world load (refinement
  ahead of the shock, never inside it), ownership is single with the guard band as the interface
  re-sampling the coarse field each step, and cold mid-event materialization stays refused with
  measured speeds. Conservation across the event window and the pi-scaling crater check are the
  closing tests.

- **Crossing the camera's resolution distance materializes ground zero.** The space band now
  carries the first camera-driven resolution-by-necessity trigger (`crate::site`), deliberately
  mirroring the moon-drop's resolution-distance idiom so the engine has one materialization
  pattern. The threshold is derived, never declared: the distance at which one coarse SPH
  particle's matter share subtends the docs/49 angular budget (about 952,000 km for the
  2400-particle Earth statement), measured from the live field when one exists. Descending
  inside it on the Ground Zero page materializes the declared iron ball and a terrain patch of
  Earth's own strata at the declared site through the refine rung, with the conservation ledger
  on the HUD (mass in equals mass out to f32 rounding); ascending back outside folds the site
  into the summary through the docs/61 settling criterion, and the trigger re-arms, so the
  out-and-back arc crosses cleanly in both directions. Refusals render honestly: a mid-event
  celestial field refuses the hand-down with its measured speeds, a coarse particle penetrating
  the site invalidates it on screen, and an unsettled site refuses to fold and says why. Landed
  limits, stated on the HUD and in the ledger row: this site's relief stalls the relax, so the
  patch is the exact conserving split with the density residual quoted (the release still gates
  any future entry into dynamics); the ball splits exactly but does not relax (an isolated
  sub-resolution body has no coarse environment to relax against); the fine site enters no
  dynamics yet. The refine rung itself learned two things from its first consumer: the density
  error is now denominated by the matter's own in-situ density at coarse-vacuum fringes (a free
  surface no longer reads an infinite error), and a measured convergence stall refuses promptly
  with the plateau stated instead of grinding to the iteration cap.

- **The descent camera holds f32 precision from orbit to standing height (docs/59 item 2).** Terra
  now renders under ONE camera-relative-eye convention (documented in `terra::fly_camera`): every
  draw uses the eye-at-origin view·projection, the eye is subtracted in f64 (per-vertex for the
  ground cap, as an f64-built model translation of −eye for the static globe/grain-shell meshes,
  and a zero eye for the star billboards), and no absolute-eye matrix exists any more; `View`
  no longer offers one. The relief textures stay glued to the surface across it via a triplanar
  anchor (the eye folded modulo the 8 m tile, re-added in the shader). In the final metres the
  coarse globe is skipped once the cap fully covers the view (`ground_cap::CAP_FULL_ALT_M`),
  the cap's depth-separation lift scales with altitude so it can no longer sit ABOVE a camera
  standing 2 m up (the old fixed 20 m lift showed its underside), and the near-plane floor drops
  from ~6.4 m to ~3 cm so the ground underfoot is not clipped. Native tests pin the scheme's
  bounds: sub-millimetre relative-eye round trip at planet radius, sub-pixel residual for the
  model-relative globe, surface-fixed texture phase, and the lift staying below the eye.

- **The zoom has a design (docs/59).** Celestial-to-local materialization gets its method, sourced:
  one-shot icosahedral particle splitting that conserves by construction (Feldman-Bonet, Vacondio),
  relax-then-release initialization against the coarse field, interface and contamination discipline
  from zoom-in practice, a Holsapple-Housen pi-scaling gate on the refined crater, and a per-event
  energy ledger. Order of work and named IOUs included.

- **One Earth serves the orbit and the ground (docs/59 order-of-work item 1).** The world
  definition owns the body: all three shipped scenes now read `assets/bodies/earth.json` and
  nothing else for Earth's identity and parameters. The space band's `EARTH_MASS` /
  `EARTH_RADIUS_M` / `MOON_*` constants are retired for cached reads of the definitions; Terra
  inherits its radius from the body its world names (`worlds/earth/world.json` no longer carries
  `radius_m`/`mass_kg`, and a laws scan refuses a planet block that overrides a defined body);
  and a ground world now declares WHERE on the planet it sits (`lat`/`lon`) and derives its
  gravity, air pressure AND its material strata from the shared body at that site
  (`LayeredBody::surface_strata`: materials and order from the body's own layers, band
  thicknesses a declared log2 vertical LOD, biosphere skin only on land - an ocean site's seabed
  is the body's own basalt crust). `worlds/ground/world.json` drops its private strata list.
  Digit-identity across the three paths is pinned by `one_earth_tests::the_three_scenes_read_one_earth`;
  docs/46 ledger row 16 narrows accordingly. Schema note: `GroundSurface.strata` now defaults to
  empty = inherited; an explicit column remains declarable for body-less sandboxes.

- **The re-coherence rung's energy debts are measured, and all three of its physics debts are
  on the ledger (docs/61, docs/46 row 17).** None is closed; two are measured, one is designed.
  Measured: the batch grain-to-voxel rung books the binned mass's remaining kinetic energy
  (settling is dissipation, bounded per grain by `m g Δ`) and its carried heat at the crossing
  (`Recohered::binned_kinetic_j` / `binned_heat_j`, energy-in minus remainder-out per column;
  heat counted only where the material's specific heat is sourced, an unknown stays unknown),
  because the voxel store carries no thermal state to receive them and inventing a fake sink was
  refused. `MatterSim::recohere_settled` returns the full audit instead of a bare voxel count,
  `Simulation` accumulates it (`recohered_kinetic_j()` / `recohered_heat_j()`), and
  `run-definition` prints a `recohered` line whenever the rung ran. A native conservation test
  holds the ledger identity (energy in = remainder out + audit) against independently computed
  expectations. Designed only: consolidation. Re-cohered rubble is still instantly
  bedrock-competent; docs/46 row 17c names the deferred state (porosity and strength fraction
  relaxing toward intact over a physical timescale) and the test that would close it.

- **The celestial field can initialize the local patch, conserved (docs/59 item 3): built, tested,
  deliberately unwired.** New `refine` module, the upward rung mirroring `recohere`'s downward one:
  a one-shot icosahedron split with a mandatory retained center child (13 children inheriting the
  parent's velocity and specific internal energy, masses summing exactly to the parent's), then
  relax-then-release with a frozen clock: children shift, damped, against the coarse field's own
  interpolated density with the coarse exterior held as a fixed guard band, and release is the
  stated 5e-3 relative density-error bound, never an iteration count. The two stencil constants
  were re-derived offline for the engine's own cubic-spline kernel by least squares over the
  kernel (separation 0.3051 h, child smoothing 0.7915 h in this kernel's support-radius
  convention; the literature pair, 0.2 h and 0.9 h mapped into the same convention, measures 4.9%
  L2 density error on this kernel against 0.7% for the derived pair). Interface discipline is
  enforced by refusal with stated reasons: one rung per interface, and a coarse particle inside
  the fine region is contamination that invalidates the refinement rather than being smoothed
  over. A five-quantity conservation ledger (mass, momentum, angular momentum, kinetic, internal)
  is audited before, after split and after relax; the split is exact to f32 rounding and the relax
  carries its own stated angular-momentum drift bound. Measured on native tests: the raw split
  blip is 7.5e-2 on a uniform basalt field and 9.5e-2 across a basalt/iron interface, both
  released at 5.0e-3. The Holsapple-Housen pi-scaling gate (gravity regime, v2.2.1 hard-rock and
  regolith rows) ships alongside for the future end-to-end crater check, unit-tested against a
  hand-computed Meteor Crater example. FLAGGED IOU: zero production consumers; the M4 zoom
  materialization milestone owns the camera trigger and the scene wiring (docs/46 ledger row 18).

- **A settled impact site re-coheres into meshed ground (docs/61).** New `crate::recohere`: the
  batch downward rung that returns a SETTLED region of any particle field to the voxel world, which
  the existing surface-nets mesher then renders as standable ground. The criterion is physical, not
  a frame count — quiescent speed `sqrt(2gΔ)` (below it a grain's kinetic energy cannot buy a
  one-cell rise) sustained for one cell dynamical time `sqrt(2Δ/g)`, tracked by
  `recohere::SettleGauge` in seconds of simulated time. Binning conserves mass (f64 accumulation of
  real grain masses; whole voxel quanta `ρ·Δ³` out, sub-quantum remainder STAYS particles) and
  material identity, and deposits through the one grain→voxel law (`matter::deposit_grain`, the
  per-grain path's body now shared as a free function). A still-moving region is refused with the
  world untouched. Production consumer: `Simulation::step` folds the quiet meteor aftermath back
  into the world (`Simulation::recohered_voxels()` exposes the count); the SPH-remnant and
  cohesive-wreck wirings are docs/61's flagged IOUs.

- **Pan input works for real hands and trackpads.** Shift plus left-drag now pans no matter
  whether shift or the button lands first: a left-drag upgrades to a pan the moment the modifier
  is seen, and in a scene with a pan handler that chord never means reverse walk (reverse stays
  on shift+ctrl). Shift+scroll and the horizontal wheel axis now feed the SAME pan path as the
  drag in all three scenes (Ground, Terra, the space band), with bare vertical scroll keeping its
  walk/zoom meaning, so a trackpad can pan without a middle button. The full-viewport status
  overlay on every scene page is now pointer-transparent, so a showing message no longer eats
  camera input.

- **One pan gesture across every scene.** Shift-drag or middle-drag now pans in the free-fly
  scenes too, mapped to each camera's own semantics: Ground translates the eye laterally in the
  view plane under the same free-movement law as walking (`Ground::pan_view`; the camera's matter
  shell still keeps it out of the terrain), and Terra slides across the surface through the same
  mover as its strafe keys (`Terra::pan_tangent` feeding `FlyCamera::move_tangent`). Both scales
  are derived from the scene's own view geometry, one frustum height of world per viewport height
  of drag at the aimed distance (Ground) or the current altitude (Terra), so the ground under the
  pointer tracks it one-for-one, map-style. Controls hints on both pages name the gesture.

- **The space scenes gained pan.** Shift-drag or middle-drag translates the look target off the
  focused body (`OrbitDemo::pan_view`). The offset is held in the frame that rides the focus body,
  so the framing follows the body's orbital motion instead of smearing against inertial space, and
  the Earth/Luna focus buttons (and `cycle_focus`) snap it back to zero. The pan scale is derived,
  not a feel dial: one frustum height at the focal plane per viewport height of drag, so the world
  tracks the pointer one-for-one at every zoom. Representation only; no matter moves. Scenes that
  supply no pan handler keep the exact previous gesture grammar.

- **The ground HUD leads with the ball's verdict.** The ball line now opens with the one-word
  structural state the sim already knows: INTACT, DENTED or SHATTERED, colour-coded, with parcels
  and bonds kept as the supporting numbers. Parcels are conserved matter, so their count never
  drops on impact; leading with them let a direct hit read as "still intact". New surface:
  `CohesiveBody::verdict()` names the bond state (all bonds hold / a minority fractured / fewer
  than half survive, the same boundaries the fracture tests assert), and `Ground::body_verdict()`
  exports it to the page.

- **Impacts deposit into the awake set through one door, and a meteor destroys the ball on its
  own (docs/23 steps 1 and 2, docs/60).** A ground impact event, wherever detection found it (a
  body contact forecast on the swept segment, a landing bisected to where the trajectory crosses
  the shared ground height, or an impact declared in a world file), now goes through ONE
  deposition operator, `Simulation::deposit_event`: terrain voxels, every cohesive body's parcels
  and every debris grain in range receive shares of the energy and momentum from one walk with one
  kernel (spherical spreading attenuated over the crater radius E/σ gives at the site), delivered
  through the operator that owns each container. No per-object branch decides who is hit; the
  isotropic kernel's missing shock shadowing and impedance split is a flagged IOU in docs/60.
  Inside an aggregate, each parcel's fate is now `damage::classify` on its deposited energy
  density against its own catalogued thresholds: a parcel past Intact holds no tensile bond, so a
  sufficient meteor shatters the iron ball (bonds fracture, parcels scatter, the hottest parcels
  melt and glow through the shared incandescence curve) while an insufficient one merely displaces
  it, with no line of code that says destroy. The ground scene's crosshair now reports the first
  MATTER the look ray meets (gold on a body's parcels, red on the terrain), so aiming at the ball
  means hitting the ball; the drop button throws the same 1,200 kg of iron at 17 km/s, a real
  asteroid arrival speed; and the ground page finally un-hides the sim HUD it was already filling.

- **The conformance ledger names its consumers, and the charter states the merge rule.** Every row
  in docs/46's ledger now carries a consumers column: the scenes and modules that actually
  instantiate the physics in question, each claim a grep result, with **none** written where the
  honest answer is none (`AirField`, the voxel-to-field demotion trigger, `MAX_EJECT`, body/debris
  coupling, the two rigid-body reps). A verified law with zero consumers stays open no matter how
  green its tests are. The new docs/46 §7 makes that the bar for merging: new physics lands either
  wired into at least one scene or carrying a flagged IOU naming the milestone that wires it;
  "built and verified" counts as inventory, not done.

- **The ball is matter (docs/23 step 1).** A ground world can declare solid `bodies` (material,
  radius, position); each is built as `Aggregate::cohesive`, a bonded lattice of real particles at
  the material's own density, with bond stiffness from its real elastic modulus (k = E*L, capped for
  explicit stability, flagged), damping derived from its restitution, and the named planet's emergent
  surface gravity. The body falls, rests on the terrain through the same
  `granular::terrain_contact_resolve` every grain and the camera shell use, and renders through the
  scene's one instanced particle path. A thrown meteor meets it through the one impact door:
  `interaction::detect_swept` forecasts the contact and the door's reduced-mass energy and momentum
  deposit into the body's parcels (`Aggregate::deposit_impact`), so its matter heats and recoils with
  no ball-specific branch. The shipped ground world places a 2 m iron ball at the initial crosshair
  point; the HUD and `run-definition` report its parcels, bonds, and height over the ground beneath
  it.

- **The camera-shell sweep no longer freezes the free-fly walk.** The swept resolve re-lerped each
  sample against its own mutated endpoint, which contracted every no-contact move toward last
  frame's eye by n!/n^n; any move longer than the shell left the camera frozen (wheel dolly and
  hold-to-walk were both dead in the ground scene, only mouse-look worked). The sweep now samples
  the fixed segment and carries the accumulated contact correction
  (`granular::sweep_shell_resolve`), with native regression tests.

- **The GPU gravity dispatch gains the LBVH Barnes-Hut tree above a second measured knee (docs/37).**
  The banked tree pipeline in `bh_gravity.wgsl` (Karras build, bottom-up COM, theta=0.5 traversal, the
  kernels `tools/gpu-bh-verify` verified stage by stage) is now live: `GravityField` routes any dispatch
  of `gpu_gravity::TREE_KNEE` (24000) or more particles to the O(N log N) tree instead of the exact
  O(N^2) direct sum, which keeps every smaller dispatch because there it is faster AND exact. The knee
  is read off the new `gpu_tree_speedup` sweep on an Apple M4 Max (Metal), full per-call cost on both
  sides: dead heat at N=12k, tree 1.2x at 24k, ~2x at 48k, ~5x at 96k, 9-12x at 192k (35-46 ms vs
  413 ms direct and 2.6 s single-thread CPU tree). The Morton sort stays on the CPU (the GPU radix sort
  remains unbuilt; the codes must transit the CPU either way, and the sort leg is inside the measured
  tree column). Enabling the path on Metal exposed that `cs_com`'s single-pass climb relies on
  release/acquire ordering WGSL's relaxed atomics never promised: internal COMs came back
  nondeterministic, so the dispatch builds moments with new race-free level-synchronous sweep kernels
  (`cs_com_sweep`/`cs_com_resolve`), pinned by determinism and theta-bound tests on Metal; the climb
  kernel remains for the Vulkan verifier. `GpuHost` now requests the WebGPU baseline limits instead of
  the stricter downlevel set, since the tree binds seven storage buffers and the browser scenes already
  get eight.

- **Orbital debris self-gravity dispatches to the GPU above a measured knee.** The verified
  `cs_gravity_direct` direct sum (`gpu_gravity`, checked against the CPU brute-force sum) is wired
  into the live path instead of sitting dispatched-to by nothing: `Aggregate` carries an optional
  `GravityField` built on the scene's shared wgpu device (the same device the renderer and `gpu_sph`
  run on), and `accelerations` shunts any pass whose gravity-active count reaches
  `gpu_gravity::DIRECT_SUM_KNEE` to the exact GPU sum in place of the θ=0.5 CPU tree. The knee (600)
  is read off the `gpu_gravity_speedup` crossover, not guessed: CPU wins at N=400, GPU from N=750 on
  the measuring box, and the discrete-card history agrees. The orbital scene attaches the field when
  an impact materialises its debris cloud. Natively the dispatch is synchronous and exact; in the
  browser it is the engine's two-phase non-blocking read-back (one submission deferred, the CPU tree
  covering passes still in flight, because WebGPU forbids blocking). Measured end to end at N=3000
  debris on an Apple M4 Max: acceleration pass 15.2 ms to 7.0 ms, full `step_block` frame 117 ms to
  78 ms; the exact sum also removes the tree's multipole error, so fidelity rises with the speed.
- **The CPU Aggregate debris path is deleted; the orbital scene has ONE collision resolution
  (docs/58 item 7; docs/46 ledger rows 1 and 3 closed).** `OrbitDemo` no longer holds a
  `moon_debris: Option<Aggregate>`: the swept-collision materialization block, the CPU debris
  substep mode, the crater-wall/heal render machinery, the per-fragment snapshot plumbing and the
  `start_birth` CPU birth scenario are all gone: a dropped moon resolves through the same GPU SPH
  machine as birth (runtime-proven end to end, headed Chromium on Metal, zero console errors), and
  a bare point mass that reaches contact now merges inelastically and momentum-conservingly into
  the planet with its energy reported, never materialised twice. Public-API deltas: `start_birth`
  removed (no caller since the birth scene moved to `start_gpu_impact`); `disk_stats_json`
  delegates to the SPH read-back measurement outside geologic time; `debris_count` counts the SPH
  snapshot; `nudge_aftermath_rate` nudges geologic time only. `impact::build_impact_debris` (the
  moon-into-Earth wrapper) retired with its last caller; `build_impact_debris_between`/`_scaled`
  and the furrow/plough physics stay, consumed by that module's own measurement tests. The retired
  CPU physics pin is ported to the SPH seam:
  `gpu_sph::a_dropped_moon_impact_leaves_most_matter_bound_on_the_sph_path` stages with
  `build_far_apart_n`, assembles the energy-conserving drop geometry with
  `assemble_from_relaxed_n`, steps the CPU KDK twin (`HydroBody::step`), and asserts most matter
  stays bound (measured 100%) with emergent shock heating past the 800 K emission threshold
  (impactor 1,977 K to 34,349 K). The SPH remnant measures 5,873 km live (5,601 km at the native
  seam), an 85%-mass radius, and the declared Earth's own 85%-mass radius is 5,941 km, so the
  remnant is within 1.2% of an intact Earth by the same yardstick; its re-coherence to a
  standable surface remains docs/61's flagged IOU 1.

- **The live de-orbit hand-off runs on the generic N-body primitives; its two-EOS collapse is dead
  (docs/58).** `start_live_drop_sph` stages the colliding pair with `build_far_apart_n`, the same
  builder the declared birth path uses, so each body's layers reach the GPU with their own catalogue
  EOS through the shared N-material table kept in `sph_eos`; the flagged collapse onto two fixed
  slots (basalt-like vs iron-like by reference density) no longer happens on this path. The live
  `Assembling` arm places the collision with `assemble_from_relaxed_n`: the target's spin is handed
  over as the FULL vector `omega = L/I` (any axis, no +z projection), and the impactor's spin stays
  a zero vector as a narrowed Law V IOU (the assembly accepts per-body vector spin now; what is
  still missing is per-body spin state in the N-body integrator, which keeps only the planet's
  `spin_l`). The declared birth path is untouched by the arm change (it already ignores the legacy
  pair and re-uploads the kept table).

- **The declared birth impact builds through the generic engine (docs/58 item 7).**
  `start_gpu_impact` no longer builds its bodies through the Earth/Theia-shaped
  `build_far_apart_from` with the fixed `[basalt, iron]` pair: it particalizes each body from its
  declared matter via `build_far_apart_n` (equal particle mass across the bodies, the target
  setting it) and keeps the shared N-material EOS table in the new `sph_eos` field for the
  assemble and dynamics uploads, so every particle carries its own catalogue material as `mat`.
  The `Assembling` re-upload now reads that kept table on both the declared and the live path
  (the live relax staging stores its two-slot pair there unchanged for now); the legacy pair the
  two-body assembly returns is ignored. The disk geometry is unchanged, only the build.

- **The GPU SPH gains N-material upload and N-body assembly (docs/58 items 4/5/7).**
  `GpuSph::upload` now takes a material EOS table (`&[SphEos]`, up to `MAX_MATERIALS` = 16 entries,
  the buffer sized to match) instead of the fixed `[basalt, iron]` pair, and `SphEos::from_tillotson`
  mirrors any engine-side Tillotson EOS to the GPU, so a particalized body's own catalogue materials
  can reach the shader rather than being collapsed onto two slots. The new `SphAssembly` builds the
  particle set plus the shared EOS table for a collision of any number of bodies: each body is
  appended with its own source index as provenance, and materials dedup across all bodies into one
  table. `assemble_from_relaxed_n(particles, placements)` places each source body at its own
  `{offset, vel, spin}` where spin is a vector (any axis, applied as omega cross (r - com)); the
  two-body `assemble_from_relaxed_at` now delegates to it, byte-identical (the +z scalar becomes
  `omega = (0, 0, spin)`). `build_far_apart_n(bodies, separation)` particalizes each
  `(matter, resolution)` and places the bodies far apart on a line for the GPU relax, returning
  particles plus the shared deduped EOS table plus softening and relax dt: the generic relax input
  for any number of bodies. The declared birth path is unchanged: it passes its `[basalt, iron]`
  pair as a two-entry slice.

- **The live drop particalizes each body's own matter; the definition-id stopgap is gone (docs/58).**
  `start_live_drop_sph` no longer overwrites `impact_def` with `earth`/`moon` id strings: at the live
  hand-off both colliding bodies are built by `HydroBody::particalize` from the layered matter the
  scene declared per body (`BodyMeta.matter`), each layer carrying its own catalogue EOS, specific
  heat and geotherm, and staged for GPU relaxation by the new composition-agnostic
  `gpu_sph::far_apart_pair` (which the declared birth path now also stages through, so where a
  relaxing pair sits is answered once). The resolution stays the engine's 2400-particle budget at one
  particle mass across the system, with the birth builder's small-body floor. The `Approaching`
  resolve distance for a live drop reads the colliding bodies' own mass and radius (the same inputs
  the crossing detection used), not the birth definitions. A body that carries no matter (a bare
  point mass, or the un-migrated default scene) is no longer eligible for the SPH hand-off and stays
  a point mass on the CPU contact path, rather than being rebuilt from a named definition.

- **The live moon-drop wiring reads the generic body (docs/58).** `live_resolution_crossing` takes the
  planet's index, resolved from the role the scene declared (`planet_idx`), instead of assuming the
  planet sits at `bodies[1]`; the `Approaching` separation check and the `Assembling` body-centric
  geometry read the same role-resolved planet, and the crossing test now covers a permuted body order
  reporting identical geometry. The `Assembling` arm derives the target's spin rate with the moment of
  inertia emergent from the body's own layered matter (`spin_inertia()`), replacing the uniform-sphere
  `2/5 M R^2` with the hardcoded Earth radius, so the spin handed to the SPH reproduces the declared
  day length. The solid-sphere constant's one remaining use is the CPU debris materialization, which
  retires with the `Aggregate`. The live handoff still names `earth`/`moon` by definition id: per-body
  matter carries composition, not the id `ImpactDef` resolves definitions by (recorded at the site).

- **A de-orbited moon now enters the SPH machine at its resolution distance.** When the engine detects
  an orbiting body crossing `accretion::resolution_distance` of its planet (the new native-tested
  `live_resolution_crossing` check, run right after each N-body substep), it starts the same GPU relax
  as the birth impact and `Assembling` places the collision with `assemble_from_relaxed_at` on the LIVE
  body-centric (offset, relative velocity) read from `self.bodies` at assembly time, never the birth
  scene's synthesized canonical approach. Earth's spin is handed over as `spin_l.z / (0.4 M R^2)`; the
  impactor's spin is 0.0, a flagged Law V IOU (the engine keeps no per-body spin state). The CPU
  `Aggregate` debris path is untouched and still pinned by its tests; retiring it is the next step.
- **Doc truth-up: the architecture map traces the one SPH path.** docs/32 §6 now describes the live
  birth trace (the GPU SPH machine with its two entries, the declared impact and the live-drop
  hand-off) instead of the retired CPU `Aggregate` debris path, with anchors re-verified against the
  current tree; the stale probe-path and terrain-contact mentions are re-anchored to their current
  callers. CLAUDE.md's suite counts are re-measured (379 run by default, 22 ignored, per-file
  breakdown listed), and the impactor-spin IOU in `lib.rs` names its wiring owner (the generic
  body's per-body `ang_mom`, docs/58 item 3). No behaviour change.

- **The public pitch claims the discipline, not the absolute.** The READMEs and the landing hero no
  longer assert outcomes the conformance ledger (docs/46) disproves: the four pillars are framed as
  the goal, pillar 3 describes the ground scene's real craters instead of the deleted terrain
  slice, the prior-art absolute is qualified, and the hero pitches the auditable discipline (fudges
  are bugs on a public ledger, with the test that closes each one) and links the ledger as proof.
  Birth of the Moon stays the hook.

- **Docs truth-sync:** the READMEs describe the engine as it is (GPU SPH giant impact with a
  Tillotson EOS; no rapier or MLS-MPM, which were never dependencies; the phase ladder and the
  deleted terrain slice are gone from the pitch), SECURITY.md is a real policy instead of the
  GitHub template, and the stale hero-field TODO in `web/src/landing.ts` is deleted (the field
  has been live since it was built; the TODO referenced a handoff spec that no longer exists).
- **Wasm download weight is now tracked.** The release `engine_bg.wasm` baseline is recorded in
  the versioning doc (811,915 bytes raw, 322,386 bytes gzipped on 2026-07-23), measuring it is a
  release-checklist step alongside the `wgpu` version note, and the CI wasm job prints the raw and
  gzipped sizes on every PR so growth lands attributed. No behaviour change.

- **The site can be served from a subpath.** A `BASE_PATH` build variable sets Vite's base, and
  the runtime joins root-absolute URLs (worlds, surface rasters, the star catalogue, the scene nav)
  onto it through `withBase` (`web/src/base-url.ts`), so the URLs the engine hands back at runtime
  land under the prefix too instead of escaping the site. Serving from the domain root is unchanged.
- **Resolution-on-demand cap impacts (docs/39) — the moon-drop caps modern Earth instead of melting it.**
  A small impactor now resolves the impactor(s) whole + a CAP of the target, keeping the target's bulk an
  abstract gravity source + boundary (`GpuSph::set_bulk`), so a Moon on Earth is a localized surface impact
  (blue Earth + a bound debris halo), not a whole-planet magma ocean. Comparable-mass impacts (birth) still
  resolve whole-body. New engine API: `HydroBody::particalize_cap`, `gpu_sph::assemble_from_relaxed_n` cap
  path, `GpuSph::set_bulk`. Deployed to integrity.bothead.net (one- and two-moon drops verified). The render
  no longer applies proto-Earth's magma glow to a modern-Earth resolve.
- **Groundwork for terrestrial (Ground-scene) SPH impacts (docs/39 surface instance), not yet wired.**
  `sph_step.wgsl` gains a **planar bulk mode** (a flat ground floor + uniform g, `GpuSph::set_bulk_planar`)
  alongside the planet sphere — one shader, data-selected. `gpu_sph::promote_ground_cap` promotes the voxel
  terrain under an impact into real SPH matter (following the real hills/strata/water). Regolith EOS is a
  flagged gap (basalt fallback). These are foundations; the Ground meteor is not yet routed through them.
- **`tools/sph-verify` now checks the bulk boundaries.** Beyond the force kernel + KDK integrator, it verifies
  the spherical and planar bulk floors on the real shader (a grain falls and rests, no leak, no launch). Run
  it for any `sph_step.wgsl` change.

- **The CPU `Aggregate` collision path is retired from the space scene — one SPH engine for every
  collision (docs/58).** Dropping a moon (one- or two-moon world) and braking a moon into a crash now
  resolve through the same GPU SPH machine as the birth scene, via `route_bodies_to_sph`. The moon-drop
  used to materialise a CPU `Aggregate` debris cloud at surface contact; a light impactor (the Moon is ~9×
  lighter than Earth) even resolved *twice* because its tidal-resolution distance falls inside contact, so
  it reached contact before the SPH handoff and tripped the old detector too. Fixed: the SPH handoff is now
  `resolution_distance.max(contact)` (matter resolves when tides dominate OR surfaces meet), and detection
  routes to SPH instead of resolving on the CPU. Removed from the scene: the `moon_debris` field +
  `build_impact_debris_scaled` call, the O(N²) CPU debris advance/render, `start_birth`, and the CPU
  crater. **Consumer note:** `start_birth()` is gone from the JS API; `OrbitDemo::debris_count()` now
  counts the live GPU SPH read-back (0 outside a resolve); the
  `IMPACT · N fragments` HUD line is replaced by the live `GPU impact · disk …` line. The
  `aggregate::Aggregate` solver module remains (general N-body particle solver, still used by the
  atmosphere and impact tests).

- **Tillotson EOS parameters moved to the material catalogue (docs/04).** The condensed-matter equation
  of state (`eos::Tillotson`) now reads its parameters from a `tillotson` block in `data/materials.json`
  instead of constants baked in code — so a world is a world is a world: improving a material improves
  every scene. Each block carries its own `status` (`verified`/`partial`/`provisional`) and `source`, so
  provenance moved *with* the numbers and is queryable, not buried in a comment. Byte-identical values →
  no physics change (full suite green, incl. the giant-impact integration tests). Migrated: granite,
  basalt (verified), peridotite (dunite analog), iron (compressed branch verified). Any material given a
  block becomes available automatically via `Tillotson::for_material`.
- **Sourced the provisional EOS sets — and caught a 10× bug.** Peridotite's Tillotson parameters were a
  mistranscribed Marinova 2011 olivine fit (`B` 10× too stiff, `E0` 10× too low — the "puffed up" symptom
  flagged in `eos.rs`); corrected to the genuine set. Added sourced **water ice** (Benz & Asphaug 1999,
  verified) and **water** (SWIFT/Melosh, provisional). The eos physics tests now iterate the catalogue, so
  every Tillotson material is validated automatically.

- **New scene: `/ground.html` (docs/55)** — a regolith ground world rendered from
  `/worlds/ground/world.json`. Every world number is in the file (size, relief, strata, camera, gravity,
  grain size); the scene supplies a camera rig, a "Drop meteor" button and three passes. Procedural
  material textures from cited optical properties; sky derived from the declared atmosphere.
  **The camera is MATTER** — a transparent shell on the shared `granular::terrain_contact_resolve`,
  replacing the clamp; its half-extent ≥ near-clip so the frustum cannot cross the surface.
  **Known gap:** the crater refills, because the CPU `MatterSim::step` has no grain-grain contact so
  ejecta cannot form a blanket. Next: step these grains on the GPU granular container.

- **The surface is data (docs/54).** `world_def::GroundSurface` declares patch size, fbm octaves, relief
  band, sea level and material strata; `world::generate_from` builds it; `Simulation` uses it.
  **Output-neutral** — the declared defaults are voxel-identical to the old hardcoded patch, asserted by
  test, with the converse asserted per dial. `world::terrain_height_with` is the declared-relief form;
  `terrain_height`/`generate` remain as shims on the defaults.
- **Mistyped definition keys are refused** (`deny_unknown_fields` on the ground/impact schema). serde
  ignores unknown fields by default, so a typo silently ran a different world than the file described.
- **`run-definition` accounts for every grain** — created / returned to voxels / in flight / **lost
  off-patch** — because "0 particles" cannot distinguish de-resolution (matter conserved) from the
  off-patch cull (matter deleted). Measured: 96 m patch 0.0% lost, 48 m patch 28.8% (ledger row 9).

- **The engine runs from a DEFINITION (docs/53).** New `engine::simulation::Simulation` builds the voxel
  world, the shared `MatterSim` and the `ResolutionField` from a `"ground"` world and steps them — no
  scene struct, no canvas, no `wasm_bindgen`. New `GroundDef`/`GroundEvent` schema (`impact`, `ejecta`),
  `definitions/ejecta-ground.json`, and a headless `run-definition` binary that also reports the solid-voxel
  delta so de-resolution (matter conserved) is distinguishable from the off-world cull (matter lost).
  **Closes docs/46 ledger row 15** — the systems deleting terrain orphaned have a production consumer
  again, and it is a file rather than a scene.

- **The engine can acquire a GPU with no browser (docs/52).** New `engine::gpu_host::GpuHost::headless()`
  (native only) and **target-specific wgpu backends** — WebGPU for wasm32, wgpu's defaults (Vulkan on
  Linux) elsewhere. Target tables rather than a cargo feature, because features unify across a build graph
  and targets do not, so a native backend cannot leak into the browser build. Adapter selection is
  explicit (`INTEGRITY_ADAPTER`), filters out CPU fallbacks, and **refuses to guess** when several GPUs
  are present. Verified on hardware: RTX 5060 Ti over Vulkan compiling the shipping `sph_step.wgsl`.
  **The browser build is unchanged** (wasm + wasm-pack clean, both scenes rig-verified).

- **Birth of the Moon is a DATA world (docs/51).** New `"impact"` world type (`world_def::ImpactDef`) +
  `/worlds/birth/world.json` + `OrbitDemo::load_impact_world`. The giant impact's initial conditions —
  body radii, softening, core-resolution factor, approach speed (×v_esc), start separation, impact
  parameter, proto-target spin, relax separation — are declared in the file instead of compiled in. The
  LAWS stay in the engine. **Output-neutral:** every default is the constant it replaced, asserted by test.
  `gpu_sph::build_far_apart_from` / `assemble_from_relaxed_with` take the def; the old names remain as
  shims on the declared defaults.
- **docs/46 ledger row 14 NARROWED** (scene instances were already data; one scene was compiled in) and
  **row 15 ADDED** — deleting terrain left `MatterSim`, `ResolutionField` and the voxel `World` with ZERO
  production consumers, and the granular pipeline reachable only from a compute-only diagnostic.

- **One GPU particle container (docs/50).** `crate::gpu_store::ParticleStore<T>` holds the particle
  buffer, capacity/count, `append`/`replace`, and the two-phase async read-back for BOTH the granular and
  SPH pipelines; each previously carried its own byte-for-byte copy. Solvers unchanged (docs/46 §1).
  `GpuParticles::count`/`readback_count` are now methods, not public fields.
- **The terrain scene (`Engine`) is REMOVED** — the first scene designed, superseded. `terrain.html`,
  `src/main.ts`, the vite entry, the nav link and 25 terrain-only rigs go with it. `lib.rs` 5,548 → 3,794.
  `engine::Engine` is no longer exported; `OrbitDemo` and `Terra` remain.
- **docs/46 ledger row 14** — a scene is engine code, not data: deleting one cost 1,516 lines inside the
  engine crate plus a public-API change, when it should have been deleting a description.
- **`scripts/rig.sh` gains `--restart` / `--stop`** and fixes three harness bugs: a self-matching `pkill`
  that killed the caller, a dev server that held the script's stdout open (hanging any piped invocation),
  and a vite invocation that served 404s while logging "ready".

- **`World::surface_top_voxel` is O(1)** — a cached per-column `tops` raster replaces an O(height)
  top-down scan that was **16.7% of the terrain frame**. Every `set_voxel` recomputes its own column, so
  the cache is exact by construction. **Output-neutral.** Measured: terrain 55.6 → 41.8 ms/frame
  (17.9 → 23.4 fps, 1.31×).
- **Rig harness: one launcher, one command.** `web/rig/_launch.mjs` holds the Chromium flags for all 67
  rigs — critically `--disable-frame-rate-limit`, without which this headless setup paces every page at
  exactly 1 Hz and every fps measurement is meaningless. `scripts/rig.sh` starts Xorg, rebuilds wasm only
  when Rust/WGSL changed, and forces a vite restart after any rebuild (the stale-wasm trap).

- **Video rig — smoothness and continuity.** `scripts/rigvideo.sh <rig>.mjs` records the composited
  screen losslessly while a rig runs; `scripts/analyze_motion.py` reports freeze %, delivered fps, worst
  hitch, discontinuity jumps and steadiness, with `--selftest` controls (known smooth / stuttery /
  frozen) to read them against. **Correction (2026-07-21):** its first reported finding — "terrain and
  birth deliver ~1 fps" — was a HARNESS ARTIFACT, not the engine. Chromium paces this headless setup at
  exactly 1 Hz without `--disable-frame-rate-limit`. True rates: terra ~354, birth ~52, terrain ~23 fps.

- **`crate::render`** — the scene-agnostic render scaffolding (`GpuMesh`, `UniformSlot`, `Camera`, the
  uniform PODs, `DEPTH_FORMAT`, and the generic buffer/mesh/depth helpers) lifted out of
  `#[cfg(target_arch = "wasm32")] mod app`. All three scenes used these identically. **Behavioural
  change: none.** lib.rs 5,684 → 5,548. Completes the three mechanical lifts (`gpu_sph`,
  `gpu_particles`, `render`); what remains in `mod app` is genuinely per-scene.
- **docs/46 ledger row 13** — incandescence has two curves (`emission::incandescence` vs a private copy
  in the space band). Logged with evidence, not unified: it is a visual change needing its own verification.
- **New rig `web/rig/all_scenes.mjs`** — shoots terrain + birth + terra in one run with a blank-page
  control, for changes to shared render code where a single-scene check proves nothing.

- **`GpuParticles` is `crate::gpu_particles`** — the GPU particle container moved out of
  `#[cfg(target_arch = "wasm32")] mod app` into a scene-agnostic module compiled on every target, and
  took its own configuration with it: `GRID_TABLE_SIZE`, `GRID_BUCKET_K` and `MAX_PARTICLES` are now the
  container's, not the terrain scene's. Sibling of `gpu_sph`, which is the precondition for hosting both
  pipelines on one allocator/render path (docs/33); the solvers stay specialized (docs/46 §1).
  **Behavioural change: none.** lib.rs 6,031 → 5,684.
- **New `WORKGROUP` constant, pinned to the shader.** `dispatch` mirrored `@workgroup_size(64)` with a
  bare literal in two places; a mismatch would silently under- or over-dispatch (under-dispatch = a tail
  of grains that never steps, with no error). Now named and checked against every `@compute` entry point
  in `particle_step.wgsl`.
- **New rig `web/rig/debris_container.mjs`** — exercises the container end to end in the live scene
  (meteor → append → step → readback → de-resolution), which a static terrain screenshot does not.

- **`gpu_sph` compiles natively; its shader layouts are pinned in-crate.** The module was
  `#[cfg(target_arch = "wasm32")]` because of exactly one line — an `Rc<Cell<bool>>` in a `map_async`
  callback, which wgpu bounds by `WasmNotSend` (a no-op on wasm, `Send` elsewhere). Now
  `Arc<AtomicBool>`, so ~700 lines of shipping GPU host code are under `cargo check`/`cargo test` for the
  first time. New in-crate guards pin `SphParticle`/`SphEos`/`SphParams` to `sph_step.wgsl` field-for-field.
  **Behavioural change: none** — but `SphParams::_p0` is renamed **`omega`** to match the shader, which
  reads that slot as a rigid-rotation rate for `cs_relax`'s rotating-frame relaxation. Same bytes, same
  value (0.0); a consumer constructing `SphParams` literally must use the new field name.
- **The WGSL↔Rust layout checker is shared** — `wgsl_layout.rs` (test-only); `gpu_layout`'s private copy
  is gone. One parser pinned to every shader that has a Rust mirror.
- **Rigs take `PORT` (default 5173) and `OUT` (default `/tmp/rigshot`) from `rigshot.sh`.** Replaces 13
  hardcoded dead ports and a hardcoded dead scratchpad path in 30 rigs. `birth_shot.mjs` now defaults to
  the LOCAL dev server instead of the public site. `web/rig/README.md` records what these rigs are: one-off
  instruments, not a test suite.

- **The central resolution system — the Analytic → Resolved hand-off, inherent (docs/49).**
  `resolution::ResolutionField` holds active physics as analytic `Effect`s, propagates them by cheap math
  while off-camera, and materialises each one the frame it enters view — through the SHARED matter path
  (`MatterSim::spawn_region` for carried matter, e.g. a far-side impact's ejecta arriving), never a
  per-backend adapter. One `update()` call per frame is the entire wiring, identical for every scene. New
  `MatterSim::spawn_region` (deposit carried matter as grains, vs `materialize_region`'s excavation).
  Wired into the terrain `Engine` (`register_effect` feeds it; no sources registered yet, so live behaviour
  is unchanged). 3 field tests incl. the Moon lifecycle end to end.

- **The core resolution controller (docs/49) — `resolution::ResolutionController`, THREE modes.**
  Existence is the physics' (necessity/admission — an unwatched wheel still sinks); the camera chooses the
  REPRESENTATION. `ACTIVE-PHYSICS × IN-VIEW → {Bulk, Analytic, Resolved}`: no active physics ⇒ `Bulk`
  (rendered at camera LOD); active but off-camera ⇒ `Analytic` (cheap math, propagate the effects — a
  far-side Moon impact is here); active and in view ⇒ `Resolved` (particle sim + render) at the finer of
  camera and physics granularity. The camera never gates existence — active physics off-camera is never
  `Bulk`. One fidelity dial (`angular_resolution`). Decision logic only; not wired into a scene yet
  (docs/49 §5). 6 tests.

- **Quasi-static admission test (docs/44 §4b) — `resolution.rs`.** Sizes the region a resting/rolling load
  must resolve from the material's own yield: `resolved_depth(pressure, patch_radius, yield)` returns the
  depth the contact stress reaches yield (closed-form Boussinesq root), and **0 when the load is below
  yield** — a car on basalt resolves zero particles, exactly. Verified against docs/44's worked table
  (basalt 0, regolith 0.096 m, sand 0.409 m). The LAW only; nothing wires it into a scene yet. Boussinesq
  is a conservative sizing envelope, never a force law (flagged, docs/44 §4b).

- **Hierarchical spatial hash on the GPU (docs/47 §1) — grains of different size can now find each
  other.** `cell_size(level) = base_cell·2^level`, one table, level folded into the hash key; the force
  gather walks every populated level. `Params` gains `base_cell`/`max_level` with **no struct-size
  change** (reuses reserved padding; layout guards confirm). At `max_level = 0` — every live scene — the
  walk collapses to the old ±1 scan and output is **bit-identical** to the flat grid. `gpu-verify` gains a
  cross-level contact scene (G0) and a production-N mixed-size bench. **Measured limitation:** the
  multi-level gather is ~21× slower at 5 levels / N=60k (117 ms vs 5.5 ms uniform, RTX 5060 Ti), because a
  big grain must scan the fine level to find its neighbours; the fix (deterministic symmetric scatter) is
  scoped but not built, so mixed-size is correct-but-slow and gated off by default.

- **The GPU granular step is now RUN-TO-RUN DETERMINISTIC.** New `cs_grid_sort` pass orders each spatial-
  hash bucket by particle index between insert and force accumulation. `cs_grid_insert` took its slot from
  `atomicAdd`, so bucket order was decided by thread race; `cs_forces` summed contacts in that order and
  float addition is not associative, so identical input gave different output (measured: 7/174 grains
  diverging by up to 8.3e-5 m after 40 frames, amplifying to ~6% on `gpu-verify` scene E). The full
  `gpu-verify` suite is now **bit-identical across runs**, and gains scene **D0** which asserts it. This
  matters beyond tidiness: scene I is the fudge detector, and its tolerance was previously wider than its
  own reproducibility, so any regression smaller than the drift was invisible. Adds one dispatch per
  substep over the hash table — the same fixed shape as `cs_grid_clear`, and removable by the same
  occupied-cells-only fix.

- **GPU particles carry their own radius (docs/47 §1).** `Particle` grows 64 → 80 bytes with a
  per-particle `radius` (plus a reserved padded row). The shader now uses THIS grain's size wherever a
  global one was assumed — contact `touch = ri + rj`, headroom, terrain penetration, drag cross-section,
  the resting test — so `P.part_half`/`P.c_radius` no longer set per-grain behaviour. **Plumbing only:**
  the CPU still gives every grain the same radius, and mixed sizes need the hierarchical grid mirrored
  into WGSL first, since a flat grid's ±1-cell invariant breaks as soon as radii differ. Verified against
  the shader by both layout guards; `gpu-verify` shows no new scene failures (the one failure, scene D
  repose, fails identically on `main`), and the numeric difference is below the harness's own
  run-to-run noise.

- **NEW `grid` module — the hierarchical spatial hash (docs/47 §1).** Neighbour finding that does not
  assume one grain size: `cell_size(level) = base·2^level`, each item at the level whose cell is at least
  its own contact diameter, each pair enumerated exactly once by scanning own + COARSER levels only.
  Replaces the reasoning behind a single global `cell_size` — growing that cell to the largest grain
  survives a 2× ratio and collapses at 100× (a 1 m cell packed with 1 cm grains holds ~10⁶ of them, so a
  ±1-cell scan degenerates to O(N)). Cost follows NON-EMPTY levels with no cap; an unused level is an
  O(1) skip. `pairs_within` is the reference, **pinned to brute force by test** across a 100× size range
  and on a boulder-among-pebbles fixture. CPU reference only — the WGSL mirror is not written yet, and
  the live GPU path still uses the flat single-size grid.

- **Contact is now SIZE-AWARE and force-based — the prerequisite for multi-granularity (docs/47 §1).**
  `granular::contact_force` returns the FORCE on a grain (its partner receives exactly the negative), so
  grains of different size and mass each accelerate by `F/m` and **momentum is conserved exactly**. The
  old `contact_accel` returns a per-mass acceleration applied as `+a`/`-a`, which is correct only while
  every grain is identical: unequal masses make that unequal and opposite FORCES, manufacturing momentum
  at every contact. This retires the approximation the module header has flagged from the start
  ("we model all debris as equal-mass grains ... Per-material mass is a later refinement").
  Contact now begins at `ri + rj` rather than `2·radius`. Adds `granular::grain_radius_for`
  (docs/47's `L_contact / n_across` sizing rule) and `granular::effective_radius`. **Equal grains
  reproduce the existing law exactly** — asserted, so no existing scene changes answer. Pure law only:
  the GPU path still carries one grain size per dispatch.

- **BREAKING (API): `mesher::build_earth_cap` takes a `field: Option<&World>`.** Pass the world and the
  bulk cap follows the persistent T0 `displacement`, so a de-resolved crater renders as a crater instead
  of pristine relief. `None` keeps the old pure-procedural behaviour.
- **NEW `axle` module — the revolute joint (docs/47 §3).** Holds a wheel's hub on a chassis anchor while
  leaving rotation about ONE axis free, as a CONSTRAINT rather than a spring: a penalty joint stiff enough
  to hold a wheel on is also stiff enough to launch it. `axle::resolve` projects the hub back onto its
  anchor without writing velocity (zero injected energy), matches COM velocity as a reported impulse, and
  preserves spin about the axle axis exactly while refusing wobble. `axle::angular_velocity` recovers a
  particle cloud's spin from linear momenta alone (`ω = I⁻¹L`) — **no rotational degree of freedom is
  added anywhere**, so a force couple spins a wheel and the axle passes the torque through. Reactions are
  returned for the caller to apply to the chassis. No vehicle uses it yet.
- **FIX: demotion no longer strands the sea.** `column_is_bakeable` now refuses columns under water — a
  sea column has two surfaces (seabed and waterline) while the T0 field stores one height per column, so
  baking one recorded the seabed, freed the ground beneath, and left 1,514 water voxels floating. Adds
  `World::demote_patch_to_field` (atomic — a half-demoted patch cannot be rendered). Consequence worth
  knowing: whole-patch demotion cannot fire on a world with a sea (7.4% of columns wet, scattered across
  the patch), so per-column demotion is a prerequisite rather than a refinement.
- **One authoritative ground query — `World::ground_top_voxel`.** Returns a column's voxel top while it
  is resolved and the SAME top after it is demoted to the T0 field, so de-resolution is invisible to
  whoever asks where the ground is. The GPU grain heightfield, the CPU bilinear contact surface and the
  bulk cap all read it; previously those three disagreed, and demoting a column would have dropped grains
  through the floor and rendered the crater as untouched ground. Adds `World.demoted`, which separates
  "baked into the field" from "excavated to nothing" — a zero displacement cannot. Notably this needs
  **no sub-voxel heightfield**: the bake preserves an already-quantised surface, so the field returns the
  identical integer top and the GPU's `array<i32>` is untouched. Nothing triggers demotion yet; this
  makes it safe, not active.

- **BREAKING (API): `MatterSim::materialize_steep_terrain` drops its `steep_drop` argument.** Terrain
  stability is now Mohr–Coulomb — a face stands if friction holds the slope OR cohesion holds the bank —
  so there is no step-height threshold left to pass. Call sites just delete the trailing integer.
- **Terrain has a friction term (docs/45).** Slope stability implemented only cohesion
  (`h_crit = fracture_strength/ρg`) behind a constant that tolerated a 72° face for every material, while
  the grains have derived their angle of repose from `friction_coefficient` since docs/23. Ground and
  grain now answer the slope question with one law, `granular::face_stable`, reading the same DB datum.
  Cohesionless material (gravel, sand) can no longer stand a vertical face at any height but is stable as
  a slope at its own repose angle; **rock cliffs are unchanged and canyons do not flatten**. Stabilisation
  converges to a fixpoint instead of shedding grains without bound (measured: 106→622 grains/pass and
  rising, versus 0 on a second pass now), and undisturbed terrain is left alone (470 → 0 grains).
- **Slumped material no longer hangs inside the collision surface.** Faces are cut to their *stable*
  height rather than down to the neighbouring column, so grains come off the wedge above the resulting
  talus ramp: worst penetration against the bilinear surface 2.75 m → 0.50 m. Known limit, flagged as a
  resolution IOU: an integer heightfield cannot express a slope between 0° and 45°, so repose is enforced
  to within `1/r` over an `r`-cell baseline (~3.6° at the 8-cell default).
- **BREAKING (world schema): atmospheres declare MASS, not pressure.** `atmosphere.surface_pressure_pa`
  is removed; declare `atmosphere.mass_kg` (and optionally `composition`) and surface pressure is DERIVED
  as the weight of that column, `P = M·g/(4πR²)`. Earth's world file previously declared 101,325 Pa
  against an emergent 99,049 Pa, so Terra rendered a 2.2%-different atmosphere from the terrain and orbit
  scenes. One planet now has one atmosphere, and an airless world is just `mass_kg: 0.0`.
- **Drag is a force now, and `matter::DRAG` is gone.** The GPU particle step applies
  `a = ½ρ_air v² C_d/(ρ_grain·s)` against an air density derived from the planet's declared atmosphere
  mass; the `drag` multiplier uniform becomes `air_rho` (0 = vacuum). A grain's own density and size set
  how much the air can push it. Verified against hand calculation on hardware (10 → 9.976 m/s, predicted
  9.976), and a vacuum particle now keeps its speed exactly.
- **Air is now something to move through** — `atmosphere::air_density_at` (barometric profile, derived
  from the planet's *emergent* surface pressure, air's real molar mass and the verified `scale_height`)
  and `atmosphere::drag_accel` (quadratic `½ρv²C_dA`). Sea level reproduces 1.225 kg/m³; an airless body
  gets exactly zero drag.
- **T0 is now a persistent field** — `World.displacement` (a `w × d` raster) is added to the procedural
  relief, so terrain deformation can be baked back and PERSIST after its voxels are freed. Adds
  `demote_column_to_field`, `column_is_bakeable` (refuses columns with voids, which a heightfield cannot
  represent), and `World::from_voxels`. Untouched worlds are byte-identical to before. Substrate only —
  no caller yet.
- **NEW material: `rubber`** (tyre tread compound) — ρ=1150, E=7 MPa, ν=0.49 (nearly incompressible, so a
  contact patch spreads rather than compresses), μ=0.9, restitution 0.5, ductility 4.5. Deliberately
  carries **no `thermal` block**: rubber does not melt, it pyrolyses, so melt point has no honest value
  and `damage.rs` returns Fractured rather than claiming melt. μ is flagged in the datum as a first-order
  stand-in — real grip is hysteretic and falls with temperature and slip speed.
- **Bodies get real ground friction (traction)** — `Engine::collide_probe_with_terrain` now resolves
  against `granular::terrain_contact_resolve`, the same non-injecting constraint the GPU debris uses,
  replacing a tangential `vel *= 0.5` velocity multiply that was blind to normal load, μ and slope. μ is
  read from the terrain material's own datum, so ice (μ=0.05) and basalt (μ=0.7) now behave differently
  under a body. New `World::surface_bilinear_grad` supplies the surface gradient (hence the normal) that
  bounded Coulomb friction requires; `surface_height_bilinear` delegates to it, so one implementation.
  Also removes the `DEAD = 0.15` dead-zone hack, and derives the probe's bond damping from iron's own
  restitution (`granular::zeta_for_restitution`, factored out of `damping_for_restitution`) instead of a
  hardcoded ζ=0.4 that implied e≈0.254. **Behaviour change:** the probe now takes ~35 s to settle after a
  drop instead of ~6.5 s. The old figure was not a physical one — the removed `vel *= 0.5` was a
  ~50%-per-substep damper doing nearly all the settling work, so the lattice's real elastic ringing was
  suppressed rather than dissipated. Bonds stay intact
  (integrity 100%). Anything assuming a fast settle needs to cope with the longer transient.
- **VERIFIED ON METAL — iPad Pro (M4) and iPhone 15 Pro Max (A17 Pro)** — the granular GPU step
  produces the same physics on Metal as on Vulkan across all three devices (`tot = 1.585e+7`,
  `vmax = 30.945` at N=60,000; `4.179e-8` at N=1; no energy injection at any N), confirming the
  four-separate-passes mitigation against a cross-backend race.
- **Device-tier guidance: the practical particle budget depends on hardware tier, and rankings REVERSE
  with N.** Apple hardware is latency-strong and wins below the knee — the iPhone beats a desktop
  RTX 2070 by 2.0× at N=1 and 1.6× at N=1,000 — then loses above it (0.8× at N≥10,000). At
  `MAX_PARTICLES` = 60,000: M4 10.3 ms/frame (~97 fps physics ceiling), A17 Pro 16.0 ms (~62 fps, with
  nothing left for rendering). Budget roughly **30,000 grains on an A17-class phone** vs 60,000 on an
  M4. Quote a device tier AND an N with any performance claim; a single benchmark point ranks these
  devices wrong in one direction or the other.
- **NEW `GpuProbe` (wasm) + `/gpu-probe.html` — cross-device GPU verification** — a compute-only probe
  that runs the real `particle_step.wgsl` through the real `GpuParticles` on whatever device opens the
  page (iPad / phone / desktop), reporting which adapter ran, per-frame cost across N = 1…60,000, and
  whether total energy stays bounded. **Adds a read-only wasm-bindgen surface**
  (`GpuProbe::create` / `gpu_adapter_json` / `start_run` / `poll` / `result_json`); no existing engine
  behaviour or API changes. Note for anyone reading GPU results in a browser: wgpu's `AdapterInfo` is
  empty under `BROWSER_WEBGPU`, so adapter identity must come from `navigator.gpu`'s `GPUAdapterInfo`
  — and WebGPU offers no adapter enumeration, so the GPU cannot be chosen there, only recorded.
- **FIX: `scripts/dev-lan.sh`** — the readiness probe grepped for a string absent from `web/`, so the
  script always failed after a healthy start and never reused a running server. Its rebuild check also
  ignored `shaders/**.wgsl`, so editing a shader served a **stale** wasm while reporting it up to date.
- **`tools/gpu-verify` selects its GPU explicitly** — on a host with more than one discrete GPU the old
  `PowerPreference::HighPerformance` request silently picked whichever enumerated first, so runs could
  verify against an unintended card. Set `GPU_VERIFY_ADAPTER` (substring of the adapter name) to choose;
  with several GPUs and no value set the harness now refuses to run rather than guess. The selected
  adapter and driver version are printed on every run.
- **Worlds-as-data #2 — Space + Two Moons are now DATA scenes (docs/43)** — the world schema gained a
  `type:"system"` variant with a `bodies[]` array (orbital initial conditions: mass/radius/pos/vel/spin/profile)
  and an orbit camera (`yaw/pitch/zoom/focus`). New `OrbitDemo::load_world(json)` seeds the N-body scene from the
  file instead of hardcoded constants. The Space (one-moon) and Two Moons deorbit scenes now load
  `web/public/worlds/{one-moon,two-moons}/world.json`; the deorbit stays a user control (brake/drop), the crash
  emerges from physics. `World.planet` is now optional (a system world has no single planet). Birth of the Moon
  is unchanged for now.
- **FIX: Terra "growing black void" on descent** — the globe was back-face culled, so the fly camera looking down
  from just above the surface culled the near (front-facing) triangles → a black void at nadir that grew on
  descent (~250 km). The globe/cap now draw without culling (convex → depth occludes correctly), and the camera's
  near/far were tightened so the far hemisphere stays cleanly depth-occluded.
- **Terra data-driven controls + HUD (docs/43 Phase 6)** — key bindings now come from the world file
  (`controls.keys`: code → action), not code; `web/terra.ts` builds the input handler from it (WASD move + R/F
  climb/descend for Earth), and the HUD shows `world · altitude · lat/lon · biome · fps` with a controls hint
  derived from the bindings. New `Terra::ground_biome()` readback. Completes the docs/43 terrain rework
  (Phases 1–6): a navigable, data-defined Earth flown from orbit to the ground.
- **Terra ground LOD — the fine ground cap (docs/43 Phase 5)** — new `terra/ground_cap.rs`: a high-res patch
  rebuilt under the camera each frame (camera-relative f64→f32 for ground-scale precision), sampling real
  elevation + biome and curving to a true horizon, alpha cross-faded over the coarse globe as you descend (fully
  in below 15 km). Relief exaggeration is now one **declared dial** (`surface.relief_exaggeration`, default 1.0 =
  true scale) shared by the globe, cap, and camera floor — Earth set to real-ratio, retiring the ×30 hack so you
  can fly to a real ground-level horizon (no more burying). Orbital Earth is now photorealistically smooth.
- **Terra fly camera — continuous orbit ⇄ ground (docs/43 Phase 4)** — new `terra/fly_camera.rs`: one
  altitude-blended camera (drag orbits high up, free-looks near the ground; smoothstep transition) with a new
  `Terra` API (`set_fly` · `move_tangent` WASD · `zoom_alt` wheel · `drag_look` · `altitude_m/latitude/longitude`
  readbacks), seeded from the world file's `camera{}`. The view·projection is built in f64 for ground-scale
  precision. The camera is **physics-floored on the terrain** (height above the local terrain envelope, forced
  upward as terrain rises) so it never passes through solid ground. `web/terra.ts` drives it with a lat/lon/alt
  HUD. (Fine ground-level detail is Phase 5.)
- **Terra scene = a data-defined Earth globe (worlds-as-data, docs/43)** — a new `Terra` wasm scene renders Earth
  from a `world.json` + baked rasters (Natural Earth land mask · ETOPO elevation+bathymetry · derived land-cover
  biomes). Phase 3 adds `terra/globe_mesh.rs` (`build_globe`) + `shaders/globe.wgsl` + `Terra::build_surface_mesh`:
  a smooth **displaced cube-sphere globe** (land lifted by real elevation and biome-coloured; ocean flat at sea
  level with the water material) with relief-shaded normals and a blue atmospheric limb — the grain shell becomes
  the fallback. New host `web/terra.ts` / `web/terra.html`; nav label "Earth". Fly camera + ground LOD next.
- **Birth-of-the-Moon scene = the GPU impact + a "pretty render" layer, DEPLOYED** (`gpu_sph.rs`, `lib.rs`,
  `sph_render.wgsl`, `docs/42`) — the browser birth scene now runs the GPU SPH deformable-Earth impact by default
  (the old CPU-Aggregate impact retired) with a **Pretty ⇄ Physics slider** cross-fading a faithful render (textured
  Earth sphere · magma impact crater · ejecta plume · shocked-vapor atmosphere · accreting moonlet spheres) against
  the raw particle field. Browser physics brought to parity — **LOD seeding** (`HydroBody::new_lod`) + a **scheduled
  shock-dt** take the impact from a 0%-Earth hit-and-run to a ~27%-Earth disk with an accreting moonlet. Earth/Luna
  frame buttons use 👁 (eyes). The per-frame GPU load is now **adaptive** (frame-budget-controlled substeps) so
  the sim can't freeze the tab/OS, and a **zoom slider** gives reliable zoom when wheel events drop under load.
  Live at integrity.bothead.net.
- **Giant-impact disk Earth-fraction converged by ensemble** (`tools/impact-run`, `docs/40`→`docs/41` #3) — the
  offline GPU impact tool gained variable-resolution ("LOD") seeding, an order-independent disk measurement
  (sort+Kahan, bit-reproducible), a K-run perturbed-IC ensemble (mean±stdev), and a physical-time epoch stop.
  Result: the disk Earth-fraction is a **minority ~32%±3% (N≥2400, ~8 h epoch), not 58%**, and the disk
  **re-accretes** (fraction is epoch-dependent); a bound Moon-mass clump accretes in 8/8 runs. Enabling fix:
  **AV-free relaxation** (the docs/35 setting the standalone tool lacked). **Spin IOU closed:** a pre-impact
  proto-Earth spin (`impact-run spin`/`spineq`) makes the disk **rotationally sustained** and recovers **~58%
  Earth** — the canonical value the non-spinning impact never reached; verified not a startup artifact against a
  rotating-frame oblate equilibrium (`cs_relax` gained a relax-only `omega` centrifugal term, 0 for existing
  callers). Plus a browser shock-dt fix (the fixed-dt path under-resolved the shock → Theia hit-and-run).
  Nothing deployed.
- **GPU impact read-back + live disk stats** (`gpu_sph.rs`, `docs/35` — the GPU-path migration) — `GpuSph`
  gained two-phase async GPU→CPU read-back, and the browser birth scene now shows the live orbiting-disk
  provenance (mass, Earth %, remnant radius, largest self-bound clump) from the read-back particle field. The
  first increment of unifying the scenes onto the one GPU SPH path (retiring the CPU `Aggregate`).
- **EOS abstraction — one pressure law across air and rock** (`eos.rs`, `docs/33` stage 5) — a new `Eos` enum
  (`Tillotson` | `IdealGas`) with `pressure`/`sound_speed_sq`, so the shared SPH machinery is parameterized by
  the equation of state instead of hardcoding it. `hydrostatic::HydroBody` now carries `Vec<Eos>` (was
  `Vec<Tillotson>`) — EOS-agnostic, the seam to fold the duplicated `AirField`/vapor SPH loops onto one code
  path. Byte-identical to the old Tillotson path (verified: differentiated planet settles to the same central
  pressure; new ideal-gas dispatch test).
- **GPU SPH-EOS-gravity kernel, verified** (`shaders/sph_step.wgsl` + `tools/sph-verify`, `docs/33` stage 4a)
  — the space-band self-gravitating condensed-matter force step (SPH density + Tillotson pressure + Monaghan
  artificial viscosity + direct self-gravity + du/dt) ported to WGSL compute, for the giant impact at N~10⁵.
  Verified headless on the RTX 2070 (native Vulkan wgpu) against an independent f64 CPU computation of the
  same equations to f32 precision (RMS rel error 1.9e-6). Stage 4b adds a **spatial-hash neighbour grid** for
  the short-range SPH (O(N) not O(N²)), also verified exact — with a cell-membership guard that defeats the
  hash-collision double-counting. Stage 4c.1 adds the **KDK leapfrog integration loop** (`cs_kick_drift` +
  `cs_kick`, energy-conserving, matching the CPU `HydroBody::step`), verified over 50 fixed-dt steps against
  an f64 CPU reference (final-state RMS pos 3.1e-4 / vel 5.7e-4 / u 5.1e-4 — tracking, not diverging). Stage
  4c.2 adds `tools/impact-run` (GPU relaxation `cs_relax` + adaptive-dt KDK impact + provenance) and runs the
  deformable-Earth giant impact at N up to 35 000 on the RTX 2070 (minutes, vs the CPU's ~2100-particle cap):
  energy conserved to 0.3–0.5 % over ~10 h of aftermath, disk mass (~0.13–0.19 M☾), remnant radius, and
  escape speed robust across runs. The disk's Earth-derived *fraction* (28–50 % in samples, vs the CPU's
  58 %) has large run-to-run scatter — two identical N=35000 runs gave 50 % and 29 % (GPU-non-determinism ×
  chaotic amplification) — so it reproduces the deformable-Earth mechanism (Earth material orbits, docs/31)
  but the precise fraction remains an IOU pending an ensemble average + deterministic reduction + higher N.
  Stage 4c.3 adds the
  **accretion / growth operator** (`accretion.rs`): friends-of-friends bound-clump detection gated on genuine
  self-boundedness AND the remnant's Roche limit, promoting each qualifying clump to one body at its COM —
  conserving mass, momentum, and centre of mass exactly (TDD-verified to <1e-12), the growth law a round Moon
  needs. Stage 4c.4 completes stage 4c: the deformable-Earth giant impact now **runs live in the browser**
  (`gpu_sph.rs` hosts `sph_step.wgsl` on the space-band WebGPU device; `sph_render.wgsl` draws the particle
  field instanced; `OrbitDemo::start_gpu_impact()` / a "GPU Impact" button triggers it) — rig-watch verified
  on the RTX 2070: two differentiated bodies collide into a remnant + a two-provenance debris disk, stable at
  interactive frame rates.
- **Deformable-Earth giant impact — the isotopic crisis, re-measured** (`hydrostatic.rs`, `docs/33` stage
  3) — a full thermodynamic SPH giant impact between two real EOS particle bodies: the SPH internal-energy
  equation + Monaghan artificial viscosity (shock capture) + an energy-conserving KDK leapfrog with an
  adaptive Courant timestep (verified: a relaxed head-on collision conserves total energy to ~3% and
  shock-heats, IE up 4.9×). Then the payoff: a differentiated Theia into a **deformable differentiated
  proto-Earth** yields an orbiting disk that is **58% EARTH-derived** — versus the rigid-boundary ceiling of
  7–12% (docs/31). With Earth as real matter that sheds its own mantle, Earth material dominates the disk —
  the direction the isotopic crisis demands (docs/28 root-cause #1 dissolved). Sub-Earth scale + coarse N:
  the direction, not a converged number (the value awaits the GPU N, stage 4).
- **Self-gravitating EOS body — a particle planet in hydrostatic equilibrium** (`hydrostatic.rs`, `docs/33`
  stage 2) — composes the shared kernels (`eos::Tillotson` + the SPH kernel + `bhtree` self-gravity) into a
  cloud of particles that holds itself up under its own gravity via EOS pressure, instead of the rigid
  analytic boundary the impact scene uses (docs/28 #1). **Single-material (2a):** a 1500 km basalt body
  settles with pointwise hydrostatic balance dP/dr=−ρg (rel 0.00–0.01). **Differentiated (2b):** an
  Earth-mass iron-core + basalt-mantle body (equal-mass particles + adaptive smoothing length, the Genda
  2012 method) COMPRESSES (RMS 5709→3973 km, no puff-up), stays stratified (core ρ 15,591 vs mantle 5534
  kg/m³), holds balance (rel 6%), and reaches a central pressure of 572 GPa — the order of Earth's real 364
  GPa. Iron EOS uses the verified Wissing & Hobbs 2020 compressed-branch refit. The prerequisite for a
  deformable Earth; folds into `Aggregate` at unification.
- **Tillotson condensed-matter EOS** (`eos.rs`, `docs/33` stage 1) — `P(ρ, u)` across cold / shock-
  compressed / decompressed / vapor states in one closure (Tillotson 1962; Melosh 1989; Benz et al. 1989),
  with cited parameters for granite, basalt, peridotite (dunite/olivine), and iron. `pressure`,
  `sound_speed_sq`, `for_material`. The missing "matter under its own pressure" law — solids previously
  resisted compression only via a linear-elastic contact penalty and planet densities were declared
  constants. Verified: cold reference P≈0, cold compression yields the real bulk modulus A, monotonic
  stiffening to GPa scale, hot expansion → the ideal-gas limit, continuity across vaporization, km/s sound
  speed. Not yet wired into a scene (stage 2 builds the self-gravitating planet on it).
- **Architecture map, CLAUDE.md, and realignment plan** (`docs/32`, `docs/33`, `CLAUDE.md`) — a durable
  orientation for future sessions (module-by-module with `file:line` anchors; the shared-laws-vs-forked-
  solvers map; the EOS inventory confirming NO condensed-matter EOS exists) plus a staged plan to realign
  the engine to its principles: one particle/material module, one Tillotson EOS spanning solid→liquid→vapor,
  and energy-tiered calculations (T0 bulk → T3 full-EOS-shock, selected by energy density). No code change.
- **Proto-Earth spin + the isotopic crisis** (`docs/31`) — the excavated Earth cap is surface mantle that
  co-rotated before the impact, so `build_impact_debris_scaled` now takes an `earth_omega` and gives each
  target grain its co-rotating velocity `ω × (pos − centre)` before the ploughing loft (`ω = 0` is
  byte-identical to before); the scene converts `spin_l → ω = L/I` and passes it, default zero (unknown
  IC, flagged — no on-screen change). MEASURED (`a_fast_spinning_protoearth_makes_the_disk_earth_derived`):
  a fast-spinning proto-Earth (2.3 h day, Ćuk & Stewart 2012) does NOT Earth-enrich the disk — it grows the
  whole bound disk (1.40 → 2.59 M☾) but the Earth fraction falls (12 % → 7 %), because Earth is a rigid
  boundary (docs/28 #1) and only the small excavated cap can reach the disk. The honest resolution needs
  Earth-as-matter or vapor-phase mixing, not target spin. Physics deciding against the hypothesis, recorded.
- **Accelerated particle compute module** (`docs/30`) — a reusable O(N log N) substrate for ANY particle
  system (weather, clouds, fluids, not just impact), each stage proven against its exact/θ-bounded
  reference so speed never changes the answer. **Neighbour grid** (`neighbors.rs`): O(N) short-range pair
  finding, wired into the contact + SPH loops (`grid_finds_exactly_the_brute_force_pairs`,
  `contact_grid_matches_brute_force`). **Barnes–Hut self-gravity** (`bhtree.rs`): octree COM grouping at
  θ=0.5 turns O(N²) gravity into O(N log N), same softening as the direct sum
  (`barnes_hut_matches_brute_force_within_theta_bound` — RMS < 1%, θ→0 exact). **Block timesteps**
  (`aggregate.rs`): per-particle timestep criterion + hierarchical block-KDK `step_block` — the quiescent
  disk coasts while the shocked/vapor core sub-steps, with a subset-force pass
  (`accelerations_masked` + `BarnesHut::accelerations_active`) recomputing gravity only for the bodies
  kicked this sub-step, and full thermo (extracted to `apply_thermo`) run each sub-step. **5.5× faster**
  on an aftermath-shape cloud (`step_block_speedup_bench`) while reproducing the coupled impact disk
  (`birth_impact_with_step_block_reproduces_the_disk` — global 0.772 vs block 0.788 M☾). Wired into the
  space scene and running at high N (512 debris + 1024 cap, cap-mass summed from real per-grain masses).
- **Agent-watches-the-scene tooling** — `rig/birth_shot.mjs` screenshots birth.html under headless
  Chromium at timed marks so the agent can see the disk form; a "📷 Share view" button on the space band
  POSTs the live canvas to a receiver. (Public-site receiver `tools/shot-server.mjs` staged, not installed.)
- **Vapor SPH pressure field + latent-heat reservoir** (`docs/26`/`27`, `docs/28` item 5) — impact vapor
  now expands and self-cools as a real gas: cubic-spline SPH density, `P=ρ·R_s·T`, a symmetric
  momentum-conserving pressure force, and a PdV energy equation (expansion does work → the gas cools).
  Pressure reads the *thermal* temperature `T − L_v/c` so the vaporization latent heat is not
  double-counted as pressure. Replaces the vapor "overlap hack" (a docs/23 fudge). Test:
  `vapor_sph_expands_and_cools_conserving_energy` (80k → 18.5k K, energy conserved).
- **Momentum-conserving loft in the shared particle physics** (`granular::plough_loft`, `docs/28` step 3)
  — when a fast body ploughs slower target matter, the along-track momentum is shared inelastically toward
  the impactor↔cap centre-of-mass velocity (the physical maximum drag, no dial) and Σ(m·v) is exactly
  conserved. This is what makes the Moon **Earth-derived** — target material now lofts into the bound disk
  (Earth 0.083 M☾ aloft, up from a dead 0.000 at every resolution) once the cap mass is physical. One law
  for every band (space wired; terrain a flagged follow-up). Tests:
  `plough_loft_conserves_momentum_and_lofts_the_lighter_target`, and the disk provenance guardrails.
- **Materials-honest per-grain contact** (`docs/23`) — the aggregate contact law reads each grain's
  material (`Contact::mix` per pair: radius arithmetic-mean, stiffness harmonic-mean, damping/friction
  geometric-mean, cohesion min), so iron collides as iron and peridotite as peridotite instead of every
  grain being bulk basalt. Fixes the over-massed excavation cap — grain mass is now real `ρ·V` at the
  local density (`furrow_target_grains`), ≈0.31× the impactor rather than a bookkeeping 2×. Tests:
  `contact_mix_is_idempotent_and_bounded`, `mixed_material_contact_conserves_momentum`.
- **Bodies as particle aggregates** (`docs/21`) — the gravitational skeleton for making celestial
  destruction a *simulation, not a mock*. `aggregate.rs`: a body is a cloud of particles bound by
  softened N-body self-gravity; `binding_energy`, `kinetic_energy_com`, `rms_radius`, `com`. A cold
  cloud holds together (emergent cohesion/roundness) and an energy kick above its binding energy
  disrupts it (emergent shatter). Material/thermal per particle, impact coupling, and rendering staged.
  Tests: `aggregate::a_self_gravitating_cloud_holds_together`, `energy_above_binding_disrupts_it`.
- **Phase classes integrated into `matter::impact`** (`docs/20`) — each ejecta is classified via
  `damage::classify` (Fractured / Melted / Vaporized) from the thermodynamic thresholds; vaporized
  matter expands away fast (gas/plasma). Crater extent unchanged (LOD bridge intact). Test:
  `matter::a_colossal_impact_vaporizes_the_core`.
- **Moon-speed HUD readout** (km/s relative to Earth) in the space band — confirms there's no drag /
  terminal velocity in vacuum (a true Drop climbs to ~11 km/s at impact; a partial brake slows at
  apogee by Kepler's 2nd law).
- **Glowing molten ejecta + a Meteor control** (`docs/20`) — the first visual of impact damage. Impact
  ejecta carry `temp_k`; heat peaks at the contact and falls to cold at the crater rim (centre melts,
  rim is cold rubble). `emission::incandescence` maps temperature → a black-body glow (red→white) that
  the particle shader *adds*, so molten debris self-illuminates even on the dark side. Fire it with the
  `☄`/`m` **Meteor** button in the terrain slice (`Engine::meteor`). Tests:
  `emission::cold_matter_does_not_glow_and_hotter_glows_brighter_and_whiter`,
  `matter::a_big_impact_melts_the_centre_and_leaves_the_rim_cold`. (Crater extent is physical; ejecta
  temperature is a first visual model, not yet energy-conserved — the celestial→voxel fly-in stays staged.)
- **Impact thermodynamics — fracture/melt/vaporize** (`docs/20`). One data-driven response: an impact
  deposits energy density (J/m³), and `damage::classify` compares it to a material's own thresholds —
  fracture strength → melt energy `ρ(cΔT+L_f)` → vaporization energy — returning
  `Intact/Fractured/Melted/Vaporized`. Because the density falls with distance, one event yields all
  four at different radii (a scale-of-detail test too). Added optional `Material.thermal` (specific
  heat, melt/boil points, latent heats) with cited data for basalt, granite, iron, water; materials
  without it can only fracture. Test: `damage::impact_fractures_then_melts_then_vaporizes_by_energy_density`.
  Integration into the impact operator and the visual (incandescent melt, vapor plume, fly-in crater)
  are staged.
- **Two-moon stress-test scene** (`/twomoons.html`). Two moons on the same orbit, opposite sides of the
  Earth, de-orbited both at once. `OrbitDemo` generalized from one moon to N (per-moon uniforms,
  lighting, framing; Earth-vs-each-moon collision with both impact energies summed); `brake_moon` /
  `drop_moon` act on all moons; focus cycles Earth → Moon A → Moon B. Added to the scene picker; the
  moon count comes from `<body data-moons>` so both space pages share one script.
- **LOD-adaptive damage — the crater bridge** (`docs/19`). A damage event is the same event at every
  scale: the coarse **summary** (`damage::crater_volume` = `E/σ`) and the fine **voxel crater**
  (`matter::impact`) use the same `σ·V` accounting and agree — proven by
  `matter::voxel_crater_matches_the_coarse_damage_summary`. Honest regimes: strength crater, gravity
  (flagged), and **disruption** past a body's binding energy. The Moon impact (~4.5e30 J) is ~36× the
  Moon's binding energy (Moon shatters) but ~2% of Earth's (Earth survives → planet-scale crater); the
  space-band HUD now reports this. The *visual* zoom-in to materialise the crater is designed and
  staged (`docs/19`).
- **Unified deformation & damage — design + first slice** (`docs/18`). One operator for a bullet, a
  pebble in a pond, and a Moon-into-Earth impact: response governed by material data (material
  invariance) at the resolution the observer's frame can perceive (scale/frame invariance). Concrete
  steps: (1) parse material `phase` and fix the liquid fudge — water's `fracture_strength` no longer
  falls back to an unbreakable `1e12` (it was stronger than granite!); a fluid now yields at ~0. (2)
  `MatterSim::impact(site, direction, energy)` — the generalized energy-driven impact: spends the
  impact energy fracturing voxels nearest-first (σ·V each), so bigger energy → bigger crater, stronger
  material → smaller crater, a liquid splashes; a bullet and the Moon are the same call. Tests:
  `materials::a_liquid_yields_where_a_solid_resists`, `matter::impact_is_material_and_scale_invariant`.
- **Orbital-decay control + real collision** in the space band (`docs/17`). `Brake Moon ½×` halves the
  Moon's velocity relative to Earth (a single halving still misses — real orbital mechanics), `Drop
  Moon` cancels it for a radial plunge, `Reset` restores. `orbit::resolve_contact` gives the bodies
  **surface collision** (they stop when their surfaces meet instead of tunnelling through as point
  masses); `orbit::perigee` drives a live closest-approach readout that reddens before a crash. The
  impact's energy is measured and reported (`orbit::inelastic_dissipation` vs `binding_energy`): a
  dropped Moon releases ~4.5e30 J ≈ 36× the Moon's binding energy — the HUD says plainly both bodies
  would be destroyed (actual fragmentation is future, flagged not faked). Variable **time multiplier**
  now exposed in the HUD.
- **Live real-Sun lighting + selectable focus frame** in the space band (`docs/17`). The demo now
  simulates `[Sun, Earth, Moon]` with the Earth on its true heliocentric orbit; the shader lights each
  body from the Sun's *actual position* (per-body, so phases are geometric), and the Sun — far
  off-frame at this zoom — is the light source, not a drawn disk. A focus toggle (`cycle_focus`) makes
  the viewport a physical frame of reference, re-centring on Earth or the Moon.
- **Scene picker** (`web/src/scene-nav.ts`) — a small nav injected on both pages to switch between the
  terrain slice and the space band; the scene list lives in one place.

### Changed
- **Honest space-band appearance** (`docs/17`) — removed the hardcoded ocean-blue/grey body tints
  (fudge) in favour of colour derived from a **real material composition**, aggregated by the new
  `materials::aggregate_albedo` operator (Earth = ocean water + continental rock + polar ice; Moon =
  basalt). The space shader now computes **illumination × reflectance** + Reinhard tone-map, so a
  physically dark body (basalt albedo ~0.05) reads correctly bright under a bright sun, instead of
  being faked bright. Deliberately no atmospheric "blue-marble" blue (unmodelled → not faked).

### Added
- `materials::aggregate_albedo` — the scale-relative summary operator (fraction-weighted mean albedo of
  a composition); the same reduction for any object at any zoom. Tested.
- `orbit::sun_earth_moon_system_is_bound` — a real Sun (proper mass/distance) plus the Earth's
  **appropriate heliocentric velocity**, verifying the Moon stays bound to the Earth while the Earth
  orbits the Sun (3-body, energy-conserving).
- Operating principle / candidate engine name: **"Integrity"** — every rendered value traces to
  something real or is openly flagged as a placeholder (`docs/17`).

### Changed (prior)
- **Unified awake-set dynamics** (`docs/16`) — the probe and the debris are now one system: every
  not-at-rest body feels the same gravity field and resolves contacts against the world *and each
  other*. Debris↔body impulses are momentum-conserving (a thrown clod shoves the probe; the probe
  scatters debris), settling debris never deposits inside a body (piles on it, matter conserved), and
  sleep/wake is structural (a body wakes the instant its support is removed or it's touched). Fixes the
  probe appearing to "rest on nothing" and not truly reacting to debris. New native tests cover
  momentum transfer, no-deposit-inside-body, and wake-on-unsupport.

### Notes
- **Physical-honesty debt flagged:** no atmosphere is modelled, so the per-step `DRAG` in `matter.rs`
  is a numerical stabilizer, not real air drag (documented as debt in `docs/16`).
- **Compute-budget policy** (`docs/16`): favour larger/more massive objects; massive bodies are
  budget-exempt, and debris coarsening will merge into mass-carrying clumps (conserving mass on spawn
  *and* settle) rather than dropping particles — deferred to the `docs/08` clumping work.

### Added
- **Representation invariant** (`docs/15`) — written down as canonical: *a voxel is a sampling cell,
  never a unit of matter.* The cubic grid is a coordinate lattice we sample continuous fields on (like
  pixels), not an ontology of blocks; all physical state lives on matter with continuous coordinates,
  and the grid dissolves into particles the moment physics touches it. Roundness (planets, spheres) is
  emergent from isotropic gravity, exactly as in nature — so building on a cubic lattice is not a
  foundational mistake. Also captures the "feels right in VR" corollary: behaviour is a natural
  property of the world and the object (leave it unsupported, it falls), never per-object fakery.
- **Grid-isotropy regression suite** (`crates/engine/src/isotropy.rs`) enforcing that invariant:
  gravity on a symmetric ball is radial and equal-magnitude in every direction (axes + diagonals), and
  `dig` carves a true Euclidean sphere (right volume, equal reach per axis, no lateral ejection bias).
  Each guard was verified non-vacuous by confirming it goes red under a deliberately anisotropic mutant.

- **GPU Barnes–Hut solver, built + verified; measured NOT worth wiring in-browser** (`tools/gpu-bh-verify` +
  `shaders/bh_gravity.wgsl`, `docs/36`→`docs/37`) — the full LBVH self-gravity pipeline (adaptive bbox → Morton
  → interim CPU sort → Karras tree → atomic-free bottom-up COM → robust-MAC θ-traversal) as verified WGSL
  compute kernels. Correctness proven stage-by-stage against CPU references (bbox exact, Morton bit-exact, tree
  structural, COM <1e-6, θ=0.5 RMS 0.70 %, θ→0 recovers the exact direct sum). **Finding:** on the RTX 2070 GPU
  direct-sum beats Barnes–Hut until **N≈128k** (BH is 0.6–0.9× at N≤32k); asymptotics are correct (direct
  O(N²), BH O(N log N)) but the crossover sits far above the browser (N≤20k) and offline (N≈35k) regimes, so BH
  would *reduce* in-browser fps. **Decision (2026-07-18): defer (option B)** — keep direct O(N²) gravity
  everywhere; do not wire BH or build the GPU radix sort. A per-pass frame breakdown (`impact-run bench`, new)
  quantified it: on the 2070 gravity is ~35–50 % of the frame across the browser range but SPH grid+pressure is
  the co-equal half (and the grid saturates past 64k), interactive ceiling ~12–15k, all far below the 128k BH
  crossover. Hardware caveat recorded: on unified-memory parts (M4/A18/Snapdragon) a CPU-`bhtree`+GPU-SPH
  realtime hybrid needs zero new GPU code and the crossover likely drops. No engine physics changed; the
  verified BH crate is banked. Full write-up + revisit triggers + resume plan in `docs/37`.
## [0.9.0] — 2026-07-09

**Space band — you can now *watch* the Moon orbit.** The first rung of the scale-relative ladder
(`docs/13`, Step A): a spectator view of the real Earth + Moon, positioned by the validated N-body
physics from `orbit.rs` (v0.8.0). Physics runs in real SI units (f64); metres map to display units
(Earth radius → 1) only for drawing. Separate page, so the terrain slice is untouched.

### Added
- `OrbitDemo` (wasm) + `shaders/space.wgsl` — two lit spheres (ocean-blue Earth, grey Moon) with a
  directional "sun" (so you see phases), driven by `orbit::verlet_step` each frame, time-scaled so a
  full ~27.3-day orbit plays in ~20 s. HUD shows live Earth–Moon separation (hovers near 384,400 km).
- `web/orbit.html` + `web/src/orbit.ts` — camera-only host (drag orbit, pinch/wheel zoom); Vite
  multi-page build now emits both the terrain slice and the space band.
- `docs/13-scale-relative-simulation.md` — the north-star architecture (observer-relative fidelity).
- `docs/14-validation-demonstrations.md` — catalogue mapping each physics test to what it proves and
  how it becomes a visible demonstration for the full build.

### Notes
- The physics is verified natively (`orbit::moon_orbits_earth`); the *visuals* are confirmed on-device
  (headless WebGPU can't render the pipeline here). Next: Step B — refine the planet surface into the
  voxel terrain as you zoom in.

## [0.8.0] — 2026-07-09

**Orbital-mechanics validation (N-body).** The gravity law is now validated against real celestial
motion, not just voxel self-gravity.

### Added
- `orbit.rs` — N-body point-mass gravity with a symplectic **velocity-Verlet** integrator, plus
  energy/angular-momentum helpers. Native test: the **real Earth + Moon** (masses, 384,400 km,
  ~1.022 km/s) produce a **bound orbit** — the Moon completes ≥1 revolution, its distance stays
  within 15% of the real value, and energy + angular momentum are conserved to <1%. "If the Moon
  orbits the planet, the simulator is good" — it does.

### Notes
- Foundation for a future planet-scale demo. The validation itself needs **no rendering** (a pure
  native test), which sidesteps the headless-WebGPU limitation entirely.

## [0.7.2] — 2026-07-09

### Fixed
- **Probe clipped into crater walls — looked duplicated and rested at the wrong height.** The sphere
  only collided with the terrain column directly beneath it, so near a dig it embedded in the wall
  (visible through the thin smoothed surface as a "second ball"). Replaced with proper **sphere-vs-
  voxel collision**: it's pushed out of *any* solid voxel it overlaps (floor, walls, corners), with
  restitution + friction. Solid objects act solid now. Native tests: rests on a voxel floor without
  penetrating; doesn't clip into a wall.

## [0.7.1] — 2026-07-08

**Phase 6 fixes** (from an iPad play-test).

### Fixed
- **Terrain was hollow / open on some sides.** Surface Nets had only one cell of boundary padding, so
  the outer walls sat at the grid edge where closing quads can't form → holes. Padded by two cells;
  new `surface_nets_mesh_is_closed` test verifies the mesh is **watertight** (0 boundary edges).
- **"Eroded cubes" / poor shading.** Feed Surface Nets a **smoothed** (box-blurred) occupancy field so
  the iso-surface rounds properly, and use its own **consistently-outward** normals (a binary field's
  gradient is blocky and my geometry-normal recompute could invert walls).
- **Long-press blast "grew" mounds.** Debris used a center-of-mass gravity approximation that pulls
  off-center matter inward, so it drifted to the middle and piled up. Debris now uses the **full**
  aggregated field (near-straight-down on the slab); the field is coarsened (block 8) to keep the
  per-particle queries cheap.

### Added
- `web/screenshot.mjs` — a headless-Chromium (Playwright) visual-check harness for verifying the
  WebGPU render. Needs GPU render-node access; without it, Chromium falls back to software (SwiftShader),
  which can't run the texture-array pipeline.

## [0.7.0] — 2026-07-08

**Phase 6 — smooth surface meshing.** Terrain and craters render as smooth surfaces instead of
Minecraft-style cubes. The voxel grid stays the physics substrate; only the *visual* changes.

### Added
- `mesher::build_surface_nets` — Surface Nets (via the `fast-surface-nets` crate) over the voxel
  occupancy field, with **smooth normals recomputed from the geometry** (the binary field's own
  gradient is blocky) and oriented outward. Each vertex is tagged with the nearest solid voxel's
  material, so triplanar texturing (Phase 4) and specular shine still apply. Native-tested (valid,
  finite, and genuinely smooth — non-axis-aligned normals).
- The renderer uses it for the initial terrain and every dig re-mesh. The blocky `build` mesher is
  kept as a reference/fallback.

### Notes
- Sim/visual decoupling: physics (mass, gravity, fracture, collapse) is unchanged — the world is
  still "voxels all the way down"; the renderer just presents it smoothly.
- Binary field ⇒ mildly-rounded geometry + smooth shading. Further realism (a smoothed/SDF field for
  rounder geometry, normal maps, finer debris) is future work.

## [0.6.0] — 2026-07-08

**Phase 5 — structural collapse.** Matter that a dig undercuts or isolates no longer floats: anything
not connected to the ground falls. Removes the Phase-3 "floating voxels" limitation.

### Added
- `world.find_unsupported()` — flood-fill from the anchored base (`y = 0`); returns every solid voxel
  not connected to it (6-connectivity). Handles overhangs, undercuts, and blasted-off chunks uniformly.
- `MatterSim::collapse()` — detaches unsupported voxels into falling particles (from rest); one pass
  suffices (the remainder is fully supported). Triggered after every dig.
- Native tests: intact terrain has zero unsupported voxels; an isolated voxel collapses, conserves
  matter, and re-settles into the grid.

### Notes
- Collapse is O(voxels) per edit (a user action, not per-frame). If a collapse would exceed the
  particle budget it caps (a few voxels may remain floating) — noted as a bound, not a silent drop.

## [0.5.0] — 2026-07-08

**Phase 4 — emergent textures.** Completes the vertical-slice roadmap. Materials get a distinct look
generated *from their own physical properties* — no bundled image files, zero licensing exposure.

### Added
- `texture.rs` — procedural texture generator: high-res (512²) RGBA with a full mip chain, synthesized
  from `albedo` + `color_variance` + `metallic` (grain/mottle from tileable multi-octave noise,
  mineral flecks, metal sparkle specks). Seamless (wrapping lattice). Native tests: size + mip chain,
  mean color tracks albedo, materials differ, non-flat variation.
- World shader: **triplanar** sampling of a per-material procedural texture array (no UVs), plus a
  **specular highlight (shine)** driven by per-material `roughness`/`metallic` (metals get a tighter,
  tinted highlight). Material id per vertex; the probe renders as textured iron.
- `materials.rs` loads `roughness`/`metallic`/`color_variance`. HUD adds an **FPS** counter.
- `docs/12` — texture approach + verified CC0 sources (ambientCG/Poly Haven) for optional
  user-supplied real textures via the module system.

### Notes
- Mipmapping is the "client can scale it down" mechanism; `TEX_SIZE` is one constant to raise for
  more detail. The engine bundles **no images** — a material *module* may later drop in a CC0 photo.
- This closes the initial Phase 0–4 vertical slice: layered voxel matter · self-gravity · dig &
  fracture · emergent texture — all from the cited material database.

## [0.4.0] — 2026-07-08

**Phase 3 — dig & material-driven fracture.** Click to dig; matter breaks apart according to each
material's own strength, falls under gravity, and settles back into the world.

### Added
- `matter.rs` — CPU matter solver: spherical dig via voxel raycast; a voxel detaches into a particle
  only if the tool's stress exceeds its material's `fracture_strength` (granite resists a tool that
  shreds soil/grass — no per-material special-casing, just the numbers). Debris falls under the
  Phase-2 field and, on rest, deposits back into the voxel grid (piling; matter-conserving). Native
  tests: soft-vs-hard selectivity, and matter conservation through dig + settle.
- `world.rs` — voxel raycast (Amanatides–Woo DDA) for picking, `set_voxel`, `solid_count`.
- `materials.rs` — loads `fracture_strength` (tensile strength, falling back to cohesion).
- Renderer — instanced debris cubes (`particles.wgsl`), terrain re-mesh on edit; HUD shows debris
  count. Controls: **click** to dig soil/grass, **shift-click** to blast rock.

### Notes
- This is the CPU-tested **foundation** for full continuum MLS-MPM, not the full method yet — it
  delivers dig/fracture/granular behavior emergent from material data. MLS-MPM (deformation gradient +
  constitutive stress, then a WGSL port) is the planned evolution (`docs/06`/`08`).
- Micro-gravity again: ejection is capped below the world's ~7 cm/s escape velocity so debris stays
  bound and re-settles (correct physics, viewed via the time-scale).
- Digging a mid-column hole can leave voxels above "floating" — structural collapse is future work.

## [0.3.0] — 2026-07-08

**Phase 2 — self-gravity & the falling probe.** Density stops being decorative and starts doing
physics: the world's summed voxel mass produces a real Newtonian gravitational field, and a sphere
falls under it (`F = ma`) and rests on the surface.

### Added
- `gravity.rs` — aggregate voxel-mass gravity field (voxels lumped into blocks; direct-sum
  `g(p) = ΣG·mᵢ·(cᵢ−p)/|cᵢ−p|³`, f64 accumulation). Native tests: point-mass `G·M/r²`, far-field,
  mass conservation.
- `body.rs` — rigid sphere integrated with semi-implicit Euler under the field, with ground contact,
  restitution/friction, and a scale-relative rest threshold (works from Earth-g to micro-g). Native
  tests: free-fall kinematics, fall-and-rest.
- Renderer draws the probe (a second mesh with a per-object model matrix); live HUD shows world mass,
  local gravity, probe altitude/speed, rest state, and time-scale. Controls: `Space`/`R` re-drop,
  `[`/`]` time-scale.
- End-to-end native test: the probe falls toward the generated world and rests on it.

### Notes
- Real `G` is used, so the ~96 m test world has asteroid-scale micro-g (~1e-5 m/s²) — correct
  physics. A **time-scale** (default 250×) fast-forwards the sim for viewing; it is time-lapse, not
  amplified gravity.
- The probe is hand-integrated (one body); Rapier is deferred until many bodies / arbitrary contacts
  justify it. The rendered sphere is enlarged for visibility (free-fall is size/mass-independent).

## [0.2.0] — 2026-07-08

**Phase 1 — layered voxel world.** The cited material data becomes a rendered, orbitable world.

### Added
- `data/materials.json` — 19 cited materials (density, moduli, strengths, hardness, albedo, …) as
  the physical single source of truth (`docs/04`).
- Engine sim modules (natively unit-tested): `materials` (loads the database), `world` (chunked
  voxel store + layered rock/dirt/grass generator with a value-noise heightfield, using real
  densities), `mesher` (face-culling mesh, per-material albedo colors).
- Real 3D renderer: depth buffer, perspective orbit camera, directional + hemispheric lighting;
  `Engine.set_orbit(yaw, pitch, zoom)`. Host adds drag-to-orbit / scroll-to-zoom.
- `cargo test` suite (material load, layer ordering, mesh validity) — TDD is canonical; wgpu/wasm
  code is gated to the wasm target so the sim logic tests natively.
- Design docs `05`–`10`: Postgres→JSON data pipeline, material modules, taxonomy/finishes/object
  composition, adaptive clumping/LOD, agentic authoring + interaction, and robustness principles.
- CI: fmt + clippy + native tests + wasm build on every push.

### Notes
- Face-culling (blocky) mesher for now; smooth surface-nets meshing is a planned upgrade.
- Density is stored per material but not yet physically active — it drives self-gravity in Phase 2.

## [0.1.0] — 2026-07-08

First milestone: **Phase 0 — scaffold & first pixel.** The full Rust → WASM → `wgpu` → canvas
pipeline is live, driven by a thin Vite/TypeScript host.

### Added
- Cargo workspace with the `engine` crate (`cdylib` + `rlib`) compiled to WASM via `wasm-pack`.
- `Engine` WASM API: `Engine.create(canvas)`, `render()`, `resize(w, h)` — a `wgpu` WebGPU
  device that clears the canvas with a pulsing color each frame.
- Vite + TypeScript host (`web/`) that loads the WASM, sizes the canvas, and pumps
  `requestAnimationFrame`, with a graceful "WebGPU unavailable" message.
- Project meta: MIT license, `README`, `CONTRIBUTING`, `JOURNAL`, this changelog, and two
  research reports under `docs/` surveying prior art and reusable OSS building blocks.

### Notes
- Pinned to `wgpu` 24.0.5. WebGPU-only backend to keep the WASM small.
- **Public API is unstable** while we're pre-1.0 (see versioning policy).

[Unreleased]: https://example.invalid/compare/v0.7.1...HEAD
[0.7.1]: https://example.invalid/releases/tag/v0.7.1
[0.7.0]: https://example.invalid/releases/tag/v0.7.0
[0.6.0]: https://example.invalid/releases/tag/v0.6.0
[0.5.0]: https://example.invalid/releases/tag/v0.5.0
[0.4.0]: https://example.invalid/releases/tag/v0.4.0
[0.3.0]: https://example.invalid/releases/tag/v0.3.0
[0.2.0]: https://example.invalid/releases/tag/v0.2.0
[0.1.0]: https://example.invalid/releases/tag/v0.1.0
