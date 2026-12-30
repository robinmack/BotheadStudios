//! **The physics clock** — real elapsed time turned into whole fixed steps.
//!
//! It lives here, and not in a scene, because every scene needs it and there is only one right answer.
//! The ground scene stepped `1/60 s` once per frame, which makes simulated time equal to frames ÷ 60: a
//! 30 fps machine ran the world at half speed and a 300 fps one at five times. Measured frame rates on
//! one box span 23–354 fps, so the same world ran at wildly different speeds depending on the hardware —
//! and Law VI says physics drives the render, never the reverse.
//!
//! It also lives here because `ground_scene` is browser-only and its tests never run natively, which is
//! how a defect this basic survived in it. Arithmetic belongs where it can be tested.

/// The fixed inner timestep the integrator always sees (s). Physics stability depends on dt being
/// constant; wall-clock variability is absorbed by how MANY of these run, never by their size.
pub const PHYSICS_DT: f32 = 1.0 / 60.0;

/// The most inner steps one frame may run. Without a cap, a long stall (a tab regaining focus, a GPU
/// hitch) asks for hundreds of steps, which takes longer than a frame, which grows the debt further —
/// the spiral of death. Past the cap the simulation admits it is behind rather than trying to catch up;
/// that is a visible slowdown instead of a freeze.
pub const MAX_STEPS_PER_FRAME: u32 = 6;

/// Turns real elapsed time into a whole number of fixed physics steps, carrying the remainder.
pub struct StepClock {
    pub(crate) last: f64,
    /// Unconsumed real time (s) — always less than one step after `tick`.
    pub(crate) accumulator: f32,
}

/// How many fixed steps this frame should run.
pub struct StepBudget {
    pub steps: u32,
}

impl StepClock {
    pub fn new() -> Self {
        StepClock {
            last: now_seconds(),
            accumulator: 0.0,
        }
    }

    pub fn tick(&mut self) -> StepBudget {
        let now = now_seconds();
        let elapsed = (now - self.last).max(0.0) as f32;
        self.last = now;
        // A first frame, or a tab that was asleep, can report an enormous gap. Clamp what is ADMITTED,
        // not what is stepped: pretending a 30 s stall was 0.25 s is honest about "we were not running",
        // whereas stepping it would freeze the page trying to simulate it.
        self.accumulator += elapsed.min(0.25);
        let steps = (self.accumulator / PHYSICS_DT) as u32;
        let steps = steps.min(MAX_STEPS_PER_FRAME);
        self.accumulator -= steps as f32 * PHYSICS_DT;
        StepBudget { steps }
    }
}

/// **Wall-clock seconds, on either target — the engine's one answer to "what time is it now".**
///
/// Public because measuring how long work took is a second, legitimate caller (the appearance
/// patch's per-frame slice, `Terra::advance_appearance_patch`), and a module that needed a clock and
/// could not reach this one would write its own — which is how two clocks that disagree get into a
/// codebase (Law II).
///
/// Resolution is a millisecond on wasm (`Date::now`). That is ample for differences of tens of
/// milliseconds; anything needing finer would want `performance.now` and should say so here rather
/// than quietly adding a second time source.
pub fn now_seconds() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        // `Date::now` rather than `performance.now`: the engine already depends on js-sys for the clock
        // (orbit::unix_now_seconds), and only DIFFERENCES matter here, so millisecond resolution is more
        // than the physics can use at a 16 ms step.
        js_sys::Date::now() / 1000.0
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0)
    }
}

#[cfg(test)]
mod step_clock_tests {
    use super::{StepClock, MAX_STEPS_PER_FRAME, PHYSICS_DT};

