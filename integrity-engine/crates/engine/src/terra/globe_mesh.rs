//! docs/43 Phase 3 — a displaced cube-sphere globe mesh (the Google-Earth surface). Six cube faces, each a
//! res×res grid projected to the sphere, every vertex displaced radially by the sampled surface offset and
//! colored by its biome albedo. Normals are computed from the displaced grid so relief reads as shaded terrain.
//! Pure geometry (compiles native + wasm); emits the shared `mesher::Vertex` so it uses the space vertex layout.

use crate::mesher::{Mesh, Vertex};
use glam::{DVec3, Vec3};

/// (outward normal, right tangent, up tangent) for the 6 cube faces — one consistent basis per face.
const FACES: [([f64; 3], [f64; 3], [f64; 3]); 6] = [
    ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]), // +X
    ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]), // -X
    ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]), // +Y
    ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), // -Y
    ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),  // +Z
    ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), // -Z
];

/// Build the globe surface. `res` = grid points per cube-face edge; `r_disp` = the sphere radius in display
/// units; `sample(dir)` answers what the surface IS at a unit direction — the caller (Terra) reads the
/// rasters there (land biome + elevation lift, or ocean-floor depth).
pub fn build_globe(res: usize, r_disp: f64, sample: impl Fn(DVec3) -> SurfaceSample) -> Mesh {
    assert!(res >= 2);
    let mut vertices: Vec<Vertex> = Vec::with_capacity(6 * res * res);
    let mut indices: Vec<u32> = Vec::with_capacity(6 * (res - 1) * (res - 1) * 6);

    for (n, right, up) in FACES.iter() {
        let base = vertices.len() as u32;
        let (n, right, up) = (
            DVec3::from_array(*n),
            DVec3::from_array(*right),
            DVec3::from_array(*up),
        );
        // Positions + directions for this face's grid.
        let mut pos = vec![Vec3::ZERO; res * res];
        let mut dirs = vec![DVec3::ZERO; res * res];
        let mut cols = vec![[0f32; 3]; res * res];
        // Which material each vertex is made OF — the shader picks its relief layer with it.
        let mut mats = vec![0u32; res * res];
        // The unresolved residual each vertex carries (docs/63). This builder does not run the
        // appearance integral, so it passes through whatever the sampler reported.
        let mut roughs = vec![0f32; res * res];
        for j in 0..res {
            for i in 0..res {
                let u = -1.0 + 2.0 * i as f64 / (res - 1) as f64;
                let v = -1.0 + 2.0 * j as f64 / (res - 1) as f64;
                let dir = (n + right * u + up * v).normalize();
                let s = sample(dir);
                let p = dir * (r_disp + s.offset);
                dirs[j * res + i] = dir;
                pos[j * res + i] = Vec3::new(p.x as f32, p.y as f32, p.z as f32);
                cols[j * res + i] = s.albedo;
                mats[j * res + i] = s.material;
                roughs[j * res + i] = s.rough;
            }
        }
        // Vertices — normals from central differences of the DISPLACED grid (relief shading); edges fall back
        // to the sphere normal. Flip to outward if the cross product points inward.
        for j in 0..res {
            for i in 0..res {
                let d = dirs[j * res + i];
                let sphere_n = Vec3::new(d.x as f32, d.y as f32, d.z as f32);
                let nrm = if i > 0 && i < res - 1 && j > 0 && j < res - 1 {
                    let du = pos[j * res + i + 1] - pos[j * res + i - 1];
                    let dv = pos[(j + 1) * res + i] - pos[(j - 1) * res + i];
                    let mut nn = du.cross(dv).normalize_or_zero();
                    if nn == Vec3::ZERO {
                        nn = sphere_n;
                    }
                    if nn.dot(sphere_n) < 0.0 {
                        nn = -nn;
                    }
                    nn
                } else {
                    sphere_n
                };
                vertices.push(Vertex {
                    pos: pos[j * res + i].to_array(),
                    nrm: nrm.to_array(),
                    col: cols[j * res + i],
                    mat: mats[j * res + i],
                    rough: roughs[j * res + i],
                });
            }
        }
        // Two triangles per grid quad, wound CCW as seen from outside (matches cull_mode Back).
        for j in 0..res - 1 {
            for i in 0..res - 1 {
                let a = base + (j * res + i) as u32;
                let b = base + (j * res + i + 1) as u32;
                let c = base + ((j + 1) * res + i + 1) as u32;
                let d = base + ((j + 1) * res + i) as u32;
                indices.extend_from_slice(&[a, c, b, a, d, c]);
            }
        }
    }
    Mesh { vertices, indices }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globe_counts_and_indices_are_well_formed() {
        let res = 8;
        let m = build_globe(res, 1.0, |_| SurfaceSample::flat([0.5, 0.5, 0.5], 0.0, 0));
        assert_eq!(m.vertices.len(), 6 * res * res, "6 faces × res² vertices");
        assert_eq!(
            m.indices.len(),
            6 * (res - 1) * (res - 1) * 6,
            "2 tris × 3 idx per quad"
        );
        let n = m.vertices.len() as u32;
        assert!(
            m.indices.iter().all(|&i| i < n),
            "every index references a real vertex"
        );
    }

    #[test]
    fn undisplaced_globe_is_a_unit_sphere_with_outward_normals() {
        // A zero-offset sampler must yield a sphere of the given radius, with every normal pointing outward
        // (positive dot with the position) so the lit shader shades the day side, not the interior.
        let r = 2.5;
        let m = build_globe(6, r, |_| SurfaceSample::flat([1.0, 0.0, 0.0], 0.0, 0));
        for v in &m.vertices {
            let p = Vec3::from_array(v.pos);
            assert!(
                (p.length() - r as f32).abs() < 1e-4,
                "radius {} != {}",
                p.length(),
                r
            );
            let nrm = Vec3::from_array(v.nrm);
            assert!(nrm.dot(p.normalize()) > 0.5, "normal must point outward");
        }
    }

    #[test]
    fn displacement_pushes_vertices_outward_by_the_offset() {
        // A face-centre sample gets a positive offset; that vertex must sit at radius r + off along its dir.
        let m = build_globe(3, 1.0, |dir| {
            let off = if dir.x > 0.9 { 0.3 } else { 0.0 };
            SurfaceSample::flat([0.0, 0.0, 0.0], off, 0)
        });
        let max_r = m
            .vertices
            .iter()
            .map(|v| Vec3::from_array(v.pos).length())
            .fold(0.0f32, f32::max);
        assert!(
            (max_r - 1.3).abs() < 1e-3,
            "displaced apex radius {max_r} != 1.3"
        );
    }
}

