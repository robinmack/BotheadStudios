//! **ONE surface geometry: a segment of a sphere** (docs/63).
//!
//! Robin: *"we just map a texture onto a segment of a sphere, whether it's a small chord or a full globe."*
//!
//! Terra draws its planet twice today — a cube-sphere globe for the far view and a tangent cap for the near
//! one — and everything that mediates between those two meshes (`cap_fade`, `cap_lift_disp`,
//! `cap_covers_view`, the `draw_globe` decision) exists only because there are two. None of it is physics.
//! It is bookkeeping between two answers to one question, and the class of bug it invites is the two
//! answers disagreeing about where the ground is.
//!
//! This is the one answer. A segment is a disc on the sphere: a centre direction and an angular radius,
//! from a millimetre of felt up to **π**, where it closes into the whole planet. The near cap and the globe
//! stop being different objects and become the same object at two extents.
//!
//! ## Why not just widen the existing cap
//!
//! [`super::ground_cap::fill_ground_cap`] parameterizes as `(center + east·du + north·dv).normalize()` —
//! gnomonic, a tangent plane projected onto the sphere. That reaches 90° only as `du → ∞`, so its arc per
//! unit parameter collapses long before a hemisphere; hence its `CAP_MAX_ANGLE = 0.6` and the comment that
//! *"past this the patch geometry degrades faster than it covers"*. It is not a tuning limit, it is the
//! projection's own asymptote, and no constant makes it reach the far side of a planet.
//!
//! A POLAR parameterization has no such asymptote: walk an angular distance `r` from the centre along an
//! azimuth `φ`, and `r` runs to π by construction with every ring the same shape. Its one singularity is
//! the centre point itself, which is a triangle fan rather than a degeneracy, and — usefully — it is the
//! one place a camera is always looking at, so the resolution it concentrates there is resolution spent
//! where the eye is.

use crate::mesher::Vertex;
use crate::terra::globe_mesh::SurfaceSample;
use glam::{DVec3, Vec3};

/// A segment's own resolution: `rings` steps outward from the centre, `spokes` around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentRes {
    pub rings: usize,
    pub spokes: usize,
}

impl SegmentRes {
    pub fn new(rings: usize, spokes: usize) -> Self {
        SegmentRes {
            rings: rings.max(1),
            spokes: spokes.max(3),
        }
    }
    /// Vertices: one centre point plus a ring of `spokes` for each step out.
    pub fn vertex_count(&self) -> usize {
        1 + self.rings * self.spokes
    }
}

/// **How the rings are spaced.** Uniform in angle would spend the same number of samples on ground a metre
/// away and on ground at the horizon, which is backwards: the near ground fills far more of the frame. The
/// squared curve concentrates rings toward the centre — the same `signed-square` bias the tangent cap
/// already used, restated on a parameterization that survives to π.
///
/// `t` is the ring's fraction of the way out, `0..=1`; the result is its angular distance from the centre.
#[inline]
pub fn ring_angle(t: f64, cap_angle: f64) -> f64 {
    (t * t) * cap_angle
}

/// **The two sides of a mesh cell at angular distance `a` from the centre**, radians:
/// `(shorter, longer)` of its step along the spoke (the ring spacing there, never less than the
/// innermost ring's) and its step round the ring. A cell is a wedge — near the centre sixty
/// times longer along its spoke than across it, at the rim half as long again across — and
/// what a cell can carry is bounded by its LONGER side (docs/46 row 103).
pub fn cell_sides(a: f64, cap_angle: f64, res: SegmentRes) -> (f64, f64) {
    let rings = res.rings as f64;
    let along = (2.0 * (a.max(0.0) * cap_angle).sqrt() / rings).max(cap_angle / (rings * rings));
    let round = a.max(0.0) * std::f64::consts::TAU / res.spokes as f64;
    (along.min(round), along.max(round))
}

