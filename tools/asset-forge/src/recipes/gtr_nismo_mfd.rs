//! GtrNismoMfd bespoke assets (`assets/clusters/gtr_nismo_mfd/`), set `gtr_nismo_mfd`: the cluster's
//! hardware (boards R3 to R5), each Blender part a transparent PNG in three light keys.
//!
//! - `tach_ring_<light>.png`: the chrome rim of the tachometer, outer diameter 460 (Blender).
//! - `pod_ring_<light>.png`: the chrome rim of the round gear pod, outer diameter 236 (Blender).
//! - `mfm_bezel_<light>.png`: the dim brushed bezel of the recessed MFM, 380 x 360 (Blender).
//! - `face_carbon.png`: the tach face's 2x2 twill carbon print as a grey, seamless modulation that
//!   the dash multiplies by the face colour, drawn by this recipe: a twill is a regular weave, and
//!   SDXL (plates v2, seed 3302) drew diagonal knitted cord with no over-two-under-two blocks.
//!
//! Every Blender part is rendered to scene-linear float EXR, so no glint clips (plates v2 rendered
//! 16-bit PNGs two stops under and still clipped 1.4 % of the rim, which piled at the cap). In Rust
//! each part gets one exposure for its three keys together, so its opaque pixels' p95 sits at
//! `REST_P95`, and a logarithmic shoulder from `ROLL_KNEE` that carries the part's own brightest
//! pixel onto `ROLL_CAP` with slope 1 at the knee: the tips keep their order and spread over the
//! shoulder, and nothing piles at the top. The rims are static hardware on an OLED: Lead · Design's
//! R0 of board r5 (2026-12-16) allows baked glints a maximum of 0.35 through a knee, never a clamp,
//! with p95 at or under 0.20 and no pile at the cap. Board r5 measured R4's rims at 1.0, clipped.
//!
//! The dash draws the faces, the needle and every live part with the kit; each part has a
//! procedural fallback when its file is missing.
use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::json;
use std::fmt::Write as _;

const DIR: &str = "assets/clusters/gtr_nismo_mfd";
const SCALE: f32 = 2.0;
const MARGIN: f32 = 6.0;
const SAMPLES: u32 = 128;
const BLENDER_SEED: u32 = 3301;
/// Light keys: screen azimuth in degrees (y down). The dash blends them by lateral G.
const LIGHTS: [(&str, i32); 3] = [("l160", -160), ("l135", -135), ("l110", -110)];
/// The p95 of a part's opaque pixels (linear luminance, its three keys together) after its exposure.
const REST_P95: f32 = 0.18;
/// Highlight shoulder in linear luminance: below the knee nothing changes; above it the part's
/// luminance up to its brightest pixel maps onto knee..cap on a log curve.
const ROLL_KNEE: f32 = 0.20;
const ROLL_CAP: f32 = 0.34;
/// Width of the histogram bins the pile check compares at the top of the shoulder.
const PILE_BIN: f32 = 0.005;
/// The face tile: `FACE_TOWS` tows across `FACE_SIZE` px (a multiple of 4, so the 2x2 twill
/// repeats at the tile edge; every noise below is periodic on the tile too).
const FACE_SIZE: usize = 1024;
const FACE_TOWS: usize = 64;
const FACE_SEED: u32 = 3302;
/// Tow boundaries wander by up to this share of a tow (wavy fibres, uneven widths).
const FACE_JITTER: f32 = 0.09;
/// Low-frequency drape of the sheet (height in tile widths), so the sheen flows over the tile.
const FACE_DRAPE: f32 = 0.4;
/// The modulation the dash multiplies by the face colour: tow valleys at 0.45, tow crowns at 1.0.
const FACE_RANGE: (f32, f32) = (0.45, 1.0);

/// One part per call: `kind` is `tach`, `pod` or `mfm`.
pub const PART: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS['samples'], denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
KIND = ARGS['kind']
W, H = float(ARGS['w']), float(ARGS['h'])
MARGIN, S = float(ARGS['margin']), float(ARGS['scale'])

