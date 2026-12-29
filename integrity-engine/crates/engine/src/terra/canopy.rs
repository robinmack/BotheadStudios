//! **Plants too small to be drawn one by one, as what a patch of them shows** (docs/73 §2b rung
//! 3, §8 rule 3; docs/46 row 118).
//!
//! Beyond the angle at which a plant stops being geometry it is its share of the ground's mean,
//! and that mean has to be the integral of the plants it stands for: how much of the ground they
//! hide from where the eye is, and what light comes off the parts of them the eye can see. Neither
//! is a property of one plant. Crowns overlap, a tall plant hides the ground behind it from a
//! slanting eye, and a neighbour hides a trunk. So the integral is taken of what is actually
//! placed: a patch of the kind's own lattice, with the scatter's own jitter, size and occupancy
//! (`flora::Scatter`), drawn here the way the device draws it and counted.
//!
//! This is the renderer's arithmetic about light (docs/68). It moves no matter and nothing
//! interacts with it.

use crate::mesher::Mesh;
use crate::terra::flora::cell_unit;
use glam::DVec3;

/// The cover fractions a kind's look is worked out at; between them it is read by a straight
/// line. At the first there is one plant alone, which is the limit of a thin stand.
pub const SHARES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// Cells of the lattice along one side of the patch, and ground samples along one cell. The
/// patch repeats: what leaves one side enters the other, so a slanting eye's long occlusions
/// are counted.
const CELLS: i64 = 12;
const SAMPLES_A_CELL: usize = 8;

/// ★ **THE LINES OF SIGHT A KIND'S LOOK IS HELD AT** (docs/46 row 118, 2026-12-28; decided
/// by the Claude on Robin's Mac; degrees from straight down), by [`AZIMUTHS`] bearings
/// from the Sun's, even over the half turn (the other half is its mirror image: a stand's
/// plants are turned at random). Between two the look is read by straight lines in the
/// tangent ([`read_between`]).
///
/// DERIVED, not chosen, by the criterion that gave [`SUN_HEIGHTS_DEG`]: the fewest lines,
/// each the farthest from the last, at which the read between two is within what one
/// counted patch differs from the next ([`patch_to_patch`]) of the count made along the
/// line itself, over every kind the table holds, for what a stand hides (the plant alone
/// and every cover) and for its light (its colour, and its direct light under four Suns
/// from three bearings, a look counting as no less than a level sheet of its own colour).
/// The test `the_lines_of_sight_are_the_fewest_that_hold_every_look` finds them again.
/// (There were nine, even to 78.5 degrees with the first step cut in three, and the table
/// held past the last: an eye at standing height looks along 75 to 88 degrees, where a
/// quarter cover of grass hides 0.94 to 1.00 of its ground and the table said 0.71.)
///
/// ★ THE LAST LINE, AND THE HORIZON. A line stays inside a stand for the stand's height
/// times the tangent of its angle, and the patch repeats, so the count along any line
/// short of the horizon is finite work, growing as that tangent (a line at 89 degrees is
/// some twenty times the work of one straight down). Along the horizon itself a line
/// never leaves the stand and a stand of any cover hides all its ground: that is reasoned,
/// not counted. Counted at 89 degrees, a quarter cover of every kind already hides 1.0000
/// of its ground, so there the count has reached that limit for every cover the table
/// holds, and from there to the horizon the table is held ([`Counting`] turns a flatter
/// line up to it). DECLARED, what that leaves out: a plant alone hides ground without
/// limit as the line flattens, so a stand thinner than a quarter cover is under-read in
/// that last degree; and the light is held as counted at 89.
pub const ZENITHS_DEG: [f64; 14] = [
    0.0, 9.0, 15.0, 23.0, 30.0, 41.0, 52.0, 63.0, 73.0, 80.0, 84.0, 87.0, 88.0, 89.0,
];

/// ★ **THE COUNT STANDS ON THE KIND'S FINEST MESH** (docs/46 row 118, 2026-12-28; decided
/// by the Claude on Robin's Mac): the rung of the ladder (`flora::rung_cut`) a kind's stand
/// is counted on. The finest is the thing itself, and every coarser level answers to it.
/// (It was the coarsest, and a stand of the oak's coarsest rung hides 3 to 7 points more
/// of its ground from a slant than the oak it stands for.) One rule for every kind: a kind
/// with one mesh at every rung is counted on that.
pub const COUNT_RUNG: usize = 0;

/// How many lines of sight the table holds.
pub const ZENITHS: usize = ZENITHS_DEG.len();

/// The table's `zi`-th angle from straight down, radians.
pub fn table_zenith(zi: usize) -> f64 {
    ZENITHS_DEG[zi].to_radians()
}
pub const AZIMUTHS: usize = 7;

/// The line of sight furthest from straight down the table holds, radians.
pub fn widest_zenith() -> f64 {
    table_zenith(ZENITHS - 1)
}

/// ★ **The eye heights inside a stand at which what it hides is held**, as shares of the
/// stand's top, between the ground (nothing hidden) and the top (the whole stand's). DERIVED
/// (`the_eye_heights_are_the_fewest_that_hold_every_look`): the fewest between which the read
/// ([`hidden_from`]) is within [`patch_to_patch`] of the ground, in points of it, of the
/// count at every eightieth of the top. `globe.wgsl` holds the same.
pub const EYE_SHARES: [f64; 12] = [
    0.05, 0.075, 0.0875, 0.1, 0.125, 0.1625, 0.1875, 0.225, 0.2625, 0.3875, 0.55, 0.8375,
];

/// ★ **What a stand hides from an eye inside it** (docs/46 row 118, 2026-12-28; decided by
/// the Claude on Robin's Mac): the share of its ground hidden at cover `share` from an eye
/// at `eye` of the stand's top (one or more: above it). A line of sight meets only the
/// slab between the ground and the eye. `whole` is hidden a unit of cover at each of
/// [`SHARES`] from above; `under[i]` the same from an eye at `EYE_SHARES[i]`. Between two
/// heights held each cover is read straight in `-ln(1 - hidden)` a unit of cover, the
/// cover axis's own coordinate ([`hidden_at`]): what a slab adds to it goes with the
/// length of the line inside the slab. The plant alone is read straight.
pub fn hidden_from(
    whole: [f64; SHARES.len()],
    under: &[[f64; SHARES.len()]],
    eye: f64,
    share: f64,
) -> f64 {
    if eye >= 1.0 {
        return hidden_at(whole, share);
    }
    let eye = eye.max(0.0);
    let knot = |i: usize| match i {
        0 => (0.0, [0.0; SHARES.len()]),
        i if i > EYE_SHARES.len() => (1.0, whole),
        i => (EYE_SHARES[i - 1], under[i - 1]),
    };
    let i = (0..=EYE_SHARES.len())
        .rev()
        .find(|&i| knot(i).0 <= eye)
        .unwrap_or(0);
    let ((from, a), (to, b)) = (knot(i), knot(i + 1));
    let w = (eye - from) / (to - from);
    let mut between = [0.0; SHARES.len()];
    for (si, out) in between.iter_mut().enumerate() {
        let s = SHARES[si];
        *out = if s > 0.0 {
            let depth = |h: f64| -(1.0 - s * h).max(open_floor()).ln() / s;
            let d = depth(a[si]) + (depth(b[si]) - depth(a[si])) * w;
            (1.0 - (-s * d).exp()) / s
        } else {
            a[si] + (b[si] - a[si]) * w
        };
    }
    hidden_at(between, share)
}

/// The least share of a patch's ground the count can call open: one of its samples. A cover
/// that leaves less than this open reads as hiding all of it ([`hidden_at`]).
pub fn open_floor() -> f64 {
    1.0 / ((CELLS as usize * SAMPLES_A_CELL) as f64).powi(2)
}

/// ★ **What a stand hides at a cover between two the table holds** (docs/46 row 118,
/// 2026-12-28; decided by the Claude on Robin's Mac): the share of its ground hidden at
/// cover `share`, from the hidden-per-share counted at each of [`SHARES`] along one line.
/// Read straight between two covers NOT in what is hidden but in `-ln(1 - hidden)` a unit
/// of cover: plants that stand independently of one another leave open the product of
/// what each leaves open, so that quantity is what adds as plants are added. It is a
/// coordinate for reading between counted points, not a law: at each cover held the read
/// is the count. (Read straight in what is hidden, a thin stand at 84 to 87 degrees was
/// taken to hide 3 to 28 points more than it does: each plant alone hides 9 to 50 times
/// its own ground there, and the straight read lets none hide another.) `globe.wgsl`
/// reads the same way.
pub fn hidden_at(per_share: [f64; SHARES.len()], share: f64) -> f64 {
    let share = share.clamp(0.0, 1.0);
    let i = (0..SHARES.len() - 1)
        .rev()
        .find(|&i| SHARES[i] <= share)
        .unwrap_or(0);
    // `-ln(open)` a unit of cover at a cover held; at none, a plant alone: what it hides.
    let depth = |i: usize| {
        if SHARES[i] <= 0.0 {
            per_share[i]
        } else {
            -(1.0 - SHARES[i] * per_share[i]).max(open_floor()).ln() / SHARES[i]
        }
    };
    let w = (share - SHARES[i]) / (SHARES[i + 1] - SHARES[i]);
    1.0 - (-share * (depth(i) + (depth(i + 1) - depth(i)) * w)).exp()
}

/// ★ **Where between two of the table's lines an angle from the vertical is read** (docs/46
/// row 118, decided 2026-12-26): the line below it and how far toward the next, by the
/// TANGENT of the angle. A plant alone hides the ground under its crown and the ground
/// behind its side, and the second goes as the tangent, so a lone plant's counted figures
/// lie on a straight line in it; no constant is chosen. `globe.wgsl` reads the same way.
pub fn read_between(zenith: f64) -> (usize, f64) {
    let z = zenith.clamp(0.0, widest_zenith());
    let zi = (0..ZENITHS - 1)
        .rev()
        .find(|&i| table_zenith(i) <= z)
        .unwrap_or(0);
    let (a, b) = (table_zenith(zi).tan(), table_zenith(zi + 1).tan());
    (zi, ((z.tan() - a) / (b - a)).clamp(0.0, 1.0))
}

/// The table's line of sight `(zi, ai)`: a unit vector from the eye toward the ground, in the
/// stand's Sun axes (`x` along the ground toward the Sun, `y` up). Bearing 0 looks toward the
/// Sun's side of the sky, the last looks away from it.
pub fn table_toward(zi: usize, ai: usize) -> DVec3 {
    let z = table_zenith(zi);
    let a = std::f64::consts::PI * ai as f64 / (AZIMUTHS - 1) as f64;
    DVec3::new(z.sin() * a.cos(), -z.cos(), z.sin() * a.sin())
}

/// The bearing a kind is counted along, from the lattice's rows: half-way between a row and
/// a diagonal ([`Seen::look`]).
pub const COUNT_BEARING: f64 = std::f64::consts::FRAC_PI_8;

/// The line of sight a kind is counted along for the table's `zi`-th angle from straight
/// down ([`Seen::look`] turns it to any bearing).
pub fn count_toward(zi: usize) -> DVec3 {
    let z = table_zenith(zi);
    DVec3::new(
        z.sin() * COUNT_BEARING.cos(),
        -z.cos(),
        z.sin() * COUNT_BEARING.sin(),
    )
}

/// The table's bearing `ai` from the Sun's, radians.
pub fn table_bearing(ai: usize) -> f64 {
    std::f64::consts::PI * ai as f64 / (AZIMUTHS - 1) as f64
}

/// What a patch of one kind shows at one cover fraction, along one line of sight, under a
/// Sun at one height. Everything about the light that can change from frame to frame (how
/// bright the Sun is, what the sky sends) is left out of it and multiplied in when it is
/// read: the sky's light on a surface is a straight-line function of its normal
/// (`atmosphere::SkyLight`), so the mean of colour and of colour × normal over the seen
/// surface is all a sky needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The share of the ground hidden by the plants, over the share of it their crowns stand
    /// on: 1 for crowns that do not overlap seen from straight above, more from a slant, less
    /// where they overlap.
    pub hidden_per_share: f64,
    /// The mean over the plant surface the eye sees of `colour × max(n·sun, 0)`.
    pub direct: [f64; 3],
    /// The mean of its colour.
    pub colour: [f64; 3],
    /// The mean of its colour × its normal: by band, then by axis (the Sun axes).
    pub colour_normal: [[f64; 3]; 3],
}

impl Look {
    /// The mean light off the seen surface: the device's own surface arithmetic,
    /// `colour × (max(n·sun, 0)·gain + ambient + gradient·n)`, with the sky's `gradient` (by
    /// band) in the Sun axes. ★ DECLARED: the device clamps the sky's term at nothing for
    /// each normal; here it is clamped for the mean, which is the same wherever no normal
    /// sees a sky darker than nothing.
    pub fn radiance(&self, gain: f64, ambient: [f64; 3], gradient: [[f64; 3]; 3]) -> [f64; 3] {
        [0, 1, 2].map(|b| {
            let sky = self.colour[b] * ambient[b]
                + (0..3)
                    .map(|a| self.colour_normal[b][a] * gradient[b][a])
                    .sum::<f64>();
            self.direct[b] * gain + sky.max(0.0)
        })
    }
}

/// What one plant shows over one sample of the ground.
#[derive(Clone, Copy)]
struct Shown {
    plant: u32,
    near: f64,
    /// The lowest of the plant's surface over this sample (m over the ground).
    low: f64,
    direct: [f64; 3],
    colour: [f64; 3],
    /// Its colour at the season's other end ([`Counting::advance_both`]).
    other: [f64; 3],
    normal: DVec3,
}

/// **A kind's look at each of [`SHARES`], being counted** — a plant at a time, so that a
/// frame can do a little of it ([`Counting::advance`]).
///
/// ★ ONE DRAWING SERVES EVERY COVER FRACTION, EXACTLY. A cell holds a plant with probability
/// `s`, each cell on its own (`flora::Scatter`: the cell's own number against the cover). So
/// a plant is drawn in EVERY cell, and each ground sample keeps which plants lie over it,
/// nearest the eye first. With `k` plants over a sample it is hidden with probability
/// `1 − (1−s)^k`, and it shows the `j`-th nearest with probability `s(1−s)^j`: the mean over
/// every way the cells could be filled, with no way drawn at random. (Measured before this:
/// one random filling of a 6 × 6 patch gave the hidden share to 3–7% from draw to draw, which
/// was the whole of the gate's residual.) What is left to chance is where each plant stands
/// in its cell, its size and its turn, over [`CELLS`]² plants.
pub struct Counting {
    v: DVec3,
    sun: DVec3,
    cell_m: f64,
    first: (i64, i64),
    /// The plant being counted and the triangle of it to count next.
    next: i64,
    next_tri: usize,
    over: Vec<Vec<Shown>>,
    /// Samples summed so far, and the sums at each of [`SHARES`]: hidden, direct, colour,
    /// colour × normal.
    summed: usize,
    sums: [Sums; SHARES.len()],
    /// The same sums with every plant in its colour at the season's other end
    /// ([`Counting::advance_both`]): hidden, colour, colour × normal and the facings.
    other: Box<[Sums; SHARES.len()]>,
    /// Patches counted whole so far, and the Sun's light on each one's seen surface under
    /// each of [`probe_suns`] (see [`Counting::sure`]).
    patches: usize,
    lights: Vec<[f64; PROBES]>,
    /// The sums as they stood before this patch.
    before: Box<Sums>,
    /// Only what stands no higher than this over the ground is counted (m; infinite: all of
    /// it). An eye inside a stand looks along lines that never rise above the eye, so they
    /// meet only the part of the stand below it ([`Counting::below`]).
    below: f64,
    /// ★ What the stand hides FROM AN EYE INSIDE IT ([`Seen::hidden_under`]): the eye
    /// heights asked, as shares of the stand's top; the top (m; the kind's mesh at the
    /// scatter's largest size, known at the first plant); and the samples hidden from each
    /// height at each of [`SHARES`], summed as `sums.hidden` is.
    under_at: Vec<f64>,
    top_m: f64,
    under: Vec<[f64; SHARES.len()]>,
}

/// The largest a plant of a stand is, over its kind's mesh: the scatter's sizes run from
/// 0.75 to this (`flora::Scatter`; the count stands its plants the same way).
pub const SIZE_MOST: f64 = 1.25;

/// The Suns a count tries its patches under, to learn how much of its answer is chance: the
/// heights the stand's response is kept at above its own plane ([`beam_height`]), at eight
/// bearings each.
const PROBE_BEARINGS: usize = 8;
const PROBES: usize = (BEAM_HEIGHTS / 2) * PROBE_BEARINGS;

fn probe_sun(i: usize) -> DVec3 {
    let height = beam_height(BEAM_HEIGHTS / 2 + 1 + i / PROBE_BEARINGS);
    let around = (i % PROBE_BEARINGS) as f64 / PROBE_BEARINGS as f64 * std::f64::consts::TAU;
    DVec3::new(
        height.cos() * around.cos(),
        height.sin(),
        height.cos() * around.sin(),
    )
}

#[derive(Clone, Copy)]
struct Sums {
    hidden: f64,
    direct: [f64; 3],
    colour: [f64; 3],
    cn: [[f64; 3]; 3],
    facing: [Facing; FACINGS],
}

impl Default for Sums {
    fn default() -> Self {
        Self {
            hidden: 0.0,
            direct: [0.0; 3],
            colour: [0.0; 3],
            cn: [[0.0; 3]; 3],
            facing: [Facing::default(); FACINGS],
        }
    }
}

/// The seen surface is also kept by which way it faces, so that a Sun anywhere can light it
/// later ([`Seen::look`]) without a recount: [`FACING_RINGS`] bands of the angle from up by
/// [`FACING_SECTORS`] of bearing.
pub const FACING_RINGS: usize = 8;
pub const FACING_SECTORS: usize = 16;
pub const FACINGS: usize = FACING_RINGS * FACING_SECTORS;

/// The seen surface that faces one way: its colour summed, and its normals summed by how
/// much colour each carries (so the band's own mean normal lights it, not its middle).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Facing {
    pub colour: [f64; 3],
    pub normal: DVec3,
}

/// How far the light on a band of facings may be from the light on its surfaces one by one,
/// as a share of the brightest: the cosine of half a band's diagonal short of one.
pub fn facing_light_bound() -> f64 {
    let half = std::f64::consts::PI / FACING_RINGS as f64 / 2.0;
    1.0 - (half * std::f64::consts::SQRT_2).cos()
}

fn facing_of(n: DVec3) -> usize {
    let ring = ((n.y.clamp(-1.0, 1.0).acos() / std::f64::consts::PI * FACING_RINGS as f64)
        as usize)
        .min(FACING_RINGS - 1);
    let sector =
        (((n.z.atan2(n.x) / std::f64::consts::TAU).rem_euclid(1.0) * FACING_SECTORS as f64)
            as usize)
            .min(FACING_SECTORS - 1);
    ring * FACING_SECTORS + sector
}

