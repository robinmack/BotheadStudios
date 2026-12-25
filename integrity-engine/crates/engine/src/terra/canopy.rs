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

/// No eye is taken as lower than this sine above the ground's plane: below it the stand hides
/// all the ground anyway and the work grows without bound.
pub const LOWEST_EYE_SINE: f64 = 0.2;

/// Lines of sight a kind's look is worked out along (docs/46 row 118): [`ZENITHS`] angles
/// from straight down, even from 0 to the lowest eye ([`widest_zenith`]), by [`AZIMUTHS`]
/// bearings from the Sun's, even over the half turn (the other half is its mirror image: a
/// stand's plants are turned at random). Between them the look is read by straight lines.
pub const ZENITHS: usize = 7;
pub const AZIMUTHS: usize = 7;

/// The line of sight furthest from straight down the table holds, radians.
pub fn widest_zenith() -> f64 {
    LOWEST_EYE_SINE.acos()
}

/// The table's line of sight `(zi, ai)`: a unit vector from the eye toward the ground, in the
/// stand's Sun axes (`x` along the ground toward the Sun, `y` up). Bearing 0 looks toward the
/// Sun's side of the sky, the last looks away from it.
pub fn table_toward(zi: usize, ai: usize) -> DVec3 {
    let z = widest_zenith() * zi as f64 / (ZENITHS - 1) as f64;
    let a = std::f64::consts::PI * ai as f64 / (AZIMUTHS - 1) as f64;
    DVec3::new(z.sin() * a.cos(), -z.cos(), z.sin() * a.sin())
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
    direct: [f64; 3],
    colour: [f64; 3],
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
    next: i64,
    over: Vec<Vec<Shown>>,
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
        let mut v = toward_ground.normalize_or(DVec3::NEG_Y);
        if v.y > -LOWEST_EYE_SINE {
            let flat = DVec3::new(v.x, 0.0, v.z).normalize_or_zero();
            v = flat * (1.0 - LOWEST_EYE_SINE * LOWEST_EYE_SINE).sqrt()
                - DVec3::Y * LOWEST_EYE_SINE;
        }
        let side = CELLS as usize * SAMPLES_A_CELL;
        Self {
            v,
            sun: sun.normalize_or(DVec3::Y),
            cell_m,
            first,
            next: 0,
            over: vec![Vec::new(); side * side],
        }
    }

    /// Whether plants are still to be counted.
    pub fn pending(&self) -> bool {
        self.next < CELLS * CELLS
    }

    /// Count up to `plants` more of the patch's plants, each `mesh` (the kind's mesh about
    /// its foot) where the scatter stands it. Answers whether any are left.
    pub fn advance(&mut self, mesh: &Mesh, plants: usize) -> bool {
        let (v, cell_m, first) = (self.v, self.cell_m, self.first);
        let side = CELLS as usize * SAMPLES_A_CELL;
        let per_m = SAMPLES_A_CELL as f64 / cell_m;
        // Where a point is seen on the ground: along the line of sight to `y = 0`.
        let fall = |p: DVec3| {
            let t = p.y / -v.y;
            ((p.x + v.x * t) * per_m, (p.z + v.z * t) * per_m)
        };
        for _ in 0..plants {
            if !self.pending() {
                break;
            }
            let (cx, cz) = (first.0 + self.next % CELLS, first.1 + self.next / CELLS);
            self.next += 1;
            let plant = self.next as u32;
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
            for tri in mesh.indices.chunks_exact(3) {
                let vs = [0, 1, 2].map(|i| &mesh.vertices[tri[i] as usize]);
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
                let (x0, x1) = (
                    gs.iter().map(|g| g.0).fold(f64::INFINITY, f64::min),
                    gs.iter().map(|g| g.0).fold(f64::NEG_INFINITY, f64::max),
                );
                let (z0, z1) = (
                    gs.iter().map(|g| g.1).fold(f64::INFINITY, f64::min),
                    gs.iter().map(|g| g.1).fold(f64::NEG_INFINITY, f64::max),
                );
                for iz in (z0 - 0.5).ceil() as i64..=(z1 - 0.5).floor() as i64 {
                    for ix in (x0 - 0.5).ceil() as i64..=(x1 - 0.5).floor() as i64 {
                        let (px, pz) = (ix as f64 + 0.5, iz as f64 + 0.5);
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
                        let near = p.dot(v);
                        let here = &mut self.over[iz.rem_euclid(side as i64) as usize * side
                            + ix.rem_euclid(side as i64) as usize];
                        let known = here.iter().position(|s| s.plant == plant);
                        if known.is_some_and(|i| here[i].near <= near) {
                            continue;
                        }
                        let normal =
                            (ns[0] * w[0] + ns[1] * w[1] + ns[2] * w[2]).normalize_or(DVec3::Y);
                        let colour = [0, 1, 2].map(|c| {
                            vs[0].col[c] as f64 * w[0]
                                + vs[1].col[c] as f64 * w[1]
                                + vs[2].col[c] as f64 * w[2]
                        });
                        let lit = normal.dot(self.sun).max(0.0);
                        let shown = Shown {
                            plant,
                            near,
                            direct: colour.map(|c| c * lit),
                            colour,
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
        self.pending()
    }

    /// The look at each of [`SHARES`], of the plants counted so far (all of them, once
    /// nothing is [`pending`](Self::pending)).
    pub fn looks(&mut self) -> [Look; SHARES.len()] {
        for here in self.over.iter_mut() {
            here.sort_by(|nearer, farther| nearer.near.total_cmp(&farther.near));
        }
        let samples = self.over.len() as f64;
        SHARES.map(|s| {
            // Summed over the samples: the chance each is hidden, and what it then shows.
            let mut hidden = 0.0;
            let (mut direct, mut colour, mut cn) = ([0.0; 3], [0.0; 3], [[0.0; 3]; 3]);
            for here in self.over.iter() {
                let mut open = 1.0;
                for shown in here {
                    // The chance this plant is the one seen: it stands, and none nearer does.
                    // As the cover goes to nothing every plant is alone, and each counts.
                    let seen = if s > 0.0 { s * open } else { 1.0 };
                    let n = shown.normal.to_array();
                    for b in 0..3 {
                        direct[b] += seen * shown.direct[b];
                        colour[b] += seen * shown.colour[b];
                        for a in 0..3 {
                            cn[b][a] += seen * shown.colour[b] * n[a];
                        }
                    }
                    hidden += seen;
                    open *= 1.0 - s;
                }
            }
            // The ground the crowns stand on is `s` of it (one crown's area a cell); with no
            // cover, one crown each for the plants counted alone.
            let stood_on = if s > 0.0 { s * samples } else { samples };
            let over = hidden.max(1e-300);
            Look {
                hidden_per_share: hidden / stood_on,
                direct: direct.map(|l| l / over),
                colour: colour.map(|l| l / over),
                colour_normal: cn.map(|band| band.map(|l| l / over)),
            }
        })
    }
}

/// **A kind's look at each of [`SHARES`]**, counted whole: see [`Counting`].
pub fn looks(mesh: &Mesh, cell_m: f64, toward_ground: DVec3, sun: DVec3) -> [Look; SHARES.len()] {
    looks_from(mesh, cell_m, toward_ground, sun, (0, 0))
}

/// [`looks`] of the patch whose first cell is `first` of the lattice.
fn looks_from(
    mesh: &Mesh,
    cell_m: f64,
    toward_ground: DVec3,
    sun: DVec3,
    first: (i64, i64),
) -> [Look; SHARES.len()] {
    let mut count = Counting::from(toward_ground, cell_m, sun, first);
    while count.advance(mesh, CELLS as usize) {}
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
    let mean = 1.0 + 1.0 / 48.0;
    let var = (1.25f64.powi(5) - 0.75f64.powi(5)) / 2.5 - mean * mean;
    var.sqrt() / mean / CELLS as f64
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
}
