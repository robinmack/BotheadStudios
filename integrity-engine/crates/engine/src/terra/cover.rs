//! **What covers a body's surface, as a pyramid of fractions** (docs/73 §8 rule 1, §8.8).
//!
//! A surface is a field of material fractions. This is that field as measured data: a global
//! grid in which every texel says how much of its ground has been mapped at all, and of the
//! mapped ground what share each of a list of named channels covers. The channels are names
//! and nothing more here; the body's definition says which mixture of materials each one is.
//! Nothing in this file knows which body it is or what any channel means.
//!
//! It is written as tiles of a pyramid on the same grid, tile and naming rules as the body's
//! heights ([`super::heights`]), and asked for by the same rule ([`tiles_needed`]): a level is
//! held out to where its texel is a pixel across. Each level is the integral of the one below
//! ([`Sums::reduce`]), and between samples the AREAS are interpolated, so the answer over a
//! footprint is the share of that footprint each channel covers.
//!
//! No level is held whole: where no cover has arrived the caller falls back on what it had
//! before, and [`Fractions::say`] says how much the cover has to say at the point.

use super::heights::{
    tiles_needed, tiles_of, Grid, LevelInfo, Store as HeightStore, TileKey, EDGE_FADE_TEXELS, TILE,
    TILE_SPAN,
};

/// The most channels a pyramid may carry.
pub const MAX_CHANNELS: usize = 24;

/// **One level as sums** — the form a level is reduced in. For every texel: how many of the
/// source's samples under it were mapped, and for each channel the sum over those samples of
/// the channel's share, in the source's own unit (`unit` means "wholly this").
#[derive(Clone, Debug, PartialEq)]
pub struct Sums {
    pub grid: Grid,
    pub channels: usize,
    /// How many source samples lie under one texel.
    pub full: u32,
    /// What a source sample that is wholly one channel says (100 for per cent).
    pub unit: u32,
    /// Mapped samples under each texel, row-major.
    pub mapped: Vec<u32>,
    /// For each channel in turn, each texel's sum, row-major.
    pub area: Vec<u32>,
}

impl Sums {
    /// A level with nothing mapped.
    pub fn empty(grid: Grid, channels: usize, full: u32, unit: u32) -> Sums {
        let n = grid.w as usize * grid.h as usize;
        Sums {
            grid,
            channels,
            full,
            unit,
            mapped: vec![0; n],
            area: vec![0; n * channels],
        }
    }

    /// **The level above: every texel the sum of its four.** Sums of areas and counts add, so
    /// a level made this way is exactly the integral of the one below it.
    pub fn reduce(&self) -> Option<Sums> {
        self.reduce_by(2)
    }

    /// **A level `k` times coarser each way: every texel the sum of its `k × k`.** For a grid
    /// that no longer halves (one with an odd side) and still divides by `k`.
    pub fn reduce_by(&self, k: u32) -> Option<Sums> {
        if k < 2 || self.grid.w % k != 0 || self.grid.h % k != 0 {
            return None;
        }
        let grid = Grid {
            w: self.grid.w / k,
            h: self.grid.h / k,
            ..self.grid
        };
        let (w, fw, k) = (grid.w as usize, self.grid.w as usize, k as usize);
        let n = w * grid.h as usize;
        let sum = |plane: &[u32], out: &mut [u32]| {
            for y in 0..grid.h as usize {
                for dy in 0..k {
                    let row = &plane[(k * y + dy) * fw..(k * y + dy + 1) * fw];
                    for x in 0..w {
                        out[y * w + x] += row[k * x..k * x + k].iter().sum::<u32>();
                    }
                }
            }
        };
        let mut out = Sums::empty(grid, self.channels, self.full * (k * k) as u32, self.unit);
        sum(&self.mapped, &mut out.mapped);
        let fine = self.grid.w as usize * self.grid.h as usize;
        for c in 0..self.channels {
            sum(
                &self.area[c * fine..(c + 1) * fine],
                &mut out.area[c * n..(c + 1) * n],
            );
        }
        Some(out)
    }

    /// One texel as it is written: the mapped share of the texel, and channel `c`'s share of
    /// the mapped ground, each as 0–255.
    fn codes(&self, x: u32, y: u32, out: &mut [u8]) {
        let n = self.grid.w as usize * self.grid.h as usize;
        let i = y as usize * self.grid.w as usize + x as usize;
        let m = u64::from(self.mapped[i]);
        out[0] = ((m * 255 + u64::from(self.full) / 2) / u64::from(self.full)).min(255) as u8;
        let whole = m * u64::from(self.unit);
        for c in 0..self.channels {
            out[1 + c] = if whole == 0 {
                0
            } else {
                ((u64::from(self.area[c * n + i]) * 255 + whole / 2) / whole).min(255) as u8
            };
        }
    }

    /// Whether any texel of tile `(tx, ty)`'s own 256 × 256 is mapped. A tile with none is not
    /// written; the manifest says so and a reader takes it as known to be unmapped.
    pub fn tile_is_mapped(&self, tx: u32, ty: u32) -> bool {
        let g = &self.grid;
        (ty * TILE..((ty + 1) * TILE).min(g.h)).any(|y| {
            let row = y as usize * g.w as usize;
            (tx * TILE..((tx + 1) * TILE).min(g.w)).any(|x| self.mapped[row + x as usize] > 0)
        })
    }

