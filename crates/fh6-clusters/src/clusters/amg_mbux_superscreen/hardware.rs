//! The plates of board v6 (recipe `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs`), and
//! the procedural fallbacks drawn when a file is missing.
//!
//! - `sky.png` (ComfyUI, SDXL): the dusk sky seen through the tunnel. It wraps left to right; one
//!   turn covers [`Geom::sky`], and the cluster scrolls it with the speed and leans it with G.
//! - `assembly_0.png` (Blender, Cycles): the tunnel hardware, twelve satin-graphite ring ribs and
//!   the road, over [`Geom::assembly_rect`].
//! - `lens_0.png` (Blender): the G-Force lens, a dark smoked dome in a polished ring.
//! - The light plates (asset-forge, the board's light model), white with the light in alpha, so
//!   the palette tints them: `walls_lit.png` and `walls_dim.png` (the tunnel walls lit and unlit),
//!   `crescent_body.png`, `crescent_pipe.png` and `crescent_glow.png` (the left crescent; the
//!   right is its mirror), `road_glow.png` (the road's light near the limiter) and
//!   `gforce_dish.png` (the G-Force widget's lit dish).
use super::geom::{Geom, CRESCENT_SAMPLES, RINGS};
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, Affine, Color, Gradient, ImageId, ImagePaint, Painter, Palette, Rect, Shape, Vec2};

/// The asset folder of this dash.
const FOLDER: &str = "amg_mbux_superscreen";
/// The procedural fallbacks' colours (sRGB 8-bit).
const RING_LINE: [u8; 3] = [58, 64, 73];
const SKY_TOP: [u8; 3] = [10, 14, 26];
const SKY_MID: [u8; 3] = [34, 42, 62];
const SKY_LOW: [u8; 3] = [150, 150, 160];
const ROAD_TOP: [u8; 3] = [38, 42, 48];
const ROAD_EDGE: [u8; 3] = [213, 220, 229];

/// Every loaded plate (`None` when its file is missing).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Plates {
    sky: Option<ImageId>,
    assembly: Option<ImageId>,
    lens: Option<ImageId>,
    walls_lit: Option<ImageId>,
    walls_dim: Option<ImageId>,
    crescent_body: Option<ImageId>,
    crescent_pipe: Option<ImageId>,
    crescent_hot: Option<ImageId>,
    crescent_glow: Option<ImageId>,
    road_glow: Option<ImageId>,
    dish: Option<ImageId>,
    beads: Option<ImageId>,
}

/// Loads one file of this dash's asset folder, when the assets folder is known and holds it.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join(FOLDER).join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every plate has a procedural fallback.
            tracing::warn!(asset = %path.display(), %error, "an AmgMbuxSuperscreen asset did not load");
            None
        }
    }
}

fn rgb(c: [u8; 3]) -> Color {
    Color::srgb8(c[0], c[1], c[2], 255)
}

/// Draws `image` tinted by `tint` over `rect`, inside `shape`.
fn tinted(p: &mut Painter<'_>, shape: &Shape<'_>, image: ImageId, rect: Rect, tint: Color) {
    p.fill(shape, ImagePaint::new(image, rect).tint(tint));
}

/// The crescents' light this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct CrescentLight {
    /// The body's light (0..1 of the primary).
    pub body: f32,
    /// The inner light pipe's light (0..1, in the hot role) and its white share (the limiter).
    pub pipe: f32,
    pub pipe_white: f32,
    /// The hot highlights' light (the outer rim and the core, in a light tint of the primary).
    pub hot: f32,
    /// The soft glow into the black (0..1 of the primary).
    pub glow: f32,
}

