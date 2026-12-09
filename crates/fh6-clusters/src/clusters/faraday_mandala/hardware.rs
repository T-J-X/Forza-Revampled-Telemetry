//! The dish's rendered hardware: the Blender plates from `assets/clusters/faraday_mandala/`
//! (recipe `tools/asset-forge/src/recipes/faraday_mandala.rs`: the chrome lip, the lamp channel,
//! the frosted opal diffuser, the 11 unlit lamp caps on their crown and the two pods with their
//! smoked windows, board v14), rendered at three key-light azimuths and
//! cross-faded by the virtual light; the procedural fallback when a file is missing; and the
//! pre-built studio environment the liquid metal mirrors.
//!
//! [`FRAME`] is the plates' frame in local 4K px round the cockpit anchor (1 image px per local
//! px after the recipe's box filter); keep it in step with the recipe's `FRAME`.
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, Cap, Gradient, ImageId, ImagePaint, Painter, Palette, Rect, Shape, Stroke, Vec2};

/// The metal's radius: the lip starts here.
pub(super) const METAL_R: f32 = 203.0;
/// The lip's outer radius, the lamp channel's radii and the diffuser's.
const LIP_OUT: f32 = 216.0;
const CHANNEL: (f32, f32) = (217.0, 240.0);
pub(super) const BAND: (f32, f32) = (222.0, 238.0);
/// The shift lamps' caps: count, the crown's radius, the angle between lamps (degrees) and the
/// cap's radius; the crown's track width.
pub(super) const LAMPS: usize = 11;
pub(super) const CROWN_R: f32 = 298.0;
pub(super) const LAMP_STEP_DEG: f32 = 11.2;
pub(super) const LAMP_R: f32 = 13.5;
pub(super) const CROWN_W: f32 = 36.0;
/// The pods (mirrored): centre |x|, width, height, corner radius; their smoked windows; the necks.
pub(super) const POD: [f32; 4] = [475.0, 338.0, 150.0, 64.0];
pub(super) const WINDOW: [f32; 4] = [475.0, 302.0, 98.0, 36.0];
pub(super) const NECK: [f32; 4] = [275.0, 100.0, 90.0, 8.0];

/// Key azimuths of the renders: rest, then the virtual light's swing either way.
const AZIMUTHS: usize = 3;
/// The rest azimuth of the light and its swing (degrees, screen convention), as
/// `common::VirtualLight` moves between.
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// A swing render under this weight is not drawn (under one 8-bit step).
const MIN_WEIGHT: f32 = 0.003;

/// The plates' frame (local px): the crown (y −316), the dish to R 240 and the pods (x ±644),
/// the cockpit envelope's full height.
pub(super) const FRAME: Rect = Rect {
    min: Vec2 { x: -700.0, y: -320.0 },
    max: Vec2 { x: 700.0, y: 240.0 },
};

/// The screen angle (radians, clockwise from 3 o'clock, y down) of shift lamp `i` (0 = leftmost)
/// on the crown, lamp 5 straight up; as the recipe's `lamp_angle`.
pub(super) fn lamp_angle(i: usize) -> f32 {
    let half = (LAMPS as f32 - 1.0) * 0.5;
    (-90.0 + (i as f32 - half) * LAMP_STEP_DEG).to_radians()
}

/// The centre of shift lamp `i` (local px, round the dish's centre).
pub(super) fn lamp_centre(i: usize) -> Vec2 {
    Vec2::polar(Vec2::ZERO, CROWN_R, lamp_angle(i))
}

/// A pod's or window's rect on side `sx` (−1 left, 1 right) from its `[|x|, w, h, _]`.
pub(super) fn side_rect(spec: [f32; 4], sx: f32) -> Rect {
    Rect::from_center_size(vec2(sx * spec[0], 0.0), vec2(spec[1], spec[2]))
}
/// The share of the swing at which a swing render takes over from the rest render, and the
/// width of the hand-over (a short crossfade, so a cap or the lip never shows two highlights).
const HANDOVER_AT: f32 = 0.5;
const HANDOVER_W: f32 = 0.12;

/// The rendered plates, rest key first (`None` where a file is missing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Hardware {
    plates: [Option<ImageId>; AZIMUTHS],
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