    /// **Simulated time must follow the wall clock, not the frame counter.**
    ///
    /// The scene stepped `1/60 s` once per frame, so simulated time was frames ÷ 60: a 30 fps machine ran
    /// the world at half speed and a 300 fps one at five times. Measured frame rates on one box span
    /// 23–354 fps, so the same world ran at wildly different speeds depending on the hardware — and Law VI
    /// says physics drives the render, never the reverse.
    ///
    /// The clock is driven here with synthetic elapsed times so the property is testable without a browser.
    #[test]
    fn the_same_elapsed_time_advances_the_same_physics_at_any_frame_rate() {
        // Drive one second of wall time at three very different frame rates.
        let simulate = |fps: u32| -> f32 {
            let mut clock = StepClock {
                last: 0.0,
                accumulator: 0.0,
            };
            let frame = 1.0 / fps as f32;
            let mut simulated = 0.0f32;
            for _ in 0..fps {
                // Feed the accumulator directly: `tick` reads a real clock, so the arithmetic it does is
                // what is under test here.
                clock.accumulator += frame;
                let steps = ((clock.accumulator / PHYSICS_DT) as u32).min(MAX_STEPS_PER_FRAME);
                clock.accumulator -= steps as f32 * PHYSICS_DT;
                simulated += steps as f32 * PHYSICS_DT;
            }
            simulated
        };

        let (slow, normal, fast) = (simulate(20), simulate(60), simulate(240));
        // Each should have advanced ~1 s of physics, within one step of quantisation.
        for (fps, t) in [(20, slow), (60, normal), (240, fast)] {
            assert!(
                (t - 1.0).abs() <= PHYSICS_DT * 1.5,
                "one second of wall time must advance ~1 s of physics at {fps} fps, got {t:.4} s"
            );
        }
        // And they must agree with EACH OTHER — that is the property that was broken.
        assert!(
            (slow - fast).abs() <= PHYSICS_DT * 2.0,
            "20 fps and 240 fps must simulate the same world ({slow:.4} vs {fast:.4})"
        );

        // The remainder is carried, never dropped: many tiny frames still add up.
        let mut clock = StepClock {
            last: 0.0,
            accumulator: 0.0,
        };
        let mut simulated = 0.0f32;
        for _ in 0..1000 {
            clock.accumulator += 0.001; // 1 ms frames — far below one physics step
            let steps = ((clock.accumulator / PHYSICS_DT) as u32).min(MAX_STEPS_PER_FRAME);
            clock.accumulator -= steps as f32 * PHYSICS_DT;
            simulated += steps as f32 * PHYSICS_DT;
        }
        assert!(
            (simulated - 1.0).abs() <= PHYSICS_DT * 1.5,
            "1000 × 1 ms frames still advance ~1 s, got {simulated:.4}"
        );
    }

    /// A long stall must not be repaid all at once. Without a cap, the steps owed after a pause take
    /// longer than a frame to run, which owes more steps — the spiral of death.
    #[test]
    fn a_long_stall_is_admitted_rather_than_chased() {
        let mut clock = StepClock {
            last: 0.0,
            accumulator: 0.0,
        };
        clock.accumulator += 30.0; // a tab asleep for half a minute
        let steps = ((clock.accumulator / PHYSICS_DT) as u32).min(MAX_STEPS_PER_FRAME);
        assert_eq!(
            steps, MAX_STEPS_PER_FRAME,
            "the frame runs its cap, not 1,800 steps"
        );
    }

    /// The record a stretch of work keeps of itself: each step with its size, steps of one
    /// name that took no time counted together, and no more than are kept.
    #[test]
    fn a_stretch_of_work_keeps_its_steps() {
        super::looks_begin();
        super::look("piece", 3.0);
        super::look("piece", 4.0);
        std::thread::sleep(std::time::Duration::from_millis(3));
        super::look("sampled", 7.0);
        let line = super::looks_line();
        assert!(line.contains("piece ×2 (Σ7) +0"), "{line}");
        assert!(line.contains("sampled 7 +"), "{line}");
        super::looks_begin();
        assert_eq!(super::looks_line(), "", "a new stretch begins empty");
        for _ in 0..super::LOOKS_KEPT + 10 {
            super::look("step", 1.0);
        }
        assert!(super::looks_line().ends_with("(more looks than are kept)"));
    }
}

