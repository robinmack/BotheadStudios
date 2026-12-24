//! **The rings' answer, computed on the device** (docs/74) — the first part of the surface rule
//! to be evaluated there for the picture of the ground.
//!
//! The rule is [`TileStore::stack_over`](super::tiles::TileStore::stack_over), and physics
//! asks it on the CPU in `f64`; nothing here is read by physics. This pass computes the same
//! `(height, trust)` for a whole grid of points in one dispatch, from the store laid out flat
//! ([`DeviceRings`]) and the points' places in each ring worked out in `f64`
//! ([`DeviceAxes`]). The shader is `shaders/rings.wgsl`.

use super::tiles::{DeviceAxes, DevicePointAxes, DeviceRings, TileId, TileStore};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use wgpu::util::DeviceExt;

/// The pipeline; made once.
pub struct RingsPass {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    point_pipeline: wgpu::ComputePipeline,
    point_layout: wgpu::BindGroupLayout,
}

/// One grid of points bound for [`RingsPass::record_point`]: the rings AT each point and the
/// slope of their surface there (docs/74 §10).
pub struct PointRun {
    bind: wgpu::BindGroup,
    /// `w × h` times [`POINT_FLOATS`] of `f32`: trust, feature size, slope (−1 for none),
    /// which rings are in the stack, and the first four of their weights.
    pub answer: wgpu::Buffer,
    w: u32,
    h: u32,
}

/// The `f32`s a texel of a [`PointRun`]'s answer holds.
pub const POINT_FLOATS: usize = 12;
/// The weights a [`PointRun`]'s answer carries; a stack of more rings is the CPU's to ask.
pub const POINT_WEIGHTS: usize = 4;

/// A store's rings on the device; made when the tiles held change.
pub struct RingsOnDevice {
    grids: wgpu::Buffer,
    cells: wgpu::Buffer,
    pixels: wgpu::Buffer,
    n_rings: u32,
}

/// One grid of points bound for a dispatch: its bind group and the buffer the answer lands in.
pub struct RingsRun {
    bind: wgpu::BindGroup,
    /// `w × h` pairs of `f32`: height over a raster of 0, and trust.
    pub answer: wgpu::Buffer,
    w: u32,
    h: u32,
}

fn storage(device: &wgpu::Device, label: &str, bytes: &[u8]) -> wgpu::Buffer {
    // A binding may not be empty: an empty table is one zero entry nothing reads.
    let zero = [0u8; 16];
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: if bytes.is_empty() { &zero } else { bytes },
        usage: wgpu::BufferUsages::STORAGE,
    })
}

