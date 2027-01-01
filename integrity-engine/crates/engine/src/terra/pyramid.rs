//! **The appearance pyramid — the ground's colour and roughness as a function of WHERE and of HOW
//! MUCH GROUND ONE PIXEL SEES, anchored to the world and not to any mesh** (docs/73 §2a; docs/46
//! row 91).
//!
//! Robin, from a 7 km descent: *"The entire system is expected to change scale not in abrupt tiers,
//! but in response to nearness and ability to render and perceive detail … Everything must change
//! based on POV of camera in the renderer, all fed from model/assembly properties."*
//!
//! What she saw was the appearance integral ([`super::appearance`], docs/63) evaluated per VERTEX of
//! a polar mesh centred under the eye: a starburst of colour wedges along the spokes, rings of it along
//! the rings, and the whole pattern re-centring on the camera every time the mesh did (measured by
//! `native_render_tests::the_picture_does_not_move_when_the_camera_does`, 2026-11-02: after a 528 m
//! move the slid-back frames differed by 2.10/255 per channel against a one-pixel difference of
//! 0.10). The integral was right; the footprint it was asked over — a mesh cell, kilometres long at
//! altitude and shaped by the mesh — was the wrong one, and docs/47 names a change of representation
//! that moves the world as the fudge seam.
//!
//! This module asks the same integral over footprints that do not move: the texels of an
//! equirectangular grid whose edges lie on fixed meridians and parallels. A **level** is that integral
//! over footprints of one size; the level above it is the integral over footprints twice the size,
//! which by docs/63's convergence rule must equal the combination of the four below it — and does,
//! because [`Appearance::combine`] carries both terms of the law of total variance
//! (`a_level_is_the_integral_of_the_level_below`). The renderer then samples the level whose texel
//! matches the ground one pixel actually sees, from the pixel's own derivatives, so a frame from 7 km
//! and a frame from 70 m read different levels of one pyramid and nothing changes in tiers.
//!
//! Two pyramids, one rule. The **globe** is the whole base grid — the shipped rasters' own 2048 × 1024
//! — built from one point per texel, because a base texel is the data's resolution and a footprint
//! smaller than the data has nothing to integrate (its colour is the texel's class mixture in season,
//! its roughness zero: the mesh already carries the raster's slope, and the raster has no sub-texel
//! variance to report). The **patch** is a window over the streamed elevation tiles, subdivided to the
//! tiles' resolution, each texel at the data's own step and every coarser level their exact
//! combination ([`Build`]); it has [`PATCH_LEVELS`] levels, and past its coarsest the shader reads
//! the globe. Both are built by the model's one surface rule (`Terra::surface_at`, docs/46 row 93) through the probe a caller supplies; this module
//! owns no datum and samples no raster itself.
//!
//! ★ The grid is anchored to the WORLD, not to the window. A window moving with the camera slides by
//! whole texels over a grid that does not move (`the_texel_grid_is_anchored_to_the_world`), so a texel
//! has one answer however the camera approaches it. That is the whole difference from the mesh.

use super::appearance::{integrate_rect_on_sphere, Kinds, Moments};
use crate::materials::Material;
use std::collections::VecDeque;

/// The base grid every window subdivides: an equirectangular `w × h` over 360° × 180°, texel (0, 0)
/// at the north-west corner (180° W, 90° N) — the shipped rasters' own addressing
/// (`raster::Raster::coords`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BaseGrid {
    pub w: u32,
    pub h: u32,
}

impl BaseGrid {
    /// One base texel on the ground at this latitude, `[east, north]` metres. The east–west side
    /// shrinks with the cosine of the latitude; the north–south side does not.
    pub fn texel_m(&self, radius_m: f64, lat_deg: f64) -> [f64; 2] {
        let north = std::f64::consts::PI * radius_m / self.h.max(1) as f64;
        let east = 2.0 * std::f64::consts::PI * radius_m / self.w.max(1) as f64
            * lat_deg.to_radians().cos().abs();
        [east, north]
    }
}

/// **A rectangle of texels on the base grid subdivided `sub` times per axis**, `sub` a power of two,
/// addressed in that finer grid's integer coordinates. `x0`/`y0` are the window's north-west texel;
/// `x0` may run past the base grid's width and is wrapped when a texel is located, so a window over
/// the dateline is one window.
///
/// A window's levels are the same ground at `sub`, `sub/2`, … 1: level `l` is this window with every
/// coordinate shifted right by `l`, which is why a window is kept aligned to multiples of `sub` — so
/// that every level has whole texels and the coarsest is a rectangle of the base grid itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub base: BaseGrid,
    pub sub: u32,
    pub x0: i64,
    pub y0: i64,
    pub w: u32,
    pub h: u32,
    /// How many levels this window's pyramid has. The globe's run all the way down to its base
    /// grid; a patch's stop at [`PATCH_LEVELS`], and the window is aligned to its coarsest texel
    /// rather than to the base grid — see `covering`.
    pub levels: u32,
}

/// **How many levels a patch window's pyramid has, at most** — so its coarsest texel is
/// `2^(PATCH_LEVELS-1)` of its finest, and the window is aligned to THAT, not to the base grid.
///
/// ★ Measured 2026-11-07 (the first run of `the_patch_arrives_in_slices_and_no_frame_pays_more_than_one`):
/// aligned to whole base texels, a 4.3 km tile patch over Kamchatka became a 19.5 km window — one
/// base texel is 19.5 km — and under the texel ceiling that window could afford 1024 × 1024 texels
/// of 19 m against a 5.6 m tile pixel: three and a half times coarser than the data it was built
/// from, with every texel a point sample (docs/46 row 95 at a different scale). Aligning to the
/// patch's own coarsest texel instead pads the patch by at most that texel on each side, so the
/// finest texel reaches the data. Past the coarsest level the shader reads the globe, as it did
/// before — the handoff footprint is now `2^(PATCH_LEVELS-1)` finest texels instead of a base texel.
pub const PATCH_LEVELS: u32 = 8;

impl Window {
    /// **The globe's window: a whole `w × h` equirectangular raster, with every coarser level down
    /// to the coarsest grid that still divides it.** The raster is taken as the finest level of a
    /// base grid `sub` times coarser, `sub` the largest power of two dividing both sides — for the
    /// shipped 2048 × 1024 that is a 2 × 1 base and eleven levels — so a view from orbit, where one
    /// pixel holds many raster texels, reads the level whose texels it can resolve.
    pub fn globe(w: u32, h: u32) -> Window {
        let sub = 1u32 << (w.max(1).trailing_zeros().min(h.max(1).trailing_zeros()));
        Window {
            base: BaseGrid {
                w: w / sub,
                h: h / sub,
            },
            sub,
            x0: 0,
            y0: 0,
            w,
            h,
            // ★ Down to one texel a side, whatever the grid (docs/46 row 118): past the
            // last level that halves evenly a level is `max(1, side / 2)` texels a side
            // and each texel the mean, by area on the sphere, of the two or three a side
            // beneath it (`Pyramid::coarsen_one`). A body's data comes on the grid it
            // comes on: Earth's coarsest cover level is 1890 by 945, which halves once.
            levels: w.min(h).max(1).ilog2() + 1,
        }
    }

    /// **The window covering a latitude/longitude box at texels no coarser than `target_m`**, with
    /// at most `max_texels` in it. The subdivision is the smallest power of two that brings the base
    /// texel's north–south side under the target; if the box then needs more texels than allowed the
    /// subdivision is halved until it fits, so a ceiling coarsens the window rather than cropping it.
    /// The window has at most [`PATCH_LEVELS`] levels and is aligned to its coarsest texel — a whole
    /// power of two of the base grid's own texels, so every level has whole texels and the grid stays
    /// anchored to the world. Longitudes may be given across the dateline (`lon_w > lon_e`).
    #[allow(clippy::too_many_arguments)]
    pub fn covering(
        base: BaseGrid,
        lat_s: f64,
        lat_n: f64,
        lon_w: f64,
        lon_e: f64,
        target_m: f64,
        radius_m: f64,
        max_texels: usize,
    ) -> Window {
        let base_north_m = base.texel_m(radius_m, 0.0)[1];
        let mut sub: u32 = if target_m > 0.0 && base_north_m > target_m {
            ((base_north_m / target_m).ceil() as u32).next_power_of_two()
        } else {
            1
        };
        let lon_e = if lon_e < lon_w { lon_e + 360.0 } else { lon_e };
        loop {
            let levels = (sub.trailing_zeros() + 1).min(PATCH_LEVELS);
            let grain = 1u32 << (levels - 1);
            let dpt = [
                360.0 / (base.w as f64 * sub as f64),
                180.0 / (base.h as f64 * sub as f64),
            ];
            let align = |v: f64, up: bool| -> i64 {
                let t = if up { v.ceil() } else { v.floor() } as i64;
                let s = grain as i64;
                if up {
                    (t + s - 1).div_euclid(s) * s
                } else {
                    t.div_euclid(s) * s
                }
            };
            let x0 = align((lon_w + 180.0) / dpt[0], false);
            let x1 = align((lon_e + 180.0) / dpt[0], true).max(x0 + grain as i64);
            let y0 = align((90.0 - lat_n) / dpt[1], false).max(0);
            let y1 = align((90.0 - lat_s) / dpt[1], true)
                .max(y0 + grain as i64)
                .min(base.h as i64 * sub as i64);
            let (w, h) = ((x1 - x0) as u32, (y1 - y0) as u32);
            if (w as usize) * (h as usize) <= max_texels.max(1) || sub == 1 {
                return Window {
                    base,
                    sub,
                    x0,
                    y0,
                    w,
                    h,
                    levels,
                };
            }
            sub /= 2;
        }
    }

    /// How many levels this window's pyramid has.
    pub fn levels(&self) -> u32 {
        self.levels
    }

    /// This window at level `l` — the same ground, texels `2^l` times larger.
    pub fn at_level(&self, l: u32) -> Window {
        debug_assert!(
            l < self.levels(),
            "level {l} of a {}-level window",
            self.levels()
        );
        // Past the levels that halve evenly (a globe's alone go further: `globe`), the
        // grid itself is halved, unevenly: a whole body at `max(1, side / 2)` texels.
        let even = self.sub.trailing_zeros();
        if l > even {
            let k = l - even;
            let base = BaseGrid {
                w: (self.base.w >> k).max(1),
                h: (self.base.h >> k).max(1),
            };
            return Window {
                base,
                sub: 1,
                x0: 0,
                y0: 0,
                w: base.w,
                h: base.h,
                levels: self.levels - l,
            };
        }
        Window {
            base: self.base,
            sub: self.sub >> l,
            x0: self.x0 >> l,
            y0: self.y0 >> l,
            w: self.w >> l,
            h: self.h >> l,
            levels: self.levels - l,
        }
    }

    /// Degrees per texel, `[lon, lat]`.
    pub fn deg_per_texel(&self) -> [f64; 2] {
        [
            360.0 / (self.base.w as f64 * self.sub as f64),
            180.0 / (self.base.h as f64 * self.sub as f64),
        ]
    }

    /// The window's western edge, degrees (unwrapped: may exceed 180 for a window over the dateline).
    pub fn west_deg(&self) -> f64 {
        self.x0 as f64 * self.deg_per_texel()[0] - 180.0
    }

    /// The window's northern edge, degrees.
    pub fn north_deg(&self) -> f64 {
        90.0 - self.y0 as f64 * self.deg_per_texel()[1]
    }

    /// The centre of texel `(x, y)` of this window, `(lat, lon)` degrees, longitude wrapped to
    /// `[-180, 180)`.
    pub fn centre(&self, x: u32, y: u32) -> (f64, f64) {
        let (lat, lon) = self.centre_i(i64::from(x), i64::from(y));
        (lat, lon)
    }

    /// **The same texels of the same level's grid, as another window names them**
    /// (docs/74 §10): `rect` of this window's level `level` as `(level, rect)` of `other`,
    /// or `None` where `other` has no level on that grid or does not hold all of it. The
    /// grid is the world's, so the texels' centres are the same numbers in both
    /// ([`centre_i`](Self::centre_i)), and what was asked of that ground for one window is
    /// the answer for the other.
    pub fn same_ground(&self, level: u32, rect: Rect, other: &Window) -> Option<(u32, Rect)> {
        if self.base != other.base || level >= self.levels() {
            return None;
        }
        let mine = self.at_level(level);
        let l = (0..other.levels()).find(|&l| other.sub >> l == mine.sub)?;
        let theirs = other.at_level(l);
        let around = self.base.w as i64 * i64::from(mine.sub);
        let x = (mine.x0 + i64::from(rect.x) - theirs.x0).rem_euclid(around);
        let y = mine.y0 + i64::from(rect.y) - theirs.y0;
        let inside = y >= 0
            && x + i64::from(rect.w) <= i64::from(theirs.w)
            && y + i64::from(rect.h) <= i64::from(theirs.h);
        inside.then_some((
            l,
            Rect {
                x: x as u32,
                y: y as u32,
                ..rect
            },
        ))
    }

    /// One texel of row `y` on the ground, `[east, north]` metres, at the row's centre latitude.
    pub fn texel_m(&self, radius_m: f64, y: u32) -> [f64; 2] {
        let (lat, _) = self.centre(0, y);
        let b = self.base.texel_m(radius_m, lat);
        [b[0] / self.sub as f64, b[1] / self.sub as f64]
    }

    /// The centre of texel `(x, y)` of this window's grid, the indices unbounded — a texel beside
    /// the window (a neighbour the gradient needs) is on the same grid. Latitude is clamped to the
    /// poles; longitude wraps.
    ///
    /// ★ From the texel's index on the WORLD's grid, not from the window's edge: a texel two
    /// windows both hold has one centre, to the last bit, so what is asked of it for one
    /// window is what the other would ask ([`same_ground`](Self::same_ground)).
    pub fn centre_i(&self, x: i64, y: i64) -> (f64, f64) {
        let dpt = self.deg_per_texel();
        let mut lon = ((self.x0 + x) as f64 + 0.5) * dpt[0] - 180.0;
        lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        let lat = (90.0 - ((self.y0 + y) as f64 + 0.5) * dpt[1]).clamp(-90.0, 90.0);
        (lat, lon)
    }

    /// The level-0 texel under a point, clamped into the window — `(x, y)`.
    pub fn texel_at_level0(&self, lat: f64, lon: f64) -> (u32, u32) {
        let dpt = self.deg_per_texel();
        let x = ((lon - self.west_deg()).rem_euclid(360.0) / dpt[0]).floor();
        let y = ((self.north_deg() - lat) / dpt[1]).floor();
        (
            (x.max(0.0) as u32).min(self.w.saturating_sub(1)),
            (y.max(0.0) as u32).min(self.h.saturating_sub(1)),
        )
    }

    /// **The level-0 texels under a box of ground**, `(lat_s, lat_n, lon_w, lon_e)` degrees, clipped
    /// to the window; `None` where the box and the window share no texel. The box's longitudes are
    /// unwrapped about the window's west edge, so a box given across the dateline names one rect.
    pub fn rect_covering_deg(
        &self,
        lat_s: f64,
        lat_n: f64,
        lon_w: f64,
        lon_e: f64,
    ) -> Option<Rect> {
        if !(lat_n > lat_s) || !(lon_e > lon_w) {
            return None;
        }
        let dpt = self.deg_per_texel();
        let west = self.west_deg();
        let lw = west + ((lon_w - west + 180.0).rem_euclid(360.0) - 180.0);
        let le = lw + (lon_e - lon_w).min(360.0);
        let x0 = ((lw - west) / dpt[0]).floor().max(0.0);
        let x1 = ((le - west) / dpt[0]).ceil().min(self.w as f64);
        let y0 = ((self.north_deg() - lat_n) / dpt[1]).floor().max(0.0);
        let y1 = ((self.north_deg() - lat_s) / dpt[1])
            .ceil()
            .min(self.h as f64);
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        Some(Rect {
            x: x0 as u32,
            y: y0 as u32,
            w: (x1 - x0) as u32,
            h: (y1 - y0) as u32,
        })
    }

    /// Whether a point lies inside this window.
    pub fn contains(&self, lat: f64, lon: f64) -> bool {
        let dpt = self.deg_per_texel();
        let dy = (self.north_deg() - lat) / dpt[1];
        if dy < 0.0 || dy >= self.h as f64 {
            return false;
        }
        let dx = ((lon - self.west_deg()).rem_euclid(360.0)) / dpt[0];
        dx < self.w as f64
    }
}

/// One level of a pyramid: the integral over every texel of its window, as the moments a renderer
/// acts on. Rows run north to south, columns west to east.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub w: u32,
    pub h: u32,
    /// Mean albedo over the texel, in season.
    pub albedo: Vec<[f32; 3]>,
    /// Mean gradient `(east, north)` — what the mesh's normal carries; kept so the next level's
    /// between-texel variance can be formed.
    pub mean_slope: Vec<[f32; 2]>,
    /// Variance of the gradient about that mean, both axes summed (tangent²).
    pub slope_var: Vec<f32>,
    /// The material holding the largest share — the grain layer the shader samples.
    pub material: Vec<u16>,
    /// ★ **What the body's measured cover says of each texel** (docs/46 row 118; docs/73
    /// §8.10), four means: each kind of plant's share and the share not liquid; the colour
    /// between the plants by its share, at the season's two ends; the liquid's share and
    /// the unmapped share. Shares of the whole texel, reduced a level by the rule the
    /// colour is. Held at full precision and rounded to the device's half floats only
    /// where they are written to it (`encode_cover_rect`): a level is reduced from the
    /// level beneath as it is remade, piece by piece, so halves held here would be rounded
    /// again at every level. EMPTY on a pyramid whose samples carry no cover (a body with
    /// none): nothing is set aside for it.
    pub cover: [Vec<[f32; 4]>; COVER_LAYERS],
}

/// The layers of a texel's cover means ([`Level::cover`]).
pub const COVER_LAYERS: usize = 4;

/// One texel's cover means, as numbers.
pub type CoverMeans = [[f32; 4]; COVER_LAYERS];

impl Level {
    /// Whether this level carries cover means.
    pub fn has_cover(&self) -> bool {
        !self.cover[0].is_empty()
    }

    /// Room for every texel's cover means, made if it is not there.
    fn ensure_cover(&mut self) {
        let n = self.albedo.len();
        if self.cover[0].len() < n {
            // The whole level's room at once, as its colours have (`Level::blank`): grown
            // by doubling, every mean held was copied at rows 128, 256, 512 (docs/46 row
            // 118, 4e: 24 ms in one row's work).
            let whole = (self.w as usize) * (self.h as usize);
            for layer in self.cover.iter_mut() {
                layer.reserve_exact(whole.max(n) - layer.len());
                layer.resize(n, [0.0; 4]);
            }
        }
    }

    /// Texel `i`'s cover means.
    pub fn cover_at(&self, i: usize) -> CoverMeans {
        let mut out = [[0.0f32; 4]; COVER_LAYERS];
        for (to, layer) in out.iter_mut().zip(&self.cover) {
            *to = layer[i];
        }
        out
    }

    fn set_cover(&mut self, i: usize, c: &CoverMeans) {
        self.ensure_cover();
        for (layer, from) in self.cover.iter_mut().zip(c) {
            layer[i] = *from;
        }
    }

    fn blank(w: u32, h: u32) -> Level {
        let n = (w as usize) * (h as usize);
        Level {
            w,
            h,
            albedo: vec![[0.0; 3]; n],
            mean_slope: vec![[0.0; 2]; n],
            slope_var: vec![0.0; n],
            material: vec![0; n],
            cover: Default::default(),
        }
    }

    /// A level's storage set aside and not yet made: no texel exists until
    /// [`grow_rows`](Self::grow_rows) makes its row. A window's finest level is tens of
    /// megabytes, and making it all at once (zeroed) was 2 to 20 ms of one frame natively and
    /// more in a browser (docs/46 row 115).
    fn reserved(w: u32, h: u32) -> Level {
        let n = (w as usize) * (h as usize);
        Level {
            w,
            h,
            albedo: Vec::with_capacity(n),
            mean_slope: Vec::with_capacity(n),
            slope_var: Vec::with_capacity(n),
            material: Vec::with_capacity(n),
            cover: Default::default(),
        }
    }

    /// Make the rows up to `rows`, blank, if they are not made yet.
    fn grow_rows(&mut self, rows: u32) {
        let n = (self.w as usize) * (rows.min(self.h) as usize);
        if self.material.len() < n {
            self.albedo.resize(n, [0.0; 3]);
            self.mean_slope.resize(n, [0.0; 2]);
            self.slope_var.resize(n, 0.0);
            self.material.resize(n, 0);
        }
    }

    #[inline]
    pub fn idx(&self, x: u32, y: u32) -> usize {
        (y as usize) * (self.w as usize) + x as usize
    }

    /// The RMS slope angle of texel `i`, radians — [`Appearance::sigma_rad`]'s rule.
    pub fn sigma_rad(&self, i: usize) -> f32 {
        self.slope_var[i].max(0.0).sqrt().atan()
    }
}

/// **A window's levels, finest first.** `levels[0]` is the window itself; `levels[l]` is
/// `window.at_level(l)`.
#[derive(Clone, Debug)]
pub struct Pyramid {
    pub window: Window,
    pub levels: Vec<Level>,
}

impl Pyramid {
    /// **The pyramid whose finest level is a point per texel** — for a window whose texel IS the
    /// data's resolution, where there is nothing finer to integrate. `point(lat, lon)` answers the
    /// colour (in season) and the material at a texel's centre.
    pub fn from_points(
        window: Window,
        radius_m: f64,
        point: impl Fn(f64, f64) -> ([f32; 3], u16),
    ) -> Pyramid {
        let mut l0 = Level::blank(window.w, window.h);
        for y in 0..window.h {
            for x in 0..window.w {
                let (lat, lon) = window.centre(x, y);
                let (albedo, material) = point(lat, lon);
                let i = l0.idx(x, y);
                l0.albedo[i] = albedo;
                l0.material[i] = material;
            }
        }
        Self::raise(window, radius_m, l0)
    }

    /// **The pyramid whose finest level integrates each texel's footprint** over the ground a probe
    /// reports, at the data's own step. `step_m(lat, lon)` is the datum's feature size under the
    /// texel; `turned(lat)` the season there; `probe(lat, lon)` the surface — height and the kind of
    /// ground; `point(lat, lon)` the colour and material of a point, used where the texel is finer
    /// than the data under it and the integral has nothing to say (see [`integrate_rect_on_sphere`]).
    #[allow(clippy::too_many_arguments)]
    pub fn integrated(
        window: Window,
        radius_m: f64,
        materials: &[Material],
        kinds: &Kinds,
        max_side: usize,
        step_m: impl Fn(f64, f64) -> f64,
        turned: impl Fn(f64) -> f64,
        probe: impl Fn(f64, f64) -> (f64, usize),
        point: impl Fn(f64, f64) -> ([f32; 3], u16),
    ) -> Pyramid {
        let mut l0 = Level::blank(window.w, window.h);
        let mut scratch = Moments::new();
        for y in 0..window.h {
            let size = window.texel_m(radius_m, y);
            for x in 0..window.w {
                let (lat, lon) = window.centre(x, y);
                let a = integrate_rect_on_sphere(
                    &mut scratch,
                    crate::geo::dir_from_lat_lon(lat, lon),
                    radius_m,
                    size,
                    step_m(lat, lon),
                    max_side,
                    materials,
                    kinds,
                    turned(lat),
                    &probe,
                );
                let i = l0.idx(x, y);
                if a.mix.is_empty() {
                    let (albedo, material) = point(lat, lon);
                    l0.albedo[i] = albedo;
                    l0.material[i] = material;
                } else {
                    l0.albedo[i] = a.albedo;
                    l0.mean_slope[i] = [a.mean_slope[0] as f32, a.mean_slope[1] as f32];
                    l0.slope_var[i] = a.slope_variance as f32;
                    l0.material[i] = a.material as u16;
                }
            }
        }
        Self::raise(window, radius_m, l0)
    }

    /// Build every coarser level from the finest.
    fn raise(window: Window, radius_m: f64, l0: Level) -> Pyramid {
        let mut levels = vec![l0];
        for l in 1..window.levels() {
            let below = window.at_level(l - 1);
            let next = Self::coarsen(&levels[(l - 1) as usize], &below, radius_m);
            levels.push(next);
        }
        Pyramid { window, levels }
    }

    /// **The pyramid whose finest level is the height field's own sample per texel** — a body's
    /// far field, where the texel is the data's step. Its gradient is the forward difference to
    /// the samples east (around the seam; over one north–south step's worth of columns) and
    /// north of it, the rule [`Build`] applies to a window;
    /// the northernmost row, with nothing north of it, has no northward gradient. Its roughness is
    /// what the sample says lies below its own step.
    pub fn from_samples(
        window: Window,
        radius_m: f64,
        sample: impl Fn(f64, f64) -> Sample,
    ) -> Pyramid {
        // One way to make it: the builder a frame's slice drives, driven to its end here.
        let mut r = Raising::new(window);
        let mut row = Vec::with_capacity(window.w as usize);
        for y in 0..window.h {
            row.clear();
            for x in 0..window.w {
                let (lat, lon) = window.centre(x, y);
                row.push(sample(lat, lon));
            }
            r.add_row(radius_m, &row);
        }
        r.raise(radius_m, &|| false);
        r.pyramid
    }

    /// **One level from the level below it: the law of total variance, area-weighted.** Each texel
    /// combines its four children with their ground areas as weights (a northern child is narrower
    /// than a southern one): the mean gradient is the weighted mean of theirs; the variance is the
    /// weighted mean of their variances PLUS the weighted variance of their means — the term a naive
    /// average loses, and the whole reason the integral is refinement-invariant (docs/63); the colour
    /// is the weighted mean of theirs, which is the integral's linearity; the material is the one with
    /// the largest area among them, ties to the lower index (`globe_mesh::share_order`'s rule).
    fn coarsen(fine: &Level, fine_window: &Window, radius_m: f64) -> Level {
        let (w, h) = ((fine.w / 2).max(1), (fine.h / 2).max(1));
        let mut out = Level::blank(w, h);
        for y in 0..h {
            for x in 0..w {
                Self::coarsen_one(fine, fine_window, radius_m, x, y, &mut out);
            }
        }
        out
    }

