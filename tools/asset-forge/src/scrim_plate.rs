//! `scrim-plate <masters> <out>`: cuts the runtime pieces of the forged-carbon blanking plate
//! (the dash blocker's carbon styles) out of the Blender masters of the hero scrim recipe
//! (`plate/v2`: `corner_<finish>.png`, `edge_<finish>.png`, `body_<finish>.png`, `screw_ti.png`,
//! `dzus.png`).
//!
//! Every piece comes out at 1:1 in 4K px, box-filtered in linear light with premultiplied alpha:
//! - `<finish>/body.png`: one 2048 px repeat of the plate face (the kit tiles it);
//! - `<finish>/frame.png`: a 192 px 9-slice of the plate's rim (64 px corners and edges: 16 px
//!   of shadow gap and transparency outside, the machined edge, then about 10 px of plate that
//!   fades out so the tiled face shows through), with the centre empty;
//! - `screw.png`, `dzus.png`: the fasteners, 32 px.
use crate::error::Result;
use crate::img::{self, Img};
use std::path::Path;

/// Width of one 9-slice cell of the frame, in 4K px (the masters' 16 px gap + 48 px of plate).
pub const CELL: usize = 64;
/// Where the plate starts inside a cell (the shadow gap), in 4K px.
pub const GAP: f32 = 16.0;
/// Corner radius of the plate, in 4K px.
pub const RADIUS: f32 = 28.0;
/// How far into the plate the frame keeps its own pixels before fading to the tiled face.
const KEEP: (f32, f32) = (8.0, 14.0);

/// Box-filters `src` by `k` in linear light with premultiplied alpha (colour stays sRGB-encoded).
fn box_down(src: &Img, k: usize) -> Img {
    let (w, h) = (src.w / k, src.h / k);
    let mut out = Img::new(w, h, 4);
    let n = (k * k) as f32;
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            for sy in 0..k {
                for sx in 0..k {
                    let (px, py) = (x * k + sx, y * k + sy);
                    let a = if src.c == 4 { src.get(px, py, 3) } else { 1.0 };
                    for (ch, slot) in acc.iter_mut().take(3).enumerate() {
                        *slot += img::srgb_decode(src.get(px, py, ch.min(src.c - 1))) * a;
                    }
                    acc[3] += a;
                }
            }
            let a = acc[3] / n;
            for (ch, v) in acc.iter().take(3).enumerate() {
                let lin = if acc[3] > 0.0 { v / acc[3] } else { 0.0 };
                out.set(x, y, ch, img::srgb_encode(lin));
            }
            out.set(x, y, 3, a);
        }
    }
    out
}

/// The brightest linear luminance a plate pixel may reach: the A10 cap for parts that are always
/// on screen (Lead · Design, 2026-12-10: the gloss flakes ran near white and washed out the
/// dash's small labels).
pub const LIGHT_CAP: f32 = 0.20;
/// Below this share of the cap the light is left as it is; above it, it rolls off to the cap.
const KNEE: f32 = 0.5;

/// Rolls the linear luminance of every pixel off smoothly to `cap` (hue and saturation kept).
fn cap_light(img: &mut Img, cap: f32) {
    let knee = cap * KNEE;
    let span = cap - knee;
    for y in 0..img.h {
        for x in 0..img.w {
            let lin = [0, 1, 2].map(|ch| img::srgb_decode(img.get(x, y, ch.min(img.c - 1))));
            let l = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
            if l <= knee {
                continue;
            }
            let target = knee + span * (1.0 - (-(l - knee) / span).exp());
            let k = target / l;
            for (ch, v) in lin.iter().enumerate().take(img.c.min(3)) {
                img.set(x, y, ch, img::srgb_encode(v * k));
            }
        }
    }
}

/// [`box_down`], then [`cap_light`] at [`LIGHT_CAP`].
fn down(src: &Img, k: usize) -> Img {
    let mut out = box_down(src, k);
    cap_light(&mut out, LIGHT_CAP);
    out
}
/// How far a point of a top-left corner cell lies inside the plate (negative in the gap).
fn inside_corner(x: f32, y: f32) -> f32 {
    let c = GAP + RADIUS;
    if x < c && y < c {
        RADIUS - ((c - x).hypot(c - y))
    } else {
        (x - GAP).min(y - GAP)
    }
}

/// Fades the cell's plate pixels out past [`KEEP`], so only the gap, the machined edge and a
/// thin band of plate stay.
fn keep_rim(cell: &mut Img, inside: impl Fn(f32, f32) -> f32) {
    for y in 0..cell.h {
        for x in 0..cell.w {
            let d = inside(x as f32 + 0.5, y as f32 + 0.5);
            let k = 1.0 - img::smoothstep(KEEP.0, KEEP.1, d);
            let a = cell.get(x, y, 3);
            cell.set(x, y, 3, a * k);
        }
    }
}

fn mirror_x(src: &Img) -> Img {
    Img::from_fn(src.w, src.h, src.c, |x, y| px(src, src.w - 1 - x, y))
}

fn mirror_y(src: &Img) -> Img {
    Img::from_fn(src.w, src.h, src.c, |x, y| px(src, x, src.h - 1 - y))
}

