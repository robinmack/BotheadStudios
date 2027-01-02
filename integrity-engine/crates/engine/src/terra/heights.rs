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
    /// The part of the grid this level holds, `(first column, first row, columns, rows)`,
    /// where a measurement covers only part of a body; `None` when it holds the whole grid.
    /// Heights, slopes and variances are stored for that part alone, row-major.
    pub part: Option<(u32, u32, u32, u32)>,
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
            part: None,
            height_m,
            mean_slope: Vec::new(),
            slope_var: Vec::new(),
        }
    }

    /// **The measured part of a grid** (docs/46 row 114): `height_m` is the `w × h` texels
    /// whose north-west one is column `x0`, row `y0` of `grid`. Slopes at the part's east
    /// column and north row have no neighbour and are taken as flat there, so a caller
    /// writes only tiles that keep clear of those edges.
    pub fn measured_part(grid: Grid, part: (u32, u32, u32, u32), height_m: Vec<f32>) -> Level {
        let (x0, y0, w, h) = part;
        assert!(x0 + w <= grid.w && y0 + h <= grid.h);
        assert_eq!(height_m.len(), w as usize * h as usize);
        Level {
            grid,
            part: Some(part),
            height_m,
            mean_slope: Vec::new(),
            slope_var: Vec::new(),
        }
    }

    /// Whether the level holds texel `(x, y)` of its grid.
    #[inline]
    pub fn holds(&self, x: u32, y: u32) -> bool {
        self.part
            .is_none_or(|(x0, y0, w, h)| x >= x0 && x < x0 + w && y >= y0 && y < y0 + h)
    }

    #[inline]
    fn idx(&self, x: u32, y: u32) -> usize {
        match self.part {
            None => y as usize * self.grid.w as usize + x as usize,
            Some((x0, y0, w, _)) => (y - y0) as usize * w as usize + (x - x0) as usize,
        }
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
        let east_x = (x + k) % self.grid.w;
        let east = if self.holds(east_x, y) {
            self.height_m[self.idx(east_x, y)] as f64
        } else {
            here
        };
        let north = if y == 0 || !self.holds(x, y - 1) {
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
        // A part halves with its grid, and must sit on even texels to do so.
        let part = match self.part {
            None => None,
            Some((x0, y0, w, h)) => {
                if x0 % 2 != 0 || y0 % 2 != 0 || w % 2 != 0 || h % 2 != 0 || w < 2 || h < 2 {
                    return None;
                }
                Some((x0 / 2, y0 / 2, w / 2, h / 2))
            }
        };
        let (ux0, uy0, uw, uh) = part.map_or((0, 0, up.w as usize, up.h as usize), |p| {
            (p.0, p.1, p.2 as usize, p.3 as usize)
        });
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
                        let y = uy0 + (part * rows_each + r) as u32;
                        self.reduce_row(ux0, y, hrow, srow, vrow);
                    }
                });
            }
        });
        Some(Level {
            grid: up,
            part,
            height_m,
            mean_slope,
            slope_var,
        })
    }

    /// Row `y` of the level above: each texel from its four children.
    fn reduce_row(
        &self,
        x0: u32,
        y: u32,
        height: &mut [f32],
        slope: &mut [[f32; 2]],
        var: &mut [f32],
    ) {
        // A northern child is narrower than a southern one (or wider, south of the equator).
        let (t_n, t_s) = (self.grid.texel_m(2 * y), self.grid.texel_m(2 * y + 1));
        let (a_n, a_s) = (t_n[0] * t_n[1], t_s[0] * t_s[1]);
        let total = 2.0 * (a_n + a_s);
        let measured = self.mean_slope.is_empty();
        for at in 0..height.len() as u32 {
            let x = x0 + at;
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
            height[at as usize] = h as f32;
            slope[at as usize] = [mean[0] as f32, mean[1] as f32];
            var[at as usize] = v as f32;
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
        // The 256 values, worked out once: a reader decodes four of these per point, and the
        // power was most of what a point cost (371 ns an answer before, measured 2026-12-22).
        static TABLE: std::sync::OnceLock<[f64; 256]> = std::sync::OnceLock::new();
        TABLE.get_or_init(|| {
            let mut t = [0.0; 256];
            for (code, v) in t.iter_mut().enumerate().skip(1) {
                *v = VAR_MIN * (VAR_MAX / VAR_MIN).powf((code - 1) as f64 / 254.0);
            }
            t
        })[code as usize]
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
            let i = level.idx(x, y);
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

/// One level of a written pyramid, as its manifest states it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelInfo {
    /// The level's number in the pyramid. It names the tiles' folder. 0 is the grid measured
    /// over the whole body; each level above it is half the one before, and a NEGATIVE level
    /// is a finer measurement, twice the one above it (docs/46 row 114).
    pub level: i32,
    pub grid: Grid,
    /// The tiles the level has, `(first row, last row, first column, last column)`, where a
    /// measurement covers only part of the body; `None` where it has them all. No tile
    /// outside it is ever asked for.
    pub held: Option<(u32, u32, u32, u32)>,
}

impl LevelInfo {
    /// Whether the level has this tile at all.
    pub fn has(&self, row: u32, col: u32) -> bool {
        self.held
            .is_none_or(|(r0, r1, c0, c1)| row >= r0 && row <= r1 && col >= c0 && col <= c1)
    }
}

/// **What a written pyramid says about itself** (`manifest.json` beside the tiles): the datum,
/// where column 0 starts, how a texel is written, and the levels that exist, finest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    pub enc: Encoding,
    pub levels: Vec<LevelInfo>,
}

impl Manifest {
    pub fn parse(json: &str) -> Result<Manifest, String> {
        let v: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let num = |v: &serde_json::Value, k: &str| {
            v.get(k)
                .and_then(|x| x.as_f64())
                .ok_or(format!("height manifest: no number `{k}`"))
        };
        let radius_m = num(&v, "datum_radius_m")?;
        let west_deg = num(&v, "west_deg")?;
        let tile = v.get("tile").ok_or("height manifest: no `tile`")?;
        if num(tile, "texels")? as u32 != TILE || num(tile, "written")? as u32 != TILE_SPAN {
            return Err("height manifest: a tile size this build does not read".into());
        }
        let step = v
            .pointer("/texel/height/step_m")
            .and_then(|x| x.as_f64())
            .ok_or("height manifest: no height step")?;
        let (lo, hi) = (
            v.pointer("/texel/slope_variance/min")
                .and_then(|x| x.as_f64()),
            v.pointer("/texel/slope_variance/max")
                .and_then(|x| x.as_f64()),
        );
        if lo != Some(VAR_MIN) || hi != Some(VAR_MAX) {
            return Err("height manifest: a variance scale this build does not read".into());
        }
        let mut levels = Vec::new();
        for l in v
            .get("levels")
            .and_then(|x| x.as_array())
            .ok_or("height manifest: no `levels`")?
        {
            let held = match l.get("held") {
                None => None,
                Some(h) => {
                    let pair = |k: &str| -> Result<(u32, u32), String> {
                        let a = h
                            .get(k)
                            .and_then(|x| x.as_array())
                            .filter(|a| a.len() == 2)
                            .ok_or(format!("height manifest: `held` wants `{k}` [first, last]"))?;
                        match (a[0].as_u64(), a[1].as_u64()) {
                            (Some(lo), Some(hi)) if lo <= hi => Ok((lo as u32, hi as u32)),
                            _ => Err(format!("height manifest: `held.{k}` is not a range")),
                        }
                    };
                    let (rows, cols) = (pair("rows")?, pair("cols")?);
                    Some((rows.0, rows.1, cols.0, cols.1))
                }
            };
            levels.push(LevelInfo {
                held,
                level: num(l, "level")? as i32,
                grid: Grid {
                    w: num(l, "width")? as u32,
                    h: num(l, "height")? as u32,
                    west_deg,
                    radius_m,
                },
            });
        }
        if levels.is_empty() || !(step > 0.0) || !(radius_m > 0.0) {
            return Err("height manifest: nothing to read".into());
        }
        levels.sort_by_key(|l| l.level);
        Ok(Manifest {
            enc: Encoding {
                height_step_m: step,
            },
            levels,
        })
    }
}

