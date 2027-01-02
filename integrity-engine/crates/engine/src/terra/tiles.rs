//! **Elevation streamed by necessity** (docs/44 applied to DATA rather than to matter, docs/46 row 27).
//!
//! The shipped global raster is 19.5 km per texel, so below ~20 km altitude the frame sits inside a single
//! texel and every visible bump has to be invented. Measured, that invention is scaled to ~0.003 of what
//! the material could hold and extrapolated with the wrong exponent, and the result is a flat green fill
//! that does not change from 94 m altitude down to 10 cm.
//!
//! No global dataset fixes that by shipping: Copernicus GLO-30 is ~1.8 TB. What fixes it is fetching the
//! metres-per-pixel data **only where the camera is**, which is the engine's own resolution law pointed at
//! a different resource — necessity decides what is fetched, exactly as it decides what is particalized.
//!
//! **The seam.** The engine decides WHICH tiles it needs (that is a resolution decision, and it belongs to
//! the universe); the host fetches and decodes them (that is I/O, and the browser already decodes every
//! other raster this scene uses). The same split `load_world` already uses.
//!
//! **The source** is AWS Terrain Tiles — `terrarium` PNGs, global, unauthenticated, `Access-Control-Allow-
//! Origin: *`, derived from SRTM/other national DEMs. Elevation is packed into RGB, which is the same trick
//! the shipped raster uses, so nothing new had to be invented to read it.

use std::collections::HashMap;

/// **A tile's id hashed in three multiplies.** The store is asked for a tile dozens of times per
/// surface query — the tile under the point, its eight neighbours for the fade, the taps that
/// cross an edge, at every ring — and the standard hasher (SipHash, keyed against hostile input)
/// was 5.4 s of a 72 s descent from space in the browser (docs/46 row 99). Ids here are the
/// engine's own; nothing chooses them to collide.
#[derive(Default, Clone, Copy)]
pub struct TileHasher(u64);

impl std::hash::Hasher for TileHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u32(b as u32);
        }
    }
    fn write_u32(&mut self, v: u32) {
        self.0 = (self.0.rotate_left(5) ^ v as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

type TileMap = HashMap<TileId, Tile, std::hash::BuildHasherDefault<TileHasher>>;

/// The zooms of the rings held, finest first, without a heap allocation: [`TileStore::rings`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Rings {
    z: [u32; MAX_RINGS],
    n: usize,
}

/// ★ **The ladder of rings under a finest zoom `z`, fixed to the world** (docs/46 row 105):
/// `z` itself, then every EVEN zoom beneath it down to the floor. A pixel of one ring is at
/// most four of the ring above, and a step of `z` changes the finest ring alone — counted down
/// from `z` every four zooms, as it was, each step named a wholly different ladder.
fn ladder(z: u32) -> Rings {
    let mut out = Rings::default();
    out.z[0] = z;
    out.n = 1;
    let mut r = z.saturating_sub(1) / RING_STEP * RING_STEP;
    while r >= RING_FLOOR_ZOOM && r < z && out.n < MAX_RINGS {
        out.z[out.n] = r;
        out.n += 1;
        if r < RING_STEP {
            break;
        }
        r -= RING_STEP;
    }
    out
}

/// How far a ring of the patch `(…, z, radius)` reaches, in tiles each way from the centre's:
/// the finest as far as asked; each ring beneath it one, which is already wider than the ring
/// above it (a tile of it is two or four of that ring's).
fn reach(rz: u32, z: u32, radius: i32) -> i32 {
    if rz == z {
        radius
    } else {
        1
    }
}

/// The zooms that answer a point, finest first: two ladders at most. [`TileStore::answering`].
#[derive(Clone, Copy, Debug, Default)]
struct Answering {
    z: [u32; 2 * MAX_RINGS],
    n: usize,
}

impl std::ops::Deref for Answering {
    type Target = [u32];
    fn deref(&self) -> &[u32] {
        &self.z[..self.n]
    }
}

impl std::ops::Deref for Rings {
    type Target = [u32];
    fn deref(&self) -> &[u32] {
        &self.z[..self.n]
    }
}

/// The deepest zoom the AWS terrarium set publishes globally. Beyond it tiles simply 404, and a tile that
/// does not arrive is not an error — it is the resolution ladder running out of rungs, which is the honest
/// floor for measured data and exactly where generated relief has to take over.
pub const MAX_ZOOM: u32 = 15;

/// ★★ **THE TILES ARE HELD AS A STACK OF RINGS, AND EACH FADES TO THE RING BENEATH IT** (docs/46
/// row 97). One 3×3 patch at the viewer's zoom faded straight to the shipped 19.5 km raster: over
/// Kamchatka at 7 km the raster's texel says 552 m where the tiles say 232 m, and that 320 m
/// difference was spread across the outermost tiles as a skirt of slope 0.34 — a cliff ring around
/// the patch, eight times steeper than any ground inside it, with a crease along each corner tile's
/// diagonal where the fade's distance-to-the-nearest-edge changed direction (the hourglass seen
/// 2026-11-07; measured 2026-11-08 with `ground_parts_at`). Now beneath the finest 3×3 sit 3×3
/// patches every [`RING_STEP`] zooms down to [`RING_FLOOR_ZOOM`]: each ring fades over its outer
/// tiles to the ring beneath it, and only the coarsest fades to the raster, where a 10 km pixel
/// meets a 19.5 km one. The coarse rings' tiles arrive first (`missing` lists them first), so a
/// descent sees the ground resolve from the large scale down — and a void tile in a fine ring
/// simply lets the ring beneath answer (the Alps case of row 89, without a rule for it).
pub const RING_STEP: u32 = 2;
/// The coarsest ring: a zoom-4 pixel is 9.8 km at the equator, the last finer than the raster.
pub const RING_FLOOR_ZOOM: u32 = 4;
/// The most rings a stack can hold: the deepest zoom a provider serves (15), then every even
/// zoom beneath it down to the floor.
pub const MAX_RINGS: usize = 7;
/// The most taps a side a ring's mean over a footprint is taken with: the most pixels of a
/// ring a footprint can span before the ring beneath resolves it. Rings are at most four times
/// apart ([`ladder`]), so this is the whole mean. (Rings were sixteen apart and this was a
/// declared shortfall, docs/46 rows 104 and 105.)
pub const FOOTPRINT_TAPS: f64 = 4.0;

/// The zooms of the rings beneath a finest zoom `z`, coarsest LAST (fine to coarse).
pub fn rings_beneath(z: u32) -> Vec<u32> {
    ladder(z)[1..].to_vec()
}

/// Web Mercator's equatorial ground resolution at zoom 0 for a 256-pixel tile (m/px) — the circumference
/// divided by 256. Every other resolution is this halved per zoom and scaled by `cos(latitude)`.
pub const Z0_PIXEL_M: f64 = 156_543.033_928_040_9;

/// **Terrarium's elevation encoding**: `(R·256 + G + B/256) − 32768` metres. Verified against ground truth
/// when this was wired up — Mt Whitney reads 4,417 m against a surveyed 4,421 m, the Dead Sea shore −412 m
/// against −430 m, and Everest 8,732 m against 8,849 m (a ~30 m pixel averages the summit down, which is
/// the data being honest about its own resolution rather than an error).
pub fn terrarium_elevation_m(r: u8, g: u8, b: u8) -> f64 {
    (r as f64) * 256.0 + (g as f64) + (b as f64) / 256.0 - 32768.0
}

/// One tile in the standard slippy-map scheme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileId {
    pub z: u32,
    pub x: u32,
    pub y: u32,
}

/// The ground size of one tile PIXEL (m) at this zoom and latitude. Web Mercator's scale is latitude
/// dependent — a tile at 60°N covers half the ground a tile at the equator does — so a caller asking "how
/// fine is my data here" must ask with a latitude.
pub fn pixel_ground_m(z: u32, lat_deg: f64, tile_px: u32) -> f64 {
    let scale = Z0_PIXEL_M * 256.0 / tile_px.max(1) as f64;
    scale * lat_deg.to_radians().cos().abs() / (1u64 << z) as f64
}

/// **The radius the scheme's ground sizes are stated on**: [`Z0_PIXEL_M`] is that sphere's
/// equator over 256 pixels. A tile spans the same ANGLE on any body, and proportionally less
/// or more ground: on a body of radius `r`, a ground size `g` is the scheme's `g × this / r`.
pub const SCHEME_RADIUS_M: f64 = Z0_PIXEL_M * 256.0 / std::f64::consts::TAU;

/// One degree of arc in the scheme's ground metres: what turns a run stated in the scheme's
/// sizes (a ring's pixel, a feature size) into a step in degrees. Not a body's.
pub const SCHEME_M_PER_DEG: f64 = SCHEME_RADIUS_M * std::f64::consts::PI / 180.0;

/// **The zoom whose pixels are about the size the observer can resolve** — the same angular budget that
/// sizes particle granularity and the raster hand-off, asked about a tile pyramid instead (Law II: "how
/// fine can this viewer resolve" has one answer). Clamped to what the set actually publishes.
pub fn zoom_for_ground_size(target_m: f64, lat_deg: f64, tile_px: u32) -> u32 {
    if !(target_m > 0.0) {
        return MAX_ZOOM;
    }
    let scale = Z0_PIXEL_M * 256.0 / tile_px.max(1) as f64 * lat_deg.to_radians().cos().abs();
    // scale / 2^z ≈ target  ⇒  z ≈ log2(scale / target)
    let z = (scale / target_m).log2().ceil();
    z.clamp(0.0, MAX_ZOOM as f64) as u32
}

/// How far the finest ring reaches each way from the eye's tile: three tiles by three.
pub const VIEW_REACH: i32 = 1;

/// ★ **The zoom of the finest ring, from the VIEW — the one rule for every body** (docs/46
/// rows 102, 105). `across_m` is the ground the frame spans straight down, on a body of
/// `radius_m`. The tile is at most that span and more than half of it (the zoom is a whole
/// number), so [`VIEW_REACH`] tiles each way reach at least half the span from the eye
/// wherever it stands in its tile, and a tile's 256 pixels put at least 256 across the
/// frame. Nothing here knows which body it is asked about: a tile spans an angle, and the
/// radius turns the span into one.
///
/// ★ Measured against a tile of at most HALF the span, five by five (Earth, one browser
/// descent each, 2026-12-22): 140 tiles fetched against 370, 63 held against 94, the
/// window given 16–23 ms a frame at the median against 5–8 (every landing restarts the
/// mesh), and the picture on the sheet as sharp or sharper while moving. Five by five
/// also put the window over its texel ceiling away from the equator, where its finest
/// texel was then coarser than the tiles (Clew Bay 4.8 m against 2.8 m) and two gates'
/// premise fell.
pub fn zoom_for_view(across_m: f64, lat_deg: f64, radius_m: f64) -> u32 {
    zoom_for_ground_size(across_m / 256.0 * SCHEME_RADIUS_M / radius_m, lat_deg, 256)
}

/// The measured rings' answers at one point: `(height_m, weight, pixel_m)` for each ring that
/// measures it with a weight above zero, finest first, ending at the first fully trusted one.
/// Built by [`TileStore::stack_at`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Stack {
    rings: [(f64, f64, f64); MAX_RINGS],
    n: usize,
}

/// **What lies beneath the rings where nothing is measured there** (docs/74 §12): a body
/// with neither raster nor height field has a datum sphere beneath its tiles and that states
/// no feature size. Handed to [`Stack::blend`] as the size beneath, it is never blended
/// with: a ring that answers states its own pixel, and where none answers there is none.
pub const NO_DATUM_M: f64 = f64::INFINITY;

impl Stack {
    /// ★★ **The measured surface, down the whole stack** (docs/46 row 97):
    /// `(height_m, trust, base_feature_m)`. Each ring answers `(e, w)`; the height is
    /// `beneath + w·(e − beneath)` where `beneath` is the same question asked of the rings below
    /// it, and beneath the last ring is the raster.
    pub fn blend(&self, raster_m: f64, raster_step_m: f64) -> (f64, f64, f64) {
        let mut acc = (raster_m, 0.0, raster_step_m);
        for &(e, w, px) in self.rings[..self.n].iter().rev() {
            acc = if w >= 1.0 {
                (e, 1.0, px)
            } else {
                let (below, trust, base) = acc;
                (
                    below + w * (e - below),
                    1.0 - (1.0 - w) * (1.0 - trust),
                    // Beneath a ring there may be no size at all (`NO_DATUM_M`): the
                    // ring's pixel is then the only one stated.
                    if base.is_finite() {
                        base * (px / base).powf(w)
                    } else {
                        px
                    },
                )
            };
        }
        acc
    }

    /// The datums the relief ladder stacks on: `(pixel_m, weight)`, finest first.
    pub fn datums(&self) -> ([(f64, f64); MAX_RINGS], usize) {
        let mut out = [(0.0, 0.0); MAX_RINGS];
        for (o, r) in out.iter_mut().zip(&self.rings[..self.n]) {
            *o = (r.2, r.1);
        }
        (out, self.n)
    }
}

/// The eight neighbours of a tile, `(dx, dy)`, in the order [`Tile::around`] numbers them: the four
/// edges, then the four corners.
pub const AROUND: [(i64, i64); 8] = [
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
];

/// Fractional tile coordinates of a point — the integer part names the tile, the fraction locates the
/// pixel inside it.
pub fn tile_coords(lat_deg: f64, lon_deg: f64, z: u32) -> (f64, f64) {
    let n = (1u64 << z) as f64;
    let x = (lon_deg + 180.0).rem_euclid(360.0) / 360.0 * n;
    // Web Mercator's y is unbounded at the poles, so the projection is only defined to ±85.05°.
    let lat = lat_deg.clamp(-85.051_128, 85.051_128).to_radians();
    let y = (1.0 - (lat.tan() + 1.0 / lat.cos()).ln() / std::f64::consts::PI) / 2.0 * n;
    (x, y)
}

/// The tiles covering a disc of `radius` TILES around the point, at zoom `z`. `radius = 1` is the 3×3
/// patch under the camera. Longitude wraps; latitude is clamped, so a polar camera simply gets fewer
/// distinct tiles rather than an invalid one.
pub fn tiles_around(lat_deg: f64, lon_deg: f64, z: u32, radius: i32) -> Vec<TileId> {
    let n = 1i64 << z;
    let (fx, fy) = tile_coords(lat_deg, lon_deg, z);
    let (cx, cy) = (fx.floor() as i64, fy.floor() as i64);
    let mut out = Vec::new();
    for dy in -radius as i64..=radius as i64 {
        for dx in -radius as i64..=radius as i64 {
            let y = cy + dy;
            if y < 0 || y >= n {
                continue; // past the pole: no tile exists, and inventing one would be a lie
            }
            let x = (cx + dx).rem_euclid(n);
            out.push(TileId {
                z,
                x: x as u32,
                y: y as u32,
            });
        }
    }
    // Nearest first, so a bandwidth-limited host fetches what the camera is looking at before the edges.
    out.sort_by(|a, b| {
        let d = |t: &TileId| {
            let ddx = (t.x as f64 + 0.5) - fx;
            let ddy = (t.y as f64 + 0.5) - fy;
            ddx * ddx + ddy * ddy
        };
        d(a).total_cmp(&d(b))
    });
    out
}

/// A decoded tile: `tile_px` square, RGB(A) interleaved, terrarium-encoded.
pub struct Tile {
    pub id: TileId,
    pub px: u32,
    pub chans: usize,
    pub data: Vec<u8>,
    /// ★ **Every pixel is the void sentinel** — the tile exists on the server and measures nothing.
    /// The terrarium set answers a request past its local coverage with a valid PNG of `0,0,0`
    /// (−32,768 m), not a 404: over the Alps at 46.5 N 10 E, six of the nine zoom-14 tiles and six of
    /// the nine zoom-15 tiles are this (measured 2026-10-24), and the engine read them as ground at
    /// sea level — a 2.3 km pit under every vertex they covered (docs/46 row 89). A void tile is held,
    /// so the host is not asked for it again, and it answers `None` like ground no tile covers.
    pub void: bool,
    /// **Which of the eight tiles around this one are held and measure something** — bit `k` for
    /// the neighbour [`AROUND`]`[k]`. The fade toward an unheld edge asks this of every sample, and
    /// the answer is the same for every sample in the tile: asking the store eight times per
    /// sample was most of what a surface query cost (docs/46 row 99). Kept by
    /// [`TileStore`] whenever the set of tiles changes; meaningless on a tile outside a store.
    pub around: u8,
    /// ★ **Pixels the provider's mosaic seam ran through, repaired from their lateral neighbours** —
    /// a DECLARED stand-in (Law V), counted so it is never silent. The real Alps tiles beside the
    /// void ones carry a one-pixel-wide column, the full height of the tile, of values 2,000–7,000 m
    /// below BOTH its neighbours while those neighbours agree with each other to within metres
    /// (zoom 14 column 26: 2,396 m · −4,156 m · 2,391 m; zoom 15 column 53, the same seam). No
    /// ground is a canyon one pixel wide and three kilometres deep; that is where two source DEMs
    /// were stitched. Read as ground it drew a trench with a 2.9 km step, and fed the slope law a
    /// gradient of 435 that became a 583 m generated spike beside it (docs/46 row 89).
    pub seams_repaired: u32,
    /// ★ **The vertical quantum of the tile's source, measured** ([`terrace_quantum_m`]) — 0 where
    /// the tile shows no terraces (docs/46 row 96).
    pub quantum_m: f64,
    /// The decoded heights, row-major, `NAN` where void — decoded once, for the smoothing's
    /// context (a neighbour reads them each time a tile lands beside it).
    pub heights: Vec<f32>,
    /// **The surface this tile answers with**: the decoded heights where `quantum_m` is 0, else
    /// the smoothest surface within ±½ quantum of them ([`smoothest_within_the_band`]), computed
    /// with the held neighbours as context by [`TileStore::smooth_terraces`]. `NAN` where void.
    pub surface: Vec<f32>,
}

/// The terrarium byte triple that means "no measurement": `0,0,0` decodes to −32,768 m, a depth no
/// ground on Earth reaches (the Challenger Deep is −10,935 m), so it cannot be confused with bathymetry.
#[inline]
pub fn is_void_rgb(r: u8, g: u8, b: u8) -> bool {
    r == 0 && g == 0 && b == 0
}

/// How far below BOTH neighbours a one-pixel line has to sit, along at least nine tenths of a tile's
/// width or height, to be a mosaic seam rather than ground. The deepest slot canyons on Earth are a few
/// hundred metres deep and tens of metres wide; nothing is one pixel wide and this deep with its two
/// walls at the same height.
pub const SEAM_NOTCH_M: f64 = 200.0;

/// ★★ **THE SOURCE'S VERTICAL QUANTUM, AND THE TERRACES IT DRAWS** (docs/46 row 96). The set's
/// deep-zoom tiles are resampled from sources that stored whole metres: over Kamchatka at zoom 15
/// the decoded heights run flat at exactly 240.00 m for thirty pixels, climb one metre over eight,
/// and run flat at 241.00 m — contour terraces, one metre tall, every `1 m / slope` along the ground.
/// Shaded at the data's own step (the appearance patch's finest texel, docs/46 row 95) they are a
/// staircase of chevron ridges across ground that is a plain 3 % slope (seen 2026-11-07 from 500 m;
/// measured 2026-11-08: the pixel-to-pixel slope in the tile's own pixels is bimodal, half the
/// pixels under 0.005 — treads — and half over 0.03 — risers).
///
/// A height stored as a whole metre is a measurement with a band of ±½ m around it, not a line.
/// The surface the engine draws and stands on is the SMOOTHEST surface inside that band: each
/// pixel's height is the data's mean over the box that spans one quantum of rise at the local
/// slope (`q / s` wide — exactly one terrace period, over which a riser and its tread average to the
/// slope they were cut from), clamped back to within half a quantum of the pixel's own datum. On a
/// slope steep enough that a pixel's rise exceeds the quantum the box is a pixel wide and nothing
/// changes; a cliff is clamped back to within half a metre of the data and stays a cliff; the box
/// is bounded at [`TERRACE_REACH_PX`] (half a tile: 357 m at zoom 15, so terraces up to 714 m
/// apart — ground above 0.14 % — are smoothed; flatter ground keeps a metre step every kilometre
/// or more) — a cost bound, declared. The quantum itself is MEASURED from
/// the tile ([`terrace_quantum_m`]), never assumed: a tile stored at the encoding's 1/256 m has no
/// terraces and is left exactly as decoded.
///
/// The box reaches across tile edges into the held neighbours ([`TileStore::smooth_terraces`]),
/// so the surface is one function of position and a tile's edge is not a seam of the smoothing;
/// when a neighbour lands, the band of a held tile within reach of it is smoothed again — one band
/// a frame ([`TileStore::advance_smoothing`]), so no frame pays for all eight.
pub const TERRACE_REACH_PX: i64 = 128;
/// Fewest pixels of a flat run that count as a tread when measuring the quantum.
pub const PLATEAU_PX: usize = 4;
/// Fewest treads a tile must show before a quantum is read off them.
pub const PLATEAU_COUNT_MIN: usize = 16;

