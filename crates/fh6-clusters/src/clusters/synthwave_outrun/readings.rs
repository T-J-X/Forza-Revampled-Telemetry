//! R4 CRT lettering in horizon coordinates. The plate, the bezel's reflected
//! image and the user badge belong to their own passes. The four live fields
//! never inherit the dimmer for the fixed writing.

use super::scene::{Finish, Phosphor};
use super::tube::Tube;
use super::{band_stops, SynthwaveOutrun, CHROME_SLIDE, GEAR_SLANT, SPEED_SLANT};
use crate::common::face_light::{self, FaceLight};
use fh6_kit::{vec2, Align, Color, Gradient, Painter, SpeedUnit, TextStyle, VAlign, Vec2};

const MPH: u32 = 0xffc478;
const ODO: u32 = 0xcba36d;
const LAP: u32 = 0xb8b6c2;
const DISTANCE: u32 = 0xf7c682;
const TIME: u32 = 0xd9dbe7;

/// Source 15 supplies the amber speed unit and the two end labels. The
/// odometer replaces SCORE. Scale the measured ink in linear light before
/// the beam writes it. No second gain on the intensity of the screen.
pub(super) fn print(face: FaceLight, phosphor: Phosphor, code: u32) -> Color {
    let c = phosphor.show(Color::rgb_u32(code));
    let y = c.luminance();
    if y <= face_light::STILL_DARK {
        return c;
    }
    c.intensity(face_light::print(face, y.min(0.75)) / y)
}

/// All positions include the bowed screen's optical offset just once,
/// when its caller translates to the horizon.
#[derive(Copy, Clone)]
struct Grid {
    gear: f32,
    speed: f32,
    right: f32,
    edge: f32,
    base: f32,
}

impl Grid {
    fn layout(hood: bool) -> Self {
        if hood {
            Self {
                gear: 136.,
                speed: 88.,
                right: 626.,
                edge: 732.,
                base: 156.,
            }
        } else {
            Self {
                gear: 208.,
                speed: 104.,
                right: 620.,
                edge: 604.,
                base: 196.,
            }
        }
    }

    fn gear(self) -> Vec2 {
        vec2(-0.08 * self.gear, 16. + self.gear)
    }
    fn number(self) -> Vec2 {
        vec2(self.right - 13., self.speed * 0.5)
    }
    fn unit(self) -> Vec2 {
        vec2(self.right, self.speed * 0.5 + 36.)
    }
}

fn finish(ink: Phosphor, finish: Finish, grid: Grid, angle: f32, flat: Color) -> Gradient {
    let shift = grid.speed * CHROME_SLIDE * angle.clamp(-1., 1.);
    let x = grid.number().x - grid.speed;
    let y = grid.number().y;
    let mut g = Gradient::linear(vec2(x + shift, -y), vec2(x - shift, y));
    for (t, c) in band_stops(finish, 0.5, flat) {
        g = g.stop(t, ink.show(c));
    }
    g
}

impl Tube {
    /// Reserve one to three fixed cells, even through 99 to 100. Use
    /// exactly that width for the break in the four-pixel horizon.
    pub fn cells(value: i64) -> usize {
        match value {
            ..=9 => 1,
            10..=99 => 2,
            _ => 3,
        }
    }

    pub fn primary(self, p: &mut Painter<'_>, dash: &SynthwaveOutrun) {
        let grid = Grid::layout(self.hood);
        let tint = |code| self.phosphor.show(Color::rgb_u32(code));
        let gear = if self.beam.shift || self.beam.held {
            0xffffff
        } else {
            0xf7f9ff
        };
        let mut style = TextStyle::new(dash.faces.gear, grid.gear)
            .paint(tint(gear))
            .align(Align::Center, VAlign::Baseline);
        style.slant = GEAR_SLANT;
        p.text(grid.gear(), dash.sig.gear.label(), &style);

        let at = grid.number();
        let mut style = TextStyle::new(dash.faces.speed, grid.speed)
            .align(Align::Right, VAlign::Baseline)
            .tabular();
        style.slant = SPEED_SLANT;
        let value = dash.speed.value().clamp(0, 999);
        let key = style.paint(tint(0x080516));
        // Four-pixel key under the chrome, with no repeated number
        // visible through the edges at the horizon split.
        for d in [vec2(-4., 0.), vec2(4., 0.), vec2(0., -4.), vec2(0., 4.)] {
            p.number(at + d, value, 3, &key, None);
        }
        let coat = finish(
            self.phosphor,
            dash.opts.chrome,
            grid,
            dash.parallax(),
            dash.pal.shift.text_safe(),
        );
        p.number(at, value, 3, &style.paint(coat), None);
    }

