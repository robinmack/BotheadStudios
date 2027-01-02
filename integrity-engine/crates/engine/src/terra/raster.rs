//! docs/43 — equirectangular raster sampling for the Terra surface. The Earth "world" ships three baked rasters
//! (land mask, elevation+bathymetry RGB-packed 16-bit, land-cover biome index — see `tools/bake-earth`). The JS
//! host decodes each PNG to raw RGBA and hands the bytes here; this samples them by (lat, lon). Pure logic
//! (compiles native + wasm), unit-tested. Convention: row 0 = +90°N (north), column 0 = −180°W, lon wraps.

/// A decoded equirectangular raster: `chans` interleaved u8 per texel.
#[derive(Clone)]
pub struct Raster {
    pub w: usize,
    pub h: usize,
    pub chans: usize,
    pub data: Vec<u8>,
}

impl Raster {
    pub fn new(w: usize, h: usize, chans: usize, data: Vec<u8>) -> Result<Raster, String> {
        if w == 0 || h == 0 || chans == 0 || data.len() != w * h * chans {
            return Err(format!(
                "raster {w}x{h}x{chans} needs {} bytes, got {}",
                w * h * chans,
                data.len()
            ));
        }
        Ok(Raster { w, h, chans, data })
    }

    #[inline]
    fn at(&self, x: usize, y: usize, ch: usize) -> u8 {
        self.data[(y * self.w + x) * self.chans + ch]
    }

    /// Every texel's elevation in metres, row-major, as `f32`: what
    /// [`elevation_m_at`](Self::elevation_m_at) interpolates between, for a device.
    pub fn elevations_m(&self, lo: f64, hi: f64) -> Vec<f32> {
        (0..self.w * self.h)
            .map(|i| {
                let (x, y) = (i % self.w, i / self.w);
                let v = ((self.at(x, y, 0) as u32) << 8 | self.at(x, y, 1) as u32) as f64;
                (lo + v / 65535.0 * (hi - lo)) as f32
            })
            .collect()
    }

    /// (lat,lon)° → fractional texel coords: fx in [0,w) (lon wrapped), fy in [0,h) (lat clamped).
    #[inline]
    pub fn coords(&self, lat: f64, lon: f64) -> (f64, f64) {
        let mut u = (lon + 180.0) / 360.0;
        u -= u.floor(); // wrap into [0,1)
        let v = ((90.0 - lat) / 180.0).clamp(0.0, 1.0);
        (u * self.w as f64, v * self.h as f64)
    }

    #[inline]
    fn wrap_x(&self, x: isize) -> usize {
        (((x % self.w as isize) + self.w as isize) % self.w as isize) as usize
    }
    #[inline]
    fn clamp_y(&self, y: isize) -> usize {
        y.clamp(0, self.h as isize - 1) as usize
    }

    /// Nearest-texel channel value — for CATEGORICAL data (land mask, biome index; never interpolate a class).
    fn nearest(&self, lat: f64, lon: f64, ch: usize) -> u8 {
        let (fx, fy) = self.coords(lat, lon);
        let x = self.wrap_x(fx.floor() as isize);
        let y = self.clamp_y(fy.floor() as isize);
        self.at(x, y, ch)
    }

    /// **Where a point falls among the samples**: [`coords`](Self::coords) less half a texel,
    /// so that a whole number is a texel's CENTRE, which is where its sample was measured
    /// (the bake resamples its source onto the grid: `tools/bake-earth/bake.py`). The one
    /// place every interpolating read starts from, on the CPU and for the device's axes
    /// (docs/46 row 118, 2027-01-01: the heights were read with a sample at its texel's
    /// corner, half a texel north-west of the mask and the cover read beside them).
    #[inline]
    pub fn cell_coords(&self, lat: f64, lon: f64) -> (f64, f64) {
        let (fx, fy) = self.coords(lat, lon);
        (fx - 0.5, fy - 0.5)
    }

    /// The 4 samples around a point + bilinear weights (lon-wrapping in x, clamping in y).
    #[inline]
    fn bilin(&self, lat: f64, lon: f64) -> ([usize; 2], [usize; 2], f64, f64) {
        let (fx, fy) = self.cell_coords(lat, lon);
        let (x0, y0) = (fx.floor() as isize, fy.floor() as isize);
        (
            [self.wrap_x(x0), self.wrap_x(x0 + 1)],
            [self.clamp_y(y0), self.clamp_y(y0 + 1)],
            fx - x0 as f64,
            fy - y0 as f64,
        )
    }

