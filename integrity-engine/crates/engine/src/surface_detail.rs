//! **Surface detail that follows the camera, continuously** (`docs/49`, `docs/08`).
//!
//! Robin: *"we should continually be adjusting level of detail based on camera perception"*, and
//! *"being that close to the ground should make the detailed texture generate naturally (scaling based
//! on viewable area)."*
//!
//! Measured 2026-07-21: flying the definitive Earth down to 2 m altitude works, and the surface renders
//! FEATURELESS — the globe mesh is built for orbital viewing, so standing on it puts the camera inside
//! one planet-scale triangle. `ResolutionController::camera_grain_radius` already computes exactly the
//! number needed (*"detail finer than this is sub-pixel at this distance"*) and had **zero consumers**.
//! This module is that consumer.
//!
//! **This changes REPRESENTATION, never EXISTENCE (Law IV).** The relief is a property of the surface
//! and is there whether or not anyone is close enough to see it. All that varies is how finely it is
//! sampled for drawing. Walking away does not flatten the ground; it stops paying to resolve it.
//!
//! **Continuous, not tiered.** Every quantity here is a smooth function of distance. A level-of-detail
//! *ladder* would pop as the camera crossed a threshold, and popping is the render telling you about
//! the renderer instead of about the world (Law VI).
//!
//! **PER OBJECT, by ITS OWN distance — there is no global detail level.** Robin's case: *"if I'm
//! simulating a spacewalk, the earth doesn't have to be as finely detailed as the orbital debris that is
//! rapidly approaching the helmet of my spacesuit."* Both are in the same frame, and they want detail
//! four or five orders of magnitude apart. So every function here takes the distance to the THING being
//! drawn. A caller that computes one number per frame — from camera altitude, say — and applies it to
//! everything has reintroduced a global LOD level and will over-detail the planet while under-detailing
//! the rivet about to hit the visor.

use crate::resolution::ResolutionController;

/// The finest surface feature worth drawing at `distance_m`, in metres.
///
/// This is `camera_grain_radius` — `distance × angular_resolution`, floored by the controller's
/// `min_grain_radius`. Smaller is finer. It is deliberately the SAME function that decides particle
/// granularity: "how fine can this viewer resolve" must not have two answers (Law II).
pub fn texel_size_m(ctrl: &ResolutionController, distance_m: f64) -> f64 {
    ctrl.camera_grain_radius(distance_m)
}

/// How many octaves of detail to add on top of a surface whose coarsest feature is `base_feature_m`,
/// to reach the finest the viewer can resolve at `distance_m`.
///
/// **Fractional on purpose.** Rounding to an integer octave count is what makes detail POP as the
/// camera moves; a caller blends the last octave in by its fractional part so detail arrives smoothly.
/// Returns 0 when the viewer cannot even resolve the base feature (far away — draw the plain surface).
pub fn detail_octaves(ctrl: &ResolutionController, distance_m: f64, base_feature_m: f64) -> f64 {
    let target = texel_size_m(ctrl, distance_m);
    if !(base_feature_m > 0.0) || !(target > 0.0) || target >= base_feature_m {
        return 0.0;
    }
    // Each octave halves the feature size, so the count is log2(base / target).
    (base_feature_m / target).log2().max(0.0)
}

/// Fraction of the world the viewer can see across, given a vertical field of view — the "viewable
/// area" detail scales against. Used to turn an altitude into the distance that matters.
pub fn view_span_m(distance_m: f64, vertical_fov_rad: f64) -> f64 {
    2.0 * distance_m.max(0.0) * (vertical_fov_rad * 0.5).tan()
}

/// **The relief amplitude this material can hold at a wavelength** (m, zero-to-peak) — by asking the
/// engine's own slope law, not by restating it.
///
/// The criterion is [`crate::granular::face_stable`]: a face stands if FRICTION carries the slope
/// ([`crate::granular::repose_allowance_on`], over a baseline of half a wavelength — crest to trough) OR if
/// COHESION carries the bank on its own ([`crate::granular::critical_bank_height`]). They are an OR over two
/// different measurements, which is what lets cohesionless sand be perfectly stable at 34° yet unable to
/// stand any vertical face, while granite keeps its crags.
///
/// **This function holds no slope physics of its own — it only converts a permitted DROP into a sinusoid's
/// amplitude.** The first version did hold its own, and was wrong twice over: it used friction alone, and it
/// added friction to cohesion in a single slope. The material table refuted the first immediately (dry sand
/// grips HARDER than granite, μ 0.67 vs 0.60, yet only granite stands vertical — sand's cohesion is 0,
/// granite's 28 MPa), and `granular`'s own documentation had already warned against the second: conflating
/// the friction height with the cohesion height is *"subtly wrong in exactly the case a layered world is
/// made of"*. The engine knew both things; this module had not asked. Hence
/// `generated_relief_is_stable_by_the_engines_own_slope_law`, which makes not-asking fail the suite.
///
/// The quantum passed to the allowance is `0`: generated relief is a continuous function, not a quantised
/// field, so there is no quantisation to allow for.
///
/// **The `λ/4` cap is REPRESENTATION, not physics — and it only ever bites for STONE.** A heightfield cannot
/// overhang, so relief steeper than that folds through its own samples. Robin (2026-07-24): *"arches and
/// overhangs, while rare, do form … but in stone, not soil/regolith"* — which is exactly the cohesion
/// distinction, and it means the cap discards real geometry in one case and nothing at all in the other:
///
/// - **Soil and regolith** (sand, dirt, clay, snow, gravel, grass) are cohesion-poor, so REPOSE limits them
///   first and the cap is never reached. An overhanging dune does not exist to be discarded. Pinned by
///   `soil_never_reaches_the_heightfield_cap_because_repose_forbids_overhangs`.
/// - **Stone** has cohesion enough to stand vertical and to undercut, so arches and overhangs are physically
///   real and the cap genuinely throws them away. That is a flagged limit of a HEIGHT, and its resolved form
///   is matter — the voxel/SPH path the engine already has, where an arch is simply rock with air under it.
pub fn relief_amplitude_m(wavelength_m: f64, mu: f64, h_crit_m: f64) -> f64 {
    if wavelength_m <= 0.0 {
        return 0.0;
    }
    // Crest to trough is half a wavelength of horizontal run.
    let baseline = wavelength_m * 0.5;
    let by_friction = crate::granular::repose_allowance_on(mu as f32, baseline as f32, 0.0) as f64;
    // The OR, exactly as `granular::face_stable` poses it: whichever term holds the face.
    let drop = by_friction.max(h_crit_m.max(0.0));
    // A crest-to-trough drop is twice the amplitude.
    (drop * 0.5).min(wavelength_m * 0.25)
}

/// **Sub-raster relief at a point** (m), summed over `octaves` halvings below `base_feature_m`.
///
/// Below the resolution of the elevation data there is no measurement, so relief has to be generated — and
/// Robin's rule is what makes that affordable: *"we don't have to make things renderable at planetary scale
/// while viewing subset of surface; we have the math — we can rebuild it if the camera moves again."* The
/// math is here, it is a pure function of position, and a caller evaluates it only for the patch it draws.
///
/// Two things keep it honest:
///
/// - **Every octave's amplitude is [`relief_amplitude_m`]**, so no generated feature is steeper than the
///   engine's own slope law permits, and the sum converges.
/// - **`slope_fraction` is how rough this GROUND is, not just this MATERIAL** — the local measured slope as
///   a fraction of what the material could hold. Without it the rule states a maximum everywhere and a flat
///   plain comes out as rough as a mountainside, which is false: relief and slope correlate because the same
///   erosion produced both. `0` leaves the measured surface exactly as measured.
///
/// Octaves start at `base_feature_m/2` — strictly BELOW the measurement, since at and above it the raster
/// already says what the ground does, and generating there would argue with data.
///
/// `octaves` is FRACTIONAL ([`detail_octaves`]) and the last is weighted by its fraction, so detail fades in
/// rather than popping. The lattice is `world::value_noise`, the same one the voxel worlds use, so two LOD
/// tiers cannot disagree about where a hill is — and being hash-keyed rather than seeded, looking away and
/// back finds the same ground (Law IV).
///
/// *Flagged, with the resolved computation named:* the SHAPE stands in for the erosion and deposition
/// history that actually carved this ground. The engine can produce that history — `granular`/`matter`
/// settle real grains to exactly this criterion — it simply cannot afford it over a continent.
#[allow(clippy::too_many_arguments)]
pub fn micro_relief_m(
    x_m: f64,
    z_m: f64,
    base_feature_m: f64,
    octaves: f64,
    mu: f64,
    h_crit_m: f64,
    slope_fraction: f64,
) -> f64 {
    micro_relief_blended_m(
        x_m,
        z_m,
        base_feature_m,
        octaves,
        mu,
        h_crit_m,
        slope_fraction,
        slope_fraction,
        base_feature_m,
        0.0,
    )
}

/// [`micro_relief_m`] where a FINER datum also measures this ground — the streamed tile under the
/// coarse raster — with `measured_to_m` its pixel and `trust` how far it is believed here (the tile
/// store's fade weight, 0..1).
///
/// ★★★ **THE OCTAVE LADDER IS FIXED IN SPACE; THE MEASURED DATUM REPLACES THE OCTAVES IT RESOLVES**
/// (docs/46 row 89). What stood here handed the relief law a BLENDED base feature,
/// `raster·(pixel/raster)^trust`, so every octave's wavelength moved continuously with the fade
/// weight — and the noise lattice is anchored at the origin, so a 0.3% change in wavelength at a
/// position 5,000 km from it shifts the lattice phase by four whole cells. Two vertices half a metre
/// apart in a fade band sampled the coarsest octave at unrelated phases and came out ±150 m apart:
/// measured 2026-10-24 in the Alps, 133 m between neighbours 0.5 m apart with identical measured
/// height, slope and cell. That is the field of "very tall points" Robin saw on the way down, and it
/// is what the fade band of every streamed tile was made of.
///
/// So the wavelengths come from the coarsest datum alone and never move. An octave the finer datum
/// resolves — wavelength at least two of its pixels, Nyquist — is attenuated by `1 − trust`, because
/// where the tile is believed the tile already says what that wavelength does; the octaves below its
/// pixel stay generated at full weight, as unmeasured ground must. At `trust = 0` this is
/// [`micro_relief_m`] exactly; at `trust = 1` it is the sub-pixel octaves alone.
#[allow(clippy::too_many_arguments)]
pub fn micro_relief_blended_m(
    x_m: f64,
    z_m: f64,
    base_feature_m: f64,
    octaves: f64,
    mu: f64,
    h_crit_m: f64,
    slope_fraction_coarse: f64,
    slope_fraction_fine: f64,
    measured_to_m: f64,
    trust: f64,
) -> f64 {
    micro_relief_stacked_m(
        x_m,
        z_m,
        base_feature_m,
        octaves,
        mu,
        h_crit_m,
        slope_fraction_coarse,
        slope_fraction_fine,
        &[(measured_to_m, trust)],
    )
}

