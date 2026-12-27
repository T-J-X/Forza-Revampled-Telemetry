//! ChronoEventHorizon's bespoke assets (`assets/clusters/chrono_event_horizon/`), set
//! `chrono_event_horizon`.
//!
//! Step 1 of the dash's asset order (ComfyUI first, Blender last): the accretion disk's raw
//! material grain. The pre-build texture `accretion_shear_filaments` was rejected at 1:1
//! (`RESEARCH.md` §11.5 `KPR8`: faceted painterly patches, a hatched lattice, green and pink tints,
//! and filaments that curl and run vertically), so this recipe makes new candidates with a
//! prompt that asks for long horizontal lanes only. The dash wraps the chosen grain polar onto
//! the disk, shears it by Keplerian Ω ∝ r^(−3/2) and tints it; the black hole's optics stay the
//! dash's maths, so nothing here draws the figure.
//!
//! The candidates are masters only (no runtime file yet): they go to the dash's masters folder
//! (`D:\FH6\dashes\chrono_event_horizon\masters\comfyui\` when the FH6 drive is connected) with a
//! 1024 px preview each, for the 1:1 vet before one is picked and downsized by the build thread.
//!
//! `cargo run --release -p asset-forge -- --masters chrono_event_horizon build --set
//! chrono_event_horizon` (hold the local GPU lock). Each texture is cached by its fingerprint, so
//! a rebuild with nothing changed uses no GPU.
//!
//! Both grain candidates were rejected at 1:1 (`RESEARCH.md` §12.7), so the disk grain is
//! procedural. Step 2, Blender: the lit-disk reference plate ([`LIT_DISK`]), the look the dash's
//! own drawing is checked against. `--only lit_disk` runs this step alone (no ComfyUI), and
//! `--only disk_grain` the grain step alone.
use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::texture::{self, Recipe};
use crate::img::{self, Img};
use serde_json::json;
use std::path::{Path, PathBuf};

/// This dash's folder name inside the masters store.
const MASTERS_SUB: &str = "chrono_event_horizon";

/// Size of each candidate master (px).
const GRAIN_SIZE: usize = 4096;

/// Shared positive prompt: material only, horizontal lanes, greyscale, no figure.
const GRAIN_PROMPT: &str = "long exposure macro photograph of fine parallel luminous gas streaks \
    all running horizontally from left to right, thin sheared plasma lanes of varied length and \
    brightness, some faint and some bright, monochrome greyscale on pure black, flat orthographic \
    view filling the whole frame, even light, seamless tileable texture";

/// Shared negative prompt: everything the rejected pre-build texture showed, and any figure.
const GRAIN_NEGATIVE: &str = "vortex, spiral, swirl, curl, whorl, vertical lines, diagonal lines, \
    galaxy, stars, planet, black hole, ring, circle, sphere, shard, crystal, glass, hatching, grid, \
    lattice, painterly, brush strokes, facets, colour, green, pink, purple, orange, tint";

/// The candidates: one prompt, two seeds, so the 1:1 vet has a choice.
const GRAIN: [Recipe; 2] = [
    Recipe {
        name: "chrono_event_horizon_disk_grain_a",
        prompt: GRAIN_PROMPT,
        negative: GRAIN_NEGATIVE,
        seed: 190_101,
    },
    Recipe {
        name: "chrono_event_horizon_disk_grain_b",
        prompt: GRAIN_PROMPT,
        negative: GRAIN_NEGATIVE,
        seed: 190_102,
    },
];

/// Seed of the lit-disk plate (Cycles sampling only; the grain is a deterministic noise field).
const PLATE_SEED: u64 = 190_201;

/// r_s in px at mass scale m = 1 (`RESEARCH.md` §4: the 230 px shadow at m = 1).
const RS_PX: f64 = 44.26;

/// The hole's centre in the cockpit frame, 4K px (`RESEARCH.md` §12 #4: 20 px below the anchor).
const HOLE_CENTRE_Y: f64 = 1855.0;

/// Disk inclination from face-on (`RESEARCH.md` §12 #1).
const INCLINATION_DEG: f64 = 84.0;

/// The disk's outer radius at m = 1, r_s: its right primary image sits 500 px out (§11.4 item 2).
const R_OUT_RS: f64 = 10.81;

