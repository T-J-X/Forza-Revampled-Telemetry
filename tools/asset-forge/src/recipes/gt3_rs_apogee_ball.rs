//! Gt3RsApogee's attitude-ball assets that are not Blender sprites: the unit-sphere glTF for the
//! kit's mesh pass, the equirectangular albedo wrapped on it, and the runtime copies of the gold
//! matcap and the gold Fresnel table (the masters come from the pre-build kit).
//!
//! The ball is the Apollo FDAI idea (RESEARCH.md S1, S2): the upper half light (sky, rank-4
//! luminance, at or under 0.20), the lower half black, meridians and parallels every 30 degrees,
//! short ticks every 10 degrees on the horizon, numerals every 30 degrees in tens (0, 3, 6 ... 33)
//! and red caps at the poles. The exact line spacing between numerals is "Our reading".

use crate::error::{io_err, Result};
use crate::img;
use crate::svg;
use std::fmt::Write as _;
use std::path::Path;

/// The equirectangular albedo's size (px): 360 degrees by 180 degrees.
pub const ALBEDO_W: usize = 4096;
pub const ALBEDO_H: usize = 2048;
/// Longitude segments and latitude bands of the unit sphere: 2 * LON * (LAT - 1) = 2,000 triangles.
pub const SPHERE_LON: usize = 40;
pub const SPHERE_LAT: usize = 26;
/// The runtime gold matcap's side (px).
pub const MATCAP_SIDE: usize = 512;

const SKY: &str = "#76787C";
const GROUND: &str = "#050506";
const INK_ON_SKY: &str = "#161719";
const INK_ON_GROUND: &str = "#6E7074";
const POLE_RED: &str = "#8E2A25";
/// The pole caps' angular radius (degrees).
const POLE_CAP_DEG: f32 = 14.0;

/// The albedo as SVG, in px of the 4096 x 2048 image (x = longitude, y = latitude).
#[must_use]
pub fn albedo_svg() -> String {
    let (w, h) = (ALBEDO_W as f32, ALBEDO_H as f32);
    let px_x = |deg: f32| deg / 360.0 * w;
    let px_y = |lat: f32| (90.0 - lat) / 180.0 * h;
    let mut s = String::new();
    let _ = write!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{ALBEDO_W}" height="{ALBEDO_H}" viewBox="0 0 {ALBEDO_W} {ALBEDO_H}">"#
    );
    let _ = write!(s, r#"<rect width="{w}" height="{hh}" fill="{SKY}"/>"#, hh = h / 2.0);
    let _ = write!(
        s,
        r#"<rect y="{y}" width="{w}" height="{hh}" fill="{GROUND}"/>"#,
        y = h / 2.0,
        hh = h / 2.0
    );
    // Parallels every 30 degrees from -60 to 60, in the ink that reads on their half.
    for k in -2..=2 {
        let lat = 30.0 * k as f32;
        let ink = if lat >= 0.0 { INK_ON_SKY } else { INK_ON_GROUND };
        let _ = write!(
            s,
            r#"<line x1="0" y1="{y}" x2="{w}" y2="{y}" stroke="{ink}" stroke-width="{sw}"/>"#,
            y = px_y(lat),
            sw = if k == 0 { 9 } else { 5 },
        );
    }
    // Meridians every 30 degrees, in two halves so each reads on its own ground.
    for k in 0..12 {
        let x = px_x(30.0 * k as f32);
        let _ = write!(
            s,
            r#"<line x1="{x}" y1="0" x2="{x}" y2="{m}" stroke="{INK_ON_SKY}" stroke-width="5"/><line x1="{x}" y1="{m}" x2="{x}" y2="{h}" stroke="{INK_ON_GROUND}" stroke-width="5"/>"#,
            m = h / 2.0,
        );
    }
    // Short ticks every 10 degrees along the horizon, a long one every 30.
    for k in 0..36 {
        if k % 3 == 0 {
            continue;
        }
        let x = px_x(10.0 * k as f32);
        let _ = write!(
            s,
            r#"<line x1="{x}" y1="{a}" x2="{x}" y2="{b}" stroke="{INK_ON_SKY}" stroke-width="5"/><line x1="{x}" y1="{h2}" x2="{x}" y2="{c}" stroke="{INK_ON_GROUND}" stroke-width="5"/>"#,
            a = h / 2.0 - 46.0,
            b = h / 2.0,
            h2 = h / 2.0,
            c = h / 2.0 + 46.0,
        );
    }
    // Numerals every 30 degrees in tens (0, 3, ... 33), just above the horizon, on the sky.
    for k in 0..12 {
        let x = px_x(30.0 * k as f32);
        let _ = write!(
            s,
            r#"<text x="{x}" y="{y}" font-family="Saira" font-weight="600" font-size="150" text-anchor="middle" fill="{INK_ON_SKY}">{k3}</text>"#,
            y = h / 2.0 - 64.0,
            k3 = 3 * k,
        );
    }
    // The seam: the 0 numeral's right half, so the wrapped map reads 0 across longitude 0.
    let _ = write!(
        s,
        r#"<text x="{w}" y="{y}" font-family="Saira" font-weight="600" font-size="150" text-anchor="middle" fill="{INK_ON_SKY}">0</text>"#,
        y = h / 2.0 - 64.0,
    );
    // The pole caps: the gimbal-lock regions, full-width bands of the polar cap radius.
    let cap = POLE_CAP_DEG / 180.0 * h;
    let _ = write!(
        s,
        r#"<rect width="{w}" height="{cap}" fill="{POLE_RED}"/><rect y="{y}" width="{w}" height="{cap}" fill="{POLE_RED}"/>"#,
        y = h - cap,
    );
    s.push_str("</svg>");
    s
}