/// **What a body's surface IS at one direction** — the answer every surface mesh builder here is
/// built from.
///
/// It was a bare `([f32; 3], f64, u32)` tuple until the appearance integral needed a fourth member
/// (docs/63). A tuple that has to grow is a struct that was not written down yet, and this one is
/// passed through three builders and two scenes, where a silently reordered pair of `f64`s would
/// compile perfectly and put the ground in the wrong place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceSample {
    /// **The footprint's integrated albedo**, per channel, in season: below the appearance integral one
    /// material's flat colour; where the integral runs, the fraction-weighted MIXTURE over the patch this
    /// vertex stands for.
    ///
    /// ★ An ABSOLUTE colour, and it was not always (docs/46 row 90). It was once discarded by the shader
    /// because the texture already carried the material's albedo and multiplying two albedos squares
    /// one; it then became a RATIO against this vertex's dominant material — which the shader multiplied
    /// by the texture of the TRIANGLE's flat material, so across a class boundary a footprint's colour
    /// was formed against one material and shown through another's: pink wedges along a mesh ring from
    /// 7 km. Now the vertex says what colour the ground is and the texture contributes only unit-mean
    /// grain about its own mean (`globe.wgsl`). Interpolating absolute albedos across a triangle is the
    /// integral's own linearity.
    pub albedo: [f32; 3],
    /// Radial offset above the sea-level sphere, in DISPLAY units.
    pub offset: f64,
    /// The material whose texture layer the shader samples — the largest share where there is a mixture.
    pub material: u32,
    /// **RMS slope angle (rad) the mesh is not showing** — see [`crate::mesher::Vertex::rough`].
    /// Zero is "this builder resolves its own surface, or has not measured the residual", never a
    /// claim that real ground is glassy.
    pub rough: f32,
    /// **What to add to `offset` to read the surface's SLOPE for light**, display units (docs/46
    /// row 103): the body's height field reconstructed smoothly, less the same samples as the
    /// ground reads them. The vertex stands at `offset`; its normal is formed from
    /// `offset + lit`. Zero wherever the ground's own reading is already the smooth one.
    pub lit: f64,
}