/// A tile's name: the level's number, then the tile's row and column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileKey {
    pub level: i32,
    pub row: u32,
    pub col: u32,
}

struct Held {
    height: Vec<i16>,
    var: Vec<u8>,
    /// Whether the tiles north, east, south and west of this one are held.
    beside: [bool; 4],
}

/// How far in from an edge with nothing held beyond it a tile's say fades to the level above's,
/// texels. A quarter of a tile: the finer level arrives over sixty-four of its own texels and
/// never as a line.
pub const EDGE_FADE_TEXELS: f64 = 64.0;

/// How many pixels a texel may cover before the level below it is asked for. One: a level is
/// held wherever its texel is as large as a pixel on screen.
pub const TEXEL_PIXELS: f64 = 1.0;

/// **The levels of a body's height field that have arrived**, and which to ask for next.
///
/// The host fetches; this decides. The coarsest level is asked for whole and first, so that once
/// it is in there is an answer everywhere on the body. A finer level is asked for as far from
/// the eye as its texel covers a pixel, and no further: beyond that the coarser level's texel is
/// already the integral over the pixel's footprint (docs/73 §8 rule 3).
pub struct Store {
    pub manifest: Manifest,
    tiles: std::collections::HashMap<TileKey, Held>,
    /// Tiles that have arrived and are not yet part of the ground ([`Store::land`]): held,
    /// not asked for again, and answering nothing until [`Store::adopt`].
    landed: std::collections::HashMap<TileKey, Held>,
    generation: u64,
    /// Whether the coarsest level is whole, kept as tiles come and go.
    whole: bool,
}

/// What the store says of the ground at a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Answer {
    /// Metres above the datum: the samples read by weights linear in each direction. This is
    /// the ground; where it crosses a liquid's level is that liquid's edge.
    pub height_m: f64,
    /// The same samples reconstructed with a continuous slope ([`between`]), for LIGHT: a
    /// renderer that takes the ground's slope from differences of `height_m` shows every
    /// sample's row and column as a line. Not the ground: nothing stands on it and no
    /// liquid's edge is read from it (docs/46 row 102, g).
    pub lit_m: f64,
    /// The slope variance of the ground below the texel that answered.
    pub slope_var: f64,
    /// The levels that answered, finest first: each one's texel and how much say it has here.
    /// The last has a whole say. The relief law reads these as its datums (docs/46 row 97).
    pub datums: [(f64, f64); MAX_DATUMS],
    pub n_datums: usize,
}

/// The most levels one [`Answer`] names as datums.
pub const MAX_DATUMS: usize = 4;

/// **A height for LIGHT between two samples `p1` and `p2`, `f` of the way along, with their
/// neighbours `p0` and `p3`** (docs/46 row 103): the uniform cubic B-spline over the four.
/// Its slope AND its curvature are continuous across a sample, it is a weighted mean of the
/// four with no negative weight (so it states no height they do not span), and it is LINEAR
/// in them, so along a row and then down the rows is the same surface as the other way
/// round, with no direction of its own.
///
/// It does not pass through the samples: at one it reads `(p0 + 4 p1 + p2) / 6`. That is why
/// it serves light and the ground stays [`Answer::height_m`].
///
/// (It replaced a cubic with slope limited at each sample, row by row. A limit is not
/// linear: it flattened across a ridge in one direction and not the other, and coarse relief
/// seen close was drawn out into streaks along the rows' cross direction.)
#[inline]
pub fn between(p0: f64, p1: f64, p2: f64, p3: f64, f: f64) -> f64 {
    let (f2, g) = (f * f, 1.0 - f);
    let f3 = f2 * f;
    (g * g * g * p0
        + (3.0 * f3 - 6.0 * f2 + 4.0) * p1
        + (-3.0 * f3 + 3.0 * f2 + 3.0 * f + 1.0) * p2
        + f3 * p3)
        / 6.0
}

impl Store {
    pub fn new(manifest: Manifest) -> Store {
        Store {
            manifest,
            tiles: Default::default(),
            landed: Default::default(),
            generation: 0,
            whole: false,
        }
    }

    /// **A store whose whole level is the finest one of at most `max_tiles` tiles**: the level
    /// held everywhere is as fine as that budget allows, and the levels coarser than it are
    /// never asked for (each is the integral of the one held). The budget is what a scene will
    /// fetch before it has an answer everywhere; it says nothing about which body this is.
    pub fn holding_whole(mut manifest: Manifest, max_tiles: u32) -> Store {
        let fits = |l: &LevelInfo| {
            let (across, down) = tiles_of(&l.grid);
            across * down <= max_tiles
        };
        if let Some(base) = manifest.levels.iter().position(fits) {
            manifest.levels.truncate(base + 1);
        }
        Store::new(manifest)
    }

    /// Every tile held: its key, its heights in codes (`TILE_SPAN²`, row 0 the row north of
    /// the tile's own) and whether the tiles north, east, south and west of it are held.
    /// What a device's copy of the field is made from (docs/74 §11).
    pub fn held(&self) -> impl Iterator<Item = (TileKey, &[i16], [bool; 4])> {
        self.tiles
            .iter()
            .map(|(k, t)| (*k, t.height.as_slice(), t.beside))
    }

    /// The coarsest level is whole: there is an answer everywhere.
    pub fn is_whole(&self) -> bool {
        self.whole
    }

    /// The grid of the level held whole.
    pub fn whole_grid(&self) -> Grid {
        self.coarsest().grid
    }