/// **The vertical quantum of a tile's source, measured from the tile**, or `None` where the tile
/// shows no terraces. The treads (flat runs of at least [`PLATEAU_PX`] pixels within 1/128 m) are
/// found along every row; their heights are tested for a lattice: the concentration
/// `|mean(exp(2πi·h/q))|` of the tread heights about a lattice of pitch `q` is near 1 when every
/// tread sits on it and near 0 when they do not. The quantum is the COARSEST pitch the treads sit on
/// (concentration ≥ ½) whose double they do not (concentration < ½) — whole metres satisfy every
/// finer lattice too, so the finest passing pitch would always be the encoding's. A tile whose
/// treads span less than four quanta of height cannot show a terrace pattern and answers `None`.
pub fn terrace_quantum_m(heights: &[Option<f64>], w: usize) -> Option<f64> {
    let mut treads: Vec<f64> = Vec::new();
    for row in heights.chunks_exact(w) {
        let mut i = 0;
        while i < w {
            let Some(h0) = row[i] else {
                i += 1;
                continue;
            };
            let mut j = i;
            while j + 1 < w && row[j + 1].is_some_and(|h| (h - h0).abs() <= 1.0 / 128.0) {
                j += 1;
            }
            if j - i + 1 >= PLATEAU_PX {
                let sum: f64 = row[i..=j].iter().map(|h| h.unwrap()).sum();
                treads.push(sum / (j - i + 1) as f64);
            }
            i = j + 1;
        }
    }
    if treads.len() < PLATEAU_COUNT_MIN {
        return None;
    }
    let (lo, hi) = treads
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &h| {
            (a.min(h), b.max(h))
        });
    let concentration = |q: f64| -> f64 {
        let (mut c, mut s) = (0.0f64, 0.0f64);
        for &h in &treads {
            let ph = std::f64::consts::TAU * h / q;
            c += ph.cos();
            s += ph.sin();
        }
        c.hypot(s) / treads.len() as f64
    };
    let pitches = [8.0, 4.0, 2.0, 1.0, 0.5, 0.25, 0.125];
    for pair in pitches.windows(2) {
        let (double, q) = (pair[0], pair[1]);
        if hi - lo >= 4.0 * q && concentration(q) >= 0.5 && concentration(double) < 0.5 {
            return Some(q);
        }
    }
    None
}

/// **The smoothest surface within the measurement band**, for the `rw × rh` pixels at `(x0, y0)`
/// of a `fw × fh` field of decoded heights (`None` where nothing is measured: beyond the held
/// neighbours, or void). Returns those pixels' heights, row-major; a pixel the data does not measure
/// comes back `None` and stays unmeasured.
#[allow(clippy::too_many_arguments)]
pub fn smoothest_within_the_band(
    field: &[Option<f64>],
    fw: usize,
    fh: usize,
    x0: usize,
    y0: usize,
    rw: usize,
    rh: usize,
    quantum_m: f64,
) -> Vec<Option<f64>> {
    // Summed-area tables of the heights and of the count of measured pixels, so a box mean of any
    // size is four lookups.
    let n = fw + 1;
    let mut sum = vec![0.0f64; n * (fh + 1)];
    let mut cnt = vec![0.0f64; n * (fh + 1)];
    for y in 0..fh {
        let (mut rs, mut rc) = (0.0f64, 0.0f64);
        for x in 0..fw {
            if let Some(h) = field[y * fw + x] {
                rs += h;
                rc += 1.0;
            }
            let i = (y + 1) * n + (x + 1);
            sum[i] = sum[i - n] + rs;
            cnt[i] = cnt[i - n] + rc;
        }
    }
    let box_mean = |cx: i64, cy: i64, r: i64| -> Option<f64> {
        let xa = (cx - r).max(0) as usize;
        let ya = (cy - r).max(0) as usize;
        let xb = ((cx + r + 1).min(fw as i64)) as usize;
        let yb = ((cy + r + 1).min(fh as i64)) as usize;
        if xb <= xa || yb <= ya {
            return None;
        }
        let at = |t: &[f64], x: usize, y: usize| t[y * n + x];
        let c = at(&cnt, xb, yb) - at(&cnt, xa, yb) - at(&cnt, xb, ya) + at(&cnt, xa, ya);
        if c <= 0.0 {
            return None;
        }
        let s = at(&sum, xb, yb) - at(&sum, xa, yb) - at(&sum, xb, ya) + at(&sum, xa, ya);
        Some(s / c)
    };
    // The local slope, m/px: the central difference of box means a box apart. First over a
    // 33-px box, then again over the box that slope asks for, since on ground flatter than one
    // quantum per 33 px the first estimate is a tread's (zero) and the box it asks for is the
    // bound; the second reads the slope at that scale.
    let slope_at = |cx: i64, cy: i64, b: i64| -> f64 {
        match (
            box_mean(cx - b, cy, b),
            box_mean(cx + b, cy, b),
            box_mean(cx, cy - b, b),
            box_mean(cx, cy + b, b),
        ) {
            (Some(wm), Some(em), Some(sm), Some(nm)) => {
                ((em - wm) / (2.0 * b as f64)).hypot((nm - sm) / (2.0 * b as f64))
            }
            _ => f64::INFINITY, // at the edge of the data: no smoothing
        }
    };
    let reach_for = |slope: f64| -> i64 {
        if slope > 0.0 {
            (quantum_m / (2.0 * slope))
                .min(TERRACE_REACH_PX as f64)
                .floor() as i64
        } else {
            TERRACE_REACH_PX
        }
    };
    // The reach, once per 4×4 block: the slope it comes from is a box mean's difference over 32 px
    // or more, which does not change across four pixels (measured 2026-11-08: per pixel it was
    // 13 ms a tile at the browser's opt-level, the eight box means of the slope estimate being
    // eight of the nine lookups per pixel).
    const BLOCK: usize = 4;
    let (bw, bh) = (rw.div_ceil(BLOCK), rh.div_ceil(BLOCK));
    let mut reach_of = vec![0i64; bw * bh];
    for by in 0..bh {
        for bx in 0..bw {
            let cx = (x0 + (bx * BLOCK + BLOCK / 2).min(rw - 1)) as i64;
            let cy = (y0 + (by * BLOCK + BLOCK / 2).min(rh - 1)) as i64;
            let mut reach = reach_for(slope_at(cx, cy, 16));
            if reach > 16 {
                reach = reach_for(slope_at(cx, cy, reach));
            }
            reach_of[by * bw + bx] = reach;
        }
    }
    let mut out = vec![None; rw * rh];
    for y in 0..rh {
        for x in 0..rw {
            let (cx, cy) = ((x + x0) as i64, (y + y0) as i64);
            let Some(h) = field[cy as usize * fw + cx as usize] else {
                continue;
            };
            let reach = reach_of[(y / BLOCK) * bw + x / BLOCK];
            let smoothed = if reach >= 1 {
                box_mean(cx, cy, reach).unwrap_or(h)
            } else {
                h
            };
            out[y * rw + x] = Some(smoothed.clamp(h - 0.5 * quantum_m, h + 0.5 * quantum_m));
        }
    }
    out
}

/// Metres → the terrarium byte triple, the inverse of [`terrarium_elevation_m`].
fn terrarium_bytes(metres: f64) -> (u8, u8, u8) {
    let v = (metres + 32768.0).clamp(0.0, 65535.996);
    let r = (v / 256.0).floor();
    let g = (v - r * 256.0).floor();
    let b = ((v - r * 256.0 - g) * 256.0).floor();
    (r as u8, g as u8, b as u8)
}

impl Tile {
    /// Decoded bytes → a tile, with its void-ness measured once rather than guessed later, and the
    /// provider's seam lines repaired and counted.
    pub fn new(id: TileId, px: u32, chans: usize, mut data: Vec<u8>) -> Tile {
        let n = (px as usize) * (px as usize);
        let complete = chans >= 3 && data.len() >= n * chans;
        let void = complete
            && (0..n).all(|i| {
                let o = i * chans;
                is_void_rgb(data[o], data[o + 1], data[o + 2])
            });
        let mut seams_repaired = 0u32;
        if complete && !void && px >= 3 {
            let w = px as usize;
            let e_at = |d: &[u8], x: usize, y: usize| -> Option<f64> {
                let o = (y * w + x) * chans;
                let (r, g, b) = (d[o], d[o + 1], d[o + 2]);
                if is_void_rgb(r, g, b) {
                    None
                } else {
                    Some(terrarium_elevation_m(r, g, b))
                }
            };
            // A notch: the middle sits more than SEAM_NOTCH_M below both sides, and the two sides agree
            // with each other — a real cliff has sides that do not.
            let notch = |a: Option<f64>, m: Option<f64>, b: Option<f64>| -> bool {
                match (a, m, b) {
                    (Some(a), Some(m), Some(b)) => {
                        m < a.min(b) - SEAM_NOTCH_M
                            && (a - b).abs() < 0.2 * a.abs().max(b.abs()).max(1.0)
                    }
                    _ => false,
                }
            };
            let seam_cols: Vec<usize> = (1..w - 1)
                .filter(|&x| {
                    let notched = (0..w)
                        .filter(|&y| {
                            notch(
                                e_at(&data, x - 1, y),
                                e_at(&data, x, y),
                                e_at(&data, x + 1, y),
                            )
                        })
                        .count();
                    notched * 10 >= w * 9
                })
                .collect();
            let seam_rows: Vec<usize> = (1..w - 1)
                .filter(|&y| {
                    let notched = (0..w)
                        .filter(|&x| {
                            notch(
                                e_at(&data, x, y - 1),
                                e_at(&data, x, y),
                                e_at(&data, x, y + 1),
                            )
                        })
                        .count();
                    notched * 10 >= w * 9
                })
                .collect();
            for &x in &seam_cols {
                for y in 0..w {
                    if let (Some(a), Some(b)) = (e_at(&data, x - 1, y), e_at(&data, x + 1, y)) {
                        let (r, g, bb) = terrarium_bytes(0.5 * (a + b));
                        let o = (y * w + x) * chans;
                        data[o] = r;
                        data[o + 1] = g;
                        data[o + 2] = bb;
                        seams_repaired += 1;
                    }
                }
            }
            for &y in &seam_rows {
                for x in 0..w {
                    if let (Some(a), Some(b)) = (e_at(&data, x, y - 1), e_at(&data, x, y + 1)) {
                        let (r, g, bb) = terrarium_bytes(0.5 * (a + b));
                        let o = (y * w + x) * chans;
                        data[o] = r;
                        data[o + 1] = g;
                        data[o + 2] = bb;
                        seams_repaired += 1;
                    }
                }
            }
            if seams_repaired > 0 {
                log::info!(
                    "tile {}/{}/{}: repaired {} seam pixel(s) across {} column(s) and {} row(s)",
                    id.z,
                    id.x,
                    id.y,
                    seams_repaired,
                    seam_cols.len(),
                    seam_rows.len()
                );
            }
        }
        let mut tile = Tile {
            id,
            px,
            chans,
            data,
            void,
            seams_repaired,
            quantum_m: 0.0,
            heights: Vec::new(),
            surface: Vec::new(),
            around: 0,
        };
        let heights = tile.decoded();
        if complete && !void {
            tile.quantum_m = terrace_quantum_m(&heights, px as usize).unwrap_or(0.0);
        }
        tile.heights = heights
            .iter()
            .map(|h| h.map_or(f32::NAN, |h| h as f32))
            .collect();
        tile.surface = tile.heights.clone();
        if tile.quantum_m > 0.0 {
            // Smoothed by the store on the frames after it lands (`TileStore::advance_smoothing`),
            // with its neighbours as context; until then it answers as measured.
            log::info!(
                "tile {}/{}/{}: source quantum {} m, terraces to be smoothed within the band",
                id.z,
                id.x,
                id.y,
                tile.quantum_m
            );
        }
        tile
    }

    /// The decoded heights, row-major, `None` where void.
    pub fn decoded(&self) -> Vec<Option<f64>> {
        let n = (self.px as usize) * (self.px as usize);
        (0..n)
            .map(|i| {
                let o = i * self.chans;
                if o + 2 >= self.data.len() {
                    return None;
                }
                let (r, g, b) = (self.data[o], self.data[o + 1], self.data[o + 2]);
                if is_void_rgb(r, g, b) {
                    None
                } else {
                    Some(terrarium_elevation_m(r, g, b))
                }
            })
            .collect()
    }

    /// Bilinear elevation (m) at a fractional pixel, clamped at the tile's own edges. Interpolating the
    /// DECODED metres rather than the packed bytes, for the same reason `Raster::elevation_m_at` does:
    /// the packing is not linear, so lerping the bytes would blend two different powers of 256.
    ///
    /// `None` when any of the four pixels is the void sentinel: a measurement interpolated with "no
    /// measurement" is not a measurement. The provider's mosaic seam — a one-pixel line of garbage that
    /// is NOT the sentinel — is repaired at decode (`Tile::new`, `seams_repaired`), so by the time a
    /// sample is asked for here it is gone.
    /// One pixel of the SURFACE, `None` where the measurement is void or the surface has none.
    pub fn surface_px(&self, ix: usize, iy: usize) -> Option<f64> {
        let i = iy * self.px as usize + ix;
        let o = i * self.chans;
        if is_void_rgb(self.data[o], self.data[o + 1], self.data[o + 2]) {
            return None;
        }
        let h = self.surface[i];
        (!h.is_nan()).then_some(h as f64)
    }

    fn elevation_at_px(&self, px: f64, py: f64) -> Option<f64> {
        self.bilinear(px, py, |i| {
            let h = self.surface[i];
            (!h.is_nan()).then_some(h as f64)
        })
    }

    /// [`elevation_at_px`](Self::elevation_at_px) on the decoded BYTES — the measurement itself,
    /// before the terraces were smoothed (docs/46 row 96).
    pub fn measured_at_px(&self, px: f64, py: f64) -> Option<f64> {
        self.bilinear(px, py, |i| {
            let o = i * self.chans;
            Some(terrarium_elevation_m(
                self.data[o],
                self.data[o + 1],
                self.data[o + 2],
            ))
        })
    }

    fn bilinear(&self, px: f64, py: f64, value: impl Fn(usize) -> Option<f64>) -> Option<f64> {
        let n = self.px as i64;
        // The SURFACE, not the bytes: the bytes are the measurement, the surface is the smoothest
        // ground within its band (docs/46 row 96) — identical where the source has no quantum.
        let at = |ix: i64, iy: i64| -> Option<f64> {
            let ix = ix.clamp(0, n - 1) as usize;
            let iy = iy.clamp(0, n - 1) as usize;
            let i = iy * self.px as usize + ix;
            let o = i * self.chans;
            if is_void_rgb(self.data[o], self.data[o + 1], self.data[o + 2]) {
                None
            } else {
                value(i)
            }
        };
        let (x0, y0) = (px.floor() as i64, py.floor() as i64);
        let (tx, ty) = (px - x0 as f64, py - y0 as f64);
        let top = at(x0, y0)? * (1.0 - tx) + at(x0 + 1, y0)? * tx;
        let bot = at(x0, y0 + 1)? * (1.0 - tx) + at(x0 + 1, y0 + 1)? * tx;
        Some(top * (1.0 - ty) + bot * ty)
    }
}

impl TileId {
    /// The ground under the `w × h` pixels at `(x, y)` of this tile of `px` pixels a side,
    /// `(lat_s, lat_n, lon_w, lon_e)` degrees.
    pub fn bounds_deg_of_px(
        &self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        px: u32,
    ) -> (f64, f64, f64, f64) {
        let n = (1u64 << self.z) as f64;
        let p = px.max(1) as f64;
        let lon = |fx: f64| fx / n * 360.0 - 180.0;
        let lat = |fy: f64| {
            (std::f64::consts::PI * (1.0 - 2.0 * fy / n))
                .sinh()
                .atan()
                .to_degrees()
        };
        let (x0, x1) = (
            self.x as f64 + x as f64 / p,
            self.x as f64 + (x + w) as f64 / p,
        );
        let (y0, y1) = (
            self.y as f64 + y as f64 / p,
            self.y as f64 + (y + h) as f64 / p,
        );
        (lat(y1), lat(y0), lon(x0), lon(x1))
    }

    /// This tile's ground, `(lat_s, lat_n, lon_w, lon_e)` degrees — the inverse of [`tile_coords`]
    /// at the tile's corners.
    /// **Where this tile landing or going can move what the rings answer**: the tile and
    /// its eight neighbours ([`SurfaceChange`]).
    pub fn influence(&self) -> SurfaceChange {
        let n = 1u32 << self.z;
        let at = |x: u32, y: u32| TileId { z: self.z, x, y }.bounds_deg();
        SurfaceChange {
            north: at(self.x, self.y.saturating_sub(1)).1,
            south: at(self.x, (self.y + 1).min(n - 1)).0,
            lons: (self.x > 0 && self.x + 1 < n)
                .then(|| (at(self.x - 1, self.y).2, at(self.x + 1, self.y).3)),
            band: false,
        }
    }

    pub fn bounds_deg(&self) -> (f64, f64, f64, f64) {
        let n = (1u64 << self.z) as f64;
        let lon = |x: f64| x / n * 360.0 - 180.0;
        let lat = |y: f64| {
            (std::f64::consts::PI * (1.0 - 2.0 * y / n))
                .sinh()
                .atan()
                .to_degrees()
        };
        (
            lat(self.y as f64 + 1.0),
            lat(self.y as f64),
            lon(self.x as f64),
            lon(self.x as f64 + 1.0),
        )
    }
}

/// The tiles currently held, and the patch they are being held for.
#[derive(Default)]
pub struct TileStore {
    tiles: TileMap,
    /// The radius of the body the tiles lie on, m; `None`: the scheme's own sphere.
    body_radius_m: Option<f64>,
    /// The pixels a side of a measuring tile of each zoom held, 0 where none is — kept with
    /// the neighbour masks, whenever the set of tiles changes. Every ring's pixel size is asked
    /// of every surface sample, and finding it by looking through the tiles held was a walk
    /// over all of them, per ring, per sample (docs/46 row 105).
    px_at_zoom: [u32; 32],
    /// The patch the engine last asked for — centre and zoom. Sampling blends OUT to the patch edge, so
    /// this is what says where the edge is.
    want: Option<(f64, f64, u32, i32)>, // lat, lon, zoom, radius
    /// **The ladder being left** (docs/46 row 104): the patch wanted before the zoom last
    /// stepped. Its tiles stay held and keep answering until every tile of the ladder wanted
    /// now has been answered; nothing of it is asked of the host.
    leaving: Option<(f64, f64, u32, i32)>,
    /// Tiles that arrived entirely void — where the data stops, remembered so the zoom stops there too.
    known_void: std::collections::HashSet<TileId>,
    /// **Counts every change to what this store holds or is asked for** — the key a cache built
    /// from the tiles (the appearance patch, docs/73) compares against, so that a tile arriving
    /// after the camera stopped moving still reaches the picture (the lesson of `flora::Built`,
    /// docs/46 row 52: a cache keyed on anything but its inputs lies).
    generation: u64,
    /// Tiles whose surface was smoothed again because a neighbour landed — for a consumer that
    /// cached their old surface (the appearance patch's rects) to redo them. Drained by
    /// [`take_resmoothed`](Self::take_resmoothed).
    resmoothed: Vec<(TileId, usize, usize, usize, usize)>,
    /// Bands of held tiles waiting to be smoothed again with a newly landed neighbour as context:
    /// `(tile, x, y, w, h)` in the tile's pixels. One a frame ([`advance_smoothing`](Self::advance_smoothing)).
    pending_smoothing: Vec<(TileId, usize, usize, usize, usize)>,
    /// **Counts every change to a surface held or to which tiles are held** — a landing, an
    /// eviction, a band smoothed again: what a copy of the store on a device compares
    /// against ([`surface_epoch`](Self::surface_epoch), docs/74 §10).
    surface_epoch: u64,
    /// The measuring tiles whose surface is new or has moved since
    /// [`take_device_dirty`](Self::take_device_dirty).
    device_dirty: Vec<TileId>,
    /// Which tile each of the last changes counted by `surface_epoch` was to, oldest
    /// first: `(the epoch it made, the tile)`. An eviction of several tiles is several
    /// entries of one epoch. ([`surface_changes_since`](Self::surface_changes_since).)
    surface_changes: std::collections::VecDeque<(u64, SurfaceChange)>,
}

/// **Where one change to the store's surface can move what the rings answer**, degrees.
/// A landing or an eviction: the tile and its eight neighbours (the bilinear read across an
/// edge, and the fade toward a neighbour that is not held, which runs one tile). A band
/// smoothed again: the band and one pixel around it (the bilinear read; no fade moves).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceChange {
    pub south: f64,
    pub north: f64,
    /// `(west, east)`; `None` where the region wraps the scheme's edge: every longitude.
    pub lons: Option<(f64, f64)>,
    /// A band smoothed again, not a tile landed or gone.
    pub band: bool,
}

/// How many changes [`TileStore::surface_changes_since`] remembers. Past them it answers
/// "everything may have changed", so the number is a cost and never a correctness.
const SURFACE_CHANGES_KEPT: usize = 4096;

impl TileStore {
    /// ★ **The body the tiles lie on** (docs/74 §12). The scheme states its ground on its own
    /// sphere ([`SCHEME_RADIUS_M`]); every size and slope that LEAVES the store is on this
    /// body: a ring's pixel in a [`Stack`], [`ring_pixel_m`](Self::ring_pixel_m), the
    /// device's rows, [`stack_slope`](Self::stack_slope). What is compared inside the store
    /// (a footprint against a ring) stays in the scheme's metres, as its callers hand it.
    pub fn set_body_radius(&mut self, radius_m: f64) {
        self.body_radius_m = (radius_m.is_finite() && radius_m > 0.0).then_some(radius_m);
    }

    /// A length on the body over the same length as the scheme states it.
    fn on_body(&self) -> f64 {
        self.body_radius_m.map_or(1.0, |r| r / SCHEME_RADIUS_M)
    }