impl Plates {
    /// Loads every plate once.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        Self {
            sky: load(setup, "sky.png"),
            assembly: load(setup, "assembly_0.png"),
            lens: load(setup, "lens_0.png"),
            walls_lit: load(setup, "walls_lit.png"),
            walls_dim: load(setup, "walls_dim.png"),
            crescent_body: load(setup, "crescent_body.png"),
            crescent_pipe: load(setup, "crescent_pipe.png"),
            crescent_hot: load(setup, "crescent_hot.png"),
            crescent_glow: load(setup, "crescent_glow.png"),
            road_glow: load(setup, "road_glow.png"),
            dish: load(setup, "gforce_dish.png"),
            beads: load(setup, "prebuild/computed/water_beads.png"),
        }
    }

    /// The sky inside the sky window (the caller has leaned the frame), scrolled left by
    /// `scroll` local px: the rendered plate, wrapping, or a procedural dusk gradient.
    pub fn draw_sky(&self, p: &mut Painter<'_>, g: &Geom, window: &[Vec2], scroll: f32, tint: Color) {
        let shape = Shape::Polygon { points: window };
        if let Some(image) = self.sky {
            let w = g.sky.width();
            let x = -scroll.rem_euclid(w.max(1.0));
            let rect = g.sky.translate(vec2(x, 0.0));
            p.fill(&shape, ImagePaint::new(image, rect).repeat().tint(tint));
            return;
        }
        p.fill(
            &shape,
            Gradient::linear(vec2(0.0, g.sky.min.y), vec2(0.0, g.horizon))
                .stop(0.0, rgb(SKY_TOP))
                .stop(0.7, rgb(SKY_MID))
                .stop(1.0, rgb(SKY_LOW)),
        );
    }

    /// The unlit tunnel walls (a dim halftone in `tint`). Without the plate, nothing: the ribs
    /// carry the tunnel.
    pub fn draw_walls_dim(&self, p: &mut Painter<'_>, g: &Geom, tint: Color) {
        if let Some(image) = self.walls_dim {
            tinted(p, &Shape::rect(g.walls_rect), image, g.walls_rect, tint);
        }
    }

    /// The lit tunnel walls inside `reveal` (a circle: everything from the far end out to it is
    /// lit), in `tint`; then the shift zone (the annulus `hot`, inner and outer radius about the
    /// tunnel centre) again in `hot_tint`. Returns false without the plate (the caller draws the
    /// procedural rings).
    pub fn draw_walls_lit(
        &self,
        p: &mut Painter<'_>,
        g: &Geom,
        reveal: (Vec2, f32),
        tint: Color,
        hot: Option<(f32, f32, Color)>,
    ) -> bool {
        let Some(image) = self.walls_lit else {
            return false;
        };
        let (c, r) = reveal;
        if r > 0.5 {
            tinted(p, &Shape::circle(c, r), image, g.walls_rect, tint);
        }
        if let Some((r0, r1, hot_tint)) = hot {
            if r1 > r0 + 0.5 {
                let mid = (r0 + r1) * 0.5;
                tinted(p, &Shape::ring(g.tunnel, mid, r1 - r0), image, g.walls_rect, hot_tint);
            }
        }
        true
    }

    /// The tunnel hardware (the ring ribs and the road) below the horizon (above it the sky is
    /// clear; the lit walls carry the rings there): the rendered plate, or the procedural ribs
    /// and road. The road then dissolves into the black before the tube's rim.
    pub fn draw_assembly(&self, p: &mut Painter<'_>, g: &Geom) {
        match self.assembly {
            Some(image) => p.scoped(|p| {
                let below = Rect::from_points(vec2(g.assembly_rect.min.x, g.horizon - 1.0), g.assembly_rect.max);
                p.clip(below, 0.0);
                p.fill(&Shape::rect(g.assembly_rect), ImagePaint::new(image, g.assembly_rect));
            }),
            None => fallback_tunnel(p, g),
        }
        // A little wider than the road, so the plate's own edge strips dissolve with it.
        // The asphalt darkens toward the driver (the horizon keeps its light), and the plate's
        // road, which runs a little past the floor, dissolves before its end.
        let f = g.floor().map(|q| {
            let y = if q.y > g.horizon {
                g.assembly_rect.max.y + 2.0
            } else {
                q.y
            };
            vec2(q.x * 1.08 + q.x.signum() * 4.0, y)
        });
        // The fade stays inside the tube (the plate is clear outside it, `trim_to_tube` in
        // asset-forge): an opaque black pixel under the crescents' glow would show the glow
        // several times too bright, with this polygon's straight edges (`bezel::over_clear`).
        let tube = g.ring(RINGS - 1).1 + 8.0;
        p.scoped(|p| {
            p.clip(
                Rect::from_points(g.tunnel - vec2(tube, tube), g.tunnel + vec2(tube, tube)),
                tube,
            );
            p.fill(
                &Shape::Polygon { points: &f },
                Gradient::linear(vec2(0.0, g.horizon), vec2(0.0, g.floor_bottom))
                    .stop(0.0, Color::BLACK.with_alpha(0.15))
                    .stop(0.35, Color::BLACK.with_alpha(0.5))
                    .stop(0.8, Color::BLACK.with_alpha(0.98))
                    // Fully black at the plate's end, so no faint edge of the plate shows (OLED).
                    .stop(0.95, Color::BLACK),
            );
        });
    }

    /// The road's light near the limiter, from the horizon down to `front` (local y), in `tint`:
    /// the plate, or a gradient.
    pub fn draw_road_glow(&self, p: &mut Painter<'_>, g: &Geom, front: f32, tint: Color) {
        let front = front.clamp(g.horizon, g.floor_bottom);
        if front <= g.horizon + 0.5 {
            return;
        }
        let s = (front - g.horizon) / (g.floor_bottom - g.horizon);
        let half = g.floor_top_half + (g.floor_bottom_half - g.floor_top_half) * s;
        let pts = [
            vec2(-g.floor_top_half, g.horizon),
            vec2(g.floor_top_half, g.horizon),
            vec2(half, front),
            vec2(-half, front),
        ];
        let shape = Shape::Polygon { points: &pts };
        if let Some(image) = self.road_glow {
            tinted(p, &shape, image, g.road_rect, tint);
            return;
        }
        p.fill(
            &shape,
            Gradient::linear(vec2(0.0, g.horizon), vec2(0.0, g.floor_bottom))
                .stop(0.0, tint)
                .stop(0.5, tint.fade(0.35))
                .stop(1.0, Color::TRANSPARENT),
        );
    }

    /// Both crescents: the body, the light pipe and the glow from the plates (the right is the
    /// left mirrored about the tunnel's axis), or the procedural lune.
    pub fn draw_crescents(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, light: CrescentLight) {
        let primary = pal.primary;
        let pipe = pal.primary_text.lerp(pal.shift, light.pipe_white.clamp(0.0, 1.0));
        let have = self.crescent_body.is_some();
        for side in [-1.0_f32, 1.0] {
            p.scoped(|p| {
                if side > 0.0 {
                    p.transform(&Affine::scale_xy(-1.0, 1.0));
                }
                if let Some(image) = self.crescent_glow {
                    tinted(
                        p,
                        &Shape::rect(g.crescent_glow_rect),
                        image,
                        g.crescent_glow_rect,
                        primary.fade(light.glow),
                    );
                }
                if let Some(image) = self.crescent_body {
                    tinted(
                        p,
                        &Shape::rect(g.crescent_rect),
                        image,
                        g.crescent_rect,
                        primary.fade(light.body),
                    );
                }
                if let Some(image) = self.crescent_pipe {
                    tinted(
                        p,
                        &Shape::rect(g.crescent_rect),
                        image,
                        g.crescent_rect,
                        pipe.fade(light.pipe),
                    );
                }
                if let Some(image) = self.crescent_hot {
                    tinted(
                        p,
                        &Shape::rect(g.crescent_rect),
                        image,
                        g.crescent_rect,
                        primary.lerp(pal.roles.ink, 0.45).fade(light.hot),
                    );
                }
            });
        }
        if have {
            return;
        }
        let inner = (g.crescent_r - g.crescent_w) / g.crescent_r;
        let red = primary.fade(light.body);
        let paint = Gradient::radial(g.tunnel, g.crescent_r)
            .stop(inner, red.fade(0.25))
            .stop(1.0 - (1.0 - inner) * 0.2, red.fade(0.8))
            .stop(1.0, red);
        for side in [-1.0, 1.0] {
            let mut pts = [Vec2::ZERO; CRESCENT_SAMPLES * 2];
            let n = crescent_polygon(g, side, &mut pts);
            p.fill(&Shape::Polygon { points: &pts[..n] }, paint);
        }
    }

    /// Water bead `i` (of the prebuild's 4 x 4 sheet of 32 px cells: a refraction rim and a
    /// highlight) centred on `at`, `size` px across, at `light`. Returns false without the sheet.
    pub fn draw_bead(&self, p: &mut Painter<'_>, at: Vec2, i: usize, size: f32, light: f32) -> bool {
        let Some(image) = self.beads else {
            return false;
        };
        let (col, row) = ((i % 4) as f32, ((i / 4) % 4) as f32);
        let rect = Rect::from_center_size(at, Vec2::splat(size.max(2.0)));
        let mut paint = ImagePaint::new(image, rect).tint(Color::srgb8(255, 255, 255, 255).fade(light));
        paint.uv = Rect::from_points(vec2(col * 0.25, row * 0.25), vec2(col * 0.25 + 0.25, row * 0.25 + 0.25));
        p.fill(&Shape::rect(rect), paint);
        true
    }

    /// The G-Force widget's body: the lit dish in `tint` under the smoked lens, or a procedural
    /// dish.
    pub fn draw_dish(&self, p: &mut Painter<'_>, g: &Geom, tint: Color) {
        let c = g.g_widget;
        match self.dish {
            Some(image) => tinted(p, &Shape::circle(c, g.widget_r), image, g.dish_rect, tint),
            None => p.fill(
                &Shape::circle(c, g.widget_r),
                Gradient::radial(c, g.widget_r)
                    .stop(0.0, tint.fade(0.03))
                    .stop(0.75, tint.fade(0.18))
                    .stop(1.0, tint.fade(0.45)),
            ),
        }
        if let Some(image) = self.lens {
            let rect = g.widget_rect(c, g.lens_margin);
            p.scoped(|p| {
                p.set_opacity(0.12);
                p.fill(&Shape::rect(rect), ImagePaint::new(image, rect));
            });
        }
    }
}