/// The unit sphere (Y up, poles on Y, radius 1: the kit scales it to the ball's size) as binary
/// glTF with positions, normals and texture coordinates for [`albedo_svg`]'s equirectangular map.
/// The triangle count is `2 * SPHERE_LON * (SPHERE_LAT - 1)`.
#[must_use]
pub fn ball_glb() -> Vec<u8> {
    let (lon, lat) = (SPHERE_LON, SPHERE_LAT);
    let mut pos: Vec<f32> = Vec::new();
    let mut uv: Vec<f32> = Vec::new();
    for i in 0..=lat {
        let theta = core::f32::consts::PI * i as f32 / lat as f32;
        let (st, ct) = theta.sin_cos();
        for j in 0..=lon {
            let phi = core::f32::consts::TAU * j as f32 / lon as f32;
            // Longitude 0 on +Z, increasing towards +X.
            pos.extend_from_slice(&[st * phi.sin(), ct, st * phi.cos()]);
            uv.extend_from_slice(&[j as f32 / lon as f32, i as f32 / lat as f32]);
        }
    }
    let mut idx: Vec<u16> = Vec::new();
    let row = (lon + 1) as u16;
    for i in 0..lat as u16 {
        for j in 0..lon as u16 {
            let a = i * row + j;
            let b = a + row;
            // Counter-clockwise seen from outside; the pole rows have one degenerate half.
            if i != 0 {
                idx.extend_from_slice(&[a, b, a + 1]);
            }
            if i + 1 != lat as u16 {
                idx.extend_from_slice(&[a + 1, b, b + 1]);
            }
        }
    }
    // The unit sphere's normals are its positions.
    let mut bin: Vec<u8> = Vec::new();
    for v in pos.iter().chain(pos.iter()).chain(uv.iter()) {
        bin.extend_from_slice(&v.to_le_bytes());
    }
    let idx_off = bin.len();
    for v in &idx {
        bin.extend_from_slice(&v.to_le_bytes());
    }
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let nv = pos.len() / 3;
    let (p_len, uv_len) = (nv * 12, nv * 8);
    let json = format!(
        concat!(
            r#"{{"asset":{{"version":"2.0","generator":"asset-forge gt3_rs_apogee_ball"}},"#,
            r#""scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0,"name":"gt3_ball"}}],"#,
            r#""meshes":[{{"name":"gt3_ball","primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2}},"indices":3,"mode":4}}]}}],"#,
            r#""accessors":["#,
            r#"{{"bufferView":0,"componentType":5126,"count":{nv},"type":"VEC3","min":[-1,-1,-1],"max":[1,1,1]}},"#,
            r#"{{"bufferView":1,"componentType":5126,"count":{nv},"type":"VEC3"}},"#,
            r#"{{"bufferView":2,"componentType":5126,"count":{nv},"type":"VEC2"}},"#,
            r#"{{"bufferView":3,"componentType":5123,"count":{ni},"type":"SCALAR"}}],"#,
            r#""bufferViews":["#,
            r#"{{"buffer":0,"byteOffset":0,"byteLength":{p_len},"target":34962}},"#,
            r#"{{"buffer":0,"byteOffset":{p_len},"byteLength":{p_len},"target":34962}},"#,
            r#"{{"buffer":0,"byteOffset":{o2},"byteLength":{uv_len},"target":34962}},"#,
            r#"{{"buffer":0,"byteOffset":{idx_off},"byteLength":{ibytes},"target":34963}}],"#,
            r#""buffers":[{{"byteLength":{blen}}}]}}"#
        ),
        nv = nv,
        ni = idx.len(),
        p_len = p_len,
        o2 = 2 * p_len,
        uv_len = uv_len,
        idx_off = idx_off,
        ibytes = idx.len() * 2,
        blen = bin.len(),
    );
    let mut jb = json.into_bytes();
    while !jb.len().is_multiple_of(4) {
        jb.push(b' ');
    }
    let total = 12 + 8 + jb.len() + 8 + bin.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2_u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(jb.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&jb);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&bin);
    out
}

