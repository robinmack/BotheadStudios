# docs/73 — The renderer, redesigned around the footprint (discussion draft)

**Status: DRAFT for discussion with Robin, 2026-10-24. Nothing in it is built except what docs/46 row 90
names.** Spec revisions are discussed before work starts; this document is that discussion, written
down so the next session inherits it instead of re-deriving it. It builds on docs/68 (the renderer owns
light), docs/63 (the appearance integral and its convergence rule), docs/44/49 (resolution by necessity,
the camera-granularity law) and docs/46 rows 35, 88, 90 and 91. Where it restates one of them it says so.

## 0. Robin's words, which are the spec

> *"The entire system is expected to change scale not in abrupt tiers, but in response to nearness and
> ability to render and perceive detail. If you take a series of screenshots from 100 km and continue to
> take them as you approach and compare that with actual footage of weather balloon descents … you'll see
> what I'm complaining about."*

> *"This is the early stages of rendering, and a good opportunity to redesign the rendering portion
> (assuming it's still logically separate from the physics engine)."*

> *"At this height, I imagine the trees/other flora could be rendered as a change to the texture and we
> can create more of them to represent a forest, not just a strangely circular patch of fudge.
> Everything must change based on POV of camera in the renderer, all fed from model/assembly
> properties."*

Three rules fall out of the last sentence, and they are the whole design:

1. **The model answers what is there.** The land-cover mixture, the plant assemblies and their
   properties (crown, height, leaf area, albedo in season), the cover fraction, the season, the damage
   record. It never answers how to draw it.
2. **The renderer decides representation per pixel footprint**, from the camera's point of view and
   nothing else: how much ground one pixel sees, and whether a plant in it spans many pixels, a few, or
   less than one.
3. **Every representation integrates to the one below it.** A canopy texture's mean over a footprint
   equals what the resolved trees return over the same footprint (docs/63's rule, docs/68 §6). If flying
   lower changes the colour of a forest, one of the two is lying.

## 1. The measured state, 2026-10-24 (docs/46 rows 90 and 91)

`native_render_tests::a_descent_is_photographed_and_the_plants_are_measured`, 54.34 N 158.23 E (IGBP
class 7, open shrubland: foliage 0.25, sand 0.40, dirt 0.35), straight down, 1024×768, each rung the
frame with the plants drawn against the identical frame without:

| altitude | plants | farthest | px per plant | pixels changed | disc edge |
|---|---|---|---|---|---|
| 100 km, 50 km | 0 | — | — | 0 | — |
| 20 km | 1,169 | 623 m | 0.37 | 430 | hard |
| 7 km | 1,169 | 623 m | 3.1 | 3,610 | hard |
| 2 km | 1,169 | 623 m | 37 | 43,243 | hard |
| 500 m … 20 m | 1,169 | 623 m | 116–178 | 135k–208k | frame inside the disc |
| 5 m | 1,169 | 623 m | 0 | 0 | no tree in frame |

Three separate things were in her picture:

- **The circle of dots** is the instance budget. `build_flora` resolves the 1,200 nearest plants of the
  tallest kind the renderer thinks worth resolving (an oak out to 25.6 km here), and for one kind the
  budget *is* the radius: `sqrt(budget / (π · density))` = 623 m at cover 0.25. The disc is the same
  623 m at every altitude from 20 km to 20 m, its edge is hard (the changed share is ~22% inside and
  zero in the first band outside), and nothing is drawn past it. Each dot is a sphere, because the oak
  assembly's crown is one. This is row 88 seen from above.
- **The pink** was the ground shader, not the plants (row 90, fixed in this PR): each vertex carried
  its footprint's colour as a ratio against its own dominant material, and the fragment multiplied it
  by the texture of the triangle's flat material. One footprint, two bases.
- **The fan and the wedges** are the appearance integral evaluated per *segment vertex*: a polar mesh
  of 96 rings × 192 spokes centred under the eye, cells kilometres long at altitude, colour
  interpolated along spokes and rings — and the whole pattern moves with the camera, because the mesh
  does. docs/47 names a change of representation that moves the world as the fudge seam. The integral
  is right; the footprint it is evaluated over is the wrong one.

Rule 2 is violated in both open cases the same way: the representation is decided by something other
than the pixel — by a count (the budget) or by a mesh cell (the vertex).

## 2. The design: appearance is a per-pixel-footprint integral, the mesh carries shape

### 2a. The ground

The appearance integral (`terra::appearance`, docs/63) already computes the right thing — mean albedo
and the slope variance about the mesh's own normal, over a footprint, refinement-invariant by the law of
total variance. Today its footprint is the mesh cell and its result is a vertex attribute. Under this
design its result is a **pyramid** the renderer samples at the footprint each pixel actually sees:

- each level of the pyramid is the integral over footprints of that size — mean albedo (in season),
  slope variance, and the canopy term of §2b — built from the land-cover mixture and the streamed data,
  so a level is not a filtered picture of the level below but the same integral asked over a larger
  footprint (which, by docs/63, must give the same answer; that is the test);
- the renderer picks the level from the pixel's own footprint on the ground (the derivative the GPU
  already supplies, i.e. the same quantity `Fidelity` derives from the viewport), so a frame from 7 km
  and a frame from 70 m sample different levels of one pyramid, and nothing changes in tiers;
- below the finest level the per-material grain texture takes over exactly as it does today, now as a
  unit-mean detail factor (row 90);
- the segment mesh carries position, normal and the measured relief only. Its topology stops deciding
  the colour of anything, so the fan cannot exist, and moving the camera moves the parallax and nothing
  else. (Built, 2026-11-02: the normal too is the pyramid's wherever the pyramid's texel is finer
  than the mesh's cell — the variance is about the pyramid's mean, so the mean is what shades — and
  "the parallax and nothing else" holds up to the mesh's own band limit in SHAPE, which still moves a
  ground point sideways along an oblique ray when the mesh re-centres; see §5 step 2.)
- the surface it carries is the model's one rule (docs/46 row 93, `Terra::surface_here`): the measured
  ground, unclamped, and the water resting on it at its level wherever the ground is below that level.
  The renderer may choose how water looks — a flat opaque plane today, depth and transparency later —
  and never where it is.

### 2b. The plants, as a change to the texture — and then as instances in the same places

Row 35 says a canopy is darker than its leaves because it is an arrangement, and docs/68 §6 says a
forest from above is a texture with holes where the cover says there is no crown. Robin's sentence says
the same: *"rendered as a change to the texture … create more of them to represent a forest."*

The term that enters the pyramid for a footprint is the appearance of the plants standing in it, which
the model already describes: which assemblies grow in this class, at what cover, with what crown,
height, leaf area and seasonal albedo. **Within a footprint the arrangement is the same deterministic
lattice `flora::scatter` already uses** (`cell_unit`: a plant's cell, jitter, size and yaw are facts
about the ground, docs/46 row 47). So the texture's crowns and clearings are generated from the lattice
the instances come from. That is what makes the hand-over continuous rather than a patch: when the
renderer decides a plant is worth instancing, the instance replaces the texture's crown *in the same
place, the same size, the same colour*, and the texture keeps drawing every plant the budget did not
reach. The forest is everywhere the cover says it is; what changes with altitude is only how many of
its trees are geometry.

The three rungs, from row 88, unchanged:

1. a plant spanning many pixels is its assembly mesh;
2. a plant spanning a few pixels is the same assembly at fewer vertices — a renderer approximation of
   HOW that is legitimate under docs/68 only because the difference is sub-pixel by construction;
3. a plant spanning less than a pixel is a share of its footprint's texture — the canopy term.

The count of drawn things is bounded by the screen, never by plants: the renderer instances what the
pixels can resolve, in order of angular size, up to the platform's budget, and the texture carries the
rest. The budget stops being a radius.

#### 2b as built (docs/46 row 118, 2026-12-25)

Decided by the Claude on Robin's Mac under her delegation; what follows is what the code does.

**Each plant once.** A plant of height `h` at slant distance `d` subtends `h/d`. It is an instance
while that is about a pixel or more, and it hands over to the ground across one octave of that angle
by one weight, `plant_weight` in `globe.wgsl`. The instance is drawn by the weight; the ground under
it gives up the same plant's share by the same weight. There is no blend band and no disc: the set's
edge is an angle, and the budget (the frame bound less the device's measured bare frame, over its
measured cost a plant) is spent on the largest angles first.

**The rest, lit like its crowns.** Beyond the hand-over a plant is its share of the stand's mean
(`terra::canopy`). The mean is counted once a season from the kind's own lattice and mesh on a patch
of 12 by 12 lattice cells: for each line of sight (7 angles from straight down, 7 bearings from the
Sun's) and each cover fraction (0, a quarter, a half, three quarters, 1), which way the surface the
eye sees faces, and how much of the ground the stand hides. When the Sun moves the bins are relit on
the CPU; the device reads the table per pixel. One counted patch differs from another by 2.36 %
(`patch_to_patch`, derived from the count), which is what the gates are held to.

**The bound where a share is read (2026-12-28, decided by the Claude on Robin's Mac).** What reaches
the picture from the table's hiding is the share of a pixel given to plant or to ground, and an error
of x points in what is hidden moves that mix by x points whatever the value is. So wherever a SHARE of
the ground is read, the bound is `patch_to_patch` of the ground, 2.36 points, where 2.36 % of the value
would be smaller than that; a quantity that is not a share (light, colour) keeps the bound relative to
its value. A share is never more than one, so for a share this is 2.36 points everywhere. The table's
earlier gates on hiding (between its lines, at any line, at a thin cover) are held to 2.36 % OF THE
VALUE, which is stricter than this rule at every value under one (ten times at a tenth hidden); they
are left as they are and none would have been looser. The eye-height axis is held to this rule: held
relative to the value, the criterion took every point any grid offered near the ground, where what a
stand hides goes to nothing.

**The ground between the plants** is what the cover's classes hold there that is no kind's foliage,
by each class's share of such ground (`cover_bare`), never a subtraction from the texel's mean.

**On a slope.** The Sun's light on what stands on a slope, as an instance or as the mean, is its
light on level ground times one factor: the stand's counted response at the Sun height the slope
sees, over its response at the height level ground sees (`canopy::BEAM_HEIGHTS`, 13 heights;
`slope_beam`). Both read the same slope from the pyramid, so they agree on a slope by construction,
and the far field's plant share takes the same factor on level ground's light. The sky's light is
not changed by it.

What that factor leaves out, plainly:

- **Plants stand vertical whatever the slope.** "The Sun height the slope sees" treats a stand on a
  slope as the level stand tilted with its ground. A real stand on a slope is vertical plants on a
  tilted floor; the two differ, more as the slope steepens.
- **One plant's shadow on its neighbour is not counted**, across a slope or on the level. The count's
  direct light is by normals only.
- **The Sun is a point.** No direct light reaches a plant where the Sun's centre is below the level
  horizon (the body hides it). The ground's own light fades to nothing there; a stand's does not,
  because a plant's side faces a level Sun, so the stand's light ends in a line. Mutual shadow at a
  low Sun is what would end it gradually.

**A plant on the device** is a foot position, a size, a turn and a kind: 24 bytes (it was a 64-byte
matrix), and the vertex stage builds the frame from the foot's own up. A set is written to the device
a slice a frame into a buffer nothing draws from and swapped in when whole, as a window is made
ready; the set drawn meanwhile stays the answer. Ground that lands while a set is being built is
under the plants after exactly one more build.

Open, each recorded in row 118: the far field's colour for a stand whose season is not the eye's; the
look counted on the coarsest rung's mesh; the per-band clamp on the sky's light; the count's assumed
lattice-bearing isotropy and mirror symmetry; the looks swapping at a season's turn; no plants told to
the ground until the first count; the placed-mesh reference without slope light; set membership by
level-ground slant; the light's own bound in the level gate; shrub classes drawn as the broadleaf
kind; the set remade while tiles land at 13 km.


#### 2b since (docs/46 row 118, 2026-12-26 and 27)

**Levels of a plant by its parts.** A plant whose narrowest part is under a pixel is drawn as fewer,
broader blades (one for 4, one for 16) and then as one solid lit as the stand is counted
(`flora::level_for`); the change-over is by each plant's own draw across an octave. Open: near
straight above, the broader blades hide up to 20 % less ground than the plant's own (row 118).

**The table.** A look's direct light is held at seven Sun heights (derived: the fewest at which a read
between two is within patch-to-patch) and read at each pixel's own up and Sun bearing. One count
carries both ends of the season; each pixel mixes them by its own latitude's season. The looks are a
read-only storage buffer (333 KB).

**The cover at the footprint.** The ground reads its plants' shares and the ground between them from
the cover as means by level (`canopy::cover_levels`), at the far field's level for the pixel's
footprint; between samples it is the arithmetic the plants are scattered from.

**The far ground as the integral of the stand is built and switched off.** Beyond the detail window
the ground is, by default, as it was: the texel's colour lit as a sheet. The counted look there
(`FAR_GROUND_COUNTED=1`) waits for three things: the shadow of one plant on another (without it a
stand at twilight outshines its sky), what a cover fraction means for a plant that does not fill its
outline (decided: the share of ground hidden from straight above, with leaf area from a cited
measurement; not built), and the counted table shipped with the build.

**What the gates judge.** Light, not display codes: the picture's sRGB code and tone curve are undone
at each pixel before means are taken (level gate, slope gate, rim gate). A band of the rim gate is
held to chance at its own number of plants and the level law together; each drawn level, pooled over
places with no plant in common, to the level law. Not judged yet: plants drawn as their own blades.

**Which kinds a window can be held to its mean for (the level gate's holding test; 2026-12-30,
ordered by the Claude on Robin's Mac, written here before it is used).** A stand's mean is right as a
mean; a window of ground holds whole plants. A kind whose foliage the cover gives a share `s` of the
ground, with crowns of `c` m², is expected `n = s·A/c` times on a window of `A` m². Each cell of the
kind's lattice holds a plant or not by its own draw, so the number present is off from `n` by chance
by about `sqrt(n)` (one standard deviation; `sqrt(n·(1 − s))` exactly, which is less), and the share of
the window the kind's crowns stand on is off from `s` by `s / sqrt(n)`. Nothing a kind hides or shows
can differ between the plants and their mean by more than the share of ground it stands on, so that
is the most its chance can move the gate's two figures apart. The gate bounds them at the level
law, 0.0472. So:

> a kind is HELD in a window where three standard deviations of its chance are within the level law:
> `3 · s / sqrt(n) ≤ 0.0472`, with `n = s·A/c`; otherwise it is left out of the mean AND of the picture.

Three, because the census that the same day settled placing is sized by three (docs/46 row 118, 4c):
one rule for "chance is under the bound". ★ DECLARED: the three is a choice (a figure three deviations
out is met about once in 370 windows); it is not chosen for a stand, and at the pasture it decides
nothing (below, both trees are out at one deviation too).

The numbers at the gate's pasture window (53.5 N, 8.5 W, 61 m straight down, `A` = 1,389 m²):

| kind | `s` | `c`, m² | `n` | `3·s/sqrt(n)` | held |
|---|---|---|---|---|---|
| oak | 0.1431 | 254.5 | 0.78 | 0.486 | no |
| spruce | 0.0647 | 63.6 | 1.41 | 0.163 | no |
| grass | 0.7520 | 0.016 | 64,661 | 0.0089 | yes |

What it replaces: "a kind is held where it stands at least once in the window" (`n ≥ 1`), by which a
kind expected 1.41 times was held though it is, in any one window, a few whole plants or none (five
spruce stood within 30 m of the point, their crowns on 0.1125 of that disc against a share of 0.064:
chance, by the census). A kind too small to be drawn as plants (under a pixel) is the mean in both
pictures and is not asked. Every kind must still be held at some stand of the gate.

★ DECLARED with it: the gate's figure is the difference in ground hidden as a part of the ground the
mean hides (`H`, at most one), so a kind's chance moves that figure by `s / (sqrt(n)·H)`: the test is
the least a held kind must meet, not a promise that a held kind passes. At the pasture the grass's
`0.0089 / 0.54` is 0.016.

### 2c. What the renderer asks the model, and never recomputes (docs/68 §7)

Everything crossing the boundary is asked for. The protocol is small and most of it exists:

| question | answer | exists as |
|---|---|---|
| what is in this footprint | mixture, cover, season | `SurfaceSampler`, `biome_mix`, `senescence_fraction` |
| what grows here | assemblies, crown, height, leaf area, albedo in season | `flora::Kind`, `Assembly::crown_m2`, `albedo_when_turned`; leaf area is in the tuft's notes and must become data |
| where each plant stands | the lattice | `flora::scatter` (today it also truncates — the truncation moves to the renderer) |
| what happened to this plant | damage / gone | `flora_damage.about` |
| what is the ground's shape here | measured + generated relief | `ground_relief_m`, `TileStore` |
| what can this viewer resolve | one pixel in radians, the budget | `render::Fidelity` |

The model keeps deciding what exists and what is resolved for *interaction* (docs/68 §4). The renderer
decides nothing about matter.

## 3. The open choice, which is Robin's (docs/72)

How the canopy term is evaluated:

- **(A) rendered and averaged** — the assembly mesh drawn over its footprint at the arrangement's
  density and the result integrated. No new model; convergent to the instances by construction, since
  it *is* the instances. Costs a bake per (class, season, sun angle) or a run-time pass.
- **(B) a two-stream canopy** from leaf area and leaf albedo — a closed form, cheap, and a declared
  stand-in (docs/46 §1) until measured against (A).

A recommendation, not a decision: start with (A), because its convergence to the resolved trees is the
invariant this whole design rests on and (A) has it for free; measure (B) against it; keep (B) as the
far-field closed form only if the two agree within the gate. Either way the ledger records the seam.

**DECIDED 2026-11-02 — Robin: (A).** *"Go with A, start step 2."* (B) stays what §3 says it is: a
closed form to be measured against (A) later, kept only if it agrees within the gate.

## 4. Gates — written with the work, derived from measurements, never tuned

- **Footprint profile** (row 88's gate): along a descent the per-row share of pixels the plants change
  falls off with their angular size, with no band dropping by more than the per-row noise.
- **Colour continuity**: the frame's mean over a footprint is continuous across every rung boundary
  within that noise; doubling `instance_budget` does not move the far field (docs/44's sweep).
- **Refinement invariance of the pyramid**: a level equals the integral of the level below over the
  same footprint (docs/63's rule, already asserted for the vertex integral).
- **The picture does not move when the camera does**: render, move the eye one mesh cell sideways at
  fixed altitude, and the difference is confined to parallax — no colour moves with the mesh.
- **One footprint, one base** (row 90's gate): no magenta-family pixel across any class boundary.
- **A stand as plants and as its mean are one brightness** (row 118): on level ground at four sites
  and Sun heights from under the horizon to 77 degrees, and on a 6 degree slope facing, away from and
  across the Sun at a low and a high Sun; each within two (level) or one (slope) standard deviations
  of one counted patch against another, with the factor measured the same on both.
- **A set handed over in pieces is the set handed over at once**, and **ground that lands during a
  build is under the plants after one more** (row 118).
- **The series Robin asked for**: `a_descent_is_photographed_and_the_plants_are_measured` is run at
  every step and its frames compared with the step before; a balloon descent has no tiers.

## 5. Order of work, each step measurable alone (docs/68 §8's rule: never extract to fix a bug)

1. ✅ **Row 90.** The vertex carries the integrated albedo; the texture supplies unit-mean grain.
2. ✅ **The ground's appearance pyramid, sampled per pixel** (2026-11-02; docs/46 row 91(a), row 94;
   `terra::pyramid`, `globe.wgsl::fs_ground`). What was built, and what was measured:
   - Two world-anchored equirectangular pyramids. The **globe** is the shipped rasters' own grid
     (2048 × 1024), one point per texel by the one surface rule (`Terra::surface_at` at the data's
     resolution: water where the level is above the raster's ground, otherwise the class's mixture in
     the season at that latitude), eleven levels to two texels for the planet, built once per day of
     scene time (~0.8 s natively at load; **1.12 s on the live site's release wasm**, measured 2026-11-07;
     4.7 s in a `--dev` wasm). The **patch** is
     a window over the ground the streamed tile patch covers, on the same grid subdivided to the
     tiles' own pixel (`Window::covering`, under a 2M-texel memory ceiling; the window aligned to
     its own coarsest texel, `PATCH_LEVELS` = 8, not to the base grid), every finest texel ONE
     surface query with its gradient the difference to its neighbours, every coarser level the exact
     combination, built a 3 ms slice per frame as tiles land and adopted across window moves
     (`pyramid::Build`; docs/46 row 95 — as first built it was 128² texels, each the integral under a
     probe budget, and the budget coarsened the probes to one cell without the cost moving). Each texel holds albedo (8-bit sRGB, filtered in
     linear light), the RMS slope angle (alpha), the mean gradient (half floats) and the dominant
     material (an integer texture, unfiltered).
   - The fragment recovers its place on the body from its camera-relative position and the eye, its
     footprint from `dpdx`/`dpdy` — the same quantity `Fidelity` derives, per pixel and free — and
     reads the level whose texels are that size: the patch where it covers the point and is fine
     enough to be asked, the globe elsewhere. The globe magnifies NEAREST, because a base texel is one
     categorical land-cover class and a ramp between two classes would be a gradient the data does
     not contain; so from altitude the far field now shows the data's own 19.5 km blocks where the
     mesh used to smear them along its spokes. The patch filters.
   - **The normal is part of the appearance.** docs/63's variance is about the pyramid's own mean
     slope, so that mean is what the ground is shaded with. The mesh's normal is a second, mesh-locked
     statement of the same slope at the mesh's band limit — finest under the eye, kilometres at the
     rim — and shading by it alone left the starburst in the SHADING after the colour had gone
     (measured: 0.69/255 against a floor of 0.04). The ground mesh now carries position and its cell
     size; `fs_ground` shades with whichever of the two slopes is the finer statement at that pixel,
     blended over the octave in which the band limits cross.
   - **Refinement invariance**: `a_level_is_the_integral_of_the_level_below` (every coarser texel
     equals the integral asked directly over its footprint, in colour, mixture, mean gradient and
     variance), `the_texel_grid_is_anchored_to_the_world`, `below_the_data_a_texel_is_its_point_sample`;
     and on the real Earth, `the_patch_texel_is_the_integral_over_its_footprint` (775 texels across
     the Clew Bay shore equal the integral asked directly over each one's footprint, to 0.00000 in
     colour and roughness — "the vertex integral kept as the reference it must equal").
   - **Also visible now, and named**: the tile patch's fade (docs/46 row 89) shows as a square of
     relief detail — the centre tile fully trusted, the outer ring fading to the raster — where the
     starburst used to hide it; and at a few hundred metres faint rays remain under the eye, where
     the mesh is the finer statement and its generated relief is band-limited ring by ring (docs/46
     row 53's band limit, shape not appearance).
   - **The camera-move gate** (`the_picture_does_not_move_when_the_camera_does`, 7 km nadir at her
     pose, the eye moved 528 m = 60 px east, the mesh forced to re-centre, the second frame slid back,
     and a CONTROL frame with the mesh kept so the parallax and the air are measured apart): before
     2.10/255 per channel against a one-pixel floor of 0.10; after 0.187 against a control of 0.086,
     and 0.052 against 0.064 over the inner third of the frame. **The fan is gone.** What remains in
     the outer frame is the mesh's band-limited SHAPE: 760 m cells over 20 m data, height steps of up
     to 207 m between joined vertices in frame, moving a pixel's ground point sideways along an
     oblique ray. The gate bounds that by the mesh's own steps (derived, not chosen) and the inner
     third strictly. It is the geometry's residual, not the appearance's, and it belongs to docs/63's
     band limit and to step 5 — named, not fixed.
   - **Found by the fix, docs/46 row 94**: the integral coloured a footprint from its probes'
     DOMINANT materials out of season while a point sample used the class's mixture in season, so the
     ground was twice as bright inside the tiles as outside — a disc around the camera. A probe now
     answers with a kind of ground (the class), the mixture is the classes' mixtures, and the colour
     is in season; the integral and the point agree wherever they meet.
   - **The descent ladder** (`a_descent_is_photographed_and_the_plants_are_measured`) re-run, frames
     in `/tmp/descent-ladder/kamchatka-pyramid` beside the 2026-10-24 ones.
3. **The canopy term into the pyramid** (the choice in §3), with the lattice-derived arrangement.
   Gate: colour continuity at the disc's edge — which stops being an edge.
4. **Pixel-bounded instancing with the rungs**, the truncation moved out of `scatter`. Gate: the
   footprint profile; the budget sweep.
5. **Then extract** (docs/68 §8 step 3): what leaves `Terra` is the segment's colour baking, the
   flora representation decision, `SkyVeil`/`atmos.wgsl`; what stays is shape, matter and time.

## 6. Where the code stands against "logically separate", honestly

By doctrine (docs/68) the renderer owns light. In code: twelve render pipelines and both render passes
live inside the two scene structs in `lib.rs` (11,291 lines); `renderer.rs` is 413 lines of shared
scaffolding; `render.rs` holds `Fidelity`, `Drawn` and `Region`; the twelve shaders are the only part
that is purely light. `build_flora` decides representation inside the model with a budget of 1,200
typed at its call site. The separation is a direction with one step taken (docs/68 §8 step 2), not a
state — which is exactly why §5 does the in-place steps first.

## 7. Risks, beyond docs/68 §7

- **Texture memory for the pyramid in WASM.** The coarse levels are global; the fine ones follow the
  camera like the tiles do, bounded the same way (the camera moving is the eviction). As built
  (2026-11-02): the globe is 2048 × 1024 × 9 bytes with mips, ~25 MB on the device, and its CPU levels
  are held as f32 while it is built (~60 MB transient — encode level by level if the browser minds);
  the patch is 128² and negligible. **Priced 2026-11-07 on the live site** (release wasm, `340b471`,
  5060 Ti) with `web/rig/appearance_cost.mjs` reading the engine's own "appearance: … built in N ms"
  lines: the globe builds in **1.12 s** (0.8 s natively; 4.7 s in a `--dev` wasm, so price the release
  build or price nothing), once per day of scene time, on the main thread. The patch, as first built
  (128² texels, each an integral under a probe budget, the window re-integrated whole on every tile
  arrival), was **0.27–0.47 s per build and rebuilt nine times in 3.6 s** while the budget walked to a
  side of 1 without the cost moving — docs/46 row 95. As built now (`pyramid::Build`) the patch is at
  the data's step and arrives in 3 ms slices: natively 1.39M texels of 4.8 m over 7 km of Kamchatka in
  505 frames at 1.14 µs/texel, no frame's share over 3.8 ms; in the browser (release wasm, local, 2026-11-07) the globe is 1.11 s and the same patch is
  1,387,276 texels over 1,169 frames at 2.72 µs/texel, 3.77 s of work at ~3 ms a frame, complete
  7.0 s after the window opened at the rig's frame rate (at 60 Hz, ~19 s to the last and farthest
  tile; the nearest is first). The remaining costs are
  memory — ~26 bytes a texel on the CPU for the moments (f32) and nine on the device, 36 MB + 12 MB
  for 1.4M texels — and the globe's one-off build.
- **Two shapes the finer texel made visible, and what they were** (2026-11-08). Shading the ground
  at the data's step showed two things that were always there: the tile patch's fade to the 19.5 km
  raster — a skirt of slope 0.34 around ground of 0.04, creased along the corner tiles' diagonals
  (an hourglass from 7 km) — and the elevation source's whole-metre terraces (a staircase of chevron
  ridges from 500 m). Neither remedy is in the pyramid: the tiles are now a stack of rings, each
  fading to the one beneath (docs/46 row 97), and a tile's surface is the smoothest within ±½ of its
  measured quantum (row 96). Both gates read the engine's own texels and data, not pixels.
- **A per-frame bound does not see work done twice** (2026-11-23, docs/46 row 98). With every ring
  integrated and each tile queued as it landed, the 1.57 M-texel Kamchatka window was integrated 6.2
  times over — 7.8 M texels and 54 s in the browser, every frame inside its slice. The build now waits
  for the tile stream to settle (every tile answered, and smoothed) and integrates each texel once:
  1.58 M texels, complete ~14 s after the window opens in the browser. The slices gate bounds the
  TOTAL as well as the frame's share. Step 3 adds work per texel, so this multiplier had to go first;
  the remaining per-texel price (4.5 µs in the browser, 3.2 before the rings) is not yet priced by stage.
- **A settled frame cannot see the zoom** (2026-12-21, docs/46 row 99). The descent from space,
  measured as one continuous motion, froze for 0.8–1.2 s eight times and ran at 3 fps between 30 and
  10 km while the HUD read hundreds of frames a second at rest. Two costs, both main-thread CPU (a
  faster GPU does not touch them): a patch window encoded and uploaded whole in the frame it opened
  — now filled a slice a frame and bound when whole — and the segment mesh rebuilt in one frame,
  which is open. `web/rig/terra_zoom_descent.mjs` carries the bounds: 33.3 ms a frame, Robin's ("30 Hz is
  enough", 2026-12-21).
- **What the 33.3 ms bound is, and what it is not** (Robin, 2026-12-22). Integrity is a proof of
  concept for a new kind of engine — real physics and real materials interacting as they would in
  the physical world — hoped to grow into an open-source platform over years, and expected to need
  next-generation hardware to be used fully. 30 frames a second is adequate **on this workstation's
  16 GB 5060**: a target for the proof of concept on this hardware, not a ceiling for the engine.
  A better build than WASM, on Vulkan or something like it, is expected later and should bring
  larger improvements. So **every frame over the bound is reported with which of two things it
  is**: a cost in our own design or algorithm, or overhead from WASM and the browser that a native
  build would likely remove. The first kind has priority. *The design is not bent to win back the
  second kind.*
- **A bake is a cache**, and this engine has been bitten by caches the model could not correct
  (`flora::Built`). Every level must be keyed on everything that changes the answer: season, damage,
  the tiles held.
- **Two answers for the arrangement.** The texture's lattice and the instances' lattice must be one
  function or they will drift; `cell_unit` is already that function and must stay the only one.

## 8. Every body, by the one rule (Robin, 2026-12-22)

Robin, relayed by the Claude on her Mac, typed at about 1 AM and kept exactly as written (the relay
reads "shoe" as "shore"):

> i'd like you to give some attention, too, to how these could become generalizable. a principle of
> this enginr is the same patterns are uded and stay consistent. the earth is a detailed assembly
> containing other assemblies. the same smooth zoom in should apply to the moon, mars, saturn, and
> earth equally. the ocean on earth is H2O, but on an outer planet it might be methane, and "shoe" is
> a meaningless concept.

The decisions of that night were given in Earth's words (coast, sea mask, land cover, plants). That
was the wrong level, and the Claude on her Mac, deciding under her delegation, restated them. These
four are the rules; Earth is one instance of each.

1. **A body's surface is a field of material fractions.** Liquid H2O is one material among others,
   not a mask. Nothing in the engine should know the word sea, land, coast or shore.
2. **Any level of detail is reconstructed smoothly between its samples, for every material.** The
   boundary between two materials is wherever their interpolated fractions cross. Where a liquid
   lies, its edge is where the ground's height crosses the liquid's surface level. Earth's shore is
   that rule applied to H2O and is not written anywhere.
3. **Each level agrees with the integral of the level below it, in colour and in lighting, and
   levels cross-fade; they never meet at an edge.** Lighting comes from the height field and its
   slope statistics at that level, never from how the mesh happens to be cut.
4. **What stands on a surface is an assembly placed by a rule and drawn as instances; beyond the
   range where instances are drawn, the surface carries their aggregate.** Plants on Earth; rocks,
   ice or anything else on any body.

The order of work is unchanged. How each piece is built changes.

### 8.1 Where the engine knows Earth today (audit, 2026-12-22)

Found by reading what was merged that night and what it stands on. To be fixed as each piece is
touched, not in a pass of its own.

| Where | What it knows | The general statement |
|---|---|---|
| `Raster::land_at`, `Terra::landmask`, `mask_sea`, `ground_elev_from` | a one-bit land/sea mask bounds the ground to sea level | no mask: a height field and a liquid's surface level |
| `world_def` `sea_level_m`, `terra::hydro` | one liquid, named the sea, at one level | a body's liquids, each a material with a surface level; none on an airless body |
| `materials::index_of(.., "water")` at eight sites in `lib.rs` | the liquid is the material called water | the liquid is whichever material the body's data says |
| `SurfaceHere::is_water`, `appearance_of`, `Terra::land_albedo` | two cases, water and land | one case: the fractions at the point |
| `landcover_url`, `biome_mix`, IGBP classes | the fractions arrive as a class code translated by a table | the table is Earth's data (good); the name and the one-class-per-sample shape are Earth's |
| `planet::is_land` | asks the mask | asks the fractions |
| `flora`, `FLORA_ALT_M`, `plant_digests`, `pin_plant_season` | what stands on a surface is plants | assemblies placed by a rule (rule 4) |
| ~~`web/src/terra.ts` `TILE_URL`~~ | ~~every body streams Earth's elevation tiles~~ | **done 2026-12-22**: `tiles_url` in the body's definition; the host fetches the URLs the engine names, and a body without one is answered "not measured" by the engine |
| ~~`web/src/terra.ts` raster loading~~ | ~~assumes three rasters exist~~ | **done 2026-12-22**: a body with no raster of a kind hands the engine none |
| `planet::surface_strata` | a declared surface meant a biosphere skin; `is_land` is Earth's mask whatever the body | **half done 2026-12-22**: the skin needs a declared cover map; the mask is still Earth's |
| `terra::tiles` `Z0_PIXEL_M` | a tile pixel's ground size is stated on one sphere | scaled by `SCHEME_RADIUS_M` only on a body with no tile set (docs/46 row 102, open 6) |
| `Terra::load_world` `g_surface` | the air column is weighed with Earth's gravity at the body's radius | the body's own (no effect while the Moon declares no air) |
| `ballistics`, `surface_detail`, `world.rs`, `mesher.rs`, `pile.rs` | sea, seabed, land, sea-level air throughout | outside that night's work; listed so the count is known, not yet read |

`GlobeLook`, the window fade, `samples_around` and the pyramid carry no Earth words.

### 8.2 The bodies that exist, and a second descent

`assets/bodies/` defines five: Earth, the Moon, proto-Earth, Theia and the Sun. Only Earth has a
`surface` (rasters, a liquid level, a cover table). The Moon is layers and zero kilograms of air:
it exists as a body in the space scenes (`one-moon`, `two-moons`, the giant impact) and has never
been stood on. `earth-airless` is Earth with no air, not a second body.

The descent rig already takes its site from the environment. To run it over the Moon it needs a
world file, and the planet scene needs three things it lacks: a host that loads a body with no
rasters; no Earth tiles streamed over another body; and a surface drawn from the body's own
outermost layer when it supplies nothing else. That Moon would be honest and featureless, a
basalt sphere under a black sky, which tests the levels and the lighting on a body with no liquid
and nothing standing on it, and shows no relief because the engine holds none for it. Relief
needs the Moon's own height field. Not started; it waits for a decision.

**The second descent exists** (2026-12-22, docs/46 row 102): `worlds/moon`, over Tycho. The
Moon's definition supplies a height pyramid and says it is dry; everything else it leaves out.
The same loader, the same surface rule, the same window and far field draw it, and its
contact sheet is published beside Earth's. It found eight faults Earth's data had been hiding,
listed in row 102. What still fails the five-second test on the Moon: nothing is finer than
LOLA's 474 m, so below about 10 km the picture is that data magnified, smooth and soft; a
steep wall shows four-texel cells for the moments before its window is built; and the far
field is one level, so toward the horizon of an oblique view it is 7.6 km texels.

### 8.3 What a body supplies

So that Earth's sources are one instance and not a special path:

| A body supplies | Earth's instance | Needed? |
|---|---|---|
| layers and air (mass, composition) | `assets/bodies/earth.json` | always |
| a height field, with its datum and resolution | a pyramid from GEBCO at 15 arc-seconds (`heights_url`), levels 2–6; the 19.5 km raster until it arrives | optional: without it, the sphere |
| finer height, streamed by necessity | terrarium tiles (`tiles_url`) | optional |
| liquids: material and surface level | H2O at 0 m | optional: none on the Moon |
| surface material fractions, per sample | today a class code and a table; cover fractions at 100 m | optional: without it, the body's declared ground (`surface.ground_material`: the Moon's is lunar regolith, a cover on its crust and not a layer of its mass; docs/46 row 116), and without that the outermost layer's material |
| what stands on it: assemblies and their placement rule | the cover table's species | optional |

**The height field's form, for any body** (`terra::heights`, `tools/body-heights`, 2026-12-22). A
body's height field is a pyramid. Level 0 is the measured grid; each level above has half as many
texels each way and is the integral of the one below: mean height, and slope variance by the law
of total variance (`pyramid::combine_slopes`, the rule the appearance levels already use). The
tool takes the grid, what a count means in metres, where column 0 starts and the datum radius,
and nothing else. It writes 256-texel tiles of three bytes a texel (height, two bytes; slope
variance on a logarithmic scale, one), each with the row north and the column east of it so a
reader takes its own slopes, plus a `manifest.json` that says how to read them.

Measured on the two bodies it has been run on (PNG, lossless):

| Level | Earth, GEBCO 2026 (15″) | texel | tiles | size | Moon, LOLA 64 px/° | texel | tiles | size |
|---|---|---|---|---|---|---|---|---|
| 0 | 86,400 × 43,200 | 463 m | (57,122) | not built | 23,040 × 11,520 | 474 m | 4,050 | 354.5 MB |
| 1 | 43,200 × 21,600 | 927 m | (14,365) | not built | 11,520 × 5,760 | 948 m | 1,035 | 150.5 MB |
| 2 | 21,600 × 10,800 | 1.85 km | 3,655 | 425.3 MB | 5,760 × 2,880 | 1.90 km | 276 | 39.1 MB |
| 3 | 10,800 × 5,400 | 3.71 km | 946 | 114.2 MB | 2,880 × 1,440 | 3.79 km | 72 | 10.5 MB |
| 4 | 5,400 × 2,700 | 7.41 km | 242 | 30.9 MB | 1,440 × 720 | 7.58 km | 18 | 2.7 MB |
| 5 | 2,700 × 1,350 | 14.8 km | 66 | 8.1 MB | 720 × 360 | 15.2 km | 6 | 0.7 MB |
| 6 | 1,350 × 675 | 29.6 km | 18 | 2.3 MB | 360 × 180 | 30.3 km | 2 | 0.2 MB |

That is 1.33 to 1.5 bytes a texel written, against 3 raw. Earth's levels 0 and 1 would be about
6.6 GB and 1.7 GB at that rate and are not built. Level 4 read back: Earth's RMS slope below a
7.4 km texel has median 0.015 and 99th percentile 0.31; the Moon's, median 0.10 and 0.32.

The tiles are derived data and live on the server at `bodies/<body>/height/`, outside the bundle
and outside the repo; the source grids stay on the Vault. `scripts/deploy.sh` excludes that path,
so a deploy neither deletes nor re-uploads them.

**How it is read** (2026-12-22, docs/46 row 101). The body's definition says where its data is
served: `heights_url` (the pyramid's folder) and, where a body has one, `tiles_url` (a finer tile
set). The scene's one data route, `data_wanted` / `add_data`, names whole URLs; the host fetches,
decodes and hands back, and knows nothing of the body. The engine asks for the manifest, then the
coarsest level whole, then each finer level out to where its texel is a pixel across, and lets go
of what lies half as far again beyond that. The field is the ground beneath the streamed rings in
the one surface rule, so the liquid's edge is where the field crosses the liquid's level.

What this does NOT yet change, measured on Earth's descent (contact sheet of 2026-12-22): the
picture is nearly the same. The detail window already had measured heights from the tile set, and
the far field is one level whose colour is the 19.5 km cover. Finer heights reach the far field
only when it has more than one level, and its blocks go only with finer cover.

**Third descent (2026-12-22, docs/46 row 103).** Rule 2 held in fewer places than it was
written for. Smooth between samples has to be true of every reader of a level, and five were
not: the noise beneath the finest level (stepped by `f32`), the mesh (a point where its cell is
kilometres long), the light (a reconstruction with a direction of its own), the mesh's normals
(the straight reading), and a window not yet built (copies). Two remain: a body with a streamed
tile set is still lit from the straight reading, and a window's finest level still copies the
one above it, because the window's fill cannot yet take longer without never finishing.

### 8.4 Built in motion, and what the clips can show (row 104, 2026-12-22)

A window is built coarse to fine over its whole extent: every stage is a complete, coarser
picture, a piece of ground arrives whole at each level, and work done is kept when the camera
moves. Three more places now follow rule 3 or rule 2: the far field is read smoothly where it
is magnified; a streamed ring answers over the footprint asked (four taps a side, declared);
and a material is taken from a level only where that level is not magnified. A ring ladder
being left answers until the one wanted has landed, so a step of zoom never returns ground to
the raster.

**The descent rig on this machine.** `web/rig/terra_zoom_descent.mjs` runs in a browser on a
headless X display that stops any page holding a WebGPU canvas for 250–760 ms once a second.
The rig's control measures this with a bare canvas and no engine, and when it fails the
verdict says "DISPLAY CONTROL FAILED, GAPS UNMEASURABLE ON THIS MACHINE": render() times are
tested, the gap between frames is not. A real-time clip (`CLIP=`) filmed there holds the
display's pauses. `STEPPED=<file.mp4>` writes the clip to publish instead: the descent driven
by frame number, one picture per engine frame, 30 a second. Its timing is synthetic; the
measured render() times from real-time runs are published beside it. The display is system
configuration and is not ours to change from the repository.

### 8.5 One ladder, one patch rule, and what bounds the picture in motion (row 105, 2026-12-22)

**The rings** are a ladder fixed to the world: the zoom the view asks for, then every even
zoom beneath it. No two are more than four times apart, so a footprint is always integrated
by at most four taps a side of some ring, and a step of the zoom changes one ring.

**The patch** is sized by the view on every body: a tile at most the ground the frame spans
and more than half of it, three tiles by three (`tiles::zoom_for_view`). Nothing in it knows
the body; the radius turns a tile's angle into ground.

**Body-specific branches that remain** in the window and ladder code, and what closes each:

| where | what it asks | closed when |
|---|---|---|
| `deepest_measured_zoom` (frame) | only a body with a tile set stops its ladder at the last measured zoom | "not measured here" is a property of the data (a void tile against an absent set), not of the body |
| `lit_offset_m` (`surface_over`) | only a body with no tile set is lit from the field's smooth reading | Earth's lit reading with rings held is attributed (rows 102, 103) |

**What bounds the picture while the camera moves** is texels built per second, not how the
windows are arranged: a window is seconds of sampling and an octave of descent is three.
Order of work from here: instanced plants and a mesh that is not restarted by every tile
landing; the in-view part of a window built first; cover fractions (levels 4–6); a nest of
windows, for what an oblique view sees beyond the first; the canopy term. Evaluating window
texels on the GPU is [docs/74](74-window-texels-on-the-gpu.md): a proposal, Robin's decision.

**Owed:** material over a footprint as a fraction — liquid cover is the share of the
footprint under the liquid's level, and colour follows by the mixture rule. Today a texel is
the rule at its footprint's mean height, and a coarser texel is the mean of those.

### 8.6 Plants as instances; a stream answered when it pauses (row 106, 2026-12-23)

A whole plant is drawn as an instance of its kind's mesh: the device holds one mesh a kind
and one matrix a plant. The mesh with every plant's vertices placed on the CPU is kept,
native only, as the reference the instances are held to, pixel for pixel. This is the
first half of step 4; the rungs (fewer vertices for a plant of a few pixels) and the
budget's becoming a pixel bound are not done.

The ground mesh is rebuilt for landed tiles when the stream pauses, not for each tile.

The Moon's vertical bands at 3 km–300 m are not the mesh normals: lit from the window's
slope alone they are unchanged.

### 8.7 The ground in view first (row 107, 2026-12-23)

The window keeps, block by block, the finest level that is complete, and samples the ground
in view before the rest. The shader reads that map between blocks, so regions at different
levels blend. The device is sent a fine level of a block when the block may first be looked
at there, not the whole window when it opens. None of this names a body: the view is the
camera's, the blocks are texels of the window, and the Moon and Earth run the same code.

On Earth's descent the level under the eye is 0–1 at every band (it was 2–3 from 30 km to
1 km), inside 33.3 ms a frame. What remains of "soft in motion" is the time a whole window
takes, which is what docs/74 (window texels on the GPU) is for.

### 8.8 What covers the surface, as measured fractions (row 110, 2026-12-23)

Rule 1 says a surface is a field of material fractions. Until now Earth's field was one class
a texel on a 19.5 km map, each class a declared mixture. `terra::cover` is the field as data:
a pyramid on the height pyramid's grid in which each texel says what share of it is mapped
and what share of the mapped ground each named channel covers. A level is the sum of the
level below (rule 3). Between samples the areas are interpolated (rule 2). The engine reads
channel names from the manifest and knows none of them; the body's definition will say which
mixture of catalogued materials each channel is. A body with no survey supplies no pyramid
and nothing changes for it.

`tools/body-cover` writes the pyramid from a survey through an adapter. Earth's is the
Copernicus 100 m cover fractions (2019): fifteen channels, levels 4–6, 342 MB.

**Read by the picture (row 111).** The land's colour is the measured fractions over the
footprint asked, each channel coloured as the mixture the body gives its name, laid over
the class map's colour by share and by say. A small coarsest level (a third the size of
the last that halves) is held for the whole body, so the far field and a window take
their colour from one pyramid and there is no altitude at which the rule changes. Open:
the material at a point and where plants are scattered are still the class map's.

### 8.10 One cover: one question, one answer (row 118, 2026-12-29)

Decided by the Claude on Robin's Mac, 2026-12-28, with three conditions. They are the design:

1. **One question, one answer.** Wherever the engine asks what covers a piece of ground (each
   kind's share, the colour between the plants, the liquid's share), the answer comes from the
   body's own cover fractions, the same data the detail window is built from, read at the
   footprint asked.
2. **A far-field texel is the mean of what lies under it**, for colour, cover and liquid alike,
   at every level.
3. **Body-neutral.** No kind, class or body is named. A body with no cover data has no plants'
   look and no plants, and nothing else about it changes.

How stage 1 does it:

- **The far field stands on the grid of the coarsest level the body holds whole**
  (`Terra::appearance_grid`): its measured cover where that covers the body, otherwise its
  height field's whole level, the class raster's grid only for a body with neither. Earth with
  its data: 1890 by 945. Earth where the host has nothing: the class raster's 2048 by 1024. The
  Moon: its heights' 1440 by 720. So a far texel IS one texel of the body's data, and nothing is
  read between the data's samples to make it.
- **A far field's levels halve unevenly** (`pyramid::beneath`): `ilog2(min side) + 1` levels on
  any grid, each `max(1, side / 2)` texels a side, each texel the mean by area ON THE SPHERE of
  the two or three a side beneath it (four whole where the halving is even, which is the rule
  as it was, bit for bit). The cover's means reduce by the same function.
- **The cover's means are gathered as the far field is sampled** (`Terra::cover_means_at`), a
  texel at a time in the same slices: each kind of plant's share of the texel, the share not
  liquid, the colour of what is neither foliage nor liquid at the season's two ends, the
  liquid's share (the cover's channels whose mixture is the body's liquid) and the unmapped
  share. Their coarser levels are the pyramid's own (stage 2). The ground's
  shader reads them (`cover_shares`, `cover_bare`). The plants are scattered from the same
  level of the cover, read from the cover itself between its four samples
  (`Terra::cover_mixture`), not from the far field: what stands does not wait for a picture.
- **What the ground shows comes from the cover where the cover is mapped**, liquid included:
  the heights' rule (liquid where the level stands above the ground) answers only under the
  share the cover does not claim. Before, a point the heights called liquid never asked the
  cover.
- **Where a thing can stand and what it touches stays with the heights.** A plant is not
  scattered at a point the heights call liquid, and contact does not know that a lake the
  cover maps is liquid (ledgered, row 118).

**Stage 2 (2026-12-29): the finest level held, and the window's own levels.**

- **A plant's place asks the cover store at the finest level held there**
  (`Terra::cover_mixture`, `cover::Store::fractions_at` with no footprint): each level laid
  over the one beneath by its say, no edge where a level's tiles end.
- **No plant is stood on a coarser answer while a finer one for the eye's place is on its
  way.** The set drawn stays until the cover the pose asks for has come, been refused, or the
  host has said nothing more comes. A hand-over through the ground's mean (the set leaving
  through its cut, remade, arriving) was built and measured first: it stepped bands of the
  picture by up to 30 % a frame and left no plant standing for 10 s, to hand over a stand
  9 % different. Declared: a set whose cover under the eye is answered at another level
  later is remade in one frame.
