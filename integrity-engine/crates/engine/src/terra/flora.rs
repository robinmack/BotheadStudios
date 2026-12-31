//! **What is actually growing here, and where** — the engine resolving a land-cover class into plants.
//!
//! Robin (2026-08-04): *"low-cost models for grasses and trees… added as members of Earth so they can
//! be rendered as called for"*, and *"these are hues at altitude but must become realistic flora at very
//! low altitude."*
//!
//! At altitude a footprint answers with its mixture's albedo, which is a measured spectrum convolved
//! through the CIE observer. Close up the same footprint answers with the plants themselves. **These are
//! two representations of one fact**, not two models — Law IV, the camera changes representation and
//! never existence — and the invariant that keeps them honest is that a plant is made of the same
//! catalogued matter its class contributes to the ground's colour
//! (`assembly::plant_tests::the_plant_you_walk_up_to_is_made_of_what_the_ground_looked_like_from_orbit`).
//!
//! ## Nothing here is chosen
//!
//! **How many plants** is not a density dial. A land-cover class states what fraction of the ground its
//! canopy covers, and a plant's crown covers a known area, so
//!
//! ```text
//! plants per m² = cover fraction ÷ crown footprint
//! ```
//!
//! For IGBP class 4 (deciduous broadleaf, 0.75 broadleaf) with an 18 m oak crown that is 0.003 /m² —
//! about 30 mature trees per hectare, which is what a stand of trees that size actually is. For class 10
//! (grassland, 0.80 grass) with a 0.12 m tuft it is 71 tufts/m², which is a pasture.
//!
//! **Where each plant stands** is deterministic — hashed from its own cell, never from a random number
//! generator seeded at load. Look away and come back and the same tufts are in the same places, because
//! they were never placed, only *derived*. A scatter that re-rolled would be the camera changing what is
//! true.

use crate::materials::Material;

/// One plant, sited. `yaw` and `scale` are derived from the cell too, so a stand does not look stamped.
#[derive(Clone, Copy, Debug)]
pub struct Sited {
    /// ★ **Its identity, derived from the cell it grows in** — the same hash that decided it was there.
    /// This is what lets a container hold an EXCEPTION for one plant (`containment::Contents`): an
    /// exception has to be able to name what it is an exception to, and the rule keeps no list.
    /// Stable across queries from any centre, which is the property row 47 was about.
    pub id: crate::instance::InstanceId,
    pub lat_deg: f64,
    pub lon_deg: f64,
    /// Index into the `kinds` slice the caller passed to [`scatter`].
    pub kind: usize,
    pub yaw: f64,
    /// Multiplier on the assembly's own size — real stands are not clones.
    pub scale: f64,
    /// ★ **The plant's own draw, even in `0..1`**, for any choice made plant by plant that
    /// is not a physical thing about it: today, which level of its mesh it is drawn at
    /// across the octave where a stand changes level ([`level_for`]). A number of the cell's
    /// like the turn and the size, and none of them (docs/46 row 118, 2026-12-28: the draw
    /// WAS the turn, so the plants of each level were turned particular ways and their
    /// share of the counted light by facing averaged 1.07, not one).
    pub draw: f64,
    /// Horizontal distance from the eye's ground point (m), and this plant's own height — the two
    /// numbers the budget spends. Kept here because they are free at generation and awkward after.
    pub dist_m: f64,
    pub height_m: f64,
}

/// **How big this plant looks from an eye `eye_m` above the ground** — its own extent over the slant
/// distance to it. The angle, which is what decides whether resolving it could change the picture.
fn subtended(s: &Sited, eye_m: f64) -> f64 {
    let slant = (s.dist_m * s.dist_m + eye_m * eye_m).sqrt().max(1e-6);
    s.height_m * s.scale / slant
}

/// A plant the engine knows how to grow: which assembly, what it is made of, how much ground its crown
/// covers.
#[derive(Clone, Debug)]
pub struct Kind {
    pub assembly_id: String,
    /// The foliage material this plant IS — the link back to the land-cover mixture.
    pub foliage: String,
    /// Ground area one plant's crown covers, m². Derived from the assembly's own geometry.
    pub crown_m2: f64,
    /// ★ **How tall it stands**, m — the assembly's own extent (`Assembly::reach_m`), which is what
    /// decides how big it looks from anywhere. A grass tuft is 0.35 m and an oak is 15; the budget
    /// below spends that difference instead of ignoring it.
    pub height_m: f64,
    /// The breadth of its narrowest part that is not round, m (`Assembly::thin_part_m`):
    /// where that is under a pixel the plant is drawn as one solid ([`level_for`]).
    pub part_m: Option<f64>,
}

impl Kind {
    /// Read a plant's crown footprint off the assembly itself, so the density that follows from it
    /// cannot drift from the thing being drawn.
    /// ★ The crown is the assembly's own footprint (`Assembly::crown_m2`) — the outermost boundary of
    /// its outermost foliage part, taken horizontally, with each part standing where and pointing how
    /// it says. What stood here read each part's widest DIMENSION and ignored both its orientation and
    /// its offset, which is fine for a crown that is one sphere on an axis and wrong the moment an
    /// assembly resolves into components: a grass clump's 0.35 m blade would have claimed a 0.35 m
    /// crown and thinned the pasture thirty-fold through `plants per m² = cover ÷ crown`.
    pub fn from_assembly(a: &crate::assembly::Assembly, foliage: &str) -> Kind {
        Kind {
            assembly_id: a.id.clone(),
            foliage: foliage.to_string(),
            crown_m2: a.crown_m2(foliage),
            height_m: a.reach_m(),
            part_m: a.thin_part_m(foliage),
        }
    }
}

/// ★ **The two chances the shader makes of a plant's own draw** (`globe.wgsl`,
/// `plant_kept`; docs/46 row 118): whether the plant stands across the hand-over's octave,
/// and which fragments of its solid are kept. The shader's arithmetic, in its single
/// precision, as the fragment has it: the draw rides after the point of the kind's number.
/// A test holds the shader to these figures and to reading the instance's own draw.
pub fn shader_draws(kind: usize, draw: f64) -> (f32, f32) {
    let w = kind as f32 + 0.99 * (draw as f32).fract();
    let carried = w.fract();
    (
        (carried * 4099.731 + 0.37).fract(),
        (carried * 7919.137).fract(),
    )
}

/// What each of a cell's numbers is for (the salt of [`cell_unit`], after the kind's own):
/// where in the cell the plant stands, its turn, its size, whether it is there at all, and
/// its own draw ([`Sited::draw`]). One number is never read for two things.
pub(crate) const SALT_EAST: u64 = 1;
pub(crate) const SALT_NORTH: u64 = 2;
pub(crate) const SALT_TURN: u64 = 3;
pub(crate) const SALT_SIZE: u64 = 4;
pub(crate) const SALT_THERE: u64 = 5;
pub(crate) const SALT_DRAW: u64 = 6;