def principled(name, base, rough, metallic=0.0, aniso=0.0):
    m, NT = new_mat(name)
    out = node(NT, 'ShaderNodeOutputMaterial')
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Roughness'].default_value = rough
    b.inputs['Metallic'].default_value = metallic
    if aniso > 0.0:
        # fine brushing: stretched noise as a bump along X
        tc = node(NT, 'ShaderNodeTexCoord')
        mp = node(NT, 'ShaderNodeMapping')
        mp.inputs['Scale'].default_value = (0.04, 3.0, 1.0)
        nz = node(NT, 'ShaderNodeTexNoise')
        nz.inputs['Scale'].default_value = 6.0
        nz.inputs['Detail'].default_value = 4.0
        lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
        lk(NT, mp.outputs['Vector'], nz.inputs['Vector'])
        bp = node(NT, 'ShaderNodeBump')
        bp.inputs['Strength'].default_value = aniso
        bp.inputs['Distance'].default_value = 0.6
        lk(NT, nz.outputs['Fac'], bp.inputs['Height'])
        lk(NT, bp.outputs['Normal'], b.inputs['Normal'])
    lk(NT, b.outputs['BSDF'], out.inputs['Surface'])
    return m

def cut(target, cutter):
    mod = target.modifiers.new('cut', 'BOOLEAN')
    mod.operation = 'DIFFERENCE'
    mod.solver = 'EXACT'
    mod.object = cutter
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(target.evaluated_get(dg))
    target.modifiers.clear()
    target.data = me
    bpy.data.objects.remove(cutter, do_unlink=True)

span_x, span_y = W + 2.0 * MARGIN, H + 2.0 * MARGIN
resolution(sc, round(span_x * S), round(span_y * S))
ortho_cam(sc, span_x, z=900.0, clip_end=2000.0)

if KIND == 'mfm':
    MAT = principled('mfm_bezel', (0.20, 0.20, 0.21), 0.38, metallic=1.0, aniso=0.5)
    body = plate_mesh('body', outline('rrect', W, H, 24.0, segs=16), 18.0, 7.0, segs=8)
    body.data.materials.append(MAT)
    cut(body, plate_mesh('hole', outline('rrect', W - 24.0, H - 24.0, 14.0, segs=16), 60.0, 0.0))
else:
    RIM = float(ARGS['rim'])
    MAT = principled('chrome', (0.55, 0.55, 0.57), 0.22, metallic=1.0)
    body = plate_mesh('body', outline('ellipse', W, H, segs=48), 20.0, RIM * 0.45, segs=10)
    body.data.materials.append(MAT)
    cut(body, plate_mesh('hole', outline('ellipse', W - 2.0 * RIM, H - 2.0 * RIM, segs=48), 60.0, 0.0))
studio_world(sc, strength=0.9, visible=False)
key = None
for (name, az) in ARGS['lights']:
    if key is not None:
        bpy.data.objects.remove(key, do_unlink=True)
    a = math.radians(az)
    d = 1400.0
    loc = (math.cos(a) * d * 0.866, -math.sin(a) * d * 0.866, d * 0.5)
    key = area_light('key', loc, (0.0, 0.0, 0.0), 500.0, 1.1e7)
    save(sc, os.path.join(OUT, '%s_%s.exr' % (ARGS['stem'], name)), exr=True)
done()
"#;

/// Straight (un-premultiplied) scene-linear RGB of an EXR pixel and its alpha; Cycles writes
/// premultiplied colour over a transparent film.
fn straight_px(im: &Img, x: usize, y: usize) -> ([f32; 3], f32) {
    let a = im.get(x, y, 3);
    let k = if a > 1e-4 { 1.0 / a } else { 0.0 };
    ([0, 1, 2].map(|ch| (im.get(x, y, ch) * k).max(0.0)), a)
}