    /// A length on the body, as the scheme states it.
    pub fn scheme_m(&self, on_body_m: f64) -> f64 {
        on_body_m / self.on_body()
    }

    /// The ground size of a pixel of the ring at `z` at this latitude, on the body.
    fn ring_ground_m(&self, z: u32, lat: f64) -> f64 {
        self.pixel_at_zoom(z, lat) * self.on_body()
    }

    fn note_surface_change(&mut self, change: SurfaceChange) {
        if self.surface_changes.len() == SURFACE_CHANGES_KEPT {
            self.surface_changes.pop_front();
        }
        self.surface_changes.push_back((self.surface_epoch, change));
    }

    /// **Where the store's surface changed since it stood at `epoch`** (a landing, an
    /// eviction, a band smoothed again), or `None` where that is further back than is
    /// remembered and anything may have.
    pub fn surface_changes_since(&self, epoch: u64) -> Option<Vec<SurfaceChange>> {
        if epoch >= self.surface_epoch {
            return Some(Vec::new());
        }
        // Every epoch after `epoch` must be in the log: the oldest entry is at or before
        // the first of them.
        match self.surface_changes.front() {
            Some(&(first, _)) if first <= epoch + 1 => Some(
                self.surface_changes
                    .iter()
                    .filter(|c| c.0 > epoch)
                    .map(|c| c.1)
                    .collect(),
            ),
            _ => None,
        }
    }

    pub fn len(&self) -> usize {
        self.tiles.len()
    }
    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    /// The generation: changes whenever a tile lands, is dropped, or the patch asked for moves.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The patch last asked for: `(lat, lon, zoom, radius)`.
    pub fn want(&self) -> Option<(f64, f64, u32, i32)> {
        self.want
    }

    /// The ground the asked-for patch covers, `(lat_s, lat_n, lon_w, lon_e)` degrees — the union of
    /// its tiles' bounds, with the longitudes unwrapped about the patch's centre so a patch over the
    /// dateline is one span (`lon_e` may exceed 180).
    pub fn patch_bounds_deg(&self) -> Option<(f64, f64, f64, f64)> {
        let (lat, lon, z, r) = self.want?;
        let mut b: Option<(f64, f64, f64, f64)> = None;
        for id in tiles_around(lat, lon, z, r) {
            let (s, n, mut w, mut e) = id.bounds_deg();
            // Unwrap about the centre: a tile's west edge more than half a turn from the centre is
            // the same tile a turn over.
            while w - lon > 180.0 {
                w -= 360.0;
                e -= 360.0;
            }
            while w - lon < -180.0 {
                w += 360.0;
                e += 360.0;
            }
            b = Some(match b {
                None => (s, n, w, e),
                Some((bs, bn, bw, be)) => (bs.min(s), bn.max(n), bw.min(w), be.max(e)),
            });
        }
        b
    }

    /// Declare the patch the observer needs. Tiles outside it are dropped, which is what bounds the store
    /// without an eviction policy needing to be invented: the camera moving IS the eviction.
    pub fn want_patch(&mut self, lat: f64, lon: f64, z: u32, radius: i32) {
        // ★ The zoom stepping names a different LADDER (the rings are counted down from it,
        // four zooms apart): the one being left stays held, and answers, until the new one
        // covers the ground (docs/46 row 104). Dropped at the step, it left the ground to the
        // raster until the new tiles landed.
        if let Some(prev) = self.want {
            if prev.2 != z && self.tiles.keys().any(|id| ladder(prev.2).contains(&id.z)) {
                self.leaving = Some(prev);
            }
        }
        if self.leaving.is_some_and(|l| l.2 == z) {
            self.leaving = None; // back on the ladder it was leaving
        }
        self.want = Some((lat, lon, z, radius));
        self.keep_what_is_wanted();
    }

    /// Drop every tile neither the patch wanted nor the ladder being left names — and the
    /// ladder being left itself, once every tile of the patch wanted has been answered.
    fn keep_what_is_wanted(&mut self) {
        let Some((lat, lon, z, radius)) = self.want else {
            return;
        };
        if self.leaving.is_some() && self.missing().is_empty() {
            self.leaving = None;
        }
        let before = self.tiles.len();
        // The generation follows the TILES: a centre moving within its tile changes nothing held,
        // and a consumer that cares which tiles the patch names reads them through `want()`.
        let mut keep: std::collections::HashSet<TileId> = self
            .ring_zooms()
            .into_iter()
            .flat_map(|rz| tiles_around(lat, lon, rz, reach(rz, z, radius)))
            .collect();
        if let Some((la, lo, lz, lr)) = self.leaving {
            keep.extend(
                ladder(lz)
                    .iter()
                    .flat_map(|&rz| tiles_around(la, lo, rz, reach(rz, lz, lr))),
            );
        }
        let gone: Vec<TileId> = self
            .tiles
            .keys()
            .filter(|id| !keep.contains(id))
            .copied()
            .collect();
        self.tiles.retain(|id, _| keep.contains(id));
        if self.tiles.len() != before {
            self.generation += 1;
            self.surface_epoch += 1;
            for id in gone {
                self.note_surface_change(id.influence());
            }
            self.note_neighbours();
        }
    }

    /// The zooms that ANSWER, finest first: the ladder wanted, and between its rings those of
    /// the ladder being left while it is held.
    fn answering(&self) -> Answering {
        let mut out = Answering::default();
        for &z in self.rings().iter() {
            out.z[out.n] = z;
            out.n += 1;
        }
        if let Some((_, _, lz, _)) = self.leaving {
            for &z in ladder(lz).iter() {
                if !out.z[..out.n].contains(&z) {
                    out.z[out.n] = z;
                    out.n += 1;
                }
            }
            out.z[..out.n].sort_unstable_by(|a, b| b.cmp(a));
        }
        out
    }

    /// The zooms held, finest first: the patch asked for and the rings beneath it.
    pub fn ring_zooms(&self) -> Vec<u32> {
        self.rings().to_vec()
    }

    /// [`ring_zooms`](Self::ring_zooms) on the stack — what the surface query asks, several
    /// times per point (a `Vec` each time was 1.75 s of a 72 s descent, docs/46 row 99).
    pub fn rings(&self) -> Rings {
        match self.want {
            Some((_, _, z, _)) => ladder(z),
            None => Rings::default(),
        }
    }

    /// The tiles held that measure ground (not void), the finest ring first and nearest the
    /// patch's centre first within a ring — the order the appearance patch integrates them in
    /// (docs/46 row 95). Every ring: the ground a coarser ring alone covers is drawn from it, so
    /// its appearance is integrated over it too (docs/46 row 97).
    pub fn held_nearest_first(&self) -> Vec<TileId> {
        let Some((lat, lon, zw, r)) = self.want else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for z in self.ring_zooms() {
            out.extend(
                tiles_around(lat, lon, z, reach(z, zw, r))
                    .into_iter()
                    .filter(|id| self.tiles.get(id).is_some_and(|t| !t.void)),
            );
        }
        out
    }

    /// The ring one step finer than zoom `z`, if there is one.
    pub fn ring_above(&self, z: u32) -> Option<u32> {
        let zooms = self.ring_zooms();
        let i = zooms.iter().position(|&rz| rz == z)?;
        (i > 0).then(|| zooms[i - 1])
    }

    /// The ground a ring covers in full — `(lat_s, lat_n, lon_w, lon_e)` of its tiles' union —
    /// when EVERY tile of the ring is held and measured, so the ring beneath need not be
    /// integrated there; `None` while any is missing. (A union across the antimeridian is not
    /// one rectangle in longitude; such a ring reports `None` and the ring beneath builds under
    /// it, which is correct and merely more work.)
    pub fn ring_union_held(&self, z: u32) -> Option<(f64, f64, f64, f64)> {
        let (lat, lon, zw, r) = self.want?;
        let ids = tiles_around(lat, lon, z, reach(z, zw, r));
        if ids.is_empty()
            || !ids
                .iter()
                .all(|id| self.tiles.get(id).is_some_and(|t| !t.void))
        {
            return None;
        }
        let mut u = (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        );
        for id in &ids {
            let (s, n, w, e) = id.bounds_deg();
            if w > e {
                return None;
            }
            u = (u.0.min(s), u.1.max(n), u.2.min(w), u.3.max(e));
        }
        Some(u)
    }

    /// The tiles the current patch needs that are not held yet: the coarsest ring first (it
    /// covers the most ground per tile, and is what the finer rings fade into), nearest first
    /// within a ring.
    pub fn missing(&self) -> Vec<TileId> {
        let Some((lat, lon, zw, r)) = self.want else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for rz in self.ring_zooms().into_iter().rev() {
            out.extend(
                tiles_around(lat, lon, rz, reach(rz, zw, r))
                    .into_iter()
                    .filter(|id| !self.tiles.contains_key(id)),
            );
        }
        out
    }

    /// **Whether the stream has settled**: every tile the patch asked for has been answered —
    /// held, measured or void — and no smoothing waits. Until then the surface under the patch
    /// is still changing (a tile to land moves its neighbours' fades and bands, and answers where
    /// the ring beneath answers now), so anything integrated from it is integrated again.
    pub fn settled(&self) -> bool {
        self.pending_smoothing.is_empty() && self.missing().is_empty()
    }

    /// Whether no smoothing waits: what is left of [`settled`](Self::settled) once nothing
    /// more is coming (a rig's stream that has ended holds tiles asked for and never to be
    /// answered, and they are not work).
    pub fn smoothed(&self) -> bool {
        self.pending_smoothing.is_empty()
    }