impl SurfaceSample {
    /// A sample with no measured sub-mesh residual — the shading it produces is exactly Lambert, as
    /// it was before the integral existed.
    pub fn flat(albedo: [f32; 3], offset: f64, material: u32) -> SurfaceSample {
        SurfaceSample {
            albedo,
            offset,
            material,
            rough: 0.0,
            lit: 0.0,
        }
    }
}

/// ★★ **ONE ORDER FOR THE CONSTITUENTS OF A MIXTURE** (docs/46 row 53, second opening). The larger
/// share ranks first; an EQUAL share ranks the lower material index first. Every question of the form
/// *"which single material stands for this ground"* — the mesh's relief layer, the appearance
/// integral's texture layer, the model's ground height that the camera, the flora and the cannon stand
/// on — sorts by this one comparator, because the data contains exact ties: IGBP class 11 (permanent
/// wetland) is declared `water 0.5 + grass 0.5`, and at Galway the mesh broke that tie one way
/// (`max_by` keeps the LAST maximum: grass, +4.787 m of relief) while `ground_disp_at` broke it the
/// other (`first()`: water, "the sea is flat") — so a 2 m eye was placed 2.79 m UNDER the ground it was
/// drawn into.
///
/// The tie-break is an ORDER, not physics: a class that is half water and half grass has no single
/// material, and the honest answer is relief from the MIXTURE — a modelling decision recorded as an IOU
/// in row 53, not taken here. What this guarantees is Law II's minimum: one question, one answer.
pub fn share_order(a: &(usize, f32), b: &(usize, f32)) -> std::cmp::Ordering {
    b.1.total_cmp(&a.1).then(a.0.cmp(&b.0))
}

/// **The single material that stands for a mixture**, by [`share_order`] — `None` only for an empty
/// mixture. Order-independent: the same constituents in any listed order name the same material.
pub fn dominant_constituent(mix: &[(usize, f32)]) -> Option<usize> {
    mix.iter().min_by(|a, b| share_order(a, b)).map(|&(m, _)| m)
}

#[cfg(test)]
mod constituent_tests {
    use super::{dominant_constituent, share_order};

    /// The wetland class as the shipped Earth declares it: an exact tie. `first()` and `max_by` were
    /// the two answers; this is the one.
    #[test]
    fn a_tie_names_the_same_material_whichever_way_it_is_listed() {
        let (water, grass) = (36usize, 14usize);
        let listed = [(water, 0.5f32), (grass, 0.5)];
        let reversed = [(grass, 0.5f32), (water, 0.5)];
        assert_eq!(dominant_constituent(&listed), Some(grass));
        assert_eq!(dominant_constituent(&reversed), Some(grass));
        // And the two old idioms disagree on exactly this input, which is why it was invisible
        // everywhere a class has a strict majority.
        assert_ne!(
            listed.first().map(|&(m, _)| m),
            listed
                .iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|&(m, _)| m),
            "if these agree the data no longer holds the tie this test is about"
        );
    }

    #[test]
    fn a_strict_majority_wins_regardless_of_index() {
        assert_eq!(dominant_constituent(&[(36, 0.3), (14, 0.7)]), Some(14));
        assert_eq!(dominant_constituent(&[(3, 0.6), (14, 0.4)]), Some(3));
        assert_eq!(dominant_constituent(&[]), None);
    }

    /// The sort the appearance integral orders its mixture by IS this comparator, so `mix[0]` (the
    /// shader's texture layer) and the dominant constituent cannot name different materials.
    #[test]
    fn sorting_by_the_order_puts_the_dominant_constituent_first() {
        let mut mix = vec![(12usize, 0.2f32), (36, 0.4), (14, 0.4)];
        mix.sort_by(share_order);
        assert_eq!(mix[0].0, dominant_constituent(&mix).unwrap());
        assert_eq!(mix[0].0, 14, "equal shares: the lower index ranks first");
    }
}