    /// **One coarse texel from its four children** — the body of [`coarsen`](Self::coarsen), and the
    /// only place the combination is written, so a level rebuilt texel by texel (`Build`) and a level
    /// built whole are the same level (`a_patch_built_in_slices_is_the_patch_built_at_once`).
    fn coarsen_one(
        fine: &Level,
        fine_window: &Window,
        radius_m: f64,
        x: u32,
        y: u32,
        out: &mut Level,
    ) {
        let area = |yy: u32| {
            let t = fine_window.texel_m(radius_m, yy);
            t[0] * t[1]
        };
        let kids: Vec<(usize, f64)> = beneath((fine.w, fine.h), (out.w, out.h), x, y, area)
            .into_iter()
            .map(|((fx, fy), a)| (fine.idx(fx, fy), a))
            .collect();
        let total: f64 = kids.iter().map(|k| k.1).sum::<f64>().max(1e-300);
        let mut albedo = [0.0f64; 3];
        let mut moments = Vec::with_capacity(kids.len());
        for &(i, a) in &kids {
            let wgt = a / total;
            let s = fine.mean_slope[i];
            moments.push(([s[0] as f64, s[1] as f64], fine.slope_var[i] as f64, a));
            for c in 0..3 {
                albedo[c] += fine.albedo[i][c] as f64 * wgt;
            }
        }
        let (mean, var) = combine_slopes(&moments);
        let mut vote: Vec<(u16, f64)> = Vec::with_capacity(4);
        for &(i, a) in &kids {
            let wgt = a / total;
            match vote.iter_mut().find(|(m, _)| *m == fine.material[i]) {
                Some((_, acc)) => *acc += wgt,
                None => vote.push((fine.material[i], wgt)),
            }
        }
        let material = vote
            .iter()
            .min_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)))
            .map_or(0, |&(m, _)| m);
        let o = out.idx(x, y);
        out.albedo[o] = [albedo[0] as f32, albedo[1] as f32, albedo[2] as f32];
        out.mean_slope[o] = [mean[0] as f32, mean[1] as f32];
        out.slope_var[o] = var as f32;
        out.material[o] = material;
        // The cover's means by the same areas.
        if fine.has_cover() {
            let mut mean = [[0.0f64; 4]; COVER_LAYERS];
            for &(i, a) in &kids {
                let wgt = a / total;
                for (to, from) in mean.iter_mut().zip(fine.cover_at(i)) {
                    for c in 0..4 {
                        to[c] += f64::from(from[c]) * wgt;
                    }
                }
            }
            out.set_cover(o, &mean.map(|l| l.map(|v| v as f32)));
        }
    }

    /// **What this pyramid shows at a point, for a texel `deg` degrees of latitude tall**
    /// (docs/46 row 102): read between its texels' centres at the finest level whose texels
    /// are no finer than that; `None` outside its window. A window opened on another grid
    /// begins from this where the window before it covers: a descent replaces its window
    /// faster than a window is built, and one that began again from the far field showed built
    /// blocks beside the body's coarsest level, a straight edge between two levels of detail.
    pub fn read(&self, lat: f64, lon: f64, deg: f64) -> Option<Unbuilt> {
        if !self.window.contains(lat, lon) {
            return None;
        }
        let top = self.levels.len() as u32 - 1;
        let own = self.window.deg_per_texel()[1];
        let l = ((deg * 0.999 / own).log2().ceil().max(0.0) as u32).min(top);
        let (ow, from) = (self.window.at_level(l), &self.levels[l as usize]);
        let dpt = ow.deg_per_texel();
        let fx = (lon - ow.west_deg()).rem_euclid(360.0) / dpt[0] - 0.5;
        let fy = (ow.north_deg() - lat) / dpt[1] - 0.5;
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = ((fx - x0) as f32, (fy - y0) as f32);
        let cx = |v: f64| (v as i64).clamp(0, ow.w as i64 - 1) as u32;
        let cy = |v: f64| (v as i64).clamp(0, ow.h as i64 - 1) as u32;
        let j = [
            from.idx(cx(x0), cy(y0)),
            from.idx(cx(x0 + 1.0), cy(y0)),
            from.idx(cx(x0), cy(y0 + 1.0)),
            from.idx(cx(x0 + 1.0), cy(y0 + 1.0)),
        ];
        let mix = |v: [f32; 4]| {
            let (t, u) = (v[0] + (v[1] - v[0]) * tx, v[2] + (v[3] - v[2]) * tx);
            t + (u - t) * ty
        };
        let albedo = |k: usize| mix(j.map(|i| from.albedo[i][k]));
        let slope = |k: usize| mix(j.map(|i| from.mean_slope[i][k]));
        // An index cannot be mixed: the texel the point is in.
        let near = from.idx(cx((fx + 0.5).floor()), cy((fy + 0.5).floor()));
        let cover = from.has_cover().then(|| {
            let at = j.map(|i| from.cover_at(i));
            let mut out = [[0.0f32; 4]; COVER_LAYERS];
            for (l, layer) in out.iter_mut().enumerate() {
                for (c, v) in layer.iter_mut().enumerate() {
                    *v = mix([at[0][l][c], at[1][l][c], at[2][l][c], at[3][l][c]]);
                }
            }
            out
        });
        Some(Unbuilt {
            cover,
            albedo: [albedo(0), albedo(1), albedo(2)],
            material: from.material[near],
            mean_slope: [slope(0), slope(1)],
            slope_var: mix(j.map(|i| from.slope_var[i])),
        })
    }

    /// The window of level `l`.
    pub fn level_window(&self, l: u32) -> Window {
        self.window.at_level(l)
    }

    /// The texel of level `l` under a point, `(x, y)`, if the window covers it.
    pub fn texel_at(&self, l: u32, lat: f64, lon: f64) -> Option<(u32, u32)> {
        let win = self.level_window(l);
        if !win.contains(lat, lon) {
            return None;
        }
        let dpt = win.deg_per_texel();
        let x = ((lon - win.west_deg()).rem_euclid(360.0) / dpt[0]).floor() as u32;
        let y = ((win.north_deg() - lat) / dpt[1]).floor() as u32;
        Some((x.min(win.w - 1), y.min(win.h - 1)))
    }
}

/// What a texel shows before it is built: the fields of a [`Level`] at one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unbuilt {
    /// The cover's means there, where what stood before carried them.
    pub cover: Option<CoverMeans>,
    pub albedo: [f32; 3],
    pub material: u16,
    pub mean_slope: [f32; 2],
    pub slope_var: f32,
}

/// A rectangle of texels of one level: `(x, y)` its north-west texel, `w × h` its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub fn is_empty(&self) -> bool {
        self.w == 0 || self.h == 0
    }

    /// This rect clipped to a `w × h` level.
    fn clip(self, w: u32, h: u32) -> Rect {
        let x1 = (self.x as u64 + self.w as u64).min(w as u64) as u32;
        let y1 = (self.y as u64 + self.h as u64).min(h as u64) as u32;
        let x = self.x.min(x1);
        let y = self.y.min(y1);
        Rect {
            x,
            y,
            w: x1 - x,
            h: y1 - y,
        }
    }

    /// The smallest rect holding both.
    fn union(self, o: Rect) -> Rect {
        if self.is_empty() {
            return o;
        }
        if o.is_empty() {
            return self;
        }
        let x = self.x.min(o.x);
        let y = self.y.min(o.y);
        let x1 = (self.x + self.w).max(o.x + o.w);
        let y1 = (self.y + self.h).max(o.y + o.h);
        Rect {
            x,
            y,
            w: x1 - x,
            h: y1 - y,
        }
    }

    /// The texels of level `l` that hold any of these level-0 texels.
    fn at_level(self, l: u32) -> Rect {
        let (x, y) = (self.x >> l, self.y >> l);
        let x1 = ((self.x as u64 + self.w as u64 + (1u64 << l) - 1) >> l) as u32;
        let y1 = ((self.y as u64 + self.h as u64 + (1u64 << l) - 1) >> l) as u32;
        Rect {
            x,
            y,
            w: x1 - x,
            h: y1 - y,
        }
    }

    /// The texels both hold; empty when they share none.
    pub fn intersect(self, o: Rect) -> Rect {
        let x = self.x.max(o.x);
        let y = self.y.max(o.y);
        let x1 = (self.x + self.w).min(o.x + o.w);
        let y1 = (self.y + self.h).min(o.y + o.h);
        if x1 <= x || y1 <= y {
            return Rect { x, y, w: 0, h: 0 };
        }
        Rect {
            x,
            y,
            w: x1 - x,
            h: y1 - y,
        }
    }

    /// This rect less `o`: the up-to-four rects of it outside `o`, each non-empty.
    pub fn minus(self, o: Rect) -> Vec<Rect> {
        let i = self.intersect(o);
        if i.is_empty() {
            return vec![self];
        }
        let (ax1, ay1) = (self.x + self.w, self.y + self.h);
        let (ix1, iy1) = (i.x + i.w, i.y + i.h);
        let mut out = Vec::new();
        let mut push = |x: u32, y: u32, x1: u32, y1: u32| {
            if x1 > x && y1 > y {
                out.push(Rect {
                    x,
                    y,
                    w: x1 - x,
                    h: y1 - y,
                });
            }
        };
        push(self.x, self.y, ax1, i.y); // above
        push(self.x, iy1, ax1, ay1); // below
        push(self.x, i.y, i.x, iy1); // left
        push(ix1, i.y, ax1, iy1); // right
        out
    }

    /// The rect of these texels' parents, one level up.
    fn parent(self) -> Rect {
        let x = self.x / 2;
        let y = self.y / 2;
        Rect {
            x,
            y,
            w: (self.x + self.w).div_ceil(2) - x,
            h: (self.y + self.h).div_ceil(2) - y,
        }
    }
}

/// **A far field's pyramid, made a piece at a time** ([`Pyramid::from_samples`] is this
/// driven to its end): the finest level a row of samples at a time, then each coarser level
/// a row at a time, so a frame's slice can stop between any two rows.
pub struct Raising {
    pub pyramid: Pyramid,
    /// The heights of the row north of the next.
    north: Vec<f64>,
    /// Rows of the finest level filled.
    rows: u32,
    /// The coarser level being combined and its next row.
    level: u32,
    row: u32,
    /// Every texel's height, where the finest level is placed in any order
    /// ([`Raising::spread`]): not a number where none is placed yet.
    heights: Vec<f64>,
}

impl Raising {
    /// **A far field whose finest level is placed a texel at a time in any order**
    /// (docs/46 row 118): [`place`](Self::place) each texel, then
    /// [`close`](Self::close) makes the slopes a row at a time and
    /// [`raise`](Self::raise) the coarser levels, as for one made by rows.
    pub fn spread(window: Window) -> Raising {
        let mut r = Raising::new(window);
        r.pyramid.levels[0].grow_rows(window.h);
        r.heights = vec![f64::NAN; (window.w as usize) * (window.h as usize)];
        r
    }

    /// Texel `(x, y)` of the finest level, its final value.
    pub fn place(&mut self, x: u32, y: u32, s: &Sample) {
        let l0 = &mut self.pyramid.levels[0];
        let i = l0.idx(x, y);
        l0.albedo[i] = s.albedo;
        l0.material[i] = s.material;
        l0.slope_var[i] = s.slope_var;
        if let Some(c) = &s.cover {
            l0.set_cover(i, c);
        }
        self.heights[i] = s.height_m;
    }

    /// The cover of texel `(x, y)` of the finest level placed again, the rest of it as it
    /// was: for a texel whose cover was placed by a cheaper answer first.
    pub fn place_cover(&mut self, x: u32, y: u32, c: &CoverMeans) {
        let l0 = &mut self.pyramid.levels[0];
        let i = l0.idx(x, y);
        l0.set_cover(i, c);
    }

    /// Raise the coarser levels again from the finest as it now stands
    /// ([`raise`](Self::raise) then goes over every one, writing each texel anew).
    pub fn raise_again(&mut self) {
        self.level = 1;
        self.row = 0;
    }

    /// Whether a texel has been placed at `(x, y)`.
    pub fn is_placed(&self, x: u32, y: u32) -> bool {
        let i = self.pyramid.levels[0].idx(x, y);
        self.heights.get(i).is_some_and(|h| !h.is_nan())
    }

    /// What was placed at `(x, y)`, if anything was.
    pub fn placed(&self, x: u32, y: u32) -> Option<Sample> {
        let l0 = &self.pyramid.levels[0];
        let i = l0.idx(x, y);
        let height_m = *self.heights.get(i)?;
        (!height_m.is_nan()).then(|| Sample {
            cover: l0.has_cover().then(|| l0.cover_at(i)),
            height_m,
            albedo: l0.albedo[i],
            material: l0.material[i],
            slope_var: l0.slope_var[i],
        })
    }

    /// The slopes of a placed level, a row at a time, until every row has them or
    /// `stop()` says to leave the rest. Whether the finest level is whole.
    pub fn close(&mut self, radius_m: f64, stop: &dyn Fn() -> bool) -> bool {
        let window = self.pyramid.window;
        let w = window.w as usize;
        while self.rows < window.h && !self.heights.is_empty() {
            let y = self.rows as usize;
            let (north, here) = self.heights.split_at(y * w);
            let north = (y > 0).then(|| &north[(y - 1) * w..]);
            Self::slopes(
                &mut self.pyramid.levels[0],
                window,
                radius_m,
                self.rows,
                &here[..w],
                north,
            );
            self.rows += 1;
            if stop() {
                break;
            }
        }
        if self.rows == window.h {
            self.heights = Vec::new();
        }
        self.rows == window.h
    }

    /// One row's slopes from its heights and those of the row north of it.
    fn slopes(
        l0: &mut Level,
        window: Window,
        radius_m: f64,
        y: u32,
        heights: &[f64],
        north: Option<&[f64]>,
    ) {
        let w = window.w as usize;
        let size = window.texel_m(radius_m, y);
        // East over as many columns as span one north–south step: one column over most of
        // the body, more toward a pole, where neighbouring columns are metres apart and
        // their difference is the heights' rounding (`heights::Grid::east_stride`, the one
        // rule and its declared excess; docs/46 rows 101, 102).
        let stride = crate::terra::heights::Grid {
            w: window.w,
            h: window.h,
            west_deg: -180.0,
            radius_m,
        }
        .east_stride(y) as usize;
        for (x, &height) in heights.iter().enumerate() {
            let i = l0.idx(x as u32, y);
            let east = (heights[(x + stride) % w] - height) / (stride as f64 * size[0]);
            let up = north.map_or(0.0, |n| (n[x] - height) / size[1]);
            l0.mean_slope[i] = [east as f32, up as f32];
        }
    }

    pub fn new(window: Window) -> Raising {
        // Storage set aside, a row made as it is reached: made whole and zeroed here, a
        // body's far field was 34 to 39 ms of one frame in the browser (docs/46 row 115).
        let mut levels = vec![Level::reserved(window.w, window.h)];
        for l in 1..window.levels() {
            let at = window.at_level(l);
            levels.push(Level::reserved(at.w, at.h));
        }
        Raising {
            pyramid: Pyramid { window, levels },
            north: Vec::new(),
            rows: 0,
            level: 1,
            row: 0,
            heights: Vec::new(),
        }
    }

    /// Rows of the finest level filled so far.
    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// The finest level's next row, from one sample a texel, west to east.
    pub fn add_row(&mut self, radius_m: f64, samples: &[Sample]) {
        let window = self.pyramid.window;
        let (w, y) = (window.w as usize, self.rows);
        assert_eq!(samples.len(), w, "a row of the finest level");
        let l0 = &mut self.pyramid.levels[0];
        l0.grow_rows(y + 1);
        for (x, s) in samples.iter().enumerate() {
            let i = l0.idx(x as u32, y);
            l0.albedo[i] = s.albedo;
            l0.material[i] = s.material;
            l0.slope_var[i] = s.slope_var;
            if let Some(c) = &s.cover {
                l0.set_cover(i, c);
            }
        }
        let heights: Vec<f64> = samples.iter().map(|s| s.height_m).collect();
        let north = (!self.north.is_empty()).then_some(self.north.as_slice());
        Self::slopes(l0, window, radius_m, y, &heights, north);
        self.north.clear();
        self.north.extend(samples.iter().map(|s| s.height_m));
        self.rows += 1;
    }

    /// Combine the coarser levels, a row at a time, until every one is whole or `stop()`
    /// says to leave the rest. Whether the pyramid is whole. Asks nothing of rows the
    /// finest level does not have yet.
    pub fn raise(&mut self, radius_m: f64, stop: &dyn Fn() -> bool) -> bool {
        let window = self.pyramid.window;
        if self.rows < window.h {
            return false;
        }
        while (self.level as usize) < self.pyramid.levels.len() {
            let l = self.level as usize;
            let below = window.at_level(self.level - 1);
            let (fine, coarse) = self.pyramid.levels.split_at_mut(l);
            let (fine, out) = (&fine[l - 1], &mut coarse[0]);
            while self.row < out.h {
                out.grow_rows(self.row + 1);
                for x in 0..out.w {
                    Pyramid::coarsen_one(fine, &below, radius_m, x, self.row, out);
                }
                self.row += 1;
                if stop() {
                    return false;
                }
            }
            self.level += 1;
            self.row = 0;
        }
        true
    }
}

/// **Which texel of the finest level stands for texel `(x, y)` of level `k` while the
/// finest is still being sampled** (docs/46 row 118): one step down a level at a time, to
/// the texel beneath at a quarter or at three quarters of the way across, by turns from
/// level to level. So the texel standing for a texel of one level also stands for one of
/// the texels beneath it at every finer level: a pass that takes each texel's own, coarsest
/// level first, takes one new texel under every texel of its level and none twice, and
/// the texels taken lie a third and two thirds of the way across theirs, not in a corner.
/// `sizes[l]` is level `l`'s size.
pub fn stands_for(sizes: &[(u32, u32)], k: u32, x: u32, y: u32) -> (u32, u32) {
    let (mut x, mut y) = (x, y);
    for l in (1..=k as usize).rev() {
        let at = 0.25 + 0.5 * (l % 2) as f64;
        let step = |v: u32, coarse: u32, fine: u32| {
            (((v as f64 + at) * fine as f64 / coarse as f64) as u32).min(fine - 1)
        };
        x = step(x, sizes[l].0, sizes[l - 1].0);
        y = step(y, sizes[l].1, sizes[l - 1].1);
    }
    (x, y)
}

/// **The mean, by area on the sphere, of a whole-body grid's values under each texel of a
/// coarser whole-body grid**: each fine texel by the area it has in common with the coarse
/// one (a column by the share of its span, a row by the difference of the sines of the
/// latitudes of the band the two share). What a gate holds a coarser far field to; not the
/// reducer itself, which goes a level at a time ([`beneath`]).
pub fn mean_under(fine: (u32, u32), values: &[f64], out: (u32, u32)) -> Vec<f64> {
    let (fw, fh) = (fine.0 as usize, fine.1 as usize);
    let (ow, oh) = (out.0 as usize, out.1 as usize);
    let sin_edge = |row: f64, rows: usize| {
        (std::f64::consts::FRAC_PI_2 * (1.0 - 2.0 * row / rows as f64)).sin()
    };
    let mut means = vec![0.0; ow * oh];
    for y in 0..oh {
        let (n, s) = (
            y as f64 * fh as f64 / oh as f64,
            (y + 1) as f64 * fh as f64 / oh as f64,
        );
        for x in 0..ow {
            let (w, e) = (
                x as f64 * fw as f64 / ow as f64,
                (x + 1) as f64 * fw as f64 / ow as f64,
            );
            let (mut sum, mut area) = (0.0, 0.0);
            for fy in (n.floor() as usize)..(s.ceil() as usize).min(fh) {
                let (top, bottom) = ((fy as f64).max(n), ((fy + 1) as f64).min(s));
                let band = sin_edge(top, fh) - sin_edge(bottom, fh);
                for fx in (w.floor() as usize)..(e.ceil() as usize).min(fw) {
                    let span = ((fx + 1) as f64).min(e) - (fx as f64).max(w);
                    let a = band * span;
                    if a > 0.0 {
                        sum += values[fy * fw + fx] * a;
                        area += a;
                    }
                }
            }
            means[y * ow + x] = sum / area;
        }
    }
    means
}

/// What one point of ground answers the builder with, by the one surface rule: its height, its
/// colour in season and its material.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    /// What the body's measured cover says of the sample's footprint ([`Level::cover`]);
    /// `None` on a body with no cover.
    pub cover: Option<CoverMeans>,
    pub height_m: f64,
    pub albedo: [f32; 3],
    pub material: u16,
    /// The slope variance of the ground BELOW this sample's own step — the shape the height
    /// field holds there that a level built from these samples cannot carry as a gradient
    /// (docs/73 §8 rule 3). Rise over run squared, both axes summed; 0 where there is none.
    pub slope_var: f32,
}

/// How many texels the builder samples between two looks at its deadline. A row of the finest level
/// can be thousands of texels, too coarse a grain for a per-frame slice; a few hundred samples is
/// well under a millisecond and keeps the overrun past a deadline bounded by that.
pub const BUILD_CHUNK: usize = 256;

/// The kinds of sample a build is told apart by when it measures what a sample costs
/// ([`Build::advance_pieces_timed`]): one whose rings and relief a device answered, and one
/// the store answers.
pub const SAMPLE_KINDS: usize = 2;

/// The classes of level a sample's cost is measured in: the finest, the next, and every
/// coarser one (a coarse level's sample is a mean over its footprint).
pub const COST_CLASSES: usize = 3;

/// What a sample costs, seconds, by kind and class of level: running means a build is
/// handed and keeps. Zero where none of that kind has been timed yet.
pub type SampleCosts = [[f64; COST_CLASSES]; SAMPLE_KINDS];

/// The samples a build takes to time a kind it has not timed yet: the floor the fixed
/// chunk already had.
pub const FIRST_TIMED: usize = 16;

/// What a build tells its pacer when it looks at the clock.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// The first look of this call.
    pub first: bool,
    /// The kind of the piece in hand, and its level's class.
    pub kind: usize,
    pub class: usize,
    /// The samples taken since the last look, all of that kind and class.
    pub since: usize,
}

/// **How many samples to take before the next look at the clock, from what they have been
/// measured to cost** (docs/74 §10). `spent_s` is the time since the last look and `left_s`
/// the time left in the slice (infinite: no slice). The `look.since` samples just taken
/// are folded into their kind's running mean (half the old, half the new), and the answer
/// is as many samples of that kind as fit in what is left, so a slice ends within one
/// sample's cost of its deadline on any machine; never more than [`BUILD_CHUNK`], so the
/// clock is still looked at; [`FIRST_TIMED`] for a kind not yet timed. Zero stops the
/// build, except at a call's first look, where one sample is always taken.
pub fn pace_by_cost(costs: &mut SampleCosts, look: Look, spent_s: f64, left_s: f64) -> usize {
    let cost = &mut costs[look.kind.min(SAMPLE_KINDS - 1)][look.class.min(COST_CLASSES - 1)];
    if look.since > 0 && spent_s.is_finite() && spent_s > 0.0 {
        let per = spent_s / look.since as f64;
        *cost = if *cost > 0.0 {
            0.5 * *cost + 0.5 * per
        } else {
            per
        };
    }
    let least = usize::from(look.first);
    if left_s <= 0.0 {
        return least;
    }
    if *cost <= 0.0 {
        return FIRST_TIMED;
    }
    let fit = (left_s / *cost).floor();
    if fit >= BUILD_CHUNK as f64 {
        BUILD_CHUNK
    } else {
        (fit as usize).max(least)
    }
}

/// ★ **The patch pyramid, built a slice at a time from the data's own lattice** (docs/46 row 95).
///
/// The finest level's texel is at the data's step, so it is one point — nothing finer exists to
/// integrate — and its gradient is the forward difference to the texels east and north of it: the
/// texel lattice IS the probe grid, and the integral over any coarser footprint is the exact
/// combination of the texels under it ([`Pyramid::coarsen`], the law of total variance). There is no
/// probe budget, because there is nothing a probe budget could coarsen that would make the build
/// cheaper: the cost is one surface query per texel, and a slower machine pays it over more frames,
/// not with a coarser answer (Law VIII's convergence clause: raise the budget, the same picture
/// arrives sooner).
///
/// Work arrives as rects of level-0 texels ([`enqueue`](Self::enqueue) — a tile's ground, as the
/// tile lands) and is done in [`advance`](Self::advance) until a deadline the caller polls says stop;
/// the ancestors of every texel touched are re-coarsened before the slice ends, so every level is
/// consistent with the level below it at every frame boundary, and the regions changed are reported
/// for upload ([`take_touched`](Self::take_touched)). Before a texel is built it holds what the globe
/// holds there — the coarsest level's point sample, replicated down — so a window that has just
/// opened draws what the globe drew and detail replaces it texel by texel; nothing is read unbuilt.
/// The most texels of one level a piece of ground is sampled in before it is handed out.
pub const PIECE_TEXELS: u64 = 4096;

/// The side of a block of the level-to-look-at map ([`Build::floor_for_device`]), in level-0
/// texels: 16, the texel of level 4. Fine enough that a region's finer level starts within a
/// block of where it is complete, coarse enough that the map of a 1,537-texel window is 97
/// entries a side and costs nothing to keep or send.
pub const FLOOR_BLOCK: u32 = 16;