fn lum(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// One part's tone: an exposure `scale`, then a log shoulder from `knee` that maps `top` (the
/// part's brightest pixel after the scale) onto `cap` with slope 1 at the knee.
#[derive(Debug, Clone, Copy)]
struct Tone {
    scale: f32,
    knee: f32,
    cap: f32,
    top: f32,
    k: f32,
}

impl Tone {
    /// Fits the tone to a part's pixels: `opaque` are the luminances of its fully covered pixels
    /// (all keys), `peak` the brightest luminance of any covered pixel.
    fn fit(opaque: &mut [f32], peak: f32, rest_p95: f32, knee: f32, cap: f32) -> Tone {
        opaque.sort_by(f32::total_cmp);
        let p95 = opaque
            .get((opaque.len() as f32 * 0.95) as usize)
            .copied()
            .unwrap_or(0.0);
        let scale = if p95 > rest_p95 { rest_p95 / p95 } else { 1.0 };
        let top = peak * scale;
        let ratio = (top - knee) / (cap - knee);
        Tone {
            scale,
            knee,
            cap,
            top,
            k: if ratio > 1.0 { slope_one_k(ratio) } else { 0.0 },
        }
    }

    /// The output luminance of a pixel whose scene-linear luminance is `l`.
    fn map(&self, l: f32) -> f32 {
        let l = l * self.scale;
        if l <= self.knee || self.k <= 0.0 {
            return l;
        }
        let t = ((l - self.knee) / (self.top - self.knee)).clamp(0.0, 1.0);
        self.knee + (self.cap - self.knee) * (self.k * t).ln_1p() / self.k.ln_1p()
    }
}

/// The `k` for which `k / ln(1 + k)` equals `ratio` (above 1): the shoulder then leaves the knee
/// with slope 1. The left side grows with `k`, so a bisection in log space finds it.
fn slope_one_k(ratio: f32) -> f32 {
    let (mut lo, mut hi) = (1e-6f64, 1e15f64);
    let ratio = f64::from(ratio);
    for _ in 0..200 {
        let mid = (lo * hi).sqrt();
        if mid / mid.ln_1p() < ratio {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo * hi).sqrt() as f32
}

/// Applies `tone` to a straight-alpha linear EXR and returns the sRGB-encoded RGBA plate.
fn tone_plate(src: &Img, tone: &Tone) -> Img {
    Img::from_fn(src.w, src.h, 4, |x, y| {
        let (c, a) = straight_px(src, x, y);
        let l = lum(c);
        let k = if l > 0.0 { tone.map(l) / l } else { tone.scale };
        let e = c.map(|v| img::srgb_encode((v * k).min(1.0)));
        [e[0], e[1], e[2], a]
    })
}

/// The opaque pixels' output luminance: (p95, max, count in the top bin under the cap, count in
/// the bin below it). A pile shows as a top bin far fuller than the one below.
fn plate_stats(plate: &Img, cap: f32) -> (f32, f32, usize, usize) {
    let mut v: Vec<f32> = Vec::new();
    for y in 0..plate.h {
        for x in 0..plate.w {
            if plate.get(x, y, 3) > 0.98 {
                v.push(lum([0, 1, 2].map(|ch| img::srgb_decode(plate.get(x, y, ch)))));
            }
        }
    }
    v.sort_by(f32::total_cmp);
    let p95 = v.get((v.len() as f32 * 0.95) as usize).copied().unwrap_or(0.0);
    let max = v.last().copied().unwrap_or(0.0);
    let top = v.iter().filter(|&&l| l > cap - PILE_BIN).count();
    let below = v
        .iter()
        .filter(|&&l| l > cap - 2.0 * PILE_BIN && l <= cap - PILE_BIN)
        .count();
    (p95, max, top, below)
}

fn hash(mut v: u32) -> f32 {
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb_352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846c_a68b);
    v ^= v >> 16;
    (v >> 8) as f32 / 16_777_216.0
}

fn lattice(i: i64, j: i64, gx: i64, gy: i64, seed: u32) -> f32 {
    let (i, j) = (i.rem_euclid(gx) as u32, j.rem_euclid(gy) as u32);
    hash(i.wrapping_mul(73_856_093) ^ j.wrapping_mul(19_349_663) ^ seed)
}

/// Smooth 2-D value noise in 0..1 at (`x`, `y`) in lattice units, periodic every `gx` by `gy`.
fn noise2(x: f32, y: f32, gx: u32, gy: u32, seed: u32) -> f32 {
    let (xf, yf) = (x.floor(), y.floor());
    let (fx, fy) = (x - xf, y - yf);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (xf as i64, yf as i64);
    let (gx, gy) = (i64::from(gx.max(1)), i64::from(gy.max(1)));
    let a = lattice(i, j, gx, gy, seed);
    let b = lattice(i + 1, j, gx, gy, seed);
    let c = lattice(i, j + 1, gx, gy, seed);
    let d = lattice(i + 1, j + 1, gx, gy, seed);
    let top = a + (b - a) * sx;
    let bottom = c + (d - c) * sx;
    top + (bottom - top) * sy
}

/// Octaves of [`noise2`] on a `g` x `g` lattice over the tile at (`u`, `v`) in tile units,
/// centred on 0 (about -0.5..0.5).
fn fbm2(u: f32, v: f32, g: u32, seed: u32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut total) = (0.0, 1.0, 0.0);
    for o in 0..octaves {
        let gg = g << o;
        sum += amp * (noise2(u * gg as f32, v * gg as f32, gg, gg, seed.wrapping_add(o * 101)) - 0.5);
        total += amp;
        amp *= 0.5;
    }
    sum / total
}

