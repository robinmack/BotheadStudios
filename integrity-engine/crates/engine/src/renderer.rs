//! **The renderer, as a thing you can ASK** (docs/68 step 3, first increment).
//!
//! Robin's division: *"the renderer is a separate entity from the core engine; perhaps its realm is
//! light and it handles the raytracing, since particle physics cares little about photons."* The
//! extraction proper is a protocol and, eventually, its own thread or process. This is the piece that
//! has to come first, and the reason is measured rather than argued.
//!
//! ## Why observability is the first thing, not the last
//!
//! Bisecting one defect — Terra's flora meshed at 473,760 indices and producing **zero fragments** —
//! took **nine deploy-and-photograph cycles**, because a photograph was the only instrument available.
//! The engine's `wgpu` is pinned to the webgpu backend, so nothing in-process can make a native device;
//! `tools/gpu-verify` and `tools/sph-verify` are standalone crates with their own `wgpu` and can only
//! run REPLICAS of the shipped code. **The engine could not look at its own GPU state.**
//!
//! Robin, watching that: *"remember my hint about separating the renderer from the engine itself; I
//! think that will add observability opportunities that can help resolve this type of situation
//! faster."* Correct, and under-weighted by me — `docs/68` §6b now carries the count.
//!
//! So the first thing the renderer gains is the ability to answer **"what do you actually hold?"** —
//! about the device, not about the intention.
//!
//! ## The asymmetry this closes
//!
//! Every upload in this engine is a one-way statement: build bytes, hand them to `write_buffer`, hope.
//! [`Uploaded`] records what was *stated* at the moment it was stated, and [`Readback`] fetches what
//! the device *has*. Comparing them is the check that could not be run — and the flora defect is
//! bisected to exactly that comparison: uniform, pipeline and draw all proven good, contents unproven.
//!
//! ## Why a readback is deferred rather than immediate
//!
//! `wgpu::BufferSlice::map_async` completes on the device's own schedule, and in a browser there is no
//! blocking wait — `Device::poll` cannot stall a frame there. So a readback is **requested on one frame
//! and collected on a later one**, which is not a limitation to work around but the honest shape of
//! asking another processor a question. It is also exactly the shape the eventual cross-thread protocol
//! needs, which is why building it now is not throwaway.

use std::sync::{Arc, Mutex};

/// **What was uploaded, recorded where it was uploaded.** Half of the comparison; [`Readback`] is the
/// other half.
///
/// The checksum is a plain sum over bytes rather than anything cryptographic: the question is *"is this
/// the data we sent, or is it zeros/stale?"*, and for that a sum that a buffer of zeros cannot fake is
/// enough. `bytes` and `nonzero` are carried alongside because a zero checksum is ambiguous and a zero
/// `nonzero` count is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Uploaded {
    pub bytes: usize,
    pub checksum: u64,
    /// How many of those bytes were not zero — the statistic that distinguishes "never written" from
    /// "written with something that happens to sum oddly".
    pub nonzero: usize,
}

impl Uploaded {
    /// Describe a slice of bytes at the moment they are handed to the device.
    pub fn of(bytes: &[u8]) -> Uploaded {
        let mut u = Uploaded::default();
        u.add(bytes);
        u
    }

    /// The next `chunk` of the bytes being summed: `of(a ++ b)` is `of(a)` then `add(b)`, so an
    /// upload made in pieces is checked as the one upload it is.
    pub fn add(&mut self, chunk: &[u8]) {
        let at = self.bytes;
        for (k, b) in chunk.iter().enumerate() {
            if *b != 0 {
                self.nonzero += 1;
                self.checksum = self
                    .checksum
                    .wrapping_mul(0x0100_0000_01B3)
                    .wrapping_add(*b as u64 ^ ((at + k) as u64));
            }
        }
        self.bytes += chunk.len();
    }

    /// Does the device hold what we said we sent?
    pub fn matches(&self, other: &Uploaded) -> bool {
        self.bytes == other.bytes
            && self.checksum == other.checksum
            && self.nonzero == other.nonzero
    }

    /// A buffer that was never written reads as this — all zeros, whatever its size.
    pub fn is_blank(&self) -> bool {
        self.nonzero == 0
    }
}

/// A request for what the device holds, delivered later. See the module docs for why it is deferred.
///
/// One request at a time per instance: a second [`Self::request`] before the first is collected
/// replaces it, because the interesting question is always about the current contents.
pub struct Readback {
    staging: Option<wgpu::Buffer>,
    /// Set by the map callback, which runs on the device's schedule and not on ours.
    landed: Arc<Mutex<Option<Uploaded>>>,
    /// What the CPU said it sent, kept beside the request so the comparison needs nothing else.
    claimed: Uploaded,
    label: String,
}