/// One sample [`Build::advance_pieces`] asks for: the point, the footprint it is asked over,
/// and where it lies in the piece being sampled — `index` counts the piece's grid of
/// `(w + 1) × (h + 1)` points row by row from the row north of the piece, each row running
/// one column past the piece's east edge.
#[derive(Clone, Copy, Debug)]
pub struct Probe {
    pub lat: f64,
    pub lon: f64,
    pub footprint_m: f64,
    pub level: u32,
    pub piece: Rect,
    pub index: usize,
}

pub struct Build {
    pub pyramid: Pyramid,
    radius_m: f64,
    /// ★ **COARSE TO FINE, OVER THE WHOLE WINDOW** (docs/46 row 104). Ground waiting to be
    /// sampled, as rects of level-0 texels, by the LEVEL it is to be sampled at next (the
    /// index). A rect is sampled at a level's own texels, over that texel's footprint, and
    /// then waits one level finer; the coarsest level with ground waiting is always worked
    /// first. So every stage of a window is a complete, coarser picture, and detail arrives
    /// everywhere in halving steps. (Ground was built at the finest level one rect at a time,
    /// and a window looked at meanwhile showed straight edges where built met unbuilt.)
    queues: Vec<VecDeque<Rect>>,
    /// The rect in hand: the level it is being sampled at, the rect as queued, and its texels
    /// at that level.
    front: Option<(u32, Rect, Rect)>,
    /// The kind of the piece in hand's samples, said by the caller when it is taken.
    front_kind: usize,
    /// ★ **THE FINEST LEVEL THAT MAY BE LOOKED AT, BLOCK BY BLOCK** (docs/46 row 107): for
    /// each block of [`FLOOR_BLOCK`] level-0 texels, the finest level with no ground of the
    /// block still waiting to be sampled at it. One number for the whole window meant the
    /// ground in view could be no finer than the ground out of it, and a descent that
    /// replaces its window every few seconds never saw the fine levels. Read between blocks
    /// by the shader ([`floor_for_device`](Self::floor_for_device)), so two regions at
    /// different levels meet in a blend a block wide and not at an edge.
    floor: Vec<u8>,
    /// Which blocks have had ground asked for: only those are finer than they opened.
    asked: Vec<bool>,
    /// The blocks across and down.
    floor_size: (u32, u32),
    /// Whether `floor` has changed since [`take_floor`](Self::take_floor).
    floor_changed: bool,
    /// **The ground being looked at**, as level-0 texels: sampled first, at every level,
    /// before the rest of the window is sampled at any ([`set_view`](Self::set_view)).
    view: Option<Rect>,
    /// Progress through the front rect: rows completed, and texels completed in the current row.
    row: u32,
    col: u32,
    /// Heights along the row NORTH of the current one, over the front rect's columns and one more to
    /// the east (`w + 1` entries), so a texel's north difference does not re-sample the ground.
    north: Vec<f64>,
    /// How many of `north`'s entries are sampled for the front rect — the north row is sampled in
    /// chunks against the same deadline as the texels, and resumes where it stopped.
    north_filled: usize,
    /// Heights along the current row so far, same layout; becomes `north` when the row completes.
    cur: Vec<f64>,
    /// Texels of level `dirty_level` written since the ancestors were last re-coarsened.
    dirty: Rect,
    dirty_level: u32,
    /// Regions SAMPLED since the last [`take_sampled`](Self::take_sampled): `(level, rect)`.
    sampled: Vec<(u32, Rect)>,
    /// Regions changed since the last [`take_touched`](Self::take_touched), one per level.
    touched: Vec<(u32, Rect)>,
    /// The level-0 ground taken over from the window before while this one was made ready
    /// ([`Filling::adopt_rows`]).
    adopted: Option<Rect>,
}

/// Each block's level as the coarsest of its own and the eight round it: the map a shader may
/// read BETWEEN block centres and nowhere be finer than the block it is in.
pub fn dilate_floor(bw: u32, bh: u32, floor: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; floor.len()];
    for by in 0..bh {
        for bx in 0..bw {
            let mut l = 0;
            for yy in by.saturating_sub(1)..=(by + 1).min(bh - 1) {
                for xx in bx.saturating_sub(1)..=(bx + 1).min(bw - 1) {
                    l = l.max(floor[(yy * bw + xx) as usize]);
                }
            }
            out[(by * bw + bx) as usize] = l;
        }
    }
    out
}

/// ★ **THE TEXELS BENEATH ONE TEXEL OF THE LEVEL ABOVE, each with the area of the sphere
/// the two have in common** (docs/46 row 118): the one rule a level is reduced by, for a far
/// field's colour and shape and for the cover's means
/// (`Pyramid::coarsen_one`). `fine` and `out` are the two levels' sizes over the same
/// ground; `area(row)` is the area of one whole texel of that row of `fine`, in any one
/// unit. Where the level below is twice this one each way they are four, whole. Where the
/// halving is uneven (a grid with an odd side) they are two or three a side, the outer ones
/// in part: a column by the share of its span, a row by the share of its band's area, which
/// goes as the difference of the sines of its edges' latitudes. Rows north to south, then
/// columns west to east.
pub fn beneath(
    fine: (u32, u32),
    out: (u32, u32),
    x: u32,
    y: u32,
    area: impl Fn(u32) -> f64,
) -> Vec<((u32, u32), f64)> {
    let mut kids = Vec::with_capacity(9);
    if fine.0 == 2 * out.0 && fine.1 == 2 * out.1 {
        let (a_n, a_s) = (area(2 * y), area(2 * y + 1));
        kids.extend([
            ((2 * x, 2 * y), a_n),
            ((2 * x + 1, 2 * y), a_n),
            ((2 * x, 2 * y + 1), a_s),
            ((2 * x + 1, 2 * y + 1), a_s),
        ]);
        return kids;
    }
    let (fw, fh, ow, oh) = (
        u64::from(fine.0),
        u64::from(fine.1),
        u64::from(out.0),
        u64::from(out.1),
    );
    let edge = |row: u64, rows: u64| (90.0 - 180.0 * row as f64 / rows as f64).to_radians();
    let (x, y) = (u64::from(x), u64::from(y));
    for fy in y * fh / oh..((y + 1) * fh).div_ceil(oh).min(fh) {
        let whole = fy * oh >= y * fh && (fy + 1) * oh <= (y + 1) * fh;
        let part = if whole {
            1.0
        } else {
            let top = edge(fy, fh).min(edge(y, oh));
            let bottom = edge(fy + 1, fh).max(edge(y + 1, oh));
            ((top.sin() - bottom.sin()) / (edge(fy, fh).sin() - edge(fy + 1, fh).sin())).max(0.0)
        };
        let a_row = area(fy as u32) * part;
        for fx in x * fw / ow..((x + 1) * fw).div_ceil(ow).min(fw) {
            let span = ((fx + 1) * ow).min((x + 1) * fw) - (fx * ow).max(x * fw);
            if span == 0 || a_row <= 0.0 {
                continue;
            }
            let a = if span == ow {
                a_row
            } else {
                a_row * span as f64 / ow as f64
            };
            kids.push(((fx as u32, fy as u32), a));
        }
    }
    kids
}

/// **Four children's slopes as their parent's: the law of total variance, area-weighted** —
/// `(mean slope, slope variance, area)` each. The parent's mean is the weighted mean of theirs;
/// its variance is the weighted mean of their variances PLUS the weighted variance of their
/// means, the term a naive average loses (docs/63). The ONE rule: the appearance pyramid and a
/// body's height pyramid ([`crate::terra::heights`]) both reduce a level by it.
pub fn combine_slopes(kids: &[([f64; 2], f64, f64)]) -> ([f64; 2], f64) {
    let total: f64 = kids.iter().map(|k| k.2).sum::<f64>().max(1e-300);
    let mut mean = [0.0f64; 2];
    for &(s, _, a) in kids {
        mean[0] += s[0] * a / total;
        mean[1] += s[1] * a / total;
    }
    let mut var = 0.0f64;
    for &(s, v, a) in kids {
        let (d0, d1) = (s[0] - mean[0], s[1] - mean[1]);
        var += a / total * (v.max(0.0) + d0 * d0 + d1 * d1);
    }
    (mean, var)
}

/// **A window being made ready to open, a slice a frame** (docs/46 row 102): every texel
/// given what stood at its point before the window existed. `unbuilt(lat, lon, deg)` is
/// asked for a texel `deg` degrees of latitude tall, colour AND shape: colour alone made a
/// window not yet built flat ground in the far field's colours, and on a body whose picture
/// is its relief that is a grey sheet for as long as the build takes.
///
/// It is a thing with progress because done whole it was one frame of 65 to 99 ms each time
/// a descent's window changed (main's: 29 to 50), eight times from space to the ground. The
/// window before stays bound, and goes on being built, until this one is whole.
pub struct Filling {
    window: Window,
    radius_m: f64,
    levels: Vec<Level>,
    /// The level in hand, the coarsest first, and its next row.
    l: usize,
    y: u32,
    whole: bool,
    /// Taking over the texels shared with the window before
    /// ([`adopt_rows`](Self::adopt_rows)): the level in hand and its next row, whether it
    /// is done, and the level-0 ground taken over.
    adopt_l: usize,
    adopt_y: u32,
    adopted: bool,
    shared: Option<Rect>,
}

/// **How many rows of a built piece can be given inside what is left of a slice** (docs/46
/// row 115): as many whole rows of `piece` as `left_ms` covers at `ms_per_texel`, the cost
/// measured of a drawn texel given. None when no time is left. Before any cost is measured
/// (`ms_per_texel` not positive) one row, which is how the cost comes to be measured: a row
/// is the least that can be given.
pub fn rows_that_fit(left_ms: f64, ms_per_texel: f64, piece: Rect) -> u32 {
    if left_ms <= 0.0 || piece.w == 0 {
        return 0;
    }
    if ms_per_texel <= 0.0 {
        return piece.h.min(1);
    }
    let rows = (left_ms / (ms_per_texel * f64::from(piece.w))).floor();
    (rows.min(f64::from(piece.h))) as u32
}

/// Where level `l` of window `old` lies over the same level of window `new` on its grid: the
/// old window's offset `(dx, dy)` from the new and the new window's texels both hold,
/// `x0..x1` by `y0..y1`. `None` when they share none.
fn overlap(new: Window, old: Window, l: u32) -> Option<(i64, i64, [i64; 4])> {
    let (a, b) = (new.at_level(l), old.at_level(l));
    // The old window's offset from the new, the nearest turn of longitude taken out.
    let turn = (a.base.w as i64) * (a.sub as i64);
    let mut dx = b.x0 - a.x0;
    dx -= (dx as f64 / turn as f64).round() as i64 * turn;
    let dy = b.y0 - a.y0;
    let x0 = dx.max(0);
    let x1 = (dx + b.w as i64).min(a.w as i64);
    let y0 = dy.max(0);
    let y1 = (dy + b.h as i64).min(a.h as i64);
    (x1 > x0 && y1 > y0).then_some((dx, dy, [x0, x1, y0, y1]))
}

/// Texels `x0..x1` of row `y` of `new` take what `from`, offset `(dx, dy)`, holds there.
fn copy_row(new: &mut Level, from: &Level, y: i64, (x0, x1): (i64, i64), (dx, dy): (i64, i64)) {
    let i = new.idx(x0 as u32, y as u32);
    let j = from.idx((x0 - dx) as u32, (y - dy) as u32);
    let n = (x1 - x0) as usize;
    new.albedo[i..i + n].copy_from_slice(&from.albedo[j..j + n]);
    new.mean_slope[i..i + n].copy_from_slice(&from.mean_slope[j..j + n]);
    new.slope_var[i..i + n].copy_from_slice(&from.slope_var[j..j + n]);
    new.material[i..i + n].copy_from_slice(&from.material[j..j + n]);
    if from.has_cover() {
        new.ensure_cover();
        for (to, layer) in new.cover.iter_mut().zip(&from.cover) {
            to[i..i + n].copy_from_slice(&layer[j..j + n]);
        }
    }
}

impl Filling {
    pub fn new(window: Window, radius_m: f64) -> Filling {
        let n = window.levels() as usize;
        let levels = (0..n)
            .map(|l| {
                let w = window.at_level(l as u32);
                // Its rows are made as the filling reaches them (`advance`).
                Level::reserved(w.w, w.h)
            })
            .collect();
        Filling {
            window,
            radius_m,
            levels,
            l: n - 1,
            y: 0,
            whole: false,
            adopt_l: 0,
            adopt_y: 0,
            adopted: false,
            shared: None,
        }
    }

    /// **Take over the texels this window shares with an older pyramid on the same grid, a
    /// row at a time** (docs/46 row 115): [`Build::adopt`]'s work, done while the window is
    /// made ready, until `spent()` says stop (asked after each row, so one call takes at
    /// least a row). Whether it is done; a window on another grid, or sharing no texel, is
    /// done at once. Call when [`advance`](Self::advance) has said the window is whole.
    /// What `old` builds while this is under way is given again by
    /// [`readopt`](Self::readopt).
    pub fn adopt_rows(&mut self, old: &Pyramid, mut spent: impl FnMut() -> bool) -> bool {
        debug_assert!(self.whole, "a window adopts when it is filled");
        let (wn, wo) = (self.window, old.window);
        if wn.base != wo.base || wn.sub != wo.sub {
            self.adopted = true;
        }
        while !self.adopted {
            let l = self.adopt_l;
            let Some((dx, dy, [x0, x1, y0, y1])) = (l < self.levels.len())
                .then(|| overlap(wn, wo, l as u32))
                .flatten()
            else {
                self.adopted = true;
                break;
            };
            let mut y = i64::from(self.adopt_y).max(y0);
            while y < y1 {
                copy_row(&mut self.levels[l], &old.levels[l], y, (x0, x1), (dx, dy));
                y += 1;
                self.adopt_y = y as u32;
                if y < y1 && spent() {
                    return false;
                }
            }
            if l == 0 {
                self.shared = Some(Rect {
                    x: x0 as u32,
                    y: y0 as u32,
                    w: (x1 - x0) as u32,
                    h: (y1 - y0) as u32,
                });
            }
            self.adopt_l += 1;
            self.adopt_y = 0;
            if spent() && self.adopt_l < self.levels.len() {
                return false;
            }
        }
        true
    }

    /// **What the older pyramid has built since its rows were taken over**: the texels of
    /// `rect` of level `l` of `old` are copied again where
    /// [`adopt_rows`](Self::adopt_rows) has already passed. (Where it has not, it will copy
    /// them as they then stand.)
    pub fn readopt(&mut self, old: &Pyramid, l: u32, rect: Rect) {
        let (wn, wo) = (self.window, old.window);
        if !self.whole || wn.base != wo.base || wn.sub != wo.sub {
            return;
        }
        let li = l as usize;
        if li > self.adopt_l && !self.adopted {
            return;
        }
        let Some((dx, dy, [x0, x1, y0, y1])) = overlap(wn, wo, l) else {
            return;
        };
        // The rows this level has been taken over to.
        let passed = if self.adopted || li < self.adopt_l {
            y1
        } else {
            i64::from(self.adopt_y).min(y1)
        };
        let (rx0, rx1) = (
            (i64::from(rect.x) + dx).max(x0),
            (i64::from(rect.x + rect.w) + dx).min(x1),
        );
        if rx1 <= rx0 || li >= self.levels.len() {
            return;
        }
        for y in (i64::from(rect.y) + dy).max(y0)..(i64::from(rect.y + rect.h) + dy).min(passed) {
            copy_row(
                &mut self.levels[li],
                &old.levels[li],
                y,
                (rx0, rx1),
                (dx, dy),
            );
        }
    }

    pub fn window(&self) -> Window {
        self.window
    }

    /// Where the filling stands, for a record of what a frame was doing: the level in hand
    /// and its next row, then the level and next row of the shared texels being taken over.
    pub fn at(&self) -> (usize, u32, usize, u32) {
        (self.l, self.y, self.adopt_l, self.adopt_y)
    }

    /// Ask `unbuilt` at the centres of texels `x0..x1` of row `y` of level `l`.
    fn ask(
        &mut self,
        l: usize,
        y: u32,
        x0: u32,
        x1: u32,
        unbuilt: &impl Fn(f64, f64, f64) -> Unbuilt,
    ) {
        let lw = self.window.at_level(l as u32);
        let deg = lw.deg_per_texel()[1];
        let level = &mut self.levels[l];
        for x in x0..x1 {
            let (lat, lon) = lw.centre(x, y);
            let u = unbuilt(lat, lon, deg);
            let i = level.idx(x, y);
            level.albedo[i] = u.albedo;
            level.material[i] = u.material;
            level.mean_slope[i] = u.mean_slope;
            level.slope_var[i] = u.slope_var;
            if let Some(c) = &u.cover {
                level.set_cover(i, c);
            }
        }
    }

    /// Pairs `k0..k1` of row `y` of level `l` (a pair is the two texels under one texel of the
    /// level above), read between the texels of the level above (docs/46 row 103). The
    /// material is the parent's: an index cannot be mixed.
    fn derive(&mut self, l: usize, y: u32, k0: usize, k1: usize) {
        let (fine, coarse) = self.levels.split_at_mut(l + 1);
        let (fine, coarse) = (&mut fine[l], &coarse[0]);
        let (fw, cw, ch) = (fine.w as usize, coarse.w as usize, coarse.h as usize);
        let y = y as usize;
        let k1 = k1.min(fw.div_ceil(2));
        let py = (y / 2).min(ch - 1);
        for k in k0..k1 {
            let m = coarse.material[py * cw + k.min(cw - 1)];
            let at = y * fw + 2 * k;
            fine.material[at] = m;
            if 2 * k + 1 < fw {
                fine.material[at + 1] = m;
            }
            // The cover's means are the parent's too, until the texel is built.
            if coarse.has_cover() {
                fine.ensure_cover();
                for (to, from) in fine.cover.iter_mut().zip(&coarse.cover) {
                    let c = from[py * cw + k.min(cw - 1)];
                    to[at] = c;
                    if 2 * k + 1 < fw {
                        to[at + 1] = c;
                    }
                }
            }
        }
        between(&mut fine.albedo, fw, &coarse.albedo, cw, ch, y, k0, k1);
        between(
            &mut fine.mean_slope,
            fw,
            &coarse.mean_slope,
            cw,
            ch,
            y,
            k0,
            k1,
        );
        between(
            &mut fine.slope_var,
            fw,
            &coarse.slope_var,
            cw,
            ch,
            y,
            k0,
            k1,
        );
    }

    /// Rows until `over()` says the slice is spent (asked after each row); whether the window
    /// is whole. Every level but the [`UNBUILT_COPIED_LEVELS`] finest asks at each texel's
    /// centre; those are read between the texels of the level above.
    pub fn advance(
        &mut self,
        unbuilt: impl Fn(f64, f64, f64) -> Unbuilt,
        mut over: impl FnMut() -> bool,
    ) -> bool {
        let asked_from = UNBUILT_COPIED_LEVELS.min(self.levels.len() - 1);
        while !self.whole {
            let (l, y) = (self.l, self.y);
            self.levels[l].grow_rows(y + 1);
            if l >= asked_from {
                self.ask(l, y, 0, self.levels[l].w, &unbuilt);
            } else {
                self.derive(l, y, 0, usize::MAX);
            }
            self.y += 1;
            if self.y >= self.levels[l].h {
                self.y = 0;
                if l == 0 {
                    self.whole = true;
                } else {
                    self.l -= 1;
                }
            }
            if over() {
                break;
            }
        }
        self.whole
    }

    /// **Ask again over one piece of ground** (docs/46 row 104): the texels of every level
    /// over the bounds asked of `unbuilt` as it answers NOW, and the finest levels beneath
    /// them read between again. What the window drawn builds while this one is being made
    /// ready reaches it through here, so that work is not lost when this one opens. Rows this
    /// filling has not reached yet are asked again when it reaches them; asking twice is the
    /// same answer or a later one.
    ///
    /// Only the levels whose texel is wider than `changed_above_deg` are asked: a coarse pass
    /// of the window drawn changes nothing a finer level of this one reads. (Asked at every
    /// level, one coarse pass over the whole window was this whole window asked again: 0.4 s
    /// in one frame, in the browser.)
    ///
    /// Returns how many texels of this window it asked or read between again: what the
    /// work cost follows. It is nothing for a piece of ground outside the window, and the
    /// whole window for a piece that holds it, however few texels the piece is of whatever
    /// was drawn (docs/46 row 118, 4e: sized by the drawn texels given, a window at 100 m
    /// was asked again whole in one frame, four times, 54 to 90 ms each).
    #[allow(clippy::too_many_arguments)]
    pub fn reread(
        &mut self,
        lat_s: f64,
        lat_n: f64,
        lon_w: f64,
        lon_e: f64,
        changed_above_deg: f64,
        unbuilt: impl Fn(f64, f64, f64) -> Unbuilt,
    ) -> usize {
        let mut touched = 0usize;
        let asked_from = UNBUILT_COPIED_LEVELS.min(self.levels.len() - 1);
        // The texels of the level above that changed, for a level read between.
        let mut above: Option<Rect> = None;
        for l in (0..self.levels.len()).rev() {
            let lw = self.window.at_level(l as u32);
            // The rows of this level that exist: the filling asks the rest when it reaches
            // them, and that answer is this one or a later one.
            let reached = if self.whole || l > self.l {
                lw.h
            } else if l == self.l {
                self.y
            } else {
                0
            };
            if l >= asked_from {
                if lw.deg_per_texel()[1] * 0.999 <= changed_above_deg {
                    above = None;
                    continue;
                }
                above = lw.rect_covering_deg(lat_s, lat_n, lon_w, lon_e);
                if let Some(r) = above {
                    for y in r.y..(r.y + r.h).min(reached) {
                        self.ask(l, y, r.x, r.x + r.w, &unbuilt);
                        touched += r.w as usize;
                    }
                }
            } else if let Some(c) = above {
                // A texel is read from its parent and the parent's neighbour on its own
                // side: a changed parent reaches one pair further each way.
                let (k0, k1) = (c.x.saturating_sub(1), (c.x + c.w + 1).min(lw.w.div_ceil(2)));
                let (y0, y1) = ((2 * c.y).saturating_sub(1), (2 * (c.y + c.h) + 1).min(lw.h));
                for y in y0..y1.min(reached) {
                    self.derive(l, y, k0 as usize, k1 as usize);
                    touched += 2 * (k1 - k0) as usize;
                }
                above = Some(Rect {
                    x: 2 * k0,
                    y: y0,
                    w: (2 * k1).min(lw.w) - 2 * k0,
                    h: y1 - y0,
                });
            }
        }
        touched
    }

    /// The build over the window, nothing in it built yet. Call when [`advance`](Self::advance)
    /// has said the window is whole.
    pub fn finish(self) -> Build {
        debug_assert!(self.whole, "a window opened before it was filled");
        Build {
            pyramid: Pyramid {
                window: self.window,
                levels: self.levels,
            },
            radius_m: self.radius_m,
            queues: (0..self.window.levels()).map(|_| VecDeque::new()).collect(),
            front: None,
            front_kind: 0,
            floor: vec![
                (self.window.levels() - 1) as u8;
                (self.window.w.div_ceil(FLOOR_BLOCK) * self.window.h.div_ceil(FLOOR_BLOCK))
                    as usize
            ],
            asked: vec![
                false;
                (self.window.w.div_ceil(FLOOR_BLOCK) * self.window.h.div_ceil(FLOOR_BLOCK))
                    as usize
            ],
            floor_size: (
                self.window.w.div_ceil(FLOOR_BLOCK),
                self.window.h.div_ceil(FLOOR_BLOCK),
            ),
            floor_changed: true,
            view: None,
            row: 0,
            col: 0,
            north: Vec::new(),
            north_filled: 0,
            cur: Vec::new(),
            dirty: Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 0,
            },
            dirty_level: 0,
            sampled: Vec::new(),
            touched: Vec::new(),
            adopted: self.shared,
        }
    }
}

/// Pairs `k0..k1` of row `y` of `fine`, read BETWEEN the texels of its parent level (docs/46
/// row 103): each fine texel's centre is a quarter of a parent texel from its parent's, so it
/// is 3/4 its parent and 1/4 the next one that way, along each axis; the parent alone at the
/// level's edge. (It was its parent's value outright, and a window looked at before it was
/// built showed the far field as flat cells four texels wide: on a slope, a stair.)
#[allow(clippy::too_many_arguments)]
fn between<T: Mix>(
    fine: &mut [T],
    fw: usize,
    coarse: &[T],
    cw: usize,
    ch: usize,
    y: usize,
    k0: usize,
    k1: usize,
) {
    let k1 = k1.min(fw.div_ceil(2));
    if k0 >= k1 {
        return;
    }
    let py = (y / 2).min(ch - 1);
    let qy = if y % 2 == 0 {
        py.saturating_sub(1)
    } else {
        (py + 1).min(ch - 1)
    };
    // Down the rows first, once per parent column (and one to each side); then along the
    // row, two fine texels to a parent.
    let (d0, d1) = (k0.saturating_sub(1).min(cw - 1), (k1 + 1).min(cw));
    let down: Vec<T> = coarse[py * cw + d0..py * cw + d1]
        .iter()
        .zip(&coarse[qy * cw + d0..qy * cw + d1])
        .map(|(p, q)| p.mix(*q, 0.25))
        .collect();
    let at = |px: usize| down[px.clamp(d0, d1 - 1) - d0];
    for k in k0..k1 {
        let px = k.min(cw - 1);
        let c = at(px);
        let i = y * fw + 2 * k;
        fine[i] = c.mix(at(px.saturating_sub(1)), 0.25);
        if 2 * k + 1 < fw {
            fine[i + 1] = c.mix(at(px + 1), 0.25);
        }
    }
}