    /// Bilinear single-channel value (0..255) — for CONTINUOUS 8-bit data.
    #[allow(dead_code)]
    fn bilinear(&self, lat: f64, lon: f64, ch: usize) -> f64 {
        let (xs, ys, tx, ty) = self.bilin(lat, lon);
        let s = |x: usize, y: usize| self.at(x, y, ch) as f64;
        let top = s(xs[0], ys[0]) * (1.0 - tx) + s(xs[1], ys[0]) * tx;
        let bot = s(xs[0], ys[1]) * (1.0 - tx) + s(xs[1], ys[1]) * tx;
        top * (1.0 - ty) + bot * ty
    }

    /// **The four samples around a point and how much each counts there** (docs/46 row 100):
    /// channel `ch` of the texels whose CENTRES surround it, with bilinear weights that sum to 1.
    /// A categorical raster is a grid of samples, each true at its texel's centre; it says nothing
    /// about where one class stops and the next begins. `nearest` answers that anyway — "exactly
    /// half way" — and draws every texel as a hard-edged square. This is the reconstruction that
    /// claims least: at a centre the sample alone, between centres a mixture in proportion to
    /// nearness.
    pub fn samples_around(&self, lat: f64, lon: f64, ch: usize) -> [(u8, f64); 4] {
        // Texel `i` spans `[i, i + 1)`; its centre is at `i + 0.5`.
        let (cx, cy) = self.cell_coords(lat, lon);
        let (x0, y0) = (cx.floor() as isize, cy.floor() as isize);
        let (tx, ty) = (cx - x0 as f64, cy - y0 as f64);
        let (xa, xb) = (self.wrap_x(x0), self.wrap_x(x0 + 1));
        let (ya, yb) = (self.clamp_y(y0), self.clamp_y(y0 + 1));
        [
            (self.at(xa, ya, ch), (1.0 - tx) * (1.0 - ty)),
            (self.at(xb, ya, ch), tx * (1.0 - ty)),
            (self.at(xa, yb, ch), (1.0 - tx) * ty),
            (self.at(xb, yb, ch), tx * ty),
        ]
    }

    /// `true` where the land mask marks land (channel 0 > 127).
    pub fn land_at(&self, lat: f64, lon: f64) -> bool {
        self.nearest(lat, lon, 0) > 127
    }

    /// The biome index (land-cover channel 0) at (lat,lon) — nearest, no interpolation across classes.
    pub fn biome_at(&self, lat: f64, lon: f64) -> u8 {
        self.nearest(lat, lon, 0)
    }

    /// Elevation (metres) from an RGB-packed 16-bit raster: value = (R<<8 | G)/65535 mapped onto [lo, hi].
    /// Bilinear over the RECONSTRUCTED 16-bit value at the 4 corners (packing bytes can't be lerped directly).
    pub fn elevation_m_at(&self, lat: f64, lon: f64, lo: f64, hi: f64) -> f64 {
        let (xs, ys, tx, ty) = self.bilin(lat, lon);
        let v16 =
            |x: usize, y: usize| ((self.at(x, y, 0) as u32) << 8 | self.at(x, y, 1) as u32) as f64;
        let top = v16(xs[0], ys[0]) * (1.0 - tx) + v16(xs[1], ys[0]) * tx;
        let bot = v16(xs[0], ys[1]) * (1.0 - tx) + v16(xs[1], ys[1]) * tx;
        let v = (top * (1.0 - ty) + bot * ty) / 65535.0;
        lo + v * (hi - lo)
    }

    /// The ground arc (m) ONE TEXEL of this equirectangular raster spans on a body of radius
    /// `radius_m` — the coarser of its two axes (360°/w of equator by 180°/h of meridian), because
    /// the hand-off cares about where the data runs out, not where it is still fine. This is the
    /// raster's own resolution as a length, the number the close-range hand-off altitude derives
    /// from (`terra::ground_cap::handoff_alt_m`).
    pub fn texel_arc_m(&self, radius_m: f64) -> f64 {
        let circumference = std::f64::consts::TAU * radius_m;
        (circumference / self.w as f64).max(0.5 * circumference / self.h as f64)
    }

    /// Fraction of texels marked land — a bake sanity check (real Earth ≈ 0.29).
    pub fn land_fraction(&self) -> f64 {
        let n = self.w * self.h;
        if n == 0 {
            return 0.0;
        }
        let land = (0..n).filter(|&i| self.data[i * self.chans] > 127).count();
        land as f64 / n as f64
    }
}