- **Every pyramid level carries the cover's means** (`pyramid::Level::cover`), the far
  field's and the window's alike: one rule reduces colour and cover
  (`Pyramid::coarsen_one`), and the shader reads the window's own inside the window by the
  window's weight (`cover_read`). A window texel asks the cover over its own footprint. So
  the ground's mean and the plants standing on it ask one store at one footprint.
- **Precision.** The means are held at full precision on the CPU and rounded once, where
  written to the device as half floats. The bound on what the device holds is the format's:
  one part in 2,048 of a value. It is the precision of the device's format, not a tolerance,
  and is not to be widened. (Held as half floats on the CPU, a level remade from the stored
  level beneath was rounded again at each level.) Cost: 64 bytes a texel on the CPU.
- **Still untrue.** A texel's material (its grain, and the liquid's flat shading) is the
  largest share's among those beneath it: a texel 49 % liquid has the land's grain. The far
  field shown before an arriving one hands over with the arriving one's cover.

**What the class raster still does after stage 1**, and why each is or is not cover:

- *The land's colour where the cover is unmapped or has not arrived* (`land_albedo` as the
  `before` the cover is laid over). It IS a second answer to what covers the ground, kept
  because a far field must show something before 2.6 MB of cover lands and beyond the survey's
  edge (south of 60 S and north of 78 N on Earth). Owed to stage 2: the unmapped share should
  be declared as unmapped, not coloured by another map.