/// [`micro_relief_blended_m`] over a STACK of finer datums, `(pixel_m, trust)` each (docs/46
/// row 97): a rung is resolved by every datum whose pixel is at most half its wavelength, and
/// it is generated only as far as none of those is believed here — `Π(1 − trustᵢ)`. The slope
/// fraction it takes moves the same way: the fine one where nothing resolving it is believed,
/// the coarse one where something is, so neither the amplitude nor its scaling steps where a
/// ring's weight reaches zero. With one datum this is exactly the two-argument law.
#[allow(clippy::too_many_arguments)]
pub fn micro_relief_stacked_m(
    x_m: f64,
    z_m: f64,
    base_feature_m: f64,
    octaves: f64,
    mu: f64,
    h_crit_m: f64,
    slope_fraction_coarse: f64,
    slope_fraction_fine: f64,
    datums: &[(f64, f64)],
) -> f64 {
    micro_relief_stacked_from(
        x_m,
        z_m,
        base_feature_m,
        octaves,
        &|_, wavelength| relief_amplitude_m(wavelength, mu, h_crit_m),
        SlopeSum::of(base_feature_m, mu, h_crit_m),
        slope_fraction_coarse,
        slope_fraction_fine,
        datums,
    )
}

/// The most rungs a ladder has: [`micro_relief_stacked_m`] stops at the twenty-fifth halving.
pub const MAX_RUNGS: usize = 25;

/// **The steepest a unit of [`crate::world::value_noise_lattice`] can be**, per lattice cell:
/// its interpolant is `t²(3 − 2t)` along each axis between values in `0..1`, whose derivative
/// `6t(1 − t)` is at most `3/2` (at the middle of a cell, between a 0 and a 1 with the same
/// pair behind them). A rung `2·A·(noise − ½)` at wavelength `λ` is therefore nowhere steeper
/// than `3A/λ`. Derived; `no_rung_is_steeper_than_the_steepest_the_noise_can_be` measures it.
pub const VALUE_NOISE_STEEPEST: f64 = 1.5;

/// **Which rungs FRICTION has to hold, and the friction that holds them** (docs/46 row 116).
///
/// [`relief_amplitude_m`] holds each rung to the slope law ALONE. But rungs stand on each
/// other and on the measured ground, and their slopes add: sixteen rungs each at the law's
/// limit, on a measured slope already near it, is ground no material holds. Measured on the
/// Moon, where it showed as a fifth of a frame of unlit facets under a Sun 37° up.
///
/// The law for the SUM is the same OR ([`crate::granular::face_stable`]): a face stands if
/// cohesion carries its whole drop, or friction carries its slope.
///
/// - Rung `i` and every finer rung together drop at most `Σ_{j≥i} 2·A_j`. Where that is
///   within the bank cohesion holds (`h_crit`), those rungs stand at any slope: nothing more
///   is asked of them. They are the rungs from `held` on.
/// - The rungs before `held` are held by friction, and friction holds a slope, not a rung:
///   the measured slope `s` and the steepest each of them can be (`3·A/λ`,
///   [`VALUE_NOISE_STEEPEST`]) may come to `μ` at most. So their slope fraction `f` is at
///   most `(μ − s) / Σ 3·A·U/λ` over those rungs, `U` the share of each that is not measured
///   here. The whole ladder is summed whatever is drawn: what a camera asks for changes no
///   rung (Law IV).
///
/// The bound is the worst case: every friction-held rung at its steepest at one point,
/// facing the same way as the measured slope. That is what "holds at every baseline" means
/// with no percentile chosen; it makes the generated ground gentler than a ground with the
/// same guarantee could be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlopeSum {
    /// Rungs `0..held` are held by friction.
    pub held: usize,
    /// The material's friction coefficient.
    pub mu: f64,
}

impl SlopeSum {
    /// For one material on one body under one base feature.
    pub fn of(base_feature_m: f64, mu: f64, h_crit_m: f64) -> SlopeSum {
        Self::of_amplitudes(
            &relief_amplitudes(base_feature_m, mu, h_crit_m),
            mu,
            h_crit_m,
        )
    }

    /// The same from the ladder's table of amplitudes.
    pub fn of_amplitudes(amps: &[f64; MAX_RUNGS], mu: f64, h_crit_m: f64) -> SlopeSum {
        // The drop of rung i and all finer, from the finest up; `held` is where it first
        // exceeds what cohesion carries.
        let mut drop = 0.0;
        let mut held = 0;
        for i in (0..MAX_RUNGS).rev() {
            drop += 2.0 * amps[i];
            if drop > h_crit_m.max(0.0) {
                held = i + 1;
                break;
            }
        }
        SlopeSum { held, mu }
    }

    /// `Σ 3·A·U/λ` over the friction-held rungs: the slope they could add at a slope
    /// fraction of one.
    pub fn steepest(
        &self,
        base_feature_m: f64,
        amplitude: &dyn Fn(usize, f64) -> f64,
        datums: &[(f64, f64)],
    ) -> f64 {
        let mut g = 0.0;
        for i in 0..self.held.min(MAX_RUNGS) {
            let wavelength = base_feature_m / (1u64 << (i + 1)) as f64;
            let mut unmeasured = 1.0;
            for &(pixel_m, trust) in datums {
                if pixel_m > 0.0 && wavelength >= 2.0 * pixel_m {
                    unmeasured *= 1.0 - trust.clamp(0.0, 1.0);
                }
            }
            if unmeasured > 0.0 {
                g +=
                    2.0 * VALUE_NOISE_STEEPEST * amplitude(i, wavelength) * unmeasured / wavelength;
            }
        }
        g
    }

    /// The most the friction-held rungs' slope fraction may be on a measured slope that is
    /// `fraction` of `μ`: `(1 − fraction)·μ / steepest`, in `0..1`.
    pub fn cap(&self, fraction: f64, steepest: f64) -> f64 {
        if steepest <= 0.0 {
            return 1.0;
        }
        ((1.0 - fraction.clamp(0.0, 1.0)) * self.mu / steepest).clamp(0.0, 1.0)
    }

    /// The two slope fractions as the friction-held rungs take them.
    pub fn capped(
        &self,
        base_feature_m: f64,
        amplitude: &dyn Fn(usize, f64) -> f64,
        fractions: [f64; 2],
        datums: &[(f64, f64)],
    ) -> [f64; 2] {
        let g = self.steepest(base_feature_m, amplitude, datums);
        fractions.map(|f| f.clamp(0.0, 1.0).min(self.cap(f, g)))
    }
}

/// **Every rung's amplitude for one material on one body under one base feature** —
/// [`relief_amplitude_m`] at each of the ladder's wavelengths, worked out once. A window asks
/// the ladder a million times with the same three numbers; read from this, each rung is the
/// same `f64` the law returns (`a_ladder_read_from_its_table_is_the_same_ladder`).
pub fn relief_amplitudes(base_feature_m: f64, mu: f64, h_crit_m: f64) -> [f64; MAX_RUNGS] {
    std::array::from_fn(|i| {
        relief_amplitude_m(base_feature_m / (1u64 << (i + 1)) as f64, mu, h_crit_m)
    })
}

/// [`micro_relief_stacked_m`] with each rung's amplitude asked of `amplitude(rung,
/// wavelength_m)`: the law itself, or [`relief_amplitudes`]' table of it.
#[allow(clippy::too_many_arguments)]
pub fn micro_relief_stacked_from(
    x_m: f64,
    z_m: f64,
    base_feature_m: f64,
    octaves: f64,
    amplitude: &dyn Fn(usize, f64) -> f64,
    sum: SlopeSum,
    slope_fraction_coarse: f64,
    slope_fraction_fine: f64,
    datums: &[(f64, f64)],
) -> f64 {
    if octaves <= 0.0 || base_feature_m <= 0.0 {
        return 0.0;
    }
    if slope_fraction_coarse <= 0.0 && slope_fraction_fine <= 0.0 {
        return 0.0;
    }
    let capped = sum.capped(
        base_feature_m,
        amplitude,
        [slope_fraction_coarse, slope_fraction_fine],
        datums,
    );
    let whole = octaves.floor() as u32;
    let frac = octaves - whole as f64;
    // ★ The position on the integers, once (docs/74 §10): every rung reads its cell from
    // these by shifting, as the device does, so the lattice is one lattice on both.
    let (Some(ux), Some(uz)) = (
        crate::world::lattice_coord(x_m, base_feature_m),
        crate::world::lattice_coord(z_m, base_feature_m),
    ) else {
        return 0.0;
    };
    let mut relief = 0.0;
    for i in 0..=whole.min(24) {
        // Strictly sub-raster: the first generated octave is half the measured feature.
        let wavelength = base_feature_m / (1u64 << (i + 1)) as f64;
        // How far this rung is already measured: by every datum that resolves it (two of its
        // pixels, Nyquist), each believed as far as its weight says.
        let mut unmeasured = 1.0;
        for &(pixel_m, trust) in datums {
            if pixel_m > 0.0 && wavelength >= 2.0 * pixel_m {
                unmeasured *= 1.0 - trust.clamp(0.0, 1.0);
            }
        }
        let believed = 1.0 - unmeasured;
        // A rung friction holds takes the fractions the slope sum leaves it (docs/46 row 116).
        let (coarse, fine) = if (i as usize) < sum.held {
            (capped[0], capped[1])
        } else {
            (
                slope_fraction_coarse.clamp(0.0, 1.0),
                slope_fraction_fine.clamp(0.0, 1.0),
            )
        };
        let slope_fraction = fine + believed * (coarse - fine);
        let weight = if i == whole { frac } else { 1.0 };
        // A rung with no weight adds exactly nothing, so its lattice is not read (docs/46 row
        // 115): where a ring is believed in full that is every rung it resolves, most of the
        // ladder, and the sum is the same number to the last bit.
        if unmeasured <= 0.0 || weight <= 0.0 || slope_fraction <= 0.0 {
            continue;
        }
        let amp = amplitude(i as usize, wavelength) * slope_fraction;
        // Centred on zero: this is roughness, not a change of elevation. The measured raster stays the
        // truth about height.
        // In full precision: an `f32` of a position on a planet is metres wide (docs/46 row 103).
        let n = crate::world::value_noise_lattice(ux, uz, i + 1) - 0.5;
        relief += n * 2.0 * amp * weight * unmeasured;
    }
    relief
}

/// **How far a ladder can reach at full slope**, for a bound (docs/74 §10): over the rungs
/// [`micro_relief_stacked_from`] sums with these datums, `(Σ A·w·U, Σ (2·A·w·U / λ)²)`: the
/// amplitudes it would add at a slope fraction of one and a noise of ±½, and the squares of
/// their slopes; then the same two over the friction-held rungs alone ([`SlopeSum`]). What a
/// difference in the slope fraction or a rounding of the sum is multiplied by.
pub fn relief_ladder_reach(
    base_feature_m: f64,
    octaves: f64,
    amplitude: &dyn Fn(usize, f64) -> f64,
    sum: SlopeSum,
    datums: &[(f64, f64)],
) -> (f64, f64, f64, f64) {
    if octaves <= 0.0 || base_feature_m <= 0.0 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let whole = octaves.floor() as u32;
    let frac = octaves - whole as f64;
    let (mut reach, mut slopes) = (0.0, 0.0);
    let (mut reach_held, mut slopes_held) = (0.0, 0.0);
    for i in 0..=whole.min(24) {
        let wavelength = base_feature_m / (1u64 << (i + 1)) as f64;
        let mut unmeasured = 1.0;
        for &(pixel_m, trust) in datums {
            if pixel_m > 0.0 && wavelength >= 2.0 * pixel_m {
                unmeasured *= 1.0 - trust.clamp(0.0, 1.0);
            }
        }
        let weight = if i == whole { frac } else { 1.0 };
        let a = amplitude(i as usize, wavelength) * weight * unmeasured;
        reach += a;
        slopes += (2.0 * a / wavelength).powi(2);
        if (i as usize) < sum.held {
            reach_held += a;
            slopes_held += (2.0 * a / wavelength).powi(2);
        }
    }
    (reach, slopes, reach_held, slopes_held)
}

