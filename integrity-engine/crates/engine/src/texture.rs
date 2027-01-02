//! Procedural texture generation — **emergent from material optical properties**, with **no external
//! image assets**. Every texture is synthesized from the cited `albedo` / `color_variance` /
//! `metallic`, so the engine has zero licensing exposure. Output is high-res (512²) with a full mip
//! chain — mipmapping is the "let the client scale it down" mechanism. A material's *module* could
//! later override this with a user-supplied (e.g. CC0) image (see `docs/06`, `docs/12`).
//!
//! The look is: base albedo, modulated by tileable multi-octave value noise (grain/mottle) scaled by
//! `color_variance`, with mineral flecks, and bright sparkle specks for metals. All deterministic and
//! seamless (the lattice wraps), so textures tile across terrain without visible seams.

use crate::materials::Material;

pub const TEX_SIZE: usize = 512;

/// A linear RGBA texture with a full mip chain: `mips[0]` is `size × size`, halving to 1×1.
///
/// ★ The colour's levels are kept as they are computed, not as codes of 255: each level is the
/// mean of the level below, so every level has level 0's mean and the 1 × 1 level IS that mean
/// (`every_level_of_every_material_holds_the_grains_mean`). The device holds them as half
/// floats ([`Texture::level_f16`]), which keep a value to one part in 2,048 whatever its size.
pub struct Texture {
    /// Edge length of mip 0. Read by tests; the uploader uses the `TEX_SIZE` constant.
    #[allow(dead_code)]
    pub size: u32,
    pub mips: Vec<Vec<f32>>,
    /// **Tangent-space normal map**, same size and mip chain, RGBA8 with xyz in [0,1] and a=height.
    ///
    /// This is the CHEAP half of surface detail, and the half the engine never had. Relief drawn as
    /// GEOMETRY costs a vertex per feature — 430,080 verts a frame with nothing happening, against the
    /// ~100 texels a crater actually needs. A normal map gives the same close-up appearance for one
    /// texture fetch, so geometry can stay coarse and real texels are spent only where an interaction
    /// is (`docs/44`). Robin, repeatedly: *"we should render texels (which are expensive) ONLY AS
    /// NEEDED for interactions."*
    ///
    /// Derived from the SAME fbm that produces the albedo, so a material's visible grain and its bump
    /// agree by construction rather than being two independent inventions (Law II).
    pub normal_mips: Vec<Vec<u8>>,
}

/// Generate a texture for one material from its optical properties.
pub fn generate(material: &Material) -> Texture {
    let size = TEX_SIZE;
    let seed = material_seed(material);
    let mut level0 = vec![0f32; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let rgb = sample(material, x, y, size, seed);
            let i = (y * size + x) * 4;
            level0[i] = rgb[0].clamp(0.0, 1.0);
            level0[i + 1] = rgb[1].clamp(0.0, 1.0);
            level0[i + 2] = rgb[2].clamp(0.0, 1.0);
            level0[i + 3] = 1.0;
        }
    }
    // Height field from the same noise as the colour, then its gradient -> a tangent-space normal.
    // Central differences on the torus (the noise is seamless), so the map tiles without a seam.
    //
    // COMPUTE IT ONCE. Calling `height_at` per difference recomputes the fbm four times per pixel:
    // 512² × 4 differences × 4 octaves × 24 materials = 100 MILLION noise evaluations at startup, which
    // in wasm hung scene creation outright (the space band never got past "Requesting GPU device…").
    // Filling the field first makes the differences array reads and cuts the noise work 4×.
    let field: Vec<f32> = (0..size * size)
        .map(|i| height_at(material, i % size, i / size, size, seed))
        .collect();
    let h = |x: usize, y: usize| -> f32 { field[y * size + x] };
    let mut nrm = vec![0u8; size * size * 4];
    // Bump strength follows the material's CITED optical roughness: a polished surface has a flat
    // normal map, gravel has a violent one. Not an art dial.
    let strength = 2.0 * material.roughness.clamp(0.0, 1.0);
    for y in 0..size {
        for x in 0..size {
            let (xm, xp) = ((x + size - 1) % size, (x + 1) % size);
            let (ym, yp) = ((y + size - 1) % size, (y + 1) % size);
            let dx = (h(xp, y) - h(xm, y)) * strength;
            let dy = (h(x, yp) - h(x, ym)) * strength;
            // n = normalize(-dh/dx, -dh/dy, 1)
            let inv = 1.0 / (dx * dx + dy * dy + 1.0).sqrt();
            let (nx, ny, nz) = (-dx * inv, -dy * inv, inv);
            let i = (y * size + x) * 4;
            nrm[i] = to_u8(nx * 0.5 + 0.5);
            nrm[i + 1] = to_u8(ny * 0.5 + 0.5);
            nrm[i + 2] = to_u8(nz * 0.5 + 0.5);
            nrm[i + 3] = to_u8(h(x, y) * 0.5 + 0.5); // height, for anyone who wants displacement
        }
    }
    Texture {
        size: size as u32,
        mips: build_means(level0, size),
        normal_mips: build_mips(nrm, size),
    }
}