    /// **Tile `(tx, ty)` as bytes**: `channels + 1` planes one under another, each
    /// [`TILE_SPAN`] square: the mapped share, then each channel's share of the mapped
    /// ground. A plane is laid out as a height tile is: row 0 is the row north of the tile,
    /// the last column the column east of it round the seam, texels past the grid repeat the
    /// last one. So a reader interpolates across a tile's edge without a second tile.
    pub fn tile_planes(&self, tx: u32, ty: u32) -> Vec<u8> {
        let g = &self.grid;
        let span = TILE_SPAN as usize;
        let planes = self.channels + 1;
        let mut out = vec![0u8; span * span * planes];
        let mut codes = vec![0u8; planes];
        for r in 0..TILE_SPAN {
            let y = ((ty * TILE + r) as i64 - 1).clamp(0, g.h as i64 - 1) as u32;
            for c in 0..TILE_SPAN {
                let x = (tx * TILE + c) % g.w;
                self.codes(x, y, &mut codes);
                for (p, code) in codes.iter().enumerate() {
                    out[p * span * span + r as usize * span + c as usize] = *code;
                }
            }
        }
        out
    }
}

/// One level of a written cover pyramid.
#[derive(Clone, Debug, PartialEq)]
pub struct CoverLevel {
    pub info: LevelInfo,
    /// Which tiles were written, row-major; the rest are wholly unmapped.
    pub present: Vec<bool>,
}

/// **What a written cover pyramid says about itself** (`manifest.json` beside the tiles).
#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    /// The channels' names, in the order of the planes after the first.
    pub channels: Vec<String>,
    /// The levels written, finest first.
    pub levels: Vec<CoverLevel>,
}

impl Manifest {
    /// The manifest's own fields as JSON; a baker adds what it knows of the source beside
    /// them. Written here so the writer and [`Manifest::parse`] are one text.
    pub fn to_json(&self) -> serde_json::Value {
        let grid = self.levels[0].info.grid;
        serde_json::json!({
            "datum_radius_m": grid.radius_m,
            "west_deg": grid.west_deg,
            "tile": {"texels": TILE, "written": TILE_SPAN},
            "planes": "one under another in each tile: the share of the texel that is mapped, \
                       then each channel's share of the mapped ground; 0-255",
            "channels": self.channels,
            "levels": self.levels.iter().map(|l| {
                let (across, down) = tiles_of(&l.info.grid);
                serde_json::json!({
                    "level": l.info.level,
                    "width": l.info.grid.w,
                    "height": l.info.grid.h,
                    "tiles_across": across,
                    "tiles_down": down,
                    "present": l.present.iter().map(|p| if *p { '1' } else { '0' }).collect::<String>(),
                })
            }).collect::<Vec<_>>(),
        })
    }

    pub fn parse(json: &str) -> Result<Manifest, String> {
        let v: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let num = |v: &serde_json::Value, k: &str| {
            v.get(k)
                .and_then(|x| x.as_f64())
                .ok_or(format!("cover manifest: no number `{k}`"))
        };
        let radius_m = num(&v, "datum_radius_m")?;
        let west_deg = num(&v, "west_deg")?;
        let tile = v.get("tile").ok_or("cover manifest: no `tile`")?;
        if num(tile, "texels")? as u32 != TILE || num(tile, "written")? as u32 != TILE_SPAN {
            return Err("cover manifest: a tile size this build does not read".into());
        }
        let channels: Vec<String> = v
            .get("channels")
            .and_then(|x| x.as_array())
            .ok_or("cover manifest: no `channels`")?
            .iter()
            .filter_map(|c| c.as_str().map(str::to_owned))
            .collect();
        if channels.is_empty() || channels.len() > MAX_CHANNELS {
            return Err(format!(
                "cover manifest: {} channels, and this build reads 1 to {MAX_CHANNELS}",
                channels.len()
            ));
        }
        let mut levels = Vec::new();
        for l in v
            .get("levels")
            .and_then(|x| x.as_array())
            .ok_or("cover manifest: no `levels`")?
        {
            let info = LevelInfo {
                held: None,
                level: num(l, "level")? as i32,
                grid: Grid {
                    w: num(l, "width")? as u32,
                    h: num(l, "height")? as u32,
                    west_deg,
                    radius_m,
                },
            };
            let (across, down) = tiles_of(&info.grid);
            let present: Vec<bool> = l
                .get("present")
                .and_then(|x| x.as_str())
                .ok_or("cover manifest: a level without `present`")?
                .bytes()
                .map(|b| b == b'1')
                .collect();
            if present.len() != (across * down) as usize {
                return Err("cover manifest: `present` is not one mark a tile".into());
            }
            levels.push(CoverLevel { info, present });
        }
        if levels.is_empty() || !(radius_m > 0.0) {
            return Err("cover manifest: nothing to read".into());
        }
        levels.sort_by_key(|l| l.info.level);
        Ok(Manifest { channels, levels })
    }
}

struct Held {
    /// `channels + 1` planes of [`TILE_SPAN`]², as written.
    planes: Vec<u8>,
    /// Whether the tiles north, east, south and west are held or known to be unmapped.
    beside: [bool; 4],
}

/// **What covers the ground at a point.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fractions {
    /// How much the cover has to say here, 0 to 1: less than 1 toward an edge with nothing
    /// held beyond it and where the footprint is wider than the coarsest level's texel.
    pub say: f64,
    /// The share of the footprint that is mapped.
    pub mapped: f64,
    /// The share of the footprint each channel covers (`mapped` times its share of the mapped
    /// ground); the first `n` are meaningful.
    pub area: [f32; MAX_CHANNELS],
    pub n: usize,
}