/// **The rasters the engine actually SHIPS, decoded natively** (test-only).
///
/// A test that wants to know what the surface does has two choices: invent a raster, or read the one the
/// scene draws. Inventing one answers a question about the test. This module exists so the harder and more
/// useful question — *what does the real Earth do* — can be asked in-suite, and so a measurement of it is
/// re-run on every commit instead of living in a note that says it was true once.
///
/// **The engine has no PNG decoder at runtime and does not need one.** In the browser, `web/src/terra.ts`
/// decodes each raster (ImageBitmap → OffscreenCanvas → `getImageData`) and hands `load_world` raw **RGBA**
/// bytes, which it wraps with `Raster::new(w, h, 4, …)`. So `png` is a DEV-dependency and this module is
/// `#[cfg(test)]`: nothing here is compiled into `--lib`, which is what the wasm gate and `wasm-pack` build.
///
/// Everything is widened to RGBA for the same reason — the bytes a test sees must be the bytes the engine
/// sees at runtime, or the measurement is of a different raster than the one that ships.
#[cfg(test)]
pub(crate) mod shipped {
    /// **The raster as metres is what `elevation_m_at` reads at a texel** (docs/74 §10):
    /// a device interpolating these is interpolating the same numbers.
    #[test]
    fn the_raster_as_metres_is_its_own_reading_at_each_texel() {
        let (w, h) = (4usize, 3usize);
        let mut data = Vec::new();
        for i in 0..w * h {
            let v = (i * 5003 + 77) as u16;
            data.extend_from_slice(&[(v >> 8) as u8, v as u8, 0, 255]);
        }
        let r = super::Raster::new(w, h, 4, data).expect("a raster");
        let (lo, hi) = (-11_000.0, 9_000.0);
        let metres = r.elevations_m(lo, hi);
        assert_eq!(metres.len(), w * h);
        for y in 0..h {
            for x in 0..w {
                // At a texel's centre, where its sample was measured.
                let lat = 90.0 - (y as f64 + 0.5) / h as f64 * 180.0;
                let lon = (x as f64 + 0.5) / w as f64 * 360.0 - 180.0;
                let (cx, cy) = r.cell_coords(lat, lon);
                assert!((cx - x as f64).abs() < 1e-9 && (cy - y as f64).abs() < 1e-9);
                let read = r.elevation_m_at(lat, lon, lo, hi);
                assert!(
                    (metres[y * w + x] - read as f32).abs() < 0.01,
                    "texel {x},{y}: {} against {read}",
                    metres[y * w + x]
                );
            }
        }
    }

    use super::Raster;