- *The grain's material and the liquid's flat shading* (`SurfaceHere::material`, a texel's
  material by largest share among those beneath it). Not a share: one index a texel. Its error
  is that a texel 49 % liquid is drawn with the land's grain. Owed to stage 2 (material by
  shares).
- *A body's sea level and where the heights call liquid.* Not cover: it is the heights' rule.
- *The scatter and the plants' look.* No longer.

**Known edges, declared.** A far texel's unmapped share is answered by the heights at the
texel's centre, all or nothing, not by the mean under it: on a coast where 71 % of the texel
is unmapped sea and the centre is land, that 71 % takes the class map's land colour. The
level a pixel chooses assumes each level's texel is twice the one below; on an uneven grid
that is true to 0.1 % down to 59 rows and off by up to 23 % at the last (3 by 1).

**When a window may begin (row 115's rule, looked at again 2026-12-30).** A window is made
ready FROM the far field: its first picture is the far field's own texels under it
(`fill_appearance_patch`), and past its coarsest level the shader reads the far field. So no
window begins until the far field on the body's own grid is whole. The reason is row 115's: the
Moon's first window opened over a two-texel far field, a straight-edged patch of craters set in
a smooth sphere. Seen again with the wait taken out (2026-12-30,
`no_window_opens_before_the_far_field_holds_the_bodys_ground`): "frame 49: a window is open
over a far field of 2x1 texels". A relaxing was asked for: a window may begin once the far
field is whole at a level whose texel is no coarser than the window's own coarsest level. NOT
MADE, because by the window's own arithmetic it relaxes nothing: a window stands on the body's
grid subdivided `sub` times with at most `PATCH_LEVELS` (8) levels, so its coarsest texel is
the body's texel times `2^(levels-1) / sub`, which is the body's own texel up to 128
subdivisions and finer beyond. No coarser far field passes that test, and for a window finer
than 128 subdivisions the body's own does not either. Since the far field now arrives coarse
to fine the question is still open, and is not this note's to answer: what a window may
begin over.

**The far field arrives coarse to fine, made of the body's own texels (row 118,
2026-12-30).** The body's own grid is sampled in a spread order, a pass a level, the coarsest
first: each texel of the pass's level takes the one texel of the body's grid that stands for
it (`pyramid::stands_for`), every sample is that texel's final value and none is taken twice.
When a pass ends its level is shown, each texel the one sample under it and the levels above
it the reducer's means of the samples so far. When the body's level is whole the levels
above are its reduction and nothing shifts again. The size of the shift on the way, declared
(Earth, the mean error of a far field as shown against what its level is when whole, as a
share of the light): 59x29 0.169; 118x59 0.099; 236x118 0.064; 472x236 0.040; 945x472
0.025. One level followed as the passes land (118x59): 0.099, 0.048, 0.020, 0.010, 0.
Declared edge: on a grid that does not halve evenly a level above is the mean of the level
below it, exactly, and not of the body's own level (rule 3 holds level to level). Against the
body's own mean, texels more than the level law's bound off: 472x236: 1,316 of 111,392;
59x29: 185 of 1,711; 29x14: 106 of 406 (docs/46 row 119, to be mended after row 118's
open items). And the class map's far field, shown before the body's data comes, is another
picture than the body's own: 0.057 of the light apart on average (docs/46 row 120).