/// **How much of the sphere is visible from `alt_m`** — the angular radius, from the centre directly
/// under the eye, of the surface that is not over the horizon.
///
/// `cos α = R / (R + h)`: the tangent point. It is worth stating what this bounds, because it collapses
/// the problem. From any FINITE altitude you can see strictly less than a hemisphere, so a segment never
/// needs to exceed π/2 — and π/2 is precisely where the gnomonic cap this replaces had its asymptote. The
/// old parameterization could not reach the one extent that is actually required.
///
/// 1.77e-4 rad at 0.1 m, 0.37 rad at 400 km, → π/2 as the eye recedes. `margin` reaches past the horizon
/// so the rim is never a visible edge — the same job [`super::ground_cap::CAP_MARGIN`] did, and the same
/// reason.
pub fn visible_angle(alt_m: f64, radius_m: f64, margin: f64) -> f64 {
    if !(radius_m > 0.0) || !(alt_m > 0.0) {
        return 0.0;
    }
    let a = (radius_m / (radius_m + alt_m)).clamp(-1.0, 1.0).acos();
    (a * margin).min(std::f64::consts::FRAC_PI_2)
}

/// **Where the segment should be centred: what the camera is LOOKING at, not where it is standing.**
///
/// The rings concentrate resolution at the centre, which is only the right place if the camera looks
/// straight down. It rarely does — a descent looks ahead along its path, and an oblique view puts the
/// ground it cares about out at the sparse rim while spending the fine rings on ground below and behind
/// the eye. Measured: the descent corridor's mid-stations came back with visibly jagged biome edges,
/// which is the raster's texels showing through a ring spacing too coarse to resolve them.
///
/// This is a DRAW decision, and legitimately so — Law VI allows interest to decide what is drawn, while
/// only necessity decides what is computed. The surface is the same surface either way; this chooses
/// where to spend samples on it.
///
/// Returns the unit surface direction the view ray meets, or the sub-eye point when the ray misses the
/// body entirely (looking at the sky), which is the only sensible fallback: there is nothing else to
/// centre on.
pub fn look_centre(eye: DVec3, forward: DVec3, r_surface: f64) -> DVec3 {
    let nadir = eye.normalize_or(DVec3::Y);
    let f = forward.normalize_or_zero();
    if f == DVec3::ZERO || !(r_surface > 0.0) {
        return nadir;
    }
    // Ray-sphere: |eye + t·f|² = r². The near root is the visible surface.
    let b = eye.dot(f);
    let c = eye.length_squared() - r_surface * r_surface;
    let disc = b * b - c;
    if disc <= 0.0 {
        return nadir; // the ray misses the body — nothing to centre on but the nadir
    }
    let t = -b - disc.sqrt();
    if t <= 0.0 {
        return nadir; // the surface is behind the eye
    }
    (eye + f * t).normalize_or(nadir)
}

/// Fill `out` with a sphere segment's vertices (cleared first), centred on `center`, reaching `cap_angle`
/// radians — up to π, which is the whole sphere.
///
/// `origin` is the world point the vertices are emitted relative to (see the anchoring note on
/// `ground_cap::fill_ground_cap`; the same rule applies, and for the same reason). `sample` answers what
/// the surface IS in a direction: albedo, radial offset in display units, material, and the roughness
/// this mesh is too coarse to show (docs/63 — see [`crate::terra::appearance`]).
///
/// `sample` is `FnMut` because answering it can require WORK, and work wants scratch space: the
/// appearance integral reuses one accumulator across all 18,433 vertices rather than allocating per
/// vertex. Nothing here calls it re-entrantly, so the looser bound costs the caller nothing.
///
/// The index topology is fixed for a given [`SegmentRes`] — get it once from [`segment_indices`].
pub fn fill_segment(
    out: &mut Vec<Vertex>,
    center: DVec3,
    east: DVec3,
    north: DVec3,
    origin: DVec3,
    r_disp: f64,
    cap_angle: f64,
    res: SegmentRes,
    sample: impl FnMut(DVec3) -> SurfaceSample,
) {
    let mut fill = SegmentFill::new(center, east, north, origin, r_disp, cap_angle, res);
    fill.advance(sample, || false);
    fill.finish(out);
}