    /// Returns whether the tile's own smoothing was queued (its surface is its raw heights until
    /// the next frame's [`advance_smoothing`](Self::advance_smoothing) reaches it).
    pub fn insert(&mut self, tile: Tile) -> bool {
        // Only keep what the current patch wants — a tile that arrives after the camera moved is stale.
        if let Some((lat, lon, zw, r)) = self.want {
            if !self.ring_zooms().contains(&tile.id.z)
                || !tiles_around(lat, lon, tile.id.z, reach(tile.id.z, zw, r)).contains(&tile.id)
            {
                return false;
            }
        }
        if tile.void {
            // Remembered past eviction: this is where the DATA stops, and the zoom must not ask past
            // it again next frame (`deepest_measured_zoom`).
            self.known_void.insert(tile.id);
        }
        let id = tile.id;
        let measured = !tile.void;
        let terraced = measured && tile.quantum_m > 0.0;
        self.tiles.insert(id, tile);
        self.note_neighbours();
        self.generation += 1;
        self.surface_epoch += 1;
        self.note_surface_change(id.influence());
        if measured {
            self.device_dirty.push(id);
        }
        if self.leaving.is_some() {
            self.keep_what_is_wanted();
        }
        if measured {
            // Each held neighbour's band within reach of the new tile, queued; then the new tile
            // itself, queued LAST so it is smoothed first (the queue is a stack): a frame's
            // budget of smoothing, not a landing's worth in one frame.
            let n = 1i64 << id.z;
            let w = self.tiles[&id].px as usize;
            let pad = (TERRACE_REACH_PX as usize).min(w);
            for dy in -1..=1i64 {
                for dx in -1..=1i64 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let y = id.y as i64 + dy;
                    if y < 0 || y >= n {
                        continue;
                    }
                    let nid = TileId {
                        z: id.z,
                        x: (id.x as i64 + dx).rem_euclid(n) as u32,
                        y: y as u32,
                    };
                    let Some(nt) = self.tiles.get(&nid) else {
                        continue;
                    };
                    if nt.void || nt.quantum_m <= 0.0 || nt.px as usize != w {
                        continue;
                    }
                    // The neighbour's band facing the new tile: the new tile is at (dx, dy) from
                    // it, so the band is its east side when dx = +1, its west when dx = −1, …
                    let (bx, bw) = match dx {
                        1 => (w - pad, pad),
                        -1 => (0, pad),
                        _ => (0, w),
                    };
                    let (by, bh) = match dy {
                        1 => (w - pad, pad),
                        -1 => (0, pad),
                        _ => (0, w),
                    };
                    let band = (nid, bx, by, bw, bh);
                    if !self.pending_smoothing.contains(&band) {
                        self.pending_smoothing.push(band);
                    }
                }
            }
            if terraced {
                self.pending_smoothing.push((id, 0, 0, w, w));
            }
        }
        terraced
    }

    /// **Smooth queued bands until `budget_s` has passed** (at least one if any waits): returns
    /// `(did_work, bands_still_queued)`. A frame calls this once with its share, so a tile landing
    /// costs no frame more than that share.
    pub fn advance_smoothing(&mut self, budget_s: f64) -> (bool, usize) {
        let t0 = crate::clock::now_seconds();
        let mut did = false;
        while let Some((id, x, y, w, h)) = self.pending_smoothing.pop() {
            if self.smooth_terraces_rect(id, x, y, w, h) {
                self.resmoothed.push((id, x, y, w, h));
                self.surface_epoch += 1;
                if let Some(px) = self.tiles.get(&id).map(|t| t.px) {
                    // One pixel around the band, kept inside the tile's own row of the
                    // scheme: past its edge the neighbour's pixel is the neighbour's.
                    let (x0, y0) = (x.saturating_sub(1), y.saturating_sub(1));
                    let (x1, y1) = ((x + w + 1).min(px as usize), (y + h + 1).min(px as usize));
                    let (south, north, west, east) =
                        id.bounds_deg_of_px(x0, y0, x1 - x0, y1 - y0, px);
                    // A neighbour's bilinear read reaches half a pixel into this tile's
                    // edge: a band on an edge reaches a pixel of the neighbour's ground.
                    let (ps, pn, pw, pe) = id.bounds_deg_of_px(0, 0, 1, 1, px);
                    let (dlat, dlon) = (pn - ps, pe - pw);
                    self.note_surface_change(SurfaceChange {
                        south: south - dlat,
                        north: north + dlat,
                        lons: (west - dlon > -180.0 && east + dlon < 180.0)
                            .then_some((west - dlon, east + dlon)),
                        band: true,
                    });
                } else {
                    self.note_surface_change(id.influence());
                }
                if !self.device_dirty.contains(&id) {
                    self.device_dirty.push(id);
                }
                did = true;
            }
            if crate::clock::now_seconds() - t0 >= budget_s {
                break;
            }
        }
        (did, self.pending_smoothing.len())
    }

    /// Smooth every queued band now — what a rig calls so it reads the finished surface.
    pub fn finish_smoothing(&mut self) {
        while self.advance_smoothing(f64::INFINITY).1 > 0 {}
    }

    /// The bands whose surface moved since the last call — `(tile, x, y, w, h)` in the tile's
    /// pixels — so the appearance built over exactly that ground, and no more, is built again.
    pub fn take_resmoothed(&mut self) -> Vec<(TileId, usize, usize, usize, usize)> {
        std::mem::take(&mut self.resmoothed)
    }

    /// **Smooth a held tile's terraces with its held neighbours as context** (docs/46 row 96):
    /// the box that spans one quantum of rise may reach [`TERRACE_REACH_PX`] past the tile's edge,
    /// and with the neighbours in the field the surface is continuous across it. Returns whether
    /// the tile has a quantum and was recomputed.
    pub fn smooth_terraces(&mut self, id: TileId) -> bool {
        let Some(w) = self.tiles.get(&id).map(|t| t.px as usize) else {
            return false;
        };
        self.smooth_terraces_rect(id, 0, 0, w, w)
    }

    /// [`smooth_terraces`](Self::smooth_terraces) for the `rw × rh` pixels at `(rx, ry)` of the
    /// tile, with the field around them reaching [`TERRACE_REACH_PX`] into the held neighbours.
    pub fn smooth_terraces_rect(
        &mut self,
        id: TileId,
        rx: usize,
        ry: usize,
        rw: usize,
        rh: usize,
    ) -> bool {
        let Some(t) = self.tiles.get(&id) else {
            return false;
        };
        if t.void || t.quantum_m <= 0.0 {
            return false;
        }
        let (w, q) = (t.px as usize, t.quantum_m);
        let pad = TERRACE_REACH_PX as usize;
        // The field, in the tile's pixel coordinates: from (rx − pad, ry − pad), fw × fh.
        let (fx0, fy0) = (rx as i64 - pad as i64, ry as i64 - pad as i64);
        let (fw, fh) = (rw + 2 * pad, rh + 2 * pad);
        let mut field: Vec<Option<f64>> = vec![None; fw * fh];
        let n = 1i64 << id.z;
        for dy in -1..=1i64 {
            for dx in -1..=1i64 {
                let y = id.y as i64 + dy;
                if y < 0 || y >= n {
                    continue;
                }
                let nid = TileId {
                    z: id.z,
                    x: (id.x as i64 + dx).rem_euclid(n) as u32,
                    y: y as u32,
                };
                let Some(nt) = self.tiles.get(&nid) else {
                    continue;
                };
                if nt.void || nt.px as usize != w {
                    continue;
                }
                // The neighbour's pixel (tx, ty) sits at (tx + dx·w, ty + dy·w) in the tile's
                // coordinates; copy the part that falls inside the field.
                let (ox, oy) = (dx * w as i64 - fx0, dy * w as i64 - fy0);
                let tx_lo = (-ox).clamp(0, w as i64) as usize;
                let tx_hi = (fw as i64 - ox).clamp(0, w as i64) as usize;
                let ty_lo = (-oy).clamp(0, w as i64) as usize;
                let ty_hi = (fh as i64 - oy).clamp(0, w as i64) as usize;
                for ty in ty_lo..ty_hi {
                    let fy = (ty as i64 + oy) as usize;
                    let row = &nt.heights[ty * w..(ty + 1) * w];
                    for tx in tx_lo..tx_hi {
                        let v = row[tx];
                        if !v.is_nan() {
                            field[fy * fw + (tx as i64 + ox) as usize] = Some(v as f64);
                        }
                    }
                }
            }
        }
        let smooth = smoothest_within_the_band(&field, fw, fh, pad, pad, rw, rh, q);
        // Report a change only where the surface MOVED. A tile whose ground is steeper than one
        // quantum per pixel everywhere (a coarse ring over hills) has terraces the box cannot
        // span and comes back identical; saying it changed sent the appearance over it to be
        // built again, and at a 9 km pixel "over it" is the whole window (2026-11-08).
        let t = self.tiles.get_mut(&id).expect("held");
        let mut changed = false;
        for y in 0..rh {
            for x in 0..rw {
                let v = smooth[y * rw + x].map_or(f32::NAN, |h| h as f32);
                let slot = &mut t.surface[(ry + y) * w + rx + x];
                if v.to_bits() != slot.to_bits() && !(v.is_nan() && slot.is_nan()) {
                    *slot = v;
                    changed = true;
                }
            }
        }
        changed
    }

    /// ★ **The deepest zoom at which the data has measured THIS ground**, no deeper than `z`. The set
    /// publishes to zoom 15 globally, but its coverage at the deep zooms is local — over the Alps the
    /// zoom-14 and zoom-15 tiles are void where the zoom-13 ones are real. `zoom_for_ground_size`
    /// says what the viewer could resolve; this says what the data can answer, and the patch is asked
    /// for at the shallower of the two. A void is learned by fetching it once (`insert`), so a descent
    /// pays one empty tile per step past the data, not an empty surface.
    pub fn deepest_measured_zoom(&self, lat: f64, lon: f64, z: u32) -> u32 {
        let mut z = z;
        while z > 0 {
            let (fx, fy) = tile_coords(lat, lon, z);
            let id = TileId {
                z,
                x: (fx.floor() as i64).rem_euclid(1i64 << z) as u32,
                y: fy.floor() as u32,
            };
            if !self.known_void.contains(&id) {
                break;
            }
            z -= 1;
        }
        z
    }

    /// The ground size of one held pixel at this latitude — what the generated relief must key off where
    /// tiles cover, in place of the global raster's 19.5 km.
    pub fn pixel_ground_m(&self, lat: f64) -> Option<f64> {
        let (_, _, z, _) = self.want?;
        // A measured tile's: an absent tile is answered with one void pixel (docs/46 row 98).
        let px = self.tiles.values().find(|t| !t.void)?.px;
        Some(pixel_ground_m(z, lat, px))
    }

    /// **The finest datum covering a point, and how much to trust it** — `(metres, weight)` from
    /// the finest ring that measures the point, weight in `[0,1]`. `None` when no held tile covers
    /// it. For the surface itself use [`blend`](Self::blend), which carries the weight down the
    /// whole stack; this answers "what does the finest tile say here" for diagnostics and tests.
    pub fn elevation_m_at(&self, lat: f64, lon: f64) -> Option<(f64, f64)> {
        self.answering()
            .iter()
            .find_map(|&z| self.elevation_at_zoom(z, lat, lon))
    }

    /// ★★ **The measured surface at a point, down the whole stack** (docs/46 row 97):
    /// `(height_m, trust, base_feature_m)`. Each ring, finest first, answers `(e, w)`; the height is
    /// `beneath + w·(e − beneath)` where `beneath` is the same question asked of the rings below it,
    /// and at the bottom the raster. `trust` is how far the answer is measured ground rather than
    /// the raster (1 − Π(1 − wᵢ)); `base_feature_m` is the datum's feature size blended the same
    /// way — the raster's step where nothing covers the point, a ring's pixel where it is trusted.
    /// A ring that is fully trusted here (w = 1) ends the walk: the rings beneath cannot change
    /// the answer, so inside a patch this costs one lookup.
    pub fn blend(&self, lat: f64, lon: f64, raster_m: f64, raster_step_m: f64) -> (f64, f64, f64) {
        let zooms = self.answering();
        self.blend_from(&zooms, lat, lon, raster_m, raster_step_m)
    }

    /// [`blend`](Self::blend) with the finest ring left out — what the finest ring fades INTO.
    pub fn blend_beneath_finest(
        &self,
        lat: f64,
        lon: f64,
        raster_m: f64,
        raster_step_m: f64,
    ) -> (f64, f64, f64) {
        let zooms = self.answering();
        self.blend_from(
            zooms.get(1..).unwrap_or(&[]),
            lat,
            lon,
            raster_m,
            raster_step_m,
        )
    }

    fn blend_from(
        &self,
        zooms: &[u32],
        lat: f64,
        lon: f64,
        raster_m: f64,
        raster_step_m: f64,
    ) -> (f64, f64, f64) {
        self.stack_from(zooms, lat, lon)
            .blend(raster_m, raster_step_m)
    }

    /// ★ **What every ring says at a point, asked ONCE** (docs/46 row 99): each ring that
    /// measures the point with a weight above zero, finest first, down to the first that is fully
    /// trusted. The surface's height ([`Stack::blend`]) and the relief ladder's datums
    /// ([`Stack::datums`]) are both read from it — they were two walks down the same rings, and a
    /// mesh vertex made a third for the slope's trust.
    pub fn stack_at(&self, lat: f64, lon: f64) -> Stack {
        self.stack_from(&self.answering(), lat, lon)
    }

    /// ★★ **What every ring says OVER A FOOTPRINT** (docs/46 row 104; docs/73 §8 rule 3). A
    /// level of a window whose texel is many pixels of a ring asked it at a point and was told
    /// one pixel's height — aliased relief, until the level below was built and its mean took
    /// its place. Over `footprint_m` of ground:
    ///
    /// * a ring is passed over when the ring beneath it already resolves the footprint (its
    ///   pixel is no wider), since that ring is the provider's own mean of this one;
    /// * the first ring asked answers with the mean of its surface over the footprint, a
    ///   pixel a tap, at most [`FOOTPRINT_TAPS`] a side — past that the ring beneath is the
    ///   one asked, and no two rings are further apart than that;
    /// * a footprint within a pixel is the point's answer, [`Self::stack_at`].
    ///
    /// The weight is the point's: where a ring is trusted is not a property of who asks.
    pub fn stack_over(&self, lat: f64, lon: f64, footprint_m: f64) -> Stack {
        let rings = self.answering();
        let zooms: &[u32] = &rings;
        // How many pixels of ring `i` one pixel of the ring beneath it is: two or four, and
        // for the last ring the step itself.
        let ratio_at = |i: usize| -> f64 {
            let step = match zooms.get(i + 1) {
                Some(&below) => zooms[i] - below,
                None => RING_STEP,
            };
            f64::from(1u32 << step)
        };
        let pixel_of = |z: u32| self.pixel_at_zoom(z, lat);
        let mut first = 0;
        while first + 1 < zooms.len()
            && pixel_of(zooms[first]) * ratio_at(first) <= footprint_m * (1.0 + 1e-9)
        {
            first += 1;
        }
        let mut out = Stack::default();
        for (i, &z) in zooms.iter().enumerate().skip(first) {
            if out.n == MAX_RINGS {
                break;
            }
            let ratio = ratio_at(i);
            let pixel = pixel_of(z);
            let taps = (footprint_m / pixel).round().clamp(1.0, FOOTPRINT_TAPS) as usize;
            let Some((e, w)) = self.answer_at_zoom(z, lat, lon, Some((footprint_m / pixel, taps)))
            else {
                continue;
            };
            if w <= 0.0 {
                continue;
            }
            out.rings[out.n] = (e, w, pixel.max(footprint_m.min(pixel * ratio)));
            out.n += 1;
            if w >= 1.0 {
                break;
            }
        }
        out
    }

    fn stack_from(&self, zooms: &[u32], lat: f64, lon: f64) -> Stack {
        let mut out = Stack::default();
        for &z in zooms {
            if out.n == MAX_RINGS {
                break;
            }
            if let Some((e, w)) = self.elevation_at_zoom(z, lat, lon) {
                if w > 0.0 {
                    out.rings[out.n] = (e, w, self.ring_ground_m(z, lat));
                    out.n += 1;
                    if w >= 1.0 {
                        break;
                    }
                }
            }
        }
        out
    }

    /// ★★★ **The measured stack's own gradient at a point** (docs/46 rows 89, 97):
    /// `(trust, slope)` — how far the point is measured ground, and the gradient magnitude of
    /// the stack's surface over the feature size of the datum trusted there, floored at 0 as
    /// the ground is; `None` where the point is not measured or any of the four samples a
    /// baseline away is not (the raster's slope is then the only honest answer). `stack` is
    /// the rings' answer AT the point, already in hand. One text: the surface rule's slope
    /// reads it, and the device's copy (`DeviceRings::point_answer`) is held to it.
    pub fn stack_slope(
        &self,
        stack: &Stack,
        lat: f64,
        lon: f64,
        raster_step_m: f64,
    ) -> (f64, Option<f64>) {
        let (_, trust, base) = stack.blend(0.0, raster_step_m);
        if trust <= 0.0 {
            return (trust, None);
        }
        // ★ `run` is metres on the body, as every size the store states is
        // (`set_body_radius`), so the slope is the ground's own (docs/46 row 115).
        let run = base.max(1.0);
        let cos_lat = lat.to_radians().cos().abs().max(1e-6);
        let dlat = run / (SCHEME_M_PER_DEG * self.on_body());
        let dlon = dlat / cos_lat;
        let at = |la: f64, lo: f64| -> Option<f64> {
            let (h, t, _) = self.blend(la, lo, 0.0, raster_step_m);
            (t > 0.0).then_some(h.max(0.0))
        };
        let slope = || -> Option<f64> {
            let dn = (at(lat + dlat, lon)? - at(lat - dlat, lon)?) / (2.0 * run);
            let de = (at(lat, lon + dlon)? - at(lat, lon - dlon)?) / (2.0 * run);
            Some((dn * dn + de * de).sqrt())
        };
        (trust, slope())
    }

    /// **The measured datums under a point, finest first**: `(pixel_m, weight)` for every ring
    /// that covers it with any trust, stopping at a ring trusted in full (nothing beneath it can
    /// change the answer). The relief law's input (docs/46 rows 89, 97): each rung of generated
    /// relief is produced only as far as NO datum resolving it is believed, `Π(1 − wᵢ)`, so a
    /// ring's edge, where its weight falls to zero, hands each rung to the ring beneath without a
    /// step. A single sliding "feature size" cannot say this — the law's rungs are resolved or
    /// not by a threshold, and a threshold that moves with the fade is the step the Alps showed
    /// (slope 8.6 at a ring's edge, 2026-11-08).
    ///
    /// Returned in a fixed array with its count — this is asked per sample of the appearance
    /// integral, and a heap allocation there is a cost on every texel.
    pub fn datums(&self, lat: f64, lon: f64) -> ([(f64, f64); MAX_RINGS], usize) {
        self.stack_at(lat, lon).datums()
    }

    /// **Bilinear in a ring's surface ACROSS tile edges.** A tap that falls in a held, measured
    /// neighbour reads the neighbour's pixel; one that falls where nothing is held clamps to this
    /// tile's edge, which is the side the fade covers. Clamping on both sides of a seam between
    /// two HELD tiles left a half-pixel band on each side at its own tile's edge value — a step of
    /// one pixel's rise at every inner seam, invisible at a 5 m pixel and 20 m tall at the 9 km
    /// pixel of the coarsest ring (terra's start, 50 km, slope 5.6 on a 3.7 m edge; 2026-11-08).
    fn bilinear_at_zoom(
        &self,
        z: u32,
        tx: i64,
        ty: i64,
        home: &Tile,
        sx: f64,
        sy: f64,
    ) -> Option<f64> {
        let n = 1i64 << z;
        let w = home.px as i64;
        let clamped = |ix: i64, iy: i64| -> Option<f64> {
            home.surface_px(ix.clamp(0, w - 1) as usize, iy.clamp(0, w - 1) as usize)
        };
        let tap = |ix: i64, iy: i64| -> Option<f64> {
            let (dx, dy) = (ix.div_euclid(w), iy.div_euclid(w));
            if dx == 0 && dy == 0 {
                return home.surface_px(ix as usize, iy as usize);
            }
            let y = ty + dy;
            if y < 0 || y >= n {
                return clamped(ix, iy);
            }
            match self.tiles.get(&TileId {
                z,
                x: (tx + dx).rem_euclid(n) as u32,
                y: y as u32,
            }) {
                Some(t) if !t.void && t.px == home.px => t
                    .surface_px(ix.rem_euclid(w) as usize, iy.rem_euclid(w) as usize)
                    .or_else(|| clamped(ix, iy)),
                _ => clamped(ix, iy),
            }
        };
        let (x0, y0) = (sx.floor() as i64, sy.floor() as i64);
        let (u, v) = (sx - x0 as f64, sy - y0 as f64);
        let top = tap(x0, y0)? * (1.0 - u) + tap(x0 + 1, y0)? * u;
        let bot = tap(x0, y0 + 1)? * (1.0 - u) + tap(x0 + 1, y0 + 1)? * u;
        Some(top * (1.0 - v) + bot * v)
    }

    /// The measured vertical quantum of the zoom-`z` tile under a point (docs/46 row 96).
    pub fn quantum_at_zoom(&self, z: u32, lat: f64, lon: f64) -> Option<f64> {
        let n = 1i64 << z;
        let (fx, fy) = tile_coords(lat, lon, z);
        let id = TileId {
            z,
            x: (fx.floor() as i64).rem_euclid(n) as u32,
            y: fy.floor() as u32,
        };
        self.tiles.get(&id).map(|t| t.quantum_m)
    }

    /// The zoom-`z` tile's elevation under a point AS MEASURED — bilinear in the decoded bytes,
    /// before any smoothing — for the gate that holds the surface within the band.
    pub fn measured_at_zoom(&self, z: u32, lat: f64, lon: f64) -> Option<f64> {
        let n = 1i64 << z;
        let (fx, fy) = tile_coords(lat, lon, z);
        let tile = self.tiles.get(&TileId {
            z,
            x: (fx.floor() as i64).rem_euclid(n) as u32,
            y: fy.floor() as u32,
        })?;
        if tile.void {
            return None;
        }
        let px = tile.px as f64;
        tile.measured_at_px(fx.fract() * px - 0.5, fy.fract() * px - 0.5)
    }

    /// A held tile, by id.
    pub fn get(&self, id: &TileId) -> Option<&Tile> {
        self.tiles.get(id)
    }

    /// The ground size of a pixel of a ring's tiles at this latitude.
    fn pixel_at_zoom(&self, z: u32, lat: f64) -> f64 {
        let px = match self.px_at_zoom.get(z as usize) {
            Some(&px) if px > 0 => px,
            _ => 256,
        };
        pixel_ground_m(z, lat, px)
    }

    /// Bring every held tile's [`Tile::around`] up to date. Called whenever the set of tiles
    /// changes (a landing, an eviction); at most a few dozen tiles, eight lookups each.
    fn note_neighbours(&mut self) {
        let masks: Vec<(TileId, u8)> = self
            .tiles
            .keys()
            .map(|&id| {
                let n = 1i64 << id.z;
                let mut m = 0u8;
                for (k, &(dx, dy)) in AROUND.iter().enumerate() {
                    let y = id.y as i64 + dy;
                    let held = y >= 0
                        && y < n
                        && self
                            .tiles
                            .get(&TileId {
                                z: id.z,
                                x: (id.x as i64 + dx).rem_euclid(n) as u32,
                                y: y as u32,
                            })
                            .is_some_and(|t| !t.void);
                    if held {
                        m |= 1 << k;
                    }
                }
                (id, m)
            })
            .collect();
        for (id, m) in masks {
            if let Some(t) = self.tiles.get_mut(&id) {
                t.around = m;
            }
        }
        self.px_at_zoom = [0; 32];
        for t in self.tiles.values().filter(|t| !t.void) {
            if let Some(px) = self.px_at_zoom.get_mut(t.id.z as usize) {
                *px = (*px).max(t.px);
            }
        }
    }

    /// **Measured elevation at one ring, and how much to trust it** — `(metres, weight)`, weight in
    /// `[0,1]`. `None` when no held tile of zoom `z` covers the point. The WEIGHT is what keeps the
    /// ring from having a visible edge: it falls to zero across the outermost tile, and the stack
    /// blends `beneath + weight·(tile − beneath)`. That is not a fudge and not a new idea — it is
    /// the same "detail fades in rather than popping" rule the octave count and the cap cross-fade
    /// already use, and at weight 0 the surface is exactly the ring beneath, so the two never
    /// disagree at the seam.
    pub fn elevation_at_zoom(&self, z: u32, lat: f64, lon: f64) -> Option<(f64, f64)> {
        self.answer_at_zoom(z, lat, lon, None)
    }

    /// [`elevation_at_zoom`](Self::elevation_at_zoom), with the elevation taken as the mean
    /// over a square of `span_px` of the ring's pixels, `taps` a side, when `over` says so.
    /// The point is projected and its tile found ONCE, and the taps are read from there in
    /// the tile's own pixels (the projection is conformal: a pixel is the same ground both
    /// ways, and over a footprint of a few pixels the same size throughout). Each tap asked
    /// as a point of its own — projected, its tile looked up, its fade weighed — was three
    /// quarters of what a window texel cost (docs/46 row 105: 0.3 µs a tap natively, 1.6–3.1
    /// µs of a 2.2–3.7 µs sample). A tap past a tile that is not held reads this tile's
    /// edge, as every bilinear read does; the fade has let the ring go by there.
    fn answer_at_zoom(
        &self,
        z: u32,
        lat: f64,
        lon: f64,
        over: Option<(f64, usize)>,
    ) -> Option<(f64, f64)> {
        let n = 1i64 << z;
        let (fx, fy) = tile_coords(lat, lon, z);
        let (tx, ty) = (fx.floor() as i64, fy.floor() as i64);
        let tile = self.tiles.get(&TileId {
            z,
            x: tx.rem_euclid(n) as u32,
            y: fy.floor() as u32,
        })?;
        if tile.void {
            return None; // held so it is not fetched again; answers like ground no tile covers
        }
        let px = tile.px as f64;
        let (sx, sy) = (fx.fract() * px - 0.5, fy.fract() * px - 0.5);
        let at_point = self.bilinear_at_zoom(z, tx, ty, tile, sx, sy)?;
        let e = match over {
            Some((span_px, taps)) if taps >= 2 => {
                let off = |k: usize| ((k as f64 + 0.5) / taps as f64 - 0.5) * span_px;
                let (mut sum, mut read) = (0.0, 0usize);
                for j in 0..taps {
                    for i in 0..taps {
                        // North is up the tile: a tap to the north is that many rows less.
                        if let Some(t) =
                            self.bilinear_at_zoom(z, tx, ty, tile, sx + off(i), sy - off(j))
                        {
                            sum += t;
                            read += 1;
                        }
                    }
                }
                if read == 0 {
                    at_point
                } else {
                    sum / read as f64
                }
            }
            _ => at_point,
        };

        // ★★ **THE FADE IS A PROPERTY OF THE TILES HELD, NOT OF THE PATCH THAT WAS ASKED FOR**
        // (docs/46 row 89). It used to run from the camera POINT out to `radius + 0.5` tiles, while the
        // tiles actually held are the 3×3 around the camera's TILE — two different squares. Up to half
        // a tile of the fade band fell outside the held set, where the lookup above returns `None` and
        // the surface drops to the raster with the weight still at ~0.35: a hard seam, hundreds of
        // metres tall in the Alps, with every tile present. And a tile that had not ARRIVED yet left
        // its neighbour's edge at weight 1 — the state a descending camera is in most of the way down.
        // Measured 2026-10-24 on the segment's own edges: slopes of 20–38 with all nine tiles held,
        // 273 with one, against 0.1 on the raster alone.
        //
        // So the weight falls to zero toward any edge of THIS tile whose neighbour across it is not
        // held, over the tile's own width, and is 1 everywhere else. A tile surrounded by held tiles is
        // trusted throughout; the outermost held tiles fade to the ring beneath at their outer edges; a
        // tile that arrived alone is a smooth bump of measured detail that widens as its neighbours land.
        // Every seam is continuous by construction, in every state the stream passes through — the
        // same "detail fades in rather than popping" rule, now applied to what is actually there.
        // "Held" means held AND measured: a void tile is kept so the host is not asked for it again,
        // but it is unmeasured ground, and the fade treats it exactly like a tile that never came.
        //
        // ★ **A SMOOTH MINIMUM OF THE DISTANCES, NOT THE NEAREST ONE** (docs/46 row 97). The
        // weight was `smoothstep(min(distances))`: continuous, but its gradient turns through 90°
        // where the nearest unmeasured edge changes — along a corner tile's diagonal — and the
        // skirt that gradient shapes had a crease there (the drawn slope jumped by 0.49 across it
        // against 0.014 between neighbouring texels elsewhere, Kamchatka 7 km, 2026-11-08). The
        // distance is now the order-8 harmonic mean of the distances, `(Σ dᵢ⁻⁸)^(−1/8)`: equal to
        // the nearest where one is nearest, within 8 % of it where two tie, and with a continuous
        // gradient everywhere — the fade still reaches 1 a tile's width from unmeasured ground and
        // 0 at its edge.
        //
        // ★ **AND EACH DISTANCE COUNTS BY HOW FAR IT IS INSIDE ONE TILE** (docs/46 row 109).
        // The sum was `Σ dᵢ⁻⁸` over the distances under one tile, so a corner counted as 1
        // just inside one tile and as nothing at it: where another edge was also unmeasured
        // the weight stepped across a quarter circle a tile in radius (0.02 of the reach
        // there; the ground everything stands on, stepping where no ground steps — found by
        // the device comparison of row 108). Now `reach = (1 + Σ (dᵢ⁻⁸ − 1))^(−1/8)`: a
        // distance of one tile adds nothing, so there is no step; one distance alone still
        // gives itself; and the reach is 0 at unmeasured ground and 1 a tile from all of it.
        // Every neighbour held: nothing to fade toward, and the weight is exactly 1.
        if tile.around == 0xFF {
            return Some((e, 1.0));
        }
        let held = |k: usize| -> bool { tile.around & (1 << k) != 0 };
        // Where inside this tile, 0..1 each way.
        let (ux, uy) = (fx.fract(), fy.fract());
        // Distance, in tiles, to each piece of ground that is NOT measured: a missing side neighbour
        // is a half-plane (distance to the edge), a missing corner neighbour a quadrant (distance to
        // the corner). 1.0 and more means nothing unmeasured within a tile's width.
        let mut excess = 0.0f64;
        let mut consider = |d: f64| {
            let d = d.clamp(0.0, 1.0);
            if d <= 0.0 {
                excess = f64::INFINITY;
            } else if d < 1.0 {
                excess += d.powi(-8) - 1.0;
            }
        };
        // In the order of `AROUND`.
        if !held(0) {
            consider(ux);
        }
        if !held(1) {
            consider(1.0 - ux);
        }
        if !held(2) {
            consider(uy);
        }
        if !held(3) {
            consider(1.0 - uy);
        }
        if !held(4) {
            consider(ux.hypot(uy));
        }
        if !held(5) {
            consider((1.0 - ux).hypot(uy));
        }
        if !held(6) {
            consider(ux.hypot(1.0 - uy));
        }
        if !held(7) {
            consider((1.0 - ux).hypot(1.0 - uy));
        }
        let reach = (1.0 + excess).powf(-1.0 / 8.0);
        let t = reach.clamp(0.0, 1.0);
        let w = t * t * (3.0 - 2.0 * t); // smoothstep, so the seam has no visible crease
        Some((e, w))
    }

    /// ★ **The rings as a device reads them** (docs/74): every measuring tile's surface in one
    /// array, and for each answering zoom a grid of cells saying which tile lies where and
    /// which of its neighbours are held. Nothing is decided here that
    /// [`stack_over`](Self::stack_over) does not decide; it is the same store, laid out flat.
    pub fn device_rings(&self) -> DeviceRings {
        let mut pixels = Vec::new();
        let mut out = self.device_layout(&mut |id, _| {
            let at = pixels.len() as u32;
            pixels.extend(self.device_surface(&id)?.1);
            Some(at)
        });
        out.pixels = pixels;
        out
    }

    /// [`device_rings`](Self::device_rings) without the surfaces: the zooms, their grids and
    /// cells, with each measuring tile's pixels beginning where `place(tile, pixels a side)`
    /// says they are kept. A tile it has no place for is laid out as not held.
    pub fn device_layout(&self, place: &mut dyn FnMut(TileId, u32) -> Option<u32>) -> DeviceRings {
        let zooms: Vec<u32> = self.answering().to_vec();
        let mut out = DeviceRings {
            zooms: zooms.clone(),
            ..DeviceRings::default()
        };
        for &z in &zooms {
            let n = 1i64 << z;
            let mut held: Vec<&Tile> = self
                .tiles
                .values()
                .filter(|t| t.id.z == z && !t.void)
                .collect();
            held.sort_unstable_by_key(|t| (t.id.y, t.id.x));
            let cell_off = out.cells.len() as u32;
            if held.is_empty() {
                out.grids.push([0, 0, 0, 0, cell_off]);
                continue;
            }
            // The grid begins after the widest gap in the columns held, going round the world.
            let mut xs: Vec<i64> = held.iter().map(|t| i64::from(t.id.x)).collect();
            xs.sort_unstable();
            xs.dedup();
            let mut x0 = xs[0];
            let mut widest = (xs[0] + n) - xs[xs.len() - 1];
            for w in xs.windows(2) {
                if w[1] - w[0] > widest {
                    widest = w[1] - w[0];
                    x0 = w[1];
                }
            }
            let gw = xs
                .iter()
                .map(|x| (x - x0).rem_euclid(n) + 1)
                .max()
                .unwrap_or(1);
            let y0 = i64::from(held[0].id.y);
            let gh = i64::from(held[held.len() - 1].id.y) - y0 + 1;
            out.cells
                .resize(out.cells.len() + (gw * gh) as usize, [0, 0]);
            for t in held {
                let (cx, cy) = (
                    (i64::from(t.id.x) - x0).rem_euclid(n),
                    i64::from(t.id.y) - y0,
                );
                let Some(at) = place(t.id, t.px) else {
                    continue;
                };
                out.cells[(cell_off as i64 + cy * gw + cx) as usize] =
                    [at, DEVICE_HELD | (u32::from(t.around) << 16) | t.px];
            }
            out.grids
                .push([x0 as u32, y0 as u32, gw as u32, gh as u32, cell_off]);
        }
        out
    }

    /// A measuring tile's surface as a device holds it: its pixels a side, and row-major
    /// every pixel's height, [`DEVICE_VOID`] where it has none. `None` for a tile not held
    /// or void.
    pub fn device_surface(&self, id: &TileId) -> Option<(u32, Vec<f32>)> {
        let t = self.tiles.get(id).filter(|t| !t.void)?;
        let px = t.px as usize;
        let mut out = Vec::with_capacity(px * px);
        for iy in 0..px {
            for ix in 0..px {
                out.push(t.surface_px(ix, iy).map_or(DEVICE_VOID, |h| h as f32));
            }
        }
        Some((t.px, out))
    }

    /// The measuring tiles held, and the pixels a side of each.
    pub fn measuring_tiles(&self) -> Vec<(TileId, u32)> {
        self.tiles
            .values()
            .filter(|t| !t.void)
            .map(|t| (t.id, t.px))
            .collect()
    }

    /// See the field: what a device's copy of the store compares against.
    pub fn surface_epoch(&self) -> u64 {
        self.surface_epoch
    }

    /// The measuring tiles whose surface is new or has moved since the last call.
    pub fn take_device_dirty(&mut self) -> Vec<TileId> {
        std::mem::take(&mut self.device_dirty)
    }

    /// The ground size of a pixel of the ring at `z` at this latitude, as the stack states
    /// it ([`Stack::datums`]).
    pub fn ring_pixel_m(&self, z: u32, lat: f64) -> f64 {
        self.ring_ground_m(z, lat)
    }

    /// **Which of the answering `zooms` (finest first) a footprint at `lat` starts from**:
    /// the rings finer than it are passed over, their pixel times the step to the ring
    /// beneath being no more than the footprint. Read off the whole list, so a device's
    /// answer asked under another list is the store's only where this is the same ring.
    pub fn first_ring_over(&self, zooms: &[u32], lat: f64, footprint_m: f64) -> usize {
        let ratio_at = |i: usize| -> f64 {
            let step = match zooms.get(i + 1) {
                Some(&below) => zooms[i] - below,
                None => RING_STEP,
            };
            f64::from(1u32 << step)
        };
        let mut first = 0;
        while first + 1 < zooms.len()
            && self.pixel_at_zoom(zooms[first], lat) * ratio_at(first) <= footprint_m * (1.0 + 1e-9)
        {
            first += 1;
        }
        first
    }

    /// ★ **Where each column and each row of a grid of points falls in each ring** (docs/74),
    /// worked out in `f64` so that a device working in `f32` is never asked which tile a point
    /// is in, or how many taps its footprint takes: those are decisions, and a decision made
    /// twice at two precisions is made two ways. `lats` are the rows, `lons` the columns,
    /// `footprint_m` the step of the grid in the tile scheme's metres.
    pub fn device_axes(
        &self,
        rings: &DeviceRings,
        lats: &[f64],
        lons: &[f64],
        footprint_m: f64,
    ) -> DeviceAxes {
        let zooms = &rings.zooms;
        let mut out = DeviceAxes {
            cols: Vec::with_capacity(zooms.len() * lons.len()),
            rows: Vec::with_capacity(zooms.len() * lats.len()),
        };
        for (i, &z) in zooms.iter().enumerate() {
            let n = 1i64 << z;
            let [x0, y0, gw, gh, _] = rings.grids[i];
            for &lon in lons {
                let fx = tile_coords(0.0, lon, z).0;
                let cx = (fx.floor() as i64 - i64::from(x0)).rem_euclid(n);
                out.cols.push(if cx < i64::from(gw) {
                    [cx as f32, fx.fract() as f32]
                } else {
                    [-1.0, 0.0]
                });
            }
            for &lat in lats {
                let pixel_of = |z: u32| self.pixel_at_zoom(z, lat);
                let first = self.first_ring_over(zooms, lat, footprint_m);
                let fy = tile_coords(lat, 0.0, z).1;
                let cy = fy.floor() as i64 - i64::from(y0);
                let pixel = pixel_of(z);
                let taps = (footprint_m / pixel).round().clamp(1.0, FOOTPRINT_TAPS);
                out.rows
                    .push(if i < first || cy < 0 || cy >= i64::from(gh) {
                        [-1.0, 0.0, 0.0, 0.0]
                    } else {
                        [
                            cy as f32,
                            fy.fract() as f32,
                            (footprint_m / pixel) as f32,
                            taps as f32,
                        ]
                    });
            }
        }
        out
    }

    /// ★ **Where each row of a grid of points falls in each ring, asked AT the point, and what
    /// a metre of baseline is there** (docs/74 §10). The columns are
    /// [`device_axes`](Self::device_axes)'s. No ring is passed over: this is
    /// [`stack_at`](Self::stack_at)'s question. Beside it, for each row, the surface rule's
    /// own baseline (`run` metres is `run / 111 320` degrees of latitude and that over the
    /// cosine in longitude) written in the scheme's unit square at zoom 0: the easting per
    /// metre, and the northing as the first three terms of the projection's series about the
    /// row, so a device adds a small offset to a place worked out in `f64` and never projects.
    /// The series' fourth term is below `(run / 6.4e6)⁴` of the square, which for the
    /// coarsest ring's 9.8 km pixel is 6e-12 of it, less than the `f32` the place is carried in.
    /// A row within a baseline of the projection's edge is given no cell, and the CPU answers.
    pub fn device_point_axes(
        &self,
        rings: &DeviceRings,
        lats: &[f64],
        lons: &[f64],
    ) -> DevicePointAxes {
        let zooms = &rings.zooms;
        let edge = |lat: f64| lat.abs() + 0.5 >= 85.051_128;
        let mut out = DevicePointAxes {
            cols: Vec::with_capacity(zooms.len() * lons.len()),
            rows: Vec::with_capacity(zooms.len() * lats.len()),
            lat: Vec::with_capacity(lats.len()),
            beyond: lats.iter().map(|&lat| edge(lat)).collect(),
        };
        // A metre of baseline is a metre on the body.
        let m_per_deg = SCHEME_M_PER_DEG * self.on_body();
        for (i, &z) in zooms.iter().enumerate() {
            let n = 1i64 << z;
            let [x0, y0, _, _, _] = rings.grids[i];
            for &lon in lons {
                let fx = tile_coords(0.0, lon, z).0;
                // The nearer way round the world from the grid's first column.
                let mut cx = (fx.floor() as i64 - i64::from(x0)).rem_euclid(n);
                if cx > n / 2 {
                    cx -= n;
                }
                out.cols.push([cx as f32, fx.fract() as f32]);
            }
            for &lat in lats {
                let fy = tile_coords(lat, 0.0, z).1;
                out.rows.push([
                    (fy.floor() as i64 - i64::from(y0)) as f32,
                    fy.fract() as f32,
                    self.ring_ground_m(z, lat) as f32,
                    0.0,
                ]);
            }
        }
        for &lat in lats {
            let phi = lat.to_radians();
            let (sec, tan) = (1.0 / phi.cos(), phi.tan());
            let cos_lat = phi.cos().abs().max(1e-6);
            // y = (1 − ln(tan φ + sec φ)/π)/2, differentiated in φ, then per metre north.
            let per_m = 1.0f64.to_radians() / m_per_deg;
            let tau = std::f64::consts::TAU;
            out.lat.push([
                (1.0 / (m_per_deg * cos_lat * 360.0)) as f32,
                (-sec / tau * per_m) as f32,
                (-sec * tan / tau * per_m * per_m) as f32,
                (-(sec * tan * tan + sec * sec * sec) / tau * per_m * per_m * per_m) as f32,
            ]);
        }
        out
    }
}

