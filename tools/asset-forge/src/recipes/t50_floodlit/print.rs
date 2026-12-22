//! The print on the switches, drawn after the car (`ref_08_interior_ref.jpg`, the driver's eye, and
//! `ref_09_details_ref.jpg`) and laid over the rendered housing. It is white paint in the housing's
//! own light and never changes, so its ink stays at a luminance of 0.20 and under.
use super::plate::{CAPS, LEAN};
use super::sculpt::{lerp, polar, P2};
use crate::ctx::Ctx;
use crate::error::Result;
use crate::img::{self, Img};
use crate::svg;
use std::fmt::Write as _;

/// The ink on the caps, and on the plate behind them.
const CAP_INK: &str = "#727C86";
const PLATE_INK: &str = "#646E78";

/// The left switches' symbols: the rear fan, the rear fog lamp, the wiper with its washer.
const FAN: &str = r##"<circle r="11" stroke-width="1.4"/><circle r="1.9" fill="#727C86" stroke="none"/>"##;
const BLADE: &str = "M0 -2.4 Q2.7 -5.4 1.5 -9.4";
const FOG: &str = r#"<path d="M-1.4 -7.6 A8.4 7.6 0 0 0 -1.4 7.6 Z" stroke-width="1.5"/><path d="M2.2 -5 h8.4 M2.2 0 h8.4 M2.2 5 h8.4 M6.2 -8 q2.4 2.7 0 5.3 q-2.4 2.7 0 5.3 q2.4 2.7 0 5.3" stroke-width="1.3"/>"#;
const SCREEN: &str = r#"<path d="M-10.4 -2.6 Q0 -8.4 10.4 -2.6 L6.7 7.6 Q0 4 -6.7 7.6 Z" stroke-width="1.4"/>"#;
const WASH: &str = r#"<path d="M0 8.6 L-5 -2.4" stroke-width="1.4"/><path d="M1.2 1.6 V-7 M1.2 -7 Q0.6 -11.6 -3.6 -11.2 M1.2 -7 Q1.8 -11.6 6 -11.2" stroke-width="1.2" stroke-dasharray="2.1 1.7" stroke-linecap="butt"/>"#;
/// The right ones': the car with its air going round, and the heated screen. `AUTO` is lettering.
const CAR: &str = r##"<path d="M-17 2.4 C-12 0.6 -7.5 -0.6 -4.5 -2.9 C-2 -4.8 2.5 -5.2 6 -4.4 C10 -3.4 13.5 -2.6 16.4 -2.4 L16.8 3.4 L13.6 4.2 A3 3 0 0 0 7.8 4.2 L-7.6 4.2 A3 3 0 0 0 -13.4 4.2 L-16 4 Z" fill="#727C86" stroke="none"/><path d="M-1.6 0.9 A2.6 1.8 0 1 1 2.6 0.7 M1.3 -0.3 L2.7 0.9 L4 -0.4" stroke="#0B0C0E" stroke-width="0.9"/>"##;
const HEATED: &str = r#"<path d="M-3.8 3.4 q-1.7 -1.8 0 -3.6 q1.7 -1.8 0 -3.6 M0 2.8 q-1.7 -1.8 0 -3.6 q1.7 -1.8 0 -3.6 M3.8 3.4 q-1.7 -1.8 0 -3.6 q1.7 -1.8 0 -3.6" stroke-width="1.2"/>"#;
/// On the right plate: the blower, the heat and where the air goes.
const VANE: &str =
    r##"<path d="M0 -0.4 C-2.4 -1.6 -2.2 -4.6 0.4 -4.6 C2.4 -4.6 2 -2.2 0 -0.4 Z" fill="#646E78" stroke="none"/>"##;
const HEAT: &str = r#"<path d="M-1.6 3.4 q-1.4 -1.7 0 -3.4 q1.4 -1.7 0 -3.4 M1.6 3.4 q-1.4 -1.7 0 -3.4 q1.4 -1.7 0 -3.4" stroke-width="1"/>"#;
const SEAT: &str = r##"<circle cx="-1.6" cy="-3.6" r="1.1" fill="#646E78" stroke="none"/><path d="M-1.9 -1.6 L-0.9 2 H2.4 L3.4 4.4" stroke-width="1.2"/>"##;