/// A deterministic value in `0..1` for an integer cell — the same cell always gives the same number.
///
/// This is what makes an unwatched meadow keep its tufts. It is a hash, not a random number generator:
/// no seed, no state, no order dependence, so the answer cannot depend on when or whether anything
/// looked.
pub(crate) fn cell_unit(x: i64, z: i64, salt: u64) -> f64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (z as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// ★★ **HOW MUCH OF A PLANT IS DRAWN AS ITS OWN GEOMETRY** (docs/73 §2b, docs/46 row 118): 0
/// where it subtends `theta_cut` or less, 1 at twice that, even in the logarithm between — one
/// octave of angular size, as every other hand-over between two statements of one thing in
/// this renderer is an octave (`fs_ground`'s normal, the window's levels). The rest of the
/// plant, `1 − weight`, is its share of the ground's mean. `theta` is the KIND's own height
/// over the slant distance from the eye to where the plant stands: a function of the kind
/// and the place, so the instance and the ground beneath it compute the same number.
/// `shaders/globe.wgsl` holds the same arithmetic (`plant_weight`).
pub fn instance_weight(theta: f64, theta_cut: f64) -> f64 {
    if theta_cut <= 0.0 {
        return 1.0;
    }
    if theta <= 0.0 {
        return 0.0;
    }
    (theta / theta_cut).log2().clamp(0.0, 1.0)
}

/// How far out a hand-over reaches beyond its cut, as a ratio of angular size: half an
/// octave. A set of plants scattered for one pose holds every plant that subtends
/// `theta_cut / HELD_BEYOND` from there, so a pose within a quarter octave of it
/// ([`Built::still_current`]) asks for no plant the set lacks, and another quarter octave is
/// left for the next set to be made in.
pub const HELD_BEYOND: f64 = std::f64::consts::SQRT_2;

/// **How thickly one kind stands around a point**, as the cut is sized from it: the kind's
/// height, and its plants per m² in rings about the point, `(outer radius m, per m²)` from
/// the innermost out (the first ring starts at the point; the last one's density carries on
/// beyond it). The rings are a quadrature of the cover the scatter itself reads: a size
/// for the work, not a count of it, and what the scatter finds is what is held to the budget.
#[derive(Clone, Debug)]
pub struct Stand {
    pub height_m: f64,
    pub rings: Vec<(f64, f64)>,
}

impl Stand {
    /// The same density everywhere.
    pub fn uniform(height_m: f64, per_m2: f64) -> Self {
        Stand {
            height_m,
            rings: vec![(f64::INFINITY, per_m2)],
        }
    }

    /// How many of the kind stand within `reach_m` of the point, along the ground.
    pub fn within(&self, reach_m: f64) -> f64 {
        let (mut n, mut inner) = (0.0, 0.0f64);
        for (i, &(outer, per_m2)) in self.rings.iter().enumerate() {
            let outer = if i + 1 == self.rings.len() {
                f64::INFINITY
            } else {
                outer
            };
            let to = reach_m.min(outer);
            if to > inner {
                n += std::f64::consts::PI * (to * to - inner * inner) * per_m2.max(0.0);
            }
            inner = outer;
            if reach_m <= outer {
                break;
            }
        }
        n
    }

    /// How far along the ground the kind subtends `theta` from an eye `eye_m` up.
    pub fn reach_m(&self, eye_m: f64, theta: f64) -> f64 {
        let slant = self.height_m / theta.max(1e-12);
        (slant * slant - eye_m * eye_m).max(0.0).sqrt()
    }
}

/// **How many plants subtend more than `theta` from an eye `eye_m` above the ground**, by the
/// kinds' own densities around it ([`Stand`]): for each, the ground within the slant
/// distance `height / theta`.
pub fn plants_subtending(stands: &[Stand], eye_m: f64, theta: f64) -> f64 {
    if theta <= 0.0 {
        return f64::INFINITY;
    }
    stands
        .iter()
        .map(|s| s.within(s.reach_m(eye_m, theta)))
        .sum()
}

/// **The angular size down to which `budget` plants reach**: the `theta` at which
/// [`plants_subtending`] is `budget`, by bisection in its logarithm; never under `floor`
/// (one pixel: no plant smaller than that is ever geometry).
pub fn cut_for_budget(stands: &[Stand], eye_m: f64, floor: f64, budget: f64) -> f64 {
    if !(budget.is_finite()) || plants_subtending(stands, eye_m, floor) <= budget {
        return floor;
    }
    // Above the largest angle any kind can subtend from here, nothing does.
    let top = stands
        .iter()
        .map(|s| s.height_m / eye_m.max(1e-9))
        .fold(floor, f64::max);
    let (mut lo, mut hi) = (floor.ln(), top.ln());
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if plants_subtending(stands, eye_m, mid.exp()) > budget {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi.exp()
}

/// ★ **THE MESH LADDER** (docs/73 §2b rung 2, docs/46 row 118): how many sectors a round
/// part is cut into, finest first. Rung 0 is the mesh every plant had.
pub const RUNG_SECTORS: [usize; 4] = [20, 10, 5, 4];

/// **The plants the engine knows how to grow.** Their crown footprints are read off the
/// assemblies themselves, so the density that follows cannot drift from what is drawn.
pub fn grown() -> Vec<Kind> {
    let mk = |txt: &str, foliage: &str| {
        Kind::from_assembly(&crate::assembly::compiled::parse(txt), foliage)
    };
    vec![
        mk(
            crate::assembly::compiled::BROADLEAF_TREE_OAK,
            "broadleaf_foliage",
        ),
        mk(
            crate::assembly::compiled::CONIFER_TREE_SPRUCE,
            "conifer_foliage",
        ),
        mk(crate::assembly::compiled::GRASS_TUFT, "grass"),
    ]
}

/// A kind's mesh about its foot at a rung of the ladder ([`rung_cut`]), its materials
/// `turned` of the way through their season.
pub fn kind_mesh(
    kind: &Kind,
    mats: &[crate::materials::Material],
    rung: usize,
    turned: f64,
) -> crate::mesher::Mesh {
    let txt = match kind.assembly_id.as_str() {
        "broadleaf-tree-oak" => crate::assembly::compiled::BROADLEAF_TREE_OAK,
        "conifer-tree-spruce" => crate::assembly::compiled::CONIFER_TREE_SPRUCE,
        _ => crate::assembly::compiled::GRASS_TUFT,
    };
    let (round, sides) = rung_cut(rung);
    // The finest rung is the plant as it always was; every other keeps its outline.
    let ((_, sectors0), sides0) = rung_cut(0);
    crate::assembly::compiled::parse(txt).mesh_resolved(
        mats,
        sides,
        round,
        (sides0, sectors0),
        None,
        turned,
    )
}

/// A rung's `(rings, sectors)` for a sphere and its sides for a tube.
///
/// Rings are three fifths of the sectors (as the finest's 12 to 20) to the nearest even number
/// and never under four. Even, so that one ring is the equator and the sphere's outline is as
/// wide as the sphere (with three rings the widest was at 60° of latitude: 0.87 of the radius,
/// three quarters of the area). Four at least, because a normal is interpolated across a band
/// of latitude and is at most half a band from the true one: light goes by its cosine, so a
/// rung is lit to within `1 − cos(π / 2·rings)` of the sphere ([`rung_light_bound`]); with two
/// rings that is 29%, and 26% was measured at a high Sun. A tube has the sectors' number of
/// sides, no more than the six it always had.
pub fn rung_cut(rung: usize) -> ((usize, usize), usize) {
    let sectors = RUNG_SECTORS[rung.min(RUNG_SECTORS.len() - 1)];
    let rings = (((sectors * 3) as f64 / 10.0).round() as usize * 2).max(4);
    ((rings, sectors), sectors.clamp(3, 6))
}

/// How far a rung's light may be from the round part's own, as a share of it: the cosine of
/// half its widest band of latitude short of one.
pub fn rung_light_bound(rung: usize) -> f64 {
    let ((rings, _), _) = rung_cut(rung);
    1.0 - (std::f64::consts::PI / (2.0 * rings as f64)).cos()
}

/// **The coarsest rung a plant `px_tall` pixels tall can be drawn with**: the one whose
/// facets stand no more than half a pixel inside the round part they cut. A part as wide as
/// the plant is tall has a radius of `px_tall / 2` pixels, and an `n`-sided cut of it stands
/// `R·(1 − cos(π/n))` inside, so `n ≥ π / acos(1 − 0.5/R)`. Derived, and body-neutral: it
/// knows pixels, not plants.
/// How broad the solid is seen from the side, in its plan's corner radii, over every turn of
/// it: a convex plan's mean breadth is its perimeter over pi (Cauchy), and eight sides of
/// corner radius 1 have a perimeter of 16 sin(pi/8).
pub const SOLID_BREADTH: f64 = 16.0 * 0.382_683_432_365_089_8 / std::f64::consts::PI;

/// The corner radius of the solid's plan: eight sides holding the crown's area.
pub fn solid_radius_m(crown_m2: f64) -> f64 {
    (crown_m2 / (2.0 * std::f64::consts::SQRT_2)).sqrt()
}

/// **The outline of the solid to an eye** looking `down` (the cosine between the line of sight
/// and the vertical), m², over every turn of the plant: its plan seen from above and its
/// side seen from the side. `globe.wgsl` keeps each fragment of the solid with the chance
/// that makes this outline hide what the stand's count says the plant hides.
pub fn solid_outline_m2(crown_m2: f64, height_m: f64, down: f64) -> f64 {
    crown_m2 * down
        + SOLID_BREADTH * solid_radius_m(crown_m2) * height_m * (1.0 - down * down).max(0.0).sqrt()
}

/// **A plant as one closed solid** (docs/46 row 118): a prism of eight sides whose plan is the
/// crown's area and whose height is the plant's. Its vertices carry a roughness under zero,
/// by which the plant's fragment lights it as the stand's counted look.
pub fn solid_mesh(crown_m2: f64, height_m: f64) -> crate::mesher::Mesh {
    let r = solid_radius_m(crown_m2) as f32;
    let h = height_m as f32;
    let mut m = crate::mesher::Mesh {
        vertices: Vec::new(),
        indices: Vec::new(),
    };
    let at = |i: usize| {
        let a = (i % 8) as f32 / 8.0 * std::f32::consts::TAU;
        [r * a.cos(), r * a.sin()]
    };
    let mut face = |corners: &[[f32; 3]], nrm: [f32; 3]| {
        let first = m.vertices.len() as u32;
        for &pos in corners {
            m.vertices.push(crate::mesher::Vertex {
                pos,
                nrm,
                col: [1.0; 3],
                mat: 0,
                rough: -1.0,
            });
        }
        for i in 1..corners.len() as u32 - 1 {
            m.indices.extend([first, first + i, first + i + 1]);
        }
    };
    // The top and the foot (wound to face out), then the eight sides.
    let ring = |y: f32, back: bool| -> Vec<[f32; 3]> {
        let mut v: Vec<[f32; 3]> = (0..8).map(|i| [at(i)[0], y, at(i)[1]]).collect();
        if !back {
            v.reverse();
        }
        v
    };
    face(&ring(h, false), [0.0, 1.0, 0.0]);
    face(&ring(0.0, true), [0.0, -1.0, 0.0]);
    for i in 0..8 {
        let ([x0, z0], [x1, z1]) = (at(i), at(i + 1));
        let mid = (i as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
        face(
            &[[x0, 0.0, z0], [x0, h, z0], [x1, h, z1], [x1, 0.0, z1]],
            [mid.cos(), 0.0, mid.sin()],
        );
    }
    m
}

/// ★ **WHICH LEVEL OF ITS MESH A PLANT IS DRAWN AT** (docs/46 row 118; the rule decided by the
/// Claude on Robin's Mac, 2026-12-26): a level is too fine once its smallest part is under
/// about a pixel to the eye. That is about the plant's PARTS, not the plant: a tuft a pixel
/// tall failed where an oak did not, because its blades were a twentieth of a pixel wide.
///
/// A round part has its rungs ([`rung_for`]). A part that is not round (`px_part`, its
/// breadth in pixels) has one coarser level, the last: the plant as one closed solid lit as
/// the stand's own count. The plants of a stand change over across one octave, the octave
/// the instances are handed to the ground over: all their own facets where the part is two
/// pixels and more, all solids where it is one and less, and between, each plant by its own
/// draw (`own`, even in `0..1`), so that no line crosses the stand.
pub fn level_for(px_tall: f64, px_part: Option<f64>, own: f64) -> usize {
    let last = RUNG_SECTORS.len() - 1;
    // Large enough to draw: over two pixels always, under one never, and across the
    // octave between by the plant's own draw.
    let drawn = |px: f64| px.max(1e-300).log2() >= own;
    match px_part {
        None => rung_for(px_tall),
        // Its own facets where its narrowest part can be drawn.
        Some(px) if drawn(px) => 0,
        // Else the finest of the fewer, broader blades that can be ([`BLADES_FOR_ONE`]),
        // while the plant itself is more than a pixel or two tall.
        Some(px) => BLADES_FOR_ONE
            .iter()
            .position(|&n| drawn(px * n as f64))
            .map(|i| i + 1)
            .or_else(|| drawn(px_tall).then_some(BLADES_FOR_ONE.len()))
            .unwrap_or(last),
    }
}

/// A plant's own size, as a multiple of its kind's: from this, over this span (★ DECLARED:
/// a stand is not clones; no measured spread of sizes is read yet).
pub const SCALE_LEAST: f64 = 0.75;
pub const SCALE_SPAN: f64 = 0.5;

/// ★★ **THE PLANTS OF A SET, SORTED SO THAT THE EYE CAN CHOOSE THEIR LEVEL EACH FRAME**
/// (docs/46 row 118; decided by the Claude on Robin's Mac, 2026-12-26). A plant's level was
/// chosen when its set was built, from that eye; an eye that then rose or sank looked at
/// levels chosen for somewhere else. Now a plant is put in a BUCKET by what its level is a
/// function of, and each frame every bucket's level is worked out from the eye.
///
/// **What the level is a function of.** Every threshold of [`level_for`] is of the form
/// `log2(K · scale / slant) ≥ own`: so of `v − log2(slant)`, where `v = log2(scale) − own`
/// is the plant's (for a kind of round parts `v = log2(scale)`: no draw is made), and
/// `slant = sqrt(d² + a²)`, `d` along the body's surface from the point under the eye that
/// built the set and `a` the eye's height now.
///
/// **How wide a bucket is (derived).** The levels step by an eighth of an octave of angular
/// size ([`STEPS_AN_OCTAVE`]). A bucket is a ROW of `v` a sixteenth of an octave wide and a
/// RING of `d` a sixteenth of an octave wide. Across a ring `slant` spreads by no more than
/// `d` does, whatever `a` is (`sqrt(d1² + a²)/sqrt(d0² + a²) ≤ d1/d0`), so a bucket spans
/// no more than `2^(1/16) · 2^(1/16)`: an eighth of an octave, from any eye height. The
/// innermost ring is `0..d0` with `sqrt(d0² + a²)/a = 2^(1/16)` at the least eye height the
/// body allows: `d0 = a_least · sqrt(2^(1/8) − 1)`.
///
/// **Order.** By kind, then row, then ring: along a row the level changes monotonically with
/// the ring, so each level of a row is ONE run of plants and one draw ([`Buckets::runs`]);
/// an empty bucket is in no run.
///
/// **The step a bucket is cut at** is the shader's own arithmetic (`plant_weight`'s `held`
/// in `globe.wgsl`): by the KIND's height, the ring's distance and the building eye's height.
/// A bucket is left out only when the ground has taken back every plant in it. (The step
/// was by the plant's own size, which the ground does not know: a small plant was left out
/// while the ground still gave its share up.)
#[derive(Clone, Debug, Default)]
pub struct Buckets {
    kinds: Vec<BucketKind>,
    /// The innermost ring's outer edge (m).
    d0: f64,
    rings: usize,
    /// The eye height the set was built at (m), and its cut (rad).
    alt_m: f64,
    theta_cut: f64,
    /// The step each bucket is cut at (`Self::step`), of this many steps.
    steps: Vec<u16>,
    /// Where each bucket's plants are in the set: `(first, how many)`.
    pub of: Vec<(u32, u32)>,
}

#[derive(Clone, Debug)]
struct BucketKind {
    height_m: f64,
    part_m: Option<f64>,
    /// The least `v` a plant of the kind has, how many rows, and its first bucket.
    v_least: f64,
    rows: usize,
    base: usize,
}

/// One draw: these plants of the set, as this level of this kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub kind: usize,
    pub level: usize,
    pub first: u32,
    pub n: u32,
}

impl Buckets {
    /// Rows and rings a sixteenth of an octave wide: half of a step each.
    pub const AN_OCTAVE: f64 = 2.0 * STEPS_AN_OCTAVE;

    /// For kinds of `(height, narrowest part that is not round)`, plants out to `reach_m`
    /// along the surface, an eye never under `least_alt_m`, and the set `built`.
    pub fn new(
        kinds: &[(f64, Option<f64>)],
        reach_m: f64,
        least_alt_m: f64,
        built_alt_m: f64,
        theta_cut: f64,
        steps: usize,
    ) -> Self {
        let d0 = least_alt_m.max(1e-6) * (2f64.powf(2.0 / Self::AN_OCTAVE) - 1.0).sqrt();
        let rings = 1
            + (Self::AN_OCTAVE * (reach_m.max(d0) / d0).log2())
                .ceil()
                .max(0.0) as usize
            + 1;
        let mut base = 0;
        let kinds: Vec<BucketKind> = kinds
            .iter()
            .map(|&(height_m, part_m)| {
                // A draw in 0..1 is taken off `v` only where a level is by the draw.
                let span = (1.0 + SCALE_SPAN / SCALE_LEAST).log2()
                    + if part_m.is_some() { 1.0 } else { 0.0 };
                let rows = (Self::AN_OCTAVE * span).ceil() as usize + 1;
                let k = BucketKind {
                    height_m,
                    part_m,
                    v_least: SCALE_LEAST.log2() - if part_m.is_some() { 1.0 } else { 0.0 },
                    rows,
                    base,
                };
                base += rows * rings;
                k
            })
            .collect();
        let mut b = Self {
            kinds,
            d0,
            rings,
            alt_m: built_alt_m,
            theta_cut,
            steps: Vec::new(),
            of: vec![(0, 0); base],
        };
        b.steps = (0..base).map(|i| b.step_of(i, steps) as u16).collect();
        b
    }

    pub fn len(&self) -> usize {
        self.of.len()
    }

    pub fn is_empty(&self) -> bool {
        self.of.is_empty()
    }

    fn v(k: &BucketKind, scale: f64, own: f64) -> f64 {
        scale.max(1e-12).log2() - if k.part_m.is_some() { own } else { 0.0 }
    }

    /// The bucket of a plant of `kind`, this size and draw, `dist_m` along the surface.
    pub fn at(&self, kind: usize, scale: f64, own: f64, dist_m: f64) -> usize {
        let k = &self.kinds[kind];
        let row = ((Self::AN_OCTAVE * (Self::v(k, scale, own) - k.v_least))
            .floor()
            .max(0.0) as usize)
            .min(k.rows - 1);
        let ring = if dist_m <= self.d0 {
            0
        } else {
            (1 + (Self::AN_OCTAVE * (dist_m / self.d0).log2()).floor() as usize).min(self.rings - 1)
        };
        k.base + row * self.rings + ring
    }

    /// `(kind, row, ring)` of a bucket.
    fn place(&self, bucket: usize) -> (usize, usize, usize) {
        let kind = self
            .kinds
            .iter()
            .rposition(|k| k.base <= bucket)
            .unwrap_or(0);
        let within = bucket - self.kinds[kind].base;
        (kind, within / self.rings, within % self.rings)
    }

    /// A ring's inner edge and its middle (m): the innermost is taken at the eye's foot.
    fn ring_m(&self, ring: usize) -> (f64, f64) {
        if ring == 0 {
            return (0.0, 0.0);
        }
        let inner = self.d0 * 2f64.powf((ring - 1) as f64 / Self::AN_OCTAVE);
        (inner, inner * 2f64.powf(0.5 / Self::AN_OCTAVE))
    }

    /// The step a bucket is cut at: it is drawn while fewer steps than this plus one are
    /// cut away. `plant_weight`'s `held` is nothing where the kind's angular size from the
    /// building eye, half an octave up, is no more than the cut raised by the steps cut.
    pub fn step(&self, bucket: usize) -> usize {
        usize::from(self.steps[bucket])
    }

    fn step_of(&self, bucket: usize, steps: usize) -> usize {
        let (kind, _, ring) = self.place(bucket);
        let (inner, _) = self.ring_m(ring);
        let then = self.kinds[kind].height_m / (inner * inner + self.alt_m * self.alt_m).sqrt();
        let x = STEPS_AN_OCTAVE * (then * HELD_BEYOND / self.theta_cut.max(1e-300)).log2();
        ((x.ceil() - 1.0).max(0.0) as usize).min(steps - 1)
    }

    /// The level a bucket's plants are drawn at by an eye `alt_m` over the ground that has
    /// moved `moved_m` along it since the set was built, a pixel being `px_rad`: the level
    /// of the bucket's middle, as near as the move could have brought it.
    pub fn level(&self, bucket: usize, alt_m: f64, moved_m: f64, px_rad: f64) -> usize {
        let (kind, row, ring) = self.place(bucket);
        let k = &self.kinds[kind];
        let (_, mid) = self.ring_m(ring);
        let d = (mid - moved_m).max(0.0);
        let size = 2f64.powf(k.v_least + (row as f64 + 0.5) / Self::AN_OCTAVE);
        let seen = size / (d * d + alt_m * alt_m).sqrt().max(1e-6) / px_rad;
        level_for(k.height_m * seen, k.part_m.map(|m| m * seen), 0.0)
    }

    /// The draws of a frame: each row's plants of one level as one run, skipping the
    /// buckets cut away (`steps_cut`) and the empty. (`shown` is nothing for a frame's
    /// draws: the shader hands each plant over by its own place.)
    pub fn runs(
        &self,
        alt_m: f64,
        moved_m: f64,
        px_rad: f64,
        steps_cut: usize,
        shown: f64,
    ) -> Vec<Run> {
        let mut runs: Vec<Run> = Vec::new();
        for (bucket, &(first, n)) in self.of.iter().enumerate() {
            if n == 0 || self.step(bucket) < steps_cut {
                continue;
            }
            let (kind, _, ring) = self.place(bucket);
            // A look's filter: only where the kind, on level ground, is over the cut shown.
            if shown > 0.0 {
                let (inner, _) = self.ring_m(ring);
                if self.kinds[kind].height_m / (inner * inner + alt_m * alt_m).sqrt() <= shown {
                    continue;
                }
            }
            let level = self.level(bucket, alt_m, moved_m, px_rad);
            match runs.last_mut() {
                Some(r) if r.kind == kind && r.level == level && r.first + r.n == first => r.n += n,
                _ => runs.push(Run {
                    kind,
                    level,
                    first,
                    n,
                }),
            }
        }
        runs
    }

    /// How many plants stand in the buckets of each step.
    pub fn by_step(&self, steps: usize) -> Vec<u64> {
        let mut by = vec![0u64; steps];
        for (bucket, &(_, n)) in self.of.iter().enumerate() {
            if n > 0 {
                by[self.step(bucket).min(steps - 1)] += u64::from(n);
            }
        }
        by
    }
}

#[cfg(test)]
mod bucket_tests {
    use super::*;

    fn grass_and_oak() -> Buckets {
        Buckets::new(
            &[(0.6, Some(0.004)), (18.0, None)],
            2_000.0,
            2.0,
            1.7,
            1.0e-3,
            64,
        )
    }

    /// A small generator of plants: `(kind, scale, own, dist)`.
    fn plants(n: usize) -> Vec<(usize, f64, f64, f64)> {
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let mut unit = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 11) as f64 / (1u64 << 53) as f64
        };
        (0..n)
            .map(|_| {
                let kind = (unit() * 2.0) as usize;
                (
                    kind,
                    SCALE_LEAST + SCALE_SPAN * unit(),
                    unit(),
                    2_000.0 * unit().powi(3),
                )
            })
            .collect()
    }

    /// The derivation, counted: the plants of one bucket are within an eighth of an octave
    /// of each other in what the level is a function of, from any eye height the body
    /// allows.
    #[test]
    fn a_bucket_spans_no_more_than_an_eighth_of_an_octave_from_any_height() {
        let b = grass_and_oak();
        let mut span: std::collections::HashMap<(usize, usize), (f64, f64)> = Default::default();
        for (ai, alt) in [2.0, 3.7, 30.0, 400.0, 20_000.0].into_iter().enumerate() {
            for &(kind, scale, own, d) in &plants(200_000) {
                let v = scale.log2() - if kind == 0 { own } else { 0.0 };
                let f = v - (d * d + alt * alt).sqrt().log2();
                let e = span
                    .entry((ai, b.at(kind, scale, own, d)))
                    .or_insert((f, f));
                *e = (e.0.min(f), e.1.max(f));
            }
        }
        let widest = span.values().map(|(lo, hi)| hi - lo).fold(0.0, f64::max);
        println!(
            "{} buckets held plants; the widest spans {widest:.4} octave",
            span.len()
        );
        assert!(span.len() > 1_000);
        assert!(widest <= 1.0 / STEPS_AN_OCTAVE + 1e-9, "{widest}");
    }

    /// A bucket's level is the level of a plant in it, to within the bucket's own width.
    #[test]
    fn a_buckets_level_is_its_plants_own_within_its_width() {
        let b = grass_and_oak();
        let px = 0.9 / 1000.0;
        let within = 2f64.powf(1.0 / Buckets::AN_OCTAVE);
        let (mut same, mut all) = (0, 0);
        for alt in [2.0, 3.7, 30.0, 400.0] {
            for &(kind, scale, own, d) in &plants(50_000) {
                let (h, part) = [(0.6, Some(0.004)), (18.0, None)][kind];
                let seen = scale / (d * d + alt * alt).sqrt() / px;
                let at = |by: f64| level_for(h * seen * by, part.map(|m: f64| m * seen * by), own);
                let got = b.level(b.at(kind, scale, own, d), alt, 0.0, px);
                // Levels coarsen as a plant looks smaller.
                assert!(
                    at(within) <= got && got <= at(1.0 / within),
                    "kind {kind} scale {scale} own {own} at {d} m from {alt} m: bucket level {got}, the plant's {}..{}",
                    at(within),
                    at(1.0 / within)
                );
                all += 1;
                same += usize::from(got == at(1.0));
            }
        }
        println!("{same} of {all} plants are at exactly their own level");
        assert!(same * 10 > all * 8);
    }

    /// ★ **NO PLANT IS A CHANCE-KEPT SOLID WHILE IT IS TALLER THAN ABOUT TWO PIXELS**, counted
    /// (asked for by the Claude on Robin's Mac, 2026-12-26). A kind with a part that is not
    /// round is its solid only once the plant itself is under two pixels by its own draw;
    /// a bucket's plants are within a sixteenth of an octave of its middle, so none drawn
    /// as the solid is taller than two pixels and that sixteenth. From every height.
    #[test]
    fn no_plant_is_its_solid_while_taller_than_two_pixels() {
        let b = grass_and_oak();
        let px = 0.9 / 1000.0;
        let last = RUNG_SECTORS.len() - 1;
        let (mut solids, mut tallest) = (0usize, 0.0f64);
        for alt in [2.0, 3.7, 30.0, 100.0, 400.0] {
            for &(kind, scale, own, d) in &plants(200_000) {
                if kind != 0 {
                    continue;
                }
                if b.level(b.at(kind, scale, own, d), alt, 0.0, px) == last {
                    solids += 1;
                    tallest = tallest.max(0.6 * scale / (d * d + alt * alt).sqrt() / px);
                }
            }
        }
        println!("{solids} plants drawn as solids; the tallest is {tallest:.3} px");
        assert!(solids > 10_000, "the test looked at {solids} solids");
        assert!(
            tallest <= 2.0 * 2f64.powf(1.0 / Buckets::AN_OCTAVE),
            "{tallest} px"
        );
    }

    /// Every plant not cut away is in exactly one run; no run is empty; and a row's level
    /// is one run a level.
    #[test]
    fn the_runs_are_the_plants_not_cut_away_once_each() {
        let mut b = grass_and_oak();
        let mut counts = vec![0u32; b.len()];
        for &(kind, scale, own, d) in &plants(100_000) {
            counts[b.at(kind, scale, own, d)] += 1;
        }
        let mut first = 0;
        for (i, &n) in counts.iter().enumerate() {
            b.of[i] = (first, n);
            first += n;
        }
        let px = 0.9 / 1000.0;
        for cut in [0, 5, 20] {
            let runs = b.runs(1.7, 0.0, px, cut, 0.0);
            let kept: u32 = (0..b.len())
                .filter(|&i| b.step(i) >= cut)
                .map(|i| b.of[i].1)
                .sum();
            assert!(runs.iter().all(|r| r.n > 0));
            assert_eq!(runs.iter().map(|r| r.n).sum::<u32>(), kept);
            for w in runs.windows(2) {
                assert!(w[0].first + w[0].n <= w[1].first, "runs overlap");
            }
            let filled = counts.iter().filter(|&&n| n > 0).count();
            println!(
                "{cut} steps cut: {kept} plants in {} runs ({filled} buckets hold plants)",
                runs.len()
            );
            assert!(runs.len() * 4 < filled, "{} runs", runs.len());
        }
        assert_eq!(b.by_step(64).iter().sum::<u64>(), 100_000);
    }

    /// A bucket is cut away only where the shader's `held` is nothing for all of it, and a
    /// bucket all of whose plants have none is cut.
    #[test]
    fn a_bucket_is_cut_where_the_ground_has_taken_all_of_it_back() {
        let b = grass_and_oak();
        let held = |kind: usize, d: f64, cut: usize| {
            let h = [0.6, 18.0][kind];
            let then = h / (d * d + 1.7f64 * 1.7).sqrt();
            (4.0 * (then * HELD_BEYOND / (1.0e-3 * 2f64.powf(cut as f64 / STEPS_AN_OCTAVE))).log2())
                .clamp(0.0, 1.0)
        };
        let mut cut_with_weight = 0;
        for &(kind, scale, own, d) in &plants(100_000) {
            let step = b.step(b.at(kind, scale, own, d));
            for cut in [1usize, 4, 9, 30] {
                // The top step is always drawn; steps under zero are the set's own edge.
                if step < cut && held(kind, d, cut) > 0.0 {
                    cut_with_weight += 1;
                }
            }
        }
        assert_eq!(
            cut_with_weight, 0,
            "plants cut away that the ground still gives up"
        );
    }
}

