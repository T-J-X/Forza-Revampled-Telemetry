//! The rendered hardware from `assets/clusters/drift_glass/` (recipe
//! `tools/asset-forge/src/recipes/drift_glass.rs`): the LED bar, the window's rim and cover
//! glass and the car, each rendered at the virtual light's rest azimuth and its ±25° swing and
//! cross-faded by the light; the tarmac texture; and the procedural fallbacks drawn when a file
//! is missing.
use super::geom::{rect, Geom};
use fh6_kit::cluster::Setup;
use fh6_kit::{BlendMode, Color, ImageId, ImagePaint, ImageWrap, Painter, Palette, Rect, Shape, Stroke, Vec2};

/// Key azimuths of each sprite: rest, then the light's swing to each side.
pub(super) const AZIMUTHS: usize = 3;
/// The light's rest azimuth and its swing (degrees, screen convention).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// The fallback hardware's faces, rims and unlit lenses: shares of the ink's light.
const FALLBACK_FACE: f32 = 0.04;
const FALLBACK_RIM: f32 = 0.16;
const FALLBACK_LENS: f32 = 0.07;
/// The fallback tarmac: a share of the ink's light (the texture's mean is about this).
const FALLBACK_TARMAC: f32 = 0.022;
/// The fallback car's body and canopy: shares of the ink's light.
const FALLBACK_BODY: f32 = 0.2;
const FALLBACK_CANOPY: f32 = 0.03;
/// The tarmac texture's size (px) and how many 4K px one of its pixels covers.
const TARMAC_PX: f32 = 4096.0;
const TARMAC_SCALE: f32 = 1.0;

/// The loaded sprites (`None` where a file is missing).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Sprites {
    bar: [Option<ImageId>; AZIMUTHS],
    frame: [Option<ImageId>; AZIMUTHS],
    glass: [Option<ImageId>; AZIMUTHS],
    car: [Option<ImageId>; AZIMUTHS],
    tarmac: Option<ImageId>,
}

/// Loads `assets/clusters/drift_glass/<name>` when the assets folder is known and holds it.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("drift_glass").join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every sprite has a procedural fallback.
            tracing::warn!(asset = %path.display(), %error, "a DriftGlass asset did not load");
            None
        }
    }
}

impl Sprites {
    /// Loads every sprite once.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let mut s = Self::default();
        for k in 0..AZIMUTHS {
            s.bar[k] = load(setup, &format!("bar_{k}.png"));
            s.frame[k] = load(setup, &format!("frame_{k}.png"));
            s.glass[k] = load(setup, &format!("glass_{k}.png"));
            s.car[k] = load(setup, &format!("car_{k}.png"));
        }
        s.tarmac = load(setup, "tarmac.png");
        s
    }

    /// The LED bar's housing and unlit lenses.
    pub fn draw_bar(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, w: [f32; AZIMUTHS]) {
        if !blend(p, &self.bar, rect(g.bar_frame), &w) {
            fallback_bar(p, g, pal);
        }
    }

    /// The tarmac inside the window, scrolled `scroll_m` metres along the travel direction.
    pub fn draw_tarmac(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, scroll_m: f32) {
        let win = rect(g.win);
        let shape = Shape::round_rect(win, g.win_r);
        match self.tarmac {
            Some(image) => {
                // One texel per 4K px: the window shows a corner of the tile, sliding down it.
                let span = TARMAC_PX * TARMAC_SCALE;
                let v = (scroll_m * g.px_per_m / span).rem_euclid(1.0);
                let paint = ImagePaint {
                    uv: Rect::from_xywh(0.0, -v, win.width() / span, win.height() / span),
                    wrap: ImageWrap::Repeat,
                    ..ImagePaint::new(image, win)
                };
                p.fill(&shape, paint);
            }
            None => p.fill(&shape, pal.roles.ink.intensity(FALLBACK_TARMAC).with_alpha(1.0)),
        }
    }

    /// The window's rim, then its cover glass (drawn after the window's content).
    pub fn draw_frame(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, w: [f32; AZIMUTHS]) {
        let frame = rect(g.win_frame);
        if !blend(p, &self.frame, frame, &w) {
            let rim = pal.roles.ink.intensity(FALLBACK_RIM);
            p.stroke(&Shape::round_rect(rect(g.win), g.win_r), rim, Stroke::new(g.win_rim * 0.5));
        }
        if !blend(p, &self.glass, frame, &w) {
            // The glass's one catchlight along its top edge.
            let win = rect(g.win);
            let top = Rect::from_xywh(win.min.x + 12.0, win.min.y + g.win_rim + 1.0, win.width() - 24.0, 1.0);
            p.fill(&Shape::rect(top), pal.roles.ink.intensity(0.12));
        }
    }

    /// The car at `c`, turned `angle` radians clockwise (nose up at 0).
    pub fn draw_car(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, c: Vec2, angle: f32, w: [f32; AZIMUTHS]) {
        let half = g.car_sprite * 0.5;
        p.scoped(|p| {
            p.rotate_about(angle, c);
            let r = Rect::from_center_size(c, Vec2::splat(g.car_sprite));
            if !blend(p, &self.car, r, &w) {
                fallback_car(p, g, pal, c, half);
            }
        });
    }
}