/// The procedural tunnel: the ring ribs (faint above the horizon, where the sky shows through
/// them) and the road.
fn fallback_tunnel(p: &mut Painter<'_>, g: &Geom) {
    let top = g.horizon - g.ceiling_fade;
    for k in 0..RINGS {
        let (c, r) = g.ring(k);
        let u = (k as f32 + 1.0) / RINGS as f32;
        let line = rgb(RING_LINE).intensity(0.9 - 0.3 * u);
        p.fill(
            &Shape::ring(c, r, 1.0 + 1.6 * u),
            Gradient::linear(vec2(0.0, top), vec2(0.0, g.horizon))
                .stop(0.0, line.fade(g.ceiling_floor))
                .stop(1.0, line),
        );
    }
    let f = g.floor();
    p.fill(
        &Shape::Polygon { points: &f },
        Gradient::linear(vec2(0.0, g.horizon), vec2(0.0, g.floor_bottom))
            .stop(0.0, rgb(ROAD_TOP))
            .stop(0.3, Color::srgb8(12, 13, 16, 255))
            .stop(0.8, Color::srgb8(3, 3, 4, 255))
            .stop(1.0, Color::TRANSPARENT),
    );
    let edge = Gradient::linear(vec2(0.0, g.horizon), vec2(0.0, g.floor_bottom))
        .stop(0.0, rgb(ROAD_EDGE).intensity(0.5))
        .stop(1.0, Color::TRANSPARENT);
    p.fill(&Shape::line(f[0], f[3], 1.6), edge);
    p.fill(&Shape::line(f[1], f[2], 1.6), edge);
}

/// The outline of the left (`side` −1) or right crescent (a lune), into `out`; returns the
/// number of points.
pub(super) fn crescent_polygon(g: &Geom, side: f32, out: &mut [Vec2; CRESCENT_SAMPLES * 2]) -> usize {
    let n = CRESCENT_SAMPLES;
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        out[i] = g.crescent_point(t, 0.0, side);
        out[2 * n - 1 - i] = g.crescent_point(t, 1.0, side);
    }
    2 * n
}

/// True when every plate loaded (tests and the handover's asset check).
#[cfg(test)]
#[allow(dead_code)]
pub(super) fn all_loaded(plates: &Plates) -> bool {
    [
        plates.sky,
        plates.assembly,
        plates.lens,
        plates.walls_lit,
        plates.walls_dim,
        plates.crescent_body,
        plates.crescent_pipe,
        plates.crescent_hot,
        plates.crescent_glow,
        plates.road_glow,
        plates.dish,
    ]
    .iter()
    .all(Option::is_some)
}