/// A 5-tap binomial blur of an `n` x `n` field that wraps at the edges.
fn blur_wrap(f: &[f32], n: usize) -> Vec<f32> {
    const K: [f32; 5] = [1.0 / 16.0, 4.0 / 16.0, 6.0 / 16.0, 4.0 / 16.0, 1.0 / 16.0];
    let mut tmp = vec![0.0f32; n * n];
    let mut out = vec![0.0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            tmp[y * n + x] = (0..5).map(|k| K[k] * f[y * n + (x + n + k - 2) % n]).sum();
        }
    }
    for y in 0..n {
        for x in 0..n {
            out[y * n + x] = (0..5).map(|k| K[k] * tmp[((y + n + k - 2) % n) * n + x]).sum();
        }
    }
    out
}

fn norm3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / l, v[1] / l, v[2] / l]
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The face print: a 2x2 twill as a lit heightfield. The tow boundaries wander (`jitter`), so
/// fibres run wavy and widths vary; each top tow is crowned across its width and sinks where it
/// dives under the cross tow; the sheet drapes at low frequency (`drape`). The sheen is anisotropic,
/// from each tow's fibre tangent (Kajiya-Kay) times its surface normal, so the warp and the weft
/// catch the key differently and no stripe is baked in. Mapped to `range` (2nd to 98th
/// percentile). Asset check sent the flat-ribbon twill BACK on 2026-12-16 (it read as sticks:
/// flat rectangles, straight stripes, an exact 64 px stamp).
fn face_twill(n: usize, tows: usize, jitter: f32, drape: f32, range: (f32, f32)) -> Img {
    use std::f32::consts::PI;
    let cell = n as f32 / tows as f32;
    let nf = n as f32;
    let len = n * n;
    let (mut wob_u, mut wob_v) = (vec![0.0f32; len], vec![0.0f32; len]);
    let (mut height, mut crown_of, mut warp_of) = (vec![0.0f32; len], vec![0.0f32; len], vec![false; len]);
    for y in 0..n {
        for x in 0..n {
            let k = y * n + x;
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            wob_u[k] = 2.0 * jitter * fbm2(px / nf, py / nf, 16, FACE_SEED.wrapping_add(1), 2);
            wob_v[k] = 2.0 * jitter * fbm2(px / nf, py / nf, 16, FACE_SEED.wrapping_add(2), 2);
            let (u, v) = (px / cell + wob_u[k], py / cell + wob_v[k]);
            let (i, j) = (u.floor() as i64, v.floor() as i64);
            let (fu, fv) = (u - u.floor(), v - v.floor());
            let m = (i + j).rem_euclid(4);
            let warp = m < 2;
            let (across, s) = if warp {
                (fu, (m as f32 + fv) / 2.0)
            } else {
                (fv, ((m - 2) as f32 + fu) / 2.0)
            };
            let crown = (1.0 - (2.0 * across - 1.0).powi(2)).max(0.0).powf(0.35);
            let dive = (PI * s.clamp(0.0, 1.0)).sin().max(0.0).sqrt();
            height[k] = 2.2 * crown * (0.35 + 0.65 * dive);
            crown_of[k] = crown;
            warp_of[k] = warp;
        }
    }
    let mut h = blur_wrap(&height, n);
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((x as f32 + 0.5) / nf, (y as f32 + 0.5) / nf);
            h[y * n + x] += drape * nf / 2.0 * fbm2(u, v, 2, FACE_SEED.wrapping_add(7), 2);
        }
    }
    let light = norm3([-0.45, -0.25, 0.86]);
    let half = norm3([light[0], light[1], light[2] + 1.0]);
    let fine_n = (n as f32 / 1.6) as u32;
    let fine_l = (n as f32 / 40.0).round().max(1.0) as u32;
    let mut val = vec![0.0f32; len];
    for y in 0..n {
        for x in 0..n {
            let k = y * n + x;
            let (xl, xr, yu, yd) = (
                y * n + (x + n - 1) % n,
                y * n + (x + 1) % n,
                ((y + n - 1) % n) * n + x,
                ((y + 1) % n) * n + x,
            );
            let (gx, gy) = ((h[xr] - h[xl]) / 2.0, (h[yd] - h[yu]) / 2.0);
            let normal = norm3([-gx, -gy, 1.0]);
            let warp = warp_of[k];
            let (u, v) = ((x as f32 + 0.5) / nf, (y as f32 + 0.5) / nf);
            // fibre bundles: a tiny tangent jitter stretched along the fibre
            let fine = if warp {
                noise2(
                    u * fine_n as f32,
                    v * fine_l as f32,
                    fine_n,
                    fine_l,
                    FACE_SEED.wrapping_add(11),
                )
            } else {
                noise2(
                    u * fine_l as f32,
                    v * fine_n as f32,
                    fine_l,
                    fine_n,
                    FACE_SEED.wrapping_add(11),
                )
            } - 0.5;
            let mut t = if warp {
                [-(wob_u[yd] - wob_u[yu]) / 2.0 * cell + 0.08 * fine, 1.0, 0.0]
            } else {
                [1.0, -(wob_v[xr] - wob_v[xl]) / 2.0 * cell + 0.08 * fine, 0.0]
            };
            t[2] = t[0] * gx + t[1] * gy;
            let t = norm3(t);
            let th = dot3(t, half);
            let spec = (1.0 - th * th).max(0.0).sqrt().powi(6) * dot3(normal, half).max(0.0).powi(24);
            let diffuse = dot3(normal, light).max(0.0);
            let gap = (crown_of[k] * 4.0).min(1.0);
            val[k] = (0.12 * diffuse + spec) * (0.35 + 0.65 * gap);
        }
    }
    let mut sorted = val.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.02) as usize];
    let hi = sorted[(sorted.len() as f32 * 0.98) as usize];
    let spread = (hi - lo).max(1e-6);
    Img::from_fn(n, n, 3, |x, y| {
        let t = range.0 + (range.1 - range.0) * ((val[y * n + x] - lo) / spread).clamp(0.0, 1.0);
        [t, t, t, 0.0]
    })
}

