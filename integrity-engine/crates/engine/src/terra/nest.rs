//! **The nest: rings of coarser windows about the detail window** (docs/73 §8.11, docs/46 row
//! 118; ordered by the Claude on Robin's Mac, 2026-12-31).
//!
//! Beyond the detail window the far field is all the picture has, and a far texel holds how
//! much of itself is a material, not where. A ring is a window placed by the window's own
//! rule ([`Window::covering`], on the far field's own grid, so its coarsest level is the far
//! field's texel) at a coarser target, holding a layer of the surface's material fractions
//! at that texel. Each level is the mean, by area, of the level below.
//!
//! The first ring holds one layer: the liquid's (`[the cover's liquid share, the share the
//! cover does not map, the share dry by the heights, the ground's height over the level]`,
//! the same four numbers the window and the far field hold), at the step of the heights the
//! body holds whole. A body with no liquid builds none. A later ring, or a further layer,
//! is more of the same and not a second mechanism.
//!
//! Pure: what is sampled at a texel is the caller's.

use super::pyramid::{BaseGrid, Rect, Window};

/// **How many texels a ring may hold** (DECLARED: a budget, as the window's ceiling is).
pub const RING_TEXELS: usize = 512 * 512;

/// **Where a ring stands about a point**: the window the window's own rule gives for a
/// square about the point that fills the ceiling at the texel the rule chooses for
/// `target_m`. Aligned to its coarsest texel, as every window is.
pub fn place(
    base: BaseGrid,
    lat: f64,
    lon: f64,
    target_m: f64,
    radius_m: f64,
    max_texels: usize,
) -> Window {
    // The texel the rule gives this target, asked of a box with no extent.
    let probe = Window::covering(base, lat, lat, lon, lon, target_m, radius_m, usize::MAX);
    let d = probe.deg_per_texel();
    let grain = 1u32 << (probe.levels - 1);
    // Whole coarsest texels a side, one fewer than the ceiling holds: the rule aligns
    // outward by up to one, and past the ceiling it would coarsen the texel instead.
    let side = (((max_texels as f64).sqrt() as u32) / grain)
        .saturating_sub(1)
        .max(1)
        * grain;
    let half = [0.5 * side as f64 * d[0], 0.5 * side as f64 * d[1]];
    Window::covering(
        base,
        (lat - half[1]).max(-90.0),
        (lat + half[1]).min(90.0),
        lon - half[0],
        lon + half[0],
        target_m,
        radius_m,
        max_texels,
    )
}

/// **Whether a point stands in the middle half of a window**: while it does, the ring
/// placed stays; outside it a ring is placed anew about the point.
pub fn in_the_middle(window: &Window, lat: f64, lon: f64) -> bool {
    let d = window.deg_per_texel();
    let mut x = (lon + 180.0) / d[0] - window.x0 as f64;
    let across = window.base.w as f64 * window.sub as f64;
    x = x.rem_euclid(across);
    let y = (90.0 - lat) / d[1] - window.y0 as f64;
    let (w, h) = (window.w as f64, window.h as f64);
    x >= 0.25 * w && x < 0.75 * w && y >= 0.25 * h && y < 0.75 * h
}

/// One ring: its window and its layer, level by level, the finest first.
pub struct Ring {
    pub window: Window,
    /// `levels[l]` is row-major over `window.at_level(l)`.
    pub levels: Vec<Vec<[f32; 4]>>,
    rows: u32,
}

impl Ring {
    /// A ring over `window`, nothing sampled.
    pub fn new(window: Window) -> Ring {
        Ring {
            window,
            levels: vec![Vec::with_capacity(window.w as usize * window.h as usize)],
            rows: 0,
        }
    }

    /// How many rows of the finest level are sampled.
    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// Whether every row is sampled, and so every level stands.
    pub fn whole(&self) -> bool {
        self.rows == self.window.h
    }