/// A texel value that can be read part-way to another.
trait Mix: Copy {
    fn mix(self, other: Self, t: f32) -> Self;
}
impl Mix for f32 {
    fn mix(self, o: f32, t: f32) -> f32 {
        self + (o - self) * t
    }
}
impl<const N: usize> Mix for [f32; N] {
    fn mix(self, o: Self, t: f32) -> Self {
        std::array::from_fn(|i| self[i] + (o[i] - self[i]) * t)
    }
}

/// How many of a window's finest levels show an unbuilt texel as read between its parents instead
/// of asking what the far field shows at its own centre — see [`Build::new`]. A cost choice about
/// a placeholder, not a property of the ground: those two levels are fifteen sixteenths of a
/// window's texels (asking all 2.1 M added 20–25 ms to the frame that opens one, measured in the
/// browser), and a copied block is 4 texels of the finest level wide.
const UNBUILT_COPIED_LEVELS: usize = 2;

impl Build {
    /// A build over `window` with every texel showing what stood there BEFORE the window was
    /// built: `unbuilt(lat, lon)`, the colour and material the far field shows at that point
    /// (docs/46 row 100). A window that opens and is looked at before it is built therefore draws
    /// what the far field drew, and meets it at its edge without a step. (It showed its own
    /// coarsest level — a dozen texels across the window — replicated down as flat blocks.)
    ///
    /// Asked at the centre of every texel of every level but the [`UNBUILT_COPIED_LEVELS`]
    /// finest, which copy their parents.
    pub fn new(
        window: Window,
        radius_m: f64,
        unbuilt: impl Fn(f64, f64) -> ([f32; 3], u16),
    ) -> Build {
        Build::new_showing(window, radius_m, |lat, lon, _| {
            let (albedo, material) = unbuilt(lat, lon);
            Unbuilt {
                cover: None,
                albedo,
                material,
                mean_slope: [0.0; 2],
                slope_var: 0.0,
            }
        })
    }

    /// [`new`](Self::new) with the unbuilt texel's SHAPE as well as its colour, in one go:
    /// a [`Filling`] run to its end.
    pub fn new_showing(
        window: Window,
        radius_m: f64,
        unbuilt: impl Fn(f64, f64, f64) -> Unbuilt,
    ) -> Build {
        let mut f = Filling::new(window, radius_m);
        f.advance(unbuilt, || false);
        f.finish()
    }

    /// **Take over the texels this window shares with an older pyramid on the same grid.** The grid is
    /// anchored to the world, so a texel both hold has one answer. Returns the shared ground as a
    /// level-0 rect of this window, `None` when the two share no texel (or stand on different grids).
    pub fn adopt(&mut self, old: &Pyramid) -> Option<Rect> {
        let (wn, wo) = (self.pyramid.window, old.window);
        if wn.base != wo.base || wn.sub != wo.sub {
            return None;
        }
        let mut shared = None;
        for l in 0..wn.levels() {
            let Some((dx, dy, [x0, x1, y0, y1])) = overlap(wn, wo, l) else {
                return shared;
            };
            let (new, from) = (
                &mut self.pyramid.levels[l as usize],
                &old.levels[l as usize],
            );
            for y in y0..y1 {
                copy_row(new, from, y, (x0, x1), (dx, dy));
            }
            let r = Rect {
                x: x0 as u32,
                y: y0 as u32,
                w: (x1 - x0) as u32,
                h: (y1 - y0) as u32,
            };
            self.touched.push((l, r));
            if l == 0 {
                shared = Some(r);
            }
        }
        shared
    }

    /// The level-0 ground taken over from the window before while this one was made ready
    /// ([`Filling::adopt_rows`]); `None` when none was.
    pub fn adopted(&self) -> Option<Rect> {
        self.adopted
    }

    /// Ask for a rect of level-0 texels to be built (again, if it was). Clipped to the window.
    /// It is sampled first at the level shown, so what is looked at there is right at once,
    /// and then at each finer level in turn.
    pub fn enqueue(&mut self, rect: Rect) {
        let r = rect.clip(self.pyramid.window.w, self.pyramid.window.h);
        if !r.is_empty() {
            // No finer than its own ground is looked at, and no coarser than the ground
            // asked for before it: sampled there, its coarser levels follow from it.
            let own = self.floor_over(r);
            let l = (own.min(self.shown()) as usize).min(self.queues.len() - 1);
            self.for_blocks(r, |s, b| s.asked[b] = true);
            self.queues[l].push_back(r);
        }
    }

    /// Whether any texel remains to be built.
    pub fn pending(&self) -> bool {
        self.front.is_some() || self.queues.iter().any(|q| !q.is_empty())
    }

    /// The finest level that is complete over ALL the ground asked for (over the window, when
    /// none has been): the coarsest of the blocks' levels.
    pub fn shown(&self) -> u32 {
        let any = self.asked.iter().any(|a| *a);
        self.floor
            .iter()
            .zip(&self.asked)
            .filter(|(_, a)| **a || !any)
            .map(|(f, _)| u32::from(*f))
            .max()
            .unwrap_or(0)
    }

    /// Say which level a window that has just opened shows: the one its first picture was
    /// complete at. Ground asked for from here is sampled from that level down.
    pub fn set_shown(&mut self, level: u32) {
        let l = level.min(self.pyramid.window.levels() - 1) as u8;
        self.floor.fill(l);
        self.floor_changed = true;
    }

    /// [`set_shown`](Self::set_shown) block by block: `level(lat, lon)` is asked at each
    /// block's corners and middle and the coarsest answer kept.
    pub fn set_floors(&mut self, level: impl Fn(f64, f64) -> u32) {
        let w = self.pyramid.window;
        let top = w.levels() - 1;
        let (bw, bh) = self.floor_size;
        for by in 0..bh {
            for bx in 0..bw {
                let (x0, y0) = (bx * FLOOR_BLOCK, by * FLOOR_BLOCK);
                let (x1, y1) = ((x0 + FLOOR_BLOCK).min(w.w), (y0 + FLOOR_BLOCK).min(w.h));
                let mut l = 0;
                for (x, y) in [
                    (x0, y0),
                    (x1 - 1, y0),
                    (x0, y1 - 1),
                    (x1 - 1, y1 - 1),
                    ((x0 + x1) / 2, (y0 + y1) / 2),
                ] {
                    let (la, lo) = w.centre(x, y);
                    l = l.max(level(la, lo));
                }
                self.floor[(by * bw + bx) as usize] = l.min(top) as u8;
            }
        }
        self.floor_changed = true;
    }

    /// **The ground being looked at**, a rect of level-0 texels (clipped to the window; `None`
    /// for no preference): it is sampled first, down to the finest level, and the rest of the
    /// window after it. An ORDER only: every texel asked for is still built, and the window
    /// that results is the same window.
    pub fn set_view(&mut self, view: Option<Rect>) {
        let w = self.pyramid.window;
        self.view = view
            .map(|v| {
                // Out to whole blocks and one more: the level looked at is read between blocks.
                let x0 = (v.x / FLOOR_BLOCK).saturating_sub(1) * FLOOR_BLOCK;
                let y0 = (v.y / FLOOR_BLOCK).saturating_sub(1) * FLOOR_BLOCK;
                let x1 = ((v.x + v.w).div_ceil(FLOOR_BLOCK) + 1) * FLOOR_BLOCK;
                let y1 = ((v.y + v.h).div_ceil(FLOOR_BLOCK) + 1) * FLOOR_BLOCK;
                Rect {
                    x: x0,
                    y: y0,
                    w: x1 - x0,
                    h: y1 - y0,
                }
                .clip(w.w, w.h)
            })
            .filter(|v| !v.is_empty());
    }

    /// The coarsest of the levels that may be looked at over a rect of level-0 texels.
    pub fn floor_over(&self, r: Rect) -> u32 {
        let mut l = 0;
        self.for_blocks_ref(r, |b| l = l.max(u32::from(self.floor[b])));
        l
    }

    /// The level that may be looked at at a point: the coarsest of its block and the blocks
    /// round it, which is what the shader reads there at most. `None` outside the window.
    pub fn floor_at(&self, lat: f64, lon: f64) -> Option<u32> {
        let w = self.pyramid.window;
        if !w.contains(lat, lon) {
            return None;
        }
        let (x, y) = w.texel_at_level0(lat, lon);
        let (bw, bh) = self.floor_size;
        let (bx, by) = ((x / FLOOR_BLOCK).min(bw - 1), (y / FLOOR_BLOCK).min(bh - 1));
        let mut l = 0;
        for yy in by.saturating_sub(1)..=(by + 1).min(bh - 1) {
            for xx in bx.saturating_sub(1)..=(bx + 1).min(bw - 1) {
                l = l.max(u32::from(self.floor[(yy * bw + xx) as usize]));
            }
        }
        Some(l)
    }

    /// **The map the shader reads**: blocks across, blocks down, and for each block the
    /// coarsest level of it and the eight round it. Read between block centres, the level at
    /// any point is then no finer than the point's own block allows, and two regions at
    /// different levels meet over a block's width.
    pub fn floor_for_device(&self) -> (u32, u32, Vec<u8>) {
        let (bw, bh) = self.floor_size;
        (bw, bh, dilate_floor(bw, bh, &self.floor))
    }

    /// The blocks across and down, and each block's own level (not its neighbours').
    pub fn floors(&self) -> (u32, u32, &[u8]) {
        (self.floor_size.0, self.floor_size.1, &self.floor)
    }

    /// Whether the map has changed since this was last asked, and forget that it did.
    pub fn take_floor_changed(&mut self) -> bool {
        std::mem::take(&mut self.floor_changed)
    }

    fn block_span(&self, r: Rect) -> (u32, u32, u32, u32) {
        let (bw, bh) = self.floor_size;
        (
            (r.x / FLOOR_BLOCK).min(bw - 1),
            (r.y / FLOOR_BLOCK).min(bh - 1),
            ((r.x + r.w - 1) / FLOOR_BLOCK).min(bw - 1),
            ((r.y + r.h - 1) / FLOOR_BLOCK).min(bh - 1),
        )
    }

    fn for_blocks(&mut self, r: Rect, mut f: impl FnMut(&mut Self, usize)) {
        if r.is_empty() {
            return;
        }
        let (x0, y0, x1, y1) = self.block_span(r);
        let bw = self.floor_size.0;
        for by in y0..=y1 {
            for bx in x0..=x1 {
                f(self, (by * bw + bx) as usize);
            }
        }
    }

    fn for_blocks_ref(&self, r: Rect, mut f: impl FnMut(usize)) {
        if r.is_empty() {
            return;
        }
        let (x0, y0, x1, y1) = self.block_span(r);
        let bw = self.floor_size.0;
        for by in y0..=y1 {
            for bx in x0..=x1 {
                f((by * bw + bx) as usize);
            }
        }
    }

    /// Bring each asked block's level down to one above the coarsest level any of its ground
    /// still waits at; never up.
    fn lower_floors(&mut self) {
        let mut waiting = vec![0u8; self.floor.len()];
        let mut rects: Vec<(u8, Rect)> = Vec::new();
        for (q, queue) in self.queues.iter().enumerate() {
            rects.extend(queue.iter().map(|r| (q as u8 + 1, *r)));
        }
        if let Some((q, r0, _)) = self.front {
            rects.push((q as u8 + 1, r0));
        }
        for (l, r) in rects {
            self.for_blocks_ref(r, |b| waiting[b] = waiting[b].max(l));
        }
        for b in 0..self.floor.len() {
            if self.asked[b] && waiting[b] < self.floor[b] {
                self.floor[b] = waiting[b];
                self.floor_changed = true;
            }
        }
    }

    /// **The next rect to sample, and its level**: the coarsest level with ground waiting IN
    /// VIEW, and that part of the rect (the rest of it waits where it was); with nothing in
    /// view waiting, the coarsest level with any.
    fn next_rect_of(queues: &mut [VecDeque<Rect>], view: Option<Rect>) -> Option<(usize, Rect)> {
        if let Some(v) = view {
            for q in (0..queues.len()).rev() {
                let Some(i) = queues[q].iter().position(|r| !r.intersect(v).is_empty()) else {
                    continue;
                };
                let r = queues[q].remove(i).expect("the rect found");
                let inside = r.intersect(v);
                for piece in r.minus(v) {
                    queues[q].push_back(piece);
                }
                return Some((q, inside));
            }
        }
        let q = (0..queues.len()).rev().find(|&l| !queues[l].is_empty())?;
        queues[q].pop_front().map(|r| (q, r))
    }

    /// Samples still to take, over every rect waiting and every level it has yet to pass.
    pub fn remaining(&self) -> usize {
        let at = |r: &Rect, l: u32| {
            let t = r.at_level(l);
            (t.w as usize) * (t.h as usize)
        };
        let mut n = 0usize;
        for (q, rects) in self.queues.iter().enumerate() {
            for r in rects {
                n += (0..=q as u32).map(|l| at(r, l)).sum::<usize>();
            }
        }
        if let Some((q, r0, r)) = self.front {
            n += (0..q).map(|l| at(&r0, l)).sum::<usize>();
            n += (r.w as usize) * (r.h as usize)
                - ((self.row as usize) * (r.w as usize) + self.col as usize);
        }
        n
    }

    /// **Build until `stop()` says so or nothing is left.** `sample(lat, lon, footprint_m)` is
    /// the one surface rule, asked over the footprint of the texel being sampled; `stop` is
    /// polled every [`BUILD_CHUNK`] samples. Returns the texels completed, of any level. Before
    /// it returns, every ancestor of every texel written is re-coarsened.
    pub fn advance(
        &mut self,
        sample: impl Fn(f64, f64, f64) -> Sample,
        stop: impl FnMut() -> bool,
    ) -> usize {
        self.advance_pieces(|p| sample(p.lat, p.lon, p.footprint_m), |_, _| true, stop)
    }

    /// **The pieces the build will sample next, in order**, `n` at most: the level and the
    /// piece's texels at that level, the one in hand first. For a caller that prepares
    /// something a piece at a time ahead of the sampling (the rings' answer from the device,
    /// docs/74 §10). It is the order [`advance_pieces`](Self::advance_pieces) takes while
    /// nothing more is enqueued and the view stands.
    pub fn upcoming(&self, n: usize) -> Vec<(u32, Rect)> {
        let mut out = Vec::with_capacity(n);
        if let Some((q, _, rect)) = self.front {
            out.push((q, rect));
        }
        let mut queues = self.queues.clone();
        // A piece in hand waits one level finer when it is done, as every piece does.
        if let Some((q, r0, _)) = self.front {
            if q > 0 {
                queues[q as usize - 1].push_back(r0);
            }
        }
        while out.len() < n {
            let Some((q, r0, rect)) = Self::take_piece(&mut queues, self.view, self.pyramid.window)
            else {
                break;
            };
            out.push((q, rect));
            if q > 0 {
                queues[q as usize - 1].push_back(r0);
            }
        }
        out
    }

    /// The next piece of work off `queues`: the level, the rect as queued and its texels at
    /// that level. The ground in view first, the coarsest level with ground waiting first,
    /// and a rect of more than [`PIECE_TEXELS`] halved until it is not.
    fn take_piece(
        queues: &mut [VecDeque<Rect>],
        view: Option<Rect>,
        window: Window,
    ) -> Option<(u32, Rect, Rect)> {
        loop {
            let (q, r0) = Self::next_rect_of(queues, view)?;
            let lw = window.at_level(q as u32);
            let rect = r0.at_level(q as u32).clip(lw.w, lw.h);
            // ★ A piece is bounded (docs/46 row 104): it arrives whole, so its upload and
            // re-coarsening land in one frame. A whole window's level in one piece was
            // 30–44 ms of upload in a single frame of the browser descent. Halved along
            // its longer side, on a boundary every coarser level shares, until it fits.
            if u64::from(rect.w) * u64::from(rect.h) > PIECE_TEXELS {
                let step = 2u32 << q;
                let (a, b) = if r0.w >= r0.h {
                    let cut = ((r0.x + r0.w / 2) / step * step).max(r0.x + 1);
                    (
                        Rect {
                            w: cut - r0.x,
                            ..r0
                        },
                        Rect {
                            x: cut,
                            w: r0.x + r0.w - cut,
                            ..r0
                        },
                    )
                } else {
                    let cut = ((r0.y + r0.h / 2) / step * step).max(r0.y + 1);
                    (
                        Rect {
                            h: cut - r0.y,
                            ..r0
                        },
                        Rect {
                            y: cut,
                            h: r0.y + r0.h - cut,
                            ..r0
                        },
                    )
                };
                if !a.is_empty() && !b.is_empty() {
                    queues[q].push_front(b);
                    queues[q].push_front(a);
                    continue;
                }
            }
            return Some((q as u32, r0, rect));
        }
    }

    /// [`advance`](Self::advance) a piece at a time: `sample` is told which piece a sample
    /// belongs to and where in it, and `ready(level, piece)` is asked before a piece's first
    /// sample; a piece that is not ready stays in hand and the build stops there.
    pub fn advance_pieces(
        &mut self,
        sample: impl Fn(Probe) -> Sample,
        mut ready: impl FnMut(u32, Rect) -> bool,
        mut stop: impl FnMut() -> bool,
    ) -> usize {
        self.advance_core(
            sample,
            |l, r| ready(l, r).then_some(0),
            false,
            |look| {
                if stop() {
                    0
                } else {
                    Self::fixed_chunk(look.class)
                }
            },
        )
    }

    /// The samples between two looks at the clock where they are counted, not timed: a
    /// coarse level's sample is a mean over its footprint (sixteen taps of a ring, a wider
    /// answer of the height field), tens of times a fine one. A chunk of 256 of them ran
    /// 3 ms past a 3 ms slice (the slice gate, 2026-12-22).
    fn fixed_chunk(class: usize) -> usize {
        (BUILD_CHUNK >> (2 * class.min(2))).max(FIRST_TIMED)
    }

    /// [`advance_pieces`](Self::advance_pieces) with the clock looked at by MEASURED
    /// cost (docs/74 §10). `ready` says which kind of sample a piece's are (`None`: not
    /// ready); `pace` is asked at each look how many samples to take before the next, and
    /// is told how many were taken since the last and of what kind, so it can time them:
    /// zero stops the build. It is asked before a piece's first sample and after its last,
    /// so no span it times mixes two kinds. ([`pace_by_cost`] is the rule.)
    pub fn advance_pieces_timed(
        &mut self,
        sample: impl Fn(Probe) -> Sample,
        ready: impl FnMut(u32, Rect) -> Option<usize>,
        pace: impl FnMut(Look) -> usize,
    ) -> usize {
        self.advance_core(sample, ready, true, pace)
    }

    fn advance_core(
        &mut self,
        sample: impl Fn(Probe) -> Sample,
        mut ready: impl FnMut(u32, Rect) -> Option<usize>,
        timed: bool,
        mut pace: impl FnMut(Look) -> usize,
    ) -> usize {
        let window = self.pyramid.window;
        let mut done = 0usize;
        // The samples since the last look at the clock, and how many may be taken before
        // the next.
        let mut samples = 0usize;
        let mut chunk = 0usize;
        let mut first = true;
        // The class of the samples counted in `samples`.
        let mut counted_class = 0usize;
        'rects: loop {
            if self.front.is_none() {
                let Some(piece) = Self::take_piece(&mut self.queues, self.view, window) else {
                    break;
                };
                self.front = Some(piece);
            }
            let (q, r0, rect) = self.front.expect("a rect in hand");
            let class = (q as usize).min(COST_CLASSES - 1);
            let starting = self.row == 0 && self.col == 0 && self.north_filled == 0;
            if starting {
                // The last piece's samples are timed as its own kind before this one's.
                if timed && samples > 0 {
                    let look = Look {
                        first: false,
                        kind: self.front_kind,
                        class: counted_class,
                        since: samples,
                    };
                    samples = 0;
                    if pace(look) == 0 {
                        break;
                    }
                }
                match ready(q, rect) {
                    Some(kind) => self.front_kind = kind,
                    None => break,
                }
            }
            if !timed {
                chunk = Self::fixed_chunk(class);
            } else if starting || first {
                chunk = pace(Look {
                    first,
                    kind: self.front_kind,
                    class,
                    since: 0,
                });
                samples = 0;
                if chunk == 0 {
                    break;
                }
            }
            first = false;
            counted_class = class;
            let lw = window.at_level(q);
            let foot = lw.texel_m(self.radius_m, 0)[1];
            let width = rect.w as usize;
            if self.row == 0 && self.col == 0 && self.north_filled < width + 1 {
                // ★ Against the deadline, like every other sample. This row was sampled whole, with
                // no look at the clock: for a tile's rect, 300 samples; for a rect the width of the
                // window — a coarser ring's, docs/46 row 97 — 1,537, three milliseconds past
                // whatever the slice had left (measured 2026-11-08: a 4.6 ms frame on a 3 ms slice,
                // the deadline at +2.2 and sampling stopped at +4.1).
                if self.north_filled == 0 {
                    self.north = vec![0.0; width + 1];
                }
                let y = rect.y as i64 - 1;
                while self.north_filled < width + 1 {
                    if samples >= chunk {
                        chunk = pace(Look {
                            first: false,
                            kind: self.front_kind,
                            class,
                            since: samples,
                        });
                        samples = 0;
                        if chunk == 0 {
                            break 'rects;
                        }
                    }
                    let k = self.north_filled;
                    let (la, lo) = lw.centre_i(rect.x as i64 + k as i64, y);
                    self.north[k] = sample(Probe {
                        lat: la,
                        lon: lo,
                        footprint_m: foot,
                        level: q,
                        piece: rect,
                        index: k,
                    })
                    .height_m;
                    samples += 1;
                    self.north_filled += 1;
                }
                self.cur = vec![0.0; width + 1];
            }
            self.dirty_level = q;
            while self.row < rect.h {
                let y = rect.y + self.row;
                let size = lw.texel_m(self.radius_m, y);
                while self.col < rect.w {
                    if samples >= chunk {
                        chunk = pace(Look {
                            first: false,
                            kind: self.front_kind,
                            class,
                            since: samples,
                        });
                        samples = 0;
                        if chunk == 0 {
                            break 'rects;
                        }
                    }
                    let x = rect.x + self.col;
                    let c = self.col as usize;
                    let (la, lo) = lw.centre(x, y);
                    let at = (self.row as usize + 1) * (width + 1) + c;
                    let s = sample(Probe {
                        lat: la,
                        lon: lo,
                        footprint_m: foot,
                        level: q,
                        piece: rect,
                        index: at,
                    });
                    samples += 1;
                    self.cur[c] = s.height_m;
                    let lev = &mut self.pyramid.levels[q as usize];
                    let i = lev.idx(x, y);
                    lev.albedo[i] = s.albedo;
                    lev.material[i] = s.material;
                    lev.slope_var[i] = s.slope_var;
                    if let Some(c) = &s.cover {
                        lev.set_cover(i, c);
                    }
                    // The texel west of this one now has its east neighbour: finish its gradient.
                    if c > 0 {
                        Self::finish(lev, &self.cur, &self.north, x - 1, y, c - 1, size);
                        // ★ It changed NOW, so its ancestors are owed now: when the slice
                        // before stopped between the two, they were coarsened from the gradient
                        // it had then (docs/46 row 99).
                        self.dirty = self.dirty.union(Rect {
                            x: x - 1,
                            y,
                            w: 1,
                            h: 1,
                        });
                    }
                    self.col += 1;
                    if self.col == rect.w {
                        // One more height to the east, beyond the rect, for the last texel.
                        let (la, lo) = lw.centre_i(x as i64 + 1, y as i64);
                        let east = sample(Probe {
                            lat: la,
                            lon: lo,
                            footprint_m: foot,
                            level: q,
                            piece: rect,
                            index: at + 1,
                        })
                        .height_m;
                        samples += 1;
                        self.cur[c + 1] = east;
                        Self::finish(lev, &self.cur, &self.north, x, y, c, size);
                    }
                    done += 1;
                    self.dirty = self.dirty.union(Rect { x, y, w: 1, h: 1 });
                }
                std::mem::swap(&mut self.north, &mut self.cur);
                self.row += 1;
                self.col = 0;
            }
            // The rect is complete at this level: its ancestors now, so the next rect's region
            // is its own and a slice that finishes one tile and starts another does not report
            // (and upload) the box around both. Then it waits one level finer.
            self.recoarsen();
            self.front = None;
            if q > 0 {
                self.queues[q as usize - 1].push_back(r0);
            }
            self.row = 0;
            self.col = 0;
            self.north.clear();
            self.north_filled = 0;
        }
        // ★ A rect still in hand is NOT re-coarsened or handed out (docs/46 row 104): its
        // level arrives whole, when its last row is sampled. Done at the end of every slice,
        // the rows finished so far showed in the level being drawn as stripes across the piece.
        if self.front.is_none() {
            self.recoarsen();
        }
        // What may be looked at, block by block: one level above the coarsest with ground of
        // the block still waiting, and never coarser than it was. Only ground that HAS been
        // asked for: a block nothing has been asked of yet (its tiles still landing) has no
        // level finer than the one it opened at.
        self.lower_floors();
        done
    }

    /// The gradient of texel `(x, y)` from the heights of its row and the row north of it.
    #[inline]
    fn finish(
        l0: &mut Level,
        cur: &[f64],
        north: &[f64],
        x: u32,
        y: u32,
        c: usize,
        size: [f64; 2],
    ) {
        let i = l0.idx(x, y);
        let east = (cur[c + 1] - cur[c]) / size[0];
        let up = (north[c] - cur[c]) / size[1];
        l0.mean_slope[i] = [east as f32, up as f32];
    }

    /// Re-coarsen the ancestors of every texel written since the last time, and record the
    /// regions changed.
    fn recoarsen(&mut self) {
        if self.dirty.is_empty() {
            return;
        }
        let window = self.pyramid.window;
        let mut r = self.dirty;
        self.touched.push((self.dirty_level, r));
        self.sampled.push((self.dirty_level, r));
        for l in self.dirty_level + 1..window.levels() {
            let coarse_w = window.at_level(l);
            r = r.parent().clip(coarse_w.w, coarse_w.h);
            if r.is_empty() {
                break;
            }
            let fine_w = window.at_level(l - 1);
            let (below, above) = self.pyramid.levels.split_at_mut(l as usize);
            let (fine, coarse) = (&below[(l - 1) as usize], &mut above[0]);
            for y in r.y..r.y + r.h {
                for x in r.x..r.x + r.w {
                    Pyramid::coarsen_one(fine, &fine_w, self.radius_m, x, y, coarse);
                }
            }
            self.touched.push((l, r));
        }
        self.dirty = Rect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
    }

    /// The regions SAMPLED since the last call, `(level, rect of that level)`, and forget them:
    /// the ground a window being made ready must ask about again (docs/46 row 104).
    pub fn take_sampled(&mut self) -> Vec<(u32, Rect)> {
        std::mem::take(&mut self.sampled)
    }

    /// The regions changed since the last call, `(level, rect)`, finest first, and forget them. A
    /// level may appear more than once — one region per rect worked on — and they are not united,
    /// because the box around two distant tiles is most of the window.
    pub fn take_touched(&mut self) -> Vec<(u32, Rect)> {
        let mut out: Vec<(u32, Rect)> = self.touched.drain(..).collect();
        out.sort_by_key(|(l, _)| *l);
        out
    }
}