impl Fractions {
    /// **The colour of this cover laid over the colour that was there before it.**
    ///
    /// `of_channel` gives a channel's colour, or `None` for a channel the body's definition
    /// says nothing about. Each channel with a colour takes its share of the footprint; the
    /// rest of the footprint (unmapped ground, and channels with no colour) keeps `before`;
    /// and the whole is taken by how much the cover has to say here. The colour of a mixture
    /// is the area-weighted mean of its parts, so this is the colour of the interpolated
    /// mixture and no second rule.
    ///
    /// A survey's layers are measured one by one and may claim more than the whole of a
    /// texel between them (4% of wholly mapped Copernicus texels by more than 0.03). Then
    /// each is taken in proportion: DECLARED (docs/46 row 111), the survey does not say
    /// which layer over-counts.
    pub fn over(
        &self,
        before: [f32; 3],
        mut of_channel: impl FnMut(usize) -> Option<[f32; 3]>,
    ) -> [f32; 3] {
        if self.say <= 0.0 {
            return before;
        }
        let (mut acc, mut total) = ([0.0f32; 3], 0.0f32);
        for c in 0..self.n {
            let a = self.area[c];
            if a <= 0.0 {
                continue;
            }
            let Some(col) = of_channel(c) else {
                continue;
            };
            total += a;
            for k in 0..3 {
                acc[k] += a * col[k];
            }
        }
        if total <= 0.0 {
            return before;
        }
        let scale = if total > 1.0 { 1.0 / total } else { 1.0 };
        let (covered, say) = (total * scale, self.say as f32);
        let mut out = before;
        for k in 0..3 {
            let laid = acc[k] * scale + (1.0 - covered) * before[k];
            out[k] = before[k] + say * (laid - before[k]);
        }
        out
    }
}

/// **The cover tiles that have arrived**, and which to ask for next. The host fetches; this
/// decides.
pub struct Store {
    pub manifest: Manifest,
    infos: Vec<LevelInfo>,
    /// Each level's texel, metres north to south (worked out once, not at every reading).
    texels: Vec<f64>,
    tiles: std::collections::HashMap<TileKey, Held>,
    generation: u64,
    /// Whether the coarsest level is asked for whole, from anywhere.
    hold_whole: bool,
    /// How many level readings have been made (a test's count of the work).
    #[cfg(test)]
    level_reads: std::sync::atomic::AtomicU64,
}

impl Store {
    /// `whole_max_tiles`: the coarsest level is held whole, from anywhere, when it was
    /// written as no more tiles than this; then there is an answer everywhere it is mapped
    /// for a footprint as wide as its texel. A pyramid whose coarsest level is larger is
    /// held near the eye only.
    pub fn new(manifest: Manifest, whole_max_tiles: usize) -> Store {
        let hold_whole = manifest
            .levels
            .last()
            .is_some_and(|l| l.present.iter().filter(|p| **p).count() <= whole_max_tiles);
        Store {
            infos: manifest.levels.iter().map(|l| l.info).collect(),
            texels: manifest
                .levels
                .iter()
                .map(|l| l.info.grid.texel_m(l.info.grid.h / 2)[1])
                .collect(),
            manifest,
            tiles: Default::default(),
            generation: 0,
            hold_whole,
            #[cfg(test)]
            level_reads: Default::default(),
        }
    }

    /// The grid of the level held whole (the coarsest), `(width, height)`; `None` where the
    /// store holds no level whole.
    pub fn whole_grid(&self) -> Option<(u32, u32)> {
        let l = self.manifest.levels.last().filter(|_| self.hold_whole)?;
        Some((l.info.grid.w, l.info.grid.h))
    }

    /// Whether the coarsest level is held whole: every tile of it that was written.
    pub fn covers_the_body(&self) -> bool {
        let Some(l) = self.manifest.levels.last().filter(|_| self.hold_whole) else {
            return false;
        };
        let (across, _) = tiles_of(&l.info.grid);
        l.present.iter().enumerate().all(|(i, p)| {
            !p || self.tiles.contains_key(&TileKey {
                level: l.info.level,
                row: i as u32 / across,
                col: i as u32 % across,
            })
        })
    }

    /// Which levels hold a tile over a point, a bit a level (the coarsest level bit 0 of
    /// its index): what changes when a finer tile lands under a place, or is let go.
    pub fn held_over(&self, lat: f64, lon: f64) -> u64 {
        let mut held = 0u64;
        for (k, info) in self.infos.iter().enumerate().take(64) {
            let (row, col, ..) = HeightStore::cell(&info.grid, lat, lon);
            if self.tiles.contains_key(&TileKey {
                level: info.level,
                row,
                col,
            }) {
                held |= 1 << k;
            }
        }
        held
    }

    /// Whether any of `needed` that lies over a point is not held: a finer answer for that
    /// place has been asked for and has not come.
    pub fn awaited_over(&self, lat: f64, lon: f64, needed: &[TileKey]) -> Vec<TileKey> {
        needed
            .iter()
            .filter(|k| !self.tiles.contains_key(k) && self.present(**k))
            .filter(|k| {
                self.level(k.level).is_some_and(|l| {
                    let (row, col, ..) = HeightStore::cell(&l.info.grid, lat, lon);
                    (row, col) == (k.row, k.col)
                })
            })
            .copied()
            .collect()
    }