/// **What a patch of one kind shows at one cover fraction along one line of sight, under no
/// light yet**: the count's own axes (`y` up; the eye looks toward the ground along the
/// count's `toward_ground`).
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub hidden_per_share: f64,
    /// ★ The same from an eye INSIDE the stand, at each of [`EYE_SHARES`] of the stand's
    /// top: what the slab between the ground and the eye hides, over the ground stood on.
    /// From the ground it is nothing and from the top it is `hidden_per_share`. Only the
    /// hiding is held by eye height: the seen surface's colour and light are the whole
    /// stand's (DECLARED, docs/46 row 118).
    pub hidden_under: Vec<f64>,
    /// The stand's top (m): the kind's mesh at the scatter's largest size.
    pub top_m: f64,
    /// The mean colour of the seen surface, and of its colour × normal (by band, by axis).
    pub colour: [f64; 3],
    pub colour_normal: [[f64; 3]; 3],
    /// The same surface by which way it faces; the colours sum to `colour`.
    pub facing: Vec<Facing>,
}

impl Seen {
    /// The [`Look`] from bearing `bearing` under a Sun toward `sun`, both in the axes the
    /// look is read in (`y` up; the bearing is the angle from `x` to the way the eye looks
    /// along the ground). The count was made looking along [`COUNT_BEARING`]; a stand's
    /// plants are turned at random, so from any other bearing it shows the same surface
    /// turned with the eye. ★ DECLARED: the lattice the plants stand on is not turned at
    /// random; what it hides from a slant differs by bearing by a few parts in a hundred
    /// (measured: a grass tuft 31° off straight down, 2.5% between along a row and 30° off
    /// it). The count is made half-way between a row and a diagonal.
    pub fn look(&self, sun: DVec3, bearing: f64) -> Look {
        let (sin, cos) = (bearing - COUNT_BEARING).sin_cos();
        let turn = |v: [f64; 3]| [v[0] * cos - v[2] * sin, v[1], v[0] * sin + v[2] * cos];
        // The Sun in the count's axes: turned back.
        let sun = DVec3::new(sun.x * cos + sun.z * sin, sun.y, -sun.x * sin + sun.z * cos);
        let mut direct = [0.0; 3];
        for f in &self.facing {
            let lit = f.normal.normalize_or_zero().dot(sun).max(0.0);
            for b in 0..3 {
                direct[b] += f.colour[b] * lit;
            }
        }
        Look {
            hidden_per_share: self.hidden_per_share,
            direct,
            colour: self.colour,
            colour_normal: self.colour_normal.map(turn),
        }
    }
}

/// ★ **THE SUN HEIGHTS A LOOK'S DIRECT LIGHT IS HELD AT** (docs/46 row 118, 2026-12-26;
/// degrees above the place's horizon). A look was lit for one Sun, the eye's; a far place
/// under another Sun has another light, so the Sun's height is a dimension of what the
/// device holds, and each pixel reads between the two heights either side of its own.
/// Only the direct light turns on the Sun ([`Look::direct`]); under the horizon there is
/// none.
///
/// DERIVED, not chosen: the fewest heights, each the farthest from the last, at which the
/// read between two (even in the angle) is within what one counted patch differs from the
/// next ([`patch_to_patch`]) of the look lit exactly, over every line of the table (every
/// kind, line of sight, cover and bearing), a look counting as no less than what a level
/// sheet of its own mean colour sends under that Sun. (Held to a dark look's own light
/// the heights chased lines that see nothing but unlit sides: 24 of them.) They were seven
/// (0, 7.3, 22.9, 46.0, 70.9, 89.8, 90) while the lines of sight stopped at 78.5 degrees and
/// the count stood on the coarsest rung; the flat lines ask for an eighth. The test
/// `the_sun_heights_are_the_fewest_that_hold_every_look` finds them again from the count.
pub const SUN_HEIGHTS_DEG: [f64; 8] = [0.0, 3.4, 12.1, 20.0, 32.8, 57.6, 82.5, 90.0];

/// A look's direct light under a Sun `height` radians up, read between the heights held:
/// `(the lower height's index, how far to the next)`.
pub fn sun_height_read(height: f64) -> (usize, f64) {
    let deg = height.to_degrees().clamp(0.0, 90.0);
    let i = SUN_HEIGHTS_DEG
        .windows(2)
        .position(|w| deg <= w[1])
        .unwrap_or(SUN_HEIGHTS_DEG.len() - 2);
    (
        i,
        (deg - SUN_HEIGHTS_DEG[i]) / (SUN_HEIGHTS_DEG[i + 1] - SUN_HEIGHTS_DEG[i]),
    )
}

/// ★ **A STAND ON A SLOPE IS LIT AS THE SAME STAND ON LEVEL GROUND UNDER A SUN AT THE HEIGHT
/// THE SLOPE SEES IT** (docs/73 §2b, docs/46 row 118; decided by the Claude on Robin's Mac
/// under her delegation, 2026-12-25). The Sun's light on what stands on a slope, as geometry
/// or as its mean, is its light on level ground times
/// `response(height the slope sees) / response(height level ground sees)`, of the stand's own
/// count from straight above: one factor for the instance and for the mean, so the two agree
/// on a slope as they do on the level. The response is held at these heights above the
/// ground's own plane, even in angle from straight below to straight above, and read by
/// straight lines between.
///
/// ★ DECLARED, what this leaves out: a plant stands vertical whatever the slope, so a tilted
/// stand is not the level stand under a moved Sun; and one plant's shadow on its neighbour
/// is counted on no ground, level or sloping. Neither is hidden: a slope that faces away
/// from the Sun is dimmer by what the count says of a Sun below the stand's plane, not dark.
pub const BEAM_HEIGHTS: usize = 13;

/// The `i`-th Sun height the slope table holds (rad above the ground's plane).
pub fn beam_height(i: usize) -> f64 {
    -std::f64::consts::FRAC_PI_2 + i as f64 * std::f64::consts::PI / (BEAM_HEIGHTS - 1) as f64
}

impl Seen {
    /// The Sun's light off the seen surface, over the bands, under a Sun `height` rad above
    /// the ground's plane ([`BEAM_HEIGHTS`]).
    pub fn response(&self, height: f64) -> f64 {
        let sun = DVec3::new(height.cos(), height.sin(), 0.0);
        self.look(sun, COUNT_BEARING).direct.iter().sum()
    }
}

impl Counting {
    /// A count along `toward_ground` (a unit vector from the eye to the ground, in the
    /// plant's own axes: `y` up) of a stand whose lattice spacing is `cell_m` (the square
    /// root of the kind's crown area), under a Sun toward `sun` (the same axes).
    pub fn new(toward_ground: DVec3, cell_m: f64, sun: DVec3) -> Self {
        Self::from(toward_ground, cell_m, sun, (0, 0))
    }

    /// [`Counting::new`] of the patch whose first cell is `first` of the lattice: other
    /// plants of the same stand.
    fn from(toward_ground: DVec3, cell_m: f64, sun: DVec3, first: (i64, i64)) -> Self {
        // A line flatter than the table's last is counted along the last ([`ZENITHS_DEG`]).
        let mut v = toward_ground.normalize_or(DVec3::NEG_Y);
        let lowest = widest_zenith().cos();
        if v.y > -lowest {
            let flat = DVec3::new(v.x, 0.0, v.z).normalize_or_zero();
            v = flat * (1.0 - lowest * lowest).sqrt() - DVec3::Y * lowest;
        }
        let side = CELLS as usize * SAMPLES_A_CELL;
        Self {
            v,
            sun: sun.normalize_or(DVec3::Y),
            cell_m,
            first,
            next: 0,
            next_tri: 0,
            over: Self::lists(Vec::new(), side * side),
            summed: 0,
            sums: [Sums::default(); SHARES.len()],
            other: Box::new([Sums::default(); SHARES.len()]),
            patches: 0,
            lights: Vec::new(),
            before: Box::default(),
            below: f64::INFINITY,
            under_at: EYE_SHARES.to_vec(),
            top_m: 0.0,
            under: vec![[0.0; SHARES.len()]; EYE_SHARES.len()],
        }
    }

    /// The same count of the slab of the stand between the ground and `height_m` over it:
    /// what an eye at that height, inside the stand, can have in its line of sight.
    pub fn below(mut self, height_m: f64) -> Self {
        self.below = height_m;
        self
    }

    /// The same count, asked what the stand hides from these eye heights (shares of the
    /// stand's top) in place of [`EYE_SHARES`]: a derivation's finer look.
    pub fn under_each(mut self, shares_of_top: Vec<f64>) -> Self {
        self.under = vec![[0.0; SHARES.len()]; shares_of_top.len()];
        self.under_at = shares_of_top;
        self
    }

    /// The stand's top (m): its kind's mesh at the scatter's largest size. Known once a
    /// plant has been counted.
    pub fn top_m(&self) -> f64 {
        self.top_m
    }

    /// `side²` empty lists, made of `kept`'s where it has them: their room is kept.
    fn lists(mut kept: Vec<Vec<Shown>>, n: usize) -> Vec<Vec<Shown>> {
        for here in &mut kept {
            here.clear();
        }
        kept.resize(n, Vec::new());
        kept
    }

    /// ★ **THE NEXT LINE IS COUNTED IN THE SAME ROOM** (docs/46 row 118, 2026-12-26). A
    /// count keeps a list for each of its samples; letting a count go gave back nine
    /// thousand of them in one piece of work, 2 to 4 ms in a browser on a 2 ms slice, at
    /// the end of every line. Begun again, the count is as [`Counting::new`] in every
    /// answer and gives nothing back.
    pub fn begin_again(&mut self, toward_ground: DVec3, cell_m: f64, sun: DVec3) {
        let kept = std::mem::take(&mut self.over);
        let mut fresh = Self::from(toward_ground, cell_m, sun, (0, 0));
        fresh.over = Self::lists(kept, fresh.over.len());
        *self = fresh;
    }

    /// Whether there is counting or summing still to do.
    pub fn pending(&self) -> bool {
        self.next < CELLS * CELLS || self.summed < self.over.len()
    }

    /// ★ **A MEAN IS COUNTED UNTIL IT IS AS SURE AS A ROUND PLANT'S** (docs/46 row 118,
    /// 2026-12-26). One patch stands for the stand in what it hides, because what is left to
    /// chance there is each plant's size ([`patch_to_patch`]). It does not in the Sun's light
    /// on a plant that is not round: a tuft's blades face their own ways, and one patch of
    /// 144 tufts was measured 2.9 to 5.8 % (one standard deviation) from another under a low
    /// Sun, where an oak's was 0.4 to 1.2 %. The picture holds the whole stand, so the mean
    /// was one draw of that against it: the grass stand as plants and as its mean were 5.7
    /// and 6.7 % apart.
    ///
    /// So a count goes on, patch after patch of the same lattice, until the standard error
    /// of the Sun's light on what it has seen, measured between its own patches under
    /// [`probe_sun`]s, is no more than [`patch_to_patch`]: what a kind whose plants differ
    /// only in size is left with after one. Any plant on any body; a round one is sure on
    /// the two patches a spread can first be measured on.
    fn sure(&self) -> bool {
        let n = self.lights.len();
        if n < 2 {
            return false;
        }
        // The spread between patches as a share of the mean, pooled over the probe Suns
        // (they are the same question asked from other sides).
        let (mut sum, mut of) = (0.0, 0);
        for j in 0..PROBES {
            let mean = self.lights.iter().map(|l| l[j]).sum::<f64>() / n as f64;
            if mean <= 0.0 {
                continue;
            }
            let var = self
                .lights
                .iter()
                .map(|l| (l[j] - mean).powi(2))
                .sum::<f64>()
                / (n - 1) as f64;
            sum += var / (mean * mean);
            of += 1;
        }
        // A spread measured on `n` patches is itself a draw, sure to one part in
        // `√(2(n − 1))`: the error is held under the bound with two of those to spare, or a
        // pair of patches that happen to agree would end the count (measured: four tuft
        // counts in twelve stopped at two patches).
        let unsure = 1.0 + 2.0 / (2.0 * (n - 1) as f64).sqrt();
        of == 0 || (sum / of as f64 / n as f64).sqrt() * unsure <= patch_to_patch()
    }

    /// How many patches the count took (see [`Counting::sure`]).
    pub fn patches(&self) -> usize {
        self.patches
    }

    /// A patch is counted and summed: note the Sun's light on it alone, and go on to the
    /// next patch of the lattice unless the mean is sure.
    fn patch_done(&mut self) {
        let (now, was) = (&self.sums[SHARES.len() / 2], &*self.before);
        let hidden = (now.hidden - was.hidden).max(1e-300);
        let mut lights = [0.0; PROBES];
        for (j, light) in lights.iter_mut().enumerate() {
            let sun = probe_sun(j);
            for (f, w) in now.facing.iter().zip(&was.facing) {
                let colour: f64 = (0..3).map(|b| f.colour[b] - w.colour[b]).sum();
                let lit = (f.normal - w.normal).normalize_or_zero().dot(sun).max(0.0);
                *light += colour * lit / hidden;
            }
        }
        self.lights.push(lights);
        self.patches += 1;
        if !self.sure() {
            *self.before = self.sums[SHARES.len() / 2];
            self.first.0 += CELLS;
            self.next = 0;
            self.next_tri = 0;
            self.summed = 0;
            for here in &mut self.over {
                here.clear();
            }
        }
    }

    /// Do up to `steps` more of the count: a step is one triangle of one plant of the patch
    /// (`mesh` is the kind's mesh about its foot, stood where the scatter stands it), or,
    /// once every plant is counted, one sample of the ground summed. Answers whether any is
    /// left.
    pub fn advance(&mut self, mesh: &Mesh, steps: usize) -> bool {
        self.advance_both(mesh, mesh, steps)
    }