impl RingsPass {
    pub fn new(device: &wgpu::Device) -> RingsPass {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rings"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../../../../shaders/rings.wgsl").into()),
        });
        let entry = |binding: u32, ty: wgpu::BufferBindingType| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let read = wgpu::BufferBindingType::Storage { read_only: true };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rings-layout"),
            entries: &[
                entry(0, wgpu::BufferBindingType::Uniform),
                entry(1, read),
                entry(2, read),
                entry(3, read),
                entry(4, read),
                entry(5, read),
                entry(6, wgpu::BufferBindingType::Storage { read_only: false }),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rings-pipeline-layout"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("rings"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some("cs_rings"),
            compilation_options: Default::default(),
            cache: None,
        });
        let point_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rings-point-layout"),
            entries: &[
                entry(1, read),
                entry(2, read),
                entry(3, read),
                entry(4, read),
                entry(5, read),
                wgpu::BindGroupLayoutEntry {
                    binding: 7,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: wgpu::BufferSize::new(48),
                    },
                    count: None,
                },
                entry(8, read),
                entry(9, read),
                entry(10, read),
                entry(11, wgpu::BufferBindingType::Storage { read_only: false }),
            ],
        });
        let point_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("rings-point-pipeline-layout"),
                bind_group_layouts: &[&point_layout],
                push_constant_ranges: &[],
            });
        let point_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("rings-point"),
            layout: Some(&point_pipeline_layout),
            module: &shader,
            entry_point: Some("cs_point"),
            compilation_options: Default::default(),
            cache: None,
        });
        RingsPass {
            pipeline,
            layout,
            point_pipeline,
            point_layout,
        }
    }

    /// Bind one grid of `w × h` points for the rings at the point and their slope.
    /// `raster_step_m` is the coarsest datum's step, the feature size beneath the last ring.
    pub fn bind_point(
        &self,
        device: &wgpu::Device,
        on: &RingsOnDevice,
        point: &DevicePointAxes,
        w: u32,
        h: u32,
        raster_step_m: f64,
    ) -> PointRun {
        let mut params = [0u8; 48];
        params[..12].copy_from_slice(bytemuck::cast_slice(&[w, h, on.n_rings]));
        params[16..20].copy_from_slice(bytemuck::bytes_of(&(raster_step_m as f32)));
        let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("rings-point-params"),
            contents: &params,
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let cols = storage(
            device,
            "rings-point-cols",
            bytemuck::cast_slice(&point.cols),
        );
        let rows = storage(
            device,
            "rings-point-rows",
            bytemuck::cast_slice(&point.rows),
        );
        let lat = storage(device, "rings-point-lat", bytemuck::cast_slice(&point.lat));
        let size = u64::from(w) * u64::from(h) * (POINT_FLOATS as u64 * 4);
        let answer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rings-point-answer"),
            size: size.max(32),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        // No footprint is asked on this path: its tables are one zero entry nothing reads.
        let none = storage(device, "rings-point-no-footprint", &[]);
        let buffers: [(u32, &wgpu::Buffer); 10] = [
            (1, &on.grids),
            (2, &on.cells),
            (3, &on.pixels),
            (4, &none),
            (5, &none),
            (7, &params),
            (8, &cols),
            (9, &rows),
            (10, &lat),
            (11, &answer),
        ];
        let entries: Vec<wgpu::BindGroupEntry> = buffers
            .iter()
            .map(|(i, b)| wgpu::BindGroupEntry {
                binding: *i,
                resource: if *i == 7 {
                    wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: b,
                        offset: 0,
                        size: wgpu::BufferSize::new(48),
                    })
                } else {
                    b.as_entire_binding()
                },
            })
            .collect();
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rings-point-bind"),
            layout: &self.point_layout,
            entries: &entries,
        });
        PointRun { bind, answer, w, h }
    }

    /// Record the dispatch for one grid bound by [`Self::bind_point`].
    pub fn record_point(&self, enc: &mut wgpu::CommandEncoder, run: &PointRun) {
        let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("rings-point"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.point_pipeline);
        pass.set_bind_group(0, &run.bind, &[0]);
        pass.dispatch_workgroups(run.w.div_ceil(8), run.h.div_ceil(8), 1);
    }

    /// The store's rings, uploaded.
    pub fn upload(&self, device: &wgpu::Device, rings: &DeviceRings) -> RingsOnDevice {
        let grids: Vec<[u32; 4]> = rings
            .grids
            .iter()
            .zip(&rings.zooms)
            .map(|(&[_, _, gw, gh, off], &z)| [gw, gh, off, z])
            .collect();
        RingsOnDevice {
            grids: storage(device, "rings-grids", bytemuck::cast_slice(&grids)),
            cells: storage(device, "rings-cells", bytemuck::cast_slice(&rings.cells)),
            pixels: storage(device, "rings-pixels", bytemuck::cast_slice(&rings.pixels)),
            n_rings: rings.zooms.len() as u32,
        }
    }

    /// Bind one grid of `w × h` points, described by `axes`.
    pub fn bind(
        &self,
        device: &wgpu::Device,
        on: &RingsOnDevice,
        axes: &DeviceAxes,
        w: u32,
        h: u32,
    ) -> RingsRun {
        let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("rings-params"),
            contents: bytemuck::cast_slice(&[w, h, on.n_rings, 0u32]),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let cols = storage(device, "rings-cols", bytemuck::cast_slice(&axes.cols));
        let rows = storage(device, "rings-rows", bytemuck::cast_slice(&axes.rows));
        let answer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rings-answer"),
            size: (u64::from(w) * u64::from(h) * 8).max(8),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let buffers = [
            &params, &on.grids, &on.cells, &on.pixels, &cols, &rows, &answer,
        ];
        let entries: Vec<wgpu::BindGroupEntry> = buffers
            .iter()
            .enumerate()
            .map(|(i, b)| wgpu::BindGroupEntry {
                binding: i as u32,
                resource: b.as_entire_binding(),
            })
            .collect();
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rings-bind"),
            layout: &self.layout,
            entries: &entries,
        });
        RingsRun { bind, answer, w, h }
    }

    /// Record the dispatch for one bound grid.
    pub fn record(&self, enc: &mut wgpu::CommandEncoder, run: &RingsRun) {
        let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("rings"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &run.bind, &[]);
        pass.dispatch_workgroups(run.w.div_ceil(8), run.h.div_ceil(8), 1);
    }
}

