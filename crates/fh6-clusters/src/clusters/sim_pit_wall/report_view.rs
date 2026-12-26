//! The channel report as it is drawn: what each channel reads now and the most it has held, under
//! the heads on the clamp bar.
use super::geom::report as at;
use super::ink::digits;
use super::{dashes, Frame};
use fh6_kit::{Align, Axis, Painter, Rect, Shape};

/// A swatch's opacity on the board.
const SWATCH: f32 = 0.45;

/// Draws the heads and the rows.
pub(super) fn draw(p: &mut Painter<'_>, f: &Frame<'_>) {
    let (inks, faces) = (f.inks, &f.faces);
    for (text, x, align) in [
        ("CHANNEL", at::SWATCH_X, Align::Left),
        ("LIVE", at::LIVE_X, Align::Right),
        ("MAX", at::MAX_X, Align::Right),
    ] {
        faces
            .print
            .text(p, [x, at::HEAD_Y], text, at::HEAD_CAP, inks.print, align);
    }
    let [label_cap, unit_cap, live_cap, max_cap] = at::CAPS;
    let rows = f.session.rows();
    for (i, (row, color)) in rows.iter().zip(inks.channels).enumerate() {
        let Some(row) = row else { continue };
        let base = at::ROW_Y + at::PITCH * i as f32;
        if i > 0 {
            let y = base - at::PITCH + at::RULE;
            let rule = Rect::from_xywh(at::SWATCH_X, y - 0.5, at::MAX_X - at::SWATCH_X, 1.0);
            dashes(p, rule, Axis::Horizontal, [1.0, 3.0], inks.rule);
        }
        let swatch = Rect::from_xywh(at::SWATCH_X, base - at::SWATCH_UP, at::SWATCH, at::SWATCH);
        p.fill(&Shape::rect(swatch), super::ink::faint(color, SWATCH));
        let words = base - at::LABEL_UP;
        faces
            .row
            .text(p, [at::LABEL_X, words], row.label, label_cap, inks.print, Align::Left);
        faces
            .row
            .text(p, [at::UNIT_X, words], row.unit, unit_cap, inks.print, Align::Left);
        let live = digits(row.live, row.decimals);
        faces
            .live
            .figure(p, [at::LIVE_X, base], live.as_str(), live_cap, inks.live, Align::Right);
        let max = digits(row.max, row.decimals);
        faces
            .numeral
            .figure(p, [at::MAX_X, base], max.as_str(), max_cap, inks.print, Align::Right);
    }
}
