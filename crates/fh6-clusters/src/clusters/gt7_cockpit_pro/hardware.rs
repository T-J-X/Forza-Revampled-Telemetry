//! The rendered hardware: the Blender plate from `assets/clusters/gt7_cockpit_pro/` (recipe
//! `tools/asset-forge/src/recipes/gt7_cockpit_pro.rs`) and `Gt7HoodPro`'s suggested-gear tile
//! (`assets/clusters/gt7_hood_pro/suggest_*.png`, the same part in both views), each rendered at
//! the virtual light's rest azimuth and its ±25° swing and cross-faded by the light, and the
//! procedural fallbacks drawn when a file is missing.
use super::geom::{self, b, br, ARCH};
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, BlendMode, Color, ImageId, ImagePaint, Painter, Palette, Rect, Shape, Stroke};

/// Key azimuths of each sprite: rest, then the light's swing to each side.
pub(super) const AZIMUTHS: usize = 3;
/// The light's rest azimuth and its swing (degrees, screen convention).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// The fallback's hardware faces, rims and unlit lenses: shares of the ink's light.
const FALLBACK_FACE: f32 = 0.045;
const FALLBACK_RIM: f32 = 0.16;
const FALLBACK_LENS: f32 = 0.012;

/// The loaded sprites (`None` where a file is missing).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Sprites {
    plate: [Option<ImageId>; AZIMUTHS],
    tile: [Option<ImageId>; AZIMUTHS],
}

/// Loads `assets/clusters/<dir>/<name>` when the assets folder is known and holds it.
fn load(setup: &mut Setup<'_>, dir: &str, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join(dir).join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every sprite has a procedural fallback.
            tracing::warn!(asset = %path.display(), %error, "a Gt7CockpitPro asset did not load");
            None
        }
    }
}

impl Sprites {
    /// Loads every sprite once.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let mut s = Self::default();
        for k in 0..AZIMUTHS {
            s.plate[k] = load(setup, "gt7_cockpit_pro", &format!("plate_{k}.png"));
            s.tile[k] = load(setup, "gt7_hood_pro", &format!("suggest_{k}.png"));
        }
        s
    }

    /// Draws the plate over the envelope, cross-faded with the light weights `w`. False when its
    /// rest render is missing (draw [`fallback_plate`]).
    pub fn draw_plate(&self, p: &mut Painter<'_>, w: [f32; AZIMUTHS]) -> bool {
        blend(p, &self.plate, geom::plate_rect(), &w)
    }

    /// Draws the suggested-gear tile over its frame. False when its rest render is missing.
    pub fn draw_tile(&self, p: &mut Painter<'_>, w: [f32; AZIMUTHS]) -> bool {
        blend(p, &self.tile, geom::tile_frame(), &w)
    }
}

/// Draws `set[0]` over `rect` at `1 - swing` and each swing render added at its own weight, so
/// the weights sum to one coverage and no anti-aliased edge is counted twice (`Gt7HoodPro`'s
/// audit, RL-1 and RL-2). Nothing of the dash is drawn under the plate or the tile.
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

/// Weights of the renders (rest, −25°, +25°) for the virtual light's `angle` (radians). The rest
/// entry is always 1 and only marks the slot; [`blend`] draws the rest render at 1 minus the rest.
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

/// The procedural plate: every static part as dark hardware with a thin rim, so the dash reads
/// without its assets. The static rim of the arch is drawn by the cluster in both cases.
pub(super) fn fallback_plate(p: &mut Painter<'_>, pal: &Palette) {
    let face = hw(pal, FALLBACK_FACE);
    let rim = pal.roles.ink.intensity(FALLBACK_RIM);
    let rim_px = Stroke::rim_px(1.0);
    // The arch's unlit lenses.
    let lens = hw(pal, FALLBACK_LENS);
    for i in 0..ARCH.ticks {
        p.fill(&ARCH.lens(i, [0.0, 0.0]), lens);
    }
    // GT7's pod: the plate's forged-carbon face as a flat dark face.
    let pod = geom::POD.map(b);
    p.fill(
        &Shape::Polyline {
            points: &pod,
            width: 0.0,
            closed: true,
        },
        face,
    );
    // The steering rail, the pedal slots, the G puck's ring and the lamp's ring.
    p.fill(&Shape::round_rect(br(geom::RAIL), 1.0), face);
    for slot in geom::SLOTS {
        let r = br(slot);
        p.fill(&Shape::round_rect(r, 4.0), face);
        p.stroke(&Shape::round_rect(r, 4.0), rim, rim_px);
    }
    p.stroke(&Shape::circle(b(geom::PUCK_C), geom::PUCK_R), rim, rim_px);
    p.fill(&Shape::circle(b(geom::LAMP_C), geom::LAMP_R), face);
    p.stroke(&Shape::circle(b(geom::LAMP_C), geom::LAMP_R), rim, rim_px);
}

/// The fallback tile: `Gt7HoodPro`'s red key tile as a flat enamel face with a dark edge.
pub(super) fn fallback_tile(p: &mut Painter<'_>, pal: &Palette) {
    let face = geom::tile_outer();
    p.fill(
        &Shape::round_rect(face.expand(2.0), geom::TILE_R + 2.0),
        pal.roles.oled_black,
    );
    p.fill(&Shape::round_rect(face, geom::TILE_R), pal.roles.warning.intensity(0.6));
    let top = Rect::from_points(face.min, vec2(face.max.x, face.min.y + face.height() * 0.4));
    p.fill(&Shape::round_rect(top, geom::TILE_R), pal.roles.ink.with_alpha(0.06));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rest_render_carries_the_light_at_rest_and_the_swings_add_up() {
        assert_eq!(light_weights(REST_DEG.to_radians()), [1.0, 0.0, 0.0]);
        let w = light_weights((REST_DEG - SWING_DEG).to_radians());
        assert!((w[1] - 1.0).abs() < 1e-4 && w[2] == 0.0);
        let w = light_weights((REST_DEG + 2.0 * SWING_DEG).to_radians());
        assert!(w[1] == 0.0 && (w[2] - 1.0).abs() < 1e-4);
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    }
}
