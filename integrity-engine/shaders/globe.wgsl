// docs/43 Phase 3 — the displaced Earth globe surface. Same uniform layout as space.wgsl, but the fragment
// uses the PER-VERTEX colour (biome albedo, baked into the cube-sphere mesh) instead of a single body tint,
// and adds a cheap view-dependent atmospheric limb (a blue Fresnel rim on the day side) so it reads as a
// blue-marble. `tint` multiplies the vertex colour (so the ocean sphere can be tinted water-blue with a white
// mesh).
//
// ★ TWO FRAGMENT ENTRIES, ONE SHADING (docs/73 §2a). `fs_main` shades a mesh whose vertices carry their
// own colour, material and roughness — the plants, the gun, the space band's bodies. `fs_ground` shades
// Terra's ground, whose mesh carries SHAPE ONLY: its colour, roughness and grain layer are read per
// fragment from the appearance pyramid (`terra::pyramid`), at the footprint this pixel actually sees,
// anchored to the world. Both end in `shade`, so the two cannot light the same surface two ways.
//
// CAMERA-RELATIVE-EYE: every position reaching this shader has the eye at the ORIGIN (the convention in
// terra::fly_camera); the cap's vertices are emitted eye-relative in f64, the globe's model matrix carries a
// −eye translation built in f64. So the view direction is simply -wpos, and `emissive.xyz` is free to carry
// the TRIPLANAR ANCHOR: the eye folded modulo the 8 m texture tile, re-added before texture projection so the
// relief stays glued to the surface (an unanchored camera-relative position would drag the texture with the
// camera). Folding keeps it small enough that adding it back costs no precision.

struct U {
    view_proj : mat4x4<f32>,
    model     : mat4x4<f32>,
    light_dir : vec4<f32>,  // xyz = direction TO the sun, w = twilight half-angle (rad)
    tint      : vec4<f32>,  // multiplies the vertex colour
    emissive  : vec4<f32>,  // xyz = triplanar anchor (the eye mod the 8 m texture tile, display units)
    atm       : vec4<f32>,  // xyz = Rayleigh optical depth per band (docs/26), w = sun gain
    glow      : vec4<f32>,  // rgb = Planck colour of the surface's own temperature, w = its radiance gain
    // ★ THE PLANTS' HAND-OVER (docs/46 row 118), in the two slots a crater once used (docs/46 row
    // 54; `SKYLIGHT_UNIFORM_OFFSET` names a byte offset PAST them, so they stay where they are).
    // plants: x = the angular size (rad) at which a plant stops being geometry, as shown this
    // frame; y = a gate's controls (1 when plants are not shown at all, as geometry or as their share; 2 when every plant of the set is drawn whole); z = the height of the eye the set was scattered for over its own ground (m); w = 1 when a set
    // of plants is drawn at all. plants_from: xyz = where the eye stood when the set was
    // scattered, from this frame's eye (display units); w = the set's own cut (rad).
    plants       : vec4<f32>,
    plants_from  : vec4<f32>,
    // ★ WHERE THE EYE STANDS IN THIS BODY'S AIR (docs/66): xyz = its local zenith from the body's
    // centre (unit), w = its altitude above SEA LEVEL in metres. Formed in f64 on the CPU — a camera at
    // head height is 3e-7 of Earth's radius, and reconstructing that from two f32 radii returns noise.
    eye_air   : vec4<f32>,
    // The column's shape: x = scale height (m), y = surface radius (m), z = where the column stops
    // (m above the surface), w = metres per display unit.
    air2      : vec4<f32>,
    // ★★ THE SKY'S OWN LIGHT (docs/46 row 56). `atmosphere::sky_light` projects the hemispherical
    // integral onto two spherical-harmonic bands once per frame on the CPU; here it costs one dot
    // product per band. `sky_ambient.xyz` is the orientation-independent term, `sky_grad_*` the
    // gradient in world axes. All zero for a body with no air, so vacuum lights nothing with no branch.
    sky_ambient : vec4<f32>,
    sky_grad_r  : vec4<f32>,
    sky_grad_g  : vec4<f32>,
    sky_grad_b  : vec4<f32>,
};
@group(0) @binding(0) var<uniform> u : U;
// The material texture arrays (docs/12): albedo for reference, NORMAL for relief lighting. Terra bakes
// per-vertex biome albedo into the mesh, so the colour still comes from `i.col` — what the shader gained
// is the material INDEX, so it can look up that material's real surface relief.
@group(0) @binding(1) var tex : texture_2d_array<f32>;
@group(0) @binding(2) var samp : sampler;
@group(0) @binding(4) var ntex : texture_2d_array<f32>;

// ★★★ THE APPEARANCE PYRAMID (docs/73 §2a, `terra::pyramid`) — bound only to the GROUND pipeline.
// Two world-anchored equirectangular pyramids: the GLOBE (the shipped rasters' own grid, one point per
// texel, eleven levels to two texels for the planet) and the PATCH (a window over the streamed
// elevation tiles, every texel the appearance integral over the measured ground inside it, its
// coarsest level the globe's finest). Each holds the footprint's albedo in season (sRGB, filtered in
// linear light) with the RMS slope angle the mesh is not showing in alpha, and the dominant material —
// the grain layer — as an integer texture read without filtering.
struct Appear {
    eye    : vec4<f32>,  // xyz = the eye from the body's centre (display units), w = metres per display unit
    globe  : vec4<f32>,  // x = texels per degree of longitude, y = per degree of latitude, z = levels, w = radius (m)
    window : vec4<f32>,  // x = west edge (deg), y = north edge (deg), z = texels per degree lon, w = per degree lat
    window2: vec4<f32>,  // x = width (texels), y = height, z = levels, w = 1 when a patch is held
    scale  : vec4<f32>,  // x = the relief exaggeration the mesh is drawn with, y = the finest patch level that may be read, z = how far the picture has gone over from the far field before (1: all the way)
    ring   : vec4<f32>,  // the nest's ring: x = west edge (deg), y = north edge (deg), z = texels per degree lon, w = per degree lat
    ring2  : vec4<f32>,  // x = width (texels), y = height, z = levels, w = 1 when a ring is drawn
};
@group(1) @binding(0) var<uniform> ap : Appear;
@group(1) @binding(1) var g_look : texture_2d<f32>;
@group(1) @binding(2) var g_mat  : texture_2d<u32>;
@group(1) @binding(3) var p_look : texture_2d<f32>;
@group(1) @binding(4) var p_mat  : texture_2d<u32>;
// The globe's sampler magnifies NEAREST: a base texel is one land-cover class, categorical data, and
// a ramp invented between two classes would be a gradient the data does not contain. Both samplers
// minify linearly through the levels — that is the integral, which the levels were built to be.
@group(1) @binding(5) var samp_g : sampler;
@group(1) @binding(6) var samp_p : sampler;
// The mean gradient (east, north) over the texel, as a tangent in half floats: the slope the
// footprint's shape has at this level, which is what the mesh's normal stood for.
@group(1) @binding(7) var g_slope : texture_2d<f32>;
@group(1) @binding(8) var p_slope : texture_2d<f32>;
// ★ The finest patch level that may be read, block by block (docs/46 row 107,
// `pyramid::Build::floor_for_device`): one texel a block of sixteen patch texels, the level in
// 1/255ths, read between blocks so two regions built to different levels meet in a blend.
@group(1) @binding(9) var p_floor : texture_2d<f32>;
// ★ The far field shown BEFORE this one (docs/46 row 115), on the same grid: a far field built
// over several frames arrives over frames (`ap.scale.z` from 0 to 1), a straight mix of the two,
// where it was a change of the whole body's picture in one frame.
@group(1) @binding(10) var gb_look  : texture_2d<f32>;
@group(1) @binding(11) var gb_slope : texture_2d<f32>;
@group(1) @binding(12) var gb_mat   : texture_2d<u32>;
// ★ THE PLANTS TOO SMALL TO DRAW (docs/73 §2b rung 3, docs/46 row 118;
// `Terra::write_canopy_uniform`). What the land cover says of the plants, as means by level
// (`pyramid::Level::cover`): layer 0 = each kind's cover fraction times land (xyz) and land (w);
// layers 1 and 2 = the ground between the plants at the season's two ends, its colour times its
// share (rgb) and its share (a). At the first level, between samples, it is the table the
// plants themselves are scattered from (`Terra::cover_mixture`), so the ground's share of a kind
// is the density its instances stand at; over a wider footprint it is the mean over the
// footprint. (It was the class of the four samples around the pixel's centre at every distance:
// from orbit, speckle.)
// ★ Each pyramid carries them for its own texels (docs/46 row 118): `g_cover` the far field's,
// `p_cover` the detail window's, level for level with the colour, so the ground's mean and the
// plants standing on it ask one store at one footprint. Layer 3 = the liquid's share (x) and
// the share the cover does not map (y). A pyramid with none holds a single empty texel.
@group(1) @binding(13) var g_cover : texture_2d_array<f32>;
@group(1) @binding(16) var p_cover : texture_2d_array<f32>;
// ★ The nest's ring (`terra::nest`, docs/73 §8.11): the liquid's layer alone, at the step of
// the heights the body holds whole, about the eye; a level a mip. One texel where none stands.
@group(1) @binding(17) var r_cover : texture_2d_array<f32>;
struct Canopy {
    dims    : vec4<f32>,             // x = kinds of plant (0 until their looks are counted), y = the land cover's width (samples), z = its height, w = the liquid's material + 1
    height  : vec4<f32>,             // each kind's height (m)
    up      : vec4<f32>,             // xyz = up at the eye, w = the widest angle from straight down the looks hold (rad)
    sunward : vec4<f32>,             // xyz = along the ground toward the Sun; w = 1 when the slope does not change a plant's light (a gate's control)
    foliage : array<vec4<f32>, 4>,   // each kind: rgb = its foliage this season, a = its crown's area (m²)
    share   : array<vec4<f32>, 32>,  // by class: xyz = each kind's cover fraction, w = 1 where the class is land
    bare    : array<vec4<f32>, 32>,  // by class: rgb = the mean colour of what is no kind's foliage, w = its share of the ground
    // ★ The stand's response to the Sun by its height above the ground's own plane
    // (`canopy::BEAM_HEIGHTS`: 13 heights, even in angle from straight below to straight
    // above), by kind; two each: the five cover fractions' responses (x y z w, then x).
    beam    : array<vec4<f32>, 78>,
    bare_other : array<vec4<f32>, 32>,  // `bare` with every material fully turned
    // ★ How far the season has turned by latitude, every degree from the south pole (four to
    // a vec4): a far place has its own season (`turned_at`).
    season  : array<vec4<f32>, 48>,
};
@group(1) @binding(14) var<uniform> canopy : Canopy;
// ★ **THE LOOKS** (docs/46 row 118; `CANOPY_END` in the engine). Twice over, for the two ends
// of the season (nothing turned, everything turned; a stand part-way turned looks their
// straight mix): by kind, by angle from straight down, by bearing from the Sun's, by cover
// fraction 0, ¼, ½, ¾, 1 (`canopy::ZENITHS`, `AZIMUTHS`, `SHARES`), four each (`canopy::Look`):
// a = the ground a stand hides over the ground its crowns stand on; then by band xyz = its
// colour × normal (Sun axes), w = its colour. Then each look's DIRECT light (rgb = the seen
// surface's colour × max(n·sun, 0)) at each of `canopy::SUN_HEIGHTS_DEG`: a far place stands
// under another Sun than the eye, so each fragment reads between the two heights either side
// of its own Sun.
@group(1) @binding(15) var<storage, read> canopy_table : array<vec4<f32>>;

struct VOut {
    // Invariant: the plants are drawn twice (depth first, then the colour of what is
    // seen, `fs_plant_depth`), and the second pass finds the first by its depth.
    @invariant @builtin(position) clip : vec4<f32>,
    @location(0) normal     : vec3<f32>,
    @location(1) wpos       : vec3<f32>,
    @location(2) col        : vec3<f32>,
    @location(3) @interpolate(flat) mat : u32,
    // The RMS slope angle (rad) of the ground this vertex stands for that the MESH IS NOT SHOWING
    // (docs/63). Interpolated, not flat: roughness varies continuously across the ground, and a flat
    // value would draw the mesh's own cell boundaries as shading facets.
    @location(4) rough      : f32,
    // How much of this mesh is drawn (1 for everything but a plant near its hand-over).
    @location(5) fade       : f32,
    // For a plant drawn as an instance: xyz = where it stands, from the eye; w = its kind.
    @location(6) @interpolate(flat) foot : vec4<f32>,
};

