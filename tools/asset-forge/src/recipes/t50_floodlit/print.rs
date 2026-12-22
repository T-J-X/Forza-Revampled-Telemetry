//! The print on the switches: board v5's symbols and words, drawn after photo 08 and laid over the
//! rendered housing. It is white paint in the housing's own light and never changes, so its ink
//! keeps under a luminance of 0.20.
use super::plate::{CAPS, LEAN};
use crate::ctx::Ctx;
use crate::error::Result;
use crate::img::{self, Img};
use crate::svg;
use std::fmt::Write as _;

/// The ink on the caps, and on the plate behind them.
const CAP_INK: &str = "#727C86";
const PLATE_INK: &str = "#646E78";

const LAMP: &str = r#"<path d="M-1 -8 A9 8 0 0 0 -1 8 Z" stroke-width="1.7"/><path d="M3 -6 h8 M3 -2 h8 M3 2 h8 M3 6 h8 M7 -10 q3 5 0 10 q-3 5 0 10" stroke-width="1.5"/>"#;
const WIPER: &str = r#"<path d="M-12 3 Q0 -10 12 3 L8 8 Q0 1 -8 8 Z" stroke-width="1.6"/><path d="M0 5 L6 -6 M-6 -10 v2 M0 -13 v2 M6 -11 v2" stroke-width="1.5"/>"#;
const CAR: &str = r#"<path d="M-12 4 Q-11 -1 -5 -2 L-1 -6 H5 L9 -2 Q12 -1 12 4 Z" stroke-width="1.6"/><circle cx="-6" cy="5" r="2.4" stroke-width="1.5"/><circle cx="7" cy="5" r="2.4" stroke-width="1.5"/>"#;

/// Eight copies of a stroke round the symbol's middle.
fn spokes(path: &str, width: f32) -> String {
    (0..8)
        .map(|k| {
            format!(
                r#"<path d="{path}" transform="rotate({})" stroke-width="{width}"/>"#,
                45 * k
            )
        })
        .collect()
}

fn symbol(strokes: &str) -> String {
    format!(
        r#"<g transform="translate(0,1.5) scale(0.86)" fill="none" stroke="{CAP_INK}" stroke-linecap="round">{strokes}</g>"#
    )
}

fn word(text: &str, [x, y]: [f32; 2], size: f32, ink: &str) -> String {
    format!(
        r#"<text x="{x}" y="{y}" font-family="Michroma" font-size="{size}" fill="{ink}" text-anchor="middle">{text}</text>"#
    )
}

/// The print as an SVG over `frame` (x, y, width and height round the dial centre).
fn drawing([x, y, w, h]: [f32; 4]) -> String {
    let fan = format!(
        r#"<circle r="3" stroke-width="1.6"/><circle r="12.5" stroke-width="1.6"/>{}"#,
        spokes("M0 -4 Q4 -8 1 -11.5", 1.5)
    );
    let sun = format!(r#"<circle r="4.5" stroke-width="1.6"/>{}"#, spokes("M0 -8 v-4", 1.6));
    let left = [symbol(&fan), symbol(LAMP), symbol(WIPER)];
    let right = [symbol(CAR), word("AUTO", [0.0, 3.6], 8.8, CAP_INK), symbol(&sun)];
    let mut s =
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}">"#);
    for (side, symbols) in [(-1.0_f32, left), (1.0, right)] {
        for (i, ([cx, cy], on_cap)) in CAPS.into_iter().zip(symbols).enumerate() {
            let _ = write!(s, r#"<g transform="translate({},{cy})">{on_cap}</g>"#, cx * side);
            let above = [(cx + LEAN[0] + 2.0) * side, cy + LEAN[1] - 28.5];
            if side < 0.0 {
                s.push_str(&word("AUTO", above, 8.2, PLATE_INK));
            } else if i == 0 {
                s.push_str(&word("MODE", above, 8.2, PLATE_INK));
            }
        }
    }
    s.push_str("</svg>");
    s
}

/// Lays the print over `im`, a 1:1 picture of `frame`.
pub fn lay(ctx: &Ctx, im: &mut Img, frame: [f32; 4]) -> Result<()> {
    let fonts = ctx.abs("assets/fonts/michroma");
    let tree = svg::parse(drawing(frame).as_bytes(), &svg::options(&[&fonts]), "t50 print")?;
    let print = svg::render_into(&tree, im.w as u32, im.h as u32, 1.0, "t50 print")?;
    for y in 0..im.h {
        for x in 0..im.w {
            let a = print.get(x, y, 3);
            for ch in 0..3 {
                let (under, ink) = (
                    img::srgb_decode(im.get(x, y, ch)),
                    img::srgb_decode(print.get(x, y, ch)),
                );
                im.set(x, y, ch, img::srgb_encode(under + (ink - under) * a));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_switch_has_its_symbol_and_the_left_row_its_words() {
        let s = drawing([-744.0, -294.0, 1488.0, 608.0]);
        assert_eq!(s.matches(">AUTO<").count(), 4);
        assert_eq!(s.matches(">MODE<").count(), 1);
        for [x, y] in CAPS {
            for side in [-1.0, 1.0] {
                assert!(s.contains(&format!("translate({},{y})", x * side)), "{x} {y}");
            }
        }
    }

    #[test]
    fn the_symbols_stay_on_their_caps() -> Result<()> {
        let frame = [-744.0, -294.0, 1488.0, 608.0];
        let drawn = drawing(frame);
        let symbols: String = drawn
            .split("<text")
            .enumerate()
            .map(|(i, part)| {
                if i == 0 {
                    part
                } else {
                    part.split_once("</text>").map_or("", |(_, rest)| rest)
                }
            })
            .collect();
        let tree = svg::parse(symbols.as_bytes(), &svg::options(&[]), "t50 print")?;
        let print = svg::render_into(&tree, 1488, 608, 1.0, "t50 print")?;
        let mut lit = 0;
        for i in (0..1488 * 608).filter(|i| print.get(i % 1488, i / 1488, 3) > 0.02) {
            let (x, y) = ((i % 1488) as f32 + 0.5 + frame[0], (i / 1488) as f32 + 0.5 + frame[1]);
            let near = CAPS
                .iter()
                .map(|c| (x.abs() - c[0]).hypot(y - c[1]))
                .fold(f32::MAX, f32::min);
            assert!(near < 21.0, "print off its cap at {x} {y}");
            lit += 1;
        }
        assert!(lit > 1000, "{lit} px of print");
        let ink = [0x72, 0x7C, 0x86].map(|v: u8| img::srgb_decode(f32::from(v) / 255.0));
        assert!(img::luma(ink[0], ink[1], ink[2]) < 0.205);
        Ok(())
    }
}
