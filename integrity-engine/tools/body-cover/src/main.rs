//! **What covers a body's surface, as the pyramid of fraction tiles the engine streams**
//! (docs/73 §8.8).
//!
//! The output is body-neutral: a global grid, row 0 against the north pole, in which every
//! texel says how much of it is mapped and what share of the mapped ground each named channel
//! covers (`engine::terra::cover`). The input is whatever a body's survey publishes, read by
//! an adapter. One adapter exists:
//!
//! ```text
//! --cgls-lc100 DIR    the Copernicus Global Land Service 100 m cover-fraction layers and
//!                     forest-type layer (epoch 2019, EPSG:4326 BigTIFFs with 256-pixel
//!                     deflate tiles), as downloaded
//! ```
//!
//! then `--levels A..B` (level 0 is the source grid, each level half the one before; A is the
//! level the source is first summed to, and no finer level is kept in memory), optionally
//! `--then-by K` (one more level, numbered B+1, K times coarser each way than level B: the
//! small level a reader holds whole, for a grid that no longer halves), `--out DIR`,
//! `--radius-m`, `--body`, `--source`, `--attribution`, `--licence`. Output:
//! `OUT/<level>/<row>/<col>.png` for every tile with anything mapped, `OUT/manifest.json`
//! and `OUT/README.md`.
//!
//! Memory: the first level is held whole as 32-bit sums, 4 bytes a texel for the mapped count
//! and each channel (level 4 of the 100 m grid: 257 million texels, 16.5 GB).

use engine::terra::cover::{CoverLevel, Manifest, Sums};
use engine::terra::heights::{tiles_of, Grid, LevelInfo, TILE, TILE_SPAN};
use std::io::Read;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

fn main() {
    if let Err(e) = run() {
        eprintln!("body-cover: {e}");
        std::process::exit(1);
    }
}

#[derive(Default)]
struct Args {
    cgls: Option<PathBuf>,
    levels: (u32, u32),
    then_by: Option<u32>,
    out: PathBuf,
    radius_m: f64,
    body: String,
    source: String,
    attribution: String,
    licence: String,
}