    /// Counts every arrival and departure, so a reader knows when its answers are stale.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    fn info(&self, level: i32) -> Option<&LevelInfo> {
        self.manifest.levels.iter().find(|l| l.level == level)
    }

    fn coarsest(&self) -> &LevelInfo {
        self.manifest.levels.last().expect("a manifest has a level")
    }

    /// Whether the coarsest level is whole: there is an answer everywhere.
    pub fn covers_the_body(&self) -> bool {
        self.whole
    }

    fn coarsest_is_whole(&self) -> bool {
        let base = self.coarsest();
        let (across, down) = tiles_of(&base.grid);
        (0..down).all(|row| {
            (0..across).all(|col| {
                self.tiles.contains_key(&TileKey {
                    level: base.level,
                    row,
                    col,
                })
            })
        })
    }

    fn beside(&self, key: TileKey) -> [Option<TileKey>; 4] {
        let Some(info) = self.info(key.level) else {
            return [None; 4];
        };
        let (across, down) = tiles_of(&info.grid);
        let at = |row: u32, col: u32| TileKey {
            level: key.level,
            row,
            col,
        };
        [
            (key.row > 0).then(|| at(key.row - 1, key.col)),
            Some(at(key.row, (key.col + 1) % across)),
            (key.row + 1 < down).then(|| at(key.row + 1, key.col)),
            Some(at(key.row, (key.col + across - 1) % across)),
        ]
    }

    fn mark_beside(&mut self, key: TileKey) {
        let around = self.beside(key);
        // A side with no tile beyond it (a pole) is not an edge to fade at.
        let held = around.map(|k| k.is_none_or(|k| self.tiles.contains_key(&k)));
        if let Some(t) = self.tiles.get_mut(&key) {
            t.beside = held;
        }
    }

    /// A tile's bytes as it is held: `TILE_SPAN²` texels of `chans` bytes each, of which the
    /// first three are read (a browser hands back four). `None` where they are not a tile
    /// of this store's.
    fn decode(&self, key: TileKey, bytes: &[u8], chans: usize) -> Option<Held> {
        let n = (TILE_SPAN * TILE_SPAN) as usize;
        if chans < 3 || bytes.len() != n * chans || self.info(key.level).is_none() {
            return None;
        }
        let mut height = Vec::with_capacity(n);
        let mut var = Vec::with_capacity(n);
        for t in bytes.chunks_exact(chans) {
            height.push(i16::from_be_bytes([t[0], t[1]]));
            var.push(t[2]);
        }
        Some(Held {
            height,
            var,
            beside: [false; 4],
        })
    }

    /// A tile becomes part of the ground.
    fn place(&mut self, key: TileKey, held: Held) {
        self.tiles.insert(key, held);
        self.mark_beside(key);
        for k in self.beside(key).into_iter().flatten() {
            self.mark_beside(k);
        }
        self.generation += 1;
        if !self.whole && key.level == self.coarsest().level {
            self.whole = self.coarsest_is_whole();
        }
    }

    /// **A tile has arrived and is part of the ground at once.** Returns whether it was
    /// taken.
    pub fn insert(&mut self, key: TileKey, bytes: &[u8], chans: usize) -> bool {
        let Some(held) = self.decode(key, bytes, chans) else {
            return false;
        };
        self.landed.remove(&key);
        self.place(key, held);
        true
    }

    /// ★ **A tile has arrived, and the ground does not change yet** (docs/46 row 118, 4a):
    /// it is held, and not asked for again, and no answer reads it until [`adopt`]
    /// (Self::adopt) makes every landed tile part of the ground in one step. The ground
    /// changes under whatever was built on it; who holds the store says when, and tells
    /// what was built in the same step. Returns whether it was taken.
    pub fn land(&mut self, key: TileKey, bytes: &[u8], chans: usize) -> bool {
        let Some(held) = self.decode(key, bytes, chans) else {
            return false;
        };
        self.landed.insert(key, held);
        true
    }

    /// How many tiles have landed and are not yet part of the ground.
    pub fn landed(&self) -> usize {
        self.landed.len()
    }

    /// Every landed tile becomes part of the ground, in one step. Which they were.
    pub fn adopt(&mut self) -> Vec<TileKey> {
        let mut keys: Vec<TileKey> = self.landed.keys().copied().collect();
        keys.sort_by_key(|k| (std::cmp::Reverse(k.level), k.row, k.col));
        for k in &keys {
            if let Some(held) = self.landed.remove(k) {
                self.place(*k, held);
            }
        }
        keys
    }

    fn remove(&mut self, key: TileKey) {
        if self.tiles.remove(&key).is_some() {
            for k in self.beside(key).into_iter().flatten() {
                self.mark_beside(k);
            }
            self.generation += 1;
            if key.level == self.coarsest().level {
                self.whole = false;
            }
        }
    }

    /// Where a point falls in a level: the cell of four texel centres around it — the tile that
    /// holds all four, the north-west one's row and column in that tile, and the fractions east
    /// and south.
    pub(crate) fn cell(grid: &Grid, lat: f64, lon: f64) -> (u32, u32, usize, usize, f64, f64) {
        let u = ((lon - grid.west_deg) / 360.0).rem_euclid(1.0) * grid.w as f64 - 0.5;
        let v = ((90.0 - lat) / 180.0 * grid.h as f64 - 0.5).clamp(0.0, grid.h as f64 - 1.0);
        let x0 = u.floor();
        let y0 = v.floor().min(grid.h as f64 - 2.0).max(0.0);
        let (fx, fy) = (u - x0, v - y0);
        let x0 = (x0 as i64).rem_euclid(grid.w as i64) as u32;
        let y0 = y0 as u32;
        // A tile's row 0 is the grid row north of it, so the cell starting at grid row y0 lies
        // in the tile that holds row y0 + 1.
        let (col, row) = (x0 / TILE, (y0 + 1) / TILE);
        (
            row,
            col,
            (y0 + 1 - row * TILE) as usize,
            (x0 - col * TILE) as usize,
            fx,
            fy,
        )
    }

    /// One level's answer at a point, if the tile is held: the height, the slope variance below
    /// the level's texel, and how much say the level has there (1 inside, falling to 0 at an
    /// edge with nothing held beyond it).
    fn level_at(&self, info: &LevelInfo, lat: f64, lon: f64) -> Option<(f64, f64, f64, f64)> {
        let (row, col, r, c, fx, fy) = Self::cell(&info.grid, lat, lon);
        let t = self.tiles.get(&TileKey {
            level: info.level,
            row,
            col,
        })?;
        let span = TILE_SPAN as usize;
        let i = r * span + c;
        let mix = |a: f64, b: f64, c_: f64, d: f64| {
            (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c_ * (1.0 - fx) + d * fx) * fy
        };
        let step = self.manifest.enc.height_step_m;
        // ★ **FOR LIGHT, THE HEIGHT IS ALSO RECONSTRUCTED WITH A CONTINUOUS SLOPE** (docs/73
        // §8 rule 3): [`between`], along a row and then down the rows. It passes through
        // every sample, and its slope does not step at a sample's row or column, which the
        // four-sample linear weights' does (`a_levels_slope_does_not_step_at_its_samples`).
        //
        // The sixteen samples are the 4 × 4 around the cell. This tile holds the middle four
        // (and usually all of them); the rest come from the tiles beside it. One that nobody
        // holds, or that lies past a pole, is continued in a straight line from the two inside
        // it. That happens only against an edge with nothing held beyond, where this level's
        // say is already fading to the level above's.
        let (w, hh) = (info.grid.w as i64, info.grid.h as i64);
        let (x0, y0) = (
            (col * TILE) as i64 + c as i64,
            (row * TILE) as i64 + r as i64 - 1,
        );
        let tap = |dx: i64, dy: i64| -> Option<f64> {
            // The cell's own four, where `cell` put them.
            if (0..=1).contains(&dx) && (0..=1).contains(&dy) {
                return Some(
                    t.height[(r as i64 + dy) as usize * span + (c as i64 + dx) as usize] as f64,
                );
            }
            let (gx, gy) = ((x0 + dx).rem_euclid(w), y0 + dy);
            if !(0..hh).contains(&gy) {
                return None;
            }
            // A texel of the grid, from the tile whose own it is (a tile's row 0 is the row
            // north of its own rows).
            let (trow, tcol) = (gy as u32 / TILE, gx as u32 / TILE);
            let (rr, cc) = (
                (gy - (trow * TILE) as i64 + 1) as usize,
                (gx - (tcol * TILE) as i64) as usize,
            );
            if (trow, tcol) == (row, col) {
                return Some(t.height[rr * span + cc] as f64);
            }
            let other = self.tiles.get(&TileKey {
                level: info.level,
                row: trow,
                col: tcol,
            })?;
            Some(other.height[rr * span + cc] as f64)
        };
        let cubic = |p0: Option<f64>, p1: f64, p2: f64, p3: Option<f64>, f: f64| {
            let (p0, p3) = (p0.unwrap_or(2.0 * p1 - p2), p3.unwrap_or(2.0 * p2 - p1));
            between(p0, p1, p2, p3, f)
        };
        // Nearly always all sixteen are this tile's own: read them straight.
        let inside = c >= 1
            && c + 2 < TILE as usize
            && r >= 1
            && r + 2 < span
            && x0 + 2 < w
            && y0 >= 1
            && y0 + 2 < hh;
        let h = mix(
            t.height[i] as f64,
            t.height[i + 1] as f64,
            t.height[i + span] as f64,
            t.height[i + span + 1] as f64,
        ) * step;
        let lit = if inside {
            let cr = between;
            let line = |rr: usize| {
                let j = rr * span + c - 1;
                let q = &t.height[j..j + 4];
                cr(q[0] as f64, q[1] as f64, q[2] as f64, q[3] as f64, fx)
            };
            cr(line(r - 1), line(r), line(r + 1), line(r + 2), fy) * step
        } else {
            let along = |dy: i64| -> Option<f64> {
                Some(cubic(tap(-1, dy), tap(0, dy)?, tap(1, dy)?, tap(2, dy), fx))
            };
            let (q1, q2) = (
                along(0).expect("the cell's own samples"),
                along(1).expect("the cell's own samples"),
            );
            cubic(along(-1), q1, q2, along(2), fy) * step
        };
        let var = mix(
            Encoding::var(t.var[i]),
            Encoding::var(t.var[i + 1]),
            Encoding::var(t.var[i + span]),
            Encoding::var(t.var[i + span + 1]),
        );
        // Where the point is in the tile's own 256 texels (texel c's centre is at c + ½; row 0
        // of what is written is the row north of the tile), and how far in from each side.
        // The half texel against an edge belongs to a cell the tile beyond shares, so the say
        // starts from the first centre in.
        let (x, y) = (c as f64 + 0.5 + fx, r as f64 - 0.5 + fy);
        let side = TILE as f64;
        let inset = [y, side - x, side - y, x];
        let mut say = 1.0f64;
        for (k, d) in inset.into_iter().enumerate() {
            if !t.beside[k] {
                let s = ((d - 0.5) / EDGE_FADE_TEXELS).clamp(0.0, 1.0);
                say = say.min(s * s * (3.0 - 2.0 * s));
            }
        }
        Some((h, var, say, lit))
    }

    /// **The ground's height at a point, metres above the datum, and the texel it was measured
    /// at**: the finest level held there, fading to the level above toward an edge with nothing
    /// held beyond it. `footprint_m` asks for the integral over a footprint instead: no level
    /// with a texel smaller than it answers. `None` until the coarsest level holds the point.
    pub fn height_at(&self, lat: f64, lon: f64, footprint_m: Option<f64>) -> Option<(f64, f64)> {
        self.answer_at(lat, lon, footprint_m)
            .map(|a| (a.height_m, a.datums[0].0))
    }

    /// **The slope variance of the ground below a footprint** (rise over run squared, both axes
    /// summed), from the coarsest held level whose texel is no larger than the footprint: all
    /// of what it states lies below the footprint. Zero where no such level is held — the
    /// roughness is then not known, and is not invented here.
    pub fn slope_variance_below(&self, lat: f64, lon: f64, footprint_m: f64) -> f64 {
        for info in self.manifest.levels.iter().rev() {
            if info.grid.texel_m(info.grid.h / 2)[1] > footprint_m {
                continue;
            }
            if let Some((_, var, _, _)) = self.level_at(info, lat, lon) {
                return var;
            }
        }
        0.0
    }

    /// **The ground at a point**: the finest level held there, fading to the level above
    /// toward an edge with nothing held beyond it. `footprint_m` asks for the integral over a
    /// footprint instead: no level with a texel smaller than it answers, so what comes back is
    /// band-limited at the footprint and its `slope_var` is everything below. `None` until the
    /// coarsest level is whole.
    /// The finest texel any level has, metres: no datum [`answer_at`](Self::answer_at)
    /// gives is finer.
    pub fn finest_texel_m(&self) -> f64 {
        self.manifest
            .levels
            .iter()
            .map(|info| info.grid.texel_m(info.grid.h / 2)[1])
            .fold(f64::INFINITY, f64::min)
    }

    pub fn answer_at(&self, lat: f64, lon: f64, footprint_m: Option<f64>) -> Option<Answer> {
        if !self.whole {
            return None;
        }
        // Finest first; stop at the first level with a whole say.
        let mut datums = [(0.0, 0.0); 4];
        let mut over = [(0.0, 0.0, 0.0); 4];
        let mut n = 0;
        let mut floor = None;
        let last = self.manifest.levels.len() - 1;
        for (k, info) in self.manifest.levels.iter().enumerate() {
            let texel = info.grid.texel_m(info.grid.h / 2)[1];
            // The coarsest level answers any footprint: there is nothing above it.
            if k != last && footprint_m.is_some_and(|f| texel < f) {
                continue;
            }
            let Some((h, var, say, lit)) = self.level_at(info, lat, lon) else {
                continue;
            };
            if say >= 1.0 || k == last || n == datums.len() - 1 {
                floor = Some((h, var, texel, lit));
                break;
            }
            if say > 0.0 {
                datums[n] = (texel, say);
                over[n] = (h, var, lit);
                n += 1;
            }
        }
        let (mut h, mut var, texel, mut lit) = floor?;
        for k in (0..n).rev() {
            let say = datums[k].1;
            h += (over[k].0 - h) * say;
            var += (over[k].1 - var) * say;
            lit += (over[k].2 - lit) * say;
        }
        datums[n] = (texel, 1.0);
        Some(Answer {
            height_m: h,
            lit_m: lit,
            slope_var: var,
            datums,
            n_datums: n + 1,
        })
    }

    /// **Which tiles to hold for this eye**, nearest first within each level, coarsest level
    /// first: all of the coarsest level, then each finer level out to where its texel covers
    /// [`TEXEL_PIXELS`] pixels. `pixel_rad` is the angle one pixel subtends.
    pub fn needed(&self, lat: f64, lon: f64, altitude_m: f64, pixel_rad: f64) -> Vec<TileKey> {
        tiles_needed(&self.manifest.levels, true, lat, lon, altitude_m, pixel_rad)
    }

    /// The ground a tile's texels speak for, `(south, north, west, east)` degrees, one texel
    /// wider each way (a reader's interpolation reaches that far).
    pub fn bounds_deg(&self, key: TileKey) -> Option<(f64, f64, f64, f64)> {
        let g = &self.info(key.level)?.grid;
        let (dlat, dlon) = (180.0 / g.h as f64, 360.0 / g.w as f64);
        let north = 90.0 - (key.row * TILE) as f64 * dlat + dlat;
        let south = 90.0 - ((key.row + 1) * TILE) as f64 * dlat - dlat;
        let west = g.west_deg + (key.col * TILE) as f64 * dlon - dlon;
        let east = g.west_deg + ((key.col + 1) * TILE) as f64 * dlon + dlon;
        Some((south.max(-90.0), north.min(90.0), west, east))
    }

    /// The ground whose reading changes when a tile arrives or is let go, `(south, north,
    /// west, east)` degrees: its own ([`bounds_deg`](Self::bounds_deg)) and, past each
    /// edge, the band of its neighbour that fades to the level above while nothing is
    /// held beyond that edge ([`EDGE_FADE_TEXELS`]): the tile's coming or going is that
    /// "nothing held beyond".
    pub fn changed_deg(&self, key: TileKey) -> Option<(f64, f64, f64, f64)> {
        let g = &self.info(key.level)?.grid;
        let (dlat, dlon) = (
            EDGE_FADE_TEXELS * 180.0 / g.h as f64,
            EDGE_FADE_TEXELS * 360.0 / g.w as f64,
        );
        let (s, n, w, e) = self.bounds_deg(key)?;
        Some((
            (s - dlat).max(-90.0),
            (n + dlat).min(90.0),
            w - dlon,
            e + dlon,
        ))
    }

    /// A level's texel, metres north to south.
    pub fn texel_m(&self, level: i32) -> Option<f64> {
        self.info(level).map(|l| l.grid.texel_m(l.grid.h / 2)[1])
    }

    /// The tiles of `needed` not yet held, in its order.
    pub fn missing(&self, needed: &[TileKey]) -> Vec<TileKey> {
        needed
            .iter()
            .filter(|k| !self.tiles.contains_key(k) && !self.landed.contains_key(k))
            .copied()
            .collect()
    }

    /// Let go of what `keep` does not name. Returns how many went.
    pub fn keep_only(&mut self, keep: &[TileKey]) -> usize {
        self.keep_only_told(keep).len()
    }

    /// [`keep_only`](Self::keep_only), saying which went: the ground they spoke for is
    /// answered by a coarser level from here on, and what was built on them is told.
    pub fn keep_only_told(&mut self, keep: &[TileKey]) -> Vec<TileKey> {
        let keep: std::collections::HashSet<TileKey> = keep.iter().copied().collect();
        let gone: Vec<TileKey> = self
            .tiles
            .keys()
            .filter(|k| !keep.contains(k))
            .copied()
            .collect();
        for k in &gone {
            self.remove(*k);
        }
        self.landed.retain(|k, _| keep.contains(k));
        gone
    }
}