impl Readback {
    /// Ask the device for `bytes` from the start of `source`. `source` must carry `COPY_SRC`.
    ///
    /// The copy is recorded into `encoder`, so it happens in the same submission as the frame — which
    /// means the answer is about the buffer as the frame saw it, not as it was some time afterwards.
    pub fn request(
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        label: &str,
        source: &wgpu::Buffer,
        bytes: u64,
        claimed: Uploaded,
    ) -> Readback {
        // COPY_BUFFER_ALIGNMENT: a mapped read has to start and end on 4 bytes.
        let size = (bytes / 4) * 4;
        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: size.max(4),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encoder.copy_buffer_to_buffer(source, 0, &staging, 0, size.max(4));
        Readback {
            staging: Some(staging),
            landed: Arc::new(Mutex::new(None)),
            claimed,
            label: label.to_string(),
        }
    }

    /// Start the map. Call once, after the submission that carries the copy — mapping a buffer whose
    /// copy has not been submitted is a request about nothing.
    pub fn begin(&self) {
        let Some(staging) = self.staging.as_ref() else {
            return;
        };
        let landed = Arc::clone(&self.landed);
        let slice = staging.slice(..);
        let buf = staging.clone();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            if res.is_ok() {
                let view = buf.slice(..).get_mapped_range();
                *landed.lock().unwrap() = Some(Uploaded::of(&view));
                drop(view);
                buf.unmap();
            }
        });
    }

    /// Has the answer arrived? `None` until the device delivers it.
    pub fn collect(&self) -> Option<Uploaded> {
        *self.landed.lock().unwrap()
    }

    /// **The comparison this type exists for**, as a line a human can read. `None` until the answer
    /// arrives.
    pub fn verdict(&self) -> Option<String> {
        let held = self.collect()?;
        Some(if held.is_blank() && !self.claimed.is_blank() {
            format!(
                "{}: THE DEVICE HOLDS NOTHING — {} bytes claimed with {} non-zero, {} bytes read all zero. \
                 The upload did not land.",
                self.label, self.claimed.bytes, self.claimed.nonzero, held.bytes
            )
        } else if self.claimed.matches(&held) {
            format!(
                "{}: the device holds what was sent ({} bytes, {} non-zero)",
                self.label, held.bytes, held.nonzero
            )
        } else {
            format!(
                "{}: MISMATCH — sent {} bytes/{} non-zero/sum {:x}, device has {} bytes/{} non-zero/sum {:x}",
                self.label,
                self.claimed.bytes,
                self.claimed.nonzero,
                self.claimed.checksum,
                held.bytes,
                held.nonzero,
                held.checksum
            )
        })
    }
}

