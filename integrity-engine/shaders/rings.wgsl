// The rings' answer over a footprint, for a grid of points (docs/74).
//
// One text of this rule is `TileStore::stack_over` (crates/engine/src/terra/tiles.rs), which
// physics asks and which is the truth. This is the picture's copy. It follows
// `DeviceRings::answer` line for line; that function is held to `stack_over` in the suite, and
// this shader is held to it texel for texel by a device gate. Every DECISION (which tile a
// point is in, which rings a footprint passes over, how many taps it takes) is made on the CPU
// in f64 and arrives in `cols` and `rows`; the shader only reads and weighs.

struct Params {
    w: u32,
    h: u32,
    n_rings: u32,
    _pad: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
// For each ring: grid width, grid height, where its cells begin, its zoom.
@group(0) @binding(1) var<storage, read> grids: array<vec4<u32>>;
// Where the tile's pixels begin; HELD | neighbour mask << 16 | pixels a side.
@group(0) @binding(2) var<storage, read> cells: array<vec2<u32>>;
@group(0) @binding(3) var<storage, read> pixels: array<f32>;
// For each ring, each column: grid cell (-1 outside), where in it.
@group(0) @binding(4) var<storage, read> cols: array<vec2<f32>>;
// For each ring, each row: grid cell (-1 outside or passed over), where in it, the footprint
// in the ring's pixels, taps a side.
@group(0) @binding(5) var<storage, read> rows: array<vec4<f32>>;
// Height over a raster of 0, and trust.
@group(0) @binding(6) var<storage, read_write> answer: array<vec2<f32>>;

const HELD: u32 = 0x80000000u;
const VOID_BELOW: f32 = -1.0e29;
const MAX_RINGS: u32 = 7u;

struct Read {
    ok: bool,
    v: f32,
}

struct Ring {
    gw: i32,
    gh: i32,
    off: i32,
    cx: i32,
    cy: i32,
    home: vec2<u32>,
    px: i32,
}

fn cell_at(r: Ring, dx: i32, dy: i32) -> vec2<u32> {
    let x = r.cx + dx;
    let y = r.cy + dy;
    if x < 0 || y < 0 || x >= r.gw || y >= r.gh {
        return vec2<u32>(0u, 0u);
    }
    return cells[u32(r.off + y * r.gw + x)];
}

fn pixel(cell: vec2<u32>, ix: i32, iy: i32) -> Read {
    let px = i32(cell.y & 0xFFFFu);
    let v = pixels[cell.x + u32(iy * px + ix)];
    return Read(v > VOID_BELOW, v);
}

fn clamped(r: Ring, ix: i32, iy: i32) -> Read {
    return pixel(r.home, clamp(ix, 0, r.px - 1), clamp(iy, 0, r.px - 1));
}

// Floor division, for a divisor above zero. Written without `%` or a division of a negative
// number: what those give for a negative operand is not the same on every backend.
fn div_floor(a: i32, b: i32) -> i32 {
    if a >= 0 {
        return a / b;
    }
    return -((b - 1 - a) / b);
}

fn tap(r: Ring, ix: i32, iy: i32) -> Read {
    let dx = div_floor(ix, r.px);
    let dy = div_floor(iy, r.px);
    if dx == 0 && dy == 0 {
        return pixel(r.home, ix, iy);
    }
    let c = cell_at(r, dx, dy);
    if (c.y & HELD) != 0u && i32(c.y & 0xFFFFu) == r.px {
        let t = pixel(c, ix - dx * r.px, iy - dy * r.px);
        if t.ok {
            return t;
        }
    }
    return clamped(r, ix, iy);
}

fn bilinear(r: Ring, sx: f32, sy: f32) -> Read {
    let x0 = i32(floor(sx));
    let y0 = i32(floor(sy));
    let u = sx - f32(x0);
    let v = sy - f32(y0);
    let a = tap(r, x0, y0);
    let b = tap(r, x0 + 1, y0);
    let c = tap(r, x0, y0 + 1);
    let d = tap(r, x0 + 1, y0 + 1);
    if !(a.ok && b.ok && c.ok && d.ok) {
        return Read(false, 0.0);
    }
    let top = a.v * (1.0 - u) + b.v * u;
    let bot = c.v * (1.0 - u) + d.v * u;
    return Read(true, top * (1.0 - v) + bot * v);
}

// What one distance to unmeasured ground adds to the fade's sum: its inverse eighth power
// less one, so a distance of one tile adds nothing (see `answer_at_zoom`).
fn excess_of(d_in: f32) -> f32 {
    let d = clamp(d_in, 0.0, 1.0);
    if d <= 0.0 {
        return 1.0e38;
    }
    if d >= 1.0 {
        return 0.0;
    }
    let r = 1.0 / d;
    let r2 = r * r;
    let r4 = r2 * r2;
    return min(r4 * r4, 1.0e38) - 1.0;
}

struct RingAnswer {
    ok: bool,
    e: f32,
    w: f32,
}

// One ring's height and weight where grid cell (cx, cy) of ring `i` is the point's tile and
// (ux, uy) its place in it; over `taps` a side of `span` pixels when taps >= 2. Not ok where
// the ring holds no measuring tile there or a tap of the point's own read is void.
// `DeviceRings::ring_at`, line for line.
fn ring_eval(i: u32, cx: i32, cy: i32, ux: f32, uy: f32, span: f32, taps: u32) -> RingAnswer {
    let g = grids[i];
    var r: Ring;
    r.gw = i32(g.x);
    r.gh = i32(g.y);
    r.off = i32(g.z);
    r.cx = cx;
    r.cy = cy;
    r.home = cell_at(r, 0, 0);
    if (r.home.y & HELD) == 0u {
        return RingAnswer(false, 0.0, 0.0);
    }
    r.px = i32(r.home.y & 0xFFFFu);
    let sx = ux * f32(r.px) - 0.5;
    let sy = uy * f32(r.px) - 0.5;
    let at_point = bilinear(r, sx, sy);
    if !at_point.ok {
        return RingAnswer(false, 0.0, 0.0);
    }
    var e = at_point.v;
    if taps >= 2u {
        var sum = 0.0;
        var read = 0u;
        for (var j = 0u; j < taps; j++) {
            for (var k = 0u; k < taps; k++) {
                let ox = ((f32(k) + 0.5) / f32(taps) - 0.5) * span;
                let oy = ((f32(j) + 0.5) / f32(taps) - 0.5) * span;
                let t = bilinear(r, sx + ox, sy - oy);
                if t.ok {
                    sum += t.v;
                    read += 1u;
                }
            }
        }
        if read > 0u {
            e = sum / f32(read);
        }
    }
    let around = (r.home.y >> 16u) & 0xFFu;
    var weight = 1.0;
    if around != 0xFFu {
        var excess = 0.0;
        if (around & 1u) == 0u { excess += excess_of(ux); }
        if (around & 2u) == 0u { excess += excess_of(1.0 - ux); }
        if (around & 4u) == 0u { excess += excess_of(uy); }
        if (around & 8u) == 0u { excess += excess_of(1.0 - uy); }
        if (around & 16u) == 0u { excess += excess_of(length(vec2<f32>(ux, uy))); }
        if (around & 32u) == 0u { excess += excess_of(length(vec2<f32>(1.0 - ux, uy))); }
        if (around & 64u) == 0u { excess += excess_of(length(vec2<f32>(ux, 1.0 - uy))); }
        if (around & 128u) == 0u { excess += excess_of(length(vec2<f32>(1.0 - ux, 1.0 - uy))); }
        var reach = 0.0;
        if excess < 1.0e38 {
            reach = 1.0 / sqrt(sqrt(sqrt(1.0 + excess)));
        }
        let t = clamp(reach, 0.0, 1.0);
        weight = t * t * (3.0 - 2.0 * t);
    }
    return RingAnswer(true, e, weight);
}

@compute @workgroup_size(8, 8)
fn cs_rings(@builtin(global_invocation_id) gid: vec3<u32>) {
    if gid.x >= params.w || gid.y >= params.h {
        return;
    }
    var es: array<f32, 7>;
    var ws: array<f32, 7>;
    var n = 0u;
    for (var i = 0u; i < params.n_rings; i++) {
        if n == MAX_RINGS {
            break;
        }
        let col = cols[i * params.w + gid.x];
        let row = rows[i * params.h + gid.y];
        if col.x < 0.0 || row.x < 0.0 {
            continue;
        }
        let a = ring_eval(i, i32(col.x), i32(row.x), col.y, row.y, row.z, u32(row.w));
        if !a.ok || a.w <= 0.0 {
            continue;
        }
        es[n] = a.e;
        ws[n] = a.w;
        n += 1u;
        if a.w >= 1.0 {
            break;
        }
    }
    var height = 0.0;
    var trust = 0.0;
    for (var k = n; k > 0u; k--) {
        let e = es[k - 1u];
        let w = ws[k - 1u];
        if w >= 1.0 {
            height = e;
            trust = 1.0;
        } else {
            height = height + w * (e - height);
            trust = 1.0 - (1.0 - w) * (1.0 - trust);
        }
    }
    answer[gid.y * params.w + gid.x] = vec2<f32>(height, trust);
}

// ---------------------------------------------------------------------------------------
// The rings AT a point and the slope of their surface there (docs/74 section 10).
//
// The truth is `TileStore::stack_at` and `TileStore::stack_slope`; this follows
// `DeviceRings::point_answer` line for line. A point's place in each ring arrives worked out
// in f64 (`pcols`, `prows`), and so does what a metre of baseline is in the scheme's unit
// square at the point's latitude (`plat`); the four neighbours a baseline away are that
// place plus a small offset, never a projection.

struct PointParams {
    w: u32,
    h: u32,
    n_rings: u32,
    // Where this grid's columns begin in `pcols`, its rows in `prows` and `plat`, and its
    // points in `panswer`: many grids are asked in one go, each with its own parameters.
    col_off: u32,
    // The coarsest datum's step, metres: the feature size beneath the last ring.
    raster_step: f32,
    row_off: u32,
    lat_off: u32,
    out_off: u32,
    // The same grid asked OVER each point's footprint as well (`cols` and `rows`, as
    // `cs_rings` reads them, from these offsets), where `has_foot` is not zero.
    foot_col_off: u32,
    foot_row_off: u32,
    has_foot: u32,
    // The relief ladder at each point as well (docs/74 §10), where not zero.
    has_relief: u32,
    // In `rpoints`: four words a point, four a row, one a ring and row.
    pt_off: u32,
    urow_off: u32,
    ringrow_off: u32,
    // The raster's place of each column (in `pcols`) and of each row (two entries a row in
    // `prows`), and the raster itself in `rtables`.
    rcol_off: u32,
    rrow_off: u32,
    raster_w: u32,
    raster_h: u32,
    raster_off: u32,
    // Each material's 25 amplitudes and its friction, in `rtables`.
    amp_off: u32,
    // The body has a height field whose levels are datums too.
    heights_present: u32,
    // The octaves carried to this grid's texel and those down to the model's floor: the
    // whole ones, the fraction of the last, and whether there are any (bit 0, bit 1).
    whole_c: u32,
    whole_f: u32,
    frac_c: f32,
    frac_f: f32,
    some: u32,
    // The value noise's slope moments, and the ladder's base feature, metres.
    k: f32,
    cross: f32,
    base_m: f32,
    // Spare: the rows state a ring's pixel, and the axes a metre of baseline, on the body
    // (`TileStore::set_body_radius`), so the stack's slope is already the ground's.
    _spare_slope: f32,
    // The body's height field on the device (docs/74 §11), where `has_field` is not zero:
    // its header in `rtables`, and this grid's place in each of its levels, for each
    // column (in `pcols`) and each row (in `prows`).
    field_off: u32,
    fcol_off: u32,
    frow_off: u32,
    has_field: u32,
    _pad2: u32,
    _pad3: u32,
    _pad4: u32,
}

@group(0) @binding(7) var<uniform> pparams: PointParams;
// For each ring, each column: grid cell (signed, may lie outside the grid), where in it.
@group(0) @binding(8) var<storage, read> pcols: array<vec2<f32>>;
// For each ring, each row: grid cell (signed), where in it, the ring's pixel in metres.
// From `lat_off`, for each row: the easting of a metre of baseline, and the northing's
// series, unit square. From `foot_row_off` the footprint's rows as `cs_rings` reads them
// (and its columns in `pcols` from `foot_col_off`).
@group(0) @binding(9) var<storage, read> prows: array<vec4<f32>>;
// Sixteen a texel: trust, feature size m, slope (-1 where there is none), which rings are
// in the stack (a bit a ring), the first four of their weights, finest first; then the stack
// OVER the footprint: its height above a beneath of zero, its trust, its feature size, and
// one where it was asked; then the relief ladder: the relief carried to the texel, m, the
// slope variance of the rungs beneath it, the raster's own slope, and one where the ladder
// is the device's to answer.
@group(0) @binding(11) var<storage, read_write> panswer: array<f32>;

struct StackAnswer {
    h: f32,
    trust: f32,
    base: f32,
    mask: u32,
    ws: array<f32, 7>,
}

// The stack where the point's place in each ring is moved by (de, dy) of the unit square.
fn stack_beside(x: u32, y: u32, de: f32, dy: f32) -> StackAnswer {
    var es: array<f32, 7>;
    var ws: array<f32, 7>;
    var ps: array<f32, 7>;
    var n = 0u;
    var mask = 0u;
    for (var i = 0u; i < pparams.n_rings; i++) {
        if n == MAX_RINGS {
            break;
        }
        let col = pcols[pparams.col_off + i * pparams.w + x];
        let row = prows[pparams.row_off + i * pparams.h + y];
        let scale = f32(1u << grids[i].w);
        let fx = col.y + de * scale;
        let fy = row.y + dy * scale;
        let a = ring_eval(
            i,
            i32(col.x) + i32(floor(fx)),
            i32(row.x) + i32(floor(fy)),
            fx - floor(fx),
            fy - floor(fy),
            0.0,
            1u,
        );
        if !a.ok || a.w <= 0.0 {
            continue;
        }
        es[n] = a.e;
        ws[n] = a.w;
        ps[n] = row.z;
        mask |= 1u << i;
        n += 1u;
        if a.w >= 1.0 {
            break;
        }
    }
    var out: StackAnswer;
    out.h = 0.0;
    out.trust = 0.0;
    out.base = pparams.raster_step;
    out.mask = mask;
    out.ws = ws;
    for (var k = n; k > 0u; k--) {
        let e = es[k - 1u];
        let w = ws[k - 1u];
        if w >= 1.0 {
            out.h = e;
            out.trust = 1.0;
            out.base = ps[k - 1u];
        } else {
            out.h = out.h + w * (e - out.h);
            out.trust = 1.0 - (1.0 - w) * (1.0 - out.trust);
            out.base = out.base * pow(ps[k - 1u] / out.base, w);
        }
    }
    for (var k = n; k < MAX_RINGS; k++) {
        out.ws[k] = 0.0;
    }
    return out;
}

// ---- The relief ladder (docs/74 §10) ----------------------------------------------------
// `surface_detail::micro_relief_stacked_from` and `relief_slope_variances_from`, rung for
// rung. Every DECISION is the CPU's, made in f64 and handed over as an integer: the lattice
// coordinate, how many rungs each ring measures, which rung is the last and how much of it,
// how deep the lattice's cells stay in range. The device hashes the same integer cells and
// does the sums in f32.

// The raster as metres (after `rtables`' material tables), and the ladder's small tables.
@group(0) @binding(12) var<storage, read> rtables: array<f32>;
// Per point: the lattice coordinate along x (low word, high word), then the material's
// index (bits 0-15), the deepest halving whose cell along x is in range (16-23) and "no
// relief here" (bit 24). Per row: the coordinate along z, and its deepest halving. Per ring
// and row: how many rungs the ring's pixel measures (bits 0-7), and whether the pixel is no
// coarser than the height field's finest texel (bit 8).
@group(0) @binding(13) var<storage, read> rpoints: array<u32>;

const LATTICE_BITS: u32 = 44u;

// `world::lattice_cell`: the cell of a 64-bit lattice coordinate at a shift of 19..43.
fn lattice_cell(lo: u32, hi: u32, s: u32) -> i32 {
    if s > 32u {
        return bitcast<i32>(hi) >> (s - 32u);
    }
    if s == 32u {
        return bitcast<i32>(hi);
    }
    return bitcast<i32>((lo >> s) | (hi << (32u - s)));
}

// The place inside the cell, in 24 bits.
fn lattice_frac(lo: u32, hi: u32, s: u32) -> u32 {
    if s >= 24u {
        let t = s - 24u;
        if t == 0u {
            return lo & 0xFFFFFFu;
        }
        return ((lo >> t) | (hi << (32u - t))) & 0xFFFFFFu;
    }
    return (lo & ((1u << s) - 1u)) << (24u - s);
}

// `world::hash2`.
fn hash2(x: i32, z: i32) -> f32 {
    var h = bitcast<u32>(x) * 374761393u + bitcast<u32>(z) * 668265263u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    return f32((h ^ (h >> 16u)) & 0xffffu) / 65535.0;
}

// `world::value_noise_lattice` at `halvings` of the base.
fn lattice_noise(xlo: u32, xhi: u32, zlo: u32, zhi: u32, halvings: u32) -> f32 {
    let s = LATTICE_BITS - halvings;
    let x0 = lattice_cell(xlo, xhi, s);
    let z0 = lattice_cell(zlo, zhi, s);
    let fx = f32(lattice_frac(xlo, xhi, s)) / 16777216.0;
    let fz = f32(lattice_frac(zlo, zhi, s)) / 16777216.0;
    let tx = fx * fx * (3.0 - 2.0 * fx);
    let tz = fz * fz * (3.0 - 2.0 * fz);
    let x1 = bitcast<i32>(bitcast<u32>(x0) + 1u);
    let z1 = bitcast<i32>(bitcast<u32>(z0) + 1u);
    let a = hash2(x0, z0);
    let b = hash2(x1, z0);
    let c = hash2(x0, z1);
    let d = hash2(x1, z1);
    let top = a + (b - a) * tx;
    let bot = c + (d - c) * tx;
    return top + (bot - top) * tz;
}

fn raster_texel(x: i32, y: i32) -> f32 {
    let w = i32(pparams.raster_w);
    let xx = ((x % w) + w) % w;
    let yy = clamp(y, 0, i32(pparams.raster_h) - 1);
    return rtables[pparams.raster_off + u32(yy) * pparams.raster_w + u32(xx)];
}

// `Raster::elevation_m_at`, floored at zero as `coarse_slope_at` reads it: the column's
// place moved `dx` texels, the row's given.
fn raster_ground(col: vec2<f32>, dx: f32, cy: f32, ty: f32) -> f32 {
    let sx = col.y + dx;
    let ox = floor(sx);
    let tx = sx - ox;
    let x0 = i32(col.x) + i32(ox);
    let y0 = i32(cy);
    let top = raster_texel(x0, y0) * (1.0 - tx) + raster_texel(x0 + 1, y0) * tx;
    let bot = raster_texel(x0, y0 + 1) * (1.0 - tx) + raster_texel(x0 + 1, y0 + 1) * tx;
    return max(top * (1.0 - ty) + bot * ty, 0.0);
}

// ---- The body's height field (`terra::heights::Store`), docs/74 §11 ----
//
// In `rtables` from `field_off`: the number of levels, the metres one height code is, and
// where the tiles begin; then twelve floats a level, finest first: the grid's width and
// height in texels, its texel in metres, the rungs of the ladder that texel measures, the
// rectangle of tiles its lookup covers (first row, first column, rows, columns) and where
// the lookup begins. A lookup entry is 0 for a tile not held, else 1 + 16 × its slot + which
// of the tiles north, east, south and west of it are held. A tile is 257 × 257 codes, row 0
// the row north of its own.

const FIELD_TILE: i32 = 256;
const FIELD_SPAN: u32 = 257u;
const FIELD_FADE: f32 = 64.0;

fn field_head(i: u32) -> f32 {
    return rtables[pparams.field_off + i];
}

fn field_level(j: u32, i: u32) -> f32 {
    return rtables[pparams.field_off + 4u + j * 12u + i];
}

// `Store::level_at`: a level's height and its say at a cell and a place in it; the third is
// zero where the tile is not held.
fn field_level_at(j: u32, cx: i32, fx: f32, cy: i32, fy: f32) -> vec3<f32> {
    let col = cx / FIELD_TILE;
    let row = (cy + 1) / FIELD_TILE;
    let r = cy + 1 - row * FIELD_TILE;
    let c = cx - col * FIELD_TILE;
    let lr = row - i32(field_level(j, 4u));
    let lc = col - i32(field_level(j, 5u));
    let rows = i32(field_level(j, 6u));
    let cols = i32(field_level(j, 7u));
    if lr < 0 || lc < 0 || lr >= rows || lc >= cols {
        return vec3<f32>(0.0, 0.0, 0.0);
    }
    let e = u32(rtables[u32(field_level(j, 8u)) + u32(lr * cols + lc)]);
    if e == 0u {
        return vec3<f32>(0.0, 0.0, 0.0);
    }
    let slot = (e - 1u) >> 4u;
    let beside = (e - 1u) & 15u;
    let i = u32(field_head(2u)) + slot * FIELD_SPAN * FIELD_SPAN + u32(r) * FIELD_SPAN + u32(c);
    let top = rtables[i] * (1.0 - fx) + rtables[i + 1u] * fx;
    let bot = rtables[i + FIELD_SPAN] * (1.0 - fx) + rtables[i + FIELD_SPAN + 1u] * fx;
    let h = (top * (1.0 - fy) + bot * fy) * field_head(1u);
    let x = f32(c) + 0.5 + fx;
    let y = f32(r) - 0.5 + fy;
    let side = f32(FIELD_TILE);
    let inset = vec4<f32>(y, side - x, side - y, x);
    var say = 1.0;
    for (var k = 0u; k < 4u; k++) {
        if (beside & (1u << k)) == 0u {
            let s = clamp((inset[k] - 0.5) / FIELD_FADE, 0.0, 1.0);
            say = min(say, s * s * (3.0 - 2.0 * s));
        }
    }
    return vec3<f32>(h, say, 1.0);
}

struct FieldAnswer {
    h: f32,
    ok: bool,
    // The levels that answered, finest first, and each one's say; the last has a whole say.
    n: u32,
    level: array<u32, 4>,
    say: array<f32, 4>,
}

// `Store::answer_at` with no footprint, at the grid's point `(x, y)` moved `east` and
// `north` baselines of level `k`'s texel (each −1, 0 or 1): the finest level held there,
// fading to the level above toward an edge with nothing held beyond it.
fn field_at(x: u32, y: u32, east: f32, north: f32, k: u32) -> FieldAnswer {
    var out: FieldAnswer;
    out.ok = false;
    out.n = 0u;
    let levels = u32(field_head(0u));
    let run = field_level(k, 2u);
    var over: array<f32, 4>;
    var floor_h = 0.0;
    var found = false;
    for (var j = 0u; j < levels; j++) {
        let col = pcols[pparams.fcol_off + j * pparams.w + x];
        let row = prows[pparams.frow_off + j * pparams.h + y];
        let gw = i32(field_level(j, 0u));
        let gh = i32(field_level(j, 1u));
        // The column's place moved east, the nearer way round; the row's moved north,
        // held to the grid as `Store::cell` holds it.
        let sx = col.y + east * row.z * run * f32(gw);
        let ox = floor(sx);
        var cx = (i32(col.x) + i32(ox)) % gw;
        if cx < 0 {
            cx += gw;
        }
        var fx = sx - ox;
        let sy = row.y - north * row.w * run * f32(gh);
        let oy = floor(sy);
        var cy = i32(row.x) + i32(oy);
        var fy = sy - oy;
        if cy < 0 {
            cy = 0;
            fy = 0.0;
        }
        if cy > gh - 2 {
            cy = gh - 2;
            fy = 1.0;
        }
        let a = field_level_at(j, cx, fx, cy, fy);
        if a.z == 0.0 {
            continue;
        }
        if a.y >= 1.0 || j == levels - 1u || out.n == 3u {
            floor_h = a.x;
            out.level[out.n] = j;
            out.say[out.n] = 1.0;
            found = true;
            break;
        }
        if a.y > 0.0 {
            out.level[out.n] = j;
            out.say[out.n] = a.y;
            over[out.n] = a.x;
            out.n += 1u;
        }
    }
    if !found {
        return out;
    }
    var h = floor_h;
    for (var i = out.n; i > 0u; i--) {
        h += (over[i - 1u] - h) * out.say[i - 1u];
    }
    out.h = h;
    out.n += 1u;
    out.ok = true;
    return out;
}

struct Relief {
    relief: f32,
    var_below: f32,
    s_coarse: f32,
    ok: f32,
}

fn relief_at(x: u32, y: u32, here: StackAnswer, slope: f32) -> Relief {
    var out = Relief(0.0, 0.0, 0.0, 0.0);
    if pparams.has_relief == 0u {
        return out;
    }
    // The rings of the point's stack as datums: how many rungs each measures, and its
    // weight. A stack deeper than four is the CPU's, as its weights are.
    var measured: array<u32, 8>;
    var trust: array<f32, 8>;
    var n = 0u;
    // The height field's levels are datums too. Where the field is not on the device the
    // ladder is the device's only where they cannot matter, which is where a ring no
    // coarser than the field's finest texel is wholly believed (every rung a level could
    // measure, it has).
    var covered = pparams.heights_present == 0u || pparams.has_field != 0u;
    for (var i = 0u; i < pparams.n_rings; i++) {
        if (here.mask & (1u << i)) == 0u {
            continue;
        }
        if n == 4u {
            return out;
        }
        let rr = rpoints[pparams.ringrow_off + i * pparams.h + y];
        measured[n] = rr & 0xFFu;
        trust[n] = clamp(here.ws[n], 0.0, 1.0);
        if here.ws[n] >= 1.0 && (rr & 0x100u) != 0u {
            covered = true;
        }
        n += 1u;
    }
    if !covered {
        return out;
    }
    var first_level = 0u;
    if pparams.has_field != 0u {
        // A row the CPU keeps (against a pole, where the baseline leaves the grid).
        if prows[pparams.frow_off + y].w < 0.0 {
            return out;
        }
        let f = field_at(x, y, 0.0, 0.0, 0u);
        if !f.ok {
            return out;
        }
        first_level = f.level[0];
        for (var d = 0u; d < f.n; d++) {
            measured[n] = u32(field_level(f.level[d], 3u));
            trust[n] = clamp(f.say[d], 0.0, 1.0);
            n += 1u;
        }
    }
    if pparams.raster_w != 0u {
        // The raster's own slope over one of its steps (`Terra::coarse_slope_at`).
        let col = pcols[pparams.rcol_off + x];
        let r0 = prows[pparams.rrow_off + 2u * y];
        let r1 = prows[pparams.rrow_off + 2u * y + 1u];
        let run = max(pparams.raster_step, 1.0);
        let north = raster_ground(col, 0.0, r0.x, r0.y);
        let south = raster_ground(col, 0.0, r0.z, r0.w);
        let east = raster_ground(col, r1.z, r1.x, r1.y);
        let west = raster_ground(col, -r1.z, r1.x, r1.y);
        let gn = (north - south) / (2.0 * run);
        let ge = (east - west) / (2.0 * run);
        out.s_coarse = sqrt(gn * gn + ge * ge);
    } else {
        // A body with no raster: its height field's slope over the texel that answers.
        if pparams.has_field == 0u {
            return out;
        }
        let run = max(field_level(first_level, 2u), 1.0);
        let north = field_at(x, y, 0.0, 1.0, first_level);
        let south = field_at(x, y, 0.0, -1.0, first_level);
        let east = field_at(x, y, 1.0, 0.0, first_level);
        let west = field_at(x, y, -1.0, 0.0, first_level);
        if !(north.ok && south.ok && east.ok && west.ok) {
            return out;
        }
        let gn = (north.h - south.h) / (2.0 * run);
        let ge = (east.h - west.h) / (2.0 * run);
        out.s_coarse = sqrt(gn * gn + ge * ge);
    }
    out.ok = 1.0;
    let p = pparams.pt_off + (y * pparams.w + x) * 4u;
    let word = rpoints[p + 2u];
    if (word & 0x1000000u) != 0u {
        return out;
    }
    let table = pparams.amp_off + (word & 0xFFFFu) * 27u;
    let mu = rtables[table + 25u];
    var s_fine = out.s_coarse;
    if slope >= 0.0 {
        s_fine = slope;
    }
    let fc = clamp(out.s_coarse / mu, 0.0, 1.0);
    let ff = clamp(s_fine / mu, 0.0, 1.0);
    if fc <= 0.0 && ff <= 0.0 {
        return out;
    }
    let xlo = rpoints[p];
    let xhi = rpoints[p + 1u];
    let r = pparams.urow_off + y * 4u;
    let zlo = rpoints[r];
    let zhi = rpoints[r + 1u];
    let deepest = min((word >> 16u) & 0xFFu, rpoints[r + 2u]);
    let some_c = (pparams.some & 1u) != 0u;
    let some_f = (pparams.some & 2u) != 0u;
    let last_c = min(pparams.whole_c, 24u);
    let last_f = min(pparams.whole_f, 24u);
    // The slope sum (surface_detail::SlopeSum, docs/46 row 116): the rungs friction holds
    // take at most the fraction that leaves the measured slope and their own steepest
    // (3·A·U/λ each) within mu. The whole ladder is summed whatever is drawn.
    let held = u32(rtables[table + 26u]);
    var steepest = 0.0;
    for (var i = 0u; i < held; i++) {
        var unmeasured = 1.0;
        for (var d = 0u; d < n; d++) {
            if i < measured[d] {
                unmeasured *= 1.0 - trust[d];
            }
        }
        if unmeasured > 0.0 {
            steepest += 3.0 * rtables[table + i] * unmeasured / (pparams.base_m / f32(1u << (i + 1u)));
        }
    }
    var fc_held = fc;
    var ff_held = ff;
    if steepest > 0.0 {
        fc_held = min(fc, clamp((1.0 - fc) * mu / steepest, 0.0, 1.0));
        ff_held = min(ff, clamp((1.0 - ff) * mu / steepest, 0.0, 1.0));
    }
    var relief = 0.0;
    var var_c = 0.0;
    var var_f = 0.0;
    var above_c = 0.0;
    var above_f = 0.0;
    for (var i = 0u; i <= 24u; i++) {
        let in_c = some_c && i <= last_c;
        let in_f = some_f && i <= last_f;
        if !in_c && !in_f {
            break;
        }
        let wavelength = pparams.base_m / f32(1u << (i + 1u));
        var unmeasured = 1.0;
        for (var d = 0u; d < n; d++) {
            if i < measured[d] {
                unmeasured *= 1.0 - trust[d];
            }
        }
        let believed = 1.0 - unmeasured;
        var fraction = ff + believed * (fc - ff);
        if i < held {
            fraction = ff_held + believed * (fc_held - ff_held);
        }
        let amp = rtables[table + i] * fraction;
        var weight_c = 1.0;
        if i == pparams.whole_c {
            weight_c = pparams.frac_c;
        }
        if in_c {
            if unmeasured > 0.0 && weight_c > 0.0 && fraction > 0.0 && i + 1u <= deepest {
                let noise = lattice_noise(xlo, xhi, zlo, zhi, i + 1u) - 0.5;
                relief += noise * 2.0 * amp * weight_c * unmeasured;
            }
            if some_f {
                let per_unit = 2.0 * amp * weight_c * unmeasured / wavelength;
                var_c += per_unit * per_unit * pparams.k + 2.0 * above_c * per_unit * pparams.cross;
                above_c = per_unit;
            }
        }
        if in_f {
            var weight_f = 1.0;
            if i == pparams.whole_f {
                weight_f = pparams.frac_f;
            }
            let per_unit = 2.0 * amp * weight_f * unmeasured / wavelength;
            var_f += per_unit * per_unit * pparams.k + 2.0 * above_f * per_unit * pparams.cross;
            above_f = per_unit;
        }
    }
    out.relief = relief;
    if some_f {
        out.var_below = max(var_f - var_c, 0.0);
    }
    return out;
}

@compute @workgroup_size(8, 8)
fn cs_point(@builtin(global_invocation_id) gid: vec3<u32>) {
    if gid.x >= pparams.w || gid.y >= pparams.h {
        return;
    }
    let here = stack_beside(gid.x, gid.y, 0.0, 0.0);
    var slope = -1.0;
    if here.trust > 0.0 {
        let run = max(here.base, 1.0);
        let k = prows[pparams.lat_off + gid.y];
        // North and south: the series about the row, in metres signed.
        let dn = k.y * run + 0.5 * k.z * run * run + k.w * run * run * run / 6.0;
        let ds = -k.y * run + 0.5 * k.z * run * run - k.w * run * run * run / 6.0;
        let north = stack_beside(gid.x, gid.y, 0.0, dn);
        let south = stack_beside(gid.x, gid.y, 0.0, ds);
        let east = stack_beside(gid.x, gid.y, k.x * run, 0.0);
        let west = stack_beside(gid.x, gid.y, -k.x * run, 0.0);
        if north.trust > 0.0 && south.trust > 0.0 && east.trust > 0.0 && west.trust > 0.0 {
            let gn = (max(north.h, 0.0) - max(south.h, 0.0)) / (2.0 * run);
            let ge = (max(east.h, 0.0) - max(west.h, 0.0)) / (2.0 * run);
            slope = sqrt(gn * gn + ge * ge);
        }
    }
    // The stack over the footprint: `cs_rings`' walk, and the feature size folded with it.
    var foot = vec4<f32>(0.0, 0.0, pparams.raster_step, 0.0);
    if pparams.has_foot != 0u {
        var es: array<f32, 7>;
        var ws: array<f32, 7>;
        var ps: array<f32, 7>;
        var n = 0u;
        for (var i = 0u; i < pparams.n_rings; i++) {
            if n == MAX_RINGS {
                break;
            }
            let col = pcols[pparams.foot_col_off + i * pparams.w + gid.x];
            let row = prows[pparams.foot_row_off + i * pparams.h + gid.y];
            if col.x < 0.0 || row.x < 0.0 {
                continue;
            }
            let a = ring_eval(i, i32(col.x), i32(row.x), col.y, row.y, row.z, u32(row.w));
            if !a.ok || a.w <= 0.0 {
                continue;
            }
            es[n] = a.e;
            ws[n] = a.w;
            ps[n] = prows[pparams.row_off + i * pparams.h + gid.y].z;
            n += 1u;
            if a.w >= 1.0 {
                break;
            }
        }
        for (var k = n; k > 0u; k--) {
            let e = es[k - 1u];
            let w = ws[k - 1u];
            if w >= 1.0 {
                foot.x = e;
                foot.y = 1.0;
                foot.z = ps[k - 1u];
            } else {
                foot.x = foot.x + w * (e - foot.x);
                foot.y = 1.0 - (1.0 - w) * (1.0 - foot.y);
                foot.z = foot.z * pow(ps[k - 1u] / foot.z, w);
            }
        }
        foot.w = 1.0;
    }
    let relief = relief_at(gid.x, gid.y, here, slope);
    let o = (pparams.out_off + gid.y * pparams.w + gid.x) * 16u;
    panswer[o + 12u] = relief.relief;
    panswer[o + 13u] = relief.var_below;
    panswer[o + 14u] = relief.s_coarse;
    panswer[o + 15u] = relief.ok;
    panswer[o + 8u] = foot.x;
    panswer[o + 9u] = foot.y;
    panswer[o + 10u] = foot.z;
    panswer[o + 11u] = foot.w;
    panswer[o] = here.trust;
    panswer[o + 1u] = here.base;
    panswer[o + 2u] = slope;
    panswer[o + 3u] = f32(here.mask);
    panswer[o + 4u] = here.ws[0];
    panswer[o + 5u] = here.ws[1];
    panswer[o + 6u] = here.ws[2];
    panswer[o + 7u] = here.ws[3];
}