/// The surface height field a material's relief comes from, in [-1, 1]. Same fbm as the colour, so bump
/// and albedo describe ONE surface.
///
/// **Amplitude comes from ROUGHNESS — the real surface statistic — not from `color_variance`.** Colour
/// variance describes how the material's *colour* varies; roughness describes how its *surface* varies,
/// and it is the latter that has relief. Scaling height by the colour parameter was both wrong in kind
/// and wrong in size: sand's `color_variance` is 0.25 against a roughness of 0.85, so the gradient came
/// out too small to see at all (an 8x amplification of the result was visually indistinguishable).
///
/// **Why this is a model and not a fake** (Law VIII — does it embody the physics or imitate it?): the
/// relief IS there, in the material's grain structure, below any resolution we can afford as geometry.
/// Evaluating light's response to a known sub-resolution surface statistic is what a microfacet model
/// is, and it is Law III's "compute what you can't [simulate]" — not a picture-fixing trick. It stays
/// honest exactly as long as the parameter is the material's own cited roughness and the result would
/// converge to resolved micro-geometry.
fn height_at(material: &Material, x: usize, y: usize, size: usize, seed: u32) -> f32 {
    let (u, v) = (x as f32 / size as f32, y as f32 / size as f32);
    fbm(u, v, seed) * material.roughness.clamp(0.0, 1.0)
}

impl Texture {
    /// Each level's mean colour as the device holds it, from the finest level to the 1 x 1
    /// level that `globe.wgsl` divides a sample by to get the grain.
    pub fn level_means(&self) -> Vec<[f64; 3]> {
        (0..self.mips.len())
            .map(|level| {
                let held = self.level_f16(level);
                let n = (held.len() / 8) as f64;
                let mut sum = [0.0f64; 3];
                for px in held.chunks_exact(8) {
                    for c in 0..3 {
                        sum[c] +=
                            f64::from(f16_value(u16::from_le_bytes([px[c * 2], px[c * 2 + 1]])));
                    }
                }
                sum.map(|s| s / n)
            })
            .collect()
    }

    /// One level of the colour as the device takes it: `Rgba16Float`, little-endian.
    pub fn level_f16(&self, level: usize) -> Vec<u8> {
        self.mips[level]
            .iter()
            .flat_map(|&v| f16_bits(v).to_le_bytes())
            .collect()
    }
}

/// Generate one texture per material (used to fill a GPU texture array).
pub fn generate_all(materials: &[Material]) -> Vec<Texture> {
    materials.iter().map(generate).collect()
}

/// Per-pixel color from the material's properties.
fn sample(material: &Material, x: usize, y: usize, size: usize, seed: u32) -> [f32; 3] {
    let u = x as f32 / size as f32;
    let v = y as f32 / size as f32;

    // Grain/mottle: seamless multi-octave value noise in [-1, 1].
    let n = fbm(u, v, seed);
    // Mineral flecks: a little high-frequency per-pixel spread.
    let fleck = (white(x, y, seed ^ 0x1234_5678) - 0.5) * material.color_variance * 0.5;

    let factor = (1.0 + material.color_variance * n * 0.7 + fleck).clamp(0.2, 1.8);
    let mut rgb = [
        material.albedo[0] * factor,
        material.albedo[1] * factor,
        material.albedo[2] * factor,
    ];

    // Metals: rare bright sparkle specks.
    if material.metallic > 0.5 {
        let s = white(x, y, seed ^ 0x9e37_79b9);
        if s > 0.992 {
            let spark = (s - 0.992) * 60.0;
            rgb[0] += spark;
            rgb[1] += spark;
            rgb[2] += spark;
        }
    }

    [
        rgb[0].clamp(0.0, 1.0),
        rgb[1].clamp(0.0, 1.0),
        rgb[2].clamp(0.0, 1.0),
    ]
}

