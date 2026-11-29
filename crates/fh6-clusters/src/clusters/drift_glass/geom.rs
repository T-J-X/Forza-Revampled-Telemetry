//! The zone table: every part's place in local 4K px round the cockpit anchor (1920, 1835),
//! from the v3 Penpot board (`BOARD.md`). The recipe `tools/asset-forge/src/recipes/
//! drift_glass.rs` renders its plates over the same rectangles.
use fh6_kit::{vec2, Rect, Vec2};

/// The cluster's geometry (cockpit only: the catalog lists no hood view).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Geom {
    /// Z1, the LED bar: centre y, the housing's size and corner radius, LED count, pitch, lens
    /// radius, and the frame its plate is rendered over (x, y, w, h).
    pub bar_cy: f32,
    pub bar_wh: Vec2,
    pub bar_r: f32,
    pub leds: usize,
    pub led_pitch: f32,
    pub lens_r: f32,
    pub bar_frame: [f32; 4],
    /// Z2, the gear: centre x, baseline, cap height and the widest the glyph may be.
    pub gear_x: f32,
    pub gear_base: f32,
    pub gear_cap: f32,
    pub gear_max_w: f32,
    /// Z3, the tiles: the angle tile's and the speed tile's left and right edges, the label
    /// baseline and cap, the rule's y, the value baseline and cap, the sub-line baseline and cap.
    pub angle_x: [f32; 2],
    pub speed_x: [f32; 2],
    pub label_base: f32,
    pub label_cap: f32,
    pub rule_y: f32,
    pub value_base: f32,
    pub value_cap: f32,
    pub sub_base: f32,
    pub sub_cap: f32,
    /// Z4, the judge's window: its rectangle, corner radius, rim, the car's centre, the scale
    /// (px per metre) and the frame its plates are rendered over.
    pub win: [f32; 4],
    pub win_r: f32,
    pub win_rim: f32,
    pub car_c: Vec2,
    pub px_per_m: f32,
    pub car_sprite: f32,
    pub win_frame: [f32; 4],
    /// Z5, the angle trace: its rectangle, the scale label cap and the caption's baseline.
    pub trace: [f32; 4],
    pub trace_label_cap: f32,
    pub trace_caption_base: f32,
    /// Z6, the result card: its left edge, the right edge of each column (PEAK, TIME, LEN,
    /// SCORE), the header, rule, LAST and BEST baselines and the caps.
    pub card_x: f32,
    pub card_cols: [f32; 4],
    pub card_head_base: f32,
    pub card_rule_y: f32,
    pub card_rows: [f32; 2],
    pub card_head_cap: f32,
    pub card_cap: f32,
    /// Z7, the logo zone.
    pub logo: [f32; 4],
}

/// The cockpit geometry.
pub(super) const COCKPIT: Geom = Geom {
    bar_cy: -291.0,
    bar_wh: vec2(1000.0, 48.0),
    bar_r: 7.0,
    leds: 15,
    led_pitch: 62.0,
    lens_r: 11.0,
    bar_frame: [-512.0, -321.0, 1024.0, 60.0],
    gear_x: 0.0,
    gear_base: -23.0,
    gear_cap: 210.0,
    gear_max_w: 300.0,
    angle_x: [-670.0, -250.0],
    speed_x: [250.0, 670.0],
    label_base: -207.0,
    label_cap: 18.0,
    rule_y: -195.0,
    value_base: -45.0,
    value_cap: 112.0,
    sub_base: -3.0,
    sub_cap: 21.0,
    win: [-290.0, 17.0, 580.0, 210.0],
    win_r: 10.0,
    win_rim: 5.0,
    car_c: vec2(0.0, 83.0),
    px_per_m: 22.0,
    car_sprite: 128.0,
    win_frame: [-300.0, 7.0, 600.0, 230.0],
    trace: [-670.0, 37.0, 340.0, 170.0],
    trace_label_cap: 13.0,
    trace_caption_base: 233.0,
    card_x: 320.0,
    card_cols: [440.0, 530.0, 620.0, 710.0],
    card_head_base: 57.0,
    card_rule_y: 67.0,
    card_rows: [123.0, 183.0],
    card_head_cap: 14.0,
    card_cap: 25.0,
    logo: [430.0, -310.0, 240.0, 38.0],
};

/// A `[x, y, w, h]` array as a rectangle.
pub(super) fn rect(r: [f32; 4]) -> Rect {
    Rect::from_xywh(r[0], r[1], r[2], r[3])
}

impl Geom {
    /// The centre of LED `i` (0 = the left end).
    pub fn led_c(&self, i: usize) -> Vec2 {
        vec2((i as f32 - (self.leds as f32 - 1.0) * 0.5) * self.led_pitch, self.bar_cy)
    }

    /// The housing's rectangle.
    pub fn bar_rect(&self) -> Rect {
        Rect::from_center_size(vec2(0.0, self.bar_cy), self.bar_wh)
    }

    /// Everything the cluster draws (for the envelope test and the fit).
    pub fn bounds(&self) -> Rect {
        let mut r = rect(self.bar_frame);
        for z in [self.win_frame, self.trace, self.logo] {
            r = r.union(rect(z));
        }
        r.union(Rect::from_xywh(
            self.angle_x[0],
            self.label_base - self.label_cap,
            self.card_cols[3] - self.angle_x[0],
            self.trace_caption_base - self.label_base + self.label_cap,
        ))
    }
}

/// The scale and offset that fit the cluster inside `envelope` (identity when it already fits).
pub(super) fn fit(g: &Geom, envelope: Rect) -> (f32, Vec2) {
    let b = g.bounds();
    if envelope.contains(b.min) && envelope.contains(b.max) {
        return (1.0, Vec2::ZERO);
    }
    let k = (envelope.width() / b.width().max(1.0)).min(envelope.height() / b.height().max(1.0));
    if !k.is_finite() || k <= 0.0 {
        return (1.0, Vec2::ZERO);
    }
    let k = k.min(1.0);
    (k, envelope.center() - b.center() * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_stays_inside_the_cockpit_envelope() {
        // Cockpit envelope: 1440 x 560 from (-720, -320).
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        let b = COCKPIT.bounds();
        assert!(env.contains(b.min) && env.contains(b.max), "{b:?}");
    }

    #[test]
    fn the_leds_are_symmetric_and_fit_the_housing() {
        let g = &COCKPIT;
        assert!((g.led_c(0).x + g.led_c(g.leds - 1).x).abs() < 1e-3);
        assert!(g.led_c(g.leds / 2).x.abs() < 1e-3, "the centre LED sits on X 1920");
        let half = g.bar_wh.x * 0.5;
        assert!(g.led_c(g.leds - 1).x + g.lens_r + 3.0 < half);
    }

    #[test]
    fn the_car_and_its_sprite_fit_the_window() {
        let g = &COCKPIT;
        let w = rect(g.win);
        assert!(w.contains(g.car_c));
        assert!(g.car_c.y - g.car_sprite * 0.5 >= w.min.y - g.car_sprite * 0.25);
    }

    #[test]
    fn the_fit_is_the_identity_inside_the_envelope() {
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        assert_eq!(fit(&COCKPIT, env), (1.0, Vec2::ZERO));
        let (k, _) = fit(&COCKPIT, Rect::from_xywh(-360.0, -160.0, 720.0, 280.0));
        assert!(k < 1.0 && k > 0.4);
    }
}
