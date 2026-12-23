//! The middle of the dash: the gear with its shift cursors or limiter marks, the speed, and the name.
use super::geom::{hero, index};
use super::gg_view::speed_word;
use super::ink::digits;
use super::revs::Beside;
use super::Frame;
use fh6_kit::{logo, vec2, Align, Color, Gear, Logo, Painter, Rect, Shape};

/// Neutral shows this share of the ink's light.
const NEUTRAL: f32 = 0.60;

/// The gear's colour: neutral is dimmer than a gear, and reverse is red.
fn gear_ink(gear: Gear, live: Color, warning: Color) -> Color {
    match gear {
        Gear::Reverse => warning,
        Gear::Neutral => live.intensity(NEUTRAL),
        Gear::Forward(_) => live,
    }
}

/// Draws the gear, the speed and the logo zone.
pub(super) fn draw(p: &mut Painter<'_>, f: &Frame<'_>, name: &Logo) {
    let (session, inks, faces) = (f.session, f.inks, &f.faces);
    let gear = gear_ink(session.gear.gear(), inks.live, inks.warning);
    let cap = faces.gear.cap(hero::GEAR_CAP);
    session
        .gear
        .draw_with(p, vec2(0.0, hero::GEAR_Y), faces.gear.font, cap, gear);
    let [x, w, top, h] = hero::CURSOR;
    match session.revs.beside_gear() {
        Beside::Nothing => {}
        Beside::Cursors => {
            for side in [-x, x] {
                let cursor = Rect::from_xywh(side - w * 0.5, top, w, h);
                p.fill(&Shape::rect(cursor), inks.live);
            }
        }
        Beside::Marks => {
            let [apex, base, half] = hero::INDEX;
            for side in [-1.0, 1.0] {
                let points = index(top + h * 0.5, [side * apex, side * base, half], true);
                p.fill(&Shape::Polygon { points: &points }, inks.live);
            }
        }
    }

    let speed = digits(session.speed.value(), 0);
    let [y, cap] = hero::SPEED;
    faces
        .speed
        .figure(p, [0.0, y], speed.as_str(), cap, inks.live, Align::Center);
    let [y, cap] = hero::UNIT;
    let unit = speed_word(session.signals().unit);
    faces.print.text(p, [0.0, y], unit, cap, inks.print, Align::Center);

    let style = logo::LogoStyle {
        tint: inks.print,
        text: inks.print.into(),
        cap: faces.print.cap(hero::LOGO_CAP),
        tracking: 0.0,
        ..logo::LogoStyle::new(faces.print.font)
    };
    logo::draw(p, super::geom::rect(hero::LOGO), name, &style);
}