/// ★★★ **WHERE THE FINISHED FRAME GOES** — the one browser-shaped question in eight and a half
/// thousand lines of scene code, behind two answers (docs/69 §3, docs/52).
///
/// Robin, 2026-08-09: *"I think we need to achieve feature parity then with the native renderer;
/// seems a vital part of the rig, no?"* — after docs/69 admitted that the viewer is the one role in
/// the engine that is barely tested, because both scene structs lived behind
/// `#[cfg(target_arch = "wasm32")]` and a native run could not see them. Everything else was a
/// photograph judged by eye, and the flora defect survived weeks inside exactly that blind spot.
///
/// ★ **MEASURED, and it is the reason this is small**: lifting the `cfg` off `mod app` produced
/// **two** compiler errors, both `SurfaceTarget::Canvas`, which exists only on wasm. `wasm_bindgen`,
/// `web_sys::HtmlCanvasElement` and `JsValue` all compile natively — they are extern declarations.
/// The scenes were already portable; only the swapchain was not. So this is not a port of the
/// renderer, it is one question with a second answer.
///
/// Which is also the shape docs/52 already argued for: *"the engine is not a browser program that
/// happens to compile elsewhere; it is a standalone engine of which the browser is one host."*
pub enum Target {
    /// A swapchain that is PRESENTED to something a human looks at — the browser canvas today, a
    /// native window when one exists.
    Surface(wgpu::Surface<'static>),
    /// An offscreen texture. Nothing to present, and — the point — **readable**, so a native test can
    /// assert on the pixels a scene actually drew instead of a rig photographing them.
    Offscreen(wgpu::Texture),
}

impl Target {
    /// Make an offscreen target of this size and format. `RENDER_ATTACHMENT | COPY_SRC`: drawn into,
    /// then copied out.
    pub fn offscreen(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> Target {
        Target::Offscreen(device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen-frame"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        }))
    }

    /// Point the target at a new size/format. A surface reconfigures its swapchain; an offscreen
    /// texture is replaced, because a texture cannot be resized in place.
    pub fn configure(&mut self, device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) {
        match self {
            Target::Surface(s) => {
                let (held, views) = held_as(config.format, cfg!(target_arch = "wasm32"));
                s.configure(
                    device,
                    &wgpu::SurfaceConfiguration {
                        format: held,
                        view_formats: views,
                        ..config.clone()
                    },
                )
            }
            Target::Offscreen(_) => {
                *self = Target::offscreen(device, config.width, config.height, config.format)
            }
        }
    }

    /// The next frame to draw into. `Err` only where a swapchain can fail (lost, out of date); an
    /// offscreen target has no such state and never fails, which is itself useful in a test.
    pub fn acquire(&self) -> Result<Frame, wgpu::SurfaceError> {
        match self {
            Target::Surface(s) => s.get_current_texture().map(Frame::Swapchain),
            Target::Offscreen(t) => Ok(Frame::Offscreen(t.clone())),
        }
    }

    /// The swapchain, when there is one — what `request_adapter` wants as `compatible_surface`, and
    /// `None` offscreen, which is the correct answer rather than a missing one.
    pub fn surface(&self) -> Option<&wgpu::Surface<'static>> {
        match self {
            Target::Surface(s) => Some(s),
            Target::Offscreen(_) => None,
        }
    }

    /// The colour format and alpha mode to draw in. A swapchain is asked what it can do; an offscreen
    /// texture already knows, because it was made that way.
    pub fn formats(
        &self,
        adapter: &wgpu::Adapter,
    ) -> (wgpu::TextureFormat, wgpu::CompositeAlphaMode) {
        match self {
            Target::Surface(s) => {
                let caps = s.get_capabilities(adapter);
                (
                    drawn_in(&caps.formats, cfg!(target_arch = "wasm32")),
                    caps.alpha_modes[0],
                )
            }
            Target::Offscreen(t) => (t.format(), wgpu::CompositeAlphaMode::Auto),
        }
    }

    /// Is this the readable kind? A native test wants to know before it asks for pixels.
    pub fn texture(&self) -> Option<&wgpu::Texture> {
        match self {
            Target::Offscreen(t) => Some(t),
            Target::Surface(_) => None,
        }
    }
}

/// ★ **THE FORMAT A SWAPCHAIN IS DRAWN IN CARRIES THE DISPLAY'S CURVE, ON A PAGE TOO** (docs/46
/// row 118, 2026-12-28; decided by the Claude on Robin's Mac). Every shader writes
/// tone-mapped LIGHT and leaves the display's curve to the target: natively the target is an
/// sRGB format and the device encodes. A page's canvas offers no sRGB format (`rgba8unorm`,
/// `bgra8unorm`), the first it offered was taken, and the page showed light as codes: darker,
/// every contrast steeper, and not the picture any gate judges (the same ground was code
/// 88 on the page and 159 natively). A canvas is drawn with the curve through a VIEW of the
/// sRGB twin of the format it is held in ([`held_as`]), which is what `page` says to do.
/// Natively a surface that offers an sRGB format is drawn in it, as before.
pub fn drawn_in(offered: &[wgpu::TextureFormat], page: bool) -> wgpu::TextureFormat {
    let first = offered
        .iter()
        .copied()
        .find(|f| f.is_srgb())
        .unwrap_or(offered[0]);
    if page {
        first.add_srgb_suffix()
    } else {
        first
    }
}

/// The format a swapchain drawn in `drawn` is HELD in, and the views it must allow: on a
/// page the format without the curve, viewed with it; natively the format itself.
pub fn held_as(
    drawn: wgpu::TextureFormat,
    page: bool,
) -> (wgpu::TextureFormat, Vec<wgpu::TextureFormat>) {
    let held = drawn.remove_srgb_suffix();
    if page && held != drawn {
        (held, vec![drawn])
    } else {
        (drawn, Vec::new())
    }
}

/// One frame in flight. Holds the texture being drawn into and knows what "done" means for it.
pub enum Frame {
    Swapchain(wgpu::SurfaceTexture),
    Offscreen(wgpu::Texture),
}

impl Frame {
    pub fn view(&self) -> wgpu::TextureView {
        match self {
            // A page's canvas is held without the display's curve and drawn through a view
            // with it ([`held_as`]).
            Frame::Swapchain(s) => s.texture.create_view(&wgpu::TextureViewDescriptor {
                format: Some(drawn_in(
                    &[s.texture.format()],
                    cfg!(target_arch = "wasm32"),
                )),
                ..Default::default()
            }),
            Frame::Offscreen(t) => t.create_view(&wgpu::TextureViewDescriptor::default()),
        }
    }