/// Read a bound grid's answer back, blocking: `(height, trust)` row-major. For gates and
/// measurement only; a frame never waits on the device.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_answer(device: &wgpu::Device, queue: &wgpu::Queue, run: &RingsRun) -> Vec<[f32; 2]> {
    let size = u64::from(run.w) * u64::from(run.h) * 8;
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("rings-readback"),
        size: size.max(8),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    enc.copy_buffer_to_buffer(&run.answer, 0, &staging, 0, size.max(8));
    queue.submit(std::iter::once(enc.finish()));
    let slice = staging.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::Maintain::Wait);
    let out =
        bytemuck::cast_slice::<u8, [f32; 2]>(&slice.get_mapped_range()[..size as usize]).to_vec();
    staging.unmap();
    out
}

/// Read a [`PointRun`]'s answer back, blocking: [`POINT_FLOATS`] a texel, row-major. For gates
/// and measurement only; a frame never waits on the device.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_point(device: &wgpu::Device, queue: &wgpu::Queue, run: &PointRun) -> Vec<f32> {
    let size = (u64::from(run.w) * u64::from(run.h) * (POINT_FLOATS as u64 * 4)).max(32);
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("rings-point-readback"),
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    enc.copy_buffer_to_buffer(&run.answer, 0, &staging, 0, size);
    queue.submit(std::iter::once(enc.finish()));
    let slice = staging.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::Maintain::Wait);
    let n = run.w as usize * run.h as usize * POINT_FLOATS;
    let out = bytemuck::cast_slice::<u8, f32>(&slice.get_mapped_range()[..n * 4]).to_vec();
    staging.unmap();
    out
}

/// How far a ring's weight on the device may stand from the CPU's: a smoothstep (slope at most
/// 1.5) of a distance carried through a subtraction, a length, a reciprocal, three squarings
/// and three square roots, 16 units in the last place of an `f32` at most.
pub const POINT_WEIGHT_BOUND: f64 = 24.0 / 16_777_216.0;
/// How far a device's `pow` may stand from the true power, as a share of it, over the
/// fourteen octaves between a metre and a raster's step: `exp2(y · log2 x)` at 3 and
/// `3 + 2|x|` units in the last place.
pub const POINT_POW_BOUND: f64 = 1.0 / 65_536.0;