/// A void pixel in [`DeviceRings::pixels`]: a device cannot be relied on to tell a NaN.
pub const DEVICE_VOID: f32 = -1.0e30;
/// The bit of a [`DeviceRings::cells`] entry that says a measuring tile is held there.
pub const DEVICE_HELD: u32 = 1 << 31;

/// [`TileStore::device_rings`].
#[derive(Clone, Debug, Default)]
pub struct DeviceRings {
    /// The answering zooms, finest first.
    pub zooms: Vec<u32>,
    /// For each zoom: the grid's first tile `x`, `y`, its width and height in tiles, and
    /// where its cells begin.
    pub grids: Vec<[u32; 5]>,
    /// Row-major in each grid: where the tile's pixels begin, and [`DEVICE_HELD`] with the
    /// tile's neighbour mask in bits 16–23 and its pixels a side in the low sixteen.
    pub cells: Vec<[u32; 2]>,
    /// Every tile's surface, row-major, [`DEVICE_VOID`] where it has none.
    pub pixels: Vec<f32>,
}

/// [`TileStore::device_axes`].
#[derive(Clone, Debug, Default)]
pub struct DeviceAxes {
    /// For each zoom, for each column: the grid cell (−1 outside the grid) and where in it.
    pub cols: Vec<[f32; 2]>,
    /// For each zoom, for each row: the grid cell (−1 outside the grid, or where the ring is
    /// passed over for this footprint), where in it, the footprint in the ring's pixels, and
    /// the taps a side.
    pub rows: Vec<[f32; 4]>,
}

/// [`TileStore::device_point_axes`]: what a device needs beside [`DeviceAxes::cols`] to ask
/// the rings AT each point of a grid and at its four neighbours a baseline away.
#[derive(Clone, Debug, Default)]
pub struct DevicePointAxes {
    /// For each zoom, for each column: the grid cell and where in it. The cell is SIGNED and
    /// may lie outside the grid: a point a ring does not reach may have a neighbour it does.
    pub cols: Vec<[f32; 2]>,
    /// For each zoom, for each row: the grid cell (signed, as the columns'), where in it, and
    /// the ground size of the ring's pixel at this latitude.
    pub rows: Vec<[f32; 4]>,
    /// For each row, what a metre of baseline is in the scheme's unit square (zoom 0): east,
    /// and the first three terms of the northing's series (`TileStore::device_point_axes`).
    pub lat: Vec<[f32; 4]>,
    /// The rows a device is not asked: within a baseline of the projection's edge, where the
    /// series does not hold. The CPU answers those.
    pub beyond: Vec<bool>,
}

/// [`DeviceRings::point_answer`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointAnswer {
    /// How far the point is measured ground, `Stack::blend`'s.
    pub trust: f64,
    /// The feature size of the datum trusted here, `Stack::blend`'s.
    pub base_m: f64,
    /// The stack's gradient over that feature size, where all four neighbours are measured.
    pub slope: Option<f64>,
    /// Which answering zooms are in the point's stack, bit `i` for `zooms[i]`.
    pub mask: u32,
    /// Their weights, finest first; as many as the mask has bits.
    pub weights: [f64; MAX_RINGS],
}

impl DeviceRings {
    fn pixel(&self, cell: [u32; 2], ix: i64, iy: i64) -> Option<f64> {
        let px = i64::from(cell[1] & 0xFFFF);
        let v = self.pixels[(i64::from(cell[0]) + iy * px + ix) as usize];
        (v != DEVICE_VOID).then_some(f64::from(v))
    }

