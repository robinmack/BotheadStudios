//! Integrity engine core.
//!
//! Phase 2: real Newtonian **self-gravity** from the world's aggregate voxel mass, and a rigid
//! sphere that falls under it (`F = ma`) and rests on the terrain. The layered voxel world and its
//! renderer come from Phase 1; densities in `data/materials.json` are now physically active — summed
//! voxel mass produces the gravitational field the sphere obeys.
//!
//! ## Scale & time
//! The Phase-1 test world is ~96 m across, so its real surface gravity is asteroid-scale micro-g
//! (~1e-5 m/s²) — correct physics, but far too slow to watch. `G` stays real; instead a **time
//! scale** fast-forwards the simulation for viewing (time-lapse, not fake gravity).
//!
//! ## Structure & testing
//! The pure simulation logic (materials, voxel store, mesher, gravity, body) compiles and unit-tests
//! **natively** (`cargo test`). Only the rendering/host layer is gated to the wasm target. TDD is
//! canonical for this project.

// On native builds the sim modules' only non-test consumer (the wasm renderer) is compiled out, so
// their API reads as "unused" there. The wasm build still enforces dead-code detection, and tests
// exercise them. (A future `matter-core` crate split, per docs, removes the need for this.)
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod accretion;
mod aggregate;
mod atmosphere;
mod axle; // docs/47 §3 — the revolute joint: holds a wheel's hub, frees ONE spin axis
mod bhtree;
mod blackbody; // Planck + the CIE observer: colour from temperature, for stars and (a follow-up) hot ejecta
mod body;
/// The physics clock: real elapsed time into whole fixed steps, so a slow machine simulates the same
/// world as a fast one. Not scene code — every scene needs it, and there is one right answer.
pub mod clock;
mod damage;
mod emission;
mod eos;
pub mod flexure; // docs/46 row 64 — the ELASTIC branch of docs/18: a slender body bends
mod geo; // THE lat/lon <-> direction conversion (one place, so the world cannot be mirrored in six)
/// GPU direct-sum self-gravity: the exact per-particle N-body force on the GPU, dispatched to when a
/// foreseen collision materialises particles above the CPU/GPU knee.
mod gpu_gravity;
/// docs/52 — acquiring a GPU with no browser and no canvas: the standalone engine's device entry point.
/// Native only; in the browser the device comes from the canvas context.
#[cfg(not(target_arch = "wasm32"))]
pub mod gpu_host;
mod gpu_layout; // docs/47 — GPU repr(C) layouts, pinned to the shader by test
/// docs/33 — THE GPU particle container (granular). Lifted out of `#[cfg(wasm32)] mod app`, where a
/// scene-agnostic container looked like the terrain scene's private machinery and no native build
/// compiled it. Sibling of `gpu_sph`: the two containers converge, their solvers stay specialized.
mod gpu_particles;
/// docs/50 — THE one GPU particle container: allocation, capacity/count, and the two-phase async
/// read-back, shared by the granular and SPH pipelines. Their SOLVERS stay specialized (docs/46 §1).
mod gpu_store;
pub mod granular;
mod grid;
pub mod substep; // docs/46 row 69 — one answer to "how small must a step be", and the block schedule // docs/47 §1 — the hierarchical spatial hash: no global cell size
                 // WebGPU host for sph_step.wgsl. Compiled on EVERY target, deliberately: it used to be wasm-only, but the
                 // only thing that actually required wasm was one `Rc<Cell<bool>>` in a `map_async` callback (see
                 // `gpu_sph::GpuSph::readback_ready`). That accident hid ~700 lines of shipping GPU host code from native
                 // `cargo check`/`cargo test` — the very trap CLAUDE.md rule 3 flags ("no in-crate tests") and that once
                 // shipped a non-compiling commit. Building it natively costs nothing (wgpu's types exist without a
                 // backend) and puts its shader-facing layouts under the suite. Running still needs a browser.
mod gpu_sph;
pub mod gravity;
mod hydrostatic;
mod impact;
pub mod pile;
mod planet;
/// docs/33 — scene-agnostic render scaffolding (`GpuMesh`, `UniformSlot`, `Camera`, the uniform PODs and
/// their helpers). Lifted out of `#[cfg(wasm32)] mod app`: all three scenes use these identically, so
/// they were never scene code, and living there kept them out of every native build.
mod render;
pub mod solar; // the engine's time signal: what the sky is doing at a place, from tilt + orbit
/// What the engine is holding, as it must be drawn — the one physics→picture mapping (docs/50).
pub use render::Drawn;
pub mod arc; // the out-and-back demo arc: one continuous camera path, surface <-> celestial, pacing derived
pub mod assembly; // docs/64 - matter with a shape, in a place
pub mod ballistics; // docs/46 row 33 - a confined gas doing work on a moving boundary
/// ONE entry point for "two things met — what does the engine do?". Delegates to the laws that already
/// own each half, so a new scene finds them instead of writing a third path.
/// What an assembly CONTAINS when it contains more than it could list: a rule that generates, plus the
/// exceptions the container remembers (docs/67 step 4). A planet holds 10^12 trees and no list of them.
pub mod containment;
/// docs/53 — the engine driven by a DEFINITION: builds the world, applies declared matter events through
/// the shared primitives, and steps. No scene struct, no canvas. This is what re-consumes the systems
/// deleting terrain orphaned (docs/46 ledger row 15).
pub mod flight;
/// A placed, stateful thing — an INSTANCE of an assembly type (docs/67 step 2). The type is the
/// species; this is the individual, and it is where damage, attitude, motion and containment live.
pub mod instance;
pub mod interaction;
mod intercept; // the launch-window solve: release time chosen so the site rotates under the impact
mod isotropy;
#[cfg(test)]
/// docs/00 — the Laws, made checkable: fails the build when a world file declares a quantity that must
/// emerge from matter. Availability of the Laws proved insufficient on its own (2026-07-21).
mod laws;
pub mod materials;
pub mod matter;
mod mesher;
mod neighbors;
mod orbit;
pub mod oxidation; // docs/46 row 31 - rapid oxidation: fires, charges, one reaction
pub mod recohere; // docs/61 — the batch downward rung: a settled particle field re-coheres to ground
pub mod refine; // docs/62, the upward rung: the celestial field initializes the local patch, conserved
/// The renderer as a thing you can ASK — what it holds, on the device, not what was intended
/// (docs/68 step 3). Built first because a photograph was the only instrument this engine had.
pub mod renderer;
pub mod resolution; // docs/44 — resolution by necessity: the quasi-static admission test
pub mod simulation;
pub mod site; // docs/62, the camera-driven materialization trigger and its site (wires refine.rs)
/// docs/49 — surface detail that follows the camera CONTINUOUSLY. The consumer
/// `ResolutionController::camera_grain_radius` never had.
mod sky;
mod surface_detail;
pub mod terra;
mod tides; // docs/43 — worlds-as-data: the world schema (+ later raster/mesh/camera). The wasm `Terra` scene
           // struct lives in `mod app` below to reuse its render helpers.
mod texture;
/// Test-only: the ONE WGSL↔Rust layout checker, shared by every module with a `#[repr(C)]` shader mirror.
#[cfg(test)]
mod wgsl_layout;
pub mod world;

#[cfg(target_arch = "wasm32")]
pub use app::OrbitDemo;

/// World metres spanned by ONE screen pixel at the focal plane (distance `dist_m` from the eye),
/// for a perspective camera with vertical field of view `fov_y` (radians) rendered into a viewport
/// `viewport_h` pixels tall. Pure frustum geometry: the visible slice at `dist_m` is
/// `2·dist_m·tan(fov_y/2)` metres tall, spread over `viewport_h` pixels. Both the terrain scene
/// (world units already metres) and the space scene (convert display units → metres first) feed the
/// HUD scale bar through this one function, so "scale" means the same thing on every screen.
pub(crate) fn metres_per_pixel_at(dist_m: f64, fov_y: f64, viewport_h: f64) -> f64 {
    if viewport_h <= 0.0 {
        return 0.0;
    }
    2.0 * dist_m * (fov_y * 0.5).tan() / viewport_h
}

/// The rendering + browser-host layer. wasm/`wgpu`-only; excluded from native builds and tests.
/// The rasters a body's surface needs, so a SCENE never hardcodes Earth's continents. The engine holds
/// the definitive body; the host just fetches what it names. Returns `[]` for a body with no surface.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn body_surface_urls(id: &str) -> String {
    let urls = crate::planet::body(id)
        .surface
        .map(|s| {
            [s.landmask_url, s.elevation_url, s.landcover_url]
                .into_iter()
                .map(|u| u.unwrap_or_default())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    serde_json::to_string(&urls).unwrap_or_else(|_| "[]".into())
}

/// **How a scene body maps to a DEFINED body** — the "instance of Luna / Terra" rule, and where the
/// engine's refusal to override a scene lives. A scene declares WHICH body (its `profile`) and WHERE and
/// how fast; the body's mass, radius and composition come from `assets/bodies/<id>.json`. These are free
/// (not inside the wasm-only `mod app`) so they can be TESTED natively — a rule nobody can run is a rule
/// nobody keeps.

#[cfg(test)]
mod body_spec_tests {
    use crate::terra::world_def::BodyDef;

    /// **An instance of Luna weighs what Luna weighs — even if a scene tried to say otherwise.** The parse
    /// test forbids the override in the data; this proves the ENGINE would ignore one anyway, so the two
    /// guards agree: a defined body's mass and radius come from its definition, full stop.
    #[test]
    fn a_defined_body_takes_its_definition_not_a_declared_override() {
        // A "moon" body carrying a bogus mass/radius — the engine must ignore both.
        let mut d = BodyDef::default();
        d.profile = Some("moon".into());
        d.mass_kg = Some(1.0); // absurd override
        d.radius_m = Some(1.0);
        let m = super::declared_body_mass(&d);
        let r = super::declared_body_radius(&d);
        assert!(
            (m - crate::planet::body("moon").total_mass()).abs() < 1.0,
            "mass is Luna's, not 1 kg"
        );
        assert!(
            (r - 1.737e6).abs() < 1.0e4,
            "radius is Luna's, not 1 m (got {r})"
        );

        // Earth likewise.
        let mut e = BodyDef::default();
        e.profile = Some("earth".into());
        assert!(
            (super::declared_body_radius(&e) - 6.371e6).abs() < 1e3,
            "Terra's radius from the definition"
        );

        // A BARE point mass (no profile) keeps its declared mass — a scene may still place one.
        let mut point = BodyDef::default();
        point.mass_kg = Some(5.0e20);
        assert_eq!(
            super::declared_body_mass(&point),
            5.0e20,
            "an undefined body keeps its declared mass"
        );
    }
}

/// The defined body a scene body refers to, or `None` for a bare point mass with no definition.
fn body_definition(profile: Option<&str>) -> Option<crate::planet::LayeredBody> {
    match profile {
        Some("sun") | Some("earth") | Some("moon") | Some("theia") | Some("proto-earth") => {
            Some(crate::planet::body(profile.unwrap()))
        }
        _ => None,
    }
}

/// A declared body's mass (kg). An instance of a defined body takes the DEFINITION's mass; an explicit
/// `mass_kg` is honoured only for a body with no definition — so a scene can place a generic point mass,
/// but can never OVERRIDE what Luna weighs.
fn declared_body_mass(d: &crate::terra::world_def::BodyDef) -> f64 {
    if let Some(def) = body_definition(d.profile.as_deref()) {
        return def.total_mass();
    }
    d.mass_kg.unwrap_or(0.0)
}

/// A declared body's radius (m), from its definition, or an explicit `radius_m` for an undefined body.
fn declared_body_radius(d: &crate::terra::world_def::BodyDef) -> f64 {
    if let Some(def) = body_definition(d.profile.as_deref()) {
        return def.radius();
    }
    d.radius_m.unwrap_or(0.0)
}

/// The radius (m) a `"planet"` world's body renders and computes at - the Terra half of the
/// "instance of a defined body" rule. A world that names a defined body (the world-level `body`, or
/// the planet's `profile`) takes the DEFINITION's radius, and any `radius_m` it declared is ignored;
/// an undefined body keeps its declared radius. `None` only when neither source names one.
fn declared_planet_radius(w: &crate::terra::world_def::World) -> Option<f64> {
    let named = w
        .body
        .as_deref()
        .or_else(|| w.planet.as_ref().and_then(|p| p.profile.as_deref()));
    if let Some(def) = body_definition(named) {
        return Some(def.radius());
    }
    w.planet.as_ref().and_then(|p| p.radius_m)
}

#[cfg(test)]
mod one_earth_tests {
    /// **One Earth serves the orbit, the globe and the ground** (docs/59 order-of-work 1; docs/46
    /// row 16). The three shipped paths - the space band's body instance, Terra's placed body, and the
    /// ground patch's host planet - must all read `assets/bodies/earth.json`, to the digit. Not
    /// "close": IDENTICAL, because they are supposed to be reads of one value, and the shipped world
    /// files must carry no private copy for the paths to drift toward.
    #[test]
    fn the_three_scenes_read_one_earth() {
        let def = crate::planet::earth();

        // The SPACE BAND: an Earth instance in a system world resolves to the definition.
        let mut d = crate::terra::world_def::BodyDef::default();
        d.profile = Some("earth".into());
        assert_eq!(
            super::declared_body_radius(&d),
            def.radius(),
            "orbit radius is the definition's"
        );
        assert_eq!(
            super::declared_body_mass(&d),
            def.total_mass(),
            "orbit mass is the definition's"
        );

        // TERRA: the shipped Earth world places the body and inherits its radius - the file itself
        // declares none.
        let json = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../web/public/worlds/earth/world.json"
        ))
        .expect("shipped Earth world");
        let w = crate::terra::world_def::World::parse(&json).expect("parses");
        assert_eq!(
            super::declared_planet_radius(&w),
            Some(def.radius()),
            "Terra radius is the definition's"
        );
        let p = w.planet.as_ref().expect("planet block");
        assert!(
            p.radius_m.is_none(),
            "the Earth world file must not carry a private radius"
        );
        assert!(p.mass_kg.is_none(), "nor a private mass");

        // The GROUND: the shipped ground world's host planet is the same body.
        let gjson = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/worlds/ground-patch.json"
        ))
        .expect("shipped ground world");
        let sim = crate::simulation::Simulation::from_json(&gjson, crate::materials::load())
            .expect("ground world builds");
        assert_eq!(
            sim.planet_radius_m(),
            def.radius(),
            "ground radius is the definition's"
        );
        assert_eq!(
            sim.planet_mass_kg(),
            def.total_mass(),
            "ground mass is the definition's"
        );
        assert_eq!(
            sim.gravity_ms2(),
            def.gravity_at(def.radius()) as f32,
            "ground gravity emerges from the same body"
        );
    }

    /// A world that names a defined body cannot smuggle a different radius past the engine - the same
    /// refusal `declared_body_radius` makes for system bodies, on the Terra path.
    #[test]
    fn a_planet_world_cannot_override_its_named_bodys_radius() {
        let w = crate::terra::world_def::World::parse(
            r#"{"name":"w","type":"planet","body":"earth","planet":{"radius_m":1.0,"profile":"earth"}}"#,
        )
        .expect("parses");
        assert_eq!(
            super::declared_planet_radius(&w),
            Some(crate::planet::earth().radius()),
            "the definition answers, not the file"
        );
        // A body with NO definition keeps its declared radius - a sandbox planet is still expressible.
        let bare = crate::terra::world_def::World::parse(
            r#"{"name":"bare","type":"planet","planet":{"radius_m":1.0e6}}"#,
        )
        .expect("parses");
        assert_eq!(super::declared_planet_radius(&bare), Some(1.0e6));
    }
}

/// **The live resolution-crossing check** (the wiring the SPH assembly primitive exists for): the first
/// eligible body whose separation from the planet is inside `accretion::resolution_distance` (the point
/// where tidal stress makes "two point masses" a lie), plus its body-centric (offset, relative velocity)
/// in f64 SI. That pair is exactly what the impactor's `gpu_sph::BodyPlacement` carries into
/// `assemble_from_relaxed_n`: TARGET-relative, never heliocentric (f32 collapses at 1.5e11 m).
///
/// `planet` is the index of the body the scene declared as its planet, found by ROLE by the caller
/// (docs/58): no `bodies[1]=Earth` layout assumption, so a scene that ordered its bodies differently is
/// not wrong here. Every other body is checked, the star included -- a star never gets near the
/// threshold, and finding nothing is more honest than special-casing it out. `eligible[i] == false`
/// skips a body (already materialized, or already handed to the SPH).
///
/// Pure and kept OUT of the wasm-only `mod app` so it is natively tested, like the body-spec rules above.
/// (The scene no longer calls it: a drop routes through the SPH engine at release and the Approaching
/// phase hands off at `resolution_distance.max(contact)`. It stays as the natively-tested statement of
/// the crossing law the site trigger mirrors, docs/59.)
#[allow(dead_code)]
fn live_resolution_crossing(
    bodies: &[crate::orbit::Body],
    planet: usize,
    planet_radius_m: f64,
    eligible: &[bool],
    tidal_fraction: f64,
) -> Option<(usize, glam::DVec3, glam::DVec3)> {
    let p = bodies.get(planet)?;
    for i in 0..bodies.len() {
        if i == planet || !eligible.get(i).copied().unwrap_or(true) {
            continue;
        }
        let resolve_at = crate::accretion::resolution_distance(
            p.mass,
            planet_radius_m,
            bodies[i].mass,
            tidal_fraction,
        );
        let offset = bodies[i].pos - p.pos;
        if offset.length() <= resolve_at {
            return Some((i, offset, bodies[i].vel - p.vel));
        }
    }
    None
}

mod app {
    use crate::mesher::{self, Mesh, Vertex};
    use crate::{materials, matter, texture};
    use glam::{Mat4, Vec3};
    use wasm_bindgen::prelude::*;
    use web_sys::HtmlCanvasElement;

    // Probe / simulation parameters.
    const SPAWN_HEIGHT: f32 = 12.0; // metres of clearance above the surface at spawn
    const SPHERE_RADIUS: f32 = 3.0; // rendered/collision radius — enlarged for visibility (a real
                                    // 5 kg iron ball is ~5 cm; free-fall is size- and mass-independent, so this doesn't affect the
                                    // measured acceleration).
    const SPHERE_MASS: f32 = 5.0; // kg
    const GRAVITY_SOFTENING: f32 = 6.0; // ~ mass-aggregation block size
                                        // The terrain slab is a patch of a planet, so it feels the planet's ~uniform surface gravity
                                        // (down), not the slab's own micro-g self-gravity (docs/22). Self-gravity is demonstrated at
                                        // planetary scale in the space band; here it is negligible vs the planet below. That surface
                                        // gravity is now COMPUTED from planet::earth() (g = GM/R²) at create() — no hardcoded constant.
    const GRAVITY_BLOCK: usize = 8; // voxel aggregation for the mass field (coarser = cheaper queries)
    /// Debris substeps per frame. Higher = densely-packed grains settle cleanly (less residual energy
    /// leak from the explicit integrator) at a proportional GPU cost (docs/23). The probe substeps
    /// itself, sized to its bond stiffness (`Aggregate::stable_substeps`).
    const DEBRIS_SUBSTEPS: u32 = 16;
    const DEFAULT_TIME_SCALE: f32 = 1.0; // real-time: Earth-like surface gravity needs no fast-forward
    /// How far the real Earth-surface cap extends (m). It curves down to a horizon at a finite distance
    /// (√(2·R·h) ≈ 16 km for the default ~20 m eye height), well inside this radius and the render far
    /// plane, so the horizon you see is the planet's true curvature — not a cap edge, not infinity.
    const EARTH_CAP_RADIUS: f32 = 26_000.0;
    /// Render far plane (m) — pushed out from 6 km so the curved cap's horizon is in view. The distant
    /// cap is smooth, so the mild depth imprecision far out is acceptable; the near patch is fine.
    const CAMERA_FAR: f32 = 30_000.0;
    const CAMERA_NEAR: f32 = 0.5;
    // SPACE-BAND scene resolution — DECOUPLED from impact.rs's test-facing DEBRIS_N/CAP_N so the on-screen
    // disk can run at the high N the fluid disk actually needs (the grid + Barnes–Hut of docs/30 made this
    // affordable) WITHOUT dragging the native test suite up to high N. The scene's time-LOD keeps it
    // interactive if a step gets heavy (observable time dilates rather than the frame stalling). Trade
    // on-screen disk richness ↔ browser step-rate by bumping these; keep CAP:DEBRIS ≈ 2:1 (docs/28 item 4).
    /// ~1.5 h of sim time — long enough to cover the collision and its excavation. Past it the event is
    /// over: the dt coarsens for the slow disk aftermath (docs/42) AND de-resolution is allowed to run
    /// (docs/44 §6 — demote on quiescence). ONE definition of "the shock is finished" serves both.
    const SPH_SHOCK_WINDOW_S: f64 = 5400.0;
    const SCENE_DEBRIS_N: usize = 512;
    const SCENE_CAP_N: usize = 1024;
    const SCENE_IMPACT_N: usize = SCENE_DEBRIS_N + SCENE_CAP_N;
    // Render pool for moonlet spheres in the space band (the SPH disk's accreting clumps, docs/42
    // Phase 4, and the geologic-time bodies). Sized to the pool the retired CPU debris cloud used,
    // so the draw budget is unchanged; the physics never reads this.
    /// **1536 is the same NUMBER as `SCENE_IMPACT_N` and a different QUESTION — do not couple them.**
    ///
    /// It looks like a duplicate (512 + 1024 = 1536), and on merging this the first instinct was to write
    /// `= SCENE_IMPACT_N` on Law V grounds. That would have been wrong, and Robin caught it: our side moved
    /// the disk to **GPU** SPH, so `SCENE_IMPACT_N` is a physics particle count, while this is a **render**
    /// pool of uniform slots for drawing moonlet spheres, which Sean sized to match the **CPU** debris pool
    /// his commit retires. Two different questions that agree only because the CPU-era pool happened to
    /// equal the GPU particle count we now run.
    ///
    /// Deriving one from the other would assert a dependency that does not exist and would silently resize
    /// the draw pool whenever anyone tuned GPU resolution. A coincidence documented beats both a bare
    /// literal and a false relationship.
    const MOONLET_UNIS_N: usize = 1536;
    /// Cohesive-bond geometry + stability for the steel probe (`docs/23`). The bond stiffness is the
    /// material's REAL elastic modulus (k = E·L for a lattice of spacing L) — rigidity is cohesive
    /// force, not a fudge. But true iron (E ≈ 2.05e11 → k ≈ 2e11 N/m) would need thousands of explicit
    /// substeps/frame to stay stable; we cap k here and reach true steel only with implicit integration
    /// (flagged). The cap is still ~1000× the old hand-tuned 5e6, so the ball reads as rigid.
    const PROBE_LATTICE: f64 = 1.0; // particle spacing (m)
    const PROBE_STIFFNESS_CAP: f64 = 5.0e9; // N/m — real-time explicit-stability ceiling (flagged)

    /// Granular debris contact (`docs/23`) — the DEM model in `granular.rs`, run on the GPU and TUNED +
    /// verified on real hardware by `tools/gpu-verify`. Grains push apart, stack, settle, and flow to a
    /// slope. The PHYSICS is one grain per 1 m voxel (radius 0.5 ⇒ neighbours touch at rest); the finer
    /// look is a render-only 8× subdivision (`cs_expand`). Values chosen for explicit stability at the
    /// debris substep with coordination z≈6: soft contacts + a normal-force cap + sub-critical damping.
    const CONTACT_RADIUS: f32 = 0.5; // = ½ the 1 m grain spacing ⇒ grains just touch at rest
    const DEBRIS_PART_HALF: f32 = 0.5; // a debris grain's collision half-extent (rests on the ground)
                                       // Stiff (real-ish) contact — kept stable by IMPLICIT integration (1/(1+dt²K) in the shader), not by
                                       // a force cap or a freeze (both removed as fudges). Verified energy-conserving on the 2070
                                       // (tools/gpu-verify scene I: total mechanical energy only ever decreases). A real angle of repose
                                       // emerges from the friction (docs/23).
    const CONTACT_STIFFNESS: f32 = 5.0e5; // normal repulsion (1/s²) per metre of overlap
                                          // Normal damping is no longer a constant — it's DERIVED per-material from restitution (docs/24
                                          // Stage 1), see `granular::damping_for_restitution` in `gpu_step_params`.
    const CONTACT_TANGENT_DAMP: f32 = 100.0; // friction ramp with slip speed
    /// Air temperature (K) for the surface band's density. ISA sea level; the isothermal assumption is
    /// the same one `scale_height` and the settling-column emergence test make (docs/26).
    const AIR_TEMP_K: f64 = 288.0;
    /// Drag coefficient for a voxel grain — a cube, tumbling. DECLARED shape factor (docs/46 §1); the
    /// resolved computation it stands in for is the pressure field of `AirField` parcels flowing around
    /// the grain, so it is deletable when that flow is resolved. ~1.05 is the standard cube value.
    const DRAG_CD_CUBE: f32 = 1.05;

    /// Per-substep position-projection cap for a BODY resolving against the terrain constraint. Mirrors
    /// `particle_step.wgsl::MAX_SURFACE_CORRECTION` (0.01 m) — the bound that makes the projection
    /// stack-safe and stops it doing work, which is what fixed the grains' settling storm
    /// (JOURNAL 2026-07-19). A body's bonds are stiffer than a grain's contacts, so this bound matters
    /// more here, not less: an unbounded snap is exactly what used to pump the probe apart.
    const PROBE_MAX_SURFACE_CORRECTION: f64 = 0.01;
    /// μ used when the column under a contact has no material (empty column / off the voxel footprint).
    /// Basalt's coefficient — this world's actual crust (docs/28), the same representative choice
    /// `gpu_step_params` makes for debris, so a body off the patch grips like the ground it is drawn on.
    const PROBE_GROUND_MU_FALLBACK: f64 = 0.7;
    // Specific heat (J/(kg·K)) for the grain's temp↔u conversion (u = c·T). Generic rock default, matching
    // aggregate/hydrostatic; per-material c is a flagged refinement (like the global contact params). docs/38.
    const GRAIN_SPECIFIC_HEAT: f32 = 1000.0;

    // How often the GPU debris is de-resolved back into voxels (docs/22): a grain that has come to REST
    // on the terrain returns to the voxel grid, matter-conserving, so the debris count falls to ~0 once
    // the excitement passes (no more "rubble hovering forever"). The readback STALLS the pipeline, so we
    // amortise it — every N frames, not per frame. ~4×/s at 60 fps is imperceptible next to the ~30 s
    // settle window and keeps the sky clearing smoothly.
    const SETTLE_READBACK_INTERVAL: u64 = 15;
    // A grounded grain whose vertical velocity is only snap-contact jitter still sits a hair BELOW the
    // heightfield surface under the penalty spring; count it grounded if its base is within this margin
    // of the terrain top (the shader's own bilinear surface uses the same −0.5 mesh offset).
    const SETTLE_GROUND_MARGIN: f32 = 0.1;
    // Consecutive GROUNDED substeps (the shader's `resting` counter) after which a grain deposits even if
    // it is still creeping above SETTLE_SPEED — the GPU port of the CPU `matter::step` SETTLE_FRAMES=10
    // fallback. cs_integrate runs once per substep (~960/s at ×1), so ~150 substeps ≈ 0.16 s of grounded
    // contact, matching the CPU's 10 frames at 60 fps. Without this, soft-contact grains creep forever.
    const SETTLE_REST_SUBSTEPS: f32 = 150.0;

    // Phase 3 dig/fracture. (MAX_PARTICLES moved to `crate::gpu_particles` — it is the container's
    // capacity, and the grid-table sizing invariant is tested against it there.)
    const PARTICLE_CUBE_HALF: f32 = 0.21; // half of the old 0.42 — finer debris, now GPU can afford it

    /// Each physics particle (one per 1 m³ voxel) is DRAWN as 8 half-size sub-cubes at the octant
    /// centres of its cell — 8× the cubes at ½ the size (2³, cubed in volume). Purely a rendering
    /// subdivision: the physics model stays one particle per voxel (mass/conservation unchanged); this
    /// just resolves the debris more finely now that the sim runs on the GPU.
    const SUB_Q: f32 = 0.25;
    const SUB8: [[f32; 3]; 8] = [
        [-SUB_Q, -SUB_Q, -SUB_Q],
        [SUB_Q, -SUB_Q, -SUB_Q],
        [-SUB_Q, SUB_Q, -SUB_Q],
        [SUB_Q, SUB_Q, -SUB_Q],
        [-SUB_Q, -SUB_Q, SUB_Q],
        [SUB_Q, -SUB_Q, SUB_Q],
        [-SUB_Q, SUB_Q, SUB_Q],
        [SUB_Q, SUB_Q, SUB_Q],
    ];
    const DIG_RADIUS: f32 = 3.0;
    const DIG_POWER: f32 = 1.5e6; // breaks soil/grass, not granite
    const BLAST_POWER: f32 = 3.0e7; // breaks granite too
                                    // A meteor is a real nickel-iron body, not an abstract energy: its impact energy is ½·m·v²
                                    // (docs/23). ~91% iron / ~8% nickel; it vaporizes on impact into its own matter.
    const METEOR_MASS: f32 = 1_000.0; // kg (~0.3 m Fe-Ni body)
    const METEOR_SPEED: f32 = 17_000.0; // m/s (typical hypervelocity impact speed)

    // Render scaffolding (Camera/GpuMesh/UniformSlot/Uniforms/... + the generic helpers) moved
    // to `crate::render` (docs/33).
    use crate::render::*;

    // GPU-compute debris particles moved to `crate::gpu_particles` (docs/33) — see that module.
    use crate::gpu_layout::{GpuParticle, GpuStepParams};
    use crate::gpu_particles::{GpuParticles, GRID_BUCKET_K, GRID_TABLE_SIZE, MAX_PARTICLES};

    /// A compute-only GPU probe for **cross-device** verification (JOURNAL 2026-07-19).
    ///
    /// WHY. Two blind spots meet here. (1) `Engine::create` acquires its adapter with
    /// `request_adapter(HighPerformance)` and never reports what it got, so a browser run is silent
    /// about which GPU produced it — the same ambiguity `pick_adapter` fixes natively in
    /// `tools/gpu-verify`. (2) `GpuParticles::dispatch` splits its four stages into four separate
    /// compute passes precisely because fusing them "happened to work on desktop Vulkan (the 2070) but
    /// can RACE on other backends (e.g. Metal / the M4)" — and that mitigation has never been exercised
    /// ON Metal. This probe answers both on any device with a browser: which adapter, how fast, and
    /// whether energy stays bounded (a race injects energy).
    ///
    /// It drives the REAL `GpuParticles`, hence the real `shaders/particle_step.wgsl` — not a
    /// reimplementation — so a result here is a statement about shipping code. Compute only: no canvas,
    /// no surface. Material properties are read from the material DB, not invented (see `probe_params`).
    ///
    /// ASYNC SHAPE. Browser buffer mapping cannot block (`Maintain::Wait` is a no-op there), so this
    /// uses the same two-phase pattern as `begin_readback`/`take_readback`: `start_run` records and
    /// submits, returning immediately; JS polls `poll()` until it flips true, then reads
    /// `result_json()`. JS brackets that with `performance.now()`. Run enough frames that the poll
    /// granularity is a small fraction of the total — a single frame is not measurable this way.
    #[wasm_bindgen]
    pub struct GpuProbe {
        device: wgpu::Device,
        queue: wgpu::Queue,
        info: wgpu::AdapterInfo,
        max_buffer_size: u64,
        max_wg_per_dim: u32,
        parts: Option<GpuParticles>,
        snapshot: Vec<GpuParticle>,
        n: u32,
        frames: u32,
        gravity: f32,
    }

    #[wasm_bindgen]
    impl GpuProbe {
        /// Acquire a compute-only device. `compatible_surface: None` — nothing is drawn.
        pub async fn create() -> Result<GpuProbe, JsValue> {
            console_error_panic_hook::set_once();
            let _ = console_log::init_with_level(log::Level::Info);
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends: wgpu::Backends::BROWSER_WEBGPU,
                ..Default::default()
            });
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    force_fallback_adapter: false,
                    compatible_surface: None,
                })
                .await
                .ok_or_else(|| JsValue::from_str("no GPU adapter (is WebGPU enabled?)"))?;
            let info = adapter.get_info();
            let limits = adapter.limits();
            let (device, queue) = adapter
                .request_device(
                    &wgpu::DeviceDescriptor {
                        label: Some("gpu-probe"),
                        required_features: wgpu::Features::empty(),
                        required_limits: limits.clone(),
                        ..Default::default()
                    },
                    None,
                )
                .await
                .map_err(|e| JsValue::from_str(&format!("request_device failed: {e}")))?;
            Ok(GpuProbe {
                device,
                queue,
                info,
                max_buffer_size: limits.max_buffer_size,
                max_wg_per_dim: limits.max_compute_workgroups_per_dimension,
                parts: None,
                snapshot: Vec::new(),
                n: 0,
                frames: 0,
                gravity: 9.81,
            })
        }

        /// Adapter provenance. On iPadOS this is what proves the backend is Metal; everywhere it stops a
        /// result from being ambiguous about the hardware that produced it.
        pub fn gpu_adapter_json(&self) -> String {
            let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
            format!(
                "{{\"name\":\"{}\",\"backend\":\"{:?}\",\"device_type\":\"{:?}\",\"driver\":\"{}\",\"driver_info\":\"{}\",\"vendor\":{},\"device\":{},\"max_buffer_size\":{},\"max_workgroups_per_dim\":{}}}",
                esc(&self.info.name),
                self.info.backend,
                self.info.device_type,
                esc(&self.info.driver),
                esc(&self.info.driver_info),
                self.info.vendor,
                self.info.device,
                self.max_buffer_size,
                self.max_wg_per_dim,
            )
        }

        /// Phase 1: seed `n` grains and submit `frames × DEBRIS_SUBSTEPS` substeps, then start a
        /// readback that fences the whole batch. Returns as soon as the work is queued.
        pub fn start_run(&mut self, n: u32, frames: u32) {
            let n = n.clamp(1, MAX_PARTICLES as u32);
            self.n = n;
            self.frames = frames.max(1);
            self.snapshot.clear();

            let mut parts = GpuParticles::new(&self.device, n, PROBE_W * PROBE_W);
            // Flat floor at voxel 0 — the probe measures the granular step, not terrain shape.
            parts.upload_heightfield(&self.queue, &vec![0i32; (PROBE_W * PROBE_W) as usize]);

            // ρ₀ from the REAL material (basalt), matching `probe_params` and the spawn path — the
            // grain carries density as Tillotson input (docs/38), so it must not be invented.
            let rho0 = {
                let mats = materials::load();
                mats[materials::index_of(&mats, "basalt")].density
            };

            // A cube of grains on the 1 m lattice, jittered for the same reason gpu-verify jitters: a
            // perfect lattice is metastable and will not flow, so an unjittered pile is not a
            // representative contact workload.
            let side = (n as f64).cbrt().ceil() as u32;
            let mut grains = Vec::with_capacity(n as usize);
            for i in 0..n {
                let (x, y, z) = (i % side, (i / side) % side, i / (side * side));
                let j = |salt: u32| {
                    let h = (i.wrapping_add(salt).wrapping_mul(2654435761)) ^ 0x9e37_79b9;
                    (((h >> 8) & 0xffff) as f32 / 32768.0 - 1.0) * 0.1
                };
                grains.push(GpuParticle {
                    offset: [x as f32 + j(1), 8.0 + y as f32 + j(2), z as f32 + j(3)],
                    // docs/38: the grain's thermodynamic state is specific internal energy, not
                    // temperature — temp = u/c is derived. 300 K ambient, same as the spawn path.
                    u: GRAIN_SPECIFIC_HEAT * 300.0,
                    vel: [0.0; 3],
                    resting: 0.0,
                    color: [0.5, 0.5, 0.5],
                    material: 0.0,
                    emission: [0.0; 3],
                    rho: rho0,
                    // docs/47 §1: size travels WITH the grain. Uniform today (every debris grain is
                    // the same 1 m ejecta scale); the hierarchical grid is what makes mixed sizes correct.
                    radius: CONTACT_RADIUS,
                    _p0: 0.0,
                    _p1: 0.0,
                    _p2: 0.0, // ρ₀ at spawn, from the real material (docs/38 4b.2 will compute it)
                });
            }
            parts.append(&self.queue, &grains);
            parts.set_params(&self.queue, &self.probe_params());

            // ONE encoder for every substep of every frame — mirrors `Engine::step_physics`, which
            // records all DEBRIS_SUBSTEPS into one encoder and submits once. Timing a
            // submit-per-substep shape would measure driver launch overhead instead of the shader
            // (JOURNAL 2026-07-19: that mistake made a 2.5× hardware gap look like 17%).
            let mut enc = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("gpu-probe"),
                });
            for _ in 0..self.frames {
                for _ in 0..DEBRIS_SUBSTEPS {
                    parts.dispatch(&mut enc);
                }
            }
            self.queue.submit(std::iter::once(enc.finish()));
            // Fences the batch: the map callback cannot fire until the GPU has drained the queue.
            parts.begin_readback(&self.device, &self.queue);
            self.parts = Some(parts);
        }

        /// Phase 2: true once the GPU has finished and the grains are read back. Poll from JS.
        pub fn poll(&mut self) -> bool {
            let Some(parts) = self.parts.as_mut() else {
                return false;
            };
            match parts.take_readback() {
                Some(snap) => {
                    self.snapshot = snap;
                    true
                }
                None => false,
            }
        }

        /// Energy + motion summary of the settled grains. `"null"` before the first completed run.
        ///
        /// UNIT GRAIN MASS: the shader carries no per-grain mass, so these are per-unit-mass figures.
        /// That is deliberate — the check is the INVARIANT (`tot` must never rise between runs of
        /// increasing `frames`), not an absolute energy claim. A backend race shows up here as rising
        /// total energy, which is exactly how gpu-verify's scene I detects fudges natively.
        pub fn result_json(&self) -> String {
            if self.snapshot.is_empty() {
                return String::from("null");
            }
            let (mut ke, mut pe, mut vmax) = (0.0f64, 0.0f64, 0.0f64);
            for p in &self.snapshot {
                let v2 = (p.vel[0] * p.vel[0] + p.vel[1] * p.vel[1] + p.vel[2] * p.vel[2]) as f64;
                ke += 0.5 * v2;
                pe += (self.gravity * p.offset[1]) as f64;
                vmax = vmax.max(v2.sqrt());
            }
            format!(
                "{{\"n\":{},\"frames\":{},\"substeps\":{},\"grains\":{},\"ke\":{:.6e},\"pe\":{:.6e},\"tot\":{:.6e},\"vmax\":{:.4}}}",
                self.n,
                self.frames,
                DEBRIS_SUBSTEPS,
                self.snapshot.len(),
                ke,
                pe,
                ke + pe,
                vmax,
            )
        }
    }

    /// Probe world footprint in cells. Only needs to comfortably contain the seeded cube (the largest,
    /// at MAX_PARTICLES, is ~40 cells on a side).
    const PROBE_W: u32 = 256;

    impl GpuProbe {
        /// Step params for the probe. Friction, restitution-derived normal damping and cohesion are read
        /// from REAL basalt in the material DB, mirroring `Engine::gpu_step_params` — a probe that
        /// invented these would be exercising a shader configuration the engine never actually runs, and
        /// its timings would not transfer. (docs/24; same representative-material approximation, flagged
        /// there.)
        fn probe_params(&self) -> GpuStepParams {
            let mats = materials::load();
            let bulk = &mats[materials::index_of(&mats, "basalt")];
            let normal_damp = crate::granular::damping_for_restitution(
                bulk.restitution as f64,
                CONTACT_STIFFNESS as f64,
            ) as f32;
            let grain_area = std::f32::consts::PI * CONTACT_RADIUS * CONTACT_RADIUS;
            const GRANULAR_COHESION_CEIL: f32 = 5.0e4; // Pa — loose-debris adhesion ceiling (docs/24)
            let c_cohesion =
                bulk.cohesion.min(GRANULAR_COHESION_CEIL) * grain_area / bulk.density.max(1.0);
            GpuStepParams {
                gravity: [0.0, -self.gravity, 0.0],
                dt: (1.0 / 60.0) / DEBRIS_SUBSTEPS as f32,
                center: [0.0, 0.0, 0.0], // grains are already in voxel coords ⇒ ground sits at y = 0
                c_cohesion,
                // AIR: density derived from the planet's own declared atmosphere mass (docs/48). One
                // value for the patch — the barometric profile varies 1.1% over 96 m, so resolving it
                // here buys nothing (docs/44). `matter::DRAG` is gone: it was a velocity multiply.
                // Same air the engine runs in — the probe exercises SHIPPING code, so it must not
                // measure a shader configuration the engine never uses. `mats` and `self.gravity` are
                // this fn's own; the Engine's `self.mats`/`self.surface_g` do not exist on GpuProbe.
                air_rho: crate::atmosphere::air_density_at(
                    crate::planet::earth().surface_pressure(),
                    &mats[materials::index_of(&mats, "air")],
                    AIR_TEMP_K,
                    self.gravity as f64,
                    0.0,
                ) as f32,
                contact_damp: matter::CONTACT_DAMP,
                settle_speed: 0.0,
                part_half: DEBRIS_PART_HALF,
                cool_rate: 0.4,
                count: self.n,
                world_w: PROBE_W,
                world_d: PROBE_W,
                cell_size: 2.0 * CONTACT_RADIUS,
                table_mask: GRID_TABLE_SIZE - 1,
                bucket_k: GRID_BUCKET_K,
                c_radius: CONTACT_RADIUS,
                c_stiffness: CONTACT_STIFFNESS,
                c_normal_damp: normal_damp,
                c_friction: bulk.friction_coefficient,
                c_tangent_damp: CONTACT_TANGENT_DAMP,
                // docs/38: the grain carries u = c·T, so the shader needs c to derive temperature.
                // Same constant the production path passes (`gpu_step_params`) — the probe must not
                // run a different thermodynamic conversion than the engine it is measuring.
                specific_heat: GRAIN_SPECIFIC_HEAT,
                drag_cd: DRAG_CD_CUBE,
                // docs/47 §1: level-0 cell = today's single cell size, and max_level 0 because every
                // grain is currently the same size — so the hierarchical walk collapses to the old
                // ±1 scan bit-identically. Mixed sizes raise max_level.
                base_cell: 2.0 * CONTACT_RADIUS,
                max_level: 0,
            }
        }
    }

    // ============================================================================================
    // Space band (scale-relative "orbit-to-ground", Step A): render the Earth + Moon as two lit
    // spheres whose positions come from the *validated* N-body physics (orbit.rs), so what you watch
    // is the same law the `moon_orbits_earth` test proves. Physics runs in real SI units (f64); we
    // map metres to display units (Earth radius -> 1) only for drawing. This is the coarse "celestial
    // band" of docs/13 — the first rung of the scale ladder.
    // ============================================================================================

    // The default bodies this band places (its `create()` path predates worlds-as-data). Their
    // parameters are READS of the shared definitions in `assets/bodies/*.json` - the private
    // `earth_mass()`/`earth_radius_m()`/`MOON_*` constants that used to sit here are retired (docs/58,
    // docs/59 one Earth): mass EMERGES from the declared layers, radius is the outer layer, and a
    // `laws` scan keeps the literals from creeping back into a scene. Cached once; a definition is a
    // file, not a per-frame parse.
    static EARTH_PARAMS: std::sync::LazyLock<(f64, f64)> = std::sync::LazyLock::new(|| {
        let e = crate::planet::earth();
        (e.total_mass(), e.radius())
    });
    static MOON_PARAMS: std::sync::LazyLock<(f64, f64)> = std::sync::LazyLock::new(|| {
        let m = crate::planet::moon();
        (m.total_mass(), m.radius())
    });
    fn earth_mass() -> f64 {
        EARTH_PARAMS.0
    }
    fn earth_radius_m() -> f64 {
        EARTH_PARAMS.1
    }
    fn moon_mass() -> f64 {
        MOON_PARAMS.0
    }
    fn moon_radius_m() -> f64 {
        MOON_PARAMS.1
    }

    /// What kind of body this is, for the generic render (a star lights, a planet is the globe, a moon is
    /// a sphere). Declared by the scene's `role`; the engine decides everything downstream.
    #[derive(Clone, Copy, PartialEq)]
    enum BodyRole {
        Star,
        Planet,
        Moon,
    }

    /// Per-body metadata the engine renders and collides from. Indexed identically to `OrbitDemo::bodies`.
    #[derive(Clone)]
    struct BodyMeta {
        radius_m: f64,
        tint: [f32; 4],
        role: BodyRole,
        /// **This body's matter** — its layered material composition (`docs/58`). The engine keeps each
        /// body's own matter so mass, radius, moment of inertia and particalization all DERIVE from it,
        /// with no named `planet::earth()` lookup and no `earth_radius_m()`: a body is a body. `None` for a
        /// bare point mass with no defined composition.
        matter: Option<crate::planet::LayeredBody>,
        /// The engine has resolved this body into the debris field — its matter is particles now, so it
        /// is no longer drawn as an intact body. Set by collision detection, never by the scene.
        materialized: bool,
    }
    const MOON_DIST_M: f64 = 3.844e8; // m (semi-major axis)
    const MOON_SPEED: f64 = 1022.0; // m/s (mean orbital speed)
    const SUN_MASS: f64 = 1.989e30; // kg — holds and lights the system
    const AU_M: f64 = 1.496e11; // m (Earth–Sun distance)
    const EARTH_HELIO_SPEED: f64 = 29_780.0; // m/s (Earth's mean heliocentric speed = sqrt(G·M_sun/AU))
    /// Metres -> display units: Earth's radius becomes 1.0, so the Moon sits ~60 units out. Derived
    /// from the shared definition like everything else about the body.
    ///
    /// (`display_scale()`, a second scale that magnified a 5,000 km stand-in Earth 4.5x, was retired when
    /// the impact started running the REAL Earth and Theia from their definitions - one scale, one
    /// place to disagree fewer.)
    fn display_scale() -> f64 {
        1.0 / EARTH_PARAMS.1
    }
    // Fast-forward so a full ~27.3-day orbit plays in ~20 s. Symplectic Verlet stays stable with many
    // substeps per frame (dt ~= 125 s at this scale => thousands of steps per orbit).
    const ORBIT_TIME_SCALE: f64 = 118_000.0; // sim-seconds per real-second
    const ORBIT_SUBSTEPS: u32 = 16;

    /// A clump promoted out of the particle set (docs/58's generic body: matter + pos + vel + ang_mom).
    /// The matter is SAMPLED from the particles that formed it, so the layering it carries is the
    /// differentiation the simulation actually produced (`accretion::sample_layers`).
    #[derive(Clone, Debug)]
    struct PromotedBody {
        body: crate::accretion::Body,
        matter: crate::planet::LayeredBody,
    }

    #[repr(C)]
    #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
    struct SpaceUniforms {
        view_proj: [[f32; 4]; 4],
        model: [[f32; 4]; 4],
        light_dir: [f32; 4], // xyz = direction to the "sun"
        tint: [f32; 4],      // body color
        emissive: [f32; 4],  // rgb = incandescent glow, w = intensity (self-lit hot ejecta)
        atm: [f32; 4], // xyz = Rayleigh optical depth per band, w = sun gain (the SAME air the ground sky uses)
        /// rgb = the Planck colour of this body's own surface temperature, w = how brightly it glows as a
        /// multiple of a sunlit white surface (`blackbody::thermal_glow_gain`). A cold planet sends zeros
        /// and pays nothing; a magma ocean sends ~547 and lights itself.
        glow: [f32; 4],
        /// THE CRATER, measured (docs/39 surface hook, docs/46 row 18). xyz = the bowl axis as a unit
        /// vector in the globe's MODEL space, w = its angular radius (rad). Zero ⇒ no crater, so every
        /// other consumer of this uniform pays nothing.
        crater: [f32; 4],
        /// **RETIRED, kept as padding** (docs/46 row 54) — see `CRATER_UNIFORM_OFFSET`.
        crater2: [f32; 4],
        /// **Where the EYE stands in this body's air** (docs/66): xyz = its local zenith as seen from
        /// the body's centre (unit), w = its altitude above the body's SEA LEVEL in metres. Computed in
        /// f64 on the CPU, because a camera 2 m up is 3e-7 of Earth's radius and f32 cannot hold that
        /// against 1.0 — which is why the altitude is passed rather than reconstructed in the shader.
        eye_air: [f32; 4],
        /// The column's shape: x = scale height (m), y = surface radius (m), z = where the column stops
        /// (m above the surface), w = metres per display unit. The shader's positions are display units
        /// and the integral is metres; this is the one place they meet.
        air2: [f32; 4],
        /// ★★ **THE SKY'S OWN LIGHT ON THIS SURFACE** (docs/46 row 56) — `atmosphere::SkyLight`,
        /// projected onto two spherical-harmonic bands once per frame on the CPU because the honest
        /// integral costs a hemisphere of marches per normal. `sky_ambient.xyz` is the
        /// orientation-independent term; `sky_grad_r/g/b.xyz` dot with the surface normal.
        ///
        /// Appended at the END on purpose: `CRATER_UNIFORM_OFFSET` names a byte offset into this
        /// struct, so anything inserted above it moves the crater and nothing says so.
        sky_ambient: [f32; 4],
        sky_grad_r: [f32; 4],
        sky_grad_g: [f32; 4],
        sky_grad_b: [f32; 4],
    }

    /// Byte offset of `SpaceUniforms::sky_ambient` — 2 mat4 (128) + 9 vec4 (144). Patched in like the
    /// crater below, for the same reason: it is one per-frame fact that every lit surface wants and
    /// no call site should have to thread through.
    const SKYLIGHT_UNIFORM_OFFSET: u64 = 272;

    /// ~~Byte offset of `SpaceUniforms::crater`.~~ **RETIRED 2026-08-12 (docs/46 row 54)** — the crater
    /// is no longer patched into a uniform for a shader to apply, because the shader no longer applies
    /// it: the excavation is subtracted by `terra::globe_mesh::SurfaceSampler`, so the surface arrives
    /// already dug. The two `crater` fields remain in the struct AS PADDING and are documented as such,
    /// because `SKYLIGHT_UNIFORM_OFFSET` names a byte offset past them and removing them would move
    /// every field below it with nothing saying so.
    #[allow(dead_code)]
    const CRATER_UNIFORM_OFFSET: u64 = 208;

    /// **What the ground shader needs to read the appearance pyramid** (docs/73 §2a) — the Rust
    /// mirror of `Appear` in `globe.wgsl`, pinned to it field for field by
    /// `appear_layout_tests::the_appearance_uniform_matches_its_shader`.
    #[repr(C)]
    #[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
    struct AppearUniforms {
        /// xyz = the eye from the body's centre, display units — so a fragment can recover its own
        /// place on the body from its camera-relative position; w = metres per display unit.
        eye: [f32; 4],
        /// x = globe texels per degree of longitude, y = per degree of latitude, z = its level
        /// count, w = the body's radius (m): what turns a texel into metres of ground.
        globe: [f32; 4],
        /// The patch window: x = its western edge (deg), y = its northern edge (deg), z = texels per
        /// degree of longitude, w = per degree of latitude. (`window`, not `patch`: a reserved word
        /// in WGSL.)
        window: [f32; 4],
        /// x = the patch's width (texels), y = its height, z = its level count, w = 1 while a patch
        /// is held.
        window2: [f32; 4],
        /// x = the relief exaggeration the mesh is drawn with, so the pyramid's slope shades the
        /// shape that is drawn; the rest spare.
        scale: [f32; 4],
    }

    /// **One appearance pyramid on the device** (`terra::pyramid`): its look — sRGB albedo with the
    /// RMS slope angle in alpha — its mean gradient, and its material index, every level a mip of
    /// the same texture.
    struct PyramidGpu {
        look: wgpu::TextureView,
        slope: wgpu::TextureView,
        mat: wgpu::TextureView,
        /// The textures behind the views, kept so a slice of a build can be written into them.
        look_tex: wgpu::Texture,
        slope_tex: wgpu::Texture,
        mat_tex: wgpu::Texture,
        /// The finest level that may be looked at, block by block
        /// (`pyramid::Build::floor_for_device`, docs/46 row 107): one byte a block, read
        /// between blocks.
        floor: wgpu::TextureView,
        floor_tex: wgpu::Texture,
        /// ★ **The finest level of each block that is ON THE DEVICE** (docs/46 row 107). A
        /// window's levels from [`PATCH_WHOLE_FROM_LEVEL`] up are sent whole when it opens;
        /// a finer level of a block is sent when the block may first be looked at there.
        /// (Every level was sent whole at opening: fourteen megabytes of texels nothing had
        /// built, most of a descent window's life, and no level could be read before its
        /// own turn in that queue.)
        held: Vec<u8>,
        held_size: (u32, u32),
        levels: u32,
        /// The window it was built over; `None` for the placeholder bound before one exists.
        window: Option<crate::terra::pyramid::Window>,
        /// The finest level that may be looked at (`pyramid::Build::shown`): finer ones are
        /// part-way through being sampled (docs/46 row 104).
        shown: u32,
        /// The finest level whose first upload is whole; nothing finer may be looked at.
        uploaded_to: u32,
    }

    /// The patch build in progress (`pyramid::Build`): when it opened and what it has cost so far,
    /// for the completion log and the per-frame gate.
    #[derive(Clone, Copy, Debug, Default)]
    struct PatchBuildStats {
        opened_s: f64,
        frames: u32,
        ms: f64,
        texels: usize,
        last_slice_ms: f64,
        last_slice_texels: usize,
        /// What a slice spends AFTER its deadline — re-coarsening the ancestors of the texels it
        /// wrote and uploading the regions changed — smoothed over frames, so the next slice stops
        /// sampling that much earlier and the frame's whole share stays inside the slice.
        tail_ms: f64,
    }

    /// ★ **The mesh's share of a frame, in the browser** (docs/46 row 99). Derived from Robin's
    /// bound — "30 Hz is enough", 33.3 ms a frame (2026-12-21) — and what else a frame was
    /// measured to cost on the descent: 4–9 ms at the median with the appearance slice in it. 16
    /// leaves the frame near 25 ms. A mesh measured at 115–260 ms whole then arrives over 8–17
    /// frames. A scheduling budget, not a physical quantity: the mesh it produces is the same mesh.
    pub const MESH_SLICE_MS: f64 = 16.0;

    /// ★ **What the mesh may take of this frame** (docs/46 row 105): its budget, halved while
    /// the detail window has work of its own, less what the plants took, and never under an
    /// eighth of [`MESH_SLICE_MS`]. The mesh is filled before the window in a frame, and took
    /// its whole budget whenever it had work; a stream of tiles restarts it on every landing,
    /// so on a body with a tile set it had work on most frames of a descent and the window was
    /// left the floor (Earth, 10 km to 1 km: 5 ms a frame at the median, the picture four
    /// levels coarser than the window's own; the Moon, with no stream: 25 ms and its finest).
    /// One budget, halved between those with work, as the plants and the mesh already do.
    pub fn mesh_share_ms(budget_ms: f64, plants_spent_ms: f64, window_has_work: bool) -> f64 {
        let share = if window_has_work { 0.5 } else { 1.0 };
        (budget_ms * share - plants_spent_ms).max(MESH_SLICE_MS / 8.0)
    }

    /// ★ **A change that arrives in a stream is answered once, when the stream pauses**
    /// (docs/46 row 106): the ground mesh is owed a rebuild when a tile lands, and tiles land
    /// several a second on a descent, so answering each made the mesh rebuild without rest
    /// (work on 70–89 % of frames, 10 km to 1 km). The rule the height field's tiles already
    /// follow: wait until nothing has changed for [`HEIGHTS_SETTLE_FRAMES`], and never longer
    /// than [`HEIGHTS_WAIT_FRAMES`] from the first change, so a stream that never pauses is
    /// still followed.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Settling {
        owed: bool,
        changed: bool,
        quiet: u32,
        waited: u32,
    }

    impl Settling {
        /// Something changed.
        pub fn note(&mut self) {
            self.owed = true;
            self.changed = true;
        }

        /// Once a frame: is the answer due now?
        pub fn due(&mut self) -> bool {
            if !self.owed {
                return false;
            }
            if std::mem::take(&mut self.changed) {
                self.quiet = 0;
            } else {
                self.quiet += 1;
            }
            self.waited += 1;
            let due = self.quiet >= HEIGHTS_SETTLE_FRAMES || self.waited >= HEIGHTS_WAIT_FRAMES;
            if due {
                *self = Settling::default();
            }
            due
        }
    }

    #[cfg(test)]
    mod frame_share_tests {
        use super::*;

        #[test]
        fn a_stream_of_changes_is_answered_when_it_pauses_and_at_least_so_often() {
            // Nothing changed: nothing due.
            let mut s = Settling::default();
            assert!((0..100).all(|_| !s.due()));
            // A burst, one change a frame for ten frames, then quiet: due once, when it has
            // been quiet for the settle time.
            let mut due_at = Vec::new();
            for frame in 0..60u32 {
                if frame < 10 {
                    s.note();
                }
                if s.due() {
                    due_at.push(frame);
                }
            }
            assert_eq!(due_at, vec![9 + HEIGHTS_SETTLE_FRAMES]);
            // A stream that never pauses: due every HEIGHTS_WAIT_FRAMES, no oftener.
            let mut s = Settling::default();
            let due = (0..HEIGHTS_WAIT_FRAMES * 4)
                .filter(|_| {
                    s.note();
                    s.due()
                })
                .count();
            assert_eq!(due, 4);
        }

        #[test]
        fn the_mesh_takes_half_its_budget_while_the_window_has_work() {
            assert_eq!(mesh_share_ms(16.0, 0.0, false), 16.0);
            assert_eq!(mesh_share_ms(16.0, 0.0, true), 8.0);
            assert_eq!(
                mesh_share_ms(16.0, 3.0, true),
                5.0,
                "less what the plants took"
            );
            assert_eq!(
                mesh_share_ms(16.0, 40.0, true),
                MESH_SLICE_MS / 8.0,
                "never nothing"
            );
        }
    }

    /// **How much of a frame the plants may take to build**, ms (docs/46 row 99). Resolving the
    /// plants near the eye is ~90 ms in a browser — finding them, placing 400,000 vertices, and
    /// handing 25 MB to the device — and it was done whole, in whichever frame the eye had moved
    /// enough to ask. It is now done in pieces of this size while the plants already drawn stay
    /// drawn, and swapped in when complete. A scheduling budget, not a physical quantity: the mesh
    /// built for a pose is the same bytes however many frames it took. It is the whole of
    /// [`MESH_SLICE_MS`] when the ground mesh wants none, and half of it when both are building —
    /// the mesh then gets what the plants left (`flora_spent_ms`).
    pub const FLORA_SLICE_MS: f64 = MESH_SLICE_MS;

    /// The plants for one pose, part-way through being built.
    struct FloraFilling {
        /// The pose and season the build is FOR — fixed when it began.
        fresh: crate::terra::flora::Built,
        radius_m: f64,
        /// What the ground was when it began (`flora_ground_stamp`): a build that would otherwise
        /// mix two grounds is thrown away and begun again.
        stamp: (u64, u64),
        frames: usize,
        /// Milliseconds of building so far, over all its frames.
        spent_ms: f64,
        stage: FloraStage,
    }

    enum FloraStage {
        /// Finding which plants stand here.
        Scatter(crate::terra::flora::Scatter),
        /// Placing each plant's vertices on the ground; `next` is the first not yet placed.
        Instance {
            sited: Vec<crate::terra::flora::Sited>,
            meshes: Vec<crate::mesher::Mesh>,
            anchor_m: glam::DVec3,
            next: usize,
            combined: crate::mesher::Mesh,
            /// By kind: where each whole plant stands, as the matrix its kind's mesh is
            /// drawn through.
            places: Vec<Vec<[f32; 16]>>,
        },
        /// Handing the mesh to the device, into buffers nothing is drawing from.
        Upload {
            sited: Vec<crate::terra::flora::Sited>,
            anchor_m: glam::DVec3,
            combined: crate::mesher::Mesh,
            meshes: Vec<crate::mesher::Mesh>,
            places: Vec<Vec<[f32; 16]>>,
            gpu: GpuMesh,
            index_done: usize,
            vertex_done: usize,
            indices: crate::renderer::Uploaded,
        },
    }

    /// A segment mesh part-way through being sampled, with what its probes have seen so far.
    struct SegmentFilling {
        built: crate::terra::ground_cap::CapTierBuild,
        fill: crate::terra::segment::SegmentFill,
        epoch: u64,
        relief_probe: (f64, f64, f64, f64),
        relief_probe_in: (usize, f64, f64),
        relief_absmax: f64,
        diag: Vec<[f64; 6]>,
    }

    /// **What the far field shows at a point, held where a window's opening can ask it** (docs/46
    /// row 100): the globe pyramid's finest level — the land-cover samples' own grid — read the
    /// way the device reads it when it draws the far field, linearly between texel centres. A new
    /// window's unbuilt texels are filled from this, so the window opens showing exactly what was
    /// already there and meets the far field at its edge without a step.
    struct GlobeLook {
        w: usize,
        h: usize,
        albedo: Vec<[f32; 3]>,
        material: Vec<u16>,
        /// Each texel's mean gradient (east, north) and the slope variance beneath it.
        mean_slope: Vec<[f32; 2]>,
        slope_var: Vec<f32>,
        /// `(RMS mean slope, RMS slope beneath a texel)` over the level, for diagnostics.
        #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
        relief: (f64, f64),
    }

    impl GlobeLook {
        /// The level's shape at a point: its mean gradient and slope variance, read between
        /// its texels' centres as the device reads them.
        fn shape_at(&self, lat: f64, lon: f64) -> ([f32; 2], f32) {
            let mut u = (lon + 180.0) / 360.0;
            u -= u.floor();
            let v = ((90.0 - lat) / 180.0).clamp(0.0, 1.0);
            let (cx, cy) = (u * self.w as f64 - 0.5, v * self.h as f64 - 0.5);
            let (x0, y0) = (cx.floor(), cy.floor());
            let (tx, ty) = ((cx - x0) as f32, (cy - y0) as f32);
            let wrap = |x: i64| x.rem_euclid(self.w as i64) as usize;
            let clamp = |y: i64| y.clamp(0, self.h as i64 - 1) as usize;
            let (xa, xb) = (wrap(x0 as i64), wrap(x0 as i64 + 1));
            let (ya, yb) = (clamp(y0 as i64), clamp(y0 as i64 + 1));
            let mix = |a: f32, b: f32, c: f32, d: f32| {
                let (top, bot) = (a + (b - a) * tx, c + (d - c) * tx);
                top + (bot - top) * ty
            };
            let i = [
                ya * self.w + xa,
                ya * self.w + xb,
                yb * self.w + xa,
                yb * self.w + xb,
            ];
            let g = |k: usize| {
                mix(
                    self.mean_slope[i[0]][k],
                    self.mean_slope[i[1]][k],
                    self.mean_slope[i[2]][k],
                    self.mean_slope[i[3]][k],
                )
            };
            let var = mix(
                self.slope_var[i[0]],
                self.slope_var[i[1]],
                self.slope_var[i[2]],
                self.slope_var[i[3]],
            );
            ([g(0), g(1)], var)
        }

        fn at(&self, lat: f64, lon: f64) -> ([f32; 3], u16) {
            let mut u = (lon + 180.0) / 360.0;
            u -= u.floor();
            let v = ((90.0 - lat) / 180.0).clamp(0.0, 1.0);
            let (fx, fy) = (u * self.w as f64, v * self.h as f64);
            // Texel `i`'s centre is at `i + 0.5`.
            let (cx, cy) = (fx - 0.5, fy - 0.5);
            let (x0, y0) = (cx.floor(), cy.floor());
            let (tx, ty) = ((cx - x0) as f32, (cy - y0) as f32);
            let wrap = |x: i64| x.rem_euclid(self.w as i64) as usize;
            let clamp = |y: i64| y.clamp(0, self.h as i64 - 1) as usize;
            let (xa, xb) = (wrap(x0 as i64), wrap(x0 as i64 + 1));
            let (ya, yb) = (clamp(y0 as i64), clamp(y0 as i64 + 1));
            let (a, b, c, d) = (
                self.albedo[ya * self.w + xa],
                self.albedo[ya * self.w + xb],
                self.albedo[yb * self.w + xa],
                self.albedo[yb * self.w + xb],
            );
            let mut out = [0.0f32; 3];
            for k in 0..3 {
                let top = a[k] + (b[k] - a[k]) * tx;
                let bot = c[k] + (d[k] - c[k]) * tx;
                out[k] = top + (bot - top) * ty;
            }
            // An index cannot be mixed: the texel the point is in.
            let nearest = clamp(fy.floor() as i64) * self.w + wrap(fx.floor() as i64);
            (out, self.material[nearest])
        }
    }

    /// **A patch window being opened on the device** (docs/46 row 99): its textures, not yet
    /// bound, and the rects of each level still to be written — the coarsest level first. The
    /// pyramid bound before it stays bound, with its own window, until the levels this one
    /// SHOWS are whole (docs/46 row 104); then it is bound (`gpu` is `None` from there) and the
    /// finer levels, which are not looked at yet, follow while it is being built. (It was bound
    /// when every level was whole, and the build waited: most of a window's life in a descent.)
    struct PatchOpening {
        gpu: Option<PyramidGpu>,
        todo: std::collections::VecDeque<(u32, crate::terra::pyramid::Rect)>,
    }

    /// How many texels of a level one piece of an opening window's first upload carries: small
    /// enough that a piece is a fraction of a millisecond to encode, so the frame's slice is
    /// overrun by at most one.
    const PATCH_OPEN_CHUNK_TEXELS: u32 = 16_384;

    /// The finest level of a window that is sent to the device whole when the window opens: its
    /// texel is half a block of the level-to-look-at map, so what a pixel reads round a point
    /// at this level or a coarser one may lie in any block, and at a finer one lies in the
    /// point's block or the next, which the map already answers for.
    const PATCH_WHOLE_FROM_LEVEL: u32 = 3;

    impl PyramidGpu {
        /// **Bring the device to what may be looked at** (docs/46 row 107): each block whose
        /// level `floor` is finer than the device holds is sent at the levels between, runs
        /// of like blocks along a row as one piece, until `spent()` says stop; then the map
        /// the shader reads, which is never finer than either. Whether anything was sent.
        fn follow_floors(
            &mut self,
            queue: &wgpu::Queue,
            p: &crate::terra::pyramid::Pyramid,
            floor: &[u8],
            mut spent: impl FnMut() -> bool,
        ) -> bool {
            use crate::terra::pyramid::{Rect, FLOOR_BLOCK};
            let (bw, bh) = self.held_size;
            if floor.len() != self.held.len() {
                return false;
            }
            let mut sent = false;
            'rows: for by in 0..bh {
                let mut bx = 0;
                while bx < bw {
                    let i = (by * bw + bx) as usize;
                    let (to, from) = (floor[i], self.held[i]);
                    if to >= from {
                        bx += 1;
                        continue;
                    }
                    let mut end = bx + 1;
                    while end < bw && {
                        let j = (by * bw + end) as usize;
                        floor[j] == to && self.held[j] == from
                    } {
                        end += 1;
                    }
                    let ground = Rect {
                        x: bx * FLOOR_BLOCK,
                        y: by * FLOOR_BLOCK,
                        w: (end - bx) * FLOOR_BLOCK,
                        h: FLOOR_BLOCK,
                    };
                    for l in u32::from(to)..u32::from(from) {
                        let lev = &p.levels[l as usize];
                        let x0 = (ground.x >> l).min(lev.w);
                        let y0 = (ground.y >> l).min(lev.h);
                        let x1 = ((ground.x + ground.w) >> l).min(lev.w);
                        let y1 = ((ground.y + ground.h) >> l).min(lev.h);
                        self.write_rect(
                            queue,
                            l,
                            Rect {
                                x: x0,
                                y: y0,
                                w: x1 - x0,
                                h: y1 - y0,
                            },
                            lev,
                        );
                    }
                    for k in bx..end {
                        self.held[(by * bw + k) as usize] = to;
                    }
                    sent = true;
                    bx = end;
                    if spent() {
                        break 'rows;
                    }
                }
            }
            self.write_floor_map(queue, floor);
            sent
        }

        /// The map the shader reads: block by block the coarser of the level that may be
        /// looked at and the level the device holds, and of the blocks round it.
        fn write_floor_map(&self, queue: &wgpu::Queue, floor: &[u8]) {
            let (bw, bh) = self.held_size;
            if floor.len() != self.held.len() {
                return;
            }
            let on_device: Vec<u8> = floor
                .iter()
                .zip(&self.held)
                .map(|(f, h)| *f.max(h))
                .collect();
            self.write_floor(
                queue,
                bw,
                bh,
                &crate::terra::pyramid::dilate_floor(bw, bh, &on_device),
            );
        }

        /// Whether a piece of a level is the device's to have now: a level sent whole, or one
        /// some block under the piece already holds. (Otherwise it goes with its block.)
        fn wants(&self, level: u32, r: crate::terra::pyramid::Rect) -> bool {
            use crate::terra::pyramid::FLOOR_BLOCK;
            if level >= PATCH_WHOLE_FROM_LEVEL || r.is_empty() {
                return true;
            }
            let (bw, bh) = self.held_size;
            let x0 = ((r.x << level) / FLOOR_BLOCK).min(bw - 1);
            let y0 = ((r.y << level) / FLOOR_BLOCK).min(bh - 1);
            let x1 = ((((r.x + r.w) << level) - 1) / FLOOR_BLOCK).min(bw - 1);
            let y1 = ((((r.y + r.h) << level) - 1) / FLOOR_BLOCK).min(bh - 1);
            (y0..=y1).any(|by| {
                (x0..=x1).any(|bx| u32::from(self.held[(by * bw + bx) as usize]) <= level)
            })
        }

        /// Upload a pyramid: one texture per quantity, each level written as a mip.
        fn upload(
            device: &wgpu::Device,
            queue: &wgpu::Queue,
            label: &str,
            p: &crate::terra::pyramid::Pyramid,
        ) -> PyramidGpu {
            Self::make(device, queue, label, p, true)
        }

        /// The textures for a pyramid, sized and EMPTY — to be filled rect by rect
        /// (`write_rect`) over the frames that follow and bound only once whole (docs/46 row 99).
        fn create(
            device: &wgpu::Device,
            queue: &wgpu::Queue,
            label: &str,
            p: &crate::terra::pyramid::Pyramid,
        ) -> PyramidGpu {
            Self::make(device, queue, label, p, false)
        }

        fn make(
            device: &wgpu::Device,
            queue: &wgpu::Queue,
            label: &str,
            p: &crate::terra::pyramid::Pyramid,
            fill: bool,
        ) -> PyramidGpu {
            let levels = p.levels.len() as u32;
            let (w, h) = (p.levels[0].w, p.levels[0].h);
            let mk = |suffix: &str, format: wgpu::TextureFormat| {
                device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(&format!("{label}-{suffix}")),
                    size: wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: levels,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                })
            };
            let look = mk("look", wgpu::TextureFormat::Rgba8UnormSrgb);
            let slope = mk("slope", wgpu::TextureFormat::Rg16Float);
            let mat = mk("material", wgpu::TextureFormat::R8Uint);
            for (l, level) in p.levels.iter().enumerate().filter(|_| fill) {
                let write = |tex: &wgpu::Texture, bytes: &[u8], bpp: u32| {
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: tex,
                            mip_level: l as u32,
                            origin: wgpu::Origin3d::ZERO,
                            aspect: wgpu::TextureAspect::All,
                        },
                        bytes,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(bpp * level.w),
                            rows_per_image: Some(level.h),
                        },
                        wgpu::Extent3d {
                            width: level.w,
                            height: level.h,
                            depth_or_array_layers: 1,
                        },
                    );
                };
                write(&look, &crate::terra::pyramid::encode_rgba_srgb(level), 4);
                write(&slope, &crate::terra::pyramid::encode_slope(level), 4);
                write(&mat, &crate::terra::pyramid::encode_material(level), 1);
            }
            // The level to look at, block by block: every level whole when the pyramid was
            // uploaded whole, the coarsest until a build says otherwise when it was not.
            let (bw, bh) = (
                w.div_ceil(crate::terra::pyramid::FLOOR_BLOCK),
                h.div_ceil(crate::terra::pyramid::FLOOR_BLOCK),
            );
            let floor = device.create_texture(&wgpu::TextureDescriptor {
                label: Some(&format!("{label}-floor")),
                size: wgpu::Extent3d {
                    width: bw,
                    height: bh,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let gpu = PyramidGpu {
                look: look.create_view(&Default::default()),
                slope: slope.create_view(&Default::default()),
                mat: mat.create_view(&Default::default()),
                look_tex: look,
                slope_tex: slope,
                mat_tex: mat,
                floor: floor.create_view(&Default::default()),
                floor_tex: floor,
                held: vec![
                    if fill {
                        0
                    } else {
                        PATCH_WHOLE_FROM_LEVEL.min(levels - 1) as u8
                    };
                    (bw * bh) as usize
                ],
                held_size: (bw, bh),
                levels,
                window: Some(p.window),
                shown: 0,
                uploaded_to: 0,
            };
            let start = if fill { 0 } else { (levels - 1) as u8 };
            gpu.write_floor(queue, bw, bh, &vec![start; (bw * bh) as usize]);
            gpu
        }

        /// Write the level-to-look-at map (`pyramid::Build::floor_for_device`).
        fn write_floor(&self, queue: &wgpu::Queue, bw: u32, bh: u32, levels: &[u8]) {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.floor_tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                levels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bw),
                    rows_per_image: Some(bh),
                },
                wgpu::Extent3d {
                    width: bw,
                    height: bh,
                    depth_or_array_layers: 1,
                },
            );
        }

        /// **Write one rect of one level into the textures already on the device** — a slice of a
        /// build arriving (`pyramid::Build::take_touched`). The texture keeps its size; only these
        /// texels change.
        fn write_rect(
            &self,
            queue: &wgpu::Queue,
            level: u32,
            r: crate::terra::pyramid::Rect,
            data: &crate::terra::pyramid::Level,
        ) {
            if r.is_empty() || level >= self.levels {
                return;
            }
            let write = |tex: &wgpu::Texture, bytes: &[u8], bpp: u32| {
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: tex,
                        mip_level: level,
                        origin: wgpu::Origin3d {
                            x: r.x,
                            y: r.y,
                            z: 0,
                        },
                        aspect: wgpu::TextureAspect::All,
                    },
                    bytes,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(bpp * r.w),
                        rows_per_image: Some(r.h),
                    },
                    wgpu::Extent3d {
                        width: r.w,
                        height: r.h,
                        depth_or_array_layers: 1,
                    },
                );
            };
            use crate::terra::pyramid::{
                encode_material_rect, encode_rgba_srgb_rect, encode_slope_rect,
            };
            write(&self.look_tex, &encode_rgba_srgb_rect(data, r), 4);
            write(&self.slope_tex, &encode_slope_rect(data, r), 4);
            write(&self.mat_tex, &encode_material_rect(data, r), 1);
        }

        /// A single black, material-0 texel: what is bound before a pyramid exists, so the bind group
        /// is complete from the first frame and a shader that reads it reads nothing rather than
        /// something stale.
        fn placeholder(device: &wgpu::Device, queue: &wgpu::Queue) -> PyramidGpu {
            let window = crate::terra::pyramid::Window::globe(1, 1);
            let p = crate::terra::pyramid::Pyramid::from_points(window, 1.0, |_, _| ([0.0; 3], 0));
            PyramidGpu {
                window: None,
                ..Self::upload(device, queue, "appearance-none", &p)
            }
        }
    }

    /// **The appearance pyramids as the ground pipeline binds them** — bind group 1 of
    /// `fs_ground` in `globe.wgsl`: the uniform that places the eye and the windows, the globe's and
    /// the patch's textures, and the two samplers (the globe magnifies NEAREST because a base texel
    /// is one categorical land-cover class; the patch filters).
    struct AppearanceGpu {
        layout: wgpu::BindGroupLayout,
        samp_globe: wgpu::Sampler,
        samp_patch: wgpu::Sampler,
        uni: wgpu::Buffer,
        globe: PyramidGpu,
        patch: PyramidGpu,
        bind: wgpu::BindGroup,
    }

    impl AppearanceGpu {
        fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> AppearanceGpu {
            let tex =
                |binding: u32, sample_type: wgpu::TextureSampleType| wgpu::BindGroupLayoutEntry {
                    binding,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                };
            let sampler = |binding: u32| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            };
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("appearance-bind-layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    tex(1, wgpu::TextureSampleType::Float { filterable: true }),
                    tex(2, wgpu::TextureSampleType::Uint),
                    tex(3, wgpu::TextureSampleType::Float { filterable: true }),
                    tex(4, wgpu::TextureSampleType::Uint),
                    sampler(5),
                    sampler(6),
                    tex(7, wgpu::TextureSampleType::Float { filterable: true }),
                    tex(8, wgpu::TextureSampleType::Float { filterable: true }),
                    tex(9, wgpu::TextureSampleType::Float { filterable: true }),
                ],
            });
            let samp_globe = device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("appearance-globe-sampler"),
                // ★ LINEAR when magnified (docs/46 row 100). The globe's texels sit on the
                // land-cover samples' own centres, so between two of them this is
                // `land_albedo`'s interpolation done by the device. It was Nearest, which drew
                // each sample as a square with a hard edge.
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::FilterMode::Linear,
                address_mode_u: wgpu::AddressMode::Repeat,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                address_mode_w: wgpu::AddressMode::ClampToEdge,
                ..Default::default()
            });
            let samp_patch = device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("appearance-patch-sampler"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::FilterMode::Linear,
                address_mode_u: wgpu::AddressMode::ClampToEdge,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                address_mode_w: wgpu::AddressMode::ClampToEdge,
                ..Default::default()
            });
            let uni = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("appearance-uniform"),
                size: std::mem::size_of::<AppearUniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let globe = PyramidGpu::placeholder(device, queue);
            let patch = PyramidGpu::placeholder(device, queue);
            let bind = Self::make_bind(
                device,
                &layout,
                &uni,
                &globe,
                &patch,
                &samp_globe,
                &samp_patch,
            );
            AppearanceGpu {
                layout,
                samp_globe,
                samp_patch,
                uni,
                globe,
                patch,
                bind,
            }
        }

        fn make_bind(
            device: &wgpu::Device,
            layout: &wgpu::BindGroupLayout,
            uni: &wgpu::Buffer,
            globe: &PyramidGpu,
            patch: &PyramidGpu,
            samp_globe: &wgpu::Sampler,
            samp_patch: &wgpu::Sampler,
        ) -> wgpu::BindGroup {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("appearance-bind"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uni.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&globe.look),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&globe.mat),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&patch.look),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::TextureView(&patch.mat),
                    },
                    wgpu::BindGroupEntry {
                        binding: 5,
                        resource: wgpu::BindingResource::Sampler(samp_globe),
                    },
                    wgpu::BindGroupEntry {
                        binding: 6,
                        resource: wgpu::BindingResource::Sampler(samp_patch),
                    },
                    wgpu::BindGroupEntry {
                        binding: 7,
                        resource: wgpu::BindingResource::TextureView(&globe.slope),
                    },
                    wgpu::BindGroupEntry {
                        binding: 8,
                        resource: wgpu::BindingResource::TextureView(&patch.slope),
                    },
                    wgpu::BindGroupEntry {
                        binding: 9,
                        resource: wgpu::BindingResource::TextureView(&patch.floor),
                    },
                ],
            })
        }

        /// Rebuild the bind group after either pyramid was replaced.
        fn rebind(&mut self, device: &wgpu::Device) {
            self.bind = Self::make_bind(
                device,
                &self.layout,
                &self.uni,
                &self.globe,
                &self.patch,
                &self.samp_globe,
                &self.samp_patch,
            );
        }
    }

    /// **The two uniforms `globe.wgsl` reads, pinned to the shader field for field** (docs/47's
    /// rule, `wgsl_layout`). The surface uniform had no such pin for the whole of its life — its
    /// offsets were held by two constants and a comment that said "appended at the END on
    /// purpose" — and the appearance uniform is new. Field ORDER is the whole risk: the GPU
    /// reinterprets the bytes with no error.
    #[cfg(test)]
    mod surface_uniform_layout_tests {
        use super::{AppearUniforms, SpaceUniforms, SKYLIGHT_UNIFORM_OFFSET};
        use crate::wgsl_layout::{offsets, wgsl_offsets, wgsl_typed};

        const SHADER: &str = include_str!("../../../shaders/globe.wgsl");

        #[test]
        fn the_surface_uniform_matches_its_shader() {
            let rust = offsets!(
                SpaceUniforms,
                view_proj,
                model,
                light_dir,
                tint,
                emissive,
                atm,
                glow,
                crater,
                crater2,
                eye_air,
                air2,
                sky_ambient,
                sky_grad_r,
                sky_grad_g,
                sky_grad_b,
            );
            let shader = wgsl_offsets(&wgsl_typed(SHADER, "U"));
            assert_eq!(
                rust.len(),
                shader.len(),
                "field counts differ: {rust:?} vs {shader:?}"
            );
            for ((rn, ro), (sn, so)) in rust.iter().zip(shader.iter()) {
                // The crater's two retired slots are named for what they were on the shader side.
                let same_name = rn == sn
                    || (rn == "crater" && sn == "_was_crater")
                    || (rn == "crater2" && sn == "_was_crater2");
                assert!(
                    same_name,
                    "field order differs: Rust `{rn}` against WGSL `{sn}`"
                );
                assert_eq!(
                    ro, so,
                    "`{rn}` sits at byte {ro} in Rust and {so} in the shader"
                );
            }
            assert_eq!(
                rust.iter()
                    .find(|(n, _)| n == "sky_ambient")
                    .map(|(_, o)| *o as u64),
                Some(SKYLIGHT_UNIFORM_OFFSET),
                "the patched-in sky light offset names a different field"
            );
            assert_eq!(std::mem::size_of::<SpaceUniforms>(), 336);
        }

        #[test]
        fn the_appearance_uniform_matches_its_shader() {
            let rust = offsets!(AppearUniforms, eye, globe, window, window2, scale);
            let shader = wgsl_offsets(&wgsl_typed(SHADER, "Appear"));
            assert_eq!(
                rust, shader,
                "AppearUniforms has drifted from globe.wgsl's `Appear`"
            );
            assert_eq!(std::mem::size_of::<AppearUniforms>(), 80);
        }
    }

    /// How far (wall-clock seconds) the RENDER runs behind the PHYSICS (docs/13). Humans don't
    /// resolve detail below ~1/10 s, so the physics keeps a 100 ms head start: every collision in the
    /// next 100 ms is already fully resolved before the frame that shows it is drawn — the simulation
    /// drives the visualization and can never be caught mid-lie by a frame boundary.
    const RENDER_LAG_S: f64 = 0.10;

    /// A snapshot of the observable physics state at one physics-clock instant. The renderer
    /// interpolates between snapshots at (now − RENDER_LAG_S); it never reads live physics state.
    /// (The CPU debris cloud's per-fragment fields are gone with the Aggregate path, docs/58 #7:
    /// resolved impact matter lives in the GPU SPH buffer and is drawn straight from it.)
    struct FrameSnap {
        t: f64, // physics wall-clock (s) when taken
        bodies: Vec<glam::DVec3>, // positions of [Sun, Earth, Moon(s)] — the only thing the render lags.
                                  // (The live GPU SPH particle field is drawn straight from `sph_snapshot`, not lagged through here;
                                  // a struck moon hides on its own `materialized` flag, so no per-snapshot debris state is needed.)
    }

    /// Resolution-on-demand plan for a small-impactor collision (docs/39): the target stays an abstract
    /// BULK and only a CAP of it is resolved, alongside the whole impactor(s). Held while the impactor(s)
    /// approach as solid bodies; the `Assembling` phase reads it to particalize the cap at the LIVE impact
    /// site(s) and configure the GPU bulk. `None` ⇒ a whole-body collision (birth), which resolves everything.
    struct CapPlan {
        planet: usize,         // self.bodies index of the target (the bulk)
        impactors: Vec<usize>, // self.bodies indices of the impactor(s), whole-resolved (prov 1.. in the relax)
        r_core: f64, // the bulk floor radius (the cap's inner edge) — the cap relaxes seated here
        bulk_mass: f64, // the un-resolved remainder (planet − cap): the Gauss gravity source
    }

    /// Setup phase of the GPU SPH impact (docs/35): relax the two bodies on the GPU (placed far apart so each
    /// settles under its own gravity), read them back, assemble the collision, then step the dynamics.
    #[derive(Clone, Copy)]
    enum SphPhase {
        Relaxing(u32), // GPU `cs_relax` steps completed so far
        /// Both bodies are SOLID and approaching. They integrate as bodies, they are drawn as bodies, and
        /// no particle exists yet — because nothing has happened that requires one.
        ///
        /// The scene used to open by building a particle field for both bodies and relaxing it in view,
        /// so Theia arrived as a visible bundle of specks that nothing had disrupted. A body is a body
        /// until an interaction cannot be represented any other way; `accretion::resolution_distance`
        /// says when that is, from the tides, and the relax happens here where nobody is looking.
        Approaching,
        Assembling, // relax done; awaiting the async read-back to compute the collision geometry
        Dynamics,   // colliding — KDK substeps + read-back
    }

    /// The orbital ("space band") demo handle exposed to JavaScript.
    #[wasm_bindgen]
    pub struct OrbitDemo {
        /// The giant impact's DECLARED initial conditions (docs/51). Defaults to the values that were
        /// Rust constants, so the scene is unchanged until a world file says otherwise.
        impact_def: crate::terra::world_def::ImpactDef,
        /// **When this scene is set**, Unix seconds — `None` is now. A world may declare it; the
        /// birth-of-the-Moon scene is proto-Earth while Terra is this afternoon, and both draw the
        /// same Earth (docs/65: time is part of the setting, not part of the body).
        scene_epoch: Option<f64>,
        /// Where this scene's finished frames go — a canvas swapchain in the browser, an
        /// offscreen texture natively (`renderer::Target`, docs/69 §3).
        surface: crate::renderer::Target,
        device: wgpu::Device,
        queue: wgpu::Queue,
        config: wgpu::SurfaceConfiguration,
        depth_view: wgpu::TextureView,
        pipeline: wgpu::RenderPipeline,
        sphere_gpu: GpuMesh,
        moon_unis: Vec<UniformSlot>, // one per moon (the two-moon scene has two)
        bodies: Vec<crate::orbit::Body>, // [Sun, Earth, Moon, (Moon2)…]
        acc: Vec<glam::DVec3>,
        time_scale: f64,
        camera: Camera,
        /// The body the view is centred on — the viewport's physical frame of reference (docs/17).
        /// 1 = Earth (default), 2.. = moons.
        focus: usize,
        // Body colours are the *aggregate albedo of a real composition* (materials.json), not painted
        // tints — see `materials::aggregate_albedo` / docs/17. Reflectance only; the shader supplies
        // brightness (illumination × reflectance), so a dark-but-lit body still reads bright.
        earth_tint: [f32; 4],
        moon_tint: [f32; 4],
        /// **Per-body render/collision metadata, one entry per `self.bodies`.** A scene declares bodies
        /// (position, velocity, mass, radius); this holds the rest the ENGINE needs to render and collide
        /// each one — its radius, its tint, and whether it has been resolved into the debris field.
        ///
        /// This replaces the single-value `impactor_radius` / `moon_tint` / `impactor_mass`, which were
        /// OVERWRITTEN on each moon in the load loop — so with two moons they held only the LAST moon's
        /// values, and both moons shared one radius, one tint, one mass. That is why one moon fragmented
        /// and the other did not, and why the tints were wrong.
        body_meta: Vec<BodyMeta>,
        /// Snapshot of the initial [Sun, Earth, Moon] state, for the "reset" control.
        initial_bodies: Vec<crate::orbit::Body>,
        /// Snapshot of the initial spin angular momentum, restored on Reset alongside `initial_bodies`.
        /// Without this a Reset kept the impact-induced spin — a world reset that conjured angular
        /// momentum out of the previous run (a render-truth bug, docs/28).
        initial_spin_l: glam::DVec3,
        /// True once any moon has struck the Earth (contact resolution fired) — for the HUD.
        impacted: bool,
        /// Per-moon "has already hit" flags, so each moon's impact energy is counted exactly once
        /// (the two-moon scene sums both).
        moon_hit: Vec<bool>,
        /// Kinetic energy (J) the impact(s) dissipated — the energy that would become damage. Reported,
        /// not yet turned into actual fragmentation (docs/17 honesty: measure it, don't hide it).
        impact_energy_j: f64,
        mats: Vec<materials::Material>,
        /// The inbound impactor's physical radius/mass — the Moon by default; Theia in the
        /// birth-of-the-Moon scenario (docs/27). Drives CCD contact distance and shell rendering.
        impactor_radius: f64,
        impactor_mass: f64,
        /// SIM seconds elapsed since the impact — the honest answer to "what timeframe are we watching
        /// this over?" (geologic time runs under time-LOD, so real seconds ≠ sim seconds).
        sim_since_impact: f64,
        /// Earth's SPIN angular momentum (docs/27): set by the modern day length in the orbital scenes;
        /// ZERO for proto-Earth in the birth scene (its primordial spin is unknown — flagged) so the
        /// post-impact day length EMERGES from the collision geometry. Fed by the boundary-shear mirror,
        /// demoted matter's orbital L, and drained by tidal torque on the moonlets.
        spin_l: glam::DVec3,
        /// **The definitive Earth.** The same globe mesh Terra renders, built by the same shared builder
        /// from the same body definition — because Earth is one object, not one per scene. `None` until
        /// the host hands over the body's surface rasters; the scene then shows the real planet instead of
        /// the 512-grain shell that used to stand in for it.
        /// The real sky (HYG). `None` until the host hands over the catalogue — a scene without it simply
        /// has no stars, rather than inventing any.
        stars: Option<StarField>,
        /// The IMPACTOR drawn as the body it is. Theia arrived as a visible bundle of specks that nothing
        /// had disrupted yet — particles by default, with a surface bolted onto the target only. A body
        /// is a body until an event takes it apart, and that rule is not about which body the scene
        /// happens to care about.
        impactor_uni: UniformSlot,
        globe_pipeline: wgpu::RenderPipeline,
        globe_mesh: Option<GpuMesh>,
        globe_uni: UniformSlot,
        /// **The descent corridor's fine ground cap** — the SAME close-range treatment Terra
        /// renders (terra::ground_cap + the shared SurfaceSampler + the same alpha-blend globe
        /// shader), picked up by this scene once the arc descends below the derived hand-off
        /// altitude, where one texel of the planetary rasters exceeds the angular budget and the
        /// coarse globe would otherwise stretch them across the view.
        cap_pipeline: wgpu::RenderPipeline,
        cap_gpu: GpuMesh,
        cap_uni: UniformSlot,
        cap_verts: Vec<Vertex>,
        earth_surface: Option<EarthSurface>,
        /// The excavation the globe mesh was last built for — a cache keyed on its input (row 52).
        globe_built_for: Option<crate::damage::Excavation>,
        /// GEOLOGIC time-LOD (docs/27): once the aftermath is quiet, each settled clump IS one body
        /// (orbital elements), evolved by the validated secular tidal law — millennia per real second.
        geologic: bool,
        geo_moonlets: Vec<crate::tides::Moonlet>,
        geo_rate_yr_s: f64,
        /// Accumulated rotation angle (rad) about the spin axis — the VISIBLE rotation of the shell
        /// (and its landmask) at the real rate implied by spin_l.
        spin_angle: f64,
        shell_unis: Vec<UniformSlot>,
        /// The bulk interior sphere (the un-materialized deep Earth): visible only through the crater —
        /// the top of the outer core at cap depth, glowing at its REAL temperature ("hollow earth" fix).
        interior_uni: UniformSlot,
        sun_uni: UniformSlot,
        atm_tau: [f64; 3],
        /// The same air object Terra holds, from the same body (docs/66) — so one planet cannot have
        /// two atmospheres depending on which scene is looking at it.
        air_column: crate::atmosphere::AirColumn,
        atm_twilight: f64,
        interior_tint: [f32; 4],
        interior_glow: [f32; 4],
        // Physics/render decoupling (docs/13): physics advances on its own fixed timestep driven by
        // wall-clock time; the renderer samples snapshots RENDER_LAG_S behind. See `advance`.
        snaps: std::collections::VecDeque<FrameSnap>,
        phys_clock: f64,
        real_accum: f64,
        /// A pool of sphere-render slots for moonlet spheres (one draw each, like `moon_unis`):
        /// the SPH disk's accreting clumps and the geologic-time bodies.
        debris_unis: Vec<UniformSlot>,
        // --- GPU SPH deformable-Earth impact in the browser (docs/33 stage 4c.4) ---
        /// The GPU SPH particle system (built + relaxed on the CPU at `start_gpu_impact`, then stepped on the
        /// GPU each frame via the verified `sph_step.wgsl` kernels). `None` until triggered.
        gpu_sph: Option<crate::gpu_sph::GpuSph>,
        sph_pipeline: wgpu::RenderPipeline, // instanced billboard particles (sph_render.wgsl)
        sph_cam: UniformSlot, // view-proj + Earth display origin + scale for the particle shader
        sph_active: bool,
        sph_dt: f32, // fixed integration timestep (chosen at build; WebGPU forbids the adaptive read-back)
        sph_soft: f64, // gravitational softening (for the energy diagnostic's PE term)
        /// The material EOS TABLE the current SPH collision indexes (`SphParticle.mat` → `sph_eos[mat]`),
        /// built once from the bodies' matter (docs/58 #7). Was a fixed `[basalt, iron]` pair; now N materials.
        sph_eos: Vec<crate::gpu_sph::SphEos>,
        /// SPH source index (`prov`) → `self.bodies` index. The `Assembling` phase reads each source body's
        /// LIVE pos/vel/spin from the body it maps to — the ONE geometry source for EVERY collision (docs/58,
        /// Robin): `prov 0` is the planet. Birth places fresh bodies on a designed approach and the moon-drop
        /// keeps its orbiting ones, but both resolve identically from these live states — no flag, no branch.
        sph_prov_to_body: Vec<usize>,
        /// Live de-resolution budget (docs/08/44) — while the particle count exceeds it, redundant pairs
        /// merge in the shader. Driven by MEASURED frame time, not a chosen constant; 0 = no coarsening.
        sph_merge_budget: u32,
        /// PROMOTED bodies (docs/58): a settled, self-bound clump that has left the particle set and become
        /// a body carrying its own `LayeredBody` matter, spin and heat. They keep acting on the remaining
        /// particles through the shader's `ext_mass` channel — which is what makes that channel
        /// load-bearing — and are integrated here, since the shader no longer moves them.
        sph_promoted: Vec<PromotedBody>,
        /// Frames since the last promotion attempt; it is a change of representation, not a force.
        sph_promote_tick: u32,
        /// A collision the ballistic `step_substep` DETECTED but must not resolve itself (docs/58 — the ONE
        /// collision engine). Holds the colliding set (`[planet, impactors…]`, planet first = prov 0);
        /// `advance` executes it via `route_bodies_to_sph` after the substep loop unwinds, because
        /// `begin_sph_relax` rebuilds the whole scene. `None` when no contact is pending.
        pending_sph_route: Option<Vec<usize>>,
        /// A live resolution-on-demand CAP collision (docs/39): the target is a bulk, only a cap is resolved.
        /// `None` ⇒ whole-body (birth). Set by `route_bodies_to_sph`, consumed by the `Assembling` phase.
        sph_cap: Option<CapPlan>,
        /// docs/42 browser-parity — SCHEDULED shock-dt: WebGPU forbids the per-step adaptive read-back, so the
        /// dt is stepped by SIM TIME instead — the small shock dt (`sph_dt`) resolves the collision, then after
        /// `SPH_SHOCK_WINDOW_S` we switch to the larger `sph_dt_aftermath` for the slow disk evolution (restores
        /// playback). `sph_sim_t` is the physical time integrated since the collision started.
        sph_sim_t: f64,
        sph_dt_aftermath: f32,
        /// docs/42 — ADAPTIVE GPU load: substeps (relax steps) encoded per frame, scaled to a wall-clock frame
        /// budget so the sim never monopolizes the GPU / freezes the tab or OS. Grows when there's headroom,
        /// shrinks (down to 1) when frames run long. The direct-sum O(N²) step is heavy, so this self-limits.
        sph_substeps: u32,
        /// Latest async read-back of the GPU SPH particles (one frame behind) — for the HUD/disk-stats and
        /// (later) the momentum mirror. Empty until the first read-back completes.
        sph_snapshot: Vec<crate::gpu_sph::SphParticle>,
        /// The GPU impact's setup/step phase (relax on GPU → assemble collision → dynamics). See `advance`.
        sph_phase: SphPhase,
        /// A drop ARMED for the launch window (`crate::intercept`): on a world that declares a
        /// site, the Drop control solves for the release time at which the site rotates under
        /// the fall's impact point and arms this instead of releasing. The times count down in
        /// SIM seconds inside `step_substep`; the release fires itself at the window. `None` =
        /// nothing armed (and a world without a site never arms - the drop stays instant).
        armed_drop: Option<crate::intercept::DropWindow>,
        /// docs/42 render-layer blend: 0 = the PRETTY render (sphere/atmosphere), 1 = the raw PHYSICS particles.
        /// Cross-fades by size (grains × (1−blend), billboards × blend), so no alpha-sort. Only meaningful while
        /// `sph_active`. Default 0 (pretty first — the slider reveals the physics).
        render_blend: f64,
        /// docs/42 Phase 2: the giant-impact crater on the pretty sphere. The impact site (an EARTH-RELATIVE
        /// unit direction, captured from the GPU field at first Theia contact) and how open the bowl is (0→1,
        /// grows as the shock excavates). `None` until contact. Persists after (bake-back — Robin's call).
        gpu_impact_site: Option<glam::DVec3>,
        gpu_crater_frac: f64,
        /// Bowl depth as a fraction of the surface radius, MEASURED from the target material actually
        /// lifted above its pristine surface (docs/46 row 18). 0 until something is excavated.
        gpu_crater_depth_frac: f64,
        /// Bowl RADIUS as a fraction of the surface radius, from the same measured excavated volume as the
        /// depth (docs/46 row 18) — not the inherited 0.72 dial that made the crater a flat saucer.
        gpu_crater_r_frac: f64,
        /// Last reported bowl depth (quantised) so the diagnostic logs on CHANGE, not every frame.
        gpu_crater_logged: i32,
        // --- docs/59: the declared site and its camera-driven materialization trigger. ---
        /// The declared ground-zero site (from the ground world definition), armed once the host
        /// loads it. `None` = no site declared; the trigger never fires.
        site_spec: Option<crate::site::SiteSpec>,
        /// The bidirectional trigger - the camera's mirror of the moon-drop's
        /// resolution-distance crossing (one materialization pattern, docs/59).
        site_trigger: crate::site::SiteTrigger,
        site: Option<crate::site::MaterializedSite>,
        /// The docs/61 settle gauge gating the downward (fold) crossing.
        site_gauge: crate::recohere::SettleGauge,
        /// The honest one-line site state for the HUD: the audit when materialized, the refusal
        /// and its reason when refused, the fold report when folded.
        site_status: String,
        /// A refine-level refusal at the current descent is remembered so the standing demand
        /// does not rebuild (and re-refuse) every frame; cleared when the camera re-arms by
        /// ascending back past the threshold.
        site_refused: bool,
        /// Instance buffer for the site's particles (billboards through `sph_render.wgsl`),
        /// rewritten per frame with Earth-relative positions (the site co-rotates with the
        /// crust, exactly like the shell grains and the crater mask).
        site_buf: Option<wgpu::Buffer>,
        site_cam: UniformSlot,
        /// Live trigger inputs, kept for the HUD: the camera's distance to the site and the
        /// derived view-necessity threshold (both metres, updated every `advance`).
        site_dist_m: f64,
        site_resolve_at_m: f64,
        // --- docs/59 "The hand-down, made concrete": the mid-event boundary hand-down. ---
        /// Counts coarse-field readbacks, so the guard band re-samples once per COARSE step
        /// (each new snapshot), never redundantly per render frame.
        sph_snapshot_gen: u64,
        /// The snapshot generation the guard band last re-sampled.
        site_sampled_gen: u64,
        /// The event window the audit ledger books: boundary state at open, latest, and peak,
        /// so what arrived at the site is a measured delta on the HUD.
        site_window: crate::site::EventWindow,
        /// The RELEASED site's dynamics (docs/59): the fine parcels as cohesive matter, stepped
        /// each frame, driven by the guard band's boundary deltas during an event. `None` while
        /// no site is materialized or the release gate refused dynamics.
        site_dyn: Option<crate::site::SiteDynamics>,
        /// The pi-scaling prediction, frozen from the MEASURED contact state (rim metres,
        /// contact speed m/s) the moment the impact direction freezes. `None` until contact.
        pi_prediction: Option<(f64, f64)>,
        /// The latest pi-gate readout (measured rim vs prediction, or the stated refusal).
        pi_line: String,
        // --- The out-and-back demo arc (crate::arc): a CAMERA/TIME driver, never physics. ---
        /// The world's declared arc pacing (s per octave of camera distance). `None` = this world
        /// declares no arc; the control never appears.
        arc_octave_s: Option<f64>,
        /// The world's DECLARED celestial time scale, the pacing law's top anchor. `time_scale`
        /// itself mutates (⏪/⏩, the arc), so the declaration is kept separately.
        arc_declared_scale: f64,
        /// The running arc, when one is active. While `Some`, the arc owns the camera pose and the
        /// observable time rate; manual camera/time input is ignored until `arc_stop`.
        arc: Option<ArcDrive>,
        /// The time scale to hand back on `arc_stop` (captured at start).
        arc_saved_scale: f64,
    }

    /// Where the running demo arc is in its choreography. Glides advance on real time; holds wait
    /// for the operator's next press (the arc is a camera/time driver, dropping Luna, watching the
    /// impact, and when to come home stay the operator's calls).
    #[derive(Clone, Copy, PartialEq)]
    enum ArcPhase {
        GlideDown,
        HoldLow,
        GlideUp,
        HoldHigh,
    }

    /// The running arc: the derived span plus the current scalar state. The POSE is stateless,
    /// a pure function of (`d_m`, the leg, the live crust orientation) via `crate::arc`, so the
    /// path is continuous by construction, in both directions.
    struct ArcDrive {
        span: crate::arc::ArcSpan,
        phase: ArcPhase,
        d_m: f64,
        leg: crate::arc::Leg,
        /// Where the manual camera was aiming when the arc took over (Earth-relative, m), faded
        /// into the arc's own look target over the first octave of travel so taking over is a
        /// glide, not a cut.
        aim_from_rel: glam::DVec3,
        octaves: f64,
    }

    /// Earth rendered as a shell of particles (the honest low-res look, docs/15): a smooth sphere is a
    /// representation LIE once matter can be excavated — it hides the damage. The shell is the
    /// VISUALIZATION of the un-materialized bulk summary (whose physics is the boundary + gravity
    /// source); shell points inside the materialized impact region are hidden so the real crater shows.
    const SHELL_N: usize = 512;
    /// The intact Moon renders as a grain shell too — every solid object in the universe is composed of
    /// matter (Robin); a smooth sphere is the same representation lie we removed from Earth.
    const MOON_SHELL_N: usize = 128;
    /// Impactor/target mass ratio below which a collision resolves ON-DEMAND — the impactor(s) whole + a
    /// CAP of the target, the rest of the target an abstract bulk (docs/39). Above it, the impact is a giant
    /// impact and resolves every body whole (birth's regime). The Moon is 1.2% of Earth ⇒ a cap; a Theia-
    /// class body (~12%) ⇒ whole-body. A flagged first-cut threshold (energy-sizing, docs/44, is the refinement).
    const CAP_MASS_RATIO: f64 = 0.1;

    #[wasm_bindgen]
    impl OrbitDemo {
        /// Initialize the space band: acquire the GPU, build a unit sphere, seed the Earth + `num_moons`
        /// moons. `num_moons == 1` is the standard scene; `2` places moons on opposite sides of the same
        /// orbit (the de-orbit-both stress test).
        /// **The browser host**: a canvas and its swapchain. Everything after it is shared with the
        /// headless host below — one scene, two answers to *where does the frame go*.
        #[cfg(target_arch = "wasm32")]
        pub async fn create(
            canvas: HtmlCanvasElement,
            num_moons: u32,
        ) -> Result<OrbitDemo, JsValue> {
            console_error_panic_hook::set_once();
            let _ = console_log::init_with_level(log::Level::Info);
            let width = canvas.width().max(1);
            let height = canvas.height().max(1);
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends: wgpu::Backends::BROWSER_WEBGPU,
                ..Default::default()
            });
            let surface = crate::renderer::Target::Surface(
                instance
                    .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
                    .map_err(|e| JsValue::from_str(&format!("create_surface failed: {e}")))?,
            );
            OrbitDemo::create_on(instance, surface, width, height, num_moons).await
        }

        /// **The headless host** — the space band drawing into a texture, for native tests. See
        /// `Terra::headless` for why this exists (docs/69 §3).
        #[cfg(not(target_arch = "wasm32"))]
        pub async fn headless(
            width: u32,
            height: u32,
            num_moons: u32,
        ) -> Result<OrbitDemo, JsValue> {
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    force_fallback_adapter: false,
                    compatible_surface: None,
                })
                .await
                .ok_or_else(|| JsValue::from_str("no suitable GPU adapter found"))?;
            let (device, _q) = adapter
                .request_device(&wgpu::DeviceDescriptor::default(), None)
                .await
                .map_err(|e| JsValue::from_str(&format!("request_device failed: {e}")))?;
            let target = crate::renderer::Target::offscreen(
                &device,
                width,
                height,
                wgpu::TextureFormat::Rgba8UnormSrgb,
            );
            drop(device);
            OrbitDemo::create_on(instance, target, width.max(1), height.max(1), num_moons).await
        }

        /// Everything after the host: one body, whichever target it draws into.
        async fn create_on(
            instance: wgpu::Instance,
            mut surface: crate::renderer::Target,
            width: u32,
            height: u32,
            num_moons: u32,
        ) -> Result<OrbitDemo, JsValue> {
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    force_fallback_adapter: false,
                    compatible_surface: surface.surface(),
                })
                .await
                .ok_or_else(|| JsValue::from_str("no suitable GPU adapter found"))?;
            let (device, queue) = adapter
                .request_device(
                    &wgpu::DeviceDescriptor {
                        label: Some("greenfield-orbit"),
                        required_features: wgpu::Features::empty(),
                        required_limits: adapter.limits(),
                        ..Default::default()
                    },
                    None,
                )
                .await
                .map_err(|e| JsValue::from_str(&format!("request_device failed: {e}")))?;

            let (format, alpha_mode) = surface.formats(&adapter);
            let config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width,
                height,
                present_mode: wgpu::PresentMode::Fifo,
                alpha_mode,
                view_formats: vec![],
                desired_maximum_frame_latency: 2,
            };
            surface.configure(&device, &config);
            let depth_view = create_depth_view(&device, width, height);

            // One white unit sphere, tinted per-body in the shader.
            let sphere_gpu = upload_mesh(
                &device,
                "orbit-sphere",
                &mesher::build_uv_sphere(1.0, 0, [1.0, 1.0, 1.0], 48, 64),
            );

            // Materials first: the surface layout and its textures are built FROM them.
            let mats = materials::load();
            // **One surface bind layout for every scene.** There is nothing special about the orbit
            // view: it is a camera position looking at the same rendered world, so it carries the same
            // material albedo + NORMAL arrays. Giving the space band a uniform-only layout was what made
            // "Earth in orbit" a differently-rendered object from "Earth underfoot".
            let tex_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                },
                count: None,
            };
            let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("surface-bind-layout"),
                entries: &[
                    uniform_entry(0, wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT),
                    tex_entry(1),
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                    tex_entry(4),
                ],
            });
            let (tex_view, normal_view, sampler) = upload_material_textures(&device, &queue, &mats);
            let num_moons = num_moons.clamp(1, 2) as usize;
            let debris_unis: Vec<UniformSlot> = (0..MOONLET_UNIS_N)
                .map(|_| {
                    make_space_uniform(&device, &bind_layout, &tex_view, &normal_view, &sampler)
                })
                .collect();
            let shell_unis: Vec<UniformSlot> = (0..SHELL_N)
                .map(|_| {
                    make_space_uniform(&device, &bind_layout, &tex_view, &normal_view, &sampler)
                })
                .collect();
            let interior_uni =
                make_space_uniform(&device, &bind_layout, &tex_view, &normal_view, &sampler);
            let impactor_uni =
                make_space_uniform(&device, &bind_layout, &tex_view, &normal_view, &sampler);
            let sun_uni =
                make_space_uniform(&device, &bind_layout, &tex_view, &normal_view, &sampler);
            // Rayleigh optical depths from the EMERGENT surface pressure (planet::earth's declared
            // atmosphere mass) — the blue marble is derived from the air, never painted (docs/26).
            // ★ Asked of the BODY, the same way Terra asks (docs/66), so the two scenes cannot end up
            // drawing two different atmospheres for one planet.
            let air_column =
                crate::atmosphere::AirColumn::of_body(&crate::planet::earth(), &mats, AIR_TEMP_K);
            let atm_tau = air_column.tau;
            let atm_twilight = {
                let e = crate::planet::earth();
                let h = mats
                    .iter()
                    .find(|m| m.id == "air")
                    .map(|air| {
                        crate::atmosphere::scale_height(air, 288.0, e.gravity_at(e.radius()))
                    })
                    .unwrap_or(0.0);
                crate::atmosphere::twilight_half_angle(h, e.radius())
            };
            let moon_unis: Vec<UniformSlot> = (0..num_moons * MOON_SHELL_N)
                .map(|_| {
                    make_space_uniform(&device, &bind_layout, &tex_view, &normal_view, &sampler)
                })
                .collect();
            let pipeline = build_space_pipeline(&device, &bind_layout, config.format);
            let globe_pipeline = build_globe_pipeline(
                &device,
                &bind_layout,
                config.format,
                wgpu::BlendState::REPLACE,
            );
            let globe_uni =
                make_space_uniform(&device, &bind_layout, &tex_view, &normal_view, &sampler);
            // The descent corridor's ground cap: Terra's exact recipe — the same shader, alpha-blended
            // for the cross-fade, a writable vertex buffer rebuilt per frame over a fixed topology.
            let cap_pipeline = build_globe_pipeline(
                &device,
                &bind_layout,
                config.format,
                wgpu::BlendState::ALPHA_BLENDING,
            );
            let cap_gpu = make_dynamic_mesh(
                &device,
                "corridor-cap",
                crate::terra::segment::SegmentRes::new(SEG_RINGS, SEG_SPOKES).vertex_count(),
                &crate::terra::segment::segment_indices(crate::terra::segment::SegmentRes::new(
                    SEG_RINGS, SEG_SPOKES,
                )),
            );
            let cap_uni =
                make_space_uniform(&device, &bind_layout, &tex_view, &normal_view, &sampler);
            // GPU SPH deformable-Earth impact (stage 4c.4): its instanced-particle pipeline + a camera
            // uniform (reuses the uniform-only `bind_layout`; the buffer is sized for `SphCam`).
            // The SPH particle render is NOT a textured surface — it draws particles from the physics
            // buffer and needs only a camera uniform. It gets its own layout rather than carrying the
            // surface layout's material arrays. (Universality is about every SURFACE being the same
            // rendered world; it is not a reason to hand texture bindings to a particle shader.)
            let particle_bind_layout =
                device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("particle-bind-layout"),
                    entries: &[uniform_entry(
                        0,
                        wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    )],
                });
            let sph_pipeline = build_sph_pipeline(&device, &particle_bind_layout, config.format);
            let make_particle_cam = |label: &str| {
                let buf = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size: std::mem::size_of::<crate::gpu_sph::SphCam>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(label),
                    layout: &particle_bind_layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buf.as_entire_binding(),
                    }],
                });
                UniformSlot { buf, bind }
            };
            let sph_cam = make_particle_cam("sph-cam");
            // The declared site's particles render through the SAME billboard pipeline (one
            // particle look, not two), with their own camera slot.
            let site_cam = make_particle_cam("site-cam");

            // The real three-body system in SI units: [Sun, Earth, Moon] (orbit.rs). The Earth carries
            // its true heliocentric velocity and the Moon co-moves with it plus its own orbital speed,
            // so the whole nesting is emergent — the Moon stays bound to the Earth while the Earth
            // orbits the Sun (verified by `orbit::sun_earth_moon_system_is_bound`), not hand-placed.
            // The Sun both holds the system (gravity) and lights it. At this zoom it sits ~23,000
            // display units off-frame, so it is the *light source*, not a drawn disk — the scale-
            // adaptive choice (docs/17): render what matters at this scale.
            let mut bodies = vec![
                crate::orbit::Body {
                    pos: glam::DVec3::ZERO,
                    vel: glam::DVec3::ZERO,
                    // The Sun's mass EMERGES from its declared composition (planet::sun), like Earth's
                    // from PREM — the constant is retired from the source of truth.
                    mass: crate::planet::sun().total_mass(),
                },
                crate::orbit::Body {
                    pos: glam::DVec3::new(AU_M, 0.0, 0.0),
                    vel: glam::DVec3::new(0.0, EARTH_HELIO_SPEED, 0.0),
                    mass: earth_mass(),
                },
            ];
            // Moons on the same circular orbit. For two, place them on OPPOSITE sides and give the
            // second the opposite tangential velocity, so both orbit the Earth the same way and stay
            // diametrically opposed — the symmetric "de-orbit both at once" stress test.
            for i in 0..num_moons {
                let side = if i == 0 { 1.0 } else { -1.0 };
                bodies.push(crate::orbit::Body {
                    pos: glam::DVec3::new(AU_M + side * MOON_DIST_M, 0.0, 0.0),
                    vel: glam::DVec3::new(0.0, EARTH_HELIO_SPEED + side * MOON_SPEED, 0.0),
                    mass: moon_mass(),
                });
            }
            let acc = crate::orbit::accelerations(&bodies);
            let initial_bodies = bodies.clone();
            // ★★★ Modern Earth: the measured sidereal day, and an axis TILTED BY ITS OBLIQUITY.
            //
            // This used to read `DVec3::new(0.0, 0.0, 1.0)` under a comment saying "spin axis ⊥ the
            // orbital (x-y) plane" — i.e. the Earth stood bolt upright while
            // `orbit::solar_declination_ra` computed the seasons from a tilt of 23.439°. Two different
            // Earths: the one the ephemeris believed in and the one the scene built (docs/46 row 39).
            //
            // Nothing caught it for twenty days because the seasonal tests read the ephemeris and
            // never asked the body — they would have passed identically either way, which is what
            // makes a test worthless rather than merely weak.
            // The axis is an INITIAL CONDITION, so it is set at the epoch the scene starts at. The
            // obliquity drifts 0.47 arcsec per year, i.e. 0.0013 degrees per decade — real, and far
            // below anything visible, but asked for honestly rather than frozen at J2000.
            let spin_l = crate::orbit::spin_axis_for_obliquity(crate::orbit::obliquity_rad(
                crate::orbit::unix_now_seconds(),
            )) * (crate::tides::moment_of_inertia(earth_mass(), earth_radius_m())
                * (2.0 * std::f64::consts::PI / 86_164.0));

            // Body colours derived from a real composition, aggregated (docs/17) — NOT hand-picked.
            // Earth: ~71% ocean water, ~24% continental (granitic) rock, ~5% polar ice. This EXCLUDES
            // the atmosphere, so there is no Rayleigh-scattered "blue marble" blue — that blue is an
            // atmospheric effect we don't yet model, and faking it here would be a fudge. Moon: maria
            // basalt; the brighter highland anorthosite isn't in the DB yet, so the Moon renders darker
            // than reality until it's added (a flagged data gap, not a paint job).
            // The interior sphere's material/temperature: the layer at the depth the crater exposes
            // (the cap bottom) — for a Moon-scale impact that is the top of the molten outer core.
            // The bulk just under the crust: OPAQUE DARK ROCK. It sits right beneath the shell grains
            // so nothing shines through the gaps between them — the old white-hot sphere (meant as the
            // crater floor, 3,500 km down) bled through the gaps and made Earth look lit from WITHIN,
            // reading as anti-sun lighting (Robin's "anti-raycasting"). Depth-glow belongs to the
            // CRATER alone, whose wall grains carry the real layer temperatures.
            let int_mat = &mats[materials::index_of(&mats, "basalt")];
            let interior_tint = [int_mat.albedo[0], int_mat.albedo[1], int_mat.albedo[2], 1.0];
            let interior_glow = [0.0f32; 4];
            let earth_comp = [
                (materials::index_of(&mats, "water"), 0.71),
                (materials::index_of(&mats, "granite"), 0.24),
                (materials::index_of(&mats, "ice"), 0.05),
            ];
            let moon_comp = [(materials::index_of(&mats, "basalt"), 1.0)];
            let rgba = |c: &materials::Composition| {
                let a = materials::aggregate_albedo(c, &mats);
                [a[0], a[1], a[2], 1.0]
            };
            let earth_tint = rgba(&earth_comp);
            let moon_tint = rgba(&moon_comp);

            let camera = Camera {
                yaw: 0.6,
                pitch: 0.5,
                zoom: 1.0,
                base_distance: (MOON_DIST_M * display_scale() * crate::arc::WHOLE_ORBIT_MARGIN)
                    as f32,
                pan: Vec3::ZERO,
            };

            log::info!(
                "orbit demo ready: Sun+Earth+{num_moons} moon(s), sun-lit, {ORBIT_TIME_SCALE:.0}x time"
            );
            Ok(OrbitDemo {
                scene_epoch: None,
                impact_def: Default::default(),
                surface,
                device,
                queue,
                config,
                depth_view,
                pipeline,
                sphere_gpu,
                moon_unis,
                bodies,
                acc,
                time_scale: ORBIT_TIME_SCALE,
                camera,
                focus: 1, // start on the planet
                earth_tint,
                moon_tint,
                body_meta: Vec::new(),
                initial_bodies,
                impacted: false,
                moon_hit: vec![false; num_moons],
                impact_energy_j: 0.0,
                mats,
                impactor_radius: moon_radius_m(),
                impactor_mass: moon_mass(),
                sim_since_impact: 0.0,
                spin_l,
                initial_spin_l: spin_l,
                spin_angle: 0.0,
                geologic: false,
                geo_moonlets: Vec::new(),
                geo_rate_yr_s: 1_000.0,
                shell_unis,
                interior_uni,
                sun_uni,
                atm_tau,
                air_column,
                atm_twilight,
                stars: None,
                impactor_uni,
                globe_pipeline,
                globe_mesh: None,
                globe_uni,
                cap_pipeline,
                cap_gpu,
                cap_uni,
                cap_verts: Vec::new(),
                earth_surface: None,
                globe_built_for: None,
                interior_tint,
                interior_glow,
                snaps: std::collections::VecDeque::new(),
                phys_clock: 0.0,
                real_accum: 0.0,
                debris_unis,
                gpu_sph: None,
                sph_pipeline,
                sph_cam,
                sph_active: false,
                sph_dt: 0.0,
                sph_soft: 1.0,
                sph_sim_t: 0.0,
                sph_dt_aftermath: 0.0,
                sph_substeps: 6,
                sph_snapshot: Vec::new(),
                sph_eos: Vec::new(),
                sph_merge_budget: 0,
                sph_promoted: Vec::new(),
                sph_promote_tick: 0,
                sph_prov_to_body: Vec::new(),
                pending_sph_route: None,
                sph_cap: None,
                sph_phase: SphPhase::Dynamics,
                armed_drop: None,
                render_blend: 0.0, // pretty by default (docs/42)
                gpu_impact_site: None,
                gpu_crater_frac: 0.0,
                gpu_crater_depth_frac: 0.0,
                gpu_crater_r_frac: 0.0,
                gpu_crater_logged: -1,
                site_spec: None,
                site_trigger: crate::site::SiteTrigger::new(),
                site: None,
                site_gauge: crate::recohere::SettleGauge::new(),
                site_status: String::new(),
                site_refused: false,
                site_buf: None,
                site_cam,
                site_dist_m: 0.0,
                site_resolve_at_m: 0.0,
                sph_snapshot_gen: 0,
                site_sampled_gen: 0,
                site_window: crate::site::EventWindow::default(),
                site_dyn: None,
                pi_prediction: None,
                pi_line: String::new(),
                arc_octave_s: None,
                arc_declared_scale: ORBIT_TIME_SCALE,
                arc: None,
                arc_saved_scale: ORBIT_TIME_SCALE,
            })
        }

        /// docs/42: set the pretty⇄physics render blend (0 = pretty sphere, 1 = raw physics particles).
        /// RETIRED as a control. Kept only so an old page cannot break; it does nothing.
        ///
        /// This was a "Pretty ⇄ Physics" slider cross-fading the resolved surface against the particle
        /// field — two representations of the SAME matter, blended by hand. That is why the surface and
        /// the particles were seen racing each other, the surface being swallowed by the disk and
        /// reappearing: nothing decided where the matter actually was, so both answers were drawn at once
        /// and a dial chose how much of each. Representation is now derived from the matter itself
        /// (`body_coherence`).
        pub fn set_render_blend(&mut self, _blend: f32) {}

        /// docs/43 — load a "system" world (Sun/Earth/Moon initial conditions) from JSON, replacing the built-in
        /// constants with declared DATA. `create(canvas, num_moons)` must have been called with the world's moon
        /// count first (the GPU per-moon uniforms are sized there); this sets the physical initial conditions
        /// (positions/velocities/masses), the planet's spin, the composition-derived tints, the time scale, the
        /// frame-of-reference focus, and the orbit-camera framing. The deorbit stays a user control
        /// (`brake_moon`/`drop_moon`) — no scripted outcome. (The planet's render radius still uses the
        /// `earth_radius_m()` constant in v1; per-body render radii from data is a flagged follow-up.)
        /// Hand the scene the real star catalogue (`sky/stars.bin`). The engine derives each star's
        /// temperature and colour from its measured colour index; nothing about the sky is authored.
        pub fn load_star_catalog(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
            let stars = crate::sky::parse_catalog(bytes).map_err(|e| JsValue::from_str(&e))?;
            log::info!("sky: {} catalogued stars", stars.len());
            self.stars = Some(StarField::new(&self.device, self.config.format, &stars));
            Ok(())
        }

        /// This scene's air — Earth's, from Earth's own definition, at the shared exposure. Identical to
        /// `Terra::air()` by construction: one body, one atmosphere.
        fn air(&self) -> Air {
            Air {
                tau: [
                    self.atm_tau[0] as f32,
                    self.atm_tau[1] as f32,
                    self.atm_tau[2] as f32,
                ],
                gain: crate::atmosphere::SUN_GAIN,
                twilight: self.atm_twilight as f32,
                scale_height_m: self.air_column.scale_height as f32,
                radius_m: self.air_column.radius as f32,
                top_m: self.air_column.top() as f32,
                ..AIRLESS
            }
        }

        /// Hand the scene the DEFINITIVE Earth's surface rasters (the host fetches whatever
        /// `body_surface_urls("earth")` names). Builds the same globe mesh Terra builds, from the same
        /// shared builder — so this scene stops standing in a grain shell for the planet.
        #[allow(clippy::too_many_arguments)]
        pub fn load_earth_surface(
            &mut self,
            landmask: &[u8],
            lm_w: usize,
            lm_h: usize,
            elevation: &[u8],
            ev_w: usize,
            ev_h: usize,
            landcover: &[u8],
            lc_w: usize,
            lc_h: usize,
        ) -> Result<(), JsValue> {
            let body = crate::planet::body("earth");
            let def = body
                .surface
                .ok_or_else(|| JsValue::from_str("earth.json declares no surface"))?;
            // RGBA from the host's canvas decode; a missing/!=RGBA raster is treated as absent rather
            // than fatal, exactly as Terra treats it.
            let mk = |d: &[u8], w: usize, h: usize| {
                (!d.is_empty() && w > 0 && h > 0)
                    .then(|| crate::terra::raster::Raster::new(w, h, 4, d.to_vec()).ok())
                    .flatten()
            };
            let biome_mix = def.biome_mixtures(&self.mats);
            let surf = EarthSurface {
                landmask: mk(landmask, lm_w, lm_h),
                elevation: mk(elevation, ev_w, ev_h),
                landcover: mk(landcover, lc_w, lc_h),
                biome_mix,
                elev_range: def.elevation_range_m.unwrap_or([-11_000.0, 9_000.0]),
                relief_exag: def.relief_exaggeration.unwrap_or(1.0),
                sea_level_m: def.sea_level_m,
            };
            // Unit radius: the draw scales it to whichever radius this scene renders Earth at (real, or
            // the sub-scale SPH body during the impact), so one mesh serves both.
            self.earth_surface = Some(surf);
            self.rebuild_globe_mesh();
            Ok(())
        }

        /// ★★★ **BUILD THE EARTH AS THE ENGINE CURRENTLY SAYS IT IS** — including whatever has been dug
        /// out of it (docs/46 row 54).
        ///
        /// The bowl used to be applied by `globe.wgsl`'s vertex shader, which meant the ENGINE's own
        /// surface had no crater in it: the ground you could see and the ground anything stood on
        /// differed by the whole excavation. Robin: *"the engine understands craters… the renderer
        /// should be blissfully free of these calculations and just represent what the assemblies /
        /// models are telling it."*
        ///
        /// Rebuilt when the excavation changes MATERIALLY rather than per frame — a crater grows a few
        /// times over an impact, and the mesh is a cache whose input is the excavation (docs/46 row 52,
        /// keyed on what it was built from).
        fn rebuild_globe_mesh(&mut self) {
            let Some(surf) = self.earth_surface.as_ref() else {
                return;
            };
            let exc = self.excavation();
            let mesh = crate::terra::globe_mesh::build_body_globe(
                192,
                1.0,
                1.0 / earth_radius_m(),
                surf.relief_exag,
                &self.mats,
                &surf.biome_mix,
                surf.landmask.as_ref(),
                surf.elevation.as_ref(),
                surf.landcover.as_ref(),
                surf.elev_range,
                surf.sea_level_m,
                exc,
            );
            log::info!(
                "space: Earth built — {} triangles, bowl {:.3} rad x {:.4} deep",
                mesh.indices.len() / 3,
                exc.angular_radius,
                exc.depth_frac
            );
            self.globe_mesh = Some(upload_mesh(&self.device, "earth-globe", &mesh));
            self.globe_built_for = Some(exc);
        }

        /// The crust's current spin, as the draw applies it — named once so the excavation's axis and
        /// the mesh it deforms cannot disagree about which frame they are in.
        fn crust_spin(&self) -> glam::DQuat {
            glam::DQuat::from_axis_angle(
                self.spin_l.try_normalize().unwrap_or(glam::DVec3::Z),
                self.spin_angle % (2.0 * std::f64::consts::PI),
            )
        }

        /// **What the engine says has been excavated from this body**, from the measured impact — never
        /// authored. `NONE` until something strikes.
        fn excavation(&self) -> crate::damage::Excavation {
            match self.gpu_impact_site {
                Some(dir) if self.gpu_crater_r_frac > 0.0 && self.gpu_crater_depth_frac > 0.0 => {
                    crate::damage::Excavation {
                        // The mesh is drawn in the body's own frame and the model matrix carries the
                        // spin, so the axis belongs in that frame too — un-rotated by the same spin the
                        // draw applies, exactly as the uniform patch used to do.
                        axis: self.crust_spin().inverse() * dir,
                        angular_radius: self.gpu_crater_r_frac.clamp(0.0, 0.95).asin(),
                        depth_frac: self.gpu_crater_depth_frac,
                    }
                }
                _ => crate::damage::Excavation::NONE,
            }
        }

        pub fn load_world(&mut self, world_json: &str) -> Result<(), JsValue> {
            use crate::terra::world_def::{BodyDef, World};
            let w = World::parse(world_json).map_err(|e| JsValue::from_str(&e))?;
            // **When this scene is set** — a world may name its epoch (docs/65: time is part of the
            // setting). The birth-of-the-Moon scene is proto-Earth; Terra is this afternoon. Same
            // Earth, different dates.
            self.scene_epoch = w.time.as_ref().and_then(|t| t.epoch);
            let defs = w
                .bodies
                .as_ref()
                .ok_or_else(|| JsValue::from_str("system world is missing a `bodies` array"))?;

            // Mass/radius resolve from an explicit field or a named profile (declared, not fudged). The Sun's mass
            // EMERGES from its composition (`planet::sun`), like the current hardcoded path.
            let body_mass = |d: &BodyDef| -> f64 { crate::declared_body_mass(d) };
            let body_radius = |d: &BodyDef| -> f64 { crate::declared_body_radius(d) };

            let mut bodies = Vec::with_capacity(defs.len());
            let mut planet_idx = 1usize;
            let mut moon_count = 0usize;
            self.body_meta.clear();
            for (i, d) in defs.iter().enumerate() {
                bodies.push(crate::orbit::Body {
                    pos: glam::DVec3::from_array(d.pos_m),
                    vel: glam::DVec3::from_array(d.vel_ms),
                    mass: body_mass(d),
                });
                // Tint: explicit override, else aggregated from the profile's real composition (docs/17) — the
                // borrow of `self.mats` is confined to this block, released before we mutate the tint fields.
                let tint = |profile: Option<&str>, mats: &[materials::Material]| -> [f32; 4] {
                    if let Some(t) = d.tint {
                        return [t[0], t[1], t[2], 1.0];
                    }
                    let comp: Vec<(usize, f32)> = match profile {
                        Some("earth") => vec![
                            (materials::index_of(mats, "water"), 0.71),
                            (materials::index_of(mats, "granite"), 0.24),
                            (materials::index_of(mats, "ice"), 0.05),
                        ],
                        Some("moon") => vec![(materials::index_of(mats, "basalt"), 1.0)],
                        _ => vec![(materials::index_of(mats, "granite"), 1.0)],
                    };
                    let a = materials::aggregate_albedo(&comp, mats);
                    [a[0], a[1], a[2], 1.0]
                };
                let this_tint = tint(d.profile.as_deref(), &self.mats);
                let role = match d.role.as_str() {
                    "star" => BodyRole::Star,
                    "planet" => BodyRole::Planet,
                    _ => BodyRole::Moon,
                };
                // ONE metadata entry per declared body — no overwriting. This is where the single-value
                // collapse is fixed: each moon keeps its OWN radius and tint.
                self.body_meta.push(BodyMeta {
                    radius_m: body_radius(d),
                    tint: this_tint,
                    role,
                    matter: crate::body_definition(d.profile.as_deref()),
                    materialized: false,
                });
                match d.role.as_str() {
                    "planet" => {
                        planet_idx = i;
                        self.earth_tint = this_tint;
                        if let Some(p) = d.spin_period_s {
                            // L = I·ω with the body's EMERGENT inertia (docs/58), so the declared day length
                            // reproduces when the rotation reads the same emergent I back (spin_inertia()).
                            let inertia = crate::body_definition(d.profile.as_deref())
                                .map(|b| b.moment_of_inertia())
                                .unwrap_or_else(|| {
                                    crate::tides::moment_of_inertia(body_mass(d), body_radius(d))
                                });
                            self.spin_l = glam::DVec3::new(0.0, 0.0, 1.0)
                                * (inertia * (2.0 * std::f64::consts::PI / p));
                            self.initial_spin_l = self.spin_l;
                        }
                    }
                    "moon" => {
                        moon_count += 1;
                        // Kept for the birth path and back-compat; the orbital render/collision now reads
                        // `body_meta`. With multiple moons these hold the last one, which is exactly the
                        // bug body_meta replaces — so nothing new should come to depend on them.
                        self.moon_tint = this_tint;
                        self.impactor_radius = body_radius(d);
                        self.impactor_mass = body_mass(d);
                    }
                    _ => {}
                }
            }
            // `moon_unis` is a fixed render pool (drawn per moon body); guard only that we don't exceed it.
            if moon_count > self.moon_unis.len() {
                return Err(JsValue::from_str(&format!(
                    "world declares {moon_count} moon(s), exceeding the render pool of {}",
                    self.moon_unis.len()
                )));
            }

            self.bodies = bodies;
            self.acc = crate::orbit::accelerations(&self.bodies);
            self.initial_bodies = self.bodies.clone();
            // Per-moon impact-hit flags sized to this world (the physics state; `moon_unis` is just the pool).
            self.moon_hit = vec![false; moon_count];

            if let Some(t) = w.time.as_ref() {
                self.time_scale = t.scale.clamp(1.0, 2_000_000.0);
            }
            // The pacing law's anchors: the DECLARED celestial scale (kept apart from the mutable
            // time_scale) and the world's declared arc pacing, if it declares an arc at all.
            self.arc_declared_scale = self.time_scale;
            self.arc_octave_s = w.arc.as_ref().map(|a| a.octave_s);
            self.arc = None;

            // Orbit camera: frame-of-reference focus body + framing.
            self.focus = planet_idx;
            if let Some(c) = w.camera.as_ref() {
                if let Some(f) = c.focus.as_deref() {
                    if let Some(idx) = defs.iter().position(|d| d.name == f) {
                        self.focus = idx;
                    }
                }
                if let Some(y) = c.yaw {
                    self.camera.yaw = y as f32;
                }
                if let Some(p) = c.pitch {
                    self.camera.pitch = p as f32;
                }
                if let Some(z) = c.zoom {
                    self.camera.zoom = z as f32;
                }
            }
            // Frame the view on the planet→moon separation (fall back to the current base distance).
            if let Some(moon) = self.bodies.get(planet_idx + 1) {
                let sep = (moon.pos - self.bodies[planet_idx].pos).length();
                if sep > 0.0 {
                    self.camera.base_distance =
                        (sep * display_scale() * crate::arc::WHOLE_ORBIT_MARGIN) as f32;
                }
            }

            log::info!(
                "orbit demo: loaded system world '{}' — {} bodies, {moon_count} moon(s), {:.0}x time",
                w.name,
                self.bodies.len(),
                self.time_scale,
            );
            Ok(())
        }

        // --- Orbital-decay controls: brake the Moon and watch its orbit tighten into a crash. ---

        /// Halve **every** moon's velocity relative to the Earth — the orbital-decay control (all moons
        /// at once, so the two-moon scene de-orbits symmetrically). Each tap tightens the orbit (watch
        /// `moon_perigee_km` fall); a few taps drop the perigee below the surface and they crash. (A
        /// single halving still misses — real orbital mechanics, not a trick.)
        pub fn brake_moon(&mut self) {
            let earth_vel = self.bodies[1].vel;
            for i in 2..self.bodies.len() {
                self.bodies[i].vel = earth_vel + (self.bodies[i].vel - earth_vel) * 0.5;
            }
        }

        /// Route a set of live bodies (by `self.bodies` index) through the ONE SPH engine (docs/58) — the
        /// SOLE collision path, shared by the explicit Drop and by a collision the orbital phase detected.
        /// `bodies[0]` is the planet (becomes `prov 0`); the rest are the impactor(s). Each is particalised
        /// from its OWN matter, relaxed far apart, then resolved on the GPU at the LIVE geometry — the same
        /// machine birth uses, N bodies at once (a two-moon world resolves all three in one collision). A
        /// body with no matter (a bare point mass) is skipped; fewer than two with matter ⇒ nothing to do.
        fn route_bodies_to_sph(&mut self, bodies: &[usize]) {
            if self.sph_active {
                return; // a collision is already resolving
            }
            // Clone the matter off `self` first so we can then borrow `&mut self`; map each SPH source
            // (`prov`) to its `self.bodies` index (`prov 0` = the planet, `bodies[0]`). The Approaching
            // phase then integrates the fall and hands off at the tidal/contact distance.
            let mut mats: Vec<crate::planet::LayeredBody> = Vec::new();
            let mut prov_to_body: Vec<usize> = Vec::new();
            for &idx in bodies {
                if let Some(m) = self.body_meta.get(idx).and_then(|b| b.matter.clone()) {
                    mats.push(m);
                    prov_to_body.push(idx);
                }
            }
            if mats.len() < 2 {
                return; // need a planet + at least one impactor with matter
            }
            // The impactors ARE particles from here on: mark them materialised so their point-mass shells
            // stop being drawn (during the resolve `sph_active` hides everything; after a geologic hand-off
            // this keeps them retired). `prov_to_body[0]` is the planet — it stays a body.
            for &idx in &prov_to_body[1..] {
                if let Some(m) = self.body_meta.get_mut(idx) {
                    m.materialized = true;
                }
            }
            let planet = prov_to_body[0];
            let planet_m = self.bodies[planet].mass.max(1.0);
            let max_ratio = prov_to_body[1..]
                .iter()
                .map(|&i| self.bodies[i].mass / planet_m)
                .fold(0.0, f64::max);
            // RESOLUTION-ON-DEMAND (docs/39): a SMALL impactor shocks only a CAP of the target — its deep
            // interior stays an abstract BULK (configured at Assembling). Resolve the impactor(s) whole + the
            // cap, not the whole planet (Law III). A COMPARABLE-mass impactor is a giant impact and still
            // resolves everything (the whole-body branch below — birth's regime, unchanged).
            if max_ratio < CAP_MASS_RATIO && mats.len() >= 2 {
                // Particalize a CAP of the target at each impact site NOW — the site is the impactor's current
                // direction, and a de-orbited moon falls radially, so it doesn't change. One dome per site,
                // unioned. The cap relaxes SEATED on the bulk (below) so it holds hydrostatic before the shock.
                let planet_r = mats[0].radius();
                let planet_mass = mats[0].total_mass();
                let mut cap_body: Option<crate::hydrostatic::HydroBody> = None;
                let mut r_core = planet_r;
                let mut cap_mass = 0.0f64;
                for &bi in &prov_to_body[1..] {
                    let site_dir =
                        (self.bodies[bi].pos - self.bodies[planet].pos).normalize_or_zero();
                    let imp_r = self
                        .body_meta
                        .get(bi)
                        .map_or(self.impactor_radius, |m| m.radius_m);
                    let cap_radius = (2.0 * imp_r).min(0.55 * planet_r);
                    let c = crate::hydrostatic::HydroBody::particalize_cap(
                        &mats[0], site_dir, cap_radius, 2000,
                    );
                    r_core = r_core.min(c.r_core);
                    cap_mass += c.body.mass.iter().sum::<f64>();
                    match &mut cap_body {
                        Some(cb) => cb.append(c.body),
                        None => cap_body = Some(c.body),
                    }
                }
                let cap_body = cap_body.expect("≥1 impactor with matter");
                let bulk_mass = (planet_mass - cap_mass).max(0.0);
                // Relax the impactor(s) as free bodies (whole) alongside the cap, all seated on the bulk.
                let m_i = mats[1].total_mass() / 1500.0;
                let list: Vec<(&crate::planet::LayeredBody, usize)> = mats[1..]
                    .iter()
                    .map(|m| (m, (m.total_mass() / m_i).round().max(200.0) as usize))
                    .collect();
                self.begin_cap_relax(&cap_body, &list, 40.0, r_core, bulk_mass);
                self.sph_prov_to_body = prov_to_body[1..].to_vec(); // prov 1.. → impactor body (prov 0 = the cap)
                self.sph_cap = Some(CapPlan {
                    planet,
                    impactors: prov_to_body[1..].to_vec(),
                    r_core,
                    bulk_mass,
                });
                self.focus = planet;
                self.camera.zoom = 0.4;
                return;
            }
            // WHOLE-BODY (comparable masses — a giant impact): equal particle mass across every body (the
            // planet, prov 0, sets it), so none biases the dynamics.
            let m_i = mats[0].total_mass() / 2400.0;
            let list: Vec<(&crate::planet::LayeredBody, usize)> = mats
                .iter()
                .map(|m| (m, (m.total_mass() / m_i).round().max(50.0) as usize))
                .collect();
            self.begin_sph_relax(&list, 40.0);
            self.sph_prov_to_body = prov_to_body;
            self.sph_cap = None;
            self.focus = bodies[0];
            self.camera.zoom = 0.4;
        }

        /// The Drop control. On a world that declares a ground site, this ARMS for the launch
        /// window instead of releasing: the intercept solve (`crate::intercept`) integrates the
        /// same fall the scene will run and picks the release time at which the site rotates
        /// under the impact point - the ball never moves, the trajectory is never bent, only the
        /// release time is chosen, which is what any real mission does. The release then fires
        /// itself in `step_substep` when the countdown reaches the window. A world without a
        /// site (or one whose solve cannot find a window) keeps the instant drop.
        pub fn drop_moon(&mut self) {
            if let Some(w) = self.solve_site_drop_window() {
                log::info!(
                    "drop armed: window in {:.0} sim s, contact {:.2} sim days out (residual {:.4} deg, plane offset {:.1} deg)",
                    w.release_in_s,
                    w.impact_in_s / 86_400.0,
                    w.residual_rad.to_degrees(),
                    w.plane_offset_rad.to_degrees(),
                );
                self.armed_drop = Some(w);
                return;
            }
            self.release_drop();
        }

        /// Cancel every moon's velocity relative to the planet — they drop straight in and crash — then
        /// route the planet + moon(s) through the ONE SPH engine (docs/58). The dramatic version (every
        /// moon at once): a two-moon world resolves all three bodies in a single N-body SPH collision.
        fn release_drop(&mut self) {
            let planet = self.planet_idx();
            let planet_vel = self.bodies[planet].vel;
            for i in 2..self.bodies.len() {
                if i != planet {
                    self.bodies[i].vel = planet_vel; // de-orbit: fall straight in
                }
            }
            let set: Vec<usize> = std::iter::once(planet)
                .chain((2..self.bodies.len()).filter(|&i| i != planet))
                .collect();
            self.route_bodies_to_sph(&set);
        }

        /// Solve the launch window for the declared site from the CURRENT deterministic state:
        /// the N-body positions, the planet's declared spin (day length and accumulated angle),
        /// and the site's lat/lon. `None` when no site is declared, the planet does not spin,
        /// or no moon is left to drop - the callers then keep the instant behaviour.
        fn solve_site_drop_window(&self) -> Option<crate::intercept::DropWindow> {
            let spec = self.site_spec.as_ref()?;
            let p = self.planet_idx();
            let drop = self
                .body_meta
                .iter()
                .position(|m| matches!(m.role, BodyRole::Moon) && !m.materialized)?;
            let inertia = self.spin_inertia();
            let omega = if inertia > 0.0 {
                self.spin_l.length() / inertia
            } else {
                0.0
            };
            let spin = crate::intercept::Spin {
                axis: self.spin_l.try_normalize().unwrap_or(glam::DVec3::Z),
                omega_rad_s: omega,
                angle_rad: self.spin_angle,
            };
            let r_contact = self
                .body_meta
                .get(p)
                .map_or(earth_radius_m(), |m| m.radius_m)
                + self
                    .body_meta
                    .get(drop)
                    .map_or(self.impactor_radius, |m| m.radius_m);
            // The solver integrates the scene's own law; its step only needs to resolve the
            // fall, so bound it: at the top fast-forward the scene substep is ~2,000 s, far too
            // coarse a statement of the trajectory to time a window against, and at 1x it is
            // milliseconds, which would spend minutes of compute on a days-long forecast. The
            // release itself still fires on the LIVE substep grid, whatever its size.
            let dt = (self.time_scale / 960.0).clamp(30.0, 120.0);
            crate::intercept::solve_drop_window(
                &self.bodies,
                p,
                drop,
                r_contact,
                &spin,
                spec.lat_deg,
                spec.lon_deg,
                dt,
            )
        }

        /// SIM seconds until an armed drop releases (-1 when nothing is armed) - the HUD's
        /// "window in T−…" countdown.
        pub fn drop_window_s(&self) -> f64 {
            self.armed_drop.map_or(-1.0, |w| w.release_in_s)
        }

        /// SIM seconds from now to the armed drop's forecast contact (−1 when nothing is armed).
        pub fn drop_window_impact_s(&self) -> f64 {
            self.armed_drop.map_or(-1.0, |w| w.impact_in_s)
        }

        /// Restore the original Sun–Earth–Moon(s) state (undo braking / the crash).
        pub fn reset_moon(&mut self) {
            self.bodies = self.initial_bodies.clone();
            self.acc = crate::orbit::accelerations(&self.bodies);
            self.armed_drop = None; // an armed window belongs to the state this just discarded
            self.impacted = false;
            self.impact_energy_j = 0.0;
            for hit in &mut self.moon_hit {
                *hit = false;
            }
            // Restore an intact world: un-materialise every moon (a resolved one becomes a body again on
            // Reset), stop any live GPU resolve, and clear the aftermath clock.
            for m in self.body_meta.iter_mut() {
                m.materialized = false;
            }
            self.sph_active = false;
            self.gpu_sph = None;
            self.sph_snapshot.clear();
            self.sph_prov_to_body.clear();
            self.pending_sph_route = None;
            self.sph_cap = None;
            self.sim_since_impact = 0.0;
            self.geologic = false;
            self.geo_moonlets.clear();
            // Restore the pristine spin: without this the impact-induced spin_l survived a world reset,
            // conjuring angular momentum from the previous run (render-truth bug, docs/28).
            self.spin_l = self.initial_spin_l;
            self.spin_angle = 0.0;
            // Drop the snapshot history — the renderer must not interpolate across the reset.
            self.snaps.clear();
            self.real_accum = 0.0;
        }

        /// Predicted perigee (closest approach) of the Moon's orbit about the Earth, in km — or a
        /// negative value if the orbit is unbound. Drops below Earth's radius (~6,371 km) before a crash.
        pub fn moon_perigee_km(&self) -> f64 {
            // During the impact the orbital element belongs to the PARTICLE bodies (see `sph_body_state`);
            // reading `bodies[2]` there quoted the default Moon's untouched 380,661 km for the whole run.
            let (rel_pos, rel_vel, mu) = match self.sph_body_state() {
                Some([(me, ec, ev), (mt, tc, tv)]) => {
                    (tc - ec, tv - ev, crate::orbit::G * (me + mt))
                }
                None => (
                    self.bodies[2].pos - self.bodies[1].pos,
                    self.bodies[2].vel - self.bodies[1].vel,
                    crate::orbit::G * (self.bodies[1].mass + self.bodies[2].mass),
                ),
            };
            crate::orbit::perigee(rel_pos, rel_vel, mu).map_or(-1.0, |p| p / 1000.0)
        }

        /// The separation at which the two bodies' SURFACES meet, km — from their definitions, so the
        /// HUD's "brake below this to crash" line is right for whichever bodies the scene placed. It was
        /// hardcoded to Earth + Moon (8,108 km); with Theia as the impactor the real figure is 9,761.
        pub fn contact_distance_km(&self) -> f64 {
            (self.impact_def.target.radius_m() + self.impact_def.impactor.radius_m()) / 1000.0
        }

        /// The Moon's speed relative to the Earth, km/s (HUD). On a true drop this *climbs* all the way
        /// to impact (~11 km/s) — there is no drag or terminal velocity in vacuum. An eccentric orbit
        /// (a partial brake) instead slows at apogee and speeds at perigee (Kepler), which can look
        /// like "flattening" but is the opposite of drag.
        pub fn moon_speed_kms(&self) -> f64 {
            // Same correction as `moon_distance_km`: during the impact the closing speed is a property of
            // the particle field, not of an N-body slot that nothing is updating.
            if let Some([(_, _, ev), (_, _, tv)]) = self.sph_body_state() {
                return (tv - ev).length() / 1000.0;
            }
            (self.bodies[2].vel - self.bodies[1].vel).length() / 1000.0
        }

        /// Whether the Moon has struck the planet (HUD).
        pub fn has_impacted(&self) -> bool {
            self.impacted
        }

        /// Number of resolved matter particles (0 until a collision resolves bodies into matter): a
        /// HUD diagnostic. Resolved impact matter lives in the GPU SPH machine, so this counts its
        /// latest read-back; the CPU Aggregate cloud this used to count is retired (docs/58 #7).
        pub fn debris_count(&self) -> u32 {
            if self.sph_active {
                self.sph_snapshot.len() as u32
            } else {
                0
            }
        }

        /// Energy (J) the impact released — what would become heat, fracture, and ejecta.
        pub fn impact_energy_j(&self) -> f64 {
            self.impact_energy_j
        }

        /// The Moon's gravitational binding energy (J), for comparison: impact ≫ binding ⇒ it shatters.
        pub fn moon_binding_energy_j(&self) -> f64 {
            crate::orbit::binding_energy(moon_mass(), moon_radius_m())
        }

        /// The Earth's gravitational binding energy (J). The Moon impact is a small fraction of this,
        /// so the Earth is not destroyed — it takes a planet-scale crater (docs/19 LOD bridge).
        pub fn earth_binding_energy_j(&self) -> f64 {
            crate::orbit::binding_energy(earth_mass(), earth_radius_m())
        }

        /// Current time multiplier (sim-seconds per real-second), for the HUD.
        pub fn time_scale_value(&self) -> f64 {
            self.time_scale
        }

        /// Cycle the view's frame of reference through the Earth and each moon. The focused body becomes
        /// the origin; everything else moves honestly around it (docs/17).
        pub fn cycle_focus(&mut self) {
            let last = self.bodies.len() - 1; // last moon
            self.focus = if self.focus >= last {
                1
            } else {
                self.focus + 1
            };
            // Same promise as the focus buttons: choosing a body frames that body, so any pan
            // offset snaps back to zero.
            self.camera.pan = Vec3::ZERO;
        }

        /// Put the camera's frame of reference on Earth (origin re-centres on the planet).
        /// Choosing a focus also snaps any pan offset back to zero: the button's promise is
        /// "frame THIS body", and a leftover offset would frame something else.
        /// This scene's clock: its declared epoch, or now.
        fn scene_epoch_s(&self) -> f64 {
            self.scene_epoch
                .unwrap_or_else(crate::orbit::unix_now_seconds)
        }

        pub fn focus_earth(&mut self) {
            self.focus = 1;
            self.camera.pan = Vec3::ZERO;
        }

        /// Put the camera's frame of reference on the Moon (or, once it has shattered, the impact site,
        /// since the shattered body's point mass stays parked there — so this frames the debris/crater).
        /// Like `focus_earth`, this snaps any pan offset back to zero.
        pub fn focus_moon(&mut self) {
            if self.bodies.len() > 2 {
                self.focus = 2;
                self.camera.pan = Vec3::ZERO;
            }
        }

        /// Pan the view: translate the look target off the focused body by a pointer delta in
        /// DEVICE pixels (the render surface's own pixel grid). The offset is held in the frame
        /// that rides the focused body (see `render::Camera::pan`), so the framing follows the
        /// body through its orbit rather than smearing against inertial space; the focus buttons
        /// snap it back to zero. Representation only — no matter moves.
        pub fn pan_view(&mut self, dx_px: f32, dy_px: f32) {
            if self.arc.is_some() {
                return; // the demo arc is the camera driver until arc_stop hands back
            }
            self.camera
                .pan_by_pixels(dx_px, dy_px, 0.9, self.config.height.max(1) as f32);
        }

        /// Name of the currently-focused body (for the HUD / focus button).
        pub fn focus_label(&self) -> String {
            if self.focus == 1 {
                return "Earth".to_string();
            }
            // Two-moon scene → "Moon A" / "Moon B"; single moon → just "Moon".
            if self.bodies.len() > 3 {
                format!("Moon {}", (b'A' + (self.focus - 2) as u8) as char)
            } else {
                "Moon".to_string()
            }
        }

        pub fn set_orbit(&mut self, yaw: f32, pitch: f32, zoom: f32) {
            if self.arc.is_some() {
                return; // the demo arc is the camera driver until arc_stop hands back
            }
            self.camera.yaw = yaw;
            self.camera.pitch = pitch.clamp(-1.5, 1.5);
            // Floor low enough for the descent-follow camera (25% of lunar distance ≈ zoom 0.147).
            self.camera.zoom = zoom.clamp(0.05, 6.0);
        }

        pub fn resize(&mut self, width: u32, height: u32) {
            if width == 0 || height == 0 {
                return;
            }
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            self.depth_view = create_depth_view(&self.device, width, height);
        }

        /// Double/halve the aftermath speed (the ⏩/⏪ controls after an impact). With resolved impact
        /// matter living on the SPH machine (which paces itself by the frame budget, docs/42), the
        /// only aftermath rate left to nudge is GEOLOGIC time. Returns the current rate.
        /// (The CPU birth scenario `start_birth` and its Aggregate aftermath multiplier are retired,
        /// docs/58 #7; the birth scene runs `start_gpu_impact`.)
        pub fn nudge_aftermath_rate(&mut self, faster: bool) -> f64 {
            if self.geologic {
                self.geo_rate_yr_s =
                    (self.geo_rate_yr_s * if faster { 2.0 } else { 0.5 }).clamp(100.0, 1.0e6);
            }
            self.geo_rate_yr_s
        }

        /// Live disk statistics, the HUD's answer to "did we achieve orbit?". In GEOLOGIC time the
        /// promoted moonlets ARE the state, reported as JSON
        /// {"bound":M,"escaped":0,"biggest":M,"clumps":N} in lunar masses. While a particle field is
        /// live, the ONE measurement of it is the SPH read-back (`gpu_disk_stats_json`,
        /// `gpu_sph::disk_stats_json`); the CPU `Aggregate` twin of that measurement is retired
        /// (docs/58 #7, docs/46 rows 1/3), so this delegates rather than answering a second way.
        pub fn disk_stats_json(&self) -> String {
            let m_moon = moon_mass(); // the HUD's "lunar masses" unit - the definition's, not a literal
            if self.geologic {
                let bound: f64 = self.geo_moonlets.iter().map(|m| m.mass).sum();
                let biggest = self.geo_moonlets.iter().map(|m| m.mass).fold(0.0, f64::max);
                return format!(
                    "{{\"bound\":{:.3},\"escaped\":0,\"biggest\":{:.3},\"clumps\":{}}}",
                    bound / m_moon,
                    biggest / m_moon,
                    self.geo_moonlets.len()
                );
            }
            self.gpu_disk_stats_json()
        }

        /// Enter GEOLOGIC time (docs/27, docs/35 stage 5): promote the live SPH disk's bound clumps
        /// to moonlets around the real Earth, retire the particle sim, and hand evolution to the
        /// validated secular law. This is the ONE hand-off; the CPU `Aggregate` twin it once had
        /// is retired (docs/58 #7, docs/46 rows 1/3).
        pub fn enter_geologic_time(&mut self) {
            if !self.sph_active {
                return; // no live particle field, nothing to promote
            }
            let moonlets = crate::gpu_sph::disk_moonlets(&self.sph_snapshot, earth_radius_m());
            if moonlets.is_empty() {
                return; // no orbiting disk yet — keep the impact running rather than blanking the scene
            }
            self.geo_moonlets = moonlets;
            self.sph_active = false;
            self.gpu_sph = None;
            self.sph_phase = SphPhase::Dynamics;
            self.camera.zoom = 1.0; // back out from the impact framing to the Earth–Moon geologic view
            self.geologic = true;
        }

        /// Earth's day length (hours) from its live spin state — ∞ (0.0 returned as -1) if not spinning.
        pub fn earth_day_hours(&self) -> f64 {
            // Measured from the particle field while the impact is live — the post-impact day length is
            // the quantity this scene exists to let EMERGE, and the HUD was printing the modern 23.9 h
            // from an N-body slot the impact never touches.
            if let Some(t) = self.sph_target_spin_period_s() {
                return t / 3600.0;
            }
            let t = crate::tides::spin_period_from_inertia(self.spin_l, self.spin_inertia());
            if t.is_finite() {
                t / 3600.0
            } else {
                -1.0
            }
        }

        /// SIM seconds since the impact (−1 before it), for the HUD's T+ aftermath clock. Only
        /// geologic time accumulates it now; the live SPH aftermath reports through its own
        /// stats (`gpu_disk_stats_json`), exactly as it did before the CPU cloud retired.
        pub fn sim_since_impact_s(&self) -> f64 {
            if self.geologic {
                self.sim_since_impact
            } else {
                -1.0
            }
        }

        /// Real seconds until the forecast impact (−1 once it has happened / no closing approach).
        /// The countdown IS the simulation's own forecast — distance and closing speed from the live
        /// N-body state, divided by the observable time rate.
        pub fn impact_countdown_s(&self) -> f64 {
            if self.impacted || self.bodies.len() < 3 {
                return -1.0;
            }
            let rel = self.bodies[2].pos - self.bodies[1].pos;
            let relv = self.bodies[2].vel - self.bodies[1].vel;
            let dist = rel.length() - (earth_radius_m() + self.impactor_radius);
            let closing = -rel.dot(relv) / rel.length().max(1.0);
            if closing <= 0.0 {
                return -1.0;
            }
            (dist / closing) / self.time_scale
        }

        /// Farthest geologic moonlet's orbital radius (km): the camera rides the system outward as
        /// it evolves. 0 outside geologic time: the SPH impact frames itself (the scene zooms at the
        /// hand-off), so the retired CPU cloud's extent has no SPH replacement to report here.
        pub fn debris_extent_km(&self) -> f64 {
            if self.geologic {
                return self.geo_moonlets.iter().map(|m| m.a).fold(0.0, f64::max) / 1000.0;
            }
            // The retired CPU debris cloud reported its farthest bound fragment here to ride the camera
            // outward; the live GPU disk is framed by `focus`/zoom directly, so there is no CPU extent.
            0.0
        }

        pub fn set_time_scale(&mut self, scale: f32) {
            if self.arc.is_some() {
                return; // while the arc runs, the pacing law owns the observable clock
            }
            self.time_scale = (scale as f64).clamp(1.0, 2_000_000.0);
        }

        /// Live Earth–Moon separation in km (for the HUD). Should hover near 384,400 km.
        pub fn moon_distance_km(&self) -> f64 {
            // While the impact is live, the third body is NOT in the N-body array — the SPH field is the
            // matter. Reporting `bodies[2]` there printed the default Moon's untouched orbit: a frozen
            // "Earth–Theia 384,400 km · v 1.02 km/s" that never moved for the whole scene, describing a
            // body that was not on screen. Measure the real separation from the particles instead.
            if let Some([(_, ec, _), (_, tc, _)]) = self.sph_body_state() {
                return (tc - ec).length() / 1000.0;
            }
            (self.bodies[2].pos - self.bodies[1].pos).length() / 1000.0
        }

        /// **How much of a body is still a body**: the fraction of its mass lying within 1.2× its own
        /// radius of its centre of mass. 1.0 is an intact planet; it falls as the body is torn apart and
        /// climbs again as debris re-accretes into a clump.
        ///
        /// This replaces the "Pretty ⇄ Physics" slider. Whether matter is drawn as a resolved surface or
        /// as particles is not a preference — it is a question about the matter, and this is the measured
        /// answer. An intact body has a surface; a disrupted one does not, and pretending otherwise is
        /// what made the surface appear to be swallowed by the disk and peek out of it.
        ///
        /// FLAGGED: 1.2× is a coherence radius, not a physical boundary — the honest refinement is a
        /// self-bound clump test (`accretion`), which already exists and costs more per frame.

        /// This body's particles, if the engine has resolved any. SELECTION ONLY — every decision about
        /// what they mean belongs to `accretion`, so that a planet and a raindrop are judged by one rule.
        fn body_particles(&self, prov: u32) -> (Vec<glam::DVec3>, Vec<f64>) {
            self.sph_snapshot
                .iter()
                .filter(|p| p.prov == prov)
                .map(|p| {
                    (
                        glam::DVec3::new(p.pos[0] as f64, p.pos[1] as f64, p.pos[2] as f64),
                        p.mass as f64,
                    )
                })
                .unzip()
        }

        /// Mass, centre of mass and mean velocity of each impact body, straight from the live particle
        /// field: (target, impactor). `None` when the impact is not running.
        ///
        /// **This exists because the HUD was reading `bodies[2]` throughout the impact** — an N-body slot
        /// holding the default Moon, which nothing updates while the SPH field IS the matter. Distance,
        /// speed, perigee and day length were all quoting a body that was not in the scene: a frozen
        /// "384,400 km · 1.02 km/s" for the entire run. Anything the HUD says about the impact must be
        /// measured from the particles.
        fn sph_body_state(&self) -> Option<[(f64, glam::DVec3, glam::DVec3); 2]> {
            if !self.sph_active || self.sph_snapshot.is_empty() {
                return None;
            }
            let mut acc = [(0.0f64, glam::DVec3::ZERO, glam::DVec3::ZERO); 2];
            for p in &self.sph_snapshot {
                let i = (p.prov != 0) as usize;
                let m = p.mass as f64;
                acc[i].0 += m;
                acc[i].1 += glam::DVec3::new(p.pos[0] as f64, p.pos[1] as f64, p.pos[2] as f64) * m;
                acc[i].2 += glam::DVec3::new(p.vel[0] as f64, p.vel[1] as f64, p.vel[2] as f64) * m;
            }
            (acc[0].0 > 0.0 && acc[1].0 > 0.0)
                .then(|| [0, 1].map(|i| (acc[i].0, acc[i].1 / acc[i].0, acc[i].2 / acc[i].0)))
        }

        /// The TARGET's spin period (s) measured from the particle field: its own angular momentum about
        /// its own centre, over its measured moment of inertia. This is the honest "Earth day" during and
        /// after the impact — the quantity the scene exists to let EMERGE, rather than the modern 23.9 h
        /// the HUD was printing from an untouched N-body slot.
        /// The index of the body the scene declared as its PLANET, found by ROLE — not the hardcoded
        /// `bodies[1]=Earth` (docs/58 brick 3). The engine reads the roles the scene declared; a scene that
        /// ordered its bodies differently, or has several planets, is no longer wrong. Falls back to 1 for
        /// the default/birth setup whose `body_meta` is not yet populated (Sun at 0, the planet at 1).
        fn planet_idx(&self) -> usize {
            self.body_meta
                .iter()
                .position(|m| matches!(m.role, BodyRole::Planet))
                .unwrap_or(1)
        }

        /// The planet's moment of inertia (kg·m²), EMERGENT from its matter (docs/58) — the actual layered
        /// mass distribution, not the uniform-sphere ⅖mr² with a hardcoded Earth radius. Falls back to the
        /// uniform form only where a scene has no per-body matter yet (the default/birth setup, whose spin
        /// is zero), so a declared day length is read back with the SAME inertia it was set with.
        fn spin_inertia(&self) -> f64 {
            let p = self.planet_idx();
            self.body_meta
                .get(p)
                .and_then(|m| m.matter.as_ref())
                .map(|b| b.moment_of_inertia())
                .unwrap_or_else(|| {
                    crate::tides::moment_of_inertia(self.bodies[p].mass, earth_radius_m())
                })
        }

        fn sph_target_spin_period_s(&self) -> Option<f64> {
            let [(m_t, c, v_c), _] = self.sph_body_state()?;
            let _ = m_t;
            let (mut l, mut inertia) = (glam::DVec3::ZERO, 0.0f64);
            for p in self.sph_snapshot.iter().filter(|p| p.prov == 0) {
                let m = p.mass as f64;
                let r = glam::DVec3::new(p.pos[0] as f64, p.pos[1] as f64, p.pos[2] as f64) - c;
                let v = glam::DVec3::new(p.vel[0] as f64, p.vel[1] as f64, p.vel[2] as f64) - v_c;
                l += r.cross(v) * m;
            }
            let axis = l.try_normalize()?;
            // Moment of inertia about the MEASURED spin axis, not an assumed sphere.
            for p in self.sph_snapshot.iter().filter(|p| p.prov == 0) {
                let r = glam::DVec3::new(p.pos[0] as f64, p.pos[1] as f64, p.pos[2] as f64) - c;
                inertia += p.mass as f64 * (r - axis * r.dot(axis)).length_squared();
            }
            let omega = l.length() / inertia.max(1e-9);
            (omega > 1e-12).then(|| std::f64::consts::TAU / omega)
        }

        /// Start the GPU deformable-Earth giant impact (docs/33 stage 4c.4): build + relax two differentiated
        /// EOS bodies on the CPU, place them on the oblique giant-impact geometry, and hand the per-frame
        /// dynamics to the GPU SPH stepper (the verified `sph_step.wgsl` kernels — same physics as the offline
        /// `tools/impact-run`). The scene then renders the live particle field instead of the rigid-Earth
        /// debris model. Call from JS on the `OrbitDemo` handle, like `drop_moon()`.
        /// Declare the giant impact's initial conditions from a world file (`docs/51`). Call BEFORE
        /// `start_gpu_impact`. Without it the engine uses `ImpactDef::default()`, which reproduces the
        /// constants this replaced exactly — so an un-migrated caller is unchanged.
        pub fn load_impact_world(&mut self, world_json: &str) -> Result<(), JsValue> {
            let w = crate::terra::world_def::World::parse(world_json)
                .map_err(|e| JsValue::from_str(&e))?;
            self.impact_def = w.impact.unwrap_or_default();
            Ok(())
        }

        /// docs/59 - arm the declared site: load a `"ground"` world (the SAME file the ground
        /// scene runs) and derive the trigger's spec from it and the one shared body. Until this
        /// is called no site exists and the trigger never fires.
        ///
        /// A DECLARED site then PRE-RESOLVES right here, at load, before any event exists
        /// (docs/59 "The hand-down, made concrete", decision 1): no code hands off state
        /// mid-shock, so refinement happens ahead of where the shock will arrive, and a site
        /// that wants to witness an event exists before it. The descent trigger stays armed as
        /// the general path - and the only path when this pre-resolve refuses (a mid-event
        /// load refuses with the measured speeds, exactly like a mid-event descent).
        pub fn load_site_world(&mut self, world_json: &str) -> Result<(), JsValue> {
            let w = crate::terra::world_def::World::parse(world_json)
                .map_err(|e| JsValue::from_str(&e))?;
            let spec =
                crate::site::SiteSpec::from_ground_world(&w).map_err(|e| JsValue::from_str(&e))?;
            self.site_trigger = crate::site::SiteTrigger::new();
            self.site = None;
            self.site_dyn = None;
            self.site_buf = None;
            self.site_refused = false;
            self.site_window.reset();
            self.site_sampled_gen = self.sph_snapshot_gen;
            self.pi_prediction = None;
            self.pi_line.clear();
            // The hand-down at load: the definition answers when no live field exists; a live
            // field is sampled through the one law (quiescent samples, mid-event refuses).
            let live = self.sph_active
                && matches!(self.sph_phase, SphPhase::Dynamics)
                && !self.sph_snapshot.is_empty();
            let hand = if live {
                let site_dir = crate::geo::dir_from_lat_lon(spec.lat_deg, spec.lon_deg);
                let r_p = spec.body_radius_m;
                match crate::site::sample_hand_down(&self.sph_snapshot, site_dir * r_p, spec.g_ms2)
                {
                    Ok(h) => Some(h),
                    Err(r) => {
                        self.site_status = format!(
                            "site armed at ({:.0}, {:.0}); pre-resolve refused: {r}",
                            spec.lat_deg, spec.lon_deg
                        );
                        self.site_spec = Some(spec);
                        return Ok(());
                    }
                }
            } else {
                Some(crate::site::HandDown::Declared)
            };
            match crate::site::materialize_site(&spec, &hand.expect("set above"), &self.mats) {
                Ok(site) => {
                    self.site_trigger
                        .confirm(crate::site::SiteCrossing::Materialize);
                    self.site_gauge.reset();
                    self.site_status = format!(
                        "{} · pre-resolved at load, before any event",
                        site_audit_line(&site)
                    );
                    // The released site ENTERS DYNAMICS (docs/59); the release gate refusing
                    // keeps the patch static, standing and stated.
                    self.site_dyn = match crate::site::SiteDynamics::new(&site, &spec, &self.mats) {
                        Ok(d) => Some(d),
                        Err(r) => {
                            self.site_status
                                .push_str(&format!(" · dynamics gated: {r}"));
                            None
                        }
                    };
                    self.site = Some(site);
                }
                Err(r) => {
                    self.site_status = format!(
                        "site armed at ({:.0}, {:.0}); pre-resolve refused: {r}",
                        spec.lat_deg, spec.lon_deg
                    );
                }
            }
            self.site_spec = Some(spec);
            Ok(())
        }

        /// The site's honest HUD line: the standing state (armed / materialized with its audit /
        /// refused with the reason / folded with the fold audit) plus the live camera-vs-threshold
        /// numbers the trigger is watching. Empty when no site is armed.
        pub fn site_status(&self) -> String {
            if self.site_spec.is_none() {
                return String::new();
            }
            let (d, at) = (self.site_dist_m, self.site_resolve_at_m);
            let mut s = format!(
                "{} · camera {:.0} km / threshold {:.0} km",
                self.site_status,
                d / 1.0e3,
                at / 1.0e3
            );
            // The event window's book and the pi-gate readout ride the same honest line.
            if self.site_window.is_open() {
                s.push_str(" · ");
                s.push_str(&self.site_window.hud_line());
            }
            // The dynamics readout: the ball's verdict word, the classify fate mix, the
            // boundary's delivered energy and the site clock.
            if let Some(d) = &self.site_dyn {
                s.push_str(" · ");
                s.push_str(&d.hud_line(&self.mats));
            }
            if !self.pi_line.is_empty() {
                s.push_str(" · ");
                s.push_str(&self.pi_line);
            }
            s
        }

        // ----------------------------------------------------------------------------------
        // The out-and-back demo arc (crate::arc): one continuous camera path from the manual
        // celestial rig down to standing over the declared site and back, with sim-time
        // compression tied to camera distance. A CAMERA/TIME driver only, it moves the eye
        // and the observable clock, never any matter; the site trigger fires along the way
        // exactly as it does under a manual camera, in both directions.
        // ----------------------------------------------------------------------------------

        /// Whether this world declares the arc (its pacing lives in the world file) AND arms a
        /// site for it to open on. No declaration, no control.
        pub fn arc_available(&self) -> bool {
            self.arc_octave_s.is_some() && self.site_spec.is_some()
        }

        pub fn arc_active(&self) -> bool {
            self.arc.is_some()
        }

        /// The arc control's label, the ENGINE names the phase, so the button cannot disagree
        /// with what the camera is actually doing.
        pub fn arc_label(&self) -> String {
            match self.arc.as_ref().map(|a| a.phase) {
                None if self.arc_available() => "▶ glide to the ball".to_string(),
                None => String::new(),
                Some(ArcPhase::GlideDown) => "descending · sim time easing to real".to_string(),
                Some(ArcPhase::HoldLow) => "▶ pull out (sim time will compress)".to_string(),
                Some(ArcPhase::GlideUp) => "pulling out · sim time compressing".to_string(),
                Some(ArcPhase::HoldHigh) => "▶ descend to the site".to_string(),
            }
        }

        /// The arc camera's current distance to the site (m); 0 while inactive. For the HUD and
        /// the verification rig.
        pub fn arc_distance_m(&self) -> f64 {
            self.arc.as_ref().map_or(0.0, |a| a.d_m)
        }

        /// The manual rig's pose, `[yaw, pitch, zoom]`, the host resyncs its camera state from
        /// this after `arc_stop`, so releasing the arc does not fight a stale local copy.
        pub fn camera_state(&self) -> Vec<f32> {
            vec![self.camera.yaw, self.camera.pitch, self.camera.zoom]
        }

        /// One press advances the choreography: from idle, take over the camera and glide down
        /// to the site (opening framing); from the low hold, pull out; from the high hold,
        /// descend home. Presses during a glide do nothing, the glide finishes first.
        pub fn arc_press(&mut self) {
            if self.arc.is_none() {
                let Some(octave_s) = self.arc_octave_s else {
                    return;
                };
                let Some(spec) = self.site_spec.as_ref() else {
                    return;
                };
                let Some(q) = spec.finest_child_extent_m(&self.mats) else {
                    return;
                };
                let theta = crate::resolution::ResolutionController::default().angular_resolution;
                let threshold =
                    crate::site::view_resolution_distance(spec.declared_coarse_extent_m(), theta);
                let span = crate::arc::ArcSpan::derive(
                    q,
                    theta,
                    self.camera.base_distance as f64 / display_scale(),
                    threshold,
                    self.arc_declared_scale,
                    octave_s,
                );
                // Take over exactly where the manual camera stands: the leg's start direction
                // and distance ARE the current eye, and the manual aim fades into the arc's
                // over the first octave, a glide, never a cut.
                let earth_c = self.bodies[self.planet_idx()].pos;
                let r_anchor = self.site_anchor_radius_m();
                let eye_w = self.manual_eye_world();
                let v0 = (eye_w - earth_c).normalize_or(glam::DVec3::X);
                let d0 = ((eye_w - earth_c).length() - r_anchor).max(span.d_floor_m);
                let focus_w = self.bodies.get(self.focus).map_or(earth_c, |b| b.pos);
                let aim_from_rel = focus_w + self.camera.pan.as_dvec3() / display_scale() - earth_c;
                self.arc_saved_scale = self.time_scale;
                self.arc = Some(ArcDrive {
                    span,
                    phase: ArcPhase::GlideDown,
                    d_m: d0,
                    leg: crate::arc::Leg {
                        from_dir: v0,
                        d_start_m: d0,
                    },
                    aim_from_rel,
                    octaves: 0.0,
                });
                return;
            }
            // A hold advances to the next leg. The new leg sets out from the CURRENT pose
            // direction, so the pose is continuous across the press by construction.
            let earth_c = self.bodies[self.planet_idx()].pos;
            let Some((eye_w, _, _, _)) = self.arc_pose_world(earth_c) else {
                return;
            };
            let v_now = (eye_w - earth_c).normalize_or(glam::DVec3::X);
            let Some(a) = self.arc.as_mut() else { return };
            match a.phase {
                ArcPhase::HoldLow => {
                    a.leg = crate::arc::Leg {
                        from_dir: v_now,
                        d_start_m: a.d_m,
                    };
                    a.phase = ArcPhase::GlideUp;
                }
                ArcPhase::HoldHigh => {
                    a.leg = crate::arc::Leg {
                        from_dir: v_now,
                        d_start_m: a.d_m,
                    };
                    a.phase = ArcPhase::GlideDown;
                }
                ArcPhase::GlideDown | ArcPhase::GlideUp => {}
            }
        }

        /// Release the camera to the manual rig at the nearest pose it can represent: same eye
        /// direction, distance clamped into its envelope. The manual rig has no surface regime
        /// (docs/59's open descent-camera remainder), so releasing near the floor steps out to
        /// its zoom floor, an explicit exit from the choreography, stated, not a cut inside it.
        /// The observable clock returns to the rate the arc found the scene at.
        pub fn arc_stop(&mut self) {
            if self.arc.is_none() {
                return;
            }
            let p = self.planet_idx();
            let earth_c = self.bodies[p].pos;
            if let Some((eye_w, _t, _u, _d)) = self.arc_pose_world(earth_c) {
                let dir = (eye_w - earth_c).normalize_or(glam::DVec3::X).as_vec3();
                self.camera.yaw = dir.x.atan2(dir.z);
                self.camera.pitch = dir.y.clamp(-1.0, 1.0).asin().clamp(-1.5, 1.5);
                let dist_disp = ((eye_w - earth_c).length() * display_scale()) as f32;
                self.camera.zoom = (dist_disp / self.camera.base_distance).clamp(0.05, 6.0);
                self.camera.pan = Vec3::ZERO;
                self.focus = p;
            }
            self.arc = None;
            self.time_scale = self.arc_saved_scale;
        }

        /// The manual rig's eye in WORLD metres, the one construction `view_proj`, the site
        /// trigger and the arc's takeover all share, so they cannot disagree about where the
        /// camera stands.
        fn manual_eye_world(&self) -> glam::DVec3 {
            let focus_w = self
                .bodies
                .get(self.focus)
                .map_or(self.bodies[self.planet_idx()].pos, |b| b.pos);
            let eye_disp = self.camera.eye_dir().as_dvec3()
                * (self.camera.base_distance * self.camera.zoom) as f64
                + self.camera.pan.as_dvec3();
            focus_w + eye_disp / display_scale()
        }

        /// The site's local elevation on the DRAWN planet (m): the raster elevation at the
        /// declared lat/lon under the render's own exaggeration; 0 before the rasters arrive.
        fn site_elev_m(&self) -> f64 {
            let Some(spec) = self.site_spec.as_ref() else {
                return 0.0;
            };
            self.earth_surface
                .as_ref()
                .and_then(|s| {
                    s.elevation.as_ref().map(|r| {
                        r.elevation_m_at(
                            spec.lat_deg,
                            spec.lon_deg,
                            s.elev_range[0],
                            s.elev_range[1],
                        )
                        .max(0.0)
                            * s.relief_exag
                    })
                })
                .unwrap_or(0.0)
        }

        /// The site's radial anchor on the drawn planet: body radius plus the local drawn
        /// elevation, the same anchor the site's particles render on, so the arc's floor
        /// hovers over the site the viewer actually sees.
        fn site_anchor_radius_m(&self) -> f64 {
            let p = self.planet_idx();
            self.body_meta
                .get(p)
                .map_or(earth_radius_m(), |m| m.radius_m)
                + self.site_elev_m()
        }

        /// The arc's camera pose in WORLD metres about the given planet centre (live for the
        /// trigger, render-lagged for the frame, the caller picks the frame it composes in).
        /// STATELESS: a pure function of the arc scalars and the crust's current orientation
        /// through `crate::arc`, which is what makes the path cut-free in both directions.
        /// Returns `(eye, look target, view up, distance-to-site)`.
        fn arc_pose_world(
            &self,
            earth_c: glam::DVec3,
        ) -> Option<(glam::DVec3, glam::DVec3, glam::DVec3, f64)> {
            let a = self.arc.as_ref()?;
            let spec = self.site_spec.as_ref()?;
            let spin_axis = self.spin_l.try_normalize().unwrap_or(glam::DVec3::Z);
            let spin_rot = glam::DQuat::from_axis_angle(
                spin_axis,
                self.spin_angle % (2.0 * std::f64::consts::PI),
            );
            let (up_b, north_b, _east) = crate::geo::tangent_frame(spec.lat_deg, spec.lon_deg);
            let (u_crust, north) = (spin_rot * up_b, spin_rot * north_b);
            let r_anchor = self.site_anchor_radius_m();
            let spin_rate = self.spin_l.length() / self.spin_inertia();
            let v = match a.phase {
                ArcPhase::GlideDown | ArcPhase::HoldLow => crate::arc::descend_dir(
                    &a.span, &a.leg, a.d_m, u_crust, spin_axis, spin_rate, r_anchor,
                ),
                ArcPhase::GlideUp | ArcPhase::HoldHigh => {
                    crate::arc::ascend_dir(&a.span, &a.leg, a.d_m, u_crust)
                }
            };
            let eye_w = earth_c + crate::arc::eye(v, r_anchor, a.d_m);
            let mut target_rel = crate::arc::look_target(&a.span, a.d_m, u_crust * r_anchor);
            if a.octaves < 1.0 {
                // The takeover blend (one octave): manual aim → the arc's own target.
                target_rel = a.aim_from_rel.lerp(target_rel, a.octaves.clamp(0.0, 1.0));
            }
            let up = crate::arc::view_up(&a.span, a.d_m, north, glam::DVec3::Y);
            Some((eye_w, earth_c + target_rel, up, a.d_m))
        }

        /// Advance the arc by real time: the glide moves the one scalar, the pacing law sets
        /// the observable clock (every frame while active, the arc owns time until released),
        /// and a finished glide parks in the next hold. Camera/time state only.
        fn arc_tick(&mut self, real_dt: f64) {
            let Some(a) = self.arc.as_mut() else { return };
            match a.phase {
                ArcPhase::GlideDown => {
                    a.d_m = a.span.glide(a.d_m, real_dt, true);
                    a.octaves += real_dt / a.span.octave_s;
                    if a.d_m <= a.span.d_floor_m {
                        a.phase = ArcPhase::HoldLow;
                    }
                }
                ArcPhase::GlideUp => {
                    a.d_m = a.span.glide(a.d_m, real_dt, false);
                    a.octaves += real_dt / a.span.octave_s;
                    if a.d_m >= a.span.d_top_m {
                        a.phase = ArcPhase::HoldHigh;
                    }
                }
                ArcPhase::HoldLow | ArcPhase::HoldHigh => {}
            }
            self.time_scale = a.span.time_scale(a.d_m);
        }

        /// docs/59 - the per-frame site check: the camera's mirror of the moon-drop's
        /// resolution-distance crossing (`live_resolution_crossing`), so the engine has ONE
        /// materialization pattern. Derives the view-necessity threshold from the coarse quantum
        /// (measured from the live field when one exists, the declared celestial statement
        /// otherwise) and the docs/49 angular budget; executes whatever crossing the trigger
        /// demands; keeps the refusals and the audit on the HUD.
        fn update_site(&mut self, dt: f64) {
            let Some(spec) = self.site_spec.as_ref() else {
                return;
            };
            let p = self.planet_idx();
            let r_p = self
                .body_meta
                .get(p)
                .map_or(earth_radius_m(), |m| m.radius_m);
            // The site rides the rotating crust, exactly like the shell grains and the crater.
            let spin_axis = self.spin_l.try_normalize().unwrap_or(glam::DVec3::Z);
            let spin_rot = glam::DQuat::from_axis_angle(
                spin_axis,
                self.spin_angle % (2.0 * std::f64::consts::PI),
            );
            let site_dir = spin_rot * crate::geo::dir_from_lat_lon(spec.lat_deg, spec.lon_deg);
            let site_w = self.bodies[p].pos + site_dir * r_p;
            // The camera eye in world metres: the arc's pose while the arc drives, the manual
            // rig's otherwise (ONE construction each, shared with the render path).
            let eye_w = self
                .arc_pose_world(self.bodies[p].pos)
                .map(|(e, _, _, _)| e)
                .unwrap_or_else(|| self.manual_eye_world());
            let dist = (eye_w - site_w).length();
            // The coarse quantum this site is currently represented at.
            let live = self.sph_active
                && matches!(self.sph_phase, SphPhase::Dynamics)
                && !self.sph_snapshot.is_empty();
            let extent = if live {
                crate::site::measured_coarse_extent_m(&self.sph_snapshot)
            } else {
                spec.declared_coarse_extent_m()
            };
            let theta = crate::resolution::ResolutionController::default().angular_resolution;
            let resolve_at = crate::site::view_resolution_distance(extent, theta);
            self.site_dist_m = dist;
            self.site_resolve_at_m = resolve_at;

            if let Some(site) = self.site.as_mut() {
                // docs/59 decision 2 - the mid-event boundary hand-down: while a live event
                // runs, the guard band re-samples the coarse field once per COARSE step (each
                // new readback), so the guards ARE the coarse field at the boundary and the
                // impact's energy arrives at the site as real boundary state, booked by the
                // event window. Ownership stays single: guards mirror state, never matter.
                // (The tangent frame co-rotates with the crust while the coarse field does
                // not spin; the omega-cross-r difference, under ~0.5 km/s, is sub-resolution
                // against the coarse quantum's own quiescent speed of several km/s.)
                if live && self.site_sampled_gen != self.sph_snapshot_gen {
                    self.site_sampled_gen = self.sph_snapshot_gen;
                    let (up, north, east) = crate::geo::tangent_frame(spec.lat_deg, spec.lon_deg);
                    let frame = crate::site::SiteFrame {
                        origin_rel_m: site_dir * r_p,
                        east: spin_rot * east,
                        up: spin_rot * up,
                        north: spin_rot * north,
                    };
                    // The window's previous book is the baseline this coarse step's ARRIVAL is
                    // measured against; the first book of an event is the baseline itself.
                    let prev = self
                        .site_window
                        .is_open()
                        .then(|| self.site_window.last_state());
                    let state = crate::site::resample_guards(site, &self.sph_snapshot, &frame);
                    self.site_window.book(state);
                    // The arrival drives the site's dynamics through the one door (docs/59):
                    // the guard band's step-to-step delta, delivered per aggregate by
                    // Aggregate::deposit_impact - the ground scene's own operator.
                    if let (Some(prev), Some(d)) = (prev, self.site_dyn.as_mut()) {
                        d.deliver_boundary(&prev, &state, &self.mats);
                    }
                    // The pi-scaling cross-check (docs/59): once contact froze the impact
                    // direction and the measured-state prediction, read the crater off the
                    // coarse field at the field's own quantum and gate it - or carry the
                    // stated refusal when the quantum cannot hold a verdict.
                    if let (Some(dir), Some((rim_pred, speed))) =
                        (self.gpu_impact_site, self.pi_prediction)
                    {
                        self.pi_line = match crate::refine::measure_crater_rim(
                            &self.sph_snapshot,
                            dir,
                            r_p,
                            extent,
                        ) {
                            Ok(m) => format!(
                                "pi gate ({}): rim {:.0} km measured at the {:.0} km quantum \
                                 vs {:.0} km predicted from the {:.1} km/s contact: {}",
                                crate::refine::HARD_ROCK.name,
                                m.rim_radius_m / 1.0e3,
                                extent / 1.0e3,
                                rim_pred / 1.0e3,
                                speed / 1.0e3,
                                crate::refine::pi_scaling_gate(m.rim_radius_m, rim_pred, r_p)
                            ),
                            Err(r) => {
                                format!("pi gate ({}): {r}", crate::refine::HARD_ROCK.name)
                            }
                        };
                    }
                }
                // The site STEPS: its parcels evolve under the existing laws each frame, on the
                // site's own real-second clock (a compute statement the HUD quotes; verdicts
                // are deposit-driven and land at the coarse step regardless).
                if let (Some(site), Some(d)) = (self.site.as_mut(), self.site_dyn.as_mut()) {
                    d.step(site, dt, &self.mats);
                }
                let site = self.site.as_ref().expect("checked above");
                // Feed the docs/61 gauge the site's own peak speed (the boundary now carries
                // the field's speeds mid-event, so a hot site honestly refuses to fold; the
                // gauge is the law, not a shortcut past it).
                self.site_gauge.observe(
                    crate::site::site_peak_speed(site),
                    spec.g_ms2 as f32,
                    dt as f32,
                );
                // The standing contamination check while a live celestial field exists: a coarse
                // particle penetrating the fine site invalidates it, and the screen says so.
                if live {
                    let fine_mass = site.particles[site.fine_start..]
                        .iter()
                        .map(|q| q.mass)
                        .fold(f32::INFINITY, f32::min);
                    let region = crate::refine::Region {
                        center: (site_dir * r_p).as_vec3(),
                        radius: site.extent_m as f32,
                    };
                    if let Err(r) =
                        crate::refine::contamination_check(&self.sph_snapshot, &region, fine_mass)
                    {
                        self.site_status = format!("SITE INVALID: {r}");
                        return;
                    }
                }
            }

            match self.site_trigger.observe(dist, resolve_at) {
                Some(crate::site::SiteCrossing::Materialize) => {
                    if self.site_refused {
                        return; // the standing refusal is on the HUD; re-arms on ascent
                    }
                    // The smallest honest hand-down: sample a quiescent live field, refuse a
                    // mid-event one (a cheap check, retried every frame so the demand stands),
                    // or take the definition when no field exists.
                    let hand = if live {
                        match crate::site::sample_hand_down(
                            &self.sph_snapshot,
                            site_dir * r_p,
                            spec.g_ms2,
                        ) {
                            Ok(h) => h,
                            Err(r) => {
                                self.site_status = format!("{r}");
                                return;
                            }
                        }
                    } else {
                        crate::site::HandDown::Declared
                    };
                    match crate::site::materialize_site(spec, &hand, &self.mats) {
                        Ok(site) => {
                            self.site_trigger
                                .confirm(crate::site::SiteCrossing::Materialize);
                            self.site_gauge.reset();
                            self.site_status = site_audit_line(&site);
                            // Released -> the site enters dynamics; gated -> static, stated.
                            self.site_dyn =
                                match crate::site::SiteDynamics::new(&site, spec, &self.mats) {
                                    Ok(d) => Some(d),
                                    Err(r) => {
                                        self.site_status
                                            .push_str(&format!(" · dynamics gated: {r}"));
                                        None
                                    }
                                };
                            self.site = Some(site);
                            self.site_buf = None; // sized on first draw
                        }
                        Err(r) => {
                            // A build-level refusal is deterministic at this descent: latch it
                            // (the demand stands, stated) instead of re-refusing every frame.
                            self.site_refused = true;
                            self.site_status = format!("{r}");
                        }
                    }
                }
                Some(crate::site::SiteCrossing::Deresolve) => {
                    let Some(site) = self.site.as_ref() else {
                        return;
                    };
                    match crate::site::fold_site(site, &self.site_gauge, spec.g_ms2 as f32) {
                        Ok(rep) => {
                            self.site_trigger
                                .confirm(crate::site::SiteCrossing::Deresolve);
                            self.site = None;
                            self.site_dyn = None;
                            self.site_buf = None;
                            self.site_status = format!(
                                "site folded to the summary: {} particles, {:.4e} kg returned \
                                 (drift {:+.1e} kg)",
                                rep.folded, rep.audit.mass, rep.mass_drift_kg
                            );
                        }
                        Err(r) => {
                            // Not settled: it honestly stays resolved; the demand stands.
                            self.site_status = format!("{r}");
                        }
                    }
                }
                None => {
                    // Ascended past the threshold un-materialized: the next descent retries.
                    if !self.site_trigger.is_resolved() {
                        self.site_refused = false;
                    }
                }
            }
        }

        /// Set up the GPU SPH relaxation for a collision of the given bodies (docs/58 #7 — the ONE engine).
        /// Each is particalized from its MATTER (real mass, per-material EOS from the catalogue) and relaxed
        /// PROMOTE a settled clump out of the particle set into a layered body (docs/58, docs/44).
        ///
        /// This is the tier above the shader's pairwise merge: merging coarsens redundant particles, and a
        /// blob that has fully coalesced and gone quiet stops being particles at all. Robin: *"a planet is a
        /// promoted particle with more properties/analysis"* — so the promoted record is docs/58's generic
        /// body, `{matter, pos, vel, ang_mom}`, and its matter is SAMPLED from the very particles that made
        /// it, never declared.
        ///
        /// Gated on the same quiescence the merge uses: promoting mid-shock would freeze matter that is
        /// still being excavated. Only clumps that `accretes()` (self-bound AND outside Roche) qualify, so
        /// the central remnant and any tidally-shredding debris are both excluded by construction.
        ///
        /// Returns `true` if the particle field was rewritten — the caller must not step that frame, since
        /// `upload` replaces the field from a read-back one frame old.
        fn promote_settled_bodies(&mut self) -> bool {
            use glam::DVec3;
            if self.sph_snapshot.len() < 8 || self.sph_sim_t <= SPH_SHOCK_WINDOW_S {
                return false;
            }
            if self.sph_promoted.len() >= crate::gpu_sph::MAX_EXT_BODIES {
                return false;
            }
            let snap = std::mem::take(&mut self.sph_snapshot);
            let Some(view) = crate::gpu_sph::DiskView::of(&snap) else {
                self.sph_snapshot = snap;
                return false;
            };
            // Two members is the minimum that can express a radial profile at all. It is NOT the real
            // gate: a COUNT gate is self-defeating here, because merging systematically reduces the member
            // count, so it becomes unsatisfiable exactly when coalescence succeeds (Robin caught this —
            // the same shape of mistake as writing the binding energy as an O(k²) sum that explodes when
            // clumps unite). The real gate is MASS, below.
            let clumps = view.moonlets(2);
            let names = crate::gpu_sph::eos_material_names(&self.sph_eos, &self.mats);
            // A clump is promoted when its own gravity has overcome its material strength — the physical
            // boundary between a rock and a BODY (`accretion::rounding_mass`). Below it the thing has no
            // hydrostatic interior to describe with layers and the particle tier is its right home.
            let strength_of = |c: &crate::accretion::Clump| -> f64 {
                let mut wsum = 0.0f64;
                let mut msum = 0.0f64;
                for &k in &c.members {
                    let p = &snap[view.idx[k]];
                    let m = p.mass as f64;
                    let sig = names
                        .get(p.mat as usize)
                        .and_then(|n| self.mats.iter().find(|mm| &mm.id == n))
                        .map(|mm| mm.fracture_strength as f64)
                        .unwrap_or(1.0e8);
                    wsum += m * sig;
                    msum += m;
                }
                if msum > 0.0 {
                    wsum / msum
                } else {
                    1.0e8
                }
            };
            let Some(c) = clumps
                .into_iter()
                .filter(|c| c.mass >= crate::accretion::rounding_mass(strength_of(c), c.rho))
                .max_by(|a, b| a.mass.partial_cmp(&b.mass).unwrap())
            else {
                self.sph_snapshot = snap;
                return false;
            };

            // Sample the clump's own matter — the layering the sim produced, read rather than declared.
            let idx: Vec<usize> = c.members.iter().map(|&k| view.idx[k]).collect();
            let (mut pos, mut mass, mut rho, mut mat, mut temp) =
                (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for &i in &idx {
                let p = &snap[i];
                pos.push(DVec3::new(
                    p.pos[0] as f64,
                    p.pos[1] as f64,
                    p.pos[2] as f64,
                ));
                mass.push(p.mass as f64);
                rho.push(p.rho.max(1.0) as f64);
                mat.push(p.mat as usize);
                // T from the particle's OWN specific internal energy and its material's heat capacity.
                let sh = names
                    .get(p.mat as usize)
                    .and_then(|n| self.mats.iter().find(|m| &m.id == n))
                    .and_then(|m| m.specific_heat())
                    .unwrap_or(840.0);
                temp.push((p.u as f64 / sh.max(1.0)).max(0.0));
            }
            let layers =
                crate::accretion::sample_layers(&pos, &mass, &rho, &mat, &names, &temp, 12);
            if layers.is_empty() {
                self.sph_snapshot = snap;
                return false;
            }
            let matter = crate::planet::LayeredBody::from_layers(layers);
            let body = crate::accretion::Body {
                pos: c.com_pos,
                vel: c.com_vel,
                mass: c.mass,
                rho: c.rho,
                radius: c.radius,
                ang_mom: c.ang_mom,
                thermal_j: c.thermal_ke,
            };
            log::info!(
                "promote: {} particles -> a body of {:.3e} kg in {} layer(s) [{}]",
                idx.len(),
                body.mass,
                matter.layers.len(),
                matter
                    .layers
                    .iter()
                    .map(|l| l.material.as_str())
                    .collect::<Vec<_>>()
                    .join(" / ")
            );
            self.sph_promoted.push(PromotedBody { body, matter });

            // The particles it was made of leave the field; the body carries their mass, momentum and spin.
            let consumed: std::collections::HashSet<usize> = idx.into_iter().collect();
            let kept: Vec<crate::gpu_sph::SphParticle> = snap
                .iter()
                .enumerate()
                .filter(|(i, _)| !consumed.contains(i))
                .map(|(_, p)| *p)
                .collect();
            if kept.is_empty() {
                self.sph_snapshot = snap;
                self.sph_promoted.pop();
                return false;
            }
            let ext: Vec<(DVec3, f64)> = self
                .sph_promoted
                .iter()
                .map(|p| (p.body.pos, p.body.mass))
                .collect();
            let soft = self.sph_soft as f32;
            let dt = self.sph_dt;
            let budget = self.sph_merge_budget;
            if let Some(sph) = self.gpu_sph.as_mut() {
                sph.upload(&self.queue, &kept, &self.sph_eos, soft);
                sph.set_dt(&self.queue, dt, 1.0);
                sph.set_av(&self.queue, 1.0, 2.0);
                sph.set_merge_budget(&self.queue, budget);
                // THIS is what makes `ext_mass` load-bearing: without it the promoted body's mass would
                // simply stop acting on everything left behind, and a change of representation would have
                // changed what is true (Law IV).
                sph.set_external_masses(&self.queue, &ext);
                sph.begin_readback(&self.device, &self.queue);
            }
            true
        }

        /// Advance the PROMOTED bodies. The shader no longer integrates them — they left the particle set —
        /// but they are still matter in the same field, so they must feel the particles and each other, or a
        /// promoted moon would hang frozen while the disk moved around it.
        ///
        /// FLAGGED (Law V): kick-then-drift rather than the KDK the particles use, since the force is
        /// evaluated once per frame here. It is symplectic, so it does not secularly gain energy, and it
        /// converges to the particles' KDK as dt falls; the resolved form is simply evaluating the force
        /// twice per step, as `encode_kdk` does.
        fn step_promoted_bodies(&mut self, dt: f64) {
            use glam::DVec3;
            if self.sph_promoted.is_empty() || dt <= 0.0 {
                return;
            }
            let g = crate::orbit::G;
            let s = self.sph_soft.max(1.0);
            let s2 = s * s;
            let n = self.sph_promoted.len();
            let mut acc = vec![DVec3::ZERO; n];
            for i in 0..n {
                let b = self.sph_promoted[i].body;
                let mut a = DVec3::ZERO;
                for pt in &self.sph_snapshot {
                    let d =
                        DVec3::new(pt.pos[0] as f64, pt.pos[1] as f64, pt.pos[2] as f64) - b.pos;
                    let r2 = d.length_squared() + s2;
                    a += d * (g * pt.mass as f64 / (r2 * r2.sqrt()));
                }
                for (j, o) in self.sph_promoted.iter().enumerate() {
                    if i == j {
                        continue;
                    }
                    let d = o.body.pos - b.pos;
                    let r2 = d.length_squared() + s2;
                    a += d * (g * o.body.mass / (r2 * r2.sqrt()));
                }
                acc[i] = a;
            }
            for (p, a) in self.sph_promoted.iter_mut().zip(acc) {
                p.body.vel += a * dt; // kick
                p.body.pos += p.body.vel * dt; // drift
            }
            // Keep the shader's copy of where they are in step with where they actually are.
            let ext: Vec<(DVec3, f64)> = self
                .sph_promoted
                .iter()
                .map(|p| (p.body.pos, p.body.mass))
                .collect();
            if let Some(sph) = self.gpu_sph.as_mut() {
                sph.set_external_masses(&self.queue, &ext);
            }
        }

        /// far apart; the material EOS table is kept (`sph_eos`) for the assemble + dynamics uploads. `live`
        /// selects the assembly geometry when the relax completes — the LIVE N-body trajectory (a moon-drop)
        /// or the declared canonical giant impact (birth). Shared by `start_gpu_impact` and `drop_moon`.
        fn begin_sph_relax(
            &mut self,
            bodies: &[(&crate::planet::LayeredBody, usize)],
            separation: f64,
        ) {
            let (particles, eos, softening, relax_dt) =
                crate::gpu_sph::build_far_apart_n(bodies, separation);
            self.sph_eos = eos;
            self.sph_soft = softening as f64;
            let cap = particles.len() as u32;
            let mut sph = crate::gpu_sph::GpuSph::new(&self.device, cap);
            sph.upload(&self.queue, &particles, &self.sph_eos, softening);
            sph.set_dt(&self.queue, relax_dt, 0.94); // damped relaxation toward hydrostatic equilibrium
            sph.set_av(&self.queue, 0.0, 0.0); // no artificial viscosity during relax (matches the CPU relax)
            self.gpu_sph = Some(sph);
            self.sph_dt = relax_dt;
            self.sph_active = true;
            self.sph_snapshot.clear();
            self.sph_phase = SphPhase::Relaxing(0);
            self.gpu_impact_site = None; // no crater until contact (docs/42 Phase 2)
            self.gpu_crater_frac = 0.0;
            self.gpu_crater_depth_frac = 0.0;
            self.gpu_crater_r_frac = 0.0;
            self.site_window.reset(); // a new event opens its own boundary window (docs/59)
            self.site_sampled_gen = self.sph_snapshot_gen;
            self.pi_prediction = None;
            self.pi_line.clear();
            self.sph_substeps = 6; // start conservative; the frame-budget controller adapts up (docs/42)
        }

        /// Begin a resolution-on-demand CAP relaxation (docs/39): the target's `cap` + the impactor(s), relaxed
        /// SEATED on the bulk (Gauss gravity + non-injecting floor at `r_core`). The cap settles to hydrostatic
        /// on the floor BEFORE the impact — an un-relaxed cap over-ejects (the 3a lesson). Mirrors
        /// `begin_sph_relax` but with the bulk configured and the pre-built cap-relax field.
        fn begin_cap_relax(
            &mut self,
            cap: &crate::hydrostatic::HydroBody,
            impactors: &[(&crate::planet::LayeredBody, usize)],
            separation: f64,
            r_core: f64,
            bulk_mass: f64,
        ) {
            let (particles, eos, softening, relax_dt) =
                crate::gpu_sph::build_cap_relax(cap, impactors, separation);
            self.sph_eos = eos;
            self.sph_soft = softening as f64;
            let n = particles.len() as u32;
            let mut sph = crate::gpu_sph::GpuSph::new(&self.device, n);
            sph.upload(&self.queue, &particles, &self.sph_eos, softening);
            sph.set_dt(&self.queue, relax_dt, 0.94);
            sph.set_av(&self.queue, 0.0, 0.0);
            // The un-resolved planet bulk the cap relaxes on (docs/39 39b — a bare floor beats a boundary shell).
            sph.set_bulk(
                &self.queue,
                glam::DVec3::ZERO,
                r_core,
                glam::DVec3::ZERO,
                bulk_mass,
            );
            self.gpu_sph = Some(sph);
            self.sph_dt = relax_dt;
            self.sph_active = true;
            self.sph_snapshot.clear();
            self.sph_phase = SphPhase::Relaxing(0);
            self.gpu_impact_site = None;
            self.gpu_crater_frac = 0.0;
            self.gpu_crater_depth_frac = 0.0;
            self.gpu_crater_r_frac = 0.0;
            self.site_window.reset(); // a new event opens its own boundary window (docs/59)
            self.site_sampled_gen = self.sph_snapshot_gen;
            self.pi_prediction = None;
            self.pi_line.clear();
            self.sph_substeps = 6;
        }

        pub fn start_gpu_impact(&mut self) {
            // Particalize the two declared bodies (proto-Earth + Theia) and relax them; equal particle mass
            // across both (the target sets it), so neither body's resolution biases the shared dynamics.
            let t_def = self.impact_def.target.definition();
            let i_def = self.impact_def.impactor.definition();
            let n_target = 2400usize;
            let m_i = t_def.total_mass() / n_target as f64;
            let n_impactor = (i_def.total_mass() / m_i).round().max(50.0) as usize;
            // The proto-Earth's DECLARED spin becomes the target's live spin (spin_l = ω·I about +z), so the
            // ONE assembly path — which reads spin from self.spin_l — flings the rotationally-sustained disk
            // (docs/41 spin IOU) with no birth-only branch.
            self.spin_l = glam::DVec3::new(
                0.0,
                0.0,
                self.impact_def.target_spin_rad_s * self.spin_inertia(),
            );
            self.begin_sph_relax(
                &[(&t_def, n_target), (&i_def, n_impactor)],
                self.impact_def.relax_separation,
            );
            self.sph_prov_to_body = vec![1, 2]; // planet at bodies[1], impactor at bodies[2] (placed just below)
            self.sph_cap = None; // birth is a WHOLE-BODY giant impact — resolve both bodies, no bulk
                                 // **Put the two bodies on their approach, AS BODIES.** The scene declares what they are and
                                 // how they meet (which bodies, the approach speed as a multiple of mutual escape, the impact
                                 // parameter); the engine turns that into a trajectory and integrates it. No particle exists
                                 // yet and none should: nothing has happened to either body.
                                 //
                                 // The approach starts well outside `accretion::resolution_distance` so the bodies are visibly
                                 // whole and closing before matter is resolved — that distance is where tides begin to matter,
                                 // and it is the engine's call, not the scene's.
            {
                let t_def = self.impact_def.target.definition();
                let i_def = self.impact_def.impactor.definition();
                let (m_t, r_t) = (t_def.total_mass(), t_def.radius());
                let (m_i, r_i) = (i_def.total_mass(), i_def.radius());
                let contact = r_t + r_i;
                let resolve_at = crate::accretion::resolution_distance(
                    m_t,
                    r_t,
                    m_i,
                    crate::accretion::RESOLVE_TIDAL_FRACTION,
                );
                let d0 = 3.0 * resolve_at; // room to watch two solid worlds converge
                let v_esc = (2.0 * crate::orbit::G * (m_t + m_i) / contact).sqrt();
                // Speed at d0 for a trajectory whose speed at contact is the declared multiple of escape:
                // energy conservation, v² = v_c² − 2GM(1/contact − 1/d0).
                let v_c = self.impact_def.v_esc_multiple * v_esc;
                let mu = crate::orbit::G * (m_t + m_i);
                let v0 = (v_c * v_c - 2.0 * mu * (1.0 / contact - 1.0 / d0))
                    .max(0.0)
                    .sqrt();
                let b = self.impact_def.impact_parameter * r_t;
                let earth = self.bodies[1];
                self.bodies.truncate(2);
                self.bodies.push(crate::orbit::Body {
                    pos: earth.pos + glam::DVec3::new(d0, b, 0.0),
                    vel: earth.vel + glam::DVec3::new(-v0, 0.0, 0.0),
                    mass: m_i,
                });
                self.impactor_radius = r_i;
                self.impactor_mass = m_i;
                self.acc = crate::orbit::accelerations(&self.bodies);
            }
            self.sph_phase = SphPhase::Relaxing(0);
            self.gpu_impact_site = None; // no crater until Theia makes contact (docs/42 Phase 2)
            self.gpu_crater_frac = 0.0;
            self.gpu_crater_depth_frac = 0.0;
            self.gpu_crater_r_frac = 0.0;
            self.site_window.reset(); // a new event opens its own boundary window (docs/59)
            self.site_sampled_gen = self.sph_snapshot_gen;
            self.pi_prediction = None;
            self.pi_line.clear();
            self.sph_substeps = 6; // start conservative; the frame-budget controller adapts up (docs/42)
            self.focus = 1; // centre on Earth (the particle system sits at the display origin)
            self.camera.zoom = 0.4; // frame the impact (the Earth–Moon default zoom shows it as a speck)
        }

        /// Disk-provenance stats of the live GPU SPH impact (docs/33 stage 5), computed from the latest
        /// read-back: orbiting-disk mass (M☾), its Earth %, remnant radius, escaped mass, and the largest
        /// self-bound clump (Moon candidate). `"null"` before the first read-back. JS reads this for the HUD.
        pub fn gpu_disk_stats_json(&self) -> String {
            if !self.sph_active {
                return String::from("null");
            }
            crate::gpu_sph::disk_stats_json(&self.sph_snapshot)
        }

        /// docs/42 escape-check: the largest proto-Moon clump's orbit about the remnant — distance (km), speed
        /// (km/s), whether it is BOUND (specific orbital energy < 0), and semi-major axis (km). Tracks whether
        /// the accreted Moon is receding / unbinding. `"null"` if there's no clump yet.
        pub fn gpu_moon_track_json(&self) -> String {
            if !self.sph_active {
                return String::from("null");
            }
            match crate::gpu_sph::largest_moonlet_orbit(&self.sph_snapshot) {
                Some((r, v, e, a, mass, ecc, theta)) => format!(
                    "{{\"dist_km\":{:.0},\"v_kms\":{:.3},\"bound\":{},\"a_km\":{},\"ecc\":{:.3},\"theta_deg\":{:.0},\"mass_moon\":{:.3}}}",
                    r / 1e3, v / 1e3, e < 0.0,
                    if a.is_finite() { format!("{:.0}", a / 1e3) } else { "\"unbound\"".to_string() },
                    ecc, theta.to_degrees(), mass / moon_mass(),
                ),
                None => String::from("null"),
            }
        }

        /// Energy diagnostic of the live GPU impact (docs/35): kinetic / internal / gravitational-PE / total
        /// (J), from the latest read-back. A steadily rising total = the integrator is injecting energy (the
        /// remnant then puffs apart instead of orbiting). `"null"` before the first read-back.
        pub fn gpu_energy_json(&self) -> String {
            if !self.sph_active || self.sph_snapshot.is_empty() {
                return String::from("null");
            }
            let (ke, ie, pe) = crate::gpu_sph::total_energy(&self.sph_snapshot, self.sph_soft);
            format!(
                "{{\"ke\":{:.4e},\"ie\":{:.4e},\"pe\":{:.4e},\"tot\":{:.4e}}}",
                ke,
                ie,
                pe,
                ke + ie + pe
            )
        }

        /// Advance the PHYSICS by `real_dt` wall-clock seconds. Fixed sim-timestep substeps whose
        /// COUNT (not size) varies with the wall clock — so the physics rate is independent of the
        /// display frame rate (a 30 fps client and a 120 fps client simulate the same world), and the
        /// physics NEVER depends on rendering: the render only samples what this produced, RENDER_LAG_S
        /// later. Under overload the observable clock dilates (we drop backlog) rather than corrupting
        /// the physics with an oversized step — time slows before truth breaks.
        pub fn advance(&mut self, real_dt: f64) {
            let real_dt = real_dt.clamp(0.0, 0.25); // tab-sleep / hiccup guard
                                                    // The demo arc drives camera distance and the observable clock first (a pure
                                                    // camera/time driver), so the site trigger below sees the arc's eye this frame.
            self.arc_tick(real_dt);
            // docs/59 - the declared site's camera trigger runs every frame, whichever machine
            // owns the physics below (the SPH phases early-return out of this function).
            self.update_site(real_dt);
            // docs/42 — ADAPTIVE GPU-load control: keep each frame's encoded work inside a wall-clock budget so
            // the sim can never monopolize the GPU and freeze the tab / OS. `real_dt` is the previous frame's
            // total time; a slow frame shrinks the substep count (multiplicative, down to 1), headroom grows it
            // by one (additive, capped). The heavy direct-sum O(N²) step is exactly what this throttles.
            if self.sph_active {
                if real_dt > 0.060 {
                    self.sph_substeps = (self.sph_substeps * 3 / 4).max(1);
                } else if real_dt < 0.028 {
                    self.sph_substeps = (self.sph_substeps + 1).min(24);
                }
                // DE-RESOLUTION BUDGET (docs/08/44). The substep throttle above is the FIRST response to a
                // frame we cannot afford. Once it has bottomed out at 1 and the frame is STILL over budget,
                // the cost is the particle COUNT, not the step count — and that is the honest trigger for
                // coarsening. So necessity here is MEASURED (frame time), never a declared number: while the
                // sim is comfortable no merging happens at all, however redundant the particles look.
                // QUIESCENCE first (docs/44 §6: "demote on quiescence... not when motion stops"). Coarsening
                // during the shock is not a saving, it is a CORRUPTION: the excavation is actively separating
                // material, and merging fights it. Measured — with the gate on frame time alone, birth's disk
                // went 0.34/0.31/0.25 M☾ -> 0.00, because the throttle bottoms out exactly during the impact
                // and the merge then swept disk material back into the remnant. The shock window is the
                // boundary the scheduled-dt coarsening already uses, so one definition of "the event is over"
                // serves both.
                let quiescent = self.sph_sim_t > SPH_SHOCK_WINDOW_S;
                let live = self.gpu_sph.as_ref().map_or(0, |s| s.count());
                let budget = if quiescent && real_dt > 0.060 && self.sph_substeps <= 1 {
                    // Shed a tenth of the field per coarsening round: enough to converge over a few frames,
                    // gentle enough that one bad frame cannot collapse the sim.
                    (live * 9 / 10).max(64)
                } else if real_dt < 0.028 {
                    0 // comfortable: stop coarsening entirely
                } else {
                    self.sph_merge_budget // hold steady in the band between
                };
                if budget != self.sph_merge_budget {
                    self.sph_merge_budget = budget;
                    if let Some(sph) = self.gpu_sph.as_mut() {
                        sph.set_merge_budget(&self.queue, budget);
                    }
                }
            }
            // GPU SPH deformable-Earth impact owns the frame while active (docs/33 stage 4c.4): encode a batch
            // of KDK substeps on the GPU and skip the CPU orbital physics. Fixed dt (WebGPU forbids the
            // adaptive read-back); ~8 substeps/frame plays the ~10 h aftermath out over a few seconds.
            if self.sph_active {
                match self.sph_phase {
                    // RELAX (on the GPU): the two bodies sit far apart and settle under their own gravity via
                    // `cs_relax`. Fast enough to run many steps/frame; on completion, kick off the read-back.
                    SphPhase::Relaxing(steps) => {
                        // Relax steps/frame. This used to ride the DYNAMICS budget — `clamp(2·substeps, 2, 48)`
                        // — which is self-defeating: the adaptive substep count collapses to its floor under GPU
                        // load, so the chunk became 2, and 2,400 steps took 1,200 frames. At the ~10 fps this
                        // scene runs during setup that is TWO MINUTES of watching two blobs drift toward each
                        // other before anything happens. Almost certainly what Robin saw as "Theia moving away
                        // from earth at beginning".
                        //
                        // Relaxation is not the dynamics and should not be paced like it: it is a damped settle
                        // with artificial viscosity switched off, over ~2,800 particles — cheap enough that the
                        // floor was the only thing making it slow. A far higher floor finishes the settle in a
                        // second or two; the ceiling still bounds any single frame.
                        let chunk: u32 = (8 * self.sph_substeps).clamp(64, 512);
                        const TARGET: u32 = 2400; // AV-free relax is stable at the normal Courant dt ⇒ few steps
                        if let Some(sph) = self.gpu_sph.as_mut() {
                            let mut enc = self.device.create_command_encoder(
                                &wgpu::CommandEncoderDescriptor {
                                    label: Some("sph-relax"),
                                },
                            );
                            sph.encode_relax(&mut enc, chunk);
                            self.queue.submit(std::iter::once(enc.finish()));
                            let done = steps + chunk >= TARGET;
                            if done {
                                sph.begin_readback(&self.device, &self.queue);
                                self.sph_phase = SphPhase::Approaching;
                            } else {
                                self.sph_phase = SphPhase::Relaxing(steps + chunk);
                            }
                        }
                        return;
                    }
                    // APPROACHING: the relaxed field is ready and waiting, but the bodies are still whole
                    // and far apart, so they stay solid and keep flying as bodies. Matter is resolved the
                    // moment tidal stress across the target reaches a percent of its own surface gravity
                    // — a distance the physics gives (17,700 km here, 1.86x contact), not a cue.
                    SphPhase::Approaching => {
                        // **The two SOLID bodies actually converge.** This phase used only to CHECK the
                        // separation and return — it never moved the bodies, so the approach never closed:
                        // they sat at arm's length while the analytical "IMPACT IN T−N" countdown promised
                        // a collision that could not arrive. They are whole bodies on an inbound
                        // trajectory; integrate them under gravity at the scene's fast-forward rate.
                        // resolution_distance from the LIVE bodies the engine holds (docs/58 — ONE geometry
                        // source): the planet is `prov 0`, the impactor the CLOSEST of the other source bodies.
                        // For a CAP collision the target is the BULK (no planet prov) — its index comes from the
                        // cap plan and EVERY prov is an impactor; for a whole-body impact prov 0 is the planet
                        // and prov 1.. are the impactors.
                        let (planet_i, imp_candidates): (usize, Vec<usize>) = match &self.sph_cap {
                            Some(c) => (c.planet, c.impactors.clone()),
                            None => (
                                self.sph_prov_to_body.first().copied().unwrap_or(1),
                                self.sph_prov_to_body
                                    .get(1..)
                                    .map(<[usize]>::to_vec)
                                    .unwrap_or_default(),
                            ),
                        };
                        let planet_pos = self.bodies[planet_i].pos;
                        let imp_i = imp_candidates
                            .iter()
                            .copied()
                            .min_by(|&x, &y| {
                                (self.bodies[x].pos - planet_pos)
                                    .length()
                                    .total_cmp(&(self.bodies[y].pos - planet_pos).length())
                            })
                            .unwrap_or(2);
                        let r_t = self
                            .body_meta
                            .get(planet_i)
                            .map_or(earth_radius_m(), |m| m.radius_m);
                        let r_imp = self
                            .body_meta
                            .get(imp_i)
                            .map_or(self.impactor_radius, |m| m.radius_m);
                        // Matter resolves when EITHER tides start to dominate OR the surfaces meet —
                        // whichever comes first. For a heavy impactor (Theia) the tidal distance is well
                        // outside contact, so it resolves early; for a LIGHT one (the Moon, ~9× lighter
                        // than Earth) the 1%-tidal distance falls INSIDE contact (8,600 km < 9,551 km), so
                        // contact is the honest trigger. Without the `.max`, a light body reaches contact
                        // while still "two point masses", the CPU swept detector trips, and the collision
                        // resolves twice. `.max(contact)` guarantees the ONE SPH engine takes over first.
                        let contact = r_t + r_imp;
                        let resolve_at = crate::accretion::resolution_distance(
                            self.bodies[planet_i].mass,
                            r_t,
                            self.bodies[imp_i].mass,
                            crate::accretion::RESOLVE_TIDAL_FRACTION,
                        )
                        .max(contact);
                        self.real_accum += real_dt;
                        let real_per_sub = 1.0 / 960.0;
                        let dt_sub = self.time_scale / 960.0;
                        let mut steps = 0u32;
                        while self.real_accum >= real_per_sub && steps < 96 {
                            // Hand off to the resolved SPH the moment tides make "two point masses" a lie
                            // — which is above contact, so `step_substep` never detects an N-body collision
                            // here and never materialises the wrong kind of debris.
                            let sep = (self.bodies[imp_i].pos - self.bodies[planet_i].pos).length();
                            if sep <= resolve_at {
                                self.sph_phase = SphPhase::Assembling;
                                break;
                            }
                            self.real_accum -= real_per_sub;
                            self.step_substep(dt_sub);
                            steps += 1;
                        }
                        self.push_snapshot();
                        return;
                    }
                    // ASSEMBLE: once the relaxed bodies are read back, compute the collision geometry from the
                    // ACTUAL relaxed radii, place them on the impact, and switch to the shock-safe dynamics dt.
                    SphPhase::Assembling => {
                        let relaxed = self.gpu_sph.as_mut().and_then(|s| s.take_readback());
                        if let Some(relaxed) = relaxed {
                            if let Some(cap) = self.sph_cap.as_ref() {
                                // CAP impact (docs/39): the target is the abstract BULK. The cap (prov 0) was
                                // already relaxed SEATED on the bulk, so it STAYS where it settled (offset = its
                                // own relaxed COM ⇒ `local + offset = pos`, not recentred to the origin); each
                                // impactor (prov k≥1) goes to its LIVE contact geometry. The bulk (Gauss gravity
                                // + floor) persists from the relax.
                                let (planet, impactors, r_core, bulk_mass) =
                                    (cap.planet, cap.impactors.clone(), cap.r_core, cap.bulk_mass);
                                let planet_b = self.bodies[planet];
                                let cap_com = crate::gpu_sph::body_bulk(&relaxed, 0).0;
                                let mut placements = vec![crate::gpu_sph::BodyPlacement {
                                    offset: cap_com,
                                    vel: glam::DVec3::ZERO,
                                    spin: glam::DVec3::ZERO,
                                }];
                                for &bi in &impactors {
                                    placements.push(crate::gpu_sph::BodyPlacement {
                                        offset: self.bodies[bi].pos - planet_b.pos,
                                        vel: self.bodies[bi].vel - planet_b.vel,
                                        spin: glam::DVec3::ZERO,
                                    });
                                }
                                let (particles, softening, dt) =
                                    crate::gpu_sph::assemble_from_relaxed_n(&relaxed, &placements);
                                self.sph_soft = softening as f64;
                                self.sph_dt = dt;
                                self.sph_dt_aftermath = dt * 5.0;
                                self.sph_sim_t = 0.0;
                                self.sph_snapshot.clear();
                                if let Some(sph) = self.gpu_sph.as_mut() {
                                    sph.upload(&self.queue, &particles, &self.sph_eos, softening);
                                    sph.set_dt(&self.queue, dt, 1.0);
                                    sph.set_av(&self.queue, 1.0, 2.0);
                                    sph.set_bulk(
                                        &self.queue,
                                        glam::DVec3::ZERO,
                                        r_core,
                                        glam::DVec3::ZERO,
                                        bulk_mass,
                                    );
                                }
                                self.sph_phase = SphPhase::Dynamics;
                                return;
                            }
                            // ONE geometry source (docs/58): each SPH source (`prov k`) is
                            // self.bodies[sph_prov_to_body[k]] — place it at its LIVE offset/velocity relative
                            // to the planet (`prov 0`), which spins at its own live rate (ω = spin_l / I, a
                            // VECTOR). Birth's live bodies ARE its designed approach; the moon-drop's are its
                            // real orbit — same code, no branch, no flag.
                            let planet_b =
                                self.bodies[self.sph_prov_to_body.first().copied().unwrap_or(1)];
                            let inertia = self.spin_inertia();
                            let omega = if inertia > 0.0 {
                                self.spin_l / inertia
                            } else {
                                glam::DVec3::ZERO
                            };
                            let placements: Vec<crate::gpu_sph::BodyPlacement> = self
                                .sph_prov_to_body
                                .iter()
                                .enumerate()
                                .map(|(k, &bi)| crate::gpu_sph::BodyPlacement {
                                    offset: self.bodies[bi].pos - planet_b.pos,
                                    vel: self.bodies[bi].vel - planet_b.vel,
                                    spin: if k == 0 { omega } else { glam::DVec3::ZERO },
                                })
                                .collect();
                            let (particles, softening, dt) =
                                crate::gpu_sph::assemble_from_relaxed_n(&relaxed, &placements);
                            self.sph_soft = softening as f64;
                            self.sph_dt = dt; // the SMALL shock dt (resolves the collision)
                            self.sph_dt_aftermath = dt * 5.0; // switch to this once the shock has passed
                            self.sph_sim_t = 0.0;
                            self.sph_snapshot.clear();
                            if let Some(sph) = self.gpu_sph.as_mut() {
                                sph.upload(&self.queue, &particles, &self.sph_eos, softening);
                                sph.set_dt(&self.queue, dt, 1.0);
                                sph.set_av(&self.queue, 1.0, 2.0); // restore shock-capture AV for the impact
                            }
                            self.sph_phase = SphPhase::Dynamics;
                        }
                        return;
                    }
                    // DYNAMICS: KDK substeps on the GPU + async read-back for the HUD/disk-stats/energy. The dt
                    // is the shock-safe FIXED value from `assemble_from_relaxed` — MEASURED to conserve total
                    // energy to ~0.01 % (KE→IE shock heating), so the well-relaxed bodies form a bound remnant +
                    // disk rather than dispersing (docs/35). An in-kernel per-substep adaptive dt (to trim the
                    // residual escape) is the next refinement.
                    SphPhase::Dynamics => {
                        let substeps = self.sph_substeps;
                        let merge_budget = self.sph_merge_budget;
                        // PROMOTION (docs/58): every so often, a settled self-bound clump leaves the
                        // particle set and becomes a layered body. It is a change of REPRESENTATION, so it
                        // runs on a cadence rather than every frame — and when it fires it rewrites the
                        // field, so that frame must not also step (the read-back it works from is a frame
                        // old, and stepping too would rewind the sim by that step).
                        const PROMOTE_EVERY: u32 = 120;
                        self.sph_promote_tick += 1;
                        if self.sph_promote_tick >= PROMOTE_EVERY {
                            self.sph_promote_tick = 0;
                            if self.promote_settled_bodies() {
                                return;
                            }
                        } // adaptive (frame-budget controlled) — never a fixed 100
                        if let Some(sph) = self.gpu_sph.as_mut() {
                            let mut enc = self.device.create_command_encoder(
                                &wgpu::CommandEncoderDescriptor {
                                    label: Some("sph-step"),
                                },
                            );
                            sph.encode_kdk(&mut enc, substeps);
                            // Coarsen only while over budget (docs/08/44). `encode_merge` rebuilds the grid
                            // itself, so it is safe after the KDK batch; at budget 0 the kernels early-out.
                            if merge_budget > 0 {
                                sph.encode_merge(&mut enc);
                            }
                            self.queue.submit(std::iter::once(enc.finish()));
                            if let Some(snap) = sph.take_readback() {
                                self.sph_snapshot = snap;
                                // One coarse step the CPU can see: the guard-band resample
                                // and the pi-gate read key off this (docs/59).
                                self.sph_snapshot_gen += 1;
                            }
                            sph.begin_readback(&self.device, &self.queue);
                        }
                        // Scheduled dt (docs/42): once the shock window has passed, coarsen the dt for the slow
                        // disk aftermath (WebGPU can't read back the adaptive Courant dt, so we schedule by time).
                        // The promoted bodies are no longer in the shader, so advance them here — over the
                        // SAME interval the particles just took, or they would drift out of step with the
                        // field they gravitate on.
                        self.step_promoted_bodies(substeps as f64 * self.sph_dt as f64);
                        self.sph_sim_t += substeps as f64 * self.sph_dt as f64;
                        if self.sph_dt < self.sph_dt_aftermath
                            && self.sph_sim_t > SPH_SHOCK_WINDOW_S
                        {
                            self.sph_dt = self.sph_dt_aftermath;
                            if let Some(sph) = self.gpu_sph.as_mut() {
                                sph.set_dt(&self.queue, self.sph_dt, 1.0);
                            }
                        }
                        return;
                    }
                }
            }
            self.phys_clock += real_dt;
            if self.geologic {
                // Millennia per second: the validated secular law in 50-year strides (exactly
                // L-conserving; see tides::secular_step). N-body/cloud machinery is retired — at this
                // LOD the orbit-averaged equations ARE the physics.
                let years = self.geo_rate_yr_s * real_dt;
                let year_s = 3.156e7;
                let mut left = years;
                while left > 0.0 {
                    let step = left.min(50.0);
                    let (_merged, shed) = crate::tides::secular_step(
                        &mut self.geo_moonlets,
                        &mut self.spin_l,
                        self.bodies[1].mass,
                        earth_radius_m(),
                        crate::tides::EARTH_K2_OVER_Q,
                        step * year_s,
                    );
                    // A moonlet that decayed inside the Roche limit was shredded: its mass rains onto Earth
                    // (angular momentum already added to the spin in secular_step). Mass is conserved.
                    self.bodies[1].mass += shed;
                    left -= step;
                }
                self.sim_since_impact += years * year_s;
                self.push_snapshot();
                return;
            }
            self.real_accum += real_dt;
            // Cheap orbital phase: fast-forward the N-body system in fixed sub-steps whose COUNT tracks the
            // wall clock, so the physics rate is display-independent (a 30 fps and a 120 fps client simulate
            // the same world). A single substep may DETECT an imminent collision; the loop then stops and
            // the colliding set is routed through the ONE SPH engine below (docs/58) — there is no CPU
            // debris path to fall into. Under overload the observable clock dilates, keeping the frame
            // interactive without corrupting the physics with an oversized step.
            const MAX_SUBSTEPS: u32 = 128;
            let (dt_sub, real_per_sub) = (self.time_scale / 960.0, 1.0 / 960.0);
            let mut steps = 0u32;
            while self.real_accum >= real_per_sub && steps < MAX_SUBSTEPS {
                self.real_accum -= real_per_sub;
                steps += 1;
                self.step_substep(dt_sub);
                if self.pending_sph_route.is_some() {
                    break; // a contact was detected — stop integrating and hand it to the SPH engine
                }
            }
            if steps >= MAX_SUBSTEPS {
                self.real_accum = 0.0;
            }
            // Execute a detected collision AFTER the loop: `begin_sph_relax` rebuilds the whole scene, so it
            // cannot run mid-substep. This is the sole path from a detected orbital collision to resolution.
            if let Some(set) = self.pending_sph_route.take() {
                self.route_bodies_to_sph(&set);
            }
            self.push_snapshot();
        }

        /// One physics substep of the cheap orbital phase: N-body verlet + swept collision DETECTION.
        /// Pure ballistics — no collision RESPONSE lives here. **Detection is the ENGINE's job** (Robin:
        /// "it must be the sole owner of collisions"): when the swept test finds an imminent contact, the
        /// engine routes the whole colliding set through the ONE SPH engine (docs/58) and the GPU resolves
        /// the touch. The legacy CPU Aggregate that used to materialise debris here is retired.
        fn step_substep(&mut self, dt: f64) {
            // An ARMED drop counts down in sim time and fires at the substep boundary nearest
            // the solved window (±dt/2 - the wiring's honest quantization, measured in the
            // intercept tests). The solver chose the time; nothing else about the drop changes.
            // The release de-orbits and routes through the ONE SPH engine (`route_bodies_to_sph`,
            // the same call the un-armed Drop makes); the relax it starts touches only the SPH
            // state, so the remaining substeps of this frame stay pure ballistics (`sph_active`
            // returns early below) until the machine owns the next `advance`.
            if let Some(w) = self.armed_drop.as_mut() {
                if w.release_in_s <= 0.5 * dt {
                    self.armed_drop = None;
                    self.release_drop();
                } else {
                    w.release_in_s -= dt;
                    w.impact_in_s -= dt;
                }
            }
            let strength =
                self.mats[materials::index_of(&self.mats, "basalt")].fracture_strength as f64;
            // Each body's radius comes from its OWN metadata — no shared `impactor_radius`, so two moons
            // of different sizes would collide at their own contact distances.
            let radii: Vec<f64> = self.body_meta.iter().map(|m| m.radius_m).collect();
            let body_state = |i: usize| {
                let r = radii.get(i).copied().unwrap_or(earth_radius_m());
                crate::interaction::BodyState {
                    pos: self.bodies[i].pos,
                    vel: self.bodies[i].vel,
                    mass_kg: self.bodies[i].mass,
                    radius_m: r,
                    strength_pa: strength,
                    // The FLUID branch is not wired in this scene yet (docs/59 Stage A wires it in Terra,
                    // which is where the swarm flies). It is not free to leave off: proto-Earth carries a
                    // real ~100-bar atmosphere, so Theia's approach genuinely passes through air. MEASURED
                    // for this scene's numbers — ρ₀≈23 kg/m³, H≈44 km, Theia at ~9 km/s — the drag comes to
                    // ~0.02 m/s² over a ~5 s crossing, ≈0.1 m/s off a 9 km/s approach: 1e-5 of the speed,
                    // far below anything the impact outcome resolves. Declaring it `None` here is therefore
                    // a statement about magnitude, not a scene opting out of physics.
                    air: None,
                }
            };
            let before: Vec<crate::interaction::BodyState> =
                (0..self.bodies.len()).map(body_state).collect();

            crate::orbit::verlet_step(&mut self.bodies, &mut self.acc, dt);
            // The planet visibly ROTATES at the rate its spin angular momentum implies.
            self.spin_angle += dt * self.spin_l.length() / self.spin_inertia();

            // ONE collision engine (docs/58): while a live SPH resolve owns the frame — the Approaching
            // phase integrates the infall through this very function — the GPU SPH engine is the sole
            // owner of contact. The legacy CPU swept-detection + Aggregate materialization below must NOT
            // run, or a collision resolves twice (a light impactor reaching contact trips both). During a
            // resolve, `step_substep` is pure ballistics; the SPH engine handles the touch.
            if self.sph_active {
                return;
            }

            // The integrated endpoints, and which bodies may still collide (a moon already materialised
            // into Earth is no longer a distinct body to detect). The Sun (index 0) never reaches anything
            // — it is checked and correctly finds nothing, which is more honest than special-casing it out.
            // A body handed to the SPH machine is excluded too: its collision belongs to the particle
            // physics now, and CPU-materialising it here would resolve the same matter twice.
            let after_pos: Vec<glam::DVec3> = self.bodies.iter().map(|b| b.pos).collect();
            let active: Vec<bool> = (0..self.bodies.len())
                .map(|i| self.body_meta.get(i).map_or(true, |m| !m.materialized))
                .collect();
            let collisions = crate::interaction::detect_swept(&before, &after_pos, &active);

            // Route the colliding cluster through the ONE SPH engine (docs/58 — the single collision
            // engine): the most-massive struck body is the planet (prov 0); every impactor that struck
            // joins it. `begin_sph_relax` rebuilds the whole scene, so record the set here and let
            // `advance` execute the route after the substep loop unwinds. The legacy CPU Aggregate that
            // used to materialise debris here is RETIRED — there is no second contact path.
            let planet = self.planet_idx();
            let mut set: Vec<usize> = vec![planet];
            for c in &collisions {
                self.impacted = true;
                self.impact_energy_j += c.energy_j;
                for idx in [c.struck, c.striker] {
                    if idx >= 2 && !set.contains(&idx) {
                        set.push(idx);
                    }
                }
            }
            if set.len() > 1 {
                self.pending_sph_route = Some(set);
            }
        }

        /// Record the observable state at the current physics clock (the renderer's source of truth).
        fn push_snapshot(&mut self) {
            self.snaps.push_back(FrameSnap {
                t: self.phys_clock,
                bodies: self.bodies.iter().map(|b| b.pos).collect(),
            });
            // Keep a little more history than the lag needs; drop the rest.
            let horizon = self.phys_clock - (RENDER_LAG_S + 0.5);
            while self.snaps.len() > 2 && self.snaps.front().is_some_and(|f| f.t < horizon) {
                self.snaps.pop_front();
            }
        }

        /// The state the RENDERER sees: body positions interpolated at (now − RENDER_LAG_S). Falls
        /// back to the live state before the first snapshot exists. (The SPH particle field draws
        /// straight from its GPU buffer and needs no snapshot lag: a whole KDK batch is resolved
        /// before its command buffer presents.)
        fn sampled_state(&self) -> Vec<glam::DVec3> {
            if self.snaps.is_empty() {
                return self.bodies.iter().map(|b| b.pos).collect();
            }
            let target = self.phys_clock - RENDER_LAG_S;
            // Bracket the target time (snaps are time-ordered).
            let mut s0 = self.snaps.front().unwrap();
            let mut s1 = s0;
            for f in self.snaps.iter() {
                s1 = f;
                if f.t > target {
                    break;
                }
                s0 = f;
            }
            let f = if s1.t > s0.t {
                ((target - s0.t) / (s1.t - s0.t)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            s0.bodies
                .iter()
                .zip(s1.bodies.iter())
                .map(|(a, b)| *a + (*b - *a) * f)
                .collect()
        }

        pub fn render(&mut self) -> Result<(), JsValue> {
            // NO physics here (docs/13): the renderer samples the physics snapshots RENDER_LAG_S behind
            // the live state — every event it draws is already fully resolved. The physics is advanced
            // by `advance(real_dt)`, on wall-clock time, independent of this function's call rate.
            let r_bodies = self.sampled_state();

            // Render in the focused body's frame of reference (docs/17): its position is the origin,
            // everything else is drawn relative to it. Switching focus re-centres the whole view.
            let focus = r_bodies[self.focus];
            let sun = r_bodies[0];

            // The demo arc's pose, composed in this same lagged frame, replaces the manual rig's
            // view while it drives. Built in f64 and cast once, with a distance-scaled near plane
            // (the fly camera's discipline): at the arc floor the ground is ~1.4 km away, far
            // inside the manual rig's fixed 0.05-display-unit near plane; near never EXCEEDS the
            // manual value and far stays put, so the top of the arc is exactly the manual frustum.
            let arc_pose = self.arc_pose_world(r_bodies[self.planet_idx()]);
            let view_proj = match arc_pose {
                Some((eye_w, target_w, up, d)) => {
                    let ds = display_scale();
                    let aspect = self.config.width as f64 / self.config.height.max(1) as f64;
                    let near = (0.03 * d * ds).min(0.05);
                    // SPACE_FOV_Y, not a bare 0.9. This is the ARC's projection, and the arc is one of
                    // two camera systems this scene can switch between — which is exactly the case
                    // Robin's condition covers: *"as long as we can unify FOV within the engine for
                    // rendering"*. If the arc rendered at its own literal, switching producers would
                    // silently change how wide the world is.
                    let proj = glam::DMat4::perspective_rh(
                        SPACE_FOV_Y as f64,
                        aspect.max(1.0e-3),
                        near,
                        100_000.0,
                    );
                    let view =
                        glam::DMat4::look_at_rh((eye_w - focus) * ds, (target_w - focus) * ds, up);
                    (proj * view).as_mat4()
                }
                None => self.view_proj(),
            };

            // GPU SPH impact (docs/33 stage 4c.4): push the particle-shader camera uniform. The particle
            // system lives in an Earth-relative f32 frame, so its display origin is Earth's position in the
            // focused frame; the shader maps each Earth-relative position through display_scale() and view_proj.
            if self.sph_active {
                let origin = ((r_bodies[self.planet_idx()] - focus) * display_scale()).as_vec3();
                let cam = crate::gpu_sph::SphCam {
                    view_proj: view_proj.to_cols_array_2d(),
                    origin: [origin.x, origin.y, origin.z, 0.0],
                    // billboard half-size fades with the render blend (docs/42): 0 at the pretty end, full at the
                    // physics end. z/w (Phase 3): matter beyond ~6.5e6 m (just past the sub-scale remnant) is
                    // EJECTA — it keeps a glowing mote size (0.006) even at the pretty end, so the sphere wears a
                    // real ejecta plume.
                    // Particles fade IN exactly as the surface fades out — one matter, one budget.
                    params: [
                        display_scale() as f32,
                        0.013 * self.render_blend as f32,
                        6.5e6,
                        0.006,
                    ],
                };
                self.queue
                    .write_buffer(&self.sph_cam.buf, 0, bytemuck::bytes_of(&cam));
            }

            // Light direction = TO the real Sun from each body (per-body; the Sun is the illuminant,
            // not a hardcoded direction). So the lit hemisphere and the phases come from the geometry.
            let earth_light = (sun - r_bodies[self.planet_idx()]).as_vec3().normalize();
            // EARTH AS PARTICLES (docs/15): the planet renders as a shell of coarse grains — the honest
            // low-res visualization of the un-materialized bulk (whose PHYSICS is the boundary + gravity
            // source). A smooth sphere would hide excavation; grains can be missing. Shell points inside
            // the materialized impact region are hidden — the real (moving, glowing) cap particles are
            // the matter there now, and the void they leave IS the crater.
            let earth_center = r_bodies[self.planet_idx()];
            // The impact now runs the REAL Earth and the REAL Theia (their own definitions), so there is no
            // sub-scale body and no second display scale: both branches draw at display_scale() and differ
            // only in which radius they ask for. The `render_blend` cross-fade between the resolved surface
            // and the particle field remains, and is the next thing to go — see the note at its use.
            // Earth's RADIUS comes from Earth's definition — the scene does not get to say how big Earth
            // is. (During the GPU impact the body is deliberately rendered at the sub-scale radius the SPH
            // field actually occupies, which is a declared visualization scale, not a second Earth.)
            // **The target, as it currently is.** Measured every frame: where it sits, how big it still
            // is, and whether it is still one thing. A struck planet SHRINKS to its remnant rather than
            // fading out — drawing it at its original radius and dimming it as mass left was what made it
            // flicker and vanish while a perfectly good remnant sat there.
            // Same call, same rule, for the target.
            let target = {
                let (pos, mass) = self.body_particles(0);
                let r_dec = self.impact_def.target.radius_m();
                let resolved = (!pos.is_empty()).then_some((&pos[..], &mass[..]));
                match crate::accretion::representation(resolved, earth_center, r_dec, 0.75) {
                    crate::accretion::Representation::Surface {
                        centre,
                        radius,
                        coherence,
                    } => Some((centre, radius, coherence)),
                    crate::accretion::Representation::Particles => None,
                }
            };
            // A CAP impact (docs/39 resolution-on-demand) leaves the target a WHOLE solid globe — only a cap
            // of it became particles — so draw it at its FULL radius and centre, not the tiny cap centroid
            // that `body_particles(0)` (now the cap material) would give. The SPH cap + impactor still draw as
            // particles at the impact site, overlaid on the intact planet.
            let target = if let Some(c) = self.sph_cap.as_ref() {
                let r = self
                    .body_meta
                    .get(c.planet)
                    .map_or_else(|| crate::planet::body("earth").radius(), |m| m.radius_m);
                Some((earth_center, r, 1.0))
            } else {
                target
            };
            let (pretty_scale, pretty_r_surf) = match (&target, self.sph_active) {
                (Some((_, r, _)), _) => (display_scale(), *r),
                (None, true) => (display_scale(), self.impact_def.target.radius_m()),
                (None, false) => (display_scale(), crate::planet::body("earth").radius()),
            };
            // Coherence decides how it is drawn — no dial. Intact ⇒ the resolved surface; genuinely torn
            // apart ⇒ the particles that ARE the matter; re-accreted ⇒ a surface again. Smoothstepped so
            // the handover is continuous rather than a pop.
            let coherence = target.map_or(1.0, |(_, _, c)| c);
            let pretty_fade = crate::accretion::surface_weight(coherence, 0.55);
            self.render_blend = 1.0 - pretty_fade as f64; // particles take over as the surface loses meaning

            // docs/59 - the materialized site: rebuild its instances in the lagged render frame
            // (site-local particles mapped through the rotating tangent frame onto Earth-relative
            // metres - the site rides the crust like the shell grains and the crater) and push
            // its camera slot; drawn later in the pass through the ONE billboard pipeline. The
            // radial anchor is the DRAWN surface (body radius plus the raster's local elevation),
            // so the site sits on the planet the viewer actually sees; procedural-patch relief vs
            // raster elevation converging into one surface is docs/54's noted seam.
            let site_count = {
                let Self {
                    site,
                    site_spec,
                    site_buf,
                    site_cam,
                    device,
                    queue,
                    earth_surface,
                    spin_l,
                    spin_angle,
                    ..
                } = &mut *self;
                if let (Some(site), Some(spec)) = (site.as_ref(), site_spec.as_ref()) {
                    let spin_axis = spin_l.try_normalize().unwrap_or(glam::DVec3::Z);
                    let spin_rot = glam::DQuat::from_axis_angle(
                        spin_axis,
                        *spin_angle % (2.0 * std::f64::consts::PI),
                    );
                    let (up, north, east) = crate::geo::tangent_frame(spec.lat_deg, spec.lon_deg);
                    let (up, north, east) = (spin_rot * up, spin_rot * north, spin_rot * east);
                    let elev = earth_surface
                        .as_ref()
                        .and_then(|s| {
                            s.elevation.as_ref().map(|r| {
                                r.elevation_m_at(
                                    spec.lat_deg,
                                    spec.lon_deg,
                                    s.elev_range[0],
                                    s.elev_range[1],
                                )
                                .max(0.0)
                                    * s.relief_exag
                            })
                        })
                        .unwrap_or(0.0);
                    let base = up * (pretty_r_surf + elev);
                    let mut inst = Vec::with_capacity(site.particles.len());
                    for q in &site.particles {
                        let w = base
                            + east * q.pos[0] as f64
                            + up * q.pos[1] as f64
                            + north * q.pos[2] as f64;
                        let mut qq = *q;
                        qq.pos = w.as_vec3().to_array();
                        inst.push(qq);
                    }
                    let bytes: Vec<u8> = bytemuck::cast_slice(&inst).to_vec();
                    let need = bytes.len() as u64;
                    if site_buf.as_ref().map_or(true, |b| b.size() < need) {
                        *site_buf = Some(device.create_buffer(&wgpu::BufferDescriptor {
                            label: Some("site-particles"),
                            size: need,
                            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                            mapped_at_creation: false,
                        }));
                    }
                    queue.write_buffer(site_buf.as_ref().unwrap(), 0, &bytes);
                    let origin = ((earth_center - focus) * display_scale()).as_vec3();
                    let cam = crate::gpu_sph::SphCam {
                        view_proj: view_proj.to_cols_array_2d(),
                        origin: [origin.x, origin.y, origin.z, 0.0],
                        // The same mote half-size the SPH ejecta use (one particle look); the
                        // ejecta-radius param is pushed out so that ramp never fires for ground.
                        params: [display_scale() as f32, 0.006, 1.0e12, 0.0],
                    };
                    queue.write_buffer(&site_cam.buf, 0, bytemuck::bytes_of(&cam));
                    inst.len() as u32
                } else {
                    0
                }
            };
            // **The impactor, by the same rule.** Measured position, measured radius, drawn as a solid
            // body for as long as it IS one — and it is one, all the way in, because nothing has touched
            // it yet. Its own declared geotherm decides whether it glows: Theia's mantle is 1,200 K, hot
            // from accretion, so it does.
            // Where the impactor is, and how big — from its PARTICLES once they exist, and from the body
            // itself before that. The first cut asked only the particles, so during the approach (when
            // there are none, by design) it drew nothing at all and Theia was invisible until it came
            // apart. A body is drawn as a body from the moment the scene places it.
            // THE shared representation rule (accretion::representation) — the same call a droplet
            // striking a petal would make. The scene supplies this body's particles (if any) and its
            // declared place and size; the engine decides whether that is a surface or a debris field.
            let impactor = {
                let (pos, mass) = self.body_particles(1);
                let declared = self
                    .bodies
                    .get(2)
                    .map(|b| b.pos)
                    .unwrap_or(glam::DVec3::ZERO);
                let r_dec = self.impact_def.impactor.definition().radius();
                let resolved = (!pos.is_empty()).then_some((&pos[..], &mass[..]));
                match crate::accretion::representation(resolved, declared, r_dec, 0.75) {
                    crate::accretion::Representation::Surface {
                        centre,
                        radius,
                        coherence,
                    } => Some((centre, radius, coherence)),
                    crate::accretion::Representation::Particles => None,
                }
            };
            // Its OWN coherence, independent of the target's — the two bodies are disrupted at different
            // times by different amounts, and each is drawn as what it currently is.
            let impactor_fade =
                impactor.map_or(0.0, |(_, _, c)| crate::accretion::surface_weight(c, 0.55));
            if let Some((ic, ir, _)) = impactor {
                let ipos = ((ic - focus) * pretty_scale).as_vec3();
                let idef = self.impact_def.impactor.definition();
                let imat = idef
                    .layers
                    .last()
                    .map(|l| l.material.clone())
                    .unwrap_or_else(|| "peridotite".into());
                let ialb = self.mats[materials::index_of(&self.mats, &imat)].albedo;
                write_space_uniform(
                    &self.queue,
                    &self.impactor_uni,
                    view_proj,
                    Mat4::from_translation(ipos)
                        * Mat4::from_scale(Vec3::splat((ir * pretty_scale) as f32)),
                    earth_light,
                    [ialb[0], ialb[1], ialb[2], impactor_fade],
                    {
                        let g = glow_of(&idef);
                        [g[0], g[1], g[2], g[3]]
                    },
                    AIRLESS,
                    glow_of(&idef),
                );
            }
            // docs/42 Phase 3 — atmosphere MIST: the giant impact vaporizes rock into a thick, shocked vapor
            // atmosphere, so the Rayleigh veil is boosted while the impact is live → a hazy, glowing limb.
            let atm_tau_eff = if self.sph_active {
                [
                    self.atm_tau[0] * 2.6,
                    self.atm_tau[1] * 2.6,
                    self.atm_tau[2] * 2.6,
                ]
            } else {
                self.atm_tau
            };
            let shell_spacing =
                pretty_r_surf * (4.0 * std::f64::consts::PI / SHELL_N as f64).sqrt();
            // Grains overlap MORE while the GPU impact is live (0.90 vs 0.62 of the spacing) so the crust reads
            // as opaque — the glowing interior then shows ONLY through the actual crater hole, not every crevice.
            let grain_overlap = if self.sph_active { 0.90 } else { 0.62 };
            let shell_grain_r =
                ((grain_overlap * shell_spacing) * pretty_scale) as f32 * pretty_fade;
            // docs/42 Phase 2 — capture the giant-impact crater site from the GPU field: at first Theia (prov 1)
            // contact with Earth (prov 0) freeze the impact DIRECTION (Earth-relative), then open the bowl over
            // ~1 s. Persists after (bake-back). The bowl radius grows with `gpu_crater_frac` (set in the crater
            // block below). `earth_center + dir·pretty_r_surf` lands it on the sub-scale surface, same frame as
            // the shell grains, so the `hidden` test carves the crust exactly where Theia struck.
            if self.sph_active && !self.sph_snapshot.is_empty() {
                let (mut ec, mut me, mut tc, mut mt) =
                    (glam::DVec3::ZERO, 0.0f64, glam::DVec3::ZERO, 0.0f64);
                let (mut ev, mut tv) = (glam::DVec3::ZERO, glam::DVec3::ZERO);
                for p in &self.sph_snapshot {
                    let pos = glam::DVec3::new(p.pos[0] as f64, p.pos[1] as f64, p.pos[2] as f64);
                    let vel = glam::DVec3::new(p.vel[0] as f64, p.vel[1] as f64, p.vel[2] as f64);
                    let m = p.mass as f64;
                    if p.prov == 0 {
                        ec += pos * m;
                        me += m;
                        ev += vel * m;
                    } else {
                        tc += pos * m;
                        mt += m;
                        tv += vel * m;
                    }
                }
                if me > 0.0 && mt > 0.0 {
                    let (ec, tc) = (ec / me, tc / mt);
                    if self.gpu_impact_site.is_none() && (tc - ec).length() < 1.3e7 {
                        self.gpu_impact_site = (tc - ec).try_normalize(); // contact ≈ r_e + r_t (sub-scale)
                                                                          // Freeze the pi-scaling prediction from the MEASURED contact state
                                                                          // (docs/59): the barycentric closing speed the field actually carries,
                                                                          // the impactor's measured particle mass over its declared radius, and
                                                                          // the site body's own outer-layer density and surface gravity. Only a
                                                                          // world with a declared site runs the cross-check (the gate reads the
                                                                          // site HUD).
                        if let Some(spec) = self.site_spec.as_ref() {
                            let speed = (tv / mt - ev / me).length();
                            let a = self.impactor_radius;
                            if speed > 0.0 && a > 0.0 {
                                let s = crate::refine::ImpactSpec {
                                    impactor_radius_m: a,
                                    impactor_density: mt
                                        / (4.0 / 3.0 * std::f64::consts::PI * a.powi(3)),
                                    speed_ms: speed,
                                    target_density: spec.coarse_density,
                                    gravity: spec.g_ms2,
                                };
                                self.pi_prediction = Some((
                                    crate::refine::rim_radius_gravity_m(
                                        &s,
                                        &crate::refine::HARD_ROCK,
                                    ),
                                    speed,
                                ));
                            }
                        }
                    }
                    if self.gpu_impact_site.is_some() {
                        self.gpu_crater_frac = (self.gpu_crater_frac + 0.03).min(1.0);
                        // DEPTH FROM EXCAVATED MASS (docs/46 row 18). The target material now lifted above
                        // its own pristine surface is, by conservation, the material missing from the bowl.
                        // Its volume at the cap's real density gives the hole; a simple crater's bowl is a
                        // PARABOLOID, V = ½·π·R²·d, so d = 2V/(πR²). Nothing here is authored — an impact
                        // that excavates nothing leaves no crater, and one that excavates more digs deeper.
                        let r_surf = self
                            .body_meta
                            .get(self.planet_idx())
                            .map_or(earth_radius_m(), |m| m.radius_m);
                        let (mut m_exc, mut vol) = (0.0f64, 0.0f64);
                        for p in &self.sph_snapshot {
                            if p.prov != 0 {
                                continue;
                            }
                            let pos =
                                glam::DVec3::new(p.pos[0] as f64, p.pos[1] as f64, p.pos[2] as f64);
                            if pos.length() > r_surf {
                                let m = p.mass as f64;
                                m_exc += m;
                                vol += m / (p.rho.max(1.0) as f64);
                            }
                        }
                        // BOWL GEOMETRY FROM THE MEASURED VOLUME (docs/46 row 18).
                        //
                        // The radius used to be `gpu_crater_frac * 0.72 * r_surf` — an inherited dial, and
                        // the rig proved it was the bug: it produced a 4,600 km bowl only 282 km deep, a
                        // depth:radius of 0.06 where real simple craters run ~0.4. The crater was reaching
                        // the shader correctly and rendering as an imperceptible saucer, which is why it
                        // "never showed" however right the depth was.
                        //
                        // Both numbers now come from the SAME measured excavated volume plus ONE sourced
                        // shape fact: a simple crater's depth is about a fifth of its diameter (Melosh,
                        // *Impact Cratering*), i.e. d = 0.4 R. For a paraboloid V = ½πR²d, so
                        // V = 0.2πR³  ⇒  R = (V / 0.2π)^⅓,  and d follows. Excavate nothing and there is
                        // no crater; excavate more and it grows in BOTH dimensions, keeping its shape.
                        let (r_bowl, d) = crate::accretion::crater_bowl(vol);
                        if r_bowl > 0.0 {
                            // A bowl cannot be deeper than the cap that was resolved to make it; past that
                            // the excavation is reaching matter this resolution never promoted.
                            self.gpu_crater_depth_frac = (d / r_surf).min(0.25);
                            self.gpu_crater_r_frac = (r_bowl / r_surf).min(0.9);
                        }
                        let _ = m_exc;
                    }
                }
            }
            // Camera eye in display coordinates (relative to the focus body) — the same construction
            // as view_proj (the arc's eye while it drives, the orbit distance around the panned look
            // target otherwise), needed for the per-grain Rayleigh view path.
            let eye_disp = match arc_pose {
                Some((eye_w, _, _, _)) => (eye_w - focus) * display_scale(),
                None => {
                    self.camera.eye_dir().as_dvec3()
                        * (self.camera.base_distance * self.camera.zoom) as f64
                        + self.camera.pan.as_dvec3()
                }
            };
            let sun_dir_earth = (sun - earth_center).normalize_or_zero();
            let spin_axis = self.spin_l.try_normalize().unwrap_or(glam::DVec3::Z);
            let spin_rot = glam::DQuat::from_axis_angle(
                spin_axis,
                self.spin_angle % (2.0 * std::f64::consts::PI),
            );
            // The giant-impact crater (docs/42 Phase 2): the frozen site on the sub-scale surface;
            // the bowl opens with the shock. This is the ONE crater source now; the CPU shatter's
            // co-rotating `impact_site_rel` bowl went with the Aggregate debris path (docs/58 #7).
            let (crater_site, crater_r) = if self.sph_active {
                match self.gpu_impact_site {
                    Some(dir) => (
                        Some(earth_center + dir * pretty_r_surf),
                        self.gpu_crater_frac * 0.72 * pretty_r_surf,
                    ),
                    None => (None, 0.0),
                }
            } else {
                // No CPU crater: the retired Aggregate used to carve one here from `impact_site_rel`.
                (None, 0.0)
            };
            // OBLATE figure: the spin flattens the planet (Radau–Darwin) — equator bulges (+f/3),
            // poles sink (−2f/3), volume-preserving to first order. At today's day it's 1/298
            // (imperceptible); at the post-impact 3.8-h day it's ~13% — a visibly squashed world.
            let spin_omega_r = self.spin_l.length() / self.spin_inertia();
            let flat = crate::tides::flattening_from_spin(
                spin_omega_r,
                self.bodies[self.planet_idx()].mass,
                earth_radius_m(),
            );
            // **The definitive Earth's transform.** One draw: spin the CRUST (so continents co-rotate,
            // exactly as they must), flatten it by the spin's own oblateness, and scale to the display.
            // The Rayleigh veil is not applied here — globe.wgsl scatters the declared air itself, using
            // the one shared model, so this scene and Terra cannot disagree about Earth's atmosphere.
            if self.globe_mesh.is_some() {
                // Draw it where the matter actually is. During the impact that is the measured remnant
                // centre, which drifts as mass is lost; outside it, the body's own position.
                let centre = target.map_or(earth_center, |(c, _, _)| c);
                let spos = ((centre - focus) * pretty_scale).as_vec3();
                let f = flat as f32;
                // Volume-preserving to first order: +f/3 at the equator, −2f/3 at the poles, about the
                // spin axis. At today's day this is 1/298 (invisible); at the post-impact 3.8-h day it is
                // a visibly squashed world — and it is the SAME flattening the shell used.
                let r = (pretty_r_surf * pretty_scale) as f32;
                let oblate = Mat4::from_scale(Vec3::new(
                    r * (1.0 + f / 3.0),
                    r * (1.0 - 2.0 * f / 3.0),
                    r * (1.0 + f / 3.0),
                ));
                let spin_m = Mat4::from_quat(glam::Quat::from_xyzw(
                    spin_rot.x as f32,
                    spin_rot.y as f32,
                    spin_rot.z as f32,
                    spin_rot.w as f32,
                ));
                write_space_uniform(
                    &self.queue,
                    &self.globe_uni,
                    view_proj,
                    Mat4::from_translation(spos) * spin_m * oblate,
                    earth_light,
                    [1.0, 1.0, 1.0, pretty_fade],
                    [eye_disp.x as f32, eye_disp.y as f32, eye_disp.z as f32, 0.0],
                    // The globe's model matrix carries a −eye translation, so its centre sits at `spos`
                    // in camera-relative display units and the eye is at −`spos` from that centre.
                    self.air()
                        .seen_from(-spos.as_dvec3(), 1.0 / display_scale()),
                    // The heat of whichever body this scene actually PLACED. Only the WHOLE-BODY birth impact
                    // goes back in time: it targets proto-Earth, a magma ocean, which glows rather than being
                    // lit. A CAP impact (docs/39) resolves modern Earth — cool rock whose bulk stays a solid
                    // globe — so it must NOT inherit the proto-Earth glow (that is what set the present-day
                    // Earth on fire); only the impact-site cap particles are hot, and they draw themselves.
                    if self.sph_active && self.sph_cap.is_none() {
                        glow_of(&self.impact_def.target.definition())
                    } else {
                        glow_of(&crate::planet::body("earth"))
                    },
                );

                // ★★★ **THE BOWL IS THE ENGINE'S, NOT THE SHADER'S** (docs/46 row 54). This used to
                // patch an axis, an angular radius and a depth into the uniform, and `globe.wgsl`'s
                // VERTEX shader sank the surface with them — honest numbers on the wrong side of the
                // seam, because the engine's own surface then had no crater in it. Now the excavation
                // goes into the MESH, through the same `SurfaceSampler` every surface is built from,
                // so what is drawn and what anything stands on are one answer.
                //
                // Rebuilt when the bowl changes MATERIALLY, not per frame: a crater grows a handful of
                // times over an impact, and the mesh is a cache whose input is the excavation.
                {
                    let now = self.excavation();
                    let moved = self.globe_built_for.map_or(true, |was| {
                        (was.depth_frac - now.depth_frac).abs() > 5.0e-4
                            || (was.angular_radius - now.angular_radius).abs() > 5.0e-4
                            || was.axis.dot(now.axis) < 0.9999
                    });
                    if moved && self.earth_surface.is_some() {
                        self.rebuild_globe_mesh();
                    }
                }
            }

            // **The descent corridor picks up Terra's close-range treatment.** Below the DERIVED
            // hand-off altitude the planetary rasters no longer fill the view — one texel exceeds
            // the docs/49 angular budget, the same budget the site materialization threshold uses —
            // so this scene builds the SAME fine ground cap Terra builds (`terra::ground_cap`), from
            // the SAME sampler the globe mesh is built from, cross-faded in by the SAME derived
            // fade; the coarse globe is skipped only once the cap covers the view past the horizon.
            // Where even the finest raster is exhausted (the known missing finer LOD tier), the
            // cap's raster texels at their true size plus globe.wgsl's material relief mottle are
            // the honest floor — stretching would be blur pretending to be data.
            //
            // The cap's vertices are built in the BODY (crust) frame around the sub-camera point
            // and subtracted from the eye in f64; the draw then goes through the GLOBE'S OWN
            // conventions (the same view_proj, the spin as the model rotation, the eye re-added as
            // an f64-built translation), so the cap and the globe cannot disagree about where or
            // how the same surface is drawn, and the absolute-f32 residual stays inside the
            // sub-pixel bound the arc floor itself is licensed by (crate::arc's floor test). The
            // manual rig's zoom floor sits above the hand-off, so the arc's descent is what crosses
            // it; during the GPU impact the planet is drawn at the SPH field's sub-scale radius and
            // the particle field is the matter, so no cap.
            let mut corridor_cap = false;
            let mut corridor_skip_globe = false;
            if let (Some((eye_w, aim_w, _, d_m)), Some(surf), false) =
                (arc_pose, self.earth_surface.as_ref(), self.sph_active)
            {
                let theta = crate::resolution::ResolutionController::default().angular_resolution;
                let cap_start_alt = crate::terra::ground_cap::handoff_alt_m(
                    crate::terra::ground_cap::finest_texel_arc_m(
                        &[
                            surf.landmask.as_ref(),
                            surf.elevation.as_ref(),
                            surf.landcover.as_ref(),
                        ],
                        earth_radius_m(),
                    )
                    .unwrap_or(0.0),
                    theta,
                );
                // Below the derived hand-off, the corridor's own surface takes over. This was
                // `cap_fade(d_m, ..) > 0.0`, which meant exactly this and then spent the fade blending
                // two meshes; with one mesh there is nothing to blend, only a threshold to cross.
                if d_m < cap_start_alt && self.globe_mesh.is_some() {
                    let centre = target.map_or(earth_center, |(c, _, _)| c);
                    let ds = pretty_scale;
                    let r_draw = pretty_r_surf * ds;
                    let q_inv = spin_rot.conjugate();
                    let eye_body = (q_inv * (eye_w - centre)) * ds; // body frame, display units
                                                                    // Centred on what the camera LOOKS at (`segment::look_centre`), not its own nadir:
                                                                    // the descent looks AHEAD along its path, so centring under the eye would spend the
                                                                    // fine rings on ground behind it. Measured as jagged biome edges at the corridor's
                                                                    // mid-stations before this.
                    let fwd_body = (q_inv * ((aim_w - eye_w) * ds))
                        .normalize_or(-eye_body.normalize_or(glam::DVec3::Y));
                    let dir_body = crate::terra::segment::look_centre(eye_body, fwd_body, r_draw);
                    let (lat, lon) = crate::geo::lat_lon_from_dir(dir_body);
                    let (up_b, north_b, east_b) = crate::geo::tangent_frame(lat, lon);
                    let h = (eye_body.length() - r_draw).max(1.0e-9);
                    let horizon = (h * (h + 2.0 * r_draw)).sqrt();
                    // **ONE surface** (docs/63): the extent is what is VISIBLE from here, and the globe
                    // is always skipped because there is no second mesh to blend with. No fade, and no
                    // depth-fight lift — both existed only to hold two copies of one surface apart.
                    let _ = horizon;
                    let angle = crate::terra::segment::visible_angle(
                        h / ds,
                        r_draw / ds,
                        crate::terra::ground_cap::CAP_MARGIN,
                    );
                    corridor_skip_globe = true;
                    let lift = 0.0;
                    let mut verts = std::mem::take(&mut self.cap_verts);
                    {
                        let sampler = crate::terra::globe_mesh::SurfaceSampler::new(
                            &self.mats,
                            &surf.biome_mix,
                            surf.landmask.as_ref(),
                            surf.elevation.as_ref(),
                            surf.landcover.as_ref(),
                            surf.elev_range,
                            ds,
                            surf.relief_exag,
                        )
                        // THIS SCENE'S clock — its declared epoch if the world names one, else now.
                        // A scene showing proto-Earth and a scene showing this afternoon are ONE Earth
                        // at two times, which is a scene's own business (docs/65). What "one Earth"
                        // forbids is two answers to *what Earth is made of*, not two dates.
                        .at_epoch(self.scene_epoch_s());
                        // The spin's oblate figure as a radial factor — first-order identical to
                        // the globe draw's affine scale about the spin axis (the mesh's y), so the
                        // cap sits on the same flattened surface the globe draws.
                        // NOTE (docs/63, and it is a real gap): this segment does NOT yet run the
                        // appearance integral Terra's does, so it carries `rough = 0` and shades as
                        // plain Lambert. Two scenes drawing one Earth differently is the very thing
                        // docs/63 exists to end — but the corridor's descent is not frame-reproducible,
                        // so a change here cannot be A/B'd until the fixed-pose rig (docs/63 item 1c)
                        // exists. Flagged in docs/46 rather than shipped unverified.
                        let sample = |dir: glam::DVec3| {
                            let p = sampler.sample(dir);
                            crate::terra::globe_mesh::SurfaceSample {
                                offset: p.offset
                                    + lift
                                    + r_draw * flat * (1.0 / 3.0 - dir.y * dir.y),
                                ..p
                            }
                        };
                        crate::terra::segment::fill_segment(
                            &mut verts,
                            up_b,
                            east_b,
                            north_b,
                            eye_body,
                            r_draw,
                            angle,
                            crate::terra::segment::SegmentRes::new(SEG_RINGS, SEG_SPOKES),
                            sample,
                        );
                    }
                    self.queue.write_buffer(
                        &self.cap_gpu.vertex_buf,
                        0,
                        bytemuck::cast_slice(&verts),
                    );
                    self.cap_verts = verts;
                    // Drawn through the GLOBE'S OWN conventions — the same focus-relative
                    // view_proj, the same spin rotation in the model, the same world-frame light
                    // and anchor — so the cap differs from the globe by sampling density alone
                    // and the cross-fade cannot shade one point two ways. The vertices are
                    // eye-relative in the body frame (subtracted in f64); the model adds the eye
                    // back as a translation built in f64 and cast once, so the absolute-f32
                    // residual stays inside the sub-pixel bound the arc floor itself is licensed
                    // by (see crate::arc's floor test).
                    let spin_m = Mat4::from_quat(glam::Quat::from_xyzw(
                        spin_rot.x as f32,
                        spin_rot.y as f32,
                        spin_rot.z as f32,
                        spin_rot.w as f32,
                    ));
                    let eye_spos = ((eye_w - focus) * ds).as_vec3();
                    write_space_uniform(
                        &self.queue,
                        &self.cap_uni,
                        view_proj,
                        Mat4::from_translation(eye_spos) * spin_m,
                        earth_light,
                        // Opaque: the cross-fade alpha went with the mesh it was fading against.
                        // `pretty_fade` stays — that is the docs/42 pretty-render blend, a different
                        // thing entirely from the globe/cap hand-off.
                        [1.0, 1.0, 1.0, pretty_fade],
                        [eye_disp.x as f32, eye_disp.y as f32, eye_disp.z as f32, 0.0],
                        self.air().seen_from(eye_w - focus, 1.0 / ds),
                        glow_of(&crate::planet::body("earth")),
                    );
                    corridor_cap = true;
                }
            }
            for (i, uni) in self.shell_unis.iter().enumerate() {
                let body_dir = crate::impact::fib_dir(i, SHELL_N); // this grain's fixed BODY direction
                let dir = spin_rot * body_dir; // its current WORLD direction (rotated by the spin)
                let u = dir.dot(spin_axis);
                let r_oblate =
                    (pretty_r_surf - 0.62 * shell_spacing) * (1.0 + flat * (1.0 / 3.0 - u * u)); // +f/3 equator, −2f/3 poles
                let pos_w = earth_center + dir * r_oblate;
                let hidden = crater_site.map_or(false, |s| (pos_w - s).length() < crater_r);
                let scale = if hidden { 0.0 } else { shell_grain_r }; // zero-scale ⇒ not drawn
                let spos = ((pos_w - focus) * pretty_scale).as_vec3();
                // Continents & oceans (docs/25): each grain samples the landmask at its fixed BODY direction
                // — so a continent is a property of the CRUST and CO-ROTATES with the planet (and with the
                // crater), rather than being painted world-fixed while the grains slide underneath. "Average
                // area particles": the grain is the mean of its ~10°×10° patch, nothing painted.
                let surf = crate::planet::earth_surface_material(body_dir);
                let m = &self.mats[materials::index_of(&self.mats, surf)];
                // RAYLEIGH (docs/26): the declared air scatters sunlight over this patch — a blue
                // veil (into the emissive channel: it IS added light) whose ground shows through
                // slightly reddened (two-way transmittance). All from the emergent pressure; an
                // airless world renders colorless by the same code.
                let v_dir = (eye_disp - (pos_w - focus) * display_scale()).normalize_or_zero();
                let mu_v = dir.dot(v_dir);
                let mu_s = dir.dot(sun_dir_earth);
                let cos_th = v_dir.dot(sun_dir_earth);
                let veil = crate::atmosphere::rayleigh_veil(
                    mu_v,
                    mu_s,
                    cos_th,
                    atm_tau_eff,
                    crate::atmosphere::SUN_GAIN as f64,
                    self.atm_twilight,
                );
                let tr = crate::atmosphere::rayleigh_transmit(mu_v, mu_s, atm_tau_eff);
                let tint = [
                    m.albedo[0] * tr[0],
                    m.albedo[1] * tr[1],
                    m.albedo[2] * tr[2],
                    1.0,
                ];
                write_space_uniform(
                    &self.queue,
                    uni,
                    view_proj,
                    Mat4::from_translation(spos) * Mat4::from_scale(Vec3::splat(scale)),
                    earth_light,
                    tint,
                    [veil[0], veil[1], veil[2], 1.0], // the sky, added over the ground,
                    AIRLESS,
                    NO_GLOW,
                );
            }
            // THE SUN: real matter (planet::sun), rendered where it actually is — a ~0.5° disk of
            // photosphere-temperature plasma (5,772 K → white, via the same incandescence law as hot
            // rock). It enters frame whenever the camera looks sunward — opposition geometry included —
            // because it is drawn at its position, not painted on a skybox.
            {
                let spos = ((r_bodies[0] - focus) * display_scale()).as_vec3();
                // Radius and photosphere temperature from the SUN'S OWN DEFINITION (assets/bodies/sun.json),
                // not repeated here. The ~0.53° disk seen from Earth is then emergent — it is a real sphere
                // of a real size at a real distance, so it grows on approach and shrinks from Mars without
                // anyone writing an angle down.
                let sun = crate::planet::body("sun");
                let sun_r_disp = (sun.radius() * display_scale()) as f32;
                // Colour from the declared photosphere temperature through the SAME incandescence law that
                // makes hot rock glow — a star is not a special case, it is matter at a temperature. At the
                // Sun's 5,772 K that lands on white, which is what the Sun actually looks like from space
                // (its blackbody peak is green; the integral is white — the yellow sun is an atmospheric
                // effect, seen from under the air). A cooler star now renders red WITHOUT new code.
                let photosphere = sun.layers.last().map(|l| l.t_outer).unwrap_or(5772.0);
                let glow = incandescence(photosphere as f32);
                write_space_uniform(
                    &self.queue,
                    &self.sun_uni,
                    view_proj,
                    Mat4::from_translation(spos) * Mat4::from_scale(Vec3::splat(sun_r_disp)),
                    earth_light,
                    [0.0, 0.0, 0.0, 1.0], // no reflectance — it is the illuminant
                    // The photosphere's radiance against the same reference every other glowing surface
                    // uses. This was the literal 4.6e4, worked out by hand from ~2e7 vs ~430 W/m²/sr —
                    // and `thermal_glow_gain(5772)` returns 46,530, so the law reproduces the number that
                    // was measured. One Stefan–Boltzmann for the Sun and for a magma ocean; any exposure
                    // set for sunlit surfaces saturates on both, which is what looking at them is like.
                    [
                        glow[0],
                        glow[1],
                        glow[2],
                        crate::blackbody::thermal_glow_gain(photosphere) as f32,
                    ],
                    AIRLESS,
                    NO_GLOW,
                );
            }
            // The BULK INTERIOR (the un-materialized deep Earth): an opaque sphere at the depth the
            // crater exposes — the top of the outer core — glowing at its real temperature (docs/25).
            // The planet is not hollow; through the crater you see molten interior, not far-side crust.
            {
                let ipos = ((earth_center - focus) * pretty_scale).as_vec3();
                // The interior must wear the SAME oblate figure as the shell, else at the post-impact
                // ~13% flattening the poles sink below a perfect 0.985 R sphere and the interior pokes
                // OUT through the crust at both poles (a render-truth bug). Ellipsoid: equator +f/3,
                // poles −2f/3 about the spin axis — one non-uniform scale, oriented to the spin axis.
                // docs/42: sized to the sub-scale body + faded with the blend while the GPU impact is live.
                let ir = (pretty_r_surf * 0.985) * pretty_scale * pretty_fade as f64;
                let ir_eq = (ir * (1.0 + flat / 3.0)) as f32;
                let ir_pol = (ir * (1.0 - 2.0 * flat / 3.0)) as f32;
                let align = glam::DQuat::from_rotation_arc(glam::DVec3::Z, spin_axis);
                // During a WHOLE-BODY giant impact the exposed interior is a MAGMA ocean (docs/42 Phase 2): a
                // hot self-lit orange ramping up as the crater opens, so the crater reads as a molten
                // post-impact Earth. A CAP impact (docs/39) leaves modern Earth's bulk intact and un-exposed —
                // its cool declared interior, not a global magma ocean (only the cap particles are hot).
                let (itint, iglow) = if self.sph_active && self.sph_cap.is_none() {
                    let g = 0.6 + 2.4 * self.gpu_crater_frac as f32; // brighter as the shock excavates
                    ([0.20, 0.09, 0.05, 1.0], [1.0, 0.42, 0.12, g])
                } else {
                    (self.interior_tint, self.interior_glow)
                };
                write_space_uniform(
                    &self.queue,
                    &self.interior_uni,
                    view_proj,
                    Mat4::from_translation(ipos)
                        * Mat4::from_quat(align.as_quat())
                        * Mat4::from_scale(Vec3::new(ir_eq, ir_eq, ir_pol)),
                    earth_light,
                    itint,
                    iglow, // outer-core iron: self-lit at its real temperature (magma while impacting),
                    AIRLESS,
                    NO_GLOW,
                );
            }
            // docs/42 Phase 4 — accreting MOONLET spheres: self-bound disk clumps resolve out of the ejecta into
            // growing rock spheres (borrowing the debris uni pool, unused while the GPU impact runs). Warm-tinted
            // — freshly accreted, still cooling. They grow as the clump gathers mass; the largest is the Moon.
            let n_moonlets =
                if self.sph_active && pretty_fade > 0.0 && !self.sph_snapshot.is_empty() {
                    let bodies = crate::gpu_sph::moonlet_bodies(&self.sph_snapshot);
                    let n = bodies.len().min(self.debris_unis.len());
                    for (uni, &(com_pos, radius, _mass)) in
                        self.debris_unis.iter().zip(bodies.iter()).take(n)
                    {
                        let spos = ((earth_center + com_pos - focus) * pretty_scale).as_vec3();
                        let r_disp = (radius * pretty_scale * 1.6) as f32 * pretty_fade;
                        write_space_uniform(
                            &self.queue,
                            uni,
                            view_proj,
                            Mat4::from_translation(spos) * Mat4::from_scale(Vec3::splat(r_disp)),
                            earth_light,
                            [0.45, 0.34, 0.28, 1.0], // cooling rock
                            [1.0, 0.55, 0.25, 0.5],  // a faint warm glow — recently molten,
                            AIRLESS,
                            NO_GLOW,
                        );
                    }
                    n
                } else {
                    0
                };
            // **MOONS ARE SOLID BODIES.** Each intact moon is ONE sphere at its position, and it stops
            // being drawn the moment it has struck Earth, because its matter is the planet's (or the
            // SPH field's) then, not a shell. What stood here drew each moon as 128 grain billboards, so a
            // moon "dropped as particles, not a sphere"; and the shatter-hide only ever caught moon 0,
            // so a second moon left an empty shell hanging on Earth while only
            // the first appeared to fragment. One rule, every moon.
            // Each moon is drawn from ITS OWN metadata — its own radius, its own tint, its own
            // materialised state. One sphere per moon (the first pool slot); the rest of the pool is
            // zeroed. A moon that has struck is not drawn at all: its matter is the debris field now.
            for (idx, uni) in self.moon_unis.iter().enumerate() {
                let k = idx / MOON_SHELL_N;
                let bi = 2 + k; // body index of this moon
                let meta = self.body_meta.get(bi);
                let visible = idx % MOON_SHELL_N == 0
                    && meta.map_or(false, |m| m.role == BodyRole::Moon && !m.materialized);
                if !visible {
                    write_space_uniform(
                        &self.queue,
                        uni,
                        view_proj,
                        Mat4::from_scale(Vec3::ZERO),
                        earth_light,
                        [0.0; 4],
                        [0.0; 4],
                        AIRLESS,
                        NO_GLOW,
                    );
                    continue;
                }
                let m = meta.unwrap();
                let mpos = ((r_bodies[bi] - focus) * display_scale()).as_vec3();
                let mr = (m.radius_m * display_scale()) as f32;
                let mlight = (sun - r_bodies[bi]).as_vec3().normalize();
                write_space_uniform(
                    &self.queue,
                    uni,
                    view_proj,
                    Mat4::from_translation(mpos) * Mat4::from_scale(Vec3::splat(mr)),
                    mlight,
                    m.tint,   // this moon's own reflectance
                    [0.0; 4], // intact body: reflected light only (its hot core is buried)
                    AIRLESS,
                    NO_GLOW,
                );
            }
            // GEOLOGIC moonlets: one grain ball per body at its true orbital radius. Orbital PHASE is
            // unresolvable at millennia-per-second (a moonlet completes ~10⁶ orbits per frame), so the
            // drawn angle is a slow golden-spaced drift — a liveliness cue, honestly not a phase.
            let mut debris_count = 0usize;
            if self.geologic {
                let rho = 2_900.0f64; // basalt bulk — the moonlets' crusts have long frozen (docs/27)
                for (i, m) in self.geo_moonlets.iter().enumerate() {
                    if i >= self.debris_unis.len() {
                        break;
                    }
                    let ang = 2.399963 * i as f64 + self.phys_clock * 0.15;
                    let dir = glam::DVec3::new(ang.cos(), ang.sin(), 0.0);
                    let pos_w = earth_center + dir * m.a;
                    let r_disp = ((3.0 * m.mass / (4.0 * std::f64::consts::PI * rho)).cbrt()
                        * display_scale()) as f32;
                    let fpos = ((pos_w - focus) * display_scale()).as_vec3();
                    let flight = (sun - pos_w).as_vec3().normalize();
                    write_space_uniform(
                        &self.queue,
                        &self.debris_unis[i],
                        view_proj,
                        Mat4::from_translation(fpos) * Mat4::from_scale(Vec3::splat(r_disp)),
                        flight,
                        self.moon_tint,
                        [0.0; 4], // crusted over: reflected light only (interior heat is sub-surface),
                        AIRLESS,
                        NO_GLOW,
                    );
                    debris_count += 1;
                }
            }

            let output = self
                .surface
                .acquire()
                .map_err(|e| JsValue::from_str(&format!("acquire frame failed: {e}")))?;
            let view = output.view();
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("orbit-frame"),
                });
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("orbit-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            // ★ **Space is BLACK.** This was a declared dark blue (0.01/0.01/0.03) —
                            // a painted colour with nothing emitting it, and now that the sky is
                            // derived it was also a floor under every night measurement: the first
                            // sky rig read 3.9/4.1/9.3 for a "black" sky and that was entirely this.
                            // What is left when nothing is drawn is nothing (Law V).
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.depth_view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                // THE SKY FIRST. Real stars at real positions; everything else paints over them. This
                // band's world frame is inertial, so the catalogue's own frame needs no rotation.
                if let Some(stars) = self.stars.as_ref() {
                    // The eye's REAL position relative to Sol, in parsecs — this is what makes the sky
                    // honest rather than a shell. Across the whole solar system it is ~1e-4 pc, so the
                    // parallax is correctly invisible; the machinery is the same one that would show a
                    // different sky from another star.
                    const PC_M: f64 = 3.085_677_581e16;
                    let eye_from_sol = (focus + eye_disp / display_scale()) - r_bodies[0];
                    let cam_pc = (eye_from_sol / PC_M).as_vec3();
                    stars.draw(
                        &self.queue,
                        &mut pass,
                        view_proj,
                        Mat4::IDENTITY,
                        eye_disp.as_vec3(),
                        cam_pc,
                        50_000.0,
                        self.config.width as f32,
                        self.config.height as f32,
                        80.0,
                        // The space band's camera floats between bodies, inside nobody's atmosphere.
                        None,
                    );
                }
                pass.set_pipeline(&self.pipeline);
                draw(&mut pass, &self.sun_uni, &self.sphere_gpu); // the Sun, where it really is
                                                                  // The rigid-Earth + moon spheres draw only when the GPU SPH impact is NOT running
                                                                  // (docs/33 stage 4c.4): with the deformable impact active, the particle field IS the planet.
                if !self.sph_active {
                    // Every moon's sphere slot; the write pass above zero-scaled the ones that have
                    // struck (invisible) and the unused pool entries, so no per-moon special case here.
                    for uni in self.moon_unis.iter() {
                        draw(&mut pass, uni, &self.sphere_gpu);
                    }
                    // Geologic moonlets (the only debris_unis writer outside the SPH moonlet pass).
                    for uni in self.debris_unis.iter().take(debris_count) {
                        draw(&mut pass, uni, &self.sphere_gpu);
                    }
                }
                // The pretty Earth shell (docs/42): the CPU scene always; the GPU-impact scene whenever the blend
                // isn't fully at the physics end (its grains were sized to the SPH body + faded by 1−blend above,
                // so they overlay the particle field and cross-fade to it).
                if !self.sph_active || self.render_blend < 1.0 {
                    // the glowing deep interior first (shows through the crater), then the crust shell over it
                    draw(&mut pass, &self.interior_uni, &self.sphere_gpu);
                    // **EARTH.** The definitive body — the same globe mesh, from the same shared builder,
                    // that Terra renders. What stood here was a 512-grain shell: a stand-in that made the
                    // planet look warty and, being its own render path, quietly gave this scene a different
                    // Earth from the one next door. Excavation is not this mesh's job — the impact resolves
                    // real particles at the impact site, and THEY are the matter (and the crater) there.
                    if let Some(globe) = self.globe_mesh.as_ref() {
                        // Skipped once the corridor cap is fully faded in and covers the view out
                        // past the horizon (ground_cap::cap_covers_view — the same rule Terra
                        // skips its globe by): the depth buffer cannot separate two copies of one
                        // surface in the final metres.
                        if !corridor_skip_globe {
                            pass.set_pipeline(&self.globe_pipeline);
                            draw(&mut pass, &self.globe_uni, globe);
                        }
                        pass.set_pipeline(&self.pipeline);
                        // The impactor, as the body it still is. Zero-alpha when it has come apart, at
                        // which point its particles are the matter and are already being drawn.
                        if impactor_fade > 0.0 {
                            draw(&mut pass, &self.impactor_uni, &self.sphere_gpu);
                        }
                    } else {
                        for uni in self.shell_unis.iter() {
                            draw(&mut pass, uni, &self.sphere_gpu); // no surface handed over yet
                        }
                    }
                    // accreting moonlet spheres (docs/42 Phase 4), from the disk's self-bound clumps
                    for uni in self.debris_unis.iter().take(n_moonlets) {
                        draw(&mut pass, uni, &self.sphere_gpu);
                    }
                }
                // The descent corridor's ground cap (built above): alpha-blended over the globe
                // through the fade band, the whole foreground below it. Drawn before the site's
                // billboards so the fine matter at the site depth-tests against the real ground.
                if corridor_cap {
                    pass.set_pipeline(&self.cap_pipeline);
                    draw(&mut pass, &self.cap_uni, &self.cap_gpu);
                }
                // GPU SPH particles: instanced billboards straight from the physics buffer (zero-copy).
                // Particles are drawn only once they ARE the matter. During the relax and the approach the
                // field exists — settled and waiting — but neither body has been touched, so drawing it
                // put a scatter of specks over two perfectly whole worlds.
                if self.sph_active && matches!(self.sph_phase, SphPhase::Dynamics) {
                    if let Some(sph) = self.gpu_sph.as_ref() {
                        if sph.count() > 0 {
                            pass.set_pipeline(&self.sph_pipeline);
                            pass.set_bind_group(0, &self.sph_cam.bind, &[]);
                            pass.set_vertex_buffer(0, sph.particle_buffer().slice(..));
                            pass.draw(0..6, 0..sph.count());
                        }
                    }
                }
                // docs/59 - the materialized site's fine matter (the declared ball and its
                // ground patch), instanced through the SAME billboard pipeline: one particle
                // representation, wherever fine matter comes from.
                if site_count > 0 {
                    if let Some(buf) = self.site_buf.as_ref() {
                        pass.set_pipeline(&self.sph_pipeline);
                        pass.set_bind_group(0, &self.site_cam.bind, &[]);
                        pass.set_vertex_buffer(0, buf.slice(..));
                        pass.draw(0..6, 0..site_count);
                    }
                }
            }
            self.queue.submit(std::iter::once(encoder.finish()));
            output.present();
            Ok(())
        }

        /// World metres spanned by one screen pixel at the focus body (the look target sits at the
        /// display origin, so the focal distance is exactly `base_distance·zoom` display units).
        /// Display units are metres·display_scale(), so divide back out to report a true metres/pixel -
        /// which the HUD renders as a km/AU scale bar. Honest live read of camera state; feeds the
        /// same scale bar as the terrain scene through `metres_per_pixel_at`.
        pub fn meters_per_pixel(&self) -> f64 {
            // While the arc drives, the focal distance is its camera-to-site distance; the HUD
            // scale bar then reads honestly all the way down to the surface framing. (Sean, upstream-8.)
            let dist_m = match self.arc.as_ref() {
                Some(a) => a.d_m,
                None => (self.camera.base_distance * self.camera.zoom) as f64 / display_scale(),
            };
            // SPACE_FOV_Y, not a bare 0.9 — the scale bar and the projection must read ONE field of view
            // (PR #88). His branch predates that fix, so the literal comes back on every merge; it is the
            // half `laws::fov_tests` cannot see, because this is not a `perspective_rh` call.
            crate::metres_per_pixel_at(dist_m, SPACE_FOV_Y as f64, self.config.height.max(1) as f64)
        }

        fn view_proj(&self) -> Mat4 {
            let aspect = self.config.width as f32 / self.config.height.max(1) as f32;
            let proj = Mat4::perspective_rh(SPACE_FOV_Y, aspect, 0.05, 100_000.0);
            // The look target is the focus body (display origin) plus the user's pan offset; the
            // eye keeps its orbit distance and angles around that target, so rotate/zoom and pan
            // compose without either changing the other's meaning.
            let target = self.camera.pan;
            let eye =
                self.camera.eye_dir() * (self.camera.base_distance * self.camera.zoom) + target;
            let view = Mat4::look_at_rh(eye, target, Vec3::Y);
            proj * view
        }
    }

    /// Generate + upload the material albedo and NORMAL arrays, returning views and a shared sampler.
    /// One function, so every surface in the engine samples the same texture set (Law II).
    fn upload_material_textures(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mats: &[materials::Material],
    ) -> (wgpu::TextureView, wgpu::TextureView, wgpu::Sampler) {
        let textures = texture::generate_all(mats);
        let (n_layers, mip_count) = (textures.len() as u32, textures[0].mips.len() as u32);
        let mk = |label: &str| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: texture::TEX_SIZE as u32,
                    height: texture::TEX_SIZE as u32,
                    depth_or_array_layers: n_layers,
                },
                mip_level_count: mip_count,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let (albedo_tex, normal_tex) = (mk("material-textures"), mk("material-normals"));
        for (layer, t) in textures.iter().enumerate() {
            for (which, mips) in [(&albedo_tex, &t.mips), (&normal_tex, &t.normal_mips)] {
                for (mip, data) in mips.iter().enumerate() {
                    let msize = (texture::TEX_SIZE >> mip) as u32;
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: which,
                            mip_level: mip as u32,
                            origin: wgpu::Origin3d {
                                x: 0,
                                y: 0,
                                z: layer as u32,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        data,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(4 * msize),
                            rows_per_image: Some(msize),
                        },
                        wgpu::Extent3d {
                            width: msize,
                            height: msize,
                            depth_or_array_layers: 1,
                        },
                    );
                }
            }
        }
        let view = |t: &wgpu::Texture| {
            t.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            })
        };
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("material-sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            ..Default::default()
        });
        (view(&albedo_tex), view(&normal_tex), sampler)
    }

    /// `surfaces` is `None` for scenes whose layout is the uniform alone (the space band draws bodies,
    /// not textured surfaces) and `Some` where the shader samples material relief. One function rather
    /// than two near-identical ones that would drift.
    /// A uniform slot on THE surface bind layout — the same one every scene uses.
    fn make_space_uniform(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        tex: &wgpu::TextureView,
        normal: &wgpu::TextureView,
        samp: &wgpu::Sampler,
    ) -> UniformSlot {
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("space-uniform"),
            size: std::mem::size_of::<SpaceUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("space-bind"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(tex),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(samp),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(normal),
                },
            ],
        });
        UniformSlot { buf, bind }
    }

    /// **A body's AIR, and where the eye stands in it** — everything the one scattering integral needs
    /// (docs/66). One value carries the whole atmosphere so that adding a property does not mean a new
    /// argument at every draw call; `write_space_uniform` unpacks it into the uniform slots that hold it.
    ///
    /// It grew the eye's stance when the ground stopped spending a closed form and started marching the
    /// real integral: an in-scatter along the eye→surface ray needs to know where the ray STARTS.
    #[derive(Clone, Copy, Debug)]
    struct Air {
        tau: [f32; 3],
        /// The one exposure every view of this world shares.
        gain: f32,
        /// The declared-ramp terminator softener the CLOSED FORM needs. The march does not: it gets
        /// twilight from the planet's own shadow. Kept for `space.wgsl`, which still spends the closed
        /// form on bodies drawn as flat-lit shells.
        twilight: f32,
        scale_height_m: f32,
        radius_m: f32,
        top_m: f32,
        /// The eye's local zenith from THIS body's centre (unit), and its altitude above this body's
        /// sea level (m). Both computed in f64 — see `Air::seen_from`.
        up: [f32; 3],
        alt_m: f32,
        metres_per_display: f32,
        /// ★★ **What this air SHINES on things** (docs/46 row 56) — `atmosphere::sky_light`, projected
        /// once per frame. It rides on `Air` because it IS a property of the air seen from the eye,
        /// exactly like the optical depth beside it: put anywhere else, a surface could be lit by a
        /// different sky from the one drawn above it.
        sky: crate::atmosphere::SkyLight,
    }

    impl Air {
        /// This air as seen from an eye `eye_rel` from the body's CENTRE, in display units. The altitude
        /// is formed in f64 and handed over as a metre count, never reconstructed from two near-equal
        /// f32 radii — a camera at head height is 3e-7 of Earth's radius, and that subtraction in f32
        /// returns noise where the answer should be.
        fn seen_from(mut self, eye_rel: glam::DVec3, metres_per_display: f64) -> Self {
            let r = eye_rel.length();
            let up = if r > 0.0 {
                (eye_rel / r).as_vec3()
            } else {
                glam::Vec3::Y
            };
            self.up = [up.x, up.y, up.z];
            self.alt_m = (r * metres_per_display - self.radius_m as f64) as f32;
            self.metres_per_display = metres_per_display as f32;
            self
        }
    }

    /// A body with NO declared atmosphere: zero optical depth and zero twilight. The shared Rayleigh
    /// model then returns exactly black with a knife-edge terminator — the airless Moon needs no special
    /// case, it just has no air.
    /// A body that does not glow — anything below visible incandescence.
    const NO_GLOW: [f32; 4] = [0.0, 0.0, 0.0, 0.0];

    const AIRLESS: Air = Air {
        sky: crate::atmosphere::SkyLight {
            ambient: [0.0; 3],
            gradient: [[0.0; 3]; 3],
        },
        tau: [0.0; 3],
        gain: crate::atmosphere::SUN_GAIN,
        twilight: 0.0,
        scale_height_m: 0.0,
        radius_m: 0.0,
        top_m: 0.0,
        // Never read: with tau = 0 the integral returns before it looks at any of this.
        up: [0.0, 1.0, 0.0],
        alt_m: 0.0,
        metres_per_display: 1.0,
    };

    /// What `camera_follow` is riding. An assembly the engine can point at — today that is anything in
    /// flight; when assemblies carry identity (docs/64) this is where a gun or a ship joins the list.
    #[derive(Clone, Copy, PartialEq)]
    enum RideSubject {
        /// Whichever body in flight is heaviest right now — survives a fragmenting subject.
        Heaviest,
        /// One body, by the engine's own id.
        Body(u64),
    }

    /// A seat on a moving actor: which actor, where you sit in ITS frame, and where you look.
    #[derive(Clone, Copy)]
    struct Ride {
        subject: RideSubject,
        back_m: f64,
        up_m: f64,
        side_m: f64,
        yaw: f64,
        pitch: f64,
    }

    impl Terra {
        /// ★★★ **PUT ARBITRARY MATTER ON THE GROUND AND LOOK AT IT** — native only.
        ///
        /// The emplacement already knows how to stand a body on Earth: `assembly::place_on_surface`
        /// supplies the transform, the uniform is written beside the surface it stands on, and the
        /// draw happens through the same pipeline the ground and the gun use. **Which** body is drawn
        /// there was the only thing hard-wired. This makes it a parameter.
        ///
        /// It exists so a simulation that is not a scene — a settling haystack, a heap, anything the
        /// engine can produce a mesh for — can be SEEN on the real Earth, with the real sky and the
        /// real sun, without inventing a second renderer to look at it through and without adding a
        /// third scene (`docs/46` row 14, `docs/65`: *"Do not add a third scene this way"*).
        ///
        /// ★ Native only, deliberately, exactly as [`Terra::set_draw_flora`] is: it must not become a
        /// scene verb. `laws::scene_api_tests` scans `web/src/*.ts`, so a
        /// `#[cfg(not(target_arch = "wasm32"))]` method is invisible to the ratchet — which is a reason
        /// to be careful with it, not a licence. The browser cannot call this and should not.
        ///
        /// The caller supplies vertices already in the emplacement's LOCAL frame, metres, `+Y` up —
        /// the same frame an assembly's own mesh is in, which is why a `pile` heap can be handed over
        /// unchanged.
        #[cfg(not(target_arch = "wasm32"))]
        /// ★ **Where the eye is, against the ground under it** — native only, a diagnostic.
        ///
        /// Returns `(alt_m, ground_m, eye_above_sphere_m)`. ★★ **`alt_m` is ALREADY ABOVE GROUND** —
        /// `fly_camera::view_basis` places the eye at `r + ground + alt_m·ds`, so a camera at `2.0` is
        /// two metres above the terrain, not two metres above the reference sphere. The first version
        /// of this accessor subtracted the ground from `alt_m` and duly reported a camera at Galway as
        /// "34 m inside the hill", which was an artefact of the accessor and not a fact about the eye.
        /// It is written down here because the mistake is easy and the units are not stated anywhere
        /// the caller can see them.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn eye_against_ground_m(&self) -> (f64, f64, f64) {
            let ground_m = self.ground_disp_at(self.fly.lat, self.fly.lon) / display_scale();
            (self.fly.alt_m, ground_m, ground_m + self.fly.alt_m)
        }

        /// ★★★ **WHERE THE SEGMENT'S TRIANGLES ACTUALLY ARE, RELATIVE TO THE EYE** — native only.
        ///
        /// Every hypothesis about the sky occlusion so far argued about what the mesh OUGHT to contain:
        /// its extent, its relief, the camera's height against it. None of them looked at the
        /// triangles. The probe that finally named the occluding pass worked by asking the FRAME
        /// rather than the source; this is the same move applied to the geometry.
        ///
        /// Returns `(n, max_elevation_deg, fraction_above_horizon)`. A ground disc that reaches the
        /// horizon and no further has a maximum elevation of about **zero** — every vertex at or below
        /// the eye's horizontal plane. Anything materially positive is ground drawn into the sky.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn segment_vertex_elevations(&self) -> (usize, f64, f64) {
            let Some(built) = self.segment_built else {
                return (0, 0.0, 0.0);
            };
            let ds = display_scale();
            let (up, _, _) = self.fly.frame();
            let ground0 = self.ground_disp_at(self.fly.lat, self.fly.lon);
            let r_disp = self.planet_radius * ds;
            let eye = up * (r_disp + ground0 + self.fly.alt_m * ds);
            let (mut max_deg, mut above) = (f64::NEG_INFINITY, 0usize);
            for v in &self.segment_verts {
                // Vertices are emitted relative to the build anchor (see `CapTierBuild::anchor`).
                let p = glam::DVec3::new(v.pos[0] as f64, v.pos[1] as f64, v.pos[2] as f64)
                    + built.anchor;
                let d = p - eye;
                let len = d.length();
                if !(len > 0.0) {
                    continue;
                }
                let elev = (d.dot(up) / len).clamp(-1.0, 1.0).asin().to_degrees();
                if elev > max_deg {
                    max_deg = elev;
                }
                if elev > 0.0 {
                    above += 1;
                }
            }
            let n = self.segment_verts.len();
            (
                n,
                if max_deg.is_finite() { max_deg } else { 0.0 },
                if n > 0 { above as f64 / n as f64 } else { 0.0 },
            )
        }

        /// ★ **HOW FAR FROM THE EYE DOES THE DRAWN GROUND RISE ABOVE IT** — native only, and the
        /// number the camera-footprint decision turns on. For each radius in `radii_m`, the highest
        /// drawn vertex within that HORIZONTAL distance of the eye, as metres above the eye (negative
        /// = all of it is below the eye), and how many vertices lie inside the radius. A footprint
        /// rule that takes the max over radius `R` would lift the eye by exactly `max(0, value at R)`
        /// — so this table IS the repercussion of each candidate radius, read off the artefact.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn segment_rise_within_m(&self, radii_m: &[f64]) -> Vec<(f64, f64, usize)> {
            let Some(built) = self.segment_built else {
                return radii_m.iter().map(|&r| (r, f64::NAN, 0)).collect();
            };
            let ds = display_scale();
            let (up, _, _) = self.fly.frame();
            let ground0 = self.ground_disp_at(self.fly.lat, self.fly.lon);
            let r_disp = self.planet_radius * ds;
            let eye = up * (r_disp + ground0 + self.fly.alt_m * ds);
            let mut out: Vec<(f64, f64, usize)> =
                radii_m.iter().map(|&r| (r, f64::NEG_INFINITY, 0)).collect();
            for v in &self.segment_verts {
                let p = glam::DVec3::new(v.pos[0] as f64, v.pos[1] as f64, v.pos[2] as f64)
                    + built.anchor;
                let d = p - eye;
                let rise_m = d.dot(up) / ds;
                let horiz_m = (d - d.dot(up) * up).length() / ds;
                for (r, best, n) in out.iter_mut() {
                    if horiz_m <= *r {
                        *n += 1;
                        if rise_m > *best {
                            *best = rise_m;
                        }
                    }
                }
            }
            out
        }

        /// The one surface rule at a point, at the model's floor: `(measured ground m, what the
        /// eye meets m, is a liquid, slope variance below the measurement)`. Native diagnostics.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn surface_probe(&self, lat: f64, lon: f64) -> (f64, f64, bool, f64) {
            let s = self.surface_here(lat, lon, GROUND_DETAIL_FLOOR_M);
            (s.elev_m, s.height_m, s.is_water, s.slope_var_below)
        }

        /// **The picture's ground against the ground things stand on, at one point** (native;
        /// docs/46 row 115): `(the generated relief a window texel `footprint_m` across
        /// carries, the relief `surface_here` answers at the model's floor, the most the two
        /// may differ, this body's surface gravity)`. The bound is the rungs the texel does not
        /// carry, each at its largest (`surface_detail::relief_rungs_bound_m`), asked with the
        /// inputs the surface rule itself used. `None` under a liquid.
        #[cfg(not(target_arch = "wasm32"))]
        pub(crate) fn picture_against_standing_ground(
            &self,
            lat: f64,
            lon: f64,
            footprint_m: f64,
        ) -> Option<(f64, f64, f64, f64)> {
            let picture = self.surface_over(lat, lon, Some(footprint_m), Some(footprint_m));
            let standing = self.surface_here(lat, lon, GROUND_DETAIL_FLOOR_M);
            if picture.is_water || standing.is_water {
                return None;
            }
            let (s_coarse, s_fine, _) = standing.slopes?;
            let stack = self.tiles.stack_at(lat, lon);
            let (rings, n_rings) = stack.datums();
            let known = self
                .heights
                .as_ref()
                .and_then(|h| h.answer_at(lat, lon, None));
            let datums: Vec<(f64, f64)> = rings[..n_rings]
                .iter()
                .chain(known.as_ref().map_or(&[][..], |a| &a.datums[..a.n_datums]))
                .copied()
                .collect();
            let water_idx = materials::index_of(&self.mats, "water");
            let inputs = |finest_m: f64| {
                Self::ground_relief_inputs(
                    &self.mats,
                    &self.detail,
                    self.cap_octave_budget,
                    self.surface_gravity,
                    standing.material,
                    water_idx,
                    self.raster_step_m(),
                    s_coarse,
                    s_fine,
                    finest_m,
                )
            };
            let bound = match inputs(GROUND_DETAIL_FLOOR_M) {
                None => 0.0,
                Some((mu, h_crit, all, fc, ff)) => crate::surface_detail::relief_rungs_bound_m(
                    self.raster_step_m(),
                    inputs(footprint_m).map_or(0.0, |i| i.2),
                    all,
                    mu,
                    h_crit,
                    fc,
                    ff,
                    &datums,
                ),
            };
            Some((
                picture.relief_m,
                standing.relief_m,
                bound,
                self.surface_gravity,
            ))
        }

        /// What the far field's finest level carries of the ground's shape: `(RMS of its
        /// texels' mean slope, RMS slope beneath a texel)`, over every texel. Native diagnostics.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn far_field_relief(&self) -> (f64, f64) {
            self.appearance_globe_look
                .as_ref()
                .map_or((0.0, 0.0), |g| g.relief)
        }

        /// ★ **THE TWO ANSWERS, INPUT BY INPUT** — native only. `ground_disp_at` (which places the
        /// eye, the flora and the cannon) and the mesh call the SAME `ground_relief_m`; if they
        /// disagree it is because they feed it different arguments. This returns, at the camera's
        /// own point, `(is_land, measured_m, model: (material, slope, base_m, relief_m),
        /// mesh: (material, slope, base_m))` so the differing argument can be named rather than
        /// argued about.
        #[cfg(not(target_arch = "wasm32"))]
        #[allow(clippy::type_complexity)]
        pub fn ground_relief_inputs_at_eye(
            &self,
        ) -> (bool, f64, (String, f64, f64, f64), (String, f64, f64)) {
            let (lat, lon) = (self.fly.lat, self.fly.lon);
            // Exactly what `ground_disp_at` feeds — the same call (the one surface rule, docs/46
            // row 93, at the model's floor), not a copy of its reasoning.
            let s = self.surface_here(lat, lon, GROUND_DETAIL_FLOOR_M);
            let slope = self.local_slope_at(lat, lon);
            let name = |i: usize| self.mats.get(i).map_or("?".to_string(), |m| m.id.clone());
            let (mi, ms, mb) = self.seg_relief_inputs;
            (
                !s.is_water,
                s.elev_m,
                (name(s.material), slope, s.base_feature_m, s.relief_m),
                (name(mi), ms, mb),
            )
        }

        /// The last segment rebuild's relief probe: `(measured, mesh generated, model generated,
        /// worst generated over the patch)`, metres. **If `worst generated` exceeds the camera's
        /// altitude, the eye is inside the DRAWN ground even though it is correctly above the
        /// MEASURED ground** (`docs/46` rows 52, 53).
        #[cfg(not(target_arch = "wasm32"))]
        pub fn segment_relief_probe_m(&self) -> (f64, f64, f64, f64) {
            self.seg_relief_probe
        }

        /// ★ **IS THE DRAWN GROUND A FIELD OF SPIKES?** — native only (docs/46 row 89). Robin, from a
        /// descent on the live site: *"there is an odd point where terrain becomes a bunch of very
        /// tall points rather than normal terrain, then as I move closer they resolve into hills."* A
        /// spike is a vertex whose height differs from a neighbour's by more than the ground between
        /// them could carry, so this walks the segment's own triangle edges and reports the steepest,
        /// how many exceed a slope of 1 (45°) and of 0.3, the mesh's nominal cell, and — for the
        /// higher end of the steepest edge — which term made it:
        /// `(n_edges, max_slope, n_over_1, n_over_0p3, cell_m, worst)` with
        /// `worst = [measured_m, generated_m, base_m, cell_m, slope, dh_m, run_m]`.
        #[cfg(not(target_arch = "wasm32"))]
        #[allow(clippy::type_complexity)]
        pub fn segment_spikes(&self) -> (usize, f64, usize, usize, f64, [f64; 10], [f64; 6]) {
            let Some(built) = self.segment_built else {
                return (0, 0.0, 0, 0, 0.0, [0.0; 10], [0.0; 6]);
            };
            let n = self.segment_verts.len();
            if n == 0 || self.seg_diag.len() != n {
                return (0, 0.0, 0, 0, built.cell_m, [0.0; 10], [0.0; 6]);
            }
            let ds = display_scale();
            let res = crate::terra::segment::SegmentRes::new(TERRA_SEG_RINGS, TERRA_SEG_SPOKES);
            let idx = crate::terra::segment::segment_indices(res);
            let at = |i: u32| {
                let v = &self.segment_verts[i as usize];
                glam::DVec3::new(v.pos[0] as f64, v.pos[1] as f64, v.pos[2] as f64) + built.anchor
            };
            let (mut edges, mut max_slope, mut over1, mut over03) =
                (0usize, 0.0f64, 0usize, 0usize);
            let mut worst = [0.0f64; 10];
            // The LOW end's own record, so a step can be blamed on the right vertex: `[measured_m,
            // generated_m, base_m, cell_m, slope, material]`.
            let mut worst_low = [0.0f64; 6];
            let mut edge = |a: u32, b: u32| {
                if a as usize >= n || b as usize >= n {
                    return;
                }
                let (pa, pb) = (at(a), at(b));
                let up = pa.normalize();
                let e = pb - pa;
                let dh = e.dot(up);
                let run = (e - up * dh).length();
                if !(run > 0.0) {
                    return;
                }
                let s = dh.abs() / run;
                edges += 1;
                if s > 1.0 {
                    over1 += 1;
                }
                if s > 0.3 {
                    over03 += 1;
                }
                if s > max_slope {
                    max_slope = s;
                    let (hi, low) = if dh > 0.0 { (b, a) } else { (a, b) };
                    let d = self.seg_diag[hi as usize];
                    let (la, lo) = crate::geo::lat_lon_from_dir(at(hi).normalize());
                    worst = [
                        d[0],
                        d[1],
                        d[2],
                        d[3],
                        d[4],
                        dh.abs() / ds,
                        run / ds,
                        la,
                        lo,
                        d[5],
                    ];
                    worst_low = self.seg_diag[low as usize];
                }
            };
            for t in idx.chunks_exact(3) {
                edge(t[0], t[1]);
                edge(t[1], t[2]);
                edge(t[2], t[0]);
            }
            (
                edges,
                max_slope,
                over1,
                over03,
                built.cell_m,
                worst,
                worst_low,
            )
        }

        /// How many of `points` the row-memoised sample answers differently from
        /// `appearance_point`, asked in the order given — for the test that the two are one
        /// function.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn appearance_by_row_disagreements(&self, points: &[(f64, f64)]) -> usize {
            let epoch = self.celestial_epoch_s();
            let by_row = self.appearance_point_by_row(epoch);
            points
                .iter()
                .filter(|&&(la, lo)| by_row(la, lo) != self.appearance_point(la, lo, epoch))
                .count()
        }

        /// The colour and material the far field shows at a point, and whether it is water there
        /// — the appearance rule itself, for a test to walk along.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn appearance_at(&self, lat: f64, lon: f64) -> ([f32; 3], bool) {
            let s = self.surface_at(lat, lon, None);
            let water_idx = materials::index_of(&self.mats, "water");
            let (albedo, _) = self.appearance_of(&s, lat, lon, self.celestial_epoch_s(), water_idx);
            (albedo, s.is_water)
        }

        /// The land-cover raster's size, `(columns, rows)`.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn landcover_size(&self) -> (usize, usize) {
            self.landcover.as_ref().map_or((0, 0), |r| (r.w, r.h))
        }

        /// **The shore, read from the triangles** (native only). Robin, 2026-11-02: *"it appears
        /// water rises above terrain in places, which of course physics forbids."* This walks every
        /// edge of the drawn segment and counts the places where a WATER vertex (the flat sea at
        /// sea level) stands higher than the LAND vertex it is joined to — the measurement that
        /// observation names — and, separately, how many land vertices the mesh puts BELOW the sea
        /// plane at all, and how deep.
        /// **The drawn mesh as one number**: `(vertices, FNV-1a of their bytes)`. Two builds that
        /// agree here drew the same surface bit for bit — how a change to HOW the mesh is computed
        /// is shown not to change WHAT it is (docs/46 row 99).
        #[cfg(not(target_arch = "wasm32"))]
        pub fn segment_mesh_digest(&self) -> (usize, u64) {
            let bytes: &[u8] = bytemuck::cast_slice(&self.segment_verts);
            let mut h = 0xcbf2_9ce4_8422_2325u64;
            for &b in bytes {
                h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
            }
            (self.segment_verts.len(), h)
        }

        #[cfg(not(target_arch = "wasm32"))]
        pub fn segment_shore(&self) -> ShoreProbe {
            let mut p = ShoreProbe::default();
            let Some(built) = self.segment_built else {
                return p;
            };
            let n = self.segment_verts.len();
            if n == 0 || self.seg_diag.len() != n {
                return p;
            }
            let ds = display_scale();
            let r_disp = self.planet_radius * ds;
            let exag = self.relief_exag.max(1e-12);
            let water_idx = materials::index_of(&self.mats, "water") as f64;
            let res = crate::terra::segment::SegmentRes::new(TERRA_SEG_RINGS, TERRA_SEG_SPOKES);
            let idx = crate::terra::segment::segment_indices(res);
            let at = |i: u32| {
                let v = &self.segment_verts[i as usize];
                glam::DVec3::new(v.pos[0] as f64, v.pos[1] as f64, v.pos[2] as f64) + built.anchor
            };
            // Height of a vertex above the sea-level sphere, in metres, as drawn.
            let height_m = |i: u32| (at(i).length() - r_disp) / ds / exag;
            let is_water = |i: u32| self.seg_diag[i as usize][5] == water_idx;
            for i in 0..n as u32 {
                let h = height_m(i);
                if is_water(i) {
                    p.water_verts += 1;
                } else {
                    p.land_verts += 1;
                    if h < 0.0 {
                        p.land_below_sea += 1;
                        if h < p.deepest_land_m {
                            p.deepest_land_m = h;
                            let (la, lo) = crate::geo::lat_lon_from_dir(at(i).normalize());
                            p.deepest_at = [la, lo];
                        }
                    }
                }
            }
            let sea_level_m = self.sea_level_m;
            let mut edge = |a: u32, b: u32| {
                if a as usize >= n || b as usize >= n || is_water(a) == is_water(b) {
                    return;
                }
                p.shore_edges += 1;
                let (w, l) = if is_water(a) { (a, b) } else { (b, a) };
                let step = height_m(w) - height_m(l); // > 0: the water stands above the land beside it
                if step <= 0.0 {
                    return;
                }
                let (la, lo) = crate::geo::lat_lon_from_dir(at(l).normalize());
                // Levelled water sits at its own `local_level`; inland water sits wherever the
                // elevation raster put it.
                let (wla, wlo) = crate::geo::lat_lon_from_dir(at(w).normalize());
                let levelled = crate::terra::hydro::local_level(wla, wlo, sea_level_m)
                    .is_some_and(|lvl| (height_m(w) - lvl).abs() < 1e-3);
                if levelled {
                    p.water_above_land += 1;
                    if step > p.max_step_m {
                        p.max_step_m = step;
                        p.max_step_at = [la, lo];
                        p.max_step_land_diag = self.seg_diag[l as usize];
                    }
                } else {
                    p.inland_above_land += 1;
                    if step > p.inland_max_step_m {
                        p.inland_max_step_m = step;
                        p.inland_max_step_at = [la, lo];
                    }
                }
            };
            for t in idx.chunks_exact(3) {
                edge(t[0], t[1]);
                edge(t[1], t[2]);
                edge(t[2], t[0]);
            }
            p
        }

        /// **What each datum says along a line from a point** (native only): the land mask, the
        /// shipped elevation raster, the streamed tile (if one covers the point) and what the MODEL
        /// answers for the ground there — one row per `step_m` along `bearing_deg`, `n` rows. Each
        /// row is `[lat, lon, mask_land (1/0), raster_m, tile_m (NaN if none), tile_weight,
        /// surface_m, ground_m]`: the raw datums, then the model's own two answers — the surface
        /// the eye meets (what the mesh draws and the camera stands on: the water at its level, or
        /// the ground) and the measured ground beneath it, unclamped (a sea floor is negative).
        #[cfg(not(target_arch = "wasm32"))]
        pub fn shore_transect(
            &self,
            lat: f64,
            lon: f64,
            bearing_deg: f64,
            step_m: f64,
            n: usize,
        ) -> Vec<[f64; 8]> {
            let b = bearing_deg.to_radians();
            (0..n)
                .map(|k| {
                    let d = k as f64 * step_m;
                    let la = lat + (d * b.cos() / self.planet_radius).to_degrees();
                    let lo = lon
                        + (d * b.sin() / (self.planet_radius * lat.to_radians().cos()))
                            .to_degrees();
                    let mask = self
                        .landmask
                        .as_ref()
                        .map(|r| r.land_at(la, lo))
                        .unwrap_or(false);
                    let raster = self.elevation.as_ref().map_or(f64::NAN, |r| {
                        r.elevation_m_at(la, lo, self.elev_range[0], self.elev_range[1])
                    });
                    let (tile, w) = self.tiles.elevation_m_at(la, lo).unwrap_or((f64::NAN, 0.0));
                    let s = self.surface_here(la, lo, GROUND_DETAIL_FLOOR_M);
                    [
                        la,
                        lo,
                        if mask { 1.0 } else { 0.0 },
                        raster,
                        tile,
                        w,
                        s.height_m,
                        s.elev_m,
                    ]
                })
                .collect()
        }

        pub fn set_emplaced_mesh(&mut self, mesh: &crate::mesher::Mesh) {
            if mesh.vertices.is_empty() || mesh.indices.is_empty() {
                self.cannon_gpu = None;
                return;
            }
            // Rebuilt rather than rewritten: the index buffer is immutable in `make_dynamic_mesh`, so
            // a different body is a different allocation. At a few thousand vertices per frame that is
            // cheap, and it is honest — a stale index buffer would draw the new vertices in the old
            // body's topology, which is the kind of picture that looks plausible and is not.
            let gpu = make_dynamic_mesh(
                &self.device,
                "terra-emplaced",
                mesh.vertices.len(),
                &mesh.indices,
            );
            self.queue
                .write_buffer(&gpu.vertex_buf, 0, bytemuck::cast_slice(&mesh.vertices));
            self.cannon_gpu = Some(gpu);
        }

        /// This world's air, as the shared Rayleigh model wants it: the optical depth derived from the
        /// DECLARED atmosphere's mass (a world never declares τ, and never declares surface pressure —
        /// both fall out of the air's own weight), at the one canonical exposure. A world with no
        /// atmosphere yields zeros here and renders with a hard terminator, correctly.
        fn air(&self) -> Air {
            Air {
                tau: [
                    self.air_column.tau[0] as f32,
                    self.air_column.tau[1] as f32,
                    self.air_column.tau[2] as f32,
                ],
                gain: crate::atmosphere::SUN_GAIN,
                twilight: self.atm_twilight as f32,
                scale_height_m: self.air_column.scale_height as f32,
                radius_m: self.air_column.radius as f32,
                top_m: self.air_column.top() as f32,
                sky: self.sky_light,
                ..AIRLESS
            }
        }
    }

    /// The twilight half-angle for a body: sqrt(2H/R), with H the scale height of the DECLARED air at
    /// this body's own surface gravity. No air ⇒ no twilight ⇒ a knife-edge terminator.
    /// A body's own thermal glow, ready for the uniform: the Planck colour of its declared surface
    /// temperature and the Stefan-Boltzmann radiance that goes with it. This is the whole of what the
    /// renderer needs to draw a magma ocean — the heat, not a picture of the heat.
    fn glow_of(body: &crate::planet::LayeredBody) -> [f32; 4] {
        let t = body.layers.last().map_or(0.0, |l| l.t_outer);
        let gain = crate::blackbody::thermal_glow_gain(t);
        if gain <= 0.0 {
            return NO_GLOW;
        }
        let c = crate::blackbody::blackbody_srgb(t);
        [c[0], c[1], c[2], gain as f32]
    }

    /// Earth's DEFINITIVE surface, handed over by the host once and reused by every draw. The scene
    /// does not own these continents — the body definition does; this is just the decoded copy.
    /// The one-line conservation audit of a materialized site for the HUD (docs/59: the ledger
    /// is surfaced, not implied): mass in and out, the release state or its stated residual,
    /// the angular-momentum drift against the relax's own bound, and where the thermal state
    /// came from.
    fn site_audit_line(site: &crate::site::MaterializedSite) -> String {
        let l = &site.ledger;
        let release = match site.release {
            crate::site::SiteRelease::Released(r) => format!(
                "released {:.1e} (bound {:.1e}{}) in {} iters",
                r.released_max_density_error,
                r.release_bound,
                if r.release_bound > crate::refine::RELEASE_DENSITY_ERROR {
                    ", the field's own scale mismatch at the stall"
                } else {
                    ""
                },
                r.iterations
            ),
            crate::site::SiteRelease::Unreleased {
                achieved,
                bound,
                iterations,
            } => format!(
                "UNRELEASED: exact split, density residual {achieved:.1e} over the {bound:.0e} \
                 bound after {iterations} iters (static site; the release gates dynamics)"
            ),
        };
        let hand = match site.hand_down {
            crate::site::HandDown::Declared => String::from("state from the definition"),
            crate::site::HandDown::Sampled {
                u_j_kg,
                peak_speed_ms,
                quiescent_speed_ms,
            } => {
                format!(
                    "u sampled from the quiet field: {u_j_kg:.2e} J/kg (peak {peak_speed_ms:.0} \
                     < v_q {quiescent_speed_ms:.0} m/s)"
                )
            }
        };
        let n_fine = site.particles.len() - site.fine_start;
        let am_drift = (l.after_relax.angular_momentum - l.before.angular_momentum).length();
        format!(
            "SITE MATERIALIZED: ball {} + patch {} fine, {} coarse guards · mass {:.4e} kg in, \
             {:.4e} kg out · |dL| {:.1e} (bound {:.1e}) · {} · {}",
            site.ball_children,
            n_fine - site.ball_children,
            site.fine_start,
            l.before.mass,
            l.after_relax.mass,
            am_drift,
            l.relax_am_bound,
            release,
            hand
        )
    }

    struct EarthSurface {
        landmask: Option<crate::terra::raster::Raster>,
        elevation: Option<crate::terra::raster::Raster>,
        landcover: Option<crate::terra::raster::Raster>,
        biome_mix: Vec<Vec<(usize, f32)>>,
        elev_range: [f64; 2],
        relief_exag: f64,
        /// The ocean's level above the datum sphere (docs/46 row 93).
        sea_level_m: f64,
    }

    fn write_space_uniform(
        queue: &wgpu::Queue,
        slot: &UniformSlot,
        view_proj: Mat4,
        model: Mat4,
        light: Vec3,
        tint: [f32; 4],
        emissive: [f32; 4],
        air: Air,
        glow: [f32; 4],
    ) {
        let u = SpaceUniforms {
            view_proj: view_proj.to_cols_array_2d(),
            model: model.to_cols_array_2d(),
            // .w = the twilight half-angle: how far past the geometric terminator the air is still lit.
            light_dir: [light.x, light.y, light.z, air.twilight],
            tint,
            emissive,
            atm: [air.tau[0], air.tau[1], air.tau[2], air.gain],
            glow,
            crater: [0.0; 4],
            crater2: [0.0; 4],
            eye_air: [air.up[0], air.up[1], air.up[2], air.alt_m],
            air2: [
                air.scale_height_m,
                air.radius_m,
                air.top_m,
                air.metres_per_display,
            ],
            sky_ambient: [
                air.sky.ambient[0],
                air.sky.ambient[1],
                air.sky.ambient[2],
                0.0,
            ],
            sky_grad_r: [
                air.sky.gradient[0][0],
                air.sky.gradient[0][1],
                air.sky.gradient[0][2],
                0.0,
            ],
            sky_grad_g: [
                air.sky.gradient[1][0],
                air.sky.gradient[1][1],
                air.sky.gradient[1][2],
                0.0,
            ],
            sky_grad_b: [
                air.sky.gradient[2][0],
                air.sky.gradient[2][1],
                air.sky.gradient[2][2],
                0.0,
            ],
        };
        queue.write_buffer(&slot.buf, 0, bytemuck::bytes_of(&u));
    }

    /// Blackbody-ish incandescence for a material at temperature `temp` (K): a self-emissive glow colour
    /// (rgb) and intensity (w), ramping dark→red→orange→yellow→white as rock heats past ~800 K. This is
    /// the visual "for free" from the thermal state — the render just reads the fragment's real temperature.
    fn incandescence(temp: f32) -> [f32; 4] {
        const GLOW_START: f32 = 800.0; // K — below this, rock shows no visible self-glow
        const WHITE_HOT: f32 = 3200.0; // K — ramp saturates to white here
        if temp <= GLOW_START {
            return [0.0, 0.0, 0.0, 0.0];
        }
        let x = ((temp - GLOW_START) / (WHITE_HOT - GLOW_START)).clamp(0.0, 1.0);
        // Red saturates first, then green (→orange/yellow), then blue (→white) — a coarse Planckian locus.
        let r = (x * 2.5).clamp(0.0, 1.0);
        let g = ((x - 0.25) * 2.0).clamp(0.0, 1.0);
        let b = ((x - 0.55) * 2.2).clamp(0.0, 1.0);
        // Intensity grows with temperature so the hottest fragments read brightest (Stefan–Boltzmann-ish).
        let intensity = (0.4 + 1.6 * x) * (x.max(0.05));
        [r, g, b, intensity]
    }

    fn build_space_pipeline(
        device: &wgpu::Device,
        bind_layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("space-shader"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(
                    include_str!("../../../shaders/tonemap.wgsl"),
                    include_str!("../../../shaders/space.wgsl")
                )
                .into(),
            ),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("space-pipeline-layout"),
            bind_group_layouts: &[bind_layout],
            push_constant_ranges: &[],
        });
        // Same vertex layout as the world mesh; the space shader only reads position + normal.
        const ATTRS: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Uint32, 4 => Float32];
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRS,
        };
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("space-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[vertex_layout],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        })
    }

    /// docs/43 Phase 3 — the Terra globe pipeline: the same vertex layout + bind layout as the space pipeline,
    /// but `globe.wgsl` (per-vertex biome colour + a cheap atmospheric limb) instead of the flat-tint shader.
    /// `blend` is REPLACE for the opaque globe and alpha-blending for the ground cap's cross-fade (Phase 5).
    fn build_globe_pipeline(
        device: &wgpu::Device,
        bind_layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
        blend: wgpu::BlendState,
    ) -> wgpu::RenderPipeline {
        build_globe_pipeline_for(device, bind_layout, format, blend, false)
    }

    /// The globe pipeline; `instanced` adds a second vertex buffer stepped once an instance —
    /// the matrix that stands one plant on its ground (`vs_instanced`, docs/73 step 4).
    fn build_globe_pipeline_for(
        device: &wgpu::Device,
        bind_layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
        blend: wgpu::BlendState,
        instanced: bool,
    ) -> wgpu::RenderPipeline {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("globe-shader"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(
                    include_str!("../../../shaders/tonemap.wgsl"),
                    include_str!("../../../shaders/atmos.wgsl"),
                    include_str!("../../../shaders/surface_normal.wgsl"),
                    include_str!("../../../shaders/globe.wgsl")
                )
                .into(),
            ),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("globe-pipeline-layout"),
            bind_group_layouts: &[bind_layout],
            push_constant_ranges: &[],
        });
        const ATTRS: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Uint32, 4 => Float32];
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRS,
        };
        const PLACE: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
            5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4];
        let place_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<[f32; 16]>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &PLACE,
        };
        let both = [vertex_layout.clone(), place_layout];
        let one = [vertex_layout];
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("globe-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some(if instanced { "vs_instanced" } else { "vs_main" }),
                compilation_options: Default::default(),
                buffers: if instanced { &both } else { &one },
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                // docs/43: NO culling — the fly camera looking down saw the front-facing globe triangles
                // culled (a growing black VOID at nadir on descent, the ~250 km bug). Convex globe → depth
                // alone occludes correctly; robust regardless of winding, extra fragments are cheap.
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        })
    }

    /// **Terra's ground pipeline** (docs/73 §2a): the same shader module and vertex layout as the
    /// globe pipeline, with `fs_ground` for the fragment — which reads the appearance pyramid bound at
    /// group 1 instead of the vertex's colour — so a ground mesh that carries shape only is lit by
    /// exactly the shading everything else gets.
    fn build_ground_pipeline(
        device: &wgpu::Device,
        bind_layout: &wgpu::BindGroupLayout,
        appear_layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ground-shader"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(
                    include_str!("../../../shaders/tonemap.wgsl"),
                    include_str!("../../../shaders/atmos.wgsl"),
                    include_str!("../../../shaders/surface_normal.wgsl"),
                    include_str!("../../../shaders/globe.wgsl")
                )
                .into(),
            ),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ground-pipeline-layout"),
            bind_group_layouts: &[bind_layout, appear_layout],
            push_constant_ranges: &[],
        });
        const ATTRS: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Uint32, 4 => Float32];
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRS,
        };
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ground-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[vertex_layout],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                // No culling, as the globe pipeline: the segment is convex and depth occludes it.
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_ground"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        })
    }

    /// The instanced particle pipeline for the GPU SPH impact (docs/33 stage 4c.4). One camera-facing
    /// billboard quad per particle, generated in the vertex shader; the instance buffer is the `sph_step.wgsl`
    /// particle buffer itself (48-byte stride, pos at offset 0, provenance u32 at offset 44). No mesh, no
    /// per-vertex buffer — the quad corners come from the vertex index.
    fn build_sph_pipeline(
        device: &wgpu::Device,
        bind_layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sph-render-shader"),
            source: wgpu::ShaderSource::Wgsl(
                include_str!("../../../shaders/sph_render.wgsl").into(),
            ),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sph-render-pipeline-layout"),
            bind_group_layouts: &[bind_layout],
            push_constant_ranges: &[],
        });
        // Instance-step layout over the SPH particle buffer: pos (vec3 @ 0) + provenance (u32 @ 44).
        const ATTRS: [wgpu::VertexAttribute; 2] = [
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Uint32,
                offset: 44,
                shader_location: 1,
            },
        ];
        let instance_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<crate::gpu_sph::SphParticle>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &ATTRS,
        };
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sph-render-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[instance_layout],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None, // billboards always face the camera
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        })
    }

    // ---------------------------------------------------------------------------------------------
    // docs/43 — Terra: a planet/terrain scene built from a DATA "world" (the first worlds-as-data scene).
    // Phase 1 renders the Earth as the reused grain shell, recolored by the loaded world + its declared
    // atmosphere; later phases add the raster surface sampler, the displaced globe mesh, and the fly camera.
    // ---------------------------------------------------------------------------------------------
    /// Default relief exaggeration if a world doesn't declare one (`surface.relief_exaggeration`). 1.0 = true
    /// scale. The globe mesh, ground cap, and camera floor all read the world's value so they stay one surface.
    /// **The surface at a point, by the one rule** (docs/46 row 93; [`Terra::surface_here`]): the
    /// measured ground, the relief the land generates below the datum, the water's level if any
    /// rests here, and what the eye meets — the water at its level, or the ground.
    #[derive(Clone, Copy, Debug)]
    pub(crate) struct SurfaceHere {
        /// Measured ground, metres above the datum sphere, UNCLAMPED (a sea floor is negative).
        pub elev_m: f64,
        /// The datum's feature size under the point: the raster step, or the tile's blend of it.
        pub base_feature_m: f64,
        /// Generated sub-datum relief, metres; 0 where water covers the point.
        pub relief_m: f64,
        /// The level of the water that would rest here, if any.
        pub level_m: Option<f64>,
        /// What the eye meets: the water's level, or ground + relief.
        pub height_m: f64,
        pub is_water: bool,
        /// The slope variance of the ground below what `elev_m` resolves, where the body's
        /// height field states it (rise over run squared, both axes summed); 0 under a liquid,
        /// and where a streamed ring measures the ground finer than the field does.
        pub slope_var_below: f64,
        /// The slope variance of the GENERATED rungs finer than the band limit this answer was
        /// asked at, down to the ground things stand on (`ground_relief_slope_var`); 0 where no
        /// relief was asked for over a footprint, and under a liquid.
        pub relief_slope_var_below: f64,
        /// What to add to `height_m` to read the ground's SLOPE for light: the body's height
        /// field reconstructed with a continuous slope, less the same samples as the ground
        /// reads them (`heights::Answer::lit_m`). 0 under a liquid, and on a body with a
        /// streamed tile set. Nothing stands on it (docs/46 row 102).
        pub lit_offset_m: f64,
        /// The material at the surface: water, or the class's dominant land constituent.
        pub material: usize,
        /// The land-cover class under the point (whatever rests on it) — the index of its declared
        /// mixture, which is what a footprint's colour is integrated from (docs/73).
        pub class: usize,
        /// `ground_slopes_at` here — `(raster, fine, trust)` — where the rule had to ask for it
        /// (land, with relief wanted); a caller that wants the slopes too reads them from here
        /// instead of asking again (the mesh did, per vertex: docs/46 row 99).
        pub slopes: Option<(f64, f64, f64)>,
        /// The footprint this answer was asked over, if one was (`surface_over`).
        pub footprint_m: Option<f64>,
    }

    /// What [`Terra::segment_shore`] reads off the drawn triangles (native diagnostics only).
    #[cfg(not(target_arch = "wasm32"))]
    #[derive(Clone, Copy, Debug, Default)]
    pub struct ShoreProbe {
        pub land_verts: usize,
        pub water_verts: usize,
        /// Land vertices drawn BELOW the sea-level sphere.
        pub land_below_sea: usize,
        pub deepest_land_m: f64,
        pub deepest_at: [f64; 2],
        /// Edges joining a water vertex to a land vertex.
        pub shore_edges: usize,
        /// Of those, the ones where a LEVELLED water end — the sea or a declared basin's lake, at
        /// its `terra::hydro::local_level` — is HIGHER than the land end. The gate's number: zero
        /// by construction once the water rests on the ground (docs/46 row 93).
        pub water_above_land: usize,
        pub max_step_m: f64,
        pub max_step_at: [f64; 2],
        /// The land end's `seg_diag` row at the worst step: [elev, relief, base, cell, slope, mat].
        pub max_step_land_diag: [f64; 6],
        /// The same, for INLAND water — a water-dominant land-cover class standing on ground
        /// above the local level, whose surface is the elevation raster's and has no level datum.
        /// Reported, not gated: it is the declared debt of row 93 (measured land cover and lake
        /// levels), and the shipped derived land cover classes coastal hills as water.
        pub inland_above_land: usize,
        pub inland_max_step_m: f64,
        pub inland_max_step_at: [f64; 2],
    }

    const TERRA_RELIEF_EXAG: f64 = 1.0;
    /// Ground-cap grid resolution per side (Phase 5). The vertex buffer is rebuilt each frame; the index buffer
    /// (fixed topology) is built once.
    /// **The space band's vertical field of view** (radians) — ONE definition, because it was written out
    /// twice: once building the projection and once in `meters_per_pixel`, the HUD's scale bar. Change one
    /// and the bar silently measures against a frustum the scene is not drawing, which is the quietest
    /// possible way for a readout to lie.
    ///
    /// Deliberately NOT shared with `fly_camera::DEFAULT_FOV_Y`, which is also 0.9. Two scenes asking "what
    /// field of view do I render at" are two questions that happen to have the same answer today; coupling
    /// them would assert that one scene's framing must follow another's. (Same trap as `MOONLET_UNIS_N` —
    /// see `merge-reports/2026-07-25-sean-reid.md`.)
    const SPACE_FOV_Y: f32 = 0.9;

    /// Terra's segment resolution is the SHARED one (`SEG_RINGS`/`SEG_SPOKES`) — two scenes drawing the
    /// same planet at two densities would be two Earths again, in the one place that is easiest to miss.
    const TERRA_SEG_RINGS: usize = SEG_RINGS;
    const TERRA_SEG_SPOKES: usize = SEG_SPOKES;
    /// How far past the horizon the segment reaches, so its rim is never a visible edge. Same job, and
    /// same value, as the cap's own margin — the geometry changed, the reason did not.
    const TERRA_SEG_MARGIN: f64 = 1.3;
    /// **How many octaves of generated relief a vertex may sum.** Set generously, because MEASUREMENT says
    /// it is nearly free — the octaves were not the cost, and assuming they were is the mistake this number
    /// records. Priced at 2 km over the Himalaya, paced to ~60 fps (`web/rig/terra_lod_cost.mjs`):
    ///
    /// ```text
    /// tiers  octaves   p50 frame
    ///   1      0        45.2 ms   <- the ladder as it shipped, before any of this
    ///   1      2        51.2 ms
    ///   1      6        50.1 ms
    ///   1     15        51.6 ms   <- fifteen octaves cost 14% over zero
    ///   2      4       126.5 ms
    ///   3      4       159.2 ms
    ///   4      4       642.5 ms
    /// ```
    ///
    /// So generated relief is cheap and TIERS are expensive: what costs frame time is rebuilding and
    /// re-uploading a 192² camera-relative mesh, which the engine was already doing once per frame for
    /// **45 ms** before this work — a pre-existing cost nobody had measured. The mesh, not the maths, is the
    /// budget.
    const TERRA_OCTAVE_BUDGET: f64 = 16.0;

    /// ★★ **THE FINEST GROUND THE MODEL COMMITS TO** (docs/46 row 53) — one centimetre.
    ///
    /// The ground's height at a coordinate is a fact about the world, so it cannot be band-limited by
    /// whatever mesh happens to be drawing it; it needs a length of its OWN. A centimetre is under the
    /// smallest thing that stands on it (a 0.35 m grass blade, rooted in a 15 mm crown), and the
    /// relief series converges — amplitude goes as wavelength, so truncating here leaves at most
    /// ~2.5 mm on the table. That bound is the reason this number is defensible rather than chosen:
    /// halving it changes the answer by less than the thing being placed.
    const GROUND_DETAIL_FLOOR_M: f64 = 0.01;

    /// **How many texels the appearance PATCH may hold** (docs/73 §2a) — a CEILING on memory, not
    /// a dial. The patch's window is subdivided until its texel is no coarser than the streamed
    /// tiles' pixel (`pyramid::Window::covering`), which over a 3 × 3 patch of 256-pixel tiles is
    /// roughly 590k texels divided by the cosine of the latitude, up to four times that from the
    /// power-of-two rounding; only past this many does the window coarsen by halves — a budget that
    /// coarsens the picture, never crops the ground. The build's cost is one surface query per texel
    /// and is paid in per-frame slices (`APPEARANCE_SLICE_MS`), so this bounds memory (nine bytes a
    /// texel on the device, with mips) and nothing else. docs/46 row 95 is why it is no longer 128².
    pub const APPEARANCE_PATCH_TEXELS: usize = 2048 * 1024;

    /// `a` less `b`: the up-to-four rects of `a` outside `b`, each non-empty. Texel-grid
    /// arithmetic for the appearance build, which integrates a coarser ring's tile only where
    /// the finer ring does not answer.
    fn rect_minus(
        a: crate::terra::pyramid::Rect,
        b: crate::terra::pyramid::Rect,
    ) -> Vec<crate::terra::pyramid::Rect> {
        a.minus(b)
    }

    /// **How much of one frame the patch build may take**, milliseconds. The build is one surface
    /// query per texel at the data's step — there is no cheaper correct answer and no probe grid to
    /// shrink (docs/46 row 95) — so the only honest variable is TIME: a slower machine pays the same
    /// texels over more frames and sees the same picture later, never a coarser one. Robin's rule,
    /// kept: *"naturally degrading on slower systems, built-in future-proofing for future
    /// platforms"* — the degradation is latency. Three milliseconds is a fifth of a 60 Hz frame; a
    /// rig sets 0 for unbounded (`set_appearance_slice_ms`).
    ///
    /// ★ Since docs/46 row 104 this is what a rig's FIXED slice starts from. A frame left to
    /// itself gives the build its measured headroom instead: [`FRAME_TARGET_MS`].
    /// The per-frame share of terrace smoothing (docs/46 row 96), ms — bands of held tiles
    /// re-smoothed with a landed neighbour as context, one frame's worth at a time.
    pub const TILE_SMOOTHING_SLICE_MS: f64 = 2.0;
    /// Frames with no height tile landing before the picture is rebuilt from the height field,
    /// and the most it waits while a stream keeps delivering (`Terra::advance_heights`). A
    /// rebuild is the mesh and the window's texels over the changed ground; a burst of tiles
    /// arrives over a few frames and should cost one.
    /// How many tiles of a body's height field a scene fetches before it has an answer
    /// everywhere: the finest level of at most this many is the one held whole, and the far
    /// field's grid (`terra::heights::Store::holding_whole`). Earth's 29.6 km level and the
    /// Moon's 7.6 km level are both eighteen.
    const HEIGHTS_WHOLE_TILES: u32 = 32;
    const HEIGHTS_SETTLE_FRAMES: u32 = 6;
    const HEIGHTS_WAIT_FRAMES: u32 = 30;
    const APPEARANCE_SLICE_MS: f64 = 3.0;
    /// **What a frame aims to take in all, ms, when the window build fills it** (docs/46 row
    /// 104). The bound is 33.3 ms (30 Hz on this workstation); the build takes what the frame
    /// has left under 25, so that it never causes a miss by itself: the 8 ms between are the
    /// margin for what a frame cannot know when it sizes the slice (the submit, the browser).
    /// The frame's own work comes first and is measured; the build is last and takes the rest.
    const FRAME_TARGET_MS: f64 = 25.0;
    /// What the window build gets on a frame that is already over the target, ms: it never
    /// stops, and it adds this at most to a slow frame.
    const APPEARANCE_SLICE_FLOOR_MS: f64 = 1.0;

    /// (fixed topology) is built once. **One resolution for every scene's SEGMENT** — Terra's descent and
    /// the space band's corridor build the same surface, by the same builder, at the same density
    /// (docs/63). Rings out from under the eye, spokes around it.
    const SEG_RINGS: usize = 96;
    const SEG_SPOKES: usize = 192;
    /// The finest REAL feature the elevation raster carries (m). Detail below this is not in the data,
    /// so it must come from the material — see the micro-relief in the cap sample.
    const RASTER_FEATURE_M: f64 = 20_000.0;

    #[wasm_bindgen]
    pub struct Terra {
        /// The ONE resolution controller (docs/49). `alt_m` is the distance to the SURFACE, so it is the
        /// right distance for the ground cap specifically — anything else drawn in this scene must ask
        /// with its OWN distance, never reuse this one (the spacewalk rule in `surface_detail`).
        detail: crate::resolution::ResolutionController,
        /// Where this scene's finished frames go — a canvas swapchain in the browser, an
        /// offscreen texture natively (`renderer::Target`, docs/69 §3).
        surface: crate::renderer::Target,
        device: wgpu::Device,
        queue: wgpu::Queue,
        config: wgpu::SurfaceConfiguration,
        depth_view: wgpu::TextureView,
        pipeline: wgpu::RenderPipeline,
        sphere_gpu: GpuMesh,
        shell_unis: Vec<UniformSlot>,
        shell_count: usize,
        // docs/43 Phase 3 — the displaced cube-sphere globe. Once a world with surface rasters loads, this
        // smooth mesh (land lifted by real elevation + biome-coloured, ocean cells at sea level with the water
        // material) replaces the grain shell for the scene. `None` until then (falls back to the grain shell).
        globe_pipeline: wgpu::RenderPipeline,
        /// WHICH defined body this scene placed. A scene positions a body and never defines one, but it
        /// does have to remember which one it put there — the render asks the definition for the body's
        /// own heat, and a magma-ocean world must not borrow modern Earth's daylit look.
        body_id: String,
        /// The real sky. Terra's world frame is Earth-FIXED, so the catalogue is rotated by Greenwich
        /// sidereal time each frame — which is what makes the stars wheel overhead, once per sidereal day.
        stars: Option<StarField>,
        /// **The air between the stars and the eye** (docs/66) — this body's own atmosphere, drawn as
        /// the light it scatters into each view ray. Not optional and not configurable: it reads
        /// `air_column`, so a world that declares no air draws nothing here.
        sky: SkyVeil,
        // docs/43 Phase 5 — the fine, camera-relative ground cap (rebuilt each frame under the camera) + its
        // alpha-blend pipeline, and a reused CPU vertex scratch buffer. Cross-faded with the globe by altitude.
        /// The ground tiers, OUTERMOST first — one mesh and one uniform slot each, all built by the same
        /// `build_cap` from the same `sample`, because a second cap builder would be a second answer to
        /// "what does the ground look like here".
        /// **THE one surface geometry** (docs/63, `terra::segment`): a sphere segment whose angular radius
        /// follows the camera — a chord underfoot, a hemisphere from orbit. `None` until built. While
        /// `surface_mode` is 0 this is unused and the scene draws globe + cap exactly as before, so the two
        /// can be compared on the same frame before either is deleted.
        segment_gpu: Option<GpuMesh>,
        segment_uni: Option<UniformSlot>,
        /// **The cannon, as geometry derived from its assembly** — built once from
        /// `Assembly::mesh`, so the picture and the mass come from the same statement of what is there.
        /// `None` until the gun is emplaced.
        cannon_gpu: Option<GpuMesh>,
        cannon_uni: Option<UniformSlot>,
        /// Where the gun stands: (lat, lon, bearing). The scene's whole contribution — placement.
        cannon_at: Option<(f64, f64, f64)>,
        /// **The plants standing near the eye, as one mesh.** Rebuilt only when the ground under the
        /// camera has actually moved, the same rule the segment uses: re-derive when re-deriving would
        /// change something.
        flora_gpu: Option<GpuMesh>,
        /// The buffers the NEXT plant mesh is written into while this one is drawn; the two swap.
        flora_spare: Option<GpuMesh>,
        /// The plants being built, when a build is under way. See [`FLORA_SLICE_MS`].
        flora_filling: Option<FloraFilling>,
        /// The mesh drawn is a cache of an answer that has changed (a plant was damaged, the
        /// season was pinned): build again even though the eye has not moved.
        flora_stale: bool,
        flora_slice_ms: f64,
        /// The plant build's stage as the last frame's slice began ×10 + as it ended
        /// (1 siting, 2 placing, 3 handing to the device, 0 none): for rigs.
        flora_stage_code: f64,
        /// Draw the plants as instances of one mesh a kind (the default), or as one mesh with
        /// every plant's vertices placed in it — the reference the instances are held to.
        flora_instanced: bool,
        /// The ground mesh owed a rebuild by tiles that landed or were smoothed.
        mesh_owed: Settling,
        flora_pipeline: wgpu::RenderPipeline,
        /// One mesh a kind of plant, on the device, for the season in `flora_kind_season`.
        flora_kind_gpu: Vec<GpuMesh>,
        flora_kind_season: Option<u64>,
        /// One matrix a plant standing, grouped by kind: `flora_places_of[k]` is kind `k`'s
        /// (first, count) in it.
        flora_places: Option<wgpu::Buffer>,
        flora_places_of: Vec<(u32, u32)>,
        /// Bytes the last plant build handed to the device.
        flora_device_bytes: u64,
        flora_built_frames: usize,
        /// Milliseconds the plant mesh now drawn took to build, over all its frames.
        flora_built_ms: f64,
        /// What the plants took of this frame, ms — the ground mesh's slice is shortened by it.
        flora_spent_ms: f64,
        flora_uni: Option<UniformSlot>,
        flora_kinds: Vec<crate::terra::flora::Kind>,
        /// What the current flora mesh was built FROM — the cache key that decides when it is stale.
        flora_at: Option<crate::terra::flora::Built>,
        /// Where the flora mesh's vertices are measured FROM (display units).
        flora_anchor: glam::DVec3,
        /// What the CPU said it uploaded for the flora, and the device's own answer when it arrives —
        /// the comparison the flora defect is bisected to (docs/46 row 50, docs/68 §6b).
        flora_indices: crate::renderer::Uploaded,
        flora_verified: bool,
        flora_readback: Option<crate::renderer::Readback>,
        flora_readback_begun: bool,
        /// The sky's light this frame, and what it was computed FOR — a cache that names its own
        /// inputs, the lesson of `flora::Built` (docs/46 row 52).
        sky_light: crate::atmosphere::SkyLight,
        /// ★★★ **WHAT IMPACTS HAVE BROKEN** (docs/70, docs/46 row 57). Divergences from the rule, not
        /// a list of plants: an untouched meadow costs nothing to remember, and a clump a meteor went
        /// through is one entry. This is what `containment::Contents` was built for and what
        /// `instance::Damage` was built to hold.
        flora_damage: crate::containment::Contents,
        sky_light_for: Option<(f32, f32, f32, f32)>,
        /// Negative control for native tests (`set_draw_flora`); always true in the browser.
        draw_flora: bool,
        /// Where the drawn meadow ENDS: how far the farthest resolved plant stands from the eye's ground
        /// point (m), and the cap the renderer scanned out to (m). A count and a cap both read healthy
        /// while the picture showed a disc of plants with a cliff at its rim (docs/46 row 88).
        flora_far_m: f64,
        flora_cap_m: f64,
        /// Native-only negative control (`pin_plant_season`): hold the plants at this season instead
        /// of the one the model derives, so a frame can be compared with itself at the same instant
        /// with only the pigment changed (docs/46 row 58). Always `None` in the browser.
        plant_season_pin: Option<f64>,
        segment_verts: Vec<Vertex>,
        /// What the segment's mesh currently HOLDS — the same cache-of-the-view rule the ground tiers use
        /// (`ground_cap::tier_is_current`), on the one mesh instead of a ladder of them. The LIFT term is
        /// 0 here and always will be: a depth-fight allowance exists only to separate two meshes drawn
        /// over each other, and there is one.
        segment_built: Option<crate::terra::ground_cap::CapTierBuild>,
        /// What the vertex buffer on the device holds — the mesh being DRAWN. It is `segment_built`
        /// except while the surface has changed under it and its successor is still being filled.
        segment_drawn: Option<crate::terra::ground_cap::CapTierBuild>,
        /// The mesh being filled, a slice a frame (docs/46 row 99).
        segment_filling: Option<SegmentFilling>,
        /// Counts every time the surface changed under the mesh; a fill that started before the
        /// latest change is drawn when whole and then built again.
        segment_epoch: u64,
        /// Milliseconds of surface sampling a frame may spend on the mesh; 0 = the whole mesh in
        /// the frame that asks for it. See [`MESH_SLICE_MS`].
        mesh_slice_ms: f64,
        /// Whether a world with real surface rasters has loaded — the signal that used to be carried by
        /// `globe_mesh.is_some()`, back when a globe mesh existed to ask about. Below it, the Phase-2
        /// grain shell stands in for a body with no surface data.
        surface_loaded: bool,
        /// **Measured elevation streamed by necessity** (`terra::tiles`, docs/46 row 27). The shipped
        /// global raster is 19.5 km per texel, which is why the ground goes flat below ~20 km altitude;
        /// this holds the metres-per-pixel tiles for the patch the camera is actually over. Empty until a
        /// host feeds it, and the scene renders exactly as before when it is empty.
        tiles: crate::terra::tiles::TileStore,
        /// **The body's own height field**, as far as its levels have arrived (docs/73 §8.3,
        /// docs/46 row 101). Where it answers, it is the ground beneath the streamed rings; until
        /// its coarsest level is whole the shipped raster is.
        heights: Option<crate::terra::heights::Store>,
        /// The ground that height tiles changed and the picture has not caught up with,
        /// `(south, north, west, east)` degrees, with the frames since the last one landed and
        /// since the first.
        heights_landed: Vec<(f64, (f64, f64, f64, f64))>,
        heights_quiet_frames: u32,
        heights_waiting_frames: u32,
        /// Whether the far field was built from the height field's coarsest level yet.
        heights_in_far_field: bool,
        /// Where this body's data is served from, by its definition: the height pyramid's
        /// folder and the finer tile set's root. The host is told whole URLs and nothing else.
        heights_url: Option<String>,
        tiles_url: Option<String>,
        /// Whether a liquid rests on this body at all (its definition's `dry` says not).
        has_liquid: bool,
        /// Whether the pyramid's manifest was answered (read, or not there), and the height
        /// tiles the server did not have, which are not asked for again.
        heights_manifest_answered: bool,
        heights_refused: std::collections::HashSet<crate::terra::heights::TileKey>,
        /// **The body's measured surface cover** (docs/73 §8.8), as the heights are held: where
        /// it is served, whether its manifest was answered, the store once it was read, the
        /// tiles the server did not have, and each channel's mixture: by name as the
        /// definition states them, and by the manifest's channel order once that is known.
        cover_url: Option<String>,
        cover_manifest_answered: bool,
        cover: Option<crate::terra::cover::Store>,
        cover_refused: std::collections::HashSet<crate::terra::heights::TileKey>,
        cover_mix: std::collections::HashMap<String, Vec<(usize, f32)>>,
        cover_kinds: Vec<Vec<(usize, f32)>>,
        /// The ground cover tiles have landed over and the picture has not caught up with,
        /// and the frames since the last landed and since the first.
        cover_landed: Vec<(f64, f64, f64, f64)>,
        cover_quiet_frames: u32,
        cover_waiting_frames: u32,
        /// Whether the far field was built with the cover's whole level in hand.
        cover_in_far_field: bool,
        /// Where the eye was last frame, for [`heights_wanted`](Self::heights_wanted):
        /// latitude, longitude, altitude (m) and the angle one pixel subtends.
        heights_eye: (f64, f64, f64, f64),
        /// The instant the SKY is drawn for, when something has pinned it — see `celestial_epoch_s`.
        /// `None` means the wall clock, which is the shipping behaviour.
        epoch_s: Option<f64>,
        relief_exag: f64,
        mats: Vec<materials::Material>,
        fly: crate::terra::fly_camera::FlyCamera,
        planet_radius: f64,
        /// **This body's own gravity at its surface** (m/s²), from its matter (`gravity_at` its
        /// radius), set when the world loads. The ground's relief law reads it: how tall a bank
        /// stands depends on the weight it carries, and 9.81 on every body was Earth's number on
        /// the Moon (docs/46 rows 113, 115).
        surface_gravity: f64,
        /// ★ **This body's air, held once** (docs/66) — the optical depth of its whole column, its scale
        /// height, and the surface it stands on. The sky, the aerial perspective over the ground and
        /// the blue marble all read THIS, so they cannot disagree about what the atmosphere is.
        air_column: crate::atmosphere::AirColumn,
        atm_twilight: f64,
        world_name: String,
        // docs/43 Phase 2 — the baked surface rasters (land mask, elevation+bathymetry, land-cover biome) and
        // the biome-index → material-index map. `None` until a world with surface rasters is loaded.
        landmask: Option<crate::terra::raster::Raster>,
        elevation: Option<crate::terra::raster::Raster>,
        landcover: Option<crate::terra::raster::Raster>,
        elev_range: [f64; 2],
        biome_mix: Vec<Vec<(usize, f32)>>, // land-cover class → material mixture
        // **Matter in flight — the ENGINE's operation, not a Terra feature** (docs/59). Terra's whole
        // contribution is the button that declares initial conditions and the draw that presents the
        // result; everything between is `flight::Flight` running the same code the ground patch runs.
        flight: crate::flight::Flight,
        /// Shots fired from this scene's cannon — a counter for the HUD and the rig, not physics.
        cannon_shots: u32,
        /// Wall-clock stamp of the last frame, so the flight advances in real seconds.
        last_frame_s: f64,
        /// The scene-agnostic renderer for whatever the engine is holding (`render::MatterField`).
        matter: MatterField,
        /// **A camera pose supplied from OUTSIDE**, if anything is driving one (Robin: feed the engine
        /// coordinates and FOV; let something else — another thread — decide position and framing). When
        /// set it is the authority for this frame: `fly` is synced from it so the HUD, the ground cap and
        /// the LOD blend all still read one altitude, and `None` hands control back to the fly camera.
        cam_pose: Option<([f64; 3], [f64; 3], [f64; 3], f64, f64)>, // eye, forward, up, fov_y, alt_m
        /// Where the eye actually WAS last frame, metres from the planet centre — the start of
        /// the shell's swept resolve, so a fast camera cannot tunnel through the surface skin.
        last_eye_m: Option<glam::DVec3>,
        /// `(measured_m, mesh_generated_m, model_generated_m, worst_generated_m)` from the last
        /// segment rebuild — see the relief probe in `build_segment` (docs/46 rows 52, 53).
        seg_relief_probe: (f64, f64, f64, f64),
        /// The INPUTS the mesh fed `ground_relief_m` at the probe point: `(material, slope,
        /// base_feature_m)` — so they can be held against the inputs `ground_disp_at` feeds the same
        /// function at the same point. Diagnostic; native only reads it.
        seg_relief_inputs: (usize, f64, f64),
        /// Per-vertex record of the last segment rebuild, in emission order:
        /// `[measured_m, generated_m, base_m, cell_m, slope]`. Read by `segment_spikes` (native
        /// only): the spike Robin saw on a descent (docs/46 row 89) is a vertex whose height differs
        /// from its neighbours' by more than the ground between them could carry, and this says which
        /// term put it there instead of leaving it to be argued.
        seg_diag: Vec<[f64; 6]>,
        /// The body's ocean surface, metres above its datum sphere (docs/46 row 93; the body
        /// definition's `sea_level_m`, 0 for Earth). The water rests on the ground up to it.
        sea_level_m: f64,
        /// What the camera is riding, if anything (`camera_follow`).
        ride: Option<Ride>,
        /// Rig knobs for PRICING the ground ladder: how many tiers to build, and how many octaves of
        /// generated relief each vertex may sum. Both cost frame time and both buy detail, and the only way
        /// to know the exchange rate is to move one at a time (gpu-perf §5).
        cap_octave_budget: f64,
        /// How long one frame may spend building the appearance patch, ms (`APPEARANCE_SLICE_MS`;
        /// 0 is unbounded, for rigs that want the patch complete before they read it).
        appearance_slice_ms: f64,
        /// The frame total the window build fills up to, ms; `None` when a rig has fixed the
        /// slice ([`FRAME_TARGET_MS`]).
        appearance_frame_target_ms: Option<f64>,
        /// When this frame began (s), how long the last frame ran AFTER its window build (ms),
        /// and the last frame's phases, ms: before the surface, tile and height housekeeping,
        /// the mesh, the window build, after it, and the slice the build was given.
        frame_started_s: f64,
        frame_after_ms: f64,
        frame_phases_ms: [f64; 6],
        /// Of the time before the surface: the camera against the ground, the plants, the sun
        /// and sky, and asking for the tile patch.
        frame_pre_ms: [f64; 4],
        /// ★★★ **THE GROUND'S APPEARANCE, PER PIXEL FOOTPRINT, ANCHORED TO THE WORLD** (docs/73
        /// §2a, docs/46 row 91; `terra::pyramid`). The segment mesh carries shape only; its colour,
        /// roughness and grain layer are read per fragment from these two pyramids — the globe (the
        /// shipped rasters' own grid) and the patch (a window over the streamed tiles, every texel
        /// the appearance integral over the measured ground inside it) — at the footprint each pixel
        /// sees. Robin: *"Everything must change based on POV of camera in the renderer, all fed
        /// from model/assembly properties."*
        appearance: AppearanceGpu,
        /// The pipeline that reads them: `globe.wgsl`'s `fs_ground`.
        ground_pipeline: wgpu::RenderPipeline,
        /// The kinds of ground the pyramids' probes answer with (`appearance::Kinds`): this world's
        /// land-cover class mixtures, in class order, then open water as the last entry.
        kinds: Vec<Vec<(usize, f32)>>,
        /// **The patch pyramid, under construction or complete** (`pyramid::Build`): its texels are
        /// built a slice per frame as tiles land, and it is kept natively so a test can ask a texel
        /// what it holds.
        appearance_build: Option<crate::terra::pyramid::Build>,
        /// What the patch is built OVER — its window and the day (season): the key whose change
        /// opens a new build (the lesson of `flora::Built`, docs/46 row 52). The tiles are not in
        /// the key: a tile landing adds work to the build in hand rather than replacing it.
        appearance_build_key: Option<(crate::terra::pyramid::Window, i64)>,
        /// A window being made ready to open, and its day.
        appearance_filling: Option<(crate::terra::pyramid::Filling, i64)>,
        /// When the window being made ready was begun (s), and the frames it has had.
        appearance_fill_began: (f64, u32),
        /// The last frame's window build, ms: the opening's upload, sampling, passing what was
        /// sampled to the window being made ready, and the upload of what changed.
        appearance_trace: [f64; 4],
        /// The window the shader was last told of: where it lies, its size and levels, the
        /// level shown — as written by [`write_appear_uniform`](Self::write_appear_uniform).
        appear_written: std::cell::Cell<[[f32; 4]; 3]>,
        /// What a build slice spends after its sampling stops, as a share of the sampling.
        appearance_tail_ratio: f64,
        /// **How far from the point under the eye the frame's farthest ray meets the ground**,
        /// metres along it; `None` when a ray of the frame does not come down within reach
        /// (a view toward the horizon). The window samples the ground inside it first
        /// (docs/46 row 107): an order, never a choice of what is built.
        appearance_view_reach_m: Option<f64>,
        /// The adapter this scene's device came from, as it names itself: every device
        /// measurement prints it (two cards in one machine cannot be told apart otherwise).
        adapter_name: String,
        /// The tiles whose ground the build in hand has integrated or queued.
        appearance_tiles_built: std::collections::HashSet<crate::terra::tiles::TileId>,
        /// The ground of the window in hand that it did not take from the window before: work
        /// for the body's height field if no ring tile measures ground there (docs/46 row 102).
        appearance_field_todo: Vec<crate::terra::pyramid::Rect>,
        appearance_build_stats: PatchBuildStats,
        /// The window `appearance_build` is over while its textures are still being filled; the
        /// pyramid bound meanwhile is the one before it.
        appearance_opening: Option<PatchOpening>,
        /// Frames of terrace smoothing since the mesh last followed it (`advance_tile_smoothing`).
        frames_since_tile_rebuild: u32,
        /// The day the globe pyramid's season was taken for.
        appearance_globe_key: Option<i64>,
        /// The globe's finest level, kept for a new window's unbuilt texels (see [`GlobeLook`]).
        appearance_globe_look: Option<GlobeLook>,
        /// Measured: the last patch build (ms, texels) and the last globe build (ms).
        appearance_cost: (f64, usize, f64),
        /// Diagnostic: skip UPLOADING and DRAWING the engine's matter while still simulating it. The
        /// physics and the render path both scale with the same number, so measuring either one alone is
        /// impossible without a knob that moves one and not the other (the gpu-perf rule: price a stage,
        /// do not delete it and re-time the whole). A rig switch, not a feature.
        draw_matter: u32, // 0 = neither, 1 = upload only, 2 = upload + draw
        /// Reused per-frame scratch for the engine's matter: a render loop that allocates and frees these
        /// every frame churns megabytes a second for nothing.
        drawn_buf: Vec<Drawn>,
        inst_buf: Vec<GpuParticle>,
        /// The placed body's own matter and air, resolved ONCE. `planet::body()` deserializes its JSON on
        /// every call, and the flight step was calling it every frame — rebuilding the planet, in full,
        /// to ask what gravity is.
        flight_env: crate::flight::PlanetAir,
    }

    /// Native diagnostics for the appearance pyramid (docs/73) — a plain impl, because their
    /// answers are tuples `wasm_bindgen` cannot describe and a test is their only caller.
    #[cfg(not(target_arch = "wasm32"))]
    impl Terra {
        /// **The mesh's own band limit in metres of height**: the largest and the mean change of
        /// MEASURED elevation between two vertices joined by an edge of the drawn segment. A linear
        /// mesh interpolates between its vertices, so this is how far its surface can stand from the
        /// data between them — and, through an oblique view ray, how far sideways a pixel's ground
        /// point can move when the mesh is re-centred (the camera-move gate's geometric residual).
        pub fn segment_height_step_m(&self, within_m: f64) -> (f64, f64) {
            let n = self.segment_verts.len();
            let Some(built) = self.segment_built else {
                return (0.0, 0.0);
            };
            if n == 0 || self.seg_diag.len() != n {
                return (0.0, 0.0);
            }
            let res = crate::terra::segment::SegmentRes::new(TERRA_SEG_RINGS, TERRA_SEG_SPOKES);
            let idx = crate::terra::segment::segment_indices(res);
            // Only the ground within `within_m` of the segment's centre — the part in a frame — not
            // the horizon, where the cells are kilometres and a mountain range sits in one step.
            let near = |i: u32| {
                let v = &self.segment_verts[i as usize];
                let p = glam::DVec3::new(v.pos[0] as f64, v.pos[1] as f64, v.pos[2] as f64)
                    + built.anchor;
                p.normalize().angle_between(built.center) * self.planet_radius <= within_m
            };
            let (mut max, mut sum, mut count) = (0.0f64, 0.0f64, 0usize);
            let mut edge = |a: u32, b: u32| {
                if (a as usize) < n && (b as usize) < n && (near(a) || near(b)) {
                    let d = (self.seg_diag[a as usize][0] - self.seg_diag[b as usize][0]).abs();
                    max = max.max(d);
                    sum += d;
                    count += 1;
                }
            };
            for t in idx.chunks_exact(3) {
                edge(t[0], t[1]);
                edge(t[1], t[2]);
                edge(t[2], t[0]);
            }
            (max, sum / count.max(1) as f64)
        }

        /// **What the patch pyramid holds under a point** — its finest texel's albedo, RMS slope
        /// angle (rad), material, and the texel's ground size `[east, north]` m. `None` where no
        /// patch covers the point.
        pub fn appearance_patch_at(
            &self,
            lat: f64,
            lon: f64,
        ) -> Option<([f32; 3], f32, u32, [f64; 2], (f64, f64))> {
            self.appearance_patch_level_at(0, lat, lon)
        }

        /// [`appearance_patch_at`](Self::appearance_patch_at) at level `l` of the pyramid: the
        /// texel `2^l` data steps across that covers the point, with ITS size and centre.
        pub fn appearance_patch_level_at(
            &self,
            l: u32,
            lat: f64,
            lon: f64,
        ) -> Option<([f32; 3], f32, u32, [f64; 2], (f64, f64))> {
            let p = &self.appearance_build.as_ref()?.pyramid;
            if l >= p.window.levels() {
                return None;
            }
            let (x, y) = p.texel_at(l, lat, lon)?;
            let lev = &p.levels[l as usize];
            let win = p.level_window(l);
            let i = lev.idx(x, y);
            Some((
                lev.albedo[i],
                lev.sigma_rad(i),
                lev.material[i] as u32,
                win.texel_m(self.planet_radius, y),
                win.centre(x, y),
            ))
        }

        /// [`appearance_patch_level_at`](Self::appearance_patch_level_at)'s slope: the texel's
        /// mean gradient `(east, north)` as a tangent, its RMS slope angle (radians) and its size
        /// in metres — what the fragment shader shades with (native diagnostics).
        pub fn appearance_patch_slope_at(
            &self,
            l: u32,
            lat: f64,
            lon: f64,
        ) -> Option<([f32; 2], f32, [f64; 2])> {
            let p = &self.appearance_build.as_ref()?.pyramid;
            if l >= p.window.levels() {
                return None;
            }
            let (x, y) = p.texel_at(l, lat, lon)?;
            let lev = &p.levels[l as usize];
            let i = lev.idx(x, y);
            Some((
                lev.mean_slope[i],
                lev.sigma_rad(i),
                p.level_window(l).texel_m(self.planet_radius, y),
            ))
        }

        /// **The two data under a point, before they are blended**: what the finest ring fades
        /// INTO here (the rings beneath it down to the shipped raster, `TileStore::blend_beneath_finest`),
        /// and — where a tile of the finest ring covers the point — that tile's elevation and the
        /// weight the fade gives it. Native diagnostics, for taking a drawn slope apart into the
        /// datum's own gradient and the fade's.
        pub fn ground_parts_at(&self, lat: f64, lon: f64) -> (f64, Option<(f64, f64)>) {
            let (lo, hi) = (self.elev_range[0], self.elev_range[1]);
            let raster = self
                .elevation
                .as_ref()
                .map_or(0.0, |r| r.elevation_m_at(lat, lon, lo, hi));
            let (beneath, _, _) =
                self.tiles
                    .blend_beneath_finest(lat, lon, raster, self.raster_step_m().max(1e-3));
            let finest = self.tiles.ring_zooms().first().copied();
            (
                beneath,
                finest.and_then(|z| self.tiles.elevation_at_zoom(z, lat, lon)),
            )
        }

        /// The vertical quantum measured on the finest ring's tile under a point (docs/46 row 96),
        /// `None` where no tile covers it; 0 where the tile shows no terraces. Native diagnostics.
        pub fn tile_quantum_m_at(&self, lat: f64, lon: f64) -> Option<f64> {
            let z = *self.tiles.ring_zooms().first()?;
            self.tiles.quantum_at_zoom(z, lat, lon)
        }

        /// The finest ring's elevation under a point AS MEASURED — the decoded bytes, before the
        /// terraces were smoothed — and the surface's height there. Native diagnostics, for the
        /// gate that holds the surface within half a quantum of its data.
        pub fn measured_and_surface_m_at(&self, lat: f64, lon: f64) -> Option<(f64, f64)> {
            let z = *self.tiles.ring_zooms().first()?;
            let measured = self.tiles.measured_at_zoom(z, lat, lon)?;
            let (beneath, fine) = self.ground_parts_at(lat, lon);
            let (e, w) = fine?;
            Some((measured, beneath + w * (e - beneath)))
        }

        /// Whether the patch still has texels to build — queued, or owed: tiles held that it has
        /// not integrated because the stream has not settled yet (docs/46 row 98).
        pub fn appearance_pending(&self) -> bool {
            // A window still being made ready is work in hand, whatever the one before holds.
            if self.appearance_filling.is_some() {
                return true;
            }
            self.appearance_build.as_ref().is_some_and(|b| {
                b.pending()
                    || self.appearance_opening.is_some()
                    || !self.tiles.settled()
                    || self
                        .tiles
                        .held_nearest_first()
                        .iter()
                        .any(|id| !self.appearance_tiles_built.contains(id))
            })
        }

        /// How long the last frame spent on the patch build, ms, and how many texels it built.
        pub fn appearance_last_slice(&self) -> (f64, usize) {
            let st = &self.appearance_build_stats;
            (st.last_slice_ms, st.last_slice_texels)
        }

        /// The patch's shape: `(w, h, levels, finest texel's north–south side in m at the window's
        /// middle row)`.
        pub fn appearance_patch_shape(&self) -> Option<(u32, u32, u32, f64)> {
            let w = self.appearance_build.as_ref()?.pyramid.window;
            Some((
                w.w,
                w.h,
                w.levels(),
                w.texel_m(self.planet_radius, w.h / 2)[1],
            ))
        }

        /// The ground size of one held tile pixel under the camera, m.
        pub fn tile_pixel_m(&self) -> Option<f64> {
            self.tiles.pixel_ground_m(self.fly.lat)
        }

        /// **Finish the patch build now**, however long it takes — what a rig calls so that it reads
        /// a complete patch (the browser never does; its frames each take a slice).
        pub fn finish_appearance(&mut self) {
            // The tiles' queued smoothing first, so the patch is built from the finished surface.
            self.tiles.finish_smoothing();
            let resmoothed = self.tiles.take_resmoothed();
            if !resmoothed.is_empty() {
                for band in resmoothed {
                    self.rebuild_appearance_under(band);
                }
                self.invalidate_segment();
                self.render().expect("a frame after the tiles settled");
            }
            if !self.surface_loaded {
                return;
            }
            // The window WANTED is made ready whole, and opened: a rig asks for the picture
            // of where it stands, so a window in hand for somewhere it has left is dropped,
            // and so is one still being uploaded.
            let wanted = self.patch_window();
            if self
                .appearance_filling
                .as_ref()
                .is_some_and(|(f, _)| Some(f.window()) != wanted)
            {
                self.appearance_filling = None;
            }
            if self.appearance_build_key.map(|(w, _)| w) != wanted {
                self.appearance_opening = None;
            }
            let slice = std::mem::replace(&mut self.appearance_slice_ms, 0.0);
            let target = self.appearance_frame_target_ms.take();
            self.refresh_appearance();
            self.appearance_slice_ms = slice;
            self.appearance_frame_target_ms = target;
            // A rig's stream has ended when it asks for this: what was not answered will not be.
            self.queue_landed_tiles(true);
            while self.appearance_opening.is_some()
                || self.appearance_build.as_ref().is_some_and(|b| b.pending())
            {
                self.advance_appearance_patch(0.0);
            }
        }

        /// **The appearance integral asked DIRECTLY over a footprint here**, by the same probes the
        /// patch is built from — the reference a patch texel must equal (docs/73 §5 step 2: "the
        /// vertex integral kept as the reference it must equal"). Returns albedo, sigma (rad),
        /// material.
        pub fn appearance_integral_at(
            &self,
            lat: f64,
            lon: f64,
            size_m: [f64; 2],
            max_side: usize,
        ) -> ([f32; 3], f32, u32) {
            let epoch = self.celestial_epoch_s();
            let water_kind = self.water_kind();
            let mut scratch = crate::terra::appearance::Moments::new();
            let a = crate::terra::appearance::integrate_rect_on_sphere(
                &mut scratch,
                crate::geo::dir_from_lat_lon(lat, lon),
                self.planet_radius,
                size_m,
                // The step the surface VARIES at here: the pixel of the finest ring with any
                // say, not the one feature size the blend reports. In a ring's fade the two
                // differ: at weight 0.18 the surface still carries that ring's pixels, a
                // window's texels find land and liquid among them, and an integral told the
                // data is coarser than its footprint answers with one point (docs/46 row
                // 105: Clew Bay's shore, a texel part land in the window and wholly liquid
                // in the reference).
                {
                    let (rings, n) = self.tiles.stack_at(lat, lon).datums();
                    let coarse = self.surface_at(lat, lon, None).base_feature_m;
                    match rings[..n].first() {
                        Some(&(pixel_m, _)) => coarse.min(
                            pixel_m * self.planet_radius / crate::terra::tiles::SCHEME_RADIUS_M,
                        ),
                        None => coarse,
                    }
                },
                max_side,
                &self.mats,
                &self.kinds,
                crate::solar::senescence_fraction(lat, epoch),
                |la, lo| {
                    let s = self.surface_at(la, lo, None);
                    let kind = if s.is_water {
                        water_kind
                    } else {
                        self.kind_of_class(s.class)
                    };
                    (s.height_m, kind)
                },
            );
            if a.mix.is_empty() {
                let (albedo, m) = self.appearance_point(lat, lon, epoch);
                (albedo, 0.0, m as u32)
            } else {
                (a.albedo, a.sigma_rad() as f32, a.material as u32)
            }
        }
    }

    #[wasm_bindgen]
    impl Terra {
        /// Hand Terra the real star catalogue (`sky/stars.bin`) — the same asset the space band loads.
        /// EXPORTED here (a `#[wasm_bindgen]` impl) so JS can actually call it: it previously sat in a
        /// plain `impl Terra`, so `terra.load_star_catalog` was not a function and Terra's sky was empty.
        pub fn load_star_catalog(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
            let stars = crate::sky::parse_catalog(bytes).map_err(|e| JsValue::from_str(&e))?;
            log::info!("sky: {} catalogued stars", stars.len());
            self.stars = Some(StarField::new(&self.device, self.config.format, &stars));
            Ok(())
        }

        /// **The browser host**: a canvas, its swapchain, and everything else shared with every other
        /// host below.
        #[cfg(target_arch = "wasm32")]
        pub async fn create(canvas: HtmlCanvasElement) -> Result<Terra, JsValue> {
            console_error_panic_hook::set_once();
            let _ = console_log::init_with_level(log::Level::Info);
            let width = canvas.width().max(1);
            let height = canvas.height().max(1);
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends: wgpu::Backends::BROWSER_WEBGPU,
                ..Default::default()
            });
            let surface = crate::renderer::Target::Surface(
                instance
                    .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
                    .map_err(|e| JsValue::from_str(&format!("create_surface failed: {e}")))?,
            );
            Terra::create_on(instance, surface, width, height).await
        }

        /// ★★ **THE HEADLESS HOST** — the same scene, drawing into a texture instead of a canvas, so a
        /// NATIVE test can render a real frame on a real GPU and assert on the pixels (docs/69 §3).
        ///
        /// Robin asked for exactly this: *"I think we need to achieve feature parity then with the
        /// native renderer; seems a vital part of the rig, no?"* The viewer was the one role in the
        /// engine that no test could see — both scenes lived behind `#[cfg(target_arch = "wasm32")]`,
        /// so a native run could not build one, and everything else was a photograph judged by eye.
        /// The flora defect survived weeks inside that gap.
        ///
        /// Not a second renderer: the same pipelines, the same shaders, the same frame. Only the
        /// answer to *where does the finished frame go* differs (`renderer::Target`).
        #[cfg(not(target_arch = "wasm32"))]
        pub async fn headless(width: u32, height: u32) -> Result<Terra, JsValue> {
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    force_fallback_adapter: false,
                    compatible_surface: None,
                })
                .await
                .ok_or_else(|| JsValue::from_str("no suitable GPU adapter found"))?;
            let (device, _q) = adapter
                .request_device(&wgpu::DeviceDescriptor::default(), None)
                .await
                .map_err(|e| JsValue::from_str(&format!("request_device failed: {e}")))?;
            // sRGB, to match what a browser swapchain picks — the shaders are written for it.
            let target = crate::renderer::Target::offscreen(
                &device,
                width,
                height,
                wgpu::TextureFormat::Rgba8UnormSrgb,
            );
            drop(device);
            Terra::create_on(instance, target, width.max(1), height.max(1)).await
        }

        /// Everything after the host: one body, whichever target it draws into.
        async fn create_on(
            instance: wgpu::Instance,
            mut surface: crate::renderer::Target,
            width: u32,
            height: u32,
        ) -> Result<Terra, JsValue> {
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    force_fallback_adapter: false,
                    compatible_surface: surface.surface(),
                })
                .await
                .ok_or_else(|| JsValue::from_str("no suitable GPU adapter found"))?;
            let (device, queue) = adapter
                .request_device(
                    &wgpu::DeviceDescriptor {
                        label: Some("greenfield-terra"),
                        required_features: wgpu::Features::empty(),
                        required_limits: adapter.limits(),
                        ..Default::default()
                    },
                    None,
                )
                .await
                .map_err(|e| JsValue::from_str(&format!("request_device failed: {e}")))?;
            let adapter_name = adapter.get_info().name;
            let (format, alpha_mode) = surface.formats(&adapter);
            let config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width,
                height,
                present_mode: wgpu::PresentMode::Fifo,
                alpha_mode,
                view_formats: vec![],
                desired_maximum_frame_latency: 2,
            };
            surface.configure(&device, &config);
            let depth_view = create_depth_view(&device, width, height);
            // A LOW-poly grain sphere: with a fine shell (thousands of grains) each grain is tiny, so a coarse
            // sphere keeps the triangle + draw budget sane (the smooth displaced globe mesh arrives in Phase 3).
            let sphere_gpu = upload_mesh(
                &device,
                "terra-grain",
                &mesher::build_uv_sphere(1.0, 0, [1.0, 1.0, 1.0], 10, 14),
            );
            // Materials first: the surface layout and its textures are built FROM them.
            let mats = materials::load();
            // **One surface bind layout for every scene.** There is nothing special about the orbit
            // view: it is a camera position looking at the same rendered world, so it carries the same
            // material albedo + NORMAL arrays. Giving the space band a uniform-only layout was what made
            // "Earth in orbit" a differently-rendered object from "Earth underfoot".
            let tex_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                },
                count: None,
            };
            let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("surface-bind-layout"),
                entries: &[
                    uniform_entry(0, wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT),
                    tex_entry(1),
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                    tex_entry(4),
                ],
            });
            let (tex_view, normal_view, sampler) = upload_material_textures(&device, &queue, &mats);
            let pipeline = build_space_pipeline(&device, &bind_layout, config.format);
            let globe_pipeline = build_globe_pipeline(
                &device,
                &bind_layout,
                config.format,
                wgpu::BlendState::REPLACE,
            );
            let flora_pipeline = build_globe_pipeline_for(
                &device,
                &bind_layout,
                config.format,
                wgpu::BlendState::REPLACE,
                true,
            );
            let globe_uni =
                make_space_uniform(&device, &bind_layout, &tex_view, &normal_view, &sampler);
            // The ground's appearance (docs/73): the pyramids' bind group, with placeholders until a
            // world loads, and the pipeline that reads them.
            let appearance = AppearanceGpu::new(&device, &queue);
            let ground_pipeline =
                build_ground_pipeline(&device, &bind_layout, &appearance.layout, config.format);
            // The ground cap: same shader, alpha-blended for the cross-fade; a writable vertex buffer rebuilt each
            // frame, fixed index topology.
            // Same shader as the globe, alpha-blended for the cross-fade. (The merge had this calling
            // build_globe_pipeline with make_dynamic_mesh's arguments — the pipeline takes a bind layout
            // and a blend state; the label/count/indices belong to the mesh built just below.)
            // THE one surface (docs/63). Built here rather than lazily because this is where the bind
            // layout and the material texture views are in scope, which is the same reason the cap's are.
            let seg_res = crate::terra::segment::SegmentRes::new(TERRA_SEG_RINGS, TERRA_SEG_SPOKES);
            let segment_gpu = Some(make_dynamic_mesh(
                &device,
                "terra-segment",
                seg_res.vertex_count(),
                &crate::terra::segment::segment_indices(seg_res),
            ));
            let segment_uni = Some(make_space_uniform(
                &device,
                &bind_layout,
                &tex_view,
                &normal_view,
                &sampler,
            ));
            // **The cannon's geometry, DERIVED from its assembly** (docs/64). There is no cannon model
            // in this repo: the barrel is a tube because `naval-24pdr-gun.json` says it is a tube, and
            // each part wears its own material's colour and texture layer. Built here for the same
            // reason the segment is — this is where the bind layout and the material views are in
            // scope. Robin: the picture *"should be a product of the assembly and the engine"*.
            let (cannon_gpu, cannon_uni) = {
                let a =
                    crate::assembly::compiled::parse(crate::assembly::compiled::NAVAL_24PDR_GUN);
                let m = a.mesh(&mats, 20);
                let gpu = make_dynamic_mesh(&device, "terra-cannon", m.vertices.len(), &m.indices);
                queue.write_buffer(&gpu.vertex_buf, 0, bytemuck::cast_slice(&m.vertices));
                (
                    Some(gpu),
                    Some(make_space_uniform(
                        &device,
                        &bind_layout,
                        &tex_view,
                        &normal_view,
                        &sampler,
                    )),
                )
            };
            // **The plants the engine knows how to grow.** Their crown footprints are read off the
            // assemblies themselves, so the density that follows cannot drift from what is drawn.
            let flora_kinds = {
                let mk = |txt: &str, foliage: &str| {
                    let a = crate::assembly::compiled::parse(txt);
                    crate::terra::flora::Kind::from_assembly(&a, foliage)
                };
                vec![
                    mk(
                        crate::assembly::compiled::BROADLEAF_TREE_OAK,
                        "broadleaf_foliage",
                    ),
                    mk(
                        crate::assembly::compiled::CONIFER_TREE_SPRUCE,
                        "conifer_foliage",
                    ),
                    mk(crate::assembly::compiled::GRASS_TUFT, "grass"),
                ]
            };
            let flora_uni = Some(make_space_uniform(
                &device,
                &bind_layout,
                &tex_view,
                &normal_view,
                &sampler,
            ));

            let shell_count = 4096; // ~2.8° grain spacing — resolves continents/biomes (Phase 2, grain shell)
            let shell_unis: Vec<UniformSlot> = (0..shell_count)
                .map(|_| {
                    make_space_uniform(&device, &bind_layout, &tex_view, &normal_view, &sampler)
                })
                .collect();
            let earth = crate::planet::earth();
            // The body is asked for its own air, rather than the scene deriving one (docs/66).
            let air_column = crate::atmosphere::AirColumn::of_body(&earth, &mats, AIR_TEMP_K);
            let atm_twilight =
                crate::atmosphere::twilight_half_angle(air_column.scale_height, air_column.radius);
            // Default fly camera: orbital over the equator (a world file overrides this in `load_world`).
            let fly = crate::terra::fly_camera::FlyCamera::new(
                20.0,
                0.0,
                12_000_000.0,
                0.0,
                -1.2,
                2.0,
                40_000_000.0,
            );
            let matter = MatterField::new(&device, config.format, 200_000);
            let sky = SkyVeil::new(&device, config.format);
            let flight_env = crate::flight::PlanetAir::of(&mats, "earth", earth_radius_m());
            Ok(Terra {
                detail: Default::default(),
                flight: crate::flight::Flight::default(),
                cannon_shots: 0,
                last_frame_s: 0.0,
                matter,
                flight_env,
                cap_octave_budget: TERRA_OCTAVE_BUDGET,
                appearance_slice_ms: APPEARANCE_SLICE_MS,
                appearance_frame_target_ms: Some(FRAME_TARGET_MS),
                frame_started_s: 0.0,
                frame_after_ms: 0.0,
                frame_phases_ms: [0.0; 6],
                frame_pre_ms: [0.0; 4],
                appearance,
                ground_pipeline,
                kinds: Vec::new(),
                appearance_build: None,
                appearance_build_key: None,
                appearance_filling: None,
                appearance_fill_began: (0.0, 0),
                appearance_trace: [0.0; 4],
                appear_written: std::cell::Cell::new([[0.0; 4]; 3]),
                appearance_tail_ratio: 1.0,
                appearance_view_reach_m: None,
                adapter_name,
                appearance_tiles_built: std::collections::HashSet::new(),
                appearance_field_todo: Vec::new(),
                appearance_build_stats: PatchBuildStats::default(),
                appearance_opening: None,
                frames_since_tile_rebuild: 0,
                appearance_globe_key: None,
                appearance_globe_look: None,
                appearance_cost: (0.0, 0, 0.0),
                cam_pose: None,
                last_eye_m: None,
                seg_relief_probe: (0.0, 0.0, 0.0, 0.0),
                seg_relief_inputs: (usize::MAX, 0.0, 0.0),
                seg_diag: Vec::new(),
                sea_level_m: 0.0,
                ride: None,
                draw_matter: 2,
                drawn_buf: Vec::new(),
                inst_buf: Vec::new(),
                surface,
                device,
                queue,
                config,
                depth_view,
                pipeline,
                sphere_gpu,
                shell_unis,
                shell_count,
                globe_pipeline,
                body_id: "earth".into(),
                stars: None,
                sky,
                segment_gpu,
                cannon_gpu,
                cannon_uni,
                flora_kinds,
                flora_uni,
                cannon_at: None,
                flora_gpu: None,
                flora_spare: None,
                flora_filling: None,
                flora_stale: false,
                flora_stage_code: 0.0,
                flora_instanced: true,
                mesh_owed: Settling::default(),
                flora_pipeline,
                flora_kind_gpu: Vec::new(),
                flora_kind_season: None,
                flora_places: None,
                flora_places_of: Vec::new(),
                flora_device_bytes: 0,
                flora_slice_ms: if cfg!(target_arch = "wasm32") {
                    FLORA_SLICE_MS
                } else {
                    0.0
                },
                flora_built_frames: 0,
                flora_built_ms: 0.0,
                flora_spent_ms: 0.0,
                flora_at: None,
                flora_anchor: glam::DVec3::ZERO,
                flora_far_m: 0.0,
                flora_cap_m: 0.0,
                plant_season_pin: None,
                flora_indices: Default::default(),
                flora_verified: false,
                flora_readback: None,
                flora_readback_begun: false,
                draw_flora: true,
                sky_light: Default::default(),
                flora_damage: crate::containment::Contents::new(),
                sky_light_for: None,
                segment_uni,
                segment_built: None,
                segment_drawn: None,
                segment_filling: None,
                segment_epoch: 0,
                // The browser spreads a mesh over frames; off the web a frame that asks for a
                // mesh gets it whole, so a native test reads what it placed.
                mesh_slice_ms: if cfg!(target_arch = "wasm32") {
                    MESH_SLICE_MS
                } else {
                    0.0
                },
                surface_loaded: false,
                segment_verts: Vec::new(),
                tiles: Default::default(),
                heights: None,
                heights_landed: Vec::new(),
                heights_url: None,
                tiles_url: None,
                has_liquid: true,
                heights_manifest_answered: false,
                heights_refused: Default::default(),
                cover_url: None,
                cover_manifest_answered: false,
                cover: None,
                cover_refused: Default::default(),
                cover_mix: Default::default(),
                cover_kinds: Vec::new(),
                cover_landed: Vec::new(),
                cover_quiet_frames: 0,
                cover_waiting_frames: 0,
                cover_in_far_field: false,
                heights_quiet_frames: 0,
                heights_waiting_frames: 0,
                heights_in_far_field: false,
                heights_eye: (0.0, 0.0, f64::INFINITY, 1.0e-3),
                epoch_s: None,
                relief_exag: TERRA_RELIEF_EXAG,
                mats,
                fly,
                planet_radius: earth_radius_m(),
                surface_gravity: crate::planet::earth().gravity_at(earth_radius_m()),
                atm_twilight,
                air_column,
                world_name: String::new(),
                landmask: None,
                elevation: None,
                landcover: None,
                elev_range: [-11000.0, 9000.0],
                biome_mix: Vec::new(),
            })
        }

        /// docs/43: load a world from JSON + its decoded surface rasters. The JS host decodes each PNG to raw
        /// RGBA (4 channels) via ImageBitmap and passes the bytes + dims here. Any raster may be empty (`len 0`)
        /// → treated as absent (falls back to the built-in ASCII landmask / no displacement).
        #[allow(clippy::too_many_arguments)]
        pub fn load_world(
            &mut self,
            world_json: &str,
            landmask: &[u8],
            lm_w: u32,
            lm_h: u32,
            elevation: &[u8],
            ev_w: u32,
            ev_h: u32,
            landcover: &[u8],
            lc_w: u32,
            lc_h: u32,
        ) -> Result<(), JsValue> {
            let w = crate::terra::world_def::World::parse(world_json)
                .map_err(|e| JsValue::from_str(&e))?;
            if w.planet.is_none() {
                return Err(JsValue::from_str(
                    "Terra world is missing a `planet` section",
                ));
            }
            // The radius comes from the DEFINITION the world names (docs/59 one Earth) - the world
            // file places a body, it does not size one. Only an undefined sandbox body may declare
            // its own radius.
            self.planet_radius = crate::declared_planet_radius(&w).ok_or_else(|| {
                JsValue::from_str("Terra world names no body and declares no radius")
            })?;
            // ONE SOURCE for surface pressure: the declared atmosphere MASS, weighed. Reading a declared
            // `surface_pressure_pa` here was a docs/46 violation with a measured cost — Earth's world file
            // said 101,325 Pa while the emergent value is 99,049 Pa, so Terra's sky was a 2.2%-different
            // atmosphere from the one the terrain and orbit scenes render. Same planet, two airs.
            // The body's own gravity, from its own matter. A body the engine has no definition for
            // keeps Earth's matter at its declared radius, as the air below always did (declared).
            let g_surface = crate::body_definition(
                w.body
                    .as_deref()
                    .or_else(|| w.planet.as_ref().and_then(|p| p.profile.as_deref())),
            )
            .unwrap_or_else(crate::planet::earth)
            .gravity_at(self.planet_radius);
            self.surface_gravity = g_surface;
            let p_ratio = w
                .atmosphere
                .as_ref()
                .and_then(|a| a.surface_pressure(self.planet_radius, g_surface))
                .unwrap_or_else(|| crate::planet::earth().surface_pressure())
                / 101_325.0;
            // THIS world's column — the pressure it declares (or Earth's, if it declares none) at its
            // own radius and gravity. One object; the sky and the ground both read it.
            self.air_column = crate::atmosphere::AirColumn {
                tau: crate::atmosphere::rayleigh_tau(p_ratio),
                scale_height: self.mats.iter().find(|m| m.id == "air").map_or(0.0, |a| {
                    crate::atmosphere::scale_height(a, AIR_TEMP_K, g_surface)
                }),
                radius: self.planet_radius,
            };
            // The flight environment is this body's own matter and air — re-resolve it when the world
            // changes, and never again per frame. (Sean's branch predates this cache and dropped it;
            // without it the flight step deserializes the planet every frame.)
            self.flight_env =
                crate::flight::PlanetAir::of(&self.mats, &self.body_id, self.planet_radius);
            self.atm_twilight = crate::atmosphere::twilight_half_angle(
                self.air_column.scale_height,
                self.air_column.radius,
            );
            self.world_name = w.name.clone();

            // docs/43 Phase 4 — seed the fly camera from the world's declared camera (default: orbital over 20°N).
            if let Some(c) = w.camera.as_ref() {
                let look = c.look.clone().unwrap_or_default();
                self.fly = crate::terra::fly_camera::FlyCamera::new(
                    c.lat,
                    c.lon,
                    if c.alt_m > 0.0 { c.alt_m } else { 12_000_000.0 },
                    look.yaw,
                    look.pitch,
                    c.min_alt_m.unwrap_or(2.0),
                    c.max_alt_m.unwrap_or(40_000_000.0),
                );
            }

            use crate::terra::raster::Raster;
            let mk = |bytes: &[u8], rw: u32, rh: u32| -> Option<Raster> {
                if bytes.is_empty() {
                    return None;
                }
                Raster::new(rw as usize, rh as usize, 4, bytes.to_vec()).ok()
            };
            self.landmask = mk(landmask, lm_w, lm_h);
            self.elevation = mk(elevation, ev_w, ev_h);
            self.landcover = mk(landcover, lc_w, lc_h);

            // Biome index → material index. `biomes` maps a string index → material id in data/materials.json.
            self.biome_mix.clear();
            self.elev_range = [-11000.0, 9000.0];
            self.relief_exag = TERRA_RELIEF_EXAG;
            // Earth's surface belongs to Earth, not to this world file. Prefer the body definition; a
            // world's own `surface` is only honoured for a body the engine has no definition for yet.
            if let Some(id) = w.body.as_deref() {
                self.body_id = id.to_string();
            }
            let body_surface = w
                .body
                .as_deref()
                .map(crate::planet::body)
                .and_then(|b| b.surface);
            if let Some(s) = body_surface.as_ref().or(w.surface.as_ref()) {
                if let Some(r) = s.elevation_range_m {
                    self.elev_range = r;
                }
                if let Some(x) = s.relief_exaggeration {
                    self.relief_exag = x.max(0.0);
                }
                self.biome_mix = s.biome_mixtures(&self.mats);
                self.sea_level_m = s.sea_level_m;
            }
            // Where the body's own data is served, from the BODY's definition (docs/73 §8.3).
            self.heights_url = body_surface.as_ref().and_then(|s| s.heights_url.clone());
            self.tiles_url = body_surface.as_ref().and_then(|s| s.tiles_url.clone());
            self.has_liquid = !body_surface.as_ref().is_some_and(|s| s.dry);
            // A body that declares no cover map is covered by its own outermost layer
            // (docs/73 §8.3): class 1, the class a point has where no cover is loaded.
            if self.landcover.is_none() && self.biome_mix.get(1).is_none_or(|m| m.is_empty()) {
                if let Some(layer) = w
                    .body
                    .as_deref()
                    .map(crate::planet::body)
                    .and_then(|b| b.layers.last().cloned())
                {
                    let i = materials::index_of(&self.mats, &layer.material);
                    self.biome_mix.resize(2, Vec::new());
                    self.biome_mix[1] = vec![(i, 1.0)];
                }
            }
            self.heights = None;
            self.heights_manifest_answered = false;
            self.heights_refused.clear();
            self.cover_url = body_surface.as_ref().and_then(|s| s.cover_url.clone());
            self.cover_mix = body_surface
                .as_ref()
                .map(|s| s.cover_mixtures(&self.mats))
                .unwrap_or_default();
            self.cover = None;
            self.cover_kinds.clear();
            self.cover_manifest_answered = false;
            self.cover_refused.clear();
            self.cover_landed.clear();
            // The kinds of ground this world's pyramids integrate over: its classes' mixtures, then
            // open water. A new world is a new appearance, so both pyramids are built afresh.
            self.kinds =
                Self::kinds_table(&self.biome_mix, materials::index_of(&self.mats, "water"));
            self.appearance_globe_key = None;
            self.appearance_build_key = None;
            self.appearance_build = None;
            self.appearance_tiles_built.clear();
            // **When this scene is set** (docs/65: time is part of the setting). A world that names an
            // epoch gets it; one that does not runs on the wall clock. Robin: *"One earth assembly.
            // Each scene can show different times, geological epochs, etc."*
            if let Some(t) = w.time.as_ref().and_then(|t| t.epoch) {
                self.epoch_s = Some(t);
            }

            // A new world is a different surface, so the cached segment is about the old one. The cache
            // is keyed on the CAMERA (`tier_is_current`), which cannot see that the planet underneath it
            // changed — so anything that moves the surface has to say so here.
            self.invalidate_segment();
            // docs/43 Phase 3 — build the smooth displaced globe from the loaded rasters (retires the grain
            // shell for this scene). Built once here; the fly-camera LOD refinement comes in Phase 5.
            // docs/63: no globe mesh is built. The segment IS the surface, at whatever extent the camera
            // asks for, so a second planetary mesh has nothing left to do.
            self.surface_loaded = true;
            self.invalidate_segment();

            let land_frac = self.landmask.as_ref().map(|r| r.land_fraction());
            log::info!("Terra: surface loaded — drawn as ONE sphere segment (docs/63)");
            log::info!(
                "Terra: loaded '{}' — radius {:.0} km, rasters land={} elev={} cover={}, land fraction {:?}",
                w.name,
                self.planet_radius / 1e3,
                self.landmask.is_some(),
                self.elevation.is_some(),
                self.landcover.is_some(),
                land_frac,
            );
            Ok(())
        }

        /// **Launch a meteor swarm at this world.** The whole of the scene's contribution: a mass, a
        /// material, a place and a velocity — INITIAL CONDITIONS, which is what a scene is for. Everything
        /// after this (falling, meeting the air, ablating, trailing, arriving) is
        /// `flight::Flight`, the same engine operation the ground patch runs (docs/59).
        ///
        /// The ICs, and why each is a declared fact rather than a chosen outcome:
        /// - **A disintegrated asteroid.** `damage::disrupt` divides the parent by Dohnanyi's measured
        ///   mass law and separates the pieces at the parent's own escape speed; the swarm's spread is
        ///   how long ago it came apart. Nobody picks a fragment size or a scatter width.
        /// - **17 km/s**, within the real 11–30 km/s range for an Earth-crossing body and comfortably
        ///   above escape (11.2 km/s) — a declared approach speed, not a consequence.
        /// - **Released 500 km up**, which is not a round number chosen to look right: it is above the
        ///   altitude the engine itself derives for where the air can still change the answer
        ///   (`atmosphere::air_reaches` puts that at ~296–354 km for bodies like these). Starting there
        ///   means the swarm arrives through the whole atmosphere, with nothing skipped.
        /// - **Aimed where the camera is looking**, exactly as the ground scene's crosshair IS the impact
        ///   point. That is the USER aiming, not the camera deciding physics — the fragments fall, ablate
        ///   and arrive whether or not anyone watches (Law IV).
        pub fn launch_swarm(&mut self) {
            self.launch_swarm_n(1_200);
        }

        /// The same, with the fragment COUNT given — the resolution the disruption is divided at (docs/44),
        /// which is a declaration a caller is allowed to make. Exposed so a rig can vary the workload and
        /// measure what actually costs frame time instead of guessing.
        /// **Emplace the gun at the point below the camera.**
        ///
        /// Placement only — WHICH assembly, WHERE, and WHICH WAY. The geometry was built from the
        /// assembly in `new()` (where the bind layout and material textures are in scope, the same
        /// reason the segment's are), so this sets a coordinate and nothing else.
        pub fn emplace_cannon(&mut self, bearing_deg: f64) {
            self.cannon_at = Some((self.fly.lat, self.fly.lon, bearing_deg));
            log::info!(
                "cannon emplaced at lat {:.3} lon {:.3}, bearing {bearing_deg:.0}",
                self.fly.lat,
                self.fly.lon
            );
        }

        /// The compass bearing the camera is looking along — so a gun points where you are looking.
        /// Reads the fly camera's yaw; it computes nothing.
        pub fn camera_bearing(&self) -> f64 {
            self.fly.yaw.to_degrees().rem_euclid(360.0)
        }

        /// **Fire a 24-pounder from the point below the camera, out along the given bearing.**
        ///
        /// ★ This is the whole of the scene's contribution, and it is deliberately nothing but
        /// placement: WHICH assemblies are present (the three compiled ones), WHERE the gun stands (the
        /// surface point under the camera), and WHICH WAY it points. `ballistics::fire_gun` derives the
        /// burn, the chamber pressure, the containment check and the muzzle velocity from those
        /// assemblies and the material catalogue; `flight::Flight` then carries the shot through the
        /// air exactly as it carries a meteor. **Nothing here computes a force, and
        /// `laws::scene_purity_tests` fails the build if it ever does.**
        ///
        /// Returns the muzzle velocity in m/s, or 0 if the gun did not fire (a burst or a squib, which
        /// the engine decides and the scene merely reports).
        pub fn fire_cannon(&mut self, bearing_deg: f64, elevation_deg: f64) -> f64 {
            use crate::assembly::compiled;
            let gun = compiled::parse(compiled::NAVAL_24PDR_GUN);
            let charge = compiled::parse(compiled::CHARGE_24PDR_SERVICE);
            let shot = compiled::parse(compiled::ROUND_SHOT_24PDR);
            if self.cannon_at.is_none() {
                self.emplace_cannon(bearing_deg);
            }
            // ★ A gun fires along ITS OWN bearing, not the camera's. The rig caught this: emplaced
            // facing 240, the shot left on 208, because the button passed whichever way the camera
            // happened to be looking. Where a gun points is a property of the gun.
            let (glat, glon, bearing_deg) =
                self.cannon_at
                    .unwrap_or((self.fly.lat, self.fly.lon, bearing_deg));
            let e = crate::ballistics::Emplacement {
                lat_deg: glat,
                lon_deg: glon,
                // The gun's BASE is on the ground; how high its muzzle sits above that is the
                // assembly's business and `fire_gun` derives it.
                height_m: 0.0,
                bearing_deg,
                elevation_deg,
            };
            match crate::ballistics::fire_gun(
                &gun,
                &charge,
                &shot,
                &e,
                self.planet_radius,
                &self.mats,
            ) {
                Ok((fired, Some(body), ejecta)) => {
                    // ★ **The muzzle's products go into the air, and the engine decided all of it.**
                    // Robin: *"smoke and flash should emerge naturally from the detonation/shape of
                    // barrel/velocity/amount of material, not the scene."* `fire_gun` returned WHERE
                    // the barrel ends, HOW FAST the gas leaves, HOW MUCH there is and HOW HOT it is;
                    // this hands that to the same door an ablating meteor's vapour goes through. The
                    // flash needs no separate effect — the products leave far above the temperature at
                    // which `emission::incandescence` makes matter glow.
                    if let Some(x) = ejecta {
                        // A muzzle blast is a CLOUD. Same mass, held more finely — a resolution
                        // choice, not a physical one (Law IV). The cone is the gas expanding as it
                        // leaves the bore's confinement.
                        self.flight
                            .shed_cloud(x.mass_kg, x.material, x.pos, x.vel, x.temp_k, 0.55, 160);
                    }
                    self.flight.introduce(body);
                    self.cannon_shots += 1;
                    log::info!(
                        "cannon: {:?} at {:.0} m/s, peak {:.0} MPa, recoil {:.2} m/s, ejecting {:.2} kg gas + {:.2} kg smoke at {:.0} K, from lat {:.2} lon {:.2} bearing {bearing_deg:.0}",
                        fired.outcome, fired.muzzle_ms, fired.peak_pressure_pa / 1.0e6,
                        fired.recoil_ms, fired.gas_kg, fired.residue_kg, fired.flame_k,
                        self.fly.lat, self.fly.lon
                    );
                    fired.muzzle_ms
                }
                Ok((fired, None, _)) => {
                    log::warn!(
                        "cannon: {:?} — peak {:.0} MPa against a wall good for {:.0} MPa",
                        fired.outcome,
                        fired.peak_pressure_pa / 1.0e6,
                        fired.peak_hoop_pa / 1.0e6
                    );
                    0.0
                }
                Err(e) => {
                    log::error!("cannon: {e}");
                    0.0
                }
            }
        }

        /// How many shots this gun has fired — for the HUD and for a rig to assert against.
        pub fn cannon_shots(&self) -> u32 {
            self.cannon_shots
        }

        pub fn launch_swarm_n(&mut self, count: usize) {
            let iron = materials::index_of(&self.mats, "iron");
            // Where the swarm is headed: the point on the surface under the camera. THE shared conversion
            // (`crate::geo`) — this was hand-rolled here with the opposite sign on z, so the swarm aimed at
            // a MIRRORED longitude and arrived nowhere near where the camera was pointed. CLAUDE.md warns
            // about exactly this: the tangent frame was once six hand-written copies, and the one sign they
            // all shared was wrong.
            let target =
                crate::geo::dir_from_lat_lon(self.fly.lat, self.fly.lon) * self.planet_radius;
            // Released 500 km above, offset so the path is a slanting entry rather than straight down —
            // a real Earth-crosser almost never arrives on the local vertical.
            let up = target.normalize();
            let east = glam::DVec3::Y.cross(up).normalize_or(glam::DVec3::X);
            let start = target + up * 500_000.0 - east * 900_000.0;
            let approach = (target - start).normalize() * 17_000.0;
            // A 3 m iron asteroid — ~890 tonnes — that came apart a day ago, resolved into 1,200 pieces
            // from ~11 cm to ~1.85 m. Both numbers are declared, and they are different KINDS of
            // declaration:
            //
            // - The parent SIZE is an initial condition: a disintegrated asteroid, which is what Robin
            //   asked for. It USED to be a half-metre bolide, chosen small because `atmospheric_step`
            //   heated a body's whole mass at once and nothing metre-scale could reach incandescence
            //   (docs/46 row 21). That is fixed — the heat now soaks in at the material's own diffusivity
            //   and only the skin warms — so the scene no longer has to shrink the event to fit the model.
            //   MEASURED after the fix: iron glows at its 3134 K boiling point at every size up to 3 m.
            // - The fragment COUNT is a RESOLUTION choice, not physics (docs/44): the same mass, divided
            //   more finely. 1,200 spans the size range where the air's share falls from ~15% to under 1%,
            //   so small pieces are consumed and large ones reach the ground — what a real fall does.
            let parent_r = 3.0_f64;
            let parent_m = self.mats[iron].density as f64
                * (4.0 / 3.0)
                * std::f64::consts::PI
                * parent_r.powi(3);
            // The trail resolves up to a fraction of the instance budget; past that the shed mass is
            // booked into the air (same mass, coarser). Law IV: representation, not existence.
            self.flight.set_trail_budget(120_000);
            self.flight.introduce_swarm(
                start,
                approach,
                parent_m,
                parent_r,
                iron,
                count.max(1),
                86_400.0,
                250.0,
            );
            log::info!(
                "swarm: {count} fragments of a {:.0} kg asteroid, entering at {:.1} km/s toward lat {:.1} lon {:.1}",
                parent_m, approach.length() / 1000.0, self.fly.lat, self.fly.lon
            );
        }

        /// **Drive the camera from outside.** `eye` is in metres, planet-centred (the engine's own frame);
        /// `forward`/`up` are directions; `fov_y` is the vertical field of view in radians. The engine
        /// renders from exactly this and derives everything else — latitude, longitude, altitude, and
        /// therefore the terrain LOD — from it, so a caller does not have to keep a second idea of where
        /// the camera is. Call `clear_camera_pose` to hand control back to the built-in fly camera.
        ///
        /// This exists so camera placement can be computed by whatever is best placed to compute it,
        /// including off the render thread: nothing here reads input, and nothing here decides framing.
        #[allow(clippy::too_many_arguments)]
        pub fn set_camera_pose(
            &mut self,
            eye_x: f64,
            eye_y: f64,
            eye_z: f64,
            fwd_x: f64,
            fwd_y: f64,
            fwd_z: f64,
            up_x: f64,
            up_y: f64,
            up_z: f64,
            fov_y: f64,
        ) {
            let eye = glam::DVec3::new(eye_x, eye_y, eye_z);
            let r = eye.length();
            // Altitude above the LOCAL ground, so the LOD machinery sees the same altitude it would if the
            // fly camera had been driven here.
            let (lat, lon) = crate::geo::lat_lon_from_dir(eye.normalize_or(glam::DVec3::Y));
            let ground_m = self.ground_disp_at(lat, lon) / display_scale();
            let alt_m = (r - self.planet_radius - ground_m).max(0.0);
            // Keep the fly camera in step: it is what the HUD, the cap and the blend read, and a caller
            // that later releases the pose should not find the camera somewhere else.
            self.fly.lat = lat;
            self.fly.lon = lon;
            self.fly.alt_m = alt_m.clamp(self.fly.min_alt, self.fly.max_alt);
            self.cam_pose = Some((
                (eye * display_scale()).to_array(),
                [fwd_x, fwd_y, fwd_z],
                [up_x, up_y, up_z],
                fov_y,
                self.fly.alt_m,
            ));
        }

        /// Hand the camera back to the built-in fly camera, where the pose left it.
        pub fn clear_camera_pose(&mut self) {
            self.cam_pose = None;
            // A hand-back is a placement too (see `place_camera`): the eye jumps from the pose to
            // wherever the fly camera stands, and a swept path across that jump is a fiction.
            self.last_eye_m = None;
        }

        /// The heaviest body still in flight, as `[id, x, y, z, vx, vy, vz, radius_m, temp_k]` in metres —
        /// or an empty array if nothing is in flight. This is what a follower needs and no more: the engine
        /// says where its matter IS, and something else decides where to put a camera because of it
        /// (docs/59 Stage B). The heaviest is the one the air takes least of, so it is the one that will
        /// still be there at the ground.
        pub fn heaviest_fragment(&self) -> Vec<f64> {
            match self.flight.heaviest() {
                Some(b) => vec![
                    b.id as f64,
                    b.pos.x,
                    b.pos.y,
                    b.pos.z,
                    b.vel.x,
                    b.vel.y,
                    b.vel.z,
                    b.radius_m,
                    b.temp_k,
                ],
                None => Vec::new(),
            }
        }

        /// The body with this id, in the same layout — empty once it has arrived or been consumed, which is
        /// how a follower learns its fragment is gone rather than silently tracking a different one.
        pub fn fragment(&self, id: f64) -> Vec<f64> {
            match self.flight.body(id as u64) {
                Some(b) => vec![
                    b.id as f64,
                    b.pos.x,
                    b.pos.y,
                    b.pos.z,
                    b.vel.x,
                    b.vel.y,
                    b.vel.z,
                    b.radius_m,
                    b.temp_k,
                ],
                None => Vec::new(),
            }
        }

        /// **How many octaves of generated relief a surface sample may sum.** A rig knob for pricing
        /// detail against cost; physics is unaffected. (Was `set_cap_ladder(tiers, octaves)` — the tier
        /// count went with the tier ladder, docs/63.)
        pub fn set_octave_budget(&mut self, octave_budget: f64) {
            self.cap_octave_budget = octave_budget.max(0.0);
            self.invalidate_segment();
        }

        /// The surface changed under the mesh (a tile landed, a band was smoothed, the world was
        /// replaced): what is drawn is stale, and a fill in flight is too.
        fn invalidate_segment(&mut self) {
            self.segment_built = None;
            self.segment_epoch += 1;
        }

        /// Milliseconds of surface sampling a frame may spend on the mesh; 0 (the default off the
        /// web) builds the whole mesh in the frame that asks for it. Native only, like
        /// [`set_appearance_slice_ms`](Self::set_appearance_slice_ms): the browser's is
        /// [`MESH_SLICE_MS`].
        #[cfg(not(target_arch = "wasm32"))]
        pub fn set_mesh_slice_ms(&mut self, ms: f64) {
            self.mesh_slice_ms = if ms.is_finite() { ms.max(0.0) } else { 0.0 };
        }

        /// The surface changed, as a tile landing says it has — for the gate that changes it mid-fill.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn invalidate_mesh_for_test(&mut self) {
            self.invalidate_segment();
        }

        /// Is a mesh part-way through being filled?
        #[cfg(not(target_arch = "wasm32"))]
        pub fn mesh_pending(&self) -> bool {
            self.segment_filling.is_some() || self.segment_built.is_none()
        }

        /// **How much of a frame the appearance patch may take to build**, ms; `0` is unbounded,
        /// which a rig uses to read a complete patch. The default is `APPEARANCE_SLICE_MS`.
        pub fn set_appearance_slice_ms(&mut self, ms: f64) {
            self.appearance_slice_ms = if ms.is_finite() { ms.max(0.0) } else { 0.0 };
            self.appearance_frame_target_ms = None;
        }

        /// **Re-centre the surface mesh on the next frame**, whatever the view cache says — a rig's
        /// way of asking the question docs/73's camera-move gate asks: when the mesh is rebuilt about
        /// a new eye, does the PICTURE move with it? The cache (`ground_cap::tier_is_current`) keeps a
        /// mesh until the view has drifted a good fraction of its extent, so a small move alone never
        /// triggers the rebuild in which a mesh-locked appearance would show itself.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn rebuild_surface(&mut self) {
            self.invalidate_segment();
        }

        /// The kinds table for a world: its land-cover class mixtures in class order, then open
        /// water as the last kind (`appearance::Kinds`).
        fn kinds_table(
            biome_mix: &[Vec<(usize, f32)>],
            water_idx: usize,
        ) -> Vec<Vec<(usize, f32)>> {
            let mut kinds = biome_mix.to_vec();
            kinds.push(vec![(water_idx, 1.0)]);
            kinds
        }

        /// The kind that is open water — always the last entry of the table.
        fn water_kind(&self) -> usize {
            self.kinds.len().saturating_sub(1)
        }

        /// The kind a land-cover class integrates as: the class itself, or open water for a class
        /// this world declares no mixture for — the same fallback `SurfaceSampler::sample_pristine`
        /// colours such a point with, so the pyramid and a point sample cannot disagree about it.
        fn kind_of_class(&self, class: usize) -> usize {
            match self.biome_mix.get(class) {
                Some(m) if !m.is_empty() => class,
                _ => self.water_kind(),
            }
        }

        /// The day the scene is drawn for — the key the pyramids' season is taken under. A season
        /// moves by less than a code of the texture in a day.
        fn epoch_day(&self) -> i64 {
            (self.celestial_epoch_s() / 86_400.0).floor() as i64
        }

        /// ★ [`appearance_point`](Self::appearance_point) with the season and each kind's colour
        /// asked ONCE PER ROW, as the globe and the build's own texels already do (docs/46 row
        /// 99). A new window's coarsest level asked `senescence_fraction` and mixed the kind's
        /// spectra again for every texel — 346,000 of them for the first window of a descent,
        /// 372 ms in the frame that opened it (89 with this). A row has one latitude, so one
        /// answer; a caller that jumps between latitudes merely recomputes.
        fn appearance_point_by_row(
            &self,
            epoch_s: f64,
        ) -> impl Fn(f64, f64) -> ([f32; 3], u16) + '_ {
            let of = self.appearance_by_row(epoch_s);
            move |la, lo| of(&self.surface_at(la, lo, None), la, lo)
        }

        /// The appearance rule for a surface already in hand at `(la, lo)` — `appearance_of`,
        /// remembering the season and each kind's colour along a row. The ONE memoised form: the
        /// globe, a window's first colours and its texels all ask this.
        fn appearance_by_row(
            &self,
            epoch_s: f64,
        ) -> impl Fn(&SurfaceHere, f64, f64) -> ([f32; 3], u16) + '_ {
            let water_idx = materials::index_of(&self.mats, "water");
            let water_albedo = self.mats[water_idx].albedo;
            let n_kinds = self.kinds.len();
            // What is remembered along a row: its latitude and how far its season has
            // turned, each material's colour at that turn (an integral over its spectrum,
            // and the mixtures share a handful of materials: docs/46 row 112), and each
            // kind's and each cover channel's colour.
            struct Row {
                lat: f64,
                turned: f64,
                materials: Vec<Option<[f32; 3]>>,
                kinds: Vec<Option<[f32; 3]>>,
                channels: Vec<Option<[f32; 3]>>,
            }
            let row = std::cell::RefCell::new(Row {
                lat: f64::NAN,
                turned: 0.0,
                materials: vec![None; self.mats.len()],
                kinds: vec![None; n_kinds],
                channels: vec![None; self.cover_kinds.len()],
            });
            move |s, la, lo| {
                if s.is_water || n_kinds == 0 {
                    return (water_albedo, water_idx as u16);
                }
                let mut r = row.borrow_mut();
                if r.lat != la {
                    r.lat = la;
                    r.turned = crate::solar::senescence_fraction(la, epoch_s);
                    r.materials.iter_mut().for_each(|e| *e = None);
                    r.kinds.iter_mut().for_each(|e| *e = None);
                    r.channels.iter_mut().for_each(|e| *e = None);
                }
                let Row {
                    turned,
                    materials: of_material,
                    kinds: memo,
                    channels: cover_memo,
                    ..
                } = &mut *r;
                let turned = *turned;
                let material = std::cell::RefCell::new(of_material);
                let colour_of = |mixture: &materials::Composition| {
                    materials::aggregate_albedo_of(mixture, |mi| {
                        let mut m = material.borrow_mut();
                        match m[mi] {
                            Some(a) => a,
                            None => {
                                let a = self.mats[mi].albedo_when_turned(turned);
                                m[mi] = Some(a);
                                a
                            }
                        }
                    })
                };
                let albedo = self.land_albedo(la, lo, s.class, |k| match memo[k] {
                    Some(a) => a,
                    None => {
                        let a = colour_of(&self.kinds[k]);
                        memo[k] = Some(a);
                        a
                    }
                });
                let albedo =
                    self.cover_over(la, lo, s.footprint_m, albedo, |c| match cover_memo[c] {
                        Some(a) => a,
                        None => {
                            let a = colour_of(&self.cover_kinds[c]);
                            cover_memo[c] = Some(a);
                            a
                        }
                    });
                (albedo, s.material as u16)
            }
        }

        /// **The colour and material of one POINT of ground, by the one surface rule, in season** —
        /// what a pyramid texel holds at the data's resolution (`surface_at`: measured ground, the
        /// water's level, the class's mixture).
        fn appearance_point(&self, lat: f64, lon: f64, epoch_s: f64) -> ([f32; 3], u16) {
            let s = self.surface_at(lat, lon, None);
            let water_idx = materials::index_of(&self.mats, "water");
            self.appearance_of(&s, lat, lon, epoch_s, water_idx)
        }

        /// [`appearance_point`](Self::appearance_point) for a surface already queried — so a builder
        /// that needs the height too asks the surface once.
        fn appearance_of(
            &self,
            s: &SurfaceHere,
            lat: f64,
            lon: f64,
            epoch_s: f64,
            water_idx: usize,
        ) -> ([f32; 3], u16) {
            if s.is_water || self.kinds.is_empty() {
                return (self.mats[water_idx].albedo, water_idx as u16);
            }
            let turned = crate::solar::senescence_fraction(lat, epoch_s);
            let albedo = self.land_albedo(lat, lon, s.class, |k| {
                materials::aggregate_albedo_turned(&self.kinds[k], &self.mats, turned)
            });
            let albedo = self.cover_over(lat, lon, s.footprint_m, albedo, |c| {
                materials::aggregate_albedo_turned(&self.cover_kinds[c], &self.mats, turned)
            });
            (albedo, s.material as u16)
        }

        /// ★ **THE LAND'S COLOUR WHERE ITS COVER HAS BEEN MEASURED** (docs/46 row 111, docs/73
        /// §8.8): the measured fractions over the footprint the surface was asked over
        /// ([`cover::Store::fractions_at`](crate::terra::cover::Store::fractions_at)), each
        /// channel coloured as the mixture the body's definition says it is, laid over
        /// `before` (the colour by the coarser class map) by their share and by how much the
        /// cover has to say here ([`Fractions::over`](crate::terra::cover::Fractions::over)).
        /// Where no cover is held, or the body has none, `before` stands.
        ///
        /// `of_channel` yields a channel's colour in this latitude's season; it is asked only
        /// for channels with a mixture.
        ///
        /// ★ OPEN, same row: the MATERIAL index and the mixture the plants are scattered from
        /// are still the class map's.
        fn cover_over(
            &self,
            lat: f64,
            lon: f64,
            footprint_m: Option<f64>,
            before: [f32; 3],
            mut of_channel: impl FnMut(usize) -> [f32; 3],
        ) -> [f32; 3] {
            let Some(cover) = self.cover.as_ref().filter(|c| !c.is_empty()) else {
                return before;
            };
            cover.fractions_at(lat, lon, footprint_m).over(before, |c| {
                (!self.cover_kinds[c].is_empty()).then(|| of_channel(c))
            })
        }

        /// ★★ **THE COLOUR OF THE LAND AT A POINT — LAND COVER READ AS SAMPLES** (docs/46 row 100).
        ///
        /// The land-cover raster is a grid of samples, one every 19.5 km. This took the NEAREST
        /// one, so every sample was drawn as a square of exactly one colour with a hard edge to
        /// the next — and it was left that way on purpose, so as not to invent a gradient the data
        /// does not hold. Robin, of the descent (2026-12-22): *"very odd radial blocks with no
        /// detail and colors that do not blend at all, making for a very unrealistic feel."* The
        /// decision that followed is the rule here: **a hard edge every 19.5 km is as much an
        /// invention as a gradient.** The data says what covers the ground AT each sample and
        /// nothing about where one cover stops.
        ///
        /// So the COVER FRACTIONS are interpolated between the four samples around the point
        /// (`Raster::samples_around`), and the colour follows from them — a kind's colour is the
        /// area-weighted mean of its constituents (`aggregate_albedo_turned`), so the mean of four
        /// kinds' colours by weight IS the colour of the interpolated mixture; no second rule. At
        /// a sample's centre it is that sample alone, as before.
        ///
        /// A sample whose class has no land mixture (open water, in the cover classification)
        /// takes no part: whether a point is water is the ground's and the level's to say
        /// (`terra::hydro::surface`), and where they say LAND the land's colour is asked of the
        /// land samples around it. With none around, the nearest sample's rule stands.
        ///
        /// `of_kind` yields a kind's colour in this latitude's season — a parameter so the callers
        /// that walk a row can remember it.
        ///
        /// ★ OPEN, same row: the MATERIAL index is still the nearest sample's (an index cannot be
        /// mixed), and so is the mixture the plants are scattered from.
        fn land_albedo(
            &self,
            lat: f64,
            lon: f64,
            class_here: usize,
            mut of_kind: impl FnMut(usize) -> [f32; 3],
        ) -> [f32; 3] {
            let Some(cover) = self.landcover.as_ref() else {
                return of_kind(self.kind_of_class(class_here));
            };
            let (mut acc, mut total) = ([0.0f32; 3], 0.0f32);
            for (class, w) in cover.samples_around(lat, lon, 0) {
                let class = class as usize;
                if w <= 0.0 || !self.biome_mix.get(class).is_some_and(|m| !m.is_empty()) {
                    continue;
                }
                let a = of_kind(class);
                let w = w as f32;
                for c in 0..3 {
                    acc[c] += a[c] * w;
                }
                total += w;
            }
            if total <= 0.0 {
                return of_kind(self.kind_of_class(class_here));
            }
            [acc[0] / total, acc[1] / total, acc[2] / total]
        }

        /// **Keep the appearance pyramids current with their inputs** (docs/73 §2a). The globe is
        /// keyed on the day (its season); the patch on its window — which follows the tile patch the
        /// camera asked for — and the day. A tile landing is not a new patch: it is a rect of work
        /// for the patch in hand, done a slice per frame (docs/46 row 95). Nothing here is keyed on
        /// the camera: a texel's content is a fact about the ground.
        fn refresh_appearance(&mut self) {
            let day = self.epoch_day();
            if self.appearance_globe_key != Some(day) {
                self.build_appearance_globe(day);
            }
            let window = self.patch_window();
            let key = window.map(|w| (w, day));
            // ★ **Work done on a window is never thrown away because the camera moved**
            // (docs/46 row 104). The frame's slice is one fixed budget. The window DRAWN
            // keeps being built from it; a window being made ready is finished and opened
            // even when the camera has asked for another since, and takes what the drawn
            // one builds meanwhile; while both have work each has half. (A window being
            // made ready was begun again whenever the wanted one changed, and the drawn one
            // took no work until it opened: a camera that kept moving ended over ground
            // nothing had built.)
            let t_in = crate::clock::now_seconds();
            if self.appearance_build.is_some() {
                self.queue_landed_tiles(false);
            }
            let t_queued = crate::clock::now_seconds();
            // ★ The slice is the frame's measured headroom (docs/46 row 104): what is left
            // under the target after what this frame has already spent and what the last one
            // spent after this point; the floor on a frame already slow. A rig's fixed slice
            // is used as it is (0: unbounded).
            let slice = match self.appearance_frame_target_ms {
                Some(target) => {
                    let spent = (crate::clock::now_seconds() - self.frame_started_s) * 1000.0;
                    (target - spent - self.frame_after_ms.max(0.0)).max(APPEARANCE_SLICE_FLOOR_MS)
                }
                None => self.appearance_slice_ms,
            };
            self.frame_phases_ms[5] = slice;
            let mut build_ms = Some(slice);
            if key != self.appearance_build_key {
                match window {
                    // A window still being uploaded is shown before the next is made ready.
                    Some(_)
                        if self
                            .appearance_opening
                            .as_ref()
                            .is_some_and(|o| o.gpu.is_some()) => {}
                    // A new window is not BEGUN on a frame that is already slow: laying out
                    // its levels is 19 ms in the browser, in one piece (measured 2026-12-22,
                    // on a frame that had already spent 34).
                    Some(_)
                        if self.appearance_filling.is_none()
                            && self.appearance_frame_target_ms.is_some()
                            && slice <= APPEARANCE_SLICE_FLOOR_MS => {}
                    Some(w) => {
                        let drawn_has_work =
                            self.appearance_build.as_ref().is_some_and(|b| b.pending());
                        let fill_ms = if drawn_has_work { slice * 0.5 } else { slice };
                        let t0 = crate::clock::now_seconds();
                        if let Some(opened) = self.fill_appearance_patch(w, day, fill_ms) {
                            self.appearance_build_key = Some((opened, day));
                        }
                        if slice > 0.0 {
                            let left = slice - (crate::clock::now_seconds() - t0) * 1000.0;
                            build_ms = (left > 0.0).then_some(left);
                        }
                    }
                    None => {
                        self.appearance_filling = None;
                        self.appearance_build = None;
                        self.appearance_opening = None;
                        self.appearance_tiles_built.clear();
                        self.appearance.patch = PyramidGpu::placeholder(&self.device, &self.queue);
                        self.appearance.rebind(&self.device);
                        self.appearance_build_key = key;
                    }
                }
            }
            let t_filled = crate::clock::now_seconds();
            self.appearance_trace = [0.0; 4];
            if let (true, Some(ms)) = (self.appearance_build.is_some(), build_ms) {
                self.advance_appearance_patch(ms);
            }
            // A frame whose window work ran far past its slice says where (docs/46 row 104).
            let t_out = crate::clock::now_seconds();
            let total = (t_out - t_in) * 1000.0;
            if slice > 0.0 && total > 2.0 * slice + 10.0 {
                let [opening, sampling, passing, upload] = self.appearance_trace;
                log::info!(
                    "appearance: SLOW {total:.0} ms on a {slice:.1} ms slice: queue {:.0}, make \
                     ready {:.0}, build {:.0} (opening {opening:.0}, sampling {sampling:.0}, \
                     passing on {passing:.0}, upload {upload:.0})",
                    (t_queued - t_in) * 1000.0,
                    (t_filled - t_queued) * 1000.0,
                    (t_out - t_filled) * 1000.0,
                );
            }
        }

        /// **Open a patch build over a window**: every texel shows the globe's point sample until it
        /// is built; the texels shared with the build before — the same ground on the same
        /// world-anchored grid, in the same season — are adopted, and the tiles wholly inside that
        /// shared ground stay built. The device texture is the window's size from here on; slices
        /// write into it.
        /// **Make a window ready to open, a slice this frame** (docs/46 row 102), and open it
        /// when it is whole; the window opened, if one was. An unbuilt texel shows what the far
        /// field shows there, and where the window drawn covers, on another grid, ITS picture.
        /// (Before the globe exists, the rule itself, at once.)
        ///
        /// The window made ready is the one already in hand, if there is one: `wanted` begins
        /// the next only when none is (docs/46 row 104).
        fn fill_appearance_patch(
            &mut self,
            wanted: crate::terra::pyramid::Window,
            day: i64,
            slice_ms: f64,
        ) -> Option<crate::terra::pyramid::Window> {
            use crate::terra::pyramid::{Build, Filling, Unbuilt};
            let same_day = self.appearance_build_key.is_some_and(|(_, d)| d == day);
            let Some(far) = self.appearance_globe_look.as_ref() else {
                let epoch = self.celestial_epoch_s();
                let build = Build::new(
                    wanted,
                    self.planet_radius,
                    self.appearance_point_by_row(epoch),
                );
                self.appearance_filling = None;
                self.open_appearance_patch(build, same_day);
                return Some(wanted);
            };
            let mut filling = match self.appearance_filling.take() {
                Some((f, d)) if d == day => f,
                _ => {
                    self.appearance_fill_began = (crate::clock::now_seconds(), 0);
                    Filling::new(wanted, self.planet_radius)
                }
            };
            self.appearance_fill_began.1 += 1;
            let window = filling.window();
            let before = self
                .appearance_build
                .as_ref()
                .map(|b| &b.pyramid)
                .filter(|p| {
                    same_day && (p.window.base != window.base || p.window.sub != window.sub)
                });
            let until = crate::clock::now_seconds() + slice_ms / 1000.0;
            let whole = filling.advance(
                |la, lo, deg| {
                    before.and_then(|p| p.read(la, lo, deg)).unwrap_or_else(|| {
                        let (albedo, material) = far.at(la, lo);
                        let (mean_slope, slope_var) = far.shape_at(la, lo);
                        Unbuilt {
                            albedo,
                            material,
                            mean_slope,
                            slope_var,
                        }
                    })
                },
                || slice_ms > 0.0 && crate::clock::now_seconds() >= until,
            );
            if whole {
                let (t0, frames) = self.appearance_fill_began;
                log::info!(
                    "appearance: window {}x{} sub {} made ready over {frames} frames, {:.2} s; \
                     the window wanted now is sub {}{}",
                    window.w,
                    window.h,
                    window.sub,
                    crate::clock::now_seconds() - t0,
                    wanted.sub,
                    if wanted == window { ", this one" } else { "" }
                );
                self.open_appearance_patch(filling.finish(), same_day);
                Some(window)
            } else {
                self.appearance_filling = Some((filling, day));
                None
            }
        }

        /// **What the window drawn has just built, given to the window being made ready**
        /// (docs/46 row 104): the pieces of ground in `built` (level, rect of that level of the
        /// drawn window) are asked again of the drawn window as it stands now. A window on the
        /// drawn one's own grid needs none of it: it adopts those texels when it opens.
        fn pass_built_to_filling(
            &mut self,
            drawn: &crate::terra::pyramid::Pyramid,
            built: &[(u32, crate::terra::pyramid::Rect)],
        ) {
            use crate::terra::pyramid::Unbuilt;
            let Some((mut filling, day)) = self.appearance_filling.take() else {
                return;
            };
            let window = filling.window();
            let same_day = self.appearance_build_key.is_some_and(|(_, d)| d == day);
            let other_grid = drawn.window.base != window.base || drawn.window.sub != window.sub;
            if let (true, true, Some(far)) =
                (same_day, other_grid, self.appearance_globe_look.as_ref())
            {
                for (l, r) in built {
                    let lw = drawn.window.at_level(*l);
                    let dpt = lw.deg_per_texel();
                    let north = lw.north_deg() - r.y as f64 * dpt[1];
                    let west = lw.west_deg() + r.x as f64 * dpt[0];
                    // `Pyramid::read` answers a texel from the drawn level at least as wide
                    // as it: a level of the new window narrower than half this pass's texel
                    // reads levels this pass did not change.
                    let changed_above = if *l == 0 { 0.0 } else { dpt[1] * 0.5 };
                    filling.reread(
                        north - r.h as f64 * dpt[1],
                        north,
                        west,
                        west + r.w as f64 * dpt[0],
                        changed_above,
                        |la, lo, deg| {
                            drawn.read(la, lo, deg).unwrap_or_else(|| {
                                let (albedo, material) = far.at(la, lo);
                                let (mean_slope, slope_var) = far.shape_at(la, lo);
                                Unbuilt {
                                    albedo,
                                    material,
                                    mean_slope,
                                    slope_var,
                                }
                            })
                        },
                    );
                }
            }
            self.appearance_filling = Some((filling, day));
        }

        fn open_appearance_patch(
            &mut self,
            mut build: crate::terra::pyramid::Build,
            same_day: bool,
        ) {
            let window = build.pyramid.window;
            // ★ What the window shows when it opens (docs/46 row 104): the level its first
            // picture is complete at. From the window before, that is the level IT showed,
            // moved by the two windows' texels (a window twice as fine holds the same picture
            // one level up); from the far field alone, the level whose texel is the far
            // field's. Ground is then sampled from that level down.
            let top = window.levels() - 1;
            let own_deg = window.deg_per_texel()[1];
            let level_of = |deg: f64| (deg / own_deg).log2().ceil().clamp(0.0, top as f64) as u32;
            let from_far = self
                .appearance_grid()
                .map_or(top, |(_, h)| level_of(180.0 / h as f64));
            let old_whole = self.appearance_build.as_ref().is_some_and(|b| !b.pending());
            // Block by block (docs/46 row 107): the window before was looked at at one level
            // over the ground in view and another out of it, and this one begins as it was.
            match (self.appearance_build.as_ref(), same_day) {
                (Some(b), true) => {
                    let old_deg = b.pyramid.window.deg_per_texel()[1];
                    build.set_floors(|la, lo| {
                        b.floor_at(la, lo)
                            .map_or(from_far, |l| level_of(old_deg * f64::from(1u32 << l)))
                    });
                }
                _ => build.set_shown(from_far),
            }
            let old = self.appearance_build.take().map(|b| b.pyramid);
            let shared = match (&old, same_day) {
                (Some(p), true) => build.adopt(p),
                _ => None,
            };
            // A tile's ground is kept as built only when the window before had finished every
            // level of it; otherwise it is asked for again, from the level shown down.
            let keep: std::collections::HashSet<crate::terra::tiles::TileId> =
                match shared.filter(|_| old_whole) {
                    Some(r) => self
                        .appearance_tiles_built
                        .iter()
                        .copied()
                        .filter(|id| {
                            let (s, n, w, e) = id.bounds_deg();
                            window.rect_covering_deg(s, n, w, e).is_some_and(|t| {
                                t.x >= r.x
                                    && t.y >= r.y
                                    && t.x + t.w <= r.x + r.w
                                    && t.y + t.h <= r.y + r.h
                            })
                        })
                        .collect(),
                    None => std::collections::HashSet::new(),
                };
            self.appearance_tiles_built = keep;
            let whole = crate::terra::pyramid::Rect {
                x: 0,
                y: 0,
                w: window.w,
                h: window.h,
            };
            self.appearance_field_todo = match shared.filter(|_| old_whole) {
                Some(r) => rect_minus(whole, r),
                None => vec![whole],
            };
            // ★ The textures are made EMPTY and filled a slice a frame, the coarsest level
            // first; the pyramid bound before stays bound until they are whole (docs/46 row 99).
            // Encoding and uploading every level here was one frame of 0.35–0.8 s each time the
            // window moved — eight times in a descent from space.
            let gpu = PyramidGpu::create(
                &self.device,
                &self.queue,
                "appearance-patch",
                &build.pyramid,
            );
            let mut todo = std::collections::VecDeque::new();
            let whole_from = (PATCH_WHOLE_FROM_LEVEL as usize).min(build.pyramid.levels.len() - 1);
            for l in (whole_from..build.pyramid.levels.len()).rev() {
                let (w, h) = (build.pyramid.levels[l].w, build.pyramid.levels[l].h);
                let rows = (PATCH_OPEN_CHUNK_TEXELS / w.max(1)).max(1);
                let mut y = 0;
                while y < h {
                    let hh = rows.min(h - y);
                    todo.push_back((l as u32, crate::terra::pyramid::Rect { x: 0, y, w, h: hh }));
                    y += hh;
                }
            }
            let mut gpu = gpu;
            gpu.shown = build.shown();
            gpu.write_floor_map(&self.queue, build.floors().2);
            build.take_floor_changed();
            self.appearance_opening = Some(PatchOpening {
                gpu: Some(gpu),
                todo,
            });
            build.take_touched(); // every texel is in the opening's list
            self.appearance_build = Some(build);
            self.appearance_build_stats = PatchBuildStats {
                opened_s: crate::clock::now_seconds(),
                ..Default::default()
            };
        }

        /// **Every tile held that the build has not integrated becomes a rect of work**, nearest the
        /// camera first. The rect is widened by one texel west and one south: the texel west of a
        /// tile's edge differences its height against the tile's first column, and the row south of
        /// it against the tile's last row, so those neighbours are rebuilt with the tile.
        ///
        /// ★ Every ring (docs/46 row 97): the ground the finest ring does not reach is drawn from
        /// the ring beneath, so its appearance is integrated from it too — a coarser tile's rect,
        /// less the ground the finer ring covers in full, where that ring's own tiles answer.
        ///
        /// ★ **Only once the stream has settled** (docs/46 row 98), unless `now`. A texel is an
        /// integral of the surface, and while tiles are still landing the surface under the whole
        /// patch is still changing: a coarse ring answers where the finer ring will, a landing
        /// moves its neighbours' fades, and every smoothing band moves the ground again. Queued
        /// as each tile landed, this 1.57 M-texel window was integrated 6.2 times over (9.7 M
        /// texels natively, 7.3 M and 50 s in the browser; 2026-11-17). So the build waits for
        /// `TileStore::settled` — every tile asked for answered, measured or void, and smoothed —
        /// and then integrates each texel once. `now` is a rig saying no more answers are coming.
        fn queue_landed_tiles(&mut self, now: bool) {
            if !now && !self.tiles.settled() {
                return;
            }
            // ★ **Where no ring tile measures ground, the height field is the ground** (docs/46
            // row 102). A texel is built under a measuring tile, or when a height tile lands on
            // it. A window that opens over height tiles ALREADY held, on a body with no tile
            // set (every ring tile void), met neither: it kept the far field's first answer,
            // with no slope, for as long as it stood (measured 2026-12-22: the Moon from
            // 100 km down, flat). So the new ground of such a window is queued from the field.
            let field_todo = std::mem::take(&mut self.appearance_field_todo);
            let held = self.tiles.held_nearest_first();
            let Some(build) = self.appearance_build.as_mut() else {
                return;
            };
            if held.is_empty() && self.heights.is_some() {
                // In blocks, the middle of the window first: the eye is over it, and a window
                // a descent replaces before it is whole has at least built what is looked at.
                const BLOCK: u32 = 128;
                let (cx, cy) = (
                    build.pyramid.window.w as f64 / 2.0,
                    build.pyramid.window.h as f64 / 2.0,
                );
                let mut blocks = Vec::new();
                for r in field_todo {
                    let mut y = r.y;
                    while y < r.y + r.h {
                        let h = BLOCK.min(r.y + r.h - y);
                        let mut x = r.x;
                        while x < r.x + r.w {
                            let w = BLOCK.min(r.x + r.w - x);
                            blocks.push(crate::terra::pyramid::Rect { x, y, w, h });
                            x += w;
                        }
                        y += h;
                    }
                }
                let far = |b: &crate::terra::pyramid::Rect| {
                    (b.x as f64 + b.w as f64 / 2.0 - cx).hypot(b.y as f64 + b.h as f64 / 2.0 - cy)
                };
                blocks.sort_by(|a, b| far(a).total_cmp(&far(b)));
                for b in blocks {
                    build.enqueue(b);
                }
            }
            let window = build.pyramid.window;
            for id in held {
                if self.appearance_tiles_built.contains(&id) {
                    continue;
                }
                let (s, n, w, e) = id.bounds_deg();
                if let Some(r) = window.rect_covering_deg(s, n, w, e) {
                    let x = r.x.saturating_sub(1);
                    let whole = crate::terra::pyramid::Rect {
                        x,
                        y: r.y,
                        w: r.w + (r.x - x),
                        h: r.h + 1,
                    };
                    let finer = self
                        .tiles
                        .ring_above(id.z)
                        .and_then(|fz| self.tiles.ring_union_held(fz))
                        .and_then(|(fs, fn_, fw, fe)| window.rect_covering_deg(fs, fn_, fw, fe));
                    match finer {
                        Some(f) => {
                            for piece in rect_minus(whole, f) {
                                build.enqueue(piece);
                            }
                        }
                        None => build.enqueue(whole),
                    }
                }
                self.appearance_tiles_built.insert(id);
            }
        }

        /// **Forget the appearance built over the ground `id` changes** — the tile itself and the
        /// finer tiles above it, whose fade bands blend into it — so `queue_landed_tiles` builds
        /// them again from the surface as it now is. Keyed on the tile's ground, not its id: a
        /// ring's change is felt by the rings over the same ground (docs/46 row 97).
        ///
        /// ★ Not the coarser tiles beneath it. Their texels under this tile are this tile's to
        /// build, and it is queued for that; forgetting them too made every landing of one of 27
        /// tiles rebuild the whole window from the coarsest ring up — 41 M texels for 5.5 M, and
        /// the slices gate red (2026-11-08).
        /// **Build the appearance over one band of a tile again** — the texels under the pixels
        /// whose surface moved, and only those; the texels are world-anchored, so this is the
        /// same ground whichever ring's tile is asked about. A tile the build has not integrated
        /// yet needs nothing: its whole rect is queued from the moved surface when it is.
        fn rebuild_appearance_under(
            &mut self,
            (id, x, y, w, h): (crate::terra::tiles::TileId, usize, usize, usize, usize),
        ) {
            if !self.appearance_tiles_built.contains(&id) {
                return;
            }
            let Some(px) = self.tiles.get(&id).map(|t| t.px) else {
                return;
            };
            let Some(build) = self.appearance_build.as_mut() else {
                return;
            };
            let (s, n, lw, le) = id.bounds_deg_of_px(x, y, w, h, px);
            if let Some(r) = build.pyramid.window.rect_covering_deg(s, n, lw, le) {
                let x0 = r.x.saturating_sub(1);
                build.enqueue(crate::terra::pyramid::Rect {
                    x: x0,
                    y: r.y,
                    w: r.w + (r.x - x0),
                    h: r.h + 1,
                });
            }
        }

        fn forget_appearance_over(&mut self, id: crate::terra::tiles::TileId) {
            let (s, n, w, e) = id.bounds_deg();
            self.appearance_tiles_built.retain(|b| {
                if b.z < id.z {
                    return true;
                }
                let (bs, bn, bw, be) = b.bounds_deg();
                !(bs < n && bn > s && bw < e && be > w)
            });
        }

        /// **One slice of the patch build**: texels by the one surface rule until `slice_ms` has
        /// passed (0: until nothing is left), the ancestors of every texel touched re-coarsened, the
        /// regions changed written to the device. Logged when the window completes, with its price.
        fn advance_appearance_patch(&mut self, slice_ms: f64) {
            let Some(mut build) = self.appearance_build.take() else {
                return;
            };
            let t0 = crate::clock::now_seconds();
            // The window's first upload, before any texel is built: pieces until the slice is
            // spent, then the swap. A piece is encoded from the build as it stands NOW, so texels
            // built meanwhile are in it.
            if let Some(mut opening) = self.appearance_opening.take() {
                // ★ At the pace it always had, however much headroom the frame has (docs/46
                // row 104): given the whole of a 25 ms slice the browser took 0.3–0.5 s over
                // one of these frames, eight times the texture data in one go (measured
                // 2026-12-22, seven windows of a descent). Texture transfer is not the
                // frame's own compute and is not paced by it.
                let until = if slice_ms > 0.0 {
                    t0 + slice_ms.min(APPEARANCE_SLICE_MS) / 1000.0
                } else {
                    f64::INFINITY
                };
                loop {
                    // Bound as soon as the levels it shows are in.
                    let shown_in = opening
                        .todo
                        .front()
                        .map_or(true, |(l, _)| *l < build.shown());
                    if shown_in {
                        if let Some(gpu) = opening.gpu.take() {
                            self.appearance.patch = gpu;
                            self.appearance.rebind(&self.device);
                        }
                    }
                    let Some((l, r)) = opening.todo.pop_front() else {
                        break;
                    };
                    opening
                        .gpu
                        .as_ref()
                        .unwrap_or(&self.appearance.patch)
                        .write_rect(&self.queue, l, r, &build.pyramid.levels[l as usize]);
                    // The last piece is followed by the binding even when the slice is spent:
                    // a window whose upload ended exactly on a slice's end was dropped unbound,
                    // and its texels were then written into the window before's textures.
                    if crate::clock::now_seconds() >= until && !opening.todo.is_empty() {
                        break;
                    }
                }
                let bound = opening.gpu.is_none();
                if bound {
                    self.appearance.patch.uploaded_to =
                        opening.todo.front().map_or(0, |(l, _)| l + 1);
                }
                self.appearance_trace[0] = (crate::clock::now_seconds() - t0) * 1000.0;
                if !opening.todo.is_empty() {
                    self.appearance_opening = Some(opening);
                }
                if !bound {
                    self.appearance_build_stats.last_slice_ms =
                        (crate::clock::now_seconds() - t0) * 1000.0;
                    self.appearance_build_stats.last_slice_texels = 0;
                    self.appearance_build = Some(build);
                    return;
                }
            }
            let was_pending = build.pending();
            let mut stopped_at = f64::NAN;
            let done = if was_pending {
                // Stop sampling early by what sampling costs AFTER it stops, so the whole
                // share — samples, re-coarsening, passing on, upload — fits the slice. The cost
                // after is in proportion to the sampling (the texels touched are uploaded), so
                // it is kept as a ratio and kept from one window to the next: an absolute
                // reserve learnt on one slice was wrong on the next, now that the slice is the
                // frame's headroom, and every window began with none (61 ms on a 25 ms slice).
                let reserve_s = slice_ms / 1000.0 * self.appearance_tail_ratio
                    / (1.0 + self.appearance_tail_ratio);
                let deadline = if slice_ms > 0.0 {
                    t0 + slice_ms / 1000.0 - reserve_s
                } else {
                    f64::INFINITY
                };
                let epoch = self.celestial_epoch_s();
                let by_row = self.appearance_by_row(epoch);
                // ★ The ground in view first (docs/46 row 107): the disc under the eye that
                // the frame's farthest ray reaches, as texels of this window.
                build.set_view(self.appearance_view_reach_m.and_then(|reach_m| {
                    let dlat = (reach_m / self.planet_radius).to_degrees();
                    let dlon = dlat / self.fly.lat.to_radians().cos().max(1e-6);
                    build.pyramid.window.rect_covering_deg(
                        self.fly.lat - dlat,
                        self.fly.lat + dlat,
                        self.fly.lon - dlon,
                        self.fly.lon + dlon,
                    )
                }));
                // A level samples the ground at its own texel: the height field answers over
                // that footprint, and what lies beneath it comes back as roughness.
                build.advance(
                    |la, lo, footprint| {
                        // ★ The ground things stand on, band-limited to this texel: the same
                        // generated relief, from the same function and lattice, down to the
                        // texel's own size; the rungs below it come back as roughness
                        // (docs/46 row 115).
                        let s = self.surface_over(la, lo, Some(footprint), Some(footprint));
                        let (albedo, material) = by_row(&s, la, lo);
                        crate::terra::pyramid::Sample {
                            height_m: s.height_m + s.lit_offset_m,
                            albedo,
                            material,
                            slope_var: (s.slope_var_below + s.relief_slope_var_below) as f32,
                        }
                    },
                    || {
                        let now = crate::clock::now_seconds();
                        if now >= deadline {
                            stopped_at = now;
                            true
                        } else {
                            false
                        }
                    },
                )
            } else {
                0
            };
            let t_sampled = crate::clock::now_seconds();
            let touched = build.take_touched();
            // A native diagnostic: `PATCH_SLICE_TRACE=1` prints every slice that overran by more
            // than a millisecond, with where its time went. Free when off.
            static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            let trace = *TRACE.get_or_init(|| std::env::var_os("PATCH_SLICE_TRACE").is_some());
            let touched_summary: Vec<String> = if trace {
                touched
                    .iter()
                    .map(|(l, r)| format!("L{l}:{}x{}@{},{}", r.w, r.h, r.x, r.y))
                    .collect()
            } else {
                Vec::new()
            };
            let sampled = build.take_sampled();
            self.pass_built_to_filling(&build.pyramid, &sampled);
            let t_passed = crate::clock::now_seconds();
            if !self
                .appearance_opening
                .as_ref()
                .is_some_and(|o| o.gpu.is_some())
            {
                // The shader's floor over the whole window is what has reached the device;
                // what has been BUILT is the map's to say, block by block (docs/46 row 107).
                self.appearance.patch.shown = self.appearance.patch.uploaded_to;
            }
            for (l, r) in touched {
                if self.appearance.patch.wants(l, r) {
                    self.appearance.patch.write_rect(
                        &self.queue,
                        l,
                        r,
                        &build.pyramid.levels[l as usize],
                    );
                }
            }
            // ★ The levels a block may now be looked at, to the device, and the map that says
            // so (docs/46 row 107). Once the window's first upload is whole; a block a slice
            // has no time for keeps the level it has and follows on the next.
            if self.appearance_opening.is_none() {
                build.take_floor_changed();
                let until = t0 + slice_ms / 1000.0;
                let (_, _, floor) = build.floors();
                self.appearance
                    .patch
                    .follow_floors(&self.queue, &build.pyramid, floor, || {
                        slice_ms > 0.0 && crate::clock::now_seconds() >= until
                    });
            }
            let end = crate::clock::now_seconds();
            let ms = (end - t0) * 1000.0;
            self.appearance_trace[1] = (t_sampled - t0) * 1000.0;
            self.appearance_trace[2] = (t_passed - t_sampled) * 1000.0;
            self.appearance_trace[3] = (end - t_passed) * 1000.0;
            if trace && ms > slice_ms + 1.0 {
                println!(
                    "slice {ms:.2} ms: {done} texels, sampled until +{:.2} ms (deadline +{:.2}, stopped                      +{:.2}), coarsen {:.2} ms, upload {:.2} ms · touched {}",
                    (t_sampled - t0) * 1000.0,
                    (slice_ms / 1000.0 - self.appearance_build_stats.tail_ms.min(slice_ms * 0.5) / 1000.0)
                        * 1000.0,
                    if stopped_at.is_finite() { (stopped_at - t0) * 1000.0 } else { f64::NAN },
                    if stopped_at.is_finite() { (t_sampled - stopped_at) * 1000.0 } else { f64::NAN },
                    (end - t_sampled) * 1000.0,
                    touched_summary.join(" ")
                );
            }
            let st = &mut self.appearance_build_stats;
            st.last_slice_ms = ms;
            st.last_slice_texels = done;
            if stopped_at.is_finite() && stopped_at > t0 {
                let ratio = ((end - stopped_at) / (stopped_at - t0)).min(4.0);
                self.appearance_tail_ratio = 0.5 * self.appearance_tail_ratio + 0.5 * ratio;
            }
            if stopped_at.is_finite() {
                let tail = (end - stopped_at) * 1000.0;
                st.tail_ms = if st.tail_ms > 0.0 {
                    0.5 * st.tail_ms + 0.5 * tail
                } else {
                    tail
                };
            }
            if was_pending {
                st.frames += 1;
                st.ms += ms;
                st.texels += done;
                if !build.pending() {
                    let w = build.pyramid.window;
                    self.appearance_cost = (st.ms, st.texels, self.appearance_cost.2);
                    log::info!(
                        "appearance: patch pyramid {}x{} ({} levels, sub {}) built in {:.0} ms over {} \
                         frames · {} texels · {:.2} µs/texel · {:.1} s after it opened",
                        w.w,
                        w.h,
                        w.levels(),
                        w.sub,
                        st.ms,
                        st.frames,
                        st.texels,
                        st.ms * 1000.0 / st.texels.max(1) as f64,
                        crate::clock::now_seconds() - st.opened_s
                    );
                }
            }
            self.appearance_build = Some(build);
        }

        /// The patch pyramid's window: the ground the asked-for tile patch covers, on the land-cover
        /// raster's grid subdivided to the tiles' own pixel, under the texel ceiling. `None` until a
        /// patch has been asked for.
        fn patch_window(&self) -> Option<crate::terra::pyramid::Window> {
            let (lat, _, z, _) = self.tiles.want()?;
            let (lat_s, lat_n, lon_w, lon_e) = self.tiles.patch_bounds_deg()?;
            let (w, h) = self.appearance_grid()?;
            let base = crate::terra::pyramid::BaseGrid { w, h };
            // A tile spans an angle; this body's radius turns its pixel into ground (docs/73
            // §8.1) — on every body. (A body with a tile set kept the scheme's own sphere
            // instead: 0.1 % on Earth, and a branch on which body it was.)
            let target_m = crate::terra::tiles::pixel_ground_m(z, lat, 256) * self.planet_radius
                / crate::terra::tiles::SCHEME_RADIUS_M;
            Some(crate::terra::pyramid::Window::covering(
                base,
                lat_s,
                lat_n,
                lon_w,
                lon_e,
                target_m,
                self.planet_radius,
                APPEARANCE_PATCH_TEXELS,
            ))
        }

        /// The grid the far field is sampled on: the cover map's own where the body has one,
        /// otherwise the grid of its height field's whole level, otherwise none.
        fn appearance_grid(&self) -> Option<(u32, u32)> {
            match (self.landcover.as_ref(), self.heights.as_ref()) {
                (Some(r), _) => Some((r.w as u32, r.h as u32)),
                (None, Some(h)) if h.covers_the_body() => {
                    Some((h.whole_grid().w, h.whole_grid().h))
                }
                _ => None,
            }
        }

        /// **Build the globe pyramid**: the land-cover raster's own grid, one point per texel by the
        /// one surface rule — water where the level is above the raster's ground, otherwise the
        /// class's mixture in the season at that latitude — and every coarser level by combination.
        /// The season and each class's colour in it are computed once per row, since both depend on
        /// the latitude alone.
        fn build_appearance_globe(&mut self, day: i64) {
            let (w, h) = self.appearance_grid().unwrap_or((2, 1));
            let window = crate::terra::pyramid::Window::globe(w, h);
            let t0 = crate::clock::now_seconds();
            let epoch = self.celestial_epoch_s();
            let p = {
                let by_row = self.appearance_by_row(epoch);
                // Sampled at the globe's own texel: the height field answers over that
                // footprint, the level's slopes are the differences of those heights, and what
                // lies beneath a texel is its roughness (docs/73 §8 rule 3).
                let footprint = window.texel_m(self.planet_radius, 0)[1];
                crate::terra::pyramid::Pyramid::from_samples(
                    window,
                    self.planet_radius,
                    |lat, lon| {
                        // The same rule as a detail window (docs/46 row 115).
                        let s = self.surface_over(lat, lon, Some(footprint), Some(footprint));
                        let (albedo, material) = by_row(&s, lat, lon);
                        crate::terra::pyramid::Sample {
                            height_m: s.height_m + s.lit_offset_m,
                            albedo,
                            material,
                            slope_var: (s.slope_var_below + s.relief_slope_var_below) as f32,
                        }
                    },
                )
            };
            self.heights_in_far_field = self.heights.as_ref().is_some_and(|h| h.covers_the_body());
            self.cover_in_far_field = self.cover.as_ref().is_some_and(|c| c.covers_the_body());
            let ms = (crate::clock::now_seconds() - t0) * 1000.0;
            self.appearance_globe_look = Some(GlobeLook {
                w: p.levels[0].w as usize,
                h: p.levels[0].h as usize,
                albedo: p.levels[0].albedo.clone(),
                material: p.levels[0].material.clone(),
                mean_slope: p.levels[0].mean_slope.clone(),
                slope_var: p.levels[0].slope_var.clone(),
                relief: {
                    let l = &p.levels[0];
                    let n = l.mean_slope.len().max(1) as f64;
                    let mean: f64 = l
                        .mean_slope
                        .iter()
                        .map(|s| (s[0] as f64).powi(2) + (s[1] as f64).powi(2))
                        .sum();
                    let below: f64 = l.slope_var.iter().map(|&v| v as f64).sum();
                    ((mean / n).sqrt(), (below / n).sqrt())
                },
            });
            self.appearance.globe =
                PyramidGpu::upload(&self.device, &self.queue, "appearance-globe", &p);
            self.appearance.rebind(&self.device);
            self.appearance_globe_key = Some(day);
            self.appearance_cost.2 = ms;
            log::info!(
                "appearance: globe pyramid {w}x{h}, {} levels, built in {ms:.0} ms",
                p.levels.len()
            );
        }

        /// Hand the ground shader where the eye is and where the pyramids' windows lie.
        /// What the shader must be told of the window BOUND NOW: where it lies, its size and
        /// level count, and the level shown.
        fn window_uniform(&self) -> [[f32; 4]; 3] {
            let p = &self.appearance.patch;
            [
                p.window.map_or([0.0; 4], |w| {
                    let d = w.deg_per_texel();
                    [
                        w.west_deg() as f32,
                        w.north_deg() as f32,
                        (1.0 / d[0]) as f32,
                        (1.0 / d[1]) as f32,
                    ]
                }),
                p.window
                    .map_or([0.0; 4], |w| [w.w as f32, w.h as f32, p.levels as f32, 1.0]),
                [self.relief_exag as f32, p.shown as f32, 0.0, 0.0],
            ]
        }

        /// Whether the shader's word of the window is the window bound: the textures a frame
        /// draws and the place it draws them at are one window's.
        pub fn window_uniform_is_current(&self) -> bool {
            self.appear_written.get() == self.window_uniform()
        }

        fn write_appear_uniform(&self, eye: glam::DVec3) {
            let g = &self.appearance.globe;
            let [window, window2, scale] = self.window_uniform();
            let u = AppearUniforms {
                eye: [
                    eye.x as f32,
                    eye.y as f32,
                    eye.z as f32,
                    (1.0 / display_scale()) as f32,
                ],
                globe: g.window.map_or([0.0; 4], |w| {
                    let d = w.deg_per_texel();
                    [
                        (1.0 / d[0]) as f32,
                        (1.0 / d[1]) as f32,
                        g.levels as f32,
                        self.planet_radius as f32,
                    ]
                }),
                window,
                window2,
                scale,
            };
            self.appear_written.set([window, window2, scale]);
            self.queue
                .write_buffer(&self.appearance.uni, 0, bytemuck::bytes_of(&u));
        }

        /// **Where the last frame's time went**, ms: `[before the surface, tile and height
        /// housekeeping, the mesh, the window build, after it, the slice the build was given,
        /// the patch level shown, and of the time before the surface: the camera against the
        /// ground, the plants, the sun and sky, asking for the tile patch]` — for rigs (docs/46
        /// row 104).
        pub fn frame_phases(&self) -> Vec<f64> {
            let mut v = self.frame_phases_ms.to_vec();
            // The level looked at under the eye (docs/46 row 107).
            v.push(f64::from(
                self.appearance_build
                    .as_ref()
                    .and_then(|b| {
                        let at = b.floor_at(self.fly.lat, self.fly.lon)?;
                        let (x, y) = b.pyramid.window.texel_at_level0(self.fly.lat, self.fly.lon);
                        use crate::terra::pyramid::FLOOR_BLOCK;
                        let p = &self.appearance.patch;
                        let (bw, bh) = p.held_size;
                        let i = (y / FLOOR_BLOCK).min(bh - 1) * bw + (x / FLOOR_BLOCK).min(bw - 1);
                        Some(at.max(p.held.get(i as usize).map_or(0, |h| u32::from(*h))))
                    })
                    .unwrap_or(0)
                    .max(self.appearance.patch.shown),
            ));
            v.extend_from_slice(&self.frame_pre_ms);
            // What the window was doing when the frame ended: 1 being made ready, 2 being
            // handed to the device, 3 building, 4 waiting for the tile stream to settle,
            // 0 nothing left to do.
            v.push(if self.appearance_filling.is_some() {
                1.0
            } else if self.appearance_opening.is_some() {
                2.0
            } else if self.appearance_build.as_ref().is_some_and(|b| b.pending()) {
                3.0
            } else if !self.tiles.settled() {
                4.0
            } else {
                0.0
            });
            v.push(self.flora_stage_code);
            v
        }

        /// **The colour of the ground at a place, asked over a footprint** (`None`: as finely
        /// as it is known), by the one appearance rule: red, green, blue, then 1 under a liquid.
        /// Native diagnostics.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn ground_colour_at(&self, lat: f64, lon: f64, footprint_m: Option<f64>) -> Vec<f32> {
            let s = self.surface_over(lat, lon, None, footprint_m);
            let water_idx = materials::index_of(&self.mats, "water");
            let (a, _) = self.appearance_of(&s, lat, lon, self.celestial_epoch_s(), water_idx);
            vec![a[0], a[1], a[2], f32::from(u8::from(s.is_water))]
        }

        /// **The ground's height on a grid about a place**, metres above the datum, row-major
        /// from the north-west: `n × n` points over a square `2 × half_m` on a side, asked of
        /// the one surface rule at the model's floor — what the gun, a plant or a shot stands
        /// on there. For comparing the surface before and after a change to the rule.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn ground_heights_about(&self, lat: f64, lon: f64, half_m: f64, n: usize) -> Vec<f64> {
            let dlat = (half_m / self.planet_radius).to_degrees();
            let dlon = dlat / lat.to_radians().cos().max(1e-6);
            let f = |k: usize| (k as f64 + 0.5) / n as f64 * 2.0 - 1.0;
            let mut out = Vec::with_capacity(n * n);
            for j in 0..n {
                for i in 0..n {
                    out.push(
                        self.surface_here(
                            lat - f(j) * dlat,
                            lon + f(i) * dlon,
                            GROUND_DETAIL_FLOOR_M,
                        )
                        .height_m,
                    );
                }
            }
            out
        }

        /// The adapter this scene draws on, as it names itself.
        pub fn adapter_name(&self) -> String {
            self.adapter_name.clone()
        }

        /// ★ **The rings' answer for the window in hand, on the device and on the CPU**
        /// (docs/74): every level of the window is asked of `shaders/rings.wgsl` in one
        /// dispatch and of [`tiles::TileStore::stack_over`](crate::terra::tiles::TileStore)
        /// point by point, and the two are compared texel for texel. Rows of ten. First
        /// `[ms to lay the store out, ms to upload it, bytes uploaded, tiles' steepest pixel
        /// step m, greatest |height| m]`; then for each level `[level, texels, CPU µs a
        /// texel, ms to place the grid in the rings (f64), device ms (median of `reps`),
        /// device ms lowest, device ms highest, greatest |Δ height| m, greatest |Δ trust|,
        /// texels where one says ground and the other none]`.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn rings_on_device(&self, reps: usize) -> Vec<f64> {
            use crate::terra::rings_gpu::{read_answer, RingsPass};
            use crate::terra::tiles::DEVICE_VOID;
            let Some(window) = self.patch_window() else {
                return Vec::new();
            };
            let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1e3;
            let scheme = crate::terra::tiles::SCHEME_RADIUS_M / self.planet_radius;
            let pass = RingsPass::new(&self.device);
            let t = std::time::Instant::now();
            let image = self.tiles.device_rings();
            let layout_ms = ms(t);
            let t = std::time::Instant::now();
            let on = pass.upload(&self.device, &image);
            self.queue.submit(std::iter::empty());
            let _ = self.device.poll(wgpu::Maintain::Wait);
            let upload_ms = ms(t);
            // The steepest step between neighbouring pixels of any tile, and the greatest
            // height: what the comparison's bound is made of.
            let (mut step, mut high) = (0.0f64, 0.0f64);
            for cell in image.cells.iter().filter(|c| c[1] >> 31 != 0) {
                let px = (cell[1] & 0xFFFF) as usize;
                let at = |x: usize, y: usize| image.pixels[cell[0] as usize + y * px + x];
                for y in 0..px {
                    for x in 0..px {
                        let h = at(x, y);
                        if h == DEVICE_VOID {
                            continue;
                        }
                        high = high.max(f64::from(h.abs()));
                        for (nx, ny) in [(x + 1, y), (x, y + 1)] {
                            if nx < px && ny < px && at(nx, ny) != DEVICE_VOID {
                                step = step.max(f64::from((at(nx, ny) - h).abs()));
                            }
                        }
                    }
                }
            }
            let mut out = vec![
                layout_ms,
                upload_ms,
                (image.pixels.len() * 4 + image.cells.len() * 8) as f64,
                step,
                high,
            ];
            out.resize(10, 0.0);
            for l in 0..window.levels() {
                let lw = window.at_level(l);
                let (w, h) = (lw.w as usize, lw.h as usize);
                let lats: Vec<f64> = (0..lw.h).map(|y| lw.centre(0, y).0).collect();
                let lons: Vec<f64> = (0..lw.w).map(|x| lw.centre(x, 0).1).collect();
                let footprint = lw.texel_m(self.planet_radius, 0)[1] * scheme;
                let t = std::time::Instant::now();
                let axes = self.tiles.device_axes(&image, &lats, &lons, footprint);
                let axes_ms = ms(t);
                let run = pass.bind(&self.device, &on, &axes, lw.w, lw.h);
                // Three times to warm the pipeline, then timed: record, submit, wait.
                let mut times = Vec::with_capacity(reps);
                for rep in 0..reps + 3 {
                    let t = std::time::Instant::now();
                    let mut enc = self
                        .device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
                    pass.record(&mut enc, &run);
                    self.queue.submit(std::iter::once(enc.finish()));
                    let _ = self.device.poll(wgpu::Maintain::Wait);
                    if rep >= 3 {
                        times.push(ms(t));
                    }
                }
                times.sort_by(f64::total_cmp);
                let got = read_answer(&self.device, &self.queue, &run);
                let t = std::time::Instant::now();
                let mut want = Vec::with_capacity(w * h);
                for &la in &lats {
                    for &lo in &lons {
                        let (e, trust, _) =
                            self.tiles.stack_over(la, lo, footprint).blend(0.0, 1.0);
                        want.push((e, trust));
                    }
                }
                let cpu_us = t.elapsed().as_secs_f64() * 1e6 / (w * h) as f64;
                let (mut dh, mut dt, mut presence) = (0.0f64, 0.0f64, 0usize);
                for (g, c) in got.iter().zip(&want) {
                    if (g[1] > 0.0) != (c.1 > 0.0) {
                        presence += 1;
                        continue;
                    }
                    dh = dh.max((f64::from(g[0]) - c.0).abs());
                    dt = dt.max((f64::from(g[1]) - c.1).abs());
                }
                out.extend_from_slice(&[
                    f64::from(l),
                    (w * h) as f64,
                    cpu_us,
                    axes_ms,
                    times[times.len() / 2],
                    times[0],
                    times[times.len() - 1],
                    dh,
                    dt,
                    presence as f64,
                ]);
            }
            out
        }

        /// ★ **The rings AT each texel of the window in hand and the slope of their surface
        /// there, on the device and on the CPU** (docs/74 §10; docs/46 row 115): every level
        /// is asked of `rings.wgsl`'s `cs_point` in one dispatch, and of
        /// [`tiles::TileStore::stack_at`](crate::terra::tiles::TileStore) and `stack_slope`
        /// point by point. Rows of twelve. First `[tiles' steepest pixel step m, greatest
        /// |height| m, pixels a side of a tile, 0…]`; then for each level `[level, texels,
        /// CPU µs a texel, ms to place the grid (f64), device ms (median of `reps`), greatest
        /// |Δ trust|, greatest |Δ weight|, greatest |Δ ln feature size|, texels where one has
        /// a slope and the other none, greatest |Δ slope|, greatest |Δ slope| as a share of
        /// `slope_bound` there, texels whose stack is deeper than the device carries or
        /// whose ring count differs]`.
        ///
        /// The slope's bound is [`rings_gpu::point_slope_bound`](crate::terra::rings_gpu),
        /// derived there.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn point_rings_on_device(&self, reps: usize) -> Vec<f64> {
            use crate::terra::rings_gpu::{read_point, RingsPass, POINT_FLOATS, POINT_WEIGHTS};
            use crate::terra::tiles::DEVICE_VOID;
            let Some(window) = self.patch_window() else {
                return Vec::new();
            };
            let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1e3;
            let pass = RingsPass::new(&self.device);
            let image = self.tiles.device_rings();
            let on = pass.upload(&self.device, &image);
            let (mut step, mut high, mut tile_px) = (0.0f64, 0.0f64, 0usize);
            for cell in image.cells.iter().filter(|c| c[1] >> 31 != 0) {
                let px = (cell[1] & 0xFFFF) as usize;
                tile_px = tile_px.max(px);
                let at = |x: usize, y: usize| image.pixels[cell[0] as usize + y * px + x];
                for y in 0..px {
                    for x in 0..px {
                        let h = at(x, y);
                        if h == DEVICE_VOID {
                            continue;
                        }
                        high = high.max(f64::from(h.abs()));
                        for (nx, ny) in [(x + 1, y), (x, y + 1)] {
                            if nx < px && ny < px && at(nx, ny) != DEVICE_VOID {
                                step = step.max(f64::from((at(nx, ny) - h).abs()));
                            }
                        }
                    }
                }
            }
            let raster_step = self.raster_step_m().max(1.0);
            let mut out = vec![step, high, tile_px as f64];
            out.resize(12, 0.0);
            let Some(&finest_zoom) = image.zooms.first() else {
                return out;
            };
            for l in 0..window.levels() {
                let lw = window.at_level(l);
                let (w, h) = (lw.w as usize, lw.h as usize);
                let lats: Vec<f64> = (0..lw.h).map(|y| lw.centre(0, y).0).collect();
                let lons: Vec<f64> = (0..lw.w).map(|x| lw.centre(x, 0).1).collect();
                let t = std::time::Instant::now();
                let point = self.tiles.device_point_axes(&image, &lats, &lons);
                let axes_ms = ms(t);
                let run = pass.bind_point(&self.device, &on, &point, lw.w, lw.h, raster_step);
                let mut times = Vec::with_capacity(reps);
                for rep in 0..reps + 3 {
                    let t = std::time::Instant::now();
                    let mut enc = self
                        .device
                        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
                    pass.record_point(&mut enc, &run);
                    self.queue.submit(std::iter::once(enc.finish()));
                    let _ = self.device.poll(wgpu::Maintain::Wait);
                    if rep >= 3 {
                        times.push(ms(t));
                    }
                }
                times.sort_by(f64::total_cmp);
                let got = read_point(&self.device, &self.queue, &run);
                let (mut dt, mut dw, mut dbase, mut ds, mut share) =
                    (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
                let (mut presence, mut other) = (0usize, 0usize);
                let t = std::time::Instant::now();
                let mut cpu_s = 0.0;
                for (y, &la) in lats.iter().enumerate() {
                    if point.beyond[y] {
                        continue;
                    }
                    let finest_pixel =
                        crate::terra::tiles::pixel_ground_m(finest_zoom, la, tile_px as u32);
                    for (x, &lo) in lons.iter().enumerate() {
                        let t1 = std::time::Instant::now();
                        let stack = self.tiles.stack_at(la, lo);
                        let (_, trust, base) = stack.blend(0.0, raster_step);
                        let (_, slope) = self.tiles.stack_slope(&stack, la, lo, raster_step);
                        cpu_s += t1.elapsed().as_secs_f64();
                        let g = &got[(y * w + x) * POINT_FLOATS..][..POINT_FLOATS];
                        let (datums, n) = stack.datums();
                        if n > POINT_WEIGHTS || (g[3] as u32).count_ones() as usize != n {
                            other += 1;
                            continue;
                        }
                        for (k, d) in datums[..n].iter().enumerate() {
                            dw = dw.max((f64::from(g[4 + k]) - d.1).abs());
                        }
                        dt = dt.max((f64::from(g[0]) - trust).abs());
                        dbase = dbase.max((f64::from(g[1]) / base).ln().abs());
                        match (g[2] >= 0.0, slope) {
                            (true, Some(s)) => {
                                let d = (f64::from(g[2]) - s).abs();
                                ds = ds.max(d);
                                let bound = crate::terra::rings_gpu::point_slope_bound(
                                    base.max(1.0),
                                    s,
                                    finest_pixel,
                                    step,
                                    high,
                                    tile_px as f64,
                                );
                                share = share.max(d / bound);
                            }
                            (false, None) => {}
                            _ => presence += 1,
                        }
                    }
                }
                let _ = t;
                out.extend_from_slice(&[
                    f64::from(l),
                    (w * h) as f64,
                    cpu_s * 1e6 / (w * h) as f64,
                    axes_ms,
                    times[times.len() / 2],
                    dt,
                    dw,
                    dbase,
                    presence as f64,
                    ds,
                    share,
                    other as f64,
                ]);
            }
            out
        }

        /// **What one sample of the surface rule costs, by part**, in microseconds — the price
        /// every window texel, mesh vertex and plant pays (docs/46 row 105). `n × n` points
        /// over `span_deg` about a place, each asked over `footprint_m`:
        /// `[the height field, the rings, the whole surface rule, the rule and its appearance]`.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn surface_cost_us(
            &self,
            lat: f64,
            lon: f64,
            span_deg: f64,
            n: usize,
            footprint_m: f64,
        ) -> Vec<f64> {
            let at = |k: usize| {
                let (i, j) = ((k % n) as f64, (k / n) as f64);
                let f = |t: f64| (t + 0.5) / n as f64 - 0.5;
                (lat + f(j) * span_deg, lon + f(i) * span_deg)
            };
            let per = |f: &dyn Fn(f64, f64) -> f64| {
                let t0 = std::time::Instant::now();
                let mut sink = 0.0;
                for k in 0..n * n {
                    let (la, lo) = at(k);
                    sink += f(la, lo);
                }
                std::hint::black_box(sink);
                t0.elapsed().as_secs_f64() * 1e6 / (n * n) as f64
            };
            let scheme = crate::terra::tiles::SCHEME_RADIUS_M / self.planet_radius;
            let epoch = self.celestial_epoch_s();
            let by_row = self.appearance_by_row(epoch);
            vec![
                per(&|la, lo| {
                    self.heights
                        .as_ref()
                        .and_then(|h| h.answer_at(la, lo, Some(footprint_m)))
                        .map_or(0.0, |a| a.height_m)
                }),
                per(&|la, lo| {
                    self.tiles
                        .stack_over(la, lo, footprint_m * scheme)
                        .blend(0.0, 1.0)
                        .0
                }),
                per(&|la, lo| self.surface_over(la, lo, None, Some(footprint_m)).height_m),
                per(&|la, lo| {
                    let s = self.surface_over(la, lo, None, Some(footprint_m));
                    f64::from(by_row(&s, la, lo).0[0]) + s.height_m
                }),
                // What a window texel asks since row 115, and its parts.
                per(&|la, lo| {
                    self.surface_over(la, lo, Some(footprint_m), Some(footprint_m))
                        .height_m
                }),
                per(&|la, lo| self.tiles.stack_at(la, lo).blend(0.0, 1.0).0),
                per(&|la, lo| {
                    self.heights
                        .as_ref()
                        .and_then(|h| h.answer_at(la, lo, None))
                        .map_or(0.0, |a| a.height_m)
                }),
                per(&|la, lo| {
                    let st = self.tiles.stack_at(la, lo);
                    self.ground_slopes_from(&st, la, lo).0
                }),
            ]
        }

        /// Measured build costs: `[patch ms (summed over its slices), patch texels built, globe ms]`
        /// for the last patch window completed — for rigs and the HUD.
        pub fn appearance_cost(&self) -> Vec<f64> {
            vec![
                self.appearance_cost.0,
                self.appearance_cost.1 as f64,
                self.appearance_cost.2,
            ]
        }

        /// **The instant this scene's SKY is drawn for** (Unix seconds) — the one answer to "where are the
        /// Sun and the stars", used by both the terminator and the star field so they cannot disagree.
        ///
        /// Free-running wall clock unless [`Terra::set_epoch`] pins it.
        ///
        /// **Deliberately NOT the simulation's clock.** The flight advances on elapsed wall time, because
        /// that is a DURATION ("how much time passed since the last frame") while this is an INSTANT
        /// ("what is the sky at"). They are different questions and pinning one must not stop the other:
        /// a rig that froze the sky and the physics together could not film anything moving. Over the
        /// seconds a rig runs, the Sun moves ~0.02°, so nothing observable is inconsistent.
        fn celestial_epoch_s(&self) -> f64 {
            self.epoch_s.unwrap_or_else(crate::orbit::unix_now_seconds)
        }

        /// **Pin the sky to an instant**, so a visual test is reproducible.
        ///
        /// Robin, after a rig run came back black and looked like a renderer collapse when it was simply
        /// the night side: *"this being a test rig, you should be able to rotate earth as you see fit to
        /// run a test?"* Exactly — a rig should command the clock rather than wait for the sun.
        ///
        /// This is also what makes screenshot comparison honest. Two runs of IDENTICAL code differ by a
        /// mean of 2.5–4.8/255 purely because the Sun and the star field moved between them, which is
        /// large enough to swamp a real change: proving the anchored-tier work had not altered the picture
        /// needed a same-code control run to measure that drift first. With the epoch pinned there is no
        /// drift to control for.
        pub fn set_epoch(&mut self, unix_seconds: f64) {
            self.epoch_s = Some(unix_seconds);
        }

        /// Hand the sky back to the wall clock.
        pub fn clear_epoch(&mut self) {
            self.epoch_s = None;
        }

        /// **Put the daylight over this longitude**, by solving the engine's own solar law for the instant
        /// that does it (`orbit::epoch_for_sub_solar_lon`) and pinning the sky there. Returns the epoch.
        ///
        /// The solver lives in `orbit` rather than here, or in a rig, because "where is the Sun" must have
        /// one answer (Law II) — and the rule a harness would otherwise write for itself, subsolar
        /// longitude ≈ 180° − 15°·UTC_hours, is wrong by degrees: it has no equation of time and no
        /// sidereal/solar day distinction.
        pub fn set_epoch_sun_over_lon(&mut self, lon_deg: f64) -> f64 {
            let t =
                // ★ Solve near the epoch ALREADY PINNED, if there is one — not always near now.
                // Otherwise this silently threw away a date: a rig asking for "October, sun overhead"
                // got "today, sun overhead", and a seasons run reported the same season on four
                // different dates because the second call overwrote the first. Pinning a date and then
                // pinning the daylight are not in conflict; they are latitude and longitude of the
                // same instant.
                crate::orbit::epoch_for_sub_solar_lon(lon_deg, self.celestial_epoch_s());
            self.epoch_s = Some(t);
            t
        }

        /// Where the Sun is standing overhead right now, `[lat, lon]` in degrees — the engine answering
        /// from the law it draws with, so a caller never needs its own solar model.
        pub fn sub_solar(&self) -> Vec<f64> {
            let d = crate::orbit::solar_direction_earth_fixed(self.celestial_epoch_s());
            let (lat, lon) = crate::geo::lat_lon_from_dir(d);
            vec![lat, lon]
        }

        /// **How high the Sun stands above the horizon at this coordinate, in degrees** — negative
        /// when it is below, i.e. when it is night there.
        ///
        /// Robin (2026-08-03), looking at the gun on the Irish coast after dark: *"It's dark in
        /// Galway… let's switch back to Chile. Probably need a scene button where you can flip to
        /// wherever it's daylight of the two."* A scene needs to know which of its sites is lit, and
        /// the scene must not work that out for itself — solar geometry is the engine's, and a page
        /// doing its own spherical trig is a second answer to a question already answered here.
        ///
        /// It is `asin(up · sun)`: the local up from [`geo::tangent_frame`] against the solar
        /// direction the sky is already drawn with. No new physics — two existing primitives, dotted.
        pub fn sun_elevation_deg(&self, lat_deg: f64, lon_deg: f64) -> f64 {
            let sun = crate::orbit::solar_direction_earth_fixed(self.celestial_epoch_s());
            let (up, _, _) = crate::geo::tangent_frame(lat_deg, lon_deg);
            up.dot(sun).clamp(-1.0, 1.0).asin().to_degrees()
        }

        /// **How far through its autumn this latitude is**, 0..1 — a read, for rigs and HUDs, of the
        /// same `solar::senescence_fraction` the surface itself spends.
        pub fn senescence_at(&self, lat_deg: f64) -> f64 {
            crate::solar::senescence_fraction(lat_deg, self.celestial_epoch_s())
        }

        /// **Which land-cover class and which material the surface has at this coordinate** — the
        /// engine's own answer, as `"<class>:<material id>"`.
        ///
        /// A read, not a control: it changes nothing and decides nothing. It exists so a rig can check
        /// the PICTURE against the DATA instead of inferring one from the other. That distinction has
        /// already cost real time here — a frame the colour of cut lumber was read as a lighting fault
        /// for a whole session, and the thing that settled it was asking the engine what material it
        /// thought it was standing on (`docs/46` row 28).
        pub fn surface_material_at(&self, lat_deg: f64, lon_deg: f64) -> String {
            let class = self
                .landcover
                .as_ref()
                .map_or(1, |r| r.biome_at(lat_deg, lon_deg) as usize);
            // The whole mixture, so a rig sees what a land-cover class actually IS — "8:broadleaf_
            // foliage 0.45 + grass 0.35 + dirt 0.20" rather than a single name that hides two thirds
            // of the ground.
            let Some(mix) = self.biome_mix.get(class) else {
                return format!("{class}:<unmapped>");
            };
            let parts: Vec<String> = mix
                .iter()
                .map(|&(m, f)| format!("{} {:.2}", self.mats[m].id, f))
                .collect();
            format!("{class}:{}", parts.join(" + "))
        }

        /// **What measured elevation this view needs and does not have** — a JSON `[[z,x,y],…]`, nearest
        /// first, for a host to fetch and hand back through [`Terra::add_tile`].
        ///
        /// The ENGINE chooses, because which data to resolve is a resolution decision and those belong to
        /// the universe (docs/44); the host only performs the I/O, exactly as it already does for the
        /// world's own rasters. The zoom comes from `tiles::zoom_for_ground_size` asked with the observer's
        /// own resolvable size, so it is the same angular budget that sizes particle granularity and the
        /// raster hand-off — not a second opinion about what is worth seeing.
        ///
        /// Bounded by construction: a 3×3 patch that follows the camera, so this cannot ask for the planet.
        pub fn tiles_wanted(&self) -> String {
            let mut out = String::from("[");
            for (i, t) in self.tiles.missing().iter().take(16).enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&format!("[{},{},{}]", t.z, t.x, t.y));
            }
            out.push(']');
            out
        }

        /// Hand back a decoded tile — `data` is interleaved RGB(A), `px` square, terrarium-encoded, which
        /// is what the browser produces from the PNG by the same route it decodes the world's rasters.
        /// A tile the camera has already moved past is dropped rather than stored.
        ///
        /// ★ **Every tile asked for is answered** (docs/46 row 98): where the provider has none
        /// (a 404, a failed fetch) the host hands back ONE VOID PIXEL — `[0,0,0]`, `px = 1` — which
        /// is the provider's own encoding of "no measurement". The appearance patch waits for the
        /// stream to settle before it integrates, and an unanswered tile is a wait without end.
        pub fn add_tile(&mut self, z: u32, x: u32, y: u32, data: &[u8], px: u32) {
            let chans = if px > 0 {
                (data.len() / (px as usize * px as usize)).max(1)
            } else {
                return;
            };
            if chans < 3 || data.len() < (px * px) as usize * chans {
                return;
            }
            let before = self.tiles.len();
            let queued = self.tiles.insert(crate::terra::tiles::Tile::new(
                crate::terra::tiles::TileId { z, x, y },
                px,
                chans,
                data.to_vec(),
            ));
            // New measured ground is exactly the kind of change the tier cache CANNOT see: it is keyed on
            // where the camera is, and the camera did not move. Without this the tiles would arrive and
            // the mesh would keep drawing the surface it was built from — the same failure `set_cap_ladder`
            // has to guard against, and it would look like the streaming did nothing. A terraced
            // tile's surface is smoothed on the frames that follow (docs/46 row 96), and the mesh
            // is rebuilt then, from the smoothed surface, rather than twice.
            if self.tiles.len() != before {
                self.forget_appearance_over(crate::terra::tiles::TileId { z, x, y });
                if !queued {
                    self.tiles_changed_the_ground();
                }
            }
        }

        /// **One band of terrace smoothing a frame** (docs/46 row 96): a held tile's band facing
        /// a neighbour that landed is smoothed again with that neighbour as context; the patch
        /// texels built from its old surface are queued for rebuilding, and the mesh is rebuilt
        /// once the queue drains rather than once per band.
        fn advance_tile_smoothing(&mut self) {
            let (did, left) = self
                .tiles
                .advance_smoothing(TILE_SMOOTHING_SLICE_MS / 1000.0);
            if !did {
                return;
            }
            for band in self.tiles.take_resmoothed() {
                self.rebuild_appearance_under(band);
            }
            self.frames_since_tile_rebuild += 1;
            // The mesh follows the smoothed surface: when the queue drains, and every so often
            // while a stream keeps it full, so a descent is not drawn from raw tiles for seconds.
            if left == 0 || self.frames_since_tile_rebuild >= 15 {
                self.tiles_changed_the_ground();
                self.frames_since_tile_rebuild = 0;
            }
        }

        /// A tile landed or was smoothed: the mesh is owed a rebuild. Where the mesh is built
        /// across frames the debt is paid when the stream pauses ([`Settling`]), so a descent
        /// is not one rebuild after another; where it is built whole in the frame that asks,
        /// it is paid now.
        fn tiles_changed_the_ground(&mut self) {
            if self.mesh_slice_ms > 0.0 {
                self.mesh_owed.note();
            } else {
                self.invalidate_segment();
            }
        }

        /// How many streamed tiles are held — for a HUD, and for a rig to know the patch is complete
        /// before it believes a screenshot.
        pub fn tile_count(&self) -> usize {
            self.tiles.len()
        }

        /// **How this body's height field is written** (docs/73 §8.3): the `manifest.json` that
        /// `tools/body-heights` puts beside the tiles. From here on
        /// [`heights_wanted`](Self::heights_wanted) names tiles. False if it cannot be read.
        pub fn set_heights_manifest(&mut self, json: &str) -> bool {
            match crate::terra::heights::Manifest::parse(json) {
                Ok(m) => {
                    self.heights = Some(crate::terra::heights::Store::holding_whole(
                        m,
                        HEIGHTS_WHOLE_TILES,
                    ));
                    self.heights_in_far_field = false;
                    true
                }
                Err(e) => {
                    log::warn!("{e}");
                    false
                }
            }
        }

        /// **What this view needs fetched** — the one route by which measured data reaches a
        /// scene (docs/65, docs/73 §8.3): `[{"id":…,"url":…,"as":"pixels"|"bytes"},…]`. The
        /// engine decides what and from where, out of the body's own definition; the host
        /// fetches each URL, decodes it as asked, and hands it back by its id through
        /// [`add_data`](Self::add_data). It knows nothing of which body this is or what the
        /// data means. An item stays listed until it is answered.
        ///
        /// Listed, a few at a time: the body's height pyramid (its manifest, then the coarsest
        /// level whole, then each finer level out to where its texel is a pixel across —
        /// `terra::heights::Store::needed`), and the finer tiles of the patch under the camera
        /// (docs/46 row 27), alternately so neither waits on the other.
        pub fn data_wanted(&mut self) -> String {
            let mut heights: Vec<String> = Vec::new();
            if let Some(root) = self.heights_url.clone() {
                if !self.heights_manifest_answered {
                    heights.push(format!(
                        r#"{{"id":"height/manifest","url":"{root}/manifest.json","as":"bytes"}}"#
                    ));
                } else if let Some(store) = self.heights.as_mut() {
                    let (lat, lon, alt_m, pixel_rad) = self.heights_eye;
                    let needed = store.needed(lat, lon, alt_m, pixel_rad);
                    // Held half as far again as asked for, so a tile at the edge of need is not
                    // fetched and let go by turns. What is let go lay past where its texel is a
                    // pixel: the level above already answers there to within one, and the picture
                    // is not rebuilt for it.
                    let keep = store.needed(lat, lon, alt_m, pixel_rad / 1.5);
                    store.keep_only(&keep);
                    for k in store
                        .missing(&needed)
                        .iter()
                        .filter(|k| !self.heights_refused.contains(k))
                        .take(12)
                    {
                        heights.push(format!(
                            r#"{{"id":"height/{0}/{1}/{2}","url":"{root}/{0}/{1}/{2}.png","as":"pixels"}}"#,
                            k.level, k.row, k.col
                        ));
                    }
                }
            }
            let mut cover: Vec<String> = Vec::new();
            if let Some(root) = self.cover_url.clone() {
                if !self.cover_manifest_answered {
                    cover.push(format!(
                        r#"{{"id":"cover/manifest","url":"{root}/manifest.json","as":"bytes"}}"#
                    ));
                } else if let Some(store) = self.cover.as_mut() {
                    // Asked for and let go by the heights' rule, from the same eye.
                    let (lat, lon, alt_m, pixel_rad) = self.heights_eye;
                    let needed = store.needed(lat, lon, alt_m, pixel_rad);
                    let keep = store.needed(lat, lon, alt_m, pixel_rad / 1.5);
                    store.keep_only(&keep);
                    for k in store
                        .missing(&needed)
                        .iter()
                        .filter(|k| !self.cover_refused.contains(k))
                        .take(8)
                    {
                        cover.push(format!(
                            r#"{{"id":"cover/{0}/{1}/{2}","url":"{root}/{0}/{1}/{2}.png","as":"pixels"}}"#,
                            k.level, k.row, k.col
                        ));
                    }
                }
            }
            let mut rings: Vec<String> = Vec::new();
            let missing = self.tiles.missing();
            match self.tiles_url.clone() {
                Some(root) => {
                    for t in missing.iter().take(16) {
                        rings.push(format!(
                            r#"{{"id":"ring/{0}/{1}/{2}","url":"{root}/{0}/{1}/{2}.png","as":"pixels"}}"#,
                            t.z, t.x, t.y
                        ));
                    }
                }
                // A body with no finer set: every tile asked for is answered here, as not
                // measured, so nothing waits on a stream that does not exist (docs/46 row 98).
                None => {
                    for t in missing {
                        self.add_tile(t.z, t.x, t.y, &[0, 0, 0], 1);
                    }
                }
            }
            let mut out = String::from("[");
            let (mut a, mut b, mut c) = (rings.into_iter(), heights.into_iter(), cover.into_iter());
            let mut first = true;
            loop {
                let (x, y, z) = (a.next(), b.next(), c.next());
                if x.is_none() && y.is_none() && z.is_none() {
                    break;
                }
                for item in [x, y, z].into_iter().flatten() {
                    if !first {
                        out.push(',');
                    }
                    first = false;
                    out.push_str(&item);
                }
            }
            out.push(']');
            out
        }

        /// **Hand back what [`data_wanted`](Self::data_wanted) asked for**, by its id: the
        /// decoded pixels (three or four bytes each, `width` across) or the bytes as fetched
        /// (`width` 0). EMPTY data says the fetch failed: the item is answered as not there,
        /// and is not asked for again.
        pub fn add_data(&mut self, id: &str, data: &[u8], width: u32) {
            let mut part = id.split('/');
            let kind = part.next().unwrap_or("");
            let rest: Vec<&str> = part.collect();
            // A level's number is signed (a level finer than the body-wide grid is negative);
            // rows and columns are not.
            let nums: Vec<i64> = rest.iter().filter_map(|v| v.parse().ok()).collect();
            let tile = match nums.as_slice() {
                &[level, row, col] if row >= 0 && col >= 0 => {
                    Some((level as i32, row as u32, col as u32))
                }
                _ => None,
            };
            match (kind, rest.as_slice(), tile) {
                ("height", ["manifest"], _) => {
                    self.heights_manifest_answered = true;
                    if let Ok(json) = std::str::from_utf8(data) {
                        if !data.is_empty() {
                            self.set_heights_manifest(json);
                        }
                    }
                }
                ("height", _, Some((level, row, col))) => {
                    if data.is_empty() {
                        self.heights_refused.insert(crate::terra::heights::TileKey {
                            level,
                            row,
                            col,
                        });
                    } else {
                        self.add_height_tile(level, row, col, data);
                    }
                }
                ("cover", ["manifest"], _) => {
                    self.cover_manifest_answered = true;
                    if let Ok(json) = std::str::from_utf8(data) {
                        if !data.is_empty() {
                            self.set_cover_manifest(json);
                        }
                    }
                }
                ("cover", _, Some((level, row, col))) => {
                    let key = crate::terra::heights::TileKey { level, row, col };
                    if data.is_empty() || width == 0 {
                        self.cover_refused.insert(key);
                    } else {
                        self.add_cover_tile(key, data, width);
                    }
                }
                ("ring", _, Some((z, x, y))) if z >= 0 => {
                    let z = z as u32;
                    if data.is_empty() || width == 0 {
                        // The provider's own encoding of "no measurement" (docs/46 row 98).
                        self.add_tile(z, x, y, &[0, 0, 0], 1);
                    } else {
                        self.add_tile(z, x, y, data, width);
                    }
                }
                _ => log::warn!("add_data: nothing asked for `{id}`"),
            }
        }

        /// **The body's cover says what it holds** (`manifest.json` of the cover pyramid). Each
        /// channel it names takes the mixture the body's definition gives that name; a channel
        /// the definition does not name has none and colours nothing.
        fn set_cover_manifest(&mut self, json: &str) -> bool {
            match crate::terra::cover::Manifest::parse(json) {
                Ok(m) => {
                    self.cover_kinds = m
                        .channels
                        .iter()
                        .map(|name| self.cover_mix.get(name).cloned().unwrap_or_default())
                        .collect();
                    self.cover = Some(crate::terra::cover::Store::new(
                        m,
                        HEIGHTS_WHOLE_TILES as usize,
                    ));
                    self.cover_in_far_field = false;
                    true
                }
                Err(e) => {
                    log::warn!("{e}");
                    false
                }
            }
        }

        /// Hand back a cover tile: the decoded picture, `width` across, one to four bytes a
        /// pixel.
        fn add_cover_tile(&mut self, key: crate::terra::heights::TileKey, data: &[u8], width: u32) {
            let Some(store) = self.cover.as_mut() else {
                return;
            };
            let planes = store.manifest.channels.len() + 1;
            let pixels = width as usize * width as usize * planes;
            if pixels == 0 || !store.insert(key, data, data.len() / pixels) {
                return;
            }
            if let Some(bounds) = store.bounds_deg(key) {
                // The picture follows once the stream pauses (`advance_cover`).
                self.cover_landed.push(bounds);
                self.cover_quiet_frames = 0;
            }
        }

        /// How many cover tiles are held.
        pub fn cover_tile_count(&self) -> usize {
            self.cover.as_ref().map_or(0, |c| c.len())
        }

        /// **The picture catches up with the cover**, as it does with the heights
        /// ([`advance_heights`](Self::advance_heights)) and on the same counts: once no tile
        /// has landed for a while, the far field is built again the first time the cover's
        /// whole level is in, and the window's texels under the landed tiles are built again.
        /// Colour alone: the mesh is not touched.
        fn advance_cover(&mut self) {
            if self.cover_landed.is_empty() {
                return;
            }
            self.cover_quiet_frames += 1;
            self.cover_waiting_frames += 1;
            if self.cover_quiet_frames < HEIGHTS_SETTLE_FRAMES
                && self.cover_waiting_frames < HEIGHTS_WAIT_FRAMES
            {
                return;
            }
            let landed = std::mem::take(&mut self.cover_landed);
            self.cover_waiting_frames = 0;
            // The far field, the first time the cover's whole level is in.
            if !self.cover_in_far_field && self.cover.as_ref().is_some_and(|c| c.covers_the_body())
            {
                self.appearance_globe_key = None;
            }
            self.rebuild_window_under(landed);
        }

        /// Build again the texels of the window in hand that lie under each of these boxes
        /// `(south, north, west, east)`, degrees.
        fn rebuild_window_under(&mut self, boxes: Vec<(f64, f64, f64, f64)>) {
            let Some(build) = self.appearance_build.as_mut() else {
                return;
            };
            let lon = |x: f64| (x + 180.0).rem_euclid(360.0) - 180.0;
            for (s, n, w, e) in boxes {
                let (w, e) = if e - w >= 360.0 {
                    (-180.0, 180.0)
                } else {
                    (lon(w), lon(e))
                };
                if let Some(r) = build.pyramid.window.rect_covering_deg(s, n, w, e) {
                    let x0 = r.x.saturating_sub(1);
                    build.enqueue(crate::terra::pyramid::Rect {
                        x: x0,
                        y: r.y,
                        w: r.w + (r.x - x0),
                        h: r.h + 1,
                    });
                }
            }
        }

        /// Hand back a height tile: the decoded PNG's bytes, three or four to a texel.
        pub fn add_height_tile(&mut self, level: i32, row: u32, col: u32, data: &[u8]) {
            let Some(store) = self.heights.as_mut() else {
                return;
            };
            let n = (crate::terra::heights::TILE_SPAN * crate::terra::heights::TILE_SPAN) as usize;
            let key = crate::terra::heights::TileKey { level, row, col };
            if !store.insert(key, data, data.len() / n) {
                return;
            }
            let (Some(bounds), Some(texel)) = (store.bounds_deg(key), store.texel_m(level)) else {
                return;
            };
            // The picture follows once the stream pauses (`advance_heights`), not once a tile.
            self.heights_landed.push((texel, bounds));
            self.heights_quiet_frames = 0;
        }

        /// How many height tiles are held.
        pub fn height_tile_count(&self) -> usize {
            self.heights.as_ref().map_or(0, |h| h.len())
        }

        /// **The picture catches up with the height field**: once no tile has landed for
        /// [`HEIGHTS_SETTLE_FRAMES`] frames (or [`HEIGHTS_WAIT_FRAMES`] have passed since the
        /// first), what the landed tiles changed is redrawn, and only that:
        ///
        /// - the far field, the first time the coarsest level is whole;
        /// - the window's texels under each tile whose level is no finer than the window's own
        ///   texel — a finer level does not enter a texel sampled over its footprint;
        /// - the mesh, once.
        ///
        /// A burst of tiles costs one pass, not one each.
        fn advance_heights(&mut self) {
            if self.heights_landed.is_empty() {
                return;
            }
            self.heights_quiet_frames += 1;
            self.heights_waiting_frames += 1;
            if self.heights_quiet_frames < HEIGHTS_SETTLE_FRAMES
                && self.heights_waiting_frames < HEIGHTS_WAIT_FRAMES
            {
                return;
            }
            let landed = std::mem::take(&mut self.heights_landed);
            self.heights_waiting_frames = 0;
            self.invalidate_segment();
            if !self.heights_in_far_field
                && self.heights.as_ref().is_some_and(|h| h.covers_the_body())
            {
                self.appearance_globe_key = None;
            }
            if let Some(build) = self.appearance_build.as_ref() {
                let footprint = build.pyramid.window.texel_m(self.planet_radius, 0)[1];
                let under = landed
                    .into_iter()
                    .filter(|(texel, _)| *texel >= footprint)
                    .map(|(_, b)| b)
                    .collect();
                self.rebuild_window_under(under);
            }
        }

        /// **The altitude band the observer may occupy** (m). A world declares this in its camera block
        /// (`min_alt_m` / `max_alt_m`); Earth's says 2 m to 40,000 km, which is a statement about a person
        /// standing on a planet, not about what the engine can render.
        ///
        /// It is exposed because the scale-ladder rig has to ask a question the declared band cannot
        /// express: *does one continuous representation carry the view from interplanetary distance down to
        /// standing height* (docs/13, docs/23). `set_camera_pose` places the eye anywhere, but it CLAMPS the
        /// altitude the LOD machinery reads to this band, so outside it the cap, the blend and the near
        /// plane are all being told a different altitude from the one the eye is at — and a scale ladder
        /// that walked past the clamp would be measuring the clamp.
        ///
        /// Not a physics knob: nothing here changes what exists or how it moves, only how far the observer
        /// may stand. `FlyCamera::new`'s own floor of 0.1 m still applies and is not raised.
        pub fn set_alt_bounds(&mut self, min_alt_m: f64, max_alt_m: f64) {
            self.fly.min_alt = min_alt_m.max(0.1);
            self.fly.max_alt = max_alt_m.max(self.fly.min_alt);
            self.fly.alt_m = self.fly.alt_m.clamp(self.fly.min_alt, self.fly.max_alt);
        }

        /// Diagnostic knob — see `draw_matter`. Simulation is unaffected.
        pub fn set_draw_matter(&mut self, mode: u32) {
            self.draw_matter = mode;
        }

        /// How many pieces of matter the engine is holding in flight — for a HUD, and so a rig can assert
        /// that something is actually there rather than trusting a picture.
        pub fn flight_count(&self) -> usize {
            self.flight.bodies().len()
        }

        /// How many marks of matter were drawn last frame (bodies + shed vapour).
        pub fn drawn_count(&self) -> u32 {
            self.matter.drawn_count()
        }

        /// Mass the entry has ablated away so far (kg) — the trail, on the books.
        pub fn trail_mass_kg(&self) -> f64 {
            self.flight.trail().mass()
        }

        /// The lowest altitude (km) anything in flight has reached, and the fastest speed (km/s) — so a
        /// rig can tell "descending" from "stuck" without trusting a picture, and a HUD can say how far
        /// the entry has got.
        pub fn swarm_min_alt_km(&self) -> f64 {
            self.flight
                .bodies()
                .iter()
                .map(|b| (b.pos.length() - self.planet_radius) / 1000.0)
                .fold(f64::INFINITY, f64::min)
        }

        pub fn swarm_speed_kms(&self) -> f64 {
            self.flight
                .bodies()
                .iter()
                .map(|b| b.vel.length() / 1000.0)
                .fold(0.0, f64::max)
        }

        /// How the trail is FADING: parcels still resolved, the hottest and mass-mean temperature of
        /// what is left, and the mass that has finished cooling into the air. A trail dissipating is
        /// exactly these numbers moving — so they are readable rather than inferred from a picture.
        pub fn trail_parcels(&self) -> usize {
            self.flight.trail().parcels().len()
        }
        pub fn trail_hot_k(&self) -> f64 {
            self.flight.trail().temperature_range_k().0
        }
        pub fn trail_mean_k(&self) -> f64 {
            self.flight.trail().temperature_range_k().1
        }
        pub fn trail_merged_kg(&self) -> f64 {
            self.flight.trail().merged_kg()
        }

        pub fn world_name(&self) -> String {
            self.world_name.clone()
        }

        // docs/43 Phase 4 — the continuous fly-camera API (WASD + zoom(=altitude) + mouse-look). The JS host
        // maps input to these; the camera itself blends orbit⇄ground by altitude (see `terra::fly_camera`).

        /// Set the camera outright (lat/lon degrees, altitude metres, look yaw/pitch radians).
        /// **PLACE THE CAMERA** — `<position, heading>`, the first of the two verbs a scene gets.
        ///
        /// Robin (2026-08-03): *"place camera `<position, heading>` and camera-follow `<assembly>,
        /// `<relative position>`, `<heading>`."* This is a statement about where the observer STANDS,
        /// in the body's own frame, which is the frame a scene naturally knows things in ("the gun is
        /// at Galway; stand behind it"). Nothing about a camera MODEL crosses the boundary.
        ///
        /// It replaces `set_fly`, whose name was itself the problem: "fly" is a camera model, and a
        /// scene that names a camera model is a scene that has one.
        ///
        /// ★ **This is a request, not a placement.** The camera is matter (docs/46 row 36), so the eye
        /// ends up where the contact law allows — ask for a seat inside a mountain and you get one on
        /// its slope. Read [`Terra::altitude_m`] afterwards for where it actually is.
        pub fn place_camera(&mut self, lat: f64, lon: f64, alt_m: f64, yaw: f64, pitch: f64) {
            self.ride = None; // a scene that names a place has stopped following something
            self.fly.lat = lat;
            self.fly.lon = lon;
            self.fly.alt_m = alt_m.clamp(self.fly.min_alt, self.fly.max_alt);
            self.fly.yaw = yaw;
            self.fly.pitch = pitch;
            // ★★ **A PLACEMENT IS NOT A MOVEMENT** (docs/46 row 51). The camera is matter and its
            // contact sweep runs from where it last was to where it is going, which is right for a
            // camera that WALKS and wrong for one that is placed: the sweep from the old eye to a new
            // continent crosses every mountain on the straight line between, resolves against the
            // highest, and leaves the eye resting on a ridge it never visited.
            //
            // Measured before this line existed: `place_camera(45.3, -69.0, 1.7, ...)` produced an eye
            // **60 m** above the ground, `alt_m` recomputed to match, and every plant — placed on the
            // real surface — buried 58 m under the drawn one. Clearing the previous eye makes the sweep
            // start where the camera is, so a placement resolves against the ground it is placed on and
            // nothing else. The camera is still matter; it simply has no swept path when it did not
            // sweep.
            self.last_eye_m = None;
        }

        /// **CAMERA-FOLLOW** — `<assembly>, <relative position>, <heading>`, the second verb.
        ///
        /// `subject` names what to ride: `"heaviest"` for the largest thing in flight, or a body's id
        /// as a decimal string. `back_m`/`up_m`/`side_m` are an offset **in the subject's own frame**
        /// (behind where it is going, above it, beside it); `yaw`/`pitch` are the heading **relative to
        /// that frame**, so `0,0` looks where the subject is going and `yaw = π` looks back down the
        /// trajectory. Pass an empty subject to let go.
        ///
        /// ★★ **This deletes the scene's own chase camera**, which was 43 lines of vector maths run
        /// every frame — normalising a velocity, crossing it with the local up to build a basis, and
        /// scaling a standoff by the subject's radius. The engine knows where its own matter is; a
        /// scene reading that back to compute a camera position is the wrong side of docs/65. It also
        /// had the bug that follows from the standoff heuristic: riding a 7 cm cannonball put the eye
        /// a metre away and filled the frame with sky.
        pub fn camera_follow(
            &mut self,
            subject: &str,
            back_m: f64,
            up_m: f64,
            side_m: f64,
            yaw: f64,
            pitch: f64,
        ) -> bool {
            let subject = subject.trim();
            if subject.is_empty() || subject.eq_ignore_ascii_case("none") {
                self.ride = None;
                return false;
            }
            let which = if subject.eq_ignore_ascii_case("heaviest") {
                RideSubject::Heaviest
            } else {
                match subject.parse::<u64>() {
                    Ok(id) => RideSubject::Body(id),
                    Err(_) => {
                        log::warn!("camera_follow: no subject named '{subject}'");
                        return false;
                    }
                }
            };
            // Refuse to ride something that is not there, rather than silently pointing at nothing.
            let exists = match which {
                RideSubject::Heaviest => self.flight.heaviest().is_some(),
                RideSubject::Body(id) => self.flight.body(id).is_some(),
            };
            if !exists {
                self.ride = None;
                return false;
            }
            self.ride = Some(Ride {
                subject: which,
                back_m,
                up_m,
                side_m,
                yaw,
                pitch,
            });
            true
        }

        /// Is the camera riding something? Goes false on its own when the subject lands or is culled,
        /// so a scene does not have to watch for that.
        pub fn camera_is_following(&self) -> bool {
            self.ride.is_some()
        }

        /// WASD: move across the surface. `forward`/`right` are −1/0/+1 intents; the step scales with altitude
        /// (fast from orbit, metres-per-frame on the ground) so a keypress feels the same at every scale.
        pub fn move_tangent(&mut self, forward: f64, right: f64) {
            // Step ≈ a small fraction of the current altitude per frame, floored so ground movement still works.
            let step = (self.fly.alt_m * 0.02).max(2.0);
            self.fly
                .move_tangent(forward * step, right * step, self.planet_radius);
        }

        /// Zoom = altitude change. `notches` is the wheel delta (or +/−1); positive climbs, negative descends.
        pub fn zoom_alt(&mut self, notches: f64) {
            self.fly.zoom_alt((notches * 0.12).exp());
        }

        /// A pointer drag (pixel deltas): orbit high up, free-look near the ground (altitude-blended).
        pub fn drag_look(&mut self, dx: f64, dy: f64) {
            self.fly.drag(dx, dy);
        }

        /// Pan: slide across the surface by a pointer delta in DEVICE pixels, the same gesture the
        /// orbit band honours, expressed in this camera's rig. The SAME mover as the strafe keys
        /// (`FlyCamera::move_tangent`), fed metres instead of key intents: one pixel of the
        /// camera's frustum spans `2·alt·tan(fov_y/2)/h` metres of ground under a downward view, so
        /// the globe tracks the pointer one-for-one, map-style (dragging right carries the
        /// viewpoint west; screen y grows downward, and dragging down carries it north). The FOV is
        /// read from the same constant the projection is built from, never a second copy.
        pub fn pan_tangent(&mut self, dx_px: f64, dy_px: f64) {
            let m_per_px =
                2.0 * self.fly.alt_m * (0.5 * crate::terra::fly_camera::DEFAULT_FOV_Y).tan()
                    / self.config.height.max(1) as f64;
            self.fly
                .move_tangent(dy_px * m_per_px, -dx_px * m_per_px, self.planet_radius);
        }

        pub fn altitude_m(&self) -> f64 {
            self.fly.alt_m
        }
        pub fn latitude(&self) -> f64 {
            self.fly.lat
        }
        pub fn longitude(&self) -> f64 {
            self.fly.lon
        }

        /// ★ **Everything needed to reproduce what the viewer is seeing**, as JSON (Robin,
        /// 2026-11-08: a screenshot that carries the pose, so a picture a user sends can be stood
        /// in front of again). The fly camera's pose, the sky's instant and whether it is pinned,
        /// what is drawn, and what the stream held at that moment — the inputs, not the picture. [`restore_view_json`](Self::restore_view_json) takes it back.
        pub fn view_state_json(&self) -> String {
            let esc = |s: String| s.replace('\\', "\\\\").replace('"', "\\\"");
            let zooms: Vec<String> = self
                .tiles
                .ring_zooms()
                .iter()
                .map(|z| z.to_string())
                .collect();
            format!(
                concat!(
                    "{{\"lat\":{:.7},\"lon\":{:.7},\"alt_m\":{:.4},\"yaw\":{:.6},\"pitch\":{:.6},",
                    "\"epoch_s\":{:.3},\"epoch_pinned\":{},\"draw_flora\":{},",
                    "\"sun_elevation_deg\":{:.3},\"tiles_held\":{},\"tile_zooms\":[{}],",
                    "\"following\":{},\"world\":\"{}\",\"standing_on\":\"{}\"}}"
                ),
                self.fly.lat,
                self.fly.lon,
                self.fly.alt_m,
                self.fly.yaw,
                self.fly.pitch,
                self.celestial_epoch_s(),
                self.epoch_s.is_some(),
                self.draw_flora,
                self.sun_elevation_deg(self.fly.lat, self.fly.lon),
                self.tiles.len(),
                zooms.join(","),
                self.camera_is_following(),
                esc(self.world_name()),
                esc(self.ground_biome()),
            )
        }

        /// **Stand where a screenshot was taken**: the pose, the sky's instant and what is drawn,
        /// from [`view_state_json`](Self::view_state_json)'s output. Keys that
        /// are missing are left as they are. Returns how many were applied.
        pub fn restore_view_json(&mut self, json: &str) -> u32 {
            let num = |key: &str| -> Option<f64> {
                let k = format!("\"{key}\":");
                let i = json.find(&k)? + k.len();
                let rest = &json[i..];
                let end = rest
                    .find(|c: char| c == ',' || c == '}')
                    .unwrap_or(rest.len());
                rest[..end].trim().parse::<f64>().ok()
            };
            let flag = |key: &str| -> Option<bool> {
                let k = format!("\"{key}\":");
                let i = json.find(&k)? + k.len();
                let rest = json[i..].trim_start();
                if rest.starts_with("true") {
                    Some(true)
                } else if rest.starts_with("false") {
                    Some(false)
                } else {
                    None
                }
            };
            let mut applied = 0;
            if let (Some(lat), Some(lon), Some(alt)) = (num("lat"), num("lon"), num("alt_m")) {
                let yaw = num("yaw").unwrap_or(self.fly.yaw);
                let pitch = num("pitch").unwrap_or(self.fly.pitch);
                self.place_camera(lat, lon, alt, yaw, pitch);
                applied += 1;
            }
            if flag("epoch_pinned") == Some(true) {
                if let Some(e) = num("epoch_s") {
                    self.set_epoch(e);
                    applied += 1;
                }
            } else if let Some(e) = num("epoch_s") {
                // The sky was on the wall clock when the shot was taken; pin it to that instant so
                // the reproduction has the same light, and say so by returning it applied.
                self.set_epoch(e);
                applied += 1;
            }
            if let Some(f) = flag("draw_flora") {
                self.draw_flora = f;
                applied += 1;
            }
            applied
        }

        /// docs/43 Phase 6 — the surface type directly under the camera (for the HUD): the biome material id on
        /// land ("grass", "sand", "snow", …) or "ocean" over water.
        pub fn ground_biome(&self) -> String {
            let (lat, lon) = (self.fly.lat, self.fly.lon);
            // By the one surface rule (docs/46 row 93): the water's level above the ground makes
            // this the ocean, whatever the mask or the land-cover class says.
            let s = self.surface_here(lat, lon, GROUND_DETAIL_FLOOR_M);
            if s.is_water {
                return "ocean".to_string();
            }
            // The class's dominant constituent stands for it where ONE material is wanted — by the
            // one rule (`ground_material_at`), so the HUD names the material the ground is built from.
            self.mats
                .get(s.material)
                .map(|m| m.id.clone())
                .unwrap_or_default()
        }

        pub fn resize(&mut self, width: u32, height: u32) {
            if width == 0 || height == 0 {
                return;
            }
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            self.depth_view = create_depth_view(&self.device, width, height);
        }

        pub fn render(&mut self) -> Result<(), JsValue> {
            self.frame_started_s = crate::clock::now_seconds();
            let r_disp = self.planet_radius * display_scale(); // = 1.0 for Earth
                                                               // docs/43 Phase 4/5 — the fly camera builds the frame (absolute + camera-relative
                                                               // view·projection, the f64 eye, and the tangent frame). The terrain height under the camera
                                                               // keeps "altitude" above the local ground (not sea level).
            let aspect = self.config.width as f64 / self.config.height.max(1) as f64;

            // ★★ **THE CAMERA IS MATTER, and this is where that becomes true for Terra.**
            //
            // The eye the fly camera WANTS is resolved against the surface by the same contact law a
            // grain obeys, and where it ends up is where it is. Nothing below gets a say: the resolved
            // position is fed back into the camera itself, so the HUD's altitude, the LOD's idea of how
            // close the ground is, and the picture all read one position.
            //
            // What this replaces: `alt_m.clamp(min_alt, ..)` stacked on a ground height that was the
            // MAX over a 22 km neighbourhood. Two fudges, and neither could slide — a clamp only ever
            // pushes the eye straight UP, so a camera driven into a steep face popped through it.
            // **Riding an actor** (`camera_follow`): the engine knows where its own matter is, so it
            // seats the observer itself rather than handing coordinates out for a scene to do maths on.
            // The ride ENDS ITSELF when its subject lands or is culled — a scene should not have to
            // watch for that, and the old scene-side version had to.
            if let Some(ride) = self.ride {
                let body = match ride.subject {
                    RideSubject::Heaviest => self.flight.heaviest(),
                    RideSubject::Body(id) => self.flight.body(id),
                };
                match body {
                    Some(b) => {
                        let ds = display_scale();
                        let (eye_m, look, up) = crate::terra::fly_camera::ride_pose(
                            b.pos,
                            b.vel,
                            ride.back_m,
                            ride.up_m,
                            ride.side_m,
                            ride.yaw,
                            ride.pitch,
                        );
                        // The camera is matter wherever it is — a seat behind a shot is still a seat
                        // that cannot be inside a hillside.
                        let eye = self.camera_shell_resolve(eye_m * ds);
                        self.last_eye_m = Some(eye / ds);
                        let (la, lo) =
                            crate::geo::lat_lon_from_dir((eye / ds).normalize_or(glam::DVec3::Y));
                        self.fly.lat = la;
                        self.fly.lon = lo;
                        self.fly.alt_m = ((eye / ds).length()
                            - self.planet_radius
                            - self.ground_disp_at(la, lo) / ds)
                            .max(0.0);
                        self.cam_pose = Some((
                            eye.to_array(),
                            look.to_array(),
                            up.to_array(),
                            0.9,
                            self.fly.alt_m,
                        ));
                    }
                    None => {
                        self.ride = None;
                        self.cam_pose = None;
                    }
                }
            }

            if self.cam_pose.is_none() {
                let ds = display_scale();
                let ground0 = self.ground_disp_at(self.fly.lat, self.fly.lon);
                let (desired, _, _) = self.fly.view_basis(r_disp, ds, ground0);
                let resolved = self.camera_shell_resolve(desired);
                let m = resolved / ds;
                if (resolved - desired).length() > 0.0 {
                    let (la, lo) = crate::geo::lat_lon_from_dir(m.normalize_or(glam::DVec3::Y));
                    self.fly.lat = la;
                    self.fly.lon = lo;
                    self.fly.alt_m =
                        (m.length() - self.planet_radius - self.ground_disp_at(la, lo) / ds)
                            .max(0.0);
                }
                self.last_eye_m = Some(m);
            }

            let ground_disp = self.ground_disp_at(self.fly.lat, self.fly.lon);
            let t_flora0 = crate::clock::now_seconds();
            self.build_flora();
            let t_flora1 = crate::clock::now_seconds();
            // An externally supplied pose is the authority when there is one; otherwise the fly camera.
            // (docs/59 observer/universe, PR #81 — Sean's branch predates it and dropped the whole arm.)
            let view = match self.cam_pose {
                Some((eye, fwd, up, fov_y, alt_m)) => {
                    // How close is the engine's OWN matter? The camera may be riding a metre-wide fragment
                    // from eighty metres away while two hundred kilometres up, and a near plane derived
                    // from altitude would clip it (measured: it did — a black screen with a working HUD).
                    let eye_m = glam::DVec3::from_array(eye) / display_scale();
                    let nearest_m = self
                        .flight
                        .bodies()
                        .iter()
                        .map(|b| (b.pos - eye_m).length() - b.radius_m)
                        .fold(f64::INFINITY, f64::min)
                        .max(0.01);
                    crate::terra::fly_camera::FlyCamera::view_from_pose(
                        glam::DVec3::from_array(eye),
                        glam::DVec3::from_array(fwd),
                        glam::DVec3::from_array(up),
                        fov_y,
                        r_disp,
                        display_scale(),
                        aspect,
                        alt_m,
                        nearest_m,
                    )
                }
                None => self.fly.view(r_disp, display_scale(), aspect, ground_disp),
            };
            // Captured here because `view` is shadowed by a texture view further down; the FOV still has
            // exactly one source (`View::fov_y`), which is the point.
            let cam_fov_y = view.fov_y;
            // THE CAMERA-RELATIVE-EYE CONVENTION (terra::fly_camera module doc): every draw in this
            // scene uses `vp_rel` (eye at the origin). The eye leaves f64 only as a model translation
            // of −eye (static meshes) or already subtracted per-vertex (the cap); never as an
            // absolute f32 position, which cannot hold the final metres at planet radius.
            let view_proj = view.vp_rel;
            let eye = view.eye;
            // Static meshes are world-absolute; this f64-built translation makes their draw
            // camera-relative. Residual: ~2 f32 ULPs at planet radius, sub-pixel at the ≥15 km
            // distances where the coarse globe is visible (see the fly_camera precision tests).
            let rel_model = glam::DMat4::from_translation(-eye).as_mat4();
            // Triplanar texture anchor: the relief textures must stay glued to the SURFACE while
            // positions are camera-relative, so the shader re-adds the eye folded modulo the texture
            // tile period (8 m; globe.wgsl GLOBE_TEX_SCALE). Folded in f64, it is tiny in f32; the
            // full eye would just re-lose the precision the subtraction bought.
            let tile_p = 8.0 * display_scale();
            let anchor = glam::DVec3::new(
                eye.x.rem_euclid(tile_p),
                eye.y.rem_euclid(tile_p),
                eye.z.rem_euclid(tile_p),
            )
            .as_vec3();
            // The REAL direction to the Sun for right now (orbit::solar_direction_earth_fixed). What stood
            // here was `DVec3::new(1.0, 0.45, 0.6)` — a fixed vector whose comment called it "a pleasant ¾
            // lighting" while claiming the terminator was emergent. It was not: the globe was already
            // oriented to real time, so a decorative sun put noon in the wrong ocean and the day/night line
            // wherever it happened to land. Now the terminator is where the Sun actually puts it, and the
            // seasons come from the same declination that makes them real.
            let sun_dir = crate::orbit::solar_direction_earth_fixed(self.celestial_epoch_s());
            let sun_light = Vec3::new(sun_dir.x as f32, sun_dir.y as f32, sun_dir.z as f32);

            // ★★ **THE SKY'S OWN LIGHT, ONCE PER FRAME** (docs/46 row 56). The honest integral costs a
            // hemisphere of marches per NORMAL, so it is projected onto two bands here, on the CPU, and
            // the shader spends a dot product. Recomputed only when an INPUT moves — the sun's place in
            // the sky, or the eye's height, which is what the column looks like from — because a cache
            // keyed on anything else is the defect docs/46 row 52 records.
            {
                let up = view.eye.normalize_or(glam::DVec3::Y);
                let key = (
                    (sun_dir.dot(up) * 512.0).round() as f32,
                    (sun_dir.x * 256.0).round() as f32,
                    (sun_dir.z * 256.0).round() as f32,
                    (self.fly.alt_m.max(0.0).sqrt() * 4.0).round() as f32,
                );
                if self.sky_light_for != Some(key) {
                    self.sky_light_for = Some(key);
                    // 6x12 = 72 directions. `sky_irradiance_converges_as_the_hemisphere_is_refined`
                    // measures what refining buys; this is the grid a frame can afford, and the cost
                    // of being wrong about it is a slightly mis-shaped ambient, never a wrong physics.
                    self.sky_light = crate::atmosphere::sky_light(
                        &self.air_column,
                        self.fly.alt_m.max(0.0),
                        up,
                        sun_dir,
                        crate::atmosphere::SUN_GAIN as f64,
                        6,
                        12,
                    );
                }
            }

            // docs/43 Phase 5 — build the fine ground cap under the camera and cross-fade it in as we
            // descend. The fade/lift rules live in `terra::ground_cap` (natively tested). The hand-off
            // altitude is DERIVED from the rasters' own resolution against the docs/49 angular budget
            // (`ground_cap::handoff_alt_m`) — below it the planetary raster is being stretched, so the
            // cap (which resamples the same raster at the camera's own angular density) takes over.
            // The globe is skipped only once the cap is fully faded in AND genuinely covers the view
            // out past the horizon; that removal is what keeps the final metres free of the
            // cap-vs-globe depth fight.
            let alt_m = self.fly.alt_m;
            let cap_start_alt = crate::terra::ground_cap::handoff_alt_m(
                crate::terra::ground_cap::finest_texel_arc_m(
                    &[
                        self.landmask.as_ref(),
                        self.elevation.as_ref(),
                        self.landcover.as_ref(),
                    ],
                    self.planet_radius,
                )
                .unwrap_or(0.0),
                self.detail.angular_resolution,
            );
            let _ = cap_start_alt;
            let t_want0 = crate::clock::now_seconds();
            // **Ask for the measured elevation this view needs** (docs/46 row 27). The zoom is the docs/49
            // angular budget asked of a tile pyramid — the same "how fine can this viewer resolve" that
            // sizes everything else — and the patch is a bounded 3x3 that follows the camera, so a descent
            // walks the ladder down instead of downloading a planet. Costs nothing until a host answers.
            {
                // ★ **The patch is sized by the VIEW, on every body** (docs/46 rows 102, 105;
                // `tiles::zoom_for_view`): a tile at most as wide as the ground the frame
                // spans straight down, three tiles by three. A body with a finer tile set was
                // sized by its finest resolvable grain instead: its window was texels of
                // under half a pixel over a quarter of the frame (Earth at 20 km: 8.6 km of a
                // 31 km view), and everything round it the far field's one level.
                let across_m = 2.0 * alt_m.max(1e-3) * (0.5 * cam_fov_y).tan() * aspect;
                // The frame's farthest ray: the corner's angle from the axis, on top of the
                // axis's from straight down. Past 80 degrees the ground it meets is no part
                // of a window under the eye, and nothing is preferred.
                self.appearance_view_reach_m = {
                    let half_y = (0.5 * cam_fov_y).tan();
                    let corner = half_y.hypot(half_y * aspect).atan();
                    let off_nadir = (std::f64::consts::FRAC_PI_2 + self.fly.pitch).max(0.0);
                    let far = off_nadir + corner;
                    (far < 80f64.to_radians()).then(|| alt_m.max(1e-3) * far.tan())
                };
                let z =
                    crate::terra::tiles::zoom_for_view(across_m, self.fly.lat, self.planet_radius);
                // ★ No deeper than the DATA goes here (docs/46 row 89): the set publishes to zoom 15
                // everywhere and measures to zoom 15 only in places. A void tile, once seen, stops
                // the ladder at the zoom above it instead of being drawn as ground at sea level.
                // (A body with no finer set has nothing measured there to stop at: the patch
                // follows the view, and every tile of it is answered "not measured".)
                let z = if self.tiles_url.is_some() {
                    self.tiles
                        .deepest_measured_zoom(self.fly.lat, self.fly.lon, z)
                } else {
                    z
                };
                self.tiles.want_patch(
                    self.fly.lat,
                    self.fly.lon,
                    z,
                    crate::terra::tiles::VIEW_REACH,
                );
            }
            self.frame_pre_ms = [
                (t_flora0 - self.frame_started_s) * 1000.0,
                (t_flora1 - t_flora0) * 1000.0,
                (t_want0 - t_flora1) * 1000.0,
                (crate::clock::now_seconds() - t_want0) * 1000.0,
            ];
            self.heights_eye = (
                self.fly.lat,
                self.fly.lon,
                alt_m,
                cam_fov_y / self.config.height.max(1) as f64,
            );

            // **THE one surface** (docs/63): a segment whose extent is simply what is visible from here.
            if self.surface_loaded {
                // The tiles' own housekeeping first: a band of terrace smoothing, if one waits.
                let t0 = crate::clock::now_seconds();
                self.advance_tile_smoothing();
                if self.mesh_owed.due() {
                    self.invalidate_segment();
                }
                self.advance_heights();
                self.advance_cover();
                let t1 = crate::clock::now_seconds();
                // The mesh: shape alone.
                self.build_segment(&view, sun_light, anchor);
                let t2 = crate::clock::now_seconds();
                // Its appearance LAST of the frame's sliced work (docs/73; docs/46 row 104): the
                // pyramids are keyed on their inputs — the tiles held, the patch asked for, the
                // season — and the window's build takes the headroom the frame has left, which
                // it can only know once the mesh has taken its share. (It ran before the mesh,
                // on a fixed slice, and a frame in which the mesh was rebuilt paid both.)
                self.refresh_appearance();
                // ★ And the shader's word of the window AFTER the window's work (docs/46 row
                // 104): written with the mesh, before it, the frame a window was bound drew
                // its textures at the window before's place — a black frame on the Moon.
                self.write_appear_uniform(view.eye);
                let t3 = crate::clock::now_seconds();
                let ms = |a: f64, b: f64| (b - a) * 1000.0;
                self.frame_phases_ms[..4].copy_from_slice(&[
                    ms(self.frame_started_s, t0),
                    ms(t0, t1),
                    ms(t1, t2),
                    ms(t2, t3),
                ]);
                self.frame_after_ms = -t3;
            }

            // **The engine advances its own matter.** Terra's part is a wall-clock dt and the environment
            // this world presents; the flight law itself is `flight::Flight::step` — the same code the
            // ground patch runs, and the reason the swarm needs no Terra-specific physics (docs/59).
            {
                let now = crate::orbit::unix_now_seconds();
                // First frame, or a tab that was backgrounded: take one frame's worth rather than a gap.
                // Clamped to a THIRTIETH of a second, not a quarter. A long gap (a stalled frame, a
                // backgrounded tab) must not turn into a large catch-up step: the work that step implies
                // is what stalls the next frame, and the sim falling briefly behind wall-clock is a far
                // smaller lie than the page ceasing to respond.
                let dt = if self.last_frame_s <= 0.0 {
                    1.0 / 60.0
                } else {
                    (now - self.last_frame_s).clamp(0.0, 1.0 / 30.0)
                };
                self.last_frame_s = now;
                if !self.flight.bodies().is_empty() || !self.flight.trail().parcels().is_empty() {
                    // ONE call: the engine sizes its own substeps from the air's scale height. This used
                    // to substep HERE, from the frame time, which was a feedback loop — a slow frame asked
                    // for more substeps, which made the next frame slower, until the page stopped
                    // answering the mouse. (Robin: "we seem to lose camera controls when the engine is
                    // working.")
                    let env = &self.flight_env;
                    let arrivals = self.flight.step(env, &self.mats, dt);
                    for a in arrivals {
                        log::info!(
                            "arrival: {:.1} kg at {:.1} km/s, {:.0} K = {:.2e} J",
                            a.body.mass_kg,
                            a.body.vel.length() / 1000.0,
                            a.body.temp_k,
                            a.energy_j
                        );
                        self.impact_meets_the_plants(&a);
                    }
                    // What the engine is holding, as it must be drawn — mapped once, by the engine's rule,
                    // into buffers that persist across frames.
                    if self.draw_matter >= 1 {
                        let (drawn, inst) = (&mut self.drawn_buf, &mut self.inst_buf);
                        // **CAMERA-RELATIVE, like every other draw in this scene.** The eye is subtracted
                        // HERE, per particle, in f64 — the convention's "already subtracted per-vertex"
                        // case (the ground cap is the other one). `MatterField::draw` is handed `vp_rel`,
                        // which puts the eye at the ORIGIN, so an absolute position would be rendered a
                        // whole eye-vector away: at the surface that is ~1.0 display unit, an entire
                        // planet radius off screen.
                        //
                        // That is exactly what happened. Adopting the camera-relative convention
                        // (upstream-7) switched `view_proj` from `vp_abs` to `vp_rel` and gave the static
                        // meshes a −eye model matrix, but this upload still emitted absolute positions —
                        // his branch predates the MatterField, so there was nothing here to convert and
                        // nothing flagged it. MEASURED: a followed fragment at 1553 K with 1,778 items
                        // drawn rendered a completely black frame.
                        //
                        // Subtracting in f64 before the f32 cast also buys back precision the absolute
                        // form never had: raw f32 at Earth's radius has ~0.6 m ULP, which is larger than
                        // the fragments this camera exists to sit behind.
                        let eye_disp = eye;
                        self.flight.drawn_into(drawn, &self.flight_env, |p| {
                            (p * display_scale() - eye_disp).as_vec3()
                        });
                        inst.clear();
                        inst.extend(drawn.iter().map(|d| GpuParticle::of_matter(d, &self.mats)));
                        self.matter.upload(&self.queue, inst);
                    } else {
                        self.matter.upload(&self.queue, &[]);
                    }
                } else {
                    self.matter.upload(&self.queue, &[]);
                }
            }

            let air = self.air().seen_from(eye, 1.0 / display_scale());
            if !self.surface_loaded {
                // Fallback: the Phase-2 grain shell (used until a world's surface rasters build the globe mesh).
                let shell_spacing = self.planet_radius
                    * (4.0 * std::f64::consts::PI / self.shell_count as f64).sqrt();
                let grain_r = ((0.62 * shell_spacing) * display_scale()) as f32;
                const EXAG: f64 = TERRA_RELIEF_EXAG;
                let water_idx = materials::index_of(&self.mats, "water");
                for (i, uni) in self.shell_unis.iter().enumerate() {
                    let dir = crate::impact::fib_dir(i, self.shell_count);
                    let (lat, lon) = crate::geo::lat_lon_from_dir(dir);
                    // Land/ocean from the real Natural Earth mask (fallback: the built-in ASCII mask).
                    let is_land = self
                        .landmask
                        .as_ref()
                        .map(|r| r.land_at(lat, lon))
                        .unwrap_or_else(|| crate::planet::earth_surface_material(dir) == "granite");
                    // Land: biome material (land-cover) + real elevation displacement. Ocean: water at sea level.
                    let (mat_idx, elev_m) = if is_land {
                        let mi = self.ground_material_at(lat, lon);
                        let e = self
                            .elevation
                            .as_ref()
                            .map_or(0.0, |r| {
                                r.elevation_m_at(lat, lon, self.elev_range[0], self.elev_range[1])
                            })
                            .max(0.0);
                        (mi, e)
                    } else {
                        (water_idx, 0.0)
                    };
                    let m = &self.mats[mat_idx];
                    let pos = dir * (r_disp + elev_m * display_scale() * EXAG);
                    // Camera-relative translation (the convention above): subtracted in f64, cast small.
                    let spos = (pos - eye).as_vec3();
                    // Rayleigh atmosphere (docs/26): blue veil (added light) + two-way transmittance on the ground.
                    let v_dir = (eye - pos).normalize_or_zero();
                    let mu_v = dir.dot(v_dir);
                    let mu_s = dir.dot(sun_dir);
                    let cos_th = v_dir.dot(sun_dir);
                    let veil = crate::atmosphere::rayleigh_veil(
                        mu_v,
                        mu_s,
                        cos_th,
                        self.air_column.tau,
                        crate::atmosphere::SUN_GAIN as f64,
                        self.atm_twilight,
                    );
                    let tr = crate::atmosphere::rayleigh_transmit(mu_v, mu_s, self.air_column.tau);
                    let tint = [
                        m.albedo[0] * tr[0],
                        m.albedo[1] * tr[1],
                        m.albedo[2] * tr[2],
                        1.0,
                    ];
                    write_space_uniform(
                        &self.queue,
                        uni,
                        view_proj,
                        Mat4::from_translation(spos) * Mat4::from_scale(Vec3::splat(grain_r)),
                        sun_light,
                        tint,
                        [veil[0], veil[1], veil[2], 1.0],
                        air,
                        NO_GLOW,
                    );
                }
            }
            let output = self
                .surface
                .acquire()
                .map_err(|e| JsValue::from_str(&format!("acquire frame failed: {e}")))?;
            let view = output.view();
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("terra-frame"),
                });
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("terra-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            // ★ **Space is BLACK.** This was a declared dark blue (0.01/0.01/0.03) —
                            // a painted colour with nothing emitting it, and now that the sky is
                            // derived it was also a floor under every night measurement: the first
                            // sky rig read 3.9/4.1/9.3 for a "black" sky and that was entirely this.
                            // What is left when nothing is drawn is nothing (Law V).
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.depth_view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                // **THE AIR FIRST** (docs/66). Not a backdrop and not this scene's idea — the body's
                // own declared atmosphere, marched along each pixel's view ray by the same integral the
                // ground spends. It is the background because it is the farthest thing that is MATTER;
                // the ground draws over it, and the stars are summed INTO it below.
                //
                // The altitude handed over is height above SEA LEVEL, the surface the air column stands
                // on — NOT `fly.alt_m`, which is height above the ground underfoot and would put a
                // camera on a 4 km plateau inside 4 km of air that is not there.
                let sky_up = eye.normalize_or_zero().as_vec3();
                let sky_alt_m = ((eye.length() - r_disp) / display_scale()) as f32;
                self.sky.draw(
                    &self.queue,
                    &mut pass,
                    view_proj,
                    sky_up,
                    sky_alt_m,
                    sun_light,
                    &self.air_column,
                );
                // THEN THE STARS THROUGH IT. Terra's world frame is Earth-FIXED, so the inertial
                // catalogue is turned by Greenwich sidereal time: the stars wheel overhead once per
                // SIDEREAL day, four minutes shy of a solar one, which is why they rise earlier each
                // night. Nothing is animated — the same clock that puts the Sun in the sky puts the
                // stars in it. They are drawn AFTER the air and SUM with it, so daylight drowns them
                // for the reason it really does.
                if let Some(stars) = self.stars.as_ref() {
                    let gmst = crate::sky::gmst_rad(self.celestial_epoch_s());
                    stars.draw(
                        &self.queue,
                        &mut pass,
                        view_proj,
                        Mat4::from_rotation_y(-gmst as f32),
                        // Camera-relative: `view_proj` has the eye at the origin, so the billboards
                        // hang around the origin too; same sky, none of the absolute-eye rounding.
                        Vec3::ZERO,
                        // Terra does not carry a heliocentric position, so the observer is taken as Sol.
                        // The error is Earth's 1 AU baseline: at most 1 arcsecond of parallax for the
                        // nearest star, against a ~4 arcminute pixel — a thousandth of a pixel. FLAGGED,
                        // and it becomes exact the moment this scene knows where Earth is in its orbit.
                        glam::Vec3::ZERO,
                        // Any distance works (the shader pins depth); this keeps the billboards clear of
                        // the globe so the near plane never cuts into them.
                        1_000.0,
                        self.config.width as f32,
                        self.config.height as f32,
                        80.0,
                        Some((sky_up, sky_alt_m, sun_light, &self.air_column)),
                    );
                }
                if self.surface_loaded {
                    // **ONE surface** (docs/63): the segment, whose extent is simply what is visible from
                    // here. There is no cross-fade, no depth-fight lift and no "does the cap cover enough
                    // to skip the globe" decision, because all of that existed to mediate between two
                    // meshes drawing the same planet, and there is one.
                    if let (Some(gpu), Some(uni)) =
                        (self.segment_gpu.as_ref(), self.segment_uni.as_ref())
                    {
                        // The ground's own pipeline (docs/73): the mesh carries shape, the
                        // appearance pyramid at group 1 says what colour and how rough, per pixel.
                        pass.set_pipeline(&self.ground_pipeline);
                        pass.set_bind_group(1, &self.appearance.bind, &[]);
                        draw(&mut pass, uni, gpu);
                    }
                    // **The cannon**, standing where it was emplaced. Its geometry came from its
                    // assembly and its uniform was written in `build_segment` beside the surface it
                    // stands on; this only draws it.
                    if let (Some(gpu), Some(uni)) =
                        (self.cannon_gpu.as_ref(), self.cannon_uni.as_ref())
                    {
                        if self.cannon_at.is_some() {
                            pass.set_pipeline(&self.globe_pipeline);
                            draw(&mut pass, uni, gpu);
                        }
                    }
                    // **The plants standing near the eye.** Same surface pipeline the ground and the
                    // gun use — a tree is matter with a shape, not a special kind of thing.
                    if let (Some(gpu), Some(uni)) =
                        (self.flora_gpu.as_ref(), self.flora_uni.as_ref())
                    {
                        if self.draw_flora && self.flora_at.is_some_and(|b| b.n > 0) {
                            // Every whole plant: its kind's mesh, once for each place one stands.
                            if let Some(places) = self.flora_places.as_ref() {
                                pass.set_pipeline(&self.flora_pipeline);
                                pass.set_bind_group(0, &uni.bind, &[]);
                                pass.set_vertex_buffer(1, places.slice(..));
                                for (kind, &(first, n)) in
                                    self.flora_kind_gpu.iter().zip(&self.flora_places_of)
                                {
                                    if n > 0 {
                                        pass.set_vertex_buffer(0, kind.vertex_buf.slice(..));
                                        pass.set_index_buffer(
                                            kind.index_buf.slice(..),
                                            wgpu::IndexFormat::Uint32,
                                        );
                                        pass.draw_indexed(0..kind.index_count, 0, first..first + n);
                                    }
                                }
                            }
                            // And the plants with vertices of their own.
                            if gpu.index_count > 0 {
                                pass.set_pipeline(&self.globe_pipeline);
                                draw(&mut pass, uni, gpu);
                            }
                        }
                    }
                } else {
                    pass.set_pipeline(&self.pipeline);
                    for uni in self.shell_unis.iter() {
                        draw(&mut pass, uni, &self.sphere_gpu);
                    }
                }
                // The engine's matter, last: it is emissive and additive, so it brightens whatever it is
                // in front of. The projection scales come from the field of view THIS FRAME was built with
                // (`View::fov_y`) — not a second copy of it, which is how a "one pixel" floor stops being
                // one pixel the moment anyone changes the FOV.
                let proj_y = 1.0 / (cam_fov_y * 0.5).tan() as f32;
                let proj_x = proj_y / aspect.max(1e-3) as f32;
                if self.draw_matter >= 2 {
                    self.matter.draw(
                        &mut pass,
                        &self.queue,
                        view_proj,
                        display_scale() as f32,
                        (proj_x, proj_y),
                        self.config.height as f32,
                    );
                }
            }
            // ★★ **ASK THE DEVICE WHAT IT HOLDS** (docs/68 §6b). Recorded into THIS frame's encoder, so
            // the answer is about the buffer as this frame saw it. One request, collected later — a
            // browser cannot block on `map_async`, and a question to another processor arriving later
            // is the honest shape rather than a limitation.
            // ONE-SHOT per rebuild: the copy is 6.6 MB and the question only has one answer per
            // upload. `flora_verified` stops it entirely once the device has confirmed a match, so the
            // steady state costs nothing.
            if self.flora_readback.is_none() && !self.flora_verified {
                // The places when the plants are instances, else the placed mesh's indices.
                let placed: u64 = self.flora_places_of.iter().map(|&(_, n)| n as u64).sum();
                let asked = match (self.flora_places.as_ref(), self.flora_gpu.as_ref()) {
                    (Some(places), _) if placed > 0 => {
                        Some(("terra-flora PLACES", places, placed * 64))
                    }
                    (_, Some(gpu)) if gpu.index_count > 0 => Some((
                        "terra-flora INDICES",
                        &gpu.index_buf,
                        (gpu.index_count as u64) * 4,
                    )),
                    _ => None,
                };
                if let Some((label, buf, bytes)) = asked {
                    self.flora_readback = Some(crate::renderer::Readback::request(
                        &self.device,
                        &mut encoder,
                        label,
                        buf,
                        bytes,
                        self.flora_indices,
                    ));
                }
            }
            self.queue.submit(std::iter::once(encoder.finish()));
            // The map only means anything once the copy has been submitted.
            if let Some(rb) = self.flora_readback.as_ref() {
                if !self.flora_readback_begun {
                    rb.begin();
                    self.flora_readback_begun = true;
                }
            }
            if let Some(rb) = self.flora_readback.as_ref() {
                if let Some(held) = rb.collect() {
                    log::info!("{}", rb.verdict().unwrap_or_default());
                    self.flora_verified = !held.is_blank();
                    self.flora_readback = None;
                }
            }
            output.present();
            // How long the frame ran after its window build: what the next one leaves room for.
            if self.frame_after_ms < 0.0 {
                self.frame_after_ms =
                    (crate::clock::now_seconds() + self.frame_after_ms).max(0.0) * 1000.0;
                self.frame_phases_ms[4] = self.frame_after_ms;
            }
            Ok(())
        }

        /// docs/43 Phase 3 — build the displaced cube-sphere globe surface from the loaded rasters. The ocean is
        /// integrated into the same mesh (ocean cells sit at exactly sea level with the water material), so there
        /// is no separate ocean shell and no coast z-fighting. `EXAG` exaggerates relief so it reads on a radius-1
        /// globe (Everest is only ~0.05% of Earth's radius); the true ratio returns with the ground LOD (Phase 5).
        /// **THE ground height at a coordinate** (metres above sea level), and the size of the finest
        /// datum that answered — measured elevation where a streamed tile covers, the shipped raster
        /// otherwise, blended exactly as the mesh blends them.
        ///
        /// ★★ This is an ASSOCIATED function taking its inputs rather than a method, so the segment
        /// builder — which already holds `&self` pieces split across a mutable borrow — calls the SAME
        /// code the camera and the cannon call. That is the whole point of it existing.
        ///
        /// **It replaces three different answers to one question** (Law II), found 2026-08-03:
        ///   1. a closure inside `build_segment`, raster blended with streamed tiles — what the mesh
        ///      draws, i.e. the surface you can actually see;
        ///   2. `ground_disp_at`, raster only with NO tiles and a 3×3 **max over ±0.2° (~22 km)** — a
        ///      "clearance envelope" that held the eye above the highest peak within 22 kilometres;
        ///   3. and (2) again, used to stand the cannon, so **the gun floated above its own ground**
        ///      whenever a hill stood anywhere within 22 km. That was a real bug and it shipped.
        ///
        /// The envelope existed to stop the camera flying into a mountain. That is a CONTACT problem
        /// and it now has a contact answer (`camera_shell_resolve`): the camera is matter, it rests
        /// against the surface and slides along it. Inflating the ground to fake a collision is exactly
        /// the clamp fudge Law V forbids — and it could only ever push the eye straight up.
        #[allow(clippy::too_many_arguments)]
        fn ground_elev_m(
            elevation: Option<&crate::terra::raster::Raster>,
            tiles: &crate::terra::tiles::TileStore,
            elev_lo: f64,
            elev_hi: f64,
            raster_step_m: f64,
            lat: f64,
            lon: f64,
            mask_sea: bool,
            sea_level_m: f64,
        ) -> (f64, f64) {
            Self::ground_elev_from(
                &tiles.stack_at(lat, lon),
                elevation,
                elev_lo,
                elev_hi,
                raster_step_m,
                lat,
                lon,
                mask_sea,
                sea_level_m,
                None,
            )
        }

        /// [`ground_elev_m`](Self::ground_elev_m) from the rings' answers already in hand — the
        /// surface rule asks the stack once per point and reads the height, the datums and the
        /// slope's trust from that one answer (docs/46 row 99).
        #[allow(clippy::too_many_arguments)]
        fn ground_elev_from(
            stack: &crate::terra::tiles::Stack,
            elevation: Option<&crate::terra::raster::Raster>,
            elev_lo: f64,
            elev_hi: f64,
            raster_step_m: f64,
            lat: f64,
            lon: f64,
            mask_sea: bool,
            sea_level_m: f64,
            // The body's own height field's answer here, where it has one (docs/46 row 101): it
            // is then the ground beneath the rings, and the raster and its mask are not asked.
            field_m: Option<f64>,
        ) -> (f64, f64) {
            if let Some(h) = field_m {
                let (h, _, base) = stack.blend(h, raster_step_m.max(1e-3));
                return (h, base);
            }
            let e_raster = elevation.map_or(0.0, |r| r.elevation_m_at(lat, lon, elev_lo, elev_hi));
            // ★ **The mask's one remaining job** (docs/46 row 93). Where the 1:110 m mask says sea,
            // the raster's texel there is a coastal mean of hills and sea floor (Galway Bay's mouth
            // reads +34 m) and cannot be the surface — so the ground is bounded to the water's
            // level. The mask no longer decides where water IS; the ground and the level do.
            let e_raster = if mask_sea {
                e_raster.min(sea_level_m)
            } else {
                e_raster
            };
            // ★ UNCLAMPED, both branches. `.max(0.0)` stood here and drew every sea floor a tile
            // measured as a plain at exactly sea level, wearing the land-cover class (the Ireland gun
            // site: tile −20 m, drawn as grass at 0 m, 2026-11-02). The water that covers a floor
            // is `terra::hydro`'s to place; a shore in a declared dry basin is land below zero.
            // Down the whole stack of rings (docs/46 row 97): each ring fades to the one beneath
            // it, and only the coarsest to the raster.
            let (h, _, base) = stack.blend(e_raster, raster_step_m.max(1e-3));
            (h, base)
        }

        /// The pixel size of the shipped elevation raster on the ground, metres — the coarsest datum.
        fn raster_step_m(&self) -> f64 {
            match (self.elevation.as_ref(), self.heights.as_ref()) {
                (Some(r), _) => 2.0 * std::f64::consts::PI * self.planet_radius / r.w.max(1) as f64,
                // A body with no raster: its height field's whole level is the coarsest datum.
                (None, Some(h)) => h.whole_grid().texel_m(h.whole_grid().h / 2)[1],
                (None, None) => 90.0,
            }
        }

        /// ★★★ **HOW HIGH IS THE GROUND HERE — THE ONE ANSWER** (docs/46 row 53, docs/67).
        ///
        /// Robin predicted this while the flora defect was still being hunted: *"the model needs to own
        /// ground level at all coordinates and be able to place assemblies there."* It did not. The
        /// segment mesh displaced its vertices by measured elevation **plus generated sub-raster
        /// relief**, while `ground_disp_at` — which places every plant, stands the cannon and resolves
        /// the camera shell — returned the measured term alone. MEASURED at Galway: **+1.19 m** at the
        /// centre and **12.3 m worst** over the patch before the elevation tiles land. The surface you
        /// could SEE and the surface you could STAND ON were different surfaces.
        ///
        /// ★★ **AND THE MESH'S OWN RESOLUTION WAS IN THE ANSWER.** The generated term was band-limited
        /// to the mesh's local CELL, so the ground's height depended on how finely it happened to be
        /// drawn — Law IV inverted, and the reason this is one function with a `finest_m` parameter
        /// rather than two functions that agree by inspection:
        ///
        /// - **The MODEL asks at `GROUND_DETAIL_FLOOR_M`** — a physical length, not a viewport's. That
        ///   answer is what matter stands on, and it does not change when the camera moves.
        /// - **The RENDERER asks at its own cell**, which is a band-limited version of the same
        ///   function and converges to it as the mesh refines. Legitimate under docs/68 §1b: it
        ///   approximates HOW the ground is shown, never WHAT it is.
        ///
        /// An associated function taking its inputs, for the same reason `ground_elev_m` is: the
        /// segment builder holds pieces of `self` across a mutable borrow and must call THE SAME CODE.
        /// **What the relief law is asked with at a point**: `(μ, critical bank height, rungs,
        /// slope fraction over the raster's step, slope fraction over the finest ring's)`, or
        /// `None` where nothing is generated (a liquid, a frictionless material, nothing finer
        /// to reach). ONE place, because the height ([`Self::ground_relief_m`]) and the slope
        /// variance of the rungs a texel does not carry ([`Self::ground_relief_slope_var`]) are
        /// two readings of the same ground and must be asked with the same numbers.
        #[allow(clippy::too_many_arguments)]
        fn ground_relief_inputs(
            mats: &[materials::Material],
            detail: &crate::resolution::ResolutionController,
            octave_budget: f64,
            gravity: f64,
            material_idx: usize,
            water_idx: usize,
            base_feature_m: f64,
            slope_coarse: f64,
            slope_fine: f64,
            finest_m: f64,
        ) -> Option<(f64, f64, f64, f64, f64)> {
            if material_idx == water_idx || finest_m <= 0.0 || base_feature_m <= 0.0 {
                return None; // the sea is flat, and there is nothing finer than nothing
            }
            let m = &mats[material_idx];
            let mu = m.friction_coefficient as f64;
            if mu <= 0.0 {
                return None;
            }
            // The body's own gravity: a bank stands as tall as its strength carries its weight.
            let h_crit = crate::granular::critical_bank_height(
                m.fracture_strength,
                m.density,
                gravity as f32,
            ) as f64;
            // Octaves down to `finest_m`, bounded by what the caller can carry and by the budget.
            let octaves = crate::surface_detail::detail_octaves(detail, finest_m, base_feature_m)
                .min((base_feature_m / finest_m).max(1.0).log2())
                .min(octave_budget);
            if octaves <= 0.0 {
                return None;
            }
            Some((
                mu,
                h_crit,
                octaves,
                (slope_coarse / mu).clamp(0.0, 1.0),
                (slope_fine / mu).clamp(0.0, 1.0),
            ))
        }

        #[allow(clippy::too_many_arguments)]
        fn ground_relief_m(
            mats: &[materials::Material],
            detail: &crate::resolution::ResolutionController,
            octave_budget: f64,
            gravity: f64,
            material_idx: usize,
            water_idx: usize,
            planet_radius: f64,
            lat: f64,
            lon: f64,
            base_feature_m: f64,
            // ★ Two slopes, one per scale (`ground_slopes_at`): the raster's gradient over its own
            // step scales the rungs a streamed tile resolves, the tile's gradient over its pixel
            // scales the rungs below it. Relief and slope correlate at the SAME scale, and a 5 m
            // gradient knows nothing about a 10 km rung (docs/46 row 89).
            slope_coarse: f64,
            slope_fine: f64,
            finest_m: f64,
            // ★ The finer datums under this point and how far each is believed here
            // (`ground_datum`): the octaves a datum resolves are generated only as far as it is
            // NOT believed. The ladder's wavelengths come from `base_feature_m` — the coarsest
            // datum, the raster — and never move with the blend (docs/46 rows 89, 97;
            // `surface_detail::micro_relief_stacked_m`).
            datums: &[(f64, f64)],
        ) -> f64 {
            let Some((mu, h_crit, octaves, frac_coarse, frac_fine)) = Self::ground_relief_inputs(
                mats,
                detail,
                octave_budget,
                gravity,
                material_idx,
                water_idx,
                base_feature_m,
                slope_coarse,
                slope_fine,
                finest_m,
            ) else {
                return 0.0;
            };
            let px = lon.to_radians() * planet_radius * lat.to_radians().cos();
            let pz = lat.to_radians() * planet_radius;
            crate::surface_detail::micro_relief_stacked_m(
                px,
                pz,
                base_feature_m,
                octaves,
                mu,
                h_crit,
                frac_coarse,
                frac_fine,
                datums,
            )
        }

        /// **The slope variance of the generated rungs a texel `carried_m` across does not
        /// carry** (docs/73 §8 rule 3; docs/46 row 115): everything the model generates down to
        /// `GROUND_DETAIL_FLOOR_M`, the ground things stand on, less the rungs down to
        /// `carried_m`, which the texel's own heights already hold. The same inputs as the
        /// height beside it, the variance of the same ladder
        /// (`surface_detail::relief_slope_variance`); never negative.
        #[allow(clippy::too_many_arguments)]
        fn ground_relief_slope_var(
            mats: &[materials::Material],
            detail: &crate::resolution::ResolutionController,
            octave_budget: f64,
            gravity: f64,
            material_idx: usize,
            water_idx: usize,
            base_feature_m: f64,
            slope_coarse: f64,
            slope_fine: f64,
            carried_m: f64,
            datums: &[(f64, f64)],
        ) -> f64 {
            // One material, one pair of slopes: only the rung count differs between the two.
            let inputs = |finest_m: f64| {
                Self::ground_relief_inputs(
                    mats,
                    detail,
                    octave_budget,
                    gravity,
                    material_idx,
                    water_idx,
                    base_feature_m,
                    slope_coarse,
                    slope_fine,
                    finest_m,
                )
            };
            let Some((mu, h_crit, all, fc, ff)) = inputs(GROUND_DETAIL_FLOOR_M) else {
                return 0.0;
            };
            let carried = inputs(carried_m).map_or(0.0, |i| i.2);
            let [to_floor, to_carried] = crate::surface_detail::relief_slope_variances(
                base_feature_m,
                [all, carried],
                mu,
                h_crit,
                fc,
                ff,
                datums,
            );
            (to_floor - to_carried).max(0.0)
        }

        /// **The finer datums under a point, and how far each is believed there**: `(pixel_m,
        /// trust)` per ring that covers the point, finest first, and nothing where none does. The
        /// relief law's inputs beside the raster's step (docs/46 rows 89, 97): the ladder is the
        /// raster's, and this says which of its rungs the rings have already measured.
        ///
        /// ★ A STACK, not one blended feature size. The first ring version returned the blend's
        /// feature size — a geometric slide from the finest pixel to the ring beneath across the
        /// fade — and the law's resolved-or-not threshold slid with it: a 38 m rung switched from
        /// "measured, erased" to "generated in full" between two mesh vertices half a metre apart,
        /// a 4.65 m step in the generated term (Alps, 1 km, slope 8.6; 2026-11-08).
        fn ground_datum(
            tiles: &crate::terra::tiles::TileStore,
            lat: f64,
            lon: f64,
        ) -> ([(f64, f64); crate::terra::tiles::MAX_RINGS], usize) {
            tiles.datums(lat, lon)
        }

        /// **How steep the ground is at a point**, as a gradient magnitude — the input the relief law
        /// scales its amplitude by. Sampled from the finest datum covering the point, over a baseline
        /// of that datum's own size, so the ratio means what its name says.
        ///
        /// ★ Per-POINT, not per-segment. The mesh took one slope at the camera and applied it across
        /// the whole patch, which is fine for a picture and wrong for an answer the model owns: the
        /// ground's roughness at a coordinate cannot depend on where the camera happens to be.
        ///
        /// ★★★ **BLEND THE DERIVATIVE; NEVER DIFFERENTIATE THE BLEND** (docs/46 row 89). This used to
        /// take the blended ground height at ±`run` and divide — with `run` the streamed tile's pixel
        /// whenever ANY tile was held, even at a point only the raster answers. Where the two samples
        /// straddled a tile's edge, the "slope" was the step between a 19.5 km raster and a 30 m tile
        /// over a 30 m baseline: 0.6 to 324, where the raster's own gradient was 0.002. The relief law
        /// clamps that to a slope fraction of 1 and scales its amplitude by the datum's base feature —
        /// which, at a point the raster answers, is 19.5 km — so a single vertex rose 1.9 km over flat
        /// Sahara. That is the "bunch of very tall points" Robin saw on the way down (measured
        /// 2026-10-24: `the_ground_does_not_arrive_as_spikes_when_tiles_do`), and it is why they
        /// "resolve into hills" as the tiles cover the near field.
        ///
        /// Each datum's slope is now taken over ITS OWN baseline from ITS OWN samples, and the two
        /// slopes are blended with the same weight the heights are. The raster's slope is smooth by
        /// construction; the tile's exists only where the tile covers all four samples. At a seam the
        /// weight carries the answer across, exactly as it carries the height.
        fn local_slope_at(&self, lat: f64, lon: f64) -> f64 {
            let (s_raster, s_fine, w) = self.ground_slopes_at(lat, lon);
            s_raster + w * (s_fine - s_raster)
        }

        /// **The ground's slope at a point, at each datum's own scale**: `(raster, fine, trust)` —
        /// the raster's gradient over its 19.5 km step, the streamed tile's gradient over its pixel
        /// where a tile covers the point and all four of its samples (the raster's again where it
        /// does not), and how far the tile is believed here. `local_slope_at` is their blend; the
        /// relief law takes them apart, because each scales the rungs of its own scale.
        fn ground_slopes_at(&self, lat: f64, lon: f64) -> (f64, f64, f64) {
            self.ground_slopes_from(&self.tiles.stack_at(lat, lon), lat, lon)
        }

        /// [`ground_slopes_at`](Self::ground_slopes_at) with the rings' answers AT the point
        /// already in hand (its four neighbours are still asked here).
        fn ground_slopes_from(
            &self,
            stack: &crate::terra::tiles::Stack,
            lat: f64,
            lon: f64,
        ) -> (f64, f64, f64) {
            let (lo, hi) = (self.elev_range[0], self.elev_range[1]);
            let step = self.raster_step_m().max(1.0);
            let cos_lat = lat.to_radians().cos().abs().max(1e-6);
            // Gradient magnitude of `e` over a baseline `run`, or None if `e` cannot answer everywhere.
            let grad = |e: &dyn Fn(f64, f64) -> Option<f64>, run: f64| -> Option<f64> {
                let dlat = run / 111_320.0;
                let dlon = dlat / cos_lat;
                let dn = (e(lat + dlat, lon)? - e(lat - dlat, lon)?) / (2.0 * run);
                let de = (e(lat, lon + dlon)? - e(lat, lon - dlon)?) / (2.0 * run);
                Some((dn * dn + de * de).sqrt())
            };
            // Sea level is the floor for both, as it is for `ground_elev_m`: the ground stands on it.
            let raster = |la: f64, lo_: f64| -> Option<f64> {
                Some(
                    self.elevation
                        .as_ref()
                        .map_or(0.0, |r| r.elevation_m_at(la, lo_, lo, hi))
                        .max(0.0),
                )
            };
            // A body with no raster: the slope of its height field over the texel that answers
            // here. (Where there IS a raster the coarse slope is still the raster's — docs/46
            // row 101, open.)
            let field = self.heights.as_ref().filter(|_| self.elevation.is_none());
            let s_raster = match field.and_then(|h| h.height_at(lat, lon, None)) {
                Some((_, texel)) => {
                    let h = field.expect("just answered");
                    grad(
                        &|la, lo_| h.height_at(la, lo_, None).map(|a| a.0),
                        texel.max(1.0),
                    )
                    .unwrap_or(0.0)
                }
                None => grad(&raster, step).unwrap_or(0.0),
            };
            // The measured stack's own surface (docs/46 row 97), differentiated over the feature
            // size of the datum trusted here — never the raster: a sample the stack does not
            // measure makes the slope unknown, and the raster's is the only honest answer.
            match self.tiles.stack_slope(stack, lat, lon, step) {
                (trust, Some(s_tile)) => (s_raster, s_tile, trust),
                _ => (s_raster, s_raster, 0.0),
            }
        }

        /// **THE surface sampler for this body, built in ONE place** — the mesh, the model's ground
        /// height, the HUD's "what am I standing on" and the pre-surface grain shell all construct it
        /// here, so no caller can hand it a different raster, mixture table or exaggeration than the
        /// others. The clock (`at_epoch`) is the renderer's to add: it changes colour, never material.
        fn surface_sampler(&self) -> crate::terra::globe_mesh::SurfaceSampler<'_> {
            crate::terra::globe_mesh::SurfaceSampler::new(
                &self.mats,
                &self.biome_mix,
                self.landmask.as_ref(),
                self.elevation.as_ref(),
                self.landcover.as_ref(),
                self.elev_range,
                display_scale(),
                self.relief_exag,
            )
            .with_sea_level(self.sea_level_m)
        }

        /// ★★ **WHICH ONE MATERIAL THE GROUND IS MADE OF HERE — THE ONE ANSWER** (docs/46 row 53,
        /// second opening). The sampler's rule, and nothing else's: `globe_mesh::share_order`. This
        /// function exists because the question was answered FOUR times in this file — three by the
        /// class's largest share, one (`ground_disp_at`, the ground everything STANDS on) by the
        /// class's FIRST-LISTED share — and the data holds an exact tie (IGBP 11, wetland: water 0.5 +
        /// grass 0.5). Measured at Galway, 2026-10-15: the mesh drew grass with +4.787 m of relief;
        /// the model stood the eye, the flora and the cannon on flat water, 2.79 m under the drawn
        /// ground. Nothing had diverged in the code — identical-looking code with one different
        /// method call, which is the case a grep cannot find and `laws::ground_material_tests` can.
        fn ground_material_at(&self, lat: f64, lon: f64) -> usize {
            self.surface_here(lat, lon, GROUND_DETAIL_FLOOR_M).material
        }

        /// ★★★ **THE SURFACE AT A POINT, BY THE ONE RULE** (docs/46 row 93) — what the mesh draws,
        /// what the camera stands on, where the flora grows and what the appearance integral sees,
        /// all from this. Robin, 2026-11-02: *"it appears water rises above terrain in places, which
        /// of course physics forbids"*; and *"the render should come from the results of physics
        /// applied to the assemblies."* The physics is one sentence: water at rest has a level
        /// surface and covers every point of the ground below it (`terra::hydro`).
        ///
        /// The sequence, in order, each term from the datum that owns it:
        /// 1. the MEASURED ground — raster and streamed tile blended, unclamped (a sea floor is
        ///    below the datum; it used to be `max(0)`-ed into a plain at sea level);
        /// 2. the water's LEVEL here — the body's sea level, or a declared basin's own, or none;
        /// 3. the land's generated sub-datum RELIEF, keyed on the class's dominant land material at
        ///    `finest_m` (the model's floor for anything that stands; the mesh's cell for the mesh)
        ///    — asked for only where the measured ground is above the level, since a sea floor's
        ///    roughness under 20 m of water decides nothing the eye can see;
        /// 4. the SURFACE: the water at its level wherever ground + relief is at or below it,
        ///    else the ground. So no water vertex can stand above the land beside it, and the
        ///    waterline is wherever the land's own relief dips below the water.
        ///
        /// ★ The material is the SAME one the relief is keyed on, by `share_order` (row 53): one
        /// answer for the camera and the mesh even at a 50/50 tie.
        fn surface_here(&self, lat: f64, lon: f64, finest_m: f64) -> SurfaceHere {
            self.surface_at(lat, lon, Some(finest_m))
        }

        /// [`surface_here`] with the relief optional: `None` asks for the surface at the DATA's own
        /// resolution — measured ground and the water's level only — which is what the appearance
        /// integral's probes want, since they are spaced at the datum's feature size and the
        /// generated relief lives below it. Same rule, one band limit fewer.
        fn surface_at(&self, lat: f64, lon: f64, finest_m: Option<f64>) -> SurfaceHere {
            self.surface_over(lat, lon, finest_m, None)
        }

        /// [`surface_at`](Self::surface_at), with the body's height field asked over a footprint:
        /// `footprint_m` is the step the caller samples at, and no level of the field with a
        /// finer texel answers, so the heights that come back are the integral over the
        /// caller's own step and `slope_var_below` is everything beneath it (docs/73 §8 rule
        /// 3). `None` is the ground as finely as it is known.
        fn surface_over(
            &self,
            lat: f64,
            lon: f64,
            finest_m: Option<f64>,
            footprint_m: Option<f64>,
        ) -> SurfaceHere {
            let sampler = self.surface_sampler();
            // The body's own height field where it answers; the shipped raster, bounded by its
            // mask, until it does.
            let field = self.heights.as_ref().and_then(|h| {
                let mut a = h.answer_at(lat, lon, footprint_m)?;
                // The field's heights stand on ITS datum sphere; the scene's on the body's radius.
                // BOTH readings of it: the lit one was left on the field's datum, and on the Moon
                // every lighting offset carried a constant −430 m (docs/46 row 103).
                let datum_m = h.whole_grid().radius_m - self.planet_radius;
                a.height_m += datum_m;
                a.lit_m += datum_m;
                Some(a)
            });
            let mask_sea = field.is_none() && sampler.mask_sea_at(lat, lon);
            // The rings at this point, asked once; the height, the datums and the slope's trust
            // are all read from the one answer.
            // Over the footprint when one is asked for (docs/46 row 104): the rings answer as
            // the field does, the mean of what lies under the texel, not one pixel of it.
            let stack = match footprint_m {
                Some(f) => self.tiles.stack_over(
                    lat,
                    lon,
                    f * crate::terra::tiles::SCHEME_RADIUS_M / self.planet_radius,
                ),
                None => self.tiles.stack_at(lat, lon),
            };
            let (elev_m, base_feature_m) = Self::ground_elev_from(
                &stack,
                self.elevation.as_ref(),
                self.elev_range[0],
                self.elev_range[1],
                self.raster_step_m(),
                lat,
                lon,
                mask_sea,
                self.sea_level_m,
                field.map(|a| a.height_m),
            );
            // The datums the relief law stacks on: the rings', then the field's levels.
            // Room for every ring and every level of the field: seven rings and four levels
            // do not fit the eight this once held (docs/46 row 105).
            let mut datums =
                [(0.0, 0.0); crate::terra::tiles::MAX_RINGS + crate::terra::heights::MAX_DATUMS];
            let mut n_datums = 0;
            {
                let (rings, n_rings) = stack.datums();
                let levels = field.as_ref().map_or(&[][..], |a| &a.datums[..a.n_datums]);
                for d in rings[..n_rings].iter().chain(levels) {
                    datums[n_datums] = *d;
                    n_datums += 1;
                }
            }
            let level_m = if self.has_liquid {
                crate::terra::hydro::local_level(lat, lon, self.sea_level_m)
            } else {
                None
            };
            let water_idx = materials::index_of(&self.mats, "water");
            let class = sampler.class_at(lat, lon);
            let land_material = sampler.land_material_at(lat, lon) as usize;
            let mut relief_m = 0.0;
            let mut relief_var_below = 0.0;
            let mut slopes = None;
            let (height_m, is_water) = crate::terra::hydro::surface(elev_m, level_m, || {
                let Some(finest_m) = finest_m else {
                    return 0.0;
                };
                // ★ **THE RELIEF IS ASKED WITH WHAT IS KNOWN AT THE POINT, WHATEVER THE
                // FOOTPRINT** (docs/46 row 115). Over a footprint the measured height is the
                // mean under the texel and the datums above are only the levels coarse enough
                // to answer it; generated with THOSE, a rung a finer level has measured would
                // be invented in the picture and absent from the ground things stand on. So
                // the relief's datums and slopes are the point's, as `surface_here` asks them,
                // and `finest_m` alone says how many rungs this texel carries: the picture is
                // then the standing ground with its finest rungs left off, and nothing else.
                let mut at_point = [(0.0, 0.0);
                    crate::terra::tiles::MAX_RINGS + crate::terra::heights::MAX_DATUMS];
                let mut n_at_point = 0;
                let point_stack = footprint_m.map(|_| self.tiles.stack_at(lat, lon));
                if let Some(ps) = &point_stack {
                    let (rings, n_rings) = ps.datums();
                    let known = self
                        .heights
                        .as_ref()
                        .and_then(|h| h.answer_at(lat, lon, None));
                    let levels = known.as_ref().map_or(&[][..], |a| &a.datums[..a.n_datums]);
                    for d in rings[..n_rings].iter().chain(levels) {
                        at_point[n_at_point] = *d;
                        n_at_point += 1;
                    }
                }
                let datums = match &point_stack {
                    Some(_) => &at_point[..n_at_point],
                    None => &datums[..n_datums],
                };
                let (s_coarse, s_fine, s_trust) =
                    self.ground_slopes_from(point_stack.as_ref().unwrap_or(&stack), lat, lon);
                slopes = Some((s_coarse, s_fine, s_trust));
                relief_m = Self::ground_relief_m(
                    &self.mats,
                    &self.detail,
                    self.cap_octave_budget,
                    self.surface_gravity,
                    land_material,
                    water_idx,
                    self.planet_radius,
                    lat,
                    lon,
                    self.raster_step_m(),
                    s_coarse,
                    s_fine,
                    finest_m,
                    datums,
                );
                if footprint_m.is_some() {
                    relief_var_below = Self::ground_relief_slope_var(
                        &self.mats,
                        &self.detail,
                        self.cap_octave_budget,
                        self.surface_gravity,
                        land_material,
                        water_idx,
                        self.raster_step_m(),
                        s_coarse,
                        s_fine,
                        finest_m,
                        datums,
                    );
                }
                relief_m
            });
            SurfaceHere {
                footprint_m,
                elev_m,
                base_feature_m,
                relief_m: if is_water { 0.0 } else { relief_m },
                level_m,
                height_m,
                is_water,
                slope_var_below: match field {
                    Some(a) if !is_water => a.slope_var * (1.0 - stack.blend(0.0, 1.0).1),
                    _ => 0.0,
                },
                relief_slope_var_below: if is_water { 0.0 } else { relief_var_below },
                // Only on a body with no streamed tile set — an OPEN gap, measured twice
                // (docs/46 rows 102 and 103). The rule for a body with rings is written below
                // and is the right one on paper: the same blend down the same stack, with the
                // field's smooth reading beneath it, so the offset is zero where a ring is
                // believed. Natively, with no ring held, it lights Earth's far relief round
                // instead of as one facet per 1.9 km cell. In the browser, with rings held, the
                // mesh's normals then drew rays from the point under the eye between 1,000 km
                // and 30 km. Not attributed; until it is, Earth's ground is lit from the
                // straight reading.
                lit_offset_m: match field {
                    Some(a) if !is_water && self.tiles_url.is_none() => {
                        stack.blend(a.lit_m, self.raster_step_m().max(1e-3)).0
                            - stack.blend(a.height_m, self.raster_step_m().max(1e-3)).0
                    }
                    _ => 0.0,
                },
                material: if is_water { water_idx } else { land_material },
                class,
                slopes,
            }
        }

        /// [`surface_here`] for callers that want the height everything STANDS on, in DISPLAY units
        /// above the datum sphere (so relief exaggeration is applied, as the mesh applies it) — the
        /// water's surface over the sea, the ground with its relief on land. Asked at the MODEL's
        /// floor, so the answer is the same however finely the renderer chooses to draw it.
        fn ground_disp_at(&self, lat: f64, lon: f64) -> f64 {
            self.surface_here(lat, lon, GROUND_DETAIL_FLOOR_M).height_m
                * display_scale()
                * self.relief_exag
        }

        /// **The camera is MATTER** — a tiny transparent shell obeying the SAME contact law as a grain
        /// (`granular::sweep_shell_resolve`), not a geometric clamp.
        ///
        /// Robin, canonical: *"If the camera isn't material, it can subvert our rules. Let's place a
        /// tiny cube of matter around the camera (transparent) so the camera can't pierce through our
        /// skin."* And, deciding it belongs here rather than in a scene (2026-08-03): *"Camera must
        /// exist in the engine, but can be directed by the scene"*, because **"the engine does a lot of
        /// calculation based on what can be seen, so it must know everything about the camera all the
        /// time."** A camera the scene owns is a camera the engine's own resolution decisions trail by
        /// a frame.
        ///
        /// The law was already built and had exactly ONE consumer — the Ground scene, which is being
        /// deleted. Terra used `alt_m.clamp(min_alt, ..)` plus a 22 km max-filtered ground: two fudges
        /// stacked, and neither can slide. This makes Terra a second consumer of the one law, on the
        /// sphere.
        ///
        /// ★ **A tangent plane is exact at shell scale.** The shell is 0.35 m; over one metre of
        /// tangent offset a 6371 km sphere departs from its own tangent plane by `x²/2R` ≈ **8e-8 m**,
        /// which is eleven million times smaller than the shell. So presenting the sphere to the
        /// heightfield primitive as a local y-up plane is a coordinate change, not an approximation
        /// anybody has to defend.
        ///
        /// CONTACT, not excavation: nudging the eye into a hillside must not blast a crater. (Ram it in
        /// at real speed and the same energy gate a meteor obeys would honestly dig — that is the rule
        /// being universal, not a bug.)
        fn camera_shell_resolve(&self, desired_disp: glam::DVec3) -> glam::DVec3 {
            let ds = display_scale();
            if ds <= 0.0 {
                return desired_disp;
            }
            // The physics is in METRES — the shell is 0.35 m, and a display unit is an Earth radius.
            let to_m = desired_disp / ds;
            let resolved = crate::granular::sweep_shell_on_sphere(
                self.last_eye_m.unwrap_or(to_m),
                to_m,
                self.planet_radius,
                |lat, lon| self.ground_disp_at(lat, lon) / ds,
            );
            resolved * ds
        }

        /// ★★★ **THE IMPACT MEETS THE PLANTS** (docs/70, docs/46 row 57).
        ///
        /// Robin, on being told the grass was decoration: *"We need a way for grass to… be smashed…
        /// in a very energetic impact."* This is the call that makes that true. Everything it needs
        /// already existed and was simply never connected: `flight::Arrival` says where and how much,
        /// `flora::scatter` says what grows there, `Assembly::meet` says what that energy does to it,
        /// and `containment::Contents` remembers the divergence.
        ///
        /// **The footprint is the engine's own crater law**, not a radius anybody picked:
        /// `damage::crater_radius(damage::crater_volume(E, σ_ground))` — the same pair of functions
        /// that size a meteor's crater on a planet. So what an impact touches and how big its hole is
        /// are one answer.
        ///
        /// Plants are met NEAREST FIRST and the energy is debited as it goes, so the far side of a
        /// stand is sheltered by the near side — Robin's *"debited from the total energy of a
        /// collision for zero loss"*, at the scale of a meadow.
        ///
        /// ★ Only DIVERGENCES are stored (`Contents::diverge`), so an untouched meadow costs nothing
        /// and the pristine clumps need never exist — the scalability law, doing its job.
        fn impact_meets_the_plants(&mut self, a: &crate::flight::Arrival) {
            if a.energy_j <= 0.0 || self.landcover.is_none() || self.flora_kinds.is_empty() {
                return;
            }
            let (lat, lon) = crate::geo::lat_lon_from_dir(a.at.normalize_or(glam::DVec3::Y));
            // How far this energy reaches, by the law that already sizes craters.
            let ground = materials::index_of(&self.mats, "dirt");
            let strength = self.mats[ground].fracture_strength as f64;
            let volume = crate::damage::crater_volume(a.energy_j, strength);
            let reach_m = crate::damage::crater_radius(volume).clamp(0.05, 5_000.0);

            let biome_mix = &self.biome_mix;
            let landcover = self.landcover.as_ref();
            let sited = crate::terra::flora::scatter(
                lat,
                lon,
                reach_m,
                &self.flora_kinds,
                &self.mats,
                |la, lo| {
                    let class = landcover.map_or(0, |r| r.biome_at(la, lo) as usize);
                    biome_mix.get(class).cloned().unwrap_or_default()
                },
                0.05,
                4_000,
            );
            if sited.is_empty() {
                return;
            }
            // Nearest first: the energy meets the near side of the stand before the far side.
            let mut order: Vec<&crate::terra::flora::Sited> = sited.iter().collect();
            order.sort_by(|x, y| x.dist_m.total_cmp(&y.dist_m));

            let along = a.momentum.normalize_or(glam::DVec3::NEG_Y);
            let mut budget = a.energy_j;
            let mut broken = 0usize;
            for s in order {
                if budget <= 0.0 {
                    break;
                }
                let txt = match self.flora_kinds[s.kind].assembly_id.as_str() {
                    "broadleaf-tree-oak" => crate::assembly::compiled::BROADLEAF_TREE_OAK,
                    "conifer-tree-spruce" => crate::assembly::compiled::CONIFER_TREE_SPRUCE,
                    _ => crate::assembly::compiled::GRASS_TUFT,
                };
                let def = crate::assembly::compiled::parse(txt);
                // ★ The event enters the plant's frame from WHERE IT CAME FROM, aimed through the
                // plant's middle — not from above. MEASURED: entering from directly overhead while
                // travelling the impactor's own direction means a nearly-horizontal shot passes OVER
                // the clump and meets nothing, which is exactly what the first run of
                // `a_shot_breaks_the_grass_it_lands_in` reported: the ball landed, and 0 plants
                // diverged.
                let mid = glam::DVec3::new(0.0, def.reach_m() * 0.5, 0.0);
                let met = def.meet(
                    &self.mats,
                    &crate::assembly::Arriving {
                        energy_j: budget,
                        at_m: mid - along * (def.reach_m() * 1.5),
                        along,
                    },
                );
                if met.hits.is_empty() {
                    continue;
                }
                // ★ Sized by the parts the hits NAME (docs/46 row 92). `meet` reports each hit against
                // `resolved_parts()` — a tuft is a container of 32 blade assemblies, and that list is
                // the one answer to what an assembly is made of (docs/71) — and `mesh_seasoned` reads
                // this ledger by the same index. Sized by the DECLARED parts, as it was, a container's
                // ledger had length zero and the first hit was an index out of bounds; the row-57 gate
                // had been panicking since composition landed, unrun because it needs a GPU.
                let mut integrity = vec![1.0; def.resolved_parts().len()];
                for h in &met.hits {
                    integrity[h.part] = (1.0 - h.broken).clamp(0.0, 1.0);
                }
                let gone = integrity.iter().all(|&i| i <= 0.0);
                if gone {
                    // Nothing left of it: the rule says it is there and it is not.
                    self.flora_damage.forget(s.id);
                } else {
                    let mut inst = crate::instance::Instance::of_type(
                        s.id,
                        &self.flora_kinds[s.kind].assembly_id,
                        crate::instance::Placement::inside(None),
                    );
                    inst.damage.part_integrity = integrity;
                    self.flora_damage.diverge(inst);
                }
                broken += 1;
                budget = met.remaining_j;
            }
            log::info!(
                "impact met the plants: {:.2e} J over {:.1} m reached {} of {} plants, {:.2e} J left; \
                 {} divergences remembered",
                a.energy_j,
                reach_m,
                broken,
                sited.len(),
                budget,
                self.flora_damage.remembered()
            );
            // The mesh is a cache of an answer that just changed.
            self.flora_stale = true;
            self.flora_filling = None;
        }

        /// **Resolve the plants standing near the eye into geometry** — the near half of Law IV.
        ///
        /// Robin (2026-08-04): *"These are hues at altitude but must become realistic flora at very low
        /// altitude."* Above `FLORA_ALT_M` a footprint answers with its mixture's albedo and nothing is
        /// instantiated; below it the same footprint answers with the plants themselves. **The plants
        /// were always there** — necessity decides what is RESOLVED, the camera only decides what is
        /// drawn (Law III/IV), and the scatter is derived from position so looking away cannot move a
        /// single one.
        ///
        /// The scene says nothing about any of this. It named Earth; the land cover says what grows.
        fn build_flora(&mut self) {
            // ★★ **THE FIDELITY DECISIONS BELONG TO THE RENDERER** (docs/68 step 2). What stood here
            // were three constants inside the model, each deciding a picture: `FLORA_ALT_M = 300`, a
            // budget, and a scan radius. The first was the worst — it applied ONE altitude cutoff to
            // every plant, when what decides the question is the ANGLE a thing subtends. At this
            // frame's real resolution a 0.35 m tuft is worth resolving to 622 m and a 15 m oak to
            // 26.7 km: a factor of forty that no single constant could ever carry.
            //
            // `Fidelity` derives it from the viewport this frame was actually projected with, so it
            // sharpens when the window grows instead of staying at whatever was typed. The budget
            // remains — it is a genuine platform cost bound, and that is exactly why it belongs on the
            // renderer's side rather than in the model.
            let fidelity = Fidelity::of_view(
                crate::terra::fly_camera::DEFAULT_FOV_Y,
                self.config.height as f64,
                1200,
            );
            let alt = self.fly.alt_m;
            // Resolve while ANY kind is still worth resolving from here — the tallest decides, and the
            // per-kind reach inside `scatter` culls the rest.
            let tallest = self
                .flora_kinds
                .iter()
                .map(|k| k.height_m)
                .fold(0.0f64, f64::max);
            if !fidelity.worth_resolving(tallest, alt)
                || self.landcover.is_none()
                || self.flora_kinds.is_empty()
            {
                self.flora_at = None;
                self.flora_filling = None;
                return;
            }
            // ★ Rebuild when any INPUT to the answer has moved — where we stand, how high the ground
            // under us turned out to be, and how high the eye is. Keyed on position alone this cache
            // outlived a 36 m correction from the elevation tiles and an entire descent (`crate::terra::flora::Built`).
            let (lat, lon) = (self.fly.lat, self.fly.lon);
            // ★★★ WHEN THIS SCENE IS SET, asked of the ONE senescence model (docs/46 row 58) — and
            // part of the cache key, because a mesh built in June is not the answer in December even
            // if nobody has moved. `plant_season_pin` is the native-only control that lets a test hold
            // the pigment still while the instant stays the same; it never exists in the browser.
            let turned = self.plant_season_pin.unwrap_or_else(|| {
                crate::solar::senescence_fraction(lat, self.celestial_epoch_s())
            });
            let fresh = crate::terra::flora::Built {
                lat,
                lon,
                ground_m: self.ground_disp_at(lat, lon) / display_scale(),
                alt_m: alt,
                turned,
                n: 0,
            };
            self.flora_spent_ms = 0.0;
            self.flora_stage_code = 0.0;
            // A build under way is FOR the pose it began at, and reads the ground many times: if
            // the ground has changed since, what it has so far belongs to no one ground.
            let stamp = self.flora_ground_stamp();
            if self
                .flora_filling
                .as_ref()
                .is_some_and(|f| f.stamp != stamp)
            {
                self.flora_filling = None;
            }
            let mut filling = match self.flora_filling.take() {
                Some(f) => f,
                None => {
                    if !self.flora_stale
                        && self
                            .flora_at
                            .is_some_and(|built| built.still_current(&fresh))
                    {
                        return;
                    }
                    self.flora_stale = false;
                    let radius_m = fidelity.resolve_out_to(tallest);
                    FloraFilling {
                        fresh,
                        radius_m,
                        stamp,
                        frames: 0,
                        spent_ms: 0.0,
                        stage: FloraStage::Scatter(crate::terra::flora::Scatter::new(
                            lat,
                            lon,
                            radius_m,
                            alt.max(0.05),
                            fidelity.instance_budget,
                        )),
                    }
                }
            };
            filling.frames += 1;
            let t0 = crate::clock::now_seconds();
            let until = if self.flora_slice_ms > 0.0 {
                // Half the frame's building when the ground mesh is building too.
                let mesh_busy = self.segment_filling.is_some() || self.segment_built.is_none();
                let ms = if mesh_busy {
                    self.flora_slice_ms * 0.5
                } else {
                    self.flora_slice_ms
                };
                t0 + ms / 1000.0
            } else {
                f64::INFINITY
            };
            let code = |f: Option<&FloraFilling>| match f.map(|f| &f.stage) {
                Some(FloraStage::Scatter(_)) => 1.0,
                Some(FloraStage::Instance { .. }) => 2.0,
                Some(FloraStage::Upload { .. }) => 3.0,
                None => 0.0,
            };
            let began = code(Some(&filling));
            self.flora_filling = self.advance_flora(filling, until);
            self.flora_stage_code = began * 10.0 + code(self.flora_filling.as_ref());
            self.flora_spent_ms = (crate::clock::now_seconds() - t0) * 1000.0;
            match self.flora_filling.as_mut() {
                Some(f) => f.spent_ms += self.flora_spent_ms,
                None => self.flora_built_ms += self.flora_spent_ms,
            }
        }

        /// What the ground the plants stand on is made from, as a number that changes when it
        /// does: the tiles held, and how far relief is exaggerated.
        fn flora_ground_stamp(&self) -> (u64, u64) {
            (self.tiles.generation(), self.relief_exag.to_bits())
        }

        /// Carry a plant build on until `until` (seconds on `clock`), stage by stage; `None` when
        /// it is finished and drawn, else the build to carry on with next frame. Every stage reads
        /// only what was fixed when the build began or what `flora_ground_stamp` covers, so the
        /// mesh is the one a build with no deadline makes — which is what `until = ∞` is.
        fn advance_flora(&mut self, mut f: FloraFilling, until: f64) -> Option<FloraFilling> {
            let more = || crate::clock::now_seconds() < until;
            let fresh = f.fresh;
            let (lat, lon, turned, radius_m) = (fresh.lat, fresh.lon, fresh.turned, f.radius_m);
            let ds = display_scale();
            let r_disp = self.planet_radius * ds;
            loop {
                f.stage = match f.stage {
                    FloraStage::Scatter(mut walk) => {
                        let mats = &self.mats;
                        let biome_mix = &self.biome_mix;
                        let landcover = self.landcover.as_ref();
                        let done = walk.advance(
                            &self.flora_kinds,
                            mats,
                            |la, lo| {
                                // Nothing grows in open water, whatever the biome raster says.
                                if self.surface_here(la, lo, GROUND_DETAIL_FLOOR_M).is_water {
                                    return Vec::new();
                                }
                                let class = landcover.map_or(0, |r| r.biome_at(la, lo) as usize);
                                biome_mix.get(class).cloned().unwrap_or_default()
                            },
                            more,
                        );
                        if !done {
                            f.stage = FloraStage::Scatter(walk);
                            return Some(f);
                        }
                        let sited = walk.finish();
                        if sited.is_empty() {
                            self.flora_at = Some(fresh);
                            self.flora_far_m = 0.0;
                            self.flora_cap_m = radius_m;
                            return None;
                        }
                        let anchor_ground = self.ground_disp_at(lat, lon);
                        let anchor_m = crate::geo::dir_from_lat_lon(lat, lon)
                            * (self.planet_radius + anchor_ground / ds);
                        let meshes: Vec<crate::mesher::Mesh> = self
                            .flora_kinds
                            .iter()
                            .map(|k| {
                                let txt = match k.assembly_id.as_str() {
                                    "broadleaf-tree-oak" => {
                                        crate::assembly::compiled::BROADLEAF_TREE_OAK
                                    }
                                    "conifer-tree-spruce" => {
                                        crate::assembly::compiled::CONIFER_TREE_SPRUCE
                                    }
                                    _ => crate::assembly::compiled::GRASS_TUFT,
                                };
                                // ★★★ THE PLANTS NOW KNOW WHAT MONTH IT IS (docs/46 row 58). The ground has
                                // answered for the season since the phenology work; this drew every plant in its
                                // summer colours on every date, because `mesh` had no clock in its signature.
                                // `solar::senescence_fraction` and `Material::albedo_when_turned` both existed,
                                // both tested, and reached nothing — only the wire between them was missing.
                                crate::assembly::compiled::parse(txt)
                                    .mesh_in_season(mats, 6, turned)
                            })
                            .collect();
                        FloraStage::Instance {
                            sited,
                            places: vec![Vec::new(); meshes.len()],
                            meshes,
                            anchor_m,
                            next: 0,
                            combined: crate::mesher::Mesh {
                                vertices: Vec::new(),
                                indices: Vec::new(),
                            },
                        }
                    }
                    FloraStage::Instance {
                        sited,
                        meshes,
                        anchor_m,
                        mut next,
                        mut combined,
                        mut places,
                    } => {
                        let mats = &self.mats;
                        let eye = anchor_m * ds;
                        while next < sited.len() {
                            if next > 0 && !more() {
                                f.stage = FloraStage::Instance {
                                    sited,
                                    meshes,
                                    anchor_m,
                                    next,
                                    combined,
                                    places,
                                };
                                return Some(f);
                            }
                            let s = &sited[next];
                            next += 1;
                            let damage = self.flora_damage.about(s.id);
                            if matches!(damage, Some(None)) {
                                continue; // remembered as GONE
                            }
                            let integrity = damage.flatten().map(|i| &i.damage.part_integrity);
                            // A damaged plant gets its own mesh — only the ones something happened to pay for it.
                            let damaged;
                            let m =
                                match integrity {
                                    None => &meshes[s.kind],
                                    Some(v) => {
                                        let txt =
                                            match self.flora_kinds[s.kind].assembly_id.as_str() {
                                                "broadleaf-tree-oak" => {
                                                    crate::assembly::compiled::BROADLEAF_TREE_OAK
                                                }
                                                "conifer-tree-spruce" => {
                                                    crate::assembly::compiled::CONIFER_TREE_SPRUCE
                                                }
                                                _ => crate::assembly::compiled::GRASS_TUFT,
                                            };
                                        damaged = crate::assembly::compiled::parse(txt)
                                            .mesh_seasoned(mats, 6, Some(v), turned);
                                        &damaged
                                    }
                                };
                            let ground = r_disp + self.ground_disp_at(s.lat_deg, s.lon_deg);
                            let model = crate::assembly::place_on_surface(
                                s.lat_deg,
                                s.lon_deg,
                                s.yaw.to_degrees(),
                                ground,
                                ds * s.scale,
                                eye,
                            )
                            .as_mat4();
                            // A whole plant is its kind's mesh, drawn through this matrix. A
                            // damaged one is like no other, and keeps vertices of its own.
                            if self.flora_instanced && integrity.is_none() {
                                places[s.kind].push(model.to_cols_array());
                                continue;
                            }
                            let base = combined.vertices.len() as u32;
                            for v in &m.vertices {
                                let p = model.transform_point3(glam::Vec3::from(v.pos));
                                let n = model
                                    .transform_vector3(glam::Vec3::from(v.nrm))
                                    .normalize_or_zero();
                                let mut nv = *v;
                                nv.pos = p.into();
                                nv.nrm = n.into();
                                combined.vertices.push(nv);
                            }
                            combined.indices.extend(m.indices.iter().map(|i| i + base));
                        }
                        let (vb, ib) = (
                            std::mem::size_of_val(&combined.vertices[..]) as u64,
                            std::mem::size_of_val(&combined.indices[..]) as u64,
                        );
                        // Into buffers nothing is drawing from: the last mesh but one's, when
                        // they are big enough.
                        let gpu = match self.flora_spare.take() {
                            Some(g) if g.vertex_buf.size() >= vb && g.index_buf.size() >= ib => g,
                            _ => crate::render::make_reusable_mesh(
                                &self.device,
                                "terra-flora",
                                vb,
                                ib,
                            ),
                        };
                        FloraStage::Upload {
                            sited,
                            anchor_m,
                            combined,
                            meshes,
                            places,
                            gpu,
                            index_done: 0,
                            vertex_done: 0,
                            indices: Default::default(),
                        }
                    }
                    FloraStage::Upload {
                        sited,
                        anchor_m,
                        combined,
                        meshes,
                        places,
                        mut gpu,
                        mut index_done,
                        mut vertex_done,
                        mut indices,
                    } => {
                        let bytes: &[u8] = bytemuck::cast_slice(&combined.vertices);
                        let index_bytes: &[u8] = bytemuck::cast_slice(&combined.indices);
                        // One WHOLE buffer a frame when the build is in pieces: the indices,
                        // then the vertices. Measured in Chrome (docs/46 row 99): the same bytes
                        // written a megabyte at a time across frames made single slices of
                        // 774–982 ms, where one write of all 17.7 MB is 25. That cost is the
                        // browser's, not the build's, so it is not designed around further. The
                        // indices are summed for the question the device is asked afterwards
                        // (`flora_indices`, docs/68 §6b).
                        let mut wrote = false;
                        while index_done < index_bytes.len() || vertex_done < bytes.len() {
                            if wrote && (until.is_finite() || !more()) {
                                break;
                            }
                            if index_done < index_bytes.len() {
                                let end = index_bytes.len();
                                let chunk = &index_bytes[index_done..end];
                                self.queue
                                    .write_buffer(&gpu.index_buf, index_done as u64, chunk);
                                indices.add(chunk);
                                wrote = true;
                                index_done = end;
                            } else {
                                let end = bytes.len();
                                self.queue.write_buffer(
                                    &gpu.vertex_buf,
                                    vertex_done as u64,
                                    &bytes[vertex_done..end],
                                );
                                vertex_done = end;
                                wrote = true;
                            }
                        }
                        if index_done < index_bytes.len() || vertex_done < bytes.len() {
                            f.stage = FloraStage::Upload {
                                sited,
                                anchor_m,
                                combined,
                                meshes,
                                places,
                                gpu,
                                index_done,
                                vertex_done,
                                indices,
                            };
                            return Some(f);
                        }
                        gpu.index_count = combined.indices.len() as u32;
                        self.flora_device_bytes = (bytes.len() + index_bytes.len()) as u64;
                        // The whole plants: one matrix each, by kind, in one small write —
                        // and each kind's mesh once a season, not once a plant a build.
                        let mut flat: Vec<[f32; 16]> = Vec::new();
                        self.flora_places_of = places
                            .iter()
                            .map(|of_kind| {
                                let first = flat.len() as u32;
                                flat.extend_from_slice(of_kind);
                                (first, of_kind.len() as u32)
                            })
                            .collect();
                        if !flat.is_empty() {
                            let season = turned.to_bits();
                            if self.flora_kind_season != Some(season)
                                || self.flora_kind_gpu.len() != meshes.len()
                            {
                                self.flora_kind_gpu = meshes
                                    .iter()
                                    .map(|m| {
                                        self.flora_device_bytes +=
                                            (std::mem::size_of_val(&m.vertices[..])
                                                + std::mem::size_of_val(&m.indices[..]))
                                                as u64;
                                        crate::render::upload_mesh(
                                            &self.device,
                                            "terra-flora-kind",
                                            m,
                                        )
                                    })
                                    .collect();
                                self.flora_kind_season = Some(season);
                            }
                            let place_bytes: &[u8] = bytemuck::cast_slice(&flat);
                            let held = self
                                .flora_places
                                .take()
                                .filter(|b| b.size() >= place_bytes.len() as u64);
                            let buf = held.unwrap_or_else(|| {
                                self.device.create_buffer(&wgpu::BufferDescriptor {
                                    label: Some("terra-flora-places"),
                                    size: (place_bytes.len() as u64).next_multiple_of(4),
                                    usage: wgpu::BufferUsages::VERTEX
                                        | wgpu::BufferUsages::COPY_DST
                                        | wgpu::BufferUsages::COPY_SRC,
                                    mapped_at_creation: false,
                                })
                            });
                            self.queue.write_buffer(&buf, 0, place_bytes);
                            self.flora_places = Some(buf);
                            self.flora_device_bytes += place_bytes.len() as u64;
                            // The question the device is asked afterwards is about these.
                            indices = crate::renderer::Uploaded::of(place_bytes);
                        }
                        self.flora_indices = indices;
                        self.flora_readback = None;
                        self.flora_readback_begun = false;
                        self.flora_verified = false;
                        let alt = fresh.alt_m;
                        let nearest = sited.iter().map(|s| s.dist_m).fold(f64::INFINITY, f64::min);
                        let farthest = sited.iter().map(|s| s.dist_m).fold(0.0f64, f64::max);
                        log::info!(
                            "flora: {} plants resolved within {:.0} m at {:.0} m altitude ({} tris), nearest {:.1} m",
                            sited.len(),
                            radius_m,
                            alt,
                            combined.indices.len() / 3,
                            nearest
                        );
                        if f.frames > 1 {
                            log::info!("flora: built across {} frames", f.frames);
                        }
                        self.flora_built_frames = f.frames;
                        self.flora_built_ms = f.spent_ms;
                        // The mesh drawn until now becomes the buffers the next is written into.
                        self.flora_spare = self.flora_gpu.replace(gpu);
                        self.flora_anchor = anchor_m * ds;
                        self.flora_far_m = farthest;
                        self.flora_cap_m = radius_m;
                        self.flora_at = Some(crate::terra::flora::Built {
                            n: sited.len(),
                            ..fresh
                        });
                        return None;
                    }
                };
            }
        }

        /// Milliseconds a frame may spend building the plants; 0 (the default off the web) builds
        /// them whole in the frame that asks. Native only: the browser's is [`FLORA_SLICE_MS`].
        #[cfg(not(target_arch = "wasm32"))]
        pub fn set_flora_slice_ms(&mut self, ms: f64) {
            self.flora_slice_ms = if ms.is_finite() { ms.max(0.0) } else { 0.0 };
        }

        /// Draw the plants as instances (the default) or as the one placed mesh they are
        /// held to. Native only: the reference for a gate, never a browser setting.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn set_flora_instanced(&mut self, on: bool) {
            self.flora_instanced = on;
            self.flora_stale = true;
            self.flora_filling = None;
        }

        /// Bytes the last plant build handed to the device.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn flora_device_bytes(&self) -> u64 {
            self.flora_device_bytes
        }

        /// Is a plant build part-way through?
        #[cfg(not(target_arch = "wasm32"))]
        pub fn flora_pending(&self) -> bool {
            self.flora_filling.is_some()
        }

        /// How many frames the plant mesh now drawn took to build.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn flora_built_frames(&self) -> usize {
            self.flora_built_frames
        }

        /// How many milliseconds of building it took, over all those frames.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn flora_built_ms(&self) -> f64 {
            self.flora_built_ms
        }

        #[cfg(not(target_arch = "wasm32"))]
        pub fn set_draw_flora(&mut self, on: bool) {
            self.draw_flora = on;
        }

        /// ★★ **Hold the plants' season still** — native only, and it exists to be a NEGATIVE CONTROL
        /// (docs/46 row 58, docs/72 queue item 3). Two frames at the SAME instant, one with the season
        /// the model derives and one with the plants held at `turned`, differ only by the pigment; the
        /// Sun, the sky and the ground are common-mode. That is the separation the June/December pair
        /// could not make, because at 53 N the noon Sun itself moves 47° between those two dates.
        ///
        /// `None` hands the season back to the model. Native only, so it cannot become a scene verb
        /// (docs/65) or a shipped way to paint a season.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn pin_plant_season(&mut self, turned: Option<f64>) {
            self.plant_season_pin = turned;
            // The mesh is a cache of an answer that just changed.
            self.flora_stale = true;
            self.flora_filling = None;
        }

        /// ★★ **The frame this scene last drew, as RGBA bytes** — native only (docs/69 §3).
        ///
        /// The whole point of `renderer::Target::Offscreen`: a test can render a real frame on a real
        /// GPU and then ASK WHAT IS IN IT, instead of photographing the browser and judging by eye.
        /// `None` when this scene is drawing into a swapchain, which is the honest answer — a
        /// presented frame is gone.
        #[cfg(not(target_arch = "wasm32"))]
        pub fn frame_pixels(&self) -> Option<Vec<u8>> {
            let tex = self.surface.texture()?;
            Some(crate::renderer::read_frame(&self.device, &self.queue, tex))
        }

        /// How many plants this world remembers something about — divergences from the rule, which is
        /// the number that must stay small while the population does not (docs/67).
        pub fn flora_damage_remembered(&self) -> usize {
            self.flora_damage.remembered()
        }

        /// How many plants are standing right now — a read, for rigs and the HUD.
        pub fn flora_count(&self) -> u32 {
            self.flora_at.map_or(0, |b| b.n as u32)
        }

        /// **Where the drawn meadow ends**: how far the farthest resolved plant stands from the eye's
        /// ground point (m). This is the number Robin's eye reads as "a small radius around me"
        /// (docs/46 row 88) — a count reads healthy at any radius.
        pub fn flora_far_m(&self) -> f64 {
            self.flora_far_m
        }

        /// The cap the renderer scanned out to for plants (m): how far it thought the tallest kind was
        /// worth resolving, which is not how far it managed to (docs/46 row 88).
        pub fn flora_cap_m(&self) -> f64 {
            self.flora_cap_m
        }

        /// **Build the ONE surface segment** (docs/63) — the collapse of globe + cap into a single mesh.
        ///
        /// Its angular radius is `segment::visible_angle`: literally the surface that is not over the
        /// horizon, times the same margin the cap used so the rim is never an edge. That is the whole
        /// extent rule. There is no cross-fade, no depth-fight lift and no "is the cap covering enough to
        /// skip the globe" decision, because those existed only to mediate between two meshes.
        fn build_segment(
            &mut self,
            view: &crate::terra::fly_camera::View,
            sun_light: Vec3,
            anchor: Vec3,
        ) {
            let res = crate::terra::segment::SegmentRes::new(TERRA_SEG_RINGS, TERRA_SEG_SPOKES);
            let r_disp = self.planet_radius * display_scale();
            let ds = display_scale();
            let exag = self.relief_exag;
            let angle = crate::terra::segment::visible_angle(
                self.fly.alt_m,
                self.planet_radius,
                TERRA_SEG_MARGIN,
            );
            let planet_radius = self.planet_radius;
            // ★ The slope the relief scales by is `local_slope_at`, PER VERTEX — the model's own
            // function at the model's own baseline, asked inside the sample closure below. Until
            // 2026-10-21 a block here sampled ONE slope at the camera and applied it to the whole
            // patch (`tier_slope`: 0.00331 at Galway) while `ground_disp_at` asked per point
            // (0.00223). Row 53's closure note said the slope was per point, and it was — on the
            // model's side only (docs/46 row 53, second opening).
            //
            // The vertex buffer leaves `self` BEFORE the sampler borrows it: the sampler and the
            // per-vertex slope both read `&self`, and the buffer is the one thing written while they
            // are alive.
            let mut verts = std::mem::take(&mut self.segment_verts);
            // A cache of the view, the same rule the tiers use: re-derive only when re-deriving would
            // change something. Anchored to the surface point under the camera, so the eye moving is
            // carried by the model matrix and touches no vertex.
            // Centred on what the camera LOOKS at, not on its own nadir: the rings concentrate at the
            // centre, so an oblique view would otherwise spend its fine samples on ground behind the eye.
            let look = crate::terra::segment::look_centre(view.eye, view.forward, r_disp);
            let fresh = crate::terra::ground_cap::CapTierBuild {
                center: look,
                anchor: look * r_disp,
                cap_angle: angle,
                cell_m: (angle * self.planet_radius / res.rings as f64).max(1e-6),
            };
            let current = matches!(
                self.segment_built,
                Some(b) if crate::terra::ground_cap::tier_is_current(&b, &fresh)
            );
            // ★ **A mesh in flight is finished before another is begun** (docs/46 row 99): a
            // camera that keeps moving would otherwise restart the fill every frame and never
            // draw one. So the fill continues toward the pose it was begun for, is drawn when
            // whole, and only then is the question "is what is drawn current?" asked again.
            let mut filling = self.segment_filling.take();
            if filling.is_none() && !current {
                filling = Some(SegmentFilling {
                    built: fresh,
                    fill: crate::terra::segment::SegmentFill::new(
                        fresh.center,
                        view.east,
                        view.north,
                        fresh.anchor,
                        r_disp,
                        fresh.cap_angle,
                        res,
                    ),
                    epoch: self.segment_epoch,
                    relief_probe: (f64::INFINITY, 0.0, 0.0, 0.0),
                    relief_probe_in: (usize::MAX, 0.0, 0.0),
                    relief_absmax: 0.0,
                    diag: Vec::with_capacity(res.vertex_count()),
                });
            }
            if let Some(mut f) = filling {
                let built = f.built;
                // The whole mesh in this frame when there is no budget (off the web), when
                // nothing is drawn yet, or when what is drawn does not REACH the view — a mesh
                // an octave too coarse can be looked at for a few frames; a hole cannot.
                let whole = self.mesh_slice_ms <= 0.0
                    || !self
                        .segment_drawn
                        .is_some_and(|d| crate::terra::ground_cap::tier_covers(&d, &fresh));
                // What the plants took of this frame comes out of the mesh's share of it.
                let window_has_work = self.appearance_filling.is_some()
                    || self.appearance_build.as_ref().is_some_and(|b| b.pending());
                let slice_ms =
                    mesh_share_ms(self.mesh_slice_ms, self.flora_spent_ms, window_has_work);
                let until = crate::clock::now_seconds() + slice_ms / 1000.0;
                let rings_f = res.rings as f64;
                // **ONE answer to "how high is the ground here, and how fine is the data that says
                // so"** — the vertex's own displacement asks `surface_at` (one rule for measured
                // ground, water level and relief, docs/46 row 93), and so do the appearance
                // pyramid's probes (`build_appearance_patch`), which once ran here per vertex and
                // now run per world-anchored texel (docs/73 §2a). Two copies would be two answers
                // to one question (Law II).
                // ★ **THE TWO ANSWERS TO "HOW HIGH IS THE GROUND HERE", MEASURED** (docs/46 rows 52,
                // 53). The mesh displaces its vertices by measured elevation PLUS generated sub-raster
                // relief; `ground_disp_at` — which places the flora AND resolves the camera shell —
                // computes the same two terms from the same inputs, so what this probe reports as
                // `relief` against `model` is the band limit alone. Recorded at the sample nearest
                // the segment centre, plus the worst over the patch — AND the inputs beside them,
                // because row 53's second opening was two callers feeding one function different
                // arguments (material: first-listed vs dominant; slope: per segment vs per point),
                // which a probe comparing the function with itself could not see.
                let relief_probe = std::cell::Cell::new(f.relief_probe);
                let relief_probe_in = std::cell::Cell::new(f.relief_probe_in);
                let relief_absmax = std::cell::Cell::new(f.relief_absmax);
                let seg_diag = std::cell::RefCell::new(std::mem::take(&mut f.diag));
                let sample = |dir: glam::DVec3| -> crate::terra::globe_mesh::SurfaceSample {
                    let (lat, lon) = crate::geo::lat_lon_from_dir(dir);
                    // **The mesh's own cell here** — and on a polar segment that VARIES, finer toward the
                    // centre where the rings bunch. Differentiating the squared ring spacing gives
                    // `2·sqrt(a·cap)/rings` radians per ring at angular distance `a`, so the generated
                    // relief is bounded by what the mesh can actually carry AT THIS POINT rather than by
                    // one number for the whole patch, which is what a uniform grid forced.
                    let a_ang = dir.dot(built.center).clamp(-1.0, 1.0).acos();
                    // ★ The floor is the INNERMOST RING's own spacing (`cap/rings²`), not an epsilon.
                    // Squared ring spacing sends the local step to zero at the centre, and a cell size of
                    // zero lets the octave count run away: `log2(base/cell)` grew past 11, the finest
                    // generated wavelength fell under a millimetre, and `value_noise`'s lattice
                    // coordinate (position × frequency, ~1e7 × 1e3) overflowed i32 and panicked. The
                    // centre does not have an infinitely fine cell — it has the first ring's.
                    let inner_m = built.cap_angle / (rings_f * rings_f) * planet_radius;
                    let cell_m = (2.0 * (a_ang * built.cap_angle).sqrt() / rings_f * planet_radius)
                        .max(inner_m)
                        .max(1e-3);
                    // ★★★ **THE ONE SURFACE RULE, band-limited to this vertex's own cell** (docs/46
                    // rows 53 and 93). Measured ground, the water's level, the land's generated
                    // relief at `cell_m`, and the surface the eye meets — the SAME function the
                    // camera shell and the flora ask at the model's floor, so the mesh is a smoothed
                    // version of the one answer and converges to it as it refines. Water is where
                    // the level is above the ground, not where a mask says; so a sea floor a tile
                    // measures is under the sea, and no water vertex can stand above the land beside
                    // it. Both then have their APPEARANCE integrated, because a coastal cell really
                    // is part land and part sea, and point-sampling it as one or the other is the
                    // jagged-coastline bug the integral exists to end.
                    // ★ **THE MESH ASKS THE HEIGHT FIELD OVER ITS OWN CELL** (docs/73 §8 rule 3,
                    // docs/46 row 103). It asked at a point. A cell of this mesh is a wedge: far
                    // from the centre its rings are kilometres apart while the field's samples are
                    // 1.9 km, so along a spoke the mesh took every third or fifth sample of real
                    // relief and joined them with straight lines, and round the ring it took them
                    // all — measured ground drawn as rays from the point under the eye, on main
                    // and at every altitude where the rings are coarser than the data. The field
                    // answers over a footprint with the level whose texel is that size, which is
                    // the integral of the levels below it; the footprint is the cell's LONGER side.
                    let footprint_m =
                        crate::terra::segment::cell_sides(a_ang, built.cap_angle, res).1
                            * planet_radius;
                    let s =
                        self.surface_over(lat, lon, Some(cell_m), Some(footprint_m.max(cell_m)));
                    let (elev_m, base_feature_m, relief, mi) =
                        (s.elev_m, s.base_feature_m, s.relief_m, s.material);
                    // The model's own slopes at THIS point, blended — what the probes record as
                    // "the slope". The surface rule asked for them itself wherever it generated
                    // relief, and that answer is read back; asking again per vertex was half of
                    // the mesh's cost (docs/46 row 99). Over water the rule does not ask, and
                    // the probes still want the number.
                    let (s_coarse, s_fine, w_slope) =
                        s.slopes.unwrap_or_else(|| self.ground_slopes_at(lat, lon));
                    let slope = s_coarse + w_slope * (s_fine - s_coarse);
                    let off = s.height_m * ds * exag;
                    if a_ang < relief_probe.get().0 {
                        // ★ The MODEL's answer at the same point — the same function at its own floor
                        // rather than this vertex's cell. The difference between the two is exactly the
                        // band limit the renderer chose, and nothing else (docs/46 row 53).
                        let model = self.surface_here(lat, lon, GROUND_DETAIL_FLOOR_M).relief_m;
                        relief_probe.set((a_ang, elev_m, relief, model));
                        relief_probe_in.set((mi, slope, base_feature_m));
                    }
                    relief_absmax.set(relief_absmax.get().max(relief.abs()));
                    seg_diag.borrow_mut().push([
                        elev_m,
                        relief,
                        base_feature_m,
                        cell_m,
                        slope,
                        mi as f64,
                    ]);
                    // ★★★ **THE MESH CARRIES SHAPE ONLY** (docs/73 §2a, docs/46 row 91). The
                    // appearance integral ran HERE, per vertex, over this cell — kilometres long at
                    // altitude and shaped by a polar mesh centred under the eye — and its result was
                    // interpolated along the spokes and rings: a starburst that re-centred on the
                    // camera at every rebuild (measured, `the_picture_does_not_move_when_the_camera_
                    // does`: 2.10/255 against a one-pixel floor of 0.10). The same integral now runs
                    // over world-anchored texels (`terra::pyramid`, `build_appearance_patch`) and the
                    // fragment reads it at its own footprint; a vertex says where the ground is and
                    // which way it faces, and nothing of the mesh is in the colour to move with it.
                    // The colour here is the identity the shader ignores; the material is the
                    // point's own, kept for the diagnostics that read `seg_diag`; and the `rough`
                    // slot carries THIS VERTEX'S CELL in metres — the mesh's own band limit here —
                    // which `fs_ground` compares with the pyramid texel it reads to decide whose
                    // slope is the finer statement of the ground's shape at this pixel.
                    crate::terra::globe_mesh::SurfaceSample {
                        albedo: [1.0; 3],
                        offset: off,
                        material: mi as u32,
                        rough: cell_m as f32,
                        lit: s.lit_offset_m * ds * exag,
                    }
                };
                f.fill
                    .advance(sample, || !whole && crate::clock::now_seconds() >= until);
                f.relief_probe = relief_probe.get();
                f.relief_probe_in = relief_probe_in.get();
                f.relief_absmax = relief_absmax.get();
                f.diag = seg_diag.into_inner();
                if f.fill.pending() {
                    self.segment_filling = Some(f);
                } else {
                    f.fill.finish(&mut verts);
                    let (_, probe_elev, probe_relief, probe_model) = relief_probe.get();
                    // ★ The probe that FOUND row 53 now reports its closure: the mesh's generated term and
                    // the model's are one function, so the number to watch is the DISAGREEMENT, which
                    // should be the band-limit alone.
                    log::info!(
                        "ground: {:.2} m measured · mesh {:+.3} m · model {:+.3} m · DISAGREEMENT \
                         {:+.4} m (the band limit alone) · worst generated {:.3} m over the patch",
                        probe_elev,
                        probe_relief,
                        probe_model,
                        probe_relief - probe_model,
                        relief_absmax.get(),
                    );
                    // ★ KEEP them, do not only log them. This is the number that decides whether a 2 m eye
                    // is above the DRAWN ground or inside it, and until now the only way to see it was to
                    // have logging wired up in whatever was running.
                    self.seg_relief_probe =
                        (probe_elev, probe_relief, probe_model, relief_absmax.get());
                    let (probe_mat, probe_slope, probe_base) = relief_probe_in.get();
                    self.seg_relief_inputs = (probe_mat, probe_slope, probe_base);
                    self.seg_diag = f.diag;
                    if let Some(gpu) = self.segment_gpu.as_ref() {
                        self.queue
                            .write_buffer(&gpu.vertex_buf, 0, bytemuck::cast_slice(&verts));
                    }
                    self.segment_drawn = Some(built);
                    // Begun before the surface last changed: drawn, and owed again.
                    self.segment_built = (f.epoch == self.segment_epoch).then_some(built);
                }
            }
            // What the device holds is what the model matrix must carry.
            let built = self.segment_drawn.unwrap_or(fresh);
            // **Stand the cannon on the surface.** Placement only — the assembly supplied the shape
            // and `assembly::place_on_surface` supplies the transform. The scene names a coordinate and
            // a bearing; it does not build a basis, which is how it built a MIRRORED one.
            if let (Some(uni), Some((glat, glon, bearing))) =
                (self.cannon_uni.as_ref(), self.cannon_at)
            {
                let model = crate::assembly::place_on_surface(
                    glat,
                    glon,
                    bearing,
                    r_disp + self.ground_disp_at(glat, glon),
                    ds,
                    view.eye,
                )
                .as_mat4();
                write_space_uniform(
                    &self.queue,
                    uni,
                    view.vp_rel,
                    model,
                    sun_light,
                    [1.0, 1.0, 1.0, 1.0],
                    [anchor.x, anchor.y, anchor.z, 0.0],
                    self.air().seen_from(view.eye, 1.0 / display_scale()),
                    [0.0, 0.0, 0.0, 0.0],
                );
            }
            // **The plants.** Their vertices are measured from a local anchor, so the per-frame model
            // matrix carries them to camera-relative space — the same thing the segment does, and for
            // the same two reasons: f32 has ~0.6 m ULP at Earth's radius, and a mesh built about one
            // eye is wrong for every other.
            if let (Some(uni), Some(built)) = (self.flora_uni.as_ref(), self.flora_at) {
                if built.n > 0 {
                    let model =
                        glam::DMat4::from_translation(self.flora_anchor - view.eye).as_mat4();
                    write_space_uniform(
                        &self.queue,
                        uni,
                        view.vp_rel,
                        model,
                        sun_light,
                        [1.0, 1.0, 1.0, 1.0],
                        [anchor.x, anchor.y, anchor.z, 0.0],
                        self.air().seen_from(view.eye, 1.0 / display_scale()),
                        [0.0, 0.0, 0.0, 0.0],
                    );
                }
            }
            if let Some(uni) = self.segment_uni.as_ref() {
                let model = glam::DMat4::from_translation(built.anchor - view.eye).as_mat4();
                write_space_uniform(
                    &self.queue,
                    uni,
                    view.vp_rel,
                    model,
                    sun_light,
                    [1.0, 1.0, 1.0, 1.0],
                    [anchor.x, anchor.y, anchor.z, 0.0],
                    self.air().seen_from(view.eye, 1.0 / display_scale()),
                    glow_of(&crate::planet::body(&self.body_id)),
                );
            }
            self.segment_verts = verts;
            // Taking a seat on a moving actor is a placement, not a walk to it.
            self.last_eye_m = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{body, gravity, materials, mesher, world};

    /// **A live body crossing its resolution distance is the engine's cue to resolve it as matter**
    /// (the cue to resolve it as matter): the check must report the FIRST eligible body inside
    /// `accretion::resolution_distance` of the planet, together with the exact body-centric
    /// (offset, relative velocity) pair: the same f64 SI numbers the impactor's `BodyPlacement`
    /// hands `assemble_from_relaxed_n`. Body-centric, never heliocentric (f32 collapses at 1.5e11 m). The planet is passed
    /// by the index its declared ROLE resolves to (docs/58), never assumed to sit at index 1, and a
    /// permuted body order must report the same crossing with the same geometry.
    #[test]
    fn a_body_crossing_its_resolution_distance_is_reported_with_its_live_geometry() {
        use crate::orbit::Body;
        use glam::DVec3;
        const M_EARTH: f64 = 5.972e24;
        const R_EARTH: f64 = 6.371e6;
        const M_MOON: f64 = 7.342e22;
        let f = crate::accretion::RESOLVE_TIDAL_FRACTION;
        let resolve_at = crate::accretion::resolution_distance(M_EARTH, R_EARTH, M_MOON, f);
        let sun = Body {
            pos: DVec3::ZERO,
            vel: DVec3::ZERO,
            mass: 1.989e30,
        };
        let earth = Body {
            pos: DVec3::new(1.496e11, 0.0, 0.0),
            vel: DVec3::new(0.0, 29_780.0, 0.0),
            mass: M_EARTH,
        };
        // One moon just OUTSIDE the threshold, one just INSIDE: the crossing is at index 3 only.
        let outside = Body {
            pos: earth.pos + DVec3::new(0.0, 1.05 * resolve_at, 0.0),
            vel: earth.vel + DVec3::new(-1022.0, 0.0, 0.0),
            mass: M_MOON,
        };
        let inside = Body {
            pos: earth.pos + DVec3::new(0.95 * resolve_at, 0.0, 0.0),
            vel: earth.vel + DVec3::new(0.0, -3000.0, 0.0),
            mass: M_MOON,
        };
        let bodies = [sun, earth, outside, inside];

        let (i, offset, rel_vel) =
            crate::live_resolution_crossing(&bodies, 1, R_EARTH, &[true; 4], f)
                .expect("a body inside the resolution distance must be reported");
        assert_eq!(
            i, 3,
            "the body OUTSIDE the threshold must not fire; the one INSIDE must"
        );
        // EXACT equality: the pair is handed straight to the SPH assembly, so nothing may drift here.
        assert_eq!(
            offset,
            bodies[3].pos - bodies[1].pos,
            "body-centric offset, bit-exact"
        );
        assert_eq!(
            rel_vel,
            bodies[3].vel - bodies[1].vel,
            "body-centric velocity, bit-exact"
        );

        // A PERMUTED body order reports the same crossing with the same geometry (docs/58: bodies
        // are addressed by declared role, so the planet's slot in the list must not matter).
        let permuted = [outside, sun, inside, earth];
        let (pi, poffset, prel_vel) =
            crate::live_resolution_crossing(&permuted, 3, R_EARTH, &[true; 4], f)
                .expect("the same crossing must be found wherever the planet sits");
        assert_eq!(pi, 2, "the inside body, at its permuted index");
        assert_eq!(poffset, offset, "identical body-centric offset, bit-exact");
        assert_eq!(
            prel_vel, rel_vel,
            "identical body-centric velocity, bit-exact"
        );

        // Nobody inside ⇒ no crossing (the point-mass representation is still honest).
        assert!(
            crate::live_resolution_crossing(&bodies[..3], 1, R_EARTH, &[true; 3], f).is_none(),
            "a body above the threshold is still a body"
        );
        // An ineligible body (already materialized, or already handed to the SPH) is skipped.
        let mut eligible = [true; 4];
        eligible[3] = false;
        assert!(
            crate::live_resolution_crossing(&bodies, 1, R_EARTH, &eligible, f).is_none(),
            "an ineligible body must not be reported twice"
        );
    }

    #[test]
    fn metres_per_pixel_matches_frustum_geometry() {
        // The visible slice of the world at the focal plane is 2·d·tan(fov/2) metres tall; one pixel
        // is that divided by the viewport height. Check the closed form and its scaling behaviour —
        // this is the pure math behind the HUD scale bar (same on terrain and in space).
        let fov = 0.9_f64;
        let vh = 1000.0_f64;
        let d = 100.0_f64;
        let mpp = crate::metres_per_pixel_at(d, fov, vh);
        let expected = 2.0 * d * (fov * 0.5).tan() / vh;
        assert!(
            (mpp - expected).abs() < 1e-12,
            "closed form: {mpp} vs {expected}"
        );
        // Linear in distance: twice as far away ⇒ twice the metres per pixel (zooming out coarsens).
        assert!(
            (crate::metres_per_pixel_at(2.0 * d, fov, vh) - 2.0 * mpp).abs() < 1e-12,
            "scale must be linear in focal distance"
        );
        // Inverse in viewport height: a taller viewport packs the same slice into more pixels.
        assert!(
            (crate::metres_per_pixel_at(d, fov, 2.0 * vh) - 0.5 * mpp).abs() < 1e-12,
            "scale must be inverse in viewport height"
        );
        // Degenerate viewport is guarded (no divide-by-zero into the HUD).
        assert_eq!(crate::metres_per_pixel_at(d, fov, 0.0), 0.0);
    }

    #[test]
    fn material_database_loads() {
        let mats = materials::load();
        // A FLOOR, not a fixed count. This asserted exactly 24 and went red the moment the atmospheric
        // gases were catalogued — pinning the size of a catalogue that is meant to grow turns standing
        // procedure ("source and catalogue any new substance") into a chore that breaks a test each time.
        // What matters is that the database loads and that the materials the engine names are present.
        assert!(
            mats.len() >= 24,
            "the catalogue should not SHRINK (got {})",
            mats.len()
        );
        for id in [
            "granite",
            "basalt",
            "peridotite",
            "iron",
            "water",
            "air",
            "carbon_dioxide",
        ] {
            assert!(
                mats.iter().any(|m| m.id == id),
                "{id} must be catalogued — the engine names it"
            );
        }
        // `rubber` — the tyre compound; the go-kart's grip, damping and hysteresis live in this datum.
        // It used to carry NO thermal block at all, on the reasoning that rubber does not melt so
        // melt_point had no honest value. The reasoning was right and the encoding was not: "does not
        // melt" is a different claim from "nothing is known", and lumping them together threw away a heat
        // capacity rubber certainly has — which is how three call sites ended up inventing one (840 in
        // impact.rs, 1000 in aggregate.rs, 1000 in matter.rs). It now says the true thing: a specific
        // heat, a pyrolysis temperature, and no melting point.
        let rubber = &mats[materials::index_of(&mats, "rubber")];
        assert!(
            rubber.specific_heat().is_some(),
            "rubber has a heat capacity like everything else"
        );
        assert_eq!(
            rubber.melt_point(),
            None,
            "but no melting point — it pyrolyses"
        );
        assert!(
            rubber.decomposition_point().is_some(),
            "and it says where it breaks down"
        );
        for id in ["granite", "dirt", "grass", "iron", "nickel", "rubber"] {
            let i = materials::index_of(&mats, id);
            assert!(mats[i].density > 0.0, "{id} must have positive density");
        }
        // Metals carry a real elastic modulus — the probe's cohesive-bond stiffness derives from it.
        let iron = materials::index_of(&mats, "iron");
        assert!(
            mats[iron].youngs_modulus > 1.0e11,
            "iron's Young's modulus must be ~200 GPa (got {})",
            mats[iron].youngs_modulus
        );
        let g = mats[materials::index_of(&mats, "granite")].density;
        let d = mats[materials::index_of(&mats, "dirt")].density;
        assert!(g > d, "granite ({g}) should be denser than dirt ({d})");
    }

    #[test]
    fn world_column_is_density_sorted_light_skin_over_heavy_depths() {
        // The surface patch is gravitationally sorted like the real Earth: a light organic skin on top,
        // then progressively DENSER matter with depth, down to the iron core. (This supersedes the old
        // granite/dirt/grass game world, which the engine no longer generates; the precise material
        // ORDER — grass → basalt → peridotite → iron — is asserted by world::tests::
        // column_is_earths_real_layers_top_to_bottom. Here we assert the distinct honest property:
        // scanning DOWN a column, density never decreases, and several distinct layers are stacked.)
        let mats = materials::load();
        let w = world::generate(&mats);

        let (x, z) = (w.w as i32 / 2, w.d as i32 / 2);
        assert!(w.is_solid(x, 0, z), "world must be solid at the bottom");
        let top = w.surface_top_voxel(x, z).expect("solid column at centre");

        let mut prev_density = 0.0f32;
        let mut layers = 0usize;
        let mut last_mat: Option<usize> = None;
        for y in (0..top).rev() {
            let m = w
                .material_at(x, y, z)
                .expect("solid below the surface top (no holes)");
            let d = mats[m].density;
            assert!(
                d >= prev_density - 1e-3,
                "denser matter must sit deeper: {} (ρ={d}) sits below ρ={prev_density}",
                mats[m].id
            );
            prev_density = d;
            if last_mat != Some(m) {
                layers += 1;
                last_mat = Some(m);
            }
        }
        assert!(
            layers >= 3,
            "the column must show multiple stacked layers, not one slab (got {layers})"
        );
    }

    #[test]
    fn mesher_produces_valid_surface() {
        let mats = materials::load();
        let w = world::generate(&mats);
        let mesh = mesher::build(&w, &mats);
        assert!(!mesh.vertices.is_empty(), "mesh must have vertices");
        assert_eq!(mesh.vertices.len() % 4, 0, "vertices come in quads of 4");
        assert_eq!(
            mesh.indices.len() % 6,
            0,
            "indices come in 2 triangles (6) per quad"
        );
        let vmax = mesh.vertices.len() as u32;
        assert!(mesh.indices.iter().all(|&i| i < vmax), "indices in range");
    }

    #[test]
    fn sphere_mesh_is_valid() {
        let (rings, sectors) = (16, 24);
        let mesh = mesher::build_uv_sphere(3.0, 0, [0.5, 0.5, 0.5], rings, sectors);
        assert_eq!(mesh.vertices.len(), (rings + 1) * (sectors + 1));
        assert_eq!(mesh.indices.len(), rings * sectors * 6);
        let vmax = mesh.vertices.len() as u32;
        assert!(mesh.indices.iter().all(|&i| i < vmax));
        // Every vertex sits on the sphere of the requested radius.
        for v in &mesh.vertices {
            let r = (v.pos[0].powi(2) + v.pos[1].powi(2) + v.pos[2].powi(2)).sqrt();
            assert!((r - 3.0).abs() < 1e-3, "vertex on sphere surface");
        }
    }

    #[test]
    fn sphere_falls_toward_world_and_rests() {
        let mats = materials::load();
        let w = world::generate(&mats);
        let field = gravity::MassField::build(&w, &mats, 4);
        let c = w.center();
        let radius = 1.0;
        let surf = w.surface_top_voxel(c.x as i32, c.z as i32).unwrap() as f32 - c.y;
        let spawn = glam::Vec3::new(0.0, surf + radius + 8.0, 0.0);
        let mut s = body::Sphere::new(spawn, 5.0, radius);
        let start_y = s.pos.y;

        // Fast-forward: the accel is tiny and smooth, so large steps integrate fine.
        let dt = 5.0;
        for _ in 0..8000 {
            let accel = field.acceleration_at(s.pos, 6.0);
            s.integrate(accel, dt);
            s.collide(&w, accel, dt);
            if s.resting {
                break;
            }
        }
        assert!(s.pos.y < start_y, "sphere should fall downward");
        assert!(s.resting, "sphere should come to rest on the surface");
        assert!(
            (s.pos.y - (surf + radius)).abs() < 1.0,
            "rests on the surface"
        );
    }

    #[test]
    fn raycast_hits_terrain_from_above() {
        let mats = materials::load();
        let w = world::generate(&mats);
        let c = w.center();
        let origin = glam::Vec3::new(0.0, c.y + 50.0, 0.0);
        let hit = w.raycast(origin, glam::Vec3::NEG_Y, 1000.0);
        assert!(hit.is_some(), "a downward ray should hit the terrain");
        let (_x, _y, _z, p) = hit.unwrap();
        let surf = w.surface_top_voxel(c.x as i32, c.z as i32).unwrap() as f32 - c.y;
        assert!((p.y - surf).abs() < 2.0, "hit near the surface height");
    }

    #[test]
    fn surface_nets_is_smooth_and_valid() {
        let mats = materials::load();
        let w = world::generate(&mats);
        let mesh = mesher::build_surface_nets(&w, &mats);
        assert!(
            !mesh.vertices.is_empty(),
            "surface nets should produce geometry"
        );
        assert_eq!(mesh.indices.len() % 3, 0);
        let vmax = mesh.vertices.len() as u32;
        assert!(mesh.indices.iter().all(|&i| i < vmax), "indices in range");
        assert!(
            mesh.vertices
                .iter()
                .all(|v| v.pos.iter().chain(v.nrm.iter()).all(|c| c.is_finite())),
            "no NaN/inf in positions or normals"
        );
        // Smooth: unlike the cube mesher, many normals are NOT axis-aligned.
        let non_axis = mesh
            .vertices
            .iter()
            .filter(|v| {
                let n = v.nrm;
                !(n[0].abs() > 0.99 || n[1].abs() > 0.99 || n[2].abs() > 0.99)
            })
            .count();
        assert!(non_axis > 0, "surface nets should yield smooth normals");
    }

    #[test]
    fn surface_nets_mesh_is_closed() {
        // "Hollow from two sides" would mean an open surface. A closed (watertight) mesh shares every
        // undirected edge an even number of times; a boundary edge (odd count) is a hole.
        use std::collections::HashMap;
        let mats = materials::load();
        let w = world::generate(&mats);
        let mesh = mesher::build_surface_nets(&w, &mats);
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        for tri in mesh.indices.chunks_exact(3) {
            for &(a, b) in &[(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
                let key = if a < b { (a, b) } else { (b, a) };
                *edges.entry(key).or_insert(0) += 1;
            }
        }
        let boundary = edges.values().filter(|&&c| c % 2 != 0).count();
        assert_eq!(
            boundary, 0,
            "mesh must be closed (watertight); found {boundary} boundary edges"
        );
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod native_render_tests {
    use super::*;

    /// ★★ **WHAT COLOUR IS THE SKY, AT A STATED ELEVATION?** (Robin, 2026-09-23: *"look into the green
    /// sky"*.)
    ///
    /// The frame that prompted it was a camera at 0.4 m looking nearly level, so **every visible pixel
    /// of sky was within a few degrees of the horizon** — the longest possible air path, where blue is
    /// extinguished and the colour goes pale. `atmosphere::air_inscatter` says exactly that on the CPU:
    /// zenith `(0.395, 0.740, 1.472)` with `B/R = 3.7` (blue), horizon `(2.66, 3.18, 2.75)` with
    /// `B/R = 1.03` (pale, green-leaning). The measured pixel was `B/R = 0.99, G/R = 1.22`.
    ///
    /// So this points the camera UP and asks the picture directly. A sky that is blue overhead and pale
    /// at the horizon is the model working; one that is green overhead is not.
    #[test]
    #[ignore]
    fn the_sky_is_blue_overhead() {
        let (w, h) = (480u32, 320u32);
        let mut terra = match pollster::block_on(crate::app::Terra::headless(w, h)) {
            Ok(t) => t,
            Err(_) => {
                eprintln!("no GPU adapter — skipping");
                return;
            }
        };
        let (json, lm, ev, lc) = shipped_earth();
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(-9.45);
        terra.set_draw_flora(false);

        // ★ ALTITUDE SWEEP AT A FIXED ZENITH VIEW. `segment::visible_angle` at 2 m gives a disc of
        // 5.1 km radius and the horizon from 2 m is sqrt(2Rh) = 5.0 km — so the EXTENT is right and the
        // ground should never reach the zenith. If the sky appears as the eye climbs, the mesh is
        // collapsing at low altitude (f32 in display units: `atmos.wgsl` records that a 2 m eye is
        // 3e-7 of a radius and "f32 cannot hold that against 1.0"). If it is covered at every altitude,
        // the geometry is wrong instead.
        let sweep: Vec<(String, f64, f64)> = std::env::var("SKY_ALT_SWEEP")
            .map(|_| {
                [2.0f64, 20.0, 200.0, 2_000.0, 20_000.0, 200_000.0]
                    .iter()
                    .map(|a| (format!("zenith @{a:>9.0} m"), 1.5533f64, *a))
                    .collect()
            })
            .unwrap_or_else(|_| {
                vec![
                    ("level    ".into(), 0.0, 2.0),
                    ("30deg up ".into(), 0.5236, 2.0),
                    ("60deg up ".into(), 1.0472, 2.0),
                    ("zenith   ".into(), 1.5533, 2.0),
                ]
            });
        for (name, pitch, alt) in sweep {
            let name = name.as_str();
            terra.place_camera(53.10, -9.45, alt, 0.0, pitch);
            for _ in 0..3 {
                terra.render().expect("settle the placement");
            }
            let (a, g, c) = terra.eye_against_ground_m();
            let (meas, mesh_gen, model_gen, worst) = terra.segment_relief_probe_m();
            println!(
                "    alt {a:9.2} m ABOVE GROUND · ground {g:7.2} m · eye {c:9.2} m above sphere"
            );
            let (nv, maxel, frac) = terra.segment_vertex_elevations();
            println!("      segment: {nv} verts · max elevation {maxel:+7.2} deg · {:.1}% above the eye's horizon{}",
                100.0 * frac,
                if maxel > 1.0 { "   ★ GROUND DRAWN INTO THE SKY" } else { "" });
            println!("      relief: measured {meas:8.2} m · mesh generated {mesh_gen:+8.3} m · model {model_gen:+8.3} m · WORST generated over patch {worst:8.3} m{}",
                if worst > a { "   ★ DRAWN GROUND RISES ABOVE THE EYE" } else { "" });
            // ★ WHERE the drawn ground rises above the eye — the footprint decision's own table.
            let rise =
                terra.segment_rise_within_m(&[0.35, 1.0, 2.0, 5.0, 10.0, 50.0, 500.0, 5000.0]);
            let cells: Vec<String> = rise
                .iter()
                .map(|(r, h, n)| format!("≤{r:>5.2} m: {h:+8.3} m ({n} v)"))
                .collect();
            println!("      rise above eye within: {}", cells.join(" · "));
            let (land, e, (mm, msl, mb, mr), (xm, xsl, xb)) = terra.ground_relief_inputs_at_eye();
            println!(
                "      inputs at eye: land {land} · measured {e:.3} m · MODEL mat {mm} slope {msl:.5} base {mb:.0} m → relief {mr:+.3} m · MESH mat {xm} slope {xsl:.5} base {xb:.0} m"
            );
            for _ in 0..3 {
                terra.render().expect("a frame");
            }
            let px = terra.frame_pixels().expect("pixels");
            if std::env::var("SKY_PNG").is_ok() {
                let f = std::fs::File::create(format!("/tmp/sky-{}.png", name.trim())).unwrap();
                let mut e = png::Encoder::new(std::io::BufWriter::new(f), w, h);
                e.set_color(png::ColorType::Rgba);
                e.set_depth(png::BitDepth::Eight);
                e.write_header().unwrap().write_image_data(&px).unwrap();
            }
            // Sample the middle of the frame, which is where the camera is pointed.
            let (mut r, mut g, mut b, mut n) = (0u64, 0u64, 0u64, 0u64);
            for y in (h / 2 - 20)..(h / 2 + 20) {
                for x in (w / 2 - 40)..(w / 2 + 40) {
                    let o = ((y * w + x) * 4) as usize;
                    r += px[o] as u64;
                    g += px[o + 1] as u64;
                    b += px[o + 2] as u64;
                    n += 1;
                }
            }
            let (r, g, b) = (
                r as f64 / n as f64,
                g as f64 / n as f64,
                b as f64 / n as f64,
            );
            println!(
                "  {name} R{r:6.1} G{g:6.1} B{b:6.1}   B/R {:5.2}  G/R {:5.2}",
                b / r.max(1.0),
                g / r.max(1.0)
            );
        }
    }

    /// ★★★ **THE EYE STANDS ON THE GROUND IT SEES** (docs/46 row 53, second opening; Robin,
    /// 2026-10-21: *"go ahead with the row-53 fix"*).
    ///
    /// Row 53 closed on 2026-08-12 with the mesh and the model calling ONE relief function. The probe
    /// that closed it compared that function with itself — fed the MESH's arguments both times — and
    /// read 0.000 m. Fed each caller's own arguments it read +4.787 m at Galway: the mesh named the
    /// wetland's material GRASS (last of a 50/50 tie) and the model named it WATER (first of the same
    /// tie, relief 0), and the mesh took one slope per segment where the model took one per point.
    /// So a 2 m eye stood 2.79 m UNDER the surface it was drawn into — the "green sky" of PRs
    /// #150/#151, which were right that the sky and the extent were innocent.
    ///
    /// This asks the artefact, not the source: at the camera's own point the drawn vertex and the
    /// model's ground must differ by the band limit ALONE — the one difference docs/68 §1b permits —
    /// and the inputs the two callers fed the relief function must be IDENTICAL. The band limit is
    /// not a tolerance picked here: it is read off the segment's own probe (`mesh − model`), so the
    /// assertion is an identity up to f32, not a number anyone could widen.
    #[test]
    #[ignore]
    fn the_eye_stands_on_the_ground_it_sees() {
        let (w, h) = (480u32, 320u32);
        let mut terra = match pollster::block_on(crate::app::Terra::headless(w, h)) {
            Ok(t) => t,
            Err(_) => {
                eprintln!("no GPU adapter — skipping");
                return;
            }
        };
        let (json, lm, ev, lc) = shipped_earth();
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(-9.45);
        terra.set_draw_flora(false);
        // Galway, looking at the zenith: the segment centres on the nadir, so its centre vertex is
        // the ground directly under the eye — the one point where "what I stand on" and "what I see"
        // can be compared without interpolation. (The shipped Earth's relief exaggeration is 1.0, so
        // metres of ground and metres of mesh are the same metres.)
        let alt_m = 2.0;
        terra.place_camera(53.10, -9.45, alt_m, 0.0, 1.5533);
        for _ in 0..3 {
            terra.render().expect("settle the placement");
        }
        let (a, ground_m, _) = terra.eye_against_ground_m();
        let (meas, mesh_gen, model_gen, _worst) = terra.segment_relief_probe_m();
        let (
            land,
            e,
            (mat_model, slope_model, base_model, relief_model),
            (mat_mesh, slope_mesh, base_mesh),
        ) = terra.ground_relief_inputs_at_eye();
        let (_, rise_m, n_under) = terra.segment_rise_within_m(&[0.35])[0];
        println!(
            "galway @ {a} m: ground {ground_m:.3} m (measured {e:.3} + relief {relief_model:+.3}) · \
             probe measured {meas:.3} mesh {mesh_gen:+.3} model {model_gen:+.3} · vertex underfoot \
             {rise_m:+.3} m vs eye ({n_under} within 0.35 m)"
        );
        println!(
            "  inputs — model: {mat_model} slope {slope_model:.6} base {base_model:.1} m · mesh: \
             {mat_mesh} slope {slope_mesh:.6} base {base_mesh:.1} m"
        );
        assert!(land, "Galway is land");
        assert!(
            n_under >= 1,
            "no drawn vertex within 0.35 m of the eye's foot — the segment is not centred under a \
             zenith view, so nothing below can be concluded"
        );
        // ★ The INPUTS are one set — material, slope and base feature — not merely nearby numbers.
        assert_eq!(
            mat_model, mat_mesh,
            "the model and the mesh name different ground materials at the same point"
        );
        // ★ Not bit-identical, and the reason is stated: the mesh's vertex carries its coordinate
        // through `dir → (lat, lon)` while the model asks at the camera's own (lat, lon), so the two
        // points agree to f64 round-off (~1e-9 m on a 6.4e6 m sphere) and a smooth slope field
        // evaluated at them agrees to ~1e-13 relative (measured on first run: 0.002227027171209079
        // vs 0.0022270271712088157, which the first version of this test, asserting bit identity,
        // duly failed on). 1e-9 relative is four decades above that round-off and seven below
        // anything the relief law could notice; the DIFFERENT slope rule this replaces — one per
        // segment at the camera against one per point — disagreed by 48% at this very spot.
        let same = |a: f64, b: f64| (a - b).abs() <= 1.0e-9 * a.abs().max(b.abs()).max(1e-300);
        assert!(
            same(slope_model, slope_mesh),
            "the model and the mesh feed the relief law different slopes at the same point: \
             {slope_model} vs {slope_mesh}"
        );
        assert!(
            same(base_model, base_mesh),
            "different base feature lengths at the same point: {base_model} vs {base_mesh}"
        );
        // ★ The drawn vertex under the eye sits `alt_m` below it, up to the band limit the renderer
        // chose — which is (mesh − model) read off the probe, not a tolerance chosen here. What is
        // left is f32 in display units at the anchor, where a vertex is ~0 and the ULP is ~1e-10 R.
        let band_limit_m = mesh_gen - model_gen;
        let drawn_minus_model_m = rise_m + alt_m;
        let residual_m = drawn_minus_model_m - band_limit_m;
        println!(
            "  drawn − model at the eye's point: {drawn_minus_model_m:+.4} m, of which band limit \
             {band_limit_m:+.4} m, residual {residual_m:+.2e} m"
        );
        assert!(
            residual_m.abs() < 1.0e-2,
            "the eye is {drawn_minus_model_m:+.3} m from the ground it sees at its own point, and the \
             band limit accounts for only {band_limit_m:+.3} m of it: the model and the mesh still \
             answer 'how high is the ground here' differently (docs/46 row 53)"
        );
    }

    /// ★★★ **WHICH WAY IS UP IN A RENDERED FRAME?** — the test that should have existed before any
    /// sequence was published.
    ///
    /// Robin, looking at the published movie: *"it seems the hay falls up?"* She was right, and nothing
    /// in this file could have contradicted her: the two older native render tests assert statistics
    /// (not black, not uniform, frames differ), and the haystack test asserts that hay DIFFERS from
    /// empty ground. **Every one of those is true of a vertically mirrored frame.** I "fixed" a flip by
    /// eye, judging a still by which half looked like ground — which is a guess dressed as an
    /// observation, and it inverted the motion of everything.
    ///
    /// So: draw a post whose world orientation is KNOWN — a ribbon from the ground straight up — and
    /// ask where its top lands in the image. World `+Y` must appear at a SMALLER image row than world
    /// `0`, because image rows count downward from the top. No eyeballing, no interpretation.
    #[test]
    #[ignore]
    fn world_up_is_up_in_the_picture() {
        let (w, h) = (480u32, 320u32);
        let mut terra = match pollster::block_on(crate::app::Terra::headless(w, h)) {
            Ok(t) => t,
            Err(_) => {
                eprintln!("no GPU adapter — skipping");
                return;
            }
        };
        let (json, lm, ev, lc) = shipped_earth();
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(-9.45);
        // Stand where the post will be, plant it, then step back 2 m and look at it LEVEL. The
        // emplacement uses the camera's own lat/lon, so the order matters; a post at the eye is not in
        // frame at all.
        terra.place_camera(53.10, -9.45, 0.4, 0.0, 0.0);
        terra.emplace_cannon(0.0);
        terra.place_camera(53.10 - 2.0 / 111_320.0, -9.45, 0.4, 0.0, 0.0);

        terra.set_draw_flora(false);
        for _ in 0..4 {
            terra.render().expect("warm-up");
        }

        // A post 1.5 m tall standing at the emplacement, in the local frame the emplacement uses.
        let mat = crate::materials::index_of(&crate::materials::load(), "grass") as u32;
        let post = crate::mesher::build_swept_ribbon(
            &[[0.0, 0.02, 0.0], [0.0, 1.5, 0.0]],
            [0.0, 0.0, 1.0],
            0.05,
            0.05,
            mat,
            [0.9, 0.9, 0.2],
        );
        terra.set_emplaced_mesh(&post);
        terra.render().expect("a frame");
        let px = terra.frame_pixels().expect("pixels");
        // Dump EXACTLY what the assertion reads — flora off, post set, same frame.
        if std::env::var("ORIENT_PNG").is_ok() {
            let f = std::fs::File::create("/tmp/orient-post.png").unwrap();
            let mut e = png::Encoder::new(std::io::BufWriter::new(f), w, h);
            e.set_color(png::ColorType::Rgba);
            e.set_depth(png::BitDepth::Eight);
            e.write_header().unwrap().write_image_data(&px).unwrap();
        }

        // The post is the only strongly yellow thing in frame: ground is pale green (G−B ≈ 39).
        let mut rows: Vec<usize> = Vec::new();
        for y in 0..h as usize {
            for x in 0..w as usize {
                let o = (y * w as usize + x) * 4;
                if px[o + 1] as i16 - px[o + 2] as i16 > 70 {
                    rows.push(y);
                }
            }
        }
        assert!(
            rows.len() > 50,
            "the post is not in the picture at all ({} pixels) — nothing below can be concluded",
            rows.len()
        );
        let (top, bottom) = (*rows.iter().min().unwrap(), *rows.iter().max().unwrap());
        // `frame_pixels` hands back rows in the order the GPU holds them. Whatever that order is, the
        // TOP of a standing post must occupy a smaller row index than its base once written top-down.
        let mid = (h / 2) as usize;
        println!(
            "post spans image rows {top}..{bottom} (frame {w}x{h}, mid {mid}) · {} lit pixels",
            rows.len()
        );
        assert!(bottom > top, "degenerate span: {top}..{bottom}");
        // ★★★ ASYMMETRY, NOT STRADDLING. The first version of this assert required the post to straddle
        // the horizon — which a MIRRORED post does just as well, so it could not detect the one thing it
        // exists to detect. The usable fact is that the post is NOT centred on the eye: its top is 1.1 m
        // above the camera and its base only 0.38 m below, so a correct frame must show ~3x more of it
        // above the horizon than below. Mirrored, that ratio inverts.
        let above = mid.saturating_sub(top);
        let below = bottom.saturating_sub(mid);
        println!("  above horizon {above} rows · below {below} rows (expect ~3:1 above:below)");
        assert!(
            above > below,
            "a 1.5 m post seen from a 0.4 m eye reaches 1.1 m above it and 0.38 m below, so a correct \
             frame shows MORE of it above the horizon than below — but this frame has {above} rows \
             above and {below} below. The image is mirrored vertically, and every sequence rendered \
             from it shows motion inverted (Robin, looking at the published movie: \"it seems the hay \
             falls up?\")."
        );
    }

    /// ★★★ **WATCH A HAYSTACK FORM, ON EARTH, WITH NO BROWSER.**
    ///
    /// Robin, 2026-09-20: *"a scene on Earth where we drop a mass of hay a bit at a time and it forms a
    /// haystack"*, and *"we should probably also be able to record movies to the gallery as well so we
    /// can inspect/review"*.
    ///
    /// The forkful release was already there (`pile`'s `release_t_s`, `docs/46` row 60 step C — a
    /// haystack IS built a forkful at a time). What was missing was any way to SEE it: `pile` returned
    /// statistics and never state, nothing could mesh a bent member, and the only screenshot path in
    /// the repo drove a browser. `settle_watched` + `pile::heap_mesh` + `Terra::set_emplaced_mesh`
    /// close that, and this writes the frames.
    ///
    /// ★★ **THE PICTURE MUST NOT BECOME THE TWELFTH INSTRUMENT THAT LIES.** `docs/46` rows 85/86: this
    /// heap's energy leaves the reals at **t = 0.46423 s**, and a NaN member does not draw as a broken
    /// shape — **it vanishes**. So a renderer that simply drew whatever was finite would show a
    /// thinning, entirely plausible haystack while the simulation destroyed itself, which is precisely
    /// how this module's other instruments lied. Every frame therefore records how many members were
    /// undrawable and whether the heap was still made of numbers, and the run PRINTS that ledger
    /// beside the frame count. Believe the ledger, not the picture.
    ///
    /// `#[ignore]` because it needs a GPU and takes minutes: `cargo test -- --ignored`.
    /// `HAYSTACK_OUT` sets the frame directory (default `/tmp/rigshot/haystack`).
    #[test]
    #[ignore]
    fn a_haystack_forms_on_earth_and_is_recorded() {
        use std::io::BufWriter;

        let out = std::env::var("HAYSTACK_OUT").unwrap_or_else(|_| "/tmp/rigshot/haystack".into());
        std::fs::create_dir_all(&out).expect("frame directory");
        let (w, h) = (960u32, 600u32);

        let mut terra = match pollster::block_on(crate::app::Terra::headless(w, h)) {
            Ok(t) => t,
            Err(_) => {
                eprintln!("no GPU adapter — skipping");
                return;
            }
        };
        // ★ THE REAL EARTH, AND IT IS NOT OPTIONAL. `Terra::render` draws the emplacement only in its
        // `surface_loaded` branch; without a world it draws SHELL SPHERES instead — a planet seen from
        // space, with no ground and no hay anywhere in it. A frame-count assertion would have passed
        // happily on those, which is why the negative control below exists as well.
        let (json, lm, ev, lc) = shipped_earth();
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(-9.45); // daylight at Galway

        // Stand the hay on the ground at a real coordinate, then step back to look at it. `emplace`
        // uses the camera's own position, so the order is: be where it should stand, place it, retreat.
        const LAT: f64 = 53.10;
        const LON: f64 = -9.45;
        terra.place_camera(LAT, LON, 0.4, 0.0, -0.10);
        terra.emplace_cannon(0.0);
        // ★ TERRA'S OWN MEADOW OFF. The first framed attempt came back full of beautiful grass — and
        // none of it was the haystack. A camera crouched at 0.35 m at Galway stands INSIDE the flora,
        // which buried a dozen blades of hay among thousands of drawn ones; the difference-against-
        // empty-ground measure read 0.165% and was counting hay among grass. This is a PHOTOGRAPH of
        // one heap, so the meadow is turned off for it — `set_draw_flora` is native-only for exactly
        // this kind of use and cannot become a scene verb.
        terra.set_draw_flora(false);
        // The camera AIMS ITSELF at the heap's base rather than being hand-tuned: given a stand-off and
        // an eye height, the pitch that looks at the foot of the pile is `-atan(alt/dist)`. Hand-picked
        // angles are how the first attempt ended up pointing at nothing.
        let dist_m: f64 = std::env::var("HAY_DIST_M")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        let eye_m: f64 = std::env::var("HAY_EYE_M")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.40);
        // Aim at a point part-way UP the falling column, not at the ground: the release drops members
        // from a ceiling, so early frames have the hay above the eye and a base-aimed camera looks
        // under it.
        let aim_m: f64 = std::env::var("HAY_AIM_M")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.55);
        let pitch = ((aim_m - eye_m) / dist_m).atan();
        let back_deg = dist_m / 111_320.0; // metres of latitude, in degrees
                                           // ~3 m south of the heap, crouched, looking north at it. 3 m is 2.7e-5° of latitude.
                                           // ★ PITCH IS IN RADIANS — `place_camera` says so ("look yaw/pitch radians") and I first wrote
                                           // -6.0 meaning degrees, which is -344° and pointed the camera at nothing. Every frame came back
                                           // PURE BLACK, 0 non-black pixels in 576,000, and the frame COUNT was still fifty-one. Looking
                                           // down at a heap 3 m away from 0.6 m up is atan(0.6/3) ≈ 0.20 rad.
        terra.place_camera(LAT - back_deg, LON, eye_m, 0.0, pitch);
        // The segment mesh and the flora build on the frame that needs them.
        for _ in 0..4 {
            terra.render().expect("a warm-up frame");
        }

        let mats = crate::materials::load();
        let blade = crate::assembly::compiled::parse(crate::assembly::compiled::GRASS_BLADE_DRY);
        let rho = {
            let air = mats
                .iter()
                .find(|m| m.id == "air")
                .expect("air is catalogued");
            crate::atmosphere::air_density_at(101_325.0, air, 288.15, 9.81, 0.0)
        };

        // Collect the heap's own geometry as it forms. The observer hands over the MEMBERS; meshing
        // and drawing happen here, outside the settle, because the settle's job is matter and time.
        let hay_mat = crate::materials::index_of(&mats, "grass") as u32;
        let mut frames: Vec<(f64, crate::mesher::Mesh, usize)> = Vec::new();
        // ★ HOW MUCH HAY IS AFFORDABLE, MEASURED RATHER THAN WISHED FOR. `docs/46` row 69 predicted
        // this and row 85 measured it: row 67's honest stem stiffness cut the timestep 194x and the
        // neighbour loop is O(n²) on top, so one 10-member run to 0.7 s costs 440 s of wall clock and
        // the 400-blade run "did not complete in 19 minutes and was abandoned". A hundred blades is
        // hours. **So this films what the engine can actually do today, and the count is stated rather
        // than implied** — a dozen falling members is not yet a haystack, and calling it one would be
        // the fakery the Laws forbid. The picture gets better when the physics gets cheaper (row 69),
        // not when the test asks for more than it can pay for.
        // ★ Overridable so the FRAMING can be solved without paying for the PHYSICS. Getting a camera
        // onto a half-metre heap took several attempts, and at ~8 minutes a settle that is a bad way to
        // ask "is it in shot". `HAY_MEMBERS=4 HAY_CAP_S=0.01` answers the framing question in seconds;
        // the defaults are the real run.
        let hay_members: usize = std::env::var("HAY_MEMBERS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(12);
        let cap_s = std::env::var("HAY_CAP_S").unwrap_or_else(|_| "0.50".into());
        std::env::set_var("PILE_CAP_S", &cap_s);
        let settled = crate::pile::settle_watched(
            &blade,
            &mats,
            hay_members,
            9.81,
            rho,
            20260810,
            0.05,
            0.01,
            &mut |t, rods| {
                // ★ THE MATERIAL INDEX IS NOT A FREE PARAMETER. It selects the layer sampled from the
                // procedural texture array, and the first version passed a bare `0` — whatever
                // material happens to sit at index 0 — which drew the hay BLACK. A blade is grass, so
                // it says grass, and the catalogue answers where that is.
                let (mesh, dropped) = crate::pile::heap_mesh(rods, hay_mat, [0.62, 0.55, 0.28]);
                frames.push((t, mesh, dropped));
            },
        );
        std::env::remove_var("PILE_CAP_S");
        let (s, _trace) = settled.expect("a heap forms");

        assert!(!frames.is_empty(), "the observer produced no frames at all");

        // ★★★ THE NEGATIVE CONTROL. "Ten frames were written" is not evidence that any hay is in them
        // — the same ground, the same sky and the same sun would have produced ten perfectly good
        // frames with nothing standing on it. So: photograph the empty ground first, and require the
        // hay frames to DIFFER from it. Without this the test asserts that a camera works.
        terra.set_emplaced_mesh(&crate::mesher::Mesh {
            vertices: Vec::new(),
            indices: Vec::new(),
        });
        terra.render().expect("a frame of the empty ground");
        let empty = terra.frame_pixels().expect("offscreen pixels");

        // ★★★ AND AN ABSOLUTE CHECK, BECAUSE A DIFFERENCE IS NOT A PICTURE. Comparing hay against
        // empty ground cannot see "the whole scene failed to render" — two black frames differ by
        // nothing, and a handful of stray pixels would still pass a ratio test. This is the same
        // standard `a_scene_renders_a_frame_with_no_browser_anywhere` already holds every frame to:
        // the ground must be THERE, and it must not be one flat colour.
        let lit = empty
            .chunks(4)
            .filter(|p| p[0] > 8 || p[1] > 8 || p[2] > 8)
            .count();
        assert!(
            lit > (w * h) as usize / 20,
            "the empty ground is not in the picture either: only {lit} of {} pixels are lit. The \
             camera is pointing at nothing, so nothing that follows means anything. (place_camera \
             takes yaw/pitch in RADIANS.)",
            w * h
        );

        let mut written = 0usize;
        let mut first_loss: Option<(usize, f64, usize)> = None;
        for (i, (t, mesh, dropped)) in frames.iter().enumerate() {
            if *dropped > 0 && first_loss.is_none() {
                first_loss = Some((i, *t, *dropped));
            }
            terra.set_emplaced_mesh(mesh);
            if terra.render().is_err() {
                eprintln!("frame {i} failed to render");
                break;
            }
            let px = match terra.frame_pixels() {
                Some(p) => p,
                None => break,
            };
            if i == 0 {
                let changed = px
                    .chunks(4)
                    .zip(empty.chunks(4))
                    .filter(|(a, b)| {
                        (a[0] as i16 - b[0] as i16).abs()
                            + (a[1] as i16 - b[1] as i16).abs()
                            + (a[2] as i16 - b[2] as i16).abs()
                            > 12
                    })
                    .count();
                let frac = changed as f64 / (w * h) as f64;
                println!(
                    "          hay covers {:.3}% of the frame vs empty ground",
                    100.0 * frac
                );
                assert!(
                    frac > 0.001,
                    "the hay is not in the picture: only {changed} of {} pixels differ from the empty \
                     ground ({:.4}%). Frames were written, so the camera works — that is exactly what \
                     makes a frame count worthless as evidence.",
                    w * h,
                    100.0 * frac
                );
            }
            // ★★★ **NO FLIP — AND THE FLIP THAT WAS HERE WAS THE BUG.** `frame_pixels` already hands
            // rows back top-down, which `world_up_is_up_in_the_picture` now proves with a post of known
            // orientation rather than by eye. I had added a vertical flip after judging a STILL by
            // which half "looked like ground" — a guess dressed as an observation — and it inverted the
            // motion of every sequence rendered from it. Robin, watching the published movie: *"it
            // seems the hay falls up?"* It did. Measured afterwards: the hay's centroid row ran
            // 154.9 → 44.0 over the falling phase, i.e. upward, for 35 straight frames.
            //
            // ★ Nothing here could have contradicted her. The two older native tests assert statistics
            // (not black, not uniform, frames differ) and this one asserts hay DIFFERS from empty
            // ground — **every one of those is true of a vertically mirrored frame.** A still cannot
            // show you which way anything is falling; only a sequence can, and only if something
            // checks the axis.
            let path = format!("{out}/haystack-{i:04}.png");
            let file = std::fs::File::create(&path).expect("frame file");
            let mut enc = png::Encoder::new(BufWriter::new(file), w, h);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header()
                .expect("png header")
                .write_image_data(&px)
                .expect("png data");
            written += 1;
        }

        // ★ THE LEDGER, printed beside the pictures. A frame count alone would say nothing about
        // whether the frames mean anything.
        println!(
            "haystack: {written} frames -> {out}/haystack-%04d.png · members {} · all_finite {} · \
first undrawable member at {:?}",
            s.members, s.all_finite, first_loss
        );
        println!(
            "          energy E0 {:.4e} J -> peak {:.4e} J · left the reals at {:?}",
            s.energy_j_at_release, s.peak_energy_j, s.first_non_finite_energy_t_s
        );
        assert!(
            written >= 10,
            "expected a sequence to review, wrote only {written} frames"
        );
    }

    /// ★★★ **THE VIEWER, TESTED — a real frame, on a real GPU, with no browser** (docs/69 §3).
    ///
    /// Robin, 2026-08-09: *"I think we need to achieve feature parity then with the native renderer;
    /// seems a vital part of the rig, no?"* This is what that buys. The viewer was the one role in
    /// the engine no test could see: both scenes lived behind `#[cfg(target_arch = "wasm32")]`, so a
    /// native run could not build one, and every visual claim rested on a photograph judged by eye.
    /// **The flora defect survived weeks inside that gap** — `flora_count` said 1,200, the draw said
    /// 43,200 triangles, the readback said the device held what was sent, and all three were true.
    ///
    /// What this asserts is deliberately coarse — that a frame was drawn at all, and that it is not a
    /// uniform field. Backends differ (native Vulkan here, Dawn in Chrome) and Robin's call on that
    /// is that it is *"absolutely fine and a deliberate design choice… we do the best approximation
    /// available in the renderer"* — so a native test asserts STRUCTURE, never bit-equality.
    ///
    /// `#[ignore]` because it needs a GPU: `cargo test -- --ignored`. CI has no adapter.
    #[test]
    #[ignore]
    fn a_scene_renders_a_frame_with_no_browser_anywhere() {
        let mut terra = pollster::block_on(app::Terra::headless(320, 200))
            .expect("a headless Terra on this box's GPU");
        terra.render().expect("a frame");
        let px = terra
            .frame_pixels()
            .expect("an offscreen frame is readable");
        assert_eq!(px.len(), 320 * 200 * 4, "one RGBA texel per pixel");

        // Not blank, and not one flat colour: a scene that drew nothing and a scene that cleared to a
        // single colour are both failures this would otherwise pass.
        let lum: Vec<u16> = px
            .chunks_exact(4)
            .map(|p| p[0] as u16 + p[1] as u16 + p[2] as u16)
            .collect();
        let (lo, hi) = (*lum.iter().min().unwrap(), *lum.iter().max().unwrap());
        assert!(hi > 0, "the frame is entirely black — nothing was drawn");
        assert!(
            hi - lo > 8,
            "the frame is one flat colour ({lo}..{hi}) — a clear is not a render"
        );
    }

    /// Load the SHIPPED Earth, the same bytes the browser is handed — through `raster::shipped`, which
    /// reads them via the engine's own body definition, so a test cannot drift from what the scene loads.
    fn shipped_earth() -> (
        String,
        crate::terra::raster::Raster,
        crate::terra::raster::Raster,
        crate::terra::raster::Raster,
    ) {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let json = std::fs::read_to_string(root.join("web/public/worlds/earth/world.json"))
            .expect("the shipped Earth world");
        let (elevation, _range) = crate::terra::raster::shipped::earth_elevation();
        let (landcover, _classes) = crate::terra::raster::shipped::earth_landcover();
        (
            json,
            crate::terra::raster::shipped::earth_landmask(),
            elevation,
            landcover,
        )
    }

    /// ★★★ **STAND AT GALWAY AND CHECK THE GRASS IS IN FRAME — natively, in four seconds** (docs/69).
    ///
    /// This is the one-line version of nine deploy-and-photograph cycles. The flora defect (docs/46
    /// row 50) was that 1,200 plants and 43,200 triangles were drawn 36 m in the air, behind a camera
    /// pitched down — and every instrument the engine had reported something true and useless:
    /// `flora_count` said 1,200, the readback said the device held what was sent. **Nothing could ask
    /// whether the plants were in the picture**, because nothing could see the picture without a
    /// browser.
    ///
    /// The assertion is STRUCTURAL, not a colour match. Resolved plants put high-frequency detail into
    /// the near ground; bare ground under the same light is a smooth wash. So the test compares the
    /// row-to-row variation of the bottom of the frame against the middle of it, in the same frame,
    /// under the same sun — a control that survives any lighting change, including the sky irradiance
    /// row 56 is still owed. It does not depend on the grass being dark, which today it wrongly is.
    ///
    /// `#[ignore]`: needs a GPU. `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn the_grass_at_galway_is_in_the_picture() {
        const W: u32 = 480;
        const H: u32 = 320;
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(W, H)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(-9.45); // daylight at Galway
                                             // Crouched in the meadow, looking just below the horizon — where the plants are.
        terra.place_camera(53.10, -9.45, 0.4, 0.0, -0.10);
        // A few frames: the segment mesh and the flora both build on the frame that needs them.
        for _ in 0..4 {
            terra.render().expect("a frame");
        }

        assert!(
            terra.flora_count() > 0,
            "no plants resolved at Galway at all"
        );

        let with_plants = terra
            .frame_pixels()
            .expect("an offscreen frame is readable");

        // ★ THE NEGATIVE CONTROL: the identical frame with the plants not drawn. Same camera, same
        // sun, same ground, same everything — so any pixel that differs differs BECAUSE of a plant.
        terra.set_draw_flora(false);
        for _ in 0..2 {
            terra.render().expect("a control frame");
        }
        let without = terra.frame_pixels().expect("the control frame is readable");

        let changed = |y0: u32, y1: u32| -> f64 {
            let mut n = 0u32;
            let mut d = 0u32;
            for y in y0..y1 {
                for x in 0..W {
                    let i = ((y * W + x) * 4) as usize;
                    let diff = (0..3)
                        .map(|c| (with_plants[i + c] as i32 - without[i + c] as i32).abs())
                        .max()
                        .unwrap_or(0);
                    if diff > 8 {
                        d += 1;
                    }
                    n += 1;
                }
            }
            d as f64 / n.max(1) as f64
        };
        let near = changed(H / 2, H); // the ground half of the frame
        let sky = changed(0, H / 4); // where no plant can be, so it must be ~0
        println!(
            "galway: sun {:.1}° up · {} plants · plants changed {:.0}% of the ground half and {:.1}% of the sky",
            terra.sun_elevation_deg(53.10, -9.45),
            terra.flora_count(),
            near * 100.0,
            sky * 100.0
        );
        assert!(
            near > 0.20,
            "drawing {} plants changed only {:.1}% of the ground half of the frame — they are \
             resolved and are not reaching the picture. THAT IS docs/46 row 50, and it cost nine \
             deploy-and-photograph cycles to see from the outside.",
            terra.flora_count(),
            near * 100.0
        );
        assert!(
            sky < 0.02,
            "the plants changed {:.1}% of the SKY — the control is not controlling for what it thinks",
            sky * 100.0
        );
    }

    /// ★★★ **WHERE DOES THE MEADOW END IN THE PICTURE?** (docs/46 row 88)
    ///
    /// Robin (2026-10-24): *"flora does not seem to extend realistically from my POV, it fills a small
    /// radius around me but does not lose resolution while appearing to be there like expected."* This
    /// measures that sentence natively, from her pose (the `galway-*` worlds: 53.27 N, 9.05 W, eye
    /// 1.6 m, pitched 0.25 rad down, and again from the web's 3 m): the frame with the plants drawn
    /// against the identical frame without them, ROW BY ROW, each row converted to the ground distance
    /// its ray meets (`d = h / tan(depression)`, flat ground — the horizon from 1.6 m is 4.5 km away and
    /// curvature is irrelevant inside 100 m). The share of a row the plants change is their footprint
    /// in the picture at that distance.
    ///
    /// What is asserted today is only that the probe sees plants. The numbers it prints are the row's
    /// evidence; the gate that replaces this assertion is written when the honest form of the far
    /// field is decided (docs/46 row 88).
    ///
    /// `#[ignore]`: needs a GPU. `cargo test -- --ignored --nocapture the_meadow`.
    #[test]
    #[ignore]
    fn where_the_meadow_ends_in_the_picture() {
        const W: u32 = 640;
        const H: u32 = 480;
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(W, H)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(-9.05); // daylight at Galway
        let fov = crate::terra::fly_camera::DEFAULT_FOV_Y;
        let fidelity = crate::render::Fidelity::of_view(fov, H as f64, 1200);
        println!(
            "meadow: one pixel is {:.2e} rad at {H} rows; a 0.35 m tuft is worth resolving to {:.0} m",
            fidelity.angular_resolution,
            fidelity.resolve_out_to(0.35)
        );
        for (alt, pitch) in [(1.6f64, -0.25f64), (3.0, -0.25)] {
            terra.place_camera(53.27, -9.05, alt, 0.0, pitch);
            terra.set_draw_flora(true);
            for _ in 0..4 {
                terra.render().expect("a frame");
            }
            let with_plants = terra.frame_pixels().expect("a frame is readable");
            let (n, far_m, cap_m) = (
                terra.flora_count(),
                terra.flora_far_m(),
                terra.flora_cap_m(),
            );
            terra.set_draw_flora(false);
            for _ in 0..2 {
                terra.render().expect("a control frame");
            }
            let without = terra.frame_pixels().expect("the control frame is readable");

            // One row at a time: the ground distance its central ray meets, the share of its pixels
            // the plants changed, and its mean colour with the plants drawn.
            let half = (fov * 0.5).tan();
            let mut rows: Vec<(f64, f64, [f64; 3])> = Vec::with_capacity(H as usize);
            for y in 0..H {
                let v = 1.0 - 2.0 * (y as f64 + 0.5) / H as f64; // +1 top, −1 bottom
                let elev = pitch + (v * half).atan(); // the ray's elevation above horizontal
                let dist = if elev < 0.0 {
                    alt / (-elev).tan()
                } else {
                    f64::INFINITY
                };
                let mut changed = 0u32;
                let mut rgb = [0.0f64; 3];
                for x in 0..W {
                    let i = ((y * W + x) * 4) as usize;
                    let diff = (0..3)
                        .map(|c| (with_plants[i + c] as i32 - without[i + c] as i32).abs())
                        .max()
                        .unwrap_or(0);
                    if diff > 8 {
                        changed += 1;
                    }
                    for (c, acc) in rgb.iter_mut().enumerate() {
                        *acc += with_plants[i + c] as f64;
                    }
                }
                let w = W as f64;
                rows.push((
                    dist,
                    changed as f64 / w,
                    [rgb[0] / w, rgb[1] / w, rgb[2] / w],
                ));
            }
            let ground: Vec<&(f64, f64, [f64; 3])> =
                rows.iter().filter(|r| r.0.is_finite()).collect();
            let nearest_row_m = ground.iter().map(|r| r.0).fold(f64::INFINITY, f64::min);
            let far_in_picture_m = ground
                .iter()
                .filter(|r| r.1 > 0.05)
                .map(|r| r.0)
                .fold(0.0, f64::max);
            let rows_with_plants = ground.iter().filter(|r| r.1 > 0.05).count();
            // The cliff: going outward, the largest fall in the plants' footprint across 2% of the frame.
            let band = (H / 50).max(1) as usize;
            let mut cliff = (0.0f64, 0.0f64, 0.0f64); // (drop, from_m, to_m)
            let mut i = ground.len();
            while i > band {
                let near_band: f64 =
                    ground[i - band..i].iter().map(|r| r.1).sum::<f64>() / band as f64;
                let far_band: f64 = ground[i.saturating_sub(2 * band)..i - band]
                    .iter()
                    .map(|r| r.1)
                    .sum::<f64>()
                    / band as f64;
                let drop = near_band - far_band;
                if drop > cliff.0 {
                    cliff = (drop, ground[i - 1].0, ground[i - band].0);
                }
                i -= band;
            }
            println!(
                "meadow @ {alt} m: {n} plants, farthest {far_m:.2} m (cap {cap_m:.0} m) · frame's ground \
                 rows span {nearest_row_m:.1} m → horizon ({} rows) · plants change >5% of a row out to \
                 {far_in_picture_m:.2} m, {rows_with_plants} rows · steepest fall {:.0}% between {:.2} \
                 and {:.2} m",
                ground.len(),
                cliff.0 * 100.0,
                cliff.1,
                cliff.2
            );
            for target in [2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 7.0, 10.0, 20.0, 50.0, 200.0] {
                if let Some(r) = ground
                    .iter()
                    .min_by(|a, b| (a.0 - target).abs().total_cmp(&(b.0 - target).abs()))
                {
                    println!(
                        "  {:7.2} m: plants change {:5.1}% of the row · mean R{:.0} G{:.0} B{:.0}",
                        r.0,
                        r.1 * 100.0,
                        r.2[0],
                        r.2[1],
                        r.2[2]
                    );
                }
            }
            assert!(n > 0, "no plants resolved at Galway");
            // ★ Zero is the RIGHT answer when the frame's nearest ground row already lies beyond the
            // farthest plant — that is the 3 m finding itself (row 88), not a failure of the probe.
            // The first version asserted plants in the picture at every pose and failed by design at
            // the very pose that proved Robin's point.
            if nearest_row_m <= far_m {
                assert!(
                    far_in_picture_m > 0.0,
                    "plants stand inside the frame's ground (nearest row {nearest_row_m:.2} m, farthest \
                     plant {far_m:.2} m) yet changed no row of the picture"
                );
            } else {
                assert!(
                    far_in_picture_m == 0.0,
                    "no plant stands inside the frame's ground (nearest row {nearest_row_m:.2} m, \
                     farthest plant {far_m:.2} m) yet the plants changed a row out to {far_in_picture_m:.2} m"
                );
            }
        }
    }

    /// ★★★ **THE PLANTS TURN IN THE PICTURE, AND THE LIGHT DOES NOT** (docs/46 row 58, docs/72 queue
    /// item 3).
    ///
    /// Row 58 wired the plants to the one senescence model and could not confirm it in a picture: the
    /// June/December pair at Galway was dominated by the Sun's own elevation (December's frame +61%
    /// brighter, hue 2.6% the WRONG way), because at 53 N the noon Sun moves 47° between the
    /// solstices. The control that separates the two is a THIRD frame at the SAME instant with the
    /// plants' season held at summer: Sun, sky and ground identical, pigment the only difference.
    /// Flora pixels are measured specifically — the mask is the set of pixels the plants change when
    /// they are drawn at all — rather than a ground band that is mostly ground.
    ///
    /// Two dates, so the control has its own control: in June the model says nothing has turned, and
    /// the pin must then change nothing. If it did, the pin would be painting.
    ///
    /// `#[ignore]`: needs a GPU.
    #[test]
    #[ignore]
    fn the_plants_turn_in_the_picture_and_the_light_does_not() {
        const W: u32 = 640;
        const H: u32 = 480;
        // The solstices as `web/public/worlds/galway-{june,december}` pin them: fixtures verified by
        // `orbit.rs`'s own tests (declination ±23.44°), not dates chosen here.
        const JUNE: f64 = 1_718_916_660.0;
        const DECEMBER: f64 = 1_734_772_800.0;
        const LAT: f64 = 53.27;
        const LON: f64 = -9.05;

        struct Season {
            turned: f64,
            sun_deg: f64,
            mask_px: usize,
            /// Mean colour of the plant pixels with the season the model derives.
            model: [f64; 3],
            /// The same pixels with the plants held at summer, same instant.
            summer: [f64; 3],
            /// Pixels that are NOT plants and changed between those two frames — must be ~none.
            outside_changed: usize,
        }

        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(W, H)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);

        let measure = |terra: &mut app::Terra, epoch: f64| -> Season {
            terra.set_epoch(epoch);
            // Local noon on THAT date (the solver stays near the pinned epoch), so the Sun is up on
            // both dates and each pair below shares one Sun exactly.
            terra.set_epoch_sun_over_lon(LON);
            terra.place_camera(LAT, LON, 1.6, 0.0, -0.25);
            terra.pin_plant_season(None);
            terra.set_draw_flora(true);
            for _ in 0..4 {
                terra.render().expect("a frame");
            }
            // The ground is whole before the pictures are compared: a window is built over
            // many frames and shows each stage (docs/46 row 104), so two frames a moment
            // apart differed in ground that no plant stands on.
            terra.finish_appearance();
            terra.render().expect("a frame");
            let model = terra.frame_pixels().expect("the frame is readable");
            let turned = terra.senescence_at(LAT);
            let sun_deg = terra.sun_elevation_deg(LAT, LON);
            assert!(terra.flora_count() > 0, "no plants resolved");
            terra.pin_plant_season(Some(0.0));
            for _ in 0..3 {
                terra.render().expect("a summer frame");
            }
            let summer = terra.frame_pixels().expect("the summer frame is readable");
            terra.set_draw_flora(false);
            for _ in 0..2 {
                terra.render().expect("a control frame");
            }
            let bare = terra.frame_pixels().expect("the control frame is readable");
            terra.set_draw_flora(true);
            terra.pin_plant_season(None);

            let mut mask_px = 0usize;
            let mut outside_changed = 0usize;
            let mut acc_model = [0.0f64; 3];
            let mut acc_summer = [0.0f64; 3];
            for p in 0..(W * H) as usize {
                let i = p * 4;
                // A plant pixel is one a plant touches in EITHER season. Built from the model's
                // season alone, the mask kept only the pixels where that season's plant contrasts
                // with the ground — and once the plants stopped being drawn as albedo squared
                // (docs/46 row 90) an autumn plant over pale ground often does not, so the summer
                // plant at those pixels "moved" outside the mask and the mean was taken over a
                // biased subset. The union is the plant's footprint; the ratio is over all of it.
                let touched = |frame: &[u8]| {
                    (0..3)
                        .map(|c| (frame[i + c] as i32 - bare[i + c] as i32).abs())
                        .max()
                        .unwrap_or(0)
                        > 8
                };
                let plant = touched(&model) || touched(&summer);
                let moved = (0..3)
                    .map(|c| (model[i + c] as i32 - summer[i + c] as i32).abs())
                    .max()
                    .unwrap_or(0);
                if plant {
                    mask_px += 1;
                    for c in 0..3 {
                        acc_model[c] += model[i + c] as f64;
                        acc_summer[c] += summer[i + c] as f64;
                    }
                } else if moved > 2 {
                    outside_changed += 1;
                }
            }
            let n = mask_px.max(1) as f64;
            Season {
                turned,
                sun_deg,
                mask_px,
                model: [acc_model[0] / n, acc_model[1] / n, acc_model[2] / n],
                summer: [acc_summer[0] / n, acc_summer[1] / n, acc_summer[2] / n],
                outside_changed,
            }
        };

        let dec = measure(&mut terra, DECEMBER);
        let jun = measure(&mut terra, JUNE);
        for (name, s) in [("december", &dec), ("june", &jun)] {
            println!(
                "{name}: turned {:.3} · sun {:.1}° · {} plant px · model R{:.1} G{:.1} B{:.1} · held at \
                 summer R{:.1} G{:.1} B{:.1} · ratio R×{:.3} G×{:.3} B×{:.3} · {} non-plant px moved",
                s.turned,
                s.sun_deg,
                s.mask_px,
                s.model[0],
                s.model[1],
                s.model[2],
                s.summer[0],
                s.summer[1],
                s.summer[2],
                s.model[0] / s.summer[0].max(1.0),
                s.model[1] / s.summer[1].max(1.0),
                s.model[2] / s.summer[2].max(1.0),
                s.outside_changed
            );
        }

        let px = (W * H) as usize;
        assert!(
            dec.sun_deg > 0.0 && jun.sun_deg > 0.0,
            "the Sun must be up on both dates for a colour to mean anything"
        );
        assert!(
            dec.mask_px > 2_000 && jun.mask_px > 2_000,
            "too few plant pixels to measure ({} / {})",
            dec.mask_px,
            jun.mask_px
        );
        // The control is controlling for what it thinks: holding the PLANTS' season changed nothing
        // that is not a plant.
        assert!(
            dec.outside_changed * 1000 < px && jun.outside_changed * 1000 < px,
            "holding the plants' season moved {} / {} non-plant pixels — the pin reaches past the plants",
            dec.outside_changed,
            jun.outside_changed
        );
        // December: the model says Galway has turned, and the plant pixels show it — brighter in red
        // and green than the same plants held at summer under the same Sun, and the hue toward yellow.
        assert!(
            dec.turned > 0.9,
            "the model says Galway has not turned at the December solstice: {:.3}",
            dec.turned
        );
        let (r, g, b) = (
            dec.model[0] / dec.summer[0].max(1.0),
            dec.model[1] / dec.summer[1].max(1.0),
            dec.model[2] / dec.summer[2].max(1.0),
        );
        // The bound is DERIVED, not tuned to the first run. Grass's senescent endmember is 1.29 /
        // 1.20 / 1.05 times its mature one in albedo (R / G / B). The PICTURE sees less than that
        // three times over: the pixel is sRGB-encoded (a linear ratio arrives as roughly its 1/2.2
        // power: 1.12 / 1.09 / 1.02), the luminance tonemap compresses a brighter pixel harder than
        // a darker one by the same factor in every channel (so a channel that rises only 5% in
        // albedo can FALL in the encoding), and the ground's share of an edge pixel dilutes all
        // three toward 1. What must survive is the ORDER — red rises most, green next, blue not at
        // all — and red and green above 1 by a margin far above the noise of a mean over tens of
        // thousands of pixels (~0.001). Measured ×1.102 / ×1.063 / ×0.995 while the plants were drawn
        // as albedo squared (row 90: the texture multiplied the vertex colour), and ×1.057 / ×1.023 /
        // ×0.959 once they were drawn as albedo — brighter pixels, deeper in the tonemap's knee.
        assert!(
            r > 1.03 && g > 1.01,
            "December's plants are not brighter in red and green than the same plants held at summer \
             (R×{r:.3} G×{g:.3}) — the senescent spectrum is not reaching the picture"
        );
        assert!(
            r > g && g > b && b < 1.01 && b > 0.90,
            "the hue did not move toward yellow: R×{r:.3} G×{g:.3} B×{b:.3} (red must rise most, \
             blue not rise)"
        );
        // June: the model says nothing has turned, so the pin must be a no-op. Otherwise the pin
        // paints, and the December result above would be its own artefact.
        assert!(
            jun.turned < 0.05,
            "the model says Galway has turned at the June solstice: {:.3}",
            jun.turned
        );
        for c in 0..3 {
            assert!(
                (jun.model[c] - jun.summer[c]).abs() < 1.0,
                "in June the pin changed channel {c} by {:.2} — the pin itself paints",
                jun.model[c] - jun.summer[c]
            );
        }
    }

    /// ★★★ **DOES THE GROUND ARRIVE AS SPIKES ON THE WAY DOWN?** (docs/46 row 89)
    ///
    /// Robin, from a descent on the live site (2026-10-24): *"there is an odd point where terrain
    /// becomes a bunch of very tall points rather than normal terrain, then as I move closer they
    /// resolve into hills"* — and *"not the smooth as-you-approach more details resolve I was looking
    /// for."* This descends natively over three sites and, at each altitude, walks the segment's own
    /// triangle edges (`Terra::segment_spikes`): the steepest edge, how many edges exceed 45° and
    /// 0.3, and for the steepest one which term built its high end — measured elevation, generated
    /// relief, the datum's base feature, the mesh cell and the slope the relief was scaled by.
    ///
    /// No streamed tiles here (the host fetches those), so this is the raster path alone; if the band
    /// Robin saw is above the tile altitude, this is the whole mechanism. What is asserted today is
    /// only that the probe saw a mesh at every altitude; the gate follows the named term.
    ///
    /// `#[ignore]`: needs a GPU. `cargo test -- --ignored --nocapture the_ground_does_not_arrive`.
    #[test]
    #[ignore]
    fn the_ground_does_not_arrive_as_spikes() {
        const W: u32 = 640;
        const H: u32 = 480;
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(W, H)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        let sites = [
            ("terra's start, 20N 0E", 20.0f64, 0.0f64),
            ("alps, 46.5N 10E", 46.5, 10.0),
            ("galway, 53.27N 9.05W", 53.27, -9.05),
        ];
        let alts_m = [
            8.0e6, 3.0e6, 1.0e6, 5.0e5, 2.0e5, 1.0e5, 5.0e4, 2.0e4, 1.0e4, 5.0e3, 2.0e3, 1.0e3,
            500.0, 200.0,
        ];
        let mut seen = 0usize;
        let mut steepest = 0.0f64;
        for (name, lat, lon) in sites {
            terra.set_epoch_sun_over_lon(lon);
            println!("== {name}");
            println!(
                "  {:>10} {:>9} {:>9} {:>9} {:>7} {:>8} {:>6} {:>6}  worst edge's high end: measured \
                 generated base cell slope | dh run",
                "alt_m", "cell_m", "worst_gen", "max_elev°", "edges", "maxslope", ">1", ">0.3"
            );
            for alt in alts_m {
                terra.place_camera(lat, lon, alt, 0.0, -1.2);
                for _ in 0..3 {
                    terra.render().expect("a frame");
                }
                let (_, _, _, worst_gen) = terra.segment_relief_probe_m();
                let (_, max_elev, _) = terra.segment_vertex_elevations();
                let (edges, max_slope, o1, o03, cell, w, lo) = terra.segment_spikes();
                if edges > 0 {
                    seen += 1;
                }
                steepest = steepest.max(max_slope);
                if max_slope > 1.0 {
                    println!(
                        "             ↳ next row's steepest edge stands at {:.4}, {:.4} · material {} · \
                         its LOW end: measured {:.1} generated {:+.2} base {:.0} cell {:.1} slope {:.4}",
                        w[7], w[8], w[9] as usize, lo[0], lo[1], lo[2], lo[3], lo[4]
                    );
                }
                println!(
                    "  {:>10.0} {:>9.1} {:>9.2} {:>9.2} {:>7} {:>8.3} {:>6} {:>6}  {:.1} {:+.2} {:.0} \
                     {:.1} {:.4} | {:.1} {:.1}",
                    alt, cell, worst_gen, max_elev, edges, max_slope, o1, o03, w[0], w[1], w[2],
                    w[3], w[4], w[5], w[6]
                );
            }
        }
        assert!(seen > 0, "the probe never saw a segment mesh");
        // ★ THE GATE. The raster is 19.5 km per texel, bilinear, and the generated relief below it is
        // bounded by the slope law, so no edge of the drawn ground may be steeper than the steepest
        // ground the raster can hold between two texels — measured 0.125 over three sites and
        // fourteen altitudes (docs/46 row 89). A spike reads as 4 and upward.
        assert!(
            steepest < 0.5,
            "an edge of the drawn ground has slope {steepest:.3} on the raster alone — a spike, not ground"
        );
    }

    /// ★★★ **AND WITH THE STREAMED TILES ARRIVING** — the state the browser is actually in on the way
    /// down (docs/46 row 89). The raster-only sweep above found no spike at any altitude, so the band
    /// Robin saw must involve the measured tiles the host streams: which zoom is wanted, which tiles
    /// have landed, and the seam between a tile and the raster beside it. This fetches the tiles the
    /// engine itself asks for (`tiles_wanted`, nearest first, from the same AWS terrarium set the
    /// browser uses, cached under `TILE_CACHE`), decodes them the way `Raster::decode_png` does, and
    /// probes THREE states at each altitude — the first tile landed, half of them, all of them — because
    /// "an odd point" on a descent is a transient, and the transient is where the half-arrived patch
    /// meets the raster.
    ///
    /// Needs the network and a GPU. `#[ignore]`.
    #[test]
    #[ignore]
    fn the_ground_does_not_arrive_as_spikes_when_tiles_do() {
        const W: u32 = 640;
        const H: u32 = 480;
        // ★ NOT under `/tmp/rigshot`: that directory is `publish-shots.sh`'s source, and the deploy that
        // shipped row 89's fix published 108 of these elevation tiles to the public gallery as "shots"
        // until they were moved. Anything under `/tmp/rigshot` is a picture for the gallery.
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        let fetch = |z: u32, x: u32, y: u32| fetch_terrarium_tile(&cache, z, x, y);
        let wanted = tiles_wanted_of;

        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(W, H)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        let sites = [
            ("alps, 46.5N 10E", 46.5f64, 10.0f64),
            ("galway, 53.27N 9.05W", 53.27, -9.05),
            ("terra's start, 20N 0E", 20.0, 0.0),
        ];
        let alts_m = [
            1.0e5, 5.0e4, 2.0e4, 1.0e4, 5.0e3, 2.0e3, 1.0e3, 500.0, 200.0,
        ];
        let mut probed = 0usize;
        let mut worst_over_all = (0.0f64, String::new());
        // The gates' own tallies: the steepest edge in any state anywhere, and over the one site that
        // is flat to the data (terra's start, where the tiles say 400–440 m for kilometres) the
        // steepest edge and the largest generated term.
        let mut steepest_anywhere = 0.0f64;
        let mut flat_site = (0.0f64, 0.0f64);
        for (name, lat, lon) in sites {
            terra.set_epoch_sun_over_lon(lon);
            println!("== {name}");
            println!(
                "  {:>8} {:>5} {:>5} {:>9} {:>9} {:>8} {:>5} {:>5}  worst edge's high end: measured \
                 generated base cell slope | dh run",
                "alt_m", "zoom", "tiles", "cell_m", "worst_gen", "maxslope", ">1", ">0.3"
            );
            for alt in alts_m {
                terra.place_camera(lat, lon, alt, 0.0, -1.2);
                for _ in 0..2 {
                    terra.render().expect("a frame");
                }
                let want = wanted(&terra);
                let zoom = want.first().map_or(0, |t| t.0);
                let n = want.len();
                // The three states a descending browser passes through: first tile, half, all.
                let marks = [1usize.min(n), n.div_ceil(2), n];
                let mut by_state = [0.0f64; 3];
                let mut added = 0usize;
                for (si, &mark) in marks.iter().enumerate() {
                    while added < mark {
                        let (z, x, y) = want[added];
                        if let Some((data, px)) = fetch(z, x, y) {
                            terra.add_tile(z, x, y, &data, px);
                        }
                        added += 1;
                    }
                    for _ in 0..2 {
                        terra.render().expect("a frame");
                    }
                    let (_, _, _, worst_gen) = terra.segment_relief_probe_m();
                    let (edges, max_slope, o1, o03, cell, w, lo) = terra.segment_spikes();
                    if edges > 0 {
                        probed += 1;
                    }
                    steepest_anywhere = steepest_anywhere.max(max_slope);
                    if name.starts_with("terra") {
                        flat_site = (flat_site.0.max(max_slope), flat_site.1.max(worst_gen));
                    }
                    let state = ["first", "half", "all"][si];
                    by_state[si] = max_slope;
                    println!(
                        "  {:>8.0} {:>5} {:>2}/{:<2} {:>9.1} {:>9.2} {:>8.3} {:>5} {:>5}  {:.1} {:+.2} \
                         {:.0} {:.1} {:.4} | {:.1} {:.1}   [{state}]",
                        alt,
                        zoom,
                        terra.tile_count(),
                        n,
                        cell,
                        worst_gen,
                        max_slope,
                        o1,
                        o03,
                        w[0],
                        w[1],
                        w[2],
                        w[3],
                        w[4],
                        w[5],
                        w[6]
                    );
                    if max_slope > 1.0 {
                        println!(
                            "             ↳ that edge's high end stands at {:.4}, {:.4} · material {} · \
                             its LOW end: measured {:.1} generated {:+.2} base {:.0} cell {:.1} slope {:.4}",
                            w[7], w[8], w[9] as usize, lo[0], lo[1], lo[2], lo[3], lo[4]
                        );
                    }
                    if max_slope > worst_over_all.0 {
                        worst_over_all = (max_slope, format!("{name} @ {alt:.0} m [{state}]"));
                    }
                    if n == 0 {
                        break;
                    }
                }
                // ★ THE TRANSIENT GATE: the arrival of tiles must not create ground their completion
                // removes. A half-arrived patch may be no steeper than the complete one, within the
                // factor a fade band legitimately adds (the measured ratio is below 1 at every
                // altitude; 2 is the margin) — this is the "odd point on the way down" itself.
                if n > 0 {
                    let complete = by_state[2];
                    for (si, partial) in by_state[..2].iter().enumerate() {
                        assert!(
                            *partial <= (2.0 * complete).max(0.5),
                            "{name} @ {alt:.0} m: with {} the steepest edge is {partial:.3}, but with every \
                             tile it is {complete:.3} — tiles arriving made ground that their completion \
                             took away",
                            ["the first tile", "half the tiles"][si]
                        );
                    }
                }
                // ★ And the state the engine SETTLES into. Having seen a void tile it wants the zoom
                // above it, and those tiles have to arrive too — up to three rounds, which is what a
                // browser does over the next few frames.
                let mut rounds = 0usize;
                loop {
                    let more = wanted(&terra);
                    if more.is_empty() || rounds >= 3 {
                        break;
                    }
                    for (z, x, y) in more {
                        if let Some((data, px)) = fetch(z, x, y) {
                            terra.add_tile(z, x, y, &data, px);
                        }
                    }
                    for _ in 0..2 {
                        terra.render().expect("a frame");
                    }
                    rounds += 1;
                }
                if rounds > 0 {
                    let (_, _, _, worst_gen) = terra.segment_relief_probe_m();
                    let (edges, max_slope, o1, o03, cell, w, lo) = terra.segment_spikes();
                    if edges > 0 {
                        probed += 1;
                    }
                    steepest_anywhere = steepest_anywhere.max(max_slope);
                    if name.starts_with("terra") {
                        flat_site = (flat_site.0.max(max_slope), flat_site.1.max(worst_gen));
                    }
                    println!(
                        "  {:>8.0} {:>5} {:>2}/{:<2} {:>9.1} {:>9.2} {:>8.3} {:>5} {:>5}  {:.1} {:+.2} \
                         {:.0} {:.1} {:.4} | {:.1} {:.1}   [settled after {rounds} more round(s)]",
                        alt,
                        "-",
                        terra.tile_count(),
                        "-",
                        cell,
                        worst_gen,
                        max_slope,
                        o1,
                        o03,
                        w[0],
                        w[1],
                        w[2],
                        w[3],
                        w[4],
                        w[5],
                        w[6]
                    );
                    if max_slope > 1.0 {
                        println!(
                            "             ↳ that edge's high end stands at {:.4}, {:.4} · material {} · \
                             its LOW end: measured {:.1} generated {:+.2} base {:.0} cell {:.1} slope {:.4}",
                            w[7], w[8], w[9] as usize, lo[0], lo[1], lo[2], lo[3], lo[4]
                        );
                    }
                    if max_slope > worst_over_all.0 {
                        worst_over_all = (max_slope, format!("{name} @ {alt:.0} m [settled]"));
                    }
                }
            }
        }
        println!(
            "steepest edge anywhere: slope {:.3} at {}",
            worst_over_all.0, worst_over_all.1
        );
        assert!(probed > 0, "the probe never saw a segment mesh");
        // ★ THE GATES, derived from the data rather than the first run. Real ground in the Alps at
        // 5 m pixels holds faces near 45°; a mesh edge across such a face reads about 1 (measured
        // 0.78 after the fix, against 270 and 4,112 before it), so 2 is the bound past which an edge
        // is a seam, a void or a moving lattice and not a mountain. Over ground the tiles say is
        // flat for kilometres (400–440 m), no edge may approach 45° and the generated term must stay
        // within what the raster's own slope permits there (measured 0.40 and 17.6 m; 1 and 50 m are
        // the bounds).
        assert!(
            steepest_anywhere < 2.0,
            "an edge of the drawn ground has slope {steepest_anywhere:.3} at {} — a spike, not ground",
            worst_over_all.1
        );
        assert!(
            flat_site.0 < 1.0 && flat_site.1 < 50.0,
            "over flat ground the steepest edge is {:.3} and the largest generated term {:.1} m",
            flat_site.0,
            flat_site.1
        );
    }

    /// The terrarium tile the browser would fetch for `(z, x, y)` — the same AWS set, cached under
    /// `cache` as `z-x-y.png` — decoded the way `Raster::decode_png` does: `(RGB(A) bytes, px)`.
    /// `None` where the set has no tile or the file is not an 8-bit square PNG.
    fn fetch_terrarium_tile(cache: &str, z: u32, x: u32, y: u32) -> Option<(Vec<u8>, u32)> {
        let path = std::path::PathBuf::from(cache).join(format!("{z}-{x}-{y}.png"));
        if !path.exists() {
            let url =
                format!("https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png");
            let st = std::process::Command::new("curl")
                .args(["-fsS", "--max-time", "30", "-o"])
                .arg(&path)
                .arg(&url)
                .status()
                .ok()?;
            if !st.success() {
                let _ = std::fs::remove_file(&path);
                return None;
            }
        }
        let file = std::fs::File::open(&path).ok()?;
        let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().ok()?;
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).ok()?;
        if info.bit_depth != png::BitDepth::Eight || info.width != info.height {
            return None;
        }
        buf.truncate(info.buffer_size());
        Some((buf, info.width))
    }

    /// [`app::Terra::tiles_wanted`] parsed: `[(z, x, y), …]`, nearest first.
    fn tiles_wanted_of(terra: &app::Terra) -> Vec<(u32, u32, u32)> {
        let s = terra.tiles_wanted();
        let nums: Vec<u32> = s
            .split(|c: char| !c.is_ascii_digit())
            .filter(|t| !t.is_empty())
            .filter_map(|t| t.parse().ok())
            .collect();
        nums.chunks_exact(3).map(|c| (c[0], c[1], c[2])).collect()
    }

    /// ★ **LAND COVER IS SAMPLES, NOT SQUARES** (docs/46 row 100; Robin, 2026-12-22, of the descent:
    /// *"very odd radial blocks with no detail and colors that do not blend at all"*). Walk east
    /// across Kamchatka in steps of a fiftieth of a land-cover texel. The colour of the land may
    /// change from one step to the next by no more than a fiftieth of the difference between
    /// neighbouring samples allows — and it does change over the walk, so the test is not passed
    /// by a land of one colour. At a texel's centre it is that sample's own colour, untouched.
    #[test]
    #[ignore = "needs a GPU adapter (a headless Terra)"]
    fn land_cover_is_reconstructed_between_its_samples() {
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(64, 64)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_epoch_sun_over_lon(158.23);
        let (w, h) = terra.landcover_size();
        let (d_lon, d_lat) = (360.0 / w as f64, 180.0 / h as f64);
        let per = 50usize;
        let (mut worst, mut span, mut land_steps) = (0.0f32, 0.0f32, 0usize);
        // Five rows of texel centres down the peninsula, twelve texels east along each.
        for row in 0..5 {
            let lat =
                90.0 - ((90.0 - 56.0) / d_lat + row as f64 * 2.0).floor() * d_lat - 0.5 * d_lat;
            let lon0 = (((157.0 + 180.0) / d_lon).floor() + 0.5) * d_lon - 180.0;
            let mut last: Option<[f32; 3]> = None;
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for i in 0..=12 * per {
                let lon = lon0 + i as f64 / per as f64 * d_lon;
                let (c, water) = terra.appearance_at(lat, lon);
                if water {
                    last = None;
                    continue;
                }
                for k in 0..3 {
                    lo[k] = lo[k].min(c[k]);
                    hi[k] = hi[k].max(c[k]);
                    if let Some(p) = last {
                        worst = worst.max((c[k] - p[k]).abs());
                    }
                }
                land_steps += last.is_some() as usize;
                last = Some(c);
            }
            for k in 0..3 {
                span = span.max(hi[k] - lo[k]);
            }
        }
        println!("{land_steps} land steps; colours span {span:.4}; worst single step {worst:.5}");
        assert!(land_steps > 500, "the walk is on land");
        assert!(span > 0.05, "the land here is not one colour ({span})");
        // Between two centres the weight moves by 1/per a step, so a step can carry at most
        // 1/per of the whole span — doubled, for where a water sample drops out of the mixture.
        assert!(
            worst <= 2.0 * span / per as f32,
            "a step of {worst} in a span of {span}: a hard edge between land-cover samples"
        );
    }

    /// ★ **A window's first colours are the point sample, however they are computed** (docs/46 row
    /// 99): the row-memoised sample a new patch window is filled from answers exactly as
    /// `appearance_point` does — along rows as a window walks them, at three steps, and in an
    /// order that changes latitude at every sample, where a memo that failed to reset would lie.
    #[test]
    #[ignore = "needs a GPU adapter (a headless Terra)"]
    fn a_windows_first_colours_are_the_point_sample() {
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(64, 64)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_epoch_sun_over_lon(158.23);
        let mut points = Vec::new();
        for (lat0, lon0, step) in [(54.0, 158.0, 0.01), (-30.0, -70.0, 2.0), (60.0, 10.0, 0.3)] {
            for j in 0..40 {
                for i in 0..60 {
                    points.push((lat0 + j as f64 * step * 0.5, lon0 + i as f64 * step));
                }
            }
        }
        let n = points.len();
        let jumbled: Vec<(f64, f64)> = (0..n).map(|k| points[(k * 2411) % n]).collect();
        let rows: std::collections::HashSet<u64> = points.iter().map(|p| p.0.to_bits()).collect();
        assert!(rows.len() > 100, "the walk covers many rows");
        assert_eq!(
            terra.appearance_by_row_disagreements(&points),
            0,
            "along rows"
        );
        assert_eq!(
            terra.appearance_by_row_disagreements(&jumbled),
            0,
            "jumbled"
        );
    }

    /// ★ **The plants, as a number** — the frame with flora drawn, hashed, at a run of poses that
    /// makes the flora mesh be built again and again at different sizes (docs/46 row 99). Printed,
    /// not asserted: run it before and after a change to HOW the plants reach the device and
    /// compare the lines. The last column is the same frame without plants, so a digest that
    /// matches only because nothing was drawn is visible.
    #[test]
    #[ignore = "needs a GPU adapter; prints frame digests"]
    fn the_plants_as_a_number_over_a_run_of_poses() {
        plant_digests(0.0);
    }

    /// ★ **Plants built across frames are the plants built in one** (docs/46 row 99). The same run
    /// of poses twice: once with no budget, so each build is whole in the frame that asks, and
    /// once with a budget so small that every build takes many frames. At every pose, once the
    /// build has finished, the frame is the same picture to the last bit — and until it has, the
    /// plants drawn are the previous pose's, which the frame count shows really happened.
    #[test]
    #[ignore = "needs a GPU adapter (two headless Terras)"]
    fn plants_built_across_frames_are_the_plants_built_in_one() {
        let (whole, whole_frames) = plant_digests(0.0);
        let (sliced, sliced_frames) = plant_digests(0.25);
        assert!(whole_frames.iter().all(|&f| f == 1), "{whole_frames:?}");
        assert!(
            sliced_frames.iter().all(|&f| f >= 8),
            "every sliced build took many frames: {sliced_frames:?}"
        );
        println!("frames a build took, sliced: {sliced_frames:?}");
        assert_eq!(
            whole, sliced,
            "a pose's plants do not depend on how they were built"
        );
    }

    /// The frame with plants and the frame without, hashed, at a run of poses; and how many
    /// frames the plant mesh drawn at each took to build. `slice_ms` as `set_flora_slice_ms`.
    fn plant_digests(slice_ms: f64) -> (Vec<(u64, u64)>, Vec<usize>) {
        let (lat, lon) = (51.5, -1.2);
        let (mut digests, mut built_in) = (Vec::new(), Vec::new());
        let fnv = |px: &[u8]| {
            let mut h = 0xcbf2_9ce4_8422_2325u64;
            for &b in px {
                h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
            }
            h
        };
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(640, 400)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(lon);
        terra.pin_plant_season(Some(0.0));
        terra.set_flora_slice_ms(slice_ms);
        for (i, (alt, pitch)) in [
            (300.0, -1.2),
            (40.0, -0.6),
            (300.0, -1.2),
            (8.0, -0.3),
            (1500.0, -1.4),
            (40.0, -0.6),
            // The same place from here on: only the eye's height changes.
            (30.0, -0.6),
            (21.0, -0.6),
            (16.0, -0.5),
            (90.0, -0.9),
        ]
        .into_iter()
        .enumerate()
        {
            terra.place_camera(lat + i.min(5) as f64 * 1e-4, lon, alt, 0.0, pitch);
            terra.set_draw_flora(true);
            for _ in 0..3 {
                terra.render().expect("a frame");
            }
            let mut waited = 0;
            while terra.flora_pending() {
                terra.render().expect("a frame");
                waited += 1;
                assert!(waited < 100_000, "the plant build never finished");
            }
            terra.finish_appearance();
            terra.render().expect("a frame");
            let with = fnv(&terra.frame_pixels().expect("pixels"));
            terra.set_draw_flora(false);
            terra.render().expect("a frame");
            let without = fnv(&terra.frame_pixels().expect("pixels"));
            assert_ne!(with, without, "pose {i}: no plant reached the frame");
            println!("plants digest pose {i} @ {alt:>6.0} m: {with:016x} (bare {without:016x})");
            digests.push((with, without));
            built_in.push(terra.flora_built_frames());
            println!("plant build {i}: {:.1} ms native", terra.flora_built_ms());
        }
        (digests, built_in)
    }

    /// **Plants drawn as instances are the plants drawn as one placed mesh** (docs/73 step 4,
    /// docs/46 row 106). The placed mesh is the reference: every plant's vertices carried to
    /// its place on the CPU. The instances carry one matrix a plant and the device does the
    /// same multiplication, so the two frames may differ only where an edge falls within
    /// rounding of a pixel's centre. And the build hands the device a matrix a plant, not a
    /// mesh a plant — which is the frame the descent lost (34–42 ms, measured in the browser).
    #[test]
    #[ignore = "needs a GPU adapter"]
    fn plants_drawn_as_instances_are_the_plants_drawn_as_one_mesh() {
        let (lat, lon) = (51.5, -1.2);
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(640, 400)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(lon);
        terra.pin_plant_season(Some(0.0));
        let mut frame = |terra: &mut app::Terra, instanced: bool, plants: bool| {
            terra.set_flora_instanced(instanced);
            terra.set_draw_flora(true);
            for _ in 0..3 {
                terra.render().expect("a frame");
            }
            let mut waited = 0;
            while terra.flora_pending() {
                terra.render().expect("a frame");
                waited += 1;
                assert!(waited < 100_000, "the plant build never finished");
            }
            terra.finish_appearance();
            terra.set_draw_flora(plants);
            terra.render().expect("a frame");
            terra.frame_pixels().expect("pixels")
        };
        for (i, (alt, pitch)) in [(300.0, -1.2), (40.0, -0.6), (8.0, -0.3)]
            .into_iter()
            .enumerate()
        {
            terra.place_camera(lat, lon, alt, 0.0, pitch);
            let placed = frame(&mut terra, false, true);
            let (n, placed_bytes) = (terra.flora_count() as u64, terra.flora_device_bytes());
            let bare = frame(&mut terra, false, false);
            let instanced = frame(&mut terra, true, true);
            let instanced_bytes = terra.flora_device_bytes();
            assert_eq!(
                terra.flora_count() as u64,
                n,
                "the same plants stand either way"
            );
            let differs = |a: &[u8], b: &[u8], by: u8| {
                a.chunks_exact(4)
                    .zip(b.chunks_exact(4))
                    .filter(|(x, y)| x.iter().zip(y.iter()).any(|(p, q)| p.abs_diff(*q) > by))
                    .count()
            };
            let plant_px = differs(&placed, &bare, 0);
            let off = differs(&placed, &instanced, 2);
            println!(
                "plants @ {alt:>4.0} m: {n} plants over {plant_px} px; instanced differs on {off} px; \
                 to the device {placed_bytes} bytes placed, {instanced_bytes} as instances"
            );
            assert!(
                n > 100 && plant_px > 1000,
                "no meadow in the frame at {alt} m"
            );
            // Same arithmetic in f32 on both sides, to within the order of its roundings: a
            // vertex moves by parts in 10⁷ of the meadow's width, an edge by ~10⁻⁴ px, so
            // about one edge pixel in 10⁴ may fall the other way. One in 10³ of the pixels
            // the plants cover is ten times that.
            assert!(
                off * 1000 <= plant_px,
                "at {alt} m the instances differ from the placed mesh on {off} of {plant_px} px"
            );
            // A matrix a plant (64 bytes), not a mesh a plant — and each kind's mesh once,
            // the first time.
            if i > 0 {
                assert_eq!(instanced_bytes, n * 64, "at {alt} m");
            }
            assert!(instanced_bytes * 10 < placed_bytes);
        }
    }

    /// ★ **The mesh, as a number, at five altitudes over Kamchatka with its tiles landed** — printed,
    /// not asserted: the instrument for "this change to how the mesh is computed did not change the
    /// mesh" (docs/46 row 99). Run it before and after and compare the lines.
    #[test]
    #[ignore = "needs a GPU adapter and network (terrarium tiles); prints mesh digests"]
    fn the_mesh_as_a_number_at_five_altitudes() {
        let (lat, lon) = (54.34, 158.23);
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        for alt in [2.0e6, 60_000.0, 20_000.0, 7_000.0, 300.0] {
            let (json, lm, ev, lc) = shipped_earth();
            let mut terra =
                pollster::block_on(app::Terra::headless(320, 200)).expect("headless Terra");
            terra
                .load_world(
                    &json,
                    &lm.data,
                    lm.w as u32,
                    lm.h as u32,
                    &ev.data,
                    ev.w as u32,
                    ev.h as u32,
                    &lc.data,
                    lc.w as u32,
                    lc.h as u32,
                )
                .expect("the shipped Earth loads");
            terra.set_alt_bounds(0.05, 8.0e10);
            terra.set_epoch_sun_over_lon(lon);
            terra.set_draw_flora(false);
            terra.place_camera(lat, lon, alt, 0.0, -1.5);
            land_the_tiles(&mut terra, &cache);
            let (n, h) = terra.segment_mesh_digest();
            assert!(n > 0, "no mesh at {alt} m");
            println!("mesh digest @ {alt:>9.0} m: {n} vertices, {h:016x}");
        }
    }

    /// ★★ **A MESH BUILT ACROSS FRAMES IS THE MESH BUILT IN ONE, AND NO FRAME PAYS FOR IT WHOLE**
    /// (docs/46 row 99). Two engines over Kamchatka with their tiles landed are moved from 20 km to
    /// 3 km: one builds the new mesh in the frame that asks, the other with a 2 ms budget. The
    /// second takes many frames, shows the old mesh meanwhile, and ends bit for bit where the first
    /// did. And a surface that changes mid-fill (`invalidate`) leaves the mesh owed, not wrong.
    #[test]
    #[ignore = "needs a GPU adapter and network (terrarium tiles)"]
    fn a_mesh_built_across_frames_is_the_mesh_built_in_one() {
        let (lat, lon) = (54.34, 158.23);
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        let open = || {
            let (json, lm, ev, lc) = shipped_earth();
            let mut terra =
                pollster::block_on(app::Terra::headless(320, 200)).expect("headless Terra");
            terra
                .load_world(
                    &json,
                    &lm.data,
                    lm.w as u32,
                    lm.h as u32,
                    &ev.data,
                    ev.w as u32,
                    ev.h as u32,
                    &lc.data,
                    lc.w as u32,
                    lc.h as u32,
                )
                .expect("the shipped Earth loads");
            terra.set_alt_bounds(0.05, 8.0e10);
            terra.set_epoch_sun_over_lon(lon);
            terra.set_draw_flora(false);
            terra.place_camera(lat, lon, 3_000.0, 0.0, -1.5);
            land_the_tiles(&mut terra, &cache);
            // Back up, so the move down asks for a finer mesh over ground already held.
            terra.place_camera(lat, lon, 20_000.0, 0.0, -1.5);
            for _ in 0..3 {
                terra.render().expect("a frame");
            }
            assert!(!terra.mesh_pending());
            terra
        };
        let mut whole = open();
        let mut sliced = open();
        let before = sliced.segment_mesh_digest();
        assert_eq!(whole.segment_mesh_digest(), before, "the twins start apart");

        whole.place_camera(lat, lon, 3_000.0, 0.0, -1.5);
        whole.render().expect("a frame");
        assert!(!whole.mesh_pending(), "with no budget the mesh is whole");
        let want = whole.segment_mesh_digest();
        assert_ne!(want, before, "the move did not ask for a new mesh");

        sliced.set_mesh_slice_ms(2.0);
        sliced.place_camera(lat, lon, 3_000.0, 0.0, -1.5);
        let (mut frames, mut worst_ms) = (0usize, 0.0f64);
        loop {
            let t0 = std::time::Instant::now();
            sliced.render().expect("a frame");
            worst_ms = worst_ms.max(t0.elapsed().as_secs_f64() * 1e3);
            frames += 1;
            if !sliced.mesh_pending() {
                break;
            }
            assert_eq!(
                sliced.segment_mesh_digest(),
                before,
                "frame {frames}: a part-built mesh was drawn"
            );
            assert!(frames < 5_000, "the mesh never arrives");
        }
        println!(
            "mesh across frames @ 20 km → 3 km over Kamchatka: {frames} frames at a 2 ms budget, \
             worst frame {worst_ms:.1} ms"
        );
        assert!(frames >= 4, "the mesh was not spread: {frames} frame(s)");
        assert_eq!(
            sliced.segment_mesh_digest(),
            want,
            "the sliced mesh is not the whole one"
        );

        // The surface changes while a fill is in flight: what arrives is drawn, and built again.
        sliced.place_camera(lat, lon, 400.0, 0.0, -1.5);
        sliced.render().expect("a frame");
        assert!(sliced.mesh_pending());
        sliced.invalidate_mesh_for_test();
        let mut frames = 0usize;
        while sliced.mesh_pending() {
            sliced.render().expect("a frame");
            frames += 1;
            assert!(frames < 10_000, "the mesh never settles after a change");
        }
        whole.place_camera(lat, lon, 400.0, 0.0, -1.5);
        whole.render().expect("a frame");
        assert_eq!(
            sliced.segment_mesh_digest(),
            whole.segment_mesh_digest(),
            "after a change mid-fill the mesh settles on the whole one"
        );
    }

    /// Land every tile the view asks for, the way a browser that has finished loading has: render,
    /// ask, fetch, and again until nothing is wanted. Bounded, because a tile the set does not have is
    /// wanted forever. Returns `(rounds, tiles landed)`.
    fn land_the_tiles(terra: &mut app::Terra, cache: &str) -> (usize, usize) {
        let (rounds, landed) = land_the_tiles_unfinished(terra, cache);
        // A browser that has finished loading has also finished the appearance patch its tiles
        // feed (a slice per frame, docs/46 row 95); a gate reads the complete patch.
        terra.finish_appearance();
        (rounds, landed)
    }

    /// [`land_the_tiles`] without finishing the appearance patch — for the gate that watches the
    /// patch arrive in slices.
    /// **A window's finest texel is no coarser than the data.** When it is, the window is at
    /// its texel ceiling (`Window::covering` coarsens a window rather than cropping it), and
    /// how far over is printed before the gate fails.
    fn assert_reaches_the_data(pw: u32, ph: u32, texel_m: f64, px_m: f64) {
        if texel_m > px_m * 1.0001 {
            println!(
                "the finest texel is {texel_m:.1} m north-south against a {px_m:.1} m tile \
                 pixel; twice as fine would be {} texels, the ceiling is {}",
                4 * pw as usize * ph as usize,
                app::APPEARANCE_PATCH_TEXELS
            );
        }
        assert!(
            texel_m <= px_m * 1.0001,
            "the finest texel ({texel_m:.1} m) is coarser than the data ({px_m:.1} m)"
        );
    }

    fn land_the_tiles_unfinished(terra: &mut app::Terra, cache: &str) -> (usize, usize) {
        let mut landed = 0usize;
        for round in 0..6 {
            for _ in 0..2 {
                terra.render().expect("a frame");
            }
            let want = tiles_wanted_of(terra);
            if want.is_empty() {
                return (round, landed);
            }
            for (z, x, y) in want {
                match fetch_terrarium_tile(cache, z, x, y) {
                    Some((data, px)) => {
                        terra.add_tile(z, x, y, &data, px);
                        landed += 1;
                    }
                    // The host's answer for a tile the provider does not have: one void pixel,
                    // so the engine stops waiting for it (docs/46 row 98).
                    None => terra.add_tile(z, x, y, &[0, 0, 0], 1),
                }
            }
        }
        (6, landed)
    }

    /// ★★★ **A DESCENT, PHOTOGRAPHED, WITH THE PLANTS MEASURED AT EVERY RUNG** (docs/46 row 90).
    ///
    /// Robin, 2026-10-24, from the live site: *"The entire system is expected to change scale not in
    /// abrupt tiers, but in response to nearness and ability to render and perceive detail. If you take
    /// a series of screenshots from 100 KM and continue to take them as you approach … you'll see what
    /// I'm complaining about. Particularly Alt 7.0 km lat 54.34 degrees, lon 158.23 you'll see a weird
    /// circular pattern with pink (?!), if you are looking directly at Earth you will see a circle of
    /// dots (the trees as seen from space)."*
    ///
    /// This is that series, taken natively, and at every rung the frame with the plants drawn is set
    /// against the identical frame without them (`set_draw_flora`, the negative control), so what the
    /// plants did to the picture is MEASURED rather than judged: how many pixels they changed, how far
    /// from their centre those pixels reach (the disc), how hard the disc's edge is (a radial profile
    /// of the changed share, in bands), how many pixels each plant got, and what colour the changed
    /// pixels are against the same pixels bare and against the ground just outside the disc. The
    /// tiles the browser would have streamed are landed first, so the ground is the ground she saw.
    ///
    /// The frames are written beside the numbers because this is the series she asked for.
    /// `LADDER_LAT` / `LADDER_LON` (default her pose), `LADDER_PITCH` (default −1.5 rad, straight
    /// down), `LADDER_OUT` (default `/tmp/descent-ladder` — NOT under `/tmp/rigshot`, which is the
    /// gallery's publish source), `TILE_CACHE`. Needs a GPU and the network. `#[ignore]`.
    #[test]
    #[ignore]
    fn a_descent_is_photographed_and_the_plants_are_measured() {
        use std::io::BufWriter;
        let env_f = |k: &str, d: f64| {
            std::env::var(k)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(d)
        };
        let lat = env_f("LADDER_LAT", 54.34);
        let lon = env_f("LADDER_LON", 158.23);
        let pitch = env_f("LADDER_PITCH", -1.5);
        let out = std::env::var("LADDER_OUT").unwrap_or_else(|_| "/tmp/descent-ladder".into());
        std::fs::create_dir_all(&out).expect("frame directory");
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        const W: u32 = 1024;
        const H: u32 = 768;

        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(W, H)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(lon); // local noon, today — the season the browser shows
        let fov = crate::terra::fly_camera::DEFAULT_FOV_Y;
        let fidelity = crate::render::Fidelity::of_view(fov, H as f64, 1200);
        println!(
            "ladder @ {lat}N {lon}E, pitch {pitch} rad, {W}x{H}: ground {} · autumn {:.3} · sun {:.1}° \
             · one pixel {:.2e} rad",
            terra.surface_material_at(lat, lon),
            terra.senescence_at(lat),
            terra.sun_elevation_deg(lat, lon),
            fidelity.angular_resolution
        );
        println!(
            "{:>9} {:>5} {:>6} {:>8} {:>8} {:>8} {:>7} {:>7} {:>7}  plants rgb | same px bare | ring \
             outside | pink% green% | changed share by radial band (8 bands to 1.25·r95) | rmax",
            "alt_m", "tiles", "plants", "far_m", "cap_m", "changed", "r95_px", "r95_m", "px/pl"
        );
        let alts = [
            100e3, 50e3, 20e3, 10e3, 7e3, 5e3, 2e3, 1e3, 500.0, 200.0, 100.0, 50.0, 20.0, 5.0,
        ];
        let half = (fov * 0.5).tan();
        let mut written = 0usize;
        for alt in alts {
            terra.place_camera(lat, lon, alt, 0.0, pitch);
            let (_, tiles) = land_the_tiles(&mut terra, &cache);
            terra.set_draw_flora(true);
            for _ in 0..3 {
                terra.render().expect("a frame");
            }
            let with = terra.frame_pixels().expect("a frame is readable");
            let (n, far_m, cap_m) = (
                terra.flora_count(),
                terra.flora_far_m(),
                terra.flora_cap_m(),
            );
            terra.set_draw_flora(false);
            for _ in 0..2 {
                terra.render().expect("a control frame");
            }
            let without = terra.frame_pixels().expect("the control frame is readable");

            // What the plants changed, pixel by pixel.
            let mut mask = vec![false; (W * H) as usize];
            let mut changed: Vec<(u32, u32)> = Vec::new();
            let (mut rgb_with, mut rgb_bare) = ([0.0f64; 3], [0.0f64; 3]);
            let (mut pink, mut green) = (0usize, 0usize);
            for y in 0..H {
                for x in 0..W {
                    let i = ((y * W + x) * 4) as usize;
                    let diff = (0..3)
                        .map(|c| (with[i + c] as i32 - without[i + c] as i32).abs())
                        .max()
                        .unwrap_or(0);
                    if diff <= 8 {
                        continue;
                    }
                    mask[(y * W + x) as usize] = true;
                    changed.push((x, y));
                    for c in 0..3 {
                        rgb_with[c] += with[i + c] as f64;
                        rgb_bare[c] += without[i + c] as f64;
                    }
                    let (r, g, b) = (with[i] as i32, with[i + 1] as i32, with[i + 2] as i32);
                    if r > g && b > g {
                        pink += 1; // red and blue both above green: the magenta family
                    } else if g >= r && g >= b {
                        green += 1;
                    }
                }
            }
            let m = changed.len().max(1) as f64;
            let (cx, cy) = changed.iter().fold((0.0f64, 0.0f64), |a, &(x, y)| {
                (a.0 + x as f64, a.1 + y as f64)
            });
            let (cx, cy) = (cx / m, cy / m);
            let r_of = |x: u32, y: u32| ((x as f64 - cx).powi(2) + (y as f64 - cy).powi(2)).sqrt();
            let mut radii: Vec<f64> = changed.iter().map(|&(x, y)| r_of(x, y)).collect();
            radii.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let r95 = radii
                .get(((radii.len() as f64) * 0.95) as usize)
                .copied()
                .unwrap_or(0.0);
            let rmax = radii.last().copied().unwrap_or(0.0);
            // Ground per pixel at the nadir: the frame's vertical extent on the ground over its rows.
            // Only meaningful looking straight down; printed as such.
            let m_per_px = 2.0 * alt * half / H as f64;
            // The edge: the changed share in eight bands out to 1.25·r95, plus the band beyond.
            let bands = 8usize;
            let band_w = (r95 * 1.25 / bands as f64).max(1.0);
            let (mut hit, mut tot) = (vec![0usize; bands + 1], vec![0usize; bands + 1]);
            let (mut ring, mut nring) = ([0.0f64; 3], 0usize);
            for y in 0..H {
                for x in 0..W {
                    let r = r_of(x, y);
                    let b = (r / band_w) as usize;
                    if b <= bands {
                        tot[b] += 1;
                        if mask[(y * W + x) as usize] {
                            hit[b] += 1;
                        }
                    }
                    if r > r95 && r < 1.5 * r95 && !mask[(y * W + x) as usize] {
                        let i = ((y * W + x) * 4) as usize;
                        for c in 0..3 {
                            ring[c] += with[i + c] as f64;
                        }
                        nring += 1;
                    }
                }
            }
            let profile: Vec<String> = (0..=bands)
                .map(|b| format!("{:.0}", 100.0 * hit[b] as f64 / tot[b].max(1) as f64))
                .collect();
            let nr = nring.max(1) as f64;
            let px_per_plant = if n > 0 {
                changed.len() as f64 / n as f64
            } else {
                0.0
            };
            println!(
                "{alt:>9.0} {tiles:>5} {n:>6} {far_m:>8.0} {cap_m:>8.0} {:>8} {r95:>7.1} {:>7.0} \
                 {px_per_plant:>7.2}  {:.0} {:.0} {:.0} | {:.0} {:.0} {:.0} | {:.0} {:.0} {:.0} | \
                 {:.0}% {:.0}% | [{}] | {rmax:.0}",
                changed.len(),
                r95 * m_per_px,
                rgb_with[0] / m,
                rgb_with[1] / m,
                rgb_with[2] / m,
                rgb_bare[0] / m,
                rgb_bare[1] / m,
                rgb_bare[2] / m,
                ring[0] / nr,
                ring[1] / nr,
                ring[2] / nr,
                100.0 * pink as f64 / m,
                100.0 * green as f64 / m,
                profile.join(" "),
            );
            for (tag, px) in [("", &with), ("-noflora", &without)] {
                let path = format!("{out}/ladder-{alt:07.0}m{tag}.png");
                let file = std::fs::File::create(&path).expect("frame file");
                let mut enc = png::Encoder::new(BufWriter::new(file), W, H);
                enc.set_color(png::ColorType::Rgba);
                enc.set_depth(png::BitDepth::Eight);
                enc.write_header()
                    .expect("png header")
                    .write_image_data(px)
                    .expect("png data");
                written += 1;
            }
        }
        println!("ladder: {written} frames -> {out}/ladder-<alt>m[-noflora].png");
        assert_eq!(
            written,
            2 * alts.len(),
            "every rung is photographed twice, with and without the plants"
        );
    }

    /// **A shore, approached from the land** — Robin's route, 2026-11-02: *"Start in a coastal
    /// area, watch as we navigate toward water"*, after *"it appears water rises above terrain in
    /// places, which of course physics forbids."* Starts at the Ireland gun site (the `yarr` page's
    /// shore), looks seaward along the gun's bearing, and moves out over the bay at the eye's own
    /// height; photographs each pose and reads the drawn triangles for the sea standing above the
    /// land beside it. A transect of every datum along the same line is printed first, so the
    /// picture can be read against the numbers that made it. Env: `SHORE_LAT/LON/BEARING/OUT`,
    /// `TILE_CACHE`.
    ///
    /// **The gate** (docs/46 row 93): at every pose, no edge of the drawn segment joins a water
    /// vertex to a land vertex that is LOWER than it — the sea never stands above the shore. Measured
    /// before the fix at the Ireland gun site: 189 such edges from 50 m (3.20 m), 256 from 500 m
    /// (22.6 m), 452 from 5 km (82.9 m); at Black Head 62 from 3 m (0.97 m). After: 0 at every pose.
    /// And the model's two answers at the first point: the surface the eye meets, and the measured
    /// ground beneath it — where a tile measures a sea floor, the ground is below the datum and the
    /// surface is the water at its level (the gun site: −20 m under, 0 m surface; it used to be a
    /// grass plain at exactly 0).
    #[test]
    #[ignore]
    fn the_shore_is_approached_and_the_sea_is_measured() {
        use std::io::BufWriter;
        let env_f = |k: &str, d: f64| {
            std::env::var(k)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(d)
        };
        let lat = env_f("SHORE_LAT", 53.10);
        let lon = env_f("SHORE_LON", -9.45);
        let bearing = env_f("SHORE_BEARING", 200.0);
        let out = std::env::var("SHORE_OUT").unwrap_or_else(|_| "/tmp/shore-ladder".into());
        std::fs::create_dir_all(&out).expect("frame directory");
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        const W: u32 = 1024;
        const H: u32 = 768;
        let r_earth = 6_371_000.0f64;
        let along = |d_m: f64| -> (f64, f64) {
            let b = bearing.to_radians();
            (
                lat + (d_m * b.cos() / r_earth).to_degrees(),
                lon + (d_m * b.sin() / (r_earth * lat.to_radians().cos())).to_degrees(),
            )
        };

        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(W, H)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(lon);
        println!(
            "shore @ {lat}N {lon}E, bearing {bearing}°, {W}x{H}: ground {} · sun {:.1}°",
            terra.surface_material_at(lat, lon),
            terra.sun_elevation_deg(lat, lon),
        );

        // Poses: the gun's own (3 m, looking seaward, a touch down), then out over the water at the
        // same height; then the same shore from higher up, looking down the bearing.
        let poses: Vec<(f64, f64, f64)> = [0.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0]
            .iter()
            .map(|&d| (d, 3.0, -0.1))
            .chain([(0.0, 50.0, -0.6), (0.0, 500.0, -0.6), (0.0, 5000.0, -0.6)])
            .collect();
        let mut written = 0usize;
        let mut worst_step = 0.0f64;
        let mut worst_edges = 0usize;
        println!(
            "{:>7} {:>6} {:>5} | {:>6} {:>6} {:>8} {:>9} | {:>6} {:>8} {:>8} | {:>8} {:>8}  where (lat lon) · land diag [elev relief base cell slope mat]",
            "dist_m", "alt_m", "tiles", "land", "water", "below", "deepest_m", "shore", "sea>l", "step_m", "inl>l", "inl_m"
        );
        for (k, &(d, alt, pitch)) in poses.iter().enumerate() {
            let (la, lo) = along(d);
            terra.place_camera(la, lo, alt, bearing.to_radians(), pitch);
            let (_, tiles) = land_the_tiles(&mut terra, &cache);
            terra.set_draw_flora(true);
            for _ in 0..3 {
                terra.render().expect("a frame");
            }
            let px = terra.frame_pixels().expect("a frame is readable");
            let p = terra.segment_shore();
            let d6 = p.max_step_land_diag;
            println!(
                "{d:>7.0} {alt:>6.0} {tiles:>5} | {:>6} {:>6} {:>8} {:>9.2} | {:>6} {:>8} {:>8.2} | {:>8} {:>8.2}  ({:.4} {:.4}) · [{:.1} {:.2} {:.0} {:.0} {:.3} {:.0}]",
                p.land_verts,
                p.water_verts,
                p.land_below_sea,
                p.deepest_land_m,
                p.shore_edges,
                p.water_above_land,
                p.max_step_m,
                p.inland_above_land,
                p.inland_max_step_m,
                p.inland_max_step_at[0],
                p.inland_max_step_at[1],
                d6[0],
                d6[1],
                d6[2],
                d6[3],
                d6[4],
                d6[5],
            );
            worst_step = worst_step.max(p.max_step_m);
            worst_edges += p.water_above_land;
            if k == 0 {
                // What every datum says along the route, once the shore's tiles are in.
                println!(
                    "transect along {bearing}° from the gun, 500 m steps: {:>8} {:>9} {:>4} {:>9} {:>9} {:>5} {:>9} {:>9}",
                    "lat", "lon", "mask", "raster_m", "tile_m", "w", "surface_m", "ground_m"
                );
                let rows = terra.shore_transect(lat, lon, bearing, 500.0, 33);
                for r in &rows {
                    println!(
                        "    {:>8.4} {:>9.4} {:>4} {:>9.1} {:>9.1} {:>5.2} {:>9.2} {:>9.2}",
                        r[0],
                        r[1],
                        if r[2] > 0.5 { "land" } else { "sea" },
                        r[3],
                        r[4],
                        r[5],
                        r[6],
                        r[7]
                    );
                }
                // The water rests on the ground: wherever a datum measures the ground below the
                // local water level, the surface is the water at that level — never the ground
                // clamped up to it, and never the ground wearing a land class. (On land the surface
                // is the measured ground plus its generated relief, which may dip below the
                // measured value; the vertex-level gate below is what rules out water above land.)
                for r in &rows {
                    let (surface_m, ground_m) = (r[6], r[7]);
                    if ground_m < 0.0 {
                        assert!(
                            (surface_m - 0.0).abs() < 1e-9,
                            "at {:.4} {:.4} the ground is {ground_m:.2} m under sea level but the \
                             surface is {surface_m:.2} m, not the sea",
                            r[0],
                            r[1]
                        );
                    }
                }
            }
            let path = format!("{out}/shore-{d:05.0}m-alt{alt:04.0}m.png");
            let file = std::fs::File::create(&path).expect("frame file");
            let mut enc = png::Encoder::new(BufWriter::new(file), W, H);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header()
                .expect("png header")
                .write_image_data(&px)
                .expect("png data");
            written += 1;
        }
        println!("shore: {written} frames -> {out}/shore-<dist>m-alt<alt>m.png");
        assert_eq!(written, poses.len(), "every pose is photographed");
        assert_eq!(
            worst_edges, 0,
            "{worst_edges} edge(s) of the drawn ground join a water vertex to a land vertex below it \
             (worst step {worst_step:.2} m): the sea stands above the shore, which physics forbids \
             (docs/46 row 93)"
        );
    }

    /// ★★★ **ONE FOOTPRINT, ONE BASE — the ground's colour across a class boundary** (docs/46 row 90).
    ///
    /// Robin, 2026-10-24, from 7 km over Kamchatka: *"a weird circular pattern with pink (?!)"*. The
    /// pink was not the trees. With the plants switched off, 5.1% of the 7 km frame (40,237 pixels,
    /// mean R255 G215 B227) and 1.8% of the 20 km frame were pink, in wedges along one ring of the
    /// ground mesh. Each vertex carried its footprint's mixture colour as a RATIO against its own
    /// dominant material, and the fragment multiplied that ratio by the texture of the TRIANGLE's flat
    /// material. Where a foliage-dominant vertex met a sand-textured triangle, the mixture had been
    /// divided by foliage's albedo (blue 0.037) and was multiplied by sand's (blue 0.30): ×3.8 in
    /// blue, ×2.8 in red, ×1.7 in green. Red saturated, blue followed, green did not — pink. One
    /// footprint's colour, formed against one material and shown through another.
    ///
    /// The gate: at her pose, plants off, no pixel is in the magenta family (red ≥ 230 and blue ≥ 200
    /// with green at least 25 below red) and the frame's mean is the pale sand-led mixture the class
    /// says it is (R > G > B). Before the fix: 13,907 and 40,237 pixels. Needs a GPU and the network.
    /// `#[ignore]`.
    #[test]
    #[ignore]
    fn the_ground_wears_one_colour_across_a_class_boundary() {
        const W: u32 = 1024;
        const H: u32 = 768;
        let (lat, lon) = (54.34f64, 158.23f64);
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(W, H)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(lon);
        terra.set_draw_flora(false);
        for alt in [20_000.0f64, 7_000.0] {
            terra.place_camera(lat, lon, alt, 0.0, -1.5);
            land_the_tiles(&mut terra, &cache);
            for _ in 0..3 {
                terra.render().expect("a frame");
            }
            let px = terra.frame_pixels().expect("a frame is readable");
            let (mut pink, mut black) = (0usize, 0usize);
            let mut sum = [0u64; 3];
            for p in px.chunks_exact(4) {
                let (r, g, b) = (p[0] as i32, p[1] as i32, p[2] as i32);
                if r >= 230 && b >= 200 && g <= r - 25 {
                    pink += 1;
                }
                if r + g + b < 30 {
                    black += 1;
                }
                sum[0] += r as u64;
                sum[1] += g as u64;
                sum[2] += b as u64;
            }
            let n = (W * H) as f64;
            let mean = [sum[0] as f64 / n, sum[1] as f64 / n, sum[2] as f64 / n];
            println!(
                "boundary @ {alt:.0} m: {pink} magenta-family px ({:.2}%), mean R{:.0} G{:.0} B{:.0}, \
                 {black} black px",
                100.0 * pink as f64 / n,
                mean[0],
                mean[1],
                mean[2]
            );
            assert!(
                black < (W * H / 2) as usize,
                "the frame is mostly black — the night side or no ground, not a colour measurement"
            );
            assert!(
                mean[0] > mean[1] && mean[1] > mean[2],
                "the open shrubland's sand-led mixture reads R > G > B; got {mean:?}"
            );
            assert_eq!(
                pink, 0,
                "at {alt:.0} m, {pink} pixels are the magenta family — a footprint's colour formed \
                 against one material and shown through another's texture"
            );
        }
    }

    /// Mean absolute difference per channel between frame `a` and frame `b` slid `s` pixels to the
    /// right (a ground point at column `x` of `a` is read at column `x − s` of `b`), over the rows
    /// and columns both frames cover, clear of a margin. The one number the camera-move gate is about.
    fn mean_abs_diff_slid(a: &[u8], b: &[u8], w: u32, h: u32, s: i32) -> f64 {
        let (mut sum, mut n) = (0u64, 0u64);
        let (mx, my) = (80i32, 40i32);
        for y in my..(h as i32 - my) {
            for x in mx..(w as i32 - mx) {
                let xb = x - s;
                if xb < 0 || xb >= w as i32 {
                    continue;
                }
                let ia = ((y * w as i32 + x) * 4) as usize;
                let ib = ((y * w as i32 + xb) * 4) as usize;
                for c in 0..3 {
                    sum += (a[ia + c] as i32 - b[ib + c] as i32).unsigned_abs() as u64;
                }
                n += 3;
            }
        }
        sum as f64 / n.max(1) as f64
    }

    /// ★★★ **THE PICTURE DOES NOT MOVE WHEN THE CAMERA DOES** (docs/73 §4; docs/46 row 91).
    ///
    /// Robin's descent had a fan in it: the ground's colour was integrated per VERTEX of a polar mesh
    /// centred on the look point, so the pattern of wedges and rings belonged to the mesh and
    /// travelled with the camera — which docs/47 names as the fudge seam, a change of representation
    /// that moves the world. This is the gate for that. Photograph the ground straight down; move the
    /// eye due east by a known number of pixels' worth of ground; force the mesh to re-centre (a small
    /// move alone would not — the view cache keeps the mesh until the view has drifted a good fraction
    /// of its extent, which is exactly how a mesh-locked picture hides); photograph again; slide the
    /// second frame back by the move. World-anchored content lines up to within a pixel. Anything
    /// locked to the mesh does not.
    ///
    /// The bound is the frame's OWN one-pixel difference — the mean change between the first frame
    /// and itself slid one pixel — so "lines up" means "nothing moved by more than a pixel", measured
    /// on the same picture rather than a tolerance anyone chose. The slide's sign is measured, not
    /// assumed: both directions are searched and the one that aligns is reported. Frames to
    /// `CAMERA_MOVE_OUT` (default `/tmp/camera-move`). Needs a GPU and the network for the tiles.
    /// `#[ignore]`.
    #[test]
    #[ignore]
    fn the_picture_does_not_move_when_the_camera_does() {
        the_picture_moved_with_the_mesh(7_000.0, false);
    }

    /// ★ **THE FAR FIELD IS NOT LIT BY THE MESH** (docs/73 §8 rule 3, docs/46 row 100 (f)). The
    /// same move from 30 km, where most of the frame lies past the detail window. There the
    /// mesh's normal lit the ground — the far field's texel is coarser than any mesh cell, so the
    /// mesh always counted as the finer statement — and the mesh is a fan centred under the eye:
    /// re-centring it changed the slid-back picture by 2.545/255 (5.8 in the outermost band)
    /// against 0.365 with the mesh kept, the rays Robin saw from 20–30 s of the descent. A level
    /// lit by its own slopes cannot move with the mesh, so here the WHOLE frame is held to the
    /// one-pixel bound the 7 km gate applies to its inner third. Measured after: 0.267 against
    /// 0.267, one pixel being 0.179.
    #[test]
    #[ignore]
    fn the_far_field_does_not_move_when_the_mesh_does() {
        the_picture_moved_with_the_mesh(30_000.0, true);
    }

    /// Answer a headless scene's `data_wanted` the way the host does, from a folder written by
    /// `tools/body-heights`, until it asks for no more of the height field. The finer tile set
    /// is answered as not there (no network here). Returns how many height tiles it took.
    /// One answer to everything the scene wants now: `(height tiles taken, height items asked)`.
    fn feed_body_heights_once(terra: &mut app::Terra, dir: &str) -> (usize, usize) {
        let mut fed = 0;
        let wanted: Vec<serde_json::Value> =
            serde_json::from_str(&terra.data_wanted()).expect("a list of items");
        let mut heights = 0;
        for item in wanted {
            let (id, url, kind) = (
                item["id"].as_str().expect("an id"),
                item["url"].as_str().expect("a url"),
                item["as"].as_str().expect("a decoding"),
            );
            let Some(at) = url.find("/height/").filter(|_| id.starts_with("height/")) else {
                terra.add_data(id, &[], 0);
                continue;
            };
            heights += 1;
            let path = format!("{dir}{}", &url[at + "/height".len()..]);
            if kind == "bytes" {
                let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
                terra.add_data(id, &bytes, 0);
                continue;
            }
            let file = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let mut reader = png::Decoder::new(std::io::BufReader::new(file))
                .read_info()
                .expect("a PNG");
            let mut buf = vec![0; reader.output_buffer_size()];
            let info = reader.next_frame(&mut buf).expect("a decoded tile");
            buf.truncate(info.buffer_size());
            terra.add_data(id, &buf, info.width);
            fed += 1;
        }
        (fed, heights)
    }

    /// As [`feed_body_heights`], and the body's cover from a folder written by
    /// `tools/body-cover` too, until the scene asks for no more of either. Returns how many
    /// cover tiles it took.
    fn feed_body_data(terra: &mut app::Terra, heights_dir: &str, cover_dir: &str) -> usize {
        let mut fed = 0;
        loop {
            terra.render().expect("a frame");
            let wanted: Vec<serde_json::Value> =
                serde_json::from_str(&terra.data_wanted()).expect("a list of items");
            let mut asked = 0;
            for item in wanted {
                let (id, url, kind) = (
                    item["id"].as_str().expect("an id"),
                    item["url"].as_str().expect("a url"),
                    item["as"].as_str().expect("a decoding"),
                );
                let path = match (
                    id.split('/').next(),
                    url.find("/height/"),
                    url.find("/cover/"),
                ) {
                    (Some("height"), Some(at), _) => {
                        format!("{heights_dir}{}", &url[at + "/height".len()..])
                    }
                    (Some("cover"), _, Some(at)) => {
                        format!("{cover_dir}{}", &url[at + "/cover".len()..])
                    }
                    _ => {
                        terra.add_data(id, &[], 0);
                        continue;
                    }
                };
                asked += 1;
                if kind == "bytes" {
                    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
                    terra.add_data(id, &bytes, 0);
                    continue;
                }
                let file = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
                let mut reader = png::Decoder::new(std::io::BufReader::new(file))
                    .read_info()
                    .expect("a PNG");
                let mut buf = vec![0; reader.output_buffer_size()];
                let info = reader.next_frame(&mut buf).expect("a decoded tile");
                buf.truncate(info.buffer_size());
                terra.add_data(id, &buf, info.width);
                fed += usize::from(id.starts_with("cover/"));
            }
            if asked == 0 {
                break;
            }
        }
        for _ in 0..40 {
            terra.render().expect("a frame");
        }
        fed
    }

    /// ★★ **THE GROUND TAKES ITS COLOUR FROM ITS MEASURED COVER, AT EVERY DISTANCE** (docs/46
    /// row 111, docs/73 §8.8). Earth's cover pyramid as `tools/body-cover` wrote it, fed the
    /// way the host feeds it, beside a second scene fed the heights alone. What is expected
    /// is worked out here from a tile's own bytes: at a texel's centre the cover is that
    /// texel's, so the colour is each channel's share of the texel times the colour of the
    /// mixture the body says the channel is, and the rest of the texel as the scene without
    /// cover colours it. What must hold:
    ///
    /// - from 20,000 km the view asks for the whole level and nothing finer, and the ground
    ///   over the far field's own footprint is that colour at a texel of the whole level on
    ///   the Tibetan plateau, and it is not the class map's colour there (by 0.02, five
    ///   codes of an eight-bit colour, or the test shows nothing);
    /// - where the survey maps nothing (80 S) the colour is the other scene's;
    /// - from 100 km over the same place finer levels are asked for, and the ground as finely
    ///   as it is known is that colour by the finest level's texel, while over the far field's
    ///   footprint it is still the whole level's texel.
    ///
    /// The bound is f32 rounding over the sum: 64 ulps of 1.
    ///
    /// Needs a GPU and the tiles: `BODY_HEIGHTS_DIR`, `BODY_COVER_DIR` (default the server's
    /// folders). `#[ignore]`.
    #[test]
    #[ignore]
    fn the_ground_takes_its_colour_from_its_measured_cover() {
        let heights = std::env::var("BODY_HEIGHTS_DIR")
            .unwrap_or_else(|_| "/var/www/integrity/bodies/earth/height".into());
        let cover = std::env::var("BODY_COVER_DIR")
            .unwrap_or_else(|_| "/var/www/integrity/bodies/earth/cover".into());
        let (json, lm, ev, lc) = shipped_earth();
        const EPOCH: f64 = 1_750_000_000.0;
        let scene = || {
            let mut terra =
                pollster::block_on(app::Terra::headless(1024, 768)).expect("headless Terra");
            terra
                .load_world(
                    &json,
                    &lm.data,
                    lm.w as u32,
                    lm.h as u32,
                    &ev.data,
                    ev.w as u32,
                    ev.h as u32,
                    &lc.data,
                    lc.w as u32,
                    lc.h as u32,
                )
                .expect("the shipped Earth loads");
            terra.set_alt_bounds(0.05, 8.0e10);
            terra.set_draw_flora(false);
            terra.set_epoch(EPOCH);
            terra
        };
        let (mut terra, mut plain) = (scene(), scene());
        let mats = materials::load();
        let surface = crate::planet::body("earth")
            .surface
            .expect("Earth's surface");
        let manifest = crate::terra::cover::Manifest::parse(
            &std::fs::read_to_string(format!("{cover}/manifest.json")).expect("the manifest"),
        )
        .expect("a cover manifest");
        // The texel of a level that holds a place: its centre, and what the cover laid over
        // `before` is there, from the tile's bytes.
        let span = crate::terra::heights::TILE_SPAN as usize;
        let tile = crate::terra::heights::TILE as usize;
        let texel_of = |level: i32, lat: f64, lon: f64| {
            let g = manifest
                .levels
                .iter()
                .find(|l| l.info.level == level)
                .expect("the level")
                .info
                .grid;
            let x = ((lon - g.west_deg) / 360.0 * g.w as f64).floor() as usize;
            let y = ((90.0 - lat) / 180.0 * g.h as f64).floor() as usize;
            let centre = (
                90.0 - (y as f64 + 0.5) * 180.0 / g.h as f64,
                g.west_deg + (x as f64 + 0.5) * 360.0 / g.w as f64,
            );
            let path = format!("{cover}/{level}/{}/{}.png", y / tile, x / tile);
            let file = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let mut reader = png::Decoder::new(std::io::BufReader::new(file))
                .read_info()
                .expect("a PNG");
            let mut buf = vec![0; reader.output_buffer_size()];
            reader.next_frame(&mut buf).expect("a decoded tile");
            let at = (y % tile + 1) * span + x % tile;
            let codes: Vec<f32> = (0..=manifest.channels.len())
                .map(|p| f32::from(buf[p * span * span + at]) / 255.0)
                .collect();
            (centre, codes)
        };
        let laid = |codes: &[f32], lat: f64, before: [f32; 3]| {
            let turned = crate::solar::senescence_fraction(lat, EPOCH);
            let (mut acc, mut total) = ([0.0f32; 3], 0.0f32);
            for (c, name) in manifest.channels.iter().enumerate() {
                let Some(mix) = surface.cover.get(name) else {
                    continue;
                };
                let mix: Vec<(usize, f32)> = mix
                    .iter()
                    .map(|(id, f)| (materials::index_of(&mats, id), *f))
                    .collect();
                let col = materials::aggregate_albedo_turned(&mix, &mats, turned);
                let area = codes[0] * codes[1 + c];
                total += area;
                for k in 0..3 {
                    acc[k] += area * col[k];
                }
            }
            let scale = if total > 1.0 { 1.0 / total } else { 1.0 };
            [0, 1, 2].map(|k| acc[k] * scale + (1.0 - total * scale) * before[k])
        };
        let colour = |t: &app::Terra, (la, lo): (f64, f64), over: Option<f64>| {
            let c = t.ground_colour_at(la, lo, over);
            assert_eq!(c[3], 0.0, "{la}, {lo} is land");
            [c[0], c[1], c[2]]
        };
        let bound = 64.0 * f32::EPSILON;
        let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() <= bound);
        let apart = |a: [f32; 3], b: [f32; 3]| (0..3).any(|k| (a[k] - b[k]).abs() > 0.02);
        let (plateau, south) = ((33.0, 88.0), (-80.0, 0.0));
        let pitch = -std::f64::consts::FRAC_PI_2;
        let far = std::f64::consts::PI * 6_371_000.0 / lc.h as f64;
        let whole_level = manifest.levels.last().expect("a level").info.level;

        // From 20,000 km.
        for t in [&mut terra, &mut plain] {
            t.place_camera(plateau.0, plateau.1, 20_000_000.0, 0.0, pitch);
        }
        feed_body_heights(&mut plain, &heights);
        let whole = feed_body_data(&mut terra, &heights, &cover);
        assert_eq!(whole, terra.cover_tile_count());
        assert!(
            (1..=32).contains(&whole),
            "the whole level and nothing finer from 20,000 km: {whole} tiles"
        );
        let (centre, codes) = texel_of(whole_level, plateau.0, plateau.1);
        let before = colour(&plain, centre, Some(far));
        let want = laid(&codes, centre.0, before);
        let got = colour(&terra, centre, Some(far));
        println!("far: without cover {before:?}, by the tile {want:?}, the scene {got:?}");
        assert!(
            apart(before, want),
            "the cover says what the class map said: the test shows nothing"
        );
        assert!(near(got, want), "{got:?} is not the tile's {want:?}");
        assert_eq!(
            colour(&terra, south, Some(far)),
            colour(&plain, south, Some(far)),
            "unmapped ground keeps its colour"
        );

        // From 100 km.
        for t in [&mut terra, &mut plain] {
            t.place_camera(plateau.0, plateau.1, 100_000.0, 0.0, pitch);
        }
        feed_body_heights(&mut plain, &heights);
        let finer = feed_body_data(&mut terra, &heights, &cover);
        assert!(finer > 0, "finer cover is asked for from 100 km");
        let finest = manifest.levels[0].info.level;
        let (centre, codes) = texel_of(finest, plateau.0, plateau.1);
        let before = colour(&plain, centre, None);
        let want = laid(&codes, centre.0, before);
        let got = colour(&terra, centre, None);
        println!("near: without cover {before:?}, by the tile {want:?}, the scene {got:?}");
        assert!(apart(before, want));
        assert!(near(got, want), "{got:?} is not the tile's {want:?}");
        // ...and over the far field's footprint it is still the whole level's texel, with
        // finer levels held at the same place.
        let (centre, codes) = texel_of(whole_level, plateau.0, plateau.1);
        let before = colour(&plain, centre, Some(far));
        let want = laid(&codes, centre.0, before);
        let got = colour(&terra, centre, Some(far));
        let fine = colour(&terra, centre, None);
        println!("near, over the far footprint: by the tile {want:?}, the scene {got:?}; as finely as known {fine:?}");
        assert!(near(got, want), "{got:?} is not the whole level's {want:?}");
    }

    fn feed_body_heights(terra: &mut app::Terra, dir: &str) -> usize {
        let mut fed = 0;
        loop {
            terra.render().expect("a frame");
            let (took, heights) = feed_body_heights_once(terra, dir);
            fed += took;
            if heights == 0 {
                break;
            }
        }
        // Past the settle count, so the picture has caught up.
        for _ in 0..40 {
            terra.render().expect("a frame");
        }
        fed
    }

    /// ★★ **A DESCENT THAT NEVER STOPS STILL ENDS WITH BUILT GROUND UNDER THE EYE** (docs/46 row
    /// 104). The rule: work done on a window is never thrown away because the camera moved. A
    /// window being made ready was begun again whenever the wanted window changed, and the
    /// window drawn took no work meanwhile; when making one ready took more frames than the
    /// camera allowed between two windows, nothing was ever built, for as long as the camera
    /// kept moving (seen in the browser: Earth's whole descent with the window never built).
    ///
    /// The Moon, 3,000 km to 2 km in 1,200 frames without a pause, on a slice short enough
    /// that making a window ready takes longer than an octave of the descent. Texels must be
    /// built all the way down, and the window drawn at the end must have built ground in it.
    /// Needs a GPU and the tiles. `#[ignore]`.
    #[test]
    #[ignore]
    fn a_descent_that_never_stops_still_builds_the_ground() {
        let dir = std::env::var("MOON_HEIGHTS_DIR")
            .unwrap_or_else(|_| "/var/www/integrity/bodies/moon/height".into());
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let json = std::fs::read_to_string(root.join("web/public/worlds/moon/world.json"))
            .expect("the shipped Moon world");
        let mut terra =
            pollster::block_on(app::Terra::headless(1024, 768)).expect("headless Terra");
        terra
            .load_world(&json, &[], 0, 0, &[], 0, 0, &[], 0, 0)
            .expect("a body with no rasters loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        let (lat, lon) = (-43.3, -11.4);
        terra.set_epoch_sun_over_lon(lon + 60.0);
        terra.place_camera(lat, lon, 3.0e6, 0.0, -1.5);
        feed_body_heights(&mut terra, &dir);
        let slice_ms: f64 = std::env::var("DESCENT_SLICE_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.25);
        terra.set_appearance_slice_ms(slice_ms);
        const FRAMES: usize = 1200;
        let (top, bottom) = (3.0e6f64, 2.0e3f64);
        let mut built = [0usize; 4];
        let mut windows = 0;
        let mut last_shape = None;
        let mut worst_ms = 0.0f64;
        for f in 0..FRAMES {
            let alt = top * (bottom / top).powf(f as f64 / (FRAMES - 1) as f64);
            terra.place_camera(lat, lon, alt, 0.0, -1.5);
            terra.render().expect("a frame");
            feed_body_heights_once(&mut terra, &dir);
            let (ms, texels) = terra.appearance_last_slice();
            built[f * 4 / FRAMES] += texels;
            worst_ms = worst_ms.max(ms);
            let shape = terra.appearance_patch_shape();
            if shape != last_shape {
                windows += 1;
                last_shape = shape;
            }
        }
        println!(
            "slice {slice_ms} ms: texels built by quarter of the descent {built:?}; {windows} \
             window shapes; worst slice {worst_ms:.2} ms"
        );
        for (q, n) in built.iter().enumerate() {
            assert!(
                *n > 0,
                "nothing was built in quarter {q} of the descent: {built:?}"
            );
        }
    }

    /// ★★ **A BODY'S OWN HEIGHT FIELD IS THE GROUND BENEATH THE RINGS, STREAMED BY DISTANCE**
    /// (docs/46 row 101, docs/73 §8.3). Earth's pyramid, as `tools/body-heights` wrote it from
    /// GEBCO 2026, fed the way the host feeds it. What must hold:
    ///
    /// - from 20,000 km the view asks for the coarsest level and nothing else, and once that is
    ///   in the far field's level carries roughness beneath its texels, which the shipped
    ///   raster cannot state (it is one level);
    /// - from 200 km it asks for finer levels around the eye and not for the whole body;
    /// - the liquid's edge is where the ground crosses the liquid's level: at the Irish gun site
    ///   of the yarr scene the ground is above the sea and 2.5 km down the gun's bearing it is
    ///   below it, the measured heights being those of the 1.85 km level, to its encoding's step.
    ///
    /// Needs a GPU and the tiles: `BODY_HEIGHTS_DIR` (default the server's folder). `#[ignore]`.
    #[test]
    #[ignore]
    fn a_bodys_height_field_is_the_ground_beneath_the_rings() {
        let dir = std::env::var("BODY_HEIGHTS_DIR")
            .unwrap_or_else(|_| "/var/www/integrity/bodies/earth/height".into());
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra =
            pollster::block_on(app::Terra::headless(1024, 768)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_draw_flora(false);
        let (gun_lat, gun_lon, bearing) = (53.868f64, -9.829f64, 205.0f64);
        let down = |m: f64| {
            (
                gun_lat + m * bearing.to_radians().cos() / 111_320.0,
                gun_lon + m * bearing.to_radians().sin() / (111_320.0 * gun_lat.to_radians().cos()),
            )
        };
        let pitch = -std::f64::consts::FRAC_PI_2;
        terra.place_camera(gun_lat, gun_lon, 20_000_000.0, 0.0, pitch);
        terra.render().expect("a frame");
        let before = terra.far_field_relief();
        let raster = terra.surface_probe(gun_lat, gun_lon);
        let high = feed_body_heights(&mut terra, &dir);
        let after = terra.far_field_relief();
        println!(
            "from 20,000 km: {high} tiles; far field RMS mean slope {:.4} -> {:.4}, RMS slope \
             beneath a texel {:.4} -> {:.4}",
            before.0, after.0, before.1, after.1
        );
        assert_eq!(high, 18, "the coarsest level, whole, and nothing else");
        assert_eq!(before.1, 0.0, "one raster states nothing beneath its texel");
        assert!(
            after.1 > 0.01,
            "the far field carries the roughness beneath its texels"
        );

        terra.place_camera(gun_lat, gun_lon, 200_000.0, 0.0, pitch);
        let low = feed_body_heights(&mut terra, &dir);
        let held = terra.height_tile_count();
        println!("from 200 km: {low} more tiles, {held} held");
        assert!(
            low > 0 && held < 400,
            "finer levels near the eye, not the body"
        );

        let gun = terra.surface_probe(gun_lat, gun_lon);
        let (sla, slo) = down(2_500.0);
        let splash = terra.surface_probe(sla, slo);
        println!(
            "gun site: raster {:.1} m (liquid {}), field {:.1} m (liquid {}); 2.5 km down the \
             bearing: {:.1} m (liquid {})",
            raster.0, raster.2, gun.0, gun.2, splash.0, splash.2
        );
        // The 1.85 km level's own values there, read from the tiles independently (2026-12-22).
        assert!((gun.0 - 7.7).abs() < 1.0, "the gun's ground: {}", gun.0);
        assert!(
            (splash.0 - -24.1).abs() < 1.0,
            "the splash's floor: {}",
            splash.0
        );
        assert!(!gun.2, "the gun stands on ground above the sea");
        assert!(splash.2, "its shot lands where the ground is below the sea");
        assert_eq!(
            splash.1, 0.0,
            "and what the eye meets there is the sea at its level"
        );
    }

    /// ★★ **THE MOON, THROUGH THE SAME LOADER** (docs/73 §8.2–8.3, docs/46 row 101). A body
    /// that supplies a height pyramid and nothing else: no rasters, no finer tile set, no cover
    /// map, no liquid. Over Tycho (43.3°S 11.4°W, 85 km across, a floor some 4 km below its
    /// rim), fed the way the host feeds any body. What must hold:
    ///
    /// - the level held whole is the Moon's 1,440 × 720 one, eighteen tiles, and it is the far
    ///   field's grid, which carries slopes and the roughness beneath its texels;
    /// - nothing is liquid, although the crater's floor is far below the datum;
    /// - the ground is the outermost layer's material;
    /// - the floor and the rim are the pyramid's own heights, moved from its datum sphere
    ///   (1,737,400 m) to the body's radius (1,737,000 m): 400 m up;
    /// - no tile of a finer set is asked of the host, and none is left waiting.
    ///
    /// Frames are written to `MOON_OUT` (default `/tmp/moon-gate`). Needs a GPU and the tiles:
    /// `MOON_HEIGHTS_DIR` (default the server's folder). `#[ignore]`.
    /// ★★ **A FRAME DRAWS THE WINDOW IT WAS TOLD OF** (docs/46 row 104). The shader reads the
    /// window's textures at a place, a size, a level count and a level shown that it is told
    /// in a uniform. The uniform was written while the mesh was built, and row 104 moved the
    /// window's work to AFTER the mesh: on the frame a new window was bound, its textures were
    /// drawn with the window before's word. In the browser that frame was black over the whole
    /// picture on the Moon, once per window of a descent (eleven frames in 2,220; found in the
    /// first frame-stepped clip, which has every frame, where the real-time clips had caught
    /// three to five).
    ///
    /// A descent to the Moon, a frame at a time as the browser takes it: after every frame the
    /// shader's word is the window bound. Needs a GPU and the tiles. `#[ignore]`.
    #[test]
    #[ignore]
    fn a_frame_draws_the_window_it_was_told_of() {
        let dir = std::env::var("MOON_HEIGHTS_DIR")
            .unwrap_or_else(|_| "/var/www/integrity/bodies/moon/height".into());
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let json = std::fs::read_to_string(root.join("web/public/worlds/moon/world.json"))
            .expect("the shipped Moon world");
        let mut terra = pollster::block_on(app::Terra::headless(1024, 768)).expect("headless");
        terra
            .load_world(&json, &[], 0, 0, &[], 0, 0, &[], 0, 0)
            .expect("a body with no rasters loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        let (lat, lon) = (-43.3, -11.4);
        terra.set_epoch_sun_over_lon(lon + 60.0);
        let n = 20 * 30;
        let (mut stale, mut windows, mut last) = (Vec::new(), 0, None);
        for i in 0..n {
            let s = f64::from(i) / f64::from(n - 1);
            let alt = 3.0e7 * (300.0f64 / 3.0e7).powf(s);
            terra.place_camera(lat, lon, alt, 0.0, -1.5);
            feed_body_heights(&mut terra, &dir);
            terra.render().expect("a frame");
            if !terra.window_uniform_is_current() {
                stale.push((i, alt.round()));
            }
            let shape = terra.appearance_patch_shape();
            if shape != last {
                windows += 1;
                last = shape;
            }
        }
        println!(
            "{windows} windows over {n} frames; frames drawn with another window's word: {stale:?}"
        );
        assert!(windows >= 5, "the descent opens windows: {windows}");
        assert!(
            stale.is_empty(),
            "{} frames drew one window's textures with another's word: {stale:?}",
            stale.len()
        );
    }

    /// ★ **THE PICTURE'S GROUND IS THE GROUND THINGS STAND ON, WITH ITS FINEST RUNGS LEFT OFF**
    /// (docs/46 row 115; the Claude on Robin's Mac under her delegation, 2026-12-23: "the
    /// relief the picture draws must be the same generated ground that physics stands on, from
    /// the same function and seed, not a second look-alike", "the body's own gravity"). On the
    /// Moon about Tycho, 441 points, at seven texel sizes from the model's floor to 1.9 km:
    ///
    /// - asked at the floor, a window texel's generated relief IS the standing ground's;
    /// - at any other size the two differ by no more than the rungs the texel does not carry,
    ///   each at its largest (derived; `surface_detail::relief_rungs_bound_m`);
    /// - the bank-height law is asked with the Moon's gravity, GM/R² of its own matter;
    /// - CONTROL: a look-alike (the same law read 3 m away) breaks the bound at a 1 m texel.
    ///
    /// Needs a GPU and the tiles (`MOON_HEIGHTS_DIR`). `#[ignore]`.
    #[test]
    #[ignore]
    fn the_pictures_ground_is_the_ground_things_stand_on() {
        let dir = std::env::var("MOON_HEIGHTS_DIR")
            .unwrap_or_else(|_| "/var/www/integrity/bodies/moon/height".into());
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let json = std::fs::read_to_string(root.join("web/public/worlds/moon/world.json"))
            .expect("the shipped Moon world");
        let mut terra = pollster::block_on(app::Terra::headless(320, 200)).expect("headless Terra");
        terra
            .load_world(&json, &[], 0, 0, &[], 0, 0, &[], 0, 0)
            .expect("a body with no rasters loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        let (lat, lon) = (-43.3, -11.4);
        terra.place_camera(lat, lon, 1_000.0, 0.0, -1.5);
        feed_body_heights(&mut terra, &dir);
        let moon = crate::planet::body("moon");
        let g = moon.gravity_at(moon.radius());
        let floor = 0.01;
        let (mut n, mut with_relief, mut worst, mut control_breaks) = (0, 0, 0f64, 0);
        for j in 0..21 {
            for i in 0..21 {
                let la = lat + (j as f64 - 10.0) * 0.005;
                let lo = lon + (i as f64 - 10.0) * 0.005;
                for f in [floor, 1.0, 7.4, 59.2, 237.0, 474.0, 1_900.0] {
                    let (picture, standing, bound, gravity) = terra
                        .picture_against_standing_ground(la, lo, f)
                        .expect("no liquid on the Moon");
                    assert!(
                        (gravity - g).abs() <= 1e-12 * g && (gravity - 1.62).abs() < 0.02,
                        "the relief law is asked with {gravity} m/s², the Moon's is {g}"
                    );
                    if f == floor {
                        assert_eq!(picture, standing, "at the floor they are one ground");
                        assert_eq!(bound, 0.0);
                    }
                    assert!(
                        (picture - standing).abs() <= bound + 1e-9,
                        "({la},{lo}) at a {f} m texel: the picture's relief {picture} m, the \
                         standing ground's {standing} m, bound {bound} m"
                    );
                    if bound > 0.0 {
                        worst = worst.max((picture - standing).abs() / bound);
                    }
                    n += 1;
                    with_relief += (standing != 0.0) as usize;
                    if f == 1.0 {
                        // The control: the same law, read 3 m to the north.
                        let other = terra
                            .picture_against_standing_ground(la + 3.0 / 30_323.0, lo, f)
                            .expect("no liquid on the Moon")
                            .0;
                        control_breaks += ((other - standing).abs() > bound + 1e-9) as usize;
                    }
                }
            }
        }
        println!(
            "{n} comparisons, {with_relief} with generated relief; nearest to its bound \
             {worst:.3}; the look-alike 3 m away breaks the bound at {control_breaks} of 441 \
             points; gravity {g:.4} m/s²"
        );
        assert!(
            with_relief * 2 > n,
            "only {with_relief} of {n} had any relief to compare"
        );
        assert!(
            control_breaks > 0,
            "a look-alike ground would pass this gate"
        );
    }

    #[test]
    #[ignore]
    fn the_moon_descends_through_the_same_loader() {
        let dir = std::env::var("MOON_HEIGHTS_DIR")
            .unwrap_or_else(|_| "/var/www/integrity/bodies/moon/height".into());
        let out = std::env::var("MOON_OUT").unwrap_or_else(|_| "/tmp/moon-gate".into());
        std::fs::create_dir_all(&out).expect("frame directory");
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let world = std::env::var("MOON_WORLD").unwrap_or_else(|_| "moon".into());
        let json =
            std::fs::read_to_string(root.join(format!("web/public/worlds/{world}/world.json")))
                .expect("the shipped Moon world");
        const W: u32 = 1024;
        const H: u32 = 768;
        let mut terra = pollster::block_on(app::Terra::headless(W, H)).expect("headless Terra");
        terra
            .load_world(&json, &[], 0, 0, &[], 0, 0, &[], 0, 0)
            .expect("a body with no rasters loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        let site = std::env::var("MOON_SITE").unwrap_or_else(|_| "-43.3,-11.4".into());
        let (lat, lon) = site.split_once(',').expect("lat,lon");
        let (lat, lon): (f64, f64) = (lat.parse().expect("lat"), lon.parse().expect("lon"));
        // The sun 60° east of the site: a low morning light across the crater.
        // (`MOON_SUN_EAST` moves it: the control that separates unlit slopes from stripes in the data.)
        let sun_east: f64 = std::env::var("MOON_SUN_EAST")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(60.0);
        terra.set_epoch_sun_over_lon(lon + sun_east);
        // The descent rig's pitch. (Exactly straight down is a singular pose near the ground:
        // the view's up is the local vertical there, parallel to the line of sight, and nothing
        // is rasterised. Measured here 2026-12-22 as a black frame below 3.3 km, on any body.)
        let pitch = -1.5;
        let mut shot = |terra: &mut app::Terra, alt: f64, name: &str| -> usize {
            terra.place_camera(lat, lon, alt, 0.0, pitch);
            let fed = feed_body_heights(terra, &dir);
            terra.finish_appearance();
            for _ in 0..3 {
                terra.render().expect("a frame");
            }
            let px = terra.frame_pixels().expect("a frame is readable");
            let f = std::fs::File::create(format!("{out}/{name}.png")).expect("a frame file");
            let mut e = png::Encoder::new(std::io::BufWriter::new(f), W, H);
            e.set_color(png::ColorType::Rgba);
            e.set_depth(png::BitDepth::Eight);
            e.write_header()
                .and_then(|mut w| w.write_image_data(&px))
                .expect("a PNG");
            let lit = px.chunks_exact(4).filter(|p| p[0] > 24).count();
            println!(
                "{name}: {:.1}% of the frame lit; sun {:.1} deg up; {}",
                100.0 * lit as f64 / (W * H) as f64,
                terra.sun_elevation_deg(lat, lon),
                terra.view_state_json()
            );
            fed
        };
        if std::env::var("MOON_NO_FLORA").is_ok() {
            terra.set_draw_flora(false);
        }
        if let Ok(list) = std::env::var("MOON_ALTS") {
            for a in list.split(',') {
                let alt: f64 = a.parse().expect("an altitude in metres");
                shot(&mut terra, alt, &format!("moon-probe-{a}"));
                println!(
                    "  ground {:?}; drawn ground against the eye {:?}; relief {:?}",
                    terra.surface_probe(lat, lon),
                    terra.segment_rise_within_m(&[10.0, 100.0, 1_000.0, 50_000.0]),
                    terra.ground_relief_inputs_at_eye()
                );
                println!(
                    "  window {:?}; height tiles {}",
                    terra.appearance_patch_shape(),
                    terra.height_tile_count()
                );
                for (la, lo) in [(lat, lon), (-43.0, -10.6), (-43.3, -13.0), (-42.0, -11.4)] {
                    println!(
                        "  at ({la},{lo}): window L0 slope {:?}; surface {:?}",
                        terra
                            .appearance_patch_slope_at(0, la, lo)
                            .map(|s| (s.0, s.2)),
                        terra.surface_probe(la, lo)
                    );
                }
            }
            return;
        }
        let high = shot(&mut terra, 5_000_000.0, "moon-5000km");
        let far = terra.far_field_relief();
        println!(
            "from 5,000 km: {high} tiles; far field RMS mean slope {:.4}, beneath a texel {:.4}",
            far.0, far.1
        );
        assert_eq!(high, 18, "the whole level, and nothing else");
        assert!(
            far.0 > 0.01 && far.1 > 0.01,
            "the far field carries the Moon's relief"
        );
        let mid = shot(&mut terra, 300_000.0, "moon-300km");
        let low = shot(&mut terra, 30_000.0, "moon-30km");
        let near = shot(&mut terra, 3_000.0, "moon-3km");
        println!(
            "tiles taken at 300 km: {mid}, at 30 km: {low}, at 3 km: {near}; held {}; ring tiles {}",
            terra.height_tile_count(),
            terra.tile_count()
        );
        assert!(mid > 0 && terra.height_tile_count() < 400);
        // A window opened over tiles already held is built from them: the central peak's own
        // slope is in the window under the eye at 3 km, where nothing new arrived.
        let slope = terra
            .appearance_patch_slope_at(0, lat, lon)
            .map(|s| (s.0[0] as f64).hypot(s.0[1] as f64));
        println!("the window's slope under the eye at 3 km: {slope:?}");
        assert!(
            slope.is_some_and(|m| m > 0.05),
            "the window over the central peak is flat: {slope:?}"
        );
        // Tycho's floor, a little off its central peak, and a point on its western rim.
        let floor = terra.surface_probe(-43.0, -10.6);
        let rim = terra.surface_probe(-43.3, -13.4);
        println!(
            "floor {:.0} m (liquid {}), rim {:.0} m (liquid {}); rim above floor {:.0} m",
            floor.0,
            floor.2,
            rim.0,
            rim.2,
            rim.0 - floor.0
        );
        assert!(floor.0 < -1_000.0, "the floor lies well below the datum");
        assert!(!floor.2 && !rim.2, "nothing on this body is liquid");
        assert!(
            rim.0 - floor.0 > 3_000.0,
            "the rim stands kilometres over the floor"
        );
        let (land, ..) = terra.ground_relief_inputs_at_eye().2;
        assert_eq!(land, "basalt", "the ground is the outermost layer");
        let wanted: Vec<serde_json::Value> =
            serde_json::from_str(&terra.data_wanted()).expect("a list");
        assert!(
            wanted.is_empty(),
            "nothing left asked of the host: {wanted:?}"
        );
    }

    fn the_picture_moved_with_the_mesh(alt_default: f64, whole_frame_to_one_pixel: bool) {
        const W: u32 = 1024;
        const H: u32 = 768;
        let env_f = |k: &str, d: f64| {
            std::env::var(k)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(d)
        };
        // Her pose: 7 km over Kamchatka, where a class boundary crosses the frame (docs/46 row 90).
        let lat = env_f("CAMERA_MOVE_LAT", 54.34);
        let lon = env_f("CAMERA_MOVE_LON", 158.23);
        let alt = env_f("CAMERA_MOVE_ALT", alt_default);
        let out = std::env::var("CAMERA_MOVE_OUT").unwrap_or_else(|_| "/tmp/camera-move".into());
        std::fs::create_dir_all(&out).expect("frame directory");
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(W, H)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(lon);
        terra.set_draw_flora(false);
        // Straight down. North is up the frame, so east is along a row.
        let pitch = -std::f64::consts::FRAC_PI_2;
        let fov = crate::terra::fly_camera::DEFAULT_FOV_Y;
        // Ground per pixel at the nadir of a perpendicular view of a plane: exact, everywhere in the
        // frame, up to the relief's own depth (a 100 m hill at 7 km is 1.4% — under a pixel here).
        let m_per_px = 2.0 * alt * (fov * 0.5).tan() / H as f64;
        let shift_px = 60i32;
        let move_m = shift_px as f64 * m_per_px;
        let radius_m = crate::planet::earth().radius();
        let lon_b = lon + (move_m / (radius_m * lat.to_radians().cos())).to_degrees();
        let mut frame = |terra: &mut app::Terra, la: f64, lo: f64, name: &str, recentre: bool| {
            terra.place_camera(la, lo, alt, 0.0, pitch);
            if recentre {
                terra.rebuild_surface();
            }
            // The patch for this pose, complete, before the frames that are measured.
            terra.render().expect("a frame");
            terra.finish_appearance();
            for _ in 0..3 {
                terra.render().expect("a frame");
            }
            let px = terra.frame_pixels().expect("a frame is readable");
            let f = std::fs::File::create(format!("{out}/{name}.png")).expect("a frame file");
            let mut e = png::Encoder::new(std::io::BufWriter::new(f), W, H);
            e.set_color(png::ColorType::Rgba);
            e.set_depth(png::BitDepth::Eight);
            e.write_header().unwrap().write_image_data(&px).unwrap();
            px
        };
        // The tiles for BOTH poses first, so that landing one does not force the mesh to rebuild
        // between the frames (a landed tile resets the surface cache, rightly). The move must stay
        // inside the tile patch for the control below to be one: east if it can, west otherwise.
        terra.place_camera(lat, lon, alt, 0.0, pitch);
        land_the_tiles(&mut terra, &cache);
        let tiles_a = terra.tile_count();
        // What the first pose still wants after landing (a tile the set does not publish is wanted
        // forever); a move stays in the patch while that list does not change.
        let want_a = tiles_wanted_of(&terra);
        // Probing a direction that leaves the patch EVICTS the tiles behind it (the camera moving
        // is the store's eviction), so the first pose's patch is restored after every probe.
        let mut stays = |terra: &mut app::Terra, lo: f64| -> bool {
            terra.place_camera(lat, lo, alt, 0.0, pitch);
            terra.render().expect("a frame");
            let same = tiles_wanted_of(terra) == want_a;
            terra.place_camera(lat, lon, alt, 0.0, pitch);
            land_the_tiles(terra, &cache);
            same
        };
        let lon_b = {
            let dlon = (move_m / (radius_m * lat.to_radians().cos())).to_degrees();
            if stays(&mut terra, lon + dlon) {
                lon + dlon
            } else {
                assert!(
                    stays(&mut terra, lon - dlon),
                    "a {move_m:.0} m move either way leaves the tile patch; pick a smaller move"
                );
                lon - dlon
            }
        };
        let a = frame(&mut terra, lat, lon, "a-before-the-move", true);
        // ★ THE CONTROL: the eye moves, the mesh stays where it was built. Nothing about the surface
        // is re-derived, so whatever differs between the slid frames here is what a camera move
        // legitimately changes — parallax, the angle the air is seen through, resampling — and
        // nothing of the mesh.
        let b0 = frame(&mut terra, lat, lon_b, "b-moved-mesh-kept", false);
        // THE MEASUREMENT: the same move, and the mesh re-centred on the new eye.
        let b = frame(&mut terra, lat, lon_b, "b-moved-mesh-recentred", true);
        let tiles_b = terra.tile_count();
        let unshifted = mean_abs_diff_slid(&a, &b, W, H, 0);
        // Both signs, a few pixels either side of the predicted slide.
        let best_of = |x: &[u8]| {
            let (mut best_s, mut best) = (0i32, f64::INFINITY);
            for s in (-shift_px - 4..=-shift_px + 4).chain(shift_px - 4..=shift_px + 4) {
                let d = mean_abs_diff_slid(&a, x, W, H, s);
                if d < best {
                    best = d;
                    best_s = s;
                }
            }
            (best_s, best)
        };
        let (s_control, control) = best_of(&b0);
        let (best_s, aligned) = best_of(&b);
        let one_pixel = mean_abs_diff_slid(&a, &a, W, H, 1);
        println!(
            "camera move @ {lat}N {lon}E, {alt:.0} m, {move_m:.1} m to {lon_b:.4}E = {shift_px} px \
             (tiles {tiles_a} → {tiles_b}): unshifted {unshifted:.3}/255 · mesh kept {control:.3}/255 \
             at a slide of {s_control} px · mesh re-centred {aligned:.3}/255 at {best_s} px · the \
             frame's own one-pixel difference {one_pixel:.3}/255 · frames in {out}"
        );
        // Where the residual lives: the slid difference by distance from the frame's centre, for
        // the control and for the measurement, and the measurement's as a picture (×8). A residual
        // that belongs to the mesh grows with the view angle (its band-limited shape moves a
        // pixel's ground point sideways only along an oblique ray) and with the mesh's cell.
        let bands = 6usize;
        let banded = |x: &[u8], s: i32, picture: Option<&str>| -> Vec<f64> {
            let mut img = vec![0u8; (W * H * 4) as usize];
            let (mut sum, mut n) = (vec![0u64; bands], vec![0u64; bands]);
            let rmax = ((W as f64 / 2.0).powi(2) + (H as f64 / 2.0).powi(2)).sqrt();
            for y in 0..H as i32 {
                for xx in 0..W as i32 {
                    let xb = xx - s;
                    let i = ((y * W as i32 + xx) * 4) as usize;
                    img[i + 3] = 255;
                    if xb < 0 || xb >= W as i32 {
                        continue;
                    }
                    let ib = ((y * W as i32 + xb) * 4) as usize;
                    let mut d = 0u32;
                    for c in 0..3 {
                        let v = (a[i + c] as i32 - x[ib + c] as i32).unsigned_abs();
                        img[i + c] = (v * 8).min(255) as u8;
                        d += v;
                    }
                    let r = ((xx as f64 - W as f64 / 2.0).powi(2)
                        + (y as f64 - H as f64 / 2.0).powi(2))
                    .sqrt();
                    let band = (((r / rmax) * bands as f64) as usize).min(bands - 1);
                    sum[band] += d as u64;
                    n[band] += 3;
                }
            }
            if let Some(name) = picture {
                let f = std::fs::File::create(format!("{out}/{name}.png")).expect("a diff file");
                let mut e = png::Encoder::new(std::io::BufWriter::new(f), W, H);
                e.set_color(png::ColorType::Rgba);
                e.set_depth(png::BitDepth::Eight);
                e.write_header().unwrap().write_image_data(&img).unwrap();
            }
            (0..bands)
                .map(|k| sum[k] as f64 / n[k].max(1) as f64)
                .collect()
        };
        let control_bands = banded(&b0, s_control, None);
        let aligned_bands = banded(&b, best_s, Some("diff-recentred-x8"));
        let row = |v: &[f64]| {
            v.iter()
                .map(|d| format!("{d:.3}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        println!(
            "camera move: slid difference by radial band from the centre (/255) — mesh kept: {} · \
             mesh re-centred: {}",
            row(&control_bands),
            row(&aligned_bands)
        );
        // The mesh's own band limit, and the sideways swim it licenses through an oblique ray: the
        // largest height step between two joined vertices, times the tangent of the view angle at
        // the frame's corner, in pixels of ground.
        let half_diag = ((fov * 0.5).tan() * (1.0 + (W as f64 / H as f64).powi(2)).sqrt()).atan();
        let (step_max_m, step_mean_m) = terra.segment_height_step_m(1.1 * alt * half_diag.tan());
        let swim_px = step_max_m * half_diag.tan() / m_per_px;
        let cost = terra.appearance_cost();
        println!(
            "camera move: mesh height step max {step_max_m:.1} m (mean {step_mean_m:.2} m) → up to \
             {swim_px:.1} px of sideways swim at the frame's corner · appearance patch {:.0} ms for \
             {} texels · globe {:.0} ms",
            cost[0], cost[1], cost[2]
        );
        // The inner third of the frame: view angles under ~13°, where the mesh's shape can move a
        // ground point by well under a pixel, so what is left is the appearance alone.
        let inner = |v: &[f64]| (v[0] + v[1]) * 0.5;
        let (control_inner, aligned_inner) = (inner(&control_bands), inner(&aligned_bands));
        // The slide found is the move, give or take the relief's parallax (ground lower than the
        // point under the camera is farther, so it slides fewer pixels): a check on the frame's
        // scale and its east, not a measurement.
        assert!(
            (best_s.abs() - shift_px).abs() <= shift_px / 5,
            "the ground slid {best_s} px for a {shift_px} px move — the frame's scale or its east is \
             not what this test assumed"
        );
        // Re-centring the mesh may add no more than a pixel's worth to what the move itself
        // changed, where the mesh's shape cannot move the picture: the control carries the parallax
        // and the air, and the appearance must carry nothing of the mesh.
        assert!(
            aligned_inner <= control_inner + one_pixel,
            "over the inner third of the frame, re-centring the mesh changed the slid-back picture \
             by {aligned_inner:.3}/255 per channel against {control_inner:.3} for the same move with \
             the mesh kept, more than the frame's own one-pixel difference of {one_pixel:.3}: \
             something in the ground's appearance moved with the mesh (docs/46 row 91)"
        );
        // Over the whole frame the mesh's band-limited SHAPE is allowed exactly the swim its own
        // height steps license through an oblique ray, and no more: a bound derived from the mesh
        // that was drawn, not chosen.
        assert!(
            aligned <= control + (1.0 + swim_px) * one_pixel,
            "re-centring the mesh changed the slid-back picture by {aligned:.3}/255 per channel \
             against {control:.3} with the mesh kept — more than its own height steps ({step_max_m:.1} \
             m, {swim_px:.1} px of swim at the corner) can account for (docs/46 row 91)"
        );
        if whole_frame_to_one_pixel {
            assert!(
                aligned <= control + one_pixel,
                "re-centring the mesh changed the slid-back picture by {aligned:.3}/255 per channel \
                 against {control:.3} with the mesh kept, more than the frame's own one-pixel \
                 difference of {one_pixel:.3}: the far field is lit by the mesh (docs/46 row 100 (f))"
            );
        }
    }

    /// ★★ **A PATCH TEXEL IS THE INTEGRAL OVER ITS OWN FOOTPRINT** — docs/73 §5 step 2's clause,
    /// "with the vertex integral kept as the reference it must equal". The finest texel is at the
    /// data's step, so it IS the point sample the direct integral collapses to there — the same
    /// function, equal exactly. A coarser texel is the exact combination of the texels under it
    /// (`pyramid::coarsen`, the law of total variance), and the direct integral over the same
    /// footprint, probed at the data's step, agrees with it up to the half-texel offset between the
    /// two lattices (the pyramid differences texel centres, the integral differences cell corners):
    /// printed, and bounded loosely, because that offset is real and a tight number would be a
    /// tolerance someone chose. Asserted tightly: the point equality at level 0, that the coarser
    /// levels carry a roughness over Clew Bay's relief at all (docs/46 row 95: the probe budget had
    /// left every texel at zero), and the shore's mixture. `#[ignore]`: needs a GPU and the network.
    #[test]
    #[ignore]
    fn the_patch_texel_is_the_integral_over_its_footprint() {
        let (lat, lon) = (53.868f64, -9.829f64); // the yarr page's Clew Bay gun, a shore
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(320, 200)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(lon);
        terra.set_draw_flora(false);
        terra.place_camera(lat, lon, 300.0, 0.0, -1.2);
        land_the_tiles(&mut terra, &cache);
        for _ in 0..3 {
            terra.render().expect("a frame");
        }
        assert!(
            !terra.appearance_pending(),
            "the patch is complete before it is read"
        );
        let (pw, ph, levels, texel_m) = terra.appearance_patch_shape().expect("a patch");
        let px_m = terra.tile_pixel_m().expect("tiles held");
        println!(
            "patch over Clew Bay: {pw}x{ph} texels, {levels} levels, finest texel {texel_m:.1} m \
             against a {px_m:.1} m tile pixel"
        );
        assert_reaches_the_data(pw, ph, texel_m, px_m);
        let water_idx = materials::index_of(&crate::materials::load(), "water") as u32;
        let (mut checked, mut water, mut land, mut mixed) = (0usize, 0usize, 0usize, 0usize);
        let mut worst_albedo = 0.0f32;
        let (mut l2_checked, mut l2_rough) = (0usize, 0usize);
        let (mut l2_worst_albedo, mut l2_worst_log_sigma) = (0.0f32, 0.0f64);
        let mut l2_mixed = 0usize;
        let (mut l2_fade_checked, mut l2_fade_over) = (0usize, 0usize);
        let mut l2_trusted_checked = 0usize;
        // A grid of points across the shore: 1.5 km each way in 100 m steps. Each point names the
        // texel under it, and the integral is asked over THAT texel's footprint at its own centre.
        let m_per_deg_lat = std::f64::consts::PI * crate::planet::earth().radius() / 180.0;
        for j in -15..=15 {
            for i in -15..=15 {
                let la = lat + (j as f64 * 100.0) / m_per_deg_lat;
                let lo = lon + (i as f64 * 100.0) / (m_per_deg_lat * lat.to_radians().cos());
                let Some((albedo, sigma, material, size_m, (cla, clo))) =
                    terra.appearance_patch_at(la, lo)
                else {
                    continue;
                };
                let (d_albedo, d_sigma, d_material) =
                    terra.appearance_integral_at(cla, clo, size_m, 16);
                checked += 1;
                if material == water_idx {
                    water += 1;
                } else {
                    land += 1;
                }
                for c in 0..3 {
                    worst_albedo = worst_albedo.max((albedo[c] - d_albedo[c]).abs());
                }
                assert_eq!(
                    material, d_material,
                    "texel at ({cla:.5}, {clo:.5}) names material {material}, the integral {d_material}"
                );
                assert_eq!(
                    sigma, 0.0,
                    "at the data's step a texel is one point: no variance"
                );
                assert_eq!(d_sigma, 0.0, "and the direct integral says the same there");
                // Four data steps across: the combination against the direct integral.
                if let Some((a2, s2, m2, size2, (c2la, c2lo))) =
                    terra.appearance_patch_level_at(2, la, lo)
                {
                    let (da2, ds2, _) = terra.appearance_integral_at(c2la, c2lo, size2, 16);
                    l2_checked += 1;
                    if s2 > 0.0 {
                        l2_rough += 1;
                    }
                    let w = crate::materials::load()[water_idx as usize].albedo;
                    if m2 == water_idx && (a2[1] - w[1]).abs() > 1e-3 {
                        l2_mixed += 1;
                    }
                    for c in 0..3 {
                        l2_worst_albedo = l2_worst_albedo.max((a2[c] - da2[c]).abs());
                    }
                    let d = (0..3)
                        .map(|c| (a2[c] - da2[c]).abs())
                        .fold(0.0f32, f32::max);
                    if d > 0.05 {
                        println!(
                            "  level-2 texel at ({c2la:.5}, {c2lo:.5}), {:.1} m: {a2:?} material \
                             {m2} against the integral {da2:?}; rings here {:?}",
                            size2[1],
                            terra.ground_parts_at(c2la, c2lo)
                        );
                    }
                    if s2 > 0.02 && ds2 > 0.02 {
                        // Where the finest ring is trusted in full the bound is held by every
                        // texel. In a ring's fade the surface is a blend of two rings' pixels
                        // and the two lattices, half a texel apart, weigh it differently:
                        // those texels are counted, and printed.
                        let log = (s2 as f64 / ds2 as f64).ln().abs();
                        let fading = terra
                            .ground_parts_at(c2la, c2lo)
                            .1
                            .is_some_and(|(_, w)| w < 1.0);
                        if fading {
                            l2_fade_checked += 1;
                            if log >= std::f64::consts::LN_2 {
                                l2_fade_over += 1;
                                println!(
                                    "  in a ring's fade, level-2 texel at ({c2la:.5}, \
                                     {c2lo:.5}): roughness {s2:.4} against the integral's \
                                     {ds2:.4}; rings here {:?}",
                                    terra.ground_parts_at(c2la, c2lo)
                                );
                            }
                        } else {
                            l2_trusted_checked += 1;
                            l2_worst_log_sigma = l2_worst_log_sigma.max(log);
                        }
                    }
                }
            }
        }
        mixed += l2_mixed;
        println!(
            "patch texels over Clew Bay: {checked} points, {water} water-led, {land} land-led · \
             level 0 vs the point sample: worst albedo difference {worst_albedo:.2e} · level 2 \
             ({l2_checked} texels, {l2_rough} with a roughness, {l2_mixed} water-led texels mixed \
             with land) vs the direct integral at the data's step: worst albedo difference \
             {l2_worst_albedo:.4}, worst sigma ratio e^{l2_worst_log_sigma:.3}"
        );
        assert!(checked > 0, "the patch covers the gun site");
        assert!(
            water > 0 && land > 0,
            "a shore holds both sea and land: {water} water, {land} land"
        );
        // `mixed` is printed, not asserted: at 2.4 m texels a 100 m sampling grid rarely lands on
        // the few shore texels that hold both, and a count of zero says so about the grid.
        let _ = mixed;
        // The same function at the same point: equal, not close.
        assert!(
            worst_albedo < 1.0e-6,
            "a finest texel's colour differs from its point sample by {worst_albedo}"
        );
        assert!(
            l2_rough * 2 >= l2_checked,
            "at four data steps across, {l2_rough} of {l2_checked} texels carry a roughness — the \
             relief of Clew Bay is not in the pyramid (docs/46 row 95)"
        );
        // The two lattices differ by half a texel; a shore texel can differ by a sliver of water.
        assert!(
            l2_worst_albedo < 0.08,
            "a level-2 texel's colour differs from the integral over its footprint by {l2_worst_albedo}"
        );
        // ★ RESTATED in row 105 (decided 2026-12-22): the roughness bound is held by every
        // texel where the finest ring is trusted in full. In a ring's fade, with the ring
        // beneath now one or two zooms away instead of four, a few texels exceed it; they
        // are counted, and may be at most one in ten of the texels with a roughness there
        // (measured: 2 of 24, one on the shore at 1.1 m and one at 13 m whose two readings,
        // 0.020 and 0.044, both sit at the floor the comparison starts from). At this site
        // NO texel with a roughness lies where the ring is trusted in full — the centre
        // tile is flat ground and sea — so the bound below is exercised by none: printed.
        // What closes it: material over a footprint as a FRACTION (liquid cover = the share
        // of the footprint under the liquid's level), owed in the ledger.
        println!(
            "level 2 in a ring's fade: {l2_fade_over} of {l2_fade_checked} texels with a \
             roughness differ from the integral's by more than a factor of two ({l2_checked} \
             checked in all; {l2_trusted_checked} with a roughness where the ring is trusted \
             in full)"
        );
        assert!(
            l2_fade_over * 10 <= l2_fade_checked,
            "{l2_fade_over} of {l2_fade_checked} level-2 texels in a ring's fade are rougher \
             or smoother than the integral by more than a factor of two"
        );
        assert!(
            l2_worst_log_sigma < std::f64::consts::LN_2,
            "a level-2 texel's roughness differs from the integral's by a factor e^{l2_worst_log_sigma:.3}"
        );
    }

    /// Open the shipped Earth over Kamchatka at `alt`, sun commanded over the site, flora off,
    /// the patch built whole — the pose of docs/46 rows 90–97's pictures.
    fn kamchatka_at(alt: f64, w: u32, h: u32) -> app::Terra {
        let (lat, lon) = (54.34f64, 158.23f64);
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(w, h)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(lon);
        terra.set_draw_flora(false);
        terra.set_appearance_slice_ms(0.0);
        terra.place_camera(lat, lon, alt, 0.0, -1.5);
        terra
    }

    /// Save a frame under `$OUT` if it is set — the gates measure; the frames are for eyes.
    fn save_frame_if_asked(t: &app::Terra, w: u32, h: u32, name: &str) {
        let Ok(out) = std::env::var("OUT") else {
            return;
        };
        std::fs::create_dir_all(&out).expect("an output directory");
        let px = t.frame_pixels().expect("a frame");
        let path = format!("{out}/{name}.png");
        let file = std::fs::File::create(&path).expect("frame file");
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .expect("png header")
            .write_image_data(&px)
            .expect("png data");
        println!("frame -> {path}");
    }

    /// ★★ **THE PATCH HAS NO SKIRT AND NO CREASE** (docs/46 row 97). From 7 km over Kamchatka the
    /// finest tiles' outer ring used to fade to the 19.5 km raster — 552 m where the tiles say
    /// 232 m — as a skirt of slope 0.34 around ground whose own gradient is 0.04, with a crease
    /// along each corner tile's diagonal (an hourglass in the picture). The drawn slope of every
    /// texel across the north-west corner tile's anti-diagonal is taken apart with the engine's
    /// own readbacks into the data's blended gradient and the fade's ramp term. Asserted: what the
    /// finest ring fades into is measured ground within 50 m of it, not the raster; the ramp term
    /// is nowhere steeper than the ground's own gradient; and the slope changes across the
    /// diagonal by no more than five typical steps. `#[ignore]`: needs a GPU and the tiles.
    #[test]
    #[ignore]
    fn the_patch_has_no_skirt_and_no_crease() {
        let (lat, lon) = (54.34f64, 158.23f64);
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        const W: u32 = 1024;
        const H: u32 = 768;
        let mut t = kamchatka_at(7000.0, W, H);
        land_the_tiles(&mut t, &cache);
        for _ in 0..3 {
            t.render().expect("a frame");
        }
        save_frame_if_asked(&t, W, H, "skirt-7km");
        let m_per_deg_lat = std::f64::consts::PI * crate::planet::earth().radius() / 180.0;
        let m_per_deg_lon = m_per_deg_lat * lat.to_radians().cos();
        let (w, h, levels, texel_m) = t.appearance_patch_shape().expect("a patch");
        let px_m = t.tile_pixel_m().expect("tiles held");
        let z = (0..=crate::terra::tiles::MAX_ZOOM)
            .find(|&z| (crate::terra::tiles::pixel_ground_m(z, lat, 256) - px_m).abs() < 1e-6)
            .expect("the held zoom");
        println!(
            "patch {w}x{h}, {levels} levels, texel {texel_m:.2} m; tiles z{z} px {px_m:.2} m, \
             {} tiles held across the rings",
            t.tile_count()
        );
        let (fx, fy) = crate::terra::tiles::tile_coords(lat, lon, z);
        let (tx, ty) = (fx.floor() as i64, fy.floor() as i64);
        let (lat_s, lat_n, lon_w, lon_e) = crate::terra::tiles::TileId {
            z,
            x: (tx - 1) as u32,
            y: (ty - 1) as u32,
        }
        .bounds_deg();
        let parts = |la: f64, lo: f64| -> (f64, f64, f64) {
            let (beneath, fine) = t.ground_parts_at(la, lo);
            match fine {
                Some((e, w)) => (beneath, e, w),
                None => (beneath, beneath, 0.0),
            }
        };
        let mut ramp_max = 0.0f64;
        let mut blend_max = 0.0f64;
        let mut jumps: Vec<(f64, f64)> = Vec::new();
        let mut prev: Option<[f32; 2]> = None;
        let n = 60;
        for k in 1..n {
            let u = k as f64 / n as f64;
            let la = lat_s + u * (lat_n - lat_s);
            let lo = lon_w + u * (lon_e - lon_w);
            let Some((stored, _, size)) = t.appearance_patch_slope_at(0, la, lo) else {
                continue;
            };
            let (dlat, dlon) = (size[1] / m_per_deg_lat, size[0] / m_per_deg_lon);
            let (b0, e0, w0) = parts(la, lo);
            let (be, ee, we) = parts(la, lo + dlon);
            let (bn, en, wn) = parts(la + dlat, lo);
            let blend = [
                (w0 * (ee - e0) + (1.0 - w0) * (be - b0)) / size[0],
                (w0 * (en - e0) + (1.0 - w0) * (bn - b0)) / size[1],
            ];
            let ramp = [
                (e0 - b0) * (we - w0) / size[0],
                (e0 - b0) * (wn - w0) / size[1],
            ];
            ramp_max = ramp_max.max(ramp[0].hypot(ramp[1]));
            blend_max = blend_max.max(blend[0].hypot(blend[1]));
            if let Some(p) = prev {
                jumps.push((
                    u,
                    ((stored[0] - p[0]) as f64).hypot((stored[1] - p[1]) as f64),
                ));
            }
            prev = Some(stored);
        }
        let at_diagonal = jumps
            .iter()
            .filter(|(u, _)| (u - 0.5).abs() < 1.0 / n as f64)
            .map(|(_, j)| *j)
            .fold(0.0, f64::max);
        let mut others: Vec<f64> = jumps
            .iter()
            .filter(|(u, _)| (u - 0.5).abs() >= 2.0 / n as f64)
            .map(|(_, j)| *j)
            .collect();
        others.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = others.get(others.len() / 2).copied().unwrap_or(0.0);
        let (b_c, e_c, w_c) = parts(0.5 * (lat_s + lat_n), 0.5 * (lon_w + lon_e));
        println!(
            "NW corner tile centre: the tile says {e_c:.1} m, what it fades into says {b_c:.1} m \
             (w {w_c:.3}); along the anti-diagonal the fade's ramp term reaches {ramp_max:.4} and \
             the data's own blended gradient {blend_max:.4}; the slope jump across the diagonal is \
             {at_diagonal:.4} against a median step of {median:.5} elsewhere"
        );
        assert!(
            (e_c - b_c).abs() < 50.0,
            "the finest ring fades into ground {:.0} m away from it — the raster, not a ring",
            (e_c - b_c).abs()
        );
        assert!(
            ramp_max < blend_max,
            "the skirt ({ramp_max:.4}) is steeper than the ground inside it ({blend_max:.4})"
        );
        assert!(
            at_diagonal <= 5.0 * median.max(1e-4),
            "a crease: the slope jumps {at_diagonal:.4} across the diagonal against {median:.5} elsewhere"
        );
    }

    /// ★★ **THE TERRACES ARE SMOOTHED, WITHIN HALF A QUANTUM OF THE DATA** (docs/46 row 96). From
    /// 500 m over the same sand the engine's own surface ran flat at exactly 240.00 m for eight
    /// texels and 241.00 m for thirty, with one-metre risers between — the source's whole-metre
    /// quantum, drawn as contour terraces. Asserted: the tile's quantum is measured as 1 m (if the
    /// provider changes its data, this says so first); the data along 640 texels of transects
    /// through the camera show the signature — a tread, a riser, a tread a metre up — and the
    /// surface shows none of it; and over a 400 m square the surface
    /// never leaves the band of ±½ quantum about the measurement. `#[ignore]`: GPU and tiles.
    #[test]
    #[ignore]
    fn the_terraces_are_smoothed_within_the_quantum() {
        let (lat, lon) = (54.34f64, 158.23f64);
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        const W: u32 = 1024;
        const H: u32 = 768;
        let mut t = kamchatka_at(500.0, W, H);
        land_the_tiles(&mut t, &cache);
        for _ in 0..3 {
            t.render().expect("a frame");
        }
        save_frame_if_asked(&t, W, H, "terraces-500m");
        let m_per_deg_lat = std::f64::consts::PI * crate::planet::earth().radius() / 180.0;
        let m_per_deg_lon = m_per_deg_lat * lat.to_radians().cos();
        let (_, _, _, texel_m) = t.appearance_patch_shape().expect("a patch");
        let q = t
            .tile_quantum_m_at(lat, lon)
            .expect("a tile under the camera");
        println!("the tile's measured quantum here: {q} m; texel {texel_m:.2} m");
        assert_eq!(
            q, 1.0,
            "the data here were whole metres when this gate was written"
        );
        // The terrace signature along four transects: a tread (three or more texels within a
        // centimetre), a riser, and another tread about one quantum higher or lower within a few
        // texels. Flat ground alone is not a terrace; flat ground a metre above flat ground is.
        let mut terraces = 0usize;
        let mut terraces_in_data = 0usize;
        let mut treads = 0usize;
        for (di, dj) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let mut heights: Vec<(f64, f64)> = Vec::new(); // (measured, surface)
            for k in 0..160 {
                let la = lat + (k as f64 * dj * texel_m) / m_per_deg_lat;
                let lo = lon + (k as f64 * di * texel_m) / m_per_deg_lon;
                if let Some(ms) = t.measured_and_surface_m_at(la, lo) {
                    heights.push(ms);
                }
            }
            let count = |pick: &dyn Fn(&(f64, f64)) -> f64| -> (usize, usize) {
                // Treads as (start, end, height).
                let mut treads_here: Vec<(usize, usize, f64)> = Vec::new();
                let mut start = 0usize;
                for i in 1..=heights.len() {
                    let ends = i == heights.len()
                        || (pick(&heights[i]) - pick(&heights[i - 1])).abs() >= 0.01;
                    if ends {
                        if i - start >= 3 {
                            let mean = heights[start..i].iter().map(pick).sum::<f64>()
                                / (i - start) as f64;
                            treads_here.push((start, i, mean));
                        }
                        start = i;
                    }
                }
                let steps = treads_here
                    .windows(2)
                    .filter(|p| {
                        let rise = (p[1].2 - p[0].2).abs();
                        (0.6 * q..=1.4 * q).contains(&rise) && p[1].0 - p[0].1 <= 15
                    })
                    .count();
                (treads_here.len(), steps)
            };
            let (tr, st) = count(&|ms| ms.1);
            let (_, st_data) = count(&|ms| ms.0);
            treads += tr;
            terraces += st;
            terraces_in_data += st_data;
        }
        // The band, over a 400 m square.
        let mut worst = 0.0f64;
        let mut checked = 0usize;
        let steps = (400.0 / texel_m) as i64;
        for j in (-steps / 2..steps / 2).step_by(3) {
            for i in (-steps / 2..steps / 2).step_by(3) {
                let la = lat + (j as f64 * texel_m) / m_per_deg_lat;
                let lo = lon + (i as f64 * texel_m) / m_per_deg_lon;
                if let Some((measured, h)) = t.measured_and_surface_m_at(la, lo) {
                    worst = worst.max((h - measured).abs());
                    checked += 1;
                }
            }
        }
        let mut mags: Vec<f64> = Vec::new();
        for j in -steps / 2..steps / 2 {
            for i in -steps / 2..steps / 2 {
                let la = lat + (j as f64 * texel_m) / m_per_deg_lat;
                let lo = lon + (i as f64 * texel_m) / m_per_deg_lon;
                if let Some((g, _, _)) = t.appearance_patch_slope_at(0, la, lo) {
                    mags.push((g[0] as f64).hypot(g[1] as f64));
                }
            }
        }
        mags.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let pct = |f: f64| mags[((mags.len() - 1) as f64 * f) as usize];
        println!(
            "terraces along 640 texels: {terraces_in_data} tread-riser-tread step(s) of ~{q} m in \
             the measurement, {terraces} in the surface ({treads} flat run(s) of ≥3 texels remain); \
             surface within {worst:.3} m of the measurement over {checked} points (band ±{:.2}); \
             level-0 |slope| p50 {:.4} p90 {:.4}",
            0.5 * q,
            pct(0.5),
            pct(0.9)
        );
        assert!(
            terraces_in_data >= 2,
            "the data here showed {terraces_in_data} terrace step(s): this gate's site has changed"
        );
        assert_eq!(
            terraces, 0,
            "{terraces} terrace step(s) remain in the surface"
        );
        assert!(
            worst <= 0.5 * q + 1e-3,
            "the surface left the band: {worst:.3} m from the measurement against ±{:.2}",
            0.5 * q
        );
    }

    /// What the smoothing costs, on the real tiles: one tile alone, and the nine of a patch with
    /// each other as context. Printed, not asserted. `#[ignore]`: needs the tiles.
    #[test]
    #[ignore]
    fn price_the_terrace_smoothing() {
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        let (lat, lon, z) = (54.34f64, 158.23f64, 15u32);
        let ids = crate::terra::tiles::tiles_around(lat, lon, z, 1);
        let mut decoded = Vec::new();
        for id in &ids {
            let (data, px) = fetch_terrarium_tile(&cache, id.z, id.x, id.y).expect("a tile");
            decoded.push((*id, data, px));
        }
        let t0 = std::time::Instant::now();
        let first =
            crate::terra::tiles::Tile::new(decoded[0].0, decoded[0].2, 3, decoded[0].1.clone());
        let alone = t0.elapsed();
        // The phases, on the same tile.
        let w = first.px as usize;
        let tq = std::time::Instant::now();
        let heights = first.decoded();
        let decode_ms = tq.elapsed().as_secs_f64() * 1e3;
        let tq = std::time::Instant::now();
        let q = crate::terra::tiles::terrace_quantum_m(&heights, w);
        let quantum_ms = tq.elapsed().as_secs_f64() * 1e3;
        let tq = std::time::Instant::now();
        let _ = crate::terra::tiles::smoothest_within_the_band(
            &heights,
            w,
            w,
            0,
            0,
            w,
            w,
            q.unwrap_or(1.0),
        );
        let smooth_ms = tq.elapsed().as_secs_f64() * 1e3;
        println!("phases: decode {decode_ms:.2} ms, quantum {quantum_ms:.2} ms, smooth {smooth_ms:.2} ms");
        let mut store = crate::terra::tiles::TileStore::default();
        store.want_patch(lat, lon, z, 1);
        let t1 = std::time::Instant::now();
        for (id, data, px) in &decoded {
            let chans = data.len() / (*px as usize * *px as usize);
            store.insert(crate::terra::tiles::Tile::new(
                *id,
                *px,
                chans,
                data.clone(),
            ));
        }
        let nine = t1.elapsed();
        println!(
            "terrace smoothing: one {}² tile decoded and smoothed alone in {:.2} ms (quantum {} m); \
             nine tiles inserted, each re-smoothed as its neighbours landed, in {:.1} ms total \
             ({:.2} ms per tile)",
            first.px,
            alone.as_secs_f64() * 1e3,
            first.quantum_m,
            nine.as_secs_f64() * 1e3,
            nine.as_secs_f64() * 1e3 / 9.0
        );
    }

    /// **The ground at every declared scene site, written out** — the four gun sites of
    /// `web/yarr.html` in the pose the page takes (3 m above the gun), and the descent rig's
    /// site at 7 km: a grid of heights 12 km on a side, 50 m apart, to the file `SITES_OUT`
    /// names. Run before and after a change to the surface rule and compare the files; it
    /// asserts nothing. `#[ignore]`: needs a GPU and the tiles.
    #[test]
    #[ignore]
    fn the_ground_at_the_declared_scene_sites_written_out() {
        let Ok(out) = std::env::var("SITES_OUT") else {
            println!("SITES_OUT is not set: nothing written");
            return;
        };
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        let mut text = String::new();
        for (name, lat, lon, alt, bearing) in [
            ("Ireland", 53.868f64, -9.829f64, 3.0f64, 205.0f64),
            ("Chile", -51.0, -75.0, 3.0, 250.0),
            ("Mumbai", 19.05, 72.80, 3.0, 220.0),
            ("Sydney", -33.80, 151.30, 3.0, 80.0),
            ("Kamchatka", 54.34, 158.23, 7000.0, 0.0),
        ] {
            let (json, lm, ev, lc) = shipped_earth();
            let mut terra =
                pollster::block_on(app::Terra::headless(320, 200)).expect("headless Terra");
            terra
                .load_world(
                    &json,
                    &lm.data,
                    lm.w as u32,
                    lm.h as u32,
                    &ev.data,
                    ev.w as u32,
                    ev.h as u32,
                    &lc.data,
                    lc.w as u32,
                    lc.h as u32,
                )
                .expect("the shipped Earth loads");
            terra.set_alt_bounds(0.05, 8.0e10);
            terra.set_epoch_sun_over_lon(lon);
            terra.place_camera(lat, lon, alt, bearing.to_radians(), -0.1);
            let (rounds, landed) = land_the_tiles(&mut terra, &cache);
            let n = 240;
            let heights = terra.ground_heights_about(lat, lon, 6000.0, n);
            println!(
                "{name}: {landed} tiles in {rounds} rounds, {} heights",
                heights.len()
            );
            text.push_str(&format!("{name} {lat} {lon} {n}"));
            for h in heights {
                text.push_str(&format!(" {h:.4}"));
            }
            text.push('\n');
        }
        std::fs::write(&out, text).expect("the heights written");
    }

    /// ★★ **THE RINGS' ANSWER ON THE DEVICE IS THE CPU'S, TEXEL FOR TEXEL** (docs/74, docs/46
    /// row 108). The first part of the surface rule evaluated on the device for the picture:
    /// what the streamed rings say over a texel's footprint. Over Kamchatka at three
    /// altitudes, with the real tiles held, every level of the window in hand is computed by
    /// `shaders/rings.wgsl` in one dispatch and by `TileStore::stack_over` point by point.
    ///
    /// Asserted, a bound for each quantity, each from `f32` arithmetic on these inputs and
    /// none measured:
    ///
    /// * **ground or none** agrees at every texel: which tile, which rings and how many taps
    ///   are decided on the CPU in `f64` and handed over, so the device decides nothing;
    /// * **trust** within `7 × 24 × 2⁻²⁴`: a ring's weight is a smoothstep (slope at most
    ///   1.5) of a distance carried through a subtraction, a length, a reciprocal, three
    ///   squarings, three square roots (16 units in the last place at most, with the 2.5 a
    ///   device is allowed for a root), and at most seven rings are stacked;
    /// * **height** within `2 × px × 2⁻²³ × G + 16 × 2⁻²⁴ × H + (trust bound) × 2H`, where
    ///   `G` is the steepest step between neighbouring pixels of any tile held and `H` the
    ///   greatest height: where a tap lands (a tile position of `f32`, times the pixels a
    ///   side, on each axis), the sums' own rounding, and the weights' share of the range.
    ///
    /// Printed: the adapter, and for each level the texels, the CPU's cost a texel, the
    /// device's time for the whole level (record, submit, wait; median and range of twenty
    /// after three to warm), and the greatest differences found. `#[ignore]`: needs a GPU and
    /// the tiles.
    #[test]
    #[ignore]
    fn the_rings_answer_on_the_device_is_the_cpus_texel_for_texel() {
        let (lat, lon) = (54.34f64, 158.23f64);
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        for alt in [60_000.0f64, 7_000.0, 600.0] {
            let (json, lm, ev, lc) = shipped_earth();
            let mut terra =
                pollster::block_on(app::Terra::headless(320, 200)).expect("headless Terra");
            terra
                .load_world(
                    &json,
                    &lm.data,
                    lm.w as u32,
                    lm.h as u32,
                    &ev.data,
                    ev.w as u32,
                    ev.h as u32,
                    &lc.data,
                    lc.w as u32,
                    lc.h as u32,
                )
                .expect("the shipped Earth loads");
            terra.set_alt_bounds(0.05, 8.0e10);
            terra.set_epoch_sun_over_lon(lon);
            terra.set_draw_flora(false);
            terra.place_camera(lat, lon, alt, 0.0, -1.5);
            land_the_tiles(&mut terra, &cache);
            let report = terra.rings_on_device(20);
            assert!(report.len() > 10, "no window in hand at {alt} m");
            let head = &report[..10];
            let (step, high) = (head[3], head[4]);
            let ulp = 2.0f64.powi(-24);
            let trust_bound = 7.0 * 24.0 * ulp;
            let height_bound =
                2.0 * 256.0 * 2.0 * ulp * step + 16.0 * ulp * high + trust_bound * 2.0 * high;
            println!(
                "{alt:.0} m over Kamchatka on {}: the store laid out in {:.1} ms, uploaded in \
                 {:.1} ms ({:.1} MB); steepest pixel step {step:.0} m, greatest height {high:.0} \
                 m; bounds: height {height_bound:.4} m, trust {trust_bound:.2e}",
                terra.adapter_name(),
                head[0],
                head[1],
                head[2] / 1e6,
            );
            let (mut cpu_ms, mut dev_ms, mut axes_ms) = (0.0, 0.0, 0.0);
            for row in report[10..].chunks(10) {
                let (level, texels, cpu_us, axes, med, lo, hi, dh, dt, presence) = (
                    row[0], row[1], row[2], row[3], row[4], row[5], row[6], row[7], row[8], row[9],
                );
                println!(
                    "  level {level:.0}: {texels:>8.0} texels · CPU {cpu_us:.2} µs a texel \
                     ({:.0} ms) · placed in {axes:.2} ms · device {med:.2} ms ({lo:.2}–{hi:.2}), \
                     {:.4} µs a texel · |Δheight| {dh:.5} m · |Δtrust| {dt:.2e} · ground-or-none \
                     differs at {presence:.0}",
                    cpu_us * texels / 1e3,
                    med * 1e3 / texels,
                );
                cpu_ms += cpu_us * texels / 1e3;
                dev_ms += med;
                axes_ms += axes;
                assert_eq!(
                    presence, 0.0,
                    "level {level}: the device and the CPU disagree on where there is ground"
                );
                assert!(
                    dt <= trust_bound,
                    "level {level}: trust differs by {dt:e}, bound {trust_bound:e}"
                );
                assert!(
                    dh <= height_bound,
                    "level {level}: height differs by {dh} m, bound {height_bound} m"
                );
            }
            println!(
                "  every level: CPU {cpu_ms:.0} ms · device {dev_ms:.1} ms and {axes_ms:.1} ms \
                 of placing on the CPU"
            );
        }
    }

    /// ★ **THE RINGS AT A POINT AND THE SLOPE OF THEIR SURFACE, ON THE DEVICE, ARE THE CPU'S
    /// TEXEL FOR TEXEL** (docs/74 §10; docs/46 row 115). The window over Kamchatka at three
    /// altitudes, real tiles, every level: `rings.wgsl`'s `cs_point` against
    /// `TileStore::stack_at` and `TileStore::stack_slope`, the text the ground things stand on
    /// reads its slope from.
    ///
    /// Asserted, each bound from `f32` arithmetic on these inputs and none measured:
    ///
    /// * **which rings are in the stack** agrees at every texel the device carries (a stack
    ///   deeper than four rings is the CPU's to ask, and is counted);
    /// * **a weight** within `24 × 2⁻²⁴`, **trust** within seven of those (the bound of the
    ///   gate above);
    /// * **the feature size** within `7 × (weight bound) × ln(raster step / 1 m) + 2⁻¹⁶` in
    ///   its logarithm: a product of powers of the weights, and a device's `pow` is
    ///   `exp2(y · log2 x)` at 3 and `3 + 2|x|` units in the last place, under 2⁻¹⁶ over the
    ///   fourteen octaves between a pixel and the raster;
    /// * **a slope is present or absent** at the same texels: a neighbour's place is the
    ///   point's, worked out in `f64`, and an offset;
    /// * **the slope** within `2 × h / run + 2 × (2⁻¹⁶ + 2⁻²²) × G / p + 3 × 2⁻¹⁶ × H / (p × px)
    ///   + 2⁻¹⁶ × slope`: `h` is the height bound of the gate above (a neighbour's height),
    ///   two of them over twice the baseline `run` on each axis; the baseline's own `pow`
    ///   and its offset's rounding move a neighbour by that share of its offset, which over
    ///   the finest pixel `p` is at most that share of the steepest pixel slope `G / p`, and
    ///   move its weights by that share of a tile, times 1.5 and the range `2H`; and the
    ///   division by the baseline.
    ///
    /// `#[ignore]`: needs a GPU and the tiles.
    #[test]
    #[ignore]
    fn the_rings_at_a_point_and_their_slope_on_the_device_are_the_cpus() {
        let (lat, lon) = (54.34f64, 158.23f64);
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        for alt in [60_000.0f64, 7_000.0, 600.0] {
            let (json, lm, ev, lc) = shipped_earth();
            let mut terra =
                pollster::block_on(app::Terra::headless(320, 200)).expect("headless Terra");
            terra
                .load_world(
                    &json,
                    &lm.data,
                    lm.w as u32,
                    lm.h as u32,
                    &ev.data,
                    ev.w as u32,
                    ev.h as u32,
                    &lc.data,
                    lc.w as u32,
                    lc.h as u32,
                )
                .expect("the shipped Earth loads");
            terra.set_alt_bounds(0.05, 8.0e10);
            terra.set_epoch_sun_over_lon(lon);
            terra.set_draw_flora(false);
            terra.place_camera(lat, lon, alt, 0.0, -1.5);
            land_the_tiles(&mut terra, &cache);
            use crate::terra::rings_gpu::{POINT_POW_BOUND, POINT_WEIGHT_BOUND};
            let weight_bound = POINT_WEIGHT_BOUND;
            let trust_bound = 7.0 * weight_bound;
            let pow_bound = POINT_POW_BOUND;
            let report = terra.point_rings_on_device(5);
            assert!(report.len() > 12, "no window in hand at {alt} m");
            let base_bound = trust_bound * 19_500.0f64.ln() + pow_bound;
            println!(
                "{alt:.0} m over Kamchatka on {}: steepest pixel step {:.0} m, greatest height \
                 {:.0} m, tiles {:.0} pixels a side",
                terra.adapter_name(),
                report[0],
                report[1],
                report[2],
            );
            for row in report[12..].chunks(12) {
                println!(
                    "  level {:.0}: {:>8.0} texels · CPU {:.2} µs a texel ({:.0} ms) · placed in \
                     {:.2} ms · device {:.2} ms · |Δtrust| {:.2e} · |Δweight| {:.2e} · |Δln \
                     feature| {:.2e} · slope-or-none differs at {:.0} · |Δslope| {:.2e}, {:.3} \
                     of its bound · not carried {:.0}",
                    row[0],
                    row[1],
                    row[2],
                    row[2] * row[1] / 1e3,
                    row[3],
                    row[4],
                    row[5],
                    row[6],
                    row[7],
                    row[8],
                    row[9],
                    row[10],
                    row[11],
                );
                let level = row[0];
                assert!(
                    row[5] <= trust_bound,
                    "level {level}: trust differs by {:e}",
                    row[5]
                );
                assert!(
                    row[6] <= weight_bound,
                    "level {level}: a weight differs by {:e}",
                    row[6]
                );
                assert!(
                    row[7] <= base_bound,
                    "level {level}: the feature size differs by {:e} in its logarithm, bound \
                     {base_bound:e}",
                    row[7]
                );
                assert_eq!(
                    row[8], 0.0,
                    "level {level}: a slope on one side and none on the other"
                );
                assert!(
                    row[10] <= 1.0,
                    "level {level}: a slope is {} of its bound",
                    row[10]
                );
                assert!(
                    row[11] <= 0.01 * row[1],
                    "level {level}: {} texels the device does not carry",
                    row[11]
                );
            }
        }
    }

    /// ★★ **THE PATCH ARRIVES IN SLICES, AND NO FRAME PAYS MORE THAN ONE** (docs/46 row 95). The
    /// patch over 7 km of Kamchatka is built with the engine's own per-frame slice, frame after
    /// frame, every frame's share measured; then the same patch is built unbounded in a second
    /// engine and the two are compared texel for texel at every level. Asserted: no frame spent more
    /// than the slice plus the bounded overrun (one chunk of samples past the deadline, and the
    /// clock's resolution); the build took many frames; the sliced patch equals the unbounded one
    /// exactly; the finest texel is no coarser than the tiles' pixel. Printed: the window, frames,
    /// texels and µs per texel — the price docs/73 §7 carries. `#[ignore]`: needs a GPU and the tiles.
    #[test]
    #[ignore]
    fn the_patch_arrives_in_slices_and_no_frame_pays_more_than_one() {
        let (lat, lon, alt) = (54.34f64, 158.23f64, 7000.0f64);
        let cache = std::env::var("TILE_CACHE").unwrap_or_else(|_| "/tmp/terrarium-tiles".into());
        std::fs::create_dir_all(&cache).expect("a tile cache directory");
        let slice_ms = 3.0;
        let open = |slice: f64| {
            let (json, lm, ev, lc) = shipped_earth();
            let mut terra =
                pollster::block_on(app::Terra::headless(320, 200)).expect("headless Terra");
            terra
                .load_world(
                    &json,
                    &lm.data,
                    lm.w as u32,
                    lm.h as u32,
                    &ev.data,
                    ev.w as u32,
                    ev.h as u32,
                    &lc.data,
                    lc.w as u32,
                    lc.h as u32,
                )
                .expect("the shipped Earth loads");
            terra.set_alt_bounds(0.05, 8.0e10);
            terra.set_epoch_sun_over_lon(lon);
            terra.set_draw_flora(false);
            terra.set_appearance_slice_ms(slice);
            terra.place_camera(lat, lon, alt, 0.0, -1.5);
            terra
        };
        let mut sliced = open(slice_ms);
        land_the_tiles_unfinished(&mut sliced, &cache);
        if std::env::var("SURFACE_COST").is_ok() {
            sliced.finish_appearance();
            for f in [9.5, 19.1, 76.0, 305.0, 2440.0] {
                let c = sliced.surface_cost_us(lat, lon, 0.08, 300, f);
                println!("   with relief {:.2} · point stack {:.2} · point field {:.2} · stack+slopes {:.2}", c[4], c[5], c[6], c[7]);
                println!(
                    "a sample over {f:>6.1} m: field {:.2} µs · rings {:.2} · the surface rule \
                     {:.2} · with its appearance {:.2}",
                    c[0], c[1], c[2], c[3]
                );
            }
        }
        let (mut frames, mut max_slice, mut sum_slice) = (0u32, 0.0f64, 0.0f64);
        let mut slices: Vec<(f64, usize)> = Vec::new();
        while sliced.appearance_pending() {
            sliced.render().expect("a frame");
            let (ms, n) = sliced.appearance_last_slice();
            frames += 1;
            max_slice = max_slice.max(ms);
            sum_slice += ms;
            slices.push((ms, n));
            assert!(frames < 200_000, "the patch never finishes");
        }
        let shown: Vec<String> = slices
            .iter()
            .take(12)
            .map(|(ms, n)| format!("{ms:.1}ms/{n}"))
            .collect();
        let worst = slices
            .iter()
            .cloned()
            .fold((0.0f64, 0usize), |a, b| if b.0 > a.0 { b } else { a });
        println!(
            "patch slices (ms/texels): first {} · worst {:.1} ms building {} texels",
            shown.join(" "),
            worst.0,
            worst.1
        );
        let cost = sliced.appearance_cost();
        let us_per_texel = cost[0] * 1000.0 / cost[1].max(1.0);
        let (w, h, levels, texel_m) = sliced.appearance_patch_shape().expect("a patch");
        let px_m = sliced.tile_pixel_m().expect("tiles held");
        println!(
            "patch in slices @ 7 km over Kamchatka: {w}x{h} texels, {levels} levels, finest texel \
             {texel_m:.1} m against a {px_m:.1} m tile pixel · {} texels built over {frames} frames · \
             {sum_slice:.0} ms of build, {us_per_texel:.2} µs/texel · largest frame share \
             {max_slice:.2} ms against a {slice_ms:.1} ms slice",
            cost[1]
        );
        // What a slice may overrun by: one chunk of samples past the deadline (the deadline is
        // looked at every chunk), and the clock's own resolution.
        let overrun_ms =
            1.0 + 2.0 * crate::terra::pyramid::BUILD_CHUNK as f64 * us_per_texel / 1000.0;
        assert!(
            max_slice <= slice_ms + overrun_ms,
            "a frame spent {max_slice:.2} ms on the patch; the slice is {slice_ms} ms and the \
             overrun bound {overrun_ms:.2} ms"
        );
        assert!(
            frames > 3,
            "the build took {frames} frames — it was not sliced"
        );
        // ★ THE TOTAL, not only the frame's share (2026-11-23). A per-frame bound is blind to
        // work done twice: the release of 2026-11-17 kept every frame inside its slice and
        // built 7.3 M texels for this 1.57 M-texel window in the browser (50 s to a finished
        // patch against 6.5 s before), because a coarse ring was integrated across the window
        // before the finer ring that answers there had landed, and every smoothing band built
        // its ground again. A texel is built once, when what it is built from has stopped
        // changing; the allowance is the one-texel rim a tile's rect shares with its neighbour
        // to the west and to the south.
        let window_texels = w as f64 * h as f64;
        println!(
            "texels built / texels in the window: {:.2} ({} / {window_texels})",
            cost[1] / window_texels,
            cost[1]
        );
        // Since row 104 ground is sampled coarse to fine: once at EACH level, a quarter of
        // the texels each step up, so the whole is at most 4/3 of the window (measured 1.34
        // with the rims). Still once per level: the same allowance on that total.
        assert!(
            cost[1] <= 1.10 * (4.0 / 3.0) * window_texels,
            "the build integrated {} texels for a window of {window_texels} — ground was built \
             more than once a level",
            cost[1]
        );
        assert_reaches_the_data(w, h, texel_m, px_m);
        // Unbounded, in a second engine: the same patch, texel for texel, at every level.
        let mut whole = open(0.0);
        land_the_tiles(&mut whole, &cache);
        for _ in 0..3 {
            whole.render().expect("a frame");
        }
        assert!(!whole.appearance_pending());
        assert_eq!(
            whole.appearance_patch_shape(),
            Some((w, h, levels, texel_m))
        );
        let m_per_deg_lat = std::f64::consts::PI * crate::planet::earth().radius() / 180.0;
        let mut compared = 0usize;
        for l in 0..levels {
            for j in -12..=12 {
                for i in -12..=12 {
                    let la = lat + (j as f64 * 400.0) / m_per_deg_lat;
                    let lo = lon + (i as f64 * 400.0) / (m_per_deg_lat * lat.to_radians().cos());
                    let a = sliced.appearance_patch_level_at(l, la, lo);
                    let b = whole.appearance_patch_level_at(l, la, lo);
                    assert_eq!(
                        a.is_some(),
                        b.is_some(),
                        "level {l} covers ({la}, {lo}) in one build only"
                    );
                    if let (Some(a), Some(b)) = (a, b) {
                        assert_eq!(a.0, b.0, "level {l} albedo at ({la:.4}, {lo:.4})");
                        assert_eq!(a.1, b.1, "level {l} sigma at ({la:.4}, {lo:.4})");
                        assert_eq!(a.2, b.2, "level {l} material at ({la:.4}, {lo:.4})");
                        compared += 1;
                    }
                }
            }
        }
        assert!(compared > 100, "compared {compared} texel reads");
        println!(
            "sliced and unbounded builds agree at {compared} texel reads over {levels} levels"
        );
    }

    /// ★★★ **THE IMPACT MEETS SOMETHING** — the exact sentence docs/46 row 57 said was false.
    ///
    /// The chain, end to end, natively: a swarm is released, its fragments fly, one ARRIVES, the
    /// arrival's energy is debited through the plants standing where it lands, what broke is remembered
    /// as a divergence, and the next frame does not draw it. Every link existed before today and none
    /// of them were joined.
    ///
    /// This asserts on the MODEL — how many plants the impact broke and how many divergences are
    /// remembered — rather than on pixels, because that is what the row is about. The picture is the
    /// rig's job.
    ///
    /// `#[ignore]`: needs a GPU.
    #[test]
    #[ignore]
    fn a_shot_breaks_the_grass_it_lands_in() {
        let (json, lm, ev, lc) = shipped_earth();
        let mut terra = pollster::block_on(app::Terra::headless(320, 200)).expect("headless Terra");
        terra
            .load_world(
                &json,
                &lm.data,
                lm.w as u32,
                lm.h as u32,
                &ev.data,
                ev.w as u32,
                ev.h as u32,
                &lc.data,
                lc.w as u32,
                lc.h as u32,
            )
            .expect("the shipped Earth loads");
        terra.set_alt_bounds(0.05, 8.0e10);
        terra.set_epoch_sun_over_lon(-9.45);
        terra.place_camera(53.10, -9.45, 1.5, 0.0, -0.10);
        for _ in 0..4 {
            terra.render().expect("a frame");
        }
        let before = terra.flora_count();
        assert!(before > 0, "there is a meadow to hit");
        assert_eq!(
            terra.flora_damage_remembered(),
            0,
            "and nothing has happened to it yet"
        );

        // ★ A CANNON, not a meteor, and the reason is measured: a swarm is released 500 km up and
        // needs about a minute of flight, while this headless loop advances on WALL-CLOCK dt and covers
        // roughly two milliseconds a frame — 4,000 frames is eight seconds, so nothing ever arrived. A
        // 24-pounder at 20° lands in a few seconds and travels the identical `flight::Flight` path to
        // the identical `flight::Arrival`. The chain under test is the same; only the flight is shorter.
        terra.emplace_cannon(0.0);
        // Nearly flat, so the shot is down in ~2 s of flight rather than the ~31 s a 20° arc
        // takes: this loop advances on wall-clock dt and covers about a second per thousand frames.
        let muzzle = terra.fire_cannon(0.0, 1.0);
        assert!(muzzle > 100.0, "the gun fired: {muzzle:.0} m/s");
        let mut landed = false;
        for _ in 0..8000 {
            terra.render().expect("a frame");
            if terra.flora_damage_remembered() > 0 {
                landed = true;
                break;
            }
        }
        assert!(
            landed,
            "nothing ever arrived — {} still in flight",
            terra.flight_count()
        );
        let remembered = terra.flora_damage_remembered();
        println!(
            "round shot: {remembered} plants remembered as changed; {before} were standing in the \
             camera's own view when it fired"
        );
        assert!(
            remembered > 0,
            "the impact must break something it lands in"
        );

        // ★ THE TWO COUNTS ARE DIFFERENT POPULATIONS, and comparing them is a mistake this test made
        // first time round. `flora_count` is what the RENDERER resolved near the camera; the shot lands
        // hundreds of metres away and meets the plants inside ITS OWN footprint, which the engine's
        // crater law sizes. So `remembered` may exceed `before` without anything being wrong — and
        // asserting otherwise measured the camera instead of the impact.
        //
        // What IS worth pinning is the scalability law: an untouched meadow costs NOTHING (asserted
        // above, before the gun fired) and only what an impact actually reached is paid for. The
        // footprint's own scan is bounded, so this is bounded with it.
        assert!(
            remembered <= 4_000,
            "one shot must not make a continent individual: {remembered} remembered"
        );
    }
}