    /// The next row of the finest level, west to east.
    pub fn add_row(&mut self, row: &[[f32; 4]]) {
        assert_eq!(row.len(), self.window.w as usize, "a whole row");
        assert!(self.rows < self.window.h, "no row past the last");
        self.levels[0].extend_from_slice(row);
        self.rows += 1;
        if self.rows == self.window.h {
            self.close();
        }
    }

    /// Every coarser level: each texel the mean, by area on the sphere, of the four
    /// beneath it. (Two rows of one level differ in area by the cosine of their
    /// latitudes.)
    fn close(&mut self) {
        for l in 1..self.window.levels() {
            let coarse = self.window.at_level(l);
            let mut out = Vec::with_capacity(coarse.w as usize * coarse.h as usize);
            for y in 0..coarse.h {
                for x in 0..coarse.w {
                    out.push(self.mean_of(l, x, y));
                }
            }
            self.levels.push(out);
        }
    }

    /// A texel of level `l` (one or more) as the mean, by area, of its four in the level
    /// below: the one rule, for a ring made whole and for one mended.
    fn mean_of(&self, l: u32, x: u32, y: u32) -> [f32; 4] {
        let fine = self.window.at_level(l - 1);
        let below = &self.levels[l as usize - 1];
        let area = [0u32, 1].map(|k| fine.centre(0, 2 * y + k).0.to_radians().cos());
        let mut sum = [0.0f64; 4];
        for (k, a) in area.iter().enumerate() {
            for i in 0..2u32 {
                let t = below[((2 * y + k as u32) * fine.w + 2 * x + i) as usize];
                for c in 0..4 {
                    sum[c] += a * f64::from(t[c]);
                }
            }
        }
        let whole = 2.0 * (area[0] + area[1]);
        sum.map(|v| (v / whole) as f32)
    }

    /// **Sample again the texels of a rectangle, and only what stands on them** (docs/46
    /// row 118; ordered by the Claude on Robin's Mac, 2027-01-01): the finest level's
    /// texels in `rect` from `texel`, then, level by level, the texels whose four hold
    /// any of them, by the rule that made them. Returned: what changed, a rectangle a
    /// level, for whoever holds a copy. A ring mended so is the ring made whole from the
    /// same `texel`, texel for texel. Only a whole ring is mended.
    pub fn mend(
        &mut self,
        rect: Rect,
        mut texel: impl FnMut(u32, u32) -> [f32; 4],
    ) -> Vec<(u32, Rect)> {
        assert!(self.whole(), "only a whole ring is mended");
        let w = self.window;
        let (x1, y1) = ((rect.x + rect.w).min(w.w), (rect.y + rect.h).min(w.h));
        if rect.x >= x1 || rect.y >= y1 {
            return Vec::new();
        }
        for y in rect.y..y1 {
            for x in rect.x..x1 {
                self.levels[0][(y * w.w + x) as usize] = texel(x, y);
            }
        }
        let mut at = Rect {
            x: rect.x,
            y: rect.y,
            w: x1 - rect.x,
            h: y1 - rect.y,
        };
        let mut changed = vec![(0, at)];
        for l in 1..w.levels() {
            let (x0, y0) = (at.x / 2, at.y / 2);
            let (xe, ye) = ((at.x + at.w).div_ceil(2), (at.y + at.h).div_ceil(2));
            let lw = w.at_level(l).w;
            for y in y0..ye {
                for x in x0..xe {
                    let v = self.mean_of(l, x, y);
                    self.levels[l as usize][(y * lw + x) as usize] = v;
                }
            }
            at = Rect {
                x: x0,
                y: y0,
                w: xe - x0,
                h: ye - y0,
            };
            changed.push((l, at));
        }
        changed
    }