    /// Counts every change to what is held.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    fn level(&self, level: i32) -> Option<&CoverLevel> {
        self.manifest.levels.iter().find(|l| l.info.level == level)
    }

    /// Whether a tile was written. One that was not is wholly unmapped.
    fn present(&self, key: TileKey) -> bool {
        self.level(key.level).is_some_and(|l| {
            let (across, down) = tiles_of(&l.info.grid);
            key.row < down && key.col < across && l.present[(key.row * across + key.col) as usize]
        })
    }

    /// The four tiles beside one: north, east, south, west (none past a pole).
    fn beside(&self, key: TileKey) -> [Option<TileKey>; 4] {
        let Some(l) = self.level(key.level) else {
            return [None; 4];
        };
        let (across, down) = tiles_of(&l.info.grid);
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
        // Nothing to fade toward at a pole, nor toward a tile known to be unmapped.
        let known =
            around.map(|k| k.is_none_or(|k| !self.present(k) || self.tiles.contains_key(&k)));
        if let Some(t) = self.tiles.get_mut(&key) {
            t.beside = known;
        }
    }

    /// **A tile has arrived**: a picture [`TILE_SPAN`] wide and `channels + 1` times that
    /// tall, `chans` bytes a pixel of which the first is read. Returns whether it was taken.
    pub fn insert(&mut self, key: TileKey, bytes: &[u8], chans: usize) -> bool {
        let span = TILE_SPAN as usize;
        let n = span * span * (self.manifest.channels.len() + 1);
        if chans == 0 || bytes.len() != n * chans || !self.present(key) {
            return false;
        }
        let planes = bytes.iter().step_by(chans).copied().collect();
        self.tiles.insert(
            key,
            Held {
                planes,
                beside: [false; 4],
            },
        );
        self.mark_beside(key);
        for k in self.beside(key).into_iter().flatten() {
            self.mark_beside(k);
        }
        self.generation += 1;
        true
    }

    /// **Which tiles to hold for this eye** ([`tiles_needed`]), of those that were written.
    pub fn needed(&self, lat: f64, lon: f64, altitude_m: f64, pixel_rad: f64) -> Vec<TileKey> {
        let mut out = tiles_needed(
            &self.infos,
            self.hold_whole,
            lat,
            lon,
            altitude_m,
            pixel_rad,
        );
        out.retain(|k| self.present(*k));
        out
    }

    /// The ground a tile's texels speak for, `(south, north, west, east)` degrees, one texel
    /// wider each way (a reader's interpolation reaches that far).
    pub fn bounds_deg(&self, key: TileKey) -> Option<(f64, f64, f64, f64)> {
        let g = &self.level(key.level)?.info.grid;
        let (dlat, dlon) = (180.0 / g.h as f64, 360.0 / g.w as f64);
        let north = 90.0 - (key.row * TILE) as f64 * dlat + dlat;
        let south = 90.0 - ((key.row + 1) * TILE) as f64 * dlat - dlat;
        let west = g.west_deg + (key.col * TILE) as f64 * dlon - dlon;
        let east = g.west_deg + ((key.col + 1) * TILE) as f64 * dlon + dlon;
        Some((south.max(-90.0), north.min(90.0), west, east))
    }

    /// The ground whose reading changes when a tile arrives or is let go: its own
    /// ([`bounds_deg`](Self::bounds_deg)) and its neighbours' edges, which fade to the
    /// level above while nothing is held beyond them ([`EDGE_FADE_TEXELS`]), as the
    /// heights' do (`heights::Store::changed_deg`).
    pub fn changed_deg(&self, key: TileKey) -> Option<(f64, f64, f64, f64)> {
        let g = &self.level(key.level)?.info.grid;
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

    /// The tiles of `needed` not yet held, in its order.
    pub fn missing(&self, needed: &[TileKey]) -> Vec<TileKey> {
        needed
            .iter()
            .filter(|k| !self.tiles.contains_key(k))
            .copied()
            .collect()
    }

    /// Let go of what `keep` does not name. Returns how many went.
    pub fn keep_only(&mut self, keep: &[TileKey]) -> usize {
        self.keep_only_told(keep).len()
    }

    /// [`keep_only`](Self::keep_only), saying which went: what was read from them is
    /// answered by a coarser level from here on, and what holds such a reading is told.
    pub fn keep_only_told(&mut self, keep: &[TileKey]) -> Vec<TileKey> {
        let keep: std::collections::HashSet<TileKey> = keep.iter().copied().collect();
        let gone: Vec<TileKey> = self
            .tiles
            .keys()
            .filter(|k| !keep.contains(k))
            .copied()
            .collect();
        for k in &gone {
            self.tiles.remove(k);
        }
        for k in &gone {
            for b in self.beside(*k).into_iter().flatten() {
                self.mark_beside(b);
            }
        }
        if !gone.is_empty() {
            self.generation += 1;
        }
        gone
    }

    /// One level's reading at a point: the tile and the four samples around the point with
    /// their weights, and how much say the level has there. `None` where its tile was
    /// written and has not arrived.
    fn level_at(&self, info: &LevelInfo, lat: f64, lon: f64) -> Option<Reading<'_>> {
        #[cfg(test)]
        self.level_reads
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let (row, col, r, c, fx, fy) = HeightStore::cell(&info.grid, lat, lon);
        let key = TileKey {
            level: info.level,
            row,
            col,
        };
        if !self.present(key) {
            return Some(Reading {
                planes: &[],
                at: [0; 4],
                weight: [0.0; 4],
                mapped: 0.0,
                say: 1.0,
            });
        }
        let t = self.tiles.get(&key)?;
        let span = TILE_SPAN as usize;
        let i = r * span + c;
        let w = [
            (1.0 - fx) * (1.0 - fy),
            fx * (1.0 - fy),
            (1.0 - fx) * fy,
            fx * fy,
        ];
        let at = [i, i + 1, i + span, i + span + 1];
        // The AREAS are what is interpolated: a sample's mapped share, and that share times
        // each channel's share of it. Interpolating the shares of mapped ground themselves
        // would let a sample with almost nothing mapped count as much as a whole one.
        let mut weight = [0.0f64; 4];
        let mut mapped = 0.0f64;
        for k in 0..4 {
            weight[k] = w[k] * (f64::from(t.planes[at[k]]) / 255.0);
            mapped += weight[k];
        }
        // As a height tile's say: in from each side with nothing known beyond it.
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
        Some(Reading {
            planes: &t.planes,
            at,
            weight,
            mapped,
            say,
        })
    }

    /// The finest level's texel, metres north to south; none where no level was written.
    pub fn finest_texel_m(&self) -> Option<f64> {
        self.texels.first().copied()
    }

    /// **What covers the ground at a point**, from the finest level held there, each level
    /// fading to the one above toward an edge with nothing held beyond it. `footprint_m`
    /// asks for the share of a footprint instead: no level with a texel smaller than it
    /// answers. Past the coarsest level's texel the say falls away, to nothing at twice it:
    /// that level cannot say what a wider footprint holds, and whatever the caller had before
    /// the cover (a coarser map) is the answer there.
    pub fn fractions_at(&self, lat: f64, lon: f64, footprint_m: Option<f64>) -> Fractions {
        let n = self.manifest.channels.len();
        let mut out = Fractions {
            say: 0.0,
            mapped: 0.0,
            area: [0.0; MAX_CHANNELS],
            n,
        };
        let Some(last) = self.infos.len().checked_sub(1) else {
            return out;
        };
        // Each finer level is laid over what is beneath it by its say; where nothing is
        // beneath, a level is the answer whole and the say is its own. Read FINEST FIRST,
        // each level's weight being its say times what the finer ones left: the same sum,
        // and a level with the whole say ends the reading (docs/46 row 112: read coarsest
        // first, every level was looked up at every texel).
        let mut left = 1.0f64;
        let mut beneath: Option<Reading<'_>> = None;
        for (k, info) in self.infos.iter().enumerate() {
            let texel = self.texels[k];
            let mut over = 1.0;
            if let Some(f) = footprint_m {
                if k == last {
                    over = (1.0 - (f / texel).log2()).clamp(0.0, 1.0);
                } else if texel < f {
                    continue;
                }
            }
            if over <= 0.0 {
                continue;
            }
            let Some(reading) = self.level_at(info, lat, lon) else {
                continue;
            };
            let say = reading.say * over;
            if say <= 0.0 {
                continue;
            }
            reading.add_to(&mut out, left * say);
            left *= 1.0 - say;
            beneath = Some(reading);
            if left <= 0.0 {
                break;
            }
        }
        // The lowest level that answered is the answer whole where nothing is beneath it.
        if let Some(reading) = beneath.filter(|_| left > 0.0) {
            reading.add_to(&mut out, left);
        }
        out.say = 1.0 - left;
        out
    }
}

