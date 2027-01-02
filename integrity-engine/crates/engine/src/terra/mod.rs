//! docs/43 — worlds-as-data + the `Terra` planet/terrain scene. Pure logic lives here (the world schema, and
//! later the raster sampler, globe mesh, and fly camera — all compile native + wasm). The wasm-bindgen `Terra`
//! scene struct itself lives in `mod app` (lib.rs) so it can reuse that module's render helpers directly.

pub mod appearance;
pub mod canopy; // plants too small to draw, as the share of the ground they hide and how they are lit
pub mod cover; // what covers the surface, as a pyramid of fractions (docs/73 §8.8)
pub mod flora; // what is growing here — a land-cover class resolved into plants
pub mod fly_camera;
pub mod globe_mesh;
pub mod ground_cap;
pub mod heights;
pub mod hydro; // the water rests on the ground: where a surface is water, and at what level
pub mod nest; // rings of coarser windows about the detail window (docs/73 §8.11)
pub mod pyramid; // the ground's appearance per pixel footprint, anchored to the world (docs/73)
pub mod raster;
pub mod rings_gpu; // the rings' answer computed on the device, for the picture (docs/74)
pub mod segment;
pub mod tiles;
pub mod world_def;