    /// Finish the frame. A swapchain presents; an offscreen texture simply stays where it is, which
    /// is exactly why it can be read afterwards.
    pub fn present(self) {
        if let Frame::Swapchain(s) = self {
            s.present()
        }
    }
}

/// ★★ **WHAT THE SCENE ACTUALLY DREW**, as bytes on the CPU — the instrument docs/69 §3 says is
/// missing, and the whole reason `Target::Offscreen` exists.
///
/// Native only, and it BLOCKS, which is exactly what a test wants and what a browser cannot have
/// (`Readback` above is the deferred form for that reason). Returns tightly packed RGBA rows: wgpu
/// requires a 256-byte row alignment on the copy, so the padding is stripped here rather than left
/// for every caller to remember.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_frame(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> Vec<u8> {
    read_frame_bytes(device, queue, texture, 4)
}

/// ★ **THE FORMAT OF A FRAME OF LIGHT** (docs/46 row 118; decided by the Claude on Robin's
/// Mac, 2026-12-27). Every fragment shader ends in the display's curve and writes display
/// codes: there is no frame of light in the shipped renderer. A gate that judges light read
/// it by undoing that curve on 8-bit codes, an instrument that can bias near the display's
/// limit. A target of THIS format is drawn by the same shaders with the curve left off
/// ([`display_law`]), and read as light ([`read_frame_light`]). It is an instrument: native,
/// asked for by a gate, and with any other format the shader text is the shipped text.
/// (★ The candidate renderer change it stands in for: one frame of light and one display
/// pass, which would also move every blend from display codes to light.)
pub const LIGHT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The display law a pipeline that draws into `format` is built with: the shipped
/// `tonemap.wgsl`, or for a frame of light ([`LIGHT_FORMAT`]) the light itself.
pub fn display_law(format: wgpu::TextureFormat) -> &'static str {
    if format == LIGHT_FORMAT {
        "fn tonemap(radiance : vec3<f32>) -> vec3<f32> { return radiance; }\n"
    } else {
        include_str!("../../../shaders/tonemap.wgsl")
    }
}

/// A frame of light ([`LIGHT_FORMAT`]) as `[r, g, b, a]` a pixel, row by row.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_frame_light(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
) -> Vec<[f32; 4]> {
    assert_eq!(texture.format(), LIGHT_FORMAT, "not a frame of light");
    // IEEE 754 half precision, exactly.
    let half = |b: u16| -> f32 {
        let (sign, exp, frac) = (b >> 15, (b >> 10) & 0x1f, b & 0x3ff);
        let v = match exp {
            0 => f32::from(frac) * 2f32.powi(-24),
            31 if frac == 0 => f32::INFINITY,
            31 => f32::NAN,
            e => (1.0 + f32::from(frac) / 1024.0) * 2f32.powi(i32::from(e) - 15),
        };
        if sign == 1 {
            -v
        } else {
            v
        }
    };
    read_frame_bytes(device, queue, texture, 8)
        .chunks_exact(8)
        .map(|p| [0, 1, 2, 3].map(|c| half(u16::from_le_bytes([p[c * 2], p[c * 2 + 1]]))))
        .collect()
}

