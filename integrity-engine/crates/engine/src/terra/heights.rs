//! **A body's height field as a pyramid** (docs/73 §8 rule 3, §8.3).
//!
//! Any body supplies a height field: heights above its datum sphere on a global grid of samples,
//! with a resolution. This module turns that into levels, each the integral of the one below it:
//!
//! - a texel's **height** is the area-weighted mean of its four children's;
//! - a texel's **slope variance** is what its children knew of the shape below them plus how their
//!   own slopes differ from one another — the law of total variance, by the one rule the
//!   appearance pyramid uses ([`crate::terra::pyramid::combine_slopes`]).
//!
//! A level's **mean slope is carried while the levels are built and not written down.** The law
//! of total variance is exact only about the true mean of the children's slopes, so a reduction
//! carries that mean ([`Level::slope_at`]). What is written is three bytes a texel, height and
//! variance; a reader takes the forward difference of the level's own heights for the slope it
//! draws. The two differ in the second order (an area-weighted mean of heights is not the height
//! at the middle), which is a statement about HOW a level is shown and is why the variance is
//! not computed from the written heights.
//!
//! Nothing here knows which body it is. The grid says where its first column starts
//! (`west_deg`) and the radius of the datum; Earth's and the Moon's are two inputs.

/// A global grid of samples: `w × h` texels, row 0 against the north pole, column 0 starting at
/// `west_deg` and running east. Texel `(x, y)` covers `360/w` by `180/h` degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub w: u32,
    pub h: u32,
    pub west_deg: f64,
    /// The datum sphere's radius, metres.
    pub radius_m: f64,
}

impl Grid {
    /// The grid one level up: half as many texels each way.
    pub fn coarser(&self) -> Option<Grid> {
        (self.w % 2 == 0 && self.h % 2 == 0 && self.w >= 2 && self.h >= 2).then(|| Grid {
            w: self.w / 2,
            h: self.h / 2,
            ..*self
        })
    }

    /// The latitude of row `y`'s centre, degrees.
    pub fn lat_deg(&self, y: u32) -> f64 {
        90.0 - (y as f64 + 0.5) * 180.0 / self.h as f64
    }

    /// **How many columns east spans one north–south step in row `y`**: 1 over most of the
    /// body, more toward the poles. Never more than a quarter of the way round, which only the
    /// row against a pole reaches. DECLARED (docs/46 row 101): where that reach is a visible
    /// arc θ of the row's circle, "east" turns through θ across it, and the slope stated there
    /// can exceed the ground's by up to √(1 + sin(θ/2)) — 1.31 in the row against a pole, 1%
    /// where the arc is 2°. The last few rows of a grid; the honest answer is a difference
    /// taken across the pole, which nothing here does yet.
    pub fn east_stride(&self, y: u32) -> u32 {
        let t = self.texel_m(y);
        ((t[1] / t[0]).round() as u32).clamp(1, (self.w / 4).max(1))
    }

    /// A texel of row `y`, metres: `[east–west, north–south]`.
    pub fn texel_m(&self, y: u32) -> [f64; 2] {
        let ns = std::f64::consts::PI * self.radius_m / self.h as f64;
        let ew = std::f64::consts::TAU * self.radius_m / self.w as f64
            * self.lat_deg(y).to_radians().cos().abs().max(1e-9);
        [ew, ns]
    }
}

/// One level: every texel's mean height above the datum (metres) and the slope variance of the
/// ground below the texel's own step (rise over run squared, both axes summed), with the mean
/// slope its children had. A level of bare measurements has empty `mean_slope` and `slope_var`:
/// its slope is the forward difference of its heights, and it knows nothing finer.
#[derive(Clone, Debug)]
pub struct Level {
    pub grid: Grid,
    pub height_m: Vec<f32>,
    pub mean_slope: Vec<[f32; 2]>,
    pub slope_var: Vec<f32>,
}

impl Level {
    /// A level of measurements: the heights and nothing below them.
    pub fn measured(grid: Grid, height_m: Vec<f32>) -> Level {
        assert_eq!(height_m.len(), grid.w as usize * grid.h as usize);
        Level {
            grid,
            height_m,
            mean_slope: Vec::new(),
            slope_var: Vec::new(),
        }
    }

    #[inline]
    fn idx(&self, x: u32, y: u32) -> usize {
        y as usize * self.grid.w as usize + x as usize
    }