/// ★ **THE LEVELS BETWEEN A PLANT'S OWN BLADES AND ITS SOLID** (docs/46 row 118): how many
/// blades each stands one for, made that many times as broad
/// (`Assembly::mesh_fewer_broader`). Four to one each time: two octaves of breadth a
/// level, as a level of a round part halves its facets across an octave of size twice.
/// With the plant's own blades and the solid they fill [`RUNG_SECTORS`]' four levels.
pub const BLADES_FOR_ONE: [usize; 2] = [4, 16];

pub fn rung_for(px_tall: f64) -> usize {
    let r = 0.5 * px_tall.max(0.0);
    if r <= 0.25 {
        return RUNG_SECTORS.len() - 1;
    }
    let needed = std::f64::consts::PI / (1.0 - 0.5 / r).clamp(-1.0, 1.0).acos();
    RUNG_SECTORS
        .iter()
        .rposition(|&n| n as f64 >= needed)
        .unwrap_or(0)
}

/// **Resolve the plants standing within `radius_m` of a coordinate.**
///
/// `mixture_at` answers what a point's land cover is made of — the same mixture the ground's albedo
/// comes from. `budget` bounds how many plants may be resolved at once (Law III: the minimal necessary
/// matter, not everything within sight); the nearest are kept, because those are the ones a viewer can
/// actually resolve.
///
/// Returns an empty list when nothing growable is there, which is the correct answer for open water,
/// bare rock and an ice sheet — and it costs nothing.
pub fn scatter(
    // Metres in a degree of latitude ON THE BODY the plants stand on
    // (`world::metres_per_degree` of its radius): a crown's width is metres of that ground.
    m_per_deg: f64,
    centre_lat: f64,
    centre_lon: f64,
    radius_m: f64,
    kinds: &[Kind],
    mats: &[Material],
    mixture_at: impl FnMut(f64, f64) -> Vec<(usize, f32)>,
    // How high the eye is above the ground here (m) — what turns a distance into an ANGLE.
    eye_m: f64,
    budget: usize,
) -> Vec<Sited> {
    let mut walk = Scatter::new(m_per_deg, centre_lat, centre_lon, radius_m, eye_m, budget);
    walk.advance(kinds, mats, mixture_at, || true);
    walk.finish()
}

/// **[`scatter`], able to stop between rows and go on later** (docs/46 row 99). The walk over a
/// kind's lattice is the long part of resolving the plants — a mixture asked at every cell — and a
/// frame has 33 ms. Each plant is a property of its own cell (`cell_unit`: no seed, no state, no
/// order dependence), so where the walk pauses cannot change what it finds: `scatter` IS this, run
/// without stopping, and a test holds the two equal.
pub struct Scatter {
    /// Metres in a degree of latitude on the body.
    m_per_deg: f64,
    centre_lat: f64,
    centre_lon: f64,
    radius_m: f64,
    eye_m: f64,
    budget: usize,
    /// Every plant that subtends this or more from the eye, and no budget
    /// ([`Scatter::down_to`]).
    theta_min: Option<f64>,
    /// The kind being walked, and the row of its lattice to resume at (`None`: from its first).
    kind: usize,
    row: Option<i64>,
    /// Where in `row` the walk was left: the next cell east and the reach the row began
    /// with (the reach is asked once a row, so a row left and come back to is the same row).
    col: Option<(i64, f64)>,
    /// Kinds not walked at all ([`Scatter::without`]).
    absent: Vec<bool>,
    /// The most plants the walk is asked to end with ([`Scatter::holding`]).
    at_most: usize,
    out: Vec<Sited>,
}

impl Scatter {
    pub fn new(
        m_per_deg: f64,
        centre_lat: f64,
        centre_lon: f64,
        radius_m: f64,
        eye_m: f64,
        budget: usize,
    ) -> Self {
        Scatter {
            m_per_deg,
            centre_lat,
            centre_lon,
            radius_m,
            eye_m,
            budget,
            theta_min: None,
            kind: 0,
            row: None,
            col: None,
            absent: Vec::new(),
            at_most: usize::MAX,
            out: Vec::new(),
        }
    }