/// How many vertices [`SegmentFill::advance`] samples between looks at the clock.
pub const FILL_CHUNK: usize = 32;

/// ★ **A segment being filled, resumable** (docs/46 row 99). Sampling the surface is the whole
/// cost of a mesh — 18,433 questions of the model, 115–260 ms in a browser — and paid in one frame
/// it is a freeze. The questions are independent of one another, so they can be asked over several
/// frames: [`advance`](Self::advance) asks until told to stop, [`finish`](Self::finish) derives the
/// normals (which need every neighbour) and emits the vertices. [`fill_segment`] is this, never
/// stopped, so a mesh built in slices is the mesh built at once
/// (`a_segment_filled_in_slices_is_the_segment_filled_at_once`).
pub struct SegmentFill {
    center: DVec3,
    east: DVec3,
    north: DVec3,
    origin: DVec3,
    r_disp: f64,
    cap: f64,
    res: SegmentRes,
    pos: Vec<Vec3>,
    /// Where each vertex stands FOR LIGHT (`SurfaceSample::lit` added): the normals are formed
    /// from these, the triangles from `pos`.
    lit_pos: Vec<DVec3>,
    cols: Vec<[f32; 3]>,
    mats: Vec<u32>,
    roughs: Vec<f32>,
    dirs: Vec<DVec3>,
}

impl SegmentFill {
    pub fn new(
        center: DVec3,
        east: DVec3,
        north: DVec3,
        origin: DVec3,
        r_disp: f64,
        cap_angle: f64,
        res: SegmentRes,
    ) -> Self {
        let n = res.vertex_count();
        Self {
            center,
            east,
            north,
            origin,
            r_disp,
            cap: cap_angle.clamp(0.0, std::f64::consts::PI),
            res,
            pos: Vec::with_capacity(n),
            lit_pos: Vec::with_capacity(n),
            cols: Vec::with_capacity(n),
            mats: Vec::with_capacity(n),
            roughs: Vec::with_capacity(n),
            dirs: Vec::with_capacity(n),
        }
    }

    /// Vertices sampled so far.
    pub fn done(&self) -> usize {
        self.pos.len()
    }

    /// Is any vertex still to be sampled?
    pub fn pending(&self) -> bool {
        self.pos.len() < self.res.vertex_count()
    }

    /// The direction of vertex `i`: the centre, then ring by ring, spoke by spoke.
    fn dir(&self, i: usize) -> DVec3 {
        if i == 0 {
            return self.center;
        }
        let res = self.res;
        let ring = (i - 1) / res.spokes + 1;
        let s = (i - 1) % res.spokes;
        let a = ring_angle(ring as f64 / res.rings as f64, self.cap);
        let (sa, ca) = a.sin_cos();
        let phi = s as f64 * std::f64::consts::TAU / res.spokes as f64;
        let (sp, cp) = phi.sin_cos();
        // Rodrigues about the centre: rotate `center` by `a` toward the azimuth `phi` in the tangent
        // frame. Exact at every angle, including past a hemisphere, where a projected plane is not.
        (self.center * ca + (self.east * cp + self.north * sp) * sa).normalize()
    }

    /// Sample vertices in order until none is left or `stop()` says so (asked every
    /// [`FILL_CHUNK`] vertices). Returns how many were sampled.
    pub fn advance(
        &mut self,
        mut sample: impl FnMut(DVec3) -> SurfaceSample,
        mut stop: impl FnMut() -> bool,
    ) -> usize {
        let start = self.pos.len();
        let n = self.res.vertex_count();
        while self.pos.len() < n {
            let i = self.pos.len();
            if i > start && (i - start) % FILL_CHUNK == 0 && stop() {
                break;
            }
            let dir = self.dir(i);
            let s = sample(dir);
            let p = dir * (self.r_disp + s.offset);
            let r = p - self.origin;
            self.pos.push(Vec3::new(r.x as f32, r.y as f32, r.z as f32));
            // In full precision: next to the centre two spokes are centimetres apart, and a
            // height kilometres from the datum rounded to `f32` is a slope of its own there.
            self.lit_pos
                .push(dir * (self.r_disp + s.offset + s.lit) - self.origin);
            self.cols.push(s.albedo);
            self.mats.push(s.material);
            self.roughs.push(s.rough);
            self.dirs.push(dir);
        }
        self.pos.len() - start
    }