/// How the shader reads a texel: the albedo encoded as 8-bit sRGB (so the darks keep their steps and
/// the GPU filters in linear light), and the RMS slope angle in the alpha channel as a fraction of
/// the vertical — `sigma / (π/2)`, the largest value a slope angle can take.
pub const SIGMA_FULL_SCALE: f32 = std::f32::consts::FRAC_PI_2;

/// Linear reflectance → the 8-bit sRGB code the texture holds. The standard transfer, rounded to
/// nearest so the encoded mean is unbiased (the lesson of `texture::build_mips`, docs/46 row 90).
///
/// **This is the definition**; [`srgb8`] is the same function evaluated without the power, and is
/// pinned to this one over every `f32` in `[0, 1]`.
pub fn srgb8_reference(linear: f32) -> u8 {
    let x = if linear.is_finite() {
        linear.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let s = if x <= 0.003_130_8 {
        12.92 * x
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

/// For each code `c` in `1..=255`, the smallest `f32` in `[0, 1]` that [`srgb8_reference`]
/// encodes as `c` or more (index 0 is unused and 0.0). Found by bisection on the bit pattern of
/// the reference itself — on THIS platform's `powf` — so the table cannot disagree with it
/// wherever the reference is monotone, which the exhaustive test establishes.
fn srgb8_thresholds() -> &'static [f32; 256] {
    static T: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut t = [0.0f32; 256];
        let one = 1.0f32.to_bits();
        for (c, slot) in t.iter_mut().enumerate().skip(1) {
            // Non-negative floats order as their bit patterns do.
            let (mut lo, mut hi) = (0u32, one); // reference(lo) < c <= reference(hi)
            while hi - lo > 1 {
                let mid = lo + (hi - lo) / 2;
                if srgb8_reference(f32::from_bits(mid)) as usize >= c {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            *slot = f32::from_bits(hi);
        }
        t
    })
}

/// [`srgb8_reference`] without the power: the code is the number of thresholds at or below the
/// value, found in eight comparisons. Opening a patch window encodes every texel of every level
/// — 6.3 M channels for 7 km of Kamchatka — and with `powf` per channel that was a 0.8 s frame
/// each time the window moved (9.4 s of a 72 s descent from space in the browser, 2026-12-21,
/// docs/46 row 99). Bit-identical to the reference
/// (`the_table_encodes_exactly_what_the_power_does`).
pub fn srgb8(linear: f32) -> u8 {
    let x = if linear.is_finite() {
        linear.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let t = srgb8_thresholds();
    // The largest c with t[c] <= x; t[1..] is non-decreasing.
    let (mut lo, mut hi) = (0usize, 256usize); // answer in [lo, hi)
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if t[mid] <= x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo as u8
}

/// The 8-bit sRGB code → linear reflectance; the GPU's own decode, for tests to read a texel back.
pub fn srgb8_to_linear(code: u8) -> f32 {
    let s = code as f32 / 255.0;
    if s <= 0.040_45 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// A level as the RGBA8 texels an `Rgba8UnormSrgb` texture takes: sRGB albedo, alpha = sigma over
/// its full scale.
pub fn encode_rgba_srgb(level: &Level) -> Vec<u8> {
    encode_rgba_srgb_rect(level, level_rect(level))
}

/// The whole of a level as a rect.
pub fn level_rect(level: &Level) -> Rect {
    Rect {
        x: 0,
        y: 0,
        w: level.w,
        h: level.h,
    }
}

/// [`encode_rgba_srgb`] over one rect of the level, rows packed.
pub fn encode_rgba_srgb_rect(level: &Level, r: Rect) -> Vec<u8> {
    let mut out = Vec::with_capacity((r.w as usize) * (r.h as usize) * 4);
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            let i = level.idx(x, y);
            let a = level.albedo[i];
            out.push(srgb8(a[0]));
            out.push(srgb8(a[1]));
            out.push(srgb8(a[2]));
            let s = (level.sigma_rad(i) / SIGMA_FULL_SCALE * 255.0).round();
            out.push(s.clamp(0.0, 255.0) as u8);
        }
    }
    out
}

/// An `f32` as the IEEE 754 half-precision bits an `Rg16Float` texture takes — round to nearest,
/// with the overflow to infinity and the subnormals handled, because the tangent of a slope is a
/// small signed number and a half carries eleven significant bits of it (a slope of 0.1 to 1e-4).
/// WebGPU has no 16-bit normalised formats in its core, which is why the slope travels as a half.
pub fn f16_bits(x: f32) -> u16 {
    let x = if x.is_finite() { x } else { 0.0 };
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let mant = bits & 0x7f_ffff;
    if exp == 0 {
        return sign; // an f32 subnormal is zero in a half
    }
    let e = exp - 127 + 15;
    if e >= 31 {
        return sign | 0x7c00; // too large: infinity
    }
    if e <= 0 {
        if e < -10 {
            return sign; // too small for a half subnormal
        }
        // A half subnormal: the implicit one restored, shifted into place, rounded.
        let m = (mant | 0x80_0000) >> (1 - e);
        let round = (m >> 13) + ((m >> 12) & 1);
        return sign | round as u16;
    }
    let half = ((e as u32) << 10) | (mant >> 13);
    // Round to nearest (ties up), carrying into the exponent if the mantissa overflows.
    let round = (mant >> 12) & 1;
    sign | (half + round) as u16
}

/// The half-precision bits back to an `f32` — the GPU's own decode, for tests to read a texel back.
pub fn f16_to_f32(h: u16) -> f32 {
    let sign = ((h & 0x8000) as u32) << 16;
    let exp = ((h >> 10) & 0x1f) as u32;
    let mant = (h & 0x3ff) as u32;
    let bits = if exp == 0 {
        if mant == 0 {
            sign
        } else {
            // Subnormal: normalise.
            let mut e = 127 - 15 + 1;
            let mut m = mant;
            while m & 0x400 == 0 {
                m <<= 1;
                e -= 1;
            }
            sign | ((e as u32) << 23) | ((m & 0x3ff) << 13)
        }
    } else if exp == 31 {
        sign | 0x7f80_0000 | (mant << 13)
    } else {
        sign | ((exp + 127 - 15) << 23) | (mant << 13)
    };
    f32::from_bits(bits)
}

/// A level's mean gradient `(east, north)` as the two half-float texels an `Rg16Float` texture
/// takes, little-endian. Stored as the tangent itself: no scale, no clamp beyond a half's range.
pub fn encode_slope(level: &Level) -> Vec<u8> {
    encode_slope_rect(level, level_rect(level))
}

/// [`encode_slope`] over one rect of the level, rows packed.
pub fn encode_slope_rect(level: &Level, r: Rect) -> Vec<u8> {
    let mut out = Vec::with_capacity((r.w as usize) * (r.h as usize) * 4);
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            let s = level.mean_slope[level.idx(x, y)];
            for v in s {
                out.extend_from_slice(&f16_bits(v).to_le_bytes());
            }
        }
    }
    out
}

/// A level's materials as the single-byte texels an `R8Uint` texture takes. The catalogue has a few
/// dozen materials; an index past 255 would be a catalogue of a different shape, and is reported
/// rather than wrapped.
pub fn encode_material(level: &Level) -> Vec<u8> {
    encode_material_rect(level, level_rect(level))
}

/// [`encode_material`] over one rect of the level, rows packed.
pub fn encode_material_rect(level: &Level, r: Rect) -> Vec<u8> {
    let mut out = Vec::with_capacity((r.w as usize) * (r.h as usize));
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            let m = level.material[level.idx(x, y)];
            out.push(u8::try_from(m).expect("a material index that fits the R8 texture"));
        }
    }
    out
}