/// **Which tiles of a pyramid to hold for an eye**, nearest first within each level, coarsest
/// level first: each level out to where its texel covers [`TEXEL_PIXELS`] pixels, and when
/// `whole_coarsest` all of the coarsest. `pixel_rad` is the angle one pixel subtends. The
/// rule is the pyramid's, whatever its texels hold: heights ([`Store::needed`]) and cover
/// (`terra::cover`) ask the same one.
pub fn tiles_needed(
    levels: &[LevelInfo],
    whole_coarsest: bool,
    lat: f64,
    lon: f64,
    altitude_m: f64,
    pixel_rad: f64,
) -> Vec<TileKey> {
    let mut out = Vec::new();
    let Some(last) = levels.len().checked_sub(1) else {
        return out;
    };
    let eye = unit(lat, lon);
    for (k, info) in levels.iter().enumerate().rev() {
        let g = &info.grid;
        let (across, down) = tiles_of(g);
        let texel = g.texel_m(g.h / 2)[1];
        let r = g.radius_m;
        // How far along the ground the level is needed: where a texel seen from the eye is
        // a pixel across, and never past the horizon.
        let reach = texel / (pixel_rad * TEXEL_PIXELS).max(1e-12);
        let arc = if k == last && whole_coarsest {
            std::f64::consts::PI
        } else if reach <= altitude_m {
            continue;
        } else {
            let horizon = (r / (r + altitude_m.max(0.0))).clamp(-1.0, 1.0).acos();
            // ...and past that by the fade: a tile gives way to the level above within
            // `EDGE_FADE_TEXELS` of an edge with nothing held beyond it, so the tiles that
            // far past the needed ground are what keep the needed ground the level's own.
            ((reach * reach - altitude_m * altitude_m).sqrt() / r).min(horizon)
                + EDGE_FADE_TEXELS * texel / r
        };
        let mut level: Vec<(f64, TileKey)> = Vec::new();
        // Only the tiles the level has: a measurement of part of a body is asked for there
        // and nowhere else.
        let (row0, row1, col0, col1) = info
            .held
            .map_or((0, down - 1, 0, across - 1), |(r0, r1, c0, c1)| {
                (r0, r1.min(down - 1), c0, c1.min(across - 1))
            });
        for row in row0..=row1 {
            let lat_n = 90.0 - (row * TILE) as f64 * 180.0 / g.h as f64;
            let lat_s = (90.0 - ((row + 1) * TILE) as f64 * 180.0 / g.h as f64).max(-90.0);
            for col in col0..=col1 {
                let lon_w = g.west_deg + (col * TILE) as f64 * 360.0 / g.w as f64;
                let lon_e = (g.west_deg + ((col + 1) * TILE) as f64 * 360.0 / g.w as f64)
                    .min(g.west_deg + 360.0);
                // The tile's nearest point to the eye, by clamping the eye into its box.
                let near_lat = lat.clamp(lat_s, lat_n);
                let mid = 0.5 * (lon_w + lon_e);
                let off = (lon - mid + 180.0).rem_euclid(360.0) - 180.0;
                let near_lon = mid + off.clamp(-0.5 * (lon_e - lon_w), 0.5 * (lon_e - lon_w));
                let d = eye.dot(unit(near_lat, near_lon)).clamp(-1.0, 1.0).acos();
                if d <= arc {
                    level.push((
                        d,
                        TileKey {
                            level: info.level,
                            row,
                            col,
                        },
                    ));
                }
            }
        }
        level.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        out.extend(level.into_iter().map(|(_, k)| k));
    }
    out
}