@vertex
fn vs_main(@location(0) pos : vec3<f32>, @location(1) nrm : vec3<f32>, @location(2) col : vec3<f32>,
           @location(3) mat : u32, @location(4) rough : f32) -> VOut {
    var o : VOut;
    // ★★★ THE VERTEX IS DRAWN WHERE THE ENGINE PUT IT (docs/46 row 54). A `crater_sink` function stood
    // here and deformed the surface by a paraboloid excavation profile — real physics, on the wrong
    // side of the seam, and the engine's own ground answer had no crater in it as a result. The bowl is
    // now subtracted by `terra::globe_mesh::SurfaceSampler`, so the surface arrives already excavated
    // and this shader states nothing about what happened to it.
    let world = u.model * vec4<f32>(pos, 1.0);
    o.clip = u.view_proj * world;
    o.wpos = world.xyz;
    o.normal = (u.model * vec4<f32>(nrm, 0.0)).xyz;
    o.col = col;
    o.mat = mat;
    o.rough = rough;
    o.fade = 1.0;
    o.foot = vec4<f32>(0.0);
    return o;
}

// ★★ **HOW MUCH OF A PLANT IS ITS OWN GEOMETRY** (docs/73 §2b, docs/46 row 118;
// `flora::instance_weight` is the same arithmetic). `height_m` is the KIND's height and `at` where
// the plant stands, from the eye (display units): a function of the kind and the place alone, so
// an instance and the ground beneath it get the same number, and the plant is drawn once —
// this much as geometry, the rest as its share of the ground's mean.
//
// Two factors. The first is the hand-over itself: 0 where the plant subtends the cut or less, 1
// at twice that, even in the logarithm between. The second says whether the set of plants that
// was scattered HOLDS this one: the set was made from another eye, down to half an octave under
// its cut, and this goes from 1 a quarter octave inside that edge to 0 at it. While the eye is
// within a quarter octave of where the set was made (`flora::Built::still_current`) every plant
// the first factor asks for has the second at 1; when a set is late, its edge fades instead of
// leaving plants out that the ground has already given up.
fn plant_weight(height_m : f32, at : vec3<f32>) -> f32 {
    if (u.plants.w < 0.5) { return 0.0; }
    let m_per_unit = u.air2.w;
    // ★ Which plants the set HOLDS is asked as the scatter asked it (`flora::subtended`): by
    // the distance along the ground from under the eye that scattered them, and that eye's
    // height over its own ground. Asked by the straight line to the plant instead, ground
    // rising toward the eye counted plants the set does not hold: on a six-degree slope the
    // ground gave up their share to instances that were not there, a bare crescent uphill.
    let since = at - u.plants_from.xyz;
    let up = normalize(at + ap.eye.xyz);
    let along = length(since - up * dot(since, up)) * m_per_unit;
    let theta_then = height_m / max(sqrt(along * along + u.plants.z * u.plants.z), 1.0e-6);
    // A gate's control: every plant the set holds drawn whole, and no other.
    if ((u32(u.plants.y) & 2u) != 0u) {
        return select(0.0, 1.0, theta_then * 1.4142135623730951 >= u.plants_from.w);
    }
    let theta = height_m / max(length(at) * m_per_unit, 1.0e-6);
    let handed = clamp(log2(theta / max(u.plants.x, 1.0e-12)), 0.0, 1.0);
    let held = clamp(4.0 * log2(theta_then * 1.4142135623730951 / max(u.plants_from.w, 1.0e-12)), 0.0, 1.0);
    return handed * held;
}

// ★ **THE WEIGHT OF THE PLANTS THAT HIDE A GROUND POINT** (docs/46 row 118, 2026-12-28; decided
// by the Claude on Robin's Mac). What hides a point of the ground is the plants standing under
// the line of sight for as long as that line is inside the stand: from the point back toward
// the eye for the stand's height over the cosine of the line's angle from straight down (no
// flatter than the table's last line, no farther than the eye). The plants' weight
// (`plant_weight`) is summed along that stretch, at the middles of `HAND_STEPS` even parts
// of it. It was asked at the ground point alone: on a flat line the plants in front of a
// point are nearer the eye than it by many times their height, and more of them are drawn.
// <hand-steps>
const HAND_STEPS = 2;
fn plants_weight_over(height_m : f32, at : vec3<f32>, toward : vec3<f32>, up : vec3<f32>) -> f32 {
    let cosine = max(-dot(toward, up), cos(canopy.up.w));
    let reach = min(height_m / cosine / u.air2.w, length(at));
    var sum = 0.0;
    for (var j = 0; j < HAND_STEPS; j++) {
        sum += plant_weight(height_m, at - toward * (reach * (f32(j) + 0.5) / f32(HAND_STEPS)));
    }
    return sum / f32(HAND_STEPS);
}

// **A plant as an instance of its kind's mesh** (docs/73 step 4; docs/46 row 118). The device
// is told what a plant IS: where its foot stands (about the meadow's anchor, display units),
// its size (display units a metre of the kind's mesh), its turn about the vertical (rad) and
// its kind: 24 bytes. The matrix that stands it on its ground is made here, by the geometry
// `assembly::stand_on_body` states: +X along the bearing, +Y up, +Z completing a right-handed
// set, up being the direction from the body's centre. (It was sent whole, 64 bytes a plant.)
@vertex
fn vs_instanced(@location(0) pos : vec3<f32>, @location(1) nrm : vec3<f32>, @location(2) col : vec3<f32>,
                @location(3) mat : u32, @location(4) rough : f32,
                @location(5) stood : vec4<f32>, @location(6) turned : vec3<f32>) -> VOut {
    var o : VOut;
    let foot = (u.model * vec4<f32>(stood.xyz, 1.0)).xyz;
    let kind = i32(turned.y);
    o.fade = plant_weight(canopy.height[kind], foot);
    // w: the kind, and after the point the plant's own draw (`flora::Sited::draw`, the
    // instance's seventh number; it was the turn), for a chance that is the plant's and
    // stays with it. <plant-draw>
    o.foot = vec4<f32>(foot, turned.y + 0.99 * fract(turned.z));
    // A plant with no share of its own is not drawn: every vertex at one point, no triangle.
    if (o.fade <= 0.0) {
        o.clip = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        o.wpos = vec3<f32>(0.0);
        o.normal = vec3<f32>(0.0, 1.0, 0.0);
        o.col = col;
        o.mat = mat;
        o.rough = rough;
        return o;
    }
    let up = normalize(foot + ap.eye.xyz);
    let east = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), up));
    let north = cross(up, east);
    let fwd = north * cos(turned.x) + east * sin(turned.x);
    let side = cross(fwd, up);
    let world = foot + (fwd * pos.x + up * pos.y + side * pos.z) * stood.w;
    o.clip = u.view_proj * vec4<f32>(world, 1.0);
    o.wpos = world;
    o.normal = fwd * nrm.x + up * nrm.y + side * nrm.z;
    o.col = col;
    o.mat = mat;
    o.rough = rough;
    return o;
}

// One texture tile per 8 metres, expressed in DISPLAY units: the metres in a display unit are the
// scene's own (`u.air2.w`), so no body's radius is written here. Without the conversion the relief
// would tile once per 8 display units and be invisible.
const TEX_TILE_M : f32 = 8.0;
const DEG : f32 = 0.017453292519943295;
const HALF_PI : f32 = 1.5707963267948966;

// What the ground looks like at one fragment: the pyramid read at this pixel's own footprint.
struct GroundLook {
    albedo : vec3<f32>,
    sigma  : f32,
    mat    : u32,
    // The footprint's mean gradient (east, north), tangent, at the level read.
    slope  : vec2<f32>,
    // The texel read, metres on the ground (its north–south side): the pyramid's band limit here.
    texel_m : f32,
    // How much of this answer is the detail window's (0 = the far field's alone, 1 = the window's),
    // and the window's own texel at the level read, metres (0 where it does not answer).
    window : f32,
    window_texel_m : f32,
    // The far field's level at this footprint (0 where the footprint is under a texel of it).
    lod : f32,
    // Where on the body this is (degrees).
    lat : f32,
    lon : f32,
    // The share of this footprint that is not under the body's liquid (`dry_share`).
    dry : f32,
    // How far the heights placed the liquid here (the window's weight where its layer of the
    // heights' share answered; 0 where the far field or a name did).
    placed : f32,
    // Where in the detail window this is and the level of it read (`window` is its weight).
    p_uv : vec2<f32>,
    p_l : f32,
    // A gate's instrument (`set_ground_shows_read`): the samples the dry share is read from
    // here, as one over their spacing east plus one over their spacing north (1/m), the far
    // field's and the window's by the window's weight; and the width of the window's fade
    // here, metres (0 outside the window).
    read_per_m : f32,
    fade_m : f32,
};

// The material texel under `uv` at level `l` of an integer pyramid — unfiltered, as a material index
// must be.
fn material_at(t : texture_2d<u32>, uv : vec2<f32>, l : i32) -> u32 {
    let dims = vec2<i32>(textureDimensions(t, l));
    let p = clamp(vec2<i32>(floor(uv * vec2<f32>(dims))), vec2<i32>(0), dims - vec2<i32>(1));
    return textureLoad(t, p, l).r;
}

// 1 where a material is not the body's liquid (`canopy.dims.w` is the liquid's index and one;
// nothing where the body has none).
fn is_dry(t : texture_2d<u32>, p : vec2<i32>, l : i32, around : bool) -> f32 {
    let dims = vec2<i32>(textureDimensions(t, l));
    var q = vec2<i32>(p.x, clamp(p.y, 0, dims.y - 1));
    // The far field goes round the body; a window ends at its edge.
    if (around) {
        q.x = q.x - dims.x * i32(floor(f32(q.x) / f32(dims.x)));
    } else {
        q.x = clamp(q.x, 0, dims.x - 1);
    }
    return select(1.0, 0.0, f32(textureLoad(t, q, l).r) + 1.0 == canopy.dims.w);
}

// ★★ **THE SHARE OF A FOOTPRINT THAT IS NOT UNDER THE LIQUID** (docs/46 row 118, 2026-12-27;
// docs/73 §8 rule 2). A material is a name and a name cannot be read between texels; whether
// it is the liquid is a quantity (1 or 0 a texel) and can. Read as the colour beside it is:
// where the level is drawn larger than its texels (`smooth`), the cubic B-spline over the
// sixteen around the point; otherwise straight lines between the four, at the two levels the
// footprint lies between. The plants' look was switched on the nearest texel's name, and from
// 400 km each wet sample of the far field was a square with the plants' look outside it.
fn dry_share(t : texture_2d<u32>, uv : vec2<f32>, level : f32, smooth_ : bool, around : bool) -> f32 {
    if (canopy.dims.w < 0.5) { return 1.0; }
    let top = f32(textureNumLevels(t)) - 1.0;
    let lv = clamp(level, 0.0, top);
    let l0 = i32(floor(lv));
    if (smooth_) {
        let dims = vec2<f32>(textureDimensions(t, l0));
        let p = uv * dims - vec2<f32>(0.5);
        let i = floor(p);
        let f = p - i;
        let f2 = f * f;
        let f3 = f2 * f;
        let wx = vec4<f32>((1.0 - 3.0 * f.x + 3.0 * f2.x - f3.x) / 6.0,
                           (4.0 - 6.0 * f2.x + 3.0 * f3.x) / 6.0,
                           (1.0 + 3.0 * f.x + 3.0 * f2.x - 3.0 * f3.x) / 6.0,
                           f3.x / 6.0);
        let wy = vec4<f32>((1.0 - 3.0 * f.y + 3.0 * f2.y - f3.y) / 6.0,
                           (4.0 - 6.0 * f2.y + 3.0 * f3.y) / 6.0,
                           (1.0 + 3.0 * f.y + 3.0 * f2.y - 3.0 * f3.y) / 6.0,
                           f3.y / 6.0);
        var sum = 0.0;
        for (var j = 0; j < 4; j++) {
            for (var k = 0; k < 4; k++) {
                sum += wx[k] * wy[j] * is_dry(t, vec2<i32>(i) + vec2<i32>(k - 1, j - 1), l0, around);
            }
        }
        return sum;
    }
    var out = 0.0;
    let part = lv - f32(l0);
    for (var n = 0; n < 2; n++) {
        let l = min(l0 + n, i32(top));
        let dims = vec2<f32>(textureDimensions(t, l));
        let p = uv * dims - vec2<f32>(0.5);
        let i = floor(p);
        let f = p - i;
        let b = vec2<i32>(i);
        let here = mix(mix(is_dry(t, b, l, around), is_dry(t, b + vec2<i32>(1, 0), l, around), f.x),
                       mix(is_dry(t, b + vec2<i32>(0, 1), l, around), is_dry(t, b + vec2<i32>(1, 1), l, around), f.x),
                       f.y);
        out += here * select(1.0 - part, part, n == 1);
        if (part <= 0.0) { break; }
    }
    return out;
}