    /// ★ **MEASURED DATA SITS WHERE IT WAS MEASURED, WHICHEVER READ IS ASKED** (docs/46 row
    /// 118; asked for by the Claude on Robin's Mac, 2027-01-01). A sample of a shipped raster
    /// is its texel's centre: the bake resamples the source onto the grid, heights, land mask
    /// and cover alike. One lone spike and one step edge, written into a height raster, a mask
    /// and a cover at one texel and one column: each read must put the spike at that texel's
    /// centre and the edge on the line between the two columns, to a fiftieth of a texel
    /// (the scan steps a hundredth). The heights were read with a sample at its texel's
    /// corner, half a texel north-west of the mask and the cover read beside them; found
    /// when a gate's plane stood a kilometre from where it was written.
    #[test]
    fn a_sample_is_read_where_it_was_measured_by_heights_mask_and_cover() {
        const W: usize = 64;
        const H: usize = 32;
        const STEP: f64 = 0.01;
        const BOUND: f64 = 0.02;
        let (lo, hi) = (-11_000.0, 9_000.0);
        let (xs, ys, xe) = (40usize, 11usize, 20usize);
        // The three rasters: channel 0 (and 1, for heights) high at the spike and from the
        // edge's column eastward in the southern rows, low elsewhere.
        let marked =
            |x: usize, y: usize| (x == xs && y == ys) || (x >= xe && x < xe + 8 && y >= 20);
        let make = |high: [u8; 2], low: [u8; 2]| {
            let mut data = Vec::new();
            for y in 0..H {
                for x in 0..W {
                    let v = if marked(x, y) { high } else { low };
                    data.extend_from_slice(&[v[0], v[1], 0, 255]);
                }
            }
            Raster::new(W, H, 4, data).expect("a raster")
        };
        let heights = make([200, 0], [100, 0]);
        let mask = make([255, 0], [0, 0]);
        let cover = make([7, 0], [2, 0]);
        let lon_of = |t: f64| t / W as f64 * 360.0 - 180.0;
        let lat_of = |t: f64| 90.0 - t / H as f64 * 180.0;
        let of_cover = |lat: f64, lon: f64| -> f64 {
            cover
                .samples_around(lat, lon, 0)
                .iter()
                .filter(|(v, _)| *v == 7)
                .map(|(_, w)| w)
                .sum()
        };
        // What each read says at a place, as "how much of the mark is here" (0 to 1).
        type Read<'a> = (&'a str, Box<dyn Fn(f64, f64) -> f64 + 'a>);
        let reads: Vec<Read> = vec![
            (
                "heights",
                Box::new(|lat, lon| heights.elevation_m_at(lat, lon, lo, hi)),
            ),
            (
                "land mask",
                Box::new(|lat, lon| f64::from(u8::from(mask.land_at(lat, lon)))),
            ),
            ("cover", Box::new(of_cover)),
        ];
        let mut off = Vec::new();
        for (name, read) in &reads {
            // The spike: the middle of where the read is over half its own peak, along the
            // row and along the column through the texel's centre.
            let mid_of = |along_lon: bool| {
                let centre = if along_lon { xs } else { ys } as f64 + 0.5;
                let at = |t: f64| {
                    if along_lon {
                        read(lat_of(ys as f64 + 0.5), lon_of(t))
                    } else {
                        read(lat_of(t), lon_of(xs as f64 + 0.5))
                    }
                };
                let n = (4.0 / STEP) as usize;
                let vals: Vec<(f64, f64)> = (0..=n)
                    .map(|k| {
                        let t = centre - 2.0 + k as f64 * STEP;
                        (t, at(t))
                    })
                    .collect();
                let (least, most) = vals.iter().fold((f64::MAX, f64::MIN), |(a, b), (_, v)| {
                    (a.min(*v), b.max(*v))
                });
                let over: Vec<f64> = vals
                    .iter()
                    .filter(|(_, v)| *v > (least + most) / 2.0)
                    .map(|(t, _)| *t)
                    .collect();
                let mid = (over[0] + over[over.len() - 1]) / 2.0;
                mid - centre
            };
            // The edge: where the read first passes half way, scanning east along a row
            // well inside the marked rows.
            let edge = {
                let row = lat_of(25.5);
                let (west, east) = (
                    read(row, lon_of(xe as f64 - 3.0)),
                    read(row, lon_of(xe as f64 + 3.0)),
                );
                let n = (4.0 / STEP) as usize;
                let first = (0..=n)
                    .map(|k| xe as f64 - 2.0 + k as f64 * STEP)
                    .find(|&t| read(row, lon_of(t)) >= (west + east) / 2.0)
                    .expect("the edge is passed");
                first - xe as f64
            };
            let (east, south) = (mid_of(true), mid_of(false));
            println!(
                "WHERE A SAMPLE IS READ, {name}: the spike {east:+.3} texels east and {south:+.3} south of its texel's centre; the edge {edge:+.3} texels east of the line between its columns"
            );
            off.push((*name, east.abs().max(south.abs()).max(edge.abs())));
        }
        for (name, worst) in off {
            assert!(
                worst <= BOUND,
                "the {name} are read {worst:.3} of a texel from where they were written (bound {BOUND})"
            );
        }
    }
    use std::path::PathBuf;

    /// `web/public` + a body definition's asset URL. The URLs in `assets/bodies/*.json` are absolute web
    /// paths (`/bodies/earth/elevation.png`) because they are fetched by the browser; on disk they are
    /// served from `web/public`, so that is the one mapping this module needs to know.
    fn web_public(url: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../web/public")
            .join(url.trim_start_matches('/'))
    }