// --- seamless (tileable) value noise ---

fn hash_lattice(ix: i32, iz: i32, cells: i32, seed: u32) -> f32 {
    let x = ix.rem_euclid(cells) as u32; // wrap → seamless tiling
    let z = iz.rem_euclid(cells) as u32;
    let mut h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(z.wrapping_mul(668_265_263))
        .wrapping_add(seed);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// Per-pixel white noise in [0, 1).
fn white(x: usize, y: usize, seed: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(2_654_435_761)
        .wrapping_add((y as u32).wrapping_mul(40_503))
        .wrapping_add(seed);
    h ^= h >> 15;
    h = h.wrapping_mul(2_246_822_519);
    ((h ^ (h >> 13)) & 0xffff) as f32 / 65535.0
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Seamless value noise: `cells` integer cycles across the [0,1) texture, wrapping at the edge.
fn value_noise(u: f32, v: f32, cells: i32, seed: u32) -> f32 {
    let fu = u * cells as f32;
    let fv = v * cells as f32;
    let x0 = fu.floor() as i32;
    let y0 = fv.floor() as i32;
    let tx = smooth(fu - x0 as f32);
    let ty = smooth(fv - y0 as f32);
    let a = hash_lattice(x0, y0, cells, seed);
    let b = hash_lattice(x0 + 1, y0, cells, seed);
    let c = hash_lattice(x0, y0 + 1, cells, seed);
    let d = hash_lattice(x0 + 1, y0 + 1, cells, seed);
    let top = a + (b - a) * tx;
    let bot = c + (d - c) * tx;
    top + (bot - top) * ty
}

/// Four octaves, normalized to roughly [-1, 1].
fn fbm(u: f32, v: f32, seed: u32) -> f32 {
    let mut n = 0.0;
    let mut amp = 0.5;
    let mut cells = 8;
    for _ in 0..4 {
        n += (value_noise(u, v, cells, seed) * 2.0 - 1.0) * amp;
        amp *= 0.5;
        cells *= 2;
    }
    (n / 0.9375).clamp(-1.0, 1.0)
}

fn material_seed(m: &Material) -> u32 {
    m.id.bytes().fold(0x811c_9dc5u32, |a, b| {
        (a ^ b as u32).wrapping_mul(16_777_619)
    })
}

/// A value as a half float's bits, rounded to the nearest (ties to even).
fn f16_bits(v: f32) -> u16 {
    let x = v.to_bits();
    let sign = ((x >> 16) & 0x8000) as u16;
    let exp = ((x >> 23) & 0xff) as i32;
    let man = x & 0x7f_ffff;
    if exp == 255 {
        return sign | 0x7c00 | if man != 0 { 0x200 } else { 0 };
    }
    let e = exp - 127 + 15;
    if e >= 31 {
        return sign | 0x7c00;
    }
    if e <= 0 {
        if e < -10 {
            return sign;
        }
        let m = man | 0x80_0000;
        let shift = (14 - e) as u32;
        let (kept, rest, mid) = (m >> shift, m & ((1 << shift) - 1), 1 << (shift - 1));
        let up = rest > mid || (rest == mid && kept & 1 == 1);
        return sign | (kept + u32::from(up)) as u16;
    }
    let (kept, rest) = (((e as u32) << 10) | (man >> 13), man & 0x1fff);
    let up = rest > 0x1000 || (rest == 0x1000 && kept & 1 == 1);
    sign | (kept + u32::from(up)) as u16
}

/// The value of a half float's bits.
fn f16_value(bits: u16) -> f32 {
    let (sign, exp, man) = (bits >> 15, (bits >> 10) & 0x1f, f32::from(bits & 0x3ff));
    let v = match exp {
        0 => man * 2f32.powi(-24),
        31 => {
            if man == 0.0 {
                f32::INFINITY
            } else {
                f32::NAN
            }
        }
        e => (1.0 + man / 1024.0) * 2f32.powi(i32::from(e) - 15),
    };
    if sign == 1 {
        -v
    } else {
        v
    }
}

/// The colour's levels down to 1 × 1, each texel the mean of the four below it, unrounded.
fn build_means(level0: Vec<f32>, size: usize) -> Vec<Vec<f32>> {
    let mut mips = vec![level0];
    let mut cur = size;
    while cur > 1 {
        let src = mips.last().unwrap();
        let next = cur / 2;
        let mut dst = vec![0f32; next * next * 4];
        for y in 0..next {
            for x in 0..next {
                for c in 0..4 {
                    let at = |dx: usize, dy: usize| src[((y * 2 + dy) * cur + x * 2 + dx) * 4 + c];
                    dst[(y * next + x) * 4 + c] =
                        (at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) * 0.25;
                }
            }
        }
        mips.push(dst);
        cur = next;
    }
    mips
}

fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Box-filter mip chain down to 1×1. `size` must be a power of two.
///
/// For the normal map's codes. Each level rounds half up, which is a bias of an eighth of a
/// code a level: the colour's levels were made so until 2026-12-28 and their 1 × 1 level,
/// which `globe.wgsl` divides the grain by, stood 1.3 codes over the true mean
/// ([`build_means`] now; docs/46 rows 90 and 118).
fn build_mips(level0: Vec<u8>, size: usize) -> Vec<Vec<u8>> {
    let mut mips = vec![level0];
    let mut cur = size;
    while cur > 1 {
        let src = mips.last().unwrap();
        let next = cur / 2;
        let mut dst = vec![0u8; next * next * 4];
        for y in 0..next {
            for x in 0..next {
                for c in 0..4 {
                    let mut sum = 0u32;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let sx = x * 2 + dx;
                        let sy = y * 2 + dy;
                        sum += src[(sy * cur + sx) * 4 + c] as u32;
                    }
                    dst[(y * next + x) * 4 + c] = ((sum + 2) / 4) as u8;
                }
            }
        }
        mips.push(dst);
        cur = next;
    }
    mips
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Startup budget. Every scene generates these for all materials before its first frame, so a slow
    /// generator does not look slow — it looks like the scene FAILED TO START. That is exactly what
    /// happened: recomputing the fbm per central difference put ~100M noise evaluations in the path and
    /// the space band never got past "Requesting GPU device…".
    #[test]
    fn generation_is_fast_enough_to_run_at_scene_startup() {
        let mats = crate::materials::load();
        let t0 = std::time::Instant::now();
        let all = generate_all(&mats);
        let ms = t0.elapsed().as_millis();
        assert_eq!(all.len(), mats.len());
        assert!(
            ms < 4000,
            "generating {} material textures took {ms} ms natively; wasm is slower still and this runs \
             before the first frame of every scene",
            mats.len()
        );
        eprintln!("generated {} material textures in {ms} ms", mats.len());
    }

    /// Relief must scale with ROUGHNESS (the surface statistic), not `color_variance` (a colour one).
    /// Sand has variance 0.25 and roughness 0.85: driving height from the wrong parameter made the
    /// gradient too small to see, and it was the wrong quantity in kind as well as size.
    #[test]
    fn relief_amplitude_follows_roughness_not_colour_variance() {
        let mats = crate::materials::load();
        let pick = |id: &str| mats.iter().find(|m| m.id == id).expect(id).clone();
        // granite: roughness 0.6, variance 0.40  |  sand: roughness 0.85, variance 0.25
        // Roughness says sand is the rougher surface; colour variance would say the opposite.
        let (granite, sand) = (pick("granite"), pick("sand"));
        assert!(
            sand.roughness > granite.roughness,
            "premise: sand is the rougher SURFACE"
        );
        assert!(
            sand.color_variance < granite.color_variance,
            "premise: but the less varied COLOUR"
        );

        let peak = |m: &crate::materials::Material| -> f32 {
            let t = generate(m);
            let px = &t.normal_mips[0];
            (0..px.len() / 4)
                .map(|i| (px[i * 4 + 3] as f32 / 255.0 * 2.0 - 1.0).abs())
                .fold(0.0f32, f32::max)
        };
        assert!(
            peak(&sand) > peak(&granite),
            "sand must have the greater relief ({} vs {}) — following roughness, not colour variance",
            peak(&sand), peak(&granite)
        );
    }

    /// The point of the normal map: relief WITHOUT geometry. A material's bump must be real (non-flat),
    /// must follow its CITED roughness, and must tile — otherwise the cheap path cannot replace the
    /// expensive one and detail goes back to costing a vertex per feature.
    #[test]
    fn the_normal_map_carries_real_relief_scaled_by_cited_roughness() {
        let mats = crate::materials::load();
        let pick = |id: &str| mats.iter().find(|m| m.id == id).expect(id).clone();
        let (gravel, water) = (pick("gravel"), pick("water"));

        // Mean deviation of the normal's z from 1.0: 0 = perfectly flat, larger = bumpier.
        let bumpiness = |m: &crate::materials::Material| -> f32 {
            let t = generate(m);
            let px = &t.normal_mips[0];
            let n = px.len() / 4;
            let mut acc = 0.0f32;
            for i in 0..n {
                let z = px[i * 4 + 2] as f32 / 255.0 * 2.0 - 1.0;
                acc += (1.0 - z).abs();
            }
            acc / n as f32
        };

        let g = bumpiness(&gravel);
        let w = bumpiness(&water);
        assert!(g > 0.0, "gravel must have a non-flat normal map, got {g}");
        assert!(
            g > w * 2.0,
            "gravel (roughness {}) must be bumpier than water (roughness {}): {g} vs {w}",
            gravel.roughness,
            water.roughness
        );
    }

    /// It must TILE. A seam is instantly visible on ground you are standing on, and the whole point is
    /// covering a large surface from one small texture.
    #[test]
    fn the_normal_map_is_seamless() {
        let mats = crate::materials::load();
        let sand = mats.iter().find(|m| m.id == "sand").expect("sand");
        let t = generate(sand);
        let px = &t.normal_mips[0];
        let sz = TEX_SIZE;
        let at = |x: usize, y: usize| -> [u8; 3] {
            let i = (y * sz + x) * 4;
            [px[i], px[i + 1], px[i + 2]]
        };
        // Opposite edges must be near-identical: they are neighbours once tiled.
        for y in (0..sz).step_by(37) {
            let (l, r) = (at(0, y), at(sz - 1, y));
            for c in 0..3 {
                assert!(
                    (l[c] as i32 - r[c] as i32).abs() < 40,
                    "vertical seam at y={y}, channel {c}: {} vs {}",
                    l[c],
                    r[c]
                );
            }
        }
    }

    /// Bump and albedo must describe ONE surface — they come from the same fbm, so a bump ridge is where
    /// the colour varies. Two independent noises would look like two overlaid materials (Law II).
    #[test]
    fn bump_and_albedo_describe_the_same_surface() {
        let mats = crate::materials::load();
        let granite = mats.iter().find(|m| m.id == "granite").expect("granite");
        let t = generate(granite);
        let sz = TEX_SIZE;
        // Deviation must be measured against the material's OWN mean brightness, not mid-grey: a dark
        // material's every texel is below 128, so comparing to 128 measures the albedo, not the noise.
        // (That mistake made this test fail while the implementation was correct.)
        let mean: f32 = {
            let px = &t.mips[0];
            let n = px.len() / 4;
            (0..n).map(|i| px[i * 4] * 255.0).sum::<f32>() / n as f32
        };
        let (mut n, mut agree) = (0, 0);
        for i in (0..sz * sz).step_by(101) {
            let h = t.normal_mips[0][i * 4 + 3] as f32 - 128.0;
            let c = t.mips[0][i * 4] * 255.0 - mean;
            if h.abs() > 4.0 && c.abs() > 4.0 {
                n += 1;
                if (h > 0.0) == (c > 0.0) {
                    agree += 1;
                }
            }
        }
        assert!(n > 50, "not enough varying texels to judge ({n})");
        assert!(
            agree as f32 / n as f32 > 0.75,
            "height and albedo disagree on {}% of texels — they are not one surface",
            100 - 100 * agree / n
        );
    }

    use super::*;
    use crate::materials;

    fn mean_rgb(tex: &Texture) -> [f32; 3] {
        let px = &tex.mips[0];
        let n = (px.len() / 4) as f32;
        let mut s = [0.0f32; 3];
        for chunk in px.chunks_exact(4) {
            s[0] += chunk[0];
            s[1] += chunk[1];
            s[2] += chunk[2];
        }
        [s[0] / n, s[1] / n, s[2] / n]
    }

    /// ★ **THE GRAIN HAS A UNIT MEAN AT EVERY LEVEL, FOR EVERY MATERIAL** (docs/46 row 118,
    /// 2026-12-28). The shader shows a surface as its material's colour times the grain: a
    /// sample of the texture over the 1 x 1 level. So the grain's mean over a tile is each
    /// level's mean over the 1 x 1 level, and it is one only if every level holds the mean
    /// of the level below. Eight-bit levels each rounded half up did not: grass green's
    /// finest level was 0.9638 of its 1 x 1 level, and every dark surface on every body was
    /// shaded low by about a count and a third of its own value.
    #[test]
    fn every_level_of_every_material_holds_the_grains_mean() {
        let mats = materials::load();
        let mut worst = (0.0f64, String::new());
        for m in &mats {
            let means = generate(m).level_means();
            let top = *means.last().expect("a 1 x 1 level");
            for (level, mean) in means.iter().enumerate() {
                for c in 0..3 {
                    // The shader's own floor under the divisor.
                    let over = top[c].max(1.0 / 255.0);
                    if mean[c] <= 0.0 && top[c] <= 0.0 {
                        continue;
                    }
                    let off = (mean[c] / over - 1.0).abs();
                    if off > worst.0 {
                        worst = (
                            off,
                            format!(
                                "{} level {level} band {c}: mean {:.6} over the 1 x 1 level's {:.6}",
                                m.id, mean[c], over
                            ),
                        );
                    }
                }
            }
        }
        println!("worst: {} ({:.4} % off one)", worst.1, worst.0 * 100.0);
        assert!(
            worst.0 <= 1.0e-3,
            "{} ({:.3} % off one)",
            worst.1,
            worst.0 * 100.0
        );
    }

    /// A half float's bits are the nearest half float, and read back as it.
    #[test]
    fn a_half_float_is_the_nearest_one() {
        for (v, bits) in [
            (0.0f32, 0x0000u16),
            (1.0, 0x3c00),
            (0.5, 0x3800),
            (-2.0, 0xc000),
            (65504.0, 0x7bff),
            (1.0e-5, 0x00a8),
            (0.1, 0x2e66),
        ] {
            assert_eq!(f16_bits(v), bits, "{v}");
        }
        for i in 1..4000 {
            let v = i as f32 / 4000.0;
            let back = f16_value(f16_bits(v));
            assert!(
                (back / v - 1.0).abs() <= 1.0 / 2048.0,
                "{v} read back {back}"
            );
        }
    }

    #[test]
    fn texture_has_size_and_full_mip_chain() {
        let mats = materials::load();
        let tex = generate(&mats[materials::index_of(&mats, "granite")]);
        assert_eq!(tex.size as usize, TEX_SIZE);
        assert_eq!(tex.mips[0].len(), TEX_SIZE * TEX_SIZE * 4);
        // 512 -> 256 -> ... -> 1 is 10 levels.
        assert_eq!(tex.mips.len(), (TEX_SIZE as f32).log2() as usize + 1);
        assert_eq!(tex.mips.last().unwrap().len(), 4, "last mip is 1x1 RGBA");
    }

    #[test]
    fn mean_color_tracks_albedo() {
        let mats = materials::load();
        for id in ["granite", "dirt", "grass"] {
            let m = &mats[materials::index_of(&mats, id)];
            let mean = mean_rgb(&generate(m));
            for (c, &mc) in mean.iter().enumerate() {
                assert!(
                    (mc - m.albedo[c]).abs() < 0.12,
                    "{id} channel {c}: texture mean {mc} vs albedo {}",
                    m.albedo[c]
                );
            }
        }
    }

    #[test]
    fn different_materials_look_different() {
        let mats = materials::load();
        let g = mean_rgb(&generate(&mats[materials::index_of(&mats, "granite")]));
        let gr = mean_rgb(&generate(&mats[materials::index_of(&mats, "grass")]));
        let diff = (g[0] - gr[0]).abs() + (g[1] - gr[1]).abs() + (g[2] - gr[2]).abs();
        assert!(diff > 0.1, "granite and grass textures should differ");
    }

    #[test]
    fn texture_has_variation() {
        // A material with color_variance > 0 must not be a flat color.
        let mats = materials::load();
        let tex = generate(&mats[materials::index_of(&mats, "granite")]);
        let px = &tex.mips[0];
        let lum = |c: &[f32]| 255.0 * (0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]);
        let vals: Vec<f32> = px.chunks_exact(4).map(lum).collect();
        let mean = vals.iter().sum::<f32>() / vals.len() as f32;
        let var = vals.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / vals.len() as f32;
        assert!(
            var > 1.0,
            "granite texture should have luminance variation (var={var})"
        );
    }
}
