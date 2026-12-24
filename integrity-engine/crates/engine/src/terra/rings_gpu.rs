//! **The rings' answer, computed on the device** (docs/74) — the first part of the surface rule
//! to be evaluated there for the picture of the ground.
//!
//! The rule is [`TileStore::stack_over`](super::tiles::TileStore::stack_over), and physics
//! asks it on the CPU in `f64`; nothing here is read by physics. This pass computes the same
//! `(height, trust)` for a whole grid of points in one dispatch, from the store laid out flat
//! ([`DeviceRings`]) and the points' places in each ring worked out in `f64`
//! ([`DeviceAxes`]). The shader is `shaders/rings.wgsl`.

use super::tiles::{DeviceAxes, DevicePointAxes, DeviceRings};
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
pub const POINT_FLOATS: usize = 8;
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
                entry(7, wgpu::BufferBindingType::Uniform),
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
        let mut params = [0u8; 32];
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
        let buffers: [(u32, &wgpu::Buffer); 8] = [
            (1, &on.grids),
            (2, &on.cells),
            (3, &on.pixels),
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
                resource: b.as_entire_binding(),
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
        pass.set_bind_group(0, &run.bind, &[]);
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
