//! The dish's rendered hardware, from `assets/clusters/faraday_mandala/` (recipe
//! `tools/asset-forge/src/recipes/faraday_mandala.rs`, board r14).
//!
//! - **The plate:** one cast body with the scale's turned plate and both side displays, the dish's bezel,
//!   the clear tube of the rev arc, dark in its channel, and the gear's collar with its black glass. It is
//!   open where the liquid lies. Rendered at three key-light azimuths, cross-faded by the virtual light.
//! - **The shade on the liquid:** what the bezel and the collar keep from it and how the light falls off
//!   across the dish. It lies over the liquid and under the plate and turns with the light.
//! - **The lamps:** the light of the two tubes ([`Lamp`]) and what each throws on the metal beside it. The
//!   cluster uncovers it along the revs and gives it its colour.
//! - **The zones' rod:** a rod of clear glass that lies in the scale's track, dark, and the tint and the light
//!   of its core. The cluster uncovers it from the car's first stage to its limiter, in amber and red.
//!
//! The light that the liquid mirrors comes from the same recipe. Simple shapes stand in for a missing file.
//!
//! Every measure here is in local 4K px from the dish's middle, which stands [`RISE`] over the cockpit
//! anchor; a test keeps them in step with the recipe's.
use core::f32::consts::PI;
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, Cap, Color, Gradient, ImageId, ImagePaint, Painter, Palette, Rect, Relight, Shape, Stroke, Vec2};

/// How far the dish's middle stands over the cockpit anchor.
pub(super) const RISE: f32 = 10.0;
/// The frame of the plate and of the lamps (one pixel of either is one local px).
pub(super) const FRAME: Rect = Rect {
    min: Vec2 { x: -700.0, y: -310.0 },
    max: Vec2 { x: 700.0, y: 250.0 },
};
/// Half the side of the shade's square frame.
pub(super) const SHADE_HALF: f32 = 204.0;
/// Where the liquid shows: from the gear's collar to the dish's bezel.
pub(super) const DISH: (f32, f32) = (101.0, 199.5);
/// Radius of the black glass in the collar, under the gear.
pub(super) const GLASS_R: f32 = 93.0;
/// The recess in the turned plate that holds the ticks and the zones, and the plate's outer radius.
pub(super) const TRACK: (f32, f32) = (244.0, 257.5);
pub(super) const PLATE_R: f32 = 290.5;
/// The casting round the dish: its radius, and how far down its flat foot stands.
pub(super) const BODY_R: f32 = 310.0;
pub(super) const FOOT: f32 = 250.0;
/// The side displays (mirrored): centre |x|, width, height and corner radius of the housing, and the same
/// of its cover glass.
pub(super) const POD: [f32; 4] = [465.0, 318.0, 150.0, 64.0];
pub(super) const WINDOW: [f32; 4] = [465.0, 274.0, 106.0, 42.0];

/// A clear tube in a circle round the dish's middle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Tube {
    /// Radius of the circle that its axis follows.
    pub axis: f32,
    /// Radius of the glass, and of the core in it that lights up.
    pub glass: f32,
    pub core: f32,
}

/// The rev arc, the thin tube round the gear, and the rod of the amber and red zones.
pub(super) const ARC: Tube = Tube {
    axis: 227.4,
    glass: 7.5,
    core: 4.6,
};
pub(super) const THIN: Tube = Tube {
    axis: 96.7,
    glass: 2.4,
    core: 1.7,
};
pub(super) const ZONE: Tube = Tube {
    axis: 250.75,
    glass: 6.1,
    core: 4.2,
};

/// Key azimuths of the renders: rest, then the virtual light's swing either way.
const AZIMUTHS: usize = 3;
/// The rest azimuth of the light and its swing (degrees, screen convention), as
/// `common::VirtualLight` moves between.
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// A swing render under this weight is not drawn (under one 8-bit step).
const MIN_WEIGHT: f32 = 0.003;
/// The share of the swing at which a swing render takes over from the rest render, and the
/// width of the hand-over (a short crossfade, so no edge ever shows two highlights).
const HANDOVER_AT: f32 = 0.5;
const HANDOVER_W: f32 = 0.12;

/// A side display's rect on side `sx` (−1 left, 1 right) from its `[|x|, w, h, _]`.
pub(super) fn side_rect(spec: [f32; 4], sx: f32) -> Rect {
    Rect::from_center_size(vec2(sx * spec[0], 0.0), vec2(spec[1], spec[2]))
}

/// One light in the lamps' two pictures, each a channel of its picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lamp {
    /// The rev arc's tube and its light on the metal.
    Arc,
    /// The hot top of the arc's core, a part of [`Lamp::Arc`]'s light: what the colour's change towards
    /// the top is laid on.
    ArcTop,
    /// The thin tube round the gear and its light on the collar.
    Thin,
    /// What the core of the zones' rod shows of its tint while it is dark.
    ZoneTint,
    /// The zones' rod alight, and its light on the plate.
    Zone,
    /// The hot top of its core, a part of [`Lamp::Zone`]'s light.
    ZoneTop,
}

