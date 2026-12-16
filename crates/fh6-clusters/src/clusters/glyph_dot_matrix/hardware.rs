//! The rendered hardware from `assets/clusters/glyph_dot_matrix/` (recipe
//! `tools/asset-forge/src/recipes/glyph_dot_matrix.rs`): the lamp strip, the gear's epoxy module,
//! the HDSP speed package and the bar strip, each rendered unlit at two key-light azimuths
//! (−160° and −110°) and cross-faded by the virtual light, plus the ComfyUI filter sheet. Every
//! part has a procedural fallback, drawn when its file is missing.
use super::geom::{self, rect};
use fh6_kit::cluster::Setup;
use fh6_kit::{BlendMode, Color, ImageId, ImagePaint, Painter, Rect, Shape, Stroke, Vec2};

/// The two key azimuths of every part (degrees, screen convention).
const AZ_A: f32 = -160.0;
const AZ_B: f32 = -110.0;
/// The margin the recipe renders around each part (local px).
const MARGIN: f32 = 6.0;
/// The filter sheet's tile size in local px (the 1024 px master at 2 px per local px).
const FILTER_TILE: f32 = 512.0;

/// One rendered part: its two light renders and the zone it covers.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Part {
    a: Option<ImageId>,
    b: Option<ImageId>,
    zone: [f32; 4],
}

impl Part {
    /// The render's frame: the zone plus the recipe's margin.
    fn frame(&self) -> Rect {
        let z = self.zone;
        Rect::from_xywh(z[0] - MARGIN, z[1] - MARGIN, z[2] + 2.0 * MARGIN, z[3] + 2.0 * MARGIN)
    }
}

/// The loaded hardware (`None` where a file is missing).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Hardware {
    lamps: Part,
    gear: Part,
    package: Part,
    bar: Part,
    filter: Option<ImageId>,
}

/// Loads `assets/clusters/glyph_dot_matrix/<name>` when the assets folder holds it.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("glyph_dot_matrix").join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every part has a procedural fallback.
            tracing::warn!(asset = %path.display(), %error, "a GlyphDotMatrix asset did not load");
            None
        }
    }
}

fn part(setup: &mut Setup<'_>, stem: &str, zone: [f32; 4]) -> Part {
    Part {
        a: load(setup, &format!("{stem}_l160.png")),
        b: load(setup, &format!("{stem}_l110.png")),
        zone,
    }
}

impl Hardware {
    /// Loads every part once.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        Self {
            lamps: part(setup, "lamp_strip", geom::LAMP_STRIP),
            gear: part(setup, "gear_module", geom::GEAR_MODULE),
            package: part(setup, "hdsp_package", geom::SPEED_PACKAGE),
            bar: part(
                setup,
                "bar_strip",
                [geom::BAR_STRIP[0], geom::BAR_STRIP[1], geom::BAR_STRIP[2], 94.0],
            ),
            filter: load(setup, "filter_sheet.png"),
        }
    }

    /// No asset at all (tests, a player without `assets/`).
    #[cfg(test)]
    pub fn none() -> Self {
        let empty = |zone| Part { a: None, b: None, zone };
        Self {
            lamps: empty(geom::LAMP_STRIP),
            gear: empty(geom::GEAR_MODULE),
            package: empty(geom::SPEED_PACKAGE),
            bar: empty(geom::BAR_STRIP),
            filter: None,
        }
    }

    /// Draws every part, lit from `light` (radians), with `face` multiplied over the housings
    /// (the OSD face colour; white keeps the render).
    pub fn draw(&self, p: &mut Painter<'_>, light: f32, face: Color) {
        let w = light_weight(light);
        for part in [&self.lamps, &self.gear, &self.package, &self.bar] {
            if !draw_part(p, part, w, face) {
                fallback(p, part.zone, face);
                wells(p, part.zone);
            }
        }
    }

    /// The smoked filter's grain over the display windows (a 0.94–1 multiply), and the 45°
    /// louvre when it is on. Drawn before the light, which shines through it.
    pub fn draw_filter(&self, p: &mut Painter<'_>, louvre: bool) {
        let windows = [geom::GEAR_WINDOW, geom::SPEED_LID, geom::BAR_STRIP];
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            if let Some(filter) = self.filter {
                let tile = Rect::from_xywh(0.0, 0.0, FILTER_TILE, FILTER_TILE);
                for z in windows {
                    p.fill(&Shape::round_rect(rect(z), 4.0), ImagePaint::new(filter, tile).repeat());
                }
            }
            if louvre {
                // A louvre film: fine slats every 4 px, each a quarter shade.
                let slat = Color::linear(0.78, 0.78, 0.78, 1.0);
                for z in windows {
                    let r = rect(z);
                    let grad = fh6_kit::Gradient::linear(r.min, r.min + Vec2::new(4.0, 4.0))
                        .stop(0.0, Color::WHITE)
                        .stop(0.5, Color::WHITE)
                        .stop(0.5, slat)
                        .stop(1.0, slat)
                        .spread(fh6_kit::Spread::Repeat);
                    p.fill(&Shape::round_rect(r, 4.0), grad);
                }
            }
        });
    }
}