    /// One ring's `(height, weight)` where grid cell `(cx, cy)` of ring `i` is the point's
    /// tile and `(ux, uy)` its place in it; over `taps` a side of `span_px` pixels when
    /// `taps ≥ 2`. `None` where the ring holds no measuring tile there or a tap is void.
    #[allow(clippy::too_many_arguments)]
    fn ring_at(
        &self,
        i: usize,
        cx: i64,
        cy: i64,
        ux: f64,
        uy: f64,
        span_px: f64,
        taps: usize,
    ) -> Option<(f64, f64)> {
        let [_, _, gw, gh, off] = self.grids[i];
        let cell_at = |dx: i64, dy: i64| -> Option<[u32; 2]> {
            let (x, y) = (cx + dx, cy + dy);
            if x < 0 || y < 0 || x >= i64::from(gw) || y >= i64::from(gh) {
                return None;
            }
            let c = self.cells[(i64::from(off) + y * i64::from(gw) + x) as usize];
            (c[1] & DEVICE_HELD != 0).then_some(c)
        };
        let home = cell_at(0, 0)?;
        let px = i64::from(home[1] & 0xFFFF);
        let clamped = |ix: i64, iy: i64| self.pixel(home, ix.clamp(0, px - 1), iy.clamp(0, px - 1));
        let tap = |ix: i64, iy: i64| -> Option<f64> {
            let (dx, dy) = (ix.div_euclid(px), iy.div_euclid(px));
            if dx == 0 && dy == 0 {
                return self.pixel(home, ix, iy);
            }
            match cell_at(dx, dy) {
                Some(c) if i64::from(c[1] & 0xFFFF) == px => self
                    .pixel(c, ix.rem_euclid(px), iy.rem_euclid(px))
                    .or_else(|| clamped(ix, iy)),
                _ => clamped(ix, iy),
            }
        };
        let bilinear = |sx: f64, sy: f64| -> Option<f64> {
            let (x0, y0) = (sx.floor() as i64, sy.floor() as i64);
            let (u, v) = (sx - x0 as f64, sy - y0 as f64);
            let top = tap(x0, y0)? * (1.0 - u) + tap(x0 + 1, y0)? * u;
            let bot = tap(x0, y0 + 1)? * (1.0 - u) + tap(x0 + 1, y0 + 1)? * u;
            Some(top * (1.0 - v) + bot * v)
        };
        let (sx, sy) = (ux * px as f64 - 0.5, uy * px as f64 - 0.5);
        let at_point = bilinear(sx, sy)?;
        let mut e = at_point;
        if taps >= 2 {
            let off = |k: usize| ((k as f64 + 0.5) / taps as f64 - 0.5) * span_px;
            let (mut sum, mut read) = (0.0, 0usize);
            for j in 0..taps {
                for i in 0..taps {
                    if let Some(t) = bilinear(sx + off(i), sy - off(j)) {
                        sum += t;
                        read += 1;
                    }
                }
            }
            if read > 0 {
                e = sum / read as f64;
            }
        }
        let around = (home[1] >> 16) & 0xFF;
        let weight = if around == 0xFF {
            1.0
        } else {
            let mut excess = 0.0f64;
            let ds = [
                ux,
                1.0 - ux,
                uy,
                1.0 - uy,
                ux.hypot(uy),
                (1.0 - ux).hypot(uy),
                ux.hypot(1.0 - uy),
                (1.0 - ux).hypot(1.0 - uy),
            ];
            for (k, d) in ds.iter().enumerate() {
                if around & (1 << k) != 0 {
                    continue;
                }
                let d = d.clamp(0.0, 1.0);
                if d <= 0.0 {
                    excess = f64::INFINITY;
                } else if d < 1.0 {
                    // Three squarings and three roots: a device's `pow` is not held to
                    // any accuracy, its multiply and square root are.
                    let r = 1.0 / d;
                    let r2 = r * r;
                    let r4 = r2 * r2;
                    excess += r4 * r4 - 1.0;
                }
            }
            let reach = 1.0 / (1.0 + excess).sqrt().sqrt().sqrt();
            let t = reach.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        Some((e, weight))
    }

    /// **What a device computes from this, in `f64`** — `(height, trust)` at column `x`, row
    /// `y` of the grid `axes` describes, `w` columns wide, over a raster of 0: the text the
    /// shader `rings.wgsl` follows line for line, kept so the layout can be held to
    /// [`TileStore::stack_over`] without a device.
    pub fn answer(&self, axes: &DeviceAxes, w: usize, h: usize, x: usize, y: usize) -> (f64, f64) {
        let mut rings = [(0.0f64, 0.0f64); MAX_RINGS];
        let mut n = 0;
        for i in 0..self.zooms.len() {
            if n == MAX_RINGS {
                break;
            }
            let [cx, ux] = axes.cols[i * w + x];
            let [cy, uy, span_px, taps] = axes.rows[i * h + y];
            if cx < 0.0 || cy < 0.0 {
                continue;
            }
            let Some((e, weight)) = self.ring_at(
                i,
                cx as i64,
                cy as i64,
                f64::from(ux),
                f64::from(uy),
                f64::from(span_px),
                taps as usize,
            ) else {
                continue;
            };
            if weight <= 0.0 {
                continue;
            }
            rings[n] = (e, weight);
            n += 1;
            if weight >= 1.0 {
                break;
            }
        }
        let mut acc = (0.0, 0.0);
        for &(e, w) in rings[..n].iter().rev() {
            acc = if w >= 1.0 {
                (e, 1.0)
            } else {
                (acc.0 + w * (e - acc.0), 1.0 - (1.0 - w) * (1.0 - acc.1))
            };
        }
        acc
    }

    /// The rings' stack where the point's place in ring `i` is `at(i)`: grid cell and
    /// fraction, each way. `(height over a raster of 0, trust, mask, weights, pixels)`.
    #[allow(clippy::type_complexity)]
    fn stack_where(
        &self,
        at: impl Fn(usize) -> Option<(i64, f64, i64, f64, f64)>,
    ) -> ([(f64, f64, f64); MAX_RINGS], usize, u32) {
        let mut rings = [(0.0f64, 0.0f64, 0.0f64); MAX_RINGS];
        let (mut n, mut mask) = (0, 0u32);
        for i in 0..self.zooms.len() {
            if n == MAX_RINGS {
                break;
            }
            let Some((cx, ux, cy, uy, pixel_m)) = at(i) else {
                continue;
            };
            let Some((e, weight)) = self.ring_at(i, cx, cy, ux, uy, 0.0, 1) else {
                continue;
            };
            if weight <= 0.0 {
                continue;
            }
            rings[n] = (e, weight, pixel_m);
            mask |= 1 << i;
            n += 1;
            if weight >= 1.0 {
                break;
            }
        }
        (rings, n, mask)
    }

    /// **What a device computes AT a point and around it, in `f64`** (docs/74 §10): the
    /// stack's trust and feature size there, which rings are in it and how far each is
    /// believed, and the gradient of the stack's surface over that feature size — the text
    /// `rings.wgsl`'s `cs_point` follows, held to [`TileStore::stack_at`] and to the
    /// surface rule's own slope without a device. `raster_step_m` is the coarsest datum's
    /// step, the feature size beneath the last ring.
    #[allow(clippy::too_many_arguments)]
    pub fn point_answer(
        &self,
        point: &DevicePointAxes,
        w: usize,
        h: usize,
        x: usize,
        y: usize,
        raster_step_m: f64,
    ) -> PointAnswer {
        let home = |i: usize| -> Option<(i64, f64, i64, f64, f64)> {
            let [cx, ux] = point.cols[i * w + x];
            let [cy, uy, pixel_m, _] = point.rows[i * h + y];
            Some((
                cx as i64,
                f64::from(ux),
                cy as i64,
                f64::from(uy),
                f64::from(pixel_m),
            ))
        };
        let blend = |rings: &[(f64, f64, f64)]| -> (f64, f64, f64) {
            let mut acc = (0.0, 0.0, raster_step_m);
            for &(e, w, px) in rings.iter().rev() {
                acc = if w >= 1.0 {
                    (e, 1.0, px)
                } else {
                    (
                        acc.0 + w * (e - acc.0),
                        1.0 - (1.0 - w) * (1.0 - acc.1),
                        acc.2 * (px / acc.2).powf(w),
                    )
                };
            }
            acc
        };
        let (rings, n, mask) = self.stack_where(home);
        let (_, trust, base_m) = blend(&rings[..n]);
        let mut out = PointAnswer {
            trust,
            base_m,
            slope: None,
            mask,
            weights: [0.0; MAX_RINGS],
        };
        for (o, r) in out.weights.iter_mut().zip(&rings[..n]) {
            *o = r.1;
        }
        if trust <= 0.0 {
            return out;
        }
        let run = base_m.max(1.0);
        let [kx, y1, y2, y3] = point.lat[y].map(f64::from);
        // The measured stack's surface a baseline east (`de`, unit square) and north (`dn`,
        // metres signed) of the point, floored at 0 as the surface rule's slope floors it.
        let beside = |de: f64, dn: f64| -> Option<f64> {
            let dy = y1 * dn + 0.5 * y2 * dn * dn + y3 * dn * dn * dn / 6.0;
            let moved = |i: usize| -> Option<(i64, f64, i64, f64, f64)> {
                let (cx, ux, cy, uy, pixel_m) = home(i)?;
                let n = f64::from(1u32 << self.zooms[i]);
                let (fx, fy) = (ux + de * n, uy + dy * n);
                Some((
                    cx + fx.floor() as i64,
                    fx - fx.floor(),
                    cy + fy.floor() as i64,
                    fy - fy.floor(),
                    pixel_m,
                ))
            };
            let (rings, n, _) = self.stack_where(moved);
            let (e, t, _) = blend(&rings[..n]);
            (t > 0.0).then_some(e.max(0.0))
        };
        let slope = || -> Option<f64> {
            let dn = (beside(0.0, run)? - beside(0.0, -run)?) / (2.0 * run);
            let de = (beside(kx * run, 0.0)? - beside(-kx * run, 0.0)?) / (2.0 * run);
            Some((dn * dn + de * de).sqrt())
        };
        out.slope = slope();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two held tiles of one ring, flat at different heights: walking across the seam between
    /// them, the surface ramps over one pixel and never steps (the inner-seam clamp, 2026-11-08).
    #[test]
    fn the_surface_ramps_across_an_inner_seam_and_does_not_step() {
        let z = 4u32;
        let px = 8u32;
        let n = (px * px) as usize;
        let flat = |m: f64| -> Vec<u8> {
            let v = ((m + 32768.0) * 256.0).round() as u32;
            let (r, g, b) = ((v >> 16) as u8, (v >> 8) as u8, v as u8);
            (0..n).flat_map(|_| [r, g, b]).collect()
        };
        let mut store = TileStore::default();
        let (lat, lon) = (20.0f64, 0.0f64);
        let (fx, fy) = tile_coords(lat, lon, z);
        let (cx, cy) = (fx.floor() as u32, fy.floor() as u32);
        store.want_patch(lat, lon, z, 1);
        let a = TileId { z, x: cx, y: cy };
        let b = TileId {
            z,
            x: cx + 1,
            y: cy,
        };
        store.insert(Tile::new(a, px, 3, flat(100.0)));
        store.insert(Tile::new(b, px, 3, flat(120.0)));
        store.finish_smoothing();
        // Walk east across the seam at the tiles' middle row, 1/200 px a step.
        let n_tiles = (1u32 << z) as f64;
        let lat_mid = {
            let y = (cy as f64 + 0.5) / n_tiles;
            (std::f64::consts::PI * (1.0 - 2.0 * y))
                .sinh()
                .atan()
                .to_degrees()
        };
        let lon_at = |tile_x: f64| tile_x / n_tiles * 360.0 - 180.0;
        let mut prev = None;
        let mut max_step = 0.0f64;
        let mut k = -100i32;
        while k <= 100 {
            let x = (cx + 1) as f64 + k as f64 / (200.0 * px as f64);
            let (h, _) = store
                .elevation_at_zoom(z, lat_mid, lon_at(x))
                .expect("covered");
            if let Some(p) = prev {
                max_step = max_step.max((h - p as f64).abs());
            }
            prev = Some(h);
            k += 1;
        }
        // One pixel's rise, 20 m, spread over one pixel: a 1/200 px step moves at most 0.1 m.
        assert!(
            max_step <= 0.1 * 1.01,
            "the surface stepped {max_step:.3} m across the seam"
        );
    }

    /// The encoding, against the ground truth it was checked on when this was wired up. If this drifts,
    /// every elevation the engine streams is wrong by a constant or a factor and nothing else would say so.
    #[test]
    fn terrarium_decodes_to_real_metres() {
        assert_eq!(terrarium_elevation_m(128, 0, 0), 0.0); // 128·256 = 32768 = the zero offset
        assert_eq!(terrarium_elevation_m(128, 1, 0), 1.0);
        assert_eq!(terrarium_elevation_m(127, 255, 0), -1.0);
        assert!((terrarium_elevation_m(128, 0, 128) - 0.5).abs() < 1e-12); // the fractional byte
                                                                           // The real fixtures: Whitney's tile pixel and the Dead Sea's, as fetched.
        let whitney = terrarium_elevation_m(145, 65, 51);
        assert!(
            (whitney - 4417.0).abs() < 2.0,
            "Mt Whitney should decode near 4,417 m, got {whitney}"
        );
    }

    /// Slippy-map coordinates must land where the world says. Checked against the corners and against a
    /// worked example, because an off-by-one in the y projection puts the camera on a different continent.
    #[test]
    fn tile_coordinates_follow_the_slippy_map_convention() {
        // Zoom 0 is one tile holding the world; its centre is (0,0) lat/lon at (0.5, 0.5).
        let (x, y) = tile_coords(0.0, 0.0, 0);
        assert!((x - 0.5).abs() < 1e-12 && (y - 0.5).abs() < 1e-12);
        // The anti-meridian is the left edge; the north edge of the projection is y = 0.
        assert!((tile_coords(0.0, -180.0, 0).0).abs() < 1e-12);
        assert!(tile_coords(85.05, 0.0, 0).1 < 1e-3);
        assert!(tile_coords(-85.05, 0.0, 0).1 > 1.0 - 1e-3);
        // At zoom 12 there are 4096 tiles across, and Everest sits in a tile that was actually FETCHED and
        // decoded to check this: `terrarium/12/3037/1716.png`, whose pixel (3,20) reads rgb(162,28,0) =
        // 8,732 m, and whose maximum is 8,753 m. ★ The first version of this assertion carried (3054,1808)
        // — numbers I typed rather than computed, and the code was right and the fixture wrong. A fixture
        // is a measurement too.
        let (fx, fy) = tile_coords(27.9881, 86.9250, 12);
        assert_eq!((fx.floor() as u32, fy.floor() as u32), (3037, 1716));
        assert!(
            (terrarium_elevation_m(162, 28, 0) - 8732.0).abs() < 0.5,
            "the pixel that tile really holds"
        );
        // Latitude beyond Mercator's limit clamps rather than exploding.
        assert!(tile_coords(89.9, 0.0, 5).1.is_finite());
    }

    /// The zoom is chosen by the SAME question that sizes every other resolution decision: how fine can
    /// the viewer resolve here. Finer targets ask for deeper zooms, and the ladder stops where the data
    /// stops rather than pretending to go further.
    #[test]
    fn zoom_follows_the_resolvable_size_and_stops_where_the_data_does() {
        // Equator, 256 px tiles: zoom 0 is ~611 m/px, and each zoom halves it.
        assert!((pixel_ground_m(0, 0.0, 256) - Z0_PIXEL_M).abs() < 1e-6);
        assert!((pixel_ground_m(1, 0.0, 256) - Z0_PIXEL_M / 2.0).abs() < 1e-6);
        // Latitude compresses Mercator: 60° is exactly half the ground per pixel.
        assert!((pixel_ground_m(5, 60.0, 256) / pixel_ground_m(5, 0.0, 256) - 0.5).abs() < 1e-3);
        // Asking for a metre of ground gets the deepest published zoom, not an imaginary one.
        assert_eq!(zoom_for_ground_size(1.0, 0.0, 256), MAX_ZOOM);
        assert_eq!(zoom_for_ground_size(1e-6, 45.0, 256), MAX_ZOOM);
        // And a coarse target gets a shallow one; the chosen zoom's pixel is at least as fine as asked.
        for target in [10.0, 100.0, 1_000.0, 10_000.0] {
            let z = zoom_for_ground_size(target, 39.0, 256);
            assert!(
                pixel_ground_m(z, 39.0, 256) <= target * 1.0001,
                "z={z} for target {target} m gives {} m/px",
                pixel_ground_m(z, 39.0, 256)
            );
            assert!(z <= MAX_ZOOM);
        }
        // A nonsense target must not panic or produce a wild zoom.
        assert!(zoom_for_ground_size(0.0, 0.0, 256) <= MAX_ZOOM);
    }

    /// The patch is bounded and centred, wraps at the anti-meridian, and refuses to invent tiles past the
    /// pole. Bounded is the point: this is what keeps "stream the data" from meaning "download the planet".
    #[test]
    fn the_patch_is_bounded_wraps_and_stops_at_the_pole() {
        let t = tiles_around(39.0, -106.0, 12, 1);
        assert_eq!(t.len(), 9, "radius 1 is a 3x3 patch");
        // Nearest first: the first tile is the one the camera is actually over.
        let (fx, fy) = tile_coords(39.0, -106.0, 12);
        assert_eq!(t[0].x, fx.floor() as u32);
        assert_eq!(t[0].y, fy.floor() as u32);
        // Across the anti-meridian, x wraps instead of going negative or off the end.
        let w = tiles_around(0.0, -179.99, 3, 1);
        assert_eq!(w.len(), 9);
        assert!(w.iter().any(|t| t.x == 7), "wrapped to the far edge");
        assert!(w.iter().all(|t| t.x < 8 && t.y < 8));
        // At the pole the patch is clipped, not wrapped: there is no tile north of the north edge.
        let p = tiles_around(85.0, 0.0, 3, 1);
        assert!(
            p.len() < 9 && !p.is_empty(),
            "clipped at the pole, got {}",
            p.len()
        );
    }

    /// ★ **A ONE-PIXEL TRENCH THROUGH A WHOLE TILE IS A MOSAIC SEAM, NOT A CANYON** (docs/46 row 89).
    /// The real Alps tiles beside the void ones carry exactly this, full height, 2–7 km below both
    /// neighbours; read as ground it was a 2.9 km trench and a 583 m generated spike. A real cliff —
    /// whose two sides disagree — must be left exactly as measured.
    #[test]
    fn a_seam_column_is_repaired_and_a_cliff_is_not() {
        let px = 8usize;
        let enc = |m: f64| -> [u8; 3] {
            let (r, g, b) = terrarium_bytes(m);
            [r, g, b]
        };
        // A 2,500 m plateau with column 3 reading −563 m in every row.
        let mut data = Vec::with_capacity(px * px * 3);
        for _y in 0..px {
            for x in 0..px {
                data.extend_from_slice(&enc(if x == 3 { -563.0 } else { 2500.0 }));
            }
        }
        let id = TileId {
            z: 15,
            x: 17294,
            y: 11591,
        };
        let t = Tile::new(id, px as u32, 3, data);
        assert!(!t.void);
        assert_eq!(
            t.seams_repaired, px as u32,
            "every pixel of the seam column"
        );
        let e = t.elevation_at_px(3.0, 4.0).expect("measured");
        assert!(
            (e - 2500.0).abs() < 0.01,
            "the seam reads as its neighbours: {e}"
        );
        // A real cliff: 2,500 m on the left, 1,000 m on the right, step between columns 3 and 4.
        let mut cliff = Vec::with_capacity(px * px * 3);
        for _y in 0..px {
            for x in 0..px {
                cliff.extend_from_slice(&enc(if x < 4 { 2500.0 } else { 1000.0 }));
            }
        }
        let c = Tile::new(id, px as u32, 3, cliff);
        assert_eq!(
            c.seams_repaired, 0,
            "a cliff is ground and stays as measured"
        );
        let lo = c.elevation_at_px(5.0, 2.0).expect("measured");
        assert!((lo - 1000.0).abs() < 0.01, "{lo}");
    }

    fn flat_tile(id: TileId, metres: f64) -> Tile {
        // Encode `metres` into every pixel of a small tile.
        let v = metres + 32768.0;
        let r = (v / 256.0).floor() as u8;
        let g = (v - (r as f64) * 256.0).floor() as u8;
        let px = 8u32;
        let mut data = Vec::with_capacity((px * px) as usize * 3);
        for _ in 0..px * px {
            data.extend_from_slice(&[r, g, 0]);
        }
        Tile::new(id, px, 3, data)
    }

    /// **The store says where its surface changed, and no further back than it remembers**
    /// (docs/74 §10): a landing is the tile and its eight neighbours, and past what the log
    /// holds the answer is "anything", never "nothing".
    #[test]
    fn the_store_says_where_its_surface_changed() {
        let mut store = TileStore::default();
        let before = store.surface_epoch();
        assert_eq!(store.surface_changes_since(before), Some(vec![]));
        let id = TileId {
            z: 14,
            x: 8600,
            y: 5700,
        };
        store.insert(flat_tile(id, 1000.0));
        assert_eq!(
            store.surface_changes_since(before),
            Some(vec![id.influence()])
        );
        assert_eq!(
            store.surface_changes_since(store.surface_epoch()),
            Some(vec![])
        );
        let at = |dx: i32, dy: i32| {
            TileId {
                z: id.z,
                x: (id.x as i32 + dx) as u32,
                y: (id.y as i32 + dy) as u32,
            }
            .bounds_deg()
        };
        let reach = id.influence();
        assert_eq!(reach.lons, Some((at(-1, 0).2, at(1, 0).3)));
        assert_eq!((reach.south, reach.north), (at(0, 1).0, at(0, -1).1));
        assert!(!reach.band);
        // At the scheme's edge the block wraps: every longitude.
        assert_eq!(TileId { z: 3, x: 0, y: 2 }.influence().lons, None);
        assert_eq!(TileId { z: 3, x: 7, y: 2 }.influence().lons, None);
        for k in 0..=SURFACE_CHANGES_KEPT as u32 {
            store.insert(flat_tile(
                TileId {
                    x: id.x + k % 3,
                    ..id
                },
                1000.0,
            ));
        }
        assert_eq!(
            store.surface_changes_since(before),
            None,
            "the first landing is past what is remembered"
        );
        let last = store.surface_epoch() - 1;
        assert_eq!(store.surface_changes_since(last).map(|c| c.len()), Some(1));
    }

    /// **The stream settles when every tile asked for is answered and smoothed** — and a void
    /// is an answer (the appearance patch waits on this, docs/46 row 98).
    #[test]
    fn the_stream_settles_when_every_tile_is_answered_and_smoothed() {
        let mut store = TileStore::default();
        assert!(store.settled(), "nothing asked for, nothing awaited");
        let (lat, lon, z, r) = (46.5, 10.0, 14, 1);
        store.want_patch(lat, lon, z, r);
        assert!(!store.settled(), "tiles are wanted and none has landed");
        let mut wanted = store.missing();
        let last = wanted.pop().expect("a patch wants tiles");
        for id in wanted {
            store.insert(flat_tile(id, 1000.0));
        }
        store.finish_smoothing();
        assert!(!store.settled(), "one tile is still unanswered");
        // The host's answer for a tile the provider does not have: one void pixel.
        store.insert(Tile::new(last, 1, 3, vec![0u8; 3]));
        store.finish_smoothing();
        assert!(store.missing().is_empty());
        assert!(store.settled(), "a void is an answer");
    }

    /// ★ **A VOID TILE IS NOT GROUND AT SEA LEVEL** (docs/46 row 89). The set answers past its local
    /// coverage with a valid PNG of `0,0,0` — −32,768 m — and six of the nine Alps tiles at zoom 14 and
    /// again at zoom 15 were exactly that; the engine clamped them to 0 m and dug a 2.3 km pit under
    /// every vertex they covered, with the real ground standing around it as pillars.
    #[test]
    fn a_void_tile_measures_nothing_and_its_neighbour_fades_toward_it() {
        let mut store = TileStore::default();
        let (lat, lon, z, r) = (46.5, 10.0, 14, 1);
        store.want_patch(lat, lon, z, r);
        let ids = tiles_around(lat, lon, z, r);
        let centre = ids[0];
        let east = TileId {
            z,
            x: centre.x + 1,
            y: centre.y,
        };
        for id in &ids {
            if *id == east {
                let px = 8u32;
                store.insert(Tile::new(*id, px, 3, vec![0u8; (px * px * 3) as usize]));
            } else {
                store.insert(flat_tile(*id, 2500.0));
            }
        }
        assert!(
            store.missing().iter().all(|t| t.z != z),
            "a void tile is held, so the host is not asked for it again"
        );
        let n = (1u64 << z) as f64;
        let lon_of = |fx: f64| fx / n * 360.0 - 180.0;
        // Inside the void tile: no measurement, exactly as if no tile covered it.
        let in_void = lon_of(east.x as f64 + 0.5);
        assert!(store.elevation_m_at(lat, in_void).is_none());
        // In the real tile beside it, the weight falls to zero toward the edge that faces the void…
        let at = |fx: f64| store.elevation_m_at(lat, lon_of(fx)).expect("covered").1;
        let (w_mid, w_near, w_edge) = (
            at(centre.x as f64 + 0.5),
            at(centre.x as f64 + 0.95),
            at(centre.x as f64 + 0.999),
        );
        assert!(
            w_mid > w_near && w_near > w_edge && w_edge < 0.01,
            "toward the void: mid {w_mid} near {w_near} edge {w_edge}"
        );
        // …and stays trusted on the side that faces measured ground.
        let w_west = at(centre.x as f64 + 0.05);
        assert!(w_west > 0.99, "west edge faces a real tile: {w_west}");
        // The zoom ladder stops above the void, and nowhere else.
        assert_eq!(store.deepest_measured_zoom(lat, in_void, z), z - 1);
        assert_eq!(store.deepest_measured_zoom(lat, lon, z), z);
        // A single void pixel inside a real tile is not a measurement either, and does not make the
        // tile void.
        let mut t = flat_tile(centre, 2500.0);
        t.data[0] = 0;
        t.data[1] = 0;
        t.data[2] = 0;
        assert!(!t.void);
        assert!(t.elevation_at_px(0.0, 0.0).is_none());
        assert!(t.elevation_at_px(4.0, 4.0).is_some());
    }

    /// **The seam must not be visible, and at the patch edge the surface must be EXACTLY the raster it
    /// always was.** The weight is what buys that: 1 in the middle, smoothly 0 at the rim, so a caller
    /// blending `raster + w·(tile − raster)` lands back on the raster with no step to see.
    #[test]
    fn the_patch_fades_to_nothing_at_its_rim() {
        let mut store = TileStore::default();
        let (lat, lon, z, r) = (39.0, -106.0, 10, 1);
        store.want_patch(lat, lon, z, r);
        assert_eq!(store.missing().iter().filter(|t| t.z == z).count(), 9);
        for id in tiles_around(lat, lon, z, r) {
            store.insert(flat_tile(id, 2500.0));
        }
        assert!(
            store.missing().iter().all(|t| t.z != z),
            "the patch is complete"
        );
        assert_eq!(store.len(), 9);

        // Dead centre: full weight and the tile's own elevation.
        let (e, w) = store.elevation_m_at(lat, lon).expect("covered");
        assert!((e - 2500.0).abs() < 1.0, "elevation {e}");
        assert!((w - 1.0).abs() < 1e-9, "full trust at the centre, got {w}");

        // Walking out to the rim, the weight must fall monotonically to zero and never rise.
        let px_m = pixel_ground_m(z, lat, 8);
        let tile_m = px_m * 8.0;
        let mut last = 1.0;
        let mut reached_zero = false;
        for step in 0..40 {
            let dlon = (step as f64 * tile_m * 0.05) / (111_320.0 * lat.to_radians().cos());
            match store.elevation_m_at(lat, lon + dlon) {
                Some((_, w)) => {
                    assert!(
                        w <= last + 1e-9,
                        "weight rose at step {step}: {last} -> {w}"
                    );
                    last = w;
                    if w == 0.0 {
                        reached_zero = true;
                    }
                }
                None => {
                    reached_zero = true;
                    break;
                }
            }
        }
        assert!(
            reached_zero,
            "the patch must fade to nothing, ended at {last}"
        );

        // Outside the patch entirely: no answer at all, so the caller keeps the raster.
        assert!(store.elevation_m_at(lat, lon + 40.0).is_none());
    }

    /// Moving the camera evicts what it left behind, so the store cannot grow without bound — and a tile
    /// that arrives after the camera moved on is dropped rather than stored against the wrong patch.
    #[test]
    fn the_camera_moving_is_the_eviction_policy() {
        let mut store = TileStore::default();
        store.want_patch(39.0, -106.0, 10, 1);
        let old = tiles_around(39.0, -106.0, 10, 1);
        for id in &old {
            store.insert(flat_tile(*id, 2500.0));
        }
        assert_eq!(store.len(), 9);
        // A long way away: nothing from the old patch survives.
        store.want_patch(-33.0, 18.0, 10, 1);
        assert_eq!(store.len(), 0, "the old patch is gone");
        // A late arrival from the old patch is refused rather than stored.
        store.insert(flat_tile(old[0], 2500.0));
        assert_eq!(store.len(), 0, "a stale tile must not be kept");
        // A zoom change also invalidates: the same ground at a different rung is a different tile.
        store.want_patch(-33.0, 18.0, 11, 1);
        assert!(store.missing().iter().any(|t| t.z == 11));
        // Zoom 10 is now a ring beneath: what is asked of it is the NEW place's tiles.
        let here = tiles_around(-33.0, 18.0, 10, 1);
        assert!(store
            .missing()
            .iter()
            .filter(|t| t.z == 10)
            .all(|t| here.contains(t)));
    }

    /// A plane of slope `s` m/px stored in whole metres and resampled by the provider: treads at
    /// each whole metre, risers `ramp` px wide between them — what the set's deep zooms hold.
    fn terraced_plane(px: usize, s: f64, ramp: usize, x0: f64) -> Vec<Option<f64>> {
        let mut out = Vec::with_capacity(px * px);
        for _y in 0..px {
            for x in 0..px {
                let h = 300.0 + s * (x as f64 + x0);
                let lo = h.floor();
                // Within `ramp` px of the next whole metre the provider's kernel climbs to it.
                let to_next = (lo + 1.0 - h) / s; // px until the plane reaches the next metre
                let v = if to_next < ramp as f64 {
                    lo + 1.0 - to_next / ramp as f64
                } else {
                    lo
                };
                out.push(Some(v));
            }
        }
        out
    }

    fn tile_from_heights(id: TileId, px: usize, h: &[Option<f64>]) -> Tile {
        let mut data = Vec::with_capacity(px * px * 3);
        for v in h {
            let (r, g, b) = match v {
                Some(m) => terrarium_bytes(*m),
                None => (0, 0, 0),
            };
            data.extend_from_slice(&[r, g, b]);
        }
        Tile::new(id, px as u32, 3, data)
    }

    /// ★ **The quantum is read off the tile, and a tile without terraces has none** (docs/46 row
    /// 96). A whole-metre plane answers 1 m; the same plane at the encoding's step, and a flat
    /// tile, answer nothing.
    #[test]
    fn the_quantum_is_measured_from_the_treads() {
        let px = 64;
        let terraced = terraced_plane(px, 0.08, 6, 0.0);
        assert_eq!(terrace_quantum_m(&terraced, px), Some(1.0));
        let smooth: Vec<Option<f64>> = (0..px * px)
            .map(|i| Some(300.0 + 0.03 * (i % px) as f64 + 0.011 * (i / px) as f64))
            .collect();
        assert_eq!(
            terrace_quantum_m(&smooth, px),
            None,
            "no treads, no quantum"
        );
        let flat: Vec<Option<f64>> = vec![Some(12.0); px * px];
        assert_eq!(
            terrace_quantum_m(&flat, px),
            None,
            "one tread is not a lattice"
        );
        // Half-metre data answers a half metre, not the metre its even treads also sit on.
        let half: Vec<Option<f64>> = terraced_plane(px, 0.08, 6, 0.0)
            .iter()
            .map(|h| h.map(|v| 300.0 + (v - 300.0) * 0.5))
            .collect();
        assert_eq!(terrace_quantum_m(&half, px), Some(0.5));
    }

    /// ★★ **The terraces smooth into the plane they were cut from, and nothing moves further than
    /// half a quantum** (docs/46 row 96). The risers were slopes of 1/6 and the treads of 0; the
    /// surface's pixel-to-pixel slope is the plane's, and every pixel sits within ±½ m of its datum.
    #[test]
    fn the_terraces_smooth_into_the_plane_within_half_a_quantum() {
        let px = 128;
        let s = 0.05;
        let data = terraced_plane(px, s, 6, 0.0);
        let id = TileId {
            z: 15,
            x: 100,
            y: 100,
        };
        let mut store = TileStore::default();
        let (lat_s, lat_n, lon_w, lon_e) = id.bounds_deg();
        store.want_patch(0.5 * (lat_s + lat_n), 0.5 * (lon_w + lon_e), 15, 1);
        store.insert(tile_from_heights(id, px, &data));
        store.finish_smoothing();
        let t = &store.tiles[&id];
        assert_eq!(t.quantum_m, 1.0);
        let mut worst_from_datum = 0.0f64;
        let mut worst_from_plane = 0.0f64;
        let mut slopes: Vec<f64> = Vec::new();
        for y in 0..px {
            for x in 0..px {
                let v = t.surface[y * px + x] as f64;
                worst_from_datum = worst_from_datum.max((v - data[y * px + x].unwrap()).abs());
                let plane = 300.0 + s * x as f64;
                worst_from_plane = worst_from_plane.max((v - plane).abs());
                if x > 0 && (40..px - 40).contains(&x) {
                    slopes.push(v - t.surface[y * px + x - 1] as f64);
                }
            }
        }
        let mean = slopes.iter().sum::<f64>() / slopes.len() as f64;
        let rms_dev =
            (slopes.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / slopes.len() as f64).sqrt();
        println!(
            "terraces: worst from datum {worst_from_datum:.3} m, from the plane {worst_from_plane:.3} m; \
             slope mean {mean:.4} (plane {s}), rms deviation {rms_dev:.4} (risers were {:.3})",
            1.0 / 6.0
        );
        assert!(
            worst_from_datum <= 0.5 + 1e-3,
            "moved {worst_from_datum} m, more than half a quantum"
        );
        assert!(
            (mean - s).abs() < 0.2 * s,
            "the surface's slope {mean} is not the plane's {s}"
        );
        assert!(
            rms_dev < 0.25 * (1.0 / 6.0),
            "the risers are still there: rms deviation {rms_dev}"
        );
        // The surface stays inside the measurement's band about the plane: the fixture's risers
        // climb early, so its data sit up to a quantum above the plane, and so may the surface.
        assert!(
            worst_from_plane <= 1.0 + 1e-3,
            "{worst_from_plane} m from the plane"
        );
    }

    /// A cliff is ground: clamped back to within half a quantum of its data, it stays a cliff.
    #[test]
    fn a_cliff_is_not_a_terrace() {
        let px = 64;
        // A terraced plane so the tile HAS a quantum, with a 50 m cliff across column 32.
        let data: Vec<Option<f64>> = terraced_plane(px, 0.08, 6, 0.0)
            .iter()
            .enumerate()
            .map(|(i, h)| h.map(|v| if i % px >= 32 { v - 50.0 } else { v }))
            .collect();
        let id = TileId {
            z: 15,
            x: 1000,
            y: 1000,
        };
        let mut store = TileStore::default();
        let (lat_s, lat_n, lon_w, lon_e) = id.bounds_deg();
        store.want_patch(0.5 * (lat_s + lat_n), 0.5 * (lon_w + lon_e), 15, 1);
        store.insert(tile_from_heights(id, px, &data));
        store.finish_smoothing();
        let t = &store.tiles[&id];
        assert_eq!(t.quantum_m, 1.0);
        let step = t.surface[10 * px + 31] - t.surface[10 * px + 32];
        assert!(step > 49.0, "the cliff was smoothed to a {step} m step");
    }

    /// ★ **A tile is smoothed again when its neighbour lands, and the surface crosses the edge
    /// without a seam.** The same terraced plane continues from tile A into tile B east of it;
    /// alone, A's east edge is smoothed with half its box missing; once B is held both are
    /// recomputed with each other as context and the step across the edge is the plane's.
    #[test]
    fn a_neighbour_landing_resmooths_the_tile_and_the_edge_has_no_seam() {
        let px = 64;
        let s = 0.08;
        let a_id = TileId {
            z: 15,
            x: 100,
            y: 100,
        };
        let b_id = TileId {
            z: 15,
            x: 101,
            y: 100,
        };
        let a = tile_from_heights(a_id, px, &terraced_plane(px, s, 6, 0.0));
        let b = tile_from_heights(b_id, px, &terraced_plane(px, s, 6, px as f64));
        let mut store = TileStore::default();
        // Centre the want on the pair so both are kept.
        let (lat_s, lat_n, lon_w, _) = a_id.bounds_deg();
        let (_, _, _, lon_e) = b_id.bounds_deg();
        store.want_patch(0.5 * (lat_s + lat_n), 0.5 * (lon_w + lon_e), 15, 1);
        assert!(store.insert(a), "a terraced tile queues its own smoothing");
        store.finish_smoothing();
        let ids = |v: Vec<(TileId, usize, usize, usize, usize)>| -> Vec<TileId> {
            let mut ids: Vec<TileId> = v.into_iter().map(|b| b.0).collect();
            ids.sort_by_key(|t| t.x);
            ids.dedup();
            ids
        };
        assert_eq!(
            ids(store.take_resmoothed()),
            vec![a_id],
            "A alone, smoothed once"
        );
        store.insert(b);
        assert!(
            store.take_resmoothed().is_empty(),
            "the work waits for a frame"
        );
        store.finish_smoothing();
        let again = ids(store.take_resmoothed());
        assert_eq!(
            again,
            vec![a_id, b_id],
            "B smoothed, and A again with B as context: {again:?}"
        );
        let ta = &store.tiles[&a_id];
        let tb = &store.tiles[&b_id];
        let mut worst = 0.0f64;
        for y in 0..px {
            let step = tb.surface[y * px] as f64 - ta.surface[y * px + px - 1] as f64;
            worst = worst.max((step - s).abs());
        }
        println!("edge step vs the plane's {s}: worst deviation {worst:.4}");
        assert!(worst < 0.1, "a seam of {worst} across the tile edge");
    }

    /// ★ **What a tile remembers of its neighbours is what the store would answer** (docs/46 row
    /// 99): after every landing — measured or void, in any order — and after an eviction, each held
    /// tile's `around` bit `k` is "the neighbour `AROUND[k]` is held and not void", asked directly.
    #[test]
    fn a_tile_knows_which_neighbours_are_held() {
        let z = 15;
        let (lat, lon) = (54.34, 158.23);
        let check = |store: &TileStore, when: &str| {
            for (id, t) in &store.tiles {
                let n = 1i64 << id.z;
                for (k, &(dx, dy)) in AROUND.iter().enumerate() {
                    let y = id.y as i64 + dy;
                    let asked = y >= 0
                        && y < n
                        && store
                            .tiles
                            .get(&TileId {
                                z: id.z,
                                x: (id.x as i64 + dx).rem_euclid(n) as u32,
                                y: y as u32,
                            })
                            .is_some_and(|t| !t.void);
                    assert_eq!(
                        t.around & (1 << k) != 0,
                        asked,
                        "{when}: {id:?} neighbour {k}"
                    );
                }
            }
        };
        let mut store = TileStore::default();
        store.want_patch(lat, lon, z, 1);
        let mut ids = tiles_around(lat, lon, z, 1);
        ids.extend(tiles_around(lat, lon, rings_beneath(z)[0], 1));
        // Out of order, and one of them void.
        ids.reverse();
        for (i, id) in ids.iter().enumerate() {
            let mut t = flat_tile(*id, 100.0);
            t.void = i == 3;
            store.insert(t);
            check(&store, "after a landing");
        }
        let centre = tiles_around(lat, lon, z, 0)[0];
        assert_eq!(
            store.tiles[&centre].around, 0xFF,
            "the centre is surrounded"
        );
        assert!(
            store.tiles.values().any(|t| t.void),
            "the void tile is held"
        );
        // The camera moves two tiles east: a column is evicted, and the survivors know.
        let (_, _, w, e) = centre.bounds_deg();
        store.want_patch(lat, lon + 2.0 * (e - w), z, 1);
        assert!(store.len() < ids.len(), "nothing was evicted");
        check(&store, "after an eviction");
    }

    /// ★★ **A ring fades to the ring beneath it, not to the raster** (docs/46 row 97). The fine
    /// 3×3 says 232 m, the ring beneath says 300 m, the raster 552 m: inside the fine patch the
    /// surface is 232; at the fine patch's edge it is 300, the ring beneath; only past the coarse
    /// ring's edge is it the raster.
    #[test]
    fn a_ring_fades_to_the_ring_beneath_it() {
        let z = 15;
        let (lat, lon) = (54.34, 158.23);
        let mut store = TileStore::default();
        store.want_patch(lat, lon, z, 1);
        assert_eq!(store.ring_zooms(), vec![15, 14, 12, 10, 8, 6, 4]);
        assert_eq!(&*store.rings(), &[15, 14, 12, 10, 8, 6, 4][..]);
        for id in tiles_around(lat, lon, z, 1) {
            store.insert(flat_tile(id, 232.0));
        }
        for id in tiles_around(lat, lon, rings_beneath(z)[0], 1) {
            store.insert(flat_tile(id, 300.0));
        }
        assert_eq!(store.len(), 18);
        let (h, trust, _) = store.blend(lat, lon, 552.0, 19_500.0);
        assert!(
            (h - 232.0).abs() < 1e-6 && (trust - 1.0).abs() < 1e-9,
            "centre: {h} {trust}"
        );
        // The fine patch's outer edge: its weight is 0 there, and the surface is the ring beneath.
        let (lat_s, _, _, _) = tiles_around(lat, lon, z, 1)
            .iter()
            .map(|t| t.bounds_deg())
            .fold((f64::INFINITY, 0.0, 0.0, 0.0), |a, b| {
                (a.0.min(b.0), 0.0, 0.0, 0.0)
            });
        let (h, trust, _) = store.blend(lat_s + 1e-7, lon, 552.0, 19_500.0);
        assert!(
            (h - 300.0).abs() < 0.01,
            "fine edge fades to the ring beneath: {h}"
        );
        assert!((trust - 1.0).abs() < 1e-6, "still measured ground: {trust}");
        // Past the coarse ring entirely: the raster.
        let (h, trust, base) = store.blend(lat + 3.0, lon, 552.0, 19_500.0);
        assert_eq!((h, trust, base), (552.0, 0.0, 19_500.0));
        // What the finest ring fades into, by name.
        let (b, _, _) = store.blend_beneath_finest(lat, lon, 552.0, 19_500.0);
        assert!((b - 300.0).abs() < 1e-6, "beneath the finest ring: {b}");
    }

    /// ★★ **THE LADDER IS FIXED TO THE WORLD, AND ITS RINGS ARE AT MOST FOUR TIMES APART**
    /// (docs/46 row 105). Rings sixteen times apart left every footprint between four and
    /// sixteen pixels of a ring answered by four taps a side: under-sampled relief, which a
    /// mesh that samples densely round its rings and sparsely along its spokes drew as rays
    /// from the point under the eye. And a ladder counted down from the zoom wanted named
    /// wholly different rings at every step of that zoom.
    ///
    /// Beneath the zoom wanted the rings stand on the EVEN zooms, down to the floor: a pixel
    /// of one is at most four of the one above, so four taps a side is the whole mean; and a
    /// step of the zoom wanted changes the finest ring alone.
    #[test]
    fn the_ladder_is_fixed_to_the_world_and_its_rings_are_four_times_apart() {
        let (lat, lon) = (54.34, 158.23);
        let mut store = TileStore::default();
        store.want_patch(lat, lon, 13, 2);
        assert_eq!(store.ring_zooms(), vec![13, 12, 10, 8, 6, 4]);
        store.want_patch(lat, lon, 12, 2);
        assert_eq!(store.ring_zooms(), vec![12, 10, 8, 6, 4]);
        assert_eq!(rings_beneath(15), vec![14, 12, 10, 8, 6, 4]);
        assert_eq!(rings_beneath(4), Vec::<u32>::new());
        for z in 4..=15 {
            let l = ladder(z);
            assert!(l.len() <= MAX_RINGS, "zoom {z}: {} rings", l.len());
            for w in l.windows(2) {
                assert!(w[0] > w[1] && w[0] - w[1] <= 2, "zoom {z}: {:?}", &*l);
            }
        }
        // The finest ring reaches as far as asked; the rings beneath it one tile each way,
        // which is already wider than it.
        let missing = store.missing();
        assert_eq!(missing.iter().filter(|id| id.z == 12).count(), 25);
        for z in [10, 8, 6, 4] {
            assert_eq!(missing.iter().filter(|id| id.z == z).count(), 9, "zoom {z}");
        }
        for id in &missing {
            store.insert(flat_tile(*id, 100.0));
        }
        assert!(store.settled());
        // One step of the zoom wanted: the finest ring alone is asked of the host, and every
        // tile of the rings beneath that is still wanted is still held.
        let held = store.len();
        store.want_patch(lat, lon, 13, 2);
        let missing = store.missing();
        assert_eq!(missing.len(), 25);
        assert!(
            missing.iter().all(|id| id.z == 13),
            "only the new finest ring"
        );
        assert_eq!(store.len(), held, "nothing is let go until it has landed");
        for id in &missing {
            store.insert(flat_tile(*id, 100.0));
        }
        // Ring 12 is now a ring beneath: its one-tile reach is kept, the rest let go.
        assert_eq!(store.len(), 25 + 9 * 5);
        // A footprint of up to four pixels of a ring is that ring's to answer, whole.
        let px13 = store.pixel_at_zoom(13, lat);
        let s = store.stack_over(lat, lon, 3.9 * px13);
        assert!(
            (s.datums().0[0].0 - 3.9 * px13).abs() < 1e-6 * px13,
            "{:?}",
            s.datums()
        );
    }

    /// ★★ **A HELD RING KEEPS ANSWERING UNTIL THE NEW ONE COVERS THE GROUND** (docs/46 rows
    /// 104, 105). When the zoom wanted steps, the finest ring is a different ring. Its tiles
    /// were dropped at that instant and nothing of the new one had landed: the ground fell to
    /// what lay beneath, then came back a tile at a time — in Earth's descent, a rectangle
    /// drawn coarser than its neighbours for a second at 4 km (the rings were then counted
    /// down from the zoom wanted, so EVERY ring was a different ring and the ground fell to
    /// the raster).
    ///
    /// The ring being left stays held, and answers, until every tile of the patch wanted has
    /// been answered; only the patch wanted is asked of the host.
    #[test]
    fn a_held_ring_answers_until_the_new_ladder_covers_the_ground() {
        let (lat, lon) = (54.34, 158.23);
        let mut store = TileStore::default();
        store.want_patch(lat, lon, 11, 1);
        for id in store.missing() {
            store.insert(flat_tile(id, if id.z == 11 { 232.0 } else { 300.0 }));
        }
        assert!(store.settled());
        let at = |s: &TileStore| s.blend(lat, lon, 552.0, 19_500.0).0;
        assert!((at(&store) - 232.0).abs() < 1e-6);

        store.want_patch(lat, lon, 12, 1);
        assert_eq!(
            store.ring_zooms(),
            vec![12, 10, 8, 6, 4],
            "the ladder wanted"
        );
        assert!(
            (at(&store) - 232.0).abs() < 1e-6,
            "the ring being left still answers: {}",
            at(&store)
        );
        let missing = store.missing();
        assert_eq!(missing.len(), 9, "the new finest ring is asked for");
        assert!(missing.iter().all(|id| id.z == 12), "and only it");
        // It lands; the old one answers until the last tile.
        for (k, id) in missing.iter().enumerate() {
            store.insert(flat_tile(*id, 100.0));
            if k + 1 < missing.len() {
                // The new ring fading into the one being left; never the ring beneath (300).
                assert!(
                    (100.0 - 1e-6..=232.0 + 1e-6).contains(&at(&store)),
                    "never the ring beneath: {}",
                    at(&store)
                );
                assert!(store.len() > 9 * 5, "the ring being left is still held");
            }
        }
        assert!(store.settled());
        assert_eq!(store.len(), 9 * 5, "then it is let go");
        assert!((at(&store) - 100.0).abs() < 1e-6, "{}", at(&store));
        // A step with nothing held leaves nothing to keep.
        let mut empty = TileStore::default();
        empty.want_patch(lat, lon, 11, 1);
        empty.want_patch(lat, lon, 12, 1);
        assert_eq!(empty.missing().len(), 9 * 5);
    }

    /// ★★ **THE RINGS ANSWER OVER A FOOTPRINT, AS THE HEIGHT FIELD DOES** (docs/46 row 104;
    /// docs/73 §8 rule 3: a level agrees with the integral of the level below). Asked at a
    /// point for a texel many pixels wide, a ring gave one pixel's height: a coarse level of a
    /// window was aliased relief until its finer pass replaced it (Earth's descent, the flat
    /// blocks around 4 km). A fine ring of alternating ±100 m pixels about 232 m, over a ring
    /// of 300 m: over one pixel the answer is the point's; over four pixels it is the mean,
    /// wherever it is asked; over the pixel of the ring beneath, it is the ring beneath.
    #[test]
    fn the_rings_answer_over_a_footprint() {
        let z = 14;
        let (lat, lon) = (54.34, 158.23);
        let mut store = TileStore::default();
        store.want_patch(lat, lon, z, 1);
        let px = 16usize;
        let checker: Vec<Option<f64>> = (0..px * px)
            .map(|i| {
                Some(
                    232.0
                        + if (i % px + i / px) % 2 == 0 {
                            100.0
                        } else {
                            -100.0
                        },
                )
            })
            .collect();
        for id in tiles_around(lat, lon, z, 1) {
            store.insert(tile_from_heights(id, px, &checker));
        }
        for id in tiles_around(lat, lon, rings_beneath(z)[0], 1) {
            store.insert(flat_tile(id, 300.0));
        }
        let pixel = pixel_ground_m(z, lat, px as u32);
        let at = |la: f64, lo: f64, f: f64| store.stack_over(la, lo, f).blend(552.0, 19_500.0).0;
        let mut spread_point = 0.0f64;
        for k in 0..40 {
            let (la, lo) = (lat + k as f64 * 3.1e-5, lon + k as f64 * 1.7e-5);
            let point = store.stack_at(la, lo).blend(552.0, 19_500.0).0;
            spread_point = spread_point.max((point - 232.0).abs());
            assert!(
                (at(la, lo, pixel * 0.5) - point).abs() < 1e-9,
                "a footprint within a pixel"
            );
            // The mean is the mean of the point answers at its taps, a pixel a tap.
            for n in [2usize, 3] {
                let f = pixel * n as f64;
                let m_per_deg = SCHEME_RADIUS_M.to_radians();
                let cos = la.to_radians().cos();
                let mut sum = 0.0;
                for j in 0..n {
                    for i in 0..n {
                        let off = |k: usize| ((k as f64 + 0.5) / n as f64 - 0.5) * f;
                        sum += store
                            .stack_at(la + off(j) / m_per_deg, lo + off(i) / (m_per_deg * cos))
                            .blend(552.0, 19_500.0)
                            .0;
                    }
                }
                let mean = sum / (n * n) as f64;
                assert!(
                    (at(la, lo, f) - mean).abs() < 1e-3,
                    "{n} taps a side: {} against {mean}",
                    at(la, lo, f)
                );
            }
            let four = at(la, lo, pixel * 3.9);
            assert!(
                (four - 232.0).abs() < 2.0,
                "the mean over just under four pixels: {four}"
            );
            for f in [4.0, 16.0] {
                let wide = at(la, lo, pixel * f);
                assert!((wide - 300.0).abs() < 1e-6, "the ring beneath: {wide}");
            }
        }
        assert!(
            spread_point > 50.0,
            "the point answer must alias: {spread_point}"
        );
    }

    /// ★ **The fade has no step** (docs/46 row 109). A tile with its west neighbour and its
    /// south-east neighbour unheld: the corner's distance reaches one tile along a quarter
    /// circle through the tile, and the weight on one side of that circle is the weight on
    /// the other. (The corner was counted as 1 in the sum of inverse eighth powers until
    /// its distance reached one tile and as nothing from there: a step of 0.02 in the reach
    /// at this point, where no ground steps.)
    #[test]
    fn the_fade_has_no_step_where_a_corner_is_one_tile_away() {
        let z = 14;
        let (lat, lon) = (54.34, 158.23);
        let mut store = TileStore::default();
        store.want_patch(lat, lon, z, 1);
        let (fx, fy) = tile_coords(lat, lon, z);
        let (tx, ty) = (fx.floor() as i64, fy.floor() as i64);
        for (dx, dy) in [(0, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1)] {
            store.insert(flat_tile(
                TileId {
                    z,
                    x: (tx + dx) as u32,
                    y: (ty + dy) as u32,
                },
                300.0,
            ));
        }
        // The point of the centre tile at (ux, uy), by bisection on the projection.
        let n = f64::from(1u32 << z);
        let at = |ux: f64, uy: f64| -> (f64, f64) {
            let lo = (tx as f64 + ux) / n * 360.0 - 180.0;
            let (mut north, mut south) = (85.0f64, -85.0f64);
            for _ in 0..80 {
                let mid = 0.5 * (north + south);
                if tile_coords(mid, lo, z).1 < ty as f64 + uy {
                    north = mid;
                } else {
                    south = mid;
                }
            }
            (0.5 * (north + south), lo)
        };
        let weight = |r: f64, theta: f64| -> f64 {
            let (la, lo) = at(1.0 - r * theta.cos(), 1.0 - r * theta.sin());
            store
                .elevation_at_zoom(z, la, lo)
                .expect("the tile is held")
                .1
        };
        let mut faded = 0;
        for k in 1..40 {
            let theta = k as f64 / 40.0 * std::f64::consts::FRAC_PI_2;
            let (inside, outside) = (weight(1.0 - 1e-7, theta), weight(1.0 + 1e-7, theta));
            // Two points 2e-7 of a tile apart: the weight's slope is at most 1.5 a tile.
            assert!(
                (inside - outside).abs() < 1e-6,
                "at {theta:.3} rad round the corner the weight steps from {inside} to {outside}"
            );
            if inside > 0.01 && inside < 0.99 {
                faded += 1;
            }
        }
        assert!(
            faded > 10,
            "the circle must cross the fade: {faded} of 39 points in it"
        );
    }

    /// ★ **The rings laid out for a device say what the store says** (docs/74). Three rings
    /// over Kamchatka — a finest ring of relief with a tile missing and a void pixel, so
    /// fades, seams between held tiles and a tap with no measurement are all in the grid — and
    /// the layout's answer is `stack_over`'s at every point of a grid across them, at a
    /// footprint within a pixel, at two and three pixels, and at one the ring beneath takes.
    #[test]
    fn the_rings_laid_out_for_a_device_say_what_the_store_says() {
        let z = 14;
        let (lat, lon) = (54.34, 158.23);
        let mut store = TileStore::default();
        store.want_patch(lat, lon, z, 1);
        let px = 16usize;
        let relief = |id: TileId| -> Vec<Option<f64>> {
            (0..px * px)
                .map(|i| {
                    let (x, y) = ((i % px) as f64, (i / px) as f64);
                    if id.x % 2 == 0 && i == 5 * px + 7 {
                        return None;
                    }
                    Some(232.0 + 40.0 * (0.9 * x + f64::from(id.x)).sin() + 25.0 * (0.7 * y).cos())
                })
                .collect()
        };
        let ladder: Vec<u32> = store.ring_zooms();
        assert!(ladder.len() >= 3, "three rings at least: {ladder:?}");
        for (k, id) in tiles_around(lat, lon, z, 1).into_iter().enumerate() {
            if k != 8 {
                store.insert(tile_from_heights(id, px, &relief(id)));
            }
        }
        for &rz in &ladder[1..3] {
            for id in tiles_around(lat, lon, rz, 1) {
                store.insert(tile_from_heights(id, px, &relief(id)));
            }
        }
        let image = store.device_rings();
        assert_eq!(image.zooms, store.answering().to_vec());
        let (w, h) = (96usize, 80usize);
        // Three tiles of the finest ring each way: past its edge on every side.
        let span = 3.4 * 360.0 / f64::from(1u32 << z);
        let lats: Vec<f64> = (0..h)
            .map(|j| lat + (0.5 - (j as f64 + 0.5) / h as f64) * span * 0.6)
            .collect();
        let lons: Vec<f64> = (0..w)
            .map(|i| lon + ((i as f64 + 0.5) / w as f64 - 0.5) * span)
            .collect();
        let pixel = pixel_ground_m(z, lat, px as u32);
        let (mut faded, mut whole, mut beneath) = (0, 0, 0);
        for f in [0.5, 2.0, 3.0, 6.0, 40.0] {
            let footprint = pixel * f;
            let axes = store.device_axes(&image, &lats, &lons, footprint);
            for (y, &la) in lats.iter().enumerate() {
                for (x, &lo) in lons.iter().enumerate() {
                    let stack = store.stack_over(la, lo, footprint);
                    let (want, trust, _) = stack.blend(0.0, 1.0);
                    let (got, got_trust) = image.answer(&axes, w, h, x, y);
                    // The layout carries where a point lies in its tile as `f32`: half a
                    // unit in the last place, 2⁻²⁵ of a tile. A weight moves by at most 1.5
                    // times the distance it is a smoothstep of, in each of three rings; a
                    // height by that much of a pixel on each axis times the steepest pixel
                    // step (54 m here), and by the weight's share of the 300 m a ring can
                    // stand above the raster of 0. Both bounds with a factor of four in hand.
                    let ulp = 2.0f64.powi(-25);
                    let trust_bound = 4.0 * 3.0 * 1.5 * ulp;
                    let height_bound =
                        4.0 * (2.0 * px as f64 * ulp * 54.0 + 3.0 * 1.5 * ulp * 300.0);
                    assert!(
                        (got - want).abs() < height_bound
                            && (got_trust - trust).abs() < trust_bound,
                        "at {la}, {lo} over {f} pixels: {got} (trust {got_trust}) against \
                         {want} (trust {trust})"
                    );
                    if f == 0.5 {
                        match stack.n {
                            1 if trust >= 1.0 => whole += 1,
                            0 => {}
                            _ if stack.rings[0].1 < 1.0 => faded += 1,
                            _ => beneath += 1,
                        }
                    }
                }
            }
        }
        assert!(
            faded > 100 && whole > 100,
            "the grid must cross fades and whole tiles: {faded} faded, {whole} whole, \
             {beneath} other"
        );
    }

    /// ★ **The rings laid out for a device say what the store says AT a point and of its
    /// slope** (docs/74 §10; docs/46 row 115). The same three rings as the test above, one
    /// tile missing, one pixel void: at every point of a grid across them the layout's
    /// `point_answer` has `stack_at`'s rings with its weights, `Stack::blend`'s trust and
    /// feature size, and `stack_slope`'s slope, present where it is present.
    ///
    /// The bounds, each with a factor of four in hand. A place in a tile is carried as `f32`,
    /// 2⁻²⁵ of a tile; a neighbour's is that and its offset's rounding, 2⁻²³ of the offset
    /// (the baseline is itself made of `f32` pixels and weights). A weight moves by at most
    /// 1.5 times the distance it is a smoothstep of. A neighbour's height moves by its place
    /// in pixels times the steepest pixel step, and by the weights' share of the 300 m a ring
    /// stands above the raster of 0; the slope by two such heights over twice the baseline,
    /// on each axis, and by the baseline's own 2⁻²³.
    #[test]
    fn the_layout_says_what_the_store_says_at_a_point_and_of_its_slope() {
        let z = 14;
        let (lat, lon) = (54.34, 158.23);
        let mut store = TileStore::default();
        store.want_patch(lat, lon, z, 1);
        let px = 16usize;
        let relief = |id: TileId| -> Vec<Option<f64>> {
            (0..px * px)
                .map(|i| {
                    let (x, y) = ((i % px) as f64, (i / px) as f64);
                    if id.x % 2 == 0 && i == 5 * px + 7 {
                        return None;
                    }
                    Some(232.0 + 40.0 * (0.9 * x + f64::from(id.x)).sin() + 25.0 * (0.7 * y).cos())
                })
                .collect()
        };
        let ladder: Vec<u32> = store.ring_zooms();
        for (k, id) in tiles_around(lat, lon, z, 1).into_iter().enumerate() {
            if k != 8 {
                store.insert(tile_from_heights(id, px, &relief(id)));
            }
        }
        for &rz in &ladder[1..3] {
            for id in tiles_around(lat, lon, rz, 1) {
                store.insert(tile_from_heights(id, px, &relief(id)));
            }
        }
        let image = store.device_rings();
        let (w, h) = (96usize, 80usize);
        let raster_step = 19_500.0;
        let (mut sloped, mut faded, mut unsloped) = (0, 0, 0);
        let (mut worst_slope, mut worst_bound) = (0.0f64, 0.0f64);
        // Across the finest ring and past its edge; then across all three.
        for tiles_wide in [3.4, 40.0] {
            let span = tiles_wide * 360.0 / f64::from(1u32 << z);
            let lats: Vec<f64> = (0..h)
                .map(|j| lat + (0.5 - (j as f64 + 0.5) / h as f64) * span * 0.6)
                .collect();
            let lons: Vec<f64> = (0..w)
                .map(|i| lon + ((i as f64 + 0.5) / w as f64 - 0.5) * span)
                .collect();
            let point = store.device_point_axes(&image, &lats, &lons);
            assert!(point.beyond.iter().all(|b| !b));
            for (y, &la) in lats.iter().enumerate() {
                for (x, &lo) in lons.iter().enumerate() {
                    let stack = store.stack_at(la, lo);
                    let (_, trust, base) = stack.blend(0.0, raster_step);
                    let (_, slope) = store.stack_slope(&stack, la, lo, raster_step);
                    let got = image.point_answer(&point, w, h, x, y, raster_step);
                    let ulp = 2.0f64.powi(-25);
                    let weight_bound = 4.0 * 1.5 * ulp;
                    assert_eq!(got.mask.count_ones() as usize, stack.n, "at {la}, {lo}");
                    for (k, r) in stack.rings[..stack.n].iter().enumerate() {
                        assert!(
                            (got.weights[k] - r.1).abs() < weight_bound,
                            "ring {k} at {la}, {lo}: {} against {}",
                            got.weights[k],
                            r.1
                        );
                    }
                    assert!((got.trust - trust).abs() < 3.0 * weight_bound);
                    // The feature size is a product of powers of the weights: its logarithm
                    // moves by a weight's error times the ladder's whole span in logarithms.
                    let span_ln = (raster_step / pixel_ground_m(z, la, px as u32)).ln();
                    assert!(
                        (got.base_m / base).ln().abs() < 3.0 * weight_bound * span_ln + 4.0 * ulp,
                        "feature size at {la}, {lo}: {} against {base}",
                        got.base_m
                    );
                    assert_eq!(
                        got.slope.is_some(),
                        slope.is_some(),
                        "a slope at {la}, {lo}: {:?} against {slope:?}",
                        got.slope
                    );
                    let (Some(g), Some(s)) = (got.slope, slope) else {
                        unsloped += 1;
                        continue;
                    };
                    let run = base.max(1.0);
                    let finest = pixel_ground_m(z, la, px as u32);
                    let place_px = 2.0 * px as f64 * ulp + (run / finest) * 2.0f64.powi(-23);
                    let height = place_px * 54.0 + 3.0 * 1.5 * (ulp + 2.0f64.powi(-23)) * 300.0;
                    let bound = 4.0 * (2.0 * 2.0 * height / (2.0 * run) + s * 2.0f64.powi(-23));
                    assert!(
                        (g - s).abs() < bound,
                        "slope at {la}, {lo}: {g} against {s}, bound {bound}"
                    );
                    if (g - s).abs() / bound > worst_slope / worst_bound.max(1e-300) {
                        (worst_slope, worst_bound) = ((g - s).abs(), bound);
                    }
                    sloped += 1;
                    faded += usize::from(trust < 1.0);
                }
            }
        }
        println!(
            "{sloped} slopes ({faded} in a fade), {unsloped} points with none; nearest its \
             bound {worst_slope:.3e} of {worst_bound:.3e}"
        );
        assert!(
            sloped > 2_000 && faded > 500 && unsloped > 100,
            "the grids must cross whole tiles, fades and unmeasured ground: {sloped} sloped, \
             {faded} faded, {unsloped} without"
        );
    }

    /// ★ **A size or a slope that leaves the store is on the BODY the tiles lie on** (docs/74
    /// §12). The tile scheme states its ground on its own sphere; laid on a body of another
    /// radius a pixel is that many times smaller and the same rise is that many times
    /// steeper. Checked against a statement of the body that owes nothing to the store: tiles
    /// holding `h = A·sin(latitude)`, whose slope on a sphere of radius `R` is
    /// `A·cos(latitude)/R`, on three radii.
    ///
    /// The bound, derived: the centred difference's own third-order term, under `step²` of
    /// the slope (`step` the baseline as an angle); two readings between pixel centres, each
    /// within `h″·pixel²/8` of the surface with `h″ ≤ A/R²`, over the baseline; and two
    /// readings a code of the encoding apart over the baseline.
    #[test]
    fn a_slope_from_the_tiles_is_the_surfaces_on_a_body_of_any_radius() {
        const A_M: f64 = 5_000.0;
        let (z, px) = (8u32, 64u32);
        let lon = 10.0;
        for radius_m in [2.5e5, 1.7374e6, 6.371e6] {
            for lat in [8.0f64, 31.0, 47.5, 66.0] {
                let mut store = TileStore::default();
                store.set_body_radius(radius_m);
                store.want_patch(lat, lon, z, 2);
                for id in tiles_around(lat, lon, z, 2) {
                    let h: Vec<Option<f64>> = (0..px * px)
                        .map(|i| {
                            let (x, y) = ((i % px) as usize, (i / px) as usize);
                            let (s, n, _, _) = id.bounds_deg_of_px(x, y, 1, 1, px);
                            Some(A_M * (0.5 * (s + n)).to_radians().sin())
                        })
                        .collect();
                    store.insert(tile_from_heights(id, px as usize, &h));
                }
                let stack = store.stack_at(lat, lon);
                let (_, trust, base_m) = stack.blend(0.0, 19_500.0);
                assert!((trust - 1.0).abs() < 1e-9, "measured in full: {trust}");
                // The pixel the store states is the pixel on this body.
                let pixel_m = std::f64::consts::TAU * radius_m * lat.to_radians().cos()
                    / ((1u64 << z) as f64 * f64::from(px));
                assert!(
                    (base_m / pixel_m - 1.0).abs() < 1e-9,
                    "R {radius_m}, {lat}°: the store states a pixel of {base_m} m, on this body \
                     it is {pixel_m} m"
                );
                let (_, slope) = store.stack_slope(&stack, lat, lon, 19_500.0);
                let slope = slope.expect("measured all round");
                let want = A_M * lat.to_radians().cos() / radius_m;
                let step = base_m / radius_m;
                let bound = want * step * step
                    + (A_M / (radius_m * radius_m)) * pixel_m * pixel_m / (8.0 * base_m)
                    + (1.0 / 256.0) / base_m;
                assert!(
                    (slope - want).abs() <= bound,
                    "R {radius_m}, {lat}°: the store's slope {slope} against the surface's \
                     {want} (bound {bound})"
                );
            }
        }
    }

    /// ★ **A void fine tile lets the ring beneath answer.** No rule names the case: the void tile
    /// answers nothing, its ring's weight is 0 there, and the stack's next ring is the surface.
    #[test]
    fn a_void_fine_tile_falls_through_to_the_ring_beneath() {
        let z = 14;
        let (lat, lon) = (46.5, 10.0);
        let mut store = TileStore::default();
        store.want_patch(lat, lon, z, 1);
        let centre = tiles_around(lat, lon, z, 1)[0];
        let px = 8u32;
        store.insert(Tile::new(centre, px, 3, vec![0u8; (px * px * 3) as usize]));
        for id in tiles_around(lat, lon, rings_beneath(z)[0], 1) {
            store.insert(flat_tile(id, 1500.0));
        }
        let (h, trust, _) = store.blend(lat, lon, 0.0, 19_500.0);
        assert!(
            (h - 1500.0).abs() < 1e-6,
            "the ring beneath answers under the void: {h}"
        );
        assert!((trust - 1.0).abs() < 1e-9);
    }

    /// ★ **The fade's gradient has no crease.** One tile held alone: its weight falls to zero at
    /// every edge. Along a line that crosses the tile's diagonal the old `smoothstep(min(d))` turned
    /// its gradient through 90° in one step; the product of smooth steps turns it gradually. The
    /// largest change of the weight's gradient between neighbouring samples is a small fraction of
    /// the gradient itself.
    #[test]
    fn the_fade_turns_its_gradient_without_a_crease() {
        let id = TileId {
            z: 15,
            x: 1000,
            y: 1000,
        };
        let mut store = TileStore::default();
        let (lat_s, lat_n, lon_w, lon_e) = id.bounds_deg();
        store.want_patch(0.5 * (lat_s + lat_n), 0.5 * (lon_w + lon_e), 15, 1);
        store.insert(flat_tile(id, 100.0));
        let w_at = |u: f64, v: f64| {
            store
                .elevation_at_zoom(15, lat_n + u * (lat_s - lat_n), lon_w + v * (lon_e - lon_w))
                .expect("covered")
                .1
        };
        let n = 400;
        let d = 1.0 / n as f64;
        let eps = 1e-4;
        let mut grads: Vec<(f64, f64)> = Vec::new();
        // Along the anti-diagonal from (0.05, 0.95) to (0.95, 0.05), crossing the diagonal at the centre.
        for k in 0..=n {
            let t = 0.05 + 0.9 * k as f64 / n as f64;
            let (u, v) = (t, 1.0 - t);
            let gu = (w_at(u + eps, v) - w_at(u - eps, v)) / (2.0 * eps);
            let gv = (w_at(u, v + eps) - w_at(u, v - eps)) / (2.0 * eps);
            grads.push((gu, gv));
        }
        let gmax = grads.iter().map(|(a, b)| a.hypot(*b)).fold(0.0, f64::max);
        let turn_max = grads
            .windows(2)
            .map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1))
            .fold(0.0, f64::max);
        println!("fade gradient: largest {gmax:.3} per tile, largest change between samples {d:.4} apart: {turn_max:.4}");
        assert!(gmax > 0.5, "the weight does fall across the tile: {gmax}");
        assert!(
            turn_max < 0.05 * gmax,
            "a crease: the gradient changes by {turn_max} in one step of {d} ({:.1}% of its size)",
            100.0 * turn_max / gmax
        );
        // And the weight is still 1 nowhere short of the interior of a surrounded tile, 0 at the edges.
        assert!(w_at(0.5, 0.5) > 0.0 && w_at(0.5, 0.5) < 1.0);
        assert!(w_at(1e-9, 0.5) < 1e-9 && w_at(0.5, 1.0 - 1e-6) < 1e-9);
    }