/// **How far the device's slope of the rings' surface may stand from the CPU's**
/// ([`TileStore::stack_slope`](super::tiles::TileStore::stack_slope)), derived from `f32`
/// arithmetic and not measured: `run_m` the baseline, `slope` the CPU's answer, `pixel_m` the
/// finest ring's pixel there, `step_m` the steepest step between neighbouring pixels of any
/// tile held, `high_m` the greatest height, `tile_px` the pixels a side of a tile.
///
/// * a neighbour's height is within `h = 2 × px × 2⁻²³ × G + 16 × 2⁻²⁴ × H + 7 × (weight
///   bound) × 2H` (where a tap lands, the sums' rounding, the weights' share of the range:
///   the bound of the footprint gate), and the slope is two of them over twice the baseline
///   on each axis: `2 h / run`;
/// * the baseline is a `pow` of the weights and its offset is rounded once more, so a
///   neighbour stands off by `2⁻¹⁶ + 2⁻²²` of its offset: over the finest pixel that is at
///   most that share of the steepest pixel slope `G / p` on each axis, and it moves the
///   neighbour's weights by that share of a tile, times 1.5 and the range `2H`;
/// * the division by the baseline, `2⁻¹⁶` of the slope.
pub fn point_slope_bound(
    run_m: f64,
    slope: f64,
    pixel_m: f64,
    step_m: f64,
    high_m: f64,
    tile_px: f64,
) -> f64 {
    let ulp = 2.0f64.powi(-24);
    let h = 2.0 * tile_px * 2.0 * ulp * step_m
        + 16.0 * ulp * high_m
        + 7.0 * POINT_WEIGHT_BOUND * 2.0 * high_m;
    2.0 * h / run_m
        + 2.0 * (POINT_POW_BOUND + 2.0f64.powi(-22)) * step_m / pixel_m
        + 3.0 * POINT_POW_BOUND * high_m / (pixel_m * tile_px)
        + POINT_POW_BOUND * slope
}

/// **The store kept on a device, tile by tile** (docs/74 §10). Laying the whole store out and
/// sending it again is 70–100 ms each time a tile lands; here a tile has a slot in one
/// buffer, a landing or a band smoothed again writes that tile alone, and the small tables
/// that say which tile lies where are sent whole when the set of tiles changes.
#[derive(Default)]
pub struct RingsSync {
    on: Option<RingsOnDevice>,
    /// The `f32`s a slot holds: the pixels of the largest tile seen.
    slot_floats: u32,
    capacity: u32,
    slots: std::collections::HashMap<TileId, u32>,
    free: Vec<u32>,
    /// Tiles whose surface on the device is not the store's yet.
    pending: Vec<TileId>,
    layout: DeviceRings,
    /// The store's [`TileStore::surface_epoch`] the layout was made at.
    epoch: Option<u64>,
    /// The store needs more than this device gives one buffer: the CPU answers.
    pub too_large: bool,
    /// The buffer of tiles was made anew by the last [`Self::sync`]: every tile is being
    /// written again, and until that is done nothing on the device is the store's.
    pub regrown: bool,
}