/// The weight of the −110° render for the light angle `light` (radians): 0 at −160°, 1 at
/// −110°, so the −135° rest is an even mix.
#[must_use]
pub(super) fn light_weight(light: f32) -> f32 {
    let d = (light.to_degrees() - AZ_A) / (AZ_B - AZ_A);
    if d.is_finite() {
        d.clamp(0.0, 1.0)
    } else {
        0.5
    }
}

/// Draws one part: the −160° render at `1 − w` and the −110° render added at `w`, so the two
/// sum to one coverage (nothing of the dash is under a part). False when a render is missing.
fn draw_part(p: &mut Painter<'_>, part: &Part, w: f32, face: Color) -> bool {
    let (Some(a), Some(b)) = (part.a, part.b) else {
        return false;
    };
    let frame = part.frame();
    p.scoped(|p| {
        p.set_opacity(1.0 - w);
        p.fill(&Shape::rect(frame), ImagePaint::new(a, frame).tint(face));
    });
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        p.set_opacity(w);
        p.fill(&Shape::rect(frame), ImagePaint::new(b, frame).tint(face));
    });
    true
}

/// The procedural housing: a near-black body with a dim top rim (static parts stay far under
/// 0.20 luminance).
fn fallback(p: &mut Painter<'_>, zone: [f32; 4], face: Color) {
    let r = rect(zone);
    let body = Color::linear(0.006, 0.006, 0.007, 1.0);
    let body = Color::linear(body.r * face.r, body.g * face.g, body.b * face.b, 1.0);
    p.fill(&Shape::round_rect(r, 5.0), body);
    p.stroke(
        &Shape::round_rect(r, 5.0),
        Color::linear(0.03, 0.03, 0.034, 1.0),
        Stroke::rim_px(1.0),
    );
}

/// The fallback's unlit wells and dice for the part in `zone`: dark lens faces where the render
/// would show them, so the dash reads without its assets.
fn wells(p: &mut Painter<'_>, zone: [f32; 4]) {
    let lens = Color::linear(0.010, 0.010, 0.011, 1.0);
    let die = Color::linear(0.008, 0.008, 0.010, 1.0);
    if zone == geom::LAMP_STRIP {
        for k in 0..geom::LAMPS {
            p.fill(&Shape::circle(geom::lamp(k), geom::LAMP_D * 0.5), lens);
        }
    } else if zone == geom::GEAR_MODULE {
        for row in 0..super::glyphs::ROWS {
            for col in 0..super::glyphs::COLS {
                p.fill(&Shape::circle(geom::gear_lens(row, col), geom::GEAR_D * 0.5), lens);
            }
        }
    } else if zone == geom::SPEED_PACKAGE {
        for ch in 0..geom::CHAR_X.len() {
            for row in 0..super::glyphs::ROWS {
                for col in 0..super::glyphs::COLS {
                    let c = geom::die(ch, row, col);
                    p.fill(&Shape::rect(Rect::from_center_size(c, Vec2::splat(geom::DIE))), die);
                }
            }
        }
    } else {
        for k in 0..geom::BAR_COLS {
            for y in geom::BAR_ROWS.into_iter().chain([geom::BRAKE_Y]) {
                p.fill(&Shape::circle(Vec2::new(geom::bar_x(k), y), geom::BAR_D * 0.5), lens);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_cross_fades_the_two_renders() {
        assert!((light_weight(fh6_kit::deg(-135.0)) - 0.5).abs() < 1e-4);
        assert_eq!(light_weight(fh6_kit::deg(-170.0)), 0.0);
        assert_eq!(light_weight(fh6_kit::deg(-100.0)), 1.0);
        assert_eq!(light_weight(f32::NAN), 0.5);
    }

    #[test]
    fn a_part_frame_adds_the_recipe_margin() {
        let h = Hardware::none();
        let f = h.gear.frame();
        assert_eq!((f.width(), f.height()), (228.0, 300.0));
    }
}
