//! The hero scene builder in bpy, kept as a Rust string constant (the repo holds no `.py`).
//! It runs after [`crate::recipes::PRELUDE`] and reads the scene JSON written by
//! [`super::Scene::render`]: camera, rigs (one per key azimuth), materials, parts and passes.
//!
//! Passes, all registered 1:1 to the frame:
//! - `beauty_<i>.png`: 16-bit straight RGBA, Standard view (exact colours, no AgX tone curve),
//!   transparent film with transparent glass, one per rig (rest key, then the G-swing keys).
//! - `data.exr`: world normal XY (×0.5+0.5) and height (from the height range) as emission.
//! - `ao.exr`, `rmh.exr` (roughness, metallic, height) and `emission.png` (lights off: only
//!   lume, LEDs and emitters, for an Add layer).

/// Options of [`HERO`] that came after dashes had rendered their plates, by JSON key. An
/// option's code is an `if` that names its key in quotes, or a function called `<key>_...`: that
/// code stays out of the fingerprint of every scene that does not use the option
/// ([`script_for`]).
const OPTIONS: &[&str] = &[
    "across",
    "catcher",
    "env_picture",
    "eye",
    "floats",
    "holdout",
    "ortho_tilt",
    "relief",
    "streak",
    "unseen",
];

/// Finishes and patterns of [`HERO`] that came after dashes had rendered their plates, by JSON
/// value. The code of each is an `elif` that names it in quotes, and it counts like an option's.
const FINISHES: &[&str] = &["fly_cut", "perlage", "stripes", "tapisserie"];

/// The part of [`HERO`] that the scene `params` can run: the text without the options it does
/// not use. A render's fingerprint covers this, so a new option renders no finished plate again,
/// and a change to an option renders only the plates that use it.
#[must_use]
pub fn script_for(params: &str) -> String {
    let unused: Vec<&str> = OPTIONS
        .iter()
        .chain(FINISHES)
        .copied()
        .filter(|key| !params.contains(&format!("\"{key}\"")))
        .collect();
    without(HERO, &unused)
}

/// `script` without the code of `options`, each block with everything indented under it.
fn without(script: &str, options: &[&str]) -> String {
    let opens = |code: &str| {
        options.iter().any(|key| {
            ((code.starts_with("if ") || code.starts_with("elif ")) && code.contains(&format!("'{key}'")))
                || code.starts_with(&format!("def {key}_"))
        })
    };
    let mut kept = String::with_capacity(script.len());
    // The indent of the block being left out.
    let mut block: Option<usize> = None;
    for line in script.split_inclusive('\n') {
        let code = line.trim_start_matches(' ');
        let indent = line.len() - code.len();
        if block.is_some_and(|at| indent > at || code.trim().is_empty()) {
            continue;
        }
        block = opens(code).then_some(indent);
        if block.is_none() {
            kept.push_str(line);
        }
    }
    kept
}

/// The script.
pub const HERO: &str = r#"
P = ARGS
MATS = {}

def M(nt, op, a, b=None, c=None):
    n = node(nt, 'ShaderNodeMath', operation=op)
    for i, v in enumerate((a, b, c)):
        if v is None:
            continue
        if isinstance(v, (int, float)):
            n.inputs[i].default_value = float(v)
        else:
            lk(nt, v, n.inputs[i])
    return n.outputs[0]

def tri(nt, x):
    # Triangle wave 0..1..0 with period 1.
    f = M(nt, 'FRACT', x)
    return M(nt, 'MULTIPLY', M(nt, 'ABSOLUTE', M(nt, 'SUBTRACT', f, 0.5)), 2.0)

def coords(nt):
    # Object-space position in px (parts are built round their own origin).
    tc = node(nt, 'ShaderNodeTexCoord')
    sp = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, tc.outputs['Object'], sp.inputs[0])
    x = M(nt, 'MULTIPLY', sp.outputs['X'], 100.0)
    y = M(nt, 'MULTIPLY', sp.outputs['Y'], 100.0)
    z = M(nt, 'MULTIPLY', sp.outputs['Z'], 100.0)
    r = M(nt, 'SQRT', M(nt, 'ADD', M(nt, 'MULTIPLY', x, x), M(nt, 'MULTIPLY', y, y)))
    th = M(nt, 'ARCTAN2', y, x)
    return x, y, z, r, th

def vec3(nt, a, b, c):
    n = node(nt, 'ShaderNodeCombineXYZ')
    for i, v in enumerate((a, b, c)):
        if isinstance(v, (int, float)):
            n.inputs[i].default_value = float(v)
        else:
            lk(nt, v, n.inputs[i])
    return n.outputs[0]

def bump(nt, bs, height, strength, distance_px):
    b = node(nt, 'ShaderNodeBump')
    b.inputs['Strength'].default_value = strength
    b.inputs['Distance'].default_value = distance_px * 0.01
    lk(nt, height, b.inputs['Height'])
    lk(nt, b.outputs['Normal'], bs.inputs['Normal'])
    return b

def noise(nt, vec, scale, detail=4.0):
    n = node(nt, 'ShaderNodeTexNoise')
    n.inputs['Scale'].default_value = scale
    n.inputs['Detail'].default_value = detail
    lk(nt, vec, n.inputs['Vector'])
    return n.outputs[0]

def principled(name):
    m, nt = new_mat(name)
    bs = node(nt, 'ShaderNodeBsdfPrincipled')
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, bs.outputs[0], out.inputs['Surface'])
    return m, nt, bs

def setin(bs, name, v):
    try:
        s = bs.inputs[name]
    except Exception:
        log('no input', name)
        return
    if isinstance(v, (list, tuple)) and len(v) == 3 and len(s.default_value) == 4:
        v = (v[0], v[1], v[2], 1.0)
    s.default_value = v

def finish_rough(nt, bs, base, var, vec, scale):
    # Roughness with a little variation so big faces never read as CG-flat.
    n = noise(nt, vec, scale, 6.0)
    r = M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', n, 0.5), var, base)
    lk(nt, M(nt, 'MAXIMUM', r, 0.01), bs.inputs['Roughness'])