    #[inline]
    pub fn var_at(&self, x: u32, y: u32) -> f32 {
        if self.slope_var.is_empty() {
            0.0
        } else {
            self.slope_var[self.idx(x, y)]
        }
    }

    /// **The mean slope of texel `(x, y)`, `(east, north)`, rise over run.** For a level of
    /// measurements, the forward difference to the texel east of it (around the grid's seam) and
    /// the texel north of it; the northernmost row has nothing north of it and no northward
    /// slope. For a reduced level, the mean its children had.
    #[inline]
    pub fn slope_at(&self, x: u32, y: u32) -> [f64; 2] {
        if !self.mean_slope.is_empty() {
            let s = self.mean_slope[self.idx(x, y)];
            return [s[0] as f64, s[1] as f64];
        }
        self.measured_slope(x, y, self.grid.texel_m(y))
    }

    /// The forward difference of the measurements, over the SAME distance both ways. A grid of
    /// equal angles crowds its columns together toward the poles (the row against a pole has
    /// them centimetres apart), and a difference taken across that gap divides the measurement's
    /// own rounding by nearly nothing. The grid resolves the ground at its north–south step and
    /// no finer, so the eastward difference reaches as many columns as span that step
    /// ([`Grid::east_stride`]).
    #[inline]
    fn measured_slope(&self, x: u32, y: u32, size: [f64; 2]) -> [f64; 2] {
        let k = self.grid.east_stride(y);
        let here = self.height_m[self.idx(x, y)] as f64;
        let east = self.height_m[self.idx((x + k) % self.grid.w, y)] as f64;
        let north = if y == 0 {
            here
        } else {
            self.height_m[self.idx(x, y - 1)] as f64
        };
        [
            (east - here) / (size[0] * k as f64),
            (north - here) / size[1],
        ]
    }

    /// **The level above this one**, or `None` when the grid cannot be halved. Rows are
    /// independent, so they are shared among the machine's threads; the answer does not depend
    /// on how.
    pub fn reduce(&self) -> Option<Level> {
        let up = self.grid.coarser()?;
        let (uw, uh) = (up.w as usize, up.h as usize);
        let mut height_m = vec![0f32; uw * uh];
        let mut mean_slope = vec![[0f32; 2]; uw * uh];
        let mut slope_var = vec![0f32; uw * uh];
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let rows_each = uh.div_ceil(threads).max(1);
        std::thread::scope(|scope| {
            let parts = height_m
                .chunks_mut(rows_each * uw)
                .zip(mean_slope.chunks_mut(rows_each * uw))
                .zip(slope_var.chunks_mut(rows_each * uw))
                .enumerate();
            for (part, ((hs, ss), vs)) in parts {
                scope.spawn(move || {
                    for (r, ((hrow, srow), vrow)) in hs
                        .chunks_mut(uw)
                        .zip(ss.chunks_mut(uw))
                        .zip(vs.chunks_mut(uw))
                        .enumerate()
                    {
                        let y = (part * rows_each + r) as u32;
                        self.reduce_row(y, hrow, srow, vrow);
                    }
                });
            }
        });
        Some(Level {
            grid: up,
            height_m,
            mean_slope,
            slope_var,
        })
    }

    /// Row `y` of the level above: each texel from its four children.
    fn reduce_row(&self, y: u32, height: &mut [f32], slope: &mut [[f32; 2]], var: &mut [f32]) {
        // A northern child is narrower than a southern one (or wider, south of the equator).
        let (t_n, t_s) = (self.grid.texel_m(2 * y), self.grid.texel_m(2 * y + 1));
        let (a_n, a_s) = (t_n[0] * t_n[1], t_s[0] * t_s[1]);
        let total = 2.0 * (a_n + a_s);
        let measured = self.mean_slope.is_empty();
        for x in 0..height.len() as u32 {
            let kids = [
                (2 * x, 2 * y, a_n, t_n),
                (2 * x + 1, 2 * y, a_n, t_n),
                (2 * x, 2 * y + 1, a_s, t_s),
                (2 * x + 1, 2 * y + 1, a_s, t_s),
            ];
            let mut h = 0.0;
            let mut moments = [([0.0f64; 2], 0.0f64, 0.0f64); 4];
            for (k, &(cx, cy, a, size)) in kids.iter().enumerate() {
                h += self.height_m[self.idx(cx, cy)] as f64 * a / total;
                let s = if measured {
                    self.measured_slope(cx, cy, size)
                } else {
                    self.slope_at(cx, cy)
                };
                moments[k] = (s, self.var_at(cx, cy) as f64, a);
            }
            let (mean, v) = crate::terra::pyramid::combine_slopes(&moments);
            height[x as usize] = h as f32;
            slope[x as usize] = [mean[0] as f32, mean[1] as f32];
            var[x as usize] = v as f32;
        }
    }
}

