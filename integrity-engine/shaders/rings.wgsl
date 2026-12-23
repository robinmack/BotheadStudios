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
// For each ring: grid width, grid height, where its cells begin, unused.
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
        let g = grids[i];
        var r: Ring;
        r.gw = i32(g.x);
        r.gh = i32(g.y);
        r.off = i32(g.z);
        r.cx = i32(col.x);
        r.cy = i32(row.x);
        r.home = cell_at(r, 0, 0);
        if (r.home.y & HELD) == 0u {
            continue;
        }
        r.px = i32(r.home.y & 0xFFFFu);
        let ux = col.y;
        let uy = row.y;
        let sx = ux * f32(r.px) - 0.5;
        let sy = uy * f32(r.px) - 0.5;
        let at_point = bilinear(r, sx, sy);
        if !at_point.ok {
            continue;
        }
        var e = at_point.v;
        let taps = u32(row.w);
        if taps >= 2u {
            var sum = 0.0;
            var read = 0u;
            for (var j = 0u; j < taps; j++) {
                for (var k = 0u; k < taps; k++) {
                    let ox = ((f32(k) + 0.5) / f32(taps) - 0.5) * row.z;
                    let oy = ((f32(j) + 0.5) / f32(taps) - 0.5) * row.z;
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
        if weight <= 0.0 {
            continue;
        }
        es[n] = e;
        ws[n] = weight;
        n += 1u;
        if weight >= 1.0 {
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