    /// ★ **Every plant that subtends `theta_min` or more from an eye `eye_m` above the point**
    /// (docs/46 row 118): the kind's own height over the slant distance to where it stands.
    /// No budget and no radius: what bounds the walk is the angle, and a caller with a cost
    /// to hold chooses the angle ([`cut_for_budget`]). Nothing is cut afterwards, so the set
    /// has no edge that the angle did not make.
    pub fn down_to(
        m_per_deg: f64,
        centre_lat: f64,
        centre_lon: f64,
        eye_m: f64,
        theta_min: f64,
    ) -> Self {
        Scatter {
            m_per_deg,
            centre_lat,
            centre_lon,
            radius_m: f64::INFINITY,
            eye_m,
            budget: usize::MAX,
            theta_min: Some(theta_min.max(1e-12)),
            kind: 0,
            row: None,
            col: None,
            absent: Vec::new(),
            at_most: usize::MAX,
            out: Vec::new(),
        }
    }

    /// Room for `plants` before the walk begins: what the caller's last walk found. A hint
    /// and no limit. Without it the list grows by doubling, and one row's push copies every
    /// plant sited so far: at half a million plants that was 32 MB copied in one frame
    /// (measured 34–40 ms in the siting step at 5 m in a browser, docs/46 row 118).
    ///
    /// ★ Where the walk is asked to keep no more than a number (`holding`, called first),
    /// it has the room for that number from the start (docs/46 row 118, 4e): the last
    /// walk's count is too few for an eye coming down, and the list then doubled in one
    /// push, 372,000 to 434,000 plants (27 to 31 MB) copied in 17 to 19 ms where the clock
    /// cannot be asked. It is room the kept set has anyway, and less than doubling held
    /// (the old list and the new at once).
    pub fn expecting(mut self, plants: usize) -> Self {
        let room = if self.at_most == usize::MAX {
            plants
        } else {
            plants.max(self.at_most)
        };
        self.out
            .reserve_exact(room.min(self.at_most.saturating_mul(2)));
        self
    }

    /// ★ **No more than `at_most` plants are wanted, so no more than twice that are ever
    /// held** (docs/46 row 118). A walk by angle keeps every plant that subtends its angle,
    /// and a kind as small and dense as grass from an eye near the ground is millions of
    /// them: the list was bounded by nothing, and what was made of it took the machine's
    /// memory (2026-12-25). When the list reaches twice `at_most` it keeps the `at_most`
    /// that subtend most and the walk's angle rises to the least of them, so what follows is
    /// cut before it is kept. What is dropped is below the `at_most`-th largest angle seen,
    /// so the `at_most` largest the walk ends with are those of the walk with no bound: the
    /// smallest on screen go first, whichever kind they are.
    pub fn holding(mut self, at_most: usize) -> Self {
        self.at_most = at_most.max(1);
        self
    }

    /// Leave out the kinds marked `true`: those the caller knows stand nowhere within reach
    /// (their [`Stand`] holds none), whose lattices would be walked cell by cell for nothing.
    pub fn without(mut self, absent: Vec<bool>) -> Self {
        self.absent = absent;
        self
    }

    /// Walk on until done (`true`) or until `more()` says stop, asked after each row. `kinds`,
    /// `mats` and what `mixture_at` answers must be the same at every call of one walk.
    pub fn advance(
        &mut self,
        kinds: &[Kind],
        mats: &[Material],
        mixture_at: impl FnMut(f64, f64) -> Vec<(usize, f32)>,
        more: impl FnMut() -> bool,
    ) -> bool {
        self.advance_where(kinds, mats, mixture_at, |_, _| false, more)
    }

    /// [`advance`](Self::advance), with what makes a place barren whatever its cover says
    /// (a liquid over it) asked apart, and only of a cell that would hold a plant: the
    /// same plants as asking it of every cell, for the cost of asking it of those found.
    /// Measured 2026-12-27 from 13 km: 2.4 million cells of the tree lattice within reach
    /// and 1,200 plants kept; with the surface asked at every cell that set took 1,024
    /// frames to make.
    pub fn advance_where(
        &mut self,
        kinds: &[Kind],
        mats: &[Material],
        mut mixture_at: impl FnMut(f64, f64) -> Vec<(usize, f32)>,
        mut barren_at: impl FnMut(f64, f64) -> bool,
        mut more: impl FnMut() -> bool,
    ) -> bool {
        let (centre_lat, centre_lon, radius_m, budget) =
            (self.centre_lat, self.centre_lon, self.radius_m, self.budget);
        if kinds.is_empty() || radius_m <= 0.0 || budget == 0 {
            self.kind = kinds.len();
            return true;
        }
        let m_per_deg_lat = self.m_per_deg;

        for ki in self.kind..kinds.len() {
            let kind = &kinds[ki];
            let fol = crate::materials::index_of(mats, &kind.foliage);
            if kind.crown_m2 <= 0.0 {
                continue;
            }
            // The cover here, used ONLY to size the scan (below). Occupancy is still decided per cell at
            // each cell's own position, so density follows the ground rather than this one sample.
            let frac_here = mixture_at(centre_lat, centre_lon)
                .iter()
                .find(|&&(m, _)| m == fol)
                .map(|&(_, f)| f as f64)
                .unwrap_or(0.0);
            // ★ By budget (the old way), a kind that does not grow under the centre is not
            // walked: a rule about the observer, kept only for that path's own tests. By angle
            // (docs/46 row 118) the caller says which kinds stand nowhere within reach, and
            // every other kind is asked cell by cell, so a stand beside the eye is found.
            let skip = match self.theta_min {
                Some(_) => self.absent.get(ki).copied().unwrap_or(false),
                None => frac_here <= 0.0,
            };
            if skip {
                continue;
            }
            // ★★ **THE LATTICE IS A FACT ABOUT THE GROUND, NOT ABOUT THE OBSERVER** (docs/46 row 47).
            //
            // Spacing comes from the KIND's own crown and nothing else: at full cover one plant occupies
            // one crown, so plants sit sqrt(crown) apart. What it must NOT come from is the local cover
            // fraction, which is what it used to — cells were sized from `frac` sampled at the QUERY
            // CENTRE and indexed `-n..=n` about it, so the whole lattice was pinned to the camera and
            // every plant in the stand moved when you walked. Robin asked for the opposite in as many
            // words: *"so trees don't move to different positions when one turns one's head away and turns
            // back."*
            //
            // Cover still decides how MANY there are — by deciding whether each cell is occupied (below),
            // which is what a cover fraction means. That change also makes density follow the cover at
            // each PLANT's own position instead of the one sampled at the centre, so a stand thins out
            // across a boundary rather than being uniform to its edge.
            //
            // ★ **THE COST THIS CHANGES, MEASURED.** Spacing no longer widens where cover is thin, so a
            // sparse meadow now walks the same number of cells as a dense one — for grass (crown 0.011 m²,
            // so 0.106 m apart) that is ~π(r/0.106)² cells, about 220,000 over a 25 m disc. The old
            // lattice at 60% cover was ~1.7× cheaper and WRONG, and the whole test module went from 0.05 s
            // to 3.5 s when these tests started asking about realistic radii. Two honest ways down if it
            // matters: skip whole cells with a coarse cover test before sampling the mixture, or let
            // spacing come from a QUANTISED cover (stable within a band, so plants only shift when the
            // band does). Neither is worth doing before a rig measures a rebuild in a real scene.
            let cell_m = kind.crown_m2.sqrt();
            let d_lat = cell_m / m_per_deg_lat;
            // ★★★ **EACH KIND REACHES AS FAR AS IT IS WORTH REACHING** — and one radius for every kind is
            // why there were no trees at eye level.
            //
            // The caller used to hand in a single `(alt * 8).clamp(6, 120)`, which at 1.7 m eye height is
            // **13.6 m**, while oaks sit `sqrt(crown)` = 16 m apart. A query disc smaller than a lattice's
            // spacing cannot contain a single one of its cells, so **no oak could ever appear from standing
            // height, at any budget**. That number was a renderer's fidelity-versus-cost decision (docs/68)
            // wearing the model's clothes, and it was not derived from anything.
            //
            // Derived instead, from two things already known here: a kind's own density (`frac/crown`) and
            // the budget. The radius at which THIS kind alone would fill the budget is
            // `sqrt(budget / (π · density))` — beyond that its plants cannot win a slot however big they
            // look, so scanning further is provably wasted. Dense things get a small disc and sparse things
            // a large one, which is both correct and *cheaper*: grass reaches ~3.5 m (3.4k cells) and oaks
            // ~460 m (2.6k cells), against 285k cells for one 32 m disc that still would not have held the
            // oaks. The angular sort then decides which of them actually get drawn.
            let density = (frac_here / kind.crown_m2).max(1e-12);
            let reach_m = match self.theta_min {
                // By angle: the ground within the slant distance at which this kind subtends it.
                Some(theta) => {
                    let slant = kind.height_m / theta;
                    (slant * slant - self.eye_m * self.eye_m).max(0.0).sqrt()
                }
                None => (budget as f64 / (std::f64::consts::PI * density))
                    .sqrt()
                    .min(radius_m),
            };
            if reach_m <= 0.0 {
                continue;
            }
            let by_angle = self.theta_min.is_some();
            let lat_span = reach_m / m_per_deg_lat;
            // ★ Each KIND gets its own lattice, and they are meant to overlap — grass grows under an oak,
            // and their spacings differ by two orders of magnitude. What must never overlap is IDENTITY,
            // so the kind goes into the salt of every hash below (Robin: *"different flora types have
            // different spacing, so lattices will overlap"*).
            let salt = |n: u64| ki as u64 * 16 + n;
            let cz0 = ((centre_lat - lat_span) / d_lat).floor() as i64;
            let cz1 = ((centre_lat + lat_span) / d_lat).ceil() as i64;
            // A walk that was stopped resumes at the row it had not begun.
            let from = self.row.take().unwrap_or(cz0);
            let mut left = self.col.take();
            for cz in from..=cz1 {
                // The row's own latitude — from the ROW INDEX, never from the camera, or the east-west
                // spacing would drift with the observer exactly the way the whole lattice used to.
                let lat_row = cz as f64 * d_lat;
                let m_per_deg_lon = m_per_deg_lat * lat_row.to_radians().cos().abs().max(1e-6);
                let d_lon = cell_m / m_per_deg_lon;
                // By angle the reach is asked again each row: the angle rises when the list
                // is cut to what is wanted (`holding`).
                // A row left part-walked keeps the reach it began with.
                let at = left.take();
                let reach_m = match (at, self.theta_min) {
                    (Some((_, reach)), _) => reach,
                    (None, Some(theta)) => {
                        let slant = kind.height_m / theta;
                        (slant * slant - self.eye_m * self.eye_m).max(0.0).sqrt()
                    }
                    (None, None) => reach_m,
                };
                let lon_span = reach_m / m_per_deg_lon;
                let cx0 = match at {
                    Some((next, _)) => next,
                    None => ((centre_lon - lon_span) / d_lon).floor() as i64,
                };
                let cx1 = ((centre_lon + lon_span) / d_lon).ceil() as i64;
                for cx in cx0..=cx1 {
                    // ★ The clock is asked at each cell (docs/46 row 118, 4e: a piece of
                    // a plant build no longer than its slice). A row of the smallest kind
                    // near the ground is thousands of cells, and asked once a row the
                    // walk ran 1.2 to 1.3 slices between two looks. No count of cells is
                    // chosen: a look costs less than the cell's two reads of the ground.
                    if cx > cx0 && !more() {
                        self.kind = ki;
                        self.row = Some(cz);
                        self.col = Some((cx, reach_m));
                        return false;
                    }
                    // Jitter inside the cell so a stand is not a lattice — derived from the ABSOLUTE cell,
                    // so a plant's offset is as fixed as the cell it sits in.
                    let jx = cell_unit(cx, cz, salt(SALT_EAST)) - 0.5;
                    let jz = cell_unit(cx, cz, salt(SALT_NORTH)) - 0.5;
                    let lat = (cz as f64 + 0.5 + jz) * d_lat;
                    let lon = (cx as f64 + 0.5 + jx) * d_lon;
                    let dz = (lat - centre_lat) * m_per_deg_lat;
                    let dx = (lon - centre_lon) * m_per_deg_lon;
                    if dx * dx + dz * dz > reach_m * reach_m {
                        continue;
                    }
                    // **Cover decides OCCUPANCY.** A cover fraction is the share of ground this plant
                    // holds, so it is exactly the probability that a cell of its own size has one in it —
                    // and the draw is the cell's own deterministic number, so the answer is a property of
                    // that patch of ground forever.
                    let frac = mixture_at(lat, lon)
                        .iter()
                        .find(|&&(m, _)| m == fol)
                        .map(|&(_, f)| f as f64)
                        .unwrap_or(0.0);
                    if frac <= 0.0
                        || cell_unit(cx, cz, salt(SALT_THERE)) >= frac
                        || barren_at(lat, lon)
                    {
                        continue;
                    }
                    self.out.push(Sited {
                        id: crate::instance::InstanceId::derived(salt(0), (cx, cz), 0),
                        // Kept from where the scales are already in hand, so the budget below does not have
                        // to re-derive a metre-per-degree at every comparison.
                        dist_m: (dx * dx + dz * dz).sqrt(),
                        height_m: kind.height_m,
                        lat_deg: lat,
                        lon_deg: lon,
                        kind: ki,
                        yaw: cell_unit(cx, cz, salt(SALT_TURN)) * std::f64::consts::TAU,
                        // Real stands vary; ±25% about the assembly's own size.
                        scale: SCALE_LEAST + SCALE_SPAN * cell_unit(cx, cz, salt(SALT_SIZE)),
                        draw: cell_unit(cx, cz, salt(SALT_DRAW)),
                    });
                    if by_angle && self.out.len() >= self.at_most.saturating_mul(2) {
                        let eye_m = self.eye_m;
                        let angle = |s: &Sited| {
                            s.height_m / (s.dist_m * s.dist_m + eye_m * eye_m).sqrt().max(1e-12)
                        };
                        let keep = self.at_most;
                        self.out
                            .select_nth_unstable_by(keep - 1, |a, b| angle(b).total_cmp(&angle(a)));
                        let least = angle(&self.out[keep - 1]);
                        self.out.truncate(keep);
                        self.theta_min = self.theta_min.map(|t| t.max(least));
                    }
                }
                if cz < cz1 && !more() {
                    self.kind = ki;
                    self.row = Some(cz + 1);
                    return false;
                }
            }
        }
        self.kind = kinds.len();
        true
    }