// **A level read SMOOTHLY between its texels** (docs/46 row 104; docs/73 §8 rule 2): the uniform
// cubic B-spline over the sixteen texels around the point, as four filtered taps. For a level
// drawn LARGER than its texels: read with the sampler's straight lines, each texel of a coarse
// level showed as a square with soft edges.
fn smooth_read(t : texture_2d<f32>, s : sampler, uv : vec2<f32>, level : f32) -> vec4<f32> {
    let dims = vec2<f32>(textureDimensions(t, i32(level)));
    let p = uv * dims - vec2<f32>(0.5);
    let i = floor(p);
    let f = p - i;
    let f2 = f * f;
    let f3 = f2 * f;
    let w0 = (vec2<f32>(1.0) - 3.0 * f + 3.0 * f2 - f3) / 6.0;
    let w1 = (vec2<f32>(4.0) - 6.0 * f2 + 3.0 * f3) / 6.0;
    let w2 = (vec2<f32>(1.0) + 3.0 * f + 3.0 * f2 - 3.0 * f3) / 6.0;
    let w3 = f3 / 6.0;
    let g0 = w0 + w1;
    let g1 = w2 + w3;
    let h0 = (i - vec2<f32>(0.5) + w1 / g0) / dims;
    let h1 = (i + vec2<f32>(1.5) + w3 / g1) / dims;
    return g0.y * (g0.x * textureSampleLevel(t, s, vec2<f32>(h0.x, h0.y), level)
                 + g1.x * textureSampleLevel(t, s, vec2<f32>(h1.x, h0.y), level))
         + g1.y * (g0.x * textureSampleLevel(t, s, vec2<f32>(h0.x, h1.y), level)
                 + g1.x * textureSampleLevel(t, s, vec2<f32>(h1.x, h1.y), level));
}

// `smooth_read` for one layer of a level of the cover's means.
fn smooth_read_layer(t : texture_2d_array<f32>, s : sampler, uv : vec2<f32>, layer : i32,
                     level : f32) -> vec4<f32> {
    let dims = vec2<f32>(textureDimensions(t, i32(level)));
    let p = uv * dims - vec2<f32>(0.5);
    let i = floor(p);
    let f = p - i;
    let f2 = f * f;
    let f3 = f2 * f;
    let w0 = (vec2<f32>(1.0) - 3.0 * f + 3.0 * f2 - f3) / 6.0;
    let w1 = (vec2<f32>(4.0) - 6.0 * f2 + 3.0 * f3) / 6.0;
    let w2 = (vec2<f32>(1.0) + 3.0 * f + 3.0 * f2 - 3.0 * f3) / 6.0;
    let w3 = f3 / 6.0;
    let g0 = w0 + w1;
    let g1 = w2 + w3;
    let h0 = (i - vec2<f32>(0.5) + w1 / g0) / dims;
    let h1 = (i + vec2<f32>(1.5) + w3 / g1) / dims;
    return g0.y * (g0.x * textureSampleLevel(t, s, vec2<f32>(h0.x, h0.y), layer, level)
                 + g1.x * textureSampleLevel(t, s, vec2<f32>(h1.x, h0.y), layer, level))
         + g1.y * (g0.x * textureSampleLevel(t, s, vec2<f32>(h0.x, h1.y), layer, level)
                 + g1.x * textureSampleLevel(t, s, vec2<f32>(h1.x, h1.y), layer, level));
}

// ★ **WHAT THE COVER SAYS OF THE LIQUID AT A LEVEL** (docs/46 row 118, 4d; decided by the Claude
// on Robin's Mac, 2026-12-30): `(the liquid's share, the share the cover does not map)` of the
// footprint, shares of the whole of it (layer 3), read as the colour is: smoothly between the
// samples where the level is drawn larger than its texels, the sampler's own filter
// otherwise. On the unmapped share, and only there, the name answers. A pyramid with no
// cover maps nothing.
fn cover_liquid(t : texture_2d_array<f32>, s : sampler, uv : vec2<f32>, level : f32,
                larger : bool) -> vec4<f32> {
    return liquid_layer(t, s, uv, 3, level, larger);
}

// The liquid's layer of a pyramid, wherever it is held (the fourth layer of a window's and
// the far field's cover; the only layer of a ring of the nest).
fn liquid_layer(t : texture_2d_array<f32>, s : sampler, uv : vec2<f32>, layer : i32,
                level : f32, larger : bool) -> vec4<f32> {
    if (textureDimensions(t).x < 2u) { return vec4<f32>(0.0, 1.0, 1.0, 0.0); }
    if (larger) {
        let top = f32(textureNumLevels(t)) - 1.0;
        let l0 = min(floor(level), top);
        let part = level - floor(level);
        var c = smooth_read_layer(t, s, uv, layer, l0);
        if (part > 0.0) {
            c = mix(c, smooth_read_layer(t, s, uv, layer, min(l0 + 1.0, top)), part);
        }
        return c;
    }
    return textureSampleLevel(t, s, uv, layer, level);
}

// ★★ **THE SHORE IS WHERE THE GROUND MEETS THE LIQUID'S LEVEL** (docs/73 §8.11, docs/46 row
// 118; decided by the Claude on Robin's Mac, 2026-12-31). The share of this pixel's footprint
// that is dry by the body's heights, inside the detail window. `c` is the window's layer 3
// here: `z` the share of the texel that is dry by the heights (1 or 0 at a sample, the mean of
// those beneath above), `w` the ground's height over the level, metres. Where the pixel is as
// large as a texel or larger the stored mean is the answer. Where the level is drawn LARGER
// than its texels, a share read smoothly is a blur as wide as the samples and the shore has
// no edge; a HEIGHT read smoothly still meets the level along a line. So there the share is
// how far the ground stands from the level over how much the ground's height changes across
// the pixel: the level met on the smooth ground. The height's change is read from the same
// smooth read a texel to each side.
fn dry_by_heights(t : texture_2d_array<f32>, layer : i32,
                  c : vec4<f32>, uv : vec2<f32>, level : f32, larger : bool,
                  texel_m : vec2<f32>, fp : f32) -> f32 {
    if (!larger || c.z <= 0.002 || c.z >= 0.998) { return c.z; }
    let top = f32(textureNumLevels(t)) - 1.0;
    let l0 = min(floor(level), top);
    let step = vec2<f32>(1.0) / vec2<f32>(textureDimensions(t, i32(l0)));
    let east = smooth_read_layer(t, samp_p, uv + vec2<f32>(step.x, 0.0), layer, l0).w
             - smooth_read_layer(t, samp_p, uv - vec2<f32>(step.x, 0.0), layer, l0).w;
    let south = smooth_read_layer(t, samp_p, uv + vec2<f32>(0.0, step.y), layer, l0).w
              - smooth_read_layer(t, samp_p, uv - vec2<f32>(0.0, step.y), layer, l0).w;
    let run = 2.0 * texel_m * exp2(l0);
    let across = length(vec2<f32>(east / run.x, south / run.y)) * fp;
    return clamp(0.5 + c.w / max(across, 1.0e-6), 0.0, 1.0);
}

// The dry share of a footprint: one less the cover's liquid share, and of what the cover
// does not map, the share the name says is dry.
fn dry_of(cover : vec4<f32>, by_name : f32) -> f32 {
    return clamp(1.0 - cover.x - cover.y * (1.0 - by_name), 0.0, 1.0);
}

// ★ **THE FAR FIELD'S DRY SHARE WHERE IT IS DRAWN LARGER THAN ITS TEXELS** (docs/46 row 118,
// docs/73 §8.11; ordered by the Claude on Robin's Mac, 2026-12-31). Each texel's own dry
// share (`dry_of` its own means), read between the FOUR texels about the point, level at
// each texel's centre. It was `dry_of` the means read smoothly: a product of two smoothed
// means (the unmapped share by the share the heights call wet), which is not the mean of
// the texels' products, taken over the sixteen about the point; liquid two texels from
// any dry ground read a fifth dry and carried the plants' look. The four about the point
// are as far as a texel's share is carried: a far texel says nothing of where in it the
// shore lies, and nothing at all of the texel beyond its neighbour. DECLARED: the weights
// are the smooth step between two centres (level at each, so no crease at a centre); the
// sum over a body of the shares so read is the sum of the texels' own.
fn dry_far_between(t : texture_2d_array<f32>, uv : vec2<f32>, level : f32) -> f32 {
    let top = i32(textureNumLevels(t)) - 1;
    let l0 = clamp(i32(floor(level)), 0, top);
    let part = clamp(level - floor(level), 0.0, 1.0);
    var out = 0.0;
    for (var n = 0; n < 2; n++) {
        let l = min(l0 + n, top);
        let dims = vec2<i32>(textureDimensions(t, l));
        let p = uv * vec2<f32>(dims) - vec2<f32>(0.5);
        let i = floor(p);
        let f = p - i;
        let s = f * f * (vec2<f32>(3.0) - 2.0 * f);
        var sum = 0.0;
        for (var k = 0; k < 4; k++) {
            let o = vec2<i32>(k & 1, k >> 1);
            var q = vec2<i32>(i) + o;
            // The far field goes round the body.
            q.x = q.x - dims.x * i32(floor(f32(q.x) / f32(dims.x)));
            q.y = clamp(q.y, 0, dims.y - 1);
            let c = textureLoad(t, q, 3, l);
            sum += select(1.0 - s.x, s.x, o.x == 1) * select(1.0 - s.y, s.y, o.y == 1)
                 * dry_of(c, c.z);
        }
        out += sum * select(1.0 - part, part, n == 1);
        if (part <= 0.0) { break; }
    }
    return out;
}

// One of the cover's means at a place, over the pixel's footprint: the far field's at its level
// (`GroundLook.lod`), and inside the detail window the window's own at the level it is read
// at, by the window's weight, as the colour is. Sums over a footprint, so they mix as sums.
fn cover_read(layer : i32, g : GroundLook) -> vec4<f32> {
    let uv = vec2<f32>((g.lon + 180.0) / 360.0, clamp((90.0 - g.lat) / 180.0, 0.0, 1.0));
    let far = textureSampleLevel(g_cover, samp_g, uv, layer, g.lod);
    if (g.window <= 0.0 || textureDimensions(p_cover).x < 2u) { return far; }
    return mix(far, textureSampleLevel(p_cover, samp_p, g.p_uv, layer, g.p_l), g.window);
}

// **Each kind of plant's cover fraction at a place** (xyz, by kind), over the pixel's footprint:
// its share of the ground there that is not liquid, by the body's measured cover.
fn cover_shares(g : GroundLook) -> vec3<f32> {
    if (canopy.dims.y < 1.0) { return vec3<f32>(0.0); }
    let s = cover_read(0, g);
    if (s.w <= 0.0) { return vec3<f32>(0.0); }
    return s.xyz / s.w;
}

// **The ground between the plants at a place**: rgb = the mean colour of what the cover holds
// that is no kind's foliage, by its share of such ground; a = that share (0 where the cover says
// nothing but plants). Over the same footprint as `cover_shares`.
fn cover_bare(g : GroundLook, turned : f32) -> vec4<f32> {
    if (canopy.dims.y < 1.0) { return vec4<f32>(0.0); }
    let land = cover_read(0, g).w;
    // The share of such ground is the same at both ends of the season, so the two mix as sums.
    let b = mix(cover_read(1, g), cover_read(2, g), turned);
    if (b.a <= 0.0 || land <= 0.0) { return vec4<f32>(0.0); }
    return vec4<f32>(b.rgb / b.a, b.a / land);
}

// ★★★ **THE PYRAMID, READ AT THE FOOTPRINT THIS PIXEL SEES** (docs/73 §2a). The fragment recovers
// where on the body it is from its camera-relative position and the eye; how much ground it stands
// for from its own screen-space derivatives (the same quantity `render::Fidelity` derives from the
// viewport, here per pixel and for free); and reads the level whose texels are that size. The patch
// answers where it covers the point and is fine enough to be asked; the globe everywhere else. The
// mesh decides nothing about colour, so there is nothing of the mesh in the picture to move with it.
fn ground_look(wpos : vec3<f32>) -> GroundLook {
    // Derivatives first, in uniform control flow: the ground one pixel sees here, in metres.
    let fp = max(length(dpdx(wpos)), length(dpdy(wpos))) * ap.eye.w;
    return ground_look_at(wpos, fp, true);
}

