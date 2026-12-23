//! **A body's height field, as the pyramid of tiles the engine streams** (docs/73 §8.3).
//!
//! The input is a global grid of heights above a datum sphere, row 0 against the north pole. It
//! may be Earth's, the Moon's or any other body's; nothing here knows which. Two input forms:
//!
//! ```text
//! --raw-i16-le FILE --width W --height H      one file of little-endian 16-bit counts
//! --tiff-mosaic COLSxROWS FILE...             uncompressed 16-bit strip TIFFs, row-major,
//!                                             north row first, west column first
//! ```
//!
//! and what the counts mean: `--count-m` (metres per count), `--west-deg` (where column 0
//! starts), `--radius-m` (the datum sphere). Output: `--levels A..B` (0 = the input grid, each
//! level half the one before) as `OUT/<level>/<row>/<col>.png`, with `OUT/manifest.json` saying
//! how to read them and `OUT/README.md` saying how they were made.
//!
//! **A measurement of part of a body** (a finer grid over one region) is given as the part
//! it is of a whole grid: `--part-of GWxGH --at COL,ROW` says the input's north-west texel is
//! column `COL`, row `ROW` of a grid `GW × GH` over the whole body, and `--input-level N`
//! gives that grid's number (0 is the grid measured over the whole body; a finer one is
//! negative, each level half the one before). Only tiles the part holds whole, clear of its
//! edges, are written, and the manifest says which. `--add` merges the levels into the
//! `manifest.json` already in `OUT` (which must agree on the datum and the encoding) and
//! adds to its README, so one pyramid can hold several measurements, each with its source.
//! The source data is never altered: a level is the input, or the input reduced.
//!
//! Every level is reduced from the input by `engine::terra::heights` — mean height, and slope
//! variance by the law of total variance — whether or not it is written, so a coarse level knows
//! the roughness of everything below it.

use engine::terra::heights::{self, Encoding, Grid, Level, TILE, TILE_SPAN};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

fn main() {
    if let Err(e) = run() {
        eprintln!("body-heights: {e}");
        std::process::exit(1);
    }
}

#[derive(Default)]
struct Args {
    raw: Option<PathBuf>,
    mosaic: Option<(u32, u32, Vec<PathBuf>)>,
    width: u32,
    height: u32,
    count_m: f64,
    west_deg: f64,
    radius_m: f64,
    step_m: f64,
    levels: (i32, i32),
    /// `(GW, GH, COL, ROW)`: the input is this part of a whole grid.
    part_of: Option<(u32, u32)>,
    at: (u32, u32),
    input_level: i32,
    add: bool,
    out: PathBuf,
    body: String,
    source: String,
    attribution: String,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        count_m: 1.0,
        step_m: 1.0,
        ..Default::default()
    };
    let mut it = std::env::args().skip(1).peekable();
    let need = |it: &mut std::iter::Peekable<std::iter::Skip<std::env::Args>>, k: &str| {
        it.next().ok_or(format!("{k} needs a value"))
    };
    while let Some(k) = it.next() {
        match k.as_str() {
            "--raw-i16-le" => a.raw = Some(need(&mut it, &k)?.into()),
            "--tiff-mosaic" => {
                let v = need(&mut it, &k)?;
                let (c, r) = v.split_once('x').ok_or("--tiff-mosaic wants COLSxROWS")?;
                let (c, r): (u32, u32) = (
                    c.parse().map_err(|_| "bad COLS")?,
                    r.parse().map_err(|_| "bad ROWS")?,
                );
                let mut files = Vec::new();
                while files.len() < (c * r) as usize {
                    files.push(PathBuf::from(need(&mut it, "--tiff-mosaic")?));
                }
                a.mosaic = Some((c, r, files));
            }
            "--width" => a.width = need(&mut it, &k)?.parse().map_err(|_| "bad --width")?,
            "--height" => a.height = need(&mut it, &k)?.parse().map_err(|_| "bad --height")?,
            "--count-m" => a.count_m = need(&mut it, &k)?.parse().map_err(|_| "bad --count-m")?,
            "--west-deg" => {
                a.west_deg = need(&mut it, &k)?.parse().map_err(|_| "bad --west-deg")?
            }
            "--radius-m" => {
                a.radius_m = need(&mut it, &k)?.parse().map_err(|_| "bad --radius-m")?
            }
            "--height-step-m" => {
                a.step_m = need(&mut it, &k)?
                    .parse()
                    .map_err(|_| "bad --height-step-m")?
            }
            "--levels" => {
                let v = need(&mut it, &k)?;
                let (lo, hi) = v.split_once("..").ok_or("--levels wants A..B")?;
                a.levels = (
                    lo.parse().map_err(|_| "bad --levels")?,
                    hi.parse().map_err(|_| "bad --levels")?,
                );
            }
            "--part-of" => {
                let v = need(&mut it, &k)?;
                let (w, h) = v.split_once('x').ok_or("--part-of wants GWxGH")?;
                a.part_of = Some((
                    w.parse().map_err(|_| "bad --part-of")?,
                    h.parse().map_err(|_| "bad --part-of")?,
                ));
            }
            "--at" => {
                let v = need(&mut it, &k)?;
                let (c, r) = v.split_once(',').ok_or("--at wants COL,ROW")?;
                a.at = (
                    c.parse().map_err(|_| "bad --at")?,
                    r.parse().map_err(|_| "bad --at")?,
                );
            }
            "--input-level" => {
                a.input_level = need(&mut it, &k)?
                    .parse()
                    .map_err(|_| "bad --input-level")?
            }
            "--add" => a.add = true,
            "--out" => a.out = need(&mut it, &k)?.into(),
            "--body" => a.body = need(&mut it, &k)?,
            "--source" => a.source = need(&mut it, &k)?,
            "--attribution" => a.attribution = need(&mut it, &k)?,
            other => return Err(format!("unknown argument {other}")),
        }
    }
    if a.raw.is_some() == a.mosaic.is_some() {
        return Err("give exactly one of --raw-i16-le and --tiff-mosaic".into());
    }
    if !(a.radius_m > 0.0) || a.out.as_os_str().is_empty() || a.body.is_empty() {
        return Err("--radius-m, --out and --body are required".into());
    }
    if a.levels.0 > a.levels.1 || a.levels.0 < a.input_level {
        return Err("--levels A..B wants --input-level <= A <= B".into());
    }
    if a.part_of.is_some() && a.raw.is_none() {
        return Err("--part-of is read with --raw-i16-le".into());
    }
    Ok(a)
}