    /// The plants found, the budget spent on what is biggest in the view.
    pub fn finish(self) -> Vec<Sited> {
        // ★★★ **THE BUDGET IS SPENT ON WHAT IS BIG IN THE VIEW, NOT ON WHAT IS UNDERFOOT.**
        //
        // This sorted by DISTANCE and truncated, which is not a rule — it is a way to bound a count, and it
        // silently decided that the 1,201st grass tuft at 3.5 m mattered more than every oak in the county.
        // Grass at a 0.35 cover fraction is ~31 plants per m², so a 1,200 budget is exhausted inside
        // `sqrt(1200/(31π))` ≈ 3.5 m: **a disc of columns centred under the camera**, which is exactly what
        // Robin reported seeing — *"the columns were clumped in one tiny area in center of viewport,
        // suspiciously crater like."* A radius-bounded budget drawn on the ground IS a crater.
        //
        // What decides whether something is worth resolving is how big it LOOKS: its own extent over its
        // distance, the angle it subtends. That is the same criterion docs/44 already uses to decide
        // whether to resolve anything at all, and the same one that turns a plant back into its albedo
        // above 300 m — so nothing new is being invented, and no per-kind quota has to be written. Grass
        // wins underfoot because it is underfoot; a 15 m oak wins at 100 m because it is 15 m tall.
        //
        // The slant includes the EYE HEIGHT, or a tuft directly below the camera would subtend infinity.
        let (mut out, eye_m, budget, by_angle) =
            (self.out, self.eye_m, self.budget, self.theta_min.is_some());
        // A set cut by angle keeps every plant it found, so it has no order to be put in (a
        // sort of the hundreds of thousands found below 300 m was most of a 100–270 ms
        // frame, docs/46 row 118); a set cut by number keeps its largest in the view.
        if !by_angle {
            out.sort_by(|a, b| subtended(b, eye_m).total_cmp(&subtended(a, eye_m)));
            out.truncate(budget);
        }
        out
    }
}

/// **What the flora mesh was built FROM** — the renderer's cache key (docs/68, docs/46 row 52).
///
/// The mesh is a CACHE of an answer the model can give at any instant: *which plants stand within
/// reach of this point.* A cache goes stale when its INPUTS change — and this one was keyed on the
/// camera's latitude and longitude alone. So it survived two things that change the answer: the
/// descent, which changes which plants are worth resolving, and the elevation tiles, which arrive
/// seconds later and move the ground.
///
/// ★★ MEASURED at Galway, 2026-08-09. The anchor froze the pre-tile ground (426 m); the tiles
/// revised it to 390 m; the plants stayed where the frozen number put them, **36.1 m in the air**,
/// for the whole descent — `|anchor − eye|` came back as `|36.1 − alt|` at every altitude the rig
/// visited. From 1.5 m with the eye pitched down, 36 m overhead is BEHIND the camera: all eight
/// corners of the mesh's bounds projected with negative `w`. Meanwhile `flora_count` reported
/// 1,200 and the draw reported 43,200 triangles the entire way down, which is why nine
/// deploy-and-photograph cycles bisected toward the GPU and found nothing wrong there.
///
/// The lesson is the one docs/68 is built on: a renderer that BAKES a model answer owns a copy
/// that the model cannot correct. Ask again, or be told when to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Built {
    pub lat: f64,
    pub lon: f64,
    /// Metres in a degree of latitude on the body the plants stand on: what makes a move in
    /// degrees a move in metres.
    pub m_per_deg: f64,
    /// Ground elevation under the anchor (m above sea level) — the number the streamed tiles revise.
    pub ground_m: f64,
    /// The eye height the angular budget was spent at (m). The budget buys SUBTENDED ANGLE, so
    /// altitude decides WHICH plants win a slot, not merely how many.
    pub alt_m: f64,
    /// ★ **The season the plants were coloured for** — `solar::senescence_fraction` at this latitude,
    /// 0..1. An input to the answer like the others: a mesh built in June is not the answer in
    /// December even if nobody has moved, and until this was in the key nothing invalidated it when
    /// the epoch changed (docs/46 row 58).
    pub turned: f64,
    /// The angular size (rad) at which a plant of this set stops being geometry
    /// ([`instance_weight`]'s cut): the set holds every plant down to [`HELD_BEYOND`] under it.
    pub theta_cut: f64,
    /// The cut that was asked for when the set was begun, by the cover under the eye
    /// ([`cut_for_budget`]); `theta_cut` is this, or higher where the ground around grew more
    /// plants than that foresaw. What a fresh asking is compared with.
    pub theta_asked: f64,
    /// The shortest slant distance (m) at which any kind growing here is at that cut, and no
    /// shorter than the eye's height: how far away the plants are whose hand-over a move of
    /// the eye could change.
    pub rim_m: f64,
    /// How many plants this mesh holds.
    pub n: usize,
}

/// The steps a set is cut by, an octave of angular size (`clock::Recut`). ★ DECLARED
/// resolution of the re-cut, not a measured quantity: an eighth of an octave is half the
/// quarter octave a plant fades over at the set's edge.
pub const STEPS_AN_OCTAVE: f64 = 8.0;

/// One such step, as a ratio of angle.
pub fn one_step() -> f64 {
    2f64.powf(1.0 / STEPS_AN_OCTAVE)
}

impl Built {
    /// Is a mesh built for `self` still the answer at `fresh`? Tolerances rather than equality:
    /// rebuilding on every float wobble would walk a quarter of a million lattice cells per frame.
    pub fn still_current(&self, fresh: &Built) -> bool {
        self.stale_because(fresh).is_none()
    }