/// Beaming exponent, MODEL: (g ÷ g_app)^p is 60% on the receding side at the ISCO (§4).
const DOPPLER_P: f64 = 0.512;

/// Photon ring width outside b_c, r_s (about 0.7 px at m = 1, 2 px in the 3x hero frame).
const PHOTON_RING_WIDTH_RS: f64 = 0.016;

/// One frame of the lit-disk plate.
struct Frame {
    /// File stem (after `chrono_event_horizon_`).
    name: &'static str,
    /// Image size (px).
    size: (u32, u32),
    /// How far the figure's centre sits below the image centre (px): the ortho camera's offset.
    center_y: f64,
    /// Pixels per r_s.
    px_per_rs: f64,
    /// `lit` (the disk at its lit intensity) or `rest` (the board's unlit 0.10 to 0.16).
    mode: &'static str,
    /// Disk mesh steps: radial, azimuthal.
    mesh: (u32, u32),
}

/// The plate: a 3x hero close-up for the material at 1:1, and the cockpit frame at m = 1, lit
/// and at rest, with the figure where the board puts it (centre at 4K y 1855).
const FRAMES: [Frame; 3] = [
    Frame {
        name: "lit_disk_hero_3x",
        size: (3840, 2160),
        center_y: 120.0,
        px_per_rs: RS_PX * 3.0,
        mode: "lit",
        mesh: (320, 2880),
    },
    Frame {
        name: "lit_disk_cockpit_1x",
        size: (3840, 2160),
        center_y: HOLE_CENTRE_Y - 1080.0,
        px_per_rs: RS_PX,
        mode: "lit",
        mesh: (160, 1440),
    },
    Frame {
        name: "rest_disk_cockpit_1x",
        size: (3840, 2160),
        center_y: HOLE_CENTRE_Y - 1080.0,
        px_per_rs: RS_PX,
        mode: "rest",
        mesh: (160, 1440),
    },
];

/// The lit-disk reference plate (the Blender step of the dash's asset order). Cycles renders the
/// disk as emissive meshes whose vertices sit where the exact Schwarzschild solver puts the
/// disk's primary and secondary images (the sweep integral of `RESEARCH.md` §4, inverted per
/// radius along the monotone direct-then-turning path; it reproduces §4's table to four
/// figures), over the black shadow (b_c) and the photon ring. The grain is noise stretched
/// along the orbit and sheared by Keplerian Ω ∝ r^(−3/2) (§12.7); the brightness is
/// Page-Thorne flux times intensity-only beaming ((g ÷ g_app)^p, MODEL); the colour runs deep
/// primary, primary, white by intensity only, so no Doppler hue. A reference plate only: the
/// dash draws its own figure. Writes `<name>_raw.png` (RGBA, no bloom) and `<name>.png` (on
/// black, with the compositor's bloom) per frame.
pub const LIT_DISK: &str = r##"
import numpy as np

# ---- Schwarzschild image geometry (lengths in r_s; u = 1/r; (du/dphi)^2 = 1/b^2 - u^2 (1 - u)) ----
BC = 1.5 * math.sqrt(3.0)          # shadow edge b_c = 2.598076
GX, GW = np.polynomial.legendre.leggauss(64)

def turning_u0(b):
    # smallest positive root of u^2 (1 - u) = 1/b^2 on [0, 2/3] (b > b_c)
    t = 1.0 / (b * b)
    lo = np.zeros_like(b); hi = np.full_like(b, 2.0 / 3.0)
    for _ in range(64):
        mid = 0.5 * (lo + hi)
        below = mid * mid * (1.0 - mid) < t
        lo = np.where(below, mid, lo); hi = np.where(below, hi, mid)
    return 0.5 * (lo + hi)

def gl(a, c, f):
    # Gauss-Legendre of f over [a, c] (arrays broadcast over the leading axis)
    x = 0.5 * (c - a)[..., None] * GX + 0.5 * (c + a)[..., None]
    return 0.5 * (c - a) * (f(x) * GW).sum(-1)