fn transpose(src: &Img) -> Img {
    Img::from_fn(src.h, src.w, src.c, |x, y| px(src, y, x))
}

fn px(src: &Img, x: usize, y: usize) -> [f32; 4] {
    let mut v = [0.0, 0.0, 0.0, 1.0];
    for (ch, slot) in v.iter_mut().enumerate().take(src.c) {
        *slot = src.get(x, y, ch);
    }
    v
}

/// The 9-slice frame from a top-left corner cell and a top edge cell.
fn frame(corner: &Img, edge: &Img) -> Img {
    let mut out = Img::new(CELL * 3, CELL * 3, 4);
    let far = CELL * 2;
    out.paste(corner, 0, 0);
    out.paste(&mirror_x(corner), far, 0);
    out.paste(&mirror_y(corner), 0, far);
    out.paste(&mirror_x(&mirror_y(corner)), far, far);
    out.paste(edge, CELL, 0);
    out.paste(&mirror_y(edge), CELL, far);
    let left = transpose(edge);
    out.paste(&left, 0, CELL);
    out.paste(&mirror_x(&left), far, CELL);
    out
}

/// Writes every runtime piece for both finishes. Returns the files written.
///
/// # Errors
/// A master that cannot be read, or a file that cannot be written.
pub fn build(masters: &Path, out: &Path) -> Result<Vec<std::path::PathBuf>> {
    let mut written = Vec::new();
    let mut save = |img: &Img, rel: &str| -> Result<()> {
        let path = out.join(rel);
        let bytes = img::save_png(img, &path, false, true)?;
        println!("wrote {} ({} x {}, {} KB)", path.display(), img.w, img.h, bytes / 1024);
        written.push(path);
        Ok(())
    };
    for finish in ["gloss", "frosted"] {
        let corner_src = img::load(&masters.join(format!("corner_{finish}.png")))?;
        let mut corner = down(&corner_src, corner_src.w / CELL);
        keep_rim(&mut corner, inside_corner);
        let edge_src = img::load(&masters.join(format!("edge_{finish}.png")))?;
        let edge_full = down(&edge_src, edge_src.h / CELL);
        let mut edge = edge_full.crop(0, 0, CELL, CELL);
        keep_rim(&mut edge, |_, y| y - GAP);
        save(&frame(&corner, &edge), &format!("{finish}/frame.png"))?;
        let body_src = img::load(&masters.join(format!("body_{finish}.png")))?;
        let mut body = down(&body_src, 2);
        for y in 0..body.h {
            for x in 0..body.w {
                body.set(x, y, 3, 1.0);
            }
        }
        save(&body, &format!("{finish}/body.png"))?;
    }
    for name in ["screw", "dzus"] {
        let file = if name == "screw" { "screw_ti.png" } else { "dzus.png" };
        let src = img::load(&masters.join(file))?;
        save(&down(&src, src.w / 32), &format!("{name}.png"))?;
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corner_distance_is_zero_on_the_plate_edge() {
        assert!((inside_corner(GAP, 60.0)).abs() < 1e-4);
        assert!((inside_corner(60.0, GAP)).abs() < 1e-4);
        let c = GAP + RADIUS;
        let d = RADIUS / 2f32.sqrt();
        assert!(inside_corner(c - d, c - d).abs() < 1e-3);
        assert!(inside_corner(4.0, 4.0) < 0.0);
    }

    #[test]
    fn box_down_keeps_coverage_and_colour_of_a_flat_piece() {
        let src = Img::from_fn(8, 8, 4, |x, _| [0.5, 0.5, 0.5, if x < 4 { 1.0 } else { 0.0 }]);
        let out = box_down(&src, 8);
        assert!((out.get(0, 0, 3) - 0.5).abs() < 1e-5);
        assert!(
            (out.get(0, 0, 0) - 0.5).abs() < 1e-3,
            "transparent texels do not darken"
        );
    }

    #[test]
    fn the_light_cap_holds_and_leaves_the_darks_alone() {
        let mut img = Img::from_fn(3, 1, 4, |x, _| match x {
            0 => [1.0, 1.0, 1.0, 1.0],
            1 => [0.2, 0.2, 0.2, 1.0],
            _ => [1.0, 0.0, 0.0, 1.0],
        });
        cap_light(&mut img, LIGHT_CAP);
        for x in 0..3 {
            let lin = [0, 1, 2].map(|ch| img::srgb_decode(img.get(x, 0, ch)));
            let l = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
            assert!(l <= LIGHT_CAP + 1e-4, "pixel {x} at {l}");
        }
        assert!((img.get(1, 0, 0) - 0.2).abs() < 1e-6, "a dark pixel is unchanged");
        assert_eq!(img.get(2, 0, 1), 0.0, "the hue is kept");
    }
    #[test]
    fn the_frame_is_three_cells_with_an_empty_centre() {
        let cell = Img::from_fn(CELL, CELL, 4, |_, _| [1.0, 1.0, 1.0, 1.0]);
        let f = frame(&cell, &cell);
        assert_eq!((f.w, f.h), (CELL * 3, CELL * 3));
        assert_eq!(f.get(CELL + 5, CELL + 5, 3), 0.0);
        assert_eq!(f.get(5, 5, 3), 1.0);
    }
}
