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
    _pad: u32,
}

@group(0) @binding(7) var<uniform> pparams: PointParams;
// For each ring, each column: grid cell (signed, may lie outside the grid), where in it.
@group(0) @binding(8) var<storage, read> pcols: array<vec2<f32>>;
// For each ring, each row: grid cell (signed), where in it, the ring's pixel in metres.
@group(0) @binding(9) var<storage, read> prows: array<vec4<f32>>;
// For each row: the easting of a metre of baseline, and the northing's series, unit square.
@group(0) @binding(10) var<storage, read> plat: array<vec4<f32>>;
// Twelve a texel: trust, feature size m, slope (-1 where there is none), which rings are in
// the stack (a bit a ring), the first four of their weights, finest first; then the stack
// OVER the footprint: its height above a beneath of zero, its trust, its feature size, and
// one where it was asked.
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

@compute @workgroup_size(8, 8)
fn cs_point(@builtin(global_invocation_id) gid: vec3<u32>) {
    if gid.x >= pparams.w || gid.y >= pparams.h {
        return;
    }
    let here = stack_beside(gid.x, gid.y, 0.0, 0.0);
    var slope = -1.0;
    if here.trust > 0.0 {
        let run = max(here.base, 1.0);
        let k = plat[pparams.lat_off + gid.y];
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
            let col = cols[pparams.foot_col_off + i * pparams.w + gid.x];
            let row = rows[pparams.foot_row_off + i * pparams.h + gid.y];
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
    let o = (pparams.out_off + gid.y * pparams.w + gid.x) * 12u;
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