    /// Which input moved, when a mesh built for `self` is no longer the answer at `fresh`.
    /// (`one_step`: a set is cut by [`STEPS_AN_OCTAVE`] steps an octave of angle.)
    pub fn stale_because(&self, fresh: &Built) -> Option<&'static str> {
        let moved_m = ((self.lat - fresh.lat).powi(2) + (self.lon - fresh.lon).powi(2)).sqrt()
            * self.m_per_deg;
        // GROUND: a quarter of a metre is well under the shortest plant the engine draws (a
        // 0.35 m tuft), so any revision large enough to hide one forces a rebuild.
        let ground_moved = (self.ground_m - fresh.ground_m).abs();
        // ALTITUDE: the budget spends on angle, which goes as 1/slant, so equal RATIOS are equal
        // changes — a rule that behaves the same at 4 km and at 1.5 m, which no absolute
        // threshold does.
        // SEASON: the senescent endmembers differ by ~30% in red across the whole 0..1, so a hundredth
        // of the way through autumn is under a pixel level and not worth a rebuild.
        let season_moved = (self.turned - fresh.turned).abs();
        // ★ POSE, in octaves of angular size (docs/46 row 118): the set holds every plant half
        // an octave past its cut ([`HELD_BEYOND`]), and it is still the answer while no slant
        // distance that matters has changed by more than a quarter. The plants a move can
        // matter to are those near the cut, `rim_m` away or more, and a move of the eye
        // changes a slant by at most its own length.
        let quarter = 2f64.powf(0.25);
        let eye_moved = (moved_m * moved_m + (fresh.alt_m - self.alt_m).powi(2)).sqrt();
        // ★ The eye's HEIGHT by itself makes no set stale (docs/46 row 118, 2026-12-26). A
        // rule that it did stood here while a plant's level was chosen when its set was
        // built: a set made at 100 m was kept at eye height with every plant at the level
        // it had from 100 m. The level is now worked out from the eye each frame
        // ([`Buckets`]), and which plants a set HOLDS is the rule below: a change of height
        // is a move of the eye like any other.
        if eye_moved >= (quarter - 1.0) * self.rim_m.max(1e-3) {
            Some("the eye moved")
        } else if ground_moved >= 0.25 {
            Some("the ground under the eye was revised")
        } else if fresh.theta_asked.max(1e-12) / self.theta_asked.max(1e-12) >= quarter {
            // The cut the frame's cost asks for has risen by as much (fewer plants): the
            // set is cut a step at a time meanwhile (`clock::Recut`).
            Some("the cut asked for moved")
        } else if self.theta_asked.max(1e-12) / fresh.theta_asked.max(1e-12) >= one_step() {
            // ★ Or has FALLEN by one of the steps a set is cut by (docs/46 row 118,
            // 2026-12-26): the device has time for a step more plants than this set holds,
            // and only a new set can give it them. With a quarter octave to fall before a
            // new set was made, a set grown from few came to rest anywhere in that
            // quarter octave under what the device has time for (200,607 plants where a
            // set cut down from many drew 315,194): where a set settles must not turn on
            // where it began.
            Some("there is time for a step more")
        } else if season_moved >= 0.01 {
            Some("the season moved")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod cache_tests {
    use super::*;

    const EARTH_M_PER_DEG: f64 = 6_371_000.0 * std::f64::consts::PI / 180.0;

    fn at(lat: f64, lon: f64, ground_m: f64, alt_m: f64) -> Built {
        Built {
            lat,
            lon,
            m_per_deg: EARTH_M_PER_DEG,
            ground_m,
            alt_m,
            turned: 0.0,
            theta_cut: 0.0,
            theta_asked: 0.0,
            // The nearest any plant can be: the eye's own height.
            rim_m: alt_m,
            n: 1200,
        }
    }

    /// ★ RESTATED 2026-12-26 (docs/46 row 118). This said a set made at 100 m is not kept at
    /// eye height, however far its rim, because each plant's level was chosen for the eye
    /// that built it. The level is now worked out from the eye each frame ([`Buckets`]); what
    /// a set HOLDS turns on the rim: with a tuft at the cut 600 m off, the set made at 100 m
    /// holds tufts out to a slant of 849 m, which from eye height is 849 m along the ground
    /// against 843 m. So it is kept; with the rim near, it is not.
    #[test]
    fn a_change_of_height_makes_a_set_stale_by_its_rim_like_any_move() {
        let mut high = at(53.5, -8.5, 60.0, 100.0);
        high.rim_m = 600.0; // a large picture: a tuft is at the cut 600 m off
        let low = Built { alt_m: 1.7, ..high };
        assert_eq!(high.stale_because(&low), None);
        assert_eq!(low.stale_because(&high), None);
        // A rim 400 m off: 98.3 m is more than 0.189 of it.
        let mut near = high;
        near.rim_m = 400.0;
        assert_eq!(near.stale_because(&low), Some("the eye moved"));
    }

    /// **A change of season invalidates the mesh without anyone moving** (docs/46 row 58). The plants
    /// are coloured for the season they were built in; the epoch is an input like the ground height.
    #[test]
    fn a_new_season_makes_the_mesh_stale() {
        let june = at(53.27, -9.05, 390.0, 1.6);
        let mut december = june;
        december.turned = 1.0;
        assert!(!june.still_current(&december));
        let mut barely = june;
        barely.turned = 0.005;
        assert!(
            june.still_current(&barely),
            "a hundredth of an autumn is under a pixel level"
        );
    }

    /// ★★ **THE BUG THIS EXISTS FOR** (2026-08-09). The elevation tiles stream in seconds after the
    /// scene loads and REVISE the ground under the camera — at Galway, by 36 m. The flora mesh was
    /// keyed on latitude and longitude alone, so nothing about that revision invalidated it: every
    /// plant stayed at the height the pre-tile guess put it, hanging in the air, for the rest of the
    /// session. From standing height with the eye pitched down they were *behind the camera*, and the
    /// scene reported 1,200 plants and 43,200 triangles the whole time.
    ///
    /// Ground is checked at a quarter of a metre because the shortest plant the engine draws is a
    /// 0.35 m tuft: any revision big enough to bury one has to force a rebuild.
    #[test]
    fn a_revised_ground_makes_the_mesh_stale() {
        let before = at(53.10, -9.45, 426.6, 4000.0);
        let after_tiles = at(53.10, -9.45, 390.5, 4000.0);
        assert!(
            !before.still_current(&after_tiles),
            "a 36 m correction to the ground must invalidate the mesh standing on it"
        );
        // A revision far below the shortest plant is not worth a quarter-million-cell rebuild.
        assert!(before.still_current(&at(53.10, -9.45, 426.7, 4000.0)));
    }

    /// The other half of the same bug: the budget buys SUBTENDED ANGLE, so the eye's height decides
    /// which plants win a slot — not merely how many. Keyed on position alone, a descent from 4 km to
    /// standing height reused the selection made at 4 km, which is the wrong 1,200 plants.
    #[test]
    fn descending_makes_the_mesh_stale() {
        let high = at(53.10, -9.45, 390.0, 4000.0);
        assert!(!high.still_current(&at(53.10, -9.45, 390.0, 1.5)));
        // Ratios, not absolutes: the SAME rule has to behave at 4 km and at 1.5 m.
        assert!(high.still_current(&at(53.10, -9.45, 390.0, 4200.0)));
        let low = at(53.10, -9.45, 390.0, 1.5);
        assert!(low.still_current(&at(53.10, -9.45, 390.0, 1.6)));
        assert!(!low.still_current(&at(53.10, -9.45, 390.0, 3.0)));
    }

    #[test]
    fn a_set_that_could_be_a_step_larger_is_made_again() {
        let here = Built {
            theta_asked: 1.0e-2,
            ..at(53.10, -9.45, 390.0, 1.5)
        };
        let asked = |by: f64| Built {
            theta_asked: here.theta_asked * by,
            ..here
        };
        // Time for a step more plants (a cut a step lower): a new set.
        assert_eq!(
            here.stale_because(&asked(1.0 / one_step() / 1.001)),
            Some("there is time for a step more")
        );
        assert!(here.still_current(&asked(1.0 / one_step() * 1.001)));
        // Time for fewer: the set is kept (and cut by steps) until a quarter octave.
        assert!(here.still_current(&asked(2f64.powf(0.25) / 1.001)));
        assert_eq!(
            here.stale_because(&asked(2f64.powf(0.25) * 1.001)),
            Some("the cut asked for moved")
        );
    }

    /// ★ RESTATED 2026-12-27 (docs/46 row 118). This said: walking 2.5 m makes the set stale
    /// and 1.25 m does not, at any height, a number of metres nobody derived. What decides it
    /// now is how far away the plants near the hand-over are (`rim_m`): a move under
    /// `2^¼ − 1` (0.189) of that changes no angular size by a quarter octave.
    #[test]
    fn a_move_makes_the_set_stale_by_how_far_its_rim_is() {
        let step = |m: f64| m / EARTH_M_PER_DEG;
        // Nothing nearer than the eye's own 1.5 m: 0.2 m holds, 0.4 m does not.
        let here = at(53.10, -9.45, 390.0, 1.5);
        assert!(here.still_current(&at(53.10 + step(0.2), -9.45, 390.0, 1.5)));
        assert!(!here.still_current(&at(53.10 + step(0.4), -9.45, 390.0, 1.5)));
        // The hand-over 20 m off: the old 2.5 m holds, 5 m does not.
        let far = Built {
            rim_m: 20.0,
            ..here
        };
        assert!(far.still_current(&at(53.10 + step(2.5), -9.45, 390.0, 1.5)));
        assert!(!far.still_current(&at(53.10 + step(5.0), -9.45, 390.0, 1.5)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EARTH_M_PER_DEG: f64 = 6_371_000.0 * std::f64::consts::PI / 180.0;

    fn kinds() -> (Vec<Kind>, Vec<Material>) {
        let mats = crate::materials::load();
        let oak = crate::assembly::shipped::load("broadleaf-tree-oak");
        let tuft = crate::assembly::shipped::load("grass-tuft");
        (
            vec![
                Kind::from_assembly(&oak, "broadleaf_foliage"),
                Kind::from_assembly(&tuft, "grass"),
            ],
            mats,
        )
    }

    /// ★ **A walk asked for no more than N holds no more than 2N, and ends with the N a walk
    /// with no bound would rank first** (docs/46 row 118). Grass from an eye 0.4 m up, every
    /// tuft that subtends a pixel of a 480-row frame: tens of thousands here, millions at
    /// its real density over the same ground.
    /// A walk left at every look at the clock, within its rows too, sites the plants of
    /// a walk never left (docs/46 row 118, 4e).
    #[test]
    fn a_walk_left_within_its_rows_sites_the_same_plants() {
        let (k, mats) = kinds();
        let grass = crate::materials::index_of(&mats, "grass");
        let mix = vec![(grass, 0.2f32)];
        let (eye, theta) = (0.4, 1.88e-3 * 8.0);
        let walk = |go_on: bool| {
            let mut w = Scatter::down_to(EARTH_M_PER_DEG, 53.1, -9.45, eye, theta).holding(2_000);
            let mut stops = 0usize;
            while !w.advance_where(&k, &mats, |_, _| mix.clone(), |_, _| false, || go_on) {
                stops += 1;
            }
            (w.finish(), stops)
        };
        let (whole, none) = walk(true);
        let (cut, stops) = walk(false);
        assert_eq!(none, 0);
        // The control: the walk was left within rows, not only between them (left once
        // a row it stops no more often than it has rows, and the reach only shrinks).
        let rows = (2.0 * 0.4 / (1.88e-3 * 8.0) / 0.106) as usize + 2;
        assert!(
            stops > rows,
            "left {stops} times over about {rows} rows: no row was left part-walked"
        );
        assert_eq!(whole.len(), cut.len());
        for (a, b) in whole.iter().zip(&cut) {
            assert_eq!(a.id, b.id);
        }
    }

    /// A walk that finds more than it expected, and no more than it is asked to keep,
    /// never copies its list to grow it (docs/46 row 118, 4e).
    #[test]
    fn a_walk_asked_to_keep_a_number_has_its_room_from_the_start() {
        let (k, mats) = kinds();
        let grass = crate::materials::index_of(&mats, "grass");
        let mix = vec![(grass, 0.2f32)];
        let (eye, theta) = (0.4, 1.88e-3 * 8.0);
        const KEEP: usize = 100_000;
        let mut w = Scatter::down_to(EARTH_M_PER_DEG, 53.1, -9.45, eye, theta)
            .holding(KEEP)
            .expecting(10);
        let room = w.out.capacity();
        while !w.advance_where(&k, &mats, |_, _| mix.clone(), |_, _| false, || true) {}
        // The control: more were found than expected, and no more than asked to keep.
        assert!(
            w.out.len() > 1_000 && w.out.len() <= KEEP,
            "{} plants found: nothing is tested",
            w.out.len()
        );
        assert_eq!(
            w.out.capacity(),
            room,
            "the list grew from room for {room} while {} plants were sited",
            w.out.len()
        );
    }

    #[test]
    fn a_walk_holding_no_more_than_it_is_asked_keeps_the_largest_on_screen() {
        let (k, mats) = kinds();
        let grass = crate::materials::index_of(&mats, "grass");
        let mix = vec![(grass, 0.2f32)];
        let (eye, theta) = (0.4, 1.88e-3 * 8.0);
        let angle = |s: &Sited| s.height_m / (s.dist_m * s.dist_m + eye * eye).sqrt();
        let walk = |at_most: Option<usize>| {
            let mut w = Scatter::down_to(EARTH_M_PER_DEG, 53.1, -9.45, eye, theta);
            if let Some(n) = at_most {
                w = w.holding(n);
            }
            let mut most = 0usize;
            // A row at a time, as a build spread over frames walks it.
            while !w.advance_where(&k, &mats, |_, _| mix.clone(), |_, _| false, || false) {
                most = most.max(w.out.len());
            }
            most = most.max(w.out.len());
            let mut out = w.finish();
            out.sort_by(|a, b| angle(b).total_cmp(&angle(a)));
            (out, most)
        };
        let (all, _) = walk(None);
        const N: usize = 2_000;
        assert!(
            all.len() > 10 * N,
            "the unbounded walk found only {} tufts: nothing is tested",
            all.len()
        );
        let (held, most) = walk(Some(N));
        assert!(most <= 2 * N, "the walk held {most} at once, asked for {N}");
        assert!(held.len() >= N, "the walk ended with {} of {N}", held.len());
        for (i, (a, b)) in all.iter().zip(&held).take(N).enumerate() {
            assert_eq!(a.id, b.id, "the {i}th largest on screen differs");
        }
    }

    /// **The density is the class's own cover fraction, not a dial.**
    ///
    /// A stand of 18 m oaks comes out at tens per hectare and a pasture at tens of tufts per square
    /// metre — four orders of magnitude apart — from ONE rule and the plants' own geometry.
    #[test]
    fn how_many_plants_grow_here_follows_from_how_much_ground_they_cover() {
        let (k, _) = kinds();
        let oak = &k[0];
        let tuft = &k[1];
        // Crown footprints, read off the assemblies.
        assert!(
            (oak.crown_m2 - std::f64::consts::PI * 81.0).abs() < 1.0,
            "an 18 m crown covers ~254 m², got {:.0}",
            oak.crown_m2
        );
        assert!(
            tuft.crown_m2 < 0.05,
            "a tuft covers a hand's width, got {:.3}",
            tuft.crown_m2
        );
        // IGBP class 4 is 0.75 broadleaf; class 10 is 0.80 grass.
        let oaks_per_ha = 0.75 / oak.crown_m2 * 10_000.0;
        let tufts_per_m2 = 0.80 / tuft.crown_m2;
        assert!(
            (10.0..80.0).contains(&oaks_per_ha),
            "a stand of mature oaks is tens per hectare, got {oaks_per_ha:.0}"
        );
        assert!(
            (20.0..200.0).contains(&tufts_per_m2),
            "a pasture is tens of tufts per m², got {tufts_per_m2:.0}"
        );
    }

    /// ★ A walk stopped after every row finds exactly the plants of a walk never stopped (docs/46
    /// row 99) — and one stopped at other places too, since where it pauses is not an input.
    #[test]
    fn a_scatter_walked_in_pieces_is_the_scatter_walked_at_once() {
        let (ks, mats) = kinds();
        let mix = |_: f64, _: f64| -> Vec<(usize, f32)> {
            ks.iter()
                .map(|k| (crate::materials::index_of(&mats, &k.foliage), 0.3))
                .collect()
        };
        let whole = scatter(
            EARTH_M_PER_DEG,
            45.3,
            -69.0,
            60.0,
            &ks,
            &mats,
            mix,
            12.0,
            400,
        );
        assert!(
            whole.len() > 100,
            "{} plants: the case is not empty",
            whole.len()
        );
        for every in [1usize, 3, 17] {
            let mut walk = Scatter::new(EARTH_M_PER_DEG, 45.3, -69.0, 60.0, 12.0, 400);
            let (mut calls, mut stops) = (0usize, 0usize);
            loop {
                let done = walk.advance(&ks, &mats, mix, || {
                    calls += 1;
                    calls % every != 0
                });
                if done {
                    break;
                }
                stops += 1;
            }
            println!("every {every}: stopped {stops} times");
            assert!(
                stops >= 2 && (every > 1 || stops > 10),
                "{stops} stops: really in pieces"
            );
            let pieces = walk.finish();
            assert_eq!(pieces.len(), whole.len());
            for (a, b) in pieces.iter().zip(&whole) {
                assert_eq!(a.id, b.id);
                assert_eq!(
                    (a.lat_deg.to_bits(), a.lon_deg.to_bits(), a.kind),
                    (b.lat_deg.to_bits(), b.lon_deg.to_bits(), b.kind)
                );
                assert_eq!(
                    (a.yaw.to_bits(), a.scale.to_bits(), a.dist_m.to_bits()),
                    (b.yaw.to_bits(), b.scale.to_bits(), b.dist_m.to_bits())
                );
            }
        }
    }

    /// **The ladder's rungs are held to half a pixel**: at the largest size a rung is given,
    /// its facets stand no more than half a pixel inside the round part, and the rung below
    /// would stand further; the finest takes everything larger.
    /// ★ **THE LADDER'S AREA** (docs/46 row 118, condition (c) of the decision of 2026-12-26):
    /// the solid's outline, which the shader spends to make the solid hide what the count
    /// says, is the solid's own, measured off its mesh from many sides. The bound is derived:
    /// eight sides are between 2 cos(pi/8) and 2 corner radii broad as the plant turns, so
    /// from one side the side's part is within the narrowest's distance from the mean; over
    /// the turns (every plant has its own) the mean is exact.
    #[test]
    fn the_solids_outline_is_its_meshs_from_every_side() {
        // The mean is nearer the broadest (2) than the narrowest, so the narrowest is the
        // farther from it: 5.2 %.
        let range = 1.0 - 2.0 * (std::f64::consts::PI / 8.0).cos() / SOLID_BREADTH;
        assert!(
            range > 2.0 / SOLID_BREADTH - 1.0 && range < 0.053,
            "{range}"
        );
        for (crown, tall) in [(0.01131, 0.35), (254.5, 15.0), (1.0, 0.1), (0.2, 3.0)] {
            let m = solid_mesh(crown, tall);
            // Closed: every edge is shared by two triangles, once each way.
            let mut edges = std::collections::HashMap::new();
            let key = |i: u32| m.vertices[i as usize].pos.map(|c| (c * 1e5).round() as i64);
            for t in m.indices.chunks(3) {
                for e in 0..3 {
                    *edges.entry((key(t[e]), key(t[(e + 1) % 3]))).or_insert(0) += 1;
                }
            }
            for ((a, b), n) in &edges {
                assert_eq!((*n, edges.get(&(*b, *a))), (1, Some(&1)), "an open edge");
            }
            for zen in [0.0f64, 15.0, 35.0, 55.0, 75.0, 88.0] {
                let down = zen.to_radians().cos();
                let mut mean = 0.0;
                let turns = 64;
                for t in 0..turns {
                    let az = t as f64 / turns as f64 * std::f64::consts::TAU;
                    let s = zen.to_radians().sin();
                    let to_eye = [s * az.cos(), down, s * az.sin()];
                    // A convex solid's outline: its faces turned to the eye, each by how
                    // squarely it is turned.
                    let mut seen = 0.0;
                    for tri in m.indices.chunks(3) {
                        let p = |i: usize| m.vertices[tri[i] as usize].pos.map(|c| c as f64);
                        let (a, b, c) = (p(0), p(1), p(2));
                        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                        let n = [
                            u[1] * v[2] - u[2] * v[1],
                            u[2] * v[0] - u[0] * v[2],
                            u[0] * v[1] - u[1] * v[0],
                        ];
                        let nrm = m.vertices[tri[0] as usize].nrm.map(|c| c as f64);
                        // Wound to face out: the face's own normal is the one it carries.
                        assert!(n[0] * nrm[0] + n[1] * nrm[1] + n[2] * nrm[2] > 0.0);
                        seen +=
                            0.5 * (n[0] * to_eye[0] + n[1] * to_eye[1] + n[2] * to_eye[2]).max(0.0);
                    }
                    let said = solid_outline_m2(crown, tall, down);
                    let side = said - crown * down;
                    assert!(
                        (seen - said).abs() <= range * side + 1e-4 * said,
                        "crown {crown} tall {tall} at {zen} deg, turn {t}: {seen} against {said}"
                    );
                    mean += seen / turns as f64;
                }
                let said = solid_outline_m2(crown, tall, down);
                assert!(
                    (mean - said).abs() < 1e-3 * said,
                    "{mean} against {said} at {zen}"
                );
            }
        }
        // The plan holds the crown's area.
        let r = solid_radius_m(2.0);
        assert!((2.0 * std::f64::consts::SQRT_2 * r * r - 2.0).abs() < 1e-12);
        // And the shader spends this breadth and no other.
        let shader = include_str!("../../../../shaders/globe.wgsl");
        assert!(shader.contains(&format!("{SOLID_BREADTH:.6} * across * tall")));
    }

    #[test]
    fn a_plant_whose_parts_are_under_a_pixel_is_drawn_as_its_solid() {
        let last = RUNG_SECTORS.len() - 1;
        // Round parts only: the rung for its height, whatever the draw.
        for own in [0.0, 0.5, 0.999] {
            assert_eq!(level_for(40.0, None, own), rung_for(40.0));
            assert_eq!(level_for(0.4, None, own), last);
        }
        // A part two pixels broad and more: its own facets, never the solid, even where
        // its height alone would ask for the coarsest rung.
        for own in [0.0, 0.5, 0.999] {
            assert!(level_for(400.0, Some(2.0), own) < last);
            assert!(level_for(1.0, Some(8.0), own) < last);
        }
        // A part under a pixel on a plant many pixels tall: fewer, broader blades, the
        // finest whose blade is a pixel and more (never the solid, never its own).
        for own in [0.0, 0.5, 0.999] {
            assert_eq!(level_for(400.0, Some(1.0 - 1e-9), own), 1);
            assert_eq!(
                level_for(400.0, Some(0.3), own),
                if own < 0.26 { 1 } else { 2 }
            );
            assert_eq!(
                level_for(400.0, Some(0.05), own),
                if own == 0.0 { 2 } else { 2 }
            );
            assert_eq!(level_for(40.0, Some(0.01), own), 2);
        }
        // The solid only where the whole plant is a pixel or two: all solids under one
        // pixel tall, none over two, by the plant's own draw between.
        for own in [0.0, 0.5, 0.999] {
            assert_eq!(level_for(1.0 - 1e-9, Some(0.001), own), last);
            assert!(level_for(2.0, Some(0.001), own) < last);
        }
        assert_eq!(level_for(1.5, Some(0.001), 0.9), last);
        assert_eq!(level_for(1.5, Some(0.001), 0.1), 2);
        // Across the octave between, the share drawn as their own blades rises evenly
        // with the part's size in octaves.
        let share = |px: f64| {
            (0..1000)
                .filter(|&i| level_for(400.0, Some(px), (i as f64 + 0.5) / 1000.0) != 0)
                .count() as f64
                / 1000.0
        };
        assert!((share(2f64.powf(0.25)) - 0.75).abs() < 1e-3);
        assert!((share(2f64.powf(0.5)) - 0.5).abs() < 1e-3);
        assert!((share(2f64.powf(0.75)) - 0.25).abs() < 1e-3);
    }

    #[test]
    fn a_rung_is_the_coarsest_within_half_a_pixel() {
        let sagitta = |px_tall: f64, n: usize| {
            0.5 * px_tall * (1.0 - (std::f64::consts::PI / n as f64).cos())
        };
        let mut seen = [false; RUNG_SECTORS.len()];
        for i in 1..4000 {
            let px = i as f64 * 0.05;
            let rung = rung_for(px);
            seen[rung] = true;
            if rung > 0 {
                assert!(
                    sagitta(px, RUNG_SECTORS[rung]) <= 0.5 + 1e-9,
                    "{px} px on rung {rung}: {} px inside",
                    sagitta(px, RUNG_SECTORS[rung])
                );
            }
            if rung + 1 < RUNG_SECTORS.len() {
                assert!(
                    sagitta(px, RUNG_SECTORS[rung + 1]) > 0.5,
                    "{px} px could have had rung {}",
                    rung + 1
                );
            }
        }
        assert!(seen.iter().all(|&s| s), "every rung is used: {seen:?}");
        // And each is cheaper than the one above it.
        for r in 1..RUNG_SECTORS.len() {
            let ((rings, sectors), sides) = rung_cut(r);
            let ((rings_up, sectors_up), sides_up) = rung_cut(r - 1);
            assert!(rings * sectors < rings_up * sectors_up && sides <= sides_up);
        }
        assert_eq!(
            rung_cut(0),
            ((12, 20), 6),
            "the finest is the mesh a plant always had"
        );
    }

    /// **★ AN UNWATCHED MEADOW KEEPS ITS TUFTS.** Law IV in its sharpest form: the scatter is derived
    /// from position, so looking away and coming back — or arriving from a different direction, or with
    /// a different budget — cannot move a single plant.
    #[test]
    fn the_same_ground_grows_the_same_plants_every_time() {
        let (k, mats) = kinds();
        let grass = crate::materials::index_of(&mats, "grass");
        let mix = |_: f64, _: f64| vec![(grass, 0.8f32)];
        let a = scatter(EARTH_M_PER_DEG, 53.1, -9.45, 6.0, &k, &mats, mix, 1.7, 200);
        let b = scatter(EARTH_M_PER_DEG, 53.1, -9.45, 6.0, &k, &mats, mix, 1.7, 200);
        assert!(!a.is_empty(), "a pasture grows something");
        assert_eq!(a.len(), b.len(), "the same ground grows the same number");
        for (p, q) in a.iter().zip(&b) {
            assert!(
                (p.lat_deg - q.lat_deg).abs() < 1e-12 && (p.lon_deg - q.lon_deg).abs() < 1e-12,
                "a plant moved between two looks at the same ground"
            );
            assert!((p.yaw - q.yaw).abs() < 1e-12 && (p.scale - q.scale).abs() < 1e-12);
        }
        // ★ AMENDED 2026-08-05. This demanded that a smaller budget return a PREFIX BY DISTANCE, which
        // was true when the budget was spent nearest-first and is not now: it is spent on what SUBTENDS
        // the most, and `scale` varies ±25%, so a slightly larger tuft can outrank a slightly nearer
        // one. That is the rule working, not failing. What the test was really guarding is that a
        // tighter budget SELECTS from the same meadow rather than re-rolling it — which is the property
        // determinism actually promises, and it still holds.
        let few = scatter(EARTH_M_PER_DEG, 53.1, -9.45, 6.0, &k, &mats, mix, 1.7, 20);
        // Nearly the budget, not exactly it — see the note in
        // `the_budget_buys_what_can_be_seen_not_what_is_underfoot`. A sub-millimetre change in a
        // clump's crown moves the scan's last cell, and demanding an exact count asserts a precision
        // grass does not have. The property under test is BELOW: the same meadow, selected from.
        assert!(
            (18..=20).contains(&few.len()),
            "a tight budget should be nearly spent, got {}",
            few.len()
        );
        for p in &few {
            let same = a
                .iter()
                .find(|q| q.id == p.id)
                .expect("a tighter budget must SELECT from the same meadow, not grow a new one");
            assert!(
                (p.lat_deg - same.lat_deg).abs() < 1e-12
                    && (p.lon_deg - same.lon_deg).abs() < 1e-12
                    && (p.scale - same.scale).abs() < 1e-12,
                "and the plant it kept is the same plant"
            );
        }
    }

    /// ★★★ **THE BUDGET IS NOT A CRATER.** Robin, on an earlier render (2026-08-05): *"when I scrolled
    /// in far enough trees should be visible, the columns were clumped in one tiny area in center of
    /// viewport, suspiciously crater like."*
    ///
    /// That is what a NEAREST-FIRST budget draws. Grass at a 0.35 cover fraction is ~31 plants per m²,
    /// so 1,200 of them are exhausted inside `sqrt(1200/(31π))` ≈ 3.5 m — a disc of columns centred
    /// under the camera, with every oak in the county starved out. The rule was never a design; it was
    /// a way to bound a count.
    ///
    /// Spending the budget on what SUBTENDS THE MOST fixes it without a per-kind quota: the oaks are
    /// present because they are 15 m tall, and the stand reaches far beyond the grass.
    #[test]
    fn the_budget_buys_what_can_be_seen_not_what_is_underfoot() {
        let (kinds, mats) = kinds();
        let leaf = crate::materials::index_of(&mats, "broadleaf_foliage");
        let grass = crate::materials::index_of(&mats, "grass");
        // Maine's mixed forest: 45% broadleaf, 35% grass — the mixture that produced the crater.
        let mix = move |_: f64, _: f64| vec![(leaf, 0.45f32), (grass, 0.35f32)];
        let got = scatter(
            EARTH_M_PER_DEG,
            45.3,
            -69.0,
            60.0,
            &kinds,
            &mats,
            mix,
            1.7,
            1200,
        );
        // ★ NOT an exact 1200. Robin, 2026-08-12, when a 0.07 mm change in the clump's crown moved
        // this to 1198: *"remember there is variance in nature; I think 0.07 mm on a blade of grass may
        // not be enough to get uptight about."* Right — and `scatter` itself varies every clump's
        // `scale`, because real stands are not clones. A budget that must land on its exact ceiling is
        // asserting a precision the thing being measured does not have. What matters is that the budget
        // is SPENT, not that it is spent to the last plant.
        assert!(
            got.len() > 1150 && got.len() <= 1200,
            "the budget should be spent, got {} of 1200",
            got.len()
        );

        // ★ RESTATED 2026-12-24 (docs/74 §12). This read `trees > 20`: more than twenty oaks
        // in a disc where the rule itself expects twenty, so it passed or failed on the draw
        // (22 with 111,320 m a degree, 18 with the body's own). What it is FOR is stated
        // instead: every oak standing in the disc is in the picture, none starved out by
        // grass; and the number standing is the rule's own, within its own spread.
        let trees = got.iter().filter(|s| s.kind == 0).count();
        let standing = scatter(
            EARTH_M_PER_DEG,
            45.3,
            -69.0,
            60.0,
            &kinds[..1],
            &mats,
            mix,
            1.7,
            1_000_000,
        )
        .len();
        assert_eq!(
            trees, standing,
            "every oak standing in the disc is in the picture, not starved out by grass"
        );
        // The rule: a cell of one crown holds an oak with the cover's probability, so a disc
        // of area πr² expects πr²·cover/crown of them. A jittered lattice thinned by
        // independent draws varies no more than a Poisson count of that mean (its cells are
        // counted with less spread than scattered points, and thinning by `p` leaves
        // `p(1−p)N + p²·Var N ≤ pN`), so three of ITS standard deviations bound the draw.
        let expected = std::f64::consts::PI * 60.0 * 60.0 * 0.45 / kinds[0].crown_m2;
        assert!(
            (standing as f64 - expected).abs() <= 3.0 * expected.sqrt(),
            "{standing} oaks stand where the rule expects {expected:.1} ± {:.1}",
            expected.sqrt()
        );
        // ★ AND THE STAND IS NOT A DISC. Under the old rule everything sat within ~3.5 m; the tallest
        // things now reach out to where they still subtend something.
        let far = got.iter().map(|s| s.dist_m).fold(0.0f64, f64::max);
        assert!(
            far > 25.0,
            "the stand reaches out to {far:.1} m, not a crater at the camera's feet"
        );
        // The grass is still there, and still underfoot — it wins where it genuinely dominates the view.
        let near_grass = got.iter().filter(|s| s.kind == 1 && s.dist_m < 3.0).count();
        assert!(
            near_grass > 100,
            "grass underfoot is still resolved: {near_grass}"
        );
    }

    /// ★★★ **THE TREES STAY PUT WHEN YOU WALK** (docs/46 row 47).
    ///
    /// Robin, 2026-08-04: *"so trees don't move to different positions when one turns one's head away
    /// and turns back."* The old lattice could not do this and read as though it could: cells ran
    /// `-n..=n` about the QUERY CENTRE and their size came from the cover fraction sampled there, so
    /// the whole stand regenerated somewhere else the moment the camera moved far enough to trigger a
    /// rebuild. The hash was stateless; its inputs were not absolute.
    ///
    /// This asks about the same patch of ground from three different places and requires the plants in
    /// the overlap to be the SAME plants — same position, same identity, same size, same facing. It is
    /// also the precondition for `containment::Contents`: an exception naming a damaged tree attaches
    /// to nothing if the rule renames it when you walk away.
    #[test]
    fn the_same_ground_grows_the_same_plants_from_wherever_you_ask() {
        let (kinds, mats) = kinds();
        let leaf = crate::materials::index_of(&mats, "broadleaf_foliage");
        let grass = crate::materials::index_of(&mats, "grass");
        let all = move |_: f64, _: f64| vec![(leaf, 1.0f32), (grass, 0.6f32)];
        let here = |lat: f64, lon: f64| {
            scatter(
                EARTH_M_PER_DEG,
                lat,
                lon,
                15.0,
                &kinds,
                &mats,
                all,
                1.7,
                100_000,
            )
        };

        let a = here(10.0, 20.0);
        // Three centres, each offset by more than Terra's 2 m rebuild threshold.
        // Offsets of 4-9 m: well past Terra's 2 m rebuild threshold, well inside the disc.
        for (dlat, dlon) in [(0.00004, 0.0), (0.0, 0.00008), (-0.00005, 0.00004)] {
            let b = here(10.0 + dlat, 20.0 + dlon);
            let mut matched = 0;
            for p in &a {
                let Some(q) = b.iter().find(|q| q.id == p.id) else {
                    continue; // outside the other query's disc — not a disagreement
                };
                matched += 1;
                assert_eq!(p.lat_deg, q.lat_deg, "a plant moved north/south");
                assert_eq!(p.lon_deg, q.lon_deg, "a plant moved east/west");
                assert_eq!(p.yaw, q.yaw, "a plant turned around");
                assert_eq!(p.scale, q.scale, "a plant changed size");
                assert_eq!(p.kind, q.kind, "a plant changed species");
            }
            assert!(
                matched > a.len() / 3,
                "the two views overlap substantially: {matched} of {}",
                a.len()
            );
        }
    }

    /// ★ **Two species share the ground and never share an identity.** Robin: *"Different flora types
    /// have different spacing, so lattices will overlap."* They must — grass grows under an oak, and
    /// their spacings differ by two orders of magnitude — so the lattices are deliberately independent.
    /// What must never overlap is the ID, or damaging a tuft would damage a tree.
    #[test]
    fn overlapping_lattices_never_share_an_identity() {
        let (kinds, mats) = kinds();
        let leaf = crate::materials::index_of(&mats, "broadleaf_foliage");
        let grass = crate::materials::index_of(&mats, "grass");
        let all = move |_: f64, _: f64| vec![(leaf, 1.0f32), (grass, 1.0f32)];
        // 25 m: wide enough that the OAK lattice (16 m spacing, from its 9 m crown) has cells in it at
        // all, which an 8 m disc does not — the two lattices differ by two orders of magnitude.
        let out = scatter(
            EARTH_M_PER_DEG,
            10.0,
            20.0,
            25.0,
            &kinds,
            &mats,
            all,
            1.7,
            100_000,
        );
        let by_kind: Vec<usize> = (0..kinds.len())
            .map(|k| out.iter().filter(|s| s.kind == k).count())
            .collect();
        assert!(
            by_kind.iter().all(|&n| n > 0),
            "both species grow on this ground: {by_kind:?}"
        );
        let mut ids: Vec<_> = out.iter().map(|s| s.id).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(
            ids.len(),
            n,
            "every plant has its own identity across both lattices"
        );
    }

    /// **Nothing grows on the sea, on bare rock, or on an ice sheet** — and it costs nothing to ask.
    #[test]
    fn a_class_with_no_foliage_grows_nothing() {
        let (k, mats) = kinds();
        let water = crate::materials::index_of(&mats, "water");
        let sand = crate::materials::index_of(&mats, "sand");
        let granite = crate::materials::index_of(&mats, "granite");
        for mix in [vec![(water, 1.0f32)], vec![(sand, 0.6), (granite, 0.4)]] {
            let got = scatter(
                EARTH_M_PER_DEG,
                0.0,
                0.0,
                50.0,
                &k,
                &mats,
                |_, _| mix.clone(),
                1.7,
                500,
            );
            assert!(
                got.is_empty(),
                "nothing grows here, got {} plants",
                got.len()
            );
        }
    }

    /// ★ **WITHIN EACH LEVEL OF A STAND THAT IS CHANGING LEVEL, THE PLANTS ARE TURNED EVERY
    /// WAY** (docs/46 row 118, 2026-12-28; the gate decided by the Claude on Robin's Mac).
    /// Across the octave where a stand changes level each plant goes by its own draw. That
    /// draw was its turn, so the plants of one level all faced one part of the circle, and
    /// what is lit by facing no longer averaged what the stand's count says.
    ///
    /// A stand of grass, seen so that its blades' breadth falls inside each change-over in
    /// turn. Of each level's plants: the turns' mean direction, taken once round the circle
    /// and twice (a blade lit on either face repeats every half turn), is no longer than
    /// chance gives `n` even turns, three over root `n`. And a plant's draw goes with
    /// neither its turn, its size nor where in its cell it stands (the cell's numbers, over
    /// cells: correlation under three over root `n`).
    ///
    /// Size is NOT even between levels, and is not asked to be: a level is chosen by a
    /// part's breadth to the eye, which a larger plant has more of. Printed.
    #[test]
    fn within_a_level_the_plants_of_a_stand_are_turned_every_way() {
        let (k, mats) = kinds();
        let grass = crate::materials::index_of(&mats, "grass");
        let got = scatter(
            EARTH_M_PER_DEG,
            53.5,
            -8.5,
            9.0,
            &k,
            &mats,
            |_, _| vec![(grass, 0.8f32)],
            1.7,
            200_000,
        );
        assert!(got.len() > 5_000, "a stand, got {} plants", got.len());
        let of_all = got.iter().map(|s| s.scale).sum::<f64>() / got.len() as f64;
        let mut failed = Vec::new();
        // A blade's breadth to the eye, in pixels, for a plant of the kind's own size: inside
        // the change-over to one blade for 4, then to one for 16. (The solid is taken by the
        // plant's height to the eye, not by a draw between two levels of blades.)
        for px in [1.4, 0.35] {
            let mut by: std::collections::BTreeMap<usize, Vec<&Sited>> = Default::default();
            for s in &got {
                by.entry(level_for(150.0 * px * s.scale, Some(px * s.scale), s.draw))
                    .or_default()
                    .push(s);
            }
            assert!(
                by.len() >= 2,
                "a change-over holds two levels at least, at {px} px"
            );
            for (level, of) in &by {
                let n = of.len() as f64;
                if n < 200.0 {
                    continue;
                }
                let bound = 3.0 / n.sqrt();
                let size = of.iter().map(|s| s.scale).sum::<f64>() / n;
                let mut line = format!(
                    "a blade {px} px broad, level {level}: {} plants, mean size {size:.4} (the stand's {of_all:.4}), turns' mean direction",
                    of.len()
                );
                for times in [1.0, 2.0] {
                    let (c, sn) = of.iter().fold((0.0, 0.0), |(c, sn), s| {
                        (c + (times * s.yaw).cos(), sn + (times * s.yaw).sin())
                    });
                    let long = c.hypot(sn) / n;
                    line += &format!(" x{times}: {long:.4}");
                    if long > bound {
                        failed.push(format!(
                            "a blade {px} px broad, level {level}: the turns of its {} plants point one way, {long:.4} (x{times}) against {bound:.4}",
                            of.len()
                        ));
                    }
                }
                println!("{line} (chance gives under {bound:.4})");
            }
        }
        // The draw beside the cell's other numbers, on the plants themselves.
        let n = got.len() as f64;
        let goes_with = |f: &dyn Fn(&Sited) -> f64| {
            let (ma, mb) = (
                got.iter().map(|s| s.draw).sum::<f64>() / n,
                got.iter().map(|s| f(s)).sum::<f64>() / n,
            );
            let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
            for s in &got {
                let (a, b) = (s.draw - ma, f(s) - mb);
                ab += a * b;
                aa += a * a;
                bb += b * b;
            }
            ab / (aa * bb).sqrt().max(1e-300)
        };
        for (name, r) in [
            ("its turn", goes_with(&|s| s.yaw)),
            ("its size", goes_with(&|s| s.scale)),
            ("where it stands, north", goes_with(&|s| s.lat_deg)),
            ("where it stands, east", goes_with(&|s| s.lon_deg)),
        ] {
            println!(
                "a plant's draw goes with {name}: {r:+.4} (chance gives under {:.4})",
                3.0 / n.sqrt()
            );
            if r.abs() > 3.0 / n.sqrt() {
                failed.push(format!("a plant's draw goes with {name}: {r:+.4}"));
            }
        }
        // And with where in its own cell it stands: the cell's numbers, over cells, for
        // each kind's salt.
        for kind in 0..2u64 {
            let cells = 200_000;
            let unit =
                |i: i64, salt: u64| cell_unit(i % 449 - 200, i / 449 - 220, kind * 16 + salt);
            for (name, salt) in [
                ("east in its cell", SALT_EAST),
                ("north in its cell", SALT_NORTH),
                ("its turn", SALT_TURN),
                ("its size", SALT_SIZE),
                ("whether it is there", SALT_THERE),
            ] {
                let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
                for i in 0..cells {
                    let (a, b) = (unit(i, SALT_DRAW) - 0.5, unit(i, salt) - 0.5);
                    ab += a * b;
                    aa += a * a;
                    bb += b * b;
                }
                let r: f64 = ab / (aa * bb).sqrt();
                if r.abs() > 3.0 / (cells as f64).sqrt() {
                    failed.push(format!(
                        "kind {kind}: a cell's draw goes with {name}: {r:+.5}"
                    ));
                }
            }
        }
        assert!(failed.is_empty(), "{}", failed.join("\n"));
    }

    /// ★ **WHO STANDS ACROSS THE HAND-OVER, AND WHICH FRAGMENTS OF A SOLID ARE KEPT, GO BY
    /// THE PLANT'S OWN DRAW** (docs/46 row 118, 2026-12-28; decided by the Claude on Robin's
    /// Mac). Both chances were multiples of the plant's turn, carried to the fragment after
    /// the point of the kind's number. The shader now reads the instance's own draw
    /// (its seventh number) and makes the same two chances of it ([`shader_draws`], held
    /// to the shader's text here).
    ///
    /// Over a stand: of the plants that stand at a half and of those kept at a half, the
    /// turns point no way (once and twice round, three over root `n`), and each chance
    /// goes with neither the turn, the size, the place, the level's draw nor the other
    /// chance (correlation under three over root `n`), and is even (its mean a half).
    #[test]
    fn who_stands_and_what_is_kept_go_by_the_plants_own_draw() {
        let globe = include_str!("../../../../shaders/globe.wgsl");
        assert!(
            globe.contains("o.foot = vec4<f32>(foot, turned.y + 0.99 * fract(turned.z));"),
            "the fragment's draw is the instance's own, its seventh number"
        );
        assert!(globe.contains("let stands = fract(fract(i.foot.w) * 4099.731 + 0.37);"));
        assert!(globe.contains("let own_draw = fract(fract(i.foot.w) * 7919.137);"));
        assert!(
            !globe.contains("fract(turned.x"),
            "no chance is made of the plant's turn"
        );
        let (k, mats) = kinds();
        let grass = crate::materials::index_of(&mats, "grass");
        let got = scatter(
            EARTH_M_PER_DEG,
            53.5,
            -8.5,
            9.0,
            &k,
            &mats,
            |_, _| vec![(grass, 0.8f32)],
            1.7,
            200_000,
        );
        assert!(got.len() > 5_000);
        let n = got.len() as f64;
        let chance = 3.0 / n.sqrt();
        let draws: Vec<(f64, f64)> = got
            .iter()
            .map(|s| {
                let (a, b) = shader_draws(s.kind, s.draw);
                (f64::from(a), f64::from(b))
            })
            .collect();
        let goes = |a: &dyn Fn(usize) -> f64, b: &dyn Fn(usize) -> f64| {
            let (ma, mb) = (
                (0..got.len()).map(a).sum::<f64>() / n,
                (0..got.len()).map(b).sum::<f64>() / n,
            );
            let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
            for i in 0..got.len() {
                let (x, y) = (a(i) - ma, b(i) - mb);
                ab += x * y;
                aa += x * x;
                bb += y * y;
            }
            ab / (aa * bb).sqrt().max(1e-300)
        };
        let mut failed = Vec::new();
        for (name, of) in [
            (
                "who stands",
                &(|i: usize| draws[i].0) as &dyn Fn(usize) -> f64,
            ),
            ("what is kept", &|i: usize| draws[i].1),
        ] {
            let mean = (0..got.len()).map(of).sum::<f64>() / n;
            // An even draw's mean is a half, give or take three over root 12 n.
            if (mean - 0.5).abs() > 3.0 / (12.0 * n).sqrt() {
                failed.push(format!("{name}: the chance's mean is {mean:.4}"));
            }
            let mut line = format!("{name}: mean {mean:.4};");
            for (with, r) in [
                ("the turn", goes(of, &|i| got[i].yaw)),
                ("the size", goes(of, &|i| got[i].scale)),
                ("the place north", goes(of, &|i| got[i].lat_deg)),
                ("the place east", goes(of, &|i| got[i].lon_deg)),
                ("the level's draw", goes(of, &|i| got[i].draw)),
            ] {
                line += &format!(" with {with} {r:+.4};");
                if r.abs() > chance {
                    failed.push(format!("{name} goes with {with}: {r:+.4}"));
                }
            }
            let half: Vec<&Sited> = (0..got.len())
                .filter(|&i| of(i) < 0.5)
                .map(|i| &got[i])
                .collect();
            let m = half.len() as f64;
            for times in [1.0, 2.0] {
                let (c, sn) = half.iter().fold((0.0, 0.0), |(c, sn), s| {
                    (c + (times * s.yaw).cos(), sn + (times * s.yaw).sin())
                });
                let long = c.hypot(sn) / m;
                line += &format!(" the half's turns x{times} {long:.4};");
                if long > 3.0 / m.sqrt() {
                    failed.push(format!(
                        "{name}: the half's turns point one way, {long:.4} (x{times})"
                    ));
                }
            }
            println!("{line} (chance gives under {chance:.4})");
        }
        let both = goes(&|i| draws[i].0, &|i| draws[i].1);
        println!("who stands with what is kept: {both:+.4}");
        if both.abs() > chance {
            failed.push(format!("who stands goes with what is kept: {both:+.4}"));
        }
        assert!(failed.is_empty(), "{}", failed.join("\n"));
    }

    /// **A stand is not a lattice.** Positions are jittered, but jittered DETERMINISTICALLY — the
    /// previous test already pinned that the jitter is stable, so this one only has to show it exists.
    #[test]
    fn a_stand_does_not_look_stamped() {
        let (k, mats) = kinds();
        let grass = crate::materials::index_of(&mats, "grass");
        let got = scatter(
            EARTH_M_PER_DEG,
            0.0,
            0.0,
            3.0,
            &k,
            &mats,
            |_, _| vec![(grass, 0.8f32)],
            1.7,
            400,
        );
        assert!(got.len() > 50, "expected a crowd, got {}", got.len());
        let yaws: Vec<f64> = got.iter().map(|s| s.yaw).collect();
        let spread = yaws.iter().cloned().fold(f64::MIN, f64::max)
            - yaws.iter().cloned().fold(f64::MAX, f64::min);
        assert!(
            spread > 4.0,
            "plants should face every which way, spread {spread:.2} rad"
        );
        let scales: Vec<f64> = got.iter().map(|s| s.scale).collect();
        let smin = scales.iter().cloned().fold(f64::MAX, f64::min);
        let smax = scales.iter().cloned().fold(f64::MIN, f64::max);
        assert!(
            smax - smin > 0.3,
            "real stands vary in size, got {smin:.2}..{smax:.2}"
        );
    }
}