/// Gold's refractive index (n, k) at red, green and blue (about 610, 550 and 465 nm; Johnson and
/// Christy): the conductor Fresnel below gives gold its colour.
const GOLD_N: [f32; 3] = [0.143, 0.375, 1.442];
const GOLD_K: [f32; 3] = [3.983, 2.386, 1.603];

/// Unpolarised Fresnel reflectance of a conductor (n, k) in air at cosine of incidence `c`.
fn conductor_fresnel(n: f32, k: f32, c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    let c2 = c * c;
    let s2 = 1.0 - c2;
    let n2k2 = n * n - k * k;
    let a2b2 = ((n2k2 - s2).powi(2) + 4.0 * n * n * k * k).sqrt();
    let a2 = ((a2b2 + n2k2 - s2) * 0.5).max(0.0);
    let a = a2.sqrt();
    let rs = (a2b2 + c2 - 2.0 * a * c) / (a2b2 + c2 + 2.0 * a * c).max(1e-6);
    let tn = a2b2 * c2 + s2 * s2;
    let rp = rs * (tn - 2.0 * a * c * s2) / (tn + 2.0 * a * c * s2).max(1e-6);
    0.5 * (rs + rp)
}

/// The gold matcap: a unit-disk ball of gold lit by one studio (a sky that fades to a dark floor,
/// a soft key box upper right and a thin rim box left), the colour from gold's conductor Fresnel.
/// RGBA, straight alpha, linear light; sRGB-encoded when written. Outside the disk is alpha 0.
#[must_use]
pub fn gold_matcap(side: usize) -> img::Img {
    img::Img::from_fn(side, side, 4, |x, y| {
        let u = (x as f32 + 0.5) / side as f32 * 2.0 - 1.0;
        let v = 1.0 - (y as f32 + 0.5) / side as f32 * 2.0;
        let r2 = u * u + v * v;
        if r2 > 1.0 {
            return [0.0, 0.0, 0.0, 0.0];
        }
        let nz = (1.0 - r2).sqrt();
        // View along +Z; the reflected direction of the studio.
        let rx = 2.0 * nz * u;
        let ry = 2.0 * nz * v;
        let rz = 2.0 * nz * nz - 1.0;
        let sky = if ry >= 0.0 {
            0.10 + 0.40 * ry.sqrt()
        } else {
            0.02 + 0.03 * (1.0 + ry)
        };
        let box_ = |cx: f32, cy: f32, cz: f32, w: f32, amp: f32| {
            let l = (cx * cx + cy * cy + cz * cz).sqrt();
            let d = (rx * cx + ry * cy + rz * cz) / l;
            amp * ((d - 1.0) / (w * w)).exp()
        };
        let env = sky + box_(0.45, 0.6, 0.65, 0.35, 1.4) + box_(-0.95, 0.15, 0.25, 0.18, 0.8);
        let mut px = [0.0_f32, 0.0, 0.0, 1.0];
        for ch in 0..3 {
            px[ch] = (conductor_fresnel(GOLD_N[ch], GOLD_K[ch], nz) * env).min(1.0);
        }
        px
    })
}