impl RingsSync {
    /// **Bring the device toward the store**, writing `budget` tiles at most. True when the
    /// device holds the store as it stands; until then nothing asked of it is the store's
    /// answer. The layout ([`Self::layout`]) is the store's as of this call either way.
    pub fn sync(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        store: &mut TileStore,
        budget: usize,
    ) -> bool {
        if self.too_large {
            return false;
        }
        for id in store.take_device_dirty() {
            if !self.pending.contains(&id) {
                self.pending.push(id);
            }
        }
        let epoch = store.surface_epoch();
        if self.epoch != Some(epoch) || self.on.is_none() {
            let tiles = store.measuring_tiles();
            let held: std::collections::HashSet<TileId> = tiles.iter().map(|t| t.0).collect();
            let gone: Vec<TileId> = self
                .slots
                .keys()
                .filter(|id| !held.contains(id))
                .copied()
                .collect();
            for id in gone {
                if let Some(slot) = self.slots.remove(&id) {
                    self.free.push(slot);
                }
            }
            self.pending.retain(|id| held.contains(id));
            let need_floats = tiles.iter().map(|t| t.1 * t.1).max().unwrap_or(0);
            let fresh = tiles
                .iter()
                .filter(|t| !self.slots.contains_key(&t.0))
                .count();
            let need_slots = (self.slots.len() + fresh) as u32;
            let grown = need_floats > self.slot_floats || need_slots > self.capacity;
            let mut pixels = self.on.as_ref().map(|on| on.pixels.clone());
            if grown || pixels.is_none() {
                self.slot_floats = self.slot_floats.max(need_floats).max(1);
                self.capacity = need_slots.next_power_of_two().max(32).max(self.capacity);
                let bytes = u64::from(self.capacity) * u64::from(self.slot_floats) * 4;
                let limits = device.limits();
                if bytes > u64::from(limits.max_storage_buffer_binding_size)
                    || bytes > limits.max_buffer_size
                    || u64::from(self.capacity) * u64::from(self.slot_floats) > u64::from(u32::MAX)
                {
                    self.too_large = true;
                    self.on = None;
                    return false;
                }
                pixels = Some(device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("rings-pixels-slots"),
                    size: bytes,
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
                self.slots.clear();
                self.free = (0..self.capacity).rev().collect();
                self.pending.clear();
                self.regrown = true;
            }
            for (id, _) in &tiles {
                if !self.slots.contains_key(id) {
                    let slot = self.free.pop().expect("a slot for every tile counted");
                    self.slots.insert(*id, slot);
                    if !self.pending.contains(id) {
                        self.pending.push(*id);
                    }
                }
            }
            let (slots, slot_floats) = (&self.slots, self.slot_floats);
            self.layout = store.device_layout(&mut |id, _| slots.get(&id).map(|s| s * slot_floats));
            let grids: Vec<[u32; 4]> = self
                .layout
                .grids
                .iter()
                .zip(&self.layout.zooms)
                .map(|(&[_, _, gw, gh, off], &z)| [gw, gh, off, z])
                .collect();
            self.on = Some(RingsOnDevice {
                grids: storage(device, "rings-grids", bytemuck::cast_slice(&grids)),
                cells: storage(
                    device,
                    "rings-cells",
                    bytemuck::cast_slice(&self.layout.cells),
                ),
                pixels: pixels.expect("made above"),
                n_rings: self.layout.zooms.len() as u32,
            });
            self.epoch = Some(epoch);
        }
        let Some(on) = self.on.as_ref() else {
            return false;
        };
        let n = budget.min(self.pending.len());
        for id in self.pending.drain(..n) {
            if let (Some(&slot), Some((_, surface))) =
                (self.slots.get(&id), store.device_surface(&id))
            {
                queue.write_buffer(
                    &on.pixels,
                    u64::from(slot) * u64::from(self.slot_floats) * 4,
                    bytemuck::cast_slice(&surface),
                );
            }
        }
        self.pending.is_empty()
    }

    /// The store's layout as of the last [`Self::sync`]: which zooms answer and where their
    /// grids lie, what [`TileStore::device_point_axes`] places a grid of points in.
    pub fn layout(&self) -> &DeviceRings {
        &self.layout
    }

    /// The buffers a dispatch binds, once there are any.
    pub fn on(&self) -> Option<&RingsOnDevice> {
        self.on.as_ref()
    }

    /// The store's epoch the device was last laid out at.
    pub fn epoch(&self) -> Option<u64> {
        self.epoch
    }
}

/// The buffers of one [`PointBatch`], kept and used again: making six buffers for every
/// grid asked was 2–3 ms of a frame now and then (measured natively, docs/74 §10).
pub struct BatchBuffers {
    params: wgpu::Buffer,
    cols: wgpu::Buffer,
    rows: wgpu::Buffer,
    lat: wgpu::Buffer,
    foot_cols: wgpu::Buffer,
    foot_rows: wgpu::Buffer,
    answer: wgpu::Buffer,
    staging: wgpu::Buffer,
    /// What they hold: grids, `pcols` entries, `prows` entries, `plat` entries, points.
    /// The footprint's columns and rows are as many as the point's.
    room: [u64; 5],
}

/// Many grids of points dispatched in one go, with their answer on the way back: asked for
/// in one frame, taken in a later one. A frame never waits on the device.
pub struct PointBatch {
    buffers: BatchBuffers,
    done: Arc<AtomicBool>,
    bytes: u64,
    /// Where each grid's points begin in the answer, in points.
    pub offsets: Vec<usize>,
}

/// The stride of one grid's parameters in a batch's uniform buffer: the alignment a
/// dynamic offset must have.
const PARAMS_STRIDE: u64 = 256;

impl RingsPass {
    /// Dispatch every grid of `grids` (its axes, its width and height in points) in one
    /// pass and ask for the answers back ([`PointBatch::take`]). Buffers come from `pool`
    /// where one is large enough.
    pub fn request_points(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        on: &RingsOnDevice,
        pool: &mut Vec<BatchBuffers>,
        grids: &[(&DevicePointAxes, Option<&DeviceAxes>, u32, u32)],
        raster_step_m: f64,
    ) -> PointBatch {
        let need = [
            grids.len() as u64,
            grids.iter().map(|g| g.0.cols.len() as u64).sum(),
            grids.iter().map(|g| g.0.rows.len() as u64).sum(),
            grids.iter().map(|g| g.0.lat.len() as u64).sum(),
            grids.iter().map(|g| u64::from(g.2) * u64::from(g.3)).sum(),
        ];
        let fits = |b: &BatchBuffers| b.room.iter().zip(&need).all(|(r, n)| r >= n);
        let buffers = match pool.iter().position(fits) {
            Some(i) => pool.swap_remove(i),
            None => {
                let room = need.map(|n| n.max(1).next_power_of_two());
                let make = |label: &str, size: u64, usage: wgpu::BufferUsages| {
                    device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some(label),
                        size,
                        usage,
                        mapped_at_creation: false,
                    })
                };
                let table = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
                let floats = room[4] * (POINT_FLOATS as u64 * 4);
                BatchBuffers {
                    params: make(
                        "rings-batch-params",
                        room[0] * PARAMS_STRIDE,
                        wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    ),
                    cols: make("rings-batch-cols", (room[1] * 8).max(16), table),
                    rows: make("rings-batch-rows", (room[2] * 16).max(16), table),
                    lat: make("rings-batch-lat", (room[3] * 16).max(16), table),
                    foot_cols: make("rings-batch-foot-cols", (room[1] * 8).max(16), table),
                    foot_rows: make("rings-batch-foot-rows", (room[2] * 16).max(16), table),
                    answer: make(
                        "rings-batch-answer",
                        floats.max(32),
                        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                    ),
                    staging: make(
                        "rings-batch-readback",
                        floats.max(32),
                        wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    ),
                    room,
                }
            }
        };
        let mut params = vec![0u8; grids.len() * PARAMS_STRIDE as usize];
        let (mut cols, mut rows, mut lat) = (Vec::<u8>::new(), Vec::<u8>::new(), Vec::<u8>::new());
        // The footprint's tables lie at the point's own offsets: as many entries, or none.
        let (mut foot_cols, mut foot_rows) = (Vec::<u8>::new(), Vec::<u8>::new());
        let mut offsets = Vec::with_capacity(grids.len());
        let mut points = 0usize;
        for (k, (axes, foot, w, h)) in grids.iter().enumerate() {
            let p = &mut params[k * PARAMS_STRIDE as usize..][..48];
            p[..16].copy_from_slice(bytemuck::cast_slice(&[
                *w,
                *h,
                on.n_rings,
                (cols.len() / 8) as u32,
            ]));
            p[16..20].copy_from_slice(bytemuck::bytes_of(&(raster_step_m as f32)));
            p[20..32].copy_from_slice(bytemuck::cast_slice(&[
                (rows.len() / 16) as u32,
                (lat.len() / 16) as u32,
                points as u32,
            ]));
            let foot =
                foot.filter(|f| f.cols.len() == axes.cols.len() && f.rows.len() == axes.rows.len());
            p[32..44].copy_from_slice(bytemuck::cast_slice(&[
                (cols.len() / 8) as u32,
                (rows.len() / 16) as u32,
                u32::from(foot.is_some()),
            ]));
            match foot {
                Some(f) => {
                    foot_cols.extend_from_slice(bytemuck::cast_slice(&f.cols));
                    foot_rows.extend_from_slice(bytemuck::cast_slice(&f.rows));
                }
                None => {
                    foot_cols.resize(foot_cols.len() + axes.cols.len() * 8, 0);
                    foot_rows.resize(foot_rows.len() + axes.rows.len() * 16, 0);
                }
            }
            cols.extend_from_slice(bytemuck::cast_slice(&axes.cols));
            rows.extend_from_slice(bytemuck::cast_slice(&axes.rows));
            lat.extend_from_slice(bytemuck::cast_slice(&axes.lat));
            offsets.push(points);
            points += *w as usize * *h as usize;
        }
        queue.write_buffer(&buffers.params, 0, &params);
        queue.write_buffer(&buffers.cols, 0, &cols);
        queue.write_buffer(&buffers.rows, 0, &rows);
        queue.write_buffer(&buffers.lat, 0, &lat);
        queue.write_buffer(&buffers.foot_cols, 0, &foot_cols);
        queue.write_buffer(&buffers.foot_rows, 0, &foot_rows);
        let bound: [(u32, &wgpu::Buffer); 10] = [
            (1, &on.grids),
            (2, &on.cells),
            (3, &on.pixels),
            (4, &buffers.foot_cols),
            (5, &buffers.foot_rows),
            (7, &buffers.params),
            (8, &buffers.cols),
            (9, &buffers.rows),
            (10, &buffers.lat),
            (11, &buffers.answer),
        ];
        let entries: Vec<wgpu::BindGroupEntry> = bound
            .iter()
            .map(|(i, b)| wgpu::BindGroupEntry {
                binding: *i,
                resource: if *i == 7 {
                    wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: b,
                        offset: 0,
                        size: wgpu::BufferSize::new(48),
                    })
                } else {
                    b.as_entire_binding()
                },
            })
            .collect();
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rings-batch-bind"),
            layout: &self.point_layout,
            entries: &entries,
        });
        let bytes = (points as u64 * (POINT_FLOATS as u64 * 4)).max(32);
        let mut enc =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("rings-batch"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.point_pipeline);
            for (k, (_, _, w, h)) in grids.iter().enumerate() {
                pass.set_bind_group(0, &bind, &[(k as u64 * PARAMS_STRIDE) as u32]);
                pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
            }
        }
        enc.copy_buffer_to_buffer(&buffers.answer, 0, &buffers.staging, 0, bytes);
        queue.submit(std::iter::once(enc.finish()));
        let done = Arc::new(AtomicBool::new(false));
        let flag = done.clone();
        buffers
            .staging
            .slice(..bytes)
            .map_async(wgpu::MapMode::Read, move |r| {
                if r.is_ok() {
                    flag.store(true, Ordering::Release);
                }
            });
        PointBatch {
            buffers,
            done,
            bytes,
            offsets,
        }
    }
}

impl PointBatch {
    /// Whether the answer has come back.
    pub fn is_back(&self) -> bool {
        self.done.load(Ordering::Acquire)
    }

    /// The answers, [`POINT_FLOATS`] a point, each grid row-major from its offset, and the
    /// buffers to use again; the batch itself where the answer has not come back.
    pub fn take(self) -> Result<(Vec<f32>, BatchBuffers), PointBatch> {
        if !self.is_back() {
            return Err(self);
        }
        let out = bytemuck::cast_slice::<u8, f32>(
            &self.buffers.staging.slice(..self.bytes).get_mapped_range(),
        )
        .to_vec();
        self.buffers.staging.unmap();
        Ok((out, self.buffers))
    }
}