    /// ★ **ONE PATCH RULE FOR EVERY BODY: SIZED BY THE VIEW** (docs/46 row 105). Earth's
    /// patch was sized by its finest grain, three tiles by three — a quarter of the frame
    /// sharp and the far field's one level round it. For any span of view, at any latitude,
    /// on a body of any size: a tile is at most the span and more than half of it, the
    /// patch reaches at least half the span every way from the eye, and two bodies asked
    /// about the same ANGLE of view get the same zoom.
    #[test]
    fn the_patch_is_sized_by_the_view_on_every_body() {
        let (earth, moon) = (6_371_000.0, 1_737_400.0);
        for lat in [0.0f64, 28.6, -43.3, 54.34, 70.0] {
            for k in 0..40 {
                let across_m = 3.0 * 1.37f64.powi(k); // 3 m to 650 km
                for radius in [earth, moon] {
                    let z = zoom_for_view(across_m, lat, radius);
                    if z == MAX_ZOOM || z == 0 {
                        continue;
                    }
                    let tile_m = pixel_ground_m(z, lat, 256) * 256.0 * radius / SCHEME_RADIUS_M;
                    assert!(
                        tile_m <= across_m * (1.0 + 1e-9) && tile_m > 0.5 * across_m,
                        "a {tile_m:.1} m tile for a {across_m:.1} m view at {lat}°"
                    );
                    // From the worst place in its tile, an edge, the eye still has
                    // `VIEW_REACH` whole tiles to that side.
                    assert!(f64::from(VIEW_REACH) * tile_m >= 0.5 * across_m);
                }
                // The same angle of view on two bodies: the same tiles.
                assert_eq!(
                    zoom_for_view(across_m, lat, earth),
                    zoom_for_view(across_m * moon / earth, lat, moon)
                );
            }
        }
    }

    /// The coarsest ring is asked for first, nearest first within each ring.
    #[test]
    fn the_coarse_rings_are_wanted_first() {
        let mut store = TileStore::default();
        store.want_patch(54.34, 158.23, 14, 1);
        let m = store.missing();
        assert_eq!(m.len(), 9 * 6);
        for (k, z) in [4, 6, 8, 10, 12, 14].into_iter().enumerate() {
            assert!(
                m[9 * k..9 * (k + 1)].iter().all(|t| t.z == z),
                "coarsest first: ring {z}"
            );
        }
        assert_eq!(
            m[0],
            tiles_around(54.34, 158.23, 4, 1)[0],
            "nearest first within a ring"
        );
    }
}