// The same, for a footprint the caller states (metres): a plant asks about the ground at its
// foot at the footprint of the pixels it is drawn on.
fn ground_look_at(wpos : vec3<f32>, fp : f32, liquid : bool) -> GroundLook {
    let dir = normalize(wpos + ap.eye.xyz);
    // `geo::lat_lon_from_dir`: latitude from y, longitude from (x, −z).
    let lat = degrees(asin(clamp(dir.y, -1.0, 1.0)));
    let lon = degrees(atan2(-dir.z, dir.x));
    let radius = ap.globe.w;
    // Metres per degree along a parallel and along a meridian, here.
    let m_per_deg_n = radius * DEG;
    let m_per_deg_e = m_per_deg_n * max(cos(lat * DEG), 1.0e-4);
    // The far field's answer here: the globe.
    var out : GroundLook;
    let uv_g = vec2<f32>((lon + 180.0) / 360.0, (90.0 - lat) / 180.0);
    let g_texel_e = m_per_deg_e / ap.globe.x;
    let g_texel_n = m_per_deg_n / ap.globe.y;
    let lod_g_raw = log2(max(fp / g_texel_e, fp / g_texel_n));
    let lod_g = clamp(lod_g_raw, 0.0, ap.globe.z - 1.0);
    // Drawn larger than its texels, the far field is read smoothly between them too (docs/46
    // row 104): a window that keeps up with the camera is smaller on the screen than one that
    // lags, and what surrounds it is this level, each 19.5 km texel a soft-edged square.
    var sg : vec4<f32>;
    var g_slope_here : vec2<f32>;
    if (lod_g_raw < 0.0) {
        sg = smooth_read(g_look, samp_g, uv_g, 0.0);
        g_slope_here = smooth_read(g_slope, samp_g, uv_g, 0.0).xy;
    } else {
        sg = textureSampleLevel(g_look, samp_g, uv_g, lod_g);
        g_slope_here = textureSampleLevel(g_slope, samp_g, uv_g, lod_g).xy;
    }
    out.mat = material_at(g_mat, uv_g, i32(round(lod_g)));
    if (ap.scale.z < 1.0) {
        var sb : vec4<f32>;
        var slope_b : vec2<f32>;
        if (lod_g_raw < 0.0) {
            sb = smooth_read(gb_look, samp_g, uv_g, 0.0);
            slope_b = smooth_read(gb_slope, samp_g, uv_g, 0.0).xy;
        } else {
            sb = textureSampleLevel(gb_look, samp_g, uv_g, lod_g);
            slope_b = textureSampleLevel(gb_slope, samp_g, uv_g, lod_g).xy;
        }
        sg = mix(sb, sg, ap.scale.z);
        g_slope_here = mix(slope_b, g_slope_here, ap.scale.z);
        // A material is a kind, not a quantity: the one before until half way.
        if (ap.scale.z < 0.5) {
            out.mat = material_at(gb_mat, uv_g, i32(round(lod_g)));
        }
    }
    out.albedo = sg.rgb;
    out.sigma = sg.a * HALF_PI;
    out.slope = g_slope_here;
    out.texel_m = g_texel_n * exp2(lod_g);
    out.window = 0.0;
    out.window_texel_m = 0.0;
    out.lat = lat;
    out.lon = lon;
    out.lod = max(lod_g_raw, 0.0);
    out.p_uv = vec2<f32>(0.0);
    out.p_l = 0.0;
    out.read_per_m = (1.0 / g_texel_e + 1.0 / g_texel_n) / exp2(lod_g);
    out.fade_m = 0.0;
    out.placed = 0.0;
    // The window's share and its weight; the far field's share is read after the window, and
    // only where the window does not answer alone (it is sixteen reads where drawn larger
    // than its samples).
    // ★ Where the cover maps the footprint, its dry share is one less the cover's liquid
    // share, a fraction, and the name is not asked (docs/46 row 118, 4d). The name was the
    // class map's nearest sample, one every 19.5 km, held in texels of a kilometre: whole
    // squares of wet ground along a coast and over every lake.
    var dry_w = 0.0;
    var dry_p = 1.0;
    var cover_far = vec4<f32>(0.0, 1.0, 1.0, 0.0);
    if (liquid) {
        cover_far = cover_liquid(g_cover, samp_g, uv_g, lod_g, lod_g_raw < 0.0);
    }
    var cover_p = cover_far;
    if (ap.window2.w > 0.5) {
        // Into the patch's texel grid: east of its west edge (a whole turn folded away), south of its
        // north edge.
        let de = lon - ap.window.x;
        let tx = (de - 360.0 * floor(de / 360.0)) * ap.window.z;
        let ty = (ap.window.y - lat) * ap.window.w;
        if (tx >= 0.0 && tx < ap.window2.x && ty >= 0.0 && ty < ap.window2.y) {
            let texel_e = m_per_deg_e / ap.window.z;
            let texel_n = m_per_deg_n / ap.window.w;
            let lod = log2(max(fp / texel_e, fp / texel_n));
            // Finer than the patch's coarsest level: the patch answers. At or past it the globe's
            // own level is the same footprint, built from the same rule.
            if (lod < ap.window2.z - 1.0) {
                let uv = vec2<f32>(tx / ap.window2.x, ty / ap.window2.y);
                // Never finer than the level that is complete over the window: the finer ones
                // are part-way through being sampled (docs/46 row 104).
                // Nor finer than the level that is complete HERE: the ground in view is built
                // first and the rest after it (docs/46 row 107).
                let built = textureSampleLevel(p_floor, samp_p, uv, 0.0).r * 255.0;
                let l = min(max(lod, max(ap.scale.y, built)), ap.window2.z - 1.0);
                // Drawn larger than its texels (the pixel is finer than the level read): read
                // smoothly between them, and between the two levels where the level to read
                // is passing from one to the next. Otherwise the sampler's own filter over the
                // footprint.
                var s : vec4<f32>;
                var p_slope_here : vec2<f32>;
                if (lod < l) {
                    let l0 = floor(l);
                    let part = l - l0;
                    s = smooth_read(p_look, samp_p, uv, l0);
                    p_slope_here = smooth_read(p_slope, samp_p, uv, l0).xy;
                    if (part > 0.0) {
                        let l1 = min(l0 + 1.0, ap.window2.z - 1.0);
                        s = mix(s, smooth_read(p_look, samp_p, uv, l1), part);
                        p_slope_here = mix(p_slope_here,
                                           smooth_read(p_slope, samp_p, uv, l1).xy, part);
                    }
                } else {
                    s = textureSampleLevel(p_look, samp_p, uv, l);
                    p_slope_here = textureSampleLevel(p_slope, samp_p, uv, l).xy;
                }
                // ★ **THE WINDOW ENDS IN A FADE, NOT AT AN EDGE** (docs/46 row 100). The patch is a
                // rectangle of finer ground inside the far field, and where it simply stopped,
                // its edge was a straight line across the picture. Toward its edge the patch's
                // answer gives way to the globe's over a margin as wide as ONE GLOBE TEXEL — the
                // spacing of the far field's own samples, the shortest distance over which the
                // far field itself changes — and never more than a quarter of the window, so its
                // middle is the patch alone.
                let margin = clamp(ap.window.w / ap.globe.y, 1.0,
                                   0.25 * min(ap.window2.x, ap.window2.y));
                let edge = min(min(tx, ap.window2.x - tx), min(ty, ap.window2.y - ty));
                let w = smoothstep(0.0, 1.0, edge / margin);
                out.albedo = mix(out.albedo, s.rgb, w);
                out.sigma = mix(out.sigma, s.a * HALF_PI, w);
                out.slope = mix(out.slope, p_slope_here, w);
                out.texel_m = mix(out.texel_m, texel_n * exp2(l), w);
                out.window = w;
                out.window_texel_m = texel_n * exp2(l);
                out.p_uv = uv;
                out.p_l = l;
                out.read_per_m = mix(out.read_per_m,
                                     (1.0 / texel_e + 1.0 / texel_n) / exp2(l), w);
                out.fade_m = margin * min(texel_e, texel_n);
                // ★ A material is a NAME, and a name cannot be read between texels (docs/46
                // row 104). Where the level read is drawn larger than its texels — a window
                // shown at a coarse level while the finer ones are built — each texel's name
                // was a hard-edged square several pixels wide (liquid against ground along
                // a coast: the flat blocks at 4 km in Earth's descent). There the name stays
                // the far field's; the colour, slope and roughness, which ARE read smoothly,
                // are the window's.
                if (w > 0.5 && lod >= l) {
                    out.mat = material_at(p_mat, uv, i32(round(l)));
                }
                // Whether it is the liquid IS read between texels, as the colour is: the
                // cover's share, and the name for what the cover does not map.
                if (liquid && textureDimensions(p_cover).x >= 2u) {
                    cover_p = cover_liquid(p_cover, samp_p, uv, l, lod < l);
                }
                if (liquid && textureDimensions(p_cover).x >= 2u) {
                    // ★ The heights place the shore (docs/73 §8.11): the share that is dry by
                    // them, less the liquid the cover maps above the level on that dry ground
                    // (a lake: a share, with no place). The name is not asked.
                    let h = dry_by_heights(p_cover, 3, cover_p, uv, l, lod < l, vec2<f32>(texel_e, texel_n), fp);
                    dry_p = h * (1.0 - clamp(cover_p.x / max(cover_p.z, 1.0e-3), 0.0, 1.0));
                    out.placed = w;
                } else if (liquid) {
                    // A body with no cover: the name, as it was.
                    if (cover_p.y > 0.0) {
                        dry_p = dry_share(p_mat, uv, l, lod < l, false);
                        if (lod < l && l > floor(l)) {
                            dry_p = mix(dry_p, dry_share(p_mat, uv, min(floor(l) + 1.0, ap.window2.z - 1.0), true, false),
                                        l - floor(l));
                        }
                    }
                    dry_p = dry_of(cover_p, dry_p);
                }
                dry_w = w;
            }
        }
    }
    out.dry = dry_p;
    if (liquid && dry_w < 1.0) {
        var dry_far = 1.0;
        if (textureDimensions(g_cover).x >= 2u) {
            // ★ The far field (docs/73 §8.11): its texel is coarser than any height sample
            // held whole, so how much of it is dry is the cover's own mean, and the heights
            // answer, by the share of the texel they call dry, for what the cover does not
            // map. The name is not asked. DECLARED: one height sample a far texel.
            dry_far = dry_of(cover_far, cover_far.z);
            if (lod_g_raw < 0.0) {
                dry_far = dry_far_between(g_cover, uv_g, lod_g);
            }
            // ★ **THE NEST'S RING, BETWEEN THE WINDOW AND THE FAR FIELD** (docs/73 §8.11,
            // docs/46 row 118; ordered by the Claude on Robin's Mac, 2026-12-31). A far
            // texel holds how much of itself is dry, not where; the ring holds the liquid's
            // layer at the step of the heights the body holds whole, and is read as the
            // window's is: the level met on the smooth ground where it is drawn larger than
            // its texels, the stored mean otherwise. It gives way to the far field over one
            // far texel at its edge, and over its last level, where its texel is the far
            // field's own and the two say one share (the level law).
            if (ap.ring2.w > 0.5) {
                let re = lon - ap.ring.x;
                let rx = (re - 360.0 * floor(re / 360.0)) * ap.ring.z;
                let ry = (ap.ring.y - lat) * ap.ring.w;
                if (rx >= 0.0 && rx < ap.ring2.x && ry >= 0.0 && ry < ap.ring2.y) {
                    let r_texel = vec2<f32>(m_per_deg_e / ap.ring.z, m_per_deg_n / ap.ring.w);
                    let r_raw = log2(max(fp / r_texel.x, fp / r_texel.y));
                    let r_top = ap.ring2.z - 1.0;
                    if (r_raw < r_top) {
                        let r_l = max(r_raw, 0.0);
                        let r_uv = vec2<f32>(rx / ap.ring2.x, ry / ap.ring2.y);
                        let c = liquid_layer(r_cover, samp_p, r_uv, 0, r_l, r_raw < 0.0);
                        let h = dry_by_heights(r_cover, 0, c, r_uv, r_l, r_raw < 0.0, r_texel, fp);
                        let dry_r = h * (1.0 - clamp(c.x / max(c.z, 1.0e-3), 0.0, 1.0));
                        let margin = min(exp2(r_top), 0.25 * min(ap.ring2.x, ap.ring2.y));
                        let edge = min(min(rx, ap.ring2.x - rx), min(ry, ap.ring2.y - ry));
                        let r_w = smoothstep(0.0, 1.0, edge / margin)
                                * (1.0 - smoothstep(r_top - 1.0, r_top, r_raw));
                        dry_far = mix(dry_far, dry_r, r_w);
                    }
                }
            }
        } else {
            if (cover_far.y > 0.0) {
                dry_far = dry_share(g_mat, uv_g, lod_g, lod_g_raw < 0.0, true);
                if (ap.scale.z < 1.0) {
                    dry_far = mix(dry_share(gb_mat, uv_g, lod_g, lod_g_raw < 0.0, true), dry_far, ap.scale.z);
                }
            }
            dry_far = dry_of(cover_far, dry_far);
        }
        out.dry = mix(dry_far, dry_p, dry_w);
    }
    return out;
}