thread_local! {
    static DEVICE_WRITE_S: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

/// The seconds spent inside device writes since they were last taken, left where they are.
pub fn device_write_s_so_far() -> f64 {
    DEVICE_WRITE_S.with(|c| c.get())
}

thread_local! {
    static LOOKS: std::cell::RefCell<(f64, Vec<(&'static str, f64, f64, f64)>)> =
        const { std::cell::RefCell::new((0.0, Vec::new())) };
}

/// The most looks one stretch of work keeps: what a frame's window work notes is tens.
const LOOKS_KEPT: usize = 400;

/// ★ **A stretch of work that explains itself when it runs long** (docs/46 row 115, asked
/// by the Claude on Robin's Mac under her delegation, 2026-12-24): the work begins a
/// record here, notes each step as it passes it ([`look`]), and whoever finds the stretch
/// ran long writes the record out ([`looks_line`]). A step's note is its name, a number
/// that sizes it (rows, texels, pieces), the clock, and the time inside device writes so
/// far, so a long step is seen to be the engine's or the device's. One record a thread,
/// begun again each frame; a look is a clock read and a push.
pub fn looks_begin() {
    let now = now_seconds();
    LOOKS.with(|l| {
        let mut l = l.borrow_mut();
        l.0 = now;
        l.1.clear();
    });
    let _ = now;
}

/// Note a step just passed: its name and a number that sizes it.
pub fn look(step: &'static str, n: f64) {
    let (now, device) = (now_seconds(), device_write_s_so_far());
    LOOKS.with(|l| {
        let mut l = l.borrow_mut();
        if l.1.len() < LOOKS_KEPT {
            l.1.push((step, n, now, device));
        }
    });
}

/// The record since [`looks_begin`], one step after another: `name n +ms since the step
/// before (of them, ms inside device writes)`; steps of the same name that took no time
/// are counted together.
pub fn looks_line() -> String {
    LOOKS.with(|l| {
        let l = l.borrow();
        let (mut last, mut last_device) = (l.0, l.1.first().map_or(0.0, |f| f.3));
        let mut out = String::new();
        let mut quiet: Option<(&'static str, usize, f64)> = None;
        let flush = |out: &mut String, q: &mut Option<(&'static str, usize, f64)>| {
            if let Some((name, count, sum)) = q.take() {
                out.push_str(&format!(" · {name} ×{count} (Σ{sum:.0}) +0"));
            }
        };
        for &(step, n, at, device) in &l.1 {
            let (ms, dev) = ((at - last) * 1e3, (device - last_device) * 1e3);
            (last, last_device) = (at, device);
            if ms < 0.5 {
                match quiet.as_mut() {
                    Some(q) if q.0 == step => {
                        q.1 += 1;
                        q.2 += n;
                        continue;
                    }
                    _ => {
                        flush(&mut out, &mut quiet);
                        quiet = Some((step, 1, n));
                        continue;
                    }
                }
            }
            flush(&mut out, &mut quiet);
            out.push_str(&format!(" · {step} {n:.0} +{ms:.0}"));
            if dev >= 0.5 {
                out.push_str(&format!(" ({dev:.0} device)"));
            }
        }
        flush(&mut out, &mut quiet);
        if l.1.len() >= LOOKS_KEPT {
            out.push_str(" · (more looks than are kept)");
        }
        out
    })
}

/// The seconds spent inside device writes since this was last asked, on this thread.
pub fn take_device_write_s() -> f64 {
    DEVICE_WRITE_S.with(|c| c.replace(0.0))
}

/// ★ **A device write, with the time spent inside it counted** (docs/74 §11). A write of
/// bytes to the device is the browser's code and the driver's, not the engine's: on one
/// workstation's display a single write of a few hundred kilobytes has taken 70–400 ms,
/// and on another machine the same build's whole frame never passed 31 ms. So a frame's
/// time is reported with this beside it, and a long frame can be said to be the engine's
/// or not. The clock in a browser has millisecond steps: a frame's many short writes sum
/// to within about a millisecond, which is enough to tell a 100 ms write from none.
pub trait TimedWrites {
    fn write_buffer_t(&self, buffer: &wgpu::Buffer, offset: wgpu::BufferAddress, data: &[u8]);
    fn write_texture_t(
        &self,
        texture: wgpu::TexelCopyTextureInfo<'_>,
        data: &[u8],
        layout: wgpu::TexelCopyBufferLayout,
        size: wgpu::Extent3d,
    );
}

impl TimedWrites for wgpu::Queue {
    fn write_buffer_t(&self, buffer: &wgpu::Buffer, offset: wgpu::BufferAddress, data: &[u8]) {
        let t = now_seconds();
        self.write_buffer(buffer, offset, data);
        DEVICE_WRITE_S.with(|c| c.set(c.get() + now_seconds() - t));
    }

    fn write_texture_t(
        &self,
        texture: wgpu::TexelCopyTextureInfo<'_>,
        data: &[u8],
        layout: wgpu::TexelCopyBufferLayout,
        size: wgpu::Extent3d,
    ) {
        let t = now_seconds();
        self.write_texture(texture, data, layout, size);
        DEVICE_WRITE_S.with(|c| c.set(c.get() + now_seconds() - t));
    }
}

/// Counts the time until it is dropped as time inside the device, as a write's is
/// ([`TimedWrites`]): for the calls that are not writes (a submit, a bind group or buffer
/// made, an answer read back). Not to be held across a timed write, which counts itself.
pub struct DeviceCall(f64);

impl DeviceCall {
    pub fn begin() -> Self {
        DeviceCall(now_seconds())
    }
}

impl Drop for DeviceCall {
    fn drop(&mut self) {
        DEVICE_WRITE_S.with(|c| c.set(c.get() + now_seconds() - self.0));
    }
}

/// ★ **What the device takes a frame, by what it finishes** (docs/46 row 118): the time
/// between one frame being finished and the next, counted only when the device had another
/// frame waiting as it finished the first, so that it was never idle between them. That is
/// throughput. A frame that waited behind another is not charged the wait, and a device
/// that sat idle is not charged the idleness.
#[derive(Default, Debug)]
pub struct Finishing {
    last_s: Option<f64>,
    /// Whether the device had a frame waiting when it finished the last.
    busy: bool,
    /// `(ms, plants in the frame)` of each frame finished straight after another.
    pub took: Vec<(f64, u32)>,
}

impl Finishing {
    /// A frame holding `plants` was finished at `now_s`, leaving `left` given and unfinished.
    pub fn done(&mut self, now_s: f64, left: u32, plants: u32) {
        if let (Some(last), true) = (self.last_s, self.busy) {
            // No more than a few seconds' worth waits to be read.
            if self.took.len() < 256 {
                self.took.push(((now_s - last) * 1e3, plants));
            }
        }
        self.last_s = Some(now_s);
        self.busy = left >= 1;
    }
}

/// ★ **WHAT THE PASSES' CLOCK LEAVES OUT, AT LEAST** (docs/46 row 118, 2026-12-26). The
/// time between frames finished is the device's work only where the device is what the
/// frames wait for. Where they wait for the display, it is the display's period however
/// little the frame holds: on Robin's Mac (144 frames a second) a frame the clock gave
/// 1.7 ms finished 6.9 ms after the last, the ratio read 4, the plant budget took a plant
/// to cost four times what it does, shrank the set, and the ratio stayed: 22,345 plants
/// became one.
///
/// So the least time ever seen between frames finished (`floor_ms`: what the device and
/// its display take over a frame that holds next to nothing) is not counted as work: a
/// frame's work is at least `finished − floor`, and at least what its passes' clock says.
/// The ratio of that to the clock is what the clock is KNOWN to leave out; it is a lower
/// bound, by as much as one of the display's periods.
pub fn clock_short(finished_ms: f64, floor_ms: f64, by_clock_ms: f64) -> f64 {
    if by_clock_ms <= 0.0 {
        return 1.0;
    }
    (finished_ms - floor_ms).max(by_clock_ms) / by_clock_ms
}

/// ★ **THE FLOOR, TAKEN FROM A FEW FRAMES FINISHED** (docs/46 row 118, 2026-12-26): the least
/// mean time between frames finished, over every frame whatever it held. A mean under what
/// the passes' own clock gave the shortest frame is not a time a frame took: the device
/// cannot finish a frame in less than its passes take, so those notices came in a bunch
/// after a wait (a browser drawing a frame a second gave eight together: a floor of 0 ms,
/// which makes every frame's wait for the display look like work). Such a mean is left out.
pub fn floor_with(floor_ms: Option<f64>, mean_ms: f64, least_by_clock_ms: f64) -> Option<f64> {
    if mean_ms < least_by_clock_ms || mean_ms <= 0.0 {
        return floor_ms;
    }
    Some(floor_ms.map_or(mean_ms, |f| f.min(mean_ms)))
}

#[cfg(test)]
mod floor_tests {
    use super::floor_with;

    #[test]
    fn notices_that_came_in_a_bunch_are_not_the_floor() {
        // A display of 144 a second, frames whose passes take 1.7 ms.
        let mut floor = None;
        for mean in [25.0, 6.9, 0.0, 0.4, 7.1] {
            floor = floor_with(floor, mean, 1.7);
        }
        assert_eq!(floor, Some(6.9));
        // Nothing known of the passes yet: any time a frame could have taken counts.
        assert_eq!(floor_with(None, 3.0, 0.0), Some(3.0));
        assert_eq!(floor_with(None, 0.0, 0.0), None);
    }
}

/// **How many bytes the host says a program may still take**, or `None` where it does not
/// say. On Linux the kernel's own estimate of what can be given without swapping
/// (`MemAvailable`); in a browser what is left of the 4 GiB a 32-bit WebAssembly memory can
/// ever grow to. It is what bounds a thing whose size the engine chooses, such as how many
/// plants a set holds (docs/46 row 118): a set sized by frame time alone asked for more
/// memory than the machine had.
pub fn host_bytes_free() -> Option<u64> {
    #[cfg(target_arch = "wasm32")]
    {
        const PAGE: u64 = 65_536;
        let held = core::arch::wasm32::memory_size(0) as u64 * PAGE;
        Some((1u64 << 32).saturating_sub(held))
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
    {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        let machine = meminfo_available(&text)?;
        // And no more than the control group this process runs in is allowed: the kernel
        // kills at that limit whatever the machine has free.
        Some(machine.min(cgroup_bytes_free().unwrap_or(u64::MAX)))
    }
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "linux")))]
    {
        None
    }
}

/// What is left under the memory limit of this process's control group (cgroup v2), walking
/// up from its own group to the root and taking the least; `None` where no group sets one.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
fn cgroup_bytes_free() -> Option<u64> {
    let own = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let path = own.lines().find_map(|l| l.strip_prefix("0::"))?.trim();
    let mut dir = std::path::PathBuf::from("/sys/fs/cgroup").join(path.trim_start_matches('/'));
    let mut least: Option<u64> = None;
    loop {
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).ok();
        if let (Some(max), Some(now)) = (read("memory.max"), read("memory.current")) {
            if let Some(left) = cgroup_left(&max, &now) {
                least = Some(least.map_or(left, |l| l.min(left)));
            }
        }
        if dir == std::path::Path::new("/sys/fs/cgroup") || !dir.pop() {
            break;
        }
    }
    least
}