fn parse() -> Result<Args, String> {
    let mut a = Args::default();
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().ok_or(format!("{k} needs a value"));
        match k.as_str() {
            "--cgls-lc100" => a.cgls = Some(v()?.into()),
            "--levels" => {
                let s = v()?;
                let (lo, hi) = s.split_once("..").ok_or("--levels A..B")?;
                a.levels = (
                    lo.parse().map_err(|_| "--levels A..B")?,
                    hi.parse().map_err(|_| "--levels A..B")?,
                );
            }
            "--then-by" => a.then_by = Some(v()?.parse().map_err(|_| "--then-by: a number")?),
            "--out" => a.out = v()?.into(),
            "--radius-m" => a.radius_m = v()?.parse().map_err(|_| "--radius-m: a number")?,
            "--body" => a.body = v()?,
            "--source" => a.source = v()?,
            "--attribution" => a.attribution = v()?,
            "--licence" => a.licence = v()?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if a.cgls.is_none() || a.out.as_os_str().is_empty() || !(a.radius_m > 0.0) || a.body.is_empty()
    {
        return Err("needs --cgls-lc100, --levels, --out, --radius-m and --body".into());
    }
    if a.levels.0 > a.levels.1 || a.levels.0 == 0 || a.levels.0 > 8 {
        return Err("--levels A..B with 1 <= A <= 8 and A <= B".into());
    }
    Ok(a)
}

/// One layer of the survey: a little-endian BigTIFF of 8-bit samples in 256-pixel deflate
/// tiles.
struct Layer {
    file: std::fs::File,
    w: u64,
    h: u64,
    across: u64,
    offsets: Vec<u64>,
    lengths: Vec<u64>,
    /// Degrees a pixel, and the west and north edges.
    scale_deg: f64,
    west_deg: f64,
    north_deg: f64,
}

impl Layer {
    fn open(path: &Path) -> Result<Layer, String> {
        let err = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let file = std::fs::File::open(path).map_err(|e| err(&e))?;
        let at = |off: u64, n: usize| -> Result<Vec<u8>, String> {
            let mut b = vec![0u8; n];
            file.read_exact_at(&mut b, off).map_err(|e| err(&e))?;
            Ok(b)
        };
        let u16le = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]);
        let u64le = |b: &[u8]| u64::from_le_bytes(b[..8].try_into().unwrap());
        let head = at(0, 16)?;
        if head[..4] != [b'I', b'I', 0x2b, 0] {
            return Err(err(&"not a little-endian BigTIFF"));
        }
        let dir = u64le(&head[8..]);
        let count = u64le(&at(dir, 8)?);
        let entries = at(dir + 8, count as usize * 20)?;
        let mut tags = std::collections::HashMap::new();
        for e in entries.chunks_exact(20) {
            tags.insert(
                u16le(e),
                (u16le(&e[2..]), u64le(&e[4..]), e[12..20].to_vec()),
            );
        }
        // An entry's values: inline when they fit in eight bytes, else at an offset.
        let values = |tag: u16| -> Result<Vec<f64>, String> {
            let (ty, n, inline) = tags.get(&tag).ok_or(err(&format!("no tag {tag}")))?;
            let size = match ty {
                3 => 2,
                4 => 4,
                16 | 12 => 8,
                _ => return Err(err(&format!("tag {tag}: a type this tool does not read"))),
            };
            let raw = if n * size <= 8 {
                inline.clone()
            } else {
                at(u64le(inline), (n * size) as usize)?
            };
            Ok(raw
                .chunks_exact(size as usize)
                .take(*n as usize)
                .map(|b| match ty {
                    3 => f64::from(u16le(b)),
                    4 => f64::from(u32::from_le_bytes(b.try_into().unwrap())),
                    16 => u64le(b) as f64,
                    _ => f64::from_le_bytes(b.try_into().unwrap()),
                })
                .collect())
        };
        let one = |tag: u16| values(tag).map(|v| v[0]);
        if one(258)? != 8.0 || one(259)? != 8.0 || one(322)? != 256.0 || one(323)? != 256.0 {
            return Err(err(&"expected 8-bit samples in 256-pixel deflate tiles"));
        }
        if tags.contains_key(&317) && one(317)? != 1.0 {
            return Err(err(&"a predictor this tool does not undo"));
        }
        let (scale, tie) = (values(33550)?, values(33922)?);
        let (w, h) = (one(256)? as u64, one(257)? as u64);
        Ok(Layer {
            w,
            h,
            across: w.div_ceil(256),
            offsets: values(324)?.into_iter().map(|v| v as u64).collect(),
            lengths: values(325)?.into_iter().map(|v| v as u64).collect(),
            scale_deg: scale[0],
            west_deg: tie[3],
            north_deg: tie[4],
            file,
        })
    }

    /// Tile `(row, col)` inflated into `out` (65,536 samples); false where the file has none.
    fn tile(
        &self,
        row: u64,
        col: u64,
        scratch: &mut Vec<u8>,
        out: &mut [u8],
    ) -> Result<bool, String> {
        let i = (row * self.across + col) as usize;
        if self.lengths[i] == 0 {
            return Ok(false);
        }
        scratch.resize(self.lengths[i] as usize, 0);
        self.file
            .read_exact_at(scratch, self.offsets[i])
            .map_err(|e| e.to_string())?;
        flate2::read::ZlibDecoder::new(&scratch[..])
            .read_exact(out)
            .map_err(|e| format!("tile {row},{col}: {e}"))?;
        Ok(true)
    }
}