// **The one shading of a surface** — given what it is made of here: its footprint's albedo, the grain
// layer to sample, and the slope spread the mesh is not showing.
// ★ A surface's light is two statements (docs/46 row 118): what falls on it and comes back for a
// surface of albedo ONE (`lit`: the Sun by its normal and roughness, the sky by its normal, and
// the material's own unit-mean grain), and what the eye then gets of a radiance through the air
// between (`seen`). `shade` is the two in turn, for a surface of one colour; the ground, which is
// several things in one pixel, adds them between the two.
fn lit(i : VOut, mat : u32, rough : f32, base_n : vec3<f32>) -> vec3<f32> {
    return lit_through(i, mat, rough, base_n, 1.0);
}

// `beam` is the share of the Sun's light that reaches this surface through the ground it stands
// on (`slope_beam`; 1 for anything that is not a plant on a slope). The sky's light is not
// changed by it.
fn lit_through(i : VOut, mat : u32, rough : f32, base_n : vec3<f32>, beam : f32) -> vec3<f32> {
    let parts = lit_parts(i, mat, rough, base_n);
    return parts.sun * beam + parts.sky;
}

// The Sun's part and the sky's part of `lit`, apart: for a caller that learns the beam only
// inside a branch, where a texture may not be sampled.
struct LitParts {
    sun : vec3<f32>,
    sky : vec3<f32>,
}

fn lit_parts(i : VOut, mat : u32, rough : f32, base_n : vec3<f32>) -> LitParts {
    // Relief from the material's own sub-resolution surface statistic (the shared chunk). `i.wpos` is
    // camera-relative (globe AND cap; one convention, so the relief cannot mismatch across the
    // cross-fade); the anchor restores surface-fixed texture coordinates modulo the tile period.
    // `base_n` is the surface's normal at the scale its shape is being stated at: the mesh's for a
    // mesh that carries its shape, the pyramid's for the ground (see `fs_ground`).
    let n = surface_normal_triplanar(i.wpos + u.emissive.xyz, base_n, mat, u.air2.w / TEX_TILE_M);
    let l = normalize(u.light_dir.xyz);
    // Positions are camera-relative (eye at the origin), so the direction back to the eye is -wpos.
    let view = normalize(-i.wpos);
    // **The appearance integral's second moment reaching the light** (docs/63). `rough` is the slope
    // spread the mesh could not carry as geometry; at zero this is bit-identical to the `max(dot(n,l),0)`
    // that stood here, so ground the mesh fully resolves looks exactly as it did.
    let ndl = rough_diffuse(n, l, view, rough);
    // Reflected sunlight (albedo × illumination), same SUN_GAIN + Reinhard as the space band; black night side.
    let SUN_GAIN = u.atm.w; // atmosphere::SUN_GAIN — one exposure for every view of this world
    // **The material's OWN texture for the grain, the footprint for the colour.** The texture array was
    // bound here and never sampled for most of this engine's life, so the ground read as a uniform wash
    // from standing height however much relief was under it. Then it was sampled and the vertex colour
    // was DISCARDED (the texture already carries the material's albedo; multiplying two albedos squares
    // one) — and with it the mixture and the season went too: by mutation on 2026-08-04, every land
    // vertex set to magenta changed nothing on screen (docs/46 row 41). Then the vertex carried a RATIO
    // of the mixture over its own dominant material's flat albedo, and this multiplied it by the
    // texture of the TRIANGLE's flat material.
    //
    // ★★ ONE FOOTPRINT, ONE BASE (docs/46 row 90). `col` is the footprint's integrated albedo ITSELF —
    // interpolated across a triangle for a mesh that carries it, read from the pyramid for the ground —
    // and the texture contributes only its unit-mean GRAIN: the sample divided by that texture's own
    // mean, which is its 1×1 mip. The grain pattern still switches where the material does; that is
    // sub-footprint detail, not colour, and no base is involved.
    let grain = surface_albedo_triplanar(i.wpos + u.emissive.xyz, n, mat, u.air2.w / TEX_TILE_M);
    let levels = textureNumLevels(tex);
    let mean = textureSampleLevel(tex, samp, vec2<f32>(0.5, 0.5), mat, f32(levels - 1u)).rgb;
    let detail = grain / max(mean, vec3<f32>(1.0 / 255.0));
    let albedo = detail * u.tint.rgb;
    var parts : LitParts;
    parts.sun = albedo * (ndl * SUN_GAIN);
    // ★★★ **AND THE SKY LIGHTS IT TOO** (docs/46 row 56). Every surface here received direct sunlight
    // and nothing else, which a horizontal ground hides and a vertical one exposes: a grass blade
    // standing up under a high sun has `ndl` ≈ 0 and rendered BLACK beside ground of the same
    // material. Robin, seeing it: *"one would assume the light scatter from the atmosphere would make
    // the grass green, no?"* It does — this is that light, integrated over the hemisphere the surface
    // can see, from the same `air_inscatter` that draws the sky above it.
    let sky_e = vec3<f32>(
        max(0.0, u.sky_ambient.x + dot(u.sky_grad_r.xyz, n)),
        max(0.0, u.sky_ambient.y + dot(u.sky_grad_g.xyz, n)),
        max(0.0, u.sky_ambient.z + dot(u.sky_grad_b.xyz, n)),
    );
    parts.sky = albedo * sky_e;
    return parts;
}

fn seen(i : VOut, reflected : vec3<f32>) -> vec4<f32> {
    var radiance = reflected;
    let l = normalize(u.light_dir.xyz);
    let SUN_GAIN = u.atm.w;

    // **The body's own heat.** A surface hot enough to glow emits regardless of where the Sun is, so this
    // is added on BOTH sides of the terminator — which is the physics: proto-Earth's 1,900 K magma ocean
    // radiates ~547x what a sunlit white surface reflects, so it outshines its own daylight and has no
    // day/night line at all. The colour is Planck's for that temperature and the gain is Stefan-Boltzmann's;
    // neither is chosen, and a cold planet sends zero here and pays nothing.
    radiance += u.glow.rgb * (u.glow.w * SUN_GAIN);
    // ★★ **THE AIR BETWEEN THE EYE AND THIS POINT — the same integral the sky spends** (docs/66).
    //
    // What stood here was the plane-parallel CLOSED FORM scaled by "the fraction of the column below
    // the eye". That fraction was an openly-flagged stand-in, and the sky rig measured what it was
    // worth: at 1.7 m altitude it is 2e-4, so the ground came out BIT-IDENTICAL with and without an
    // atmosphere. Correct for a camera on the grass, and wrong for everything else — no aerial
    // perspective over a mountain thirty kilometres off, and no sunset light on the ground while the
    // sky above it was orange.
    //
    // Marching from the eye to THIS FRAGMENT is the computation that stand-in named. It ends where the
    // ground is, so two metres of air is two metres of air; it lengthens with distance on its own; and
    // it is the same function, at the same exposure, that `sky.wgsl` runs for the pixel next to this
    // one — so the ground and the sky above the horizon cannot draw two different atmospheres.
    var air : AirColumn;
    air.tau = u.atm.xyz;
    air.scale_height = u.air2.x;
    air.radius = u.air2.y;
    air.top = u.air2.z;
    air.sun_gain = u.atm.w;
    // All the geometry as cosines about the EYE's zenith, and the path length in metres. `i.wpos` is
    // camera-relative (eye at the origin), so its length IS the distance to this fragment.
    let up = normalize(u.eye_air.xyz);
    let to_frag = normalize(i.wpos);
    let t_end = length(i.wpos) * u.air2.w;
    let veil = air_inscatter(air, u.eye_air.w, dot(up, to_frag), dot(up, l), dot(to_frag, l), t_end);
    // The ground's own light is dimmed by the air in front of it, and the air's own glow is added —
    // one call gives both, and the reddening of a distant ridge is the same physics as the sunset.
    radiance = radiance * veil.transmit + veil.inscatter;
    let mapped = tonemap(radiance); // the shared display law — compresses brightness, keeps hue
    // Alpha = tint.a: 1.0 for the opaque globe, the cross-fade factor for the ground cap.
    return vec4<f32>(mapped, u.tint.a);
}

fn shade(i : VOut, col : vec3<f32>, mat : u32, rough : f32, base_n : vec3<f32>) -> vec4<f32> {
    return seen(i, col * lit(i, mat, rough, base_n));
}

// A mesh that carries its own appearance per vertex: the plants, the gun, the space band's bodies.
@fragment
fn fs_main(i : VOut) -> @location(0) vec4<f32> {
    // A plant near its hand-over is drawn on that share of its pixels (docs/46 row 118): which
    // ones is a number of the pixel alone, even over the screen, so a patch of such plants
    // averages to the share. HOW the share is shown is the renderer's; the share is the rule's.
    if (i.fade < 1.0) {
        let p = floor(i.clip.xy);
        let even = fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
        if (even >= i.fade) { discard; }
    }
    return shade(i, i.col, i.mat, i.rough, normalize(i.normal));
}

// A plant drawn as an instance (docs/46 row 118): as `fs_main`, and the Sun's light on it is
// what reaches it through the ground it stands on (`slope_beam`), read at its foot at the
// footprint of the pixels it is drawn on.
// ★ **WHICH OF A PLANT'S FRAGMENTS ARE THROWN AWAY, DECIDED IN ONE PLACE** (docs/46 row 118).
// The plants are drawn twice: first their depth alone (`fs_plant_depth`), then the colour of
// the one fragment of each pixel that is seen (`fs_plant_seen`, at equal depth). The air's
// marched integral ran on every fragment of every blade, hidden or not, some ten layers deep
// over a meadow at eye height: 17 of the 25 ms of 76,560 plants. Both passes throw
// fragments away by this one function.
fn plant_kept(i : VOut) -> bool {
    // An instrument's frame of the ground alone (`fs_ground`, 524288).
    if ((u32(u.plants.y) & 524288u) != 0u) { return false; }
    let p = floor(i.clip.xy);
    if (i.fade < 1.0) {
        // ★ Across the hand-over a PLANT is there or not, by its own draw (2026-12-26). Its
        // fragments were kept by a noise of the screen's pixels, which is regular: from 10 m
        // up, where all the grass in view is inside the hand-over's octave, the meadow was a
        // printed screen of dots (seen on Robin's Mac). The weight is the plant's (`vs_instanced`
        // gives every vertex of it the same), so the whole plant goes; the ground gives up
        // that weight of the stand's share, which is the share of its plants that stand.
        // (A draw of its own: a multiple of the plant's own draw, as the solid's is another;
        // `flora::shader_draws` is their twin, and a test holds them to these figures.)
        let stands = fract(fract(i.foot.w) * 4099.731 + 0.37);
        if (stands >= i.fade) { return false; }
    }
    if (i.rough < -0.5) {
        // Lit as its stand is counted: until the count is there (it is spread over frames
        // after a world loads) it has no light to be drawn in, and the ground, which reads
        // the same count, has given up none of its share to it.
        if (canopy.dims.x < 0.5) { return false; }
        // Fewer, broader blades (roughness -2) are lit as the stand is and all shown.
        if (i.rough > -1.5) {
            // The solid hides what the plant alone was counted to hide along this line of
            // sight: each of its fragments is kept with the chance that makes it so.
            let kind = i32(i.foot.w);
            let toward = normalize(i.wpos);
            let foot_up = normalize(i.foot.xyz + ap.eye.xyz);
            let crown = canopy.foliage[kind].a;
            let tall = canopy.height[kind];
            let across = sqrt(crown / 2.8284271247461903);
            let down = abs(dot(toward, foot_up));
            // Seen from the side a prism of eight sides is, over every turn of it, its plan's
            // perimeter over pi broad (`flora::SOLID_BREADTH`, which a test holds to this figure).
            let outline = crown * down + 1.948991 * across * tall * sqrt(max(1.0 - down * down, 0.0));
            // The count's share is of the GROUND hidden along the line of sight; seen square-on
            // that is `down` of it. (What is hidden does not turn on the Sun: beam 1.)
            let keep = stand_look(kind, 0.0, toward, 1.0, foot_up, 0.0, 1.0e30).a * crown * down / max(outline, 1.0e-9);
            // The plant's own draw: neighbours must not share it, or where two solids overlap
            // both are dropped together and the stand hides less than its plants do (measured:
            // 0.18 of the ground where the count says 0.26, with a draw made from the foot's
            // place, which two plants a decimetre apart do not tell apart in single precision).
            let own_draw = fract(fract(i.foot.w) * 7919.137);
            let chance = fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))) + own_draw);
            if (chance >= keep) { return false; }
        }
    }
    return true;
}