/// **THE surface sampler: one answer to "what is this body's surface in direction `dir`?"**
/// (albedo, radial offset in display units, material index). The globe mesh builder, Terra's
/// ground cap and the space band's descent-corridor cap all sample the surface through this one
/// struct, so no two renders of one body can disagree about its continents, coastlines or
/// elevation (Law II). The rasters and biome→material map come from the body definition.
pub struct SurfaceSampler<'a> {
    mats: &'a [crate::materials::Material],
    biome_mix: &'a [Vec<(usize, f32)>],
    landmask: Option<&'a crate::terra::raster::Raster>,
    elevation: Option<&'a crate::terra::raster::Raster>,
    landcover: Option<&'a crate::terra::raster::Raster>,
    elev_range: [f64; 2],
    /// metres → display units for the radial offset.
    ds: f64,
    /// the declared relief exaggeration.
    exag: f64,
    water_idx: usize,
    /// ★★ **WHAT HAS BEEN DUG OUT OF IT** (docs/46 row 54) — and `r_disp`, because a sink is a
    /// fraction of the body's radius and an offset is in display units.
    ///
    /// This is the whole of the crater as far as any surface is concerned. It lives here rather than in
    /// a shader so that the ENGINE's answer for "how high is the ground at this direction" has the bowl
    /// in it — which is what lets something stand in a crater instead of floating at the pristine
    /// radius (Robin: *"the renderer should be blissfully free of these calculations"*).
    excavation: crate::damage::Excavation,
    r_disp: f64,
    /// **When this surface is being drawn**, Unix seconds — so what grows here can answer for the
    /// season it is actually in. `None` means "no clock supplied": every material answers with its
    /// summer self, which is what a body with no orbit should do.
    epoch_s: Option<f64>,
    /// The ocean's level above the datum sphere (docs/46 row 93); the water rests on the ground
    /// up to it.
    sea_level_m: f64,
}

impl<'a> SurfaceSampler<'a> {
    /// Tell this surface WHEN it is being drawn, so what grows on it can answer for the season.
    /// Without it every material answers with its summer self.
    pub fn at_epoch(mut self, unix_s: f64) -> Self {
        self.epoch_s = Some(unix_s);
        self
    }