/// What this tool reads of a TIFF: one strip-organised, uncompressed, little-endian image of
/// signed 16-bit samples. Anything else is refused by name.
struct Tiff {
    w: u32,
    h: u32,
    strips: Vec<(u64, u64)>,
    rows_per_strip: u32,
}

fn read_tiff_header(f: &mut std::fs::File, path: &Path) -> Result<Tiff, String> {
    let e = |m: &str| format!("{}: {m}", path.display());
    let mut head = [0u8; 8];
    f.read_exact(&mut head).map_err(|x| e(&x.to_string()))?;
    if &head[..4] != b"II*\0" {
        return Err(e("not a little-endian classic TIFF"));
    }
    let ifd = u32::from_le_bytes(head[4..8].try_into().unwrap()) as u64;
    f.seek(SeekFrom::Start(ifd))
        .map_err(|x| e(&x.to_string()))?;
    let mut n = [0u8; 2];
    f.read_exact(&mut n).map_err(|x| e(&x.to_string()))?;
    let mut entries = vec![0u8; u16::from_le_bytes(n) as usize * 12];
    f.read_exact(&mut entries).map_err(|x| e(&x.to_string()))?;
    let (mut w, mut h, mut bits, mut comp, mut fmt, mut rps) = (0u32, 0u32, 0u32, 0u32, 1u32, 0u32);
    let (mut offs, mut lens) = ((0u16, 0u32, 0u32), (0u16, 0u32, 0u32));
    for c in entries.chunks(12) {
        let tag = u16::from_le_bytes([c[0], c[1]]);
        let typ = u16::from_le_bytes([c[2], c[3]]);
        let count = u32::from_le_bytes(c[4..8].try_into().unwrap());
        let value = if typ == 3 && count == 1 {
            u16::from_le_bytes([c[8], c[9]]) as u32
        } else {
            u32::from_le_bytes(c[8..12].try_into().unwrap())
        };
        match tag {
            256 => w = value,
            257 => h = value,
            258 => bits = value,
            259 => comp = value,
            273 => offs = (typ, count, value),
            278 => rps = value,
            279 => lens = (typ, count, value),
            339 => fmt = value,
            322 | 324 => return Err(e("tiled TIFFs are not read; strips only")),
            _ => {}
        }
    }
    if bits != 16 || comp != 1 || fmt != 2 {
        return Err(e(&format!(
            "wants uncompressed signed 16-bit samples; found {bits} bits, compression {comp}, \
             sample format {fmt}"
        )));
    }
    let mut table = |(typ, count, value): (u16, u32, u32)| -> Result<Vec<u64>, String> {
        let width = match typ {
            3 => 2,
            4 => 4,
            _ => return Err(e("strip table of an unexpected type")),
        };
        if count as usize * width <= 4 {
            return Ok(vec![value as u64]);
        }
        let mut raw = vec![0u8; count as usize * width];
        f.seek(SeekFrom::Start(value as u64))
            .map_err(|x| e(&x.to_string()))?;
        f.read_exact(&mut raw).map_err(|x| e(&x.to_string()))?;
        Ok(raw
            .chunks(width)
            .map(|b| match width {
                2 => u16::from_le_bytes([b[0], b[1]]) as u64,
                _ => u32::from_le_bytes(b.try_into().unwrap()) as u64,
            })
            .collect())
    };
    let (o, l) = (table(offs)?, table(lens)?);
    if o.len() != l.len() || o.is_empty() || rps == 0 {
        return Err(e("no usable strip table"));
    }
    Ok(Tiff {
        w,
        h,
        strips: o.into_iter().zip(l).collect(),
        rows_per_strip: rps,
    })
}