/// How a level is written down: three bytes a texel. Two are the height as a signed count of
/// `height_step_m`; one is the slope variance on a logarithmic scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Encoding {
    /// Metres per count of height. A body's own choice: its relief must fit ±32,767 counts.
    pub height_step_m: f64,
}

/// The smallest and largest slope variance a code can state: RMS slopes of 1 in 10,000 and of
/// 10 (84°). Code 0 is exactly zero; codes 1–255 run between these on a logarithmic scale, so one
/// step is a factor `(VAR_MAX/VAR_MIN)^(1/254)` = 1.095 in variance, 4.6% in RMS slope.
pub const VAR_MIN: f64 = 1.0e-8;
pub const VAR_MAX: f64 = 1.0e2;

impl Encoding {
    pub fn height_code(&self, height_m: f64) -> i16 {
        (height_m / self.height_step_m)
            .round()
            .clamp(i16::MIN as f64, i16::MAX as f64) as i16
    }

    pub fn height_m(&self, code: i16) -> f64 {
        code as f64 * self.height_step_m
    }

    pub fn var_code(var: f64) -> u8 {
        if !(var > 0.0) {
            return 0;
        }
        let t = (var.clamp(VAR_MIN, VAR_MAX) / VAR_MIN).ln() / (VAR_MAX / VAR_MIN).ln();
        1 + (t * 254.0).round() as u8
    }

    pub fn var(code: u8) -> f64 {
        if code == 0 {
            0.0
        } else {
            VAR_MIN * (VAR_MAX / VAR_MIN).powf((code - 1) as f64 / 254.0)
        }
    }
}

/// The side of a tile, texels. A tile is written one texel larger each way ([`TILE_SPAN`]): it
/// carries the row NORTH of its first row and the column EAST of its last, so a reader can take
/// every one of its texels' forward differences without a second tile.
pub const TILE: u32 = 256;
pub const TILE_SPAN: u32 = TILE + 1;

/// **Tile `(tx, ty)` of a level, as bytes**: `TILE_SPAN × TILE_SPAN` texels of three bytes —
/// the height's count, high byte then low (two's complement), then the variance code. Row 0 is
/// the row north of the tile (the tile's own first row again at the north pole); the last column
/// is the column east of it, around the seam. Texels past the grid's south or east repeat the
/// last one.
pub fn tile_bytes(level: &Level, enc: Encoding, tx: u32, ty: u32) -> Vec<u8> {
    let g = level.grid;
    let mut out = Vec::with_capacity((TILE_SPAN * TILE_SPAN * 3) as usize);
    for r in 0..TILE_SPAN {
        // Tile row r is grid row ty·TILE + r − 1.
        let y = ((ty * TILE + r) as i64 - 1).clamp(0, g.h as i64 - 1) as u32;
        for c in 0..TILE_SPAN {
            let x = (tx * TILE + c) % g.w;
            let i = y as usize * g.w as usize + x as usize;
            let h = enc.height_code(level.height_m[i] as f64).to_be_bytes();
            out.extend_from_slice(&[h[0], h[1], Encoding::var_code(level.var_at(x, y) as f64)]);
        }
    }
    out
}