    /// **Tell this surface what has been dug out of it** (docs/46 row 54). `Excavation::NONE` is the
    /// pristine case and costs nothing, so an unstruck body needs no branch anywhere.
    pub fn excavated_by(mut self, exc: crate::damage::Excavation, r_disp: f64) -> Self {
        self.excavation = exc;
        self.r_disp = r_disp;
        self
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        mats: &'a [crate::materials::Material],
        biome_mix: &'a [Vec<(usize, f32)>],
        landmask: Option<&'a crate::terra::raster::Raster>,
        elevation: Option<&'a crate::terra::raster::Raster>,
        landcover: Option<&'a crate::terra::raster::Raster>,
        elev_range: [f64; 2],
        ds: f64,
        exag: f64,
    ) -> SurfaceSampler<'a> {
        let water_idx = crate::materials::index_of(mats, "water");
        SurfaceSampler {
            excavation: crate::damage::Excavation::NONE,
            r_disp: 0.0,
            epoch_s: None,
            mats,
            biome_mix,
            landmask,
            elevation,
            landcover,
            elev_range,
            ds,
            exag,
            water_idx,
            sea_level_m: 0.0,
        }
    }

    /// The level of this body's ocean, metres above its datum sphere (the body definition's
    /// `sea_level_m`; 0 for Earth). Water rests on the ground up to it (docs/46 row 93).
    pub fn with_sea_level(mut self, sea_level_m: f64) -> Self {
        self.sea_level_m = sea_level_m;
        self
    }

    /// The surface at a unit direction in the BODY frame (the raster's own frame): biome albedo,
    /// radial offset above the sea-level sphere (display units), and the material the ground is
    /// made of there (the shader picks its relief layer with it).
    ///
    /// This is a POINT sample — one land-cover texel, one material. Where a caller draws a patch
    /// bigger than a texel it should integrate instead ([`crate::terra::appearance`]), because a
    /// point sample of a mixture is whichever constituent the probe happened to land on.
    /// **Just which material the ground is, at a direction** — the appearance integral's inner loop.
    ///
    /// [`sample`](Self::sample) also reads the elevation raster and scales it, which an integral over a
    /// footprint would pay for at every one of its probes and then discard, because the probe's height
    /// comes from the caller's own ground function (the one that knows about streamed tiles). Same
    /// rasters, same land test, same biome map — this asks the cheaper half of the question.
    pub fn sample_material(&self, dir: DVec3) -> u32 {
        let (lat, lon) = crate::geo::lat_lon_from_dir(dir);
        self.material_at(lat, lon)
    }

    /// The same answer from a (lat, lon) the caller ALREADY has.
    ///
    /// ★ Measured, not guessed: the appearance integral first asked this through
    /// [`sample_material`](Self::sample_material), which meant every probe ran
    /// `dir → lat/lon → dir → lat/lon` — three trigonometric conversions where one suffices, half a
    /// million times per mesh rebuild. It cost about 110 ms of a 180 ms rebuild.
    pub fn material_at(&self, lat: f64, lon: f64) -> u32 {
        // ★ **Water is where the water's level is above the ground** (docs/46 row 93), not where a
        // 19.5 km mask says so. With no streamed tile in reach this sampler's ground is the raster
        // (bounded by the mask where the mask says sea, see `ground_elev_at`), and the rule is
        // `terra::hydro::surface` — the same one Terra applies with its tiles and relief.
        let e = self.ground_elev_at(lat, lon);
        let level = crate::terra::hydro::local_level(lat, lon, self.sea_level_m);
        if crate::terra::hydro::surface(e, level, || 0.0).1 {
            return self.water_idx as u32;
        }
        self.land_material_at(lat, lon)
    }

    /// The material the land-cover class names here, ignoring any water resting on it — the
    /// class's DOMINANT constituent, by `share_order`, the ONE rule (docs/46 row 53):
    /// `Terra::ground_material_at` routes here, so what the camera stands on and what the mesh
    /// draws name the same material even at a 50/50 tie. The full mixture is what `sample` spends
    /// on colour.
    pub fn land_material_at(&self, lat: f64, lon: f64) -> u32 {
        let biome = self.class_at(lat, lon);
        self.biome_mix
            .get(biome)
            .and_then(|m| dominant_constituent(m))
            .unwrap_or(self.water_idx) as u32
    }

    /// The land-cover CLASS here — the index into the world's declared class mixtures, nearest
    /// texel (a class is categorical, so there is nothing to interpolate). Class 1 where no land
    /// cover is loaded, which is what `land_material_at` always assumed.
    pub fn class_at(&self, lat: f64, lon: f64) -> usize {
        self.landcover.map_or(1, |r| r.biome_at(lat, lon) as usize)
    }

    /// Whether the land mask calls this point sea. The mask is a measured datum at the raster's own
    /// resolution (Natural Earth 1:110 m), kept for one job: where it says sea, the elevation
    /// raster's value there is a coastal texel's mean of hills and sea floor and cannot be the
    /// surface, so the ground is bounded to the water's level (docs/46 row 93). It no longer
    /// decides where water IS — the ground and the water's level do.
    pub fn mask_sea_at(&self, lat: f64, lon: f64) -> bool {
        !self
            .landmask
            .map(|r| r.land_at(lat, lon))
            .unwrap_or_else(|| {
                crate::planet::earth_surface_material(crate::geo::dir_from_lat_lon(lat, lon))
                    == "granite"
            })
    }

    /// The measured ground from the shipped raster alone, metres above the datum sphere, UNCLAMPED
    /// (a sea floor is below zero and the Dead Sea's shore is land below zero), with the mask's
    /// bound applied where the mask says sea.
    pub fn ground_elev_at(&self, lat: f64, lon: f64) -> f64 {
        let e = self.elevation.map_or(0.0, |r| {
            r.elevation_m_at(lat, lon, self.elev_range[0], self.elev_range[1])
        });
        if self.mask_sea_at(lat, lon) {
            e.min(self.sea_level_m)
        } else {
            e
        }
    }

    pub fn sample(&self, dir: DVec3) -> SurfaceSample {
        // ★★ **THE BOWL, SUBTRACTED HERE** (docs/46 row 54). Every surface mesh in the engine is built
        // through this sampler, so stating the excavation once puts it in the globe, the corridor cap
        // and Terra's segment alike — and, because this is the MODEL's answer, in anything that asks
        // where the ground is rather than only in what is drawn. `Excavation::NONE` costs nothing.
        let sunk = self.excavation.sink_at(dir) * self.r_disp;
        let s = self.sample_pristine(dir);
        SurfaceSample {
            offset: s.offset - sunk,
            ..s
        }
    }

    /// The surface as it was before anything struck it.
    fn sample_pristine(&self, dir: DVec3) -> SurfaceSample {
        let (lat, lon) = crate::geo::lat_lon_from_dir(dir);
        // ★ **The water rests on the ground** (docs/46 row 93): the ground is the measured elevation,
        // unclamped, and the surface is water wherever the water's level is above it. This sampler
        // has no streamed tiles and generates no relief, so its ground is the raster's (bounded by the
        // mask where the mask says sea); `terra::hydro::surface` is the one rule, shared with Terra.
        let e = self.ground_elev_at(lat, lon);
        let level = crate::terra::hydro::local_level(lat, lon, self.sea_level_m);
        let (height_m, is_water) = crate::terra::hydro::surface(e, level, || 0.0);
        if !is_water {
            let biome = self.landcover.map_or(1, |r| r.biome_at(lat, lon) as usize);
            let fallback = [(self.water_idx, 1.0f32)];
            let mix: &[(usize, f32)] = self
                .biome_mix
                .get(biome)
                .map(|v| v.as_slice())
                .unwrap_or(&fallback);
            // The class's dominant constituent still names the SurfaceSample's material, which is what
            // the appearance integral and the contact law key on. The COLOUR is the whole mixture.
            let mi = dominant_constituent(mix).unwrap_or(self.water_idx);
            let e = height_m;
            // ★★ **THE SEASON, ASKED HERE.** Robin: *"wire it up so Ireland actually turns."* The
            // engine holds the clock; the material answers what it looks like now. A material with no
            // senescent state — an evergreen, rock, sand, the sea — answers with its ordinary albedo
            // and costs nothing, so this is free for almost all of the planet.
            //
            // The fraction is `solar::senescence_fraction` at THIS vertex's latitude, so a single
            // frame can show a green tropics and a turned north at the same instant, which is what the
            // real planet looks like from orbit in October.
            let albedo = match self.epoch_s {
                Some(t) => crate::materials::aggregate_albedo_turned(
                    mix,
                    self.mats,
                    crate::solar::senescence_fraction(lat, t),
                ),
                None => crate::materials::aggregate_albedo(mix, self.mats),
            };
            // ★ The vertex carries the footprint's COLOUR — the mixture-and-season albedo itself. It
            // carried a ratio against the dominant material for a while, and the shader multiplied that
            // ratio by the texture of whichever material the TRIANGLE was flat-shaded with, so the two
            // disagreed at every class boundary (docs/46 row 90). The texture now supplies grain about
            // its own mean and nothing else, so an absolute colour here is squared by nothing.
            // The ground where it is measured — a shore below sea level in a declared dry basin is
            // drawn below sea level (`e.max(0.0)` stood here until row 93).
            SurfaceSample::flat(albedo, e * self.ds * self.exag, mi as u32)
        } else {
            // Open water is one material at its own level: its catalogued albedo, and the level
            // (sea level, or a declared basin's) as the offset.
            SurfaceSample::flat(
                self.mats[self.water_idx].albedo,
                height_m * self.ds * self.exag,
                self.water_idx as u32,
            )
        }
    }
}

