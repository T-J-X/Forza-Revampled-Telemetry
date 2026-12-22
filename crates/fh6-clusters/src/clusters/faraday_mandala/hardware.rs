//! The dish's rendered hardware: the Blender plates from `assets/clusters/faraday_mandala/`
//! (recipe `tools/asset-forge/src/recipes/faraday_mandala.rs`, board r13): the chrome lip, the band
//! of black satin acrylic, the necks and the two pods with their smoked windows, and, as a plate of
//! its own over the metal, the brim round the gear's black middle. Each is rendered at three
//! key-light azimuths and cross-faded by the virtual light; a procedural fallback stands in when a
//! file is missing. The lamp the liquid metal mirrors comes from the same recipe.
//!
//! [`FRAME`] and [`BRIM_FRAME`] are the plates' frames in local 4K px round the cockpit anchor (1
//! image px per local px after the recipe's box filter); keep them in step with the recipe's.
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, Gradient, ImageId, ImagePaint, Painter, Palette, Rect, Shape, Stroke, Vec2};

/// The metal's radius: the lip starts here.
pub(super) const METAL_R: f32 = 203.0;
/// The lip's outer radius, the lamp channel's radii and the diffuser's.
const LIP_OUT: f32 = 216.0;
const CHANNEL: (f32, f32) = (217.0, 240.0);
pub(super) const BAND: (f32, f32) = (222.0, 238.0);
/// The brim round the black middle: its inner and outer radius.
pub(super) const BRIM: (f32, f32) = (94.0, 97.0);
/// The pods (mirrored): centre |x|, width, height, corner radius; their smoked windows; the necks.
pub(super) const POD: [f32; 4] = [465.0, 318.0, 150.0, 64.0];
pub(super) const WINDOW: [f32; 4] = [465.0, 296.0, 98.0, 36.0];
pub(super) const NECK: [f32; 4] = [275.0, 100.0, 90.0, 8.0];

/// Key azimuths of the renders: rest, then the virtual light's swing either way.
const AZIMUTHS: usize = 3;
/// The rest azimuth of the light and its swing (degrees, screen convention), as
/// `common::VirtualLight` moves between.
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// A swing render under this weight is not drawn (under one 8-bit step).
const MIN_WEIGHT: f32 = 0.003;

/// The plates' frame (local px): its top at y −320, kept from the v14–v21 crown, the dish to
/// R 240 and the pods (x ±624),
/// the cockpit envelope's full height.
pub(super) const FRAME: Rect = Rect {
    min: Vec2 { x: -700.0, y: -320.0 },
    max: Vec2 { x: 700.0, y: 240.0 },
};

/// The brim plate's frame (local px), with room for its shadow.
pub(super) const BRIM_FRAME: Rect = Rect {
    min: Vec2 { x: -104.0, y: -104.0 },
    max: Vec2 { x: 104.0, y: 104.0 },
};

/// A pod's or window's rect on side `sx` (−1 left, 1 right) from its `[|x|, w, h, _]`.
pub(super) fn side_rect(spec: [f32; 4], sx: f32) -> Rect {
    Rect::from_center_size(vec2(sx * spec[0], 0.0), vec2(spec[1], spec[2]))
}
/// The share of the swing at which a swing render takes over from the rest render, and the
/// width of the hand-over (a short crossfade, so the lip never shows two highlights).
const HANDOVER_AT: f32 = 0.5;
const HANDOVER_W: f32 = 0.12;

/// The rendered plates, rest key first (`None` where a file is missing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Hardware {
    plates: [Option<ImageId>; AZIMUTHS],
    brims: [Option<ImageId>; AZIMUTHS],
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

/// The picture the metal mirrors (octahedral, `metal`): one round lamp straight above the dish, or
/// `None` for the kit's analytic studio.
pub(super) fn load_environment(setup: &mut Setup<'_>) -> Option<ImageId> {
    load(setup, "lamp_head_env.png")
}

impl Hardware {
    /// No plates: the procedural hardware (the tests without a GPU).
    #[cfg(test)]
    pub(super) fn none() -> Self {
        Self {
            plates: [None; AZIMUTHS],
            brims: [None; AZIMUTHS],
        }
    }

    /// Loads the plates.
    pub(super) fn load(setup: &mut Setup<'_>) -> Self {
        Self {
            plates: ["hardware_0.png", "hardware_1.png", "hardware_2.png"].map(|f| load(setup, f)),
            brims: ["brim_0.png", "brim_1.png", "brim_2.png"].map(|f| load(setup, f)),
        }
    }

    /// Draws the plates cross-faded for the virtual light at `angle` (radians), or the procedural
    /// hardware when the rest plate is missing.
    pub(super) fn draw(&self, p: &mut Painter<'_>, angle: f32, pal: &Palette) {
        if !cross_fade(p, &self.plates, FRAME, angle) {
            fallback(p, pal);
        }
    }

    /// Draws the brim round the metal's black middle, over the metal.
    pub(super) fn draw_brim(&self, p: &mut Painter<'_>, angle: f32, pal: &Palette) {
        if !cross_fade(p, &self.brims, BRIM_FRAME, angle) {
            let width = BRIM.1 - BRIM.0;
            p.fill(
                &Shape::ring(Vec2::ZERO, BRIM.0 + 0.5 * width, width),
                pal.roles.ink.intensity(BRIM_FALLBACK),
            );
        }
    }
}

/// The light of the brim's fallback: the rendered brim's median.
const BRIM_FALLBACK: f32 = 0.036;

/// Draws one part's renders in `frame`, cross-faded for the virtual light at `angle` (radians). It
/// answers `false`, and draws nothing, when the rest render is missing.
fn cross_fade(p: &mut Painter<'_>, plates: &[Option<ImageId>; AZIMUTHS], frame: Rect, angle: f32) -> bool {
    let Some(base) = plates[0] else {
        return false;
    };
    p.fill(&Shape::rect(frame), ImagePaint::new(base, frame));
    for (plate, &weight) in plates.iter().zip(&light_weights(angle)).skip(1) {
        if let Some(image) = plate {
            if weight > MIN_WEIGHT {
                p.scoped(|p| {
                    p.set_opacity(weight.min(1.0));
                    p.fill(&Shape::rect(frame), ImagePaint::new(*image, frame));
                });
            }
        }
    }
    true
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

/// The hardware without its plates: the necks and the pods in dark gunmetal with their
/// windows near black under a thin rim, a chrome lip as a ring of graded greys with a bright inner
/// edge, a dark channel and the diffuser as dark frosted grey. Every
/// part stays under the static cap.
fn fallback(p: &mut Painter<'_>, pal: &Palette) {
    let ink = pal.roles.ink;
    let lip_w = LIP_OUT - METAL_R;
    let mid = METAL_R + lip_w * 0.5;
    let tone = |k: f32| ink.intensity(k);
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
            .stop(0.0, tone(0.18))
            .stop(0.45, tone(0.12))
            .stop(1.0, tone(0.05)),
    );
    p.stroke(
        &Shape::circle(Vec2::ZERO, METAL_R + 1.0),
        ink.intensity(0.19),
        Stroke::rim_px(1.5),
    );
    let ch = (CHANNEL.0 + CHANNEL.1) * 0.5;
    p.fill(&Shape::ring(Vec2::ZERO, ch, CHANNEL.1 - CHANNEL.0), tone(0.025));
    let band = (BAND.0 + BAND.1) * 0.5;
    p.fill(&Shape::ring(Vec2::ZERO, band, BAND.1 - BAND.0), tone(0.045));
}