### 8.11 Where the liquid is: a PROPOSAL, not built (row 118, 2026-12-31)

Asked for by the Claude on Robin's Mac after the descent sheets: at the coast main draws an
irregular shore; the branch draws a straight edge and a blurred rectangle at 10 km, and at
1 km and 100 m its liquid is the colour of ground with no plants. Nothing here is built.

**a. What each source says, and how finely (Earth, read at 53.35 N along 6.20 W to 5.96 W).**

- *The cover* (Copernicus land cover, 100 m fraction layers; the channels whose mixture is
  the body's liquid are its permanent and seasonal water). Finest level held: 1,765 m a
  texel; then 3,530 m, 7,060 m and 21,180 m. **Over the open sea it maps nothing**: along
  the transect its unmapped share is 0.85 to 1.00 and its liquid share 0.00 to 0.17, the
  liquid it does map being the strip the survey reached. So at a sea coast the cover does
  not say where the liquid is; it says where the survey stopped.
- *The heights* (GEBCO 2026, sea floor included, 15 arc seconds at source). Finest level
  held: 1,853 m a texel. With the body's datum for its liquid (the world's definition; 0 m
  here) the rule is: liquid where the level stands above the ground. Along the transect
  the ground is 1 m to 26 m under the level at every point.
- So today's answer at a sea coast is: the cover's small liquid share, plus, under the
  unmapped share, **the name of the texel's centre, all or nothing** (this section's
  "known edges" in 8.10; `dry_of`, `dry_share`). The straight edge and the rectangle at
  10 km are that: whole texels of a coarse level answered by one centre each, then read
  smoothly. [Row 118 named it "the cover's liquid share at coarse texels": corrected, it
  is the unmapped share answered at a centre.]