/// Draws `set[0]` over `rect` and the swing renders at their weights, so the weights sum to one
/// coverage (the rest render at `1 - swing`, each swing render added at its own weight), as
/// `gt7_hood_pro`'s plate does. False when the rest render is missing.
fn blend(p: &mut Painter<'_>, set: &[Option<ImageId>; AZIMUTHS], rect: Rect, w: &[f32; AZIMUTHS]) -> bool {
    let Some(base) = set[0] else {
        return false;
    };
    let mut swing = 0.0;
    for (image, &weight) in set.iter().zip(w).skip(1) {
        if image.is_some() && weight > 0.003 {
            swing += weight.clamp(0.0, 1.0);
        }
    }
    let swing: f32 = swing.min(1.0);
    if swing < 1.0 {
        p.scoped(|p| {
            p.set_opacity(1.0 - swing);
            p.fill(&Shape::rect(rect), ImagePaint::new(base, rect));
        });
    }
    for (image, &weight) in set.iter().zip(w).skip(1) {
        if let Some(image) = image {
            if weight > 0.003 {
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    p.set_opacity(weight.min(1.0));
                    p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect));
                });
            }
        }
    }
    true
}

/// Weights of the renders (rest, −25°, +25°) for the virtual light's `angle` (radians).
pub(super) fn light_weights(angle: f32) -> [f32; AZIMUTHS] {
    let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !d.is_finite() {
        return [1.0, 0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [1.0, (-d).max(0.0), d.max(0.0)]
}

/// A face colour of the fallback hardware: the ink at `k` of its light, opaque.
fn hw(pal: &Palette, k: f32) -> Color {
    pal.roles.ink.intensity(k).with_alpha(1.0)
}

/// The procedural LED bar: a dark housing with a thin rim and dark lenses.
fn fallback_bar(p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
    let bar = g.bar_rect();
    p.fill(&Shape::round_rect(bar, g.bar_r), hw(pal, FALLBACK_FACE));
    p.stroke(
        &Shape::round_rect(bar, g.bar_r),
        pal.roles.ink.intensity(FALLBACK_RIM),
        Stroke::rim_px(1.0),
    );
    for i in 0..g.leds {
        let c = g.led_c(i);
        p.fill(&Shape::circle(c, g.lens_r + 3.0), pal.roles.oled_black.with_alpha(1.0));
        p.fill(&Shape::circle(c, g.lens_r), hw(pal, FALLBACK_LENS));
    }
}

/// The procedural car: a rounded body with a dark canopy, nose up, round `c`.
fn fallback_car(p: &mut Painter<'_>, g: &Geom, pal: &Palette, c: Vec2, _half: f32) {
    let (l, w) = (super::drift::CAR_L_M * g.px_per_m, super::drift::CAR_W_M * g.px_per_m);
    let body = Rect::from_center_size(c, Vec2::new(w, l));
    p.fill(&Shape::round_rect(body, w * 0.32), hw(pal, FALLBACK_BODY));
    let canopy = Rect::from_center_size(c + Vec2::new(0.0, l * 0.04), Vec2::new(w * 0.72, l * 0.36));
    p.fill(&Shape::round_rect(canopy, w * 0.16), hw(pal, FALLBACK_CANOPY));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weights_follow_the_swing() {
        assert_eq!(light_weights(REST_DEG.to_radians()), [1.0, 0.0, 0.0]);
        let left = light_weights((REST_DEG - SWING_DEG).to_radians());
        assert!((left[1] - 1.0).abs() < 1e-5 && left[2] == 0.0);
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    }
}