/// The pre-built liquid-metal studio (octahedral, white = radiance 16) the metal mirrors, or
/// `None` for the kit's analytic studio.
pub(super) fn load_environment(setup: &mut Setup<'_>) -> Option<ImageId> {
    load(setup, "prebuild/computed/liquid_metal_studio_env.png")
}

impl Hardware {
    /// No plates: the procedural hardware (the tests without a GPU).
    #[cfg(test)]
    pub(super) fn none() -> Self {
        Self {
            plates: [None; AZIMUTHS],
        }
    }

    /// Loads the three plates.
    pub(super) fn load(setup: &mut Setup<'_>) -> Self {
        Self {
            plates: [
                load(setup, "hardware_0.png"),
                load(setup, "hardware_1.png"),
                load(setup, "hardware_2.png"),
            ],
        }
    }

    /// Draws the plates cross-faded for the virtual light at `angle` (radians), or the procedural
    /// hardware when the rest plate is missing.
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
}

/// The weights of the three renders for the virtual light at `angle` (radians): the rest render
/// at full strength under the swing render on the light's side, which takes over when the light
/// passes half its swing, over a short crossfade (a straight crossfade showed both renders'
/// highlights at once, as two highlights on every cap).
pub(super) fn light_weights(angle: f32) -> [f32; AZIMUTHS] {
    let d = ((angle.to_degrees() - REST_DEG) / SWING_DEG).clamp(-1.0, 1.0);
    let d = if d.is_finite() { d } else { 0.0 };
    let take = |s: f32| {
        let t = ((s - (HANDOVER_AT - HANDOVER_W * 0.5)) / HANDOVER_W).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    [1.0, take(-d), take(d)]
}

/// The hardware without its plates: the crown, the necks and the pods in dark gunmetal with their
/// windows near black under a thin rim, a chrome lip as a ring of graded greys with a bright inner
/// edge, a dark channel, the diffuser as dark frosted grey and the lamp caps as dark domes. Every
/// part stays under the static cap.
fn fallback(p: &mut Painter<'_>, pal: &Palette) {
    let ink = pal.roles.ink;
    let lip_w = LIP_OUT - METAL_R;
    let mid = METAL_R + lip_w * 0.5;
    let tone = |k: f32| ink.intensity(k);
    let (a0, a1) = (lamp_angle(0), lamp_angle(LAMPS - 1));
    p.fill(
        &Shape::arc(Vec2::ZERO, CROWN_R, CROWN_W, a0, a1 - a0, Cap::Round),
        tone(0.03),
    );
    for sx in [-1.0, 1.0] {
        p.fill(&Shape::rect(side_rect(NECK, sx)), tone(0.03));
        p.fill(&Shape::round_rect(side_rect(POD, sx), POD[3]), tone(0.035));
        p.fill(&Shape::round_rect(side_rect(WINDOW, sx), WINDOW[3]), tone(0.004));
        p.stroke(
            &Shape::round_rect(side_rect(WINDOW, sx), WINDOW[3]),
            ink.intensity(0.16),
            Stroke::rim_px(1.5),
        );
    }
    p.fill(
        &Shape::ring(Vec2::ZERO, mid, lip_w),
        Gradient::linear(vec2(-mid, -mid), vec2(mid, mid))
            .stop(0.0, tone(0.30))
            .stop(0.45, tone(0.12))
            .stop(1.0, tone(0.05)),
    );
    p.stroke(
        &Shape::circle(Vec2::ZERO, METAL_R + 1.0),
        ink.intensity(0.45),
        Stroke::rim_px(1.5),
    );
    let ch = (CHANNEL.0 + CHANNEL.1) * 0.5;
    p.fill(&Shape::ring(Vec2::ZERO, ch, CHANNEL.1 - CHANNEL.0), tone(0.025));
    let band = (BAND.0 + BAND.1) * 0.5;
    p.fill(&Shape::ring(Vec2::ZERO, band, BAND.1 - BAND.0), tone(0.045));
    for i in 0..LAMPS {
        let at = lamp_centre(i);
        p.fill(
            &Shape::circle(at, LAMP_R),
            Gradient::radial(at - vec2(4.0, 4.0), LAMP_R * 1.4)
                .stop(0.0, tone(0.10))
                .stop(1.0, tone(0.02)),
        );
    }
}