/// Builds the set: the face print, then the Blender parts, then the folder ledger. `--only <text>`
/// builds just the files whose name contains it (`--only face_carbon` needs no GPU) and replaces
/// only their rows in the folder's `ASSETS.md`.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("gtr_nismo_mfd")?;
    let only = ctx.only.clone();
    let wants = |name: &str| only.as_deref().is_none_or(|o| name.contains(o));
    let mut rows = Vec::new();

    // The carbon face print.
    if wants("face_carbon.png") {
        let face = face_twill(FACE_SIZE, FACE_TOWS, FACE_JITTER, FACE_DRAPE, FACE_RANGE);
        let face_bytes = img::save_png(&face, &ctx.abs(&format!("{DIR}/face_carbon.png")), false, false)?;
        rows.push(format!(
        "| `face_carbon.png` | grey modulation, tileable | {s}x{s} | {} KB | asset-forge:gtr_nismo_mfd::face_twill 2x2 twill as a lit heightfield (crowned tows, boundary jitter {FACE_JITTER}, drape {FACE_DRAPE}, anisotropic fibre sheen), {FACE_TOWS} tows per tile, seed={FACE_SEED}, {}–{} multiplier, tile seam score {:.2} | MIT (asset-forge) | the tach face's carbon print, multiplied by the face colour (OSD `GtrNismoMfdFace`) |",
        face_bytes / 1024,
        FACE_RANGE.0,
        FACE_RANGE.1,
        img::tile_seam_score(&face),
        s = FACE_SIZE
    ));
    }

    // Blender: each part in every light key, highlights rolled off.
    // (stem, kind, width, height, rim width)
    let parts = [
        ("tach_ring", "tach", 460.0_f32, 460.0_f32, 26.0_f32),
        ("pod_ring", "pod", 236.0, 236.0, 20.0),
        ("mfm_bezel", "mfm", 380.0, 360.0, 0.0),
    ];
    for (stem, kind, w, h, rim) in parts {
        if !wants(stem) {
            continue;
        }
        let out = scratch.join(stem);
        let params = json!({
            "out": out.to_string_lossy(),
            "seed": BLENDER_SEED,
            "kind": kind, "stem": stem,
            "w": w, "h": h, "rim": rim,
            "margin": MARGIN, "scale": SCALE,
            "samples": SAMPLES,
            "lights": LIGHTS.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
        });
        // The EXRs are reused while the script and its parameters are unchanged (a face-only edit
        // does not re-render the rims).
        let fp = fingerprint(&[PART.as_bytes(), params.to_string().as_bytes()]);
        let fp_path = scratch.join(format!("{stem}.fp"));
        let cached = LIGHTS
            .iter()
            .all(|(n, _)| out.join(format!("{stem}_{n}.exr")).is_file())
            && std::fs::read_to_string(&fp_path).map(|s| s == fp).unwrap_or(false);
        if cached {
            println!("  blender {stem}: cached EXRs");
        } else {
            println!("  blender {stem}");
            blender::run(&ctx.paths, &format!("gtr_nismo_mfd_{stem}"), PART, &params)?;
            img::write_file(&fp_path, fp.as_bytes())?;
        }
        let mut srcs = Vec::new();
        for (n, _) in LIGHTS {
            srcs.push((n, img::load_exr(&out.join(format!("{stem}_{n}.exr")))?.to_channels(4)));
        }
        let (mut opaque, mut peak) = (Vec::new(), 0.0f32);
        for (_, src) in &srcs {
            for y in 0..src.h {
                for x in 0..src.w {
                    let (c, a) = straight_px(src, x, y);
                    if a > 0.05 {
                        peak = peak.max(lum(c));
                    }
                    if a > 0.98 {
                        opaque.push(lum(c));
                    }
                }
            }
        }
        let tone = Tone::fit(&mut opaque, peak, REST_P95, ROLL_KNEE, ROLL_CAP);
        println!(
            "  {stem}: peak {peak:.2}, exposure x{:.3}, shoulder k {:.1}",
            tone.scale, tone.k
        );
        for (n, src) in &srcs {
            let file = format!("{stem}_{n}.png");
            let im = tone_plate(src, &tone);
            let (p95, max, top, below) = plate_stats(&im, ROLL_CAP);
            println!("    {file}: p95 {p95:.3}, max {max:.3}, top bin {top} px, bin below {below} px");
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour | {iw}x{ih} | {kb} KB | blender:gtr_nismo_mfd::PART kind={kind} size={w}x{h} rim={rim} margin={MARGIN} scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}; float EXR (scene peak {peak:.2}), exposure x{sc:.3} to opaque p95 {REST_P95}, log shoulder {ROLL_KNEE} → {ROLL_CAP}; out p95 {p95:.3}, max {max:.3}, top {PILE_BIN} bin {top} px vs {below} below | MIT (asset-forge) | {stem}; the three keys blend by lateral G |",
                iw = im.w,
                ih = im.h,
                kb = bytes / 1024,
                sc = tone.scale,
            ));
        }
    }
    let path = ctx.abs(&format!("{DIR}/ASSETS.md"));
    let md = if only.is_some() {
        merge_rows(&std::fs::read_to_string(&path).unwrap_or_default(), &rows)
    } else {
        let mut md = String::from(
        "# GtrNismoMfd assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters gtr_nismo_mfd build --set gtr_nismo_mfd` (recipe `tools/asset-forge/src/recipes/gtr_nismo_mfd.rs`). Each Blender part is centred on its board position (tach 1845,1810; pod 2180,1655; MFM 1212,1640 top-left). The dash draws a procedural fallback when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
        for r in &rows {
            let _ = writeln!(md, "{r}");
        }
        md
    };
    img::write_file(&path, md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
}

/// The folder ledger `old` with each row of `rows` in place of the row for the same file (the
/// first cell), or added at the end when the file has none.
fn merge_rows(old: &str, rows: &[String]) -> String {
    let key = |line: &str| line.split('|').nth(1).map(|c| c.trim().to_owned());
    let mut lines: Vec<String> = old.lines().map(str::to_owned).collect();
    for r in rows {
        match lines.iter().position(|l| l.starts_with("| `") && key(l) == key(r)) {
            Some(i) => lines[i] = r.clone(),
            None => lines.push(r.clone()),
        }
    }
    let mut md = lines.join("\n");
    md.push('\n');
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(peak: f32) -> Tone {
        let mut opaque: Vec<f32> = (0..100).map(|i| i as f32 * 0.001).collect();
        Tone::fit(&mut opaque, peak, REST_P95, ROLL_KNEE, ROLL_CAP)
    }

    #[test]
    fn the_shoulder_leaves_the_knee_with_slope_one() {
        let t = tone(40.0);
        let d = 1e-3;
        let slope = (t.map(ROLL_KNEE + d) - t.map(ROLL_KNEE)) / d;
        assert!((slope - 1.0).abs() < 0.05, "slope {slope}");
    }

    #[test]
    fn the_peak_lands_on_the_cap_and_nothing_passes_it() {
        let t = tone(40.0);
        assert!((t.map(40.0) - ROLL_CAP).abs() < 1e-4);
        assert!(t.map(400.0) <= ROLL_CAP + 1e-6);
    }

    #[test]
    fn the_shoulder_is_monotonic_and_keeps_dark_pixels() {
        let t = tone(40.0);
        assert!((t.map(0.1) - 0.1).abs() < 1e-6);
        let mut last = 0.0;
        for i in 0..=4000 {
            let m = t.map(i as f32 * 0.01);
            assert!(m >= last);
            last = m;
        }
    }

    #[test]
    fn a_bright_part_is_exposed_down_to_the_rest_p95() {
        let mut opaque: Vec<f32> = (0..100).map(|i| i as f32 * 0.01).collect();
        let t = Tone::fit(&mut opaque, 2.0, REST_P95, ROLL_KNEE, ROLL_CAP);
        assert!((t.map(0.95) - REST_P95).abs() < 1e-4);
    }

    #[test]
    fn a_dim_part_is_left_alone() {
        let t = tone(0.3);
        assert_eq!(t.k, 0.0);
        assert!((t.map(0.3) - 0.3).abs() < 1e-6);
    }

    #[test]
    fn the_twill_tiles_and_stays_in_range() {
        let n = 128;
        let face = face_twill(n, 8, FACE_JITTER, FACE_DRAPE, FACE_RANGE);
        // seamless: the step across the tile edge is no bigger than steps inside the tile
        let step = |a: usize, b: usize| {
            (0..n)
                .map(|y| (face.get(a, y, 0) - face.get(b, y, 0)).abs())
                .sum::<f32>()
                / n as f32
        };
        let inner = (1..n).map(|x| step(x, x - 1)).fold(0.0f32, f32::max);
        assert!(
            step(0, n - 1) <= inner + 1e-4,
            "edge {} inner max {inner}",
            step(0, n - 1)
        );
        let lo = face.data.iter().copied().fold(f32::MAX, f32::min);
        let hi = face.data.iter().copied().fold(f32::MIN, f32::max);
        assert!(lo >= FACE_RANGE.0 - 1e-5 && hi <= FACE_RANGE.1 + 1e-5);
    }

    #[test]
    fn merge_rows_replaces_the_row_of_the_same_file() {
        let old = "# t\n\n| File | x |\n|---|---|\n| `a.png` | old |\n| `b.png` | keep |\n";
        let md = merge_rows(old, &["| `a.png` | new |".to_owned(), "| `c.png` | add |".to_owned()]);
        assert_eq!(
            md,
            "# t\n\n| File | x |\n|---|---|\n| `a.png` | new |\n| `b.png` | keep |\n| `c.png` | add |\n"
        );
    }

    #[test]
    fn the_twill_is_not_a_stamp() {
        // one weave period (4 tows) apart, the print differs nearly as much as at a random offset
        let (n, tows) = (256, 16);
        let face = face_twill(n, tows, FACE_JITTER, FACE_DRAPE, FACE_RANGE);
        let diff = |dx: usize, dy: usize| {
            let mut s = 0.0;
            for y in 0..n {
                for x in 0..n {
                    s += (face.get(x, y, 0) - face.get((x + dx) % n, (y + dy) % n, 0)).abs();
                }
            }
            s / (n * n) as f32
        };
        let period = diff(4 * n / tows, 0);
        let random = diff(53, 37);
        assert!(period > 0.25 * random, "period {period} random {random}");
    }

    #[test]
    fn a_smooth_glint_spreads_over_the_shoulder_without_a_pile() {
        // a glint lobe: luminance falls off exponentially from a peak of 40
        let t = tone(40.0);
        let mut bins = [0usize; 4];
        for i in 0..100_000 {
            let l = 40.0 * (-(i as f32) * 1e-4).exp();
            let m = t.map(l);
            for (b, n) in bins.iter_mut().enumerate() {
                let hi = ROLL_CAP - b as f32 * PILE_BIN;
                if m > hi - PILE_BIN && m <= hi + 1e-6 {
                    *n += 1;
                }
            }
        }
        assert!(bins[0] <= bins[1] * 2 + 10, "{bins:?}");
    }
}
