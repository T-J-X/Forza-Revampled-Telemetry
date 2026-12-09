//! The zone table: every part's place in local 4K px round the cockpit anchor (1920, 1835),
//! read from the v3 Penpot board (`BOARD.md`, page `07 · DriftGlass`). Type is set by the
//! board's font sizes (em, px): the cap height is the size times the face's cap ratio, so a
//! fallback face keeps the board's proportions. The recipe `tools/asset-forge/src/recipes/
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
    /// Z2, the gear: centre x, baseline, size and the widest the glyph may be.
    pub gear_x: f32,
    pub gear_base: f32,
    pub gear_size: f32,
    pub gear_max_w: f32,
    /// Z3, the tiles: the angle tile's and the speed tile's left and right edges; the label's
    /// baseline and size, the rule's y, the value's baseline and size, the sub-line's baseline
    /// and size.
    pub angle_x: [f32; 2],
    pub speed_x: [f32; 2],
    pub label_base: f32,
    pub label_size: f32,
    pub rule_y: f32,
    pub value_base: f32,
    pub value_size: f32,
    pub sub_base: f32,
    pub sub_size: f32,
    /// Z4, the judge's window: its rectangle, corner radius, the car's centre, the scale (px per
    /// metre), the car sprite's side, the frame its plates are rendered over, and the travel
    /// arrow (centre x, top, bottom, half width).
    pub win: [f32; 4],
    pub win_r: f32,
    pub car_c: Vec2,
    pub px_per_m: f32,
    pub car_sprite: f32,
    pub win_frame: [f32; 4],
    pub arrow: [f32; 4],
    /// Z5, the angle trace: its rectangle, the scale labels' right edge, baselines (R 90, 0,
    /// L 90) and size, and the caption's baseline and size.
    pub trace: [f32; 4],
    pub scale_right: f32,
    pub scale_base: [f32; 3],
    pub scale_size: f32,
    pub caption_base: f32,
    pub caption_size: f32,
    /// Z6, the result card: its left edge, the right edge of each column (PEAK, TIME, LEN,
    /// SCORE), the header's baseline, the rule's y and right end, the LAST and BEST baselines,
    /// the sizes, and the driver's name line above it.
    pub card_x: f32,
    pub card_cols: [f32; 4],
    pub card_head_base: f32,
    pub card_rule_y: f32,
    pub card_rows: [f32; 2],
    pub card_head_size: f32,
    pub card_label_size: f32,
    pub card_size: f32,
    pub name_base: f32,
    /// Z7, the logo zone (right-aligned to its right edge) and the wordmark's size.
    pub logo: [f32; 4],
    pub logo_size: f32,
}

/// The cockpit geometry (board `DriftGlass_04_drift_braking · v3` and its siblings).
pub(super) const COCKPIT: Geom = Geom {
    bar_cy: -291.0,
    bar_wh: vec2(1000.0, 48.0),
    bar_r: 7.0,
    leds: 15,
    led_pitch: 62.0,
    lens_r: 11.0,
    bar_frame: [-512.0, -320.0, 1024.0, 58.0],
    gear_x: 0.0,
    gear_base: -23.0,
    gear_size: 300.0,
    gear_max_w: 300.0,
    angle_x: [-670.0, -250.0],
    speed_x: [250.0, 670.0],
    label_base: -207.0,
    label_size: 26.0,
    rule_y: -195.0,
    value_base: -45.0,
    value_size: 160.0,
    sub_base: -3.0,
    sub_size: 30.0,
    win: [-290.0, 17.0, 580.0, 210.0],
    win_r: 10.0,
    car_c: vec2(0.0, 83.0),
    px_per_m: 22.0,
    car_sprite: 128.0,
    win_frame: [-300.0, 7.0, 600.0, 230.0],
    arrow: [0.0, 23.0, 49.0, 6.0],
    trace: [-670.0, 37.0, 340.0, 170.0],
    scale_right: -678.0,
    scale_base: [51.0, 128.0, 207.0],
    scale_size: 18.0,
    caption_base: 233.0,
    caption_size: 20.0,
    card_x: 290.0,
    card_cols: [410.0, 500.0, 590.0, 680.0],
    card_head_base: 57.0,
    card_rule_y: 67.0,
    card_rows: [123.0, 183.0],
    card_head_size: 20.0,
    card_label_size: 22.0,
    card_size: 36.0,
    name_base: 30.0,
    logo: [516.0, -309.0, 154.0, 36.0],
    logo_size: 22.0,
};

/// A `[x, y, w, h]` array as a rectangle.
pub(super) fn rect(r: [f32; 4]) -> Rect {
    Rect::from_xywh(r[0], r[1], r[2], r[3])
}

impl Geom {
    /// The centre of LED `i` (0 = the left end).
    pub fn led_c(&self, i: usize) -> Vec2 {
        vec2(
            (i as f32 - (self.leds as f32 - 1.0) * 0.5) * self.led_pitch,
            self.bar_cy,
        )
    }

    /// The housing's rectangle.
    pub fn bar_rect(&self) -> Rect {
        Rect::from_center_size(vec2(0.0, self.bar_cy), self.bar_wh)
    }

    /// Everything the cluster draws (for the envelope test and the fit): the plates, the trace
    /// with its scale labels (about 30 px wide at the left), the tiles, the card and the logo.
    pub fn bounds(&self) -> Rect {
        let mut r = rect(self.bar_frame);
        for z in [self.win_frame, self.trace, self.logo] {
            r = r.union(&rect(z));
        }
        let top = self.label_base - self.label_size;
        let left = self.scale_right - 32.0;
        r.union(&Rect::from_xywh(
            left,
            top,
            self.card_cols[3].max(self.speed_x[1]) - left,
            self.caption_base + 5.0 - top,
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

    /// The cockpit envelope: 1440 x 560 from (1200, 1515), round the anchor (1920, 1835).
    fn envelope() -> Rect {
        Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0)
    }

    #[test]
    fn everything_stays_inside_the_cockpit_envelope() {
        let b = COCKPIT.bounds();
        assert!(envelope().contains(b.min) && envelope().contains(b.max), "{b:?}");
    }

    #[test]
    fn the_leds_are_symmetric_and_fit_the_housing() {
        let g = &COCKPIT;
        assert!((g.led_c(0).x + g.led_c(g.leds - 1).x).abs() < 1e-3);
        assert!(g.led_c(g.leds / 2).x.abs() < 1e-3, "the centre LED sits on X 1920");
        assert!(g.led_c(g.leds - 1).x + g.lens_r + 3.0 < g.bar_wh.x * 0.5);
    }

    #[test]
    fn the_logo_zone_clears_the_bar_and_ends_on_the_speed_tile_edge() {
        let g = &COCKPIT;
        let logo = rect(g.logo);
        assert!(logo.min.x > rect(g.bar_frame).max.x);
        assert!((logo.max.x - g.speed_x[1]).abs() < 1e-3);
        assert!((logo.center().y - g.bar_cy).abs() < 1e-3, "centred on the bar's line");
    }

    #[test]
    fn the_card_clears_the_window_and_the_trace_clears_the_window() {
        let g = &COCKPIT;
        assert!(g.card_x > rect(g.win_frame).max.x - 12.0);
        assert!(rect(g.trace).max.x < rect(g.win_frame).min.x);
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
        assert_eq!(fit(&COCKPIT, envelope()), (1.0, Vec2::ZERO));
        let (k, _) = fit(&COCKPIT, Rect::from_xywh(-360.0, -160.0, 720.0, 280.0));
        assert!(k < 1.0 && k > 0.4);
    }
}