fn load(a: &Args) -> Result<(u32, u32, Vec<f32>), String> {
    if let Some(path) = &a.raw {
        let (w, h) = (a.width, a.height);
        if w == 0 || h == 0 {
            return Err("--raw-i16-le needs --width and --height".into());
        }
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if bytes.len() != w as usize * h as usize * 2 {
            return Err(format!(
                "{}: {} bytes is not {w} x {h} 16-bit samples",
                path.display(),
                bytes.len()
            ));
        }
        let v = bytes
            .chunks_exact(2)
            .map(|b| (i16::from_le_bytes([b[0], b[1]]) as f64 * a.count_m) as f32)
            .collect();
        return Ok((w, h, v));
    }
    let (cols, rows, files) = a.mosaic.as_ref().unwrap();
    let mut out: Vec<f32> = Vec::new();
    let (mut tw, mut th) = (0u32, 0u32);
    for (k, path) in files.iter().enumerate() {
        let mut f = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let t = read_tiff_header(&mut f, path)?;
        if k == 0 {
            (tw, th) = (t.w, t.h);
            out = vec![0f32; (tw * cols) as usize * (th * rows) as usize];
        } else if (t.w, t.h) != (tw, th) {
            return Err(format!("{}: the pieces differ in size", path.display()));
        }
        let (col, row) = (k as u32 % cols, k as u32 / cols);
        let full_w = (tw * cols) as usize;
        let mut buf = Vec::new();
        let mut y = 0u32;
        for &(off, len) in &t.strips {
            buf.resize(len as usize, 0);
            f.seek(SeekFrom::Start(off)).map_err(|e| e.to_string())?;
            f.read_exact(&mut buf)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            for line in buf
                .chunks_exact(tw as usize * 2)
                .take(t.rows_per_strip as usize)
            {
                let at = (row * th + y) as usize * full_w + (col * tw) as usize;
                for (x, b) in line.chunks_exact(2).enumerate() {
                    out[at + x] = (i16::from_le_bytes([b[0], b[1]]) as f64 * a.count_m) as f32;
                }
                y += 1;
            }
        }
        if y != th {
            return Err(format!("{}: read {y} rows of {th}", path.display()));
        }
        eprintln!("  read {}", path.display());
    }
    Ok((tw * cols, th * rows, out))
}

fn write_tile(path: &Path, rgb: &[u8]) -> Result<u64, String> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), TILE_SPAN, TILE_SPAN);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Best);
    let mut w = enc.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(rgb).map_err(|e| e.to_string())?;
    w.finish().map_err(|e| e.to_string())?;
    Ok(std::fs::metadata(path).map_or(0, |m| m.len()))
}