/// **The mean squared gradient of [`crate::world::value_noise`] at unit frequency**, both axes
/// summed — a property of that one function, MEASURED from it (central differences over 128×128
/// lattice cells) and not typed here, so it cannot drift from the lattice it describes. An octave
/// of relief `2·amp·(noise − ½)` at wavelength `λ` therefore has slope variance
/// `(2·amp/λ)² ×` this.
pub fn value_noise_slope_power() -> f64 {
    value_noise_slope_moments().0
}

/// **How far one rung's slopes follow the next rung's**: the mean of `∇n(u) · ∇n(2u)`, each
/// gradient taken in its own argument — measured, like the power beside it. It is NOT zero. The
/// rungs of the ladder are the same hashed lattice read at doubling frequencies, and adjacent
/// rungs' gradients correlate at about 7% (found when the plain sum of rung variances fell 7%
/// short of the generated relief's own slopes at two rungs and 9.5% at three, while one rung
/// agreed). Rungs two apart add under 1%, inside the measurement, and are not carried.
pub fn value_noise_slope_cross_power() -> f64 {
    value_noise_slope_moments().1
}

pub(crate) fn value_noise_slope_moments() -> (f64, f64) {
    static K: std::sync::OnceLock<(f64, f64)> = std::sync::OnceLock::new();
    *K.get_or_init(|| {
        const CELLS: usize = 128;
        const PER: usize = 8;
        let h = 1.0 / 64.0_f32;
        // The gradient of the noise read at `freq`, in its own argument `u = x·freq`.
        let grad = |x: f32, z: f32, freq: f32| {
            let n = |x: f32, z: f32| crate::world::value_noise(x, z, freq) as f64;
            let d = 2.0 * (h * freq) as f64;
            [
                (n(x + h, z) - n(x - h, z)) / d,
                (n(x, z + h) - n(x, z - h)) / d,
            ]
        };
        let (mut own, mut cross) = (0.0, 0.0);
        for j in 0..CELLS * PER {
            for i in 0..CELLS * PER {
                // Off both lattices' lines, where the interpolants' derivatives are continuous.
                let x = (i as f32 + 0.37) / PER as f32;
                let z = (j as f32 + 0.61) / PER as f32;
                let a = grad(x, z, 1.0);
                let b = grad(x, z, 2.0);
                own += a[0] * a[0] + a[1] * a[1];
                cross += a[0] * b[0] + a[1] * b[1];
            }
        }
        let n = (CELLS * PER * CELLS * PER) as f64;
        (own / n, cross / n)
    })
}

/// **The most [`micro_relief_stacked_m`] can differ between `octaves_carried` rungs and
/// `octaves_all`** (m), at any point: the rungs one has and the other has not, each at its
/// largest. Derived, not measured: a rung contributes `2·amp·weight·unmeasured·(n − ½)` with
/// the lattice value `n` in `[0, 1]`, so at most `amp·weight·unmeasured`; the two calls weigh
/// rung `i` by `w(i)` = 1 below their whole count, the fraction at it, 0 above; the difference
/// is at most `Σ |w_all(i) − w_carried(i)|·ampᵢ·unmeasuredᵢ`. This is how far a picture that
/// carries the ground down to its own texel may stand from the ground things stand on, and
/// it is 0 when the two counts are equal (docs/46 row 115).
#[allow(clippy::too_many_arguments)]
pub fn relief_rungs_bound_m(
    base_feature_m: f64,
    octaves_carried: f64,
    octaves_all: f64,
    mu: f64,
    h_crit_m: f64,
    slope_fraction_coarse: f64,
    slope_fraction_fine: f64,
    datums: &[(f64, f64)],
) -> f64 {
    if base_feature_m <= 0.0 {
        return 0.0;
    }
    let weight = |octaves: f64, i: u32| {
        if octaves <= 0.0 {
            return 0.0;
        }
        let whole = octaves.floor() as u32;
        match i.cmp(&whole.min(24)) {
            std::cmp::Ordering::Less => 1.0,
            std::cmp::Ordering::Equal if whole <= 24 => octaves - whole as f64,
            _ => 0.0,
        }
    };
    let sum = SlopeSum::of(base_feature_m, mu, h_crit_m);
    let capped = sum.capped(
        base_feature_m,
        &|_, wavelength| relief_amplitude_m(wavelength, mu, h_crit_m),
        [slope_fraction_coarse, slope_fraction_fine],
        datums,
    );
    let mut bound = 0.0;
    for i in 0..=24u32 {
        let d = (weight(octaves_all, i) - weight(octaves_carried, i)).abs();
        if d == 0.0 {
            continue;
        }
        let wavelength = base_feature_m / (1u64 << (i + 1)) as f64;
        let mut unmeasured = 1.0;
        for &(pixel_m, trust) in datums {
            if pixel_m > 0.0 && wavelength >= 2.0 * pixel_m {
                unmeasured *= 1.0 - trust.clamp(0.0, 1.0);
            }
        }
        let believed = 1.0 - unmeasured;
        // A rung friction holds takes the fractions the slope sum leaves it (docs/46 row 116).
        let (coarse, fine) = if (i as usize) < sum.held {
            (capped[0], capped[1])
        } else {
            (
                slope_fraction_coarse.clamp(0.0, 1.0),
                slope_fraction_fine.clamp(0.0, 1.0),
            )
        };
        let slope_fraction = fine + believed * (coarse - fine);
        bound += d * relief_amplitude_m(wavelength, mu, h_crit_m) * slope_fraction * unmeasured;
    }
    bound
}

/// **The most [`micro_relief_stacked_m`] can be, either way, at any point on any slope**
/// (m), with `octaves` rungs. The relief is not largest on the steepest measured slope: the
/// slope sum (docs/46 row 116) leaves a friction-held rung the lesser of the measured slope
/// fraction `f` and `(1 − f)·μ/g`, `g` the steepest the held rungs could add, and that is
/// largest where the two meet, `f* = c/(1 + c)` with `c = μ/g` (1 where `g` is 0). A rung
/// cohesion holds takes `f` itself, at most 1. So the bound is every held rung at `f*` and
/// every other at 1: [`relief_rungs_bound_m`] against no rungs carried at `f*`, plus the
/// share `1 − f*` of the same at 1, where the held rungs are 0. This is how far above a
/// liquid's level ground must stand for its relief never to bring it under (docs/46 row 118).
pub fn relief_bound_at_any_slope_m(
    base_feature_m: f64,
    octaves: f64,
    mu: f64,
    h_crit_m: f64,
    datums: &[(f64, f64)],
) -> f64 {
    if base_feature_m <= 0.0 || octaves <= 0.0 {
        return 0.0;
    }
    let sum = SlopeSum::of(base_feature_m, mu, h_crit_m);
    let g = sum.steepest(
        base_feature_m,
        &|_, wavelength| relief_amplitude_m(wavelength, mu, h_crit_m),
        datums,
    );
    let meet = if g > 0.0 {
        (mu / g) / (1.0 + mu / g)
    } else {
        1.0
    };
    let at =
        |f: f64| relief_rungs_bound_m(base_feature_m, 0.0, octaves, mu, h_crit_m, f, f, datums);
    at(meet) + (1.0 - meet) * at(1.0)
}

/// **The slope variance of the relief [`micro_relief_stacked_m`] generates in its first `octaves`
/// rungs** — the same ladder, the same amplitudes, the same weights, each rung's slope variance
/// in place of its height (rise over run squared, both axes summed), plus what adjacent rungs
/// share ([`value_noise_slope_cross_power`]).
///
/// This is what a level of detail needs to know about the ground it does NOT carry (docs/73 §8
/// rule 3): a texel `T` across holds the mean slope of the rungs it resolves, and the rungs below
/// it are roughness. That roughness is
/// `relief_slope_variance(all the model's rungs) − relief_slope_variance(the rungs carried)`,
/// which is the engine's own statement about this material on this slope — no constant of the
/// renderer's. Pinned to the brute-force gradient of the generated relief itself by
/// `the_slope_variance_of_generated_relief_is_the_variance_of_its_slopes`.
#[allow(clippy::too_many_arguments)]
pub fn relief_slope_variance(
    base_feature_m: f64,
    octaves: f64,
    mu: f64,
    h_crit_m: f64,
    slope_fraction_coarse: f64,
    slope_fraction_fine: f64,
    datums: &[(f64, f64)],
) -> f64 {
    relief_slope_variances(
        base_feature_m,
        [octaves, octaves],
        mu,
        h_crit_m,
        slope_fraction_coarse,
        slope_fraction_fine,
        datums,
    )[0]
}

/// [`relief_slope_variance`] for TWO rung counts of one ladder at once, each rung's amplitude
/// worked out once: what a window texel asks, the whole ladder and the rungs it carries
/// (docs/46 row 115). Each sum is accumulated in the same order as the single form, so each
/// is the same number to the last bit (`both_variances_at_once_are_each_the_single_one`).
#[allow(clippy::too_many_arguments)]
pub fn relief_slope_variances(
    base_feature_m: f64,
    octaves: [f64; 2],
    mu: f64,
    h_crit_m: f64,
    slope_fraction_coarse: f64,
    slope_fraction_fine: f64,
    datums: &[(f64, f64)],
) -> [f64; 2] {
    relief_slope_variances_from(
        base_feature_m,
        octaves,
        &|_, wavelength| relief_amplitude_m(wavelength, mu, h_crit_m),
        SlopeSum::of(base_feature_m, mu, h_crit_m),
        slope_fraction_coarse,
        slope_fraction_fine,
        datums,
    )
}