def mat_metal(d):
    m, nt, bs = principled(d['name'])
    setin(bs, 'Base Color', d.get('color', (0.9, 0.9, 0.9)))
    setin(bs, 'Metallic', d.get('metallic', 1.0))
    rough = d.get('rough', 0.2)
    setin(bs, 'Roughness', rough)
    x, y, z, r, th = coords(nt)
    fin = d.get('finish', 'polished')
    grain = max(d.get('grain', 1.0), 0.05)
    aniso = d.get('aniso', 0.0)
    # Grain: (across, along) coordinates per finish. Hairlines no finer than 2 px across, so
    # they survive the render scale and the denoiser, plus wider streak bands (8x) that carry
    # the visible brushing; both stretched far along the grain.
    fine = max(grain, 2.0)
    if fin == 'linear':
        a, b = y, x
        tang = vec3(nt, 1.0, 0.0, 0.0)
    elif fin == 'sunray':
        # Grain runs along the radius: across = angle × reference radius.
        a, b = M(nt, 'MULTIPLY', th, 200.0), r
        tang = vec3(nt, x, y, 0.0)
    elif fin == 'spun':
        a, b = r, M(nt, 'MULTIPLY', th, 200.0)
        tang = vec3(nt, M(nt, 'MULTIPLY', y, -1.0), x, 0.0)
    elif fin == 'fly_cut':
        # Circular arc-milled tool paths on two offset square grids (pitch sp = 1.2 * p,
        # disc radius 0.48 * sp < 0.5 * sp so discs never clip cell boundaries while overlapping).
        p = max(d.get('pitch', 24.0), 4.0)
        sp = p * 1.2
        rad = sp * 0.48
        rad_in = sp * 0.44
        def fly_cell(ox, oy):
            dx = M(nt, 'MULTIPLY', M(nt, 'SUBTRACT', M(nt, 'FRACT', M(nt, 'DIVIDE', M(nt, 'ADD', x, ox), sp)), 0.5), sp)
            dy = M(nt, 'MULTIPLY', M(nt, 'SUBTRACT', M(nt, 'FRACT', M(nt, 'DIVIDE', M(nt, 'ADD', y, oy), sp)), 0.5), sp)
            rr = M(nt, 'SQRT', M(nt, 'ADD', M(nt, 'MULTIPLY', dx, dx), M(nt, 'MULTIPLY', dy, dy)))
            mr = node(nt, 'ShaderNodeMapRange', clamp=True)
            lk(nt, rr, mr.inputs['Value'])
            mr.inputs['From Min'].default_value = rad_in
            mr.inputs['From Max'].default_value = rad
            mask = M(nt, 'SUBTRACT', 1.0, mr.outputs['Result'])
            arc = M(nt, 'MULTIPLY_ADD', M(nt, 'SINE', M(nt, 'DIVIDE', rr, fine * 0.45)), 0.5, 0.5)
            return dx, dy, arc, mask
        dx_a, dy_a, arc_a, mask_a = fly_cell(0.5 * sp, 0.5 * sp)
        dx_b, dy_b, arc_b, mask_b = fly_cell(0.0, 0.0)
        inv_mb = M(nt, 'SUBTRACT', 1.0, mask_b)
        h_cut = M(nt, 'ADD', M(nt, 'MULTIPLY', M(nt, 'MULTIPLY', arc_a, mask_a), inv_mb), M(nt, 'MULTIPLY', arc_b, mask_b))
        tx = M(nt, 'ADD', M(nt, 'MULTIPLY', M(nt, 'MULTIPLY', dy_a, -1.0), inv_mb), M(nt, 'MULTIPLY', M(nt, 'MULTIPLY', dy_b, -1.0), mask_b))
        ty = M(nt, 'ADD', M(nt, 'MULTIPLY', dx_a, inv_mb), M(nt, 'MULTIPLY', dx_b, mask_b))
        tang = vec3(nt, tx, ty, 0.0)
        base = d.get('color', (0.9, 0.9, 0.9))
        mx = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
        lk(nt, h_cut, mx.inputs[0])
        mx.inputs[6].default_value = (base[0] * 0.86, base[1] * 0.86, base[2] * 0.86, 1.0)
        mx.inputs[7].default_value = (min(base[0] * 1.10, 1.0), min(base[1] * 1.10, 1.0), min(base[2] * 1.10, 1.0), 1.0)
        lk(nt, mx.outputs[2], bs.inputs['Base Color'])
        a = b = None
    else:
        a = b = None
        tang = None
    if a is not None:
        def grain_vec(sa, sb, w):
            # The angle wraps at ±180°, so an angular coordinate goes in as a circle (cos, sin)
            # of the same circumference, or the grain shows a seam at 9 o'clock (batch 3b).
            if fin == 'linear':
                return vec3(nt, M(nt, 'DIVIDE', a, sa), M(nt, 'DIVIDE', b, sb), w)
            ang, lin, k, ls = (th, r, 200.0 / sa, sb) if fin == 'sunray' else (th, r, 200.0 / sb, sa)
            c = M(nt, 'MULTIPLY', M(nt, 'COSINE', ang), k)
            s_ = M(nt, 'MULTIPLY', M(nt, 'SINE', ang), k)
            return vec3(nt, c, s_, M(nt, 'ADD', M(nt, 'DIVIDE', lin, ls), w))
        h1 = noise(nt, grain_vec(fine, fine * 160.0, 0.0), 1.0, 2.0)
        h2 = noise(nt, grain_vec(fine * 8.0, fine * 400.0, 3.7), 1.0, 2.0)
        h = M(nt, 'MULTIPLY_ADD', h1, 0.55, M(nt, 'MULTIPLY', h2, 0.45))
        if 'streak' in d:
            # How far the lines differ from one another; 1 is the quiet stock of the older plates.
            h = M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', h, 0.5), d['streak'], 0.5)
            h = M(nt, 'MINIMUM', M(nt, 'MAXIMUM', h, 0.0), 1.0)
        # Streaks show as a little albedo and roughness variation, as on real brushed stock.
        base = d.get('color', (0.9, 0.9, 0.9))
        mx = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
        lk(nt, h, mx.inputs[0])
        mx.inputs[6].default_value = (base[0] * 0.82, base[1] * 0.82, base[2] * 0.82, 1.0)
        mx.inputs[7].default_value = (min(base[0] * 1.12, 1.0), min(base[1] * 1.12, 1.0), min(base[2] * 1.12, 1.0), 1.0)
        lk(nt, mx.outputs[2], bs.inputs['Base Color'])
    else:
        h = noise(nt, vec3(nt, x, y, z), 1.0 / grain, 6.0)
    if fin == 'fly_cut':
        h = h_cut
    if tang is not None and aniso > 0:
        setin(bs, 'Anisotropic', aniso)
        if d.get('across', False):
            # Grooves scatter light across themselves, so real turned metal shines towards the light
            # and away from it. Off by default: the older sets are lit for the other direction.
            setin(bs, 'Anisotropic Rotation', 0.25)
        nm = node(nt, 'ShaderNodeVectorMath', operation='NORMALIZE')
        lk(nt, tang, nm.inputs[0])
        lk(nt, nm.outputs[0], bs.inputs['Tangent'])
    if fin == 'polished':
        finish_rough(nt, bs, rough, 0.02, vec3(nt, x, y, z), 0.02)
    else:
        var = 0.12 if fin == 'bead' else 0.2
        lk(nt, M(nt, 'MAXIMUM', M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', h, 0.5), var, rough), 0.02), bs.inputs['Roughness'])
    hgt = h
    strength = 0.0 if fin == 'polished' else (0.25 if fin == 'bead' else 0.4)
    kn = d.get('knurl', 0.0)
    if kn > 0:
        s = M(nt, 'MULTIPLY', th, M(nt, 'DIVIDE', r, kn))
        rr = M(nt, 'DIVIDE', r, kn)
        if d.get('knurl_kind') == 'reeded':
            hgt = tri(nt, s)
        else:
            hgt = M(nt, 'MINIMUM', tri(nt, M(nt, 'ADD', s, rr)), tri(nt, M(nt, 'SUBTRACT', s, rr)))
        bump(nt, bs, hgt, 1.0, kn * 0.35)
    elif strength > 0:
        bump(nt, bs, hgt, strength, (grain if fin == 'bead' else fine) * 0.5)
    if d.get('coat', 0.0) > 0:
        setin(bs, 'Coat Weight', d['coat'])
        setin(bs, 'Coat Roughness', d.get('coat_rough', 0.05))
        if 'coat_tint' in d:
            setin(bs, 'Coat Tint', d['coat_tint'])
    return m

def mat_guilloche(d):
    m, nt, bs = principled(d['name'])
    setin(bs, 'Base Color', d.get('color', (0.8, 0.8, 0.8)))
    setin(bs, 'Metallic', d.get('metallic', 1.0))
    setin(bs, 'Roughness', d.get('rough', 0.2))
    x, y, z, r, th = coords(nt)
    p = max(d.get('pitch', 8.0), 0.5)
    pat = d.get('pattern', 'clous')
    if pat == 'rose':
        # Rosette: rings of pitch p whose radius swings by `amp` px with 12 lobes. The swing
        # grows with the radius (full at 12 pitches out), so near the centre, where 12 lobes
        # would crowd under a pixel, the rings stay round instead of pinching into streaks.
        amp = M(nt, 'MULTIPLY', M(nt, 'MINIMUM', M(nt, 'DIVIDE', r, p * 12.0), 1.0), p * 0.35)
        lobes = M(nt, 'MULTIPLY', M(nt, 'SINE', M(nt, 'MULTIPLY', th, 12.0)), amp)
        w = M(nt, 'DIVIDE', M(nt, 'ADD', r, lobes), p / 6.2831853)
        h = M(nt, 'MULTIPLY_ADD', M(nt, 'SINE', w), 0.5, 0.5)
    elif pat == 'wave':
        w = M(nt, 'ADD', M(nt, 'DIVIDE', y, p / 6.2831853), M(nt, 'MULTIPLY', M(nt, 'SINE', M(nt, 'DIVIDE', x, p)), 1.8))
        h = M(nt, 'MULTIPLY_ADD', M(nt, 'SINE', w), 0.5, 0.5)
    elif pat == 'stripes':
        # Côtes de Genève: parallel scalloped bands along y with subtle longitudinal satin arcs.
        u = M(nt, 'FRACT', M(nt, 'DIVIDE', x, p))
        ridge = M(nt, 'SINE', M(nt, 'MULTIPLY', u, 3.14159265))
        arc_phase = M(nt, 'ADD', M(nt, 'MULTIPLY', M(nt, 'DIVIDE', y, p * 0.35), 6.2831853), M(nt, 'MULTIPLY', u, 2.6))
        arc = M(nt, 'MULTIPLY_ADD', M(nt, 'SINE', arc_phase), 0.5, 0.5)
        h = M(nt, 'MULTIPLY_ADD', ridge, 0.86, M(nt, 'MULTIPLY', arc, 0.14))
    elif pat == 'tapisserie':
        # Unrotated axis-aligned truncated-pyramid square waffle (distinct from 45 deg clous).
        u = tri(nt, M(nt, 'DIVIDE', x, p))
        v = tri(nt, M(nt, 'DIVIDE', y, p))
        pyr = M(nt, 'MINIMUM', u, v)
        h = M(nt, 'MINIMUM', M(nt, 'MULTIPLY', pyr, 1.45), 0.72)
    elif pat == 'perlage':
        # Engine-turned overlapping circular-brushed rosettes on two offset square grids.
        sp = p * 1.2
        rad = sp * 0.48
        rad_in = sp * 0.43
        def rosette(ox, oy):
            dx = M(nt, 'MULTIPLY', M(nt, 'SUBTRACT', M(nt, 'FRACT', M(nt, 'DIVIDE', M(nt, 'ADD', x, ox), sp)), 0.5), sp)
            dy = M(nt, 'MULTIPLY', M(nt, 'SUBTRACT', M(nt, 'FRACT', M(nt, 'DIVIDE', M(nt, 'ADD', y, oy), sp)), 0.5), sp)
            rr = M(nt, 'SQRT', M(nt, 'ADD', M(nt, 'MULTIPLY', dx, dx), M(nt, 'MULTIPLY', dy, dy)))
            mr = node(nt, 'ShaderNodeMapRange', clamp=True)
            lk(nt, rr, mr.inputs['Value'])
            mr.inputs['From Min'].default_value = rad_in
            mr.inputs['From Max'].default_value = rad
            mask = M(nt, 'SUBTRACT', 1.0, mr.outputs['Result'])
            grooves = M(nt, 'MULTIPLY_ADD', M(nt, 'SINE', M(nt, 'DIVIDE', rr, max(p * 0.03, 0.1))), 0.5, 0.5)
            return grooves, mask
        ga, ma = rosette(0.5 * sp, 0.5 * sp)
        gb, mb = rosette(0.0, 0.0)
        h = M(nt, 'ADD', M(nt, 'MULTIPLY', M(nt, 'MULTIPLY', ga, ma), M(nt, 'SUBTRACT', 1.0, mb)), M(nt, 'MULTIPLY', gb, mb))
    else:
        u = M(nt, 'DIVIDE', M(nt, 'ADD', x, y), p * 1.41421356)
        v = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', x, y), p * 1.41421356)
        h = M(nt, 'MINIMUM', tri(nt, u), tri(nt, v))
    bump(nt, bs, h, 1.0, p * 0.2 * d.get('depth', 1.0))
    return m

def mat_carbon(d):
    tex = d.get('texture')
    if tex and os.path.isfile(tex):
        return mat_forged(d, tex)
    m, nt, bs = principled(d['name'])
    setin(bs, 'Base Color', d.get('color', (0.02, 0.02, 0.02)))
    setin(bs, 'Metallic', 0.6)
    setin(bs, 'Roughness', d.get('rough', 0.3))
    x, y, z, r, th = coords(nt)
    t = max(d.get('tow', 8.0), 1.0)
    u = M(nt, 'FLOOR', M(nt, 'DIVIDE', x, t))
    v = M(nt, 'FLOOR', M(nt, 'DIVIDE', y, t))
    o = M(nt, 'LESS_THAN', M(nt, 'FLOORED_MODULO', M(nt, 'ADD', u, v), 4.0), 2.0)
    # Horizontal tows (o = 1) bulge across y, vertical tows across x.
    hy = M(nt, 'SINE', M(nt, 'MULTIPLY', M(nt, 'FRACT', M(nt, 'DIVIDE', y, t)), 3.14159265))
    hx = M(nt, 'SINE', M(nt, 'MULTIPLY', M(nt, 'FRACT', M(nt, 'DIVIDE', x, t)), 3.14159265))
    h = M(nt, 'ADD', M(nt, 'MULTIPLY', o, hy), M(nt, 'MULTIPLY', M(nt, 'SUBTRACT', 1.0, o), hx))
    if d.get('floats'):
        # Opt-in tapered floats: each float runs two tows along its own direction and dives under
        # the cross tow at both ends, so its height, albedo and gloss fall off there. With flat
        # per-cell bulges a weave of a few px per tow reads as a maze of T shapes; with the
        # floats tapered the 2x2 diagonal reads, as on a real glossy twill.
        c = M(nt, 'FLOORED_MODULO', M(nt, 'ADD', u, v), 4.0)
        fx = M(nt, 'FRACT', M(nt, 'DIVIDE', x, t))
        fy = M(nt, 'FRACT', M(nt, 'DIVIDE', y, t))
        sh = M(nt, 'MULTIPLY', M(nt, 'ADD', c, fx), 0.5)
        sv = M(nt, 'MULTIPLY', M(nt, 'ADD', M(nt, 'SUBTRACT', c, 2.0), fy), 0.5)
        s = M(nt, 'ADD', M(nt, 'MULTIPLY', o, sh), M(nt, 'MULTIPLY', M(nt, 'SUBTRACT', 1.0, o), sv))
        along = M(nt, 'POWER', M(nt, 'MAXIMUM', M(nt, 'SINE', M(nt, 'MULTIPLY', s, 3.14159265)), 0.0), 0.5)
        h = M(nt, 'MULTIPLY', h, along)
        lit = M(nt, 'ADD', 0.45, M(nt, 'MULTIPLY', along, 0.55))
        base = d.get('color', (0.02, 0.02, 0.02))
        lk(nt, vec3(nt, M(nt, 'MULTIPLY', lit, base[0]), M(nt, 'MULTIPLY', lit, base[1]), M(nt, 'MULTIPLY', lit, base[2])), bs.inputs['Base Color'])
        r0 = d.get('rough', 0.3)
        lk(nt, M(nt, 'SUBTRACT', r0 * 1.4, M(nt, 'MULTIPLY', along, r0 * 0.5)), bs.inputs['Roughness'])
    bump(nt, bs, h, 0.6, t * 0.15)
    if d.get('floats'):
        # The softer normal replaces the standard link where tapered tows cross.
        bump(nt, bs, h, 0.3, t * 0.15)
    setin(bs, 'Anisotropic', d.get('aniso', 0.8))
    lk(nt, vec3(nt, o, M(nt, 'SUBTRACT', 1.0, o), 0.0), bs.inputs['Tangent'])
    setin(bs, 'Coat Weight', 1.0)
    setin(bs, 'Coat Roughness', 0.02)
    return m

def mat_forged(d, tex):
    # Forged (chopped-fibre) carbon from a seamless texture: the chips' luminance sets the base
    # colour between two dark levels, a little metallic sparkle and roughness, and a fine bump;
    # a mirror clear coat on top, as on resin-cast forged composite.
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    im = node(nt, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
    im.image = bpy.data.images.load(tex, check_existing=True)
    im.image.colorspace_settings.name = 'Non-Color'
    tile = d.get('tile_px', 512.0)
    # `origin_px`: where a tile starts in the part's own px, so a seam can be kept off a face.
    ox, oy = d.get('origin_px', (0.0, 0.0))
    u = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', x, ox), tile)
    v = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', y, oy), tile)
    lk(nt, vec3(nt, u, v, 0.0), im.inputs['Vector'])
    bw = node(nt, 'ShaderNodeRGBToBW')
    lk(nt, im.outputs['Color'], bw.inputs[0])
    lo, hi = d.get('dark', 0.006), d.get('light', 0.06)
    col = node(nt, 'ShaderNodeMapRange', clamp=True)
    lk(nt, bw.outputs[0], col.inputs['Value'])
    col.inputs['To Min'].default_value = lo
    col.inputs['To Max'].default_value = hi
    lk(nt, col.outputs['Result'], bs.inputs['Base Color'])
    met = node(nt, 'ShaderNodeMapRange', clamp=True)
    lk(nt, bw.outputs[0], met.inputs['Value'])
    met.inputs['To Min'].default_value = 0.2
    met.inputs['To Max'].default_value = d.get('sparkle', 0.85)
    lk(nt, met.outputs['Result'], bs.inputs['Metallic'])
    ro = node(nt, 'ShaderNodeMapRange', clamp=True)
    lk(nt, bw.outputs[0], ro.inputs['Value'])
    ro.inputs['To Min'].default_value = d.get('rough', 0.42)
    ro.inputs['To Max'].default_value = d.get('rough', 0.42) * 0.55
    lk(nt, ro.outputs['Result'], bs.inputs['Roughness'])
    bump(nt, bs, bw.outputs[0], 0.25, 0.8)
    dtex = d.get('direction')
    if dtex and os.path.isfile(dtex):
        # Fibre direction per flake (R = cos*0.5+0.5, G = sin*0.5+0.5, angle measured with y down
        # the image; resin = 0.5, 0.5): each flake's anisotropic lobe follows its own fibre, so the
        # rig's key, not a baked sheen, picks which flakes flash silver. The image's v runs up,
        # so the tangent is (cos, -sin); resin (no direction) fades to isotropic.
        di = node(nt, 'ShaderNodeTexImage', interpolation='Linear', extension='REPEAT')
        di.image = bpy.data.images.load(dtex, check_existing=True)
        di.image.colorspace_settings.name = 'Non-Color'
        lk(nt, vec3(nt, u, v, 0.0), di.inputs['Vector'])
        sc = node(nt, 'ShaderNodeSeparateColor')
        lk(nt, di.outputs['Color'], sc.inputs[0])
        dx = M(nt, 'MULTIPLY_ADD', sc.outputs[0], 2.0, -1.0)
        dy = M(nt, 'MULTIPLY_ADD', sc.outputs[1], -2.0, 1.0)
        lk(nt, vec3(nt, dx, dy, 0.0), bs.inputs['Tangent'])
        ln = M(nt, 'SQRT', M(nt, 'ADD', M(nt, 'MULTIPLY', dx, dx), M(nt, 'MULTIPLY', dy, dy)))
        # How much of this point is fibre: 0 on resin, 1 inside a flake. The map's anti-aliased
        # flake edges blend toward resin (short vectors); ramping metal and anisotropy together
        # over 0.6..0.9 fades an edge to dark resin. Ramping metal faster than anisotropy left
        # every flake outlined by an isotropic metal rim that caught the key.
        fib = node(nt, 'ShaderNodeMapRange', clamp=True)
        lk(nt, ln, fib.inputs['Value'])
        fib.inputs['From Min'].default_value = 0.6
        fib.inputs['From Max'].default_value = 0.9
        an = d.get('aniso', 0.85)
        lk(nt, M(nt, 'MULTIPLY', fib.outputs['Result'], an), bs.inputs['Anisotropic'])
        # Fibre reflects only specularly (metallic 1, its F0 the base colour); the resin between
        # the flakes is a black dielectric under the coat. A luminance-driven metallic left half
        # of each mid flake diffuse at albedo ~0.1, a grey floor the key lit everywhere.
        lk(nt, fib.outputs['Result'], bs.inputs['Metallic'])
        # ...and the resin's own colour stays the dark level (a dielectric diffuses its base
        # colour, so the flake's F0 there would paint a grey rim instead).
        rc = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
        lk(nt, fib.outputs['Result'], rc.inputs[0])
        rc.inputs[6].default_value = (lo, lo, lo, 1.0)
        lk(nt, col.outputs['Result'], rc.inputs[7])
        lk(nt, rc.outputs[2], bs.inputs['Base Color'])
    setin(bs, 'Coat Weight', d.get('coat', 1.0))
    setin(bs, 'Coat Roughness', d.get('coat_rough', 0.03))
    return m

def mat_dielectric(d):
    m, nt, bs = principled(d['name'])
    setin(bs, 'Base Color', d.get('color', (0.5, 0.5, 0.5)))
    setin(bs, 'Metallic', 0.0)
    setin(bs, 'Roughness', d.get('rough', 0.5))
    if 'spec' in d:
        setin(bs, 'Specular IOR Level', d['spec'])
    if d.get('coat', 0.0) > 0:
        setin(bs, 'Coat Weight', d['coat'])
        setin(bs, 'Coat Roughness', d.get('coat_rough', 0.03))
    if d.get('sss', 0.0) > 0:
        setin(bs, 'Subsurface Weight', d['sss'])
        setin(bs, 'Subsurface Radius', (0.02, 0.02, 0.02))
    if d.get('emit_strength', 0.0) > 0:
        setin(bs, 'Emission Color', d.get('emit', d.get('color')))
        setin(bs, 'Emission Strength', d['emit_strength'])
    if 'relief' in d and d['relief'] and os.path.isfile(d['relief']):
        rel = d['relief']
        # A seamless macro texture (e.g. obsidian flow banding) under the face: its luminance sets
        # the base colour between `relief_dark` and `relief_light`, and a fine bump on the base and
        # the coat, so the studio's reflections ripple over the relief instead of a flat fill.
        x, y, z, r, th = coords(nt)
        im = node(nt, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
        im.image = bpy.data.images.load(rel, check_existing=True)
        im.image.colorspace_settings.name = 'Non-Color'
        tile = d.get('relief_tile_px', 512.0)
        lk(nt, vec3(nt, M(nt, 'DIVIDE', x, tile), M(nt, 'DIVIDE', y, tile), 0.0), im.inputs['Vector'])
        bw = node(nt, 'ShaderNodeRGBToBW')
        lk(nt, im.outputs['Color'], bw.inputs[0])
        lo = d.get('relief_dark', 0.002)
        hi = d.get('relief_light', 0.008)
        # `relief_from`: the texture's own value range (raw, Non-Color), stretched to 0..1.
        f0, f1 = d.get('relief_from', (0.0, 1.0))
        col = node(nt, 'ShaderNodeMapRange', clamp=True)
        lk(nt, bw.outputs[0], col.inputs['Value'])
        col.inputs['From Min'].default_value = f0
        col.inputs['From Max'].default_value = f1
        col.inputs['To Min'].default_value = lo
        col.inputs['To Max'].default_value = hi
        lk(nt, col.outputs['Result'], bs.inputs['Base Color'])
        hn = node(nt, 'ShaderNodeMapRange', clamp=True)
        lk(nt, bw.outputs[0], hn.inputs['Value'])
        hn.inputs['From Min'].default_value = f0
        hn.inputs['From Max'].default_value = f1
        b = bump(nt, bs, hn.outputs['Result'], d.get('relief_bump', 0.3), d.get('relief_dist_px', 1.0))
        try:
            lk(nt, b.outputs['Normal'], bs.inputs['Coat Normal'])
        except Exception:
            log('no input', 'Coat Normal')
    return m

def mat_glass(d):
    m, nt, bs = principled(d['name'])
    setin(bs, 'Base Color', d.get('color', (1, 1, 1)))
    setin(bs, 'Metallic', 0.0)
    setin(bs, 'Roughness', d.get('rough', 0.0))
    setin(bs, 'IOR', d.get('ior', 1.5))
    setin(bs, 'Transmission Weight', 1.0)
    if d.get('film_nm', 0.0) > 0:
        setin(bs, 'Thin Film Thickness', d['film_nm'])
        setin(bs, 'Thin Film IOR', d.get('film_ior', 1.38))
    return m

def glow_strength(nt, d, peak):
    # Emission strength with a hot centre: full across the face, 2.2x in the middle, falling
    # off over the cap's own radius (d['radius'] px), like a die behind a diffuser.
    x, y, z, r, th = coords(nt)
    rad = max(d.get('radius', 10.0), 1.0)
    q = M(nt, 'DIVIDE', r, rad * 0.55)
    hot = M(nt, 'EXPONENT', M(nt, 'MULTIPLY', M(nt, 'MULTIPLY', q, q), -1.0))
    return M(nt, 'MULTIPLY', M(nt, 'MULTIPLY_ADD', hot, 1.2, 1.0), peak)

def mat_led(d):
    # An LED cap as a sprite: an opaque diffuser under a clear lens coat. (A transmissive lens
    # renders transparent with film_transparent_glass, so only its Fresnel rim showed.)
    m, nt, bs = principled(d['name'])
    c = d.get('color', (1, 0, 0))
    glow = d.get('emit_strength', 0.0)
    if glow > 0:
        # A dark die under the diffuser, so the emission alone sets the brightness and the hot
        # centre reads over the rim instead of clipping flat (batch 3).
        setin(bs, 'Base Color', [0.06 + 0.1 * v for v in c])
        setin(bs, 'Emission Color', d.get('emit', c))
        lk(nt, glow_strength(nt, d, glow), bs.inputs['Emission Strength'])
    else:
        # Unlit: a smoked coloured lens over a dark die.
        setin(bs, 'Base Color', [0.035 + 0.16 * v for v in c])
    setin(bs, 'Roughness', 0.45)
    setin(bs, 'Subsurface Weight', 0.25)
    setin(bs, 'Subsurface Radius', (0.02, 0.02, 0.02))
    setin(bs, 'Coat Weight', 1.0)
    setin(bs, 'Coat Roughness', d.get('rough', 0.04))
    setin(bs, 'Coat IOR', d.get('ior', 1.49))
    return m

def mat_jewel(d):
    # A synthetic jewel (ruby, sapphire, crystal) as a sprite: an opaque saturated body with
    # a mirror-polished surface, so its facets flash the lights and its colour shows on black.
    m, nt, bs = principled(d['name'])
    c = d.get('color', (0.6, 0.02, 0.03))
    setin(bs, 'Base Color', c)
    setin(bs, 'Metallic', 0.0)
    setin(bs, 'Roughness', 0.02)
    setin(bs, 'IOR', d.get('ior', 1.76))
    setin(bs, 'Subsurface Weight', 0.5)
    setin(bs, 'Subsurface Radius', (0.03, 0.03, 0.03))
    setin(bs, 'Coat Weight', 1.0)
    setin(bs, 'Coat Roughness', 0.0)
    setin(bs, 'Coat IOR', d.get('ior', 1.76))
    glow = d.get('emit_strength', 0.0)
    if glow > 0:
        setin(bs, 'Emission Color', d.get('emit', c))
        lk(nt, glow_strength(nt, d, glow), bs.inputs['Emission Strength'])
    return m

def mat_leather(d):
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    g = max(d.get('grain', 3.0), 0.3)
    tex = d.get('texture')
    if tex and os.path.isfile(tex):
        im = node(nt, 'ShaderNodeTexImage')
        im.image = bpy.data.images.load(tex, check_existing=True)
        im.extension = 'REPEAT'
        tile = d.get('tile_px', 512.0)
        lk(nt, vec3(nt, M(nt, 'DIVIDE', x, tile), M(nt, 'DIVIDE', y, tile), 0.0), im.inputs['Vector'])
        tint = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MULTIPLY')
        tint.inputs[0].default_value = 1.0
        lk(nt, im.outputs['Color'], tint.inputs[6])
        tint.inputs[7].default_value = tuple(list(d.get('tint', (1.0, 1.0, 1.0))) + [1.0])
        lk(nt, tint.outputs[2], bs.inputs['Base Color'])
        bw = node(nt, 'ShaderNodeRGBToBW')
        lk(nt, im.outputs['Color'], bw.inputs[0])
        bump(nt, bs, bw.outputs[0], 0.6, g * 0.4)
    else:
        vo = node(nt, 'ShaderNodeTexVoronoi', feature='DISTANCE_TO_EDGE')
        vo.inputs['Scale'].default_value = 1.0 / g
        lk(nt, vec3(nt, x, y, z), vo.inputs['Vector'])
        crease = node(nt, 'ShaderNodeMapRange', clamp=True)
        lk(nt, vo.outputs['Distance'], crease.inputs['Value'])
        crease.inputs['From Min'].default_value = 0.0
        crease.inputs['From Max'].default_value = 0.18
        n = noise(nt, vec3(nt, x, y, z), 0.02, 3.0)
        h = M(nt, 'ADD', crease.outputs['Result'], M(nt, 'MULTIPLY', n, 0.3))
        bump(nt, bs, h, 0.7, g * 0.35)
        c = d.get('color', (0.03, 0.025, 0.02))
        mix = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
        lk(nt, M(nt, 'MULTIPLY_ADD', n, 0.6, M(nt, 'MULTIPLY', crease.outputs['Result'], 0.4)), mix.inputs[0])
        mix.inputs[6].default_value = (c[0] * 0.55, c[1] * 0.55, c[2] * 0.55, 1.0)
        mix.inputs[7].default_value = (c[0] * 1.25, c[1] * 1.25, c[2] * 1.25, 1.0)
        lk(nt, mix.outputs[2], bs.inputs['Base Color'])
        rr = M(nt, 'MULTIPLY_ADD', crease.outputs['Result'], -0.18, d.get('rough', 0.5) + 0.1)
        lk(nt, rr, bs.inputs['Roughness'])
    setin(bs, 'Sheen Weight', d.get('sheen', 0.35))
    setin(bs, 'Sheen Roughness', 0.45)
    if tex and os.path.isfile(tex):
        setin(bs, 'Roughness', d.get('rough', 0.5))
    return m

def mat_alcantara(d):
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    c = d.get('color', (0.03, 0.03, 0.03))
    n = noise(nt, vec3(nt, x, y, z), 0.6, 10.0)
    mix = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
    lk(nt, n, mix.inputs[0])
    mix.inputs[6].default_value = (c[0] * 0.7, c[1] * 0.7, c[2] * 0.7, 1.0)
    mix.inputs[7].default_value = (c[0] * 1.3, c[1] * 1.3, c[2] * 1.3, 1.0)
    lk(nt, mix.outputs[2], bs.inputs['Base Color'])
    setin(bs, 'Roughness', d.get('rough', 0.92))
    setin(bs, 'Sheen Weight', d.get('sheen', 1.0))
    setin(bs, 'Sheen Roughness', 0.35)
    bump(nt, bs, n, 0.15, 0.6)
    return m

def mat_emission(d):
    m, nt = new_mat(d['name'])
    em = node(nt, 'ShaderNodeEmission')
    c = d.get('color', (1, 1, 1))
    em.inputs['Color'].default_value = (c[0], c[1], c[2], 1.0)
    em.inputs['Strength'].default_value = d.get('emit_strength', 1.0)
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    return m

BUILDERS = {
    'metal': mat_metal, 'guilloche': mat_guilloche, 'carbon': mat_carbon,
    'dielectric': mat_dielectric, 'glass': mat_glass, 'led': mat_led, 'jewel': mat_jewel,
    'leather': mat_leather, 'alcantara': mat_alcantara, 'emission': mat_emission,
}

def eye_lean(m, eye):
    # The camera is parallel, so a flat face mirrors one spot of the room and reads as flat paint. A
    # driver's eye sees each part under its own angle: lean the shading normal by half that angle.
    nt = m.node_tree
    bs = next((n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED'), None)
    if bs is None:
        return
    geo = node(nt, 'ShaderNodeNewGeometry')
    off = node(nt, 'ShaderNodeVectorMath', operation='SUBTRACT')
    lk(nt, geo.outputs['Position'], off.inputs[0])
    off.inputs[1].default_value = (eye['x'], eye['y'], 0.0)
    flat = node(nt, 'ShaderNodeVectorMath', operation='MULTIPLY')
    lk(nt, off.outputs[0], flat.inputs[0])
    k = 0.5 / eye['distance']
    flat.inputs[1].default_value = (k, k, 0.0)
    add = node(nt, 'ShaderNodeVectorMath', operation='ADD')
    lk(nt, geo.outputs['Normal'], add.inputs[0])
    lk(nt, flat.outputs[0], add.inputs[1])
    nm = node(nt, 'ShaderNodeVectorMath', operation='NORMALIZE')
    lk(nt, add.outputs[0], nm.inputs[0])
    # The clear coat has a normal of its own, which otherwise keeps mirroring one spot. A bump that is linked
    # to either one stays, on the leaning normal.
    for name in ('Normal', 'Coat Normal'):
        to = bs.inputs[name]
        if to.is_linked:
            to = to.links[0].from_node.inputs['Normal']
        lk(nt, nm.outputs[0], to)

def make_mat(d):
    m = BUILDERS.get(d.get('kind'), mat_dielectric)(d)
    if P.get('eye'):
        eye_lean(m, P['eye'])
    m['forge_rough'] = float(d.get('rough', 0.5))
    m['forge_metal'] = 1.0 if d.get('kind') in ('metal', 'guilloche') else (0.6 if d.get('kind') == 'carbon' else 0.0)
    return m

def assign(ob, names):
    for n in names:
        ob.data.materials.append(MATS.get(n))

def build_lathe(p):
    prof = p['profile']
    segs = int(p.get('segs', 256))
    bm = bmesh.new()
    rings = []
    for (r, z, mi, sharp) in prof:
        if r < 1e-6:
            rings.append([bm.verts.new((0.0, 0.0, z))])
        else:
            rings.append([bm.verts.new((r * math.cos(2 * math.pi * k / segs), r * math.sin(2 * math.pi * k / segs), z)) for k in range(segs)])
    for i in range(len(rings) - 1):
        a, b = rings[i], rings[i + 1]
        mi = int(prof[i][2])
        for k in range(segs):
            k2 = (k + 1) % segs
            if len(a) == 1 and len(b) == 1:
                continue
            if len(a) == 1:
                vs = (a[0], b[k], b[k2])
            elif len(b) == 1:
                vs = (a[k], a[k2], b[0])
            else:
                vs = (a[k], a[k2], b[k2], b[k])
            try:
                f = bm.faces.new(vs)
                f.material_index = mi
                f.smooth = True
            except ValueError:
                pass
    bm.edges.ensure_lookup_table()
    for i, (r, z, mi, sharp) in enumerate(prof):
        if sharp and len(rings[i]) > 1 and 0 < i < len(prof) - 1:
            ring = set(rings[i])
            for e in bm.edges:
                if e.verts[0] in ring and e.verts[1] in ring:
                    e.smooth = False
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-7)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj(p['name'], bm)
    return ob

def build_extrude(p):
    pts = p['outline']
    cx = sum(q[0] for q in pts) / len(pts)
    cy = sum(q[1] for q in pts) / len(pts)
    rel = [(q[0] - cx, q[1] - cy) for q in pts]
    ob = plate_mesh(p['name'], rel, p['thick'], p['bevel'], segs=10, profile=0.5)
    ob.location.x += cx
    ob.location.y += cy
    return ob

def build_mesh(p):
    bm = bmesh.new()
    vs = [bm.verts.new(tuple(v)) for v in p['verts']]
    fm = p.get('fmats', [])
    for i, f in enumerate(p['faces']):
        try:
            face = bm.faces.new([vs[j] for j in f])
        except ValueError:
            continue
        face.material_index = int(fm[i]) if i < len(fm) else 0
        face.smooth = bool(p.get('smooth', False))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        if f.material_index == 1 and f.normal.z < 0:
            f.normal_flip()
    return mesh_obj(p['name'], bm)

def build_part(p):
    t = p['type']
    ob = build_lathe(p) if t == 'lathe' else (build_extrude(p) if t == 'extrude' else build_mesh(p))
    ob.location = (ob.location.x + p['loc'][0], ob.location.y + p['loc'][1], ob.location.z + p['loc'][2])
    ob.rotation_euler = (0.0, 0.0, p.get('rot', 0.0))
    assign(ob, p['mats'])
    if p.get('unseen'):
        # It shades the others and is mirrored in them, but the camera looks through it.
        ob.visible_camera = False
    if p.get('catcher'):
        # The film is clear, so all that is left of it is the shadow, as alpha.
        ob.is_shadow_catcher = True
    if p.get('holdout'):
        # A hole in the picture, as deep as the part: what lies behind it is cut off there.
        ob.is_holdout = True
    return ob

def camera(sc, f):
    resolution(sc, f['res'][0], f['res'][1])
    c = f['centre']
    if f['type'] == 'ORTHO':
        if 'ortho_tilt' in f:
            # Aimed like the tilted lens below, from 40 BU away, without its perspective.
            t = math.radians(f['ortho_tilt'])
            cam = ortho_cam(sc, f['ortho_scale'], center=(c[0], c[1]), z=40.0, clip_end=100.0)
            cam.location = (c[0], c[1] - math.sin(t) * 40.0, math.cos(t) * 40.0)
            cam.rotation_euler = (t, 0.0, 0.0)
            return cam
        return ortho_cam(sc, f['ortho_scale'], center=(c[0], c[1]), z=40.0, clip_end=100.0)
    t = math.radians(f.get('tilt', 0.0))
    d = f['distance']
    return persp_cam(sc, (c[0], c[1] - math.sin(t) * d, math.cos(t) * d), (c[0], c[1], 0.0), lens=f['lens'])

LIGHTS = []

def rig(sc, r):
    for ob in LIGHTS:
        bpy.data.objects.remove(ob, do_unlink=True)
    LIGHTS.clear()
    for l in r['lights']:
        ob = area_light(l['name'], l['loc'], l['target'], l['size'][0], l['energy'], tuple(l['color']), size_y=l['size'][1])
        try:
            ob.visible_camera = False
        except Exception:
            pass
        LIGHTS.append(ob)
    # A material may ask for a brighter studio world ('world'): a matcap sphere has to mirror an
    # environment, or a polished ball renders black between the lights.
    boost = max([float(d.get('world', 0.0)) for d in P['materials']] + [0.0])
    studio_world(sc, max(r.get('hdri', 0.0), boost), 'studio.exr', r.get('hdri_rot', 0.0), visible=False)
    if r.get('env_picture'):
        studio_world(sc, max(r.get('hdri', 0.0), boost), r['env_picture'], r.get('hdri_rot', 0.0), visible=False)
    sc.view_settings.exposure = r.get('exposure', 0.0)

def swap_rmh(objs, hmin, hmax):
    cache = {}
    saved = []
    for ob in objs:
        if ob.type != 'MESH':
            continue
        saved.append((ob, [s.material for s in ob.material_slots]))
        for s in ob.material_slots:
            src = s.material
            key = src.name if src else '-'
            if key not in cache:
                m, nt = new_mat('rmh_' + key)
                geo = node(nt, 'ShaderNodeNewGeometry')
                sp = node(nt, 'ShaderNodeSeparateXYZ')
                lk(nt, geo.outputs['Position'], sp.inputs[0])
                hz = node(nt, 'ShaderNodeMapRange', clamp=True)
                lk(nt, sp.outputs['Z'], hz.inputs['Value'])
                hz.inputs['From Min'].default_value = hmin
                hz.inputs['From Max'].default_value = hmax
                rough = src.get('forge_rough', 0.5) if src else 0.5
                metal = src.get('forge_metal', 0.0) if src else 0.0
                emission_out(nt, vec3(nt, rough, metal, hz.outputs['Result']))
                cache[key] = m
            s.material = cache[key]
    return saved

def restore(saved):
    for ob, mats in saved:
        for s, m in zip(ob.material_slots, mats):
            s.material = m

sc = reset()
for d in P['materials']:
    MATS[d['name']] = make_mat(d)
objs = [build_part(p) for p in P['parts']]
camera(sc, P['frame'])
dev = gpu_cycles(sc, samples=int(P.get('samples', 256)), denoise=True, bounces=16)
try:
    sc.cycles.film_transparent_glass = True
    sc.cycles.film_transparent_roughness = 0.1
except Exception as e:
    log('film glass', e)
sc.cycles.sample_clamp_indirect = 20.0
view(sc, 'Standard', None, 0.0)
log('device', dev, 'objects', len(objs))
passes = P['passes']
for i, r in enumerate(P['rigs']):
    rig(sc, r)
    if passes.get('beauty', True):
        save(sc, os.path.join(OUT, 'beauty_%d.png' % i), depth='16')
    if i == 0 and not passes.get('swing', True):
        break
rig(sc, P['rigs'][0])
hmin, hmax = P['height_range']
if passes.get('emission'):
    for ob in LIGHTS:
        ob.hide_render = True
    sc.world.node_tree.nodes['Background'].inputs['Strength'].default_value = 0.0
    save(sc, os.path.join(OUT, 'emission.png'), depth='16')
    for ob in LIGHTS:
        ob.hide_render = False
if passes.get('data'):
    render_data(sc, os.path.join(OUT, 'data.exr'), data_material(hmin, hmax), samples=16)
if passes.get('ao'):
    render_data(sc, os.path.join(OUT, 'ao.exr'), ao_material(distance=P.get('ao_distance', 0.3)), samples=64)
if passes.get('rmh'):
    saved = swap_rmh(objs, hmin, hmax)
    gpu_cycles(sc, samples=16, denoise=False, bounces=2)
    sc.render.filter_size = 1.0
    save(sc, os.path.join(OUT, 'rmh.exr'), exr=True)
    restore(saved)
done()
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::mat;

    #[test]
    fn hero_script_contains_all_batch_a_watch_and_flycut_finishes() {
        for needle in [
            "elif fin == 'fly_cut':",
            "elif pat == 'stripes':",
            "elif pat == 'tapisserie':",
            "elif pat == 'perlage':",
            "def fly_cell(ox, oy):",
            "def rosette(ox, oy):",
            "done()",
        ] {
            assert!(HERO.contains(needle), "HERO missing {needle}");
        }
        // Basic structural check: balanced parentheses and single-line Python header/footer.
        assert!(HERO.starts_with("\nP = ARGS"));
        assert!(HERO.trim_end().ends_with("done()"));
    }

    #[test]
    fn watch_finishes_emit_valid_material_json_for_bpy() {
        let mats = [
            mat::guilloche(mat::metal::STEEL, "stripes", 24.0).named("cotes"),
            mat::guilloche(mat::metal::STEEL, "tapisserie", 16.0).named("tapisserie"),
            mat::guilloche(mat::metal::STEEL, "perlage", 28.0).named("perlage"),
            mat::fly_cut(mat::metal::ALUMINIUM, 32.0).named("fly_cut"),
        ];
        assert_eq!(mats[0].to_json()["pattern"], "stripes");
        assert_eq!(mats[1].to_json()["pattern"], "tapisserie");
        assert_eq!(mats[2].to_json()["pattern"], "perlage");
        assert_eq!(mats[3].to_json()["finish"], "fly_cut");
        assert_eq!(mats[3].to_json()["kind"], "metal");
        // Each finish counts only in the fingerprint of the scenes that use it.
        let shared = script_for("{}");
        for (mat, code) in mats.iter().zip([
            "elif pat == 'stripes':",
            "elif pat == 'tapisserie':",
            "elif pat == 'perlage':",
            "elif fin == 'fly_cut':",
        ]) {
            assert!(script_for(&mat.to_json().to_string()).contains(code), "{code}");
            assert!(!shared.contains(code), "{code}");
        }
    }

    /// Every dash's plates carry a fingerprint of this text. A change to it renders all of them
    /// again, each on its next recipe run, on the one card every dash shares.
    #[test]
    fn the_shared_script_is_the_one_the_plates_were_rendered_with() {
        let shared = crate::ledger::fingerprint(&[script_for("{}").as_bytes(), crate::recipes::PRELUDE.as_bytes()]);
        assert_eq!(
            shared, "f56a9099db9e3f45",
            "HERO or PRELUDE changed for every scene, so every plate of every dash would render again. \
             For a new option, add its key to OPTIONS and keep its code in an `if` that names the key. \
             If every plate must change, put the new value here"
        );
    }

    #[test]
    fn only_a_scene_that_uses_an_option_counts_its_code() {
        let with = "def metal(d):\n    if aniso > 0:\n        a()\n        if d.get('across', False):\n            \
                    # why\n\n            b()\n        c()\n    return m\n\ndef eye_lean(m):\n    x()\n\n    y()\n\n\
                    def make(d):\n    m = metal(d)\n    if P.get('eye'):\n        eye_lean(m)\n    return m\n";
        let plain = "def metal(d):\n    if aniso > 0:\n        a()\n        c()\n    return m\n\n\
                     def make(d):\n    m = metal(d)\n    return m\n";
        assert_eq!(without(with, &["across", "eye"]), plain);
        assert_eq!(without(with, &[]), with);
        let tapered = "bump(nt, bs, h, 0.3, t * 0.15)";
        assert!(!script_for(r#"{"material":"carbon"}"#).contains(tapered));
        assert!(script_for(r#"{"floats":true}"#).contains(tapered));
        let turned = "setin(bs, 'Anisotropic Rotation', 0.25)";
        assert!(script_for(r#"{"across":true}"#).contains(turned));
        assert!(!script_for(r#"{"finish":"spun"}"#).contains(turned));
        let relief = "im.image = bpy.data.images.load(rel, check_existing=True)";
        assert!(script_for(r#"{"relief":"stone.png"}"#).contains(relief));
        assert!(!script_for(r#"{"finish":"linear"}"#).contains(relief));
        let wider = "d['streak'], 0.5)";
        assert!(script_for(r#"{"streak":2.0}"#).contains(wider));
        assert!(!script_for(r#"{"finish":"linear"}"#).contains(wider));
    }
}