impl Lamp {
    /// The place of the lamp's channel (red, green, blue) in the kit's mix of an image's three channels.
    fn channel(self) -> f32 {
        match self {
            Lamp::Arc | Lamp::ZoneTint => -1.0,
            Lamp::ArcTop | Lamp::Zone => 0.0,
            Lamp::Thin | Lamp::ZoneTop => 1.0,
        }
    }

    /// The tube it lights, and the share of the core's width that it fills.
    fn tube(self) -> (Tube, f32) {
        match self {
            Lamp::Arc => (ARC, 1.0),
            Lamp::ArcTop => (ARC, 0.5),
            Lamp::Thin => (THIN, 1.0),
            Lamp::ZoneTint | Lamp::Zone => (ZONE, 1.0),
            Lamp::ZoneTop => (ZONE, 0.5),
        }
    }
}

/// The light on an image over [`FRAME`] whose three channels are three grey pictures: which of them shows,
/// or a mix of two neighbours.
fn channels(swing: f32) -> Relight {
    Relight {
        swing,
        center: Vec2::ZERO,
        half: FRAME.max,
        ambient: 1.0,
        pool: 0.0,
        veil: 0.0,
    }
}

/// The rendered hardware, the plate's rest key first (`None` where a file is missing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Hardware {
    plates: [Option<ImageId>; AZIMUTHS],
    lamps: Option<ImageId>,
    shade: Option<ImageId>,
    zone: Option<ImageId>,
    zone_light: Option<ImageId>,
}

/// Loads one of this cluster's files (a path under `assets/clusters/faraday_mandala/`), when the
/// assets folder is known and holds it.
fn load(setup: &mut Setup<'_>, rel: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("faraday_mandala").join(rel);
    if !path.is_file() {
        tracing::debug!(path = %path.display(), "no Faraday Mandala asset: drawing the fallback");
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(asset = rel, %error, "a Faraday Mandala asset did not load");
            None
        }
    }
}

/// The picture the metal mirrors (octahedral, `metal`): one round lamp straight above the dish and a soft
/// light low on the key's side, or `None` for the kit's analytic studio.
pub(super) fn load_environment(setup: &mut Setup<'_>) -> Option<ImageId> {
    load(setup, "lamp_head_env.png")
}

impl Hardware {
    /// No pictures: the procedural hardware (the tests without a GPU).
    #[cfg(test)]
    pub(super) fn none() -> Self {
        Self {
            plates: [None; AZIMUTHS],
            lamps: None,
            shade: None,
            zone: None,
            zone_light: None,
        }
    }

    /// Loads the pictures.
    pub(super) fn load(setup: &mut Setup<'_>) -> Self {
        Self {
            plates: ["hardware_0.png", "hardware_1.png", "hardware_2.png"].map(|f| load(setup, f)),
            lamps: load(setup, "lamps.png"),
            shade: load(setup, "shade.png"),
            zone: load(setup, "zone.png"),
            zone_light: load(setup, "zone_light.png"),
        }
    }

    /// Draws the shade on the liquid for the virtual light at `angle` (radians). Drawn over the liquid,
    /// before the plate.
    pub(super) fn draw_shade(&self, p: &mut Painter<'_>, angle: f32) {
        let square = Rect::from_center_size(Vec2::ZERO, Vec2::splat(2.0 * SHADE_HALF));
        let Some(shade) = self.shade else {
            // The bezel's shadow alone, as wide on every side.
            let inner = DISH.1 - 14.0;
            p.fill(
                &Shape::ring(Vec2::ZERO, 0.5 * (inner + DISH.1), DISH.1 - inner),
                Gradient::radial(Vec2::ZERO, DISH.1)
                    .stop(inner / DISH.1, Color::TRANSPARENT)
                    .stop(1.0, Color::BLACK.fade(0.8)),
            );
            return;
        };
        p.scoped(|p| {
            p.rotate_about(angle - REST_DEG.to_radians(), Vec2::ZERO);
            // The picture ends unseen under the bezel, so a disc is all of it that shows.
            p.fill(&Shape::circle(Vec2::ZERO, SHADE_HALF), ImagePaint::new(shade, square));
        });
    }

    /// Draws the plate cross-faded for the virtual light at `angle` (radians), or the procedural
    /// hardware when the rest render is missing.
    pub(super) fn draw(&self, p: &mut Painter<'_>, angle: f32, pal: &Palette) {
        let Some(base) = self.plates[0] else {
            fallback(p, pal);
            return;
        };
        p.fill(&Shape::rect(FRAME), ImagePaint::new(base, FRAME));
        for (plate, &weight) in self.plates.iter().zip(&light_weights(angle)).skip(1) {
            if let Some(image) = plate {
                if weight > MIN_WEIGHT {
                    p.scoped(|p| {
                        p.set_opacity(weight.min(1.0));
                        p.fill(&Shape::rect(FRAME), ImagePaint::new(*image, FRAME));
                    });
                }
            }
        }
    }