fn run() -> Result<(), String> {
    let a = parse()?;
    let enc = Encoding {
        height_step_m: a.step_m,
    };
    let t0 = std::time::Instant::now();
    let (w, h, heights) = load(&a)?;
    let (lo, hi) = heights
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    eprintln!(
        "{}: {w} x {h} heights, {lo} to {hi} m, read in {:.0} s",
        a.body,
        t0.elapsed().as_secs_f64()
    );
    if (lo as f64 / a.step_m) < i16::MIN as f64 || (hi as f64 / a.step_m) > i16::MAX as f64 {
        return Err(format!(
            "heights {lo}..{hi} m do not fit 16 bits at {} m a count",
            a.step_m
        ));
    }
    let mut level = match a.part_of {
        None => Level::measured(
            Grid {
                w,
                h,
                west_deg: a.west_deg,
                radius_m: a.radius_m,
            },
            heights,
        ),
        Some((gw, gh)) => {
            if a.at.0 + w > gw || a.at.1 + h > gh {
                return Err(format!(
                    "a part {w} x {h} at {},{} does not fit a grid {gw} x {gh}",
                    a.at.0, a.at.1
                ));
            }
            Level::measured_part(
                Grid {
                    w: gw,
                    h: gh,
                    west_deg: a.west_deg,
                    radius_m: a.radius_m,
                },
                (a.at.0, a.at.1, w, h),
                heights,
            )
        }
    };
    let mut written = Vec::new();
    for l in a.input_level..=a.levels.1 {
        if l > a.input_level {
            let t = std::time::Instant::now();
            level = level.reduce().ok_or(format!(
                "level {} ({} x {}) cannot be halved",
                l - 1,
                level.grid.w,
                level.grid.h
            ))?;
            eprintln!(
                "  level {l}: {} x {} reduced in {:.1} s",
                level.grid.w,
                level.grid.h,
                t.elapsed().as_secs_f64()
            );
        }
        if l < a.levels.0 {
            continue;
        }
        let (tx_n, ty_n) = heights::tiles_of(&level.grid);
        // The tiles to write, `(first row, last row, first column, last column)`: all of a
        // whole grid; of a part, those it holds whole with their apron (the row north, the
        // column east) and one texel more, so no written slope variance was differenced
        // against the part's own edge.
        let (ty0, ty1, tx0, tx1) = match level.part {
            None => (0, ty_n - 1, 0, tx_n - 1),
            Some((x0, y0, pw, ph)) => {
                let ty0 = (y0 + 2).div_ceil(TILE);
                let tx0 = x0.div_ceil(TILE);
                let ty_end = (y0 + ph) / TILE;
                let tx_end = (x0 + pw).saturating_sub(2) / TILE;
                if ty_end <= ty0 || tx_end <= tx0 {
                    return Err(format!("level {l}: the part holds no whole tile"));
                }
                (ty0, ty_end - 1, tx0, tx_end - 1)
            }
        };
        let ty_from = ty0;
        let (ty_n, tx_range) = (ty1 + 1, tx0..=tx1);
        // Tile rows are independent: share them among the machine's threads.
        for ty in ty_from..ty_n {
            let dir = a.out.join(l.to_string()).join(ty.to_string());
            std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let next = std::sync::atomic::AtomicU32::new(ty_from);
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let (level_ref, out_dir) = (&level, &a.out);
        let sizes: Vec<Result<u64, String>> = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..threads)
                .map(|_| {
                    scope.spawn(|| {
                        let mut bytes = 0u64;
                        loop {
                            let ty = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            if ty >= ty_n {
                                return Ok(bytes);
                            }
                            let dir = out_dir.join(l.to_string()).join(ty.to_string());
                            for tx in tx_range.clone() {
                                let rgb = heights::tile_bytes(level_ref, enc, tx, ty);
                                bytes += write_tile(&dir.join(format!("{tx}.png")), &rgb)?;
                            }
                        }
                    })
                })
                .collect();
            workers.into_iter().map(|w| w.join().unwrap()).collect()
        });
        let mut bytes = 0u64;
        for s in sizes {
            bytes += s?;
        }
        let texel_m = level.grid.texel_m(level.grid.h / 2);
        let var_max = level.slope_var.iter().fold(0f32, |m, &v| m.max(v));
        eprintln!(
            "  level {l}: {} tiles, {:.1} MB, largest slope variance {var_max:.4}",
            (tx1 - tx0 + 1) * (ty1 - ty0 + 1),
            bytes as f64 / 1e6
        );
        let mut entry = serde_json::json!({
            "level": l, "width": level.grid.w, "height": level.grid.h,
            "tiles_across": tx_n, "tiles_down": heights::tiles_of(&level.grid).1,
            "texel_m_at_equator": texel_m[1], "bytes": bytes,
        });
        if level.part.is_some() {
            entry["held"] = serde_json::json!({ "rows": [ty0, ty1], "cols": [tx0, tx1] });
            entry["source"] = serde_json::json!(a.source);
        }
        written.push(entry);
    }
    let command: Vec<String> = std::env::args()
        .map(|arg| match Path::new(&arg).file_name() {
            Some(name) if arg.contains('/') => name.to_string_lossy().into_owned(),
            _ => arg,
        })
        .collect();
    if a.add {
        // Into a pyramid that exists: the same datum and encoding, or nothing is written.
        let path = a.out.join("manifest.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut m: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let same = m["datum_radius_m"].as_f64() == Some(a.radius_m)
            && m["west_deg"].as_f64() == Some(a.west_deg)
            && m.pointer("/texel/height/step_m").and_then(|x| x.as_f64()) == Some(a.step_m)
            && m.pointer("/tile/texels").and_then(|x| x.as_u64()) == Some(TILE as u64);
        if !same {
            return Err(format!(
                "{}: its datum, first column, height step or tile is not this run's",
                path.display()
            ));
        }
        let levels = m["levels"].as_array_mut().ok_or("the manifest has no levels")?;
        for w in &written {
            levels.retain(|l| l["level"] != w["level"]);
        }
        levels.extend(written);
        levels.sort_by_key(|l| l["level"].as_i64().unwrap_or(0));
        let mut more = m["more_sources"].as_array().cloned().unwrap_or_default();
        more.retain(|x| x["source"] != serde_json::json!(a.source));
        more.push(serde_json::json!({ "source": a.source, "attribution": a.attribution }));
        m["more_sources"] = serde_json::Value::Array(more);
        std::fs::write(&path, serde_json::to_string_pretty(&m).unwrap()).map_err(|e| e.to_string())?;
        let readme = a.out.join("README.md");
        let mut text = std::fs::read_to_string(&readme).unwrap_or_default();
        text.push_str(&format!(
            "\n## Added: a finer measurement of part of the body\n\nAlso made by \
             `tools/body-heights`, from the source below, untouched; the levels it wrote \
             say which tiles they hold in `manifest.json`:\n\n```\n{}\n```\n\nSource: \
             {}\n\nAttribution: {}\n",
            command.join(" "),
            a.source,
            a.attribution
        ));
        std::fs::write(&readme, text).map_err(|e| e.to_string())?;
        eprintln!("added in {:.0} s", t0.elapsed().as_secs_f64());
        return Ok(());
    }
    let manifest = serde_json::json!({
        "body": a.body,
        "datum_radius_m": a.radius_m,
        "west_deg": a.west_deg,
        "rows": "north to south",
        "tile": { "texels": TILE, "written": TILE_SPAN,
                  "apron": "row 0 is the row north of the tile; the last column is the column east of it" },
        "texel": { "bytes": 3,
                   "height": { "bytes": "0,1 big-endian two's complement", "step_m": a.step_m },
                   "slope_variance": { "byte": 2, "zero": 0,
                                       "min": heights::VAR_MIN, "max": heights::VAR_MAX,
                                       "scale": "code c>=1 is min*(max/min)^((c-1)/254)" } },
        "path": "<level>/<tile row>/<tile column>.png",
        "levels": written,
        "source": a.source,
        "attribution": a.attribution,
    });
    std::fs::write(
        a.out.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    // The README is served beside the tiles, so it names files, not where this machine keeps
    // them (`command`, above).
    std::fs::write(
        a.out.join("README.md"),
        format!(
            "# {} — height pyramid\n\nDerived tiles only. Everything in this folder is made by \
             `tools/body-heights` in the Integrity engine's repository from the source below, \
             and can be deleted and made again:\n\n```\n{}\n```\n\nSource: {}\n\nAttribution: \
             {}\n\n`manifest.json` says how to read the tiles.\n",
            a.body,
            command.join(" "),
            a.source,
            a.attribution
        ),
    )
    .map_err(|e| e.to_string())?;
    eprintln!("done in {:.0} s", t0.elapsed().as_secs_f64());
    Ok(())
}