    /// Emit the vertices. Every vertex must have been sampled.
    pub fn finish(&self, out: &mut Vec<Vertex>) {
        assert!(!self.pending(), "a segment finished before it was filled");
        let (res, pos, lit, cols, mats, roughs, dirs) = (
            self.res,
            &self.pos,
            &self.lit_pos,
            &self.cols,
            &self.mats,
            &self.roughs,
            &self.dirs,
        );
        out.clear();
        out.reserve(res.vertex_count());
        // Normals from the displaced surface, not from the sphere: the relief is the point. Interior samples
        // difference their ring/spoke neighbours; the rim falls back to the radial direction, which is what
        // an undisplaced sphere would give.
        //
        // ★ The CENTRE differences the first ring across itself (docs/46 row 103). It was given the radial
        // direction, on ground whose every neighbour was tilted: one vertex facing straight up in the
        // middle of a slope, and the fan of triangles round it shaded as a starburst under the eye.
        let idx = |ring: usize, s: usize| 1 + (ring - 1) * res.spokes + s % res.spokes;
        // The normal of the surface through two differences, facing out; `outward` where they
        // span nothing.
        let facing = |a: DVec3, b: DVec3, outward: DVec3| {
            let nn = a.cross(b).normalize_or(outward);
            if nn.dot(outward) < 0.0 {
                -nn
            } else {
                nn
            }
        };
        for i in 0..pos.len() {
            let outward = dirs[i];
            let nrm = if res.rings < 3 {
                outward
            } else if i == 0 {
                let q = res.spokes / 4;
                facing(
                    lit[idx(1, 0)] - lit[idx(1, 2 * q)],
                    lit[idx(1, q)] - lit[idx(1, 3 * q)],
                    outward,
                )
            } else {
                let ring = (i - 1) / res.spokes + 1;
                let s = (i - 1) % res.spokes;
                if ring == res.rings {
                    outward
                } else {
                    // The inward neighbour of the first ring is the CENTRE vertex, which is index 0 and is
                    // not on any ring — `idx` would underflow asking for ring 0.
                    let inner = if ring == 1 { 0 } else { idx(ring - 1, s) };
                    facing(
                        lit[idx(ring, s + 1)] - lit[idx(ring, s + res.spokes - 1)],
                        lit[idx(ring + 1, s)] - lit[inner],
                        outward,
                    )
                }
            };
            let nrm = Vec3::new(nrm.x as f32, nrm.y as f32, nrm.z as f32);
            out.push(Vertex {
                pos: pos[i].to_array(),
                nrm: nrm.to_array(),
                col: cols[i],
                mat: mats[i],
                rough: roughs[i],
            });
        }
    }
}