// ★ **A BROAD BLADE'S SHARE OF THE COUNTED LIGHT, BY ITS OWN FACING** (docs/46 row 118,
// 2026-12-26; asked for by the Claude on Robin's Mac: a stand of broad blades in the
// stand's one counted colour is a sheet). The count says what the stand sends this way,
// which is a mean over its blades. A blade facing the Sun sends more of it and a blade
// edge-on to the Sun less: as `sun_to_sky * |n.l| + 1`, a leaf lit on either face (it
// passes light as it reflects it), under a sky that lights every facing alike
// (★ DECLARED: a leaf's two faces alike, and the sky's light not by facing).
//
// So that the blades still SUM to the counted light, a blade's figure is taken over the
// mean of that figure across every turn a plant can stand at (a plant's turn is drawn even
// about the vertical), each turn weighted by how broad the blade then looks to the eye,
// `|n.toward|`, since a blade seen edge-on fills no pixels. Sixteen turns.
fn facing_share(n : vec3<f32>, up : vec3<f32>, toward : vec3<f32>, sun_to_sky : f32) -> f32 {
    let l = normalize(u.light_dir.xyz);
    let e = clamp(dot(n, up), -1.0, 1.0);
    let c = sqrt(max(1.0 - e * e, 0.0));
    let east = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), up));
    let north = cross(up, east);
    var broad = 0.0;
    var lit = 0.0;
    for (var k = 0; k < 16; k++) {
        let a = (f32(k) + 0.5) * 0.39269908169872414;
        let nk = up * e + (east * cos(a) + north * sin(a)) * c;
        let looks = abs(dot(nk, toward));
        broad += looks;
        lit += looks * (sun_to_sky * abs(dot(nk, l)) + 1.0);
    }
    return (sun_to_sky * abs(dot(n, l)) + 1.0) * broad / max(lit, 1.0e-6);
}

fn plant_shown(i : VOut) -> vec4<f32> {
    // The ground one pixel sees at the plant's foot (metres): the angle a pixel spans, at the
    // foot's distance, over how steeply the eye looks at the ground there. That is the
    // footprint the ground's own pixel beside the plant reads its slope at; the plant's own
    // surface, which stands up out of the ground, would give another.
    // A gate's control: every plant drawn sends no light, so that what is left in the
    // picture is the ground the plants do not hide.
    let dark = (u32(u.plants.y) & 4u) != 0u;
    let ray = normalize(i.wpos);
    let pixel = max(length(dpdx(ray)), length(dpdy(ray)));
    let foot_up = normalize(i.foot.xyz + ap.eye.xyz);
    let fp = length(i.foot.xyz) * pixel / max(abs(dot(normalize(i.foot.xyz), foot_up)), 1.0e-2)
        * ap.eye.w;
    let g = ground_look_at(i.foot.xyz, fp, false);
    let kind = i32(i.foot.w);
    let share = cover_shares(g)[kind];
    // An instrument's controls (native gates only), written past the air and the display's
    // curve. 2048: the cosine between the face seen and the Sun, whether the face is a
    // broad blade's thin one, 1, and the kind's cover fraction at the plant's foot. 4096: the line of sight's angle from straight down,
    // its bearing from the Sun, 1, and the Sun's height, radians.
    if ((u32(u.plants.y) & 6144u) != 0u) {
        let toward = normalize(i.wpos);
        let up = normalize(i.foot.xyz + ap.eye.xyz);
        let l = normalize(u.light_dir.xyz);
        if ((u32(u.plants.y) & 2048u) != 0u) {
            let n = normalize(i.normal);
            let seen_face = select(n, -n, dot(n, toward) > 0.0);
            return vec4<f32>(max(dot(seen_face, l), 0.0), select(0.0, 1.0, i.rough < -2.125), 1.0, share);
        }
        let flat = normalize(toward - up * dot(toward, up));
        let sunward = normalize(l - up * dot(l, up));
        return vec4<f32>(acos(clamp(-dot(toward, up), -1.0, 1.0)), acos(clamp(dot(flat, sunward), -1.0, 1.0)), 1.0, asin(clamp(dot(l, up), -1.0, 1.0)));
    }
    let beam = slope_beam(kind, share, g.slope, i.foot.xyz);
    let own = i.col * lit_through(i, i.mat, max(i.rough, 0.0), normalize(i.normal), beam);
    // An instrument's controls (native gates only), green band, past the air and the curve.
    // 16384: the plant's own light in its parts: the Sun's, the sky's, 1, its own colour.
    // 32768: the stand's counted look at this pixel in the same parts, 1, and the beam.
    // 65536: the Sun's part per unit of colour and of the Sun's gain (the shading law's
    // cosine, with the material's relief and grain), the plain cosine of the mesh's normal,
    // 1, and 1 where that normal is turned from the Sun.
    // 131072: how high on its plant the surface seen is (m above the foot), the plant's
    // share at the hand-over, 1, its kind plus one. 262144: the shading law's cosine on the material's
    // relief, the grain, 1, and the same law's cosine on the mesh's own normal.
    if ((u32(u.plants.y) & 393216u) != 0u) {
        if ((u32(u.plants.y) & 131072u) != 0u) {
            return vec4<f32>(dot(i.wpos - i.foot.xyz, foot_up) * u.air2.w, i.fade, 1.0, f32(kind) + 1.0);
        }
        let bn = normalize(i.normal);
        let rn = surface_normal_triplanar(i.wpos + u.emissive.xyz, bn, i.mat, u.air2.w / TEX_TILE_M);
        let ll = normalize(u.light_dir.xyz);
        let vv = normalize(-i.wpos);
        let rr = max(i.rough, 0.0);
        let gr = surface_albedo_triplanar(i.wpos + u.emissive.xyz, rn, i.mat, u.air2.w / TEX_TILE_M);
        let mn = textureSampleLevel(tex, samp, vec2<f32>(0.5, 0.5), i.mat, f32(textureNumLevels(tex) - 1u)).rgb;
        return vec4<f32>(rough_diffuse(rn, ll, vv, rr), gr.g / max(mn.g, 1.0 / 255.0), 1.0, rough_diffuse(bn, ll, vv, rr));
    }
    if ((u32(u.plants.y) & 114688u) != 0u) {
        let lp = lit_parts(i, i.mat, max(i.rough, 0.0), normalize(i.normal));
        let to_plant = normalize(i.wpos);
        let season = turned_at(degrees(asin(clamp(foot_up.y, -1.0, 1.0))));
        if ((u32(u.plants.y) & 16384u) != 0u) {
            return vec4<f32>(i.col.g * lp.sun.g * beam, i.col.g * lp.sky.g, 1.0, i.col.g);
        }
        if ((u32(u.plants.y) & 32768u) != 0u) {
            let all = stand_look(kind, share, to_plant, beam, foot_up, season, 1.0e30).g * u.tint.g;
            let sky = stand_look(kind, share, to_plant, 0.0, foot_up, season, 1.0e30).g * u.tint.g;
            return vec4<f32>(all - sky, sky, 1.0, beam);
        }
        let n = normalize(i.normal);
        let ndl = dot(n, normalize(u.light_dir.xyz));
        return vec4<f32>(lp.sun.g / max(u.tint.g * u.atm.w, 1.0e-9), max(ndl, 0.0), 1.0, select(0.0, 1.0, ndl < 0.0));
    }
    // A plant drawn as one closed solid (`flora::level_for`; its vertices say so by a
    // roughness under zero) is lit as the stand's own counted look, the mean's.
    var shown = own;
    // The Sun's light over the sky's on a level leaf of this material, then per unit of
    // facing (read out here: a texture may not be sampled inside the branch below).
    let level_leaf = lit_parts(i, i.mat, 0.0, foot_up);
    let lum = vec3<f32>(0.2126, 0.7152, 0.0722);
    let sun_to_sky = dot(level_leaf.sun, lum) * beam
        / max(dot(foot_up, normalize(u.light_dir.xyz)), 1.0e-3)
        / max(dot(level_leaf.sky, lum), 1.0e-6);
    if (i.rough < -0.5) {
        let toward = normalize(i.wpos);
        // The solid is lit as the stand's own counted look, the mean's (no texture is
        // read in here).
        shown = stand_look(kind, share, toward, beam, foot_up, turned_at(degrees(asin(clamp(foot_up.y, -1.0, 1.0)))), 1.0e30).rgb * u.tint.rgb;
        // Fewer, broader blades: each its share of that by its own facing (a gate's
        // control turns it off: 256).
        // An instrument's control (8192): the pixel holds the broad blade's share itself.
        if (i.rough < -1.5 && (u32(u.plants.y) & 8192u) != 0u) {
            return vec4<f32>(facing_share(normalize(i.normal), foot_up, toward, max(sun_to_sky, 0.0)), max(sun_to_sky, 0.0), 1.0, 1.0);
        }
        if (i.rough < -1.5 && (u32(u.plants.y) & 256u) == 0u) {
            shown *= facing_share(normalize(i.normal), foot_up, toward, max(sun_to_sky, 0.0));
        }
    }
    return seen(i, select(shown, vec3<f32>(0.0), dark));
}

// The plants in one pass (a gate's control, and what the two passes are held to).
@fragment
fn fs_plant(i : VOut) -> @location(0) vec4<f32> {
    // Shown first, thrown away after: the footprint is read from screen derivatives,
    // which are not defined beside a fragment already thrown away.
    let shown = plant_shown(i);
    if (!plant_kept(i)) { discard; }
    return shown;
}

// The plants' first pass: depth alone, of the fragments that are kept.
@fragment
fn fs_plant_depth(i : VOut) -> @location(0) vec4<f32> {
    if (!plant_kept(i)) { discard; }
    return vec4<f32>(0.0);
}

// The plants' second pass: the colour of the fragment whose depth the first pass left.
@fragment
fn fs_plant_seen(i : VOut) -> @location(0) vec4<f32> {
    // A fragment the first pass threw away may still lie at exactly the depth another
    // surface left (the ground's, far off, where depths are coarse), so it is thrown
    // away here too, by the same function. (Found by the gates: black pixels before the
    // stands were counted, and solids hiding 0.31 of the ground where the count says 0.28.)
    let shown = plant_shown(i);
    if (!plant_kept(i)) { discard; }
    return shown;
}

// A gate's tally: drawn in place of the second pass with a blend that multiplies, it
// halves a pixel once for every fragment that lies at the depth seen there.
@fragment
fn fs_plant_tally(i : VOut) -> @location(0) vec4<f32> {
    if (!plant_kept(i)) { discard; }
    return vec4<f32>(0.5, 0.5, 0.5, 1.0);
}

// ★★★ Terra's ground: the mesh carries shape only; appearance is the pyramid's, per pixel footprint.
//
// The NORMAL is part of the appearance (docs/63: the mesh carries the mean slope, the appearance the
// variance about it — and the pyramid's variance is about the pyramid's own mean, so that mean is the
// slope it must be shaded with). The mesh's normal is a second, mesh-locked statement of the same
// slope at the mesh's own band limit, which is finest under the eye and kilometres at the rim: shading
// by it alone put a starburst of the mesh's cells into every frame at altitude. So the normal comes
// from whichever of the two is the FINER statement at this pixel — the pyramid's where its texel is
// smaller than the mesh's cell here (`i.rough` carries the cell, metres), the mesh's where the mesh is
// finer (near the eye, where the generated relief lives in the geometry) — blended over the octave in
// which the two band limits cross, so nothing changes in a step.
// **What a stand of one kind shows along this pixel's own line of sight** (`terra::canopy`,
// docs/46 row 118): rgb = the mean light off the plant surface the eye sees, a = the ground the
// stand hides over the ground its crowns stand on. Read from the kind's table by straight lines
// between the lines of sight and cover fractions it was counted at. `toward` is the unit vector
// from the eye to the ground; the light is the device's own surface arithmetic,
// `colour × (max(n·sun, 0)·gain + ambient + gradient·n)`, spent on the seen surface's means.
// The stand's counted response to a Sun `height` rad above the ground's plane, at this cover.
fn stand_response(kind : i32, share : f32, height : f32) -> f32 {
    let hf = clamp((height + HALF_PI) / (2.0 * HALF_PI), 0.0, 1.0) * 12.0;
    let h0 = min(i32(floor(hf)), 11);
    let sf = clamp(share, 0.0, 1.0) * 4.0;
    let s0 = min(i32(floor(sf)), 3);
    var out = 0.0;
    for (var c = 0; c < 4; c++) {
        let dh = c & 1;
        let ds = c >> 1u;
        let wh = select(1.0 - (hf - f32(h0)), hf - f32(h0), dh == 1);
        let ws = select(1.0 - (sf - f32(s0)), sf - f32(s0), ds == 1);
        let at = s0 + ds;
        let b = (kind * 13 + h0 + dh) * 2 + at / 4;
        out += wh * ws * canopy.beam[b][at % 4];
    }
    return out;
}