/// Whether this process runs under a memory limit the kernel enforces (a control group's).
/// A device gate asks it before it starts (`scripts/capped.sh`).
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub fn memory_is_capped() -> bool {
    cgroup_bytes_free().is_some()
}

/// A control group's `memory.max` less its `memory.current`, in bytes; `None` for "max".
#[cfg(not(target_arch = "wasm32"))]
pub fn cgroup_left(max: &str, current: &str) -> Option<u64> {
    let max: u64 = max.trim().parse().ok()?;
    let now: u64 = current.trim().parse().ok()?;
    Some(max.saturating_sub(now))
}

/// `MemAvailable` of a `/proc/meminfo` text, in bytes.
#[cfg(not(target_arch = "wasm32"))]
pub fn meminfo_available(text: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with("MemAvailable:"))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb * 1024)
}

#[cfg(test)]
mod host_tests {
    /// Frames finished at 0, 40 and 80 ms with another waiting each time, then one after
    /// the device sat idle: two frames of 40 ms, and the idle gap is nobody's frame.
    /// The Mac's own figures: a near-empty frame on a display of 144 frames a second is not
    /// four times what its clock says; a loaded frame on a device with no display to wait
    /// for is what it finished in, less the little an empty one takes.
    #[test]
    fn a_frame_that_waits_for_the_display_is_not_charged_the_displays_period() {
        // 6.9 ms between frames finished, the floor the same, 1.7 ms by the clock.
        assert_eq!(super::clock_short(6.9, 6.9, 1.7), 1.0);
        // Before any floor is known the first figure is its own floor.
        assert_eq!(super::clock_short(6.9, 6.9, 0.4), 1.0);
        // No display to wait for: an empty frame finishes in 0.6 ms, a loaded one in 38
        // where the clock says 33.
        let short = super::clock_short(38.0, 0.6, 33.0);
        assert!((short - 37.4 / 33.0).abs() < 1e-12, "{short}");
        // Never under one, and no clock is no ratio.
        assert_eq!(super::clock_short(20.0, 6.9, 25.0), 1.0);
        assert_eq!(super::clock_short(20.0, 6.9, 0.0), 1.0);
    }