**b. The rule proposed.** One quantity, the liquid's share of a footprint, with one fine
answer and means above it.

- *The fine answer at a point:* where the cover maps the ground, what the cover says;
  where it does not, whether the liquid's level stands above the ground. As shares of a
  texel at the finest level held: `liquid = cover's liquid share + unmapped share x the
  share of the texel's UNMAPPED part that lies under the level`, the last taken from the
  height field over the texel (its samples, not its centre).
- *Every coarser level is the mean by area of the level beneath*, by the reducer that
  already reduces colour and cover (`Pyramid::coarsen_one`). It is one more mean in the
  cover's means; the place for it exists and holds 0.
- *Where both exist the cover governs*, as decided in 8.10: it sees a lake above the
  datum, which the heights cannot. The heights govern only what the cover does not map.
- *No measured datum is altered:* both sources are read as they are; the share is derived.
- *Body-neutral:* a liquid, named in the body's definition, standing at that body's datum
  level; a body with no such level has no liquid by the heights and nothing changes. Owed
  with it: `cover_ask` finds the liquid by the name "water" in the engine; it should come
  from the body's definition.
- *Between samples (rule 2).* Two designs.
  1. **The height is reconstructed smoothly and the level is met on it** (my choice).
     Where a level is drawn larger than its texels the share of a pixel is read from the
     smooth ground the mesh already has: how far the ground stands from the level, over
     the ground's slope times the pixel's footprint. A shore is then a contour of the
     smooth ground, irregular and sharp at any height of eye, which is what main draws.
     Where the pixel is as large as a texel or larger, the stored mean is read.
  2. **The share itself is read smoothly**, as the colour is. Simpler, one read. From a
     1.85 km field the shore is a 1.85 km blur under an eye at 1 km: the sea would have no
     edge at the two lowest heights.
  I choose 1 because a share is a step of the height, and the mean of a step is not the
  step of a mean: smoothing the share smooths away the shore, smoothing the height keeps
  it. Its risk is the hand-over between the two reads, named under "refute".