// ★ **THE SUN'S LIGHT ON WHAT STANDS ON A SLOPE** (docs/73 §2b, docs/46 row 118;
// `canopy::BEAM_HEIGHTS`): a stand on a slope is lit as the same stand on level ground under a
// Sun at the height the slope sees it. So the Sun's light on a plant, drawn as itself or as
// its share of the ground, is its light on level ground times the stand's counted response
// at the height the slope sees over its response at the height level ground sees. One factor,
// read from the same slope by the instance and by the ground between, so the two agree on a
// slope as on the level. `slope` is the pyramid's mean gradient (east, north) at `wpos`.
//
// ★ And the body hides the Sun: where the Sun is below the level horizon at `wpos` no direct
// light reaches a plant there, whatever its slope. (A plant's side faces a Sun ten degrees
// under the horizon as well as one ten degrees over it, and by its normals alone a forest
// was lit through the night side of its own planet: seen in a still at 40 km, 2026-12-25.)
// The Sun is a point here, as it is for the ground's own light; a stand's light therefore
// ends in a line where the Sun's centre sets, where the ground's fades to nothing. What
// would end it gradually is the plants' shadows on one another at a low Sun, which the
// count does not hold: recorded open (docs/46 row 118).
// `canopy::SUN_HEIGHTS_DEG` (a test holds the two to each other).
const OPEN_FLOOR = 0.00010850694444444444;
// ★ The eye heights INSIDE a stand at which what it hides is held, as shares of the stand's top,
// with the ground (nothing hidden) and the top (the whole stand's) either side:
// `canopy::EYE_SHARES` (a test holds the two to each other).
const EYE_SHARES = array<f32, 14>(0.0, 0.05, 0.075, 0.0875, 0.1, 0.125, 0.1625, 0.1875, 0.225, 0.2625, 0.3875, 0.55, 0.8375, 1.0);
// What is hidden a unit of cover `s`, between two eye heights held (`canopy::hidden_from`):
// straight in -ln(1 - hidden) a unit of cover, and the plant alone straight.
fn eye_between(a : f32, b : f32, s : f32, w : f32) -> f32 {
    if (s <= 0.0) { return mix(a, b, w); }
    let d = mix(-log(max(1.0 - s * a, OPEN_FLOOR)) / s, -log(max(1.0 - s * b, OPEN_FLOOR)) / s, w);
    return (1.0 - exp(-s * d)) / s;
}
const SUN_HEIGHTS_DEG = array<f32, 8>(0.0, 3.4, 12.1, 20.0, 32.8, 57.6, 82.5, 90.0);
// The lines of sight a look is held at, degrees from straight down: `canopy::ZENITHS_DEG`
// (a test holds the two to each other). Derived there, out to the last line counted;
// from it to the horizon the table is held (a stand of any cover it holds hides all its
// ground by then).
const ZENITHS_DEG = array<f32, 14>(0.0, 9.0, 15.0, 23.0, 30.0, 41.0, 52.0, 63.0, 73.0, 80.0, 84.0, 87.0, 88.0, 89.0);

fn slope_beam(kind : i32, share : f32, slope : vec2<f32>, wpos : vec3<f32>) -> f32 {
    let up = normalize(wpos + ap.eye.xyz);
    if (dot(up, normalize(u.light_dir.xyz)) <= 0.0) { return 0.0; }
    if (canopy.dims.x < 0.5 || canopy.sunward.w > 0.5) { return 1.0; }
    let east = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), up));
    let north = cross(up, east);
    let sl = slope * ap.scale.x;
    let n = normalize(up - east * sl.x - north * sl.y);
    let l = normalize(u.light_dir.xyz);
    let level = stand_response(kind, share, asin(clamp(dot(up, l), -1.0, 1.0)));
    let tilted = stand_response(kind, share, asin(clamp(dot(n, l), -1.0, 1.0)));
    return max(tilted, 0.0) / max(level, 1.0e-6);
}

// How far the season has turned at a latitude (degrees): `canopy.season`, read between degrees.
fn turned_at(lat : f32) -> f32 {
    let x = clamp(lat + 90.0, 0.0, 180.0);
    let i = min(i32(floor(x)), 179);
    let a = canopy.season[i / 4][i % 4];
    let b = canopy.season[(i + 1) / 4][(i + 1) % 4];
    return mix(a, b, x - f32(i));
}

// `up` is up at the PLACE the stand is (not at the eye): its Sun's height and bearing are
// its own, and so is its season (`turned`: `turned_at` its latitude).
// ★ `eye_m` is the eye's height over the ground at the place (m). A line of sight meets only
// the part of a stand between the ground and the lower of its top and the eye, so from an eye
// INSIDE the stand what it hides is the slab's, read by the eye's height over the stand's top
// (`canopy::hidden_from`). Only the hiding is read so: the seen surface's colour and light are
// the whole stand's (DECLARED, docs/46 row 118).
fn stand_look(kind : i32, share : f32, toward : vec3<f32>, beam : f32, up : vec3<f32>, turned : f32, eye_m : f32) -> vec4<f32> {
    let sun = normalize(u.light_dir.xyz);
    let sun_up = clamp(dot(sun, up), -1.0, 1.0);
    let sun_flat = sun - up * sun_up;
    // Along the ground toward the Sun; with the Sun straight overhead any bearing serves.
    var ex = normalize(cross(up, vec3<f32>(0.0, 1.0, 0.0)));
    if (dot(sun_flat, sun_flat) > 1.0e-12) { ex = normalize(sun_flat); }
    let ez = cross(ex, up);
    // The Sun's height here, between the heights held (`canopy::sun_height_read`).
    let sun_deg = clamp(degrees(asin(sun_up)), 0.0, 90.0);
    // One end of the season's share of the table, and how many looks it holds (four each,
    // then their direct light at each height).
    let half = i32(arrayLength(&canopy_table)) / 2;
    let per = half / 15;
    // The stand's top (the first look of the kind carries it) and the eye's share of it.
    let eye = clamp(eye_m / max(canopy_table[kind * 14 * 7 * 5 * 4].x, 1.0e-6), 0.0, 1.0);
    var e0 = 0;
    for (var k = 1; k < 13; k++) { if (eye >= EYE_SHARES[k]) { e0 = k; } }
    let ew = clamp((eye - EYE_SHARES[e0]) / (EYE_SHARES[e0 + 1] - EYE_SHARES[e0]), 0.0, 1.0);
    var h0 = 0;
    var hw = 0.0;
    for (var k = 0; k < 7; k++) {
        if (sun_deg >= SUN_HEIGHTS_DEG[k]) {
            h0 = k;
            hw = clamp((sun_deg - SUN_HEIGHTS_DEG[k]) / (SUN_HEIGHTS_DEG[k + 1] - SUN_HEIGHTS_DEG[k]), 0.0, 1.0);
        }
    }
    let down = clamp(dot(toward, up), -1.0, 1.0);
    let zenith = min(acos(clamp(-down, -1.0, 1.0)), canopy.up.w);
    let flat = toward - up * down;
    let flat_len = length(flat);
    var bearing = 0.0;
    var side = 1.0;
    if (flat_len > 1.0e-6) {
        bearing = acos(clamp(dot(flat, ex) / flat_len, -1.0, 1.0));
        // The far half of the turn is the near half's mirror image.
        if (dot(flat, ez) < 0.0) { side = -1.0; }
    }
    // The table's lines either side of this one (`canopy::table_zenith`).
    var z0 = 0;
    for (var k = 1; k < 13; k++) {
        if (zenith >= radians(ZENITHS_DEG[k])) { z0 = k; }
    }
    let af = bearing / 3.14159265358979 * 6.0;
    let sf = clamp(share, 0.0, 1.0) * 4.0;
    // ★ Between two lines the table is read by the TANGENT of the angle from the vertical
    // (`canopy::read_between`): a plant alone hides its crown's ground and its side's,
    // which goes as the tangent, so its counted figures lie on a straight line in it.
    // Read by the angle itself the same criterion asks for more lines.
    let za = radians(ZENITHS_DEG[z0]);
    let zb = radians(ZENITHS_DEG[z0 + 1]);
    let tz = clamp((tan(zenith) - tan(za)) / (tan(zb) - tan(za)), 0.0, 1.0);
    let a0 = min(i32(floor(af)), 5);
    let s0 = min(i32(floor(sf)), 3);
    let SUN_GAIN = u.atm.w;
    // The sky's gradient by band, in the stand's Sun axes.
    let gr = vec3<f32>(dot(u.sky_grad_r.xyz, ex), dot(u.sky_grad_r.xyz, up), side * dot(u.sky_grad_r.xyz, ez));
    let gg = vec3<f32>(dot(u.sky_grad_g.xyz, ex), dot(u.sky_grad_g.xyz, up), side * dot(u.sky_grad_g.xyz, ez));
    let gb = vec3<f32>(dot(u.sky_grad_b.xyz, ex), dot(u.sky_grad_b.xyz, up), side * dot(u.sky_grad_b.xyz, ez));
    var out = vec4<f32>(0.0);
    // What is hidden a unit of cover at the cover held below this one, and at the one above.
    var hid_lo = 0.0;
    var hid_hi = 0.0;
    // The same from the eye heights held either side of the eye's (`a` below, `b` above).
    var lo_a = 0.0;
    var lo_b = 0.0;
    var hi_a = 0.0;
    var hi_b = 0.0;
    for (var n = 0; n < 8; n++) {
        let dz = n & 1;
        let da = (n >> 1) & 1;
        let ds = (n >> 2) & 1;
        let wz = select(1.0 - tz, tz, dz == 1);
        let wa = select(1.0 - (af - f32(a0)), af - f32(a0), da == 1);
        let ws = select(1.0 - (sf - f32(s0)), sf - f32(s0), ds == 1);
        let b = ((((kind * 14 + z0 + dz) * 7 + a0 + da) * 5) + s0 + ds) * 4;
        for (var e = 0; e < 2; e++) {
            let we = select(1.0 - turned, turned, e == 1);
            if (we <= 0.0) { continue; }
            let base = e * half;
            let suns = base + 4 * per + b / 4;
            let lit = mix(canopy_table[suns + h0 * per], canopy_table[suns + (h0 + 1) * per], hw);
            let hid = canopy_table[base + b].a;
            let r = canopy_table[base + b + 1];
            let g = canopy_table[base + b + 2];
            let bl = canopy_table[base + b + 3];
            let sky = vec3<f32>(
                max(0.0, r.w * u.sky_ambient.x + dot(r.xyz, gr)),
                max(0.0, g.w * u.sky_ambient.y + dot(g.xyz, gg)),
                max(0.0, bl.w * u.sky_ambient.z + dot(bl.xyz, gb)),
            );
            out += we * wz * wa * ws * vec4<f32>(lit.rgb * SUN_GAIN * beam + sky, 0.0);
            if (ds == 1) { hid_hi += we * wz * wa * hid; } else { hid_lo += we * wz * wa * hid; }
            if (eye < 1.0) {
                let ub = base + 12 * per + (b / 4) * 3;
                var a = 0.0;
                var bb = hid;
                if (e0 > 0) { a = canopy_table[ub + (e0 - 1) / 4][(e0 - 1) % 4]; }
                if (e0 < 12) { bb = canopy_table[ub + e0 / 4][e0 % 4]; }
                if (ds == 1) { hi_a += we * wz * wa * a; hi_b += we * wz * wa * bb; }
                else { lo_a += we * wz * wa * a; lo_b += we * wz * wa * bb; }
            }
        }
    }
    // ★ BETWEEN TWO COVERS THE HIDING IS READ IN -ln(1 - hidden) A UNIT OF COVER
    // (`canopy::hidden_at`; docs/46 row 118, 2026-12-28): plants standing independently
    // leave open the product of what each leaves open, so that is what adds as plants are
    // added. A coordinate for reading between counted points: at a cover held the read is
    // the count. `OPEN_FLOOR` is the least open ground the count can tell from none (one
    // sample of its patch, `canopy::open_floor`).
    let s_lo = f32(s0) * 0.25;
    let s_hi = s_lo + 0.25;
    if (eye < 1.0) {
        hid_lo = eye_between(lo_a, lo_b, s_lo, ew);
        hid_hi = eye_between(hi_a, hi_b, s_hi, ew);
    }
    let d_alone = hid_lo;
    let d_lo = -log(max(1.0 - s_lo * hid_lo, OPEN_FLOOR)) / max(s_lo, 1.0e-6);
    let d_hi = -log(max(1.0 - s_hi * hid_hi, OPEN_FLOOR)) / s_hi;
    let depth = mix(select(d_lo, d_alone, s0 == 0), d_hi, sf - f32(s0));
    let cover = clamp(share, 0.0, 1.0);
    out.a = select(depth, (1.0 - exp(-cover * depth)) / max(cover, 1.0e-6), cover > 1.0e-6);
    return out;
}