def int_to(b, u1, u0):
    # integral 0..u1 of du / sqrt(f) with the turning point u0 (u1 <= u0), via u = u0 (1 - t^2);
    # f = (u0 - u) g with g below, so the endpoint singularity cancels
    t1 = np.sqrt(np.clip(1.0 - u1 / u0, 0.0, 1.0))
    def f(t):
        u = u0[..., None] * (1.0 - t * t)
        g = u0[..., None] + u - u0[..., None] ** 2 - u0[..., None] * u - u * u
        return 2.0 * np.sqrt(u0[..., None]) / np.sqrt(np.maximum(g, 1e-300))
    return gl(t1, np.ones_like(t1), f)

def int_plain(b, u1):
    def f(u):
        return 1.0 / np.sqrt(np.maximum(1.0 / (b[..., None] ** 2) - u * u + u ** 3, 1e-300))
    return gl(np.zeros_like(u1), u1, f)

def sweep_path(r, n_direct=260, n_turn=520):
    # (b, sweep) along the monotone path: the direct branch b 0 -> b_max, then the turning branch
    # b_max -> b_c (the photon first dips to its periastron). The sweep runs 0 -> infinity.
    u1 = 1.0 / r
    bmax = r / math.sqrt(1.0 - 1.0 / r)
    bd = bmax * np.sin(0.5 * math.pi * np.linspace(1e-4, 1.0, n_direct))
    sd = np.empty_like(bd)
    hi = bd > BC * (1.0 + 1e-9)
    u0 = turning_u0(np.maximum(bd, BC * 1.000001))
    sd[hi] = int_to(bd[hi], np.full(hi.sum(), u1), np.maximum(u0[hi], u1))
    sd[~hi] = int_plain(bd[~hi], np.full((~hi).sum(), u1))
    tt = np.linspace(0.0, 1.0, n_turn)[1:]
    bt = BC + (bmax - BC) * 10.0 ** (-7.0 * tt)
    u0t = turning_u0(bt)
    full = int_to(bt, u0t, u0t)
    st = 2.0 * full - int_to(bt, np.full_like(bt, u1), u0t)
    return np.concatenate([bd, bt]), np.concatenate([sd, st])

def images(r, psi, which):
    # impact parameter of the primary (which = 0, sweep psi) or secondary (sweep 2 pi - psi) image
    b_path, s_path = sweep_path(r)
    s = psi if which == 0 else 2.0 * math.pi - psi
    return np.interp(s, s_path, b_path)

# ---- the disk ----
INC = math.radians(float(ARGS['inclination_deg']))
SIN_I, COS_I = math.sin(INC), math.cos(INC)
P = float(ARGS['doppler_p'])
SHEAR_T = float(ARGS['shear_t'])
R_OUT = float(ARGS['r_out'])
LIT_FLOOR = float(ARGS['lit_floor'])
FLUX_GAMMA = float(ARGS['flux_gamma'])
HOT_GAIN = float(ARGS['hot_gain'])
APPROACH_WHITE = float(ARGS['approach_white'])
REST_GAIN = float(ARGS['rest_gain'])

def page_thorne(r):
    # Page-Thorne flux for a Schwarzschild thin disk (arXiv:2210.02164 eq. 35), r* = r / M = 2 r
    rs = 2.0 * r
    s3, s6 = math.sqrt(3.0), math.sqrt(6.0)
    if rs <= 6.0 + 1e-9:
        return 0.0
    lg = math.log(((s6 - s3) * (math.sqrt(rs) + s3)) / ((s6 + s3) * (math.sqrt(rs) - s3)))
    return (math.sqrt(rs) - s6 + 0.5 * s3 * lg) / ((rs - 3.0) * rs ** 2.5)

F_PEAK = page_thorne(4.776)

def omega(r):
    return math.sqrt(0.5 / r ** 3)

G_APP_ISCO = math.sqrt(0.5) / (1.0 - omega(3.0) * 3.466 * SIN_I)

def doppler(r, x_rs):
    # redshift factor g of a Keplerian orbit; the left (x < 0) approaches (counter-clockwise orbit)
    return math.sqrt(1.0 - 1.5 / r) / (1.0 + omega(r) * x_rs * SIN_I)

