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
/// repeats seamlessly at the tile edge).
const FACE_SIZE: usize = 1024;
const FACE_TOWS: usize = 64;
const FACE_SEED: u32 = 3302;
/// The weft tows (along x) catch less of the key than the warp tows (along y): real twill shows
/// both directions, the cross tows dimmer, and that is what makes the diagonal read.
const FACE_WEFT: f32 = 0.6;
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

/// Smooth 1-D value noise in 0..1 with period `period` (integer lattice), seeded by `seed`.
fn noise1(x: f32, period: u32, seed: u32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let i = i as i64;
    let p = i64::from(period.max(1));
    let a = hash(seed.wrapping_mul(9_781).wrapping_add(i.rem_euclid(p) as u32));
    let b = hash(seed.wrapping_mul(9_781).wrapping_add((i + 1).rem_euclid(p) as u32));
    let t = f * f * (3.0 - 2.0 * f);
    a + (b - a) * t
}

/// The face print: a 2x2 twill drawn tow by tow. Each top tow is a flat ribbon with soft edges, dims
/// where it dives under the cross tow, carries fibre striations along its length and a small
/// per-tow shade; the weft is dimmer than the warp. Mapped to `range` (2nd to 98th percentile).
fn face_twill(n: usize, tows: usize, range: (f32, f32)) -> Img {
    let cell = n as f32 / tows as f32;
    let tows_u = tows as u32;
    let mut v = vec![0.0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let (gx, gy) = ((x as f32 + 0.5) / cell, (y as f32 + 0.5) / cell);
            let (i, j) = (gx.floor() as usize, gy.floor() as usize);
            let (fx, fy) = (gx.fract(), gy.fract());
            let m = (i + j) % 4;
            // warp (fibres along y) on top for m 0..1, weft (fibres along x) for m 2..3
            let (warp, across, s, tow, along) = if m < 2 {
                (true, fx, (m as f32 + fy) / 2.0, i as u32, gy)
            } else {
                (false, fy, ((m - 2) as f32 + fx) / 2.0, j as u32, gx)
            };
            let crown = 1.0 - (2.0 * across - 1.0).abs().powi(4);
            let dive = 0.7 + 0.3 * (std::f32::consts::PI * s).sin().max(0.0).sqrt();
            let seed = FACE_SEED ^ if warp { 0x5157 } else { 0xa3e1 };
            // about 22 striations per tow, drifting slowly along it
            let drift = noise1(along * 0.75, tows_u, seed ^ tow.wrapping_mul(131)) - 0.5;
            let fibre = noise1((across + 0.04 * drift) * 22.0 + tow as f32 * 22.0, 22 * tows_u, seed);
            let shade = 0.96 + 0.08 * hash(seed ^ tow.wrapping_mul(2_654_435_761));
            let dir = if warp { 1.0 } else { FACE_WEFT };
            v[y * n + x] = dir * shade * (0.5 + 0.5 * crown * dive) * (0.9 + 0.2 * fibre);
        }
    }
    let mut sorted = v.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.02) as usize];
    let hi = sorted[(sorted.len() as f32 * 0.98) as usize];
    let spread = (hi - lo).max(1e-4);
    Img::from_fn(n, n, 3, |x, y| {
        let t = range.0 + (range.1 - range.0) * ((v[y * n + x] - lo) / spread).clamp(0.0, 1.0);
        [t, t, t, 0.0]
    })
}

/// Builds the set: the face print, then the Blender parts, then the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("gtr_nismo_mfd")?;
    let mut rows = Vec::new();

    // The carbon face print.
    let face = face_twill(FACE_SIZE, FACE_TOWS, FACE_RANGE);
    let face_bytes = img::save_png(&face, &ctx.abs(&format!("{DIR}/face_carbon.png")), false, false)?;
    rows.push(format!(
        "| `face_carbon.png` | grey modulation, tileable | {s}x{s} | {} KB | asset-forge:gtr_nismo_mfd::face_twill 2x2 twill, {FACE_TOWS} tows per tile, weft {FACE_WEFT} of warp, seed={FACE_SEED}, {}–{} multiplier, tile seam score {:.2} | MIT (asset-forge) | the tach face's carbon print, multiplied by the face colour (OSD `GtrNismoMfdFace`) |",
        face_bytes / 1024,
        FACE_RANGE.0,
        FACE_RANGE.1,
        img::tile_seam_score(&face),
        s = FACE_SIZE
    ));

    // Blender: each part in every light key, highlights rolled off.
    // (stem, kind, width, height, rim width)
    let parts = [
        ("tach_ring", "tach", 460.0_f32, 460.0_f32, 26.0_f32),
        ("pod_ring", "pod", 236.0, 236.0, 20.0),
        ("mfm_bezel", "mfm", 380.0, 360.0, 0.0),
    ];
    for (stem, kind, w, h, rim) in parts {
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
        println!("  blender {stem}");
        blender::run(&ctx.paths, &format!("gtr_nismo_mfd_{stem}"), PART, &params)?;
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
    let mut md = String::from(
        "# GtrNismoMfd assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters gtr_nismo_mfd build --set gtr_nismo_mfd` (recipe `tools/asset-forge/src/recipes/gtr_nismo_mfd.rs`). Each Blender part is centred on its board position (tach 1845,1810; pod 2180,1655; MFM 1212,1640 top-left). The dash draws a procedural fallback when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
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
    fn the_twill_tiles_and_shows_both_directions() {
        let n = 64;
        let face = face_twill(n, 16, FACE_RANGE);
        // seamless: the weave period divides the tile, so column 0 continues column n-1 as any
        // two neighbouring columns do
        let col = |x: usize| (0..n).map(|y| face.get(x, y, 0)).sum::<f32>() / n as f32;
        let edge = (col(0) - col(n - 1)).abs();
        let inner = (col(n / 2) - col(n / 2 - 1)).abs();
        assert!(edge < inner + 0.05, "edge {edge} inner {inner}");
        let lo = face.data.iter().copied().fold(f32::MAX, f32::min);
        let hi = face.data.iter().copied().fold(f32::MIN, f32::max);
        assert!(lo >= FACE_RANGE.0 - 1e-5 && hi <= FACE_RANGE.1 + 1e-5);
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