/// The triangle count of [`ball_glb`].
#[must_use]
pub const fn ball_triangles() -> usize {
    2 * SPHERE_LON * (SPHERE_LAT - 1)
}

/// Writes the three runtime files into `out_dir`, the albedo master into `scratch`, and returns
/// their ledger rows and the masters to copy. `lut_master` is the pre-build
/// kit's masters; a missing one is skipped with a printed note.
///
/// # Errors
/// Any file that cannot be written.
pub fn write_all(
    out_dir: &Path,
    scratch: &Path,
    lut_master: &Path,
    fonts: &Path,
    rows: &mut Vec<String>,
    masters: &mut Vec<(std::path::PathBuf, String)>,
) -> Result<()> {
    std::fs::create_dir_all(scratch).map_err(|e| io_err(scratch, e))?;
    // The albedo: SVG through resvg with the repo's Saira.
    let opt = svg::options(&[fonts]);
    let svg_text = albedo_svg();
    let tree = svg::parse(svg_text.as_bytes(), &opt, "gt3_ball_albedo")?;
    let image = svg::render_into(&tree, ALBEDO_W as u32, ALBEDO_H as u32, 1.0, "gt3_ball_albedo")?;
    let master = scratch.join("gt3_ball_albedo_4096x2048.png");
    img::save_png(&image, &master, false, true)?;
    let bytes = img::save_png(&image, &out_dir.join("ball_albedo.png"), false, true)?;
    rows.push(format!(
        "| `ball_albedo.png` | attitude ball equirectangular albedo (sRGB): upper half sky {SKY}, lower half {GROUND}, meridians and parallels every 30 degrees, ticks every 10 degrees and numerals in tens on the horizon (Saira 600), red pole caps of {POLE_CAP_DEG} degrees | {ALBEDO_W}x{ALBEDO_H} | {kb} KB | svg:gt3_rs_apogee_ball::albedo_svg (resvg, no randomness) | MIT (asset-forge); Saira is OFL | wrapped on `ball.glb`; every static pixel at or under 0.20 relative luminance (the kit lights it, never adds to it) |",
        kb = bytes / 1024,
    ));
    masters.push((master, "ball albedo, equirectangular 4096x2048".into()));

    // The mesh.
    let glb = ball_glb();
    let glb_bytes = img::write_file(&out_dir.join("ball.glb"), &glb)?;
    rows.push(format!(
        "| `ball.glb` | attitude ball: unit UV sphere, Y up, poles on Y, longitude 0 on +Z; {tris} triangles; POSITION, NORMAL, TEXCOORD_0 (equirectangular, v = 0 at the north pole) | {nv} vertices | {kb} KB | rust:gt3_rs_apogee_ball::ball_glb ({SPHERE_LON} x {SPHERE_LAT}) | MIT (asset-forge) | the kit's mesh pass scales it to the ball's radius; the albedo is `ball_albedo.png` (the mesh pass does not read UVs yet, see RESEARCH.md KPR5) |",
        tris = ball_triangles(),
        nv = (SPHERE_LON + 1) * (SPHERE_LAT + 1),
        kb = glb_bytes.div_ceil(1024),
    ));

    // Gold: the matcap is computed here (the pre-build kit's `gold_matcap_master.png` holds the
    // rev-counter ring sprite, not a matcap); the Fresnel table is the kit's.
    {
        let mc = gold_matcap(MATCAP_SIDE);
        let b = img::save_png(&mc, &out_dir.join("gold_matcap_512.png"), false, false)?;
        rows.push(format!(
            "| `gold_matcap_512.png` | gold matcap, linear light RGBA, a unit disk (alpha 0 outside): gold's conductor Fresnel (n 0.143, 0.375, 1.442; k 3.983, 2.386, 1.603 at red, green and blue) lit by a sky, a key box upper right and a rim box left | {MATCAP_SIDE}x{MATCAP_SIDE} | {kb} KB | rust:gt3_rs_apogee_ball::gold_matcap (no randomness) | MIT (asset-forge) | the foil backing, the ring accents and the craft; the kit multiplies it by the palette's gold weight |",
            kb = b.div_ceil(1024),
        ));
    }
    if lut_master.exists() {
        let src = img::load(lut_master)?;
        let b = img::save_png(&src, &out_dir.join("gold_fresnel_lut.png"), true, false)?;
        rows.push(format!(
            "| `gold_fresnel_lut.png` | gold Fresnel table from gold's optical constants, 256 samples over cos θ (index 0 is grazing; linear, 16-bit) | 256x1 | {kb} KB | prebuild kit `gold_fresnel_lut_master.png` | MIT (asset-forge) | the gold's angle response |",
            kb = b.div_ceil(1024),
        ));
    } else {
        println!("  note: {} missing, gold_fresnel_lut.png skipped", lut_master.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn le_u32(b: &[u8], at: usize) -> usize {
        u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as usize
    }

    #[test]
    fn the_glb_has_a_valid_header_and_2000_triangles_in_range() {
        let glb = ball_glb();
        assert_eq!(&glb[0..4], b"glTF");
        assert_eq!(le_u32(&glb, 8), glb.len());
        let json_len = le_u32(&glb, 12);
        assert_eq!(&glb[16..20], b"JSON");
        let bin_at = 20 + json_len;
        assert_eq!(&glb[bin_at + 4..bin_at + 8], b"BIN\0");
        assert_eq!(ball_triangles(), 2000);
        let text = std::str::from_utf8(&glb[20..20 + json_len]).unwrap_or("");
        assert!(text.contains("TEXCOORD_0"));
        // The index count is three per triangle once the pole halves are dropped.
        let nv = (SPHERE_LON + 1) * (SPHERE_LAT + 1);
        assert!(nv < 65_535);
        assert!(text.contains(&format!("\"count\":{}", ball_triangles() * 3)));
    }

    #[test]
    fn every_index_is_inside_the_vertex_range() {
        let glb = ball_glb();
        let json_len = le_u32(&glb, 12);
        let bin_start = 20 + json_len + 8;
        let nv = (SPHERE_LON + 1) * (SPHERE_LAT + 1);
        let idx_start = bin_start + nv * 12 * 2 + nv * 8;
        let n = ball_triangles() * 3;
        for k in 0..n {
            let at = idx_start + 2 * k;
            let v = u16::from_le_bytes([glb[at], glb[at + 1]]) as usize;
            assert!(v < nv, "index {k} = {v}");
        }
    }

    #[test]
    fn the_albedo_svg_names_every_numeral_and_stays_in_the_image() {
        let s = albedo_svg();
        for k in 0..12 {
            assert!(s.contains(&format!(">{}</text>", 3 * k)), "numeral {}", 3 * k);
        }
        assert!(s.starts_with("<svg"));
        assert!(s.ends_with("</svg>"));
        assert!(s.contains(POLE_RED));
    }
}