- *Contact, footing and where a plant may stand are untouched:* they stay with the
  heights, as decided.

**c. The dry share at 100 m, and a wholly liquid pixel.** The cover's finest texel is
1,765 m and the lower view at 100 m is a few hundred metres across, so the cover gives it
one value: over 440 m south of the eye its liquid share runs 0.083 to 0.045 and its
unmapped share 0.850 to 0.919. The dry share shown is `1 - liquid - unmapped x (1 - dry
by name)`: the mapped dry ground (0.07) plus whatever part of the unmapped share the
names call dry. It read about a quarter in the instrument's frame; I have not reconciled
that figure with these numbers to better than that (the frame was read in display codes).
By the rule a pixel wholly liquid shows the liquid alone: `mix(the liquid's look, the
ground's, dry)` with dry 0, the liquid's own material under this sky, no plants' look and
no ground between. A quarter dry mixes a quarter of the plantless ground's look in, which
is the grey-green.

**d. Predicted, before.** 400 km and 63 km: no change to see (coasts move by less than a
far texel where a centre had answered for a texel). 10 km at the coast: the straight edge,
the step and the rectangle go; the shore is the ground's contour, as main's. 1 km and
100 m at the coast: the liquid side is the liquid's colour to the shore main draws; the
land side keeps its plants. The pasture: no change at any height (no level above its
ground; its mapped lakes as now). Cost: no memory (the mean's place exists); the build
reads heights it already reads; the shader loses sixteen reads of names and gains
arithmetic on the slope it holds. To be measured, not assumed.

**What would refute it.** (1) Any level's stored share more than the device format's
precision from the mean of the level beneath. (2) Design 1's two reads more than the level
law's bound apart in light where a pixel is one texel across, on a coast: then design 2,
or bring it back. (3) A lake the cover maps above the datum lost or counted twice. (4) A
straight edge or a rectangle still in the pairs against main at these five heights. (5)
Any change to a body with no cover or no level (the Moon bit for bit).

**Read before building (2026-12-31), and the proposal does not stand as written.** At
10 km the edge, step and rectangle are in the cover store's own mapped dry share (read on
the CPU, no shader), which reaches one to three kilometres past the heights' shore and
ends in straight runs; the name is sharp and holds none. [So (a)'s last point is wrong:
not a centre's name.] By (b)'s rule, the cover governing where it maps, that share would
still be drawn in the sea: prediction (d) for 10 km is withdrawn. The cover's share of a
texel is a true mean and does not say WHERE in the texel its ground lies; the heights do.
Open, and not mine to choose alone: whether a texel's mapped shares are laid on the side
of the heights' shore the heights call dry. At 100 m the quarter was a display code: the
share is 0.07 to 0.08, the cover's mapped dry share, on both sides of main's shore.

**The straight runs, placed (2026-12-31): they are in the READ.** Over the 10 km frame
the store's answer has no step (0.027 at most between points 33 m apart) and every level
has its whole say; its slope breaks on the finest level's sample lines and nowhere else
(13 lines east, 7 north, each on a sample line to within a grid step). The store reads
straight lines between four samples 1,765 m apart (`cover::Store::level_at`), so one
bright sample is a rectangle with straight sides. Not the source, not the laying of
levels. Rule 2 asks for a smooth read between samples; this one is continuous and not
smooth. NOT MENDED: a smooth read changes every plant's place and every window texel, and
takes sixteen samples where four are taken in the slowest part of the build. Brought to
the Claude on Robin's Mac with that size.

**The rule in its second form (provisional; decided by the Claude on Robin's Mac,
2026-12-31: the heights place the shore, the cover's mapped shares lie on the dry side).**
For a footprint, `h` is the share the heights call dry (the level met on the smooth
ground, design 1). For the cover's texel it lies in, `H` is the mean of `h` over that
texel, and `L`, `D`, `U` the cover's liquid, mapped dry and unmapped shares of it.

- The heights' liquid is shown first, where the heights put it: `1 - h` of the footprint.
- On the dry side the cover's own composition is shown: its mapped dry ground and plants
  in their own proportions, the unmapped ground as now, and the liquid the cover maps
  that the heights have not already placed: `max(0, L - (1 - H))` of the texel, spread
  over `H`, as a share (it has no position; a lake above the level is this).
- Nothing in either source is altered. Each coarser level is the mean of the one beneath.

*a. Where the two disagree* (each texel of the cover's finest level, the heights read at
256 points in it):

| | texels | heights give less dry ground than the cover maps dry | heights dry where the cover maps liquid |
|---|---|---|---|
| this coast, 53.10 to 53.60 N, 6.43 to 5.73 W | 1,472 (78 hold a shore) | 12 (0.8 %), mean 0.11 of a texel, worst 0.29; 7 of them wholly liquid by the heights | 52 (3.5 %), mean 0.08, worst 0.22 |
| one lake (Lough Ree, 53.40 to 53.64 N) | 256 (none holds a shore by the heights) | 0 | 104 (40.6 %), mean 0.47, worst 1.00: the lake |

  *Less:* the picture follows the heights for where the ground is; the cover's kinds keep
  their proportions on what dry ground there is, and the texel shows less mapped ground
  than the cover's mean by the shortfall. DECLARED. *More:* the picture follows the cover:
  its liquid is shown on ground the heights call dry, as a share, soft at the cover's
  1,765 m. DECLARED; a lake's shore is not a contour until its level is known.
- *b. The name.* The heights place the shore everywhere there is a level, and the name no
  longer says where the liquid is at all: `dry_share` by name goes, and a texel's name is
  the grain of its dry part only. Why the heights: the level is the body's own datum and
  the ground is measured against it; the name is a vote over a map of classes at another
  grid, which is why its island is smaller. Body-neutral: any body with a liquid and a
  level; with none, no shore.
- *c. At 100 m.* Today both sides are 0.07 to 0.08 dry. By the rule: 0 on the side the
  heights put under the level; on the land side 1 less the cover's liquid not already
  placed (here none: `L` 0.10 against `1 - H` larger), so the ground and the plants that
  stand on it are shown whole.
- *d. What would refute this form.* (1) A level's stored liquid share more than the
  device format's precision from the mean of the level beneath. (2) The two reads of `h`
  (contour, and stored mean) more than the level law's bound apart in light where a pixel
  is one texel across. (3) Lough Ree lost, or drawn where the cover does not map it. (4)
  A straight run or rectangle left in the pairs against main at the coast. (5) The Moon,
  or any body with no level, changed by a bit. (6) A plant standing where the picture
  shows liquid, or liquid shown under a plant's foot. (7) The shortfall or the excess at
  this coast larger than the table's when counted on the built picture.

**Built (2026-12-31), inside the detail window; the far field declared.**

- *Held:* beside the cover's means every texel holds the share that is dry by the heights
  (1 or 0 at a sample, the mean of those beneath above) and the ground's height over the
  level, metres (`Terra::placed_by_the_heights`). A window sample under the level holds
  none of the cover's ground and is the liquid's colour and name alone; a dry one holds,
  as liquid, only what the cover maps beyond what the heights already put under the
  level in a box the size of the cover's finest texel about it (`dry_by_heights_about`).
- *Shown (`globe.wgsl`, `dry_by_heights`):* where a pixel is as large as a texel, the
  stored mean; where the level is drawn larger than its texels, how far the smooth ground
  stands from the level over how much its height changes across the pixel. Less the
  cover's liquid above the level, as a share of the dry ground. A pixel put under the
  level is lit as the liquid's material. The name is asked only on a body with no cover.
- *DECLARED, the far field:* its texel (21 km on Earth) is coarser than any height sample
  held whole (30 km), so the heights cannot place a shore inside it. It keeps the cover's
  own mean, and the heights' share (one sample a texel) answers for what the cover does
  not map, where the name did. Beyond the window the heights' shore is therefore not
  drawn: from 1 km, 3,910 of 36,933 far pixels are on the other side of a half from the
  heights; from 100 m, 466 of 16,474.
- *DECLARED:* at a pixel part liquid and as large as a texel, the liquid's part is drawn
  with the texel's mean colour, which holds the dry part's colour too (as before).
- *Measured:* from 10 km the shore drawn and the heights' shore are 983 pixels each, none
  without the other within 4; no dry ground under the level; inside the window the same
  from 1 km and 100 m; no plant in the liquid. The Moon's frames at five heights are the
  same to the bit before and after.

**The hand-over between the two reads (2026-12-31).** The height held beside the share
is the one whose sign the surface rule reads: the lower of the measured ground and the
ground with its relief, over the level. The ground the eye meets was held at first; relief
is not laid under a liquid, so that height steps at the shore and its zero, read smoothly,
lay beside the wet sample (the contour 0.078 drier than the samples over the shore's
texels). With the rule's own height the two means are 0.019 apart, and texel by texel the
stored share is 0.098, 0.048, 0.022, 0.009 from the mean drawn beneath it at the finest
level and the three above. A finest texel still holds its sample's yes or no. Storing the
contour's own share there needs the neighbours' heights at sampling time and is not built.
A far texel's share is how much of its own ground is dry (twenty-five points), asked
where the cover maps part of the texel and not the rest.

### 8.9 The next body branch: what is still Earth's (found 2026-12-24, docs/74 §12)

Decided for AFTER the relief branch merges. The rule for each: the body's own quantity,
and Earth unchanged to rounding wherever the law is the same law. What each would move
on Earth is stated so it can be checked when done; none is measured yet.

| What | Today | By the rule | Would move on Earth |
|---|---|---|---|
| Rayleigh depth (`atmosphere::rayleigh_tau`) | `0.0088·(P/P₀)`, a fit for Earth's air under Earth's gravity | from the column's mass `M/(4πR²)` against the fit's own column (101,325 Pa under 9.80665 m/s²) | by the ratio of Earth's surface gravity from its matter to 9.80665 (a fraction of a percent of the depth); to be measured |
| A world that declares no atmosphere mass | Earth's pressure | no air | nothing: every shipped world declares a mass |
| The Sun's direction (`orbit::solar_direction_earth_fixed`), the stars' turning (`sky::gmst_rad`) | Earth's orbit, tilt and day on every body | the body's own orbit and rotation from its world | nothing if Earth's world states what the code now assumes |
| The season (`solar::senescence_fraction`) | Earth's tilt and year | the body's | as above |
| The air's temperature (`AIR_TEMP_K`, `AirColumn::of_body`) | 288 K | the body's, declared or derived | nothing if Earth's is declared as 288 K |
| Gravity of a body the engine has no definition for | Earth's matter at the declared radius | no such fallback: a body states its matter | nothing |
| Shared physics and the other scene, unexamined | `gravity: 9.81` (`lib.rs`), `matter.rs`, `pile.rs` (9.81), `solar.rs` (a day of insolation), `flight.rs`, `ballistics.rs` (288 K), 86,164 s | to be read first | unknown |

101,325 Pa as a divisor is the standard atmosphere, a unit, and stays.