fn unit(lat_deg: f64, lon_deg: f64) -> glam::DVec3 {
    let (la, lo) = (lat_deg.to_radians(), lon_deg.to_radians());
    glam::DVec3::new(la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin())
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

    fn manifest_of(levels: &[(i32, Grid)], step: f64) -> Manifest {
        Manifest {
            enc: Encoding {
                height_step_m: step,
            },
            levels: levels
                .iter()
                .map(|&(level, grid)| LevelInfo {
                    level,
                    grid,
                    held: None,
                })
                .collect(),
        }
    }

    /// A two-level pyramid of `rough` ground and a store with nothing in it yet.
    fn two_levels() -> (Level, Level, Store) {
        let fine = rough(grid(1024, 512));
        let coarse = fine.reduce().unwrap();
        let store = Store::new(manifest_of(&[(0, fine.grid), (1, coarse.grid)], 0.25));
        (fine, coarse, store)
    }

    fn feed(store: &mut Store, level: &Level, n: i32, row: u32, col: u32) {
        let key = TileKey { level: n, row, col };
        assert!(store.insert(key, &tile_bytes(level, store.manifest.enc, col, row), 3));
    }

    /// The tool's own manifest is what the loader reads.
    #[test]
    fn the_loader_reads_the_manifest_the_tool_writes() {
        let json = r#"{"body":"x","datum_radius_m":1737400.0,"west_deg":0.0,
            "tile":{"texels":256,"written":257},
            "texel":{"bytes":3,"height":{"step_m":0.5},
                     "slope_variance":{"byte":2,"zero":0,"min":1e-8,"max":100.0}},
            "levels":[{"level":6,"width":360,"height":180},{"level":5,"width":720,"height":360}]}"#;
        let m = Manifest::parse(json).unwrap();
        assert_eq!(m.enc.height_step_m, 0.5);
        assert_eq!(m.levels.iter().map(|l| l.level).collect::<Vec<_>>(), [5, 6]);
        assert_eq!(m.levels[1].grid.w, 360);
        assert_eq!(m.levels[0].grid.radius_m, 1_737_400.0);
        assert!(Manifest::parse(&json.replace("257", "258")).is_err());
    }

    /// ★ **THE STORE ANSWERS WHAT THE LEVEL SAYS** — at a texel's centre the written height (to
    /// the encoding's step), between centres the cubic through the samples around it, across
    /// tile edges and the grid's seam with no step; and nothing until the coarsest level is in.
    #[test]
    fn a_held_level_answers_its_own_heights_between_its_samples() {
        let (fine, coarse, mut store) = two_levels();
        assert!(store.height_at(10.0, 20.0, None).is_none());
        for row in 0..1 {
            for col in 0..2 {
                feed(&mut store, &coarse, 1, row, col);
            }
        }
        assert!(store.covers_the_body());
        let g = coarse.grid;
        // At texel centres, including the columns either side of the seam and of a tile edge.
        for &(x, y) in &[(0u32, 3u32), (255, 100), (256, 100), (511, 200), (17, 255)] {
            let lat = g.lat_deg(y);
            let lon = g.west_deg + (x as f64 + 0.5) * 360.0 / g.w as f64;
            let (h, texel) = store.height_at(lat, lon, None).unwrap();
            let want = coarse.height_m[coarse.idx(x, y)] as f64;
            assert!((h - want).abs() <= 0.126, "({x},{y}): {h} against {want}");
            assert!((texel - g.texel_m(g.h / 2)[1]).abs() < 1e-6);
        }
        // Halfway between two centres across the tile edge at column 256: the mean of the
        // two, the same value whichever tile the point is asked of.
        let lat = g.lat_deg(100);
        let lon = g.west_deg + 256.0 * 360.0 / g.w as f64;
        let at = |x: u32| coarse.height_m[coarse.idx(x, 100)] as f64;
        let mid = |_: u32, b: u32, c: u32, _: u32| (at(b) + at(c)) / 2.0;
        let want = mid(254, 255, 256, 257);
        for nudge in [-1e-9, 1e-9] {
            let got = store.height_at(lat, lon + nudge, None).unwrap().0;
            assert!((got - want).abs() <= 0.3, "{got} against {want}");
        }
        // And across the seam (column 511 to column 0).
        let lon = g.west_deg + 360.0;
        let want = mid(510, 511, 0, 1);
        for nudge in [-1e-9, 1e-9] {
            let got = store.height_at(lat, lon + nudge, None).unwrap().0;
            assert!((got - want).abs() <= 0.3, "{got} against {want}");
        }
        let _ = fine;
    }

    /// ★ **A LEVEL'S SLOPE DOES NOT STEP AT ITS SAMPLES** (docs/73 §8 rule 2, docs/46 row 102).
    /// Read between four samples by weights linear in each direction, a level is a sheet of
    /// flat-sloped cells: its height is continuous and its SLOPE jumps at every sample's row
    /// and column. Magnified (the Moon's 474 m samples from 10 km up are 30 pixels each) and
    /// lit from the side, every jump is a line. So the reconstruction is one whose slope is
    /// continuous: either side of a sample's column, and of its row, the slope is the same.
    /// That reconstruction is the one LIGHT reads (`Answer::lit_m`); the ground stays the
    /// linear one.
    #[test]
    fn a_levels_slope_does_not_step_at_its_samples() {
        let (_, coarse, mut store) = two_levels();
        for col in 0..2 {
            feed(&mut store, &coarse, 1, 0, col);
        }
        let g = coarse.grid;
        let (dlon, dlat) = (360.0 / g.w as f64, 180.0 / g.h as f64);
        let h = |lat: f64, lon: f64| store.answer_at(lat, lon, None).unwrap().lit_m;
        let eps = 1e-3;
        // Sample columns inside a tile, on a tile's edge (256) and beside the seam (0, 511).
        for &(x, y) in &[(100u32, 90u32), (256, 100), (255, 37), (0, 200), (511, 150)] {
            let (lat, lon) = (g.lat_deg(y), g.west_deg + (x as f64 + 0.5) * dlon);
            let at = |i: i64, j: i64| {
                coarse.height_m[coarse.idx(
                    (x as i64 + i).rem_euclid(g.w as i64) as u32,
                    (y as i64 + j) as u32,
                )] as f64
            };
            // What a sheet of flat-sloped cells would step by here, per texel.
            let kink = [
                (at(1, 0) - 2.0 * at(0, 0) + at(-1, 0)).abs(),
                (at(0, 1) - 2.0 * at(0, 0) + at(0, -1)).abs(),
            ];
            let east = (h(lat, lon + eps * dlon) - h(lat, lon)) / eps;
            let west = (h(lat, lon) - h(lat, lon - eps * dlon)) / eps;
            let north = (h(lat + eps * dlat, lon) - h(lat, lon)) / eps;
            let south = (h(lat, lon) - h(lat - eps * dlat, lon)) / eps;
            assert!(
                (east - west).abs() < 0.02 * kink[0].max(1.0),
                "column {x}: slope {west:.2} west of it, {east:.2} east (m per texel)"
            );
            assert!(
                (north - south).abs() < 0.02 * kink[1].max(1.0),
                "row {y}: slope {south:.2} south of it, {north:.2} north (m per texel)"
            );
        }
    }

    /// The reconstruction for light states no height its samples do not span, and its slope
    /// and curvature do not step at a sample (docs/46 row 103).
    #[test]
    fn a_height_for_light_is_smooth_and_between_its_samples() {
        for k in 0..=100 {
            let f = k as f64 / 100.0;
            let plateau = between(0.0, 100.0, 100.0, 0.0, f);
            assert!((0.0..=100.0).contains(&plateau), "f {f}: {plateau}");
            let cliff = between(-3000.0, -2900.0, 8.0, 9.0, f);
            assert!((-3000.0..=9.0).contains(&cliff), "f {f}: {cliff}");
        }
        let (a, b, c, d, e) = (3.0, 10.0, 30.0, 35.0, 20.0);
        let eps = 1e-4;
        let h = |x: f64| {
            if x < 0.0 {
                between(a, b, c, d, 1.0 + x)
            } else {
                between(b, c, d, e, x)
            }
        };
        let slope = |x: f64| (h(x + eps) - h(x - eps)) / (2.0 * eps);
        let curve = |x: f64| (h(x + eps) - 2.0 * h(x) + h(x - eps)) / (eps * eps);
        assert!((h(-1e-12) - h(1e-12)).abs() < 1e-9);
        assert!((slope(-2.0 * eps) - slope(2.0 * eps)).abs() < 1e-2);
        assert!(
            (curve(-2.0 * eps) - curve(2.0 * eps)).abs() < 0.05,
            "curvature {} then {}",
            curve(-2.0 * eps),
            curve(2.0 * eps)
        );
        // Linear in the samples: no direction of its own.
        let sum = between(a + 1.0, b + 2.0, c + 3.0, d + 4.0, 0.3);
        let parts = between(a, b, c, d, 0.3) + between(1.0, 2.0, 3.0, 4.0, 0.3);
        assert!((sum - parts).abs() < 1e-9);
    }

    /// What one answer costs (run with `--ignored --nocapture`): a million points over a level
    /// held whole.
    #[test]
    #[ignore]
    fn what_an_answer_costs() {
        let (_, coarse, mut store) = two_levels();
        for col in 0..2 {
            feed(&mut store, &coarse, 1, 0, col);
        }
        let t0 = std::time::Instant::now();
        let mut sum = 0.0;
        let n = 1_000_000;
        for i in 0..n {
            let (a, b) = (i as f64 * 0.618_033_988_7, i as f64 * 0.754_877_666_2);
            sum += store
                .height_at(170.0 * (a.fract() - 0.5), 360.0 * (b.fract() - 0.5), None)
                .unwrap()
                .0;
        }
        println!(
            "{:.0} ns an answer (sum {sum:.1})",
            t0.elapsed().as_nanos() as f64 / n as f64
        );
    }

    /// ★ **A FINER LEVEL ARRIVES AS A FADE, NEVER AS A LINE** — one fine tile held alone: at
    /// its middle the fine level answers; at its edge the coarse level answers exactly; across
    /// the edge the height does not step. With the neighbour held, the shared edge is whole.
    /// And a footprint as large as the coarse texel is answered by the coarse level even where
    /// the fine one is held.
    #[test]
    fn a_finer_tile_fades_in_from_its_unheld_edges() {
        let (fine, coarse, mut store) = two_levels();
        for col in 0..2 {
            feed(&mut store, &coarse, 1, 0, col);
        }
        let manifest = store.manifest.clone();
        let only_coarse = |lat: f64, lon: f64| {
            let mut s = Store::new(manifest.clone());
            for col in 0..2 {
                feed(&mut s, &coarse, 1, 0, col);
            }
            s.height_at(lat, lon, None).unwrap().0
        };
        feed(&mut store, &fine, 0, 0, 1);
        let g = fine.grid;
        let at = |x: f64, y: f64| {
            (
                90.0 - y * 180.0 / g.h as f64,
                g.west_deg + x * 360.0 / g.w as f64,
            )
        };
        // The middle of tile (0, 1): texel centre (384, 128).
        let (lat, lon) = at(384.5, 128.5);
        let (h, texel) = store.height_at(lat, lon, None).unwrap();
        assert!((h - fine.height_m[fine.idx(384, 128)] as f64).abs() <= 0.126);
        assert!((texel - g.texel_m(g.h / 2)[1]).abs() < 1e-6);
        // The same point asked over the coarse texel's footprint: the coarse level's answer.
        let coarse_texel = coarse.grid.texel_m(coarse.grid.h / 2)[1];
        let (h, texel) = store.height_at(lat, lon, Some(coarse_texel)).unwrap();
        assert!((h - only_coarse(lat, lon)).abs() < 1e-9);
        assert!((texel - coarse_texel).abs() < 1e-6);
        // Walking west across the tile's west edge (x = 256) in hundredths of a texel: no step
        // larger than the ground's own change over that distance could make.
        let mut prev: Option<f64> = None;
        let mut worst = 0.0f64;
        for k in -300..300 {
            let (lat, lon) = at(256.0 + k as f64 * 0.01, 128.5);
            let h = store.height_at(lat, lon, None).unwrap().0;
            if let Some(p) = prev {
                worst = worst.max((h - p).abs());
            }
            prev = Some(h);
            if k < 0 {
                assert!((h - only_coarse(lat, lon)).abs() < 1e-9, "outside the tile");
            }
        }
        // `rough` changes by at most ~1,200 m a texel; a hundredth of that, with room.
        assert!(worst < 20.0, "a step of {worst} m across the edge");
        // Two texel centres in from the edge the fine level has almost no say yet.
        let (lat, lon) = at(257.5, 128.5);
        let h = store.height_at(lat, lon, None).unwrap().0;
        let say = {
            let s = 1.0 / EDGE_FADE_TEXELS;
            s * s * (3.0 - 2.0 * s)
        };
        let fine_h = fine.height_m[fine.idx(257, 128)] as f64;
        let coarse_h = only_coarse(lat, lon);
        assert!((h - (coarse_h + (fine_h - coarse_h) * say)).abs() <= 0.126);
        // With the western neighbour held too, that edge is whole.
        feed(&mut store, &fine, 0, 0, 0);
        let h = store.height_at(lat, lon, None).unwrap().0;
        assert!((h - fine_h).abs() <= 0.126);
    }

    /// ★ **A LEVEL IS ASKED FOR WHERE ITS TEXEL IS A PIXEL, AND NO FURTHER** — from high up
    /// only the coarsest level; lower, the finer level under the eye and not on the far side;
    /// the coarsest level whole and first, nearest first within a level.
    #[test]
    fn the_eye_asks_for_a_level_out_to_where_its_texel_is_a_pixel() {
        let (fine, coarse, store) = two_levels();
        let r = fine.grid.radius_m;
        let texel = fine.grid.texel_m(fine.grid.h / 2)[1];
        let pixel = 1.0e-3;
        // Above the height at which the fine texel is a pixel straight down: coarsest only.
        let high = store.needed(0.0, 0.0, texel / pixel * 1.01, pixel);
        assert_eq!(high.len(), 2);
        assert!(high.iter().all(|k| k.level == 1));
        // At a tenth of it: the fine tiles within reach, nearest first, after the coarsest.
        let alt = texel / pixel * 0.1;
        let low = store.needed(10.0, 20.0, alt, pixel);
        assert!(low[..2].iter().all(|k| k.level == 1));
        let fine_asked = &low[2..];
        assert!(!fine_asked.is_empty() && fine_asked.iter().all(|k| k.level == 0));
        // The tile under the eye first.
        let (row, col, ..) = Store::cell(&fine.grid, 10.0, 20.0);
        assert_eq!((fine_asked[0].row, fine_asked[0].col), (row, col));
        // Nothing asked lies wholly beyond the reach (or the horizon).
        let reach = ((texel / pixel).powi(2) - alt * alt).sqrt() / r;
        let horizon = (r / (r + alt)).acos();
        let arc = reach.min(horizon);
        let (across, down) = tiles_of(&fine.grid);
        assert!(fine_asked.len() < (across * down) as usize);
        // The antipode's tile is not asked for.
        let (arow, acol, ..) = Store::cell(&fine.grid, -10.0, -160.0);
        assert!(!fine_asked.iter().any(|k| (k.row, k.col) == (arow, acol)));
        assert!(arc < std::f64::consts::PI);
        let _ = coarse;
    }

    /// **A part of a grid reduces to what the whole grid does there** (docs/46 row 114): the
    /// same heights everywhere in the part, the same slope variance clear of its east and
    /// north edges (where the part has no neighbour to difference against).
    #[test]
    fn a_part_of_a_grid_reduces_as_the_whole_does_there() {
        let whole = rough(grid(1024, 512));
        let (x0, y0, w, h) = (256u32, 128u32, 512u32, 256u32);
        let mut cut = Vec::with_capacity((w * h) as usize);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                cut.push(whole.height_m[whole.idx(x, y)]);
            }
        }
        let part = Level::measured_part(whole.grid, (x0, y0, w, h), cut);
        let (up, up_part) = (whole.reduce().unwrap(), part.reduce().unwrap());
        assert_eq!(up_part.part, Some((128, 64, 256, 128)));
        let (up2, up2_part) = (up.reduce().unwrap(), up_part.reduce().unwrap());
        let mut compared = 0;
        for (a, b, margin) in [(&up, &up_part, 2u32), (&up2, &up2_part, 2)] {
            let (px, py, pw, ph) = b.part.unwrap();
            for y in py..py + ph {
                for x in px..px + pw {
                    assert_eq!(a.height_m[a.idx(x, y)], b.height_m[b.idx(x, y)]);
                    if x + margin < px + pw && y >= py + margin {
                        assert_eq!(a.var_at(x, y), b.var_at(x, y), "variance at {x}, {y}");
                        compared += 1;
                    }
                }
            }
        }
        assert!(compared > 30_000);
        // A part that does not sit on even texels cannot be halved.
        let odd = Level::measured_part(whole.grid, (1, 0, 2, 2), vec![0.0; 4]);
        assert!(odd.reduce().is_none());
    }

    /// ★ **A MEASUREMENT OF PART OF A BODY IS A LEVEL WITH SOME OF ITS TILES** (docs/46 row
    /// 115): a level finer than the body-wide grid carries a negative number and says which
    /// tiles it has. The eye asks for those where it would ask for any level, and for no
    /// tile outside them; where the level is held its own heights answer, and beyond its
    /// last tile the level above does.
    #[test]
    fn a_level_holding_part_of_a_body_is_asked_for_only_there() {
        let json = r#"{"datum_radius_m":1737400.0,"west_deg":0.0,
            "tile":{"texels":256,"written":257},
            "texel":{"height":{"step_m":0.5},"slope_variance":{"min":1e-8,"max":100.0}},
            "levels":[{"level":0,"width":512,"height":256},
                      {"level":-1,"width":1024,"height":512,
                       "held":{"rows":[1,1],"cols":[2,3]}}]}"#;
        let m = Manifest::parse(json).expect("a manifest");
        assert_eq!(
            m.levels.iter().map(|l| l.level).collect::<Vec<_>>(),
            [-1, 0]
        );
        assert_eq!(m.levels[0].held, Some((1, 1, 2, 3)));
        assert_eq!(m.levels[1].held, None);
        assert!(m.levels[0].has(1, 2) && !m.levels[0].has(0, 2) && !m.levels[0].has(1, 1));

        let (fine, coarse, _) = two_levels();
        let mut store = Store::new(Manifest {
            enc: Encoding {
                height_step_m: 0.25,
            },
            levels: vec![
                LevelInfo {
                    level: -1,
                    grid: fine.grid,
                    held: Some((1, 1, 2, 3)),
                },
                LevelInfo {
                    level: 0,
                    grid: coarse.grid,
                    held: None,
                },
            ],
        });
        let texel = fine.grid.texel_m(fine.grid.h / 2)[1];
        let pixel = 1.0e-3;
        let alt = texel / pixel * 0.05;
        // Over the held tiles (row 1 is 0 to 90 S, columns 2 and 3 are 0 to 180 E on this
        // grid, whose column 0 starts at 180 W): asked.
        let over = store.needed(-45.0, 70.0, alt, pixel);
        let asked: Vec<_> = over.iter().filter(|k| k.level == -1).collect();
        assert!(!asked.is_empty());
        assert!(asked
            .iter()
            .all(|k| k.row == 1 && (k.col == 2 || k.col == 3)));
        // From the same height over ground it does not hold: nothing of it is asked.
        let away = store.needed(85.0, -90.0, alt, pixel);
        assert!(away.iter().all(|k| k.level == 0));
        // Held, its own heights answer deep inside it; outside it, the level above's.
        for row in 0..tiles_of(&coarse.grid).1 {
            for col in 0..tiles_of(&coarse.grid).0 {
                feed(&mut store, &coarse, 0, row, col);
            }
        }
        let outside = store.height_at(45.0, -60.0, None).expect("held").0;
        feed(&mut store, &fine, -1, 1, 2);
        feed(&mut store, &fine, -1, 1, 3);
        assert_eq!(store.height_at(45.0, -60.0, None).expect("held").0, outside);
        let (la, lo) = (-45.0 + 0.5 * 180.0 / 512.0, 90.0 + 0.5 * 360.0 / 1024.0);
        let own = fine.height_m[{
            let (x, y) = (
                ((lo + 180.0) / 360.0 * 1024.0) as usize,
                ((90.0 - la) / 180.0 * 512.0) as usize,
            );
            y * 1024 + x
        }] as f64;
        let got = store.height_at(la, lo, None).expect("held").0;
        let coarse_only = {
            let mut c = Store::new(manifest_of(&[(0, coarse.grid)], 0.25));
            for row in 0..tiles_of(&coarse.grid).1 {
                for col in 0..tiles_of(&coarse.grid).0 {
                    feed(&mut c, &coarse, 0, row, col);
                }
            }
            c.height_at(la, lo, None).expect("held").0
        };
        assert!(
            (got - own).abs() < (coarse_only - own).abs(),
            "inside the held tiles the answer {got} is nearer the fine level's own {own} \
             than the coarse level's {coarse_only}"
        );
    }

    /// ★ **WHAT THE EYE NEEDS INCLUDES THE FADE** (docs/46 row 102). A finer tile gives way to
    /// the level above over [`EDGE_FADE_TEXELS`] from any edge with nothing held beyond it, so
    /// a tile within that distance of needed ground is needed too. Otherwise the answer under
    /// the eye depends on whether a neighbour it does not "need" happens to be held, and moves
    /// when that neighbour is let go. Low over the ground, 30 texels from a tile's edge, the
    /// horizon is two texels off: with exactly the tiles asked for, the ground within reach is
    /// the level's own, as it is with every tile held.
    #[test]
    fn the_need_reaches_past_the_fade() {
        let (fine, coarse, mut partial) = two_levels();
        let (_, _, mut full) = two_levels();
        let g = fine.grid;
        let (lat, lon) = (
            90.0 - 128.5 * 180.0 / g.h as f64,
            g.west_deg + (256.0 - 30.0) * 360.0 / g.w as f64,
        );
        let (alt, pixel) = (100.0, 1.0e-3);
        for col in 0..2 {
            feed(&mut partial, &coarse, 1, 0, col);
            feed(&mut full, &coarse, 1, 0, col);
        }
        let (across, down) = tiles_of(&g);
        for row in 0..down {
            for col in 0..across {
                feed(&mut full, &fine, 0, row, col);
            }
        }
        for key in partial.needed(lat, lon, alt, pixel) {
            if key.level == 0 {
                feed(&mut partial, &fine, 0, key.row, key.col);
            }
        }
        let dlon = 360.0 / g.w as f64;
        for step in [-2.0, 0.0, 2.0] {
            let at = lon + step * dlon;
            let (a, b) = (
                partial.height_at(lat, at, None).expect("held").0,
                full.height_at(lat, at, None).expect("held").0,
            );
            assert!(
                (a - b).abs() < 1e-9,
                "{step} texels from the eye: {a} with the tiles asked for, {b} with all"
            );
        }
    }

    /// The level held whole is the finest that fits the budget; coarser ones are dropped.
    #[test]
    fn the_whole_level_is_the_finest_within_the_budget() {
        let g = |w, h| grid(w, h);
        let m = manifest_of(
            &[
                (0, g(4096, 2048)),
                (1, g(2048, 1024)),
                (2, g(1024, 512)),
                (3, g(512, 256)),
            ],
            1.0,
        );
        // 128, 32, 8 and 2 tiles: a budget of 32 holds level 1 whole and never asks for 2 or 3.
        let s = Store::holding_whole(m.clone(), 32);
        assert_eq!(s.whole_grid().w, 2048);
        assert_eq!(s.manifest.levels.len(), 2);
        // A budget nothing fits leaves the manifest as it is.
        assert_eq!(Store::holding_whole(m, 1).manifest.levels.len(), 4);
    }

    /// ★ A landed tile is held and says nothing until it is adopted (docs/46 row 118, 4a):
    /// the ground and its generation are as they were, the tile is not asked for again, and
    /// after `adopt` the store is the one the tile was inserted into outright.
    #[test]
    fn a_landed_tile_is_not_the_ground_until_it_is_adopted() {
        let (fine, coarse, mut store) = two_levels();
        for col in 0..2 {
            feed(&mut store, &coarse, 1, 0, col);
        }
        let g = fine.grid;
        let (lat, lon) = (
            90.0 - 128.5 * 180.0 / g.h as f64,
            g.west_deg + 384.5 * 360.0 / g.w as f64,
        );
        let key = TileKey {
            level: 0,
            row: 0,
            col: 1,
        };
        let before = store.height_at(lat, lon, None).unwrap();
        let generation = store.generation();
        let bytes = tile_bytes(&fine, store.manifest.enc, 1, 0);
        assert!(store.missing(&[key]).contains(&key));
        assert!(store.land(key, &bytes, 3));
        assert_eq!(store.landed(), 1);
        assert_eq!(store.height_at(lat, lon, None).unwrap(), before);
        assert_eq!(store.generation(), generation);
        assert!(store.missing(&[key]).is_empty(), "asked for again");
        assert_eq!(store.adopt(), vec![key]);
        assert_eq!(store.landed(), 0);
        assert!(store.generation() > generation);
        let mut outright = two_levels().2;
        for col in 0..2 {
            feed(&mut outright, &coarse, 1, 0, col);
        }
        feed(&mut outright, &fine, 0, 0, 1);
        let adopted = store.height_at(lat, lon, None).unwrap();
        assert_eq!(adopted, outright.height_at(lat, lon, None).unwrap());
        assert!((adopted.0 - before.0).abs() > 1.0);
        // A landed tile that is not kept is let go with the rest.
        assert!(store.land(key, &bytes, 3));
        store.keep_only(&[]);
        assert_eq!(store.landed(), 0);
    }

    /// Letting go of a tile takes its say with it, and its neighbour's shared edge fades again.
    #[test]
    fn letting_go_of_a_tile_restores_the_level_above() {
        let (fine, coarse, mut store) = two_levels();
        for col in 0..2 {
            feed(&mut store, &coarse, 1, 0, col);
        }
        let g = fine.grid;
        let (lat, lon) = (
            90.0 - 128.5 * 180.0 / g.h as f64,
            g.west_deg + 384.5 * 360.0 / g.w as f64,
        );
        let before = store.height_at(lat, lon, None).unwrap();
        feed(&mut store, &fine, 0, 0, 1);
        let generation = store.generation();
        assert!((store.height_at(lat, lon, None).unwrap().0 - before.0).abs() > 1.0);
        let keep = store.needed(0.0, 0.0, 1.0e12, 1.0e-3);
        assert_eq!(store.keep_only(&keep), 1);
        assert_eq!(store.height_at(lat, lon, None).unwrap(), before);
        assert!(store.generation() > generation);
        // The roughness below a footprint comes from a level no coarser than the footprint.
        let coarse_texel = coarse.grid.texel_m(coarse.grid.h / 2)[1];
        assert_eq!(
            store.slope_variance_below(lat, lon, coarse_texel * 0.9),
            0.0
        );
        assert!(store.slope_variance_below(lat, lon, coarse_texel) > 0.0);
    }
}