/// The index buffer for a segment of a given resolution — a fan at the centre, quads between rings.
pub fn segment_indices(res: SegmentRes) -> Vec<u32> {
    let mut out = Vec::with_capacity(res.spokes * 3 + (res.rings - 1) * res.spokes * 6);
    let idx = |ring: usize, s: usize| (1 + (ring - 1) * res.spokes + s % res.spokes) as u32;
    // Centre fan.
    for s in 0..res.spokes {
        out.extend_from_slice(&[0, idx(1, s + 1), idx(1, s)]);
    }
    // Ring quads.
    for ring in 1..res.rings {
        for s in 0..res.spokes {
            let (a, b) = (idx(ring, s), idx(ring, s + 1));
            let (c, d) = (idx(ring + 1, s + 1), idx(ring + 1, s));
            out.extend_from_slice(&[a, d, c, a, c, b]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(_d: DVec3) -> SurfaceSample {
        SurfaceSample::flat([0.3, 0.4, 0.2], 0.0, 1)
    }

    /// ★ **A segment filled in slices is the segment filled at once** (docs/46 row 99) — whatever
    /// the surface, wherever the slices fall: the mesh may arrive later, never different.
    #[test]
    fn a_segment_filled_in_slices_is_the_segment_filled_at_once() {
        let center = DVec3::new(0.3, 0.8, 0.5).normalize();
        let (east, north) = frame(center);
        let res = SegmentRes::new(24, 48);
        let bumpy = |d: DVec3| {
            SurfaceSample::flat(
                [d.x as f32, d.y as f32, d.z as f32],
                1e-4 * (40.0 * d.x).sin() * (31.0 * d.z).cos(),
                (d.y * 7.0).abs() as u32,
            )
        };
        let origin = center * 1.0;
        let mut whole = Vec::new();
        fill_segment(
            &mut whole, center, east, north, origin, 1.0, 0.7, res, bumpy,
        );
        for every in [1usize, 2, 5] {
            let mut fill = SegmentFill::new(center, east, north, origin, 1.0, 0.7, res);
            let mut slices = 0;
            while fill.pending() {
                let mut asked = 0;
                let got = fill.advance(bumpy, || {
                    asked += 1;
                    asked >= every
                });
                assert!(got > 0 && got <= every * FILL_CHUNK, "a slice of {got}");
                slices += 1;
            }
            assert!(slices > 5, "the fill was not sliced: {slices}");
            let mut sliced = Vec::new();
            fill.finish(&mut sliced);
            assert_eq!(sliced.len(), whole.len());
            assert!(
                sliced
                    .iter()
                    .zip(&whole)
                    .all(|(a, b)| bytemuck::bytes_of(a) == bytemuck::bytes_of(b)),
                "a vertex differs when the fill stops every {every} chunk(s)"
            );
        }
    }

    fn frame(center: DVec3) -> (DVec3, DVec3) {
        let east = center.cross(DVec3::Y).normalize();
        (east, east.cross(center).normalize())
    }

    /// **A segment reaches the whole sphere.** This is the property the tangent cap cannot have at any
    /// constant, and the reason this module exists: at `cap_angle = π` the rim closes on the antipode, so
    /// the near patch and the entire globe are one primitive at two extents.
    #[test]
    fn a_segment_can_close_into_a_whole_sphere() {
        let res = SegmentRes::new(24, 48);
        let center = DVec3::X;
        let (east, north) = frame(center);
        let mut v = Vec::new();
        fill_segment(
            &mut v,
            center,
            east,
            north,
            DVec3::ZERO,
            1.0,
            std::f64::consts::PI,
            res,
            flat,
        );
        assert_eq!(v.len(), res.vertex_count());
        // Every vertex is on the unit sphere, at every angle out to the antipode.
        for x in &v {
            let p = Vec3::from_array(x.pos);
            assert!(
                (p.length() - 1.0).abs() < 1e-5,
                "vertex off the sphere: {}",
                p.length()
            );
        }
        // The outermost ring really is the antipode, not an asymptotic approach to the equator — which is
        // exactly what the gnomonic cap could not do.
        let last = Vec3::from_array(v[v.len() - 1].pos).as_dvec3();
        assert!(
            last.dot(center) < -0.999,
            "the rim should close on the antipode, got dot {}",
            last.dot(center)
        );
        // And the segment covers the sphere: sample directions all over and check each is within a
        // triangle's reach of some vertex.
        let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
        for i in 0..200 {
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / 200.0;
            let r = (1.0 - z * z).sqrt();
            let a = i as f64 * golden;
            let q = DVec3::new(r * a.cos(), z, r * a.sin());
            let best = v
                .iter()
                .map(|x| Vec3::from_array(x.pos).as_dvec3().normalize().dot(q))
                .fold(f64::MIN, f64::max);
            assert!(best > 0.9, "direction {q:?} uncovered, best dot {best}");
        }
    }

    /// At a small angle the segment must agree with the tangent cap it replaces — same surface, same
    /// place. If the two disagreed, swapping them would move the ground, which is the exact failure the
    /// globe/cap pair already has and this module exists to end.
    #[test]
    fn a_small_segment_lands_where_the_tangent_cap_does() {
        let center = DVec3::new(0.3, 0.5, 0.2).normalize();
        let (east, north) = frame(center);
        let angle = 0.02;
        let eye = center * 1.0004;
        let mut seg = Vec::new();
        fill_segment(
            &mut seg,
            center,
            east,
            north,
            eye,
            1.0,
            angle,
            SegmentRes::new(16, 32),
            flat,
        );
        // Every segment vertex must lie on the same sphere the cap builds, and inside the same angular
        // disc — the two parameterizations differ in HOW they sample, never in WHAT they sample.
        for x in &seg {
            let p = Vec3::from_array(x.pos).as_dvec3() + eye;
            assert!((p.length() - 1.0).abs() < 1e-9, "off the surface");
            assert!(
                p.normalize().dot(center) >= angle.cos() - 1e-9,
                "outside the declared disc"
            );
        }
        // The centre vertex sits directly under the eye at the eye's own height, exactly as the tangent
        // cap's does (`centre_vertex_sits_directly_below_the_eye_at_the_camera_height`).
        let c = Vec3::from_array(seg[0].pos);
        assert!(
            (c.length() - 0.0004).abs() < 1e-6,
            "centre height {}",
            c.length()
        );
    }

    /// **The visible surface is at most a hemisphere, and that is the whole point.** The extent the
    /// segment needs is bounded by π/2 — which is exactly where the gnomonic cap it replaces asymptotes,
    /// so the old parameterization could not reach the one extent that is actually required.
    #[test]
    fn the_visible_surface_never_exceeds_a_hemisphere() {
        let r = 6.371e6;
        let mut prev = 0.0;
        for alt in [0.1, 2.0, 100.0, 8_000.0, 400_000.0, 7.8e10] {
            let a = visible_angle(alt, r, 1.0);
            assert!(a > prev, "more is visible from higher up: {alt} m");
            assert!(
                a < std::f64::consts::FRAC_PI_2 + 1e-12,
                "never more than a hemisphere"
            );
            prev = a;
        }
        // Computed, not typed. ★ The first version of this test asserted 0.367 rad at 400 km, a number I
        // wrote from memory; `acos(6371/6771)` is 0.3454. The code was right and the fixture was wrong,
        // for the second time this session — a fixture is a measurement too.
        assert!((visible_angle(0.1, r, 1.0) - 0.000177).abs() < 1e-6);
        assert!((visible_angle(2.0, r, 1.0) - 0.000792).abs() < 1e-6);
        assert!((visible_angle(400_000.0, r, 1.0) - 0.345446).abs() < 1e-5);
        // Interplanetary distance is a hemisphere to within a rounding error, not more.
        assert!(visible_angle(7.8e10, r, 1.0) > std::f64::consts::FRAC_PI_2 - 1e-4);
        // No altitude, no surface visible; a nonsense radius does not panic.
        assert_eq!(visible_angle(0.0, r, 1.0), 0.0);
        assert_eq!(visible_angle(100.0, 0.0, 1.0), 0.0);
        // The margin reaches past the horizon but is still clamped at the hemisphere.
        assert!(visible_angle(400_000.0, r, 1.3) > visible_angle(400_000.0, r, 1.0));
        assert!(visible_angle(7.8e10, r, 1.3) <= std::f64::consts::FRAC_PI_2);
    }

    /// **The segment follows the camera's GAZE, not its feet.** Rings concentrate at the centre, so the
    /// centre has to be where the camera is looking or the fine samples are spent behind it.
    #[test]
    fn the_centre_follows_where_the_camera_looks() {
        let r = 1.0;
        let eye = DVec3::new(0.0, 1.2, 0.0); // 0.2 above the north pole
                                             // Straight down: the centre is the nadir, as before.
        let down = look_centre(eye, -DVec3::Y, r);
        assert!(
            down.dot(DVec3::Y) > 0.999,
            "looking down centres on the nadir"
        );
        // Obliquely ahead: the centre moves TOWARD the look direction and stays on the surface.
        let ahead = look_centre(eye, (DVec3::new(1.0, -1.0, 0.0)).normalize(), r);
        assert!(
            (ahead.length() - 1.0).abs() < 1e-12,
            "still a surface direction"
        );
        // Computed, not guessed: the near root is t = 0.31938, so the surface point normalises to
        // (0.22583, 0.97417, 0). ★ Third fixture this session I first typed from intuition (0.3) when
        // the geometry says 0.2258 — the code was right again.
        assert!(
            (ahead.x - 0.225_834).abs() < 1e-5,
            "the ray meets the surface at a computed point, got {ahead:?}"
        );
        assert!(
            ahead.dot(DVec3::Y) < down.dot(DVec3::Y),
            "and away from the nadir"
        );
        // Looking at the sky: nothing to centre on but the nadir — never a NaN or a point behind.
        let up = look_centre(eye, DVec3::Y, r);
        assert!(up.dot(DVec3::Y) > 0.999 && up.is_finite());
        // Tangent-ish miss, and a degenerate forward, both fall back rather than producing nonsense.
        assert!(look_centre(eye, DVec3::X, r).is_finite());
        assert!(look_centre(eye, DVec3::ZERO, r).dot(DVec3::Y) > 0.999);
    }

    /// Rings concentrate toward the centre — resolution spent where the eye is looking — and the mapping
    /// is monotonic, so rings never cross.
    #[test]
    fn rings_concentrate_toward_the_centre_and_never_cross() {
        let cap = 0.5;
        let mut prev = -1.0;
        for i in 0..=32 {
            let a = ring_angle(i as f64 / 32.0, cap);
            assert!(a > prev, "ring angles must increase");
            prev = a;
        }
        assert!(
            (ring_angle(1.0, cap) - cap).abs() < 1e-12,
            "the rim is the declared angle"
        );
        assert_eq!(ring_angle(0.0, cap), 0.0, "the centre is the centre");
        // Squared spacing: the inner half of the rings covers a quarter of the angle.
        assert!((ring_angle(0.5, cap) / cap - 0.25).abs() < 1e-12);
    }

    /// The topology must be well formed at every extent: indices in range, no degenerate triangles, and
    /// the whole surface wound the same way.
    #[test]
    fn the_index_topology_is_well_formed() {
        for res in [
            SegmentRes::new(1, 3),
            SegmentRes::new(8, 16),
            SegmentRes::new(24, 48),
        ] {
            let idx = segment_indices(res);
            assert_eq!(idx.len() % 3, 0);
            assert!(idx.iter().all(|&i| (i as usize) < res.vertex_count()));
            for t in idx.chunks(3) {
                assert!(
                    t[0] != t[1] && t[1] != t[2] && t[0] != t[2],
                    "degenerate triangle {t:?}"
                );
            }
            // A fan of `spokes` triangles plus `rings-1` quad rings.
            assert_eq!(
                idx.len(),
                (res.spokes + (res.rings - 1) * res.spokes * 2) * 3
            );
        }
    }

    /// Relief must reach the normals, or the surface is lit as a smooth sphere however much shape it has.
    #[test]
    fn displacement_tilts_the_normals() {
        let center = DVec3::X;
        let (east, north) = frame(center);
        let res = SegmentRes::new(12, 24);
        let mut v = Vec::new();
        // A ridge along the east axis: offset varies with the component across it.
        fill_segment(
            &mut v,
            center,
            east,
            north,
            DVec3::ZERO,
            1.0,
            0.2,
            res,
            |d| SurfaceSample::flat([0.3, 0.3, 0.3], 0.01 * (d.dot(north) * 40.0).sin(), 0),
        );
        let tilted = v
            .iter()
            .filter(|x| {
                let n = Vec3::from_array(x.nrm).as_dvec3();
                let p = Vec3::from_array(x.pos).as_dvec3().normalize();
                n.dot(p) < 0.999
            })
            .count();
        assert!(
            tilted > v.len() / 4,
            "displacement must tilt normals; only {tilted} of {} moved",
            v.len()
        );
    }
    /// docs/46 row 103: the centre vertex faces the way the ground round it faces. (It faced
    /// straight out from the sphere whatever the ground did, and the fan round it was a
    /// starburst under the eye.)
    #[test]
    fn the_centre_faces_the_way_its_ground_does() {
        let center = DVec3::X;
        let (east, north) = frame(center);
        let res = SegmentRes::new(12, 24);
        let mut v = Vec::new();
        // A plane tilted up toward the north: rise 0.5 per unit of run.
        fill_segment(
            &mut v,
            center,
            east,
            north,
            DVec3::ZERO,
            1.0,
            0.01,
            res,
            |d| SurfaceSample::flat([0.3; 3], 0.5 * d.dot(north), 0),
        );
        let n0 = Vec3::from_array(v[0].nrm).as_dvec3();
        let ring1 = Vec3::from_array(v[1].nrm).as_dvec3();
        assert!(
            n0.dot(north) < -0.3,
            "the centre's normal leans downhill: {n0:?}"
        );
        assert!(n0.dot(ring1) > 0.999, "{n0:?} against its ring's {ring1:?}");
    }

    /// docs/46 row 103: a sample's `lit` moves the normal and not the vertex.
    #[test]
    fn light_reads_the_lit_surface_and_the_vertex_stays() {
        let center = DVec3::X;
        let (east, north) = frame(center);
        let res = SegmentRes::new(12, 24);
        let build = |lit: f64| {
            let mut v = Vec::new();
            fill_segment(
                &mut v,
                center,
                east,
                north,
                DVec3::ZERO,
                1.0,
                0.01,
                res,
                |d| SurfaceSample {
                    lit: lit * d.dot(north),
                    ..SurfaceSample::flat([0.3; 3], 0.0, 0)
                },
            );
            v
        };
        let (flat, lit) = (build(0.0), build(0.5));
        let i = 1 + 5 * 24 + 3;
        assert_eq!(flat[i].pos, lit[i].pos);
        let n = Vec3::from_array(lit[i].nrm).as_dvec3();
        assert!(
            n.dot(north) < -0.3,
            "the normal follows the lit surface: {n:?}"
        );
        let n = Vec3::from_array(flat[i].nrm).as_dvec3();
        assert!(n.dot(north).abs() < 0.05);
    }
    /// docs/46 row 103: a cell's sides, measured on the mesh itself.
    #[test]
    fn a_cells_sides_are_the_meshs_own() {
        let center = DVec3::X;
        let (east, north) = frame(center);
        let res = SegmentRes::new(96, 192);
        let cap = 0.2;
        let mut v = Vec::new();
        fill_segment(
            &mut v,
            center,
            east,
            north,
            DVec3::ZERO,
            1.0,
            cap,
            res,
            flat,
        );
        let at = |ring: usize, s: usize| {
            Vec3::from_array(v[1 + (ring - 1) * res.spokes + s].pos).as_dvec3()
        };
        for ring in [4usize, 30, 90] {
            let a = ring_angle(ring as f64 / 96.0, cap);
            let along = 0.5 * (at(ring + 1, 0) - at(ring - 1, 0)).length();
            let round = (at(ring, 1) - at(ring, 0)).length();
            let (short, long) = cell_sides(a, cap, res);
            assert!(
                (long - along.max(round)).abs() < 0.02 * long,
                "ring {ring}: {long} against {along}, {round}"
            );
            assert!(
                (short - along.min(round)).abs() < 0.02 * long,
                "ring {ring}"
            );
        }
        // Along the spoke near the centre, round the ring at the rim.
        let near = (at(5, 0) - at(3, 0)).length() > (at(4, 1) - at(4, 0)).length();
        let rim = (at(91, 0) - at(89, 0)).length() * 0.5 < (at(90, 1) - at(90, 0)).length();
        assert!(near && rim);
    }
}