/// The survey's ten cover layers in the order their channels are written, and the forest-type
/// layer that says which kind of tree a pixel's tree cover is.
const CGLS_LAYERS: [&str; 10] = [
    "Tree",
    "Shrub",
    "Grass",
    "Crops",
    "Bare",
    "BuiltUp",
    "MossLichen",
    "Snow",
    "PermanentWater",
    "SeasonalWater",
];
/// The channels written. Tree cover is one layer in the survey and six channels here: a
/// pixel's tree cover goes to the channel of its forest type (codes 1–5, and 0 or none for a
/// type the survey does not give).
const CGLS_CHANNELS: [&str; 15] = [
    "tree_untyped",
    "tree_evergreen_needleleaf",
    "tree_evergreen_broadleaf",
    "tree_deciduous_needleleaf",
    "tree_deciduous_broadleaf",
    "tree_mixed",
    "shrub",
    "grass",
    "crops",
    "bare",
    "built_up",
    "moss_lichen",
    "snow",
    "permanent_water",
    "seasonal_water",
];

/// Sum the survey to level `level` of the global grid.
fn sum_cgls(dir: &Path, level: u32, radius_m: f64) -> Result<Sums, String> {
    let find = |name: &str| -> Result<Layer, String> {
        let want = format!("_{name}-");
        let path = std::fs::read_dir(dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .find(|p| {
                p.extension().is_some_and(|x| x == "tif")
                    && p.file_name()
                        .is_some_and(|n| n.to_string_lossy().contains(&want))
            })
            .ok_or(format!("no layer {name} in {}", dir.display()))?;
        Layer::open(&path)
    };
    let mut layers = Vec::new();
    for name in CGLS_LAYERS {
        layers.push(find(&format!("{name}-CoverFraction"))?);
    }
    let forest = find("Forest-Type")?;
    let first = &layers[0];
    for l in layers.iter().chain([&forest]) {
        if (l.w, l.h, l.scale_deg, l.west_deg, l.north_deg)
            != (
                first.w,
                first.h,
                first.scale_deg,
                first.west_deg,
                first.north_deg,
            )
        {
            return Err("the layers are not on one grid".into());
        }
    }
    // The survey's grid, continued to the poles and round the body.
    let per_deg = (1.0 / first.scale_deg).round();
    let (gw, gh) = ((360.0 * per_deg) as u64, (180.0 * per_deg) as u64);
    let row0 = ((90.0 - first.north_deg) * per_deg).round() as u64;
    let f = 1u64 << level;
    if gw != first.w || gw % f != 0 || gh % f != 0 || row0 % 256 != 0 && row0 % f != 0 {
        return Err(format!(
            "a {} x {} grid starting {row0} rows from the pole does not sum to level {level}",
            first.w, first.h
        ));
    }
    let grid = Grid {
        w: (gw / f) as u32,
        h: (gh / f) as u32,
        west_deg: first.west_deg,
        radius_m,
    };
    let channels = CGLS_CHANNELS.len();
    let mut sums = Sums::empty(grid, channels, (f * f) as u32, 100);
    let n = grid.w as usize * grid.h as usize;
    let per_tile = (256 / f) as usize; // texels a source tile is across
    let tile_rows = first.h.div_ceil(256);
    let next = AtomicU32::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let (tx, rx) = std::sync::mpsc::sync_channel::<Result<(u64, Vec<u32>), String>>(threads);
    let (layers, forest) = (&layers, &forest);
    std::thread::scope(|scope| -> Result<(), String> {
        for _ in 0..threads {
            let tx = tx.clone();
            let next = &next;
            scope.spawn(move || {
                let mut scratch = Vec::new();
                let mut px = vec![[0u8; 65536]; 11];
                let mut have = [false; 11];
                loop {
                    let r = u64::from(next.fetch_add(1, Ordering::Relaxed));
                    if r >= tile_rows {
                        return;
                    }
                    // This row of source tiles as a band of texels: the mapped count, then
                    // each channel.
                    let band_w = grid.w as usize;
                    let mut band = vec![0u32; (channels + 1) * per_tile * band_w];
                    let plane = per_tile * band_w;
                    let rows = (first.h - r * 256).min(256) as usize;
                    let result = (|| -> Result<(), String> {
                        for c in 0..first.across {
                            let cols = (first.w - c * 256).min(256) as usize;
                            for (k, l) in layers.iter().chain([forest]).enumerate() {
                                have[k] = l.tile(r, c, &mut scratch, &mut px[k])?;
                            }
                            if have[..10].iter().any(|h| !h) {
                                continue;
                            }
                            for y in 0..rows {
                                let ty = y / f as usize;
                                for x in 0..cols {
                                    let i = y * 256 + x;
                                    if (0..10).any(|k| px[k][i] > 100) {
                                        continue;
                                    }
                                    let t = ty * band_w + c as usize * per_tile + x / f as usize;
                                    band[t] += 1;
                                    let kind = match (have[10], px[10][i]) {
                                        (true, k @ 1..=5) => usize::from(k),
                                        _ => 0,
                                    };
                                    band[(1 + kind) * plane + t] += u32::from(px[0][i]);
                                    for k in 1..10 {
                                        band[(6 + k) * plane + t] += u32::from(px[k][i]);
                                    }
                                }
                            }
                        }
                        Ok(())
                    })();
                    if tx.send(result.map(|()| (r, band))).is_err() {
                        return;
                    }
                }
            });
        }
        drop(tx);
        let mut done = 0u64;
        for got in rx {
            let (r, band) = got?;
            let y0 = ((row0 + r * 256) / f) as usize;
            let plane = per_tile * grid.w as usize;
            let rows = per_tile.min(grid.h as usize - y0);
            let len = rows * grid.w as usize;
            let at = y0 * grid.w as usize;
            sums.mapped[at..at + len].copy_from_slice(&band[..len]);
            for c in 0..channels {
                sums.area[c * n + at..c * n + at + len]
                    .copy_from_slice(&band[(c + 1) * plane..(c + 1) * plane + len]);
            }
            done += 1;
            if done % 50 == 0 {
                eprintln!("  summed {done} of {tile_rows} rows of source tiles");
            }
        }
        Ok(())
    })?;
    Ok(sums)
}

fn write_tile(path: &Path, planes: &[u8], count: usize) -> Result<u64, String> {
    let mut buf = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut buf, TILE_SPAN, TILE_SPAN * count as u32);
        enc.set_color(png::ColorType::Grayscale);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Best);
        enc.set_adaptive_filter(png::AdaptiveFilterType::Adaptive);
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(planes).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, &buf).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(buf.len() as u64)
}