    /// A PNG on disk → a [`Raster`] holding RGBA, exactly as the browser would deliver it.
    ///
    /// `EXPAND` normalises the awkward encodings up front (palette → RGB, sub-byte grey → 8-bit, `tRNS` →
    /// alpha), which is what `getImageData` also gives you, so an indexed land-cover PNG and a truecolour
    /// elevation PNG arrive in the same shape.
    pub fn decode_png(path: &std::path::Path) -> Result<Raster, String> {
        let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder
            .read_info()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader
            .next_frame(&mut buf)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        // 16-bit samples would arrive big-endian and two bytes wide, which is a different raster from the
        // one the engine reads. Refuse rather than silently reinterpret (the shipped set is all 8-bit;
        // elevation packs 16 bits as R<<8|G, which is 8-bit channels carrying a 16-bit number).
        if info.bit_depth != png::BitDepth::Eight {
            return Err(format!(
                "{}: expected 8-bit, got {:?}",
                path.display(),
                info.bit_depth
            ));
        }
        let src_chans = match info.color_type {
            png::ColorType::Grayscale => 1,
            png::ColorType::GrayscaleAlpha => 2,
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            other => {
                return Err(format!(
                    "{}: unexpected colour type {other:?}",
                    path.display()
                ))
            }
        };
        let (w, h) = (info.width as usize, info.height as usize);
        // Widen to RGBA — the browser's own delivery shape.
        let mut rgba = vec![255u8; w * h * 4];
        for i in 0..w * h {
            let s = &buf[i * src_chans..i * src_chans + src_chans];
            let px = &mut rgba[i * 4..i * 4 + 4];
            match src_chans {
                1 => px[..3].copy_from_slice(&[s[0], s[0], s[0]]),
                2 => {
                    px[..3].copy_from_slice(&[s[0], s[0], s[0]]);
                    px[3] = s[1];
                }
                3 => px[..3].copy_from_slice(s),
                _ => px.copy_from_slice(s),
            }
        }
        Raster::new(w, h, 4, rgba)
    }

    /// The shipped elevation raster **and the range it decodes to**, both read from
    /// `assets/bodies/earth.json` through the engine's own `world_def::Surface` — so a test cannot drift
    /// from the definition the scene loads, and cannot quietly hardcode a range that changes.
    pub fn earth_elevation() -> (Raster, [f64; 2]) {
        let def = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/bodies/earth.json");
        let json =
            std::fs::read_to_string(&def).unwrap_or_else(|e| panic!("{}: {e}", def.display()));
        let body: crate::terra::world_def::World = serde_json::from_str(&json)
            .expect("assets/bodies/earth.json parses as a body definition");
        let surface = body
            .surface
            .expect("Earth's definition carries a surface block");
        let url = surface
            .elevation_url
            .expect("Earth's surface names an elevation raster");
        let range = surface
            .elevation_range_m
            .expect("Earth's surface declares the range its elevation raster decodes to");
        (
            decode_png(&web_public(&url)).expect("the shipped elevation raster decodes"),
            range,
        )
    }

    /// The shipped land mask. Needed alongside the elevation whenever a measurement must not mix land
    /// with sea floor: they are different surfaces with different statistics, and the coastline between
    /// them is a kilometres-tall step that would dominate any roughness measured across it.
    pub fn earth_landmask() -> Raster {
        let def = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/bodies/earth.json");
        let json =
            std::fs::read_to_string(&def).unwrap_or_else(|e| panic!("{}: {e}", def.display()));
        let body: crate::terra::world_def::World = serde_json::from_str(&json)
            .expect("assets/bodies/earth.json parses as a body definition");
        let url = body
            .surface
            .and_then(|s| s.landmask_url)
            .expect("Earth's surface names a land mask");
        decode_png(&web_public(&url)).expect("the shipped land mask decodes")
    }