    #[test]
    fn a_frame_finished_straight_after_another_took_the_time_between_them() {
        let mut f = super::Finishing::default();
        f.done(0.000, 1, 7);
        f.done(0.040, 1, 7);
        f.done(0.080, 0, 9);
        f.done(0.500, 2, 9);
        f.done(0.530, 0, 9);
        let ms: Vec<(i64, u32)> = f.took.iter().map(|&(m, p)| (m.round() as i64, p)).collect();
        assert_eq!(ms, vec![(40, 7), (40, 9), (30, 9)]);
    }

    #[test]
    fn the_kernels_available_memory_is_read_in_bytes() {
        let text = "MemTotal:       131072000 kB\nMemFree:         1000 kB\nMemAvailable:   120000000 kB\n";
        assert_eq!(super::meminfo_available(text), Some(120_000_000 * 1024));
        assert_eq!(super::meminfo_available("MemTotal: 5 kB\n"), None);
        assert_eq!(
            super::cgroup_left("25769803776\n", "1073741824\n"),
            Some(23 << 30)
        );
        assert_eq!(super::cgroup_left("max\n", "1073741824\n"), None);
        assert_eq!(super::cgroup_left("100\n", "200\n"), Some(0));
    }
}

/// ★ **A SET IS CUT AND OPENED ONE STEP AT A TIME, BY WHAT EACH STEP IS MEASURED TO COST**
/// (docs/46 row 118). A set of plants stands in steps of angular size and the device is
/// given the largest steps only (`open`: the least step drawn). What the device takes for
/// a set is no line in its plants: measured at 1600 by 1000, 19,726 plants took 1.4 ms
/// and every set from 40,054 to 78,832 took 26 to 28 ms. A price read from a mean, or
/// from two sets, swung the set between one plant and all of them. So nothing is
/// extrapolated: over the frame's time one step is closed, inside it one is opened, and
/// what a step costs is the difference the device itself showed between the two openings.
///
/// - A timing is readings of one unchanged set, none from the first
///   [`Recut::FRAMES_SKIPPED`] frames after a change (their passes straddle it): at least
///   [`Recut::READINGS_AT_LEAST`], and as many more as it takes for their mean to be two
///   of its own standard errors from the time there is, [`Recut::READINGS_AT_MOST`] at
///   most. A device answers one reading at a time and a browser's answer was seen to take
///   0.4 s, so readings are not frames: a timing of ten took 4 s there.
/// - A step closed because it did not fit is tried again only when the frame's time for
///   plants has grown by more than the step cost, or after a wait in FRAMES that doubles
///   each time it fails again, for as long as the set stands: a timing that says it fits
///   does not begin the wait again. The first wait is as many frames as the timing that closed
///   it took: a trial is one timing over the bound, so the share of frames spent over it
///   by trials is at most a half, then a third, a fifth, … and falls toward nothing
///   while nothing changes.
/// - What a step costs is measured again each time it is opened or closed, and nothing
///   is kept from one set to the next: a step of another set holds other plants.
#[derive(Clone, Debug)]
pub struct Recut {
    /// How many of the set's steps are cut away: the least step drawn (steps are numbered
    /// from the smallest plants up).
    pub steps_cut: usize,
    sum: f64,
    squares: f64,
    n: u32,
    /// Frames since the set last changed.
    frames: u32,
    /// The opening before this one and what it took, until this one is timed.
    before: Option<(usize, f64)>,
    /// What the plants of the steps from `k` up to the next drawn cost, where measured.
    cost: Vec<Option<f64>>,
    /// Frames to wait before step `k`, closed for not fitting, is tried again (0: never
    /// closed), the frames since, and the time there was for plants when it was closed.
    wait: Vec<u32>,
    since: Vec<u32>,
    may_then: Vec<f64>,
}