def disk_mesh(name, r0, r1, nr, nphi, which, scale, z, mode, dim):
    rr = np.linspace(r0, r1, nr)
    ph = np.linspace(0.0, 2.0 * math.pi, nphi + 1)
    co = np.empty((nr, nphi + 1, 3)); rp = np.empty((nr, nphi + 1, 2))
    light = np.empty((nr, nphi + 1)); white = np.empty((nr, nphi + 1))
    for i, r in enumerate(rr):
        psi = np.arccos(np.clip(-np.sin(ph) * SIN_I, -1.0, 1.0))
        b = images(r, psi, which)
        dx, dy = np.cos(ph), np.sin(ph) * COS_I
        n = np.hypot(dx, dy)
        sgn = 1.0 if which == 0 else -1.0
        x, y = sgn * b * dx / n, sgn * b * dy / n
        co[i, :, 0], co[i, :, 1], co[i, :, 2] = x * scale, y * scale, z
        rp[i, :, 0] = r
        rp[i, :, 1] = ph - omega(r) * SHEAR_T
        f = max(page_thorne(r) / F_PEAK, 0.0)
        if which == 0:
            edge = min(1.0, max(0.0, (R_OUT - r) / 0.9))
        else:
            edge = min(1.0, max(0.0, (r - r0) / 0.5), max(0.0, (r1 - r) / 0.9))
        base = LIT_FLOOR + (1.0 - LIT_FLOOR) * f ** FLUX_GAMMA
        hot = min(1.0, max(0.0, 4.0 - r))
        for j in range(nphi + 1):
            g = doppler(r, x[j])
            beam = (g / G_APP_ISCO) ** P
            appr = min(1.0, max(0.0, (g - 1.0) / (G_APP_ISCO - 1.0)))
            if mode == 'lit':
                light[i, j] = base * (1.0 + HOT_GAIN * hot) * beam * edge * dim
                white[i, j] = min(1.0, 0.85 * hot + APPROACH_WHITE * appr)
            else:
                light[i, j] = (0.10 + 0.06 * f ** 0.6) * beam * edge * dim * REST_GAIN
                white[i, j] = 0.0
    me = bpy.data.meshes.new(name)
    nv = nr * (nphi + 1)
    me.vertices.add(nv)
    me.vertices.foreach_set('co', co.reshape(-1))
    idx = np.arange(nv).reshape(nr, nphi + 1)
    q = np.stack([idx[:-1, :-1], idx[:-1, 1:], idx[1:, 1:], idx[1:, :-1]], -1).reshape(-1)
    nf = q.size // 4
    me.loops.add(q.size); me.loops.foreach_set('vertex_index', q)
    me.polygons.add(nf)
    me.polygons.foreach_set('loop_start', np.arange(nf) * 4)
    me.polygons.foreach_set('loop_total', np.full(nf, 4))
    a = me.attributes.new('rp', 'FLOAT2', 'POINT'); a.data.foreach_set('vector', rp.reshape(-1))
    a = me.attributes.new('light', 'FLOAT', 'POINT'); a.data.foreach_set('value', light.reshape(-1))
    a = me.attributes.new('white', 'FLOAT', 'POINT'); a.data.foreach_set('value', white.reshape(-1))
    me.update(calc_edges=True); me.validate()
    ob = bpy.data.objects.new(name, me); link(ob)
    return ob

def ring_mesh(name, r_in, r_out, n, scale, z, strength_l, strength_r):
    bm = bmesh.new()
    vin, vout = [], []
    for k in range(n):
        a = 2.0 * math.pi * k / n
        vin.append(bm.verts.new((r_in * scale * math.cos(a), r_in * scale * math.sin(a), z)))
        vout.append(bm.verts.new((r_out * scale * math.cos(a), r_out * scale * math.sin(a), z)))
    for k in range(n):
        bm.faces.new((vin[k], vin[(k + 1) % n], vout[(k + 1) % n], vout[k]))
    ob = mesh_obj(name, bm)
    me = ob.data
    lv = [strength_r + (strength_l - strength_r) * 0.5 * (1.0 - v.co.x / max(1e-6, math.hypot(v.co.x, v.co.y))) for v in me.vertices]
    a = me.attributes.new('light', 'FLOAT', 'POINT'); a.data.foreach_set('value', lv)
    a = me.attributes.new('white', 'FLOAT', 'POINT'); a.data.foreach_set('value', [0.6] * len(lv))
    a = me.attributes.new('rp', 'FLOAT2', 'POINT'); a.data.foreach_set('vector', [0.0] * (2 * len(lv)))
    return ob