    /// The shipped land-cover raster **and the biome-index → material-id map that decodes it**, both
    /// from the body definition — so a test reads the classes the scene reads, and cannot invent a
    /// vocabulary of its own.
    ///
    /// ★ Read `web/public/bodies/earth/SOURCES.txt` before drawing a conclusion from this raster. It is
    /// **DERIVED, not measured**: latitude bands plus elevation plus a coast test
    /// (`tools/bake-earth/bake.py::bake_landcover`), with real MODIS MCD12Q1 recorded as the follow-up.
    /// The elevation and land mask beside it ARE measured, so it is easy to assume this one is too.
    pub fn earth_landcover() -> (
        Raster,
        std::collections::BTreeMap<String, Vec<(String, f32)>>,
    ) {
        let def = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/bodies/earth.json");
        let json =
            std::fs::read_to_string(&def).unwrap_or_else(|e| panic!("{}: {e}", def.display()));
        let body: crate::terra::world_def::World = serde_json::from_str(&json)
            .expect("assets/bodies/earth.json parses as a body definition");
        let surface = body
            .surface
            .expect("Earth's definition carries a surface block");
        let url = surface
            .landcover_url
            .expect("Earth's surface names a land-cover raster");
        (
            decode_png(&web_public(&url)).expect("the shipped land-cover raster decodes"),
            surface.biomes.into_iter().collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The native decoder must hand back what the BROWSER hands the engine, or every measurement taken
    /// through it is about a different raster than the one that ships: RGBA, the declared dimensions, and
    /// an elevation range that brackets real Earth rather than whatever a default would have supplied.
    #[test]
    fn the_shipped_earth_raster_decodes_the_way_the_browser_delivers_it() {
        let (elev, range) = super::shipped::earth_elevation();
        assert_eq!(elev.chans, 4, "the browser delivers RGBA; so must we");
        assert_eq!(
            (elev.w, elev.h),
            (2048, 1024),
            "the shipped equirectangular raster"
        );
        assert_eq!(elev.data.len(), elev.w * elev.h * 4);
        assert_eq!(
            range,
            [-11_000.0, 9_000.0],
            "read from the body definition, not assumed"
        );
        // It decodes to a real Earth. These are the DATA's own values, not the world's — a 19.5 km texel
        // averages Everest's 8,848 m down to ~5,500 — so they check that the decode is right way up and
        // correctly packed, never that the raster is accurate.
        //
        // ★ This raster is elevation AND BATHYMETRY: the sea floor, not the sea surface. Open ocean is
        // therefore several km NEGATIVE, which is the thing to know before asserting anything about it.
        let at = |lat, lon| elev.elevation_m_at(lat, lon, range[0], range[1]);
        assert!(
            at(27.99, 86.93) > 4_000.0,
            "Everest region is high: {}",
            at(27.99, 86.93)
        );
        assert!(
            at(11.35, 142.2) < -8_000.0,
            "the Mariana Trench is deep: {}",
            at(11.35, 142.2)
        );
        assert!(
            (-6_000.0..-3_000.0).contains(&at(0.0, -140.0)),
            "the open Pacific is abyssal plain: {}",
            at(0.0, -140.0)
        );
        assert!(
            (0.0..1_000.0).contains(&at(0.0, -60.0)),
            "the Amazon basin is low land"
        );
        // Right way up: the raster's row 0 is +90°N. If it were flipped, Antarctica's ice sheet (high)
        // and the Arctic ocean (below sea level) would swap.
        assert!(at(-85.0, 0.0) > 1_000.0, "Antarctica is a high ice sheet");
        assert!(at(85.0, 0.0) < 0.0, "the Arctic is ocean");
    }

    /// A 4×2 single-channel raster; corners let us pin the (lat,lon)→texel mapping.
    fn grid4x2() -> Raster {
        // rows: y0 = north (+90..0), y1 = south (0..−90); cols span −180..+180 in 4 columns of 90° each.
        // value = col index * 10 + row index, so each texel is identifiable.
        let mut d = Vec::new();
        for y in 0..2 {
            for x in 0..4 {
                d.push((x as u8) * 10 + y as u8);
            }
        }
        Raster::new(4, 2, 1, d).unwrap()
    }

    #[test]
    fn nearest_maps_lat_lon_to_the_right_texel() {
        let r = grid4x2();
        // lon −180 → col 0; north (lat > 0) → row 0 → value 0.
        assert_eq!(r.nearest(45.0, -179.9, 0), 0);
        // lon just under +180 → col 3; south (lat < 0) → row 1 → value 31.
        assert_eq!(r.nearest(-45.0, 179.9, 0), 31);
        // lon 0 → the boundary at col 2 (−180..+180 over 4 cols: col 2 starts at 0°).
        assert_eq!(r.nearest(10.0, 1.0, 0), 20);
    }

    /// ★ A categorical raster read as SAMPLES (docs/46 row 100): at a texel's centre the sample
    /// alone; half way to the next centre, half of each; and always weights that sum to one.
    #[test]
    fn the_samples_around_a_point_are_weighted_by_nearness() {
        let r = grid4x2();
        // Texel (col 1, row 0) spans lon −90..0, lat 0..90: its centre is (45, −45).
        let at_centre = r.samples_around(45.0, -45.0, 0);
        let own = r.nearest(45.0, -45.0, 0);
        for (v, w) in at_centre {
            assert!(
                w == 0.0 || (v == own && (w - 1.0).abs() < 1e-12),
                "{at_centre:?}"
            );
        }
        // Half way east to the next centre, (45, +45): half of each of the two.
        let between = r.samples_around(45.0, 0.0, 0);
        let east = r.nearest(45.0, 45.0, 0);
        let (mut w_own, mut w_east) = (0.0, 0.0);
        for (v, w) in between {
            if v == own {
                w_own += w;
            } else if v == east {
                w_east += w;
            } else {
                assert_eq!(w, 0.0, "{between:?}");
            }
        }
        assert!(
            (w_own - 0.5).abs() < 1e-12 && (w_east - 0.5).abs() < 1e-12,
            "{between:?}"
        );
        // Anywhere, the weights are a partition; across the date line the neighbour wraps.
        for (lat, lon) in [(10.0, 1.0), (-80.0, 179.9), (89.9, -179.9), (0.0, 0.0)] {
            let sum: f64 = r.samples_around(lat, lon, 0).iter().map(|s| s.1).sum();
            assert!((sum - 1.0).abs() < 1e-12, "{lat},{lon}: {sum}");
        }
    }

    #[test]
    fn longitude_wraps_at_the_seam() {
        let r = grid4x2();
        // +185° wraps to −175° → col 0 (same as −179.9).
        assert_eq!(r.nearest(45.0, 185.0, 0), r.nearest(45.0, -175.0, 0));
        // −180 and +180 land on the same wrapped column.
        assert_eq!(r.nearest(0.0, -180.0, 0), r.nearest(0.0, 180.0, 0));
    }

    #[test]
    fn land_mask_and_fraction() {
        // 2×1 raster: left texel land (255), right ocean (0) → land fraction 0.5.
        let r = Raster::new(2, 1, 1, vec![255, 0]).unwrap();
        assert!(r.land_at(0.0, -90.0)); // lon −90 → col 0 = land
        assert!(!r.land_at(0.0, 90.0)); // lon +90 → col 1 = ocean
        assert!((r.land_fraction() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn texel_arc_is_the_coarser_axis_of_the_raster() {
        // The shipped Earth rasters are 2048×1024 over a 6.371e6 m sphere: one texel spans
        // 2πR/2048 = πR/1024 ≈ 19.5 km on the ground — both axes equal for the 2:1 aspect.
        let r = 6.371e6;
        let sq = Raster::new(2048, 1024, 1, vec![0; 2048 * 1024]).unwrap();
        let t = sq.texel_arc_m(r);
        assert!(
            (t - std::f64::consts::TAU * r / 2048.0).abs() < 1e-9,
            "2:1 raster: both axes agree, got {t}"
        );
        assert!(
            (19_000.0..20_000.0).contains(&t),
            "the shipped raster's texel is ~19.5 km, got {t}"
        );
        // A raster with a squashed vertical axis is limited by IT: the coarser axis is the answer.
        let squat = Raster::new(2048, 512, 1, vec![0; 2048 * 512]).unwrap();
        assert!(
            (squat.texel_arc_m(r) - 2.0 * t).abs() < 1e-6,
            "half the rows, twice the texel"
        );
        // Resolution is a property of the raster ON a body: twice the radius, twice the arc.
        assert!((sq.texel_arc_m(2.0 * r) - 2.0 * t).abs() < 1e-6);
    }

    #[test]
    fn elevation_decodes_and_interpolates() {
        // 2×1 RGB raster. Left texel packs 0 (→ lo), right packs 65535 (→ hi). Range [−11000, 9000].
        let (lo, hi) = (-11000.0, 9000.0);
        let data = vec![
            0, 0, 0, // left: (0<<8|0)=0
            255, 255, 0, // right: (255<<8|255)=65535
        ];
        let r = Raster::new(2, 1, 3, data).unwrap();
        // A sample is its texel's centre: lon −90 is column 0's → lo; lon +90 is column 1's → hi.
        assert!((r.elevation_m_at(0.0, -90.0, lo, hi) - lo).abs() < 1.0);
        assert!((r.elevation_m_at(0.0, 90.0, lo, hi) - hi).abs() < 1.0);
        // lon 0 is the line between the two columns → ~mid range (bilinear).
        let mid = r.elevation_m_at(0.0, 0.0, lo, hi);
        assert!(
            mid > lo + 0.4 * (hi - lo) && mid < lo + 0.6 * (hi - lo),
            "mid was {mid}"
        );
    }
}