/// [`relief_slope_variances`] with each rung's amplitude asked of `amplitude(rung,
/// wavelength_m)`, as [`micro_relief_stacked_from`] asks it.
pub fn relief_slope_variances_from(
    base_feature_m: f64,
    octaves: [f64; 2],
    amplitude: &dyn Fn(usize, f64) -> f64,
    sum: SlopeSum,
    slope_fraction_coarse: f64,
    slope_fraction_fine: f64,
    datums: &[(f64, f64)],
) -> [f64; 2] {
    if base_feature_m <= 0.0 {
        return [0.0; 2];
    }
    if slope_fraction_coarse <= 0.0 && slope_fraction_fine <= 0.0 {
        return [0.0; 2];
    }
    let capped = sum.capped(
        base_feature_m,
        amplitude,
        [slope_fraction_coarse, slope_fraction_fine],
        datums,
    );
    let (k, cross) = value_noise_slope_moments();
    let whole = octaves.map(|o| if o > 0.0 { o.floor() as u32 } else { 0 });
    let frac = [0, 1].map(|j| octaves[j] - whole[j] as f64);
    let mut above = [0.0; 2];
    let mut variance = [0.0; 2];
    let last = whole[0].max(whole[1]).min(24);
    for i in 0..=last {
        let wavelength = base_feature_m / (1u64 << (i + 1)) as f64;
        let mut unmeasured = 1.0;
        for &(pixel_m, trust) in datums {
            if pixel_m > 0.0 && wavelength >= 2.0 * pixel_m {
                unmeasured *= 1.0 - trust.clamp(0.0, 1.0);
            }
        }
        let believed = 1.0 - unmeasured;
        // A rung friction holds takes the fractions the slope sum leaves it (docs/46 row 116).
        let (coarse, fine) = if (i as usize) < sum.held {
            (capped[0], capped[1])
        } else {
            (
                slope_fraction_coarse.clamp(0.0, 1.0),
                slope_fraction_fine.clamp(0.0, 1.0),
            )
        };
        let slope_fraction = fine + believed * (coarse - fine);
        let amp = amplitude(i as usize, wavelength) * slope_fraction;
        for j in 0..2 {
            if octaves[j] <= 0.0 || i > whole[j].min(24) {
                continue;
            }
            let weight = if i == whole[j] { frac[j] } else { 1.0 };
            let per_unit = 2.0 * amp * weight * unmeasured / wavelength;
            variance[j] += per_unit * per_unit * k + 2.0 * above[j] * per_unit * cross;
            above[j] = per_unit;
        }
    }
    variance
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn relief_slope_variance_single(
    base_feature_m: f64,
    octaves: f64,
    mu: f64,
    h_crit_m: f64,
    slope_fraction_coarse: f64,
    slope_fraction_fine: f64,
    datums: &[(f64, f64)],
) -> f64 {
    if octaves <= 0.0 || base_feature_m <= 0.0 {
        return 0.0;
    }
    if slope_fraction_coarse <= 0.0 && slope_fraction_fine <= 0.0 {
        return 0.0;
    }
    let (k, cross) = value_noise_slope_moments();
    let sum = SlopeSum::of(base_feature_m, mu, h_crit_m);
    let capped = sum.capped(
        base_feature_m,
        &|_, wavelength| relief_amplitude_m(wavelength, mu, h_crit_m),
        [slope_fraction_coarse, slope_fraction_fine],
        datums,
    );
    let mut above = 0.0;
    let whole = octaves.floor() as u32;
    let frac = octaves - whole as f64;
    let mut variance = 0.0;
    for i in 0..=whole.min(24) {
        let wavelength = base_feature_m / (1u64 << (i + 1)) as f64;
        let mut unmeasured = 1.0;
        for &(pixel_m, trust) in datums {
            if pixel_m > 0.0 && wavelength >= 2.0 * pixel_m {
                unmeasured *= 1.0 - trust.clamp(0.0, 1.0);
            }
        }
        let believed = 1.0 - unmeasured;
        // A rung friction holds takes the fractions the slope sum leaves it (docs/46 row 116).
        let (coarse, fine) = if (i as usize) < sum.held {
            (capped[0], capped[1])
        } else {
            (
                slope_fraction_coarse.clamp(0.0, 1.0),
                slope_fraction_fine.clamp(0.0, 1.0),
            )
        };
        let slope_fraction = fine + believed * (coarse - fine);
        let amp = relief_amplitude_m(wavelength, mu, h_crit_m) * slope_fraction;
        let weight = if i == whole { frac } else { 1.0 };
        let per_unit = 2.0 * amp * weight * unmeasured / wavelength;
        variance += per_unit * per_unit * k + 2.0 * above * per_unit * cross;
        above = per_unit;
    }
    variance
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The steepest the noise can be is derived (`VALUE_NOISE_STEEPEST`); this measures it on
    /// the lattice itself: nowhere steeper, and somewhere nearly as steep.
    #[test]
    fn no_rung_is_steeper_than_the_steepest_the_noise_can_be() {
        let base = 4096.0;
        let step = base / 2.0 / 512.0; // 512 samples a cell of the first rung
        let mut most: f64 = 0.0;
        for row in 0..400 {
            let z = 1.0e6 + row as f64 * 37.77;
            let uz = crate::world::lattice_coord(z, base).expect("on the lattice");
            let at = |x: f64| {
                let ux = crate::world::lattice_coord(x, base).expect("on the lattice");
                crate::world::value_noise_lattice(ux, uz, 1)
            };
            for i in 0..4096 {
                let x = -2.0e6 + i as f64 * step;
                // Per lattice cell: the cell is base/2 across.
                let g = (at(x + step) - at(x)) / step * (base / 2.0);
                most = most.max(g.abs());
            }
        }
        assert!(
            most <= VALUE_NOISE_STEEPEST * (1.0 + 1e-9),
            "steeper than derived: {most}"
        );
        assert!(
            most > 0.8 * VALUE_NOISE_STEEPEST,
            "the bound is loose: {most}"
        );
    }

    /// ★★★ **THE GENERATED AND THE MEASURED SLOPE TOGETHER KEEP THE SLOPE LAW** (docs/46 row
    /// 116). Lunar regolith in lunar gravity under the Moon's base feature: on every measured
    /// slope, the rungs friction holds are nowhere steeper than what the measured slope
    /// leaves of `μ`. Brute force: the gradient of the ladder itself along transects, both
    /// axes. Before the sum was held the same ground was steeper than `μ` with the measured
    /// slope at half of it.
    #[test]
    fn the_generated_and_the_measured_slope_together_keep_the_slope_law() {
        let (base, mu) = (7580.8, 1.15);
        let h_crit = 1600.0 / (1660.0 * 1.62);
        let sum = SlopeSum::of(base, mu, h_crit);
        assert!(
            sum.held > 8 && sum.held < MAX_RUNGS,
            "friction holds the coarse rungs and cohesion the fine: {sum:?}"
        );
        // The rungs friction holds, alone: `held` whole octaves.
        let octaves = sum.held as f64;
        let finest = base / (1u64 << sum.held) as f64;
        let step = finest / 16.0;
        for fraction in [0.05, 0.2, 0.5, 0.8, 0.97] {
            let measured = fraction * mu;
            let at = |x: f64, z: f64| {
                micro_relief_stacked_m(x, z, base, octaves, mu, h_crit, fraction, fraction, &[])
            };
            let mut steepest: f64 = 0.0;
            for t in 0..40 {
                let (x0, z0) = (-1.3e6 + t as f64 * 9_133.7, 4.0e5 + t as f64 * 7_717.1);
                for i in 0..4000 {
                    let (x, z) = (x0 + i as f64 * step, z0);
                    let gx = (at(x + step, z) - at(x, z)) / step;
                    let gz = (at(x, z + step) - at(x, z)) / step;
                    steepest = steepest.max(gx.hypot(gz));
                }
            }
            assert!(
                measured + steepest <= mu * (1.0 + 1e-9),
                "measured {measured:.3} + generated {steepest:.3} is over mu {mu}"
            );
            assert!(steepest > 0.0, "something is generated at {fraction}");
        }
        // The control: with the sum not held (no rung called friction's), the same ground
        // at half of mu is steeper than mu.
        let free = SlopeSum { held: 0, mu };
        let amp = |_: usize, wavelength: f64| relief_amplitude_m(wavelength, mu, h_crit);
        let at = |x: f64, z: f64| {
            micro_relief_stacked_from(x, z, base, octaves, &amp, free, 0.5, 0.5, &[])
        };
        let mut steepest: f64 = 0.0;
        for i in 0..40_000 {
            let (x, z) = (-1.3e6 + i as f64 * step, 4.0e5);
            steepest = steepest.max(((at(x + step, z) - at(x, z)) / step).abs());
        }
        assert!(
            0.5 * mu + steepest > mu,
            "the control keeps the law by itself: {steepest}"
        );
    }

    /// **Where cohesion carries every rung the ladder is the ladder it was** (docs/46 row
    /// 116): a rock whose bank stands taller than the whole ladder's drop has no rung for
    /// friction to hold, and the slope sum changes nothing, to the bit. And a rung the sum
    /// does hold is never given MORE than its slope fraction.
    #[test]
    fn where_cohesion_carries_every_rung_the_ladder_is_unchanged() {
        let (base, mu, h_crit) = (9_000.0, 0.6, 20_000.0);
        let sum = SlopeSum::of(base, mu, h_crit);
        assert_eq!(sum.held, 0);
        let amp = |_: usize, wavelength: f64| relief_amplitude_m(wavelength, mu, h_crit);
        assert_eq!(sum.capped(base, &amp, [0.3, 0.7], &[]), [0.3, 0.7]);
        let soil = SlopeSum::of(base, 0.67, 0.0);
        assert_eq!(
            soil.held, MAX_RUNGS,
            "nothing holds a cohesionless rung but friction"
        );
        let amp = |_: usize, wavelength: f64| relief_amplitude_m(wavelength, 0.67, 0.0);
        let mut last = [1.0; 2];
        for f in [0.0, 0.1, 0.4, 0.9, 1.0] {
            let c = soil.capped(base, &amp, [f, f], &[]);
            assert!(c[0] <= f && c[0] >= 0.0, "{c:?} at {f}");
            if f >= 0.4 {
                assert!(
                    c[0] <= last[0],
                    "steeper measured ground leaves less: {c:?}"
                );
            }
            last = c;
        }
        assert_eq!(soil.capped(base, &amp, [1.0, 1.0], &[]), [0.0, 0.0]);
    }

    /// **A ladder read from its table of amplitudes is the same ladder, to the last bit**
    /// (docs/46 row 115): height and both variances, 20,000 cases.
    #[test]
    fn a_ladder_read_from_its_table_is_the_same_ladder() {
        let mut seed = 0x1234_5678_9abc_def1u64;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut generated = 0;
        for _ in 0..20_000 {
            let base = 500.0 + 30_000.0 * rnd();
            let (a, b) = (26.0 * rnd() - 1.0, 26.0 * rnd() - 1.0);
            let (mu, h_crit) = (0.2 + rnd(), 3.0 * rnd());
            let (fc, ff) = (1.4 * rnd() - 0.2, 1.4 * rnd() - 0.2);
            let datums = [
                (5.0 + 30.0 * rnd(), rnd().round()),
                (300.0 * rnd(), 1.3 * rnd()),
            ];
            let n = (3.0 * rnd()) as usize;
            let (x, z) = (6.0e6 * (rnd() - 0.5), 6.0e6 * (rnd() - 0.5));
            let table = relief_amplitudes(base, mu, h_crit);
            let read = |i: usize, _: f64| table[i];
            let sum = SlopeSum::of_amplitudes(&table, mu, h_crit);
            let h = micro_relief_stacked_m(x, z, base, a, mu, h_crit, fc, ff, &datums[..n]);
            let h_t = micro_relief_stacked_from(x, z, base, a, &read, sum, fc, ff, &datums[..n]);
            assert_eq!(h.to_bits(), h_t.to_bits());
            let v = relief_slope_variances(base, [a, b], mu, h_crit, fc, ff, &datums[..n]);
            let v_t = relief_slope_variances_from(base, [a, b], &read, sum, fc, ff, &datums[..n]);
            assert_eq!(v.map(f64::to_bits), v_t.map(f64::to_bits));
            generated += usize::from(h != 0.0);
        }
        assert!(
            generated > 5_000,
            "most cases must generate something: {generated}"
        );
    }

    /// **Asked two at a time, each variance is the one asked alone, to the last bit** (docs/46
    /// row 115): the window asks the whole ladder and the rungs a texel carries in one pass,
    /// and that is a way of computing, not a second answer.
    #[test]
    fn both_variances_at_once_are_each_the_single_one() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut nonzero = 0;
        for _ in 0..20_000 {
            let base = 500.0 + 30_000.0 * rnd();
            let (a, b) = (26.0 * rnd() - 1.0, 26.0 * rnd() - 1.0);
            let (mu, h_crit) = (0.2 + rnd(), 3.0 * rnd());
            let (fc, ff) = (1.4 * rnd() - 0.2, 1.4 * rnd() - 0.2);
            let datums = [
                (5.0 + 30.0 * rnd(), rnd().round()),
                (300.0 * rnd(), 1.3 * rnd()),
            ];
            let n = (3.0 * rnd()) as usize;
            let both = relief_slope_variances(base, [a, b], mu, h_crit, fc, ff, &datums[..n]);
            let one = |o| relief_slope_variance_single(base, o, mu, h_crit, fc, ff, &datums[..n]);
            assert_eq!(both[0].to_bits(), one(a).to_bits(), "first of {a}, {b}");
            assert_eq!(both[1].to_bits(), one(b).to_bits(), "second of {a}, {b}");
            assert_eq!(
                relief_slope_variance(base, a, mu, h_crit, fc, ff, &datums[..n]).to_bits(),
                one(a).to_bits()
            );
            nonzero += usize::from(both[0] > 0.0 && both[1] > 0.0);
        }
        assert!(
            nonzero > 5_000,
            "most cases must generate something: {nonzero}"
        );
    }

    /// **A picture that carries fewer rungs stands within the missing rungs of the ground**
    /// (docs/46 row 115): over 20,000 points, two materials, measured datums present and
    /// absent, the relief at `carried` rungs differs from the relief at `all` by no more than
    /// [`relief_rungs_bound_m`], which is 0 when the counts agree; and the bound is not slack
    /// by more than the lattice allows (somewhere the difference reaches half of it).
    #[test]
    fn fewer_rungs_stand_within_the_missing_rungs_of_the_same_ground() {
        let base = 1900.0;
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        for (mu, h_crit) in [(0.67, 0.0), (0.60, 400.0)] {
            for datums in [&[][..], &[(59.0, 1.0), (237.0, 0.4)][..]] {
                let mut nearest: f64 = 0.0;
                for _ in 0..5_000 {
                    let (x, z) = (rnd() * 4.0e6 - 2.0e6, rnd() * 4.0e6 - 2.0e6);
                    let all = 6.0 + rnd() * 10.0;
                    let carried = rnd() * all;
                    let (fc, ff) = (rnd(), rnd());
                    let r =
                        |o: f64| micro_relief_stacked_m(x, z, base, o, mu, h_crit, fc, ff, datums);
                    let bound =
                        relief_rungs_bound_m(base, carried, all, mu, h_crit, fc, ff, datums);
                    let gap = (r(all) - r(carried)).abs();
                    assert!(
                        gap <= bound + 1e-9,
                        "{carried} of {all} rungs: {gap} m apart, bound {bound} m"
                    );
                    if bound > 0.0 {
                        nearest = nearest.max(gap / bound);
                    }
                }
                assert!(nearest > 0.5, "the bound is slack: nearest {nearest}");
                assert_eq!(
                    relief_rungs_bound_m(base, 7.3, 7.3, mu, h_crit, 0.5, 0.5, datums),
                    0.0
                );
            }
        }
    }

    /// **The relief at any slope stands within [`relief_bound_at_any_slope_m`]** (docs/46
    /// row 118; the bound at a whole slope fraction is 0 for friction-held rungs, and was
    /// this test's first, failing, form): what lets a caller that has not asked for
    /// the slopes say that ground this far above a liquid's level cannot be brought under
    /// it by its relief. 20,000 points, two materials, datums present and absent.
    #[test]
    fn the_relief_at_any_slope_is_within_its_bound() {
        let base = 1900.0;
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        for (mu, h_crit) in [(0.67, 0.0), (0.60, 400.0)] {
            for datums in [&[][..], &[(59.0, 1.0), (237.0, 0.4)][..]] {
                let mut nearest: f64 = 0.0;
                for _ in 0..5_000 {
                    let (x, z) = (rnd() * 4.0e6 - 2.0e6, rnd() * 4.0e6 - 2.0e6);
                    let all = rnd() * 16.0;
                    let (fc, ff) = (rnd(), rnd());
                    let r = micro_relief_stacked_m(x, z, base, all, mu, h_crit, fc, ff, datums);
                    let bound = relief_bound_at_any_slope_m(base, all, mu, h_crit, datums);
                    assert!(
                        r.abs() <= bound + 1e-9,
                        "{all} rungs at slope fractions {fc}, {ff}: relief {r} m, bound {bound} m"
                    );
                    if bound > 0.0 {
                        nearest = nearest.max(r.abs() / bound);
                    }
                }
                // Not slack beyond what the lattice allows: somewhere it is half reached.
                assert!(nearest > 0.5, "the bound is slack: nearest {nearest}");
            }
        }
    }

    /// ★ **THE SLOPE VARIANCE OF GENERATED RELIEF IS THE VARIANCE OF ITS SLOPES** (docs/73 §8 rule
    /// 3; Law VII: pin the closed form to brute force). Differentiate the generated relief itself
    /// over a field 64 of its coarsest wavelengths across and compare the mean squared gradient
    /// with [`relief_slope_variance`], for a friction-held soil and a cohesion-held stone, at a
    /// whole and a fractional rung count. The field holds 64² independent cells of the coarsest
    /// rung, whose share of the variance is at most all of it, so the estimate's own standard
    /// error is under 1/64·√2 ≈ 2.2%; the bound is four of those.
    #[test]
    fn the_slope_variance_of_generated_relief_is_the_variance_of_its_slopes() {
        let base = 1024.0;
        for (name, mu, h_crit) in [("soil", 0.67, 0.0), ("stone", 0.60, 400.0)] {
            for octaves in [3.0, 4.5] {
                let relief = |x: f64, z: f64| {
                    micro_relief_stacked_m(x, z, base, octaves, mu, h_crit, 0.5, 0.5, &[])
                };
                // The finest rung present is base / 2^(floor+2) wide; step a sixteenth of it.
                let finest = base / (1u64 << (octaves.floor() as u32 + 2)) as f64;
                let h = finest / 16.0;
                let span = 64.0 * base / 2.0;
                let n = 1400usize;
                let mut sum = 0.0;
                for j in 0..n {
                    for i in 0..n {
                        // An irrational stride, so the samples do not sit on any rung's lattice.
                        let x = 1000.0 + (i as f64 + 0.37) * span / n as f64;
                        let z = 2000.0 + (j as f64 + 0.61) * span / n as f64;
                        let gx = (relief(x + h, z) - relief(x - h, z)) / (2.0 * h);
                        let gz = (relief(x, z + h) - relief(x, z - h)) / (2.0 * h);
                        sum += gx * gx + gz * gz;
                    }
                }
                let brute = sum / (n * n) as f64;
                let law = relief_slope_variance(base, octaves, mu, h_crit, 0.5, 0.5, &[]);
                println!("{name} at {octaves} rungs: brute {brute:.6}, law {law:.6}");
                assert!(law > 0.0);
                assert!(
                    (brute - law).abs() <= 4.0 * 0.022 * law,
                    "{name}, {octaves} rungs: the relief's own slopes have variance {brute:.6}, \
                     the law says {law:.6}"
                );
            }
        }
        // No rungs, or flat ground: no roughness.
        assert_eq!(
            relief_slope_variance(base, 0.0, 0.67, 0.0, 0.5, 0.5, &[]),
            0.0
        );
        assert_eq!(
            relief_slope_variance(base, 4.0, 0.67, 0.0, 0.0, 0.0, &[]),
            0.0
        );
    }

    /// ★★★ **A FADE BAND MUST NOT MOVE THE NOISE LATTICE** (docs/46 row 89). The old blend handed the
    /// relief law a base feature that varied with the fade weight, so the octave wavelengths varied
    /// with it and the lattice phase at a continental position jumped by whole cells between
    /// neighbouring vertices. The fixed ladder keeps neighbours' relief within what the slope law
    /// permits across their separation, whatever the datum under them.
    #[test]
    fn the_octave_ladder_does_not_move_with_the_datum() {
        let mats = crate::materials::load();
        let g = &mats[crate::materials::index_of(&mats, "granite")];
        let mu = g.friction_coefficient as f64;
        let h_crit =
            crate::granular::critical_bank_height(g.fracture_strength, g.density, 9.81) as f64;
        // A continental position, where f32 lattice phase is most sensitive to wavelength.
        let (x, z) = (7.6e5, 5.17e6);
        let raster = 19_546.0;
        let octaves = (raster / 30.0f64).log2();
        // The OLD form: two neighbours 0.5 m apart whose blended base differs by 0.3% (fade weights
        // 0.110 and 0.111 with a 3.3 m pixel) — the lattice phase of the coarsest octave moves by
        // `z/λ` ≈ 4 cells, so the two answers are unrelated.
        let base_of = |w: f64| raster * (3.3f64 / raster).powf(w);
        let old_a = micro_relief_m(x, z, base_of(0.110), octaves, mu, h_crit, 0.16);
        let old_b = micro_relief_m(x, z + 0.5, base_of(0.111), octaves, mu, h_crit, 0.16);
        // The FIXED ladder, same two points, same two trusts.
        let new_a =
            micro_relief_blended_m(x, z, raster, octaves, mu, h_crit, 0.16, 0.16, 3.3, 0.110);
        let new_b = micro_relief_blended_m(
            x,
            z + 0.5,
            raster,
            octaves,
            mu,
            h_crit,
            0.16,
            0.16,
            3.3,
            0.111,
        );
        println!(
            "old neighbours differ by {:.2} m; fixed ladder by {:.4} m",
            (old_a - old_b).abs(),
            (new_a - new_b).abs()
        );
        // Half a metre of ground cannot carry more than the steepest permitted slope's worth of drop
        // — and the generated term must be well under even that.
        assert!(
            (new_a - new_b).abs() < 0.5 * mu,
            "neighbours 0.5 m apart differ by {:.3} m of generated relief",
            (new_a - new_b).abs()
        );
        // The old form is the defect this test exists for: state it, so the gate is seen to bite.
        assert!(
            (old_a - old_b).abs() > 10.0 * (new_a - new_b).abs().max(1e-3),
            "the moving ladder no longer misbehaves here (old {:.3} vs new {:.3}) — re-examine the test",
            (old_a - old_b).abs(),
            (new_a - new_b).abs()
        );
        // At zero trust the blended form IS the plain one; at full trust nothing coarser than two
        // pixels is generated, and the sub-pixel octaves survive.
        let plain = micro_relief_m(x, z, raster, octaves, mu, h_crit, 0.16);
        let zero = micro_relief_blended_m(x, z, raster, octaves, mu, h_crit, 0.16, 0.16, 3.3, 0.0);
        assert_eq!(plain, zero);
        let full = micro_relief_blended_m(x, z, raster, octaves, mu, h_crit, 0.16, 0.16, 3.3, 1.0);
        let sub_only = micro_relief_m(x, z, raster, octaves, mu, h_crit, 0.16)
            - micro_relief_blended_m(x, z, raster, octaves, mu, h_crit, 0.16, 0.16, 3.3, 1.0);
        assert!(full.abs() < plain.abs().max(1.0) && sub_only.is_finite());
    }

    /// ★★★ **THE BAND LIMIT MUST CONVERGE** (docs/46 row 53) — what makes a renderer's smoothed ground
    /// an approximation rather than a fudge.
    ///
    /// The model owns the ground's height at a fixed physical floor; the mesh asks the SAME function
    /// with its own cell, which drops every octave finer than that cell. Legitimate under docs/68 §1b
    /// only if the two converge: a finer mesh must approach the model's answer, not merely differ from
    /// it by a different amount.
    ///
    /// MEASURED live at Galway the day this landed: at a 999 m cell the drawn ground sat 0.31 m from
    /// the model's, at 32 m it was 2.5 mm, and once the streamed tiles covered it was exactly zero.
    /// Before the two were one function it was **12.3 m** and did not converge at all, because they
    /// were different computations.
    #[test]
    fn a_coarser_band_limit_approaches_the_full_answer_as_it_refines() {
        let mats = crate::materials::load();
        let g = &mats[crate::materials::index_of(&mats, "granite")];
        let mu = g.friction_coefficient as f64;
        let h_crit =
            crate::granular::critical_bank_height(g.fracture_strength, g.density, 9.81) as f64;
        let base: f64 = 2_000.0; // the finest measured datum here
        let floor: f64 = 0.01; // what the model commits to
        let full: f64 = (base / floor).log2();
        // The model's own answer at a point.
        let at = |octaves: f64| micro_relief_m(1234.5, -678.9, base, octaves, mu, h_crit, 0.4);
        let truth = at(full);

        let mut last = f64::INFINITY;
        println!("  cell (m)   octaves   relief      |error|");
        for cell in [1000.0f64, 100.0, 10.0, 1.0, 0.1] {
            let octaves = (base / cell).max(1.0).log2().min(full);
            let err = (at(octaves) - truth).abs();
            println!(
                "  {cell:>8.1}   {octaves:>6.2}   {:>8.4}   {err:.5}",
                at(octaves)
            );
            assert!(
                err <= last + 1e-12,
                "refining the band limit must not move AWAY from the model's answer: \
                 {err:.6} at {cell} m against {last:.6} before it"
            );
            last = err;
        }
        // And the finest band limit is essentially the answer itself.
        assert!(
            last < 0.01,
            "a 0.1 m cell should be within a centimetre of the full answer, off by {last:.4}"
        );
    }

    /// **WHY THE GROUND FLATTENS ON DESCENT, part 1 of 2: the amplitude law is scale-INVARIANT below
    /// ~2 km, so zooming in cannot reveal more roughness** (docs/46 row 27).
    ///
    /// [`relief_amplitude_m`] is `min(drop/2, λ/4)`. For a cohesive rock the cohesion term wins the OR at
    /// every wavelength a camera cares about — granite's `h_crit` is 453 m — so the binding term is the
    /// `λ/4` NO-OVERHANG cap, which is a property of a HEIGHTFIELD, not of the rock. Amplitude ∝ wavelength
    /// is Hurst exponent H = 1: the smoothest self-affine surface there is, and the one whose slope is
    /// identical at every scale. Real topography has H ≈ 0.5–0.7, i.e. it gets relatively ROUGHER as you
    /// look closer, which is exactly the thing a descent is supposed to reveal.
    ///
    /// This test does not assert that H = 1 is right. It pins that it is what we currently DO, so the day
    /// someone gives the generator a real Hurst exponent, this fails and points at the reason it existed.
    #[test]
    fn generated_relief_has_the_same_slope_at_every_scale_below_two_km() {
        let mats = crate::materials::load();
        let g = &mats[crate::materials::index_of(&mats, "granite")];
        let mu = g.friction_coefficient as f64;
        let h_crit =
            crate::granular::critical_bank_height(g.fracture_strength, g.density, 9.81) as f64;
        // Below the wavelength where cohesion stops being the larger term, every octave has the SAME
        // amplitude-to-wavelength ratio, and it is the heightfield's λ/4, not anything the material said.
        for e in 6..20 {
            let lam = 19_550.0 / (1u64 << e) as f64;
            let ratio = relief_amplitude_m(lam, mu, h_crit) / lam;
            assert!(
                (ratio - 0.25).abs() < 1e-9,
                "λ={lam} m: amplitude/wavelength {ratio} — expected the λ/4 heightfield cap"
            );
        }
        // And it really is the cap rather than the physics: the material's own permitted drop is far
        // larger at these wavelengths, so nothing about granite is being consulted here.
        let lam = 100.0;
        assert!(
            h_crit * 0.5 > lam * 0.25,
            "the cohesion term must be the one being discarded by the cap"
        );
    }

    /// **WHY THE GROUND FLATTENS ON DESCENT, part 2 of 2, and the dominant term: `slope_fraction` compares
    /// two quantities measured four orders of magnitude apart** (docs/46 row 27).
    ///
    /// Terra builds it as `local_raster_gradient / mu` — but the gradient is taken over a baseline of TWO
    /// RASTER TEXELS, 39 km on the shipped Earth, while `mu` is a grain-scale material property. A 39 km
    /// baseline cannot be steep, and this test **measures the shipped raster to say so** rather than
    /// citing a number: it reproduces `Terra::build_cap`'s own sampling (±360/w degrees over a
    /// `2·raster_step` run) across the real elevation PNG and reports the distribution. Everest itself
    /// comes out at ~0.008, because averaging over 39 km flattens it.
    ///
    /// The consequence is the reported symptom: below ~20 km altitude the frame fits inside ONE raster
    /// texel, so measured elevation contributes only a smooth ramp and ALL visible roughness has to come
    /// from the generated relief — which is being scaled by that number.
    #[test]
    fn a_regional_gradient_cannot_reach_a_material_scale_slope() {
        let mats = crate::materials::load();
        let g = &mats[crate::materials::index_of(&mats, "granite")];
        let mu = g.friction_coefficient as f64;
        let h_crit =
            crate::granular::critical_bank_height(g.fracture_strength, g.density, 9.81) as f64;
        // The mismatch itself, which is the defect: the numerator is sampled over a baseline of two
        // raster texels while the denominator governs slopes at the wavelengths the relief is actually
        // generated at. Four orders of magnitude apart, so the ratio is not a fraction of anything.
        let baseline_m = 2.0 * 19_546.0;
        let finest_generated_wavelength_m = 19_550.0 / (1u64 << 16) as f64; // the 16-octave budget
        assert!(
            baseline_m / finest_generated_wavelength_m > 1.0e5,
            "the slope is measured over a baseline {}x the features it is scaling",
            baseline_m / finest_generated_wavelength_m
        );

        // **MEASURED on the raster the scene actually draws**, sampled exactly as `Terra::build_cap`
        // samples it. This is the whole claim, and it is now re-run on every commit.
        //
        // The bounds below are loose brackets around what the shipped data measures (printed on every
        // run), not targets: they exist to catch the raster being replaced or the sampler moving, and
        // they are deliberately far from the measured values so ordinary noise cannot trip them.
        // ★ Doing this in-suite CORRECTED the first version of this measurement. It was originally taken
        // by a separate script that reimplemented `Raster::coords` with a half-texel offset the engine
        // does not have. Over 16k points that is invisible — the median and p90 agreed to three digits —
        // but at a single named point in the steepest terrain on Earth it lands in a different texel, and
        // it reported Everest as 0.008 when the engine reads 0.033. A reimplementation of the thing under
        // test is a second answer to the same question (Law II), and this is what it cost.
        let (elev, range) = crate::terra::raster::shipped::earth_elevation();
        let r_m = 6.371e6;
        let raster_step_m = elev.texel_arc_m(r_m);
        let d = 360.0 / elev.w as f64;
        let tier_slope = |lat: f64, lon: f64| {
            let e = |la: f64, lo: f64| elev.elevation_m_at(la, lo, range[0], range[1]);
            let run = (2.0 * raster_step_m).max(1.0);
            let dn = (e(lat + d, lon) - e(lat - d, lon)) / run;
            let de = (e(lat, lon + d) - e(lat, lon - d)) / run;
            (dn * dn + de * de).sqrt()
        };
        // Everest: the steepest place there is, and the raster reads it as almost flat.
        let everest = tier_slope(27.99, 86.93);
        assert!(
            everest < 0.05,
            "even Everest reads as a gentle regional tilt, got {everest}"
        );
        // The distribution over land. `elevation > 1 m` stands in for land here (the raster carries
        // bathymetry, so ocean is strongly negative).
        let mut land: Vec<f64> = Vec::new();
        for i in 0..128 {
            for j in 0..128 {
                let lat = -60.0 + 120.0 * i as f64 / 127.0;
                let lon = -180.0 + 360.0 * j as f64 / 127.0;
                if elev.elevation_m_at(lat, lon, range[0], range[1]) > 1.0 {
                    land.push(tier_slope(lat, lon));
                }
            }
        }
        assert!(
            land.len() > 2_000,
            "enough land samples to be a distribution"
        );
        land.sort_by(f64::total_cmp);
        let pct = |p: f64| land[((land.len() - 1) as f64 * p) as usize];
        let (median, p90, worst) = (pct(0.5), pct(0.9), land[land.len() - 1]);
        assert!(
            median / mu < 0.01,
            "typical land is scaled to nearly nothing: median slope {median} → fraction {}",
            median / mu
        );
        assert!(
            worst / mu < 0.20,
            "nowhere on Earth does a 39 km baseline approach the material limit: worst {worst} → fraction {}",
            worst / mu
        );
        println!(
            "tier_slope over land: median {median:.5} (fraction {:.5}), p90 {p90:.5}, worst {worst:.5} (fraction {:.5}); Everest {everest:.5}",
            median / mu,
            worst / mu
        );

        // What that costs the picture, at the roughest value the shipped raster actually produces,
        // against the value the law is written in terms of (1.0).
        let span = 109.0; // what a 100 m camera has in frame at 60° fov
        let octaves = (19_550.0f64 / (span / 192.0)).max(1.0).log2().min(16.0);
        let pp = |sf: f64| {
            let h: Vec<f64> = (0..400)
                .map(|i| {
                    micro_relief_m(
                        i as f64 * span / 400.0,
                        0.0,
                        19_550.0,
                        octaves,
                        mu,
                        h_crit,
                        sf,
                    )
                })
                .collect();
            h.iter().cloned().fold(f64::MIN, f64::max) - h.iter().cloned().fold(f64::MAX, f64::min)
        };
        // Fed from the MEASUREMENT above, not from constants — so if the shipped raster is ever replaced
        // with finer data, this test reports the new consequence instead of the old one.
        let (roughest, median_land) = (pp(worst / mu), pp(median / mu));
        println!(
            "relief in a {span:.0} m frame at 100 m altitude: {roughest:.2} m at Earth's roughest, {median_land:.2} m on median land"
        );
        assert!(
            roughest / span < 0.15,
            "even Earth's roughest 39 km gradient yields a gentle grade in frame, got {}",
            roughest / span
        );
        assert!(
            median_land / span < 0.005,
            "typical land yields a billiard table in frame, got {}",
            median_land / span
        );
    }

    /// **What Earth's own roughness actually does with scale — the exponent the generator should have had**
    /// (docs/46 row 27).
    ///
    /// The generator's amplitude ∝ wavelength is Hurst exponent **H = 1**, which is an assumption nobody
    /// made deliberately — it falls out of the `λ/4` heightfield cap binding at every wavelength. This
    /// measures the real thing from the raster the scene draws, so the assumption can be replaced by a
    /// number instead of by another assumption.
    ///
    /// **Method: the structure function** (the variogram). For a self-affine surface the RMS height
    /// difference between two points a distance `r` apart grows as `r^H`, so a log-log fit of RMS Δz
    /// against `r` has slope `H` directly. Pairs are taken along great circles from golden-angle sample
    /// points — deterministic, no seed, uniform over the sphere — and **both ends must be land**: the sea
    /// floor is a different surface with different statistics, and the coastline between them is a
    /// kilometres-tall step that would dominate anything measured across it.
    ///
    /// **What this can and cannot say.** The raster resolves 19.5 km, so the honest fitting range is
    /// ~39 km (two texels, clear of the bilinear smoothing at one) to a few hundred km — under two
    /// decades. Extrapolating an exponent measured there down to metre wavelengths is FOUR MORE DECADES,
    /// and that extrapolation is a declared model, not a measurement (Law V). What it does establish is
    /// the thing the current law gets wrong: real topography is not H = 1, so a generator built on `λ/4`
    /// is not merely uncalibrated, it has the wrong SHAPE, and no multiplier fixes a wrong exponent.
    #[test]
    fn earths_topography_is_self_affine_and_its_exponent_is_not_one() {
        let (elev, range) = crate::terra::raster::shipped::earth_elevation();
        let mask = crate::terra::raster::shipped::earth_landmask();
        let r_m = 6.371e6;
        let texel = elev.texel_arc_m(r_m);

        // A great-circle step of `dist_m` on bearing `az` from (lat, lon), in degrees.
        let offset = |lat: f64, lon: f64, az: f64, dist_m: f64| -> (f64, f64) {
            let d = dist_m / r_m;
            let (la, lo) = (lat.to_radians(), lon.to_radians());
            let lat2 = (la.sin() * d.cos() + la.cos() * d.sin() * az.cos()).asin();
            let lon2 = lo + (az.sin() * d.sin() * la.cos()).atan2(d.cos() - la.sin() * lat2.sin());
            (lat2.to_degrees(), lon2.to_degrees())
        };

        // Golden-angle points: uniform over the sphere, deterministic, identical every run.
        const N: usize = 20_000;
        let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
        let lags: Vec<f64> = (0..6).map(|k| texel * (1u32 << k) as f64).collect();
        let mut sum = vec![0.0f64; lags.len()];
        let mut cnt = vec![0usize; lags.len()];
        let mut land_points = 0usize;
        for i in 0..N {
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / N as f64;
            let lat = z.asin().to_degrees();
            let lon = ((i as f64 * golden) % std::f64::consts::TAU).to_degrees() - 180.0;
            if !mask.land_at(lat, lon) {
                continue;
            }
            land_points += 1;
            let e0 = elev.elevation_m_at(lat, lon, range[0], range[1]);
            for (li, &lag) in lags.iter().enumerate() {
                for a in 0..8 {
                    let az = a as f64 * std::f64::consts::TAU / 8.0;
                    let (lat2, lon2) = offset(lat, lon, az, lag);
                    if !mask.land_at(lat2, lon2) {
                        continue;
                    }
                    let d = elev.elevation_m_at(lat2, lon2, range[0], range[1]) - e0;
                    sum[li] += d * d;
                    cnt[li] += 1;
                }
            }
        }
        assert!(land_points > 3_000, "enough land to be a measurement");

        let rms: Vec<f64> = (0..lags.len())
            .map(|i| (sum[i] / cnt[i].max(1) as f64).sqrt())
            .collect();
        for i in 0..lags.len() {
            println!(
                "  lag {:8.1} km   RMS dz {:8.1} m   ({} pairs)",
                lags[i] / 1000.0,
                rms[i],
                cnt[i]
            );
        }
        // Least-squares slope of log(RMS) against log(lag), skipping the shortest lag: at one texel the
        // bilinear interpolation is smoothing the very quantity being measured.
        let fit = |from: usize| {
            let xs: Vec<f64> = lags[from..].iter().map(|l| l.ln()).collect();
            let ys: Vec<f64> = rms[from..].iter().map(|v| v.ln()).collect();
            let n = xs.len() as f64;
            let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
            let num: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
            let den: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
            num / den
        };
        let h = fit(1);
        println!(
            "  Hurst exponent H = {h:.3} over {:.0}-{:.0} km ({} land points)",
            lags[1] / 1000.0,
            lags[lags.len() - 1] / 1000.0,
            land_points
        );
        println!(
            "  anchor: RMS dz at one raster texel ({:.1} km) = {:.1} m",
            texel / 1000.0,
            rms[0]
        );
        // The finding: Earth's land is self-affine with an exponent well under 1. The generator's implied
        // H = 1 is not a calibration error, it is the wrong shape — at 10 m wavelength, `λ^1` is smaller
        // than `λ^H` by (19_550/10)^(1-H), which is a factor of tens.
        assert!(
            (0.2..0.95).contains(&h),
            "H should land in the self-affine range reported for topography, got {h}"
        );
        assert!(
            h < 0.9,
            "the measurement must actually refute the generator's implied H = 1, got {h}"
        );
        let understatement = (19_550.0f64 / 10.0).powf(1.0 - h);
        println!(
            "  at 10 m wavelength, H=1 understates the measured exponent by {understatement:.0}x"
        );
        assert!(
            understatement > 5.0,
            "and the gap must matter at metre scale"
        );
    }

    fn ctrl() -> ResolutionController {
        ResolutionController::default() // 1 mrad angular resolution, 1 mm floor
    }

    /// **The relief this module generates must be STABLE by the engine's own slope law.**
    ///
    /// This is the guard the engine did not have, and its absence is why a wrong slope rule could be written
    /// here with nothing objecting. `granular` has carried Mohr-Coulomb all along (`face_stable`,
    /// `repose_allowance`) precisely so that *"ground and grain answer the slope question with ONE law"* —
    /// and a new module restating it in its own terms broke that silently, while every test still passed. A
    /// name check would not have caught it. This does: every octave of generated relief is handed back to
    /// `granular::face_stable` as the face it implies, and must be held up. If either side's physics moves,
    /// this fails.
    #[test]
    fn generated_relief_is_stable_by_the_engines_own_slope_law() {
        let mats = crate::materials::load();
        for id in ["granite", "basalt", "sand", "dirt", "grass", "clay", "snow"] {
            let m = &mats[crate::materials::index_of(&mats, id)];
            let mu = m.friction_coefficient as f64;
            let h_crit =
                crate::granular::critical_bank_height(m.fracture_strength, m.density, 9.81) as f64;
            for lambda in [0.01_f64, 0.1, 1.0, 10.0, 100.0, 1000.0] {
                let amp = relief_amplitude_m(lambda, mu, h_crit);
                // The face this relief implies: a crest-to-trough drop over half a wavelength of run,
                // standing in material of its own height.
                let (drop, run) = ((2.0 * amp) as f32, (lambda * 0.5) as f32);
                assert!(
                    crate::granular::face_stable(drop, run, drop, mu as f32, h_crit as f32),
                    "{id} at lambda={lambda} m: generated a {drop:.4} m face over {run:.4} m that the \
                     engine's own Mohr-Coulomb test says would fail"
                );
                assert!(
                    amp <= lambda * 0.25 + 1e-12,
                    "{id} lambda={lambda}: relief cannot overhang"
                );
            }
        }
    }

    /// **Cohesion, not friction, is why rock stands steep** — the fact that refuted the first version of
    /// this rule. Sand grips HARDER than granite, so a friction-only criterion made sand the craggier
    /// material; the difference is entirely cohesion, and asking `granular` gets it right.
    #[test]
    fn cohesionless_sand_cannot_stand_what_granite_can() {
        let mats = crate::materials::load();
        let get = |id: &str| {
            let m = &mats[crate::materials::index_of(&mats, id)];
            (
                m.friction_coefficient as f64,
                crate::granular::critical_bank_height(m.fracture_strength, m.density, 9.81) as f64,
            )
        };
        let (g_mu, g_h) = get("granite");
        let (s_mu, s_h) = get("sand");
        assert!(
            s_mu > g_mu,
            "sand grips harder ({s_mu} vs {g_mu}) - friction alone is not the answer"
        );
        assert_eq!(
            s_h, 0.0,
            "and cohesionless sand holds no bank at all: that IS the difference"
        );
        assert!(g_h > 100.0, "granite holds a substantial bank ({g_h:.0} m)");

        // At a SMALL scale cohesion dominates and rock is craggier than sand.
        let (rock, sand) = (
            relief_amplitude_m(0.1, g_mu, g_h),
            relief_amplitude_m(0.1, s_mu, s_h),
        );
        assert!(
            rock > sand,
            "at 10 cm rock is craggier than sand ({rock:.4} vs {sand:.4})"
        );
        // But only just — and the reason is worth pinning, because it is a limit of the DRAWING and not of
        // the ground: granite's cohesion permits a 1,057 m bank, so below ~2 km wavelength its ceiling is
        // the heightfield's own `lambda/4` (a height cannot overhang) rather than anything physical. Rock is
        // simply "as rough as a heightfield can express" across that whole range — and what it throws away
        // is REAL: arches and undercuts do form in stone.
        assert!(
            (rock - 0.1 * 0.25).abs() < 1e-12,
            "rock is at the representational cap, not a physical one ({rock:.5})"
        );

        // At a LARGE scale friction dominates for both — and then SAND stands steeper, because its
        // friction coefficient is genuinely higher (0.67 vs 0.60). Surprising, and correct: a dune field can
        // carry a steeper sustained slope than granite's friction alone would. It is only cohesion that
        // makes rock the steeper material, and cohesion is a small-scale term.
        let (rock_km, sand_km) = (
            relief_amplitude_m(10_000.0, g_mu, g_h),
            relief_amplitude_m(10_000.0, s_mu, s_h),
        );
        assert!(
            sand_km > rock_km,
            "at 10 km sand's higher friction wins ({sand_km:.0} vs {rock_km:.0}) - cohesion is small-scale"
        );

        // Sand is SELF-SIMILAR: with no cohesion its amplitude is pure repose at every scale, which is why
        // dunes look the same close up and far away.
        for lambda in [0.01_f64, 1.0, 100.0, 10_000.0] {
            let expect = (lambda * 0.5 * s_mu * 0.5).min(lambda * 0.25);
            let got = relief_amplitude_m(lambda, s_mu, s_h);
            // RELATIVE tolerance: `granular::repose_allowance_on` works in f32 (it serves the voxel
            // heightfield), so a round trip through it carries f32 precision, not f64.
            assert!(
                (got - expect).abs() <= 1e-5 * expect.abs(),
                "sand at lambda={lambda} is its own repose slope and nothing else ({got} vs {expect})"
            );
        }
    }

    /// **Where the heightfield cap discards real geometry, and where there is nothing to discard.**
    ///
    /// Robin (2026-07-24): *"arches and overhangs, while rare, do form … but in stone, not soil/regolith."*
    /// Correct — and the criterion is already in the engine: `h_crit = c/(ρg)` is the tallest bank a material
    /// holds by itself, so a height cannot express what that material does below a wavelength of about
    /// `2·h_crit`, and can express everything above it. MEASURED from the catalogue:
    ///
    /// ```text
    /// material     h_crit     overhangs possible below λ
    /// sand,gravel   0 m        never, at any scale   (cohesionless)
    /// dirt          0.36 m     0.73 m                (a stream-bank undercut)
    /// grass         1.09 m     2.18 m
    /// clay          1.70 m     3.40 m
    /// snow          6.80 m    13.6 m                 (CORNICES — they really do overhang)
    /// sandstone   222 m      443 m
    /// limestone   378 m      755 m
    /// granite     453 m      906 m
    /// basalt      510 m     1019 m                   (arches, at any human scale)
    /// ice         159 m      318 m                   (séracs, ice cliffs)
    /// ```
    ///
    /// So at arch scale the split is exactly the one Robin drew — soil and regolith are repose-limited,
    /// stone is not — with snow the honest exception, because a snow cornice overhangs by metres and that is
    /// why it is a mountaineering hazard. Where the cap bites it is discarding REAL geometry, and its
    /// resolved form is matter: an arch is simply rock with air under it, which the voxel/SPH path can hold
    /// and a heightfield cannot.
    #[test]
    fn the_heightfield_cap_bites_only_where_overhangs_actually_form() {
        let mats = crate::materials::load();
        let props = |id: &str| {
            let m = &mats[crate::materials::index_of(&mats, id)];
            (
                m.friction_coefficient as f64,
                crate::granular::critical_bank_height(m.fracture_strength, m.density, 9.81) as f64,
            )
        };
        let capped = |id: &str, lambda: f64| {
            let (mu, h) = props(id);
            (relief_amplitude_m(lambda, mu, h) - lambda * 0.25).abs() < 1e-12
        };

        // COHESIONLESS: repose binds at every scale — no overhanging dune exists to be discarded.
        for id in ["sand", "gravel"] {
            assert_eq!(props(id).1, 0.0, "{id} is cohesionless");
            for lambda in [0.001_f64, 0.1, 10.0, 10_000.0] {
                assert!(
                    !capped(id, lambda),
                    "{id} at lambda={lambda} is repose-limited, never capped"
                );
            }
        }

        // ARCH SCALE (10 m): soil and regolith are repose-limited; stone and ice are not. Robin's split.
        for id in ["dirt", "clay", "grass"] {
            assert!(
                !capped(id, 10.0),
                "a ten-metre {id} arch does not form, so nothing is discarded"
            );
        }
        for id in ["granite", "basalt", "limestone", "sandstone", "ice"] {
            assert!(
                capped(id, 10.0),
                "{id} can arch at ten metres and a heightfield cannot hold it"
            );
        }
        // SNOW is the honest exception: cornices overhang by metres.
        assert!(
            capped("snow", 10.0),
            "a snow cornice overhangs — that is why it is a hazard"
        );
        assert!(!capped("snow", 40.0), "but not at forty metres");

        // The boundary is h_crit, not the material's category: even soil is capped well below its own bank
        // height, because a centimetre undercut in damp dirt is real.
        assert!(
            capped("dirt", 0.1),
            "a decimetre undercut in damp dirt is real"
        );
        let (_, dirt_h) = props("dirt");
        assert!(
            !capped("dirt", 4.0 * dirt_h),
            "and well above ~2*h_crit ({dirt_h:.2} m) it is repose-limited again"
        );
    }

    /// Generated relief is ROUGHNESS on measurement, deterministic, and it fades in. Determinism is Law IV,
    /// not a nicety: if looking away and back gave different hills, the camera would decide what is true.
    #[test]
    fn micro_relief_is_deterministic_roughness_that_fades_in_with_detail() {
        let mats = crate::materials::load();
        let gr = &mats[crate::materials::index_of(&mats, "granite")];
        let (mu, h_crit) = (
            gr.friction_coefficient as f64,
            crate::granular::critical_bank_height(gr.fracture_strength, gr.density, 9.81) as f64,
        );
        let base = 90.0; // the elevation raster's ground resolution - where measurement runs out
        let r =
            |x: f64, z: f64, oct: f64, frac: f64| micro_relief_m(x, z, base, oct, mu, h_crit, frac);

        // Same place, same answer, even after sampling elsewhere in between.
        let a = r(1234.5, -678.9, 4.0, 1.0);
        let _ = r(0.0, 0.0, 4.0, 1.0);
        assert_eq!(
            a,
            r(1234.5, -678.9, 4.0, 1.0),
            "the same ground, every time"
        );

        // Nothing requested, nothing added - the measured surface untouched.
        assert_eq!(r(1234.5, -678.9, 0.0, 1.0), 0.0, "no octaves => no change");
        assert_eq!(
            r(1234.5, -678.9, 6.0, 0.0),
            0.0,
            "and flat ground stays flat"
        );

        // FLAT GROUND STAYS FLAT: the slope fraction is what stops a plain coming out like a mountainside.
        let (steep, gentle) = (r(50.0, 50.0, 6.0, 1.0).abs(), r(50.0, 50.0, 6.0, 0.1).abs());
        assert!(
            gentle < steep * 0.2,
            "a gentle slope is far smoother ({gentle:.4} vs {steep:.4})"
        );

        // It FADES IN: a fractional octave lands between its neighbours, so nothing pops.
        let (o3, o3h, o4) = (
            r(50.0, 50.0, 3.0, 1.0),
            r(50.0, 50.0, 3.5, 1.0),
            r(50.0, 50.0, 4.0, 1.0),
        );
        assert!(
            (o3h - o3).abs() <= (o4 - o3).abs() + 1e-9,
            "a half octave sits between {o3:.5} and {o4:.5}, got {o3h:.5}"
        );

        // ROUGHNESS, not elevation: over a 2D spread the mean is small against the amplitude it works at.
        let amp = relief_amplitude_m(base * 0.5, mu, h_crit);
        let n = 40;
        let mut sum = 0.0;
        for i in 0..n {
            for j in 0..n {
                sum += r(i as f64 * 7.3, j as f64 * 5.1, 5.0, 1.0);
            }
        }
        let mean = sum / (n * n) as f64;
        assert!(
            mean.abs() < 0.25 * amp,
            "relief neither raises nor lowers the ground (mean {mean:.4} m vs amplitude {amp:.4} m)"
        );
    }

    /// Closer must ALWAYS mean finer, with no flat spots and no reversals — that is what "continually
    /// adjusting to camera perception" means.
    #[test]
    fn detail_refines_monotonically_as_the_camera_approaches() {
        let c = ctrl();
        let dists = [8_000_000.0, 100_000.0, 1_000.0, 100.0, 10.0, 2.0];
        let mut prev = f64::INFINITY;
        for d in dists {
            let t = texel_size_m(&c, d);
            assert!(
                t < prev,
                "at {d} m the texel ({t}) must be finer than at the previous distance ({prev})"
            );
            prev = t;
        }
    }

    /// The numbers a person would sanity-check: at orbital altitude you resolve kilometres; standing on
    /// it you resolve millimetres. If these are wrong the whole feature is decorative.
    #[test]
    fn resolvable_detail_matches_the_scale_you_are_viewing_from() {
        let c = ctrl();
        // 8,000 km up (Terra's default): ~1 mrad × 8e6 m = 8 km. You cannot see a boulder.
        let orbital = texel_size_m(&c, 8_000_000.0);
        assert!(
            (7_000.0..9_000.0).contains(&orbital),
            "orbital texel {orbital} m should be ~8 km"
        );
        // 2 m up (standing): ~2 mm. Individual pebbles are resolvable — which is why the ground must
        // not be a single flat triangle there.
        let standing = texel_size_m(&c, 2.0);
        assert!(
            (0.001..0.01).contains(&standing),
            "standing texel {standing} m should be ~2 mm"
        );
        assert!(
            orbital / standing > 1e5,
            "the span from orbit to standing is five orders of magnitude — that is the whole problem"
        );
    }

    /// The floor is real: you cannot usefully resolve below the controller's declared minimum, however
    /// close you get. Without it, detail would diverge as distance → 0.
    #[test]
    fn detail_never_goes_below_the_declared_floor() {
        let c = ctrl();
        for d in [1.0, 0.1, 0.001, 0.0] {
            assert!(
                texel_size_m(&c, d) >= c.min_grain_radius,
                "floor breached at {d} m"
            );
        }
    }

    /// docs/46 row 103: generated relief has a value of its own at every point, however far the
    /// point is from the body's origin of coordinates. (Its noise was asked in `f32`: twenty
    /// thousand kilometres along a surface, one `f32` step is two metres, so every point inside
    /// two metres had ONE relief and the ground between them was a stair. Under the eye the
    /// mesh's spokes are centimetres apart and each stair lit as a ray: the starburst.)
    #[test]
    fn relief_does_not_move_in_steps_far_from_the_origin() {
        let (x0, z0) = (-1.3e7, 4.1e6);
        let v: Vec<f64> = (0..2000)
            .map(|i| micro_relief_m(x0 + i as f64 * 1e-3, z0, 474.0, 9.0, 0.6, 5.0, 1.0))
            .collect();
        let moved = v.windows(2).filter(|w| w[0] != w[1]).count();
        assert!(
            moved > 1900,
            "of 1999 millimetre steps, {moved} moved the relief"
        );
        // And no step is a jump: two metres of ground whose finest wave is ~0.5 m.
        let worst = v
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f64::max);
        let mean = v.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / 1999.0;
        assert!(
            worst < 20.0 * mean,
            "worst step {worst} m against a mean of {mean} m"
        );
    }

    /// Octaves must be CONTINUOUS in distance. A jump means a visible pop as the camera moves, which is
    /// the render reporting on the renderer rather than the world.
    #[test]
    fn octave_count_is_continuous_so_detail_cannot_pop() {
        let c = ctrl();
        let base = 1000.0; // a 1 km raster cell
        let mut prev = detail_octaves(&c, 1_000_000.0, base);
        let mut d = 1_000_000.0;
        while d > 2.0 {
            let next_d = d * 0.97; // 3% closer each step
            let n = detail_octaves(&c, next_d, base);
            assert!(
                (n - prev).abs() < 0.1,
                "octaves jumped {prev} -> {n} between {d} m and {next_d} m — that is a pop"
            );
            assert!(n >= prev, "moving closer must never REDUCE detail");
            prev = n;
            d = next_d;
        }
        assert!(
            prev > 15.0,
            "closing from 1000 km to 2 m on a 1 km cell needs many octaves, got {prev}"
        );
    }

    /// Far enough away, added detail is not merely unnecessary — it is invisible, so the honest answer
    /// is zero extra work.
    #[test]
    fn no_octaves_are_spent_on_detail_the_viewer_cannot_resolve() {
        let c = ctrl();
        // A 1 mm feature viewed from 8,000 km: hopeless.
        assert_eq!(detail_octaves(&c, 8_000_000.0, 0.001), 0.0);
        // The same feature from 1 m: worth it.
        assert!(detail_octaves(&c, 1.0, 0.001) >= 0.0);
    }

    /// **The spacewalk.** Two things in ONE frame, at wildly different distances, must get wildly
    /// different detail — the Earth below and the debris arriving at the visor. This is the guard
    /// against anyone collapsing detail to a single per-frame level.
    #[test]
    fn objects_at_different_distances_get_their_own_detail_in_the_same_frame() {
        let c = ctrl();
        let earth_below_m = 400_000.0; // low Earth orbit
        let debris_at_visor_m = 2.0;

        let earth = texel_size_m(&c, earth_below_m);
        let debris = texel_size_m(&c, debris_at_visor_m);

        assert!(
            earth / debris > 10_000.0,
            "the planet ({earth} m/texel) and the debris ({debris} m/texel) must differ by orders of \
             magnitude; a single global LOD level cannot serve both"
        );
        // Concretely: hundreds of metres per texel for the planet, millimetres for the debris.
        assert!(
            earth > 100.0,
            "the Earth 400 km away needs no sub-metre detail, got {earth} m"
        );
        assert!(
            debris < 0.01,
            "the debris at arm's length does, got {debris} m"
        );
    }

    /// Detail must follow VIEWABLE AREA, not just a raw number — a wide field of view at the same
    /// distance shows more world, so each texel covers more of it.
    #[test]
    fn view_span_grows_with_distance_and_field_of_view() {
        let narrow = view_span_m(100.0, 30f64.to_radians());
        let wide = view_span_m(100.0, 90f64.to_radians());
        assert!(
            wide > narrow * 2.0,
            "a 90-degree view spans far more than a 30-degree one"
        );
        assert!(view_span_m(200.0, 60f64.to_radians()) > view_span_m(100.0, 60f64.to_radians()));
        assert_eq!(view_span_m(0.0, 60f64.to_radians()), 0.0);
    }
}