/// One level's samples around a point ([`Store::level_at`]).
struct Reading<'a> {
    /// The tile's planes; empty where the tile was never written (nothing mapped).
    planes: &'a [u8],
    /// The four samples' places in a plane, and each one's weight times its mapped share.
    at: [usize; 4],
    weight: [f64; 4],
    mapped: f64,
    say: f64,
}

impl Reading<'_> {
    /// Add this reading's areas, times `share`, to an answer.
    fn add_to(&self, out: &mut Fractions, share: f64) {
        out.mapped += self.mapped * share;
        if self.planes.is_empty() {
            return;
        }
        let plane = (TILE_SPAN as usize) * (TILE_SPAN as usize);
        let (at, w) = (self.at, self.weight);
        for c in 0..out.n {
            let p = &self.planes[(c + 1) * plane..(c + 2) * plane];
            let (p0, p1, p2, p3) = (p[at[0]], p[at[1]], p[at[2]], p[at[3]]);
            if p0 | p1 | p2 | p3 == 0 {
                continue;
            }
            let area = (w[0] * f64::from(p0) + w[1] * f64::from(p1))
                + (w[2] * f64::from(p2) + w[3] * f64::from(p3));
            out.area[c] += (area / 255.0 * share) as f32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f64 = 6_371_000.0;

    fn grid(w: u32, h: u32) -> Grid {
        Grid {
            w,
            h,
            west_deg: -180.0,
            radius_m: R,
        }
    }

    /// A level-0 grid of three channels: channel 0 covers the west half of the mapped texels,
    /// channel 1 a share that rises to the south, channel 2 every other row whole (so the
    /// level above says one half everywhere); a band in the north is unmapped.
    fn fine() -> Sums {
        let g = grid(2048, 1024);
        let mut s = Sums::empty(g, 3, 1, 100);
        for y in 0..g.h {
            for x in 0..g.w {
                let i = (y * g.w + x) as usize;
                if y < 100 {
                    continue;
                }
                s.mapped[i] = 1;
                s.area[i] = if x < g.w / 2 { 100 } else { 0 };
                s.area[g.w as usize * g.h as usize + i] = y * 100 / g.h;
                s.area[2 * g.w as usize * g.h as usize + i] = if y % 2 == 0 { 100 } else { 0 };
            }
        }
        s
    }

    fn store_of(levels: &[(i32, &Sums)], skip: &[TileKey]) -> Store {
        store_holding(levels, skip, 0)
    }

    fn store_holding(levels: &[(i32, &Sums)], skip: &[TileKey], whole: usize) -> Store {
        let manifest = Manifest {
            channels: ["west", "south", "rows"][..levels[0].1.channels]
                .iter()
                .map(|c| c.to_string())
                .collect(),
            levels: levels
                .iter()
                .map(|(level, s)| {
                    let (across, down) = tiles_of(&s.grid);
                    CoverLevel {
                        info: LevelInfo {
                            held: None,
                            level: *level,
                            grid: s.grid,
                        },
                        present: (0..down)
                            .flat_map(|ty| (0..across).map(move |tx| (tx, ty)))
                            .map(|(tx, ty)| s.tile_is_mapped(tx, ty))
                            .collect(),
                    }
                })
                .collect(),
        };
        let manifest = Manifest::parse(&manifest.to_json().to_string()).expect("its own manifest");
        let mut store = Store::new(manifest, whole);
        for (level, s) in levels {
            let (across, down) = tiles_of(&s.grid);
            for ty in 0..down {
                for tx in 0..across {
                    let key = TileKey {
                        level: *level,
                        row: ty,
                        col: tx,
                    };
                    if s.tile_is_mapped(tx, ty) && !skip.contains(&key) {
                        assert!(store.insert(key, &s.tile_planes(tx, ty), 1));
                    }
                }
            }
        }
        store
    }

    /// ★ **A level is the integral of the one below** (docs/73 §8 rule 3): reducing adds the
    /// mapped samples and each channel's area, so every texel of the level above says exactly
    /// what its four say together, and the whole body's totals do not move.
    #[test]
    fn a_level_is_the_integral_of_the_one_below() {
        let a = fine();
        let b = a.reduce().expect("a level above");
        assert_eq!((b.grid.w, b.grid.h, b.full), (1024, 512, 4));
        let total = |s: &Sums| -> (u64, u64) {
            (
                s.mapped.iter().map(|v| u64::from(*v)).sum(),
                s.area.iter().map(|v| u64::from(*v)).sum(),
            )
        };
        assert_eq!(total(&a), total(&b));
        // A texel astride the unmapped band's edge is half mapped.
        let (x, y) = (300usize, 49usize);
        assert_eq!(b.mapped[y * 1024 + x], 0);
        let y = 50;
        assert_eq!(b.mapped[y * 1024 + x], 4);
        let mut codes = [0u8; 4];
        b.codes(x as u32, y as u32, &mut codes);
        assert_eq!(codes[0], 255);
        assert_eq!(codes[1], 255, "wholly the west channel");
    }

    /// ★ **What was written is what is read, and between samples the areas are interpolated.**
    /// At a texel's centre the answer is the texel's; midway to the next it is the mean of
    /// the two; across a tile's edge it does not step; at the edge of the unmapped band the
    /// mapped share falls through one half.
    #[test]
    fn what_was_written_is_read_and_areas_are_interpolated() {
        let a = fine();
        let store = store_of(&[(0, &a)], &[]);
        let g = a.grid;
        let (dlat, dlon) = (180.0 / g.h as f64, 360.0 / g.w as f64);
        let centre = |x: f64, y: f64| (90.0 - (y + 0.5) * dlat, -180.0 + (x + 0.5) * dlon);
        // A centre: channel 0 west of the middle, channel 1 by its row.
        let (la, lo) = centre(700.0, 600.0);
        let f = store.fractions_at(la, lo, None);
        assert_eq!(f.say, 1.0);
        assert!((f.mapped - 1.0).abs() < 1e-9);
        assert!((f.area[0] - 1.0).abs() < 1e-6);
        assert!((f64::from(f.area[1]) - 600.0 / 1024.0).abs() < 1.5 / 255.0);
        // Midway between the last west column and the first east one: half.
        let (la, lo) = centre(1023.5, 600.0);
        let f = store.fractions_at(la, lo, None);
        assert!((f.area[0] - 0.5).abs() < 1e-6, "{}", f.area[0]);
        // Across a tile's edge (column 256, row 512) the answer moves by a step's worth and
        // no more.
        for (x0, y0, dx, dy) in [(255.0, 600.0, 1.0, 0.0), (700.0, 511.0, 0.0, 1.0)] {
            let mut last: Option<f32> = None;
            for k in 0..=40 {
                let t = k as f64 / 40.0;
                let (la, lo) = centre(x0 + dx * t, y0 + dy * t);
                let v = store.fractions_at(la, lo, None).area[1];
                if let Some(l) = last {
                    assert!((v - l).abs() < 0.002, "a step of {} at {t}", v - l);
                }
                last = Some(v);
            }
        }
        // The edge of the unmapped band: rows 99 (unmapped) and 100 (mapped).
        let (la, lo) = centre(700.0, 99.5);
        let f = store.fractions_at(la, lo, None);
        assert!((f.mapped - 0.5).abs() < 1e-9, "{}", f.mapped);
        assert!(
            (f.area[0] - 0.5).abs() < 1e-6,
            "half the footprint is mapped, and all of that is the west channel"
        );
        // A tile that was never written is known to be unmapped, not waited for.
        let (la, lo) = centre(700.0, 20.0);
        let f = store.fractions_at(la, lo, None);
        assert_eq!((f.say, f.mapped), (1.0, 0.0));
    }

    /// ★ **Over a footprint the level whose texel holds it answers, and a finer level fades
    /// in from an edge with nothing held beyond it.** Two levels, with one tile of the finer
    /// missing: beside the missing tile the answer is the coarser level's, a quarter of a
    /// tile in it is the finer's, and between the two it never steps.
    #[test]
    fn a_footprint_is_answered_by_its_level_and_a_finer_level_fades_in() {
        let a = fine();
        let b = a.reduce().expect("a level above");
        let missing = TileKey {
            level: 0,
            row: 2,
            col: 3,
        };
        let store = store_of(&[(0, &a), (1, &b)], &[missing]);
        let g = a.grid;
        let (dlat, dlon) = (180.0 / g.h as f64, 360.0 / g.w as f64);
        let centre = |x: f64, y: f64| (90.0 - (y + 0.5) * dlat, -180.0 + (x + 0.5) * dlon);
        // Row 600 is in tile row 2; tile column 3 (x 768..1024) is missing, column 2 held.
        // Along row 600, an even row: channel 2 is whole in the finer level and one half in
        // the coarser.
        let mut last: Option<f32> = None;
        for k in 0..=200 {
            let x = 767.0 - k as f64 * 0.5;
            let (la, lo) = centre(x, 600.0);
            let f = store.fractions_at(la, lo, None);
            assert_eq!(f.say, 1.0, "the coarser level is beneath everywhere");
            let v = f.area[2];
            if let Some(l) = last {
                assert!((v - l).abs() < 0.01, "a step of {} at x = {x}", v - l);
            }
            last = Some(v);
            if k == 0 {
                assert!(
                    (v - 0.5).abs() < 2.0 / 255.0,
                    "at the edge, the level above: {v}"
                );
            }
            if k == 200 {
                assert!((v - 1.0).abs() < 1e-6, "well inside, the finer: {v}");
            }
        }
        let coarse_only = store_of(&[(1, &b)], &[]);
        // A footprint wider than the finer texel is the coarser level's answer.
        let (la, lo) = centre(300.0, 600.3);
        let texel0 = g.texel_m(g.h / 2)[1];
        let wide = store.fractions_at(la, lo, Some(texel0 * 1.5));
        let coarse = coarse_only.fractions_at(la, lo, None);
        assert_eq!(wide.area[2], coarse.area[2]);
        assert!((wide.area[2] - 0.5).abs() < 2.0 / 255.0);
        // Past the coarsest texel the say falls away: whole at it, none at twice it.
        let at = |f: f64| store.fractions_at(la, lo, Some(texel0 * f)).say;
        assert_eq!(at(2.0), 1.0);
        assert!((at(2.0 * 2f64.sqrt()) - 0.5).abs() < 1e-9);
        assert_eq!(at(4.0), 0.0);
    }

    /// ★ **A level with the whole say is the only one read** (docs/46 row 112). Three levels
    /// held; well inside the finest, a point's answer is the finest level's alone, so one
    /// reading is made, not three. In the fade toward a missing tile two are read (the
    /// finest and the one beneath it, which has the whole say), and the answer is the same
    /// mix as before. Read coarsest first, every level was read at every point, and a
    /// window texel cost 7.3 µs against 4.1 without cover.
    #[test]
    fn a_level_with_the_whole_say_is_the_only_one_read() {
        use std::sync::atomic::Ordering::Relaxed;
        let a = fine();
        let b = a.reduce().expect("a level above");
        let c = b.reduce().expect("and one above that");
        let missing = TileKey {
            level: 0,
            row: 2,
            col: 3,
        };
        let store = store_of(&[(0, &a), (1, &b), (2, &c)], &[missing]);
        let g = a.grid;
        let (dlat, dlon) = (180.0 / g.h as f64, 360.0 / g.w as f64);
        let centre = |x: f64, y: f64| (90.0 - (y + 0.5) * dlat, -180.0 + (x + 0.5) * dlon);
        let reads = |x: f64| {
            let before = store.level_reads.load(Relaxed);
            let (la, lo) = centre(x, 600.0);
            let f = store.fractions_at(la, lo, None);
            (f, store.level_reads.load(Relaxed) - before)
        };
        let (inside, n) = reads(600.0);
        assert_eq!(n, 1, "well inside the finest level");
        assert_eq!(inside.say, 1.0);
        assert!((inside.area[2] - 1.0).abs() < 1e-6);
        // Half way through the fade (64 texels wide, from x = 767.5 inward).
        let (fading, n) = reads(767.0 - 31.5);
        assert_eq!(n, 2, "in the fade: the finest and the one beneath");
        assert_eq!(fading.say, 1.0);
        assert!(
            (fading.area[2] - 0.75).abs() < 0.02,
            "half the finer (1) and half the coarser (0.5): {}",
            fading.area[2]
        );
    }

    /// ★ **A level three times coarser is still the integral, and the coarsest level is held
    /// whole when it is small enough.** 2048 × 1024 does not divide by three, so the grid
    /// here is 1536 × 768 summed to 512 × 256: two tiles by one. Held whole it is asked for
    /// from any height, it answers a footprint of its own texel everywhere, and the store
    /// says it covers the body once both tiles are in.
    #[test]
    fn a_level_three_times_coarser_is_the_integral_and_is_held_whole() {
        let g = grid(1536, 768);
        let mut a = Sums::empty(g, 1, 1, 100);
        for y in 0..g.h {
            for x in 0..g.w {
                let i = (y * g.w + x) as usize;
                a.mapped[i] = 1;
                a.area[i] = (x % 3) * 50;
            }
        }
        assert!(a.reduce_by(5).is_none(), "1536 is not five of anything");
        let b = a.reduce_by(3).expect("a level a third the size");
        assert_eq!((b.grid.w, b.grid.h, b.full), (512, 256, 9));
        assert_eq!(
            a.area.iter().map(|v| u64::from(*v)).sum::<u64>(),
            b.area.iter().map(|v| u64::from(*v)).sum::<u64>()
        );
        assert!(b.mapped.iter().all(|m| *m == 9));
        assert!(b.area.iter().all(|v| *v == 3 * 150));
        let manifest = store_holding(&[(7, &b)], &[], 2).manifest;
        let mut store = Store::new(manifest.clone(), 2);
        let from_far = store.needed(10.0, 20.0, 5.0e8, 1.0e-3);
        assert_eq!(from_far.len(), 2, "both tiles, from any height");
        assert!(!store.covers_the_body());
        for k in &from_far {
            assert!(store.insert(*k, &b.tile_planes(k.col, k.row), 1));
        }
        assert!(store.covers_the_body());
        let texel = b.grid.texel_m(b.grid.h / 2)[1];
        let f = store.fractions_at(-33.0, 151.0, Some(texel));
        assert_eq!(f.say, 1.0);
        assert!((f.area[0] - 0.5).abs() < 1.0 / 255.0);
        // Too large to hold whole: asked for near the eye only, and never "the body".
        let near_only = Store::new(manifest, 1);
        assert!(near_only.needed(10.0, 20.0, 5.0e8, 1.0e-3).is_empty());
        assert!(!near_only.covers_the_body());
    }

    /// ★ **Cover is laid over what was there by its share and its say.** Whole cover of one
    /// channel is that channel's colour; half mapped is half the colour before; a channel
    /// the definition does not colour leaves its share as it was; no say changes nothing;
    /// and layers that claim more than the whole are taken in proportion.
    #[test]
    fn cover_is_laid_over_what_was_there_by_share_and_say() {
        let before = [0.2, 0.4, 0.6];
        let (red, blue) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let of = |c: usize| [Some(red), Some(blue), None][c];
        let f = |say: f64, mapped: f64, a: [f32; 3]| {
            let mut area = [0.0; MAX_CHANNELS];
            area[..3].copy_from_slice(&a);
            Fractions {
                say,
                mapped,
                area,
                n: 3,
            }
        };
        let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-6);
        assert!(near(f(1.0, 1.0, [1.0, 0.0, 0.0]).over(before, of), red));
        assert!(near(
            f(1.0, 0.5, [0.5, 0.0, 0.0]).over(before, of),
            [0.6, 0.2, 0.3]
        ));
        assert!(near(f(1.0, 1.0, [0.0, 0.0, 1.0]).over(before, of), before));
        assert!(near(
            f(1.0, 1.0, [0.25, 0.25, 0.5]).over(before, of),
            [0.35, 0.2, 0.55]
        ));
        assert!(near(f(0.0, 1.0, [1.0, 0.0, 0.0]).over(before, of), before));
        assert!(near(
            f(0.5, 1.0, [1.0, 0.0, 0.0]).over(before, of),
            [0.6, 0.2, 0.3]
        ));
        // Two layers each claiming the whole texel: half each, nothing left of before.
        assert!(near(
            f(1.0, 1.0, [1.0, 1.0, 0.0]).over(before, of),
            [0.5, 0.0, 0.5]
        ));
    }

    /// ★ **Only what was written is asked for, and nothing is asked for from far away.** A
    /// level is needed out to where its texel is a pixel; from high enough none is.
    #[test]
    fn only_written_tiles_near_the_eye_are_asked_for() {
        let a = fine();
        let b = a.reduce().expect("a level above");
        let manifest = store_of(&[(0, &a), (1, &b)], &[]).manifest;
        let store = Store::new(manifest, 0);
        let pixel_rad = 1.0e-3;
        let texel0 = a.grid.texel_m(a.grid.h / 2)[1];
        // From where even the finer texel is under a pixel: nothing.
        assert!(store
            .needed(40.0, 10.0, 4.0 * texel0 / pixel_rad, pixel_rad)
            .is_empty());
        let near = store.needed(40.0, 10.0, 0.1 * texel0 / pixel_rad, pixel_rad);
        assert!(!near.is_empty());
        assert!(near.iter().all(|k| store.present(*k)));
        // Over the unmapped band nothing of the top row is asked for.
        let north = store.needed(89.0, 10.0, 0.1 * texel0 / pixel_rad, pixel_rad);
        assert!(north.iter().all(|k| store.present(*k)));
        assert!(store.missing(&near).len() == near.len());
    }
}