    // Fixed and live runs are written separately. The latter use the same
    // colours in every dimmer mode. Laying out the labels with the width of
    // the current value keeps the right end fixed when a minute rolls over.
    pub fn counters(self, p: &mut Painter<'_>, dash: &SynthwaveOutrun, pass: Pass) {
        let grid = Grid::layout(self.hood);
        let tint = |code| self.phosphor.show(Color::rgb_u32(code));
        let mark = |code| print(dash.face, self.phosphor, code);
        let fixed = TextStyle::new(dash.faces.hud, 36.).align(Align::Left, VAlign::Baseline);
        let live = fixed.tabular();
        let left = vec2(-grid.edge, grid.base);
        let right = vec2(grid.edge, grid.base);
        let distance = dash.counters.distance(dash.sig.unit);
        let d = distance.as_str();
        let (number, unit) = d.split_once(' ').unwrap_or((d, ""));
        let x = left.x + p.measure("ODO ", &fixed).width;
        let (label, value) = dash.counters.right();
        let v = value.as_str();
        let at = vec2(right.x - p.measure(v, &live).width, right.y);
        match pass {
            Pass::Labels => {
                let mut mph = TextStyle::new(dash.own_faces.speed, 20.)
                    .paint(mark(MPH))
                    .align(Align::Right, VAlign::Baseline);
                mph.slant = SPEED_SLANT;
                p.text(
                    grid.unit(),
                    match dash.sig.unit {
                        SpeedUnit::Kmh => "km/h",
                        SpeedUnit::Mph => "MPH",
                    },
                    &mph,
                );
                p.text(left, "ODO", &fixed.paint(mark(ODO)));
                let end = x + p.measure(number, &live).width + p.measure(" ", &fixed).width;
                p.text(vec2(end, left.y), unit, &fixed.paint(mark(ODO)));
                if label == "LAP" {
                    let offset = p.measure("LAP ", &fixed).width;
                    p.text(vec2(at.x - offset, at.y), "LAP", &fixed.paint(mark(LAP)));
                }
            }
            Pass::Values => {
                p.text(vec2(x, left.y), number, &live.paint(tint(DISTANCE)));
                // In free roam the board shows power and its unit alone.
                p.text(at, v, &live.paint(tint(if label == "LAP" { TIME } else { 0xdedfec })));
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Pass {
    Labels,
    Values,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_print_uses_the_global_curve_in_linear_light() {
        for (code, target) in [(MPH, 0.62096), (ODO, 0.39995), (LAP, 0.47541)] {
            let p22 = print(FaceLight::Real, Phosphor::P22, code);
            assert!((p22.luminance() - target).abs() < 0.0002);
            assert_eq!(p22.to_array(), Color::rgb_u32(code).to_array());
            for glass in [Phosphor::P22, Phosphor::P31, Phosphor::P1, Phosphor::P3] {
                let [real, dim, dark] = [FaceLight::Real, FaceLight::Dim, FaceLight::Dark]
                    .map(|light| print(light, glass, code).luminance());
                assert!(real > dim && dim > dark && real < 0.75);
                assert!((dark - 0.195).abs() < 0.0001);
                assert!((dim * dim - real * dark).abs() < 0.0001);
            }
        }
    }

    #[test]
    fn reading_positions_follow_the_approved_horizon_on_both_screens() {
        for hood in [true, false] {
            let g = Grid::layout(hood);
            let (bottom, start, baseline, edge) = if hood {
                (152., 44., 156., 732.)
            } else {
                (224., 52., 196., 604.)
            };
            assert_eq!(g.gear().y, bottom);
            assert_eq!(g.number().y, start);
            assert_eq!(g.unit().y - 20. - start, 16.);
            assert_eq!(g.base, baseline);
            assert_eq!(g.edge, edge);
        }
        let cases = [0, 1, 9, 10, 11, 99, 100, 999].map(Tube::cells);
        assert_eq!(cases, [1, 1, 1, 2, 2, 2, 3, 3]);
    }
}