/// How many tiles a grid is across and down.
pub fn tiles_of(grid: &Grid) -> (u32, u32) {
    (grid.w.div_ceil(TILE), grid.h.div_ceil(TILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(w: u32, h: u32) -> Grid {
        Grid {
            w,
            h,
            west_deg: -180.0,
            radius_m: 1.0e6,
        }
    }

    /// Relief with structure at every scale the grid holds, deterministic.
    fn rough(g: Grid) -> Level {
        let mut v = Vec::with_capacity((g.w * g.h) as usize);
        for y in 0..g.h {
            for x in 0..g.w {
                let (a, b) = (x as f64, y as f64);
                v.push(
                    (900.0 * (a * 0.7).sin() * (b * 0.45).cos()
                        + 300.0 * (a * 2.9 + b * 1.7).sin()
                        + 40.0 * ((a * 12.9898 + b * 78.233).sin() * 43758.5453).fract())
                        as f32,
                );
            }
        }
        Level::measured(g, v)
    }

    /// ★ **A LEVEL IS THE INTEGRAL OF THE ONE BELOW IT** — two reductions say what one look at
    /// all sixteen finest texels says: their area-weighted mean height, and the variance of their
    /// sixteen slopes about the area-weighted mean slope. Fails if the reduction drops the
    /// between-children term (the answer then changes with the number of steps taken).
    #[test]
    fn two_reductions_are_the_integral_over_the_sixteen_texels() {
        let fine = rough(grid(64, 32));
        let top = fine.reduce().unwrap().reduce().unwrap();
        assert_eq!((top.grid.w, top.grid.h), (16, 8));
        let mut worst_h = 0.0f64;
        let mut worst_v = 0.0f64;
        for y in 0..top.grid.h {
            for x in 0..top.grid.w {
                let (mut wsum, mut h, mut s) = (0.0, 0.0, [0.0; 2]);
                for dy in 0..4 {
                    for dx in 0..4 {
                        let (cx, cy) = (4 * x + dx, 4 * y + dy);
                        let t = fine.grid.texel_m(cy);
                        let a = t[0] * t[1];
                        let sl = fine.slope_at(cx, cy);
                        wsum += a;
                        h += a * fine.height_m[fine.idx(cx, cy)] as f64;
                        s[0] += a * sl[0];
                        s[1] += a * sl[1];
                    }
                }
                let (h, s) = (h / wsum, [s[0] / wsum, s[1] / wsum]);
                let mut var = 0.0;
                for dy in 0..4 {
                    for dx in 0..4 {
                        let (cx, cy) = (4 * x + dx, 4 * y + dy);
                        let t = fine.grid.texel_m(cy);
                        let sl = fine.slope_at(cx, cy);
                        var +=
                            t[0] * t[1] / wsum * ((sl[0] - s[0]).powi(2) + (sl[1] - s[1]).powi(2));
                    }
                }
                let i = top.idx(x, y);
                worst_h = worst_h.max((top.height_m[i] as f64 - h).abs());
                worst_v = worst_v.max((top.slope_var[i] as f64 - var).abs() / var.max(1e-30));
                assert!(var > 0.0);
            }
        }
        // f32 storage of the middle level's slopes: a few parts in a million.
        assert!(worst_h < 1e-2, "mean height off by {worst_h} m");
        assert!(worst_v < 1e-4, "variance off by a fraction {worst_v}");
    }

    /// A slope that is the same everywhere has no variance at any level, and its height's mean
    /// is its height at the middle.
    #[test]
    fn a_plane_has_no_roughness_at_any_level() {
        // A uniform northward tilt: the same rise per row everywhere.
        let g = grid(32, 16);
        let step = g.texel_m(0)[1];
        let mut v = Vec::new();
        for y in 0..g.h {
            for _ in 0..g.w {
                v.push((-(y as f64) * step * 0.1) as f32);
            }
        }
        let mut level = Level::measured(g, v);
        while let Some(up) = level.reduce() {
            // Away from the pole row, which has no northward slope to state.
            for y in 1..up.grid.h {
                for x in 0..up.grid.w {
                    assert!(
                        up.var_at(x, y) < 1e-9,
                        "level {}: {}",
                        up.grid.w,
                        up.var_at(x, y)
                    );
                }
            }
            level = up;
        }
        assert_eq!(level.grid.h, 1);
    }

    /// ★ **A SLOPE IS MEASURED OVER THE GRID'S RESOLUTION, NOT ITS COLUMN SPACING.** A gentle
    /// tilt of the whole body (slope at most 1 in 1,000 anywhere), written down to the metre as
    /// measurements are: no texel's slope may exceed the tilt by more than that rounding over
    /// one step. Differencing adjacent columns fails this in the rows near a pole, where the
    /// metre of rounding is divided by a column spacing of tens of metres (0.013 in row 0).
    #[test]
    fn a_slope_near_a_pole_is_the_grounds_not_the_rounding() {
        let g = grid(512, 256);
        let mut v = Vec::new();
        for y in 0..g.h {
            for x in 0..g.w {
                let lon = (x as f64 + 0.5) / g.w as f64 * std::f64::consts::TAU;
                v.push((1000.0 * lon.sin() * g.lat_deg(y).to_radians().cos()).round() as f32);
            }
        }
        let level = Level::measured(g, v);
        for y in 0..g.h {
            // 1e-3 of tilt, by the declared factor for this row's reach (`Grid::east_stride`),
            // plus a metre of rounding over a 12.3 km step each way (1.5e-4).
            let arc = g.east_stride(y) as f64 / g.w as f64 * std::f64::consts::TAU;
            let bound = 1.0e-3 * (1.0 + (arc / 2.0).sin()).sqrt() + 1.5e-4;
            for x in 0..g.w {
                let s = level.slope_at(x, y);
                let m = (s[0] * s[0] + s[1] * s[1]).sqrt();
                assert!(m < bound, "row {y}: slope {m} against {bound}");
            }
        }
        // And the level above knows no roughness the tilt does not have. A child's stated
        // slope is off the ground's by at most the turn of "east" across its reach (the tilt
        // times sin(θ/2)) and the rounding (1.5e-4 each way); the variance among four children
        // is at most that squared.
        let up = level.reduce().unwrap();
        for y in 0..up.grid.h {
            let arc = g.east_stride(2 * y).max(g.east_stride(2 * y + 1)) as f64 / g.w as f64
                * std::f64::consts::TAU;
            let off = 1.0e-3 * (arc / 2.0).sin() + 1.5e-4 * std::f64::consts::SQRT_2;
            for x in 0..up.grid.w {
                let v = up.var_at(x, y) as f64;
                assert!(
                    v < off * off,
                    "row {y}: slope variance {v} against {}",
                    off * off
                );
            }
        }
    }

    /// The written form states a height to half its step and a variance to half a code's ratio,
    /// and a tile carries its north row and east column.
    #[test]
    fn a_tile_reads_back_within_its_encodings_steps() {
        let enc = Encoding { height_step_m: 0.5 };
        for h in [-9114.5, -0.2, 0.0, 0.26, 10757.0] {
            assert!((enc.height_m(enc.height_code(h)) - h).abs() <= 0.25 + 1e-9);
        }
        assert_eq!(Encoding::var_code(0.0), 0);
        assert_eq!(Encoding::var(0), 0.0);
        let ratio = (VAR_MAX / VAR_MIN).powf(1.0 / 254.0);
        for v in [1e-8, 3.3e-5, 0.02, 0.9, 100.0] {
            let back = Encoding::var(Encoding::var_code(v));
            assert!(
                back / v <= ratio.sqrt() * (1.0 + 1e-9) && v / back <= ratio.sqrt() * (1.0 + 1e-9)
            );
        }
        // 512 × 256: two tiles across, one down.
        let level = rough(grid(512, 256)).reduce().unwrap();
        let level = Level {
            grid: grid(256, 128),
            ..level
        };
        assert_eq!(tiles_of(&level.grid), (1, 1));
        let fine = rough(grid(512, 256));
        assert_eq!(tiles_of(&fine.grid), (2, 1));
        let enc = Encoding { height_step_m: 1.0 };
        let t = tile_bytes(&fine, enc, 1, 0);
        assert_eq!(t.len(), (TILE_SPAN * TILE_SPAN * 3) as usize);
        let at = |r: u32, c: u32| {
            let i = ((r * TILE_SPAN + c) * 3) as usize;
            enc.height_m(i16::from_be_bytes([t[i], t[i + 1]]))
        };
        // Row 1 is the tile's first row (grid row 0); row 0 repeats it at the pole.
        assert_eq!(at(0, 5), at(1, 5));
        assert!((at(1, 5) - fine.height_m[fine.idx(256 + 5, 0)] as f64).abs() <= 0.5);
        assert!((at(40, 7) - fine.height_m[fine.idx(256 + 7, 39)] as f64).abs() <= 0.5);
        // The last column is the column east of the tile: around the seam, grid column 0.
        assert!((at(40, 256) - fine.height_m[fine.idx(0, 39)] as f64).abs() <= 0.5);
    }
}