def disk_material(grain=True):
    m, nt = new_mat('disk_grain' if grain else 'disk_flat')
    at = node(nt, 'ShaderNodeAttribute', attribute_type='GEOMETRY', attribute_name='rp')
    al = node(nt, 'ShaderNodeAttribute', attribute_type='GEOMETRY', attribute_name='light')
    aw = node(nt, 'ShaderNodeAttribute', attribute_type='GEOMETRY', attribute_name='white')
    sp = node(nt, 'ShaderNodeSeparateXYZ'); lk(nt, at.outputs['Vector'], sp.inputs[0])
    r, ph = sp.outputs['X'], sp.outputs['Y']
    cs, sn = math_node(nt, 'COSINE', ph), math_node(nt, 'SINE', ph)
    def octave(a_r, b_phi, detail, rough, lo, hi, gamma, seed_off):
        # noise on (r a_r, b_phi cos phi, b_phi sin phi): seamless round the orbit, long along it
        c = node(nt, 'ShaderNodeCombineXYZ')
        lk(nt, math_node(nt, 'MULTIPLY', r, vb=a_r), c.inputs[0])
        cy = math_node(nt, 'MULTIPLY_ADD', cs, vb=b_phi)
        cy.node.inputs[2].default_value = seed_off
        lk(nt, cy, c.inputs[1])
        lk(nt, math_node(nt, 'MULTIPLY', sn, vb=b_phi), c.inputs[2])
        nz = node(nt, 'ShaderNodeTexNoise', noise_dimensions='3D')
        nz.inputs['Scale'].default_value = 1.0
        nz.inputs['Detail'].default_value = detail
        nz.inputs['Roughness'].default_value = rough
        nz.inputs['Lacunarity'].default_value = 2.3
        nz.inputs['Distortion'].default_value = 0.0
        lk(nt, c.outputs[0], nz.inputs['Vector'])
        mr = node(nt, 'ShaderNodeMapRange', clamp=True)
        lk(nt, nz.outputs['Fac'], mr.inputs['Value'])
        mr.inputs['From Min'].default_value = lo; mr.inputs['From Max'].default_value = hi
        return math_node(nt, 'POWER', mr.outputs['Result'], vb=gamma)
    if grain:
        G = ARGS['grain']
        lanes = octave(G['lane_r'], G['lane_phi'], 10.0, 0.62, G['lane_lo'], G['lane_hi'], G['lane_gamma'], 3.0)
        fine = octave(G['fine_r'], G['fine_phi'], 6.0, 0.55, 0.45, 0.80, 2.4, 17.0)
        brk = octave(G['break_r'], G['break_phi'], 4.0, 0.5, G['break_lo'], G['break_hi'], 1.0, 41.0)
        g1 = math_node(nt, 'MULTIPLY_ADD', fine, vb=G['fine_w'])
        g1.node.inputs[2].default_value = 0.0
        g2 = math_node(nt, 'ADD', lanes, g1)
        gb = math_node(nt, 'MULTIPLY_ADD', brk, vb=1.0 - G['break_floor'])
        gb.node.inputs[2].default_value = G['break_floor']
        grain_v = math_node(nt, 'MULTIPLY', g2, gb)
        val = math_node(nt, 'MULTIPLY_ADD', grain_v, vb=G['gain'])
        val.node.inputs[2].default_value = G['body']
    else:
        val = math_node(nt, 'ADD', va=1.0, vb=0.0)
    lc = math_node(nt, 'MINIMUM', math_node(nt, 'MULTIPLY', al.outputs['Fac'], vb=float(ARGS['white_gain'])), vb=1.0)
    wcl = math_node(nt, 'MINIMUM', math_node(nt, 'MULTIPLY', aw.outputs['Fac'], lc), vb=1.0)
    # Where the light goes white (the inner edge, the approaching tip) the lanes melt into a smooth
    # emissive core: the grain's contrast fades toward one level (Lead · Design stage 4 (a)).
    if grain:
        fade = math_node(nt, 'MINIMUM', math_node(nt, 'MULTIPLY', wcl, vb=float(ARGS['core_fade'])), vb=1.0)
        keep = math_node(nt, 'SUBTRACT', va=1.0, b=fade)
        val = math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', val, keep),
                        math_node(nt, 'MULTIPLY', fade, vb=float(ARGS['core_level'])))
    lum = math_node(nt, 'MULTIPLY', val, al.outputs['Fac'])
    # Intensity-only ramp: deep primary at low light, the primary, then white where hot. The hue
    # never moves (no Doppler red or blue); only lightness and saturation follow the intensity.
    pc, dc = ARGS['primary_linear'], ARGS['deep_linear']
    lowf = math_node(nt, 'MINIMUM', math_node(nt, 'MULTIPLY', lum, vb=float(ARGS['deep_span'])), vb=1.0)
    mix0 = node(nt, 'ShaderNodeMix', data_type='RGBA')
    lk(nt, lowf, mix0.inputs['Factor'])
    mix0.inputs['A'].default_value = (dc[0], dc[1], dc[2], 1.0)
    mix0.inputs['B'].default_value = (pc[0], pc[1], pc[2], 1.0)
    mix = node(nt, 'ShaderNodeMix', data_type='RGBA')
    lk(nt, wcl, mix.inputs['Factor'])
    lk(nt, mix0.outputs['Result'], mix.inputs['A'])
    mix.inputs['B'].default_value = (1.0, 1.0, 1.0, 1.0)
    em = node(nt, 'ShaderNodeEmission')
    lk(nt, mix.outputs['Result'], em.inputs['Color'])
    boost = math_node(nt, 'MULTIPLY_ADD', wcl, vb=float(ARGS['white_boost']))
    boost.node.inputs[2].default_value = 1.0
    lk(nt, math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', lum, vb=float(ARGS['exposure'])), boost), em.inputs['Strength'])
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    return m

def black_material():
    m, nt = new_mat('shadow')
    em = node(nt, 'ShaderNodeEmission'); em.inputs['Strength'].default_value = 0.0
    em.inputs['Color'].default_value = (0, 0, 0, 1)
    out = node(nt, 'ShaderNodeOutputMaterial'); lk(nt, em.outputs[0], out.inputs['Surface'])
    return m

def bloom(sc, threshold, strength, size):
    # Blender 5 compositor: a node group set as the scene's compositing group
    try:
        ng = bpy.data.node_groups.new('forge_comp', 'CompositorNodeTree')
        ng.interface.new_socket('Image', in_out='OUTPUT', socket_type='NodeSocketColor')
        rl = ng.nodes.new('CompositorNodeRLayers')
        gn = ng.nodes.new('CompositorNodeGlare')
        gn.inputs['Type'].default_value = 'Bloom'
        gn.inputs['Quality'].default_value = 'High'
        gn.inputs['Threshold'].default_value = threshold
        gn.inputs['Strength'].default_value = strength
        gn.inputs['Size'].default_value = size
        go = ng.nodes.new('NodeGroupOutput')
        ng.links.new(rl.outputs['Image'], gn.inputs['Image'])
        ng.links.new(gn.outputs['Image'], go.inputs[0])
        sc.compositing_node_group = ng
        return True
    except Exception as e:
        log('bloom unavailable', e)
        return False

# ---- one scene per frame ----
for fr in ARGS['frames']:
    sc = reset()
    gpu_cycles(sc, samples=int(ARGS.get('samples', 32)), denoise=False, bounces=1)
    if ARGS.get('cpu'):
        sc.cycles.device = 'CPU'
    sc.render.filter_size = 1.0
    view(sc, 'Standard')
    w, h = fr['size']
    resolution(sc, w, h)
    ortho_cam(sc, float(w), center=(0.0, float(fr['center_y'])), z=50.0)
    s = float(fr['px_per_rs'])
    mode = fr['mode']
    nr, nphi = fr['mesh']
    dm = disk_material(grain=True)
    sh = ring_mesh('shadow', 0.0, BC, 256, s, 0.0, 0.0, 0.0); sh.data.materials.append(black_material())
    pr = ring_mesh('photon_ring', BC + 0.004, BC + float(fr['ring_w']), 1024, s, 0.05,
                   fr['ring'][0], fr['ring'][1])
    pr.data.materials.append(disk_material(grain=False))
    sec = disk_mesh('secondary', 3.0, 6.0, max(24, nr // 3), nphi, 1, s, 0.1, mode, 0.55)
    sec.data.materials.append(dm)
    pri = disk_mesh('primary', 3.0, R_OUT, nr, nphi, 0, s, 0.2, mode, 1.0)
    pri.data.materials.append(dm)
    sc.render.film_transparent = True
    sc.render.use_compositing = False
    save(sc, os.path.join(OUT, fr['name'] + '_raw.png'), depth='16', mode='RGBA')
    if fr.get('bloom'):
        sc.render.film_transparent = False
        if bloom(sc, *fr['bloom']):
            sc.render.use_compositing = True
            save(sc, os.path.join(OUT, fr['name'] + '.png'), depth='16', mode='RGB')
done()
"##;

/// Builds the disk-grain candidates and copies them, with previews, to the masters folder.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let scratch = ctx.paths.scratch.join(MASTERS_SUB);
    let tex_dir = scratch.join("textures");
    let preview_dir = scratch.join("previews");
    for d in [&tex_dir, &preview_dir] {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let masters = crate::lane::masters_dir(MASTERS_SUB).ok().map(|d| d.join("comfyui"));
    if let Some(d) = &masters {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    for r in &GRAIN {
        if ctx.only.as_deref().is_some_and(|o| !r.name.contains(o)) {
            continue;
        }
        println!("  texture {} (seed {})", r.name, r.seed);
        let path = texture::make_texture(&ctx.paths, r, GRAIN_SIZE, &tex_dir)?;
        let im = img::load(&path)?.to_channels(3);
        println!(
            "    {} {}x{}, tile seam score {:.4}",
            path.display(),
            im.w,
            im.h,
            img::tile_seam_score(&im)
        );
        let preview = write_preview(&im, &path, &preview_dir)?;
        if let Some(d) = &masters {
            for src in [&path, &preview] {
                let dst = d.join(file_name(src));
                std::fs::copy(src, &dst).map_err(|e| io_err(&dst, e))?;
                println!("    master {}", dst.display());
            }
        }
    }
    if ctx
        .only
        .as_deref()
        .is_none_or(|o| "lit_disk".contains(o) || o.contains("lit_disk"))
    {
        lit_disk(ctx, &scratch)?;
    }
    Ok(())
}

/// Renders the lit-disk reference plate's frames with Blender; with `--masters
/// chrono_event_horizon` they are copied to `masters\chrono_event_horizon_lit_disk\`.
fn lit_disk(ctx: &Ctx, scratch: &Path) -> Result<()> {
    let out = scratch.join("lit_disk");
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    let frames: Vec<serde_json::Value> = FRAMES
        .iter()
        .map(|f| {
            json!({
                "name": format!("chrono_event_horizon_{}", f.name),
                "size": [f.size.0, f.size.1],
                "center_y": f.center_y,
                "px_per_rs": f.px_per_rs,
                "mode": f.mode,
                "mesh": [f.mesh.0, f.mesh.1],
                "ring_w": PHOTON_RING_WIDTH_RS,
                // Photon ring light, approaching (left) and receding side; at rest it stays under
                // the 0.20 static luminance cap like the rest of the unlit disk.
                "ring": if f.mode == "rest" { [0.10, 0.04] } else { [0.5, 0.2] },
                // Lit frames get a softer bloom round the white-hot core (Lead · Design stage 4
                // (a)); the rest frame stays under the 0.20 cap, so its bloom never triggers.
                "bloom": if f.mode == "rest" { [0.8, 0.6, 0.45] } else { [0.8, 0.7, 0.45] },
            })
        })
        .collect();
    let params = json!({
        "out": out.to_string_lossy(),
        "seed": PLATE_SEED,
        "samples": 64,
        "inclination_deg": INCLINATION_DEG,
        "doppler_p": DOPPLER_P,
        "shear_t": 25.0,
        "r_out": R_OUT_RS,
        // #00F5D4 (the Sci-Fi primary) in linear light; the deep end of the ramp is the same hue.
        "primary_linear": [0.0, 0.913, 0.658],
        "deep_linear": [0.0, 0.16, 0.12],
        "deep_span": 1.6,
        "exposure": 2.2,
        "white_gain": 2.0,
        "approach_white": 0.8,
        "white_boost": 2.5,
        // Where the light goes white the lanes fade to one smooth emissive level: full at
        // whiteness 1 / core_fade, so the inner ~1.5 r_s and the approaching tip read as a core.
        "core_fade": 1.4,
        "core_level": 0.28,
        "lit_floor": 0.30,
        "hot_gain": 0.9,
        "flux_gamma": 0.85,
        "rest_gain": 1.4,
        "grain": {
            "lane_r": 6.0, "lane_phi": 0.8, "lane_lo": 0.46, "lane_hi": 0.70, "lane_gamma": 2.4,
            "fine_r": 30.0, "fine_phi": 1.4, "fine_w": 0.9,
            "break_r": 1.6, "break_phi": 3.2, "break_lo": 0.33, "break_hi": 0.62, "break_floor": 0.05,
            "gain": 1.7, "body": 0.04,
        },
        "frames": frames,
    });
    println!("  blender lit_disk ({} frames)", FRAMES.len());
    blender::run(&ctx.paths, "chrono_event_horizon_lit_disk", LIT_DISK, &params)?;
    Ok(())
}

/// Writes a 1024 px preview of one master; returns its path.
fn write_preview(src: &Img, path: &Path, dir: &Path) -> Result<PathBuf> {
    let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
    let (w, h) = (
        ((src.w as f32 * scale).round() as usize).max(1),
        ((src.h as f32 * scale).round() as usize).max(1),
    );
    let small = src.resize(w, h, false);
    let stem = path
        .file_stem()
        .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string());
    let out = dir.join(format!("{stem}_preview.png"));
    img::save_png(&small, &out, false, true)?;
    Ok(out)
}

/// A path's file name.
fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_have_distinct_names_and_seeds() {
        assert_ne!(GRAIN[0].name, GRAIN[1].name);
        assert_ne!(GRAIN[0].seed, GRAIN[1].seed);
        for r in &GRAIN {
            assert!(r.name.starts_with("chrono_event_horizon_"));
        }
    }

    #[test]
    fn plate_frames_put_the_hole_where_the_board_does() {
        for f in FRAMES.iter().filter(|f| f.name.ends_with("cockpit_1x")) {
            // The ortho camera sits center_y above the figure: image y of the centre is 1855.
            assert!((f64::from(f.size.1) * 0.5 + f.center_y - HOLE_CENTRE_Y).abs() < 1e-9);
            assert!((f.px_per_rs - RS_PX).abs() < 1e-9);
        }
        // The 3x hero keeps the disk's tips (about 11.3 r_s out), the arch top (5.87 r_s above the
        // centre at m = 1) and the underside image (about 4.1 r_s below) inside the frame.
        let hero = &FRAMES[0];
        let (w, h) = (f64::from(hero.size.0), f64::from(hero.size.1));
        let centre_y = h * 0.5 + hero.center_y;
        assert!(11.3 * hero.px_per_rs < w * 0.5);
        assert!(centre_y - 5.87 * hero.px_per_rs > 0.0);
        assert!(centre_y + 4.1 * hero.px_per_rs < h);
    }

    #[test]
    fn lit_disk_script_ends_and_keeps_the_hue() {
        assert!(LIT_DISK.trim_end().ends_with("done()"));
        assert!(LIT_DISK.contains("leggauss"));
        // Intensity-only: the ramp mixes toward white, never toward a red or blue shift.
        assert!(!LIT_DISK.to_lowercase().contains("redshift_hue"));
        assert_eq!(FRAMES.iter().filter(|f| f.mode == "rest").count(), 1);
    }

    #[test]
    fn prompts_ask_for_horizontal_greyscale_and_reject_the_figure() {
        assert!(GRAIN_PROMPT.contains("horizontally"));
        assert!(GRAIN_PROMPT.contains("greyscale"));
        for word in ["vortex", "vertical lines", "black hole", "green", "pink", "hatching"] {
            assert!(GRAIN_NEGATIVE.contains(word), "{word}");
        }
    }
}