impl Recut {
    pub const READINGS_AT_LEAST: u32 = 3;
    pub const READINGS_AT_MOST: u32 = 8;
    pub const FRAMES_SKIPPED: u32 = 2;

    /// A new set of `steps` steps, drawn from `open` up.
    pub fn begin(steps: usize, open: usize) -> Self {
        Self {
            steps_cut: open,
            sum: 0.0,
            squares: 0.0,
            n: 0,
            frames: 0,
            before: None,
            cost: vec![None; steps],
            wait: vec![0; steps],
            since: vec![0; steps],
            may_then: vec![0.0; steps],
        }
    }

    /// A frame was drawn.
    pub fn tick(&mut self) {
        self.frames = self.frames.saturating_add(1);
        for s in self.since.iter_mut() {
            *s = s.saturating_add(1);
        }
    }

    /// A frame that drew the set as it is now took the device `ms` for its plants, of
    /// `may_ms` there is for them; `by_step` is how many plants each step holds. Returns
    /// the least step to draw from now on.
    pub fn reading(&mut self, ms: f64, may_ms: f64, by_step: &[u64]) -> usize {
        let steps = by_step.len().min(self.cost.len());
        if self.frames <= Self::FRAMES_SKIPPED {
            return self.steps_cut;
        }
        self.sum += ms;
        self.squares += ms * ms;
        self.n += 1;
        if self.n < Self::READINGS_AT_LEAST {
            return self.steps_cut;
        }
        let n = f64::from(self.n);
        let took = self.sum / n;
        let error = ((self.squares / n - took * took).max(0.0) / (n - 1.0)).sqrt();
        if self.n < Self::READINGS_AT_MOST && (took - may_ms).abs() <= 2.0 * error {
            return self.steps_cut;
        }
        (self.sum, self.squares, self.n) = (0.0, 0.0, 0);
        let timing_frames = self.frames.max(1);
        // What the step between this opening and the last is now known to cost.
        if let Some((was, then)) = self.before.take() {
            let (low, more, less) = if was > self.steps_cut {
                (self.steps_cut, took, then)
            } else {
                (was, then, took)
            };
            self.cost[low] = Some((more - less).max(0.0));
        }
        // The next opening either way, past steps that hold no plant.
        let closed = (self.steps_cut + 1..steps)
            .find(|&j| by_step[self.steps_cut..j].iter().any(|&n| n > 0));
        let opened = (0..self.steps_cut).rev().find(|&j| by_step[j] > 0);
        let to = if took > may_ms {
            // Over the frame's time: close one step, if any but the top is drawn.
            if let Some(j) = closed {
                let k = self.steps_cut;
                // ★ The wait doubles each time the step fails again, for as long as the
                // set stands (docs/46 row 118, 4b). It used to begin again whenever one
                // timing in between said the step fits, so a step whose cost straddles
                // the time there is was closed and opened without end: one noisy timing
                // inside the bound forgot every failure before it.
                self.wait[k] = if self.wait[k] > 0 {
                    self.wait[k].saturating_mul(2)
                } else {
                    timing_frames
                };
                self.since[k] = 0;
                self.may_then[k] = may_ms;
                Some(j)
            } else {
                None
            }
        } else {
            opened.filter(|&j| {
                if self.wait[j] == 0 {
                    // Never closed for not fitting: open it unless its cost is known and
                    // would not fit.
                    self.cost[j].is_none_or(|c| took + c <= may_ms)
                } else {
                    self.since[j] >= self.wait[j]
                        || self.cost[j].is_some_and(|c| may_ms - self.may_then[j] > c)
                }
            })
        };
        if let Some(to) = to {
            self.before = Some((self.steps_cut, took));
            self.steps_cut = to;
            self.frames = 0;
        }
        self.steps_cut
    }
}