    /// ★ **ONE COUNT, BOTH ENDS OF THE SEASON** (docs/46 row 118, 2026-12-26).
    /// [`advance`](Self::advance) with the same plant in two colours: `mesh` as it is at one
    /// end of its season and `other`, the same triangles, as it is at the other end
    /// ([`seen_other`](Self::seen_other)). What hides what is one question for both.
    ///
    /// A material part-way turned reflects the straight mix of its two measured spectra
    /// (`Material::albedo_when_turned`), and a look is a sum of colours each times its own
    /// geometry, so a stand part-way turned looks the straight mix of the two ends' looks
    /// (`a_stand_part_way_turned_is_the_mix_of_its_two_ends`). A far place then has its own
    /// season's look from a count that knows no date.
    pub fn advance_both(&mut self, mesh: &Mesh, other: &Mesh, steps: usize) -> bool {
        assert_eq!(mesh.indices.len(), other.indices.len());
        let (v, cell_m, first) = (self.v, self.cell_m, self.first);
        let side = CELLS as usize * SAMPLES_A_CELL;
        let per_m = SAMPLES_A_CELL as f64 / cell_m;
        // Where a point is seen on the ground: along the line of sight to `y = 0`.
        let fall = |p: DVec3| {
            let t = p.y / -v.y;
            ((p.x + v.x * t) * per_m, (p.z + v.z * t) * per_m)
        };
        let tris = mesh.indices.len() / 3;
        let mut left = steps;
        if self.top_m <= 0.0 {
            self.top_m = mesh
                .vertices
                .iter()
                .map(|v| v.pos[1] as f64)
                .fold(0.0, f64::max)
                * SIZE_MOST;
        }
        while left > 0 && self.next < CELLS * CELLS {
            if self.next_tri >= tris {
                self.next += 1;
                self.next_tri = 0;
                continue;
            }
            let (cx, cz) = (first.0 + self.next % CELLS, first.1 + self.next / CELLS);
            let plant = self.next as u32 + 1;
            // The scatter's own rule for where a cell's plant stands, how big and which way
            // (`flora::Scatter::advance_where`).
            let at = DVec3::new(
                ((cx - first.0) as f64 + cell_unit(cx, cz, 1)) * cell_m,
                0.0,
                ((cz - first.1) as f64 + cell_unit(cx, cz, 2)) * cell_m,
            );
            let turn = glam::DQuat::from_rotation_y(cell_unit(cx, cz, 3) * std::f64::consts::TAU);
            let size = 0.75 + 0.5 * cell_unit(cx, cz, 4);
            let place = |p: [f32; 3]| {
                at + turn * (DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64) * size)
            };
            while left > 0 && self.next_tri < tris {
                left -= 1;
                let tri = &mesh.indices[self.next_tri * 3..self.next_tri * 3 + 3];
                self.next_tri += 1;
                let vs = [0, 1, 2].map(|i| &mesh.vertices[tri[i] as usize]);
                let os = [0, 1, 2].map(|i| &other.vertices[tri[i] as usize]);
                let ps = vs.map(|vx| place(vx.pos));
                let ns = vs.map(|vx| {
                    turn * DVec3::new(vx.nrm[0] as f64, vx.nrm[1] as f64, vx.nrm[2] as f64)
                });
                let gs = ps.map(fall);
                let area = (gs[1].0 - gs[0].0) * (gs[2].1 - gs[0].1)
                    - (gs[2].0 - gs[0].0) * (gs[1].1 - gs[0].1);
                if area.abs() < 1e-12 {
                    continue;
                }
                let (z0, z1) = (
                    gs.iter().map(|g| g.1).fold(f64::INFINITY, f64::min),
                    gs.iter().map(|g| g.1).fold(f64::NEG_INFINITY, f64::max),
                );
                for iz in (z0 - 0.5).ceil() as i64..=(z1 - 0.5).floor() as i64 {
                    let pz = iz as f64 + 0.5;
                    // The row's own span of the triangle: where its edges cross the row. (The
                    // triangle's whole box was walked before; a grass blade seen from a slant
                    // is a long thin diagonal, nearly all of whose box is empty, and a row of
                    // tufts took 200 ms.)
                    let (mut x0, mut x1) = (f64::INFINITY, f64::NEG_INFINITY);
                    for e in 0..3 {
                        let (a, b) = (gs[e], gs[(e + 1) % 3]);
                        if (a.1 - pz) * (b.1 - pz) <= 0.0 && a.1 != b.1 {
                            let x = a.0 + (b.0 - a.0) * (pz - a.1) / (b.1 - a.1);
                            x0 = x0.min(x);
                            x1 = x1.max(x);
                        }
                    }
                    if x0 > x1 {
                        continue;
                    }
                    // A sample either side of the span, so that rounding at an edge is the
                    // edge test's to settle, as it was.
                    for ix in (x0 - 0.5).ceil() as i64 - 1..=(x1 - 0.5).floor() as i64 + 1 {
                        let px = ix as f64 + 0.5;
                        let edge = |a: (f64, f64), b: (f64, f64)| {
                            (b.0 - a.0) * (pz - a.1) - (px - a.0) * (b.1 - a.1)
                        };
                        let w = [
                            edge(gs[1], gs[2]) / area,
                            edge(gs[2], gs[0]) / area,
                            edge(gs[0], gs[1]) / area,
                        ];
                        if w.iter().any(|&w| w < 0.0) {
                            continue;
                        }
                        let p = ps[0] * w[0] + ps[1] * w[1] + ps[2] * w[2];
                        // ★ NEARNESS IS ASKED ALONG THE LINE FROM THE GROUND POINT (docs/46
                        // row 118, 2026-12-28). A sample past the patch's edge is wrapped:
                        // the patch stands among copies of itself, and the surface over
                        // this sample belongs to the copy it fell from. How far up the
                        // line from the ground point it is (its height over the line's
                        // climb) is the same on every copy; its own distance along the
                        // line is not, by the patch's length for each edge crossed, and a
                        // top that fell across an edge lost to every lower surface there
                        // (`a_count_is_its_stand_seen_with_no_wrap`).
                        if p.y > self.below {
                            continue;
                        }
                        let near = p.y / v.y;
                        let here = &mut self.over[iz.rem_euclid(side as i64) as usize * side
                            + ix.rem_euclid(side as i64) as usize];
                        // Plants are counted one after another, so this plant's entry, if
                        // it has one, is the last.
                        let known = here
                            .last()
                            .is_some_and(|s| s.plant == plant)
                            .then(|| here.len() - 1);
                        // The lowest of the plant over this sample, whichever of its
                        // surfaces the eye above sees.
                        let low = known.map_or(p.y, |i| here[i].low.min(p.y));
                        if let Some(i) = known {
                            here[i].low = low;
                        }
                        if known.is_some_and(|i| here[i].near <= near) {
                            continue;
                        }
                        let normal =
                            (ns[0] * w[0] + ns[1] * w[1] + ns[2] * w[2]).normalize_or(DVec3::Y);
                        // ★ An open face (a broad blade's, `Assembly::mesh_fewer_broader`;
                        // its vertices say so by a roughness under -1.5) is seen from
                        // either side: the face seen is the one turned to the eye. A
                        // closed mesh is left as it was. (2026-12-27: no shipped count
                        // holds an open face; this is for the instrument that counts one.)
                        let normal = if vs[0].rough < -1.5 && normal.dot(v) > 0.0 {
                            -normal
                        } else {
                            normal
                        };
                        let colour = [0, 1, 2].map(|c| {
                            vs[0].col[c] as f64 * w[0]
                                + vs[1].col[c] as f64 * w[1]
                                + vs[2].col[c] as f64 * w[2]
                        });
                        let lit = normal.dot(self.sun).max(0.0);
                        let shown = Shown {
                            plant,
                            near,
                            low,
                            direct: colour.map(|c| c * lit),
                            colour,
                            other: [0, 1, 2].map(|c| {
                                os[0].col[c] as f64 * w[0]
                                    + os[1].col[c] as f64 * w[1]
                                    + os[2].col[c] as f64 * w[2]
                            }),
                            normal,
                        };
                        match known {
                            Some(i) => here[i] = shown,
                            None => here.push(shown),
                        }
                    }
                }
            }
        }
        // Every plant counted: sum the samples, the chance each is hidden at each cover
        // fraction and what it then shows.
        while left > 0 && self.next >= CELLS * CELLS && self.summed < self.over.len() {
            left -= 1;
            let here = &mut self.over[self.summed];
            self.summed += 1;
            here.sort_by(|nearer, farther| nearer.near.total_cmp(&farther.near));
            // ★ From an eye inside the stand a line of sight meets only the slab between
            // the ground and the eye: a plant hides this sample from an eye at a height if
            // the lowest of it over the sample is no higher. `k` such plants hide it with
            // chance `1 − (1 − s)^k`; alone, each counts.
            for (sum, at) in self.under.iter_mut().zip(&self.under_at) {
                let k = here
                    .iter()
                    .filter(|shown| shown.low <= at * self.top_m)
                    .count() as i32;
                for (sum, s) in sum.iter_mut().zip(SHARES) {
                    *sum += if s > 0.0 {
                        1.0 - (1.0 - s).powi(k)
                    } else {
                        k as f64
                    };
                }
            }
            for ((sums, end), s) in self.sums.iter_mut().zip(self.other.iter_mut()).zip(SHARES) {
                let mut open = 1.0;
                for shown in here.iter() {
                    // The chance this plant is the one seen: it stands, and none nearer does.
                    // As the cover goes to nothing every plant is alone, and each counts.
                    let seen = if s > 0.0 { s * open } else { 1.0 };
                    let n = shown.normal.to_array();
                    for b in 0..3 {
                        sums.direct[b] += seen * shown.direct[b];
                        sums.colour[b] += seen * shown.colour[b];
                        for a in 0..3 {
                            sums.cn[b][a] += seen * shown.colour[b] * n[a];
                        }
                    }
                    let lum = shown.colour[0] + shown.colour[1] + shown.colour[2];
                    let f = &mut sums.facing[facing_of(shown.normal)];
                    for b in 0..3 {
                        f.colour[b] += seen * shown.colour[b];
                    }
                    f.normal += shown.normal * (seen * lum);
                    // The season's other end: the same seen surface in its other colour.
                    let lum = shown.other[0] + shown.other[1] + shown.other[2];
                    let f = &mut end.facing[facing_of(shown.normal)];
                    for b in 0..3 {
                        end.colour[b] += seen * shown.other[b];
                        f.colour[b] += seen * shown.other[b];
                        for a in 0..3 {
                            end.cn[b][a] += seen * shown.other[b] * n[a];
                        }
                    }
                    f.normal += shown.normal * (seen * lum);
                    end.hidden += seen;
                    sums.hidden += seen;
                    open *= 1.0 - s;
                }
            }
            if self.summed == self.over.len() {
                self.patch_done();
            }
        }
        self.pending()
    }

    /// What is seen at each of [`SHARES`], under no light yet, once nothing is
    /// [`pending`](Self::pending).
    pub fn seen(&self) -> [Seen; SHARES.len()] {
        self.seen_of(&self.sums)
    }

    /// [`seen`](Self::seen) with every plant in its colour at the season's other end
    /// ([`advance_both`](Self::advance_both)).
    pub fn seen_other(&self) -> [Seen; SHARES.len()] {
        self.seen_of(&self.other)
    }

    fn seen_of(&self, of: &[Sums; SHARES.len()]) -> [Seen; SHARES.len()] {
        let samples = (self.over.len() * self.patches.max(1)) as f64;
        let mut at = 0;
        SHARES.map(|s| {
            let sums = &of[at];
            at += 1;
            let stood_on = if s > 0.0 { s * samples } else { samples };
            let over = sums.hidden.max(1e-300);
            Seen {
                hidden_per_share: sums.hidden / stood_on,
                hidden_under: self.under.iter().map(|u| u[at - 1] / stood_on).collect(),
                top_m: self.top_m,
                colour: sums.colour.map(|l| l / over),
                colour_normal: sums.cn.map(|band| band.map(|l| l / over)),
                facing: sums
                    .facing
                    .iter()
                    .map(|f| Facing {
                        colour: f.colour.map(|l| l / over),
                        normal: f.normal,
                    })
                    .collect(),
            }
        })
    }

    /// The look at each of [`SHARES`], once nothing is [`pending`](Self::pending).
    pub fn looks(&self) -> [Look; SHARES.len()] {
        let samples = (self.over.len() * self.patches.max(1)) as f64;
        let mut at = 0;
        SHARES.map(|s| {
            let sums = &self.sums[at];
            at += 1;
            // The ground the crowns stand on is `s` of it (one crown's area a cell); with no
            // cover, one crown each for the plants counted alone.
            let stood_on = if s > 0.0 { s * samples } else { samples };
            let over = sums.hidden.max(1e-300);
            Look {
                hidden_per_share: sums.hidden / stood_on,
                direct: sums.direct.map(|l| l / over),
                colour: sums.colour.map(|l| l / over),
                colour_normal: sums.cn.map(|band| band.map(|l| l / over)),
            }
        })
    }
}

/// What is seen along one line of the table at each cover, at the season's two ends.
pub type Line = [[Seen; SHARES.len()]; 2];

/// ★ **WHAT THE PICTURE READS OF A COUNT** (docs/46 row 118): the looks' table as the device
/// holds it, and each kind's response to the Sun by its height above the ground's plane.
/// Made of a count's lines by [`counted`], in a page or at build time alike; a table made
/// at build time is carried to the page as these ([`pack`], [`unpack`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Counted {
    /// Twice [`looks_per_end`] `vec4`s, the season's two ends (`globe.wgsl`, `stand_look`).
    pub looks: Vec<[f32; 4]>,
    /// By kind, by end of the season, by cover, by [`BEAM_HEIGHTS`] ([`Counted::beam`]).
    pub beams: Vec<f32>,
}

/// The `vec4`s one end of the season takes in the looks' table for `kinds` kinds: four a
/// look, its direct light at each of [`SUN_HEIGHTS_DEG`], and what its stand hides from each
/// of [`EYE_SHARES`] (four heights a `vec4`).
pub fn looks_per_end(kinds: usize) -> usize {
    kinds
        * ZENITHS
        * AZIMUTHS
        * SHARES.len()
        * (4 + SUN_HEIGHTS_DEG.len() + EYE_SHARES.len().div_ceil(4))
}

impl Counted {
    /// A kind's counted response, from straight above, to a Sun at the `h`-th of
    /// [`BEAM_HEIGHTS`], at the `si`-th cover, at one end of the season.
    pub fn beam(&self, kind: usize, end: usize, si: usize, h: usize) -> f32 {
        self.beams[((kind * 2 + end) * SHARES.len() + si) * BEAM_HEIGHTS + h]
    }
}

/// [`Counted`] of a count's lines (by kind, by line of the table), in a table with room for
/// `room` kinds. Lines not yet counted are left as nothing.
pub fn counted(lines: &[Line], room: usize) -> Counted {
    let per_end = looks_per_end(room);
    let entries = room * ZENITHS * AZIMUTHS * SHARES.len();
    let under_each = EYE_SHARES.len().div_ceil(4);
    let mut looks = vec![[0.0f32; 4]; 2 * per_end];
    for (at, end, seen) in lines
        .iter()
        .enumerate()
        .flat_map(|(at, ends)| [(at, 0, &ends[0]), (at, 1, &ends[1])])
    {
        for ai in 0..AZIMUTHS {
            for (si, seen) in seen.iter().enumerate() {
                let entry = (at * AZIMUTHS + ai) * SHARES.len() + si;
                let b = end * per_end + entry * 4;
                let mut l = seen.look(DVec3::X, table_bearing(ai));
                // The look's first `vec4` carries the stand's top (m) beside what it hides.
                looks[b] = [seen.top_m as f32, 0.0, 0.0, l.hidden_per_share as f32];
                // What the stand hides from an eye inside it, by eye height.
                for (hi, under) in seen.hidden_under.iter().enumerate() {
                    looks[end * per_end
                        + entries * (4 + SUN_HEIGHTS_DEG.len())
                        + entry * under_each
                        + hi / 4][hi % 4] = *under as f32;
                }
                for (hi, deg) in SUN_HEIGHTS_DEG.iter().enumerate() {
                    let h = deg.to_radians();
                    l = seen.look(DVec3::new(h.cos(), h.sin(), 0.0), table_bearing(ai));
                    looks[end * per_end + entries * 4 + hi * entries + entry] = [
                        l.direct[0] as f32,
                        l.direct[1] as f32,
                        l.direct[2] as f32,
                        0.0,
                    ];
                }
                for band in 0..3 {
                    looks[b + 1 + band] = [
                        l.colour_normal[band][0] as f32,
                        l.colour_normal[band][1] as f32,
                        l.colour_normal[band][2] as f32,
                        l.colour[band] as f32,
                    ];
                }
            }
        }
    }
    // The stand's response by the Sun's height above its ground's plane, counted from
    // straight above (a kind's first line).
    let mut beams = vec![0.0f32; room * 2 * SHARES.len() * BEAM_HEIGHTS];
    for kind in 0..room {
        let Some(ends) = lines.get(kind * ZENITHS) else {
            continue;
        };
        for (end, seen) in ends.iter().enumerate() {
            for (si, seen) in seen.iter().enumerate() {
                for h in 0..BEAM_HEIGHTS {
                    beams[((kind * 2 + end) * SHARES.len() + si) * BEAM_HEIGHTS + h] =
                        seen.response(beam_height(h)) as f32;
                }
            }
        }
    }
    Counted { looks, beams }
}

/// Every line of the table for these kinds (each its mesh at the season's two ends and its
/// lattice spacing), each counted until it is sure ([`Counting::sure`]): by kind, by line.
/// What a page counts over many frames, made whole.
pub fn count_whole(kinds: &[(Mesh, Mesh, f64)]) -> Vec<Line> {
    let mut lines = Vec::with_capacity(kinds.len() * ZENITHS);
    for (mesh, other, cell_m) in kinds {
        for zi in 0..ZENITHS {
            let mut count = Counting::new(count_toward(zi), *cell_m, DVec3::Y);
            while count.advance_both(mesh, other, 1 << 16) {}
            lines.push([count.seen(), count.seen_other()]);
        }
    }
    lines
}