fn run() -> Result<(), String> {
    let a = parse()?;
    let t0 = std::time::Instant::now();
    let dir = a.cgls.as_ref().expect("checked");
    let mut level = sum_cgls(dir, a.levels.0, a.radius_m)?;
    eprintln!(
        "level {}: {} x {} summed in {:.0} s",
        a.levels.0,
        level.grid.w,
        level.grid.h,
        t0.elapsed().as_secs_f64()
    );
    let channels: Vec<String> = CGLS_CHANNELS.iter().map(|c| c.to_string()).collect();
    let mut levels = Vec::new();
    let mut sizes = Vec::new();
    let last = a.levels.1 + u32::from(a.then_by.is_some());
    for l in a.levels.0..=last {
        if l > a.levels.1 {
            let k = a.then_by.expect("one more level only when asked");
            level = level.reduce_by(k).ok_or(format!(
                "level {} ({} x {}) does not divide by {k}",
                l - 1,
                level.grid.w,
                level.grid.h
            ))?;
        } else if l > a.levels.0 {
            level = level.reduce().ok_or(format!(
                "level {} ({} x {}) cannot be halved",
                l - 1,
                level.grid.w,
                level.grid.h
            ))?;
        }
        let (across, down) = tiles_of(&level.grid);
        let present: Vec<bool> = (0..down)
            .flat_map(|ty| (0..across).map(move |tx| (tx, ty)))
            .map(|(tx, ty)| level.tile_is_mapped(tx, ty))
            .collect();
        for ty in 0..down {
            let dir = a.out.join(l.to_string()).join(ty.to_string());
            std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let next = AtomicU32::new(0);
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let (level_ref, out_dir, present_ref) = (&level, &a.out, &present);
        let results: Vec<Result<(u64, u32), String>> = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..threads)
                .map(|_| {
                    scope.spawn(|| {
                        let (mut bytes, mut tiles) = (0u64, 0u32);
                        loop {
                            let i = next.fetch_add(1, Ordering::Relaxed);
                            if i >= across * down {
                                return Ok((bytes, tiles));
                            }
                            if !present_ref[i as usize] {
                                continue;
                            }
                            let (tx, ty) = (i % across, i / across);
                            let path = out_dir
                                .join(l.to_string())
                                .join(ty.to_string())
                                .join(format!("{tx}.png"));
                            let planes = level_ref.tile_planes(tx, ty);
                            bytes += write_tile(&path, &planes, level_ref.channels + 1)?;
                            tiles += 1;
                        }
                    })
                })
                .collect();
            workers.into_iter().map(|w| w.join().unwrap()).collect()
        });
        let (mut bytes, mut tiles) = (0u64, 0u32);
        for r in results {
            let (b, t) = r?;
            bytes += b;
            tiles += t;
        }
        let texel_m = level.grid.texel_m(level.grid.h / 2)[1];
        eprintln!(
            "level {l}: {} x {}, texel {:.0} m; {tiles} tiles of {} written, {:.1} MB",
            level.grid.w,
            level.grid.h,
            texel_m,
            across * down,
            bytes as f64 / 1e6
        );
        sizes.push((l, bytes, tiles, texel_m));
        levels.push(CoverLevel {
            info: LevelInfo {
                level: l,
                grid: level.grid,
            },
            present,
        });
    }
    let manifest = Manifest { channels, levels };
    let mut json = manifest.to_json();
    let obj = json.as_object_mut().expect("an object");
    obj.insert("body".into(), a.body.clone().into());
    obj.insert("source".into(), a.source.clone().into());
    obj.insert("attribution".into(), a.attribution.clone().into());
    obj.insert("licence".into(), a.licence.clone().into());
    obj.insert("rows".into(), "north to south".into());
    obj.insert("path".into(), "<level>/<tile row>/<tile column>.png".into());
    obj.insert(
        "apron".into(),
        "in each plane, row 0 is the row north of the tile and the last column the column east of it"
            .into(),
    );
    obj.insert("tile_texels".into(), TILE.into());
    for (l, bytes, tiles, texel_m) in &sizes {
        for entry in obj["levels"].as_array_mut().expect("levels") {
            if entry["level"] == *l {
                entry["bytes"] = (*bytes).into();
                entry["tiles_written"] = (*tiles).into();
                entry["texel_m_at_equator"] = (*texel_m).into();
            }
        }
    }
    // What was written reads back as what was meant.
    let text = serde_json::to_string_pretty(&json).unwrap();
    if Manifest::parse(&text)? != manifest {
        return Err("the manifest does not read back as it was written".into());
    }
    std::fs::write(a.out.join("manifest.json"), text).map_err(|e| e.to_string())?;
    // The README is served beside the tiles, so it names files, not where this machine keeps
    // them.
    let command: Vec<String> = std::env::args()
        .map(|arg| match Path::new(&arg).file_name() {
            Some(name) if arg.contains('/') && !arg.contains(' ') => {
                name.to_string_lossy().into_owned()
            }
            _ => arg,
        })
        .collect();
    std::fs::write(
        a.out.join("README.md"),
        format!(
            "# {} — surface cover pyramid\n\nDerived tiles only. Everything in this folder is \
             made by `tools/body-cover` in the Integrity engine's repository from the source \
             below, and can be deleted and made again:\n\n```\n{}\n```\n\nSource: {}\n\n\
             Attribution: {}\n\nLicence of the source: {}\n\n`manifest.json` says how to read \
             the tiles.\n",
            a.body,
            command
                .iter()
                .map(|c| if c.contains(' ') {
                    format!("\"{c}\"")
                } else {
                    c.clone()
                })
                .collect::<Vec<_>>()
                .join(" "),
            a.source,
            a.attribution,
            a.licence
        ),
    )
    .map_err(|e| e.to_string())?;
    eprintln!("done in {:.0} s", t0.elapsed().as_secs_f64());
    Ok(())
}