/// `strokes` in `ink` round `at`.
fn drawn([x, y]: P2, ink: &str, strokes: &str) -> String {
    format!(
        r#"<g transform="translate({x:.2},{y:.2})" fill="none" stroke="{ink}" stroke-linecap="round" stroke-linejoin="round">{strokes}</g>"#
    )
}

/// `count` copies of `strokes` round the middle, the first turned by `from` degrees.
fn round(count: usize, from: f32, strokes: &str) -> String {
    (0..count)
        .map(|k| {
            format!(
                r#"<g transform="rotate({:.1})">{strokes}</g>"#,
                from + 360.0 * k as f32 / count as f32
            )
        })
        .collect()
}

fn word(text: &str, [x, y]: P2, size: f32, ink: &str) -> String {
    format!(
        r#"<text x="{x:.2}" y="{y:.2}" font-family="Michroma" font-size="{size}" fill="{ink}" stroke="{ink}" stroke-width="0.35" text-anchor="middle">{text}</text>"#
    )
}

/// A scale that widens from a point: from `a0` to `a1` degrees round a switch's foot, 27 px out and
/// up to 7 px wide, with `rungs` across it.
fn scale(a0: f32, a1: f32, rungs: usize) -> String {
    let at = |u: f32, wide: f32| polar(27.0 + 7.0 * u.sqrt() * wide, lerp(a0, a1, u));
    let mut d = String::new();
    for (i, [x, y]) in (0..=24)
        .map(|k| at(k as f32 / 24.0, 1.0))
        .chain((0..=24).rev().map(|k| at(k as f32 / 24.0, 0.0)))
        .enumerate()
    {
        let _ = write!(d, "{}{x:.2} {y:.2}", if i == 0 { 'M' } else { 'L' });
    }
    d.push('Z');
    for k in 1..=rungs {
        let u = k as f32 / (rungs + 1) as f32;
        let ([x, y], [v, w]) = (at(u, 0.0), at(u, 1.0));
        let _ = write!(d, "M{x:.2} {y:.2}L{v:.2} {w:.2}");
    }
    drawn([0.0, 0.0], PLATE_INK, &format!(r#"<path d="{d}" stroke-width="0.9"/>"#))
}

/// The symbols on the caps, `side` -1 for the left row and 1 for the right one.
fn on_caps(side: f32) -> [String; 3] {
    let symbol = |strokes: &str| drawn([0.0, 1.8], CAP_INK, strokes);
    if side < 0.0 {
        let blade = format!(r#"<path d="{BLADE}" stroke-width="1.15"/>"#);
        [
            symbol(&format!("{FAN}{}", round(12, 0.0, &blade))),
            symbol(FOG),
            symbol(&format!("{SCREEN}{WASH}")),
        ]
    } else {
        [
            symbol(CAR),
            word("AUTO", [0.0, 4.6], 8.8, CAP_INK),
            symbol(&format!("{SCREEN}{HEATED}")),
        ]
    }
}

/// The print round the switches' feet.
fn on_plates(side: f32) -> [String; 3] {
    let auto = word("AUTO", [-2.0, -28.2], 7.0, PLATE_INK);
    let mark = |r: f32, deg: f32, strokes: &str| drawn(polar(r, deg), PLATE_INK, strokes);
    if side < 0.0 {
        let steps: String = [("1", 52.0), ("2", 80.0), ("3", 108.0)]
            .map(|(n, deg)| {
                let [x, y] = polar(30.5, deg);
                word(n, [x, y + 2.3], 6.2, PLATE_INK)
            })
            .concat();
        [format!("{auto}{steps}"), auto.clone(), auto]
    } else {
        [
            mark(32.0, 8.0, &round(4, 20.0, VANE)) + &scale(-104.0, -14.0, 3),
            mark(31.5, 6.0, HEAT) + &scale(-150.0, -14.0, 4),
            mark(31.5, -26.0, SEAT) + &mark(31.5, 14.0, SEAT),
        ]
    }
}

/// Both rows' `print`, each piece moved to its switch: the caps' tops, or their `feet`.
fn rows(print: fn(f32) -> [String; 3], feet: bool) -> String {
    let mut s = String::new();
    for side in [-1.0_f32, 1.0] {
        for ([x, y], piece) in CAPS.into_iter().zip(print(side)) {
            let [x, y] = if feet { [x + LEAN[0], y + LEAN[1]] } else { [x, y] };
            let _ = write!(s, r#"<g transform="translate({},{y})">{piece}</g>"#, x * side);
        }
    }
    s
}

/// `print` as a picture of `frame` (x, y, width and height round the dial centre) at 1:1.
fn picture(print: &str, [x, y, w, h]: [f32; 4], opt: &resvg::usvg::Options<'_>) -> Result<Img> {
    let text = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}">{print}</svg>"#
    );
    let tree = svg::parse(text.as_bytes(), opt, "t50 print")?;
    svg::render_into(&tree, w as u32, h as u32, 1.0, "t50 print")
}

/// Lays the print over `im`, a 1:1 picture of `frame`.
pub fn lay(ctx: &Ctx, im: &mut Img, frame: [f32; 4]) -> Result<()> {
    let fonts = ctx.abs("assets/fonts/michroma");
    let print = rows(on_plates, true) + &rows(on_caps, false);
    let print = picture(&print, frame, &svg::options(&[&fonts]))?;
    for y in 0..im.h.min(print.h) {
        for x in 0..im.w.min(print.w) {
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

    const FRAME: [f32; 4] = [-744.0, -294.0, 1488.0, 608.0];

    /// Every px of `print` that holds ink, lettering left out: a machine without the font still
    /// draws the same symbols.
    fn ink(print: &str) -> Result<Vec<P2>> {
        let symbols: String = print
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
        let im = picture(&symbols, FRAME, &svg::options(&[]))?;
        Ok((0..im.w * im.h)
            .filter(|i| im.get(i % im.w, i / im.w, 3) > 0.05)
            .map(|i| [(i % im.w) as f32 + 0.5 + FRAME[0], (i / im.w) as f32 + 0.5 + FRAME[1]])
            .collect())
    }

    #[test]
    fn every_symbol_stands_on_its_own_cap() -> Result<()> {
        let ink = ink(&rows(on_caps, false))?;
        for side in [-1.0, 1.0] {
            for (i, c) in CAPS.iter().enumerate() {
                let on = ink
                    .iter()
                    .filter(|p| (p[0] - c[0] * side).hypot(p[1] - c[1]) < 20.8)
                    .count();
                // The right row's second cap wears a word.
                assert!(
                    on > 100 || (side > 0.0 && i == 1),
                    "{on} px of ink on cap {i} at side {side}"
                );
            }
        }
        let off = |p: &&P2| CAPS.iter().all(|c| (p[0].abs() - c[0]).hypot(p[1] - c[1]) >= 20.8);
        assert_eq!(ink.iter().find(off), None, "ink off the caps' recessed faces");
        Ok(())
    }

    #[test]
    fn the_plates_print_lies_between_the_grip_and_the_plates_edge() -> Result<()> {
        let ink = ink(&rows(on_plates, true))?;
        assert!(ink.len() > 300, "{} px of ink", ink.len());
        for [x, y] in ink {
            let foot = CAPS
                .iter()
                .map(|c| (x.abs() - c[0] - LEAN[0]).hypot(y - c[1] - LEAN[1]))
                .fold(f32::MAX, f32::min);
            assert!((24.0..40.0).contains(&foot), "ink {foot} px from a foot at {x} {y}");
        }
        Ok(())
    }

    #[test]
    fn the_words_are_the_cars_own() {
        let print = rows(on_plates, true) + &rows(on_caps, false);
        assert_eq!(print.matches(">AUTO<").count(), 4);
        assert!([">1<", ">2<", ">3<"].iter().all(|n| print.matches(n).count() == 1));
    }

    #[test]
    fn the_ink_is_dim_enough_to_stand_still() {
        for ink in [CAP_INK, PLATE_INK] {
            let at = |k: usize| u8::from_str_radix(&ink[k..k + 2], 16).map_or(1.0, |v| f32::from(v) / 255.0);
            assert!(img::luma(at(1), at(3), at(5)) < 0.205, "{ink}");
        }
    }
}