    /// The texel of `level` under a point, or none outside the ring.
    pub fn texel_at(&self, level: u32, lat: f64, lon: f64) -> Option<(u32, u32)> {
        let w = self.window.at_level(level);
        let d = w.deg_per_texel();
        let across = w.base.w as f64 * w.sub as f64;
        let x = ((lon + 180.0) / d[0] - w.x0 as f64).rem_euclid(across);
        let y = (90.0 - lat) / d[1] - w.y0 as f64;
        (x >= 0.0 && x < w.w as f64 && y >= 0.0 && y < w.h as f64).then(|| (x as u32, y as u32))
    }

    /// What the ring holds, bytes.
    pub fn bytes(&self) -> usize {
        self.levels.iter().map(|l| l.len() * 16).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EARTH_M: f64 = 6_371_000.0;
    const FAR: BaseGrid = BaseGrid { w: 1890, h: 945 };

    /// A ring mended over a rectangle from a changed surface is the ring made whole
    /// from that surface, at every level; and the rectangles it says changed hold every
    /// texel that did.
    #[test]
    fn a_ring_mended_is_the_ring_made_whole() {
        let w = place(FAR, 53.35, -6.08, 1_853.0 * 8.0, EARTH_M, 64 * 64);
        assert!(w.levels() >= 2 && w.w >= 8 && w.h >= 8);
        let before = |x: u32, y: u32| {
            [
                (x * 7 + y * 13) as f32 % 5.0,
                0.25,
                (x % 3) as f32,
                y as f32,
            ]
        };
        let rect = Rect {
            x: 3,
            y: 5,
            w: 6,
            h: 2,
        };
        let after = |x: u32, y: u32| {
            let inside = x >= rect.x && x < rect.x + rect.w && y >= rect.y && y < rect.y + rect.h;
            let mut t = before(x, y);
            if inside {
                t[0] += 11.0;
                t[2] = 0.5;
            }
            t
        };
        let make = |f: &dyn Fn(u32, u32) -> [f32; 4]| {
            let mut r = Ring::new(w);
            for y in 0..w.h {
                let row: Vec<[f32; 4]> = (0..w.w).map(|x| f(x, y)).collect();
                r.add_row(&row);
            }
            r
        };
        let mut mended = make(&before);
        let was = mended.levels.clone();
        let changed = mended.mend(rect, after);
        let whole = make(&after);
        assert_eq!(mended.levels, whole.levels, "mended is made whole");
        assert_eq!(changed.len(), w.levels() as usize, "a rectangle a level");
        for (l, lv) in whole.levels.iter().enumerate() {
            let lw = w.at_level(l as u32).w;
            let r = changed[l].1;
            for (i, t) in lv.iter().enumerate() {
                let (x, y) = (i as u32 % lw, i as u32 / lw);
                let inside = x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
                assert!(
                    inside || *t == was[l][i],
                    "level {l} texel ({x},{y}) changed outside what was said"
                );
            }
        }
        assert!(changed[1].1.w < w.at_level(1).w, "and not the whole level");
    }

    #[test]
    fn a_ring_is_placed_by_the_windows_rule_and_fills_the_ceiling() {
        let w = place(FAR, 53.35, -6.08, 1_853.0, EARTH_M, RING_TEXELS);
        // The rule's own texel for the target: the base's 21.2 km halved until under it.
        assert_eq!(w.sub, 16);
        assert_eq!(w.levels(), 5, "down to the far field's own texel");
        assert!(w.w as usize * w.h as usize <= RING_TEXELS);
        assert!(
            w.w >= 480 && w.h >= 480,
            "the ceiling is used: {}x{}",
            w.w,
            w.h
        );
        assert_eq!((w.x0 % 16, w.y0 % 16, w.w % 16, w.h % 16), (0, 0, 0, 0));
        assert!(
            in_the_middle(&w, 53.35, -6.08),
            "the point is in its middle"
        );
        assert!(!in_the_middle(&w, 53.35, -6.08 + 4.0));
        // Its coarsest level is a rectangle of the far field's own grid.
        let top = w.at_level(w.levels() - 1);
        assert_eq!((top.sub, top.base.w, top.base.h), (1, 1890, 945));
    }

    #[test]
    fn a_ring_over_a_coarser_target_has_a_coarser_texel_on_the_same_grid() {
        let fine = place(FAR, 10.0, 20.0, 1_853.0, EARTH_M, RING_TEXELS);
        let coarse = place(FAR, 10.0, 20.0, 6_000.0, EARTH_M, RING_TEXELS);
        assert!(coarse.sub < fine.sub);
        assert_eq!(coarse.base, fine.base);
    }

    #[test]
    fn each_level_is_the_mean_by_area_of_the_level_below() {
        let w = place(FAR, 60.0, 10.0, 1_853.0, EARTH_M, 64 * 64);
        let mut r = Ring::new(w);
        assert!(!r.whole());
        let mut row = vec![[0.0f32; 4]; w.w as usize];
        for y in 0..w.h {
            for (x, t) in row.iter_mut().enumerate() {
                // A share that is 1 on even rows and 0 on odd; a height that is the column.
                *t = [0.0, 0.0, f32::from(u8::from(y % 2 == 0)), x as f32];
            }
            r.add_row(&row);
        }
        assert!(r.whole());
        assert_eq!(r.levels.len() as u32, w.levels());
        let l1 = w.at_level(1);
        assert_eq!(r.levels[1].len(), (l1.w * l1.h) as usize);
        // By area: the northern row of a pair is the smaller north of the equator, so the
        // mean of (1, 0) is a little under a half, by the cosines.
        let (a, b) = (
            w.centre(0, 0).0.to_radians().cos(),
            w.centre(0, 1).0.to_radians().cos(),
        );
        let want = a / (a + b);
        assert!(want < 0.5);
        assert!((f64::from(r.levels[1][0][2]) - want).abs() < 1e-6);
        assert!((r.levels[1][0][3] - 0.5).abs() < 1e-6, "columns 0 and 1");
        // And the top level is the mean of everything beneath each of its texels.
        let top = r.levels.last().unwrap();
        assert!(top.iter().all(|t| (f64::from(t[2]) - 0.5).abs() < 0.01));
        assert_eq!(
            r.bytes(),
            r.levels.iter().map(|l| l.len() * 16).sum::<usize>()
        );
    }

    #[test]
    fn a_ring_of_one_level_is_not_whole_before_its_rows() {
        // A target coarser than the far field's own texel: the ring is that grid, one level.
        let w = place(FAR, 0.0, 0.0, 50_000.0, EARTH_M, 64 * 64);
        assert_eq!(w.levels(), 1);
        let mut r = Ring::new(w);
        assert!(!r.whole(), "nothing sampled");
        let row = vec![[0.0f32; 4]; w.w as usize];
        for _ in 0..w.h {
            r.add_row(&row);
        }
        assert!(r.whole());
        assert_eq!(r.levels.len(), 1);
    }

    #[test]
    fn a_texel_is_found_under_a_point_and_not_outside() {
        let w = place(FAR, 0.0, 179.9, 1_853.0, EARTH_M, 64 * 64);
        let mut r = Ring::new(w);
        let row = vec![[0.0f32; 4]; w.w as usize];
        for _ in 0..w.h {
            r.add_row(&row);
        }
        // Over the seam: both sides of it are inside one ring.
        assert!(r.texel_at(0, 0.0, 179.95).is_some());
        assert!(r.texel_at(0, 0.0, -179.95).is_some());
        assert!(r.texel_at(0, 0.0, 0.0).is_none());
        let (x, y) = r.texel_at(0, 0.0, 179.9).unwrap();
        let c = w.centre(x, y);
        let d = w.deg_per_texel();
        assert!((c.0 - 0.0).abs() <= d[1] && (c.1 - 179.9).abs() <= d[0]);
    }
}
