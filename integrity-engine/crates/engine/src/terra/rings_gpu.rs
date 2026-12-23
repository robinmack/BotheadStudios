//! **The rings' answer, computed on the device** (docs/74) — the first part of the surface rule
//! to be evaluated there for the picture of the ground.
//!
//! The rule is [`TileStore::stack_over`](super::tiles::TileStore::stack_over), and physics
//! asks it on the CPU in `f64`; nothing here is read by physics. This pass computes the same
//! `(height, trust)` for a whole grid of points in one dispatch, from the store laid out flat
//! ([`DeviceRings`]) and the points' places in each ring worked out in `f64`
//! ([`DeviceAxes`]). The shader is `shaders/rings.wgsl`.

use super::tiles::{DeviceAxes, DeviceRings};
use wgpu::util::DeviceExt;

/// The pipeline; made once.
pub struct RingsPass {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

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
        RingsPass { pipeline, layout }
    }

    /// The store's rings, uploaded.
    pub fn upload(&self, device: &wgpu::Device, rings: &DeviceRings) -> RingsOnDevice {
        let grids: Vec<[u32; 4]> = rings
            .grids
            .iter()
            .map(|&[_, _, gw, gh, off]| [gw, gh, off, 0])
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