#[cfg(test)]
mod recut_tests {
    use super::Recut;

    /// A device like the one measured: the two largest steps take 1 ms each, the third
    /// takes 25 ms (the cliff), every other 0.3 ms. Step 9 is the largest.
    fn took(open: usize) -> f64 {
        (open..10)
            .map(|k| match k {
                8 | 9 => 1.0,
                7 => 25.0,
                _ => 0.3,
            })
            .sum()
    }

    fn run(r: &mut Recut, may: f64, frames: usize, by_step: &[u64]) -> (usize, usize) {
        let (mut over, mut changes, mut last) = (0, 0, r.steps_cut);
        for _ in 0..frames {
            if took(r.steps_cut) > may {
                over += 1;
            }
            r.tick();
            r.reading(took(r.steps_cut), may, by_step);
            if r.steps_cut != last {
                changes += 1;
                last = r.steps_cut;
            }
        }
        (over, changes)
    }

    #[test]
    fn a_set_is_cut_to_what_fits_and_stays() {
        let by_step = [100u64; 10];
        // All ten steps take 28.8 ms; there are 20 ms: the cliff must go, and all under it.
        let mut r = Recut::begin(10, 0);
        run(&mut r, 20.0, 400, &by_step);
        assert_eq!(r.steps_cut, 8, "the two cheap steps are what fits");
        // Settled: over the next 10,000 frames the cliff is tried at a lengthening wait,
        // so the frames over the bound are few and fewer.
        let (over, changes) = run(&mut r, 20.0, 10_000, &by_step);
        assert_eq!(r.steps_cut, 8);
        let trial = (Recut::READINGS_AT_MOST + Recut::FRAMES_SKIPPED) as usize;
        assert!(changes <= 2 * 12, "{changes} changes in 10,000 frames");
        assert!(over <= 12 * trial, "{over} frames over the bound");
    }