    /// Draws the zones' rod, dark, where `shape` uncovers it, for the virtual light at `angle` (radians).
    /// Without its picture it is a black groove.
    pub(super) fn draw_rod(&self, p: &mut Painter<'_>, shape: &Shape<'_>, angle: f32) {
        let Some(image) = self.zone else {
            p.fill(shape, Color::BLACK);
            return;
        };
        let [_, left, right] = light_weights(angle);
        p.fill(shape, ImagePaint::new(image, FRAME).relight(channels(right - left)));
    }

    /// Adds the light of `lamp` in `colour` where `shape` uncovers it. The caller sets the blend mode to
    /// add. Without the picture the tube's core is a plain line of light.
    pub(super) fn draw_lamp(&self, p: &mut Painter<'_>, lamp: Lamp, shape: &Shape<'_>, colour: Color) {
        let picture = match lamp {
            Lamp::Arc | Lamp::ArcTop | Lamp::Thin => self.lamps,
            Lamp::ZoneTint | Lamp::Zone | Lamp::ZoneTop => self.zone_light,
        };
        let Some(image) = picture else {
            if let Shape::Arc {
                center,
                radius,
                start,
                sweep,
                cap,
                ..
            } = *shape
            {
                let (tube, share) = lamp.tube();
                if (radius - tube.axis).abs() <= tube.glass {
                    let core = share * 2.0 * tube.core;
                    p.fill(&Shape::arc(center, tube.axis, core, start, sweep, cap), colour);
                }
            }
            return;
        };
        let mut paint = ImagePaint::new(image, FRAME).relight(channels(lamp.channel()));
        paint.tint = colour;
        p.fill(shape, paint);
    }
}

/// The weights of the three renders for the virtual light at `angle` (radians): the rest render
/// at full strength under the swing render on the light's side, which takes over when the light
/// passes half its swing, over a short crossfade (a straight crossfade showed both renders'
/// highlights at once, as two highlights on every v19 lamp cap).
pub(super) fn light_weights(angle: f32) -> [f32; AZIMUTHS] {
    let d = ((angle.to_degrees() - REST_DEG) / SWING_DEG).clamp(-1.0, 1.0);
    let d = if d.is_finite() { d } else { 0.0 };
    let take = |s: f32| {
        let t = ((s - (HANDOVER_AT - HANDOVER_W * 0.5)) / HANDOVER_W).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    [1.0, take(-d), take(d)]
}

/// The hardware without its renders: the body, the plate and the displays in dark gunmetal, the dish's
/// bezel and the gear's collar as rings of graded greys, and the arc's channel. Every part stays under the
/// static cap. The dish stays open.
fn fallback(p: &mut Painter<'_>, pal: &Palette) {
    let ink = pal.roles.ink;
    let tone = |k: f32| ink.intensity(k);
    let ring = |a: f32, b: f32| Shape::ring(Vec2::ZERO, 0.5 * (a + b), b - a);
    for sx in [-1.0, 1.0] {
        p.fill(&Shape::round_rect(side_rect(POD, sx), POD[3]), tone(0.035));
        p.fill(&Shape::round_rect(side_rect(WINDOW, sx), WINDOW[3]), tone(0.004));
        p.stroke(
            &Shape::round_rect(side_rect(WINDOW, sx), WINDOW[3]),
            tone(0.16),
            Stroke::rim_px(1.5),
        );
    }
    let bezel = DISH.1 + 18.5;
    // The body and the plate end at the foot.
    let open = |a: f32, b: f32| {
        let end = (FOOT / b.max(FOOT)).asin();
        Shape::arc(Vec2::ZERO, 0.5 * (a + b), b - a, PI - end, PI + 2.0 * end, Cap::Butt)
    };
    p.fill(&open(bezel, BODY_R), tone(0.03));
    p.fill(&open(ARC.axis + 2.0 * ARC.glass, PLATE_R), tone(0.012));
    p.fill(&ring(ARC.axis - ARC.glass, ARC.axis + ARC.glass), tone(0.004));
    p.fill(
        &ring(DISH.1, bezel),
        Gradient::linear(Vec2::splat(-0.7 * bezel), Vec2::splat(0.7 * bezel))
            .stop(0.0, tone(0.18))
            .stop(0.45, tone(0.12))
            .stop(1.0, tone(0.05)),
    );
    p.fill(&ring(GLASS_R, DISH.0), tone(0.04));
    p.fill(&Shape::circle(Vec2::ZERO, GLASS_R), Color::BLACK);
}