/// **Build a body's globe from its DEFINITIVE surface.** One implementation, so every scene that shows
/// Earth shows the same Earth: the same continents, the same coastlines, the same elevation. A scene
/// positions a body; it never redefines one. Terra and the space/impact scenes both call this.
///
/// `res` is the cube-face grid resolution, `r_disp` the display radius, `ds` the display scale, `exag`
/// the declared relief exaggeration. The rasters and biome→material map come from the body definition.
#[allow(clippy::too_many_arguments)]
pub fn build_body_globe(
    res: usize,
    r_disp: f64,
    ds: f64,
    exag: f64,
    mats: &[crate::materials::Material],
    biome_mix: &[Vec<(usize, f32)>],
    landmask: Option<&crate::terra::raster::Raster>,
    elevation: Option<&crate::terra::raster::Raster>,
    landcover: Option<&crate::terra::raster::Raster>,
    elev_range: [f64; 2],
    // The ocean's level above the datum sphere (docs/46 row 93): water rests on the ground up to it.
    sea_level_m: f64,
    // What has been dug out of it (docs/46 row 54) — `Excavation::NONE` for a pristine body.
    excavation: crate::damage::Excavation,
) -> Mesh {
    let sampler = SurfaceSampler::new(
        mats, biome_mix, landmask, elevation, landcover, elev_range, ds, exag,
    )
    .with_sea_level(sea_level_m)
    .excavated_by(excavation, r_disp);
    build_globe(res, r_disp, |dir| sampler.sample(dir))
}