/// One layer of the cover's means over one rect of the level, rows packed, as the device's
/// half floats: the one place they are rounded (one part in 2,048 of a value).
pub fn encode_cover_rect(level: &Level, r: Rect, layer: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity((r.w as usize) * (r.h as usize) * 8);
    for y in r.y..r.y + r.h {
        let i = level.idx(r.x, y);
        for t in &level.cover[layer][i..i + r.w as usize] {
            out.extend_from_slice(bytemuck::bytes_of(&t.map(f16_bits)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hand-made case for the area mean a gate holds a coarser far field to. Four rows
    /// and four columns under two and two: the two rows under a coarse one are the band
    /// from the pole to 45 degrees (area as 1 - sin 45) and from 45 degrees to the equator
    /// (as sin 45). Then three columns under two: the middle one is shared half and half.
    #[test]
    fn the_area_mean_under_a_coarser_texel_is_the_hand_made_one() {
        let s45 = std::f64::consts::FRAC_1_SQRT_2;
        #[rustfmt::skip]
        let v = [
            1.0, 3.0, 0.0, 0.0,
            5.0, 7.0, 0.0, 0.0,
            0.0, 0.0, 2.0, 2.0,
            0.0, 0.0, 6.0, 10.0,
        ];
        let m = mean_under((4, 4), &v, (2, 2));
        let north_west = (2.0 * (1.0 - s45) + 6.0 * s45) / 1.0;
        let south_east = 2.0 * s45 + 8.0 * (1.0 - s45);
        assert!(
            (m[0] - north_west).abs() < 1e-12,
            "{} against {north_west}",
            m[0]
        );
        assert!(
            (m[3] - south_east).abs() < 1e-12,
            "{} against {south_east}",
            m[3]
        );
        assert_eq!((m[1], m[2]), (0.0, 0.0));
        let m = mean_under((3, 1), &[1.0, 4.0, 10.0], (2, 1));
        assert!(
            (m[0] - 2.0).abs() < 1e-12 && (m[1] - 8.0).abs() < 1e-12,
            "{m:?}"
        );
    }

    /// The texel standing for a coarser one stands for one of those beneath it at every
    /// finer level, lies under it, and no two of a level share one: on an uneven grid too.
    #[test]
    fn the_texel_standing_for_a_coarser_one_is_under_it_and_is_no_other_texels() {
        for base in [(1890u32, 945u32), (2048, 1024), (64, 32)] {
            let window = Window::globe(base.0, base.1);
            let sizes: Vec<(u32, u32)> = (0..window.levels())
                .map(|l| {
                    let at = window.at_level(l);
                    (at.w, at.h)
                })
                .collect();
            let mut taken = std::collections::HashSet::new();
            for k in (0..sizes.len() as u32).rev() {
                let before = taken.clone();
                let mut this = std::collections::HashSet::new();
                for y in 0..sizes[k as usize].1 {
                    for x in 0..sizes[k as usize].0 {
                        let (fx, fy) = stands_for(&sizes, k, x, y);
                        // Under it: inside its span of the finest level.
                        let span = |v: u32, coarse: u32, fine: u32| {
                            let lo = v as f64 * fine as f64 / coarse as f64;
                            let hi = (v + 1) as f64 * fine as f64 / coarse as f64;
                            (lo.floor() as u32, hi.ceil() as u32)
                        };
                        let (x0, x1) = span(x, sizes[k as usize].0, base.0);
                        let (y0, y1) = span(y, sizes[k as usize].1, base.1);
                        assert!(
                            (x0..x1).contains(&fx) && (y0..y1).contains(&fy),
                            "level {k} ({x}, {y}) of {base:?}"
                        );
                        assert!(this.insert((fx, fy)), "two texels of level {k} share one");
                        taken.insert((fx, fy));
                    }
                }
                // Every texel that stood for a coarser one stands for one here.
                assert!(
                    before.iter().all(|t| this.contains(t)),
                    "a texel taken for a coarser level stands for none of level {k} on {base:?}"
                );
            }
            assert_eq!(
                taken.len(),
                (base.0 * base.1) as usize,
                "every texel once on {base:?}"
            );
        }
    }

    /// ★ **The coarsest texel's cover is the mean of the finest texels, not of rounded
    /// levels** (docs/46 row 118): on a grid that halves unevenly, every level reduced from
    /// the one beneath, the single coarsest texel against the mean of the finest by area on
    /// the sphere, to what an `f32` sum holds. (Held as half floats the levels were each
    /// rounded again: up to one part in 4,096 a level.) And what the device is given is that
    /// value rounded once.
    #[test]
    fn the_coarsest_cover_is_the_mean_of_the_finest() {
        let window = Window::globe(96, 45);
        let mut levels = vec![Level::blank(96, 45)];
        let value = |x: u32, y: u32, k: usize| {
            let h = (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503) ^ (k as u32 * 977))
                .wrapping_mul(2_246_822_519);
            (h >> 8) as f32 / (1u32 << 24) as f32
        };
        for y in 0..45 {
            for x in 0..96 {
                let mut c = [[0.0f32; 4]; COVER_LAYERS];
                for (l, layer) in c.iter_mut().enumerate() {
                    for (ch, v) in layer.iter_mut().enumerate() {
                        *v = value(x, y, l * 4 + ch);
                    }
                }
                let i = levels[0].idx(x, y);
                levels[0].set_cover(i, &c);
            }
        }
        for l in 1..window.levels {
            let lw = window.at_level(l);
            let mut out = Level::blank(lw.w, lw.h);
            let fine_w = window.at_level(l - 1);
            for y in 0..lw.h {
                for x in 0..lw.w {
                    Pyramid::coarsen_one(&levels[l as usize - 1], &fine_w, 1.0, x, y, &mut out);
                }
            }
            levels.push(out);
        }
        let top = levels.last().expect("levels");
        assert_eq!((top.w, top.h), (3, 1), "the coarsest level of 96 by 45");
        // The whole body's mean from the coarsest row, by its texels' areas (equal: thirds).
        let mut worst = 0.0f64;
        for k in 0..16 {
            let got: f64 = (0..3)
                .map(|x| f64::from(top.cover_at(x)[k / 4][k % 4]))
                .sum::<f64>()
                / 3.0;
            let (mut sum, mut area) = (0.0f64, 0.0f64);
            for y in 0..45u32 {
                let band = |r: u32| (90.0 - f64::from(r) * 4.0).to_radians().sin();
                let a = band(y) - band(y + 1);
                for x in 0..96u32 {
                    sum += f64::from(value(x, y, k)) * a;
                    area += a;
                }
            }
            worst = worst.max((got - sum / area).abs());
        }
        println!("the coarsest level's mean is from the finest's by {worst:e}");
        assert!(
            worst < 2e-6,
            "the coarsest level is {worst:e} from the mean of the finest"
        );
        // To the device: rounded once.
        let bytes = encode_cover_rect(
            top,
            Rect {
                x: 0,
                y: 0,
                w: 3,
                h: 1,
            },
            2,
        );
        let halves: &[u16] = bytemuck::cast_slice(&bytes);
        for x in 0..3 {
            for c in 0..4 {
                let (held, sent) = (top.cover_at(x)[2][c], f16_to_f32(halves[x * 4 + c]));
                assert!(
                    (held - sent).abs() <= held.abs() / 2048.0,
                    "the device is given {sent} for {held}"
                );
            }
        }
    }

    fn mats() -> Vec<Material> {
        crate::materials::load()
    }

    const R: f64 = 6.371e6;

    /// A surface rule that does not look at the footprint it is asked over.
    fn at3(f: impl Fn(f64, f64) -> Sample) -> impl Fn(f64, f64, f64) -> Sample {
        move |la, lo, _| f(la, lo)
    }

    /// A base grid with 4.9 km texels (the shipped grid is 19.5 km; this one keeps test windows
    /// small), subdivided eight times to ~600 m texels: four levels.
    fn colorado_window() -> Window {
        Window::covering(
            BaseGrid { w: 8192, h: 4096 },
            39.98,
            40.02,
            -106.02,
            -105.98,
            700.0,
            R,
            1 << 16,
        )
    }

    /// Synthetic ground about (40 N, 106 W), in local metres: structure at several scales, curvature
    /// on both axes so quadrant means differ, and a kind boundary that wanders — the fixture
    /// `appearance::tests::refining_the_footprint_does_not_change_the_answer` uses, placed on the
    /// sphere. Kind 0 is a pure material, kind 1 a declared MIXTURE, so the expansion of kinds into
    /// materials is exercised rather than trivially the identity.
    fn ground(lat: f64, lon: f64) -> (f64, usize) {
        let x = R * (lon + 106.0).to_radians() * 40.0f64.to_radians().cos();
        let y = R * (lat - 40.0).to_radians();
        // The finest structure has a 190 m period against a 20 m probe step: resolved, not
        // aliased. The integral's own precondition is that the step is the DATA's resolution, so a
        // fixture with structure below the step would be testing the aliasing, not the pyramid.
        let h = 0.30 * x
            + 0.0015 * x * x / 1000.0
            + 0.0010 * y * y / 1000.0
            + 12.0 * (x / 90.0).sin()
            + 0.8 * (x / 30.0).sin() * (y / 30.0).cos();
        let kind = if y + 400.0 * (x / 900.0).sin() > 0.0 {
            0
        } else {
            1
        };
        (h, kind)
    }

    fn kinds(mats: &[Material]) -> Vec<Vec<(usize, f32)>> {
        let granite = crate::materials::index_of(mats, "granite");
        let sand = crate::materials::index_of(mats, "sand");
        let dirt = crate::materials::index_of(mats, "dirt");
        vec![vec![(granite, 1.0)], vec![(sand, 0.6), (dirt, 0.4)]]
    }

    fn point_of<'a>(
        kinds: &'a Kinds,
        mats: &'a [Material],
    ) -> impl Fn(f64, f64) -> ([f32; 3], u16) + 'a {
        move |lat, lon| {
            let (_, k) = ground(lat, lon);
            (
                crate::materials::aggregate_albedo(&kinds[k], mats),
                crate::terra::globe_mesh::dominant_constituent(&kinds[k]).unwrap_or(0) as u16,
            )
        }
    }

    /// **Every level of a window is the same ground**: the same west and north edges, texels that
    /// are whole multiples, and — for a window of fewer than [`PATCH_LEVELS`] levels — a coarsest
    /// level whose texels are the base grid's own.
    #[test]
    fn every_level_of_a_window_covers_the_same_ground() {
        let w = colorado_window();
        assert_eq!(
            w.sub, 8,
            "4.9 km texels at a 700 m target subdivide eight times"
        );
        assert_eq!(w.levels(), 4);
        assert_eq!(w.x0 % 8, 0);
        assert_eq!(w.y0 % 8, 0);
        assert_eq!(w.w % 8, 0);
        assert_eq!(w.h % 8, 0);
        for l in 0..w.levels() {
            let wl = w.at_level(l);
            assert!(
                (wl.west_deg() - w.west_deg()).abs() < 1e-12,
                "level {l} west edge"
            );
            assert!(
                (wl.north_deg() - w.north_deg()).abs() < 1e-12,
                "level {l} north edge"
            );
            assert_eq!(wl.w * (1 << l), w.w);
            assert_eq!(wl.h * (1 << l), w.h);
        }
        let top = w.at_level(w.levels() - 1);
        assert_eq!(top.sub, 1);
        let dpt = top.deg_per_texel();
        assert!((dpt[0] - 360.0 / 8192.0).abs() < 1e-12);
        assert!((dpt[1] - 180.0 / 4096.0).abs() < 1e-12);
        // And the box asked for is inside it.
        for (la, lo) in [(39.98, -106.02), (40.02, -105.98), (40.0, -106.0)] {
            assert!(w.contains(la, lo), "({la}, {lo}) is in the window");
        }
    }

    /// **The texel grid is anchored to the world, not to the window.** Two windows asked for about
    /// boxes a third of a texel apart land on the same grid: their texel centres coincide wherever
    /// they overlap, so a texel's footprint — and therefore its integral — is the same whichever
    /// window happens to hold it. This is the property the mesh never had.
    #[test]
    fn the_texel_grid_is_anchored_to_the_world() {
        let base = BaseGrid { w: 8192, h: 4096 };
        let a = Window::covering(base, 39.98, 40.02, -106.02, -105.98, 700.0, R, 1 << 16);
        let dpt = a.deg_per_texel();
        let (dlat, dlon) = (0.3 * dpt[1], 0.3 * dpt[0]);
        let b = Window::covering(
            base,
            39.98 + dlat,
            40.02 + dlat,
            -106.02 + dlon,
            -105.98 + dlon,
            700.0,
            R,
            1 << 16,
        );
        assert_eq!(a.sub, b.sub);
        // Edges differ by whole texels (multiples of the alignment, in fact).
        let dx = b.x0 - a.x0;
        let dy = b.y0 - a.y0;
        assert_eq!(dx % a.sub as i64, 0);
        assert_eq!(dy % a.sub as i64, 0);
        // A texel both windows hold has one centre.
        let (x, y) = (a.w / 2, a.h / 2);
        let (bx, by) = ((x as i64 - dx) as u32, (y as i64 - dy) as u32);
        assert!(bx < b.w && by < b.h, "the windows overlap at their middles");
        let ca = a.centre(x, y);
        let cb = b.centre(bx, by);
        assert!(
            (ca.0 - cb.0).abs() < 1e-12 && (ca.1 - cb.1).abs() < 1e-12,
            "{ca:?} vs {cb:?}"
        );
    }

    /// **A level is the integral of the level below it** (docs/63's convergence rule, the pyramid's
    /// form). Every coarser texel the pyramid holds — made by combining its four children — must
    /// equal the appearance integral asked DIRECTLY over that texel's footprint at the same data
    /// step: colour, mixture, mean gradient and variance. A pyramid that failed this would change the
    /// ground's colour with the altitude it is seen from, which is the tiering Robin described.
    #[test]
    fn a_level_is_the_integral_of_the_level_below() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = colorado_window();
        let step = 20.0;
        let p = Pyramid::integrated(
            w,
            R,
            &mats,
            &kinds,
            128,
            |_, _| step,
            |_| 0.0,
            ground,
            point_of(&kinds, &mats),
        );
        assert_eq!(p.levels.len() as u32, w.levels());
        let mut scratch = Moments::new();
        let mut checked = 0;
        for l in 1..w.levels() {
            let wl = w.at_level(l);
            let lev = &p.levels[l as usize];
            for y in 0..wl.h {
                for x in 0..wl.w {
                    let (lat, lon) = wl.centre(x, y);
                    let direct = integrate_rect_on_sphere(
                        &mut scratch,
                        crate::geo::dir_from_lat_lon(lat, lon),
                        R,
                        wl.texel_m(R, y),
                        step,
                        128,
                        &mats,
                        &kinds,
                        0.0,
                        ground,
                    );
                    let i = lev.idx(x, y);
                    for c in 0..3 {
                        assert!(
                            (lev.albedo[i][c] - direct.albedo[c]).abs() < 0.01,
                            "level {l} texel ({x},{y}) channel {c}: pyramid {} vs direct {}",
                            lev.albedo[i][c],
                            direct.albedo[c]
                        );
                    }
                    for k in 0..2 {
                        assert!(
                            (lev.mean_slope[i][k] as f64 - direct.mean_slope[k]).abs() < 2e-3,
                            "level {l} texel ({x},{y}) mean slope axis {k}: {} vs {}",
                            lev.mean_slope[i][k],
                            direct.mean_slope[k]
                        );
                    }
                    let rel = (lev.slope_var[i] as f64 - direct.slope_variance).abs()
                        / direct.slope_variance.max(1e-12);
                    assert!(
                        rel < 0.05,
                        "level {l} texel ({x},{y}) variance moved {:.1}%: {} vs {}",
                        rel * 100.0,
                        lev.slope_var[i],
                        direct.slope_variance
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked >= 1 + 4 + 16, "checked {checked} texels");
        // The mixture is exercised: somewhere a texel holds both kinds' materials.
        let l0 = &p.levels[0];
        let sand = crate::materials::index_of(&mats, "sand") as u16;
        let granite = crate::materials::index_of(&mats, "granite") as u16;
        assert!(
            l0.material.contains(&sand) && l0.material.contains(&granite),
            "both kinds lead somewhere in the window"
        );
    }

    /// **Below the data, a texel is its point sample** — the colour and material at its centre, no
    /// slope moments — exactly what `from_points` builds; the two constructors agree where the
    /// integral has nothing to say.
    #[test]
    fn below_the_data_a_texel_is_its_point_sample() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = colorado_window();
        let coarse_step = 1.0e5; // the data is coarser than every texel here
        let integrated = Pyramid::integrated(
            w,
            R,
            &mats,
            &kinds,
            16,
            |_, _| coarse_step,
            |_| 0.0,
            ground,
            point_of(&kinds, &mats),
        );
        let points = Pyramid::from_points(w, R, point_of(&kinds, &mats));
        for l in 0..w.levels() as usize {
            assert_eq!(
                integrated.levels[l], points.levels[l],
                "level {l} differs between the integrated and the point pyramid"
            );
        }
        assert!(
            integrated.levels[0].slope_var.iter().all(|&v| v == 0.0),
            "a point has seen no variation"
        );
    }

    /// **The season is the texel's own.** A kind with a deciduous constituent changes colour with
    /// `turned`; one without does not.
    #[test]
    fn the_season_turns_the_texels_that_have_one() {
        let mats = mats();
        let grass = crate::materials::index_of(&mats, "grass");
        let granite = crate::materials::index_of(&mats, "granite");
        assert_ne!(
            mats[grass].albedo_when_turned(1.0),
            mats[grass].albedo,
            "grass has a senescent state in the catalogue"
        );
        let kinds = vec![vec![(granite, 1.0f32)], vec![(grass, 1.0f32)]];
        let w = colorado_window();
        let build = |turned: f64| {
            Pyramid::integrated(
                w,
                R,
                &mats,
                &kinds,
                16,
                |_, _| 20.0,
                move |_| turned,
                ground,
                |lat, lon| {
                    let (_, k) = ground(lat, lon);
                    let m = kinds[k][0].0;
                    (mats[m].albedo_when_turned(turned), m as u16)
                },
            )
        };
        let (summer, autumn) = (build(0.0), build(1.0));
        let l0s = &summer.levels[0];
        let l0a = &autumn.levels[0];
        // A texel turns exactly when its MIXTURE holds grass — including a granite-led texel on
        // the boundary with a grass minority, which is why the dominant material cannot be the
        // test's criterion; the mixture is asked of the integral directly.
        let mut scratch = Moments::new();
        let (mut turned_n, mut same_n) = (0, 0);
        for y in 0..w.h {
            for x in 0..w.w {
                let (lat, lon) = w.centre(x, y);
                let a = integrate_rect_on_sphere(
                    &mut scratch,
                    crate::geo::dir_from_lat_lon(lat, lon),
                    R,
                    w.texel_m(R, y),
                    20.0,
                    16,
                    &mats,
                    &kinds,
                    0.0,
                    ground,
                );
                let has_grass = a.mix.iter().any(|&(m, f)| m == grass && f > 0.0);
                let i = l0s.idx(x, y);
                if has_grass {
                    assert_ne!(
                        l0s.albedo[i], l0a.albedo[i],
                        "texel {i} holds grass and did not turn"
                    );
                    turned_n += 1;
                } else {
                    assert_eq!(
                        l0s.albedo[i], l0a.albedo[i],
                        "texel {i} holds no grass and turned"
                    );
                    same_n += 1;
                }
            }
        }
        assert!(
            turned_n > 0 && same_n > 0,
            "both kinds present: {turned_n} / {same_n}"
        );
    }

    /// ★ **THE TABLE ENCODES EXACTLY WHAT THE POWER DOES** (docs/46 row 99). Around every one of the
    /// 255 code boundaries, 512 consecutive floats each side; a million values strode across the
    /// range; and the values that are not reflectances at all.
    #[test]
    fn the_table_encodes_exactly_what_the_power_does() {
        let t = srgb8_thresholds();
        for c in 1..256usize {
            assert!(t[c] >= t[c - 1], "thresholds are ordered at {c}");
            let b = t[c].to_bits();
            for bits in b.saturating_sub(512)..=(b + 512).min(1.0f32.to_bits()) {
                let x = f32::from_bits(bits);
                assert_eq!(
                    srgb8(x),
                    srgb8_reference(x),
                    "{x:e} near the boundary of {c}"
                );
            }
        }
        let one = 1.0f32.to_bits();
        let mut bits = 0u32;
        while bits <= one {
            let x = f32::from_bits(bits);
            assert_eq!(srgb8(x), srgb8_reference(x), "{x:e}");
            bits += 1021;
        }
        for x in [
            -1.0f32,
            -0.0,
            1.0,
            1.5,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ] {
            assert_eq!(srgb8(x), srgb8_reference(x), "{x}");
        }
    }

    /// The same, over EVERY `f32` in `[0, 1]` — 1,065,353,217 of them. `#[ignore]`: a minute.
    #[test]
    #[ignore]
    fn the_table_encodes_exactly_what_the_power_does_for_every_float() {
        let mut n = 0u64;
        for bits in 0..=1.0f32.to_bits() {
            let x = f32::from_bits(bits);
            assert_eq!(srgb8(x), srgb8_reference(x), "{x:e} ({bits:#x})");
            n += 1;
        }
        println!("{n} floats, every code equal");
    }

    /// **Encoding round-trips within one code.** sRGB keeps the dark channels: foliage's blue
    /// (0.037) comes back within 1% of itself, where 8-bit linear would have quantised it to 11%.
    #[test]
    fn the_encoding_round_trips_within_one_code() {
        for v in [0.0f32, 0.0031, 0.037, 0.095, 0.25, 0.52, 0.9, 1.0] {
            let back = srgb8_to_linear(srgb8(v));
            // One sRGB code is at most ~0.4% of full scale in the darks and ~0.5% relative above.
            assert!(
                (back - v).abs() <= 0.003 || (back - v).abs() / v.max(1e-6) <= 0.012,
                "{v} → {} → {back}",
                srgb8(v)
            );
        }
        assert!((srgb8_to_linear(srgb8(0.037)) - 0.037).abs() / 0.037 < 0.012);
        let mut lev = Level::blank(1, 1);
        lev.albedo[0] = [0.095, 0.137, 0.037];
        lev.slope_var[0] = (0.3f32).tan().powi(2);
        let bytes = encode_rgba_srgb(&lev);
        assert_eq!(bytes.len(), 4);
        let sigma_back = bytes[3] as f32 / 255.0 * SIGMA_FULL_SCALE;
        assert!((sigma_back - 0.3).abs() <= SIGMA_FULL_SCALE / 255.0 * 0.5 + 1e-6);
        lev.material[0] = 7;
        assert_eq!(encode_material(&lev), vec![7]);
        lev.mean_slope[0] = [0.25, -1.5];
        let s = encode_slope(&lev);
        assert_eq!(s.len(), 4);
        let back = |i: usize| f16_to_f32(u16::from_le_bytes([s[i], s[i + 1]]));
        assert_eq!(back(0), 0.25, "a power of two is exact in a half");
        assert_eq!(back(2), -1.5);
        // The half carries eleven significant bits: a slope of 0.1 to within 1e-4, 65,504 at most,
        // signed zero and the subnormals included.
        for v in [
            0.1f32, -0.037, 3.0e-3, 1.0e-5, 6.0e-8, 0.0, -0.0, 7.0e4, -1234.5,
        ] {
            let b = f16_to_f32(f16_bits(v));
            let tol = (v.abs() * 2.0f32.powi(-11)).max(6.0e-8);
            assert!(
                (b - v).abs() <= tol || (v.abs() > 65_504.0 && b.is_infinite()),
                "{v} → {:#06x} → {b}",
                f16_bits(v)
            );
        }
    }

    /// The globe's own window: the shipped raster as the finest of eleven levels over a 2 × 1 base,
    /// its finest texels the raster's own and its coarsest two texels for the planet.
    /// A far field whose samples are a formula of the place, so nothing here is typed.
    fn formula_pyramid(w: u32, h: u32) -> Pyramid {
        Pyramid::from_samples(Window::globe(w, h), 6_371_000.0, |lat, lon| {
            let (a, b) = (lat.to_radians(), lon.to_radians());
            Sample {
                cover: None,
                height_m: 900.0 * (3.0 * a).sin() * (5.0 * b).cos(),
                albedo: [
                    (0.4 + 0.3 * (7.0 * b).sin() * a.cos()) as f32,
                    (0.5 + 0.4 * (11.0 * a).cos()) as f32,
                    (0.3 + 0.2 * (13.0 * b + 2.0 * a).cos()) as f32,
                ],
                material: ((lat + 90.0) / 30.0) as u16 + ((lon + 180.0) / 90.0) as u16,
                slope_var: (0.01 * (1.0 + (9.0 * b).sin())) as f32,
            }
        })
    }

    /// ★ **EVERY COARSER FAR TEXEL IS THE MEAN OF THOSE BENEATH IT, BY THEIR AREA ON THE
    /// SPHERE** (docs/46 row 118; decided 2026-12-28 by the Claude on Robin's Mac): on a grid
    /// that halves evenly, on one that does not (Earth's coarsest cover level, 1890 by 945)
    /// and on one odd in one side only. A body's data comes on whatever grid it comes on;
    /// a far field that needed sides with a power of two in them had ONE level on that grid
    /// and nothing to read from orbit. A level is `max(1, side / 2)` texels a side, and a
    /// texel takes each texel beneath it by the share of the sphere they have in common:
    /// two or three a side where the halving is uneven, four in all where it is even.
    #[test]
    fn a_coarser_far_texel_is_the_mean_of_those_beneath_it_on_any_grid() {
        for (w, h) in [(256u32, 128u32), (1890, 945), (96, 45)] {
            let p = formula_pyramid(w, h);
            let levels = w.min(h).ilog2() + 1;
            assert_eq!(p.window.levels(), levels, "{w} by {h}: its levels");
            assert_eq!(p.levels.len() as u32, levels);
            let mut worst = 0.0f64;
            for l in 1..levels as usize {
                let (fine, out) = (&p.levels[l - 1], &p.levels[l]);
                assert_eq!(
                    (out.w, out.h),
                    ((fine.w / 2).max(1), (fine.h / 2).max(1)),
                    "{w} by {h}: level {l}'s size"
                );
                let lat = |row: f64, rows: u32| (90.0 - 180.0 * row / rows as f64).to_radians();
                for y in 0..out.h {
                    for x in 0..out.w {
                        let (mut sum, mut area) = ([0.0f64; 3], 0.0f64);
                        for fy in 0..fine.h {
                            // The band the two rows share, as area on the sphere.
                            let top = lat(f64::from(fy), fine.h).min(lat(f64::from(y), out.h));
                            let bottom =
                                lat(f64::from(fy + 1), fine.h).max(lat(f64::from(y + 1), out.h));
                            if top <= bottom {
                                continue;
                            }
                            let band = top.sin() - bottom.sin();
                            for fx in 0..fine.w {
                                // The columns' common span, in units of 1/(fine.w * out.w) of a turn.
                                let lo = (u64::from(fx) * u64::from(out.w))
                                    .max(u64::from(x) * u64::from(fine.w));
                                let hi = (u64::from(fx + 1) * u64::from(out.w))
                                    .min(u64::from(x + 1) * u64::from(fine.w));
                                if hi <= lo {
                                    continue;
                                }
                                let a = band * (hi - lo) as f64;
                                let c = fine.albedo[fine.idx(fx, fy)];
                                for k in 0..3 {
                                    sum[k] += a * f64::from(c[k]);
                                }
                                area += a;
                            }
                        }
                        let got = out.albedo[out.idx(x, y)];
                        for k in 0..3 {
                            worst = worst.max((f64::from(got[k]) - sum[k] / area).abs());
                        }
                    }
                }
            }
            println!("{w} by {h}: {levels} levels, a texel from the mean beneath it by at most {worst:.2e}");
            assert!(
                worst <= 2.0 * f64::from(f32::EPSILON),
                "{w} by {h}: {worst:e}"
            );
        }
    }

    /// The combining rule as it stood before a far field halved unevenly: four children,
    /// each by its row's area. Kept for the gate below alone.
    fn coarsen_as_it_stood(fine: &Level, fine_window: &Window, radius_m: f64) -> Level {
        let mut out = Level::blank(fine.w / 2, fine.h / 2);
        for y in 0..out.h {
            for x in 0..out.w {
                let area = |yy: u32| {
                    let t = fine_window.texel_m(radius_m, yy);
                    t[0] * t[1]
                };
                let (a_n, a_s) = (area(2 * y), area(2 * y + 1));
                let kids = [
                    (fine.idx(2 * x, 2 * y), a_n),
                    (fine.idx(2 * x + 1, 2 * y), a_n),
                    (fine.idx(2 * x, 2 * y + 1), a_s),
                    (fine.idx(2 * x + 1, 2 * y + 1), a_s),
                ];
                let total: f64 = kids.iter().map(|k| k.1).sum::<f64>().max(1e-300);
                let mut albedo = [0.0f64; 3];
                let mut moments = [([0.0f64; 2], 0.0f64, 0.0f64); 4];
                for (k, &(i, a)) in kids.iter().enumerate() {
                    let wgt = a / total;
                    let s = fine.mean_slope[i];
                    moments[k] = ([s[0] as f64, s[1] as f64], fine.slope_var[i] as f64, a);
                    for c in 0..3 {
                        albedo[c] += fine.albedo[i][c] as f64 * wgt;
                    }
                }
                let (mean, var) = combine_slopes(&moments);
                let mut vote: Vec<(u16, f64)> = Vec::with_capacity(4);
                for &(i, a) in &kids {
                    let wgt = a / total;
                    match vote.iter_mut().find(|(m, _)| *m == fine.material[i]) {
                        Some((_, acc)) => *acc += wgt,
                        None => vote.push((fine.material[i], wgt)),
                    }
                }
                let material = vote
                    .iter()
                    .min_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)))
                    .map_or(0, |&(m, _)| m);
                let o = out.idx(x, y);
                out.albedo[o] = [albedo[0] as f32, albedo[1] as f32, albedo[2] as f32];
                out.mean_slope[o] = [mean[0] as f32, mean[1] as f32];
                out.slope_var[o] = var as f32;
                out.material[o] = material;
            }
        }
        out
    }

    /// ★ **A FAR FIELD ON A GRID THAT HALVES EVENLY IS WHAT IT WAS, TEXEL FOR TEXEL**
    /// (docs/46 row 118): the Moon's whole height level is 1440 by 720, and every level it
    /// had (down to 90 by 45) is the bits the rule before uneven halving gave. What is new
    /// on such a grid is the levels BELOW the last even one (45 rows do not halve): the
    /// Moon's far field gains five coarser levels, and loses and changes none.
    #[test]
    fn a_far_field_on_a_grid_that_halves_evenly_is_what_it_was() {
        let p = formula_pyramid(1440, 720);
        assert_eq!(
            p.window.levels(),
            10,
            "five as before, and five below 90 by 45"
        );
        for l in 1..5usize {
            // The window of the level below, as it was named before.
            let below = Window {
                levels: 5 - (l as u32 - 1),
                ..p.window.at_level(l as u32 - 1)
            };
            let was = coarsen_as_it_stood(&p.levels[l - 1], &below, 6_371_000.0);
            assert!(was == p.levels[l], "level {l} is not the bits it was");
        }
    }

    #[test]
    fn the_globe_is_a_window_of_eleven_levels() {
        let w = Window::globe(2048, 1024);
        assert_eq!(w.sub, 1024);
        assert_eq!((w.base.w, w.base.h), (2, 1));
        assert_eq!(w.levels(), 11);
        let (lat, lon) = w.centre(0, 0);
        assert!((lat - (90.0 - 180.0 / 2048.0)).abs() < 1e-12);
        assert!((lon - (-180.0 + 360.0 / 4096.0)).abs() < 1e-12);
        assert!(w.contains(0.0, 179.9) && w.contains(-89.9, -179.9));
        let top = w.at_level(10);
        assert_eq!((top.w, top.h), (2, 1));
        // A patch window over the same raster at 30 m texels would need eleven levels to reach the
        // globe's grid; it has PATCH_LEVELS, its coarsest texel a whole power of two of the base
        // texel, and its edges lie on that coarsest texel's lines — not on base-texel lines, which
        // would make a 10 km box cost a 19.5 km window.
        let p = Window::covering(
            BaseGrid { w: 2048, h: 1024 },
            53.0,
            53.1,
            -9.5,
            -9.4,
            30.0,
            R,
            1 << 22,
        );
        assert_eq!(p.sub, 1024);
        assert_eq!(p.levels(), PATCH_LEVELS);
        let top = p.at_level(p.levels() - 1);
        assert_eq!(top.sub, 1024 >> (PATCH_LEVELS - 1));
        let grain = 1i64 << (PATCH_LEVELS - 1);
        assert_eq!(p.x0 % grain, 0);
        assert_eq!(p.y0 % grain, 0);
        assert_eq!(p.w as i64 % grain, 0);
        let dpt_p = top.deg_per_texel();
        let dpt_g = w.deg_per_texel();
        assert!((dpt_g[0] / dpt_p[0] - top.sub as f64).abs() < 1e-9);
        // The box asked for, 0.1° across, is held in a window not much larger than itself.
        let box_texels = (0.1 / p.deg_per_texel()[0]).ceil() as u32;
        assert!(
            p.w <= box_texels + 2 * grain as u32,
            "a {box_texels}-texel box cost a {}-texel window",
            p.w
        );
    }

    // ── The incremental builder (docs/46 row 95) ────────────────────────────────────────────────

    /// The fixture's analytic gradient, `(∂h/∂x east, ∂h/∂y north)` in its own local metres, at the
    /// point `(x, y)` — what a finite difference of [`ground`] must converge to.
    fn ground_gradient(x: f64, y: f64) -> (f64, f64) {
        let gx = 0.30
            + 0.003 * x / 1000.0
            + (12.0 / 90.0) * (x / 90.0).cos()
            + (0.8 / 30.0) * (x / 30.0).cos() * (y / 30.0).cos();
        let gy = 0.002 * y / 1000.0 - (0.8 / 30.0) * (x / 30.0).sin() * (y / 30.0).sin();
        (gx, gy)
    }

    /// The fixture's local metres of a point, the inverse of what [`ground`] does with lat/lon.
    fn local_xy(lat: f64, lon: f64) -> (f64, f64) {
        (
            R * (lon + 106.0).to_radians() * 40.0f64.to_radians().cos(),
            R * (lat - 40.0).to_radians(),
        )
    }

    /// A window over the fixture at the fixture's own data step (20 m): the finest texel IS the data,
    /// so one point per texel is the integral and the gradient is a difference of neighbours.
    fn data_step_window(lon_w: f64, lon_e: f64) -> Window {
        Window::covering(
            BaseGrid { w: 8192, h: 4096 },
            39.996,
            40.004,
            lon_w,
            lon_e,
            20.0,
            R,
            1 << 22,
        )
    }

    fn sample_of<'a>(kinds: &'a Kinds, mats: &'a [Material]) -> impl Fn(f64, f64) -> Sample + 'a {
        let point = point_of(kinds, mats);
        move |lat, lon| {
            let (h, _) = ground(lat, lon);
            let (albedo, material) = point(lat, lon);
            Sample {
                cover: None,
                height_m: h,
                albedo,
                material,
                slope_var: 0.0,
            }
        }
    }

    fn whole(w: &Window) -> Rect {
        Rect {
            x: 0,
            y: 0,
            w: w.w,
            h: w.h,
        }
    }

    /// ★ **The finest texel carries the gradient of the ground under it, and its coarser levels the
    /// variance of that gradient** — with no probe grid anywhere. At the data's step a texel is one
    /// point (`below_the_data_a_texel_is_its_point_sample`), and its slope is the forward difference
    /// to its east and north neighbours: the same estimator `integrate_rect` forms between adjacent
    /// probes, here between adjacent texels, so the lattice of texels IS the probe grid and nothing
    /// is left for a budget to shrink (docs/46 row 95: the budget shrank the probes to one cell and
    /// every texel's roughness read zero). Checked against the fixture's analytic derivative at the
    /// half-step, where a forward difference is second-order accurate.
    #[test]
    fn the_finest_texel_carries_the_gradient_of_the_ground_under_it() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = data_step_window(-106.004, -105.996);
        assert!(
            w.texel_m(R, 0)[1] <= 20.0,
            "the texel is at the data's step"
        );
        let mut b = Build::new(w, R, point_of(&kinds, &mats));
        b.enqueue(whole(&w));
        let built = b.advance(at3(sample_of(&kinds, &mats)), || false);
        assert!(!b.pending());
        // Coarse to fine: every texel of every level, once.
        let every: u32 = (0..w.levels())
            .map(|l| w.at_level(l).w * w.at_level(l).h)
            .sum();
        assert_eq!(
            built as u32, every,
            "every texel of the window was built once"
        );
        let l0 = &b.pyramid.levels[0];
        let point = point_of(&kinds, &mats);
        let mut worst = 0.0f64;
        for y in 0..w.h {
            let size = w.texel_m(R, y);
            for x in 0..w.w {
                let (lat, lon) = w.centre(x, y);
                let i = l0.idx(x, y);
                // Colour and material: the point sample, exactly.
                let (albedo, material) = point(lat, lon);
                assert_eq!(
                    l0.albedo[i], albedo,
                    "texel ({x},{y}) colour is its point sample"
                );
                assert_eq!(l0.material[i], material);
                // One point has seen no variation.
                assert_eq!(l0.slope_var[i], 0.0, "texel ({x},{y}) variance");
                // The gradient: a forward difference, exact to second order at the half-step.
                let (px, py) = local_xy(lat, lon);
                let (gx, _) = ground_gradient(px + size[0] * 0.5, py);
                let (_, gy) = ground_gradient(px, py + size[1] * 0.5);
                let de = (l0.mean_slope[i][0] as f64 - gx).abs();
                let dn = (l0.mean_slope[i][1] as f64 - gy).abs();
                worst = worst.max(de).max(dn);
                assert!(
                    de < 2e-3 && dn < 2e-3,
                    "texel ({x},{y}) slope {:?} vs analytic ({gx:.4}, {gy:.4})",
                    l0.mean_slope[i]
                );
            }
        }
        println!("finest-level gradient: worst error {worst:.2e} against the analytic derivative");
        // Above the data the ground's curvature is a variance, and it is not zero.
        for l in 1..w.levels() as usize {
            let lev = &b.pyramid.levels[l];
            let positive = lev.slope_var.iter().filter(|&&v| v > 0.0).count();
            assert!(
                positive * 10 >= lev.slope_var.len() * 9,
                "level {l}: {positive} of {} texels carry a roughness",
                lev.slope_var.len()
            );
        }
    }

    /// ★ **The patch is the same patch however many slices built it.** Rects in any order, a
    /// deadline every few texels, the ancestors re-coarsened after every slice: the levels that
    /// result are bit-identical to one unbounded build, so a slow machine sees the same picture
    /// **The clock is looked at by what samples have been measured to cost** (docs/74 §10):
    /// whatever a machine's samples cost, the samples taken before the next look fit in the
    /// time left, so a slice ends within one sample of its deadline; a kind never timed is
    /// timed over a few; a call always takes one sample; the mean follows the machine.
    #[test]
    fn the_clock_is_paced_by_measured_cost() {
        let look = |first, kind, since| Look {
            first,
            kind,
            class: 0,
            since,
        };
        for per_s in [2.0e-7, 1.2e-6, 7.3e-6, 4.0e-5, 1.0e-3] {
            let mut costs = SampleCosts::default();
            // Not timed yet: a few samples, whatever is left.
            assert_eq!(
                pace_by_cost(&mut costs, look(true, 1, 0), f64::NAN, 3.0e-3),
                FIRST_TIMED
            );
            let mut left = 3.0e-3 - FIRST_TIMED as f64 * per_s;
            let mut n = pace_by_cost(
                &mut costs,
                look(false, 1, FIRST_TIMED),
                FIRST_TIMED as f64 * per_s,
                left,
            );
            assert!((costs[1][0] - per_s).abs() <= 1e-12 * per_s);
            assert_eq!(costs[0][0], 0.0, "the other kind is not timed by these");
            let mut guard = 0;
            while n > 0 {
                assert!(n <= BUILD_CHUNK);
                assert!(
                    n as f64 * per_s <= left * (1.0 + 1e-9),
                    "{n} samples of {per_s} s in {left} s"
                );
                left -= n as f64 * per_s;
                n = pace_by_cost(&mut costs, look(false, 1, n), n as f64 * per_s, left);
                guard += 1;
                assert!(guard < 100_000);
            }
            // It stopped with less than one sample's time left.
            assert!(
                left < per_s * (1.0 + 1e-9),
                "{left} s left of samples costing {per_s}"
            );
        }
        // Past the deadline a call's first look still takes one sample, and no other does.
        let mut costs: SampleCosts = [[1.0e-6; COST_CLASSES]; SAMPLE_KINDS];
        assert_eq!(
            pace_by_cost(&mut costs, look(true, 0, 0), f64::NAN, -1.0),
            1
        );
        assert_eq!(pace_by_cost(&mut costs, look(false, 0, 4), 4.0e-6, -1.0), 0);
        // No slice: the chunk, so the clock is still looked at.
        assert_eq!(
            pace_by_cost(&mut costs, look(false, 0, 0), 0.0, f64::INFINITY),
            BUILD_CHUNK
        );
        // The mean follows a machine that slows: half the old, half the new.
        pace_by_cost(&mut costs, look(false, 0, 10), 3.0e-5, 1.0);
        assert!((costs[0][0] - 2.0e-6).abs() < 1e-15);
    }

    /// **A texel two windows hold has one centre and one name in each** (docs/74 §10): the
    /// same ground of a window that slid, and of one twice as fine, to the last bit; and
    /// none where the other window does not hold it.
    #[test]
    fn the_same_ground_has_the_same_centres_in_another_window() {
        let base = BaseGrid { w: 2048, h: 1024 };
        let a = Window {
            base,
            sub: 64,
            x0: 64 * 1900,
            y0: 64 * 200,
            w: 1024,
            h: 768,
            levels: 7,
        };
        let slid = Window {
            x0: a.x0 + 128,
            y0: a.y0 - 64,
            ..a
        };
        let finer = Window {
            sub: 128,
            x0: 2 * a.x0 + 256,
            y0: 2 * a.y0 + 128,
            ..a
        };
        let over = Window { x0: 64 * 2040, ..a };
        let rect = Rect {
            x: 300,
            y: 200,
            w: 40,
            h: 24,
        };
        let mut found = 0;
        for other in [slid, finer, over] {
            for level in 0..a.levels() {
                let r = Rect {
                    x: rect.x >> level,
                    y: rect.y >> level,
                    w: (rect.w >> level).max(1),
                    h: (rect.h >> level).max(1),
                };
                let Some((l, s)) = a.same_ground(level, r, &other) else {
                    continue;
                };
                found += 1;
                assert_eq!((s.w, s.h), (r.w, r.h));
                let (mine, theirs) = (a.at_level(level), other.at_level(l));
                assert_eq!(mine.sub, theirs.sub);
                for (i, j) in [(-1i64, -1i64), (0, 0), (r.w as i64, r.h as i64)] {
                    let p = mine.centre_i(r.x as i64 + i, r.y as i64 + j);
                    let q = theirs.centre_i(s.x as i64 + i, s.y as i64 + j);
                    assert_eq!(
                        (p.0.to_bits(), p.1.to_bits()),
                        (q.0.to_bits(), q.1.to_bits())
                    );
                }
            }
        }
        assert!(found >= 10, "{found}");
        // Level 0 of the coarser window is level 1 of the one twice as fine.
        assert_eq!(a.same_ground(0, rect, &finer).map(|(l, _)| l), Some(1));
        // Ground the other window does not hold, and a grid it has no level on.
        let far = Window {
            x0: a.x0 + 64 * 400,
            ..a
        };
        assert_eq!(a.same_ground(0, rect, &far), None);
        let coarser = Window {
            sub: 32,
            x0: a.x0 / 2,
            y0: a.y0 / 2,
            ..a
        };
        assert_eq!(a.same_ground(0, rect, &coarser), None);
        assert_eq!(
            a.same_ground(
                1,
                Rect {
                    x: 150,
                    y: 100,
                    w: 20,
                    h: 12
                },
                &coarser
            )
            .map(|(l, _)| l),
            Some(0)
        );
    }

    /// ★ **A PIECE OF GROUND ARRIVES WHOLE AT EACH LEVEL** (docs/46 row 104). A rect built
    /// part-way was re-coarsened and handed out for upload at the end of every slice, so its
    /// finished rows showed in the level being drawn as stripes across the piece (seen in the
    /// browser descent at 4 km). Ground is sampled in bounded pieces; until a piece's level
    /// is complete nothing of it is handed out and no coarser level changes, and every texel
    /// is handed out once.
    #[test]
    fn a_piece_of_ground_arrives_whole_at_each_level() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = data_step_window(-106.004, -105.996);
        let sample = sample_of(&kinds, &mats);
        let whole = Rect {
            x: 0,
            y: 0,
            w: w.w,
            h: w.h,
        };
        let mut b = Build::new(w, R, point_of(&kinds, &mats));
        b.set_shown(0);
        b.enqueue(whole);
        let mut level1 = b.pyramid.levels[1].mean_slope.clone();
        let first = level1.clone();
        let (mut polls, mut partial, mut handed) = (0, 0, 0u64);
        while b.pending() {
            let done = b.advance(
                |la, lo, _| sample(la, lo),
                || {
                    polls += 1;
                    polls % 2 == 0
                },
            );
            let touched = b.take_touched();
            if done > 0 && touched.is_empty() {
                partial += 1;
                assert!(
                    b.pyramid.levels[1].mean_slope == level1,
                    "a coarser level changed before the piece was whole"
                );
            }
            level1 = b.pyramid.levels[1].mean_slope.clone();
            for (l, r) in touched {
                if l == 0 {
                    assert!(u64::from(r.w) * u64::from(r.h) <= PIECE_TEXELS, "{r:?}");
                    assert!(r.h > 1, "a piece is not a row: {r:?}");
                    handed += u64::from(r.w) * u64::from(r.h);
                }
            }
        }
        assert!(partial > 3, "a piece must take several slices: {partial}");
        assert_eq!(handed, u64::from(w.w) * u64::from(w.h), "all of it, once");
        assert!(level1 != first);
    }

    /// ★★ **EVERY STAGE OF A WINDOW IS A COMPLETE, COARSER PICTURE** (docs/46 row 104). Ground
    /// is sampled coarse to fine over the whole window: at every slice boundary the level
    /// shown has no texel of the ground asked for left unsampled, each halving step arrives
    /// for all of it at once, a tile that lands later is brought to the level shown before
    /// anything finer is worked, and the window that results is the one built at once.
    #[test]
    fn a_window_is_built_coarse_to_fine_and_whole_at_every_stage() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = data_step_window(-106.004, -105.996);
        let top = w.levels() - 1;
        // Which texels of each level have been sampled: the surface rule is told the
        // footprint, which names the level.
        let seen: Vec<std::cell::RefCell<Vec<bool>>> = (0..=top)
            .map(|l| {
                let lw = w.at_level(l);
                std::cell::RefCell::new(vec![false; (lw.w * lw.h) as usize])
            })
            .collect();
        let inner = sample_of(&kinds, &mats);
        let marking = |la: f64, lo: f64, foot: f64| {
            let l = (0..=top)
                .find(|&l| (w.at_level(l).texel_m(R, 0)[1] / foot - 1.0).abs() < 1e-9)
                .expect("a footprint that is a level's texel");
            let lw = w.at_level(l);
            if lw.contains(la, lo) {
                let (x, y) = lw.texel_at_level0(la, lo);
                seen[l as usize].borrow_mut()[(y * lw.w + x) as usize] = true;
            }
            inner(la, lo)
        };
        let halves = [
            Rect {
                x: 0,
                y: 0,
                w: w.w / 2,
                h: w.h,
            },
            Rect {
                x: w.w / 2,
                y: 0,
                w: w.w - w.w / 2,
                h: w.h,
            },
        ];
        let mut b = Build::new(w, R, point_of(&kinds, &mats));
        assert_eq!(b.shown(), top, "a window shows its coarsest level first");
        b.advance(&marking, || false);
        assert_eq!(
            b.shown(),
            top,
            "and no finer one before any ground is asked for"
        );
        b.enqueue(halves[0]);
        let covered = |l: u32, rects: &[Rect]| {
            let lw = w.at_level(l);
            let s = seen[l as usize].borrow();
            rects.iter().all(|r| {
                let t = r.at_level(l);
                (t.y..(t.y + t.h).min(lw.h))
                    .all(|y| (t.x..(t.x + t.w).min(lw.w)).all(|x| s[(y * lw.w + x) as usize]))
            })
        };
        let mut asked = 1;
        let mut polls = 0;
        let mut steps = vec![b.shown()];
        let mut slices = 0;
        while b.pending() {
            b.advance(&marking, || {
                polls += 1;
                polls % 3 == 0
            });
            slices += 1;
            assert!(slices < 1_000_000, "the build does not terminate");
            let shown = b.shown();
            if shown != *steps.last().unwrap() {
                steps.push(shown);
            }
            if shown < top || !b.pending() {
                assert!(
                    covered(shown, &halves[..asked]),
                    "level {shown} is shown with ground asked for not sampled at it"
                );
            }
            // The other half lands when the first is three levels down.
            if asked == 1 && shown + 3 <= top {
                b.enqueue(halves[1]);
                asked = 2;
                // The rect in hand, one level finer, is finished; nothing finer than that is
                // begun until the new ground is at the level shown.
                let before = seen[shown as usize - 2].borrow().clone();
                while !covered(shown, &halves) {
                    b.advance(&marking, || {
                        polls += 1;
                        polls % 3 == 0
                    });
                    assert!(
                        *seen[shown as usize - 2].borrow() == before,
                        "a finer level was begun before the new ground reached the level shown"
                    );
                }
            }
        }
        assert_eq!(asked, 2);
        // Down only, to the finest; the coarsest levels are a few texels and several fit in
        // one slice, the fine ones arrive one halving step at a time.
        assert!(steps.windows(2).all(|p| p[1] < p[0]), "{steps:?}");
        assert!(steps.ends_with(&[2, 1, 0]), "{steps:?}");
        let mut at_once = Build::new(w, R, point_of(&kinds, &mats));
        at_once.set_shown(0);
        at_once.enqueue(whole(&w));
        at_once.advance(at3(sample_of(&kinds, &mats)), || false);
        for l in 0..=top as usize {
            assert!(
                b.pyramid.levels[l] == at_once.pyramid.levels[l],
                "level {l} is not the level built at once"
            );
        }
    }

    /// **The build says which pieces it will take next, and takes those** (docs/74 §10):
    /// with a view set and work queued at several levels, `upcoming` names the next pieces in
    /// order, and `advance_pieces` asks `ready` of exactly those, in that order; a piece that
    /// is not ready stays in hand, nothing of it is sampled, and it is the first named again.
    /// Every sample names its piece and an index inside the piece's grid.
    #[test]
    fn the_build_names_the_pieces_it_will_take_and_takes_them() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = Window::covering(
            BaseGrid { w: 8192, h: 4096 },
            39.98,
            40.02,
            -106.02,
            -105.98,
            20.0,
            R,
            1 << 22,
        );
        let inner = sample_of(&kinds, &mats);
        let mut build = Build::new(w, R, |_, _| ([0.0; 3], 0));
        build.enqueue(Rect {
            x: 0,
            y: 0,
            w: w.w,
            h: w.h,
        });
        build.set_view(Some(Rect {
            x: w.w / 3 + 3,
            y: w.h / 3 + 5,
            w: w.w / 3,
            h: w.h / 3,
        }));
        let mut rounds = 0;
        while build.pending() {
            let named = build.upcoming(6);
            assert!(!named.is_empty());
            let taken = std::cell::RefCell::new(Vec::new());
            let sampled = std::cell::Cell::new(0usize);
            // The fourth piece is not ready: the build stops before it.
            build.advance_pieces(
                |p| {
                    let grid = (p.piece.w as usize + 1) * (p.piece.h as usize + 1);
                    assert!(p.index < grid, "index {} of {grid}", p.index);
                    assert_eq!(taken.borrow().last(), Some(&(p.level, p.piece)));
                    sampled.set(sampled.get() + 1);
                    inner(p.lat, p.lon)
                },
                |l, r| {
                    let n = taken.borrow().len();
                    if n == 3 {
                        return false;
                    }
                    taken.borrow_mut().push((l, r));
                    true
                },
                || false,
            );
            let taken = taken.into_inner();
            assert_eq!(taken[..], named[..taken.len()], "round {rounds}");
            assert!(sampled.get() > 0);
            if build.pending() {
                assert_eq!(taken.len(), 3);
                assert_eq!(
                    build.upcoming(1),
                    named[3..4],
                    "the piece held back is next"
                );
            }
            rounds += 1;
        }
        assert!(
            rounds > 10,
            "the window must take many pieces: {rounds} rounds"
        );
    }

    /// ★★ **THE GROUND IN VIEW IS BUILT FIRST, AND WHAT IS LOOKED AT IS COMPLETE WHERE IT IS
    /// LOOKED AT** (docs/46 row 107). With a view named: no ground out of it is sampled at any
    /// level while ground in it still waits; at every slice boundary each block's level has
    /// every texel of the block sampled at it; the map the shader reads is nowhere finer than
    /// a block's own level; and the window that results is the window built at once.
    #[test]
    fn the_ground_in_view_is_built_first_and_shown_where_it_is_complete() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = Window::covering(
            BaseGrid { w: 8192, h: 4096 },
            39.98,
            40.02,
            -106.02,
            -105.98,
            20.0,
            R,
            1 << 22,
        );
        let top = w.levels() - 1;
        let seen: Vec<std::cell::RefCell<Vec<bool>>> = (0..=top)
            .map(|l| {
                let lw = w.at_level(l);
                std::cell::RefCell::new(vec![false; (lw.w * lw.h) as usize])
            })
            .collect();
        let inner = sample_of(&kinds, &mats);
        let marking = |la: f64, lo: f64, foot: f64| {
            let l = (0..=top)
                .find(|&l| (w.at_level(l).texel_m(R, 0)[1] / foot - 1.0).abs() < 1e-9)
                .expect("a footprint that is a level's texel");
            let lw = w.at_level(l);
            if lw.contains(la, lo) {
                let (x, y) = lw.texel_at_level0(la, lo);
                seen[l as usize].borrow_mut()[(y * lw.w + x) as usize] = true;
            }
            inner(la, lo)
        };
        assert!(
            w.w >= 8 * FLOOR_BLOCK && w.h >= 8 * FLOOR_BLOCK,
            "the window is too small to have ground out of view: {}x{}",
            w.w,
            w.h
        );
        // The view: the middle third of the window, on no block boundary.
        let view = Rect {
            x: w.w / 3 + 3,
            y: w.h / 3 + 5,
            w: w.w / 3,
            h: w.h / 3,
        };
        let mut b = Build::new(w, R, point_of(&kinds, &mats));
        b.set_view(Some(view));
        b.enqueue(whole(&w));
        let kept = b.view.expect("a view inside the window");
        assert!(kept.intersect(view) == view, "the view kept holds the view");
        let sampled_outside = |l: u32| {
            let lw = w.at_level(l);
            let k = kept.at_level(l);
            let s = seen[l as usize].borrow();
            // One texel beyond the view's own is sampled for its neighbours' heights.
            (0..lw.h).any(|y| {
                (0..lw.w).any(|x| {
                    s[(y * lw.w + x) as usize]
                        && (x + 1 < k.x || x > k.x + k.w || y + 1 < k.y || y > k.y + k.h)
                })
            })
        };
        let block_whole = |l: u32, bx: u32, by: u32| {
            let lw = w.at_level(l);
            let r = Rect {
                x: bx * FLOOR_BLOCK,
                y: by * FLOOR_BLOCK,
                w: FLOOR_BLOCK,
                h: FLOOR_BLOCK,
            }
            .clip(w.w, w.h)
            .at_level(l);
            let s = seen[l as usize].borrow();
            (r.y..(r.y + r.h).min(lw.h))
                .all(|y| (r.x..(r.x + r.w).min(lw.w)).all(|x| s[(y * lw.w + x) as usize]))
        };
        let (mut polls, mut slices, mut view_done_at) = (0, 0, None);
        while b.pending() {
            b.advance(&marking, || {
                polls += 1;
                polls % 3 == 0
            });
            slices += 1;
            assert!(slices < 1_000_000, "the build does not terminate");
            let (bw, bh, device) = b.floor_for_device();
            for by in 0..bh {
                for bx in 0..bw {
                    let i = (by * bw + bx) as usize;
                    let own = u32::from(b.floor[i]);
                    assert!(u32::from(device[i]) >= own);
                    if own < top {
                        assert!(
                            block_whole(own, bx, by),
                            "block {bx},{by} is looked at at level {own} and is not whole there"
                        );
                    }
                }
            }
            if b.floor_over(view) > 0 {
                assert!(
                    (0..=top).all(|l| !sampled_outside(l)),
                    "ground out of view was sampled while ground in view still waited"
                );
            } else if view_done_at.is_none() {
                view_done_at = Some(slices);
                assert!(
                    b.pending() && b.shown() == top,
                    "the view is at its finest while the rest has not begun"
                );
            }
        }
        assert!(view_done_at.is_some());
        assert_eq!(b.shown(), 0);
        let mut at_once = Build::new(w, R, point_of(&kinds, &mats));
        at_once.set_shown(0);
        at_once.enqueue(whole(&w));
        at_once.advance(at3(sample_of(&kinds, &mats)), || false);
        for l in 0..=top as usize {
            assert!(
                b.pyramid.levels[l] == at_once.pyramid.levels[l],
                "level {l} is not the level built at once"
            );
        }
    }

    /// ★ The north row of a rect is sampled against the deadline like every texel, and resumes.
    /// It was sampled whole with no look at the clock — 1,537 samples for a window-wide rect, three
    /// milliseconds past whatever the slice had left (docs/46 row 97, 2026-11-08).
    #[test]
    fn the_north_row_of_a_wide_rect_is_sampled_against_the_deadline_too() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = data_step_window(-106.05, -105.95);
        assert!(
            w.w as usize + 1 > 2 * BUILD_CHUNK,
            "a rect wider than two chunks: {}",
            w.w
        );
        let calls = std::cell::Cell::new(0usize);
        let inner = sample_of(&kinds, &mats);
        let counted = |la: f64, lo: f64| {
            calls.set(calls.get() + 1);
            inner(la, lo)
        };
        let mut b = Build::new(w, R, point_of(&kinds, &mats));
        // The finest level at once: its rows are the wide ones.
        b.set_shown(0);
        b.enqueue(whole(&w));
        let built = b.advance(at3(&counted), || true);
        // (Since row 104 ground is sampled in bounded pieces, so the north row of one is
        // shorter than a chunk and the first look at the clock falls among its texels.)
        assert!(
            built <= BUILD_CHUNK,
            "stopped at the first look at the clock: {built}"
        );
        assert!(
            calls.get() <= BUILD_CHUNK + 1,
            "{} samples before the first look at the clock",
            calls.get()
        );
        // It resumes where it stopped, a chunk a call, and finishes the same patch.
        let mut whole_build = Build::new(w, R, point_of(&kinds, &mats));
        whole_build.enqueue(whole(&w));
        whole_build.advance(at3(sample_of(&kinds, &mats)), || false);
        let mut slices = 0usize;
        while b.pending() {
            b.advance(at3(&counted), || true);
            slices += 1;
            assert!(slices < 1_000_000, "the build never finishes");
        }
        assert_eq!(
            b.pyramid.levels[0].albedo,
            whole_build.pyramid.levels[0].albedo
        );
        assert_eq!(
            b.pyramid.levels[0].material,
            whole_build.pyramid.levels[0].material
        );
    }

    /// ★ **A FAR FIELD'S SLOPE NEAR A POLE IS THE GROUND'S, NOT THE ROUNDING'S** (docs/46 row
    /// 102). In the row against a pole of a 1,440-column grid the columns are 16 m apart on the
    /// Moon, and a height known to half a metre differenced between neighbours is a slope of
    /// 0.03 that the ground does not have: a fan of light and dark spokes round the pole. The
    /// eastward slope is taken over as many columns as span one north–south step
    /// (`heights::Grid::east_stride`, the one rule), so a tilted plane through the pole keeps
    /// its own slope in every row, within that rule's declared √(1 + sin(θ/2)).
    #[test]
    fn a_far_fields_slope_near_a_pole_is_the_grounds() {
        let (w, h, radius) = (1440u32, 720u32, 1_737_400.0f64);
        let tilt_m = 1_000.0; // a plane tilted 1 km over the radius: slope 5.8e-4 everywhere
        let p = Pyramid::from_samples(Window::globe(w, h), radius, |lat, lon| {
            let exact = tilt_m * lat.to_radians().cos() * lon.to_radians().cos();
            Sample {
                cover: None,
                height_m: (exact / 0.5).round() * 0.5, // as a tile states it, to half a metre
                albedo: [0.5; 3],
                material: 0,
                slope_var: 0.0,
            }
        });
        let truth = tilt_m / radius;
        let l0 = &p.levels[0];
        let mut worst = (0.0f64, 0u32);
        for y in 0..h {
            for x in 0..w {
                let s = l0.mean_slope[l0.idx(x, y)];
                let m = (s[0] as f64).hypot(s[1] as f64);
                if m > worst.0 {
                    worst = (m, y);
                }
            }
        }
        // The rule's own excess at the pole (1.31), and the half-metre step over one texel.
        let bound = truth * 1.31 + 0.5 / (std::f64::consts::PI * radius / h as f64);
        assert!(
            worst.0 <= bound,
            "row {}: slope {:.5}, the plane's is {truth:.5} (bound {bound:.5})",
            worst.1,
            worst.0
        );
    }

    /// later, never a different picture (Law VIII's convergence clause, the one docs/46 row 95 broke).
    #[test]
    fn a_patch_built_in_slices_is_the_patch_built_at_once() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = data_step_window(-106.004, -105.996);
        let mut whole_build = Build::new(w, R, point_of(&kinds, &mats));
        whole_build.enqueue(whole(&w));
        whole_build.advance(at3(sample_of(&kinds, &mats)), || false);

        let mut sliced = Build::new(w, R, point_of(&kinds, &mats));
        // Rects of odd sizes, overlapping, out of order — what a tile patch arriving looks like.
        let rects = [
            Rect {
                x: 7,
                y: 5,
                w: 13,
                h: 9,
            },
            Rect {
                x: 0,
                y: 0,
                w: w.w,
                h: 3,
            },
            Rect {
                x: 20,
                y: 0,
                w: w.w,
                h: w.h,
            }, // runs past the window: clipped
            Rect {
                x: 0,
                y: 3,
                w: 20,
                h: w.h - 3,
            },
            Rect {
                x: 7,
                y: 5,
                w: 13,
                h: 9,
            }, // a second time: rebuilt, same answer
        ];
        for r in rects {
            sliced.enqueue(r);
        }
        let mut slices = 0;
        while sliced.pending() {
            let mut calls = 0;
            sliced.advance(at3(sample_of(&kinds, &mats)), || {
                calls += 1;
                calls > 2 // a few chunks per slice: many slices over the window
            });
            slices += 1;
            assert!(slices < 10_000, "the build does not terminate");
        }
        assert!(slices > 10, "the deadline was honoured: {slices} slices");
        for l in 0..w.levels() as usize {
            assert_eq!(
                sliced.pyramid.levels[l], whole_build.pyramid.levels[l],
                "level {l} differs between the sliced and the whole build"
            );
        }
    }

    /// ★ **A SLICE THAT STOPS MID-ROW LEAVES NOTHING STALE ABOVE IT** (docs/46 row 99). A texel's
    /// gradient is finished when its EAST neighbour is sampled; if a slice stops between the two,
    /// the texel is finished by the next slice — and its ancestors were coarsened by the slice
    /// before, from the gradient it had then. With a rect one row tall the next slice's dirty
    /// region starts at the neighbour, so a texel that is the last child of its parent kept a
    /// parent built from a stale gradient: seen on the real Earth as a coarse level's sigma of
    /// 0.0076589 against 0.0076580, in one run of two, at the first row of a window-wide rect.
    /// Every one-row rect, at every offset, stopped at every chunk, is the whole build.
    #[test]
    fn a_slice_that_stops_mid_row_leaves_no_stale_ancestor() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = data_step_window(-106.05, -105.95);
        assert!(
            w.w as usize > 2 * BUILD_CHUNK,
            "the row must span several chunks: {} texels",
            w.w
        );
        let mut whole_build = Build::new(w, R, point_of(&kinds, &mats));
        whole_build.enqueue(whole(&w));
        whole_build.advance(at3(sample_of(&kinds, &mats)), || false);
        // Where a slice stops depends on the rect's width (the north row is sampled first, on the
        // same counter), so both ends move: every parity of the stopping column is met.
        for (x0, e) in [(0u32, 0u32), (0, 1), (1, 0), (1, 1), (2, 1), (3, 2)] {
            let mut sliced = Build::new(w, R, point_of(&kinds, &mats));
            // The rows one at a time, from `x0` to `e` short of the east edge; then the strips
            // beside them.
            for y in 0..w.h {
                sliced.enqueue(Rect {
                    x: x0,
                    y,
                    w: w.w - x0 - e,
                    h: 1,
                });
            }
            for (x, ww) in [(0, x0), (w.w - e, e)] {
                if ww > 0 {
                    sliced.enqueue(Rect {
                        x,
                        y: 0,
                        w: ww,
                        h: w.h,
                    });
                }
            }
            let mut slices = 0;
            while sliced.pending() {
                sliced.advance(at3(sample_of(&kinds, &mats)), || true); // stop at every chunk
                slices += 1;
                assert!(slices < 1_000_000, "the build does not terminate");
            }
            for l in 0..w.levels() as usize {
                assert_eq!(
                    sliced.pyramid.levels[l], whole_build.pyramid.levels[l],
                    "level {l} differs (rows from x = {x0}, {e} short of the east edge)"
                );
            }
        }
    }

    /// docs/46 row 103: a window looked at before it is built shows a slope as a slope. (Its
    /// two finest levels copied their parents, and a ramp was a stair of four-texel treads.)
    #[test]
    fn an_unbuilt_window_shows_a_slope_and_not_a_stair() {
        let w = data_step_window(-106.004, -105.996);
        let b = Build::new_showing(w, R, |_, lon, _| Unbuilt {
            cover: None,
            albedo: [(lon + 106.1) as f32; 3],
            material: 0,
            mean_slope: [lon as f32, 0.0],
            slope_var: (lon + 106.1) as f32,
        });
        // Both of the finest levels are read between their parents: every step along the
        // ramp rises. (Level 0 copied level 1 while a slower fill never finished; row 104.)
        for l in 0..UNBUILT_COPIED_LEVELS {
            let lev = &b.pyramid.levels[l];
            let y = lev.h / 2;
            let row: Vec<f32> = (8..lev.w - 8)
                .map(|x| lev.albedo[lev.idx(x, y)][0])
                .collect();
            let flat = row.windows(2).filter(|p| p[1] <= p[0]).count();
            assert_eq!(
                flat,
                0,
                "level {l}: of {} steps along a ramp, {flat} did not rise",
                row.len() - 1
            );
            let slope: Vec<f32> = (8..lev.w - 8)
                .map(|x| lev.mean_slope[lev.idx(x, y)][0])
                .collect();
            assert!(
                slope.windows(2).all(|p| p[1] > p[0]),
                "level {l}: the slope channel rises too"
            );
        }
    }

    /// docs/46 row 104: a window made ready and then asked again over one piece of ground is
    /// the window made ready from the later answer, and it is not the whole window asked
    /// again. So is one asked again part-way through being made ready.
    #[test]
    fn a_window_asked_again_over_a_piece_takes_the_later_answer_there() {
        let w = data_step_window(-106.004, -105.996);
        let (s, n) = (w.centre(0, w.h * 5 / 8).0, w.centre(0, w.h * 3 / 8).0);
        let (wl, el) = (w.centre(w.w * 3 / 8, 0).1, w.centre(w.w * 5 / 8, 0).1);
        let inside = move |la: f64, lo: f64| la > s && la < n && lo > wl && lo < el;
        let early = |_: f64, lo: f64, _: f64| Unbuilt {
            cover: None,
            albedo: [(lo + 106.1) as f32; 3],
            material: 1,
            mean_slope: [0.0; 2],
            slope_var: 0.0,
        };
        let asks = std::cell::Cell::new(0usize);
        let late = |la: f64, lo: f64, d: f64| {
            asks.set(asks.get() + 1);
            if inside(la, lo) {
                Unbuilt {
                    cover: None,
                    albedo: [9.0; 3],
                    material: 2,
                    mean_slope: [1.0; 2],
                    slope_var: 3.0,
                }
            } else {
                early(la, lo, d)
            }
        };
        let at_once = Build::new_showing(w, R, late).pyramid;
        let before = Build::new_showing(w, R, early).pyramid;
        let whole_asks = asks.replace(0);
        let total: usize = (0..w.levels()).map(|l| w.at_level(l).h as usize).sum();
        for stop_after in [usize::MAX, total / 6, total * 5 / 6] {
            let mut again = Filling::new(w, R);
            let mut rows = 0;
            let whole = again.advance(early, || {
                rows += 1;
                rows >= stop_after
            });
            assert_eq!(whole, stop_after == usize::MAX);
            asks.set(0);
            again.reread(s, n, wl, el, 0.0, late);
            let reread_asks = asks.get();
            assert!(
                reread_asks * 4 < whole_asks,
                "{reread_asks} asks for a piece, {whole_asks} for the window"
            );
            assert!(again.advance(late, || false));
            let again = again.finish().pyramid;
            for l in 0..w.levels() as usize {
                assert!(
                    again.levels[l] == at_once.levels[l],
                    "level {l} differs (asked again after {stop_after} rows)"
                );
            }
            assert!(again.levels[0] != before.levels[0]);
        }
        // A pass coarser than a level's texel changes nothing that level reads: with the
        // change stated as above the third level's texel, only the levels wider than it ask.
        let mut coarse = Filling::new(w, R);
        assert!(coarse.advance(early, || false));
        asks.set(0);
        let third = w.at_level(3).deg_per_texel()[1];
        coarse.reread(s, n, wl, el, third, late);
        let coarse_asks = asks.get();
        let coarse = coarse.finish().pyramid;
        assert!(coarse_asks > 0, "the wider levels ask");
        for l in 0..=3 {
            assert!(coarse.levels[l] == before.levels[l], "level {l} was asked");
        }
        assert!(
            coarse.levels[4] == at_once.levels[4],
            "level 4 was not asked"
        );
    }

    /// ★ **Before a texel is built, it shows what the far field shows there** (docs/46 row 100):
    /// what `Build::new` was given to ask, at the texel's own centre — or, in the two finest
    /// levels, its parent's answer. (It showed the window's coarsest level replicated down, a
    /// dozen flat blocks across the window.) Nothing is ever black, nothing is ever read unbuilt.
    #[test]
    fn an_unbuilt_patch_shows_the_far_field() {
        let mats = mats();
        let kinds = kinds(&mats);
        let w = data_step_window(-106.004, -105.996);
        let mut b = Build::new(w, R, point_of(&kinds, &mats));
        let top = (w.levels() - 1) as usize;
        assert!(
            top > UNBUILT_COPIED_LEVELS,
            "the window has levels of both sorts"
        );
        let far = point_of(&kinds, &mats);
        for l in 0..=top {
            let lev = &b.pyramid.levels[l];
            let lw = w.at_level(l as u32);
            // The level whose texel this one's answer was asked at.
            let asked = l.max(UNBUILT_COPIED_LEVELS);
            let aw = w.at_level(asked as u32);
            for y in 0..lw.h {
                for x in 0..lw.w {
                    let i = lev.idx(x, y);
                    let shift = asked - l;
                    let (lat, lon) = aw.centre(x >> shift, y >> shift);
                    let (albedo, material) = far(lat, lon);
                    assert_eq!(lev.material[i], material);
                    if shift == 0 {
                        assert_eq!(lev.albedo[i], albedo, "level {l} texel ({x},{y})");
                    } else {
                        // Read between its parent and the parent's neighbours: within them.
                        let up = &b.pyramid.levels[l + 1];
                        let (px, py) = (x / 2, y / 2);
                        for c in 0..3 {
                            let mut lo = f32::INFINITY;
                            let mut hi = f32::NEG_INFINITY;
                            for yy in py.saturating_sub(1)..=(py + 1).min(up.h - 1) {
                                for xx in px.saturating_sub(1)..=(px + 1).min(up.w - 1) {
                                    let v = up.albedo[up.idx(xx, yy)][c];
                                    lo = lo.min(v);
                                    hi = hi.max(v);
                                }
                            }
                            let v = lev.albedo[i][c];
                            assert!(
                                v >= lo - 1e-6 && v <= hi + 1e-6,
                                "level {l} texel ({x},{y}): {v} outside {lo}..{hi}"
                            );
                        }
                    }
                    assert_eq!(lev.mean_slope[i], [0.0, 0.0]);
                    assert_eq!(lev.slope_var[i], 0.0);
                }
            }
        }
        // Build one rect: only it, and its ancestors, change; the touched list says exactly that.
        let before = b.pyramid.clone();
        let r = Rect {
            x: 9,
            y: 6,
            w: 5,
            h: 4,
        };
        b.enqueue(r);
        b.advance(at3(sample_of(&kinds, &mats)), || false);
        let touched = b.take_touched();
        assert!(
            touched.iter().any(|(l, t)| *l == 0
                && t.x <= r.x
                && t.y <= r.y
                && t.x + t.w >= r.x + r.w
                && t.y + t.h >= r.y + r.h),
            "the touched regions include the rect at level 0: {touched:?}"
        );
        assert_eq!(
            touched.iter().map(|(l, _)| *l).max(),
            Some(top as u32),
            "every ancestor level was touched"
        );
        let l0 = &b.pyramid.levels[0];
        for y in 0..w.h {
            for x in 0..w.w {
                let inside = x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
                let i = l0.idx(x, y);
                if !inside {
                    assert_eq!(
                        l0.albedo[i], before.levels[0].albedo[i],
                        "({x},{y}) outside the rect moved"
                    );
                    assert_eq!(l0.mean_slope[i], before.levels[0].mean_slope[i]);
                }
            }
        }
        assert!(
            b.take_touched().is_empty(),
            "taking the touched list empties it"
        );
    }

    /// ★ **A window that moves adopts the texels it shares with the one before.** The grid is anchored
    /// to the world, so a texel both windows hold has one answer; copying it is not a cache of
    /// anything but the ground, and it means a camera walking across a tile boundary re-integrates
    /// one new row of tiles, not nine.
    #[test]
    fn a_new_window_adopts_the_texels_it_shares() {
        let mats = mats();
        let kinds = kinds(&mats);
        // A window's edges lie on base-grid lines (`covering` aligns to `sub`), so windows move in
        // whole base texels: three base texels wide, then the same box one base texel east.
        let base_deg = 360.0 / 8192.0;
        let a = data_step_window(-106.09, -105.96);
        let mut old = Build::new(a, R, point_of(&kinds, &mats));
        old.enqueue(whole(&a));
        old.advance(at3(sample_of(&kinds, &mats)), || false);
        let b = data_step_window(-106.09 + base_deg, -105.96 + base_deg);
        assert_eq!(a.sub, b.sub);
        assert_eq!(
            b.x0,
            a.x0 + a.sub as i64,
            "the box moved one base texel east"
        );
        assert!(b.x0 < a.x0 + a.w as i64, "the windows overlap");
        let mut new = Build::new(b, R, point_of(&kinds, &mats));
        let shared = new.adopt(&old.pyramid).expect("an overlap");
        assert_eq!(
            shared.x, 0,
            "the shared ground starts at the new window's west edge"
        );
        assert_eq!(shared.w as i64, a.x0 + a.w as i64 - b.x0);
        assert_eq!(shared.h, b.h.min(a.h));
        for l in 0..b.levels() as usize {
            let (lo, ln) = (&old.pyramid.levels[l], &new.pyramid.levels[l]);
            let (wo, wn) = (a.at_level(l as u32), b.at_level(l as u32));
            for y in 0..wn.h {
                for x in 0..wn.w {
                    let ax = x as i64 + wn.x0 - wo.x0;
                    let ay = y as i64 + wn.y0 - wo.y0;
                    let i = ln.idx(x, y);
                    if ax >= 0 && ax < wo.w as i64 && ay >= 0 && ay < wo.h as i64 {
                        let j = lo.idx(ax as u32, ay as u32);
                        assert_eq!(
                            ln.albedo[i], lo.albedo[j],
                            "level {l} ({x},{y}) was not adopted"
                        );
                        assert_eq!(ln.mean_slope[i], lo.mean_slope[j]);
                        assert_eq!(ln.slope_var[i], lo.slope_var[j]);
                        assert_eq!(ln.material[i], lo.material[j]);
                    } else if l == 0 {
                        assert_eq!(
                            ln.mean_slope[i],
                            [0.0, 0.0],
                            "level 0 ({x},{y}) outside the overlap is unbuilt"
                        );
                    }
                }
            }
        }
        // A window with the other's sub, or no overlap, adopts nothing.
        let far = data_step_window(-105.50, -105.37);
        let mut none = Build::new(far, R, point_of(&kinds, &mats));
        assert!(none.adopt(&old.pyramid).is_none());
    }

    /// ★ **Taken over a row at a time, a window holds what it would have taken over in one
    /// piece** (docs/46 row 115): the same two windows as above, the new one made ready and
    /// then adopting one row a call, while the old one goes on building between calls (its
    /// north half is built after its first rows were taken) and gives what it changed
    /// again. Every level equals `Build::adopt`'s from the old window as it ends, and the
    /// shared ground is the same rect.
    #[test]
    fn a_window_adopting_a_row_at_a_time_holds_the_same_texels() {
        let mats = mats();
        let kinds = kinds(&mats);
        let base_deg = 360.0 / 8192.0;
        let a = data_step_window(-106.09, -105.96);
        let b = data_step_window(-106.09 + base_deg, -105.96 + base_deg);
        let mut old = Build::new(a, R, point_of(&kinds, &mats));
        // The south half first; the north half, whose first rows the new window has by
        // then taken, is built while it adopts.
        old.enqueue(Rect {
            x: 0,
            y: a.h / 2,
            w: a.w,
            h: a.h - a.h / 2,
        });
        old.advance(at3(sample_of(&kinds, &mats)), || false);
        old.take_touched();
        let point = point_of(&kinds, &mats);
        let unbuilt = |lat: f64, lon: f64, _: f64| {
            let (albedo, material) = point(lat, lon);
            Unbuilt {
                cover: None,
                albedo,
                material,
                mean_slope: [0.0; 2],
                slope_var: 0.0,
            }
        };
        let mut filling = Filling::new(b, R);
        assert!(filling.advance(unbuilt, || false));
        let mut calls = 0;
        let mut later = false;
        loop {
            let done = filling.adopt_rows(&old.pyramid, || true);
            calls += 1;
            if calls == 3 {
                old.enqueue(Rect {
                    x: 0,
                    y: 0,
                    w: a.w,
                    h: a.h / 2,
                });
                old.advance(at3(sample_of(&kinds, &mats)), || false);
                later = true;
                for (l, r) in old.take_touched() {
                    filling.readopt(&old.pyramid, l, r);
                }
            }
            if done {
                break;
            }
        }
        assert!(
            later,
            "the old window built on while its rows were being taken"
        );
        assert!(calls > b.h as usize, "a row a call: {calls} calls");
        let sliced = filling.finish();
        let mut whole = Build::new(b, R, point_of(&kinds, &mats));
        let shared = whole.adopt(&old.pyramid);
        assert!(shared.is_some());
        assert_eq!(sliced.adopted(), shared, "the same shared ground");
        for l in 0..b.levels() as usize {
            let (s, w) = (&sliced.pyramid.levels[l], &whole.pyramid.levels[l]);
            assert_eq!(s.albedo, w.albedo, "level {l}");
            assert_eq!(s.mean_slope, w.mean_slope, "level {l}");
            assert_eq!(s.slope_var, w.slope_var, "level {l}");
            assert_eq!(s.material, w.material, "level {l}");
        }
        // Another grid, or no overlap: done at once, nothing taken.
        let far = data_step_window(-105.50, -105.37);
        let mut none = Filling::new(far, R);
        assert!(none.advance(unbuilt, || false));
        assert!(none.adopt_rows(&old.pyramid, || true));
        assert!(none.finish().adopted().is_none());
    }

    /// **A box of ground names the texels under it**: the rect covering a latitude/longitude box at
    /// level 0, clipped to the window — how a tile's arrival becomes work.
    #[test]
    fn a_box_of_ground_names_its_texels() {
        let w = data_step_window(-106.004, -105.996);
        let dpt = w.deg_per_texel();
        // A box inside the window: its corners' texels bound the rect.
        let (lat_s, lat_n) = (40.000 - 3.5 * dpt[1], 40.000 + 2.5 * dpt[1]);
        let (lon_w, lon_e) = (-106.000 - 4.5 * dpt[0], -106.000 + 1.5 * dpt[0]);
        let r = w
            .rect_covering_deg(lat_s, lat_n, lon_w, lon_e)
            .expect("inside");
        let (xw, ys) = w.texel_at_level0(lat_s + 1e-9, lon_w + 1e-9);
        let (xe, yn) = w.texel_at_level0(lat_n - 1e-9, lon_e - 1e-9);
        assert_eq!((r.x, r.y), (xw, yn));
        assert_eq!((r.x + r.w - 1, r.y + r.h - 1), (xe, ys));
        // A box larger than the window is the window.
        let all = w.rect_covering_deg(0.0, 80.0, -120.0, -90.0).unwrap();
        assert_eq!((all.x, all.y, all.w, all.h), (0, 0, w.w, w.h));
        // A box beside the window names nothing.
        assert!(w.rect_covering_deg(41.0, 42.0, -106.0, -105.0).is_none());
        assert!(w.rect_covering_deg(39.0, 41.0, -100.0, -99.0).is_none());
    }
    /// docs/46 row 102: a window opened inside the one before it, on a finer grid, shows the
    /// older window's texels until its own are built — not the far field's.
    #[test]
    fn a_finer_window_begins_from_the_window_before_it() {
        let base = BaseGrid { w: 8, h: 4 };
        let a = Window {
            base,
            sub: 64,
            x0: 128,
            y0: 64,
            w: 128,
            h: 64,
            levels: 4,
        };
        let mut old = Build::new(a, R, |_, _| ([0.0; 3], 3));
        for l in 0..4u32 {
            let lw = a.at_level(l);
            let level = &mut old.pyramid.levels[l as usize];
            for y in 0..lw.h {
                for x in 0..lw.w {
                    let (lat, lon) = lw.centre(x, y);
                    let i = level.idx(x, y);
                    level.albedo[i] = [lon as f32, 0.0, 0.0];
                    level.mean_slope[i] = [lat as f32, 0.0];
                    level.slope_var[i] = 1.0;
                }
            }
        }
        // The middle half of that ground at twice the resolution.
        let b = Window {
            base,
            sub: 128,
            x0: 2 * 128 + 64,
            y0: 2 * 64 + 32,
            w: 128,
            h: 64,
            levels: 4,
        };
        let far = Unbuilt {
            cover: None,
            albedo: [9.0; 3],
            material: 7,
            mean_slope: [0.0; 2],
            slope_var: 0.0,
        };
        let new = Build::new_showing(b, R, |lat, lon, deg| {
            old.pyramid.read(lat, lon, deg).unwrap_or(far)
        });
        let dpt = b.deg_per_texel();
        let level = &new.pyramid.levels[0];
        for y in 0..b.h {
            for x in 0..b.w {
                let (lat, lon) = b.centre(x, y);
                let i = level.idx(x, y);
                assert!(
                    (level.albedo[i][0] as f64 - lon).abs() <= 2.0 * dpt[0],
                    "({x},{y}) shows {} where the window before showed {lon}",
                    level.albedo[i][0]
                );
                assert!((level.mean_slope[i][0] as f64 - lat).abs() <= 2.0 * dpt[1]);
                assert_eq!(level.slope_var[i], 1.0);
                assert_eq!(level.material[i], 3);
            }
        }
    }
    /// What opening a window costs before any texel is built (`--ignored --nocapture`, release).
    #[test]
    #[ignore]
    fn what_opening_a_window_costs() {
        let base = BaseGrid { w: 8, h: 4 };
        let w = Window {
            base,
            sub: 1 << 14,
            x0: 40_000,
            y0: 20_000,
            w: 1536,
            h: 1024,
            levels: 8,
        };
        let u = Unbuilt {
            cover: None,
            albedo: [0.5; 3],
            material: 1,
            mean_slope: [0.1; 2],
            slope_var: 0.2,
        };
        let t = std::time::Instant::now();
        let old = Build::new_showing(w, R, |_, _, _| u);
        let structure = t.elapsed();
        let finer = Window {
            sub: 1 << 15,
            x0: 80_000 + 768,
            y0: 40_000 + 512,
            ..w
        };
        let t = std::time::Instant::now();
        let new = Build::new_showing(finer, R, |la, lo, d| {
            old.pyramid.read(la, lo, d).unwrap_or(u)
        });
        let reading = t.elapsed();
        let t = std::time::Instant::now();
        let blank: Vec<Level> = (0..8).map(|l| Level::blank(1536 >> l, 1024 >> l)).collect();
        let alloc = t.elapsed();
        println!(
            "1536x1024: allocation {alloc:?}; with a constant answer {structure:?}; reading the window before {reading:?} ({} {})",
            new.pyramid.levels[0].slope_var[5], blank.len()
        );
    }
    /// docs/46 row 102: a window filled a few rows at a time is the window filled at once.
    #[test]
    fn a_window_filled_in_slices_is_the_window_filled_at_once() {
        let w = Window {
            base: BaseGrid { w: 8, h: 4 },
            sub: 64,
            x0: 128,
            y0: 64,
            w: 128,
            h: 64,
            levels: 4,
        };
        let u = |lat: f64, lon: f64, deg: f64| Unbuilt {
            cover: None,
            albedo: [lon as f32, lat as f32, deg as f32],
            material: (lon.abs() as u16) % 5,
            mean_slope: [lat as f32, lon as f32],
            slope_var: deg as f32,
        };
        let whole = Build::new_showing(w, R, u);
        let mut f = Filling::new(w, R);
        let mut slices = 0;
        loop {
            let mut rows = 0;
            slices += 1;
            if f.advance(u, || {
                rows += 1;
                rows >= 3
            }) {
                break;
            }
        }
        assert!(slices > 20, "{slices} slices");
        assert_eq!(f.finish().pyramid.levels, whole.pyramid.levels);
    }
    /// **A far field made a row at a time is the far field made at once** (docs/46 row 115):
    /// the builder a frame's slice drives, stopped after every row it combines, ends with the
    /// same levels as `from_samples`, to the bit. And it combines nothing before the finest
    /// level is whole.
    #[test]
    fn a_far_field_raised_a_row_at_a_time_is_the_far_field_raised_at_once() {
        let (w, h, radius) = (64u32, 32u32, 1_737_400.0);
        let window = Window::globe(w, h);
        let sample = |lat: f64, lon: f64| Sample {
            cover: None,
            height_m: 900.0 * (lat.to_radians() * 7.0).sin() * (lon.to_radians() * 5.0).cos(),
            albedo: [0.1 + (lat / 400.0) as f32, 0.2, 0.3 + (lon / 900.0) as f32],
            material: ((lat + lon).abs() as u16) % 3,
            slope_var: (lat.abs() / 900.0) as f32,
        };
        let whole = Pyramid::from_samples(window, radius, sample);
        let mut r = Raising::new(window);
        let mut stops = 0usize;
        for y in 0..h {
            assert!(
                !r.raise(radius, &|| true),
                "nothing is combined before row {y} is in"
            );
            let row: Vec<Sample> = (0..w)
                .map(|x| {
                    let (lat, lon) = window.centre(x, y);
                    sample(lat, lon)
                })
                .collect();
            r.add_row(radius, &row);
        }
        while !r.raise(radius, &|| true) {
            stops += 1;
            assert!(stops < 10_000, "the pyramid is never whole");
        }
        assert!(stops > 10, "it was stopped between rows: {stops} times");
        assert_eq!(r.pyramid.levels.len(), whole.levels.len());
        for (l, (a, b)) in r.pyramid.levels.iter().zip(&whole.levels).enumerate() {
            assert!(a == b, "level {l} differs");
        }
    }

    /// **A built piece given a strip of rows at a time is the piece given at once**, and
    /// the strips are sized to what is left of the slice (docs/46 row 115): given in one go
    /// after the slice was spent, one piece was 6 ms of a frame at 6,940 m.
    #[test]
    fn a_piece_given_in_strips_inside_the_slice_is_the_piece_given_at_once() {
        let piece = Rect {
            x: 3,
            y: 5,
            w: 70,
            h: 42,
        };
        // No time, no rows; unmeasured, one row; measured, the whole rows the time covers
        // and never a row more; never more than the piece has.
        assert_eq!(rows_that_fit(0.0, 0.002, piece), 0);
        assert_eq!(rows_that_fit(-1.0, 0.0, piece), 0);
        assert_eq!(rows_that_fit(5.0, 0.0, piece), 1);
        for (left, cost) in [
            (0.1, 0.002),
            (0.14, 0.002),
            (1.0, 0.002),
            (3.3, 0.0007),
            (50.0, 0.002),
        ] {
            let rows = rows_that_fit(left, cost, piece);
            assert!(rows <= piece.h);
            assert!(
                f64::from(rows * piece.w) * cost <= left,
                "{rows} rows at {cost} ms a texel pass {left} ms"
            );
            assert!(
                rows == piece.h || f64::from((rows + 1) * piece.w) * cost > left,
                "{rows} rows where another fits in {left} ms"
            );
        }
        assert_eq!(
            rows_that_fit(0.1, 0.002, piece),
            0,
            "a row that does not fit waits"
        );

        let w = data_step_window(-106.004, -105.996);
        let (s, n) = (w.centre(0, w.h * 5 / 8).0, w.centre(0, w.h * 3 / 8).0);
        let (wl, el) = (w.centre(w.w * 3 / 8, 0).1, w.centre(w.w * 5 / 8, 0).1);
        let inside = move |la: f64, lo: f64| la > s && la < n && lo > wl && lo < el;
        let early = |_: f64, lo: f64, _: f64| Unbuilt {
            cover: None,
            albedo: [(lo + 106.1) as f32; 3],
            material: 1,
            mean_slope: [0.0; 2],
            slope_var: 0.0,
        };
        let late = |la: f64, lo: f64, d: f64| {
            if inside(la, lo) {
                Unbuilt {
                    cover: None,
                    albedo: [9.0; 3],
                    material: 2,
                    mean_slope: [1.0; 2],
                    slope_var: 3.0,
                }
            } else {
                early(la, lo, d)
            }
        };
        let mut at_once = Filling::new(w, R);
        assert!(at_once.advance(early, || false));
        let touched_at_once = at_once.reread(s, n, wl, el, 0.0, late);
        // docs/46 row 118, 4e: what a piece costs is the texels of THIS window it touches:
        // nothing for ground outside it, and the more the more of it the piece holds.
        assert!(touched_at_once > 0);
        let span = n - s;
        assert_eq!(
            at_once.reread(n + 50.0 * span, n + 51.0 * span, wl, el, 0.0, late),
            0,
            "a piece of ground outside the window touches none of it"
        );
        assert!(
            at_once.reread(
                s - 50.0 * span,
                n + 50.0 * span,
                wl - 1.0,
                el + 1.0,
                0.0,
                early
            ) > touched_at_once,
            "a piece that holds the window touches more of it than a piece inside it"
        );
        at_once.reread(
            s - 50.0 * span,
            n + 50.0 * span,
            wl - 1.0,
            el + 1.0,
            0.0,
            late,
        );
        at_once.reread(s, n, wl, el, 0.0, late);
        let at_once = at_once.finish().pyramid;
        let mut strips = Filling::new(w, R);
        assert!(strips.advance(early, || false));
        let step = (n - s) / 7.0;
        for k in 0..7 {
            strips.reread(
                n - (k + 1) as f64 * step,
                n - k as f64 * step,
                wl,
                el,
                0.0,
                late,
            );
        }
        let strips = strips.finish().pyramid;
        for l in 0..w.levels() as usize {
            assert!(strips.levels[l] == at_once.levels[l], "level {l} differs");
        }
    }

    /// ★ **A level's cover means have their room once, as its colours do** (docs/46 row 118,
    /// 4e). The room was made a row at a time and grew by doubling: at rows 128, 256 and 512
    /// of a 1536-wide level every mean held was copied to the new room in one row's work
    /// (measured 5.3, 11.8 and 24.2 ms, the one frame over the bound left at a pose). Rows
    /// After the first row the room is the whole level's.
    #[test]
    fn a_levels_cover_means_have_their_room_once() {
        let mut level = Level::reserved(64, 300);
        level.grow_rows(1);
        level.set_cover(0, &[[0.25; 4]; COVER_LAYERS]);
        for layer in &level.cover {
            assert!(
                layer.capacity() >= 64 * 300,
                "after one row the cover has room for {} texels of {}",
                layer.capacity(),
                64 * 300
            );
        }
        for rows in 2..=300 {
            level.grow_rows(rows);
            level.set_cover(level.idx(63, rows - 1), &[[0.5; 4]; COVER_LAYERS]);
        }
        assert_eq!(level.cover_at(0)[0], [0.25; 4]);
        assert_eq!(level.cover_at(level.idx(63, 299))[3], [0.5; 4]);
        assert_eq!(level.cover[0].len(), 64 * 300);
    }
}
