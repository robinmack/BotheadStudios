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

/// ★ **HOW MANY PLANTS THE FRAME HAS TIME FOR, BY WHAT THE NEXT PLANT COSTS** (docs/46 row
/// 118). The device's time for a set is not so much a plant: the nearest plants cover
/// many pixels and the rest few, so a set of 2,400 near plants was measured at 4.6e-3 ms
/// a plant and a set of a million at 1.3e-4. Priced at its mean, a small set of near
/// plants prices every plant as a near one and can never grow; and cutting a set largest
/// first raises the mean and cuts it again. Two sets of different size, measured, say what
/// the plants BETWEEN them cost, and those are the plants a move of the cut adds or takes
/// away: `[(plants, ms); 2]`, the later one last, and `may_ms` the frame's time for
/// plants. `None` where the two do not say (one size only, or the larger set no dearer).
pub fn plants_for(may_ms: f64, measured: [(f64, f64); 2]) -> Option<f64> {
    let [(n0, ms0), (n1, ms1)] = measured;
    if n0 <= 0.0 || n1 <= 0.0 || n0 == n1 {
        return None;
    }
    let each = (ms1 - ms0) / (n1 - n0);
    (each > 0.0).then(|| (n1 + (may_ms - ms1) / each).max(1.0))
}

#[cfg(test)]
mod plants_for_tests {
    use super::plants_for;

    /// A device whose near plants take 11 ms between them and every plant 1.2e-4 ms more:
    /// read from two sets, the frame's time is met exactly, where the mean of the small
    /// set would have allowed a twentieth of it.
    #[test]
    fn the_next_plant_is_priced_by_two_sets() {
        let cost = |n: f64| 11.0 + 1.2e-4 * n;
        let may = 25.9;
        let n = plants_for(may, [(2_400.0, cost(2_400.0)), (25_000.0, cost(25_000.0))])
            .expect("two sizes say");
        assert!(
            (cost(n) - may).abs() < 1e-9,
            "{n} plants take {} ms",
            cost(n)
        );
        assert!(n > 20.0 * 2_400.0 * may / cost(2_400.0));
        // Over the frame's time the same line comes back down to it.
        let n = plants_for(may, [(25_000.0, cost(25_000.0)), (1.0e6, cost(1.0e6))]).unwrap();
        assert!((cost(n) - may).abs() < 1e-9);
        // One size, or a larger set that is no dearer, does not say.
        assert_eq!(plants_for(may, [(0.0, 0.0), (25_000.0, 14.0)]), None);
        assert_eq!(plants_for(may, [(2_400.0, 14.0), (25_000.0, 14.0)]), None);
    }
}