// <ground-between>
// ★ **WHAT A PIXEL OF GROUND SHOWS BETWEEN THE PLANTS THAT ARE DRAWN** (docs/46 row 118,
// 2026-12-27; decided by the Claude on Robin's Mac). Kind by kind the count says what share
// of the ground a stand hides along this line of sight; of that, the share whose plants are
// drawn as geometry (`w`) is not this pixel's to show, and the rest is shown as the stand's
// counted look. What the pixel shows is the mean of what is left to it: the open ground and
// the crowns it carries, by their shares.
//
// The shares left are summed as they are found (`open + carried`), not taken as one less
// what was drawn: so each weight is a share of their own sum, between 0 and 1 whatever the
// count says. Where NOTHING is left (the count says every line of sight ends on a plant
// that is drawn) the pixel is still being drawn, so it is seeing ground the count did not
// allow for: an eye under the crowns looking along the ground. It shows the ground. That
// is the limit along `w = 1` for every cover under 1. (It was `(open * ground + crowns) /
// max(1 - drawn, 0.001)`: nothing over a floor, black, under far crowns from 5 m in forest.)
struct Between {
    open : f32,                // the share of the ground no kind hides
    carried : f32,             // the share hidden by plants the ground carries as their look
    drawn : f32,               // the share the plants drawn as geometry are taken to hide
    crowns : vec3<f32>,        // their looks, by their shares
}

fn between_none() -> Between {
    var b : Between;
    b.open = 1.0;
    b.carried = 0.0;
    b.drawn = 0.0;
    b.crowns = vec3<f32>(0.0);
    return b;
}

// One more kind: `hides` of the ground along this line of sight where it stands alone
// (0 to 1), `drawn` of the ground hidden by those of its plants that are drawn as geometry,
// standing alone (0 to `hides`), and its counted look.
fn between_with(b : Between, hides : f32, drawn : f32, look : vec3<f32>) -> Between {
    var o = b;
    let h = clamp(hides, 0.0, 1.0);
    let d = clamp(drawn, 0.0, h);
    let mine = (h - d) * b.open;
    o.drawn = b.drawn + d * b.open;
    o.carried = b.carried + mine;
    o.crowns = b.crowns + mine * look;
    o.open = b.open * (1.0 - h);
    return o;
}

fn between_shown(b : Between, ground : vec3<f32>) -> vec3<f32> {
    let left = b.open + b.carried;
    if (left <= 0.0) { return ground; }
    return (b.open * ground + b.crowns) / left;
}
// </ground-between>

@fragment
fn fs_ground(i : VOut) -> @location(0) vec4<f32> {
    let g = ground_look(i.wpos);
    // The geographic frame at this fragment — the same one the pyramid's gradients are stated in
    // (`appearance::integrate_rect_on_sphere`: east = Y × up, north = up × east).
    let up = normalize(i.wpos + ap.eye.xyz);
    let east = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), up));
    let north = cross(up, east);
    // A height field `h = s_e·e + s_n·n` has the normal (−s_e, −s_n, 1) in (east, north, up). The
    // exaggeration is the mesh's; the slope shades the shape that is drawn.
    let sl = g.slope * ap.scale.x;
    let n_pyr = normalize(up - east * sl.x - north * sl.y);
    let n_mesh = normalize(i.normal);
    let cell_m = max(i.rough, 1.0e-3);
    // ★ **A LEVEL IS LIT BY ITS OWN SLOPES; THE MESH NEVER LIGHTS THE FAR FIELD** (docs/73 §8 rule 3,
    // docs/46 row 100 (f)). The mesh's normal counted wherever its cell was finer than the texel
    // read — and past the window that is everywhere, because the far field's texel is the
    // coarsest thing in the picture. But the mesh is a polar fan centred under the eye: its far
    // cells are long wedges, their normals shaded the ground in rays along its spokes, and the
    // rays turned with the camera. So the mesh's normal counts only as far as the answer is the
    // detail window's (`g.window`), where the mesh is the finer statement of a shape both hold;
    // everywhere else the level's own mean slope lights the ground and its slope variance
    // roughens it. "Finer" is asked of the WINDOW's texel, not of the blend toward the far field's
    // in the window's margin: there the blended texel is kilometres and every mesh cell passed.
    let t = clamp(log2(max(g.window_texel_m, 1.0e-6) / cell_m), 0.0, 1.0) * g.window;
    let base_n = normalize(mix(n_pyr, n_mesh, t));
    // ★ A pixel the heights put under the level is lit as the liquid (docs/73 §8.11): the
    // name here is a vote over a coarser map and may be the land's.
    var lit_as = g.mat;
    if (g.placed > 0.5 && g.dry < 0.5 && canopy.dims.w > 0.5) {
        lit_as = u32(canopy.dims.w - 1.0);
    }
    let light = lit(i, lit_as, g.sigma, base_n);
    // Level ground's light here, for the far field's plants (below).
    let level = lit_parts(i, g.mat, g.sigma, up);
    let flat = g.albedo * light;
    // ★★ **EACH PLANT ONCE, AND THE REST LIT LIKE ITS CROWNS** (docs/73 §2b, docs/46 row 118).
    // The texel's colour is the mean of everything on it, plants included, lit as flat ground.
    // Inside the detail window the plants are taken out of that mean and put back as what they
    // are: for each kind, its cover fraction `s` here; the share of the ground a stand at that
    // cover hides from this eye (`c`, counted by `terra::canopy`); and how much of each plant is
    // its own geometry (`w`, `plant_weight`: the same number the instance over this ground was
    // drawn by). The instances hide `c·w`; this fragment is what shows between them, so it holds
    // the bare ground and the `c·(1 − w)` that is not geometry, lit as a stand of crowns is, over
    // what is left of the pixel. Averaged with the instances that is the whole of each kind,
    // once, at every `w`: nothing for a blend band to hide.
    //
    // Kinds are taken in the order they are listed, tallest first: a later kind shows only where
    // the earlier ones leave the ground open (grass under trees).
    //
    // ★★ **THE FAR GROUND IS THE INTEGRAL OF THE STAND** (docs/46 row 118, 2026-12-26; the level
    // law, docs/73 §8 rule 3). Beyond the window it is the same sum as inside it, with no plant
    // drawn: the bare share lit as its own material, the plants' share showing the stand's
    // counted look along this line of sight, under this place's own Sun and in its own season.
    // It was the texel's colour (the cover's fractions times each material's reflectance) lit
    // as a flat sheet, with only the slope's effect taken from the stand: two statements of the
    // same leaves that no geometry makes agree, since a sheet's light does not turn with the
    // view and a stand's does (over grass at eye height the stand is twice the sheet; an oak
    // stand's sides catch a Sun one degree up and send 1.6 times the sheet's light; from
    // straight above a forest's shadowed gaps make it 15 to 30 % darker). They met along a
    // line at the plants' rim. (A gate's control, and the picture as it was: bit 512.)
    var reflected = flat;
    let kinds = i32(canopy.dims.x);
    // Nothing grows under a liquid (`Terra::plant_mixture_at`): the plants' look is the look
    // of the footprint's dry share, and what is under the liquid stays the texel's colour.
    // The instrument's frame (524288), filled in below. ★ It is RETURNED AFTER the branch and
    // not inside it: a return under a condition that turns on the pixel's own data makes all
    // that follows non-uniform control flow, where a browser's WGSL forbids sampling a
    // texture (the page drew nothing from cb05748 until this; a native device accepts it).
    var asked = vec4<f32>(0.0);
    if (kinds > 0 && fract(u.plants.y * 0.5) < 0.25 && g.dry > 0.0) {
        let wet_or_dry = flat;
        let shares = cover_shares(g);
        var left = between_none();  // what is left to this pixel (`between_shown`)
        var stood = 0.0;        // the ground crowns stand on
        var hidden = 0.0;       // the ground the plants hide, and the slope's light on them by it
        var beamed = 0.0;
        var weighed = 0.0;      // the kinds' weights, each by the ground it hides
        let toward = normalize(i.wpos);
        let turned = turned_at(g.lat);
        // The eye's height over the ground here (m): the eye is the origin.
        let eye_m = max(-dot(i.wpos, up), 0.0) * u.air2.w;
        for (var k = 0; k < kinds; k++) {
            // A gate's control: this kind's share left out of the mean (`set_flora_mean_without`).
            let share = shares[k] * select(1.0, 0.0, (u32(u.plants.y) & (8u << u32(k))) != 0u);
            if (share <= 0.0) { continue; }
            let beam = slope_beam(k, share, g.slope, i.wpos);
            let look = stand_look(k, share, toward, beam, up, turned, eye_m);
            let hides = clamp(share * look.a, 0.0, 1.0) * left.open;
            hidden += hides;
            beamed += hides * beam;
            let w = plants_weight_over(canopy.height[k], i.wpos, toward, up);
            // A gate's control (as in `fs_plant`): the plants the ground carries send no light.
            let sends = look.rgb * u.tint.rgb * select(1.0, 0.0, (u32(u.plants.y) & 4u) != 0u);
            let whole = clamp(share * look.a, 0.0, 1.0);
            weighed += whole * left.open * w;
            // ★ What the plants drawn hide is ASKED OF THE COUNT, as what the whole stand
            // hides is (docs/46 row 118, 2026-12-28; decided by the Claude on Robin's Mac).
            // Across the hand-over `w` of the stand's plants are drawn, each by its own
            // draw: a stand of `share * w`, which the table's share axis holds. It was taken
            // as `w` of what the whole stand hides; along a slanted line plants stand one
            // behind another, so a stand thinned to 0.69 hid 0.84 of a band where that rule
            // allowed for 0.64, and the picture under-showed the bare ground. No law of
            // overlap is written here: the count is the authority.
            var drawn = whole * w;
            if (w > 0.0 && w < 1.0) {
                drawn = min(clamp(share * w * stand_look(k, share * w, toward, beam, up, turned, eye_m).a, 0.0, 1.0), whole);
            }
            left = between_with(left, whole, drawn, sends);
            stood += share;
        }
        // An instrument's frame (524288; the plants are not drawn in it): the share of the
        // ground the mixture takes the drawn plants to hide, what the stand hides whole, a
        // half, and the plants' weight here.
        asked = vec4<f32>(left.drawn, hidden, 0.5, weighed / max(hidden, 1.0e-6));
        if (stood > 0.0) {
            // The ground between the plants: what the cover's classes hold here that is no
            // kind's foliage (`cover_bare`). Where they hold nothing but plants, the texel's
            // mean is all there is to say of it.
            var bare = g.albedo;
            let between_plants = cover_bare(g, turned);
            if (between_plants.a > 0.0) {
                bare = between_plants.rgb;
            }
            let between = between_shown(left, bare * light);
            reflected = between;
            if ((u32(u.plants.y) & 512u) != 0u) {
                // As it was: the texel's colour, its plants' share lit as plants on a slope.
                let on_plants = level.sun * (beamed / max(hidden, 1.0e-6)) + level.sky;
                let far = g.albedo * mix(light, on_plants, hidden);
                reflected = mix(far, between, g.window);
            }
        }
        reflected = mix(wet_or_dry, reflected, g.dry);
    }
    if ((u32(u.plants.y) & 524288u) != 0u) {
        return asked;
    }
    // A gate's control: the picture is the dry share itself, written past the air and
    // the display's curve (bit 1024).
    if ((u32(u.plants.y) & 1024u) != 0u) {
        return vec4<f32>(vec3<f32>(g.dry), 1.0);
    }
    // A gate's instrument: where the dry share was read from (bit 1048576). Red: the
    // spacing of its samples, as log2 of the metres `1 / read_per_m`, over 24. Green: the
    // width of the window's fade, the same way. Blue: the window's weight.
    if ((u32(u.plants.y) & 1048576u) != 0u) {
        return vec4<f32>(clamp(log2(max(1.0 / g.read_per_m, 1.0)) / 24.0, 0.0, 1.0),
                         clamp(log2(max(g.fade_m, 1.0)) / 24.0, 0.0, 1.0),
                         g.window, 1.0);
    }
    // The instrument's frames (`plant_shown`): the ground is nothing in them.
    if ((u32(u.plants.y) & 1046528u) != 0u) {
        // 262144: the grain as the ground's own pixel takes it, its material, and a half.
        if ((u32(u.plants.y) & 262144u) != 0u) {
            let gn = surface_normal_triplanar(i.wpos + u.emissive.xyz, up, g.mat, u.air2.w / TEX_TILE_M);
            let gg = surface_albedo_triplanar(i.wpos + u.emissive.xyz, gn, g.mat, u.air2.w / TEX_TILE_M);
            let gm = textureSampleLevel(tex, samp, vec2<f32>(0.5, 0.5), g.mat, f32(textureNumLevels(tex) - 1u)).rgb;
            return vec4<f32>(gg.g / max(gm.g, 1.0 / 255.0), f32(g.mat), 0.5, 0.0);
        }
        return vec4<f32>(0.0);
    }
    return seen(i, reflected);
}