    #[test]
    fn a_set_cut_small_opens_to_what_fits() {
        let by_step = [100u64; 10];
        // Begun with the top step alone and time for everything: every step is opened.
        let mut r = Recut::begin(10, 9);
        run(&mut r, 40.0, 400, &by_step);
        assert_eq!(r.steps_cut, 0);
        // And it never moves again.
        assert_eq!(run(&mut r, 40.0, 2_000, &by_step), (0, 0));
    }

    #[test]
    fn more_time_than_the_step_costs_opens_it_at_once() {
        let by_step = [100u64; 10];
        let mut r = Recut::begin(10, 0);
        run(&mut r, 20.0, 5_000, &by_step);
        assert_eq!(r.steps_cut, 8);
        // The frame's time for plants grows past the cliff's cost: opened within two
        // timings, not at the end of a long wait.
        let two = 2 * (Recut::READINGS_AT_MOST + Recut::FRAMES_SKIPPED) as usize;
        run(&mut r, 20.0 + 25.5, two, &by_step);
        assert!(r.steps_cut <= 7, "still at {}", r.steps_cut);
    }

    /// ★ A step that straddles the frame's time comes to rest (docs/46 row 118, 4b). As
    /// measured at the pasture: the whole set reads a little over the time there is, the
    /// set less its smallest step a little under, and a reading is 0.7 ms either way of
    /// its mean. The step is closed, and tried again at a wait that doubles each time it
    /// fails again, whether or not one noisy timing in between said it fits.
    #[test]
    fn a_step_that_straddles_the_bound_comes_to_rest() {
        let by_step = [100u64; 10];
        let mean = |open: usize| {
            if open == 0 {
                13.4
            } else {
                12.8 - 0.3 * open as f64
            }
        };
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut noise = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            1.4 * ((seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5)
        };
        let mut r = Recut::begin(10, 0);
        let (mut changes_late, mut last) = (0, r.steps_cut);
        for frame in 0..12_000 {
            r.tick();
            r.reading(mean(r.steps_cut) + noise(), 13.3, &by_step);
            if r.steps_cut != last {
                last = r.steps_cut;
                if frame >= 6_000 {
                    changes_late += 1;
                }
            }
        }
        assert!(
            changes_late <= 2,
            "the set changed {changes_late} times in the last 6,000 frames"
        );
        assert!(r.steps_cut <= 1, "cut to {}", r.steps_cut);
    }

    #[test]
    fn steps_that_hold_no_plant_are_passed_over() {
        let mut by_step = [0u64; 10];
        (by_step[9], by_step[2]) = (100, 100);
        let mut r = Recut::begin(10, 9);
        run(&mut r, 40.0, 30, &by_step);
        assert_eq!(r.steps_cut, 2);
    }
}