fn fnv(seed: u64, bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ seed;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// ★ **THE KEY A COUNTED TABLE IS KNOWN BY** (docs/46 row 118, 2026-12-28; decided by the
/// Claude on Robin's Mac): the hash of what it is counted from. The files (this one: the
/// count's code, its lines, covers and heights; the code that makes a kind's mesh; the
/// materials; the compiled assemblies) are hashed by the crate's build script, the same for
/// a page's build and for the tool that counts the table; the kinds counted are hashed here.
/// A page asks for the table by this key and refuses one that carries another ([`unpack`]),
/// and then counts for itself as it always did. `inputs` is the build's hash of the files.
pub fn key_of(inputs: &str, kinds: &[crate::terra::flora::Kind]) -> String {
    let (mut a, mut b) = (fnv(0, inputs.as_bytes()), fnv(1, inputs.as_bytes()));
    for kind in kinds {
        a = fnv(a, kind.assembly_id.as_bytes());
        a = fnv(a, kind.foliage.as_bytes());
        b = fnv(b, kind.foliage.as_bytes());
        b = fnv(b, kind.assembly_id.as_bytes());
    }
    format!("{a:016x}{b:016x}")
}

/// [`key_of`] this build's inputs.
pub fn key(kinds: &[crate::terra::flora::Kind]) -> String {
    key_of(env!("CANOPY_INPUTS_KEY"), kinds)
}

const PACK_MAGIC: &[u8; 8] = b"IECANOPY";

/// A counted table as a file: what it is, the key it was counted under, how many of each
/// number it holds, then the numbers (little-endian `f32`).
pub fn pack(counted: &Counted, key: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(64 + counted.looks.len() * 16 + counted.beams.len() * 4);
    out.extend_from_slice(PACK_MAGIC);
    out.extend_from_slice(&(key.len() as u32).to_le_bytes());
    out.extend_from_slice(key.as_bytes());
    out.extend_from_slice(&(counted.looks.len() as u32).to_le_bytes());
    out.extend_from_slice(&(counted.beams.len() as u32).to_le_bytes());
    for v in counted.looks.iter().flatten().chain(&counted.beams) {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// ★ The table a file holds, **or nothing**: nothing unless it is such a file, was counted
/// under exactly `key`, holds a table for `room` kinds, is whole to the byte and every
/// number in it is finite. (A server answers a file it does not have with a page of its
/// own, and a table from another build is a table of other plants.)
pub fn unpack(bytes: &[u8], key: &str, room: usize) -> Option<Counted> {
    let mut at = 0usize;
    let mut take = |n: usize| {
        let part = bytes.get(at..at.checked_add(n)?)?;
        at += n;
        Some(part)
    };
    if take(8)? != PACK_MAGIC {
        return None;
    }
    let key_len = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
    if take(key_len)? != key.as_bytes() {
        return None;
    }
    let looks = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
    let beams = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
    if looks != 2 * looks_per_end(room) || beams != room * 2 * SHARES.len() * BEAM_HEIGHTS {
        return None;
    }
    let numbers = take(looks * 16 + beams * 4)?;
    if at != bytes.len() {
        return None;
    }
    let all: Vec<f32> = numbers
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    if all.iter().any(|v| !v.is_finite()) {
        return None;
    }
    Some(Counted {
        looks: all[..looks * 4]
            .chunks_exact(4)
            .map(|v| [v[0], v[1], v[2], v[3]])
            .collect(),
        beams: all[looks * 4..].to_vec(),
    })
}

/// **A kind's look at each of [`SHARES`]**, counted whole: see [`Counting`].
pub fn looks(mesh: &Mesh, cell_m: f64, toward_ground: DVec3, sun: DVec3) -> [Look; SHARES.len()] {
    looks_from(mesh, cell_m, toward_ground, sun, (0, 0))
}

/// [`looks`] of the patch whose first cell is `first` of the lattice.
pub(crate) fn looks_from(
    mesh: &Mesh,
    cell_m: f64,
    toward_ground: DVec3,
    sun: DVec3,
    first: (i64, i64),
) -> [Look; SHARES.len()] {
    let mut count = Counting::from(toward_ground, cell_m, sun, first);
    while count.advance(mesh, 4096) {}
    count.looks()
}

/// **How far one patch's look is from another's of the same stand** (one standard deviation,
/// as a share of it), derived: what is left to chance is each plant's own draw, and the
/// largest of those is its size, even over 0.75..1.25 (`flora::Scatter`). A crown hides ground
/// by its size squared, whose mean is `1 + 1/48` and whose variance is
/// `(1.25⁵ − 0.75⁵)/2.5 − (1 + 1/48)²`; the mean over a patch of [`CELLS`]² plants varies by
/// that deviation over the root of their number. Overlap only shares it out.
/// `one_patch_stands_for_the_stand` holds twelve patches to it.
pub fn patch_to_patch() -> f64 {
    plant_to_plant() / CELLS as f64
}

/// The same for one plant: the mean over `n` of them varies by this over the root of `n`
/// (a gate's band holds its own number of plants).
pub fn plant_to_plant() -> f64 {
    let mean = 1.0 + 1.0 / 48.0;
    let var = (1.25f64.powi(5) - 0.75f64.powi(5)) / 2.5 - mean * mean;
    var.sqrt() / mean
}

/// **One level of the cover's means** (docs/46 row 118, 2026-12-27; docs/73 §8 rule 3): what
/// the ground reads of its plants at a pixel's FOOTPRINT. Three values a texel, each a sum
/// over the classes its footprint holds, weighted so that a mean of texels is the mean of the
/// ground they cover:
///
/// 0. each kind's cover fraction times whether the class is land (xyz), and that (w);
/// 1. the colour of what the class holds that is no kind's foliage, times its share of such
///    ground times land (rgb), and that share times land (a), at one end of the season;
/// 2. the same at the other end.
///
/// Read at level 0 between four samples this is `Terra::cover_mixture`'s arithmetic, which
/// the plants are scattered from. It was the only read: a pixel a hundred samples wide took
/// the four around its centre, and from orbit the land was speckled.
pub struct CoverLevel {
    pub w: usize,
    pub h: usize,
    pub means: [Vec<[f32; 4]>; 3],
}

/// The levels, from the cover's own samples down to one texel: each texel the mean of the
/// (up to) four below it. `share`, `bare` and `bare_other` are by class
/// (`CanopyUniforms`); a class past their end reads as their last.
pub fn cover_levels(
    classes: &[u8],
    w: usize,
    h: usize,
    share: &[[f32; 4]],
    bare: &[[f32; 4]],
    bare_other: &[[f32; 4]],
) -> Vec<CoverLevel> {
    let mut first = CoverLevel {
        w,
        h,
        means: [
            Vec::with_capacity(w * h),
            Vec::with_capacity(w * h),
            Vec::with_capacity(w * h),
        ],
    };
    for &class in &classes[..w * h] {
        let c = usize::from(class).min(share.len().saturating_sub(1));
        let (s, land) = (share[c], share[c][3]);
        first.means[0].push([s[0] * land, s[1] * land, s[2] * land, land]);
        for (to, b) in [(1, bare[c]), (2, bare_other[c])] {
            let weight = land * b[3];
            first.means[to].push([b[0] * weight, b[1] * weight, b[2] * weight, weight]);
        }
    }
    let mut levels = vec![first];
    loop {
        let below = levels.last().expect("a level");
        if below.w == 1 && below.h == 1 {
            return levels;
        }
        let (nw, nh) = ((below.w / 2).max(1), (below.h / 2).max(1));
        let halved = |from: &Vec<[f32; 4]>| {
            let mut out = Vec::with_capacity(nw * nh);
            for y in 0..nh {
                for x in 0..nw {
                    let mut sum = [0.0f32; 4];
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let at =
                            (2 * y + dy).min(below.h - 1) * below.w + (2 * x + dx).min(below.w - 1);
                        for c in 0..4 {
                            sum[c] += from[at][c];
                        }
                    }
                    out.push(sum.map(|v| v / 4.0));
                }
            }
            out
        };
        let next = CoverLevel {
            w: nw,
            h: nh,
            means: [
                halved(&below.means[0]),
                halved(&below.means[1]),
                halved(&below.means[2]),
            ],
        };
        levels.push(next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ball standing on the ground whose shadow from straight above is one cell's area.
    fn ball(cell_m: f64) -> Mesh {
        let r = (cell_m * cell_m / std::f64::consts::PI).sqrt() as f32;
        let mut m = crate::mesher::build_uv_sphere(r, 0, [1.0, 1.0, 1.0], 24, 48);
        for v in m.vertices.iter_mut() {
            v.pos[1] += r;
        }
        m
    }

    /// Plants alone, seen from straight above, each hide their own crown's area: the ratio is
    /// the mean of the scatter's size squared, and a size even over 0.75..1.25 has the mean
    /// square `1 + 1/48`.
    #[test]
    fn a_plant_alone_from_above_hides_its_own_shadow() {
        let look = looks(&ball(4.0), 4.0, DVec3::NEG_Y, DVec3::Y)[0];
        assert!(
            (look.hidden_per_share / (1.0 + 1.0 / 48.0) - 1.0).abs() < 0.03,
            "hidden {} of a crown",
            look.hidden_per_share
        );
    }

    /// **The light off a lit ball is the Lambert sphere's phase law**: seen at angle `a` from
    /// the Sun, the mean over its disc of `max(n·l, 0)` is `(2/3π)(sin a + (π − a) cos a)`.
    /// That is the closed form of the integral this module takes by counting, so it is what
    /// the counting is held to.
    #[test]
    fn a_ball_is_lit_by_the_lambert_phase_law() {
        for deg in [0.0f64, 30.0, 60.0, 90.0, 120.0] {
            let a = deg.to_radians();
            let sun = DVec3::new(a.sin(), a.cos(), 0.0);
            let look = looks(&ball(4.0), 4.0, DVec3::NEG_Y, sun)[0];
            let law = 2.0 / (3.0 * std::f64::consts::PI)
                * (a.sin() + (std::f64::consts::PI - a) * a.cos());
            assert!(
                (look.direct[0] - law).abs() < 0.02,
                "{deg} deg from the Sun: counted {}, the law {law}",
                look.direct[0]
            );
        }
    }

    /// A count begun again in the room of another line's is the count made new.
    #[test]
    fn a_count_begun_again_is_the_count_made_new() {
        let m = ball(1.0);
        let mut new = Counting::new(count_toward(3), 2.0, DVec3::Y);
        while new.advance(&m, 4096) {}
        let mut again = Counting::new(count_toward(7), 3.0, DVec3::Y);
        while again.advance(&m, 4096) {}
        again.begin_again(count_toward(3), 2.0, DVec3::Y);
        assert!(again.pending() && again.patches() == 0);
        while again.advance(&m, 4096) {}
        assert_eq!(again.patches(), new.patches());
        assert_eq!(again.seen(), new.seen());
    }

    /// The response the slope's factor is made of is the same closed form, at every height
    /// the table holds: lit afterwards from the count's facings, so within the count's own
    /// bound and the facings' (`facing_light_bound`, of the brightest, two thirds).
    #[test]
    fn a_balls_response_by_sun_height_is_the_phase_law() {
        let mut count = Counting::new(DVec3::NEG_Y, 4.0, DVec3::Y);
        let m = ball(4.0);
        while count.advance(&m, 4096) {}
        let seen = &count.seen()[0];
        let bound = 3.0 * (0.02 + facing_light_bound() * 2.0 / 3.0);
        for i in 0..BEAM_HEIGHTS {
            let a = std::f64::consts::FRAC_PI_2 - beam_height(i);
            let law = 3.0 * 2.0 / (3.0 * std::f64::consts::PI)
                * (a.sin() + (std::f64::consts::PI - a) * a.cos());
            let got = seen.response(beam_height(i));
            assert!(
                (got - law).abs() < bound,
                "Sun {:.0} deg above the plane: counted {got}, the law {law}",
                beam_height(i).to_degrees()
            );
        }
        // A Sun straight below lights nothing the eye above can see; straight above, most.
        assert!(seen.response(beam_height(0)) < bound);
        assert!(seen.response(beam_height(BEAM_HEIGHTS - 1)) > 1.9);
    }

    /// From a slant a ball hides more ground than it stands on: its shadow along the line of
    /// sight is an ellipse longer by one over the sine of the eye's height.
    #[test]
    fn a_slanting_eye_sees_less_ground() {
        let above = looks(&ball(4.0), 4.0, DVec3::NEG_Y, DVec3::Y)[0];
        let slant = looks(
            &ball(4.0),
            4.0,
            DVec3::new(0.75f64.sqrt(), -0.5, 0.0),
            DVec3::Y,
        )[0];
        let ratio = slant.hidden_per_share / above.hidden_per_share;
        assert!((ratio - 2.0).abs() < 0.08, "hidden {ratio} times as much");
    }

    /// At full cover the crowns overlap (each is jittered in its cell and a disc is wider than
    /// the square of its area), so less than all the ground is hidden from above, and a thin
    /// stand hides nearly a crown a plant.
    #[test]
    fn crowns_overlap_as_the_stand_fills() {
        let m = ball(4.0);
        let ls = looks(&m, 4.0, DVec3::NEG_Y, DVec3::Y);
        let full = ls[SHARES.len() - 1].hidden_per_share;
        assert!(full < 0.95 && full > 0.55, "full cover hides {full}");
        for pair in ls.windows(2) {
            assert!(
                pair[0].hidden_per_share > pair[1].hidden_per_share,
                "a thinner stand overlaps less: {ls:?}"
            );
        }
    }

    /// ★ **EVERY RUNG OF THE MESH LADDER IS THE SAME PLANT TO THE EYE** (docs/73 §8 rule 3,
    /// docs/46 row 118): it hides the ground the finest hides (the counting's own grid apart:
    /// a sample is an eighth of a cell, 3% of a crown's edge), and is lit as the finest is to
    /// within the cosine of half its widest band of latitude (`flora::rung_light_bound`).
    /// Measured before the ladder kept either: three rings put a sphere's widest ring at 60°
    /// (three quarters of its outline), and two lit an oak 26% darker under a high Sun.
    #[test]
    fn every_rung_hides_and_is_lit_as_the_finest() {
        let mats = crate::materials::load();
        let ((_, sectors0), sides0) = crate::terra::flora::rung_cut(0);
        for (name, txt) in [
            ("oak", crate::assembly::compiled::BROADLEAF_TREE_OAK),
            ("spruce", crate::assembly::compiled::CONIFER_TREE_SPRUCE),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let cell_m = 20.0;
            for deg in [13.0f64, 45.0, 75.0] {
                let sun = DVec3::new(deg.to_radians().sin(), deg.to_radians().cos(), 0.0);
                let look = |rung: usize| {
                    let (round, sides) = crate::terra::flora::rung_cut(rung);
                    let mesh = a.mesh_resolved(&mats, sides, round, (sides0, sectors0), None, 0.0);
                    (
                        looks(&mesh, cell_m, DVec3::NEG_Y, sun)[0],
                        mesh.indices.len() / 3,
                    )
                };
                let (finest, _) = look(0);
                for rung in 1..crate::terra::flora::RUNG_SECTORS.len() {
                    let (l, tris) = look(rung);
                    let hides = l.hidden_per_share / finest.hidden_per_share - 1.0;
                    let light = l.direct[1] / finest.direct[1] - 1.0;
                    println!(
                        "{name} rung {rung} ({tris} tris), Sun {deg} deg off: hides {hides:+.4}, lit {light:+.4}"
                    );
                    assert!(hides.abs() < 0.03, "{name} rung {rung} hides {hides:+.4}");
                    assert!(
                        light.abs() < crate::terra::flora::rung_light_bound(rung),
                        "{name} rung {rung} is lit {light:+.4}"
                    );
                }
            }
        }
    }

    /// ★ **THE SEEN SURFACE KEPT BY WHICH WAY IT FACES IS LIT AS THE SURFACE ITSELF IS**, to
    /// the cosine of half a band (`facing_light_bound`), under any Sun: one count, lit
    /// afterwards (`Seen::look`), against the same count lit as it was made. What it hides
    /// and its colour are the same sums, exactly. And looking from another bearing is the
    /// same surface turned with the eye: turn the Sun with it and the light is the same
    /// number, and the colour × normal turns as a vector does.
    /// The heights are found again from the count: every line of the table lit at every
    /// eighth of a degree, and from each height the farthest next one at which every
    /// look read between the two is within the bound. (Counts every line: slow unless
    /// built for release.)
    #[test]
    #[ignore = "counts the whole table: run with --release"]
    fn the_sun_heights_are_the_fewest_that_hold_every_look() {
        let mats = crate::materials::load();
        let lum = |d: [f64; 3]| 0.2126 * d[0] + 0.7152 * d[1] + 0.0722 * d[2];
        let fine: Vec<f64> = (0..=720).map(|i| (i as f64 / 8.0).to_radians()).collect();
        let (mut lines, mut sheet): (Vec<Vec<f64>>, Vec<f64>) = (Vec::new(), Vec::new());
        let began = std::time::Instant::now();
        let mut lit = std::time::Duration::ZERO;
        for (txt, fol) in [
            (
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
            (
                crate::assembly::compiled::CONIFER_TREE_SPRUCE,
                "conifer_foliage",
            ),
            (crate::assembly::compiled::GRASS_TUFT, "grass"),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            for zi in 0..ZENITHS {
                let mut count = Counting::new(count_toward(zi), cell, DVec3::Y);
                while count.advance(&mesh, 4096) {}
                let seen = count.seen();
                let t = std::time::Instant::now();
                for one in seen.iter().skip(1) {
                    for ai in 0..AZIMUTHS {
                        sheet.push(lum(one.colour));
                        lines.push(
                            fine.iter()
                                .map(|&h| {
                                    lum(one
                                        .look(DVec3::new(h.cos(), h.sin(), 0.0), table_bearing(ai))
                                        .direct)
                                })
                                .collect(),
                        );
                    }
                }
                lit += t.elapsed();
            }
        }
        let looks = lines.len() * fine.len();
        println!(
            "{} lines, {looks} looks lit in {:.3} s ({:.2} microseconds a look); counts and all {:.1} s",
            lines.len(),
            lit.as_secs_f64(),
            lit.as_secs_f64() * 1e6 / looks as f64,
            began.elapsed().as_secs_f64()
        );
        let bound = patch_to_patch();
        // Whether every look read between heights `from` and `to` is within the bound.
        let holds = |from: usize, to: usize| {
            lines.iter().zip(&sheet).all(|(l, &flat)| {
                (from + 1..to).all(|m| {
                    let w = (fine[m] - fine[from]) / (fine[to] - fine[from]);
                    let read = l[from] + (l[to] - l[from]) * w;
                    (read - l[m]).abs() <= bound * l[m].max(flat * fine[m].sin())
                })
            })
        };
        let mut at = vec![0usize];
        while *at.last().unwrap() < fine.len() - 1 {
            let from = *at.last().unwrap();
            let to = (from + 1..fine.len())
                .take_while(|&to| holds(from, to))
                .last()
                .unwrap_or(from + 1);
            at.push(to);
        }
        let found: Vec<f64> = at
            .iter()
            .map(|&i| (fine[i].to_degrees() * 10.0).round() / 10.0)
            .collect();
        println!("the heights found: {found:?}");
        assert_eq!(found, SUN_HEIGHTS_DEG.to_vec());
        // And the read's own arithmetic lands on them.
        assert_eq!(sun_height_read(0.0), (0, 0.0));
        let (i, w) = sun_height_read(SUN_HEIGHTS_DEG[3].to_radians());
        assert!(i == 2 && (w - 1.0).abs() < 1e-9 || i == 3 && w.abs() < 1e-9);
    }

    /// A stand half-way through its turn, counted as such, looks the straight mix of the two
    /// ends one count carries; and the count of both ends is the count of each alone.
    #[test]
    fn a_stand_part_way_turned_is_the_mix_of_its_two_ends() {
        let mats = crate::materials::load();
        let lum = |d: [f64; 3]| 0.2126 * d[0] + 0.7152 * d[1] + 0.0722 * d[2];
        for (name, txt, fol) in [
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let cell = a.crown_m2(fol).sqrt();
            let mesh = |t: f64| a.mesh_resolved(&mats, sides, round, (6, 20), None, t);
            let (green, half, dead) = (mesh(0.0), mesh(0.5), mesh(1.0));
            let zi = 6;
            let mut both = Counting::new(count_toward(zi), cell, DVec3::Y);
            while both.advance_both(&green, &dead, 4096) {}
            let mut alone = Counting::new(count_toward(zi), cell, DVec3::Y);
            while alone.advance(&dead, 4096) {}
            let mut mid = Counting::new(count_toward(zi), cell, DVec3::Y);
            while mid.advance(&half, 4096) {}
            assert_eq!(
                both.seen_other(),
                alone.seen(),
                "{name}: the other end is not its own count"
            );
            let (ends, mid) = ((both.seen(), both.seen_other()), mid.seen());
            let (mut worst, mut apart) = (0.0f64, 0.0f64);
            for si in 1..SHARES.len() {
                for deg in SUN_HEIGHTS_DEG {
                    let h = deg.to_radians();
                    let sun = DVec3::new(h.cos(), h.sin(), 0.0);
                    for ai in 0..AZIMUTHS {
                        let at = |s: &Seen| s.look(sun, table_bearing(ai));
                        let (g, d, m) = (at(&ends.0[si]), at(&ends.1[si]), at(&mid[si]));
                        for (m, g, d) in [
                            (lum(m.direct), lum(g.direct), lum(d.direct)),
                            (lum(m.colour), lum(g.colour), lum(d.colour)),
                        ] {
                            let mix = 0.5 * (g + d);
                            worst = worst.max((m - mix).abs() / mix.max(1e-12));
                        }
                        apart = apart.max((lum(g.colour) - lum(d.colour)).abs() / lum(g.colour));
                    }
                }
            }
            println!(
                "{name}: half-turned is the mix of its ends within {worst:.2e}; the ends are {apart:.3} apart"
            );
            // The ends differ (or the test says nothing), and the mix is theirs to a part
            // in ten thousand: far inside what one patch differs from the next.
            assert!(apart > 0.05, "{name}: the two ends are one colour");
            assert!(worst < 1e-4, "{name}: off the mix by {worst}");
        }
    }

    #[test]
    fn a_count_lit_afterwards_is_the_count_lit_as_it_was_made() {
        let mats = crate::materials::load();
        for (name, txt, fol) in [
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
            (
                "spruce",
                crate::assembly::compiled::CONIFER_TREE_SPRUCE,
                "conifer_foliage",
            ),
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            let turned = |v: DVec3, by: f64| {
                DVec3::new(
                    v.x * by.cos() - v.z * by.sin(),
                    v.y,
                    v.x * by.sin() + v.z * by.cos(),
                )
            };
            for zi in [0, 2, 5] {
                let mut count = Counting::new(count_toward(zi), cell, DVec3::Y);
                while count.advance(&mesh, 4096) {}
                let seen = count.seen();
                for up in [2.0f64, 20.0, 70.0] {
                    for around in [0.0f64, 1.0, 2.5, 4.0] {
                        let sun = turned(
                            DVec3::new(up.to_radians().cos(), up.to_radians().sin(), 0.0),
                            around,
                        );
                        let made = looks(&mesh, cell, count_toward(zi), sun)[2];
                        let later = seen[2].look(sun, COUNT_BEARING);
                        assert_eq!(later.hidden_per_share, made.hidden_per_share);
                        for b in 0..3 {
                            assert!((later.colour[b] - made.colour[b]).abs() < 1e-12);
                            // Against the brightest a surface of this colour could be.
                            let off = (later.direct[b] - made.direct[b]).abs() / made.colour[b];
                            assert!(
                                off < facing_light_bound(),
                                "{name} z{zi} Sun {up} up, {around} rad round: lit afterwards {:.5}, as made {:.5} of {:.5}",
                                later.direct[b],
                                made.direct[b],
                                made.colour[b]
                            );
                        }
                        // From another bearing, with the Sun turned as far.
                        let by = 1.3;
                        let other = seen[2].look(turned(sun, by), COUNT_BEARING + by);
                        for b in 0..3 {
                            assert!((other.direct[b] - later.direct[b]).abs() < 1e-12);
                            let was = DVec3::from_array(later.colour_normal[b]);
                            let is = DVec3::from_array(other.colour_normal[b]);
                            assert!((turned(was, by) - is).length() < 1e-12);
                        }
                    }
                }
            }
        }
    }

    /// ★ **A PLANT THAT IS NOT ROUND IS COUNTED UNTIL ITS MEAN IS AS SURE AS A ROUND ONE'S**
    /// ([`Counting::sure`]). Twelve counts of the tuft stand, each begun somewhere else on
    /// the lattice, lit by a low Sun from eight sides: one count is from another by no more
    /// than [`patch_to_patch`], where one PATCH was 2.9 to 5.8 % from another. The spread of
    /// twelve is itself a draw, sure to one part in `√(2·11)`: two of those are allowed. An
    /// oak is sure after the fewest a spread can be measured on.
    /// ★ **THE COUNT'S STAND IS THE KIND'S FINEST MESH, FOR EVERY KIND** ([`COUNT_RUNG`]):
    /// the engine makes every kind's count on the rung named here, with no kind named, and
    /// that rung is the finest.
    #[test]
    fn the_count_stands_on_the_kinds_finest_mesh() {
        assert_eq!(COUNT_RUNG, 0);
        let engine = include_str!("../lib.rs");
        for end in ["0.0", "1.0"] {
            let call = format!("kind_mesh(k, mats, COUNT_RUNG, {end})");
            assert_eq!(
                engine.matches(&call).count(),
                1,
                "the engine does not count on `{call}`"
            );
        }
        // And on nothing else: the count's meshes are made in that one place.
        assert_eq!(engine.matches("canopy_job = Some(CanopyJob {").count(), 1);
    }

    /// The table's angles rise from straight down to the widest, and the shader reads the
    /// table at the same angles.
    #[test]
    fn the_tables_angles_are_the_shaders() {
        assert_eq!(table_zenith(0), 0.0);
        assert!((table_zenith(ZENITHS - 1) - widest_zenith()).abs() < 1e-12);
        assert!(widest_zenith() < std::f64::consts::FRAC_PI_2);
        for zi in 1..ZENITHS {
            assert!(table_zenith(zi) > table_zenith(zi - 1));
        }
        // The shader's place in the table for an angle, as it is written there.
        let shader = include_str!("../../../../shaders/globe.wgsl");
        for line in [
            format!(
                "const ZENITHS_DEG = array<f32, {}>({});",
                ZENITHS,
                ZENITHS_DEG.map(|d| format!("{d:?}")).join(", ")
            ),
            format!("for (var k = 1; k < {}; k++) {{", ZENITHS - 1),
            // The cover axis is read as `hidden_at` reads it.
            format!("const OPEN_FLOOR = {:?};", open_floor()),
            "let d_hi = -log(max(1.0 - s_hi * hid_hi, OPEN_FLOOR)) / s_hi;".to_string(),
            "out.a = select(depth, (1.0 - exp(-cover * depth)) / max(cover, 1.0e-6), cover > 1.0e-6);".to_string(),
            "if (zenith >= radians(ZENITHS_DEG[k])) { z0 = k; }".to_string(),
            "let zenith = min(acos(clamp(-down, -1.0, 1.0)), canopy.up.w);".to_string(),
            format!("(kind * {ZENITHS} + z0 + dz) * {AZIMUTHS} + a0 + da"),
            // The Sun heights a look's direct light is held at, and the read between them.
            format!(
                "const SUN_HEIGHTS_DEG = array<f32, {}>({});",
                SUN_HEIGHTS_DEG.len(),
                SUN_HEIGHTS_DEG.map(|d| format!("{d:?}")).join(", ")
            ),
            format!(
                "let per = half / {};",
                4 + SUN_HEIGHTS_DEG.len() + EYE_SHARES.len().div_ceil(4)
            ),
            // The eye heights inside a stand, the ground and the top either side, and the
            // read between two of them (`hidden_from`).
            format!(
                "const EYE_SHARES = array<f32, {}>(0.0, {}, 1.0);",
                EYE_SHARES.len() + 2,
                EYE_SHARES.map(|d| format!("{d:?}")).join(", ")
            ),
            format!("for (var k = 1; k < {}; k++) {{ if (eye >= EYE_SHARES[k]) {{ e0 = k; }} }}", EYE_SHARES.len() + 1),
            "let d = mix(-log(max(1.0 - s * a, OPEN_FLOOR)) / s, -log(max(1.0 - s * b, OPEN_FLOOR)) / s, w);".to_string(),
            "return (1.0 - exp(-s * d)) / s;".to_string(),
            format!("for (var k = 0; k < {}; k++) {{", SUN_HEIGHTS_DEG.len() - 1),
        ] {
            assert!(shader.contains(&line), "the shader does not hold `{line}`");
        }
    }

    /// ★ **THE TABLE READ BETWEEN ITS LINES, AGAINST DIRECT COUNTS AT ANGLES IT DOES NOT
    /// HOLD** (docs/46 row 118): a tuft and an oak, alone (cover 0) and as a full stand
    /// (cover 1), at two angles inside every interval, the first step from the vertical
    /// and the last toward the horizon included. The bound is the count's own chance error
    /// ([`patch_to_patch`]): a read finer than that cannot be told from the count.
    ///
    /// Held everywhere since the lines are placed by the criterion ([`ZENITHS_DEG`]); on
    /// the nine even lines a tuft within the first step from the vertical (5.0 % over) and
    /// an oak alone between 13 and 26 degrees (3.8 % over) were open.
    #[test]
    fn the_table_read_between_its_lines_is_the_count() {
        let mats = crate::materials::load();
        let bound = patch_to_patch();
        let mut worst = (0.0f64, String::new());
        for (name, txt, fol) in [
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            let count = |z: f64| {
                let t = DVec3::new(
                    z.sin() * COUNT_BEARING.cos(),
                    -z.cos(),
                    z.sin() * COUNT_BEARING.sin(),
                );
                let mut c = Counting::from(t, cell, DVec3::Y, (0, 0));
                while c.advance(&mesh, 4096) {}
                c.seen().map(|s| s.hidden_per_share)
            };
            let lines: Vec<[f64; SHARES.len()]> =
                (0..ZENITHS).map(|zi| count(table_zenith(zi))).collect();
            for zi in 0..ZENITHS - 1 {
                let (z0, z1) = (table_zenith(zi), table_zenith(zi + 1));
                for f in [0.375, 0.75] {
                    let z = z0 + (z1 - z0) * f;
                    let truth = count(z);
                    let (at, w) = read_between(z);
                    assert_eq!(at, zi);
                    for si in [0, SHARES.len() - 1] {
                        let read = lines[zi][si] + (lines[zi + 1][si] - lines[zi][si]) * w;
                        let by_angle = lines[zi][si] + (lines[zi + 1][si] - lines[zi][si]) * f;
                        let (miss, was) = (
                            (read / truth[si] - 1.0).abs(),
                            (by_angle / truth[si] - 1.0).abs(),
                        );
                        let what = format!(
                            "{name} at cover {} {:.1} deg from the vertical: read {read:.4}, counted {:.4} ({:.1} % off; by the angle {:.1} %)",
                            SHARES[si],
                            z.to_degrees(),
                            truth[si],
                            miss * 100.0,
                            was * 100.0
                        );
                        if miss > worst.0 {
                            worst = (miss, what.clone());
                        }
                        assert!(miss <= bound, "{what}; bound {:.2} %", bound * 100.0);
                        let _ = was;
                    }
                }
            }
        }
        println!("the worst read between lines: {}", worst.1);
        // And the shader reads the same way.
        let shader = include_str!("../../../../shaders/globe.wgsl");
        for line in [
            "let za = radians(ZENITHS_DEG[z0]);",
            "let tz = clamp((tan(zenith) - tan(za)) / (tan(zb) - tan(za)), 0.0, 1.0);",
            "let wz = select(1.0 - tz, tz, dz == 1);",
        ] {
            assert!(shader.contains(line), "the shader does not hold `{line}`");
        }
    }

    /// ★ **THE GRASS STAND IS ITS MEASURED STAND, SEEN FROM ABOVE** (docs/46 row 118;
    /// asked for by the Claude on Robin's Mac, 2026-12-27). The measurement: Shibayama
    /// 2001 (Grassland Science 47(3): 303-306), a perennial ryegrass stand of leaf area
    /// index 2.1 whose leaf area lies by inclination as its Fig. 2 shows (read off the
    /// chart, about a point of share a class: `scripts/make_grass_tuft.py`). Two things
    /// follow from it and are held:
    ///
    /// 1. the leaf area a unit of ground has over it, seen from straight above, is the
    ///    index times the mean cosine of the inclinations. The clump's own mesh, over the
    ///    ground a clump stands for, shows that;
    /// 2. what such a stand hides lies between what its leaves hide placed at random
    ///    (`1 - exp(-that area)`: each point of ground is under each leaf by chance) and
    ///    what they hide if none overlaps another (that area itself). Where its leaves
    ///    stood the paper does not say. The counted stand at full cover is between.
    ///
    /// Each within what one counted patch differs from the next (`patch_to_patch`).
    #[test]
    fn the_grass_stand_is_its_measured_stand_from_above() {
        const READ: [(f64, f64); 18] = [
            (0.0, 1.5),
            (5.0, 1.2),
            (10.0, 1.8),
            (15.0, 2.0),
            (20.0, 1.2),
            (25.0, 1.7),
            (30.0, 2.8),
            (35.0, 3.0),
            (40.0, 3.2),
            (45.0, 4.7),
            (50.0, 5.7),
            (55.0, 7.0),
            (60.0, 8.2),
            (65.0, 10.3),
            (70.0, 11.5),
            (75.0, 14.5),
            (80.0, 10.3),
            (85.0, 4.3),
        ];
        // The mean cosine of the inclination, even within a class.
        let total: f64 = READ.iter().map(|r| r.1).sum();
        let width = 5f64.to_radians();
        let mean_cos: f64 = READ
            .iter()
            .map(|&(low, share)| {
                let lo = low.to_radians();
                share * ((lo + width).sin() - lo.sin()) / width
            })
            .sum::<f64>()
            / total;
        let a = crate::assembly::compiled::parse(crate::assembly::compiled::GRASS_TUFT);
        let index = a.stand.as_ref().expect("a measured stand").leaf_area_index;
        assert_eq!(index, 2.1);
        let over = index * mean_cos;
        let mats = crate::materials::load();
        let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
        let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
        let ground = a.crown_m2("grass");
        let shown: f64 = mesh
            .indices
            .chunks(3)
            .map(|t| {
                let p = |i: usize| glam::Vec3::from(mesh.vertices[t[i] as usize].pos);
                f64::from(((p(1) - p(0)).cross(p(2) - p(0)) * 0.5).y.max(0.0))
            })
            .sum::<f64>()
            / ground;
        let mut count = Counting::new(count_toward(0), ground.sqrt(), DVec3::Y);
        while count.advance(&mesh, 4096) {}
        let hides = count.seen()[SHARES.len() - 1].hidden_per_share;
        let (random, apart) = (1.0 - (-over).exp(), over.min(1.0));
        println!(
            "measured: leaf area index {index}, mean cosine {mean_cos:.4}, so {over:.4} of leaf over a unit of ground from above; the clump shows {shown:.4}; a full stand hides {hides:.4} (leaves at random {random:.4}, none overlapping {apart:.4})"
        );
        let chance = patch_to_patch();
        assert!(
            (shown / over - 1.0).abs() <= chance,
            "{shown} against {over}"
        );
        assert!(
            hides >= random * (1.0 - chance) && hides <= apart * (1.0 + chance),
            "{hides} outside {random}..{apart}"
        );
    }

    /// The grass clump as it stood before its blades were bent as measured: 32 straight
    /// blades, splayed a little.
    const SPLAYED_CLUMP: &str = include_str!("testdata/splayed-clump.json");

    #[test]
    fn a_count_goes_on_until_the_suns_light_on_it_is_sure() {
        let mats = crate::materials::load();
        for (name, txt, fol) in [
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
            // Straight blades a little off upright: from above the Sun's light on them is
            // on thin slivers, and the count takes longer to be sure of it.
            ("splayed", SPLAYED_CLUMP, "grass"),
        ] {
            let a = crate::assembly::Assembly::from_json(txt).expect("an assembly");
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            let counts: Vec<Counting> = (0..12i64)
                .map(|at| {
                    let mut c = Counting::from(count_toward(0), cell, DVec3::Y, (at * 37, at * 91));
                    while c.advance(&mesh, 4096) {}
                    c
                })
                .collect();
            let patches: Vec<usize> = counts.iter().map(|c| c.patches()).collect();
            println!("{name}: patches a count took {patches:?}");
            {
                let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
                for v in &mesh.vertices {
                    for c in 0..3 {
                        lo[c] = lo[c].min(v.pos[c]);
                        hi[c] = hi[c].max(v.pos[c]);
                    }
                }
                println!(
                    "{name}: crown {:.5} m2 (cell {cell:.4} m), mesh spans {lo:.3?} to {hi:.3?} m, {} triangles",
                    a.crown_m2(fol),
                    mesh.indices.len() / 3
                );
            }
            println!(
                "{name}: from straight above a stand hides, of the ground its crowns stand on, {:.4?} at cover {SHARES:?}",
                counts[0].seen().map(|s| s.hidden_per_share)
            );
            if name == "splayed" {
                assert!(
                    patches.iter().all(|&p| p > 2),
                    "splayed blades took {patches:?}"
                );
            } else {
                assert!(patches.iter().all(|&p| p == 2), "{name} took {patches:?}");
            }
            let allowed = patch_to_patch() * (1.0 + 2.0 / (2.0f64 * 11.0).sqrt());
            for up in [13.0f64, 9.0] {
                for side in 0..8 {
                    let around = side as f64 * 0.8;
                    let sun = DVec3::new(
                        up.to_radians().cos() * around.cos(),
                        up.to_radians().sin(),
                        up.to_radians().cos() * around.sin(),
                    );
                    let each: Vec<f64> = counts
                        .iter()
                        .map(|c| {
                            let l = c.seen()[4].look(sun, COUNT_BEARING);
                            l.direct[1] / l.colour[1]
                        })
                        .collect();
                    let mean = each.iter().sum::<f64>() / 12.0;
                    let sd = (each.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / 11.0).sqrt();
                    println!(
                        "  {name} Sun {up} up, side {side}: {:.2} % between counts",
                        100.0 * sd / mean
                    );
                    assert!(
                        sd / mean <= allowed,
                        "{name}, Sun {up} up, side {side}: one count is {:.4} from another, allowed {allowed:.4}",
                        sd / mean
                    );
                }
            }
        }
    }

    /// **How far one patch's look is from another's of the same stand**, which is what is
    /// left to chance (where each plant stands in its cell, its size, its turn): under one
    /// part in fifty of the hidden share at every cover fraction, over twelve patches.
    /// That spread is the bound the device's gate holds the picture to
    /// (`a_stand_as_plants_and_as_its_mean_are_one_brightness`).
    #[test]
    fn one_patch_stands_for_the_stand() {
        let m = ball(4.0);
        let sun = DVec3::new(0.5, 0.75f64.sqrt(), 0.0);
        let all: Vec<[Look; SHARES.len()]> = (0..12)
            .map(|i| looks_from(&m, 4.0, DVec3::NEG_Y, sun, (i * 12, i * 29)))
            .collect();
        for (si, share) in SHARES.iter().enumerate() {
            let spread = |of: &dyn Fn(&Look) -> f64| {
                let v: Vec<f64> = all.iter().map(|l| of(&l[si])).collect();
                let mean = v.iter().sum::<f64>() / v.len() as f64;
                (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / v.len() as f64).sqrt() / mean
            };
            let (hidden, light) = (spread(&|l| l.hidden_per_share), spread(&|l| l.direct[0]));
            println!(
                "share {share}: hidden {:.4} of a crown to {hidden:.4}, light to {light:.4}",
                all[0][si].hidden_per_share
            );
            assert!(hidden < patch_to_patch() && light < patch_to_patch());
        }
    }

    /// Two classes of land and one of liquid, on a raster 8 by 4.
    /// One patch of a stand read a second way: the patch's own plants, where the count stands
    /// them, and copies of the patch laid out around it as far as any plant's top can be seen
    /// over the ground, so that nothing is wrapped; a ray from each of the count's ground
    /// samples toward the eye, and on it each plant's surface farthest up the ray from the
    /// ground point. Then the count's chance law. For each of [`SHARES`]: the ground hidden
    /// per share, the Sun's light on what is seen and its colour (bands summed).
    fn a_patch_by_rays(mesh: &Mesh, cell: f64, toward: DVec3, sun: DVec3) -> Vec<[f64; 3]> {
        a_patch_by_rays_at(mesh, cell, toward, sun, &SHARES)
    }

    /// [`a_patch_by_rays`] at any covers.
    fn a_patch_by_rays_at(
        mesh: &Mesh,
        cell: f64,
        toward: DVec3,
        sun: DVec3,
        shares: &[f64],
    ) -> Vec<[f64; 3]> {
        a_patch_by_rays_under(mesh, cell, toward, sun, shares, &[]).0
    }

    /// [`a_patch_by_rays_at`], and with it what the patch hides a unit of cover from eyes
    /// INSIDE the stand, `eyes_m` over the ground (by eye, by share): each ray followed
    /// from its ground point only as high as the eye.
    fn a_patch_by_rays_under(
        mesh: &Mesh,
        cell: f64,
        toward: DVec3,
        sun: DVec3,
        shares: &[f64],
        eyes_m: &[f64],
    ) -> (Vec<[f64; 3]>, Vec<Vec<f64>>) {
        let mut under = vec![vec![0.0f64; shares.len()]; eyes_m.len()];
        let mut lows: Vec<f64> = Vec::new();
        let v = toward.normalize();
        let across = CELLS as f64 * cell;
        let side = CELLS as usize * SAMPLES_A_CELL;
        // Straight down there is no sideways to the line: any level axis will do.
        let e1 = v.cross(DVec3::Y).try_normalize().unwrap_or(DVec3::X);
        let e2 = e1.cross(v);
        struct Stood {
            pts: Vec<DVec3>,
            nrm: Vec<DVec3>,
            uw: Vec<[f64; 2]>,
            lo: [f64; 2],
            hi: [f64; 2],
        }
        let mut reach = 0.0f64;
        let stood: Vec<Stood> = (0..CELLS * CELLS)
            .map(|i| {
                let (cx, cz) = (i % CELLS, i / CELLS);
                let at = DVec3::new(
                    (cx as f64 + cell_unit(cx, cz, 1)) * cell,
                    0.0,
                    (cz as f64 + cell_unit(cx, cz, 2)) * cell,
                );
                let turn =
                    glam::DQuat::from_rotation_y(cell_unit(cx, cz, 3) * std::f64::consts::TAU);
                let size = 0.75 + 0.5 * cell_unit(cx, cz, 4);
                let pts: Vec<DVec3> = mesh
                    .vertices
                    .iter()
                    .map(|x| {
                        at + turn
                            * (DVec3::new(x.pos[0] as f64, x.pos[1] as f64, x.pos[2] as f64) * size)
                    })
                    .collect();
                let nrm = mesh
                    .vertices
                    .iter()
                    .map(|x| turn * DVec3::new(x.nrm[0] as f64, x.nrm[1] as f64, x.nrm[2] as f64))
                    .collect();
                let uw: Vec<[f64; 2]> = pts.iter().map(|p| [p.dot(e1), p.dot(e2)]).collect();
                let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
                for (q, p) in uw.iter().zip(&pts) {
                    for k in 0..2 {
                        lo[k] = lo[k].min(q[k]);
                        hi[k] = hi[k].max(q[k]);
                    }
                    // How far over the ground a point is seen from where it stands.
                    let fall = p.y / -v.y * (1.0 - v.y * v.y).sqrt();
                    reach = reach.max(fall + (*p - at).length());
                }
                Stood {
                    pts,
                    nrm,
                    uw,
                    lo,
                    hi,
                }
            })
            .collect();
        let copies = (reach / across).ceil() as i64 + 1;
        let mut sums = vec![[0.0f64; 3]; shares.len()];
        let mut seen: Vec<(f64, f64, f64)> = Vec::new();
        for iz in 0..side {
            for ix in 0..side {
                let g = DVec3::new(
                    (ix as f64 + 0.5) * across / side as f64,
                    0.0,
                    (iz as f64 + 0.5) * across / side as f64,
                );
                let q = [g.dot(e1), g.dot(e2)];
                seen.clear();
                lows.clear();
                for plant in &stood {
                    let mut best: Option<(f64, f64, f64)> = None;
                    let mut low = f64::INFINITY;
                    for j in -copies..=copies {
                        for i in -copies..=copies {
                            let off = DVec3::new(i as f64 * across, 0.0, j as f64 * across);
                            let r = [q[0] - off.dot(e1), q[1] - off.dot(e2)];
                            if (0..2).any(|k| r[k] < plant.lo[k] || r[k] > plant.hi[k]) {
                                continue;
                            }
                            for tri in mesh.indices.chunks(3) {
                                let t = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                                let c = t.map(|n| plant.uw[n]);
                                if (0..2).any(|k| {
                                    r[k] < c[0][k].min(c[1][k]).min(c[2][k])
                                        || r[k] > c[0][k].max(c[1][k]).max(c[2][k])
                                }) {
                                    continue;
                                }
                                let edge = |a: [f64; 2], b: [f64; 2]| {
                                    (b[0] - a[0]) * (r[1] - a[1]) - (r[0] - a[0]) * (b[1] - a[1])
                                };
                                let area = (c[1][0] - c[0][0]) * (c[2][1] - c[0][1])
                                    - (c[2][0] - c[0][0]) * (c[1][1] - c[0][1]);
                                if area.abs() < 1e-18 {
                                    continue;
                                }
                                let w = [
                                    edge(c[1], c[2]) / area,
                                    edge(c[2], c[0]) / area,
                                    edge(c[0], c[1]) / area,
                                ];
                                if w.iter().any(|&w| w < 0.0) {
                                    continue;
                                }
                                let p = plant.pts[t[0]] * w[0]
                                    + plant.pts[t[1]] * w[1]
                                    + plant.pts[t[2]] * w[2]
                                    + off;
                                // How far up the ray from the ground point the surface is.
                                let up_the_ray = (p - g).dot(-v);
                                low = low.min(p.y);
                                if best.is_some_and(|b| b.0 >= up_the_ray) {
                                    continue;
                                }
                                let mut n = (plant.nrm[t[0]] * w[0]
                                    + plant.nrm[t[1]] * w[1]
                                    + plant.nrm[t[2]] * w[2])
                                    .normalize_or(DVec3::Y);
                                let vs = t.map(|n| &mesh.vertices[n]);
                                if vs[0].rough < -1.5 && n.dot(v) > 0.0 {
                                    n = -n;
                                }
                                let colour: f64 = (0..3)
                                    .map(|b| {
                                        vs[0].col[b] as f64 * w[0]
                                            + vs[1].col[b] as f64 * w[1]
                                            + vs[2].col[b] as f64 * w[2]
                                    })
                                    .sum();
                                best = Some((up_the_ray, colour * n.dot(sun).max(0.0), colour));
                            }
                        }
                    }
                    seen.extend(best);
                    if best.is_some() {
                        lows.push(low);
                    }
                }
                for (sum, eye) in under.iter_mut().zip(eyes_m) {
                    let k = lows.iter().filter(|low| *low <= eye).count() as i32;
                    for (sum, &s) in sum.iter_mut().zip(shares) {
                        *sum += if s > 0.0 {
                            1.0 - (1.0 - s).powi(k)
                        } else {
                            k as f64
                        };
                    }
                }
                seen.sort_by(|a, b| b.0.total_cmp(&a.0));
                for (sum, &s) in sums.iter_mut().zip(shares) {
                    let mut open = 1.0;
                    for shown in &seen {
                        let chance = if s > 0.0 { s * open } else { 1.0 };
                        sum[0] += chance;
                        sum[1] += chance * shown.1;
                        sum[2] += chance * shown.2;
                        open *= 1.0 - s;
                    }
                }
            }
        }
        let samples = (side * side) as f64;
        for row in &mut under {
            for (sum, &s) in row.iter_mut().zip(shares) {
                *sum /= if s > 0.0 { s * samples } else { samples };
            }
        }
        (
            sums.iter()
                .zip(shares)
                .map(|(sum, &s)| {
                    let stood_on = if s > 0.0 { s * samples } else { samples };
                    [sum[0] / stood_on, sum[1] / sum[0], sum[2] / sum[0]]
                })
                .collect(),
            under,
        )
    }

    /// ★ **THE TABLE READ AT ANY LINE OF SIGHT IS THE COUNT MADE AT THAT LINE** (docs/46 row
    /// 118, 2026-12-28; decided by the Claude on Robin's Mac). For the grass clump and the
    /// oak, on the mesh the count stands on: at every degree from straight down to 88, what
    /// the table says a stand hides at covers a quarter to whole, read between its lines
    /// as the device reads it ([`read_between`]), is within what one counted patch differs
    /// from the next ([`patch_to_patch`]) of the count made along that very line; and so is
    /// its light (its colour, and its direct light under a Sun 22.9 and 46 degrees up from
    /// the eye's side and from behind), a look counting as no less than a level sheet of
    /// its own colour. Both are the mean of the same eight patches, so that what is judged
    /// is the read between lines and not one patch against another. (Seen failing on the
    /// nine lines that stopped at 78.5 degrees: see the ledger.)
    #[test]
    #[ignore = "counts ninety lines of two kinds: minutes"]
    fn the_table_read_at_any_line_is_the_count_at_that_line() {
        let mats = crate::materials::load();
        let lum = |d: [f64; 3]| 0.2126 * d[0] + 0.7152 * d[1] + 0.0722 * d[2];
        let bound = patch_to_patch();
        let mut worst = Vec::new();
        for (name, txt, fol) in [
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let ((_, sectors0), sides0) = crate::terra::flora::rung_cut(0);
            let mesh = a.mesh_resolved(&mats, sides, round, (sides0, sectors0), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            // `(hides, light and its floor)` by cover then light, along a line `z` from
            // straight down.
            const PATCHES: usize = 8;
            let along = |z: f64| {
                let toward = DVec3::new(
                    z.sin() * COUNT_BEARING.cos(),
                    -z.cos(),
                    z.sin() * COUNT_BEARING.sin(),
                );
                let mut out = vec![(0.0f64, 0.0f64); (SHARES.len() - 1) * 6];
                for patch in 0..PATCHES {
                    let mut count =
                        Counting::from(toward, cell, DVec3::Y, (patch as i64 * CELLS, 0));
                    while count.patches() == 0 {
                        count.advance(&mesh, 4096);
                    }
                    for (si, one) in count.seen().iter().enumerate().skip(1) {
                        let o = &mut out[(si - 1) * 6..si * 6];
                        let h = (SHARES[si] * one.hidden_per_share).min(1.0);
                        let flat = lum(one.colour);
                        let mut put = |k: usize, v: f64, floor: f64| {
                            o[k].0 += v / PATCHES as f64;
                            o[k].1 += floor / PATCHES as f64;
                        };
                        put(0, h, h);
                        put(1, flat, flat);
                        let mut k = 2;
                        for sun_deg in [22.9f64, 46.0] {
                            let up = sun_deg.to_radians();
                            for ai in [0, AZIMUTHS - 1] {
                                let d = lum(one
                                    .look(DVec3::new(up.cos(), up.sin(), 0.0), table_bearing(ai))
                                    .direct);
                                put(k, d, d.max(flat * up.sin()));
                                k += 1;
                            }
                        }
                    }
                }
                out
            };
            let table: Vec<_> = (0..ZENITHS).map(|zi| along(table_zenith(zi))).collect();
            for deg in 0..=88usize {
                let z = (deg as f64).to_radians();
                let (zi, w) = read_between(z);
                let there = along(z);
                for (k, t) in there.iter().enumerate() {
                    let read = table[zi][k].0 + (table[zi + 1][k].0 - table[zi][k].0) * w;
                    let off = (read - t.0) / t.1;
                    if off.abs() > bound {
                        worst.push((off.abs(), format!(
                            "{name} at {deg} deg, cover {}, {}: the table reads {read:.4}, the count there {:.4} ({:+.2} %)",
                            SHARES[k / 6 + 1],
                            ["what it hides", "its colour", "Sun 22.9 near", "Sun 22.9 far", "Sun 46 near", "Sun 46 far"][k % 6],
                            t.0,
                            off * 100.0
                        )));
                    }
                }
            }
        }
        worst.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        for (_, line) in worst.iter().take(12) {
            println!("{line}");
        }
        assert!(
            worst.is_empty(),
            "{} reads of the table are farther than {:.2} % from the count made at the line",
            worst.len(),
            bound * 100.0
        );
    }

    /// ★ **THE TABLE READ AT A THIN COVER IS THE STAND AT THAT COVER** (docs/46 row 118,
    /// 2026-12-28; the condition the Claude on Robin's Mac set on reading the cover axis in
    /// `-ln(1 - hidden)`). Grass, oak and spruce, the count's mesh, every line the table
    /// holds: at covers 0.05, 0.1, 0.15 and 0.2 what the table says the stand hides
    /// ([`hidden_at`], between the plant alone and a quarter cover) is within
    /// [`patch_to_patch`] of the same patch thinned to that cover and seen by rays. No
    /// number here belongs to a kind.
    #[test]
    #[ignore = "rays through three stands along every line: minutes; run with --release"]
    fn the_table_read_at_a_thin_cover_is_the_stand_at_that_cover() {
        let mats = crate::materials::load();
        let bound = patch_to_patch();
        let thin = [0.05, 0.1, 0.15, 0.2];
        let mut failed = Vec::new();
        for (name, txt, fol) in [
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
            (
                "spruce",
                crate::assembly::compiled::CONIFER_TREE_SPRUCE,
                "conifer_foliage",
            ),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            let mut worst = (0.0f64, String::new());
            // An instrument's convenience: only these lines.
            let only: Option<Vec<usize>> = std::env::var("THIN_LINES")
                .ok()
                .map(|l| l.split(',').filter_map(|i| i.parse().ok()).collect());
            for zi in (0..ZENITHS).filter(|zi| only.as_ref().is_none_or(|o| o.contains(zi))) {
                let mut count = Counting::from(count_toward(zi), cell, DVec3::Y, (0, 0));
                while count.patches() == 0 {
                    count.advance(&mesh, 4096);
                }
                let per_share = count.seen().map(|one| one.hidden_per_share);
                let by_rays = a_patch_by_rays_at(&mesh, cell, count_toward(zi), DVec3::Y, &thin);
                for (s, r) in thin.iter().zip(&by_rays) {
                    let (read, there) = (hidden_at(per_share, *s), (s * r[0]).min(1.0));
                    let off = (read - there) / there;
                    let what = format!(
                        "{name} at {:.0} deg, cover {s}: the table reads {read:.4}, the stand hides {there:.4} ({:+.2} %)",
                        ZENITHS_DEG[zi],
                        off * 100.0
                    );
                    if off.abs() > worst.0 {
                        worst = (off.abs(), what.clone());
                    }
                    if off.abs() > bound {
                        failed.push(what);
                    }
                }
            }
            println!("the worst, {}", worst.1);
        }
        assert!(
            failed.is_empty(),
            "{} reads out of {:.2} %:\n{}",
            failed.len(),
            bound * 100.0,
            failed.join("\n")
        );
    }

    /// What the lines of sight are held to, counted along every degree from straight down
    /// to 89 with nothing held: by degree, `(what a stand hides at each cover, the lone
    /// plant's by its own ground; each light and the floor it is held against)`, of the
    /// three kinds the table holds on the mesh the count stands on, the mean of `patches`
    /// patches of each stand (one patch's own roughness from degree to degree is about the
    /// bound itself). And the seconds one patch took, by kind and degree.
    #[allow(clippy::type_complexity)]
    fn by_the_degree(patches: usize) -> (Vec<Vec<f64>>, Vec<Vec<(f64, f64)>>, Vec<Vec<f64>>) {
        let mats = crate::materials::load();
        let lum = |d: [f64; 3]| 0.2126 * d[0] + 0.7152 * d[1] + 0.0722 * d[2];
        let (mut hides, mut lights, mut took) =
            (vec![Vec::new(); 90], vec![Vec::new(); 90], Vec::new());
        for (txt, fol) in [
            (
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
            (
                crate::assembly::compiled::CONIFER_TREE_SPRUCE,
                "conifer_foliage",
            ),
            (crate::assembly::compiled::GRASS_TUFT, "grass"),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let ((_, sectors0), sides0) = crate::terra::flora::rung_cut(0);
            let mesh = a.mesh_resolved(&mats, sides, round, (sides0, sectors0), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            let mut secs = Vec::new();
            for deg in 0..90usize {
                let z = (deg as f64).to_radians();
                let toward = DVec3::new(
                    z.sin() * COUNT_BEARING.cos(),
                    -z.cos(),
                    z.sin() * COUNT_BEARING.sin(),
                );
                let t = std::time::Instant::now();
                let mut h = vec![0.0f64; SHARES.len()];
                let mut l = Vec::<(f64, f64)>::new();
                for patch in 0..patches {
                    let mut count =
                        Counting::from(toward, cell, DVec3::Y, (patch as i64 * CELLS, 0));
                    while count.patches() == 0 {
                        count.advance(&mesh, 4096);
                    }
                    if patch == 0 {
                        secs.push(t.elapsed().as_secs_f64());
                    }
                    let mut k = 0;
                    let mut put = |l: &mut Vec<(f64, f64)>, v: (f64, f64)| {
                        if patch == 0 {
                            l.push((0.0, 0.0));
                        }
                        l[k].0 += v.0 / patches as f64;
                        l[k].1 += v.1 / patches as f64;
                        k += 1;
                    };
                    for (si, one) in count.seen().iter().enumerate() {
                        h[si] += if si == 0 {
                            one.hidden_per_share
                        } else {
                            (SHARES[si] * one.hidden_per_share).min(1.0)
                        } / patches as f64;
                        let flat = lum(one.colour);
                        put(&mut l, (flat, flat));
                        for sun_deg in [7.3f64, 22.9, 46.0, 70.9] {
                            let up = sun_deg.to_radians();
                            for ai in [0, AZIMUTHS / 2, AZIMUTHS - 1] {
                                let d = lum(one
                                    .look(DVec3::new(up.cos(), up.sin(), 0.0), table_bearing(ai))
                                    .direct);
                                put(&mut l, (d, d.max(flat * up.sin())));
                            }
                        }
                    }
                }
                hides[deg].extend(h);
                lights[deg].extend(l);
            }
            took.push(secs);
        }
        (hides, lights, took)
    }

    /// The fewest of the degrees, each the farthest from the last, at which what is read
    /// between two (by the tangent of the angle, or by the angle) is within what one
    /// counted patch differs from the next of what is counted at the degree itself.
    fn fewest_lines(
        hides: &[Vec<f64>],
        lights: &[Vec<(f64, f64)>],
        tangent: bool,
        with: (bool, bool),
    ) -> Vec<usize> {
        let bound = patch_to_patch();
        let x = |i: usize| {
            let z = (i as f64).to_radians();
            if tangent {
                z.tan()
            } else {
                z
            }
        };
        let holds = |from: usize, to: usize| {
            (from + 1..to).all(|m| {
                let w = (x(m) - x(from)) / (x(to) - x(from));
                (!with.0
                    || (0..hides[m].len()).all(|k| {
                        let read = hides[from][k] + (hides[to][k] - hides[from][k]) * w;
                        (read - hides[m][k]).abs() <= bound * hides[m][k]
                    }))
                    && (!with.1
                        || (0..lights[m].len()).all(|k| {
                            let read =
                                lights[from][k].0 + (lights[to][k].0 - lights[from][k].0) * w;
                            (read - lights[m][k].0).abs() <= bound * lights[m][k].1
                        }))
            })
        };
        let mut at = vec![0usize];
        while *at.last().unwrap() < hides.len() - 1 {
            let from = *at.last().unwrap();
            let to = (from + 1..hides.len())
                .take_while(|&to| holds(from, to))
                .last()
                .unwrap_or(from + 1);
            at.push(to);
        }
        at
    }

    /// ★ **THE LINES OF SIGHT ARE THE FEWEST THAT HOLD EVERY LOOK** ([`ZENITHS_DEG`]): found
    /// again from the count, every degree from straight down to 89, the mean of eight
    /// patches of each kind's stand.
    #[test]
    #[ignore = "counts ninety lines of three kinds eight times: minutes"]
    fn the_lines_of_sight_are_the_fewest_that_hold_every_look() {
        let (hides, lights, _) = by_the_degree(8);
        let found: Vec<f64> = fewest_lines(&hides, &lights, true, (true, true))
            .iter()
            .map(|&d| d as f64)
            .collect();
        println!("{found:?}");
        assert_eq!(found, ZENITHS_DEG.to_vec());
        // Read by the angle itself the same criterion asks for more lines.
        assert!(fewest_lines(&hides, &lights, false, (true, true)).len() > found.len());
    }

    /// ★ **A COUNTED TABLE THAT IS NOT THIS BUILD'S IS REFUSED** (docs/46 row 118,
    /// 2026-12-28). A table packed under a key comes back whole under that key and for the
    /// kinds it was made for, and as NOTHING under any other key (other inputs: a mesh, a
    /// line, a cover, the count's code), for another number of kinds, cut short, with a byte
    /// more, with a number that is not finite, or when the file is something else. And the
    /// key turns on the inputs' hash and on the kinds.
    #[test]
    fn a_counted_table_that_is_not_this_builds_is_refused() {
        let kinds = crate::terra::flora::grown();
        let room = kinds.len();
        let mut made = counted(&[], room);
        for (i, v) in made.looks.iter_mut().flatten().enumerate() {
            *v = (i % 977) as f32 / 977.0;
        }
        for (i, v) in made.beams.iter_mut().enumerate() {
            *v = i as f32;
        }
        let key = key(&kinds);
        assert_eq!(key.len(), 32);
        let file = pack(&made, &key);
        assert_eq!(unpack(&file, &key, room).as_ref(), Some(&made));
        // Other inputs, other kinds.
        let other = key_of("another build's inputs", &kinds);
        assert_ne!(other, key);
        assert_ne!(key_of(env!("CANOPY_INPUTS_KEY"), &kinds[..room - 1]), key);
        assert_eq!(unpack(&file, &other, room), None);
        assert_eq!(unpack(&pack(&made, &other), &key, room), None);
        assert_eq!(unpack(&file, &key, room - 1), None);
        // Cut short, a byte more, something else, nothing.
        assert_eq!(unpack(&file[..file.len() - 1], &key, room), None);
        assert_eq!(unpack(&[&file[..], &[0]].concat(), &key, room), None);
        assert_eq!(unpack(b"<!doctype html><html></html>", &key, room), None);
        assert_eq!(unpack(&[], &key, room), None);
        // A number that is not one.
        let mut bad = made.clone();
        bad.looks[7][2] = f32::NAN;
        assert_eq!(unpack(&pack(&bad, &key), &key, room), None);
    }

    /// ★ **A COARSER LEVEL OF A PLANT HIDES WHAT ITS FINEST HIDES, ALONG EVERY LINE** (docs/46
    /// row 118, 2026-12-28; decided by the Claude on Robin's Mac; docs/73 §8 rule 3, each
    /// level the integral of the one below). An oak and a spruce at each coarser rung of the
    /// ladder, on every line of the table, the same two patches as the finest: alone, each
    /// hides what the finest hides to within [`patch_to_patch`] of it; as a stand at each
    /// cover, to within [`patch_to_patch`] of the ground, in points of it (docs/73 §2b).
    ///
    /// Seen failing while a round part was swollen by one number, to keep the outline it
    /// shows along its axis (`assembly::same_outline`): its side rose and widened with it.
    #[test]
    #[ignore = "two kinds counted at four rungs along every line: a minute; run with --release"]
    fn a_coarser_level_hides_what_the_finest_hides_along_every_line() {
        let mats = crate::materials::load();
        let mut failed = Vec::new();
        for (name, txt, fol) in [
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
            (
                "spruce",
                crate::assembly::compiled::CONIFER_TREE_SPRUCE,
                "conifer_foliage",
            ),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let cell = a.crown_m2(fol).sqrt();
            let ((_, sectors0), sides0) = crate::terra::flora::rung_cut(0);
            let hides = |rung: usize, zi: usize| {
                let (round, sides) = crate::terra::flora::rung_cut(rung);
                let mesh = a.mesh_resolved(&mats, sides, round, (sides0, sectors0), None, 0.0);
                let mut out = [0.0f64; SHARES.len()];
                for patch in 0..2i64 {
                    let mut count =
                        Counting::from(count_toward(zi), cell, DVec3::Y, (patch * CELLS, 0));
                    while count.patches() == 0 {
                        count.advance(&mesh, 4096);
                    }
                    for (o, one) in out.iter_mut().zip(count.seen()) {
                        *o += one.hidden_per_share / 2.0;
                    }
                }
                out
            };
            for rung in 1..crate::terra::flora::RUNG_SECTORS.len() {
                let mut worst = (0.0f64, 0.0f64);
                for zi in 0..ZENITHS {
                    let (fine, coarse) = (hides(0, zi), hides(rung, zi));
                    let alone = coarse[0] / fine[0] - 1.0;
                    worst.0 = if alone.abs() > worst.0.abs() {
                        alone
                    } else {
                        worst.0
                    };
                    if alone.abs() > patch_to_patch() {
                        failed.push(format!(
                            "{name}, rung {rung}, {:.0} deg, alone: {:+.2} %",
                            ZENITHS_DEG[zi],
                            alone * 100.0
                        ));
                    }
                    for si in 1..SHARES.len() {
                        let off =
                            (SHARES[si] * coarse[si]).min(1.0) - (SHARES[si] * fine[si]).min(1.0);
                        worst.1 = if off.abs() > worst.1.abs() {
                            off
                        } else {
                            worst.1
                        };
                        if off.abs() > patch_to_patch() {
                            failed.push(format!(
                                "{name}, rung {rung}, {:.0} deg, cover {}: {:+.2} points",
                                ZENITHS_DEG[zi],
                                SHARES[si],
                                off * 100.0
                            ));
                        }
                    }
                }
                println!(
                    "{name}, rung {rung}: the worst alone {:+.2} %, the worst stand {:+.2} points",
                    worst.0 * 100.0,
                    worst.1 * 100.0
                );
            }
        }
        assert!(
            failed.is_empty(),
            "{} out of bound:\n{}",
            failed.len(),
            failed.join("\n")
        );
    }

    /// ★ **ONE COUNT SERVES EVERY EYE HEIGHT** (docs/46 row 118, 2026-12-28): what a count
    /// says the stand hides from an eye at a share of its top ([`Seen::hidden_under`], from
    /// the lowest surface over each sample) is, to the last bit of the sum, what a count of
    /// only the slab under that height hides ([`Counting::below`]). A tuft and an oak, a
    /// steep line and a flat one, every cover.
    #[test]
    fn one_count_holds_what_every_slab_hides() {
        let mats = crate::materials::load();
        for txt in [
            crate::assembly::compiled::GRASS_TUFT,
            crate::assembly::compiled::BROADLEAF_TREE_OAK,
        ] {
            let a = crate::assembly::compiled::parse(txt);
            // The coarsest mesh: the rule is the count's, not the mesh's.
            let (round, sides) =
                crate::terra::flora::rung_cut(crate::terra::flora::RUNG_SECTORS.len() - 1);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = 1.0;
            for zi in [2, ZENITHS - 2] {
                let mut whole = Counting::from(count_toward(zi), cell, DVec3::Y, (0, 0));
                while whole.patches() == 0 {
                    whole.advance(&mesh, 4096);
                }
                assert!(whole.top_m() > 0.0);
                for (hi, share) in EYE_SHARES.iter().enumerate().step_by(5) {
                    let mut slab = Counting::from(count_toward(zi), cell, DVec3::Y, (0, 0))
                        .below(share * whole.top_m());
                    while slab.patches() == 0 {
                        slab.advance(&mesh, 4096);
                    }
                    for (w, s) in whole.seen().iter().zip(slab.seen()) {
                        let (one, other) = (w.hidden_under[hi], s.hidden_per_share);
                        assert!(
                            (one - other).abs() <= 1e-9 * other.max(1.0),
                            "line {zi}, eye at {share} of the top: one count says {one}, the slab {other}"
                        );
                        assert!(
                            one <= w.hidden_per_share * (1.0 + 1e-9),
                            "line {zi} eye {share}: under {one} whole {}",
                            w.hidden_per_share
                        );
                    }
                }
            }
        }
    }

    /// ★ **THE TABLE READ FROM AN EYE INSIDE A STAND IS THE STAND SEEN FROM THERE** (docs/46
    /// row 118, 2026-12-28; decided by the Claude on Robin's Mac). Grass and oak, the
    /// count's mesh, every line the table holds out to 88 degrees, from eyes at a
    /// twentieth, a tenth and a half of the stand's top and above it: what the table says
    /// the stand hides at covers 0.1, 0.25, 0.5 and 1 ([`hidden_from`]) against rays through
    /// the same patch followed only as high as the eye. The bound is [`patch_to_patch`] of
    /// the ground, in points of it: what reaches the picture is a share of a pixel.
    #[test]
    #[ignore = "rays through two stands along thirteen lines: tens of minutes; run with --release"]
    fn the_table_read_from_an_eye_inside_a_stand_is_the_stand_seen_from_there() {
        let mats = crate::materials::load();
        let covers = [0.1, 0.25, 0.5, 1.0];
        let eyes = [0.05, 0.1, 0.5, 1.5];
        let only: Option<Vec<usize>> = std::env::var("EYE_LINES")
            .ok()
            .map(|l| l.split(',').filter_map(|i| i.parse().ok()).collect());
        let mut failed = Vec::new();
        for (name, txt, fol) in [
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            let mut worst = (0.0f64, String::new());
            for zi in (0..ZENITHS - 1).filter(|zi| only.as_ref().is_none_or(|o| o.contains(zi))) {
                let mut count = Counting::from(count_toward(zi), cell, DVec3::Y, (0, 0));
                while count.patches() == 0 {
                    count.advance(&mesh, 4096);
                }
                let seen = count.seen();
                let whole = [0, 1, 2, 3, 4].map(|si| seen[si].hidden_per_share);
                let under: Vec<[f64; SHARES.len()]> = (0..EYE_SHARES.len())
                    .map(|hi| [0, 1, 2, 3, 4].map(|si| seen[si].hidden_under[hi]))
                    .collect();
                let eyes_m = eyes.map(|e| e * count.top_m());
                let (_, by_rays) = a_patch_by_rays_under(
                    &mesh,
                    cell,
                    count_toward(zi),
                    DVec3::Y,
                    &covers,
                    &eyes_m,
                );
                for (e, rays) in eyes.iter().zip(&by_rays) {
                    for (s, r) in covers.iter().zip(rays) {
                        let (read, there) = (hidden_from(whole, &under, *e, *s), (s * r).min(1.0));
                        let off = read - there;
                        let what = format!(
                            "{name} at {:.0} deg, eye at {e} of the top, cover {s}: the table reads {read:.4}, the stand hides {there:.4} ({:+.2} points)",
                            ZENITHS_DEG[zi],
                            off * 100.0
                        );
                        if off.abs() > worst.0 {
                            worst = (off.abs(), what.clone());
                        }
                        if off.abs() > patch_to_patch() {
                            failed.push(what);
                        }
                    }
                }
            }
            println!("the worst, {}", worst.1);
        }
        assert!(
            failed.is_empty(),
            "{} reads out of {:.2} points:\n{}",
            failed.len(),
            patch_to_patch() * 100.0,
            failed.join("\n")
        );
    }

    /// ★ **INSTRUMENT, NOT A GATE: THE SLAB'S LIGHT BESIDE THE WHOLE STAND'S** (docs/46 row
    /// 118, 2026-12-28; asked for by the Claude on Robin's Mac). From an eye inside a stand
    /// only the hiding is read by eye height; the seen surface's colour and light are the
    /// whole stand's. How far that is from the slab's own: grass and oak, three lines, eyes
    /// at a tenth and a half of the top, a Sun 46 degrees up, the mean of four patches.
    #[test]
    #[ignore = "an instrument: a minute of counting; run with --release"]
    fn the_slabs_light_beside_the_whole_stands() {
        let mats = crate::materials::load();
        let lum = |d: [f64; 3]| 0.2126 * d[0] + 0.7152 * d[1] + 0.0722 * d[2];
        let h = 46f64.to_radians();
        let sun = DVec3::new(h.cos(), h.sin(), 0.0);
        for (name, txt, fol) in [
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            let top = mesh
                .vertices
                .iter()
                .map(|v| v.pos[1] as f64)
                .fold(0.0, f64::max)
                * SIZE_MOST;
            for zi in [4usize, 9, 12] {
                let of = |below: f64| {
                    let mut sum = [[0.0f64; 2]; SHARES.len()];
                    for patch in 0..4i64 {
                        let mut count =
                            Counting::from(count_toward(zi), cell, sun, (patch * CELLS, 0))
                                .below(below);
                        while count.patches() == 0 {
                            count.advance(&mesh, 4096);
                        }
                        for (si, l) in count.looks().iter().enumerate() {
                            sum[si][0] += lum(l.direct) / 4.0;
                            sum[si][1] += lum(l.colour) / 4.0;
                        }
                    }
                    sum
                };
                let whole = of(f64::INFINITY);
                for e in [0.1, 0.5] {
                    let slab = of(e * top);
                    println!(
                        "{name} at {:.0} deg, eye at {e} of the top: the slab's direct light over the whole stand's {:+.1} % (cover 0.25) {:+.1} % (cover 1); its colour {:+.1} % / {:+.1} %",
                        ZENITHS_DEG[zi],
                        (slab[1][0] / whole[1][0] - 1.0) * 100.0,
                        (slab[4][0] / whole[4][0] - 1.0) * 100.0,
                        (slab[1][1] / whole[1][1] - 1.0) * 100.0,
                        (slab[4][1] / whole[4][1] - 1.0) * 100.0
                    );
                }
            }
        }
    }

    /// The eye heights the derivation looks at: every eightieth of the stand's top.
    const EYE_GRID: usize = 80;

    /// What each kind hides by eye height, for [`EYE_SHARES`]' derivation: by kind, by
    /// line of the table, by eightieth of the top from the ground (nothing) to the top
    /// (the whole stand's), hidden a unit of cover at each of [`SHARES`]; the mean of eight
    /// patches.
    fn hidden_by_eye_height() -> Vec<Vec<Vec<[f64; SHARES.len()]>>> {
        let mats = crate::materials::load();
        [
            (crate::assembly::compiled::GRASS_TUFT, "grass"),
            (
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
            (
                crate::assembly::compiled::CONIFER_TREE_SPRUCE,
                "conifer_foliage",
            ),
        ]
        .iter()
        .map(|(txt, fol)| {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            let grid: Vec<f64> = (1..=EYE_GRID).map(|i| i as f64 / EYE_GRID as f64).collect();
            (0..ZENITHS)
                .map(|zi| {
                    let mut rows = vec![[0.0f64; SHARES.len()]; EYE_GRID + 1];
                    for patch in 0..8i64 {
                        let mut count =
                            Counting::from(count_toward(zi), cell, DVec3::Y, (patch * CELLS, 0))
                                .under_each(grid.clone());
                        while count.patches() == 0 {
                            count.advance(&mesh, 4096);
                        }
                        for (si, one) in count.seen().iter().enumerate() {
                            for (hi, h) in one.hidden_under.iter().enumerate() {
                                rows[hi + 1][si] += h / 8.0;
                            }
                        }
                    }
                    rows
                })
                .collect()
        })
        .collect()
    }

    /// The fewest eye heights (eightieths of the top, the ground and the top included)
    /// between which a read holds every kind, line and cover of `by` to within
    /// [`patch_to_patch`] of the ground, in points of it. Between two heights held the read
    /// is straight (`power`: by a power of the height) in the hiding itself or, `in_depth`,
    /// in `-ln(1 - hidden)` a unit of cover.
    fn fewest_eye_heights(
        by: &[Vec<Vec<[f64; SHARES.len()]>>],
        in_depth: bool,
        power: bool,
    ) -> Vec<usize> {
        let covers = [0.05, 0.1, 0.15, 0.2, 0.25, 0.5, 0.75, 1.0];
        let read = |a: f64, b: f64, from: usize, to: usize, m: usize| {
            let (from, to, m) = (from as f64, to as f64, m as f64);
            if power && from > 0.0 && a > 0.0 && b > 0.0 {
                (a.ln() + (b.ln() - a.ln()) * (m / from).ln() / (to / from).ln()).exp()
            } else {
                a + (b - a) * (m - from) / (to - from)
            }
        };
        let holds = |from: usize, to: usize| {
            (from + 1..to).all(|m| {
                by.iter().flatten().all(|rows| {
                    let mut between = [0.0; SHARES.len()];
                    for (si, b) in between.iter_mut().enumerate() {
                        let s = SHARES[si];
                        let depth = |h: f64| -(1.0 - s * h).max(open_floor()).ln() / s;
                        let (lo, hi) = (rows[from][si], rows[to][si]);
                        *b = if in_depth && s > 0.0 {
                            (1.0 - (-s * read(depth(lo), depth(hi), from, to, m)).exp()) / s
                        } else {
                            read(lo, hi, from, to, m)
                        };
                    }
                    covers.iter().all(|&c| {
                        (hidden_at(between, c) - hidden_at(rows[m], c)).abs() <= patch_to_patch()
                    })
                })
            })
        };
        let mut at = vec![0usize];
        while *at.last().unwrap() < EYE_GRID {
            let from = *at.last().unwrap();
            let to = (from + 1..=EYE_GRID)
                .take_while(|&to| holds(from, to))
                .last()
                .unwrap_or(from + 1);
            at.push(to);
        }
        at
    }

    /// ★ **THE EYE HEIGHTS ARE THE FEWEST THAT HOLD EVERY LOOK** (docs/46 row 118,
    /// 2026-12-28; the bound decided by the Claude on Robin's Mac). What a stand hides from
    /// an eye inside it is held at [`EYE_SHARES`] of its top and read between as
    /// [`hidden_from`] reads; they are the fewest heights at which that read is within
    /// [`patch_to_patch`] of the ground, IN POINTS OF THE GROUND, of the count at every
    /// eightieth of the top, on every line of the table, at covers 0.05 to 1, for grass,
    /// oak and spruce. (A share of a pixel is what reaches the picture, and an error of x
    /// points in what is hidden moves it by x points whatever the value; held relative to
    /// the value the criterion took every point any grid offered near the ground.)
    ///
    /// Read straight in the hiding itself the same criterion asks for 16 heights; read by
    /// a power of the height in `-ln(1 - hidden)` it asks for 11, which is no fewer texels
    /// of the table (four heights a texel) and has no reason behind it.
    #[test]
    #[ignore = "three kinds counted along every line eight times: minutes; run with --release"]
    fn the_eye_heights_are_the_fewest_that_hold_every_look() {
        let by = hidden_by_eye_height();
        let held = fewest_eye_heights(&by, true, false);
        let (plain, by_power) = (
            fewest_eye_heights(&by, false, false),
            fewest_eye_heights(&by, true, true),
        );
        println!("in -ln(1 - hidden), straight: {held:?} eightieths of the top; in the hiding itself: {plain:?}; in -ln(1 - hidden) by a power of the height: {by_power:?}");
        let derived: Vec<f64> = held[1..held.len() - 1]
            .iter()
            .map(|&i| i as f64 / EYE_GRID as f64)
            .collect();
        assert_eq!(
            derived,
            EYE_SHARES.to_vec(),
            "the eye heights the criterion asks for"
        );
        assert!(
            plain.len() > held.len(),
            "the plain read asks for no more: {plain:?}"
        );
        assert!(
            (by_power.len() - 2).div_ceil(4) >= EYE_SHARES.len().div_ceil(4),
            "the power read asks for fewer texels: {by_power:?}"
        );
    }

    /// ★ **INSTRUMENT, NOT A GATE: WHAT A STAND HIDES FROM AN EYE INSIDE IT** (docs/46 row
    /// 118, 2026-12-28; asked for by the Claude on Robin's Mac before anything is built). A
    /// line of sight from an eye inside a stand meets only the slab between the ground and
    /// the eye. The grass clump and the oak, the count's mesh, the mean of two patches:
    /// what the slab hides and its colour, by the eye's height as a share of the stand's
    /// top (every twentieth), along six of the table's lines; and how many heights the
    /// criterion that placed the lines asks for along that axis, read straight between.
    /// Changes nothing.
    #[test]
    #[ignore = "an instrument: minutes of counting"]
    fn what_a_stand_hides_from_an_eye_inside_it() {
        let mats = crate::materials::load();
        let lum = |d: [f64; 3]| 0.2126 * d[0] + 0.7152 * d[1] + 0.0722 * d[2];
        let bound = patch_to_patch();
        for (name, txt, fol) in [
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            // The stand's top: the kind's tallest plant (the scatter's sizes end at 1.25).
            let top = mesh
                .vertices
                .iter()
                .map(|v| v.pos[1] as f64)
                .fold(0.0, f64::max)
                * 1.25;
            // Every fortieth of the top to a quarter of it, every twentieth above.
            let heights: Vec<f64> = (1..=10)
                .map(|i| i as f64 / 40.0)
                .chain((6..=20).map(|i| i as f64 / 20.0))
                .collect();
            // By line, by height: what is held (hides by cover, the lone plant's by its
            // own ground; then the seen surface's colour by cover, floored by nothing).
            let mut by_line = Vec::new();
            let began = std::time::Instant::now();
            for zi in [0usize, 4, 7, 9, 11, 13] {
                let mut rows = Vec::new();
                for &e in &heights {
                    let mut row = vec![0.0f64; 2 * SHARES.len()];
                    for patch in 0..2i64 {
                        let mut count =
                            Counting::from(count_toward(zi), cell, DVec3::Y, (patch * CELLS, 0))
                                .below(e * top);
                        while count.patches() == 0 {
                            count.advance(&mesh, 4096);
                        }
                        for (si, one) in count.seen().iter().enumerate() {
                            row[si] += if si == 0 {
                                one.hidden_per_share
                            } else {
                                (SHARES[si] * one.hidden_per_share).min(1.0)
                            } / 2.0;
                            row[SHARES.len() + si] += lum(one.colour) / 2.0;
                        }
                    }
                    rows.push(row);
                }
                let at = |e: f64| heights.iter().position(|&h| (h - e).abs() < 1e-9).unwrap();
                let pick = [0.05, 0.1, 0.25, 0.5, 0.75, 1.0].map(at);
                println!(
                    "{name} (top {top:.2} m), line {:.0} deg, an eye at 0.05 / 0.1 / 0.25 / 0.5 / 0.75 / 1 of the top: a quarter cover hides {:.3?}; whole {:.3?}; the lone plant {:.2?}",
                    ZENITHS_DEG[zi],
                    pick.map(|i| rows[i][1]),
                    pick.map(|i| rows[i][4]),
                    pick.map(|i| rows[i][0])
                );
                by_line.push(rows);
            }
            println!(
                "{name}: {} slab counts in {:.1} s",
                by_line.len() * heights.len() * 2,
                began.elapsed().as_secs_f64()
            );
            // The fewest heights, from the ground's (nothing hidden) to the top, at which
            // the read between two holds every line and cover: read straight in the height,
            // or straight in the logarithms of both (a power of the height between two);
            // each read held to the value itself, or to no less than the whole stand's there.
            let n = heights.len();
            let last = n - 1;
            for (how, logs) in [
                ("straight in the height", false),
                ("by a power of the height", true),
            ] {
                for (to_what, whole_floor) in [
                    ("the value itself", false),
                    ("no less than the whole stand's", true),
                ] {
                    for (what, cols) in [
                        ("hiding", 0..SHARES.len()),
                        ("hiding and colour", 0..2 * SHARES.len()),
                    ] {
                        // Height index 0 is the ground (nothing hidden); `i` is `heights[i - 1]`.
                        let holds = |from: usize, to: usize| {
                            (from + 1..to).all(|m| {
                                by_line.iter().all(|rows| {
                                    cols.clone().all(|k| {
                                        let v =
                                            |i: usize| if i == 0 { 0.0 } else { rows[i - 1][k] };
                                        let h =
                                            |i: usize| if i == 0 { 0.0 } else { heights[i - 1] };
                                        let read =
                                            if logs && from > 0 && v(from) > 0.0 && v(to) > 0.0 {
                                                let w =
                                                    (h(m) / h(from)).ln() / (h(to) / h(from)).ln();
                                                (v(from).ln() + (v(to).ln() - v(from).ln()) * w)
                                                    .exp()
                                            } else {
                                                let w = (h(m) - h(from)) / (h(to) - h(from));
                                                v(from) + (v(to) - v(from)) * w
                                            };
                                        let floor = if whole_floor || k >= SHARES.len() {
                                            v(m).max(rows[last][k])
                                        } else {
                                            v(m)
                                        };
                                        (read - v(m)).abs() <= bound * floor.max(1e-12)
                                    })
                                })
                            })
                        };
                        let mut at = vec![0usize];
                        while *at.last().unwrap() < n {
                            let from = *at.last().unwrap();
                            let to = (from + 1..=n)
                                .take_while(|&to| holds(from, to))
                                .last()
                                .unwrap_or(from + 1);
                            at.push(to);
                        }
                        println!(
                            "{name}, read {how}, held to {to_what}, for {what}: {} heights, at {:?} of the top",
                            at.len(),
                            at.iter().map(|&i| if i == 0 { 0.0 } else { heights[i - 1] }).collect::<Vec<_>>()
                        );
                    }
                }
            }
        }
    }

    /// ★ **INSTRUMENT, NOT A GATE: WHAT COUNTING THE TABLE COSTS** (docs/46 row 118,
    /// 2026-12-28): each kind's count along every line the table holds, as the engine makes
    /// it (to a sure mean), by the clock, with the patches it took; and the part of it
    /// that the lines past 78.5 degrees are. Run with `--release` for the figure a build
    /// that ships would give natively.
    #[test]
    #[ignore = "an instrument: by the clock"]
    fn what_counting_the_table_costs() {
        let mats = crate::materials::load();
        for (name, txt, fol) in [
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
            (
                "spruce",
                crate::assembly::compiled::CONIFER_TREE_SPRUCE,
                "conifer_foliage",
            ),
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let ((_, sectors0), sides0) = crate::terra::flora::rung_cut(0);
            let mesh = a.mesh_resolved(&mats, sides, round, (sides0, sectors0), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            let (mut all, mut flat, mut patches) = (0.0, 0.0, Vec::new());
            for zi in 0..ZENITHS {
                let t = std::time::Instant::now();
                let mut count = Counting::new(count_toward(zi), cell, DVec3::Y);
                while count.advance_both(&mesh, &mesh, 4096) {}
                let took = t.elapsed().as_secs_f64();
                all += took;
                if ZENITHS_DEG[zi] > 78.5 {
                    flat += took;
                }
                patches.push(count.patches());
            }
            println!(
                "{name}: {ZENITHS} lines at both ends of the season counted in {all:.2} s, of which the lines past 78.5 deg {flat:.2} s; patches by line {patches:?}"
            );
        }
    }

    /// ★ **INSTRUMENT, NOT A GATE: WHERE THE DERIVED CRITERION PUTS THE TABLE'S LINES OF
    /// SIGHT, AND WHAT COUNTING THEM COSTS** (docs/46 row 118, 2026-12-28; asked for by the
    /// Claude on Robin's Mac before the lines are moved). The criterion that gave the Sun
    /// heights, held for what a stand hides (the lone plant and every cover) and for its
    /// light (its colour, and its direct light under four Suns and three bearings, a look
    /// counting as no less than a level sheet of its own colour), read by the tangent and
    /// by the angle, from one patch and from the mean of eight. Changes nothing.
    #[test]
    #[ignore = "an instrument: minutes of counting"]
    fn where_the_criterion_puts_the_lines_of_sight() {
        for patches in [1usize, 8] {
            let (hides, lights, took) = by_the_degree(patches);
            if patches == 1 {
                for (name, t) in ["oak", "spruce", "tuft"].iter().zip(&took) {
                    println!(
                        "{name}: a line's patch takes {:.3} s straight down, {:.3} at 45, {:.3} at 65, {:.3} at 78, {:.3} at 85, {:.3} at 88, {:.3} at 89 deg",
                        t[0], t[45], t[65], t[78], t[85], t[88], t[89]
                    );
                }
            }
            for (k, name) in ["oak", "spruce", "tuft"].iter().enumerate() {
                let c = k * SHARES.len();
                println!(
                    "{patches} patches, {name}: the lone plant hides {:.3} / {:.3} / {:.3} / {:.3} of its own ground at 0 / 45 / 78 / 89 deg; a quarter cover hides {:.4} / {:.4} / {:.4} / {:.4} at 80 / 85 / 87 / 89",
                    hides[0][c], hides[45][c], hides[78][c], hides[89][c],
                    hides[80][c + 1], hides[85][c + 1], hides[87][c + 1], hides[89][c + 1]
                );
            }
            for (how, tangent) in [("the tangent", true), ("the angle", false)] {
                for (what, with) in [
                    ("hiding", (true, false)),
                    ("light", (false, true)),
                    ("both", (true, true)),
                ] {
                    let at = fewest_lines(&hides, &lights, tangent, with);
                    println!(
                        "{patches} patches, read by {how}, held for {what}: {} lines {:?}; one patch of each: oak {:.2} s, spruce {:.2} s, tuft {:.2} s",
                        at.len(),
                        at,
                        at.iter().map(|&i| took[0][i]).sum::<f64>(),
                        at.iter().map(|&i| took[1][i]).sum::<f64>(),
                        at.iter().map(|&i| took[2][i]).sum::<f64>()
                    );
                }
            }
        }
    }

    /// ★ **INSTRUMENT, NOT A GATE: THE TABLE BESIDE THE COUNT MADE AT THE EXACT LINE AND AT
    /// THE EXACT COVER** (docs/46 row 118, 2026-12-28; asked for by the Claude on Robin's
    /// Mac). A stand's look is counted along nine lines of sight and at five covers, and read
    /// between them; past the last line (78.5 degrees from straight down) the last line's
    /// figures are held. An eye at 1.7 m looks at 75 to 88 degrees over most of what it sees,
    /// and the hand-over asks for covers under a quarter. For the grass clump and the oak,
    /// on the mesh the shipped count stands on and on one patch: what the stand hides,
    /// counted at the exact line, beside the table read as the shader reads it; and at two
    /// of the table's own lines, what a stand of little cover hides, by rays, beside the
    /// table read between no cover and a quarter. Changes nothing.
    #[test]
    #[ignore = "an instrument: minutes of counting"]
    fn the_table_beside_the_count_at_the_exact_line_and_cover() {
        let mats = crate::materials::load();
        for (name, txt, fol) in [
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) =
                crate::terra::flora::rung_cut(crate::terra::flora::RUNG_SECTORS.len() - 1);
            let ((_, sectors0), sides0) = crate::terra::flora::rung_cut(0);
            let mesh = a.mesh_resolved(&mats, sides, round, (sides0, sectors0), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            let toward = |z: f64| {
                DVec3::new(
                    z.sin() * COUNT_BEARING.cos(),
                    -z.cos(),
                    z.sin() * COUNT_BEARING.sin(),
                )
            };
            let counted = |z: f64| {
                let mut count = Counting::from(toward(z), cell, DVec3::Y, (0, 0));
                while count.patches() == 0 {
                    count.advance(&mesh, 64);
                }
                count.looks().map(|l| l.hidden_per_share)
            };
            let table: Vec<[f64; SHARES.len()]> =
                (0..ZENITHS).map(|zi| counted(table_zenith(zi))).collect();
            for deg in [45.0f64, 60.0, 71.0, 74.0, 78.46, 82.0, 85.0, 88.0] {
                let z = deg.to_radians();
                let (zi, t) = read_between(z);
                // Past its last line the count itself looks along its last line; there
                // the stand is read by rays, which look along any.
                let exact: [f64; SHARES.len()] = if z > widest_zenith() + 1e-9 {
                    let r = a_patch_by_rays(&mesh, cell, toward(z), DVec3::Y);
                    std::array::from_fn(|i| r[i][0])
                } else {
                    counted(z)
                };
                let mut line = format!(
                    "{name}, {deg} deg from straight down (read {:.2} of the way from line {zi} at {:.1} deg{}):",
                    t,
                    table_zenith(zi).to_degrees(),
                    if z > widest_zenith() { ", HELD at the last line; the stand by rays" } else { "" }
                );
                for si in 1..SHARES.len() {
                    let read =
                        table[zi][si] + (table[(zi + 1).min(ZENITHS - 1)][si] - table[zi][si]) * t;
                    let (he, hr) = (
                        (SHARES[si] * exact[si]).min(1.0),
                        (SHARES[si] * read).min(1.0),
                    );
                    line += &format!(
                        " cover {}: hides {:.4} counted, {:.4} read ({:+.2} points)",
                        SHARES[si],
                        he,
                        hr,
                        (hr - he) * 100.0
                    );
                }
                println!("{line}");
            }
            // The mesh a plant is drawn as, rung by rung, beside the one the count stands on
            // (the last rung): what a stand of each hides, counted.
            for rung in 0..crate::terra::flora::RUNG_SECTORS.len() {
                let (round, sides) = crate::terra::flora::rung_cut(rung);
                let drawn = a.mesh_resolved(&mats, sides, round, (sides0, sectors0), None, 0.0);
                let mut line = format!(
                    "{name}, a stand of rung {rung} ({} triangles):",
                    drawn.indices.len() / 3
                );
                for deg in [0.0f64, 39.2, 56.0, 65.4] {
                    let mut count =
                        Counting::from(toward(deg.to_radians()), cell, DVec3::Y, (0, 0));
                    while count.patches() == 0 {
                        count.advance(&drawn, 64);
                    }
                    let l = count.looks();
                    line += &format!(
                        " {deg} deg: hides {:.4} / {:.4} / {:.4} at cover 0.25 / 0.5 / 1;",
                        0.25 * l[1].hidden_per_share,
                        (0.5 * l[2].hidden_per_share).min(1.0),
                        l[4].hidden_per_share.min(1.0)
                    );
                }
                println!("{line}");
            }
            // The cover axis under a quarter, at some of the table's own lines.
            let little = [0.05, 0.1, 0.15, 0.2, 0.25];
            for zi in [6usize, 9, 10, 11, 12, 14] {
                let by_rays =
                    a_patch_by_rays_at(&mesh, cell, toward(table_zenith(zi)), DVec3::Y, &little);
                let mut line = format!(
                    "{name}, line {zi} at {:.1} deg, little cover:",
                    table_zenith(zi).to_degrees()
                );
                for (s, r) in little.iter().zip(&by_rays) {
                    let read = table[zi][0] + (table[zi][1] - table[zi][0]) * s / 0.25;
                    line += &format!(
                        " cover {s}: hides {:.4} by rays, {:.4} read ({:+.2} points)",
                        (s * r[0]).min(1.0),
                        (s * read).min(1.0),
                        ((s * read).min(1.0) - (s * r[0]).min(1.0)) * 100.0
                    );
                }
                println!("{line}");
            }
        }
    }

    /// ★ **A COUNT IS ITS STAND SEEN WITH NO WRAP** (docs/46 row 118, 2026-12-28). The count
    /// lets each plant fall along the line of sight onto a patch of twelve cells and wraps
    /// what falls past the patch's edge, which is the patch standing among copies of itself.
    /// Which of two plants over one sample is nearer the eye must then be asked of the stand
    /// so laid out: by how far up the line from the ground point each surface is. Asked by
    /// each point's own distance along the line, a top that had fallen across the edge was
    /// judged farther by the patch's length and lost to every lower surface there: at 71
    /// degrees from the vertical a grass stand's seen surface stood 0.195 m up where its
    /// plants' stood 0.233 m, and the Sun's light on it was 4 to 13 % off.
    ///
    /// Held: one patch as counted beside the same patch by rays with nothing wrapped
    /// ([`a_patch_by_rays`]), a tuft and an oak, two lines of sight and two Suns, at three
    /// cover fractions; the ground hidden, the Sun's light on what is seen and its colour,
    /// each within what one patch differs from the next ([`patch_to_patch`]).
    #[test]
    fn a_count_is_its_stand_seen_with_no_wrap() {
        let mats = crate::materials::load();
        let bound = patch_to_patch();
        let mut worst = (0.0f64, String::new());
        for (name, txt, fol) in [
            ("tuft", crate::assembly::compiled::GRASS_TUFT, "grass"),
            (
                "oak",
                crate::assembly::compiled::BROADLEAF_TREE_OAK,
                "broadleaf_foliage",
            ),
        ] {
            let a = crate::assembly::compiled::parse(txt);
            let (round, sides) = crate::terra::flora::rung_cut(COUNT_RUNG);
            let mesh = a.mesh_resolved(&mats, sides, round, (6, 20), None, 0.0);
            let cell = a.crown_m2(fol).sqrt();
            for zenith in [55.7f64, 71.1] {
                for sun_up in [13.2f64, 59.9] {
                    let (z, h, b) = (
                        zenith.to_radians(),
                        sun_up.to_radians(),
                        177f64.to_radians(),
                    );
                    let toward = DVec3::new(z.sin(), -z.cos(), 0.0);
                    let sun = DVec3::new(h.cos() * b.cos(), h.sin(), h.cos() * b.sin());
                    let mut count = Counting::from(toward, cell, sun, (0, 0));
                    while count.patches() == 0 {
                        count.advance(&mesh, 64);
                    }
                    let looks = count.looks();
                    let rays = a_patch_by_rays(&mesh, cell, toward, sun);
                    for si in [1, 3, 4] {
                        let l = &looks[si];
                        let counted = [
                            l.hidden_per_share,
                            l.direct.iter().sum::<f64>(),
                            l.colour.iter().sum::<f64>(),
                        ];
                        for (k, what) in ["hides", "the Sun's light", "colour"].iter().enumerate() {
                            let off = counted[k] / rays[si][k] - 1.0;
                            let line = format!(
                                "{name}, {zenith} deg from the vertical, Sun {sun_up} deg up, cover {}: {what} {:.4} counted, {:.4} by rays ({:+.2} %)",
                                SHARES[si],
                                counted[k],
                                rays[si][k],
                                off * 100.0
                            );
                            println!("{line}");
                            if off.abs() > worst.0 {
                                worst = (off.abs(), line);
                            }
                        }
                    }
                }
            }
        }
        assert!(
            worst.0 <= bound,
            "{} (bound {:.2} %)",
            worst.1,
            bound * 100.0
        );
    }

    fn a_small_cover() -> (Vec<u8>, [[f32; 4]; 3], [[f32; 4]; 3], [[f32; 4]; 3]) {
        let classes: Vec<u8> = (0..32)
            .map(|i| [0u8, 1, 1, 2][(i * 7 + i / 8) % 4])
            .collect();
        (
            classes,
            // class 0: grass 0.8; class 1: trees 0.6 over grass 0.3; class 2: liquid.
            [[0.0, 0.0, 0.8, 1.0], [0.6, 0.0, 0.3, 1.0], [0.0; 4]],
            [[0.4, 0.3, 0.2, 0.2], [0.2, 0.2, 0.2, 0.1], [0.0; 4]],
            [[0.5, 0.3, 0.2, 0.2], [0.2, 0.2, 0.3, 0.1], [0.0; 4]],
        )
    }

    #[test]
    fn each_level_of_the_cover_is_the_mean_of_the_level_below() {
        // The level law (docs/73 §8 rule 3), for what the ground reads of its plants.
        let (classes, share, bare, other) = a_small_cover();
        let levels = cover_levels(&classes, 8, 4, &share, &bare, &other);
        assert_eq!(
            levels.iter().map(|l| (l.w, l.h)).collect::<Vec<_>>(),
            [(8, 4), (4, 2), (2, 1), (1, 1)]
        );
        // Every level holds the whole raster's sums: its mean is the first level's mean.
        for which in 0..3 {
            let mean = |l: &CoverLevel| {
                let mut sum = [0.0f64; 4];
                for t in &l.means[which] {
                    for c in 0..4 {
                        sum[c] += f64::from(t[c]);
                    }
                }
                sum.map(|s| s / l.means[which].len() as f64)
            };
            let first = mean(&levels[0]);
            for l in &levels[1..] {
                let here = mean(l);
                for c in 0..4 {
                    assert!(
                        (here[c] - first[c]).abs() < 1e-6,
                        "value {which}, level {} wide: {here:?} against {first:?}",
                        l.w
                    );
                }
            }
        }
    }

    #[test]
    fn the_cover_over_a_footprint_is_the_cover_of_its_land() {
        // Over the whole raster: each kind's fraction is its mean over the samples that are
        // land (liquid holds no plants and does not thin them), and the ground between the
        // plants is its classes' own colours by how much of such ground each holds.
        let (classes, share, bare, other) = a_small_cover();
        let levels = cover_levels(&classes, 8, 4, &share, &bare, &other);
        let top = levels.last().expect("a level");
        let n = |c: u8| classes.iter().filter(|&&k| k == c).count() as f32;
        let land = n(0) + n(1);
        let s = top.means[0][0];
        assert!((s[3] - land / 32.0).abs() < 1e-6);
        assert!((s[2] / s[3] - (0.8 * n(0) + 0.3 * n(1)) / land).abs() < 1e-6);
        assert!((s[0] / s[3] - 0.6 * n(1) / land).abs() < 1e-6);
        for (which, rows) in [(1, bare), (2, other)] {
            let b = top.means[which][0];
            let weight = 0.2 * n(0) + 0.1 * n(1);
            assert!(
                (b[3] / s[3] - weight / land).abs() < 1e-6,
                "the share of bare ground"
            );
            for c in 0..3 {
                let colour = (rows[0][c] * 0.2 * n(0) + rows[1][c] * 0.1 * n(1)) / weight;
                assert!(
                    (b[c] / b[3] - colour).abs() < 1e-6,
                    "end {which}, channel {c}"
                );
            }
        }
        // One class throughout reads as that class at every level.
        let levels = cover_levels(&[1u8; 32], 8, 4, &share, &bare, &other);
        for l in &levels {
            assert!(l.means[0]
                .iter()
                .all(|t| (t[0] - 0.6).abs() < 1e-6 && t[3] == 1.0));
        }
    }
}