#[cfg(not(target_arch = "wasm32"))]
fn read_frame_bytes(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    bytes_a_pixel: u32,
) -> Vec<u8> {
    let (w, h) = (texture.width(), texture.height());
    let unpadded = (w * bytes_a_pixel) as usize;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize;
    let padded = unpadded.div_ceil(align) * align;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("read-frame"),
        size: (padded * h as usize) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("read-frame"),
    });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded as u32),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(enc.finish()));
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::Maintain::Wait);
    let view = slice.get_mapped_range();
    let mut out = Vec::with_capacity(unpadded * h as usize);
    for row in 0..h as usize {
        out.extend_from_slice(&view[row * padded..row * padded + unpadded]);
    }
    drop(view);
    buffer.unmap();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page's canvas is drawn with the display's curve: whatever it offers, the format
    /// drawn in is an sRGB one, held as its twin without the curve and viewed with it.
    /// Natively what is offered is taken as it was.
    #[test]
    fn a_pages_canvas_is_drawn_with_the_displays_curve() {
        use wgpu::TextureFormat as F;
        for offered in [
            vec![F::Bgra8Unorm, F::Rgba8Unorm, F::Rgba16Float],
            vec![F::Rgba8Unorm, F::Bgra8Unorm],
        ] {
            let drawn = drawn_in(&offered, true);
            assert!(drawn.is_srgb(), "{offered:?} is drawn in {drawn:?}");
            assert_eq!(held_as(drawn, true), (offered[0], vec![drawn]));
            // The view a frame is drawn through is the same format.
            assert_eq!(drawn_in(&[offered[0]], true), drawn);
        }
        assert_eq!(
            drawn_in(&[F::Bgra8Unorm, F::Bgra8UnormSrgb], false),
            F::Bgra8UnormSrgb
        );
        assert_eq!(drawn_in(&[F::Bgra8Unorm], false), F::Bgra8Unorm);
        assert_eq!(
            held_as(F::Bgra8UnormSrgb, false),
            (F::Bgra8UnormSrgb, vec![])
        );
    }

    /// With any target but a frame of light the display law is the shipped file, to the
    /// byte: the instrument changes no shipped shader.
    #[test]
    fn the_display_law_is_the_shipped_one_unless_light_is_asked_for() {
        let shipped = include_str!("../../../shaders/tonemap.wgsl");
        for format in [
            wgpu::TextureFormat::Rgba8UnormSrgb,
            wgpu::TextureFormat::Bgra8UnormSrgb,
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Rgba8Unorm,
        ] {
            assert_eq!(display_law(format), shipped);
        }
        assert_ne!(display_law(LIGHT_FORMAT), shipped);
        assert!(!display_law(LIGHT_FORMAT).contains('/'));
    }

    /// **A blank buffer is distinguishable from a written one, and that is the whole point.** The flora
    /// defect's signature is a correct index count over vertices that are all zero — every triangle
    /// degenerate, zero fragments — and `nonzero` is what tells those apart when a checksum alone
    /// cannot.
    #[test]
    fn nothing_uploaded_reads_as_nothing_and_says_so() {
        let real = Uploaded::of(&[1u8, 0, 3, 9, 0, 200]);
        let blank = Uploaded::of(&[0u8; 6]);
        assert!(!real.is_blank());
        assert!(blank.is_blank(), "all zeros is blank whatever its length");
        assert!(!real.matches(&blank));
        assert_eq!(real.bytes, blank.bytes, "same size, different contents");
    }

    /// **Position-sensitive**, so a permutation is not mistaken for a match — a buffer written with the
    /// right bytes in the wrong order is a different defect and must read as one.
    #[test]
    fn the_same_bytes_in_a_different_order_do_not_match() {
        let a = Uploaded::of(&[1u8, 2, 3, 4]);
        let b = Uploaded::of(&[4u8, 3, 2, 1]);
        assert_eq!(a.nonzero, b.nonzero);
        assert_ne!(a.checksum, b.checksum, "order must change the answer");
        assert!(!a.matches(&b));
    }

    /// And the honest positive: the same bytes match themselves.
    #[test]
    fn what_was_sent_matches_itself() {
        let bytes: Vec<u8> = (0..512u32).map(|i| (i % 251) as u8).collect();
        assert!(Uploaded::of(&bytes).matches(&Uploaded::of(&bytes)));
    }
}

/// **The renderer's declared settings**: choices of presentation, not physics. Nothing in
/// the model reads one, and none is derived; each is named here, once, so that it is
/// changed in one place and never mistaken for a measured quantity (docs/68: the renderer
/// may choose HOW a picture goes from one true state to the next, never WHAT is true).
pub struct Settings {
    /// The seconds over which a far field built in slices takes the place of the one
    /// before it, on the picture's own clock (the wall clock, or the host's word for how
    /// long a frame is shown): the same on a 30 Hz and a 144 Hz display. Chosen, by the
    /// Claude on Robin's Mac under her delegation (2026-12-24); both far fields are the
    /// model's and the picture between them is a straight mix (docs/74 §14).
    pub far_field_arrives_s: f64,
}

pub const SETTINGS: Settings = Settings {
    far_field_arrives_s: 1.0,
};
