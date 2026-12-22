//! The OEM dash scrim and the binnacle ambient wash, drawn with the kit
//! (`docs/design/SCRIM_FIT.md` §2 and §3).
//!
//! Both draw in cluster local space (4K px at scale 1.0 around the anchor), so they follow the
//! cluster's anchor and scale; `ScrimFit` cancels the cockpit height offset, so the dome stays
//! on the factory binnacle when the user raises or lowers the cluster. Draw them before the cluster: game frame, scrim,
//! wash, cluster, OSD.
//!
//! ```no_run
//! # use fh6_kit::{scrim, Painter, Color};
//! # use fh6_core::{AppConfig, FitView, ScrimFit};
//! # fn draw(p: &mut Painter<'_>, cfg: &AppConfig) {
//! let fit = ScrimFit::from_config(cfg, FitView::Cockpit);
//! // The soft black (a car with no fit is all in it): `kit.set_pools(scrim::pools(...))`.
//! scrim::draw_scrim(p, &fit);
//! let wash = scrim::Wash::from_config(cfg, p.palette().primary);
//! scrim::draw_wash(p, &fit, wash);
//! # }
//! ```
use crate::cluster::{Layout, Setup};
use crate::color::Color;
use crate::math::{vec2, Affine, Rect, Vec2};
use crate::paint::{Gradient, ImageId, ImagePaint};
use crate::painter::Painter;
use crate::pool::{Pool, Pools};
use crate::shape::{blob_distance, Dome, Glow, Piece, Shape, Stroke};
use fh6_core::config::{AppConfig, ScrimStyle};
use fh6_core::fit::ScrimFit;
use fh6_core::stencil::{ref_to_target, GaugeShape, Stencil, MAX_SHAPES};

/// The wash's lowest visible alpha (SCRIM_FIT §3: 12–35 of 255).
pub const WASH_ALPHA_MIN: f32 = 12.0 / 255.0;
/// The wash's highest alpha.
pub const WASH_ALPHA_MAX: f32 = 35.0 / 255.0;
/// Width of the lip line in device pixels (SCRIM_FIT §3: 1–2 px).
pub const WASH_LIP_PX: f32 = 1.5;
/// The lip only runs along the top of the dome: above `center.y - WASH_TOP_FRACTION * b`.
pub const WASH_TOP_FRACTION: f32 = 0.7;
/// Sigma of the faint halo outside the lip, in device pixels.
pub const WASH_HALO_PX: f32 = 3.0;

/// The kit dome for a scrim fit.
#[must_use]
pub fn dome(fit: &ScrimFit) -> Dome {
    Dome {
        center: vec2(fit.center.0, fit.center.1),
        semi_axes: vec2(fit.semi_axes.0, fit.semi_axes.1),
        exponent_top: fit.exponent_top,
        exponent_bottom: fit.exponent_bottom,
        feather_top: fit.feather.0,
        feather_side: fit.feather.1,
        feather_bottom: fit.feather.2,
        void_half_width: fit.void_half_width,
        void_top: fit.void_top,
        void_feather: fit.void_feather,
    }
}

/// Draws the scrim in the fit's style. The dome: pure `#000000` at `opacity` in the core,
/// smoothstep feather (dithered), steering-column void open. The carbon plate (Scrim v3): a
/// bolted forged-carbon blanking plate cut to the car's own dials ([`ScrimFit::stencil`]), fixed
/// on the factory binnacle (drawn in the cluster's local space through [`ScrimFit::to_local`], so
/// it follows the cluster when the OSD moves it). Without its
/// pieces loaded the plate is drawn flat in the cowl's tone (never the dome). Nothing is drawn at
/// 0% or with the style off, nor for a car with no fit: its black cover is in [`pools`].
pub fn draw_scrim(p: &mut Painter<'_>, fit: &ScrimFit) {
    draw_scrim_with(p, fit, PlateLook::DEFAULT);
}

/// How dark and how faded the carbon plate reads (TJX, 2026-12-15: "dark faded forged carbon").
/// The face is a flat dark base with the carbon laid over it at part strength, so the flakes
/// stay as a faint weave instead of a bright grey camouflage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlateLook {
    /// The face's median as a share of the cowl's luminance (darker than the dash around it).
    pub dark: f32,
    /// How much of the carbon shows over the flat base, 0..=1 (lower is more faded).
    pub fade: f32,
    /// The machined edge's light at its brightest (linear).
    pub edge: f32,
    /// Anodised Dzus: the colour the fasteners take (the dash's primary), or bare metal.
    pub bolts: Option<Color>,
    /// The blend the plate's pieces are joined with (4K reference px), or `None` for
    /// [`plate_fuse`]'s choice. Reviews set it to compare a true cut round the dials with the
    /// fused plate.
    pub fuse: Option<f32>,
    /// The hood lip's shadow on the plate's top edge, 0..=1 (its alpha at the lip; 0 draws none).
    /// It fades out [`LIP_SHADOW`] below the lip.
    pub lip_shadow: f32,
}

impl PlateLook {
    /// Dark: the face at 0.45 times the cowl, 40% carbon.
    pub const DARK: Self = Self {
        dark: 0.45,
        fade: 0.40,
        edge: 0.08,
        bolts: None,
        fuse: None,
        lip_shadow: 0.0,
    };
    /// Darker: 0.30 times the cowl, 30% carbon.
    pub const DARKER: Self = Self {
        dark: 0.30,
        fade: 0.30,
        edge: 0.06,
        bolts: None,
        fuse: None,
        lip_shadow: 0.0,
    };
    /// Darkest: 0.20 times the cowl, 22% carbon.
    pub const DARKEST: Self = Self {
        dark: 0.20,
        fade: 0.22,
        edge: 0.045,
        bolts: None,
        fuse: None,
        lip_shadow: 0.0,
    };
    /// What the overlay draws: the darkest look (TJX, 2026-12-15: "frosted darkest") with the
    /// hood lip's shadow across the plate's top at [`LIP_SHADOW_ALPHA`] (the recommended plate of
    /// the opacity and shape study; Lead · Design accepted the static lip shadow, 2026-12-16).
    pub const DEFAULT: Self = Self {
        lip_shadow: LIP_SHADOW_ALPHA,
        ..Self::DARKEST
    };

    /// The same look with the fasteners anodised in `colour`.
    #[must_use]
    pub fn anodised(self, colour: Color) -> Self {
        Self {
            bolts: Some(colour),
            ..self
        }
    }

    /// The same look with the plate's pieces joined by a `fuse` blend (4K reference px; 0 is the
    /// plain union).
    #[must_use]
    pub fn fused(self, fuse: f32) -> Self {
        Self {
            fuse: Some(fuse.max(0.0)),
            ..self
        }
    }

    /// The same look with the hood lip's shadow on the plate's top at `alpha` (0..=1).
    #[must_use]
    pub fn with_lip_shadow(self, alpha: f32) -> Self {
        Self {
            lip_shadow: if alpha.is_finite() { alpha.clamp(0.0, 1.0) } else { 0.0 },
            ..self
        }
    }

    /// The face's median (linear) for a cowl of `cowl_luma` (0 or less: [`DEFAULT_COWL`]).
    #[must_use]
    pub fn median(self, cowl_luma: f32) -> f32 {
        let cowl = if cowl_luma.is_finite() && cowl_luma > 0.0 {
            cowl_luma
        } else {
            DEFAULT_COWL
        };
        (self.dark.clamp(0.0, 1.0) * cowl).clamp(0.0, PLATE_EDGE_LIGHT)
    }
}

/// [`draw_scrim`] with a chosen plate look (reviews compare looks with it).
pub fn draw_scrim_with(p: &mut Painter<'_>, fit: &ScrimFit, look: PlateLook) {
    if !fit.visible() || fit.is_cover() {
        return;
    }
    let plates = *p.images().scrim_plates();
    let (body, p50) = match fit.style {
        ScrimStyle::Off => return,
        ScrimStyle::Dome => {
            let o = fit.opacity.clamp(0.0, 1.0);
            p.fill(&Shape::Dome(dome(fit)), Color::BLACK.with_alpha(o));
            return;
        }
        ScrimStyle::CarbonGloss => (plates.gloss, GLOSS_P50),
        ScrimStyle::CarbonFrosted => (plates.frosted, FROSTED_P50),
    };
    draw_plate(p, fit, body, p50, plates.dzus, look);
}

/// How far apart two dials may sit and still share one plate: the smooth-union blend length
/// (4K reference px). A 911's five dials or a tach beside a screen become one plate.
pub const PLATE_FUSE: f32 = 56.0;
/// The blend where a hood lip meets the plate's body: small, because the smooth union swells an
/// edge by up to `ln 2` times the blend where two pieces meet (56 px would flare the plate's top
/// by 39 px past the board).
pub const LIP_FUSE: f32 = 12.0;

/// The blend a stencil's pieces are joined with: [`LIP_FUSE`] for a plate with a hood lip,
/// [`PLATE_FUSE`] for separate dials.
#[must_use]
pub fn plate_fuse(stencil: &Stencil) -> f32 {
    if stencil.shapes().iter().any(|s| matches!(s, GaugeShape::Arch { .. })) {
        LIP_FUSE
    } else {
        PLATE_FUSE
    }
}
/// How far below the hood lip its shadow on the plate fades out (4K reference px).
pub const LIP_SHADOW: f32 = 72.0;
/// The hood lip's shadow at the lip in the shipped look (alpha; the study's "fill100lip").
pub const LIP_SHADOW_ALPHA: f32 = 0.55;
/// The dark shadow gap around the plate, under the cowl lip (Scrim v3 clean pass: 4 px).
pub const PLATE_GAP: f32 = 4.0;
/// The machined edge: one light line just inside the outline (clean pass: 2.5 px).
pub const PLATE_EDGE: f32 = 2.5;
/// The machined edge's light at its brightest (linear; under the 0.20 cap for static parts).
pub const PLATE_EDGE_LIGHT: f32 = 0.16;
/// One repeat of the plate face (one texel per device pixel at 4K).
pub const PLATE_TILE: f32 = 2048.0;
/// Size of a Dzus fastener (clean pass: 22 px).
pub const FASTENER: f32 = 22.0;
/// How deep inside the plate a fastener's edge sits.
pub const FASTENER_INSET: f32 = 10.0;
/// Median linear luminance of the gloss face (`assets/scrim/plate/gloss/body.png` after the A10
/// cap, measured 2026-12-15).
pub const GLOSS_P50: f32 = 0.019;
/// Median linear luminance of the frosted face (same measurement).
pub const FROSTED_P50: f32 = 0.048;
/// The cowl's luminance when the calibration has not sampled it: the reference cockpit's cowl
/// next to the dials (Scrim v3 board, 0.040).
pub const DEFAULT_COWL: f32 = 0.040;
/// The plate's median sits at this share of the cowl's (the board: 0.6–0.9 times the cowl).
pub const TONE_OF_COWL: f32 = 0.75;

/// The carbon's tone multiplier for a face whose median luminance is `p50`: it brings the face's
/// median to [`TONE_OF_COWL`] times the cowl, and never brightens the face (the A10 cap holds).
#[must_use]
pub fn plate_tone(cowl_luma: f32, p50: f32) -> f32 {
    let cowl = if cowl_luma.is_finite() && cowl_luma > 0.0 {
        cowl_luma
    } else {
        DEFAULT_COWL
    };
    if !(p50.is_finite() && p50 > 0.0) {
        return 1.0;
    }
    (TONE_OF_COWL * cowl / p50).clamp(0.1, 1.0)
}

/// The transform from 4K reference screen px into the cockpit cluster's local units.
#[must_use]
pub fn reference_to_local(fit: &ScrimFit) -> Affine {
    let s = fit.cluster_scale.max(1e-3);
    Affine::translate(vec2(-fit.cluster_origin.0, -fit.cluster_origin.1)).then(&Affine::scale(1.0 / s))
}

/// The plate's outline as kit pieces (at most [`MAX_SHAPES`], no allocation).
#[must_use]
pub fn plate_pieces(stencil: &Stencil) -> ([Piece; MAX_SHAPES], usize) {
    let mut pieces = [Piece::circle(vec2(0.0, 0.0), 0.0); MAX_SHAPES];
    let mut n = 0;
    for (slot, shape) in pieces.iter_mut().zip(stencil.shapes()) {
        *slot = match *shape {
            GaugeShape::Circle { cx, cy, r } => Piece::circle(vec2(cx, cy), r),
            GaugeShape::RoundRect { x0, y0, x1, y1, r } => {
                Piece::round_rect(Rect::from_points(vec2(x0, y0), vec2(x1, y1)), r)
            }
            GaugeShape::Arch { cx, cy, r, w, a } => {
                Piece::arc(vec2(cx, cy), r, 2.0 * w, -std::f32::consts::FRAC_PI_2 - a, 2.0 * a)
            }
        };
        n += 1;
    }
    (pieces, n)
}

/// The four Dzus fasteners: one in each corner of the plate, found by walking from each corner of
/// the plate's bounds towards its centre until the fastener sits [`FASTENER_INSET`] inside.
#[must_use]
pub fn fastener_centres(pieces: &[Piece], smooth: f32) -> Option<[Vec2; 4]> {
    let (mut lo, mut hi) = (
        vec2(f32::INFINITY, f32::INFINITY),
        vec2(f32::NEG_INFINITY, f32::NEG_INFINITY),
    );
    for piece in pieces {
        let b = piece.outline.bounds();
        lo = vec2(lo.x.min(b.min.x), lo.y.min(b.min.y));
        hi = vec2(hi.x.max(b.max.x), hi.y.max(b.max.y));
    }
    if !(lo.x.is_finite() && hi.x.is_finite()) {
        return None;
    }
    let centre = (lo + hi) * 0.5;
    let need = -(FASTENER * 0.5 + FASTENER_INSET);
    let corner = |c: Vec2| -> Vec2 {
        // 64 steps along the diagonal: the plate's corner region is reached within a few.
        for i in 0..=64 {
            let t = i as f32 / 64.0;
            let q = c + (centre - c) * t;
            if blob_distance(pieces, smooth, q) <= need {
                return q;
            }
        }
        centre
    };
    Some([
        corner(vec2(lo.x, lo.y)),
        corner(vec2(hi.x, lo.y)),
        corner(vec2(lo.x, hi.y)),
        corner(vec2(hi.x, hi.y)),
    ])
}

/// Draws the carbon plate in screen space: the shadow gap, the tiled face in the cowl's tone, the
/// machined edge lit from the top left, then the four Dzus. It fades with the fit's opacity.
fn draw_plate(
    p: &mut Painter<'_>,
    fit: &ScrimFit,
    body: Option<ImageId>,
    p50: f32,
    dzus: Option<ImageId>,
    look: PlateLook,
) {
    let (pieces, n) = plate_pieces(&fit.stencil);
    let pieces = &pieces[..n];
    if pieces.is_empty() {
        return;
    }
    let o = fit.opacity.clamp(0.0, 1.0);
    let smooth = look
        .fuse
        .filter(|f| f.is_finite())
        .map_or_else(|| plate_fuse(&fit.stencil), |f| f.max(0.0));
    let shape = Shape::Blob { pieces, smooth };
    let Some((lo, hi)) = blob_bounds(pieces) else { return };
    let centres = p
        .images()
        .scrim_fasteners(&fit.stencil, smooth, || fastener_centres(pieces, smooth));
    p.scoped(|p| {
        p.transform(&reference_to_local(fit));
        // Strokes that carry an edge keep at least one device pixel at any screen size.
        let px = p.device_px();
        p.stroke(
            &shape,
            Color::BLACK.with_alpha(0.9 * o),
            Stroke::outer(PLATE_GAP.max(px)),
        );
        // The flat dark base, then the carbon at `look.fade` over it with the same median: the
        // flakes keep their pattern but lose most of their contrast.
        let m = look.median(fit.cowl_luma);
        p.fill(&shape, Color::linear(m, m, m, o));
        if let Some(body) = body {
            let tone = if p50.is_finite() && p50 > 0.0 {
                (m / p50).clamp(0.0, 1.0)
            } else {
                1.0
            };
            // One texel per device pixel at any screen size: the flakes keep the size the asset
            // check passed.
            // A plate wider than the tile stretches it instead of repeating it: the tile's edges do
            // not match, so a repeat shows as a hard seam.
            let tile = plate_tile(lo, hi, smooth, px);
            let tint = Color::linear(tone, tone, tone, 1.0).fade(o * look.fade.clamp(0.0, 1.0));
            p.fill(&shape, ImagePaint::new(body, tile).repeat().tint(tint));
        }
        let shadow = look.lip_shadow.clamp(0.0, 1.0) * o;
        if shadow > 0.0 {
            // The hood's lip shades the plate's top: dark at the lip, gone LIP_SHADOW below it,
            // following the lip's arc when the stencil has one (a level band otherwise).
            let lip = fit.stencil.shapes().iter().find_map(|s| match *s {
                GaugeShape::Arch { cx, cy, r, w, .. } => Some((vec2(cx, cy), r + w)),
                _ => None,
            });
            let (dark, clear) = (Color::BLACK.with_alpha(shadow), Color::BLACK.with_alpha(0.0));
            let paint = match lip {
                Some((centre, outer)) if outer > LIP_SHADOW => Gradient::radial(centre, outer)
                    .stop((outer - LIP_SHADOW) / outer, clear)
                    .stop(1.0, dark),
                _ => Gradient::linear(lo, vec2(lo.x, lo.y + LIP_SHADOW))
                    .stop(0.0, dark)
                    .stop(1.0, clear),
            };
            p.fill(&shape, paint);
        }
        let e = look.edge.clamp(0.0, PLATE_EDGE_LIGHT);
        let edge = Gradient::linear(lo, hi)
            .stop(0.0, Color::linear(e, e, e, o))
            .stop(0.45, Color::linear(e * 0.35, e * 0.35, e * 0.35, o))
            .stop(1.0, Color::linear(e * 0.12, e * 0.12, e * 0.12, o));
        p.stroke(&shape, edge, Stroke::inner(PLATE_EDGE.max(px)));
        if let (Some(dzus), Some(centres)) = (dzus, centres) {
            let size = vec2(FASTENER, FASTENER);
            // Anodising tints the metal (a multiply: it never brightens the capped fastener).
            let tint = look
                .bolts
                .map_or(Color::WHITE, |c| Color::WHITE.lerp(c.with_alpha(1.0), 0.85))
                .fade(o);
            for c in centres {
                let r = Rect::from_center_size(c, size);
                p.fill(&Shape::rect(r), ImagePaint::new(dzus, r).tint(tint));
            }
        }
    });
}

/// Where the plate's face is laid: one square tile over the whole plate, its swell from the smooth
/// union included, so it never repeats inside the outline. `px` is one device pixel in 4K
/// reference px.
fn plate_tile(lo: Vec2, hi: Vec2, smooth: f32, px: f32) -> Rect {
    let swell = smooth.max(0.0) * std::f32::consts::LN_2 * MAX_SHAPES.ilog2() as f32;
    let need = (hi.x - lo.x).max(hi.y - lo.y) + 2.0 * swell;
    let side = (PLATE_TILE * px).max(need);
    Rect::from_xywh(lo.x - swell, lo.y - swell, side, side)
}

fn blob_bounds(pieces: &[Piece]) -> Option<(Vec2, Vec2)> {
    let mut it = pieces.iter().map(|piece| piece.outline.bounds());
    let first = it.next()?;
    let (lo, hi) = it.fold((first.min, first.max), |(lo, hi), b| {
        (
            vec2(lo.x.min(b.min.x), lo.y.min(b.min.y)),
            vec2(hi.x.max(b.max.x), hi.y.max(b.max.y)),
        )
    });
    Some((lo, hi))
}

/// What the scrim covers, in the cluster's local units: the dome's bounds, or the carbon plate's
/// with its shadow gap (for the idle dim's area and reviews).
#[must_use]
pub fn bounds(fit: &ScrimFit) -> Rect {
    match (fit.style, fit.stencil.bounds()) {
        (ScrimStyle::CarbonGloss | ScrimStyle::CarbonFrosted, Some((x0, y0, x1, y1))) => {
            let g = PLATE_GAP + PLATE_FUSE;
            let (a, b) = (fit.to_local((x0 - g, y0 - g)), fit.to_local((x1 + g, y1 + g)));
            Rect::from_points(vec2(a.0, a.1), vec2(b.0, b.1))
        }
        _ => dome(fit).bounds(),
    }
}

/// The fit held on the factory binnacle for a cluster drawn through `base`, the cockpit's own
/// layout (before the OSD glides it or the pixel orbit moves it): the clamp that keeps a scaled or
/// lowered cluster on the screen moves the cluster, never what covers the dials.
#[must_use]
pub fn pinned(mut fit: ScrimFit, base: &Layout) -> ScrimFit {
    let (k, dx) = ref_to_target(base.target);
    let origin = base.to_target(vec2(0.0, 0.0));
    fit.cluster_origin = ((origin.x - dx) / k, origin.y / k);
    fit.cluster_scale = base.scale / k;
    fit
}

/// The scrim's soft black for `Kit::set_pools`, under everything drawn (so glass refracts it as
/// well): the [`cover`] of a car with no fit, or the [`void_pool`] behind the cluster.
#[must_use]
pub fn pools(fit: &ScrimFit, layout: &Layout, cap: f32) -> Pools {
    let mut pools = cover(fit, layout);
    if let Some(pool) = void_pool(fit, layout, cap) {
        pools.push(pool);
    }
    pools
}

/// Softness of the cover's edge (4K reference px).
pub const COVER_SIGMA: f32 = 24.0;

/// Black over the whole binnacle of a car with no fit ([`ScrimFit::is_cover`]), opaque at the
/// fit's opacity. Empty for a fitted car, for the dome and when the scrim is off.
#[must_use]
pub fn cover(fit: &ScrimFit, layout: &Layout) -> Pools {
    let mut pools = Pools::NONE;
    if !fit.is_cover() || !fit.visible() {
        return pools;
    }
    let k = layout.scale / fit.cluster_scale.max(1e-3);
    let at = |x: f32, y: f32| {
        let (x, y) = fit.to_local((x, y));
        layout.to_target(vec2(x, y))
    };
    for shape in fit.stencil.shapes() {
        if let GaugeShape::RoundRect { x0, y0, x1, y1, r } = *shape {
            pools.push(Pool::RoundRect {
                rect: Rect::from_points(at(x0, y0), at(x1, y1)),
                radius: r * k,
                sigma: COVER_SIGMA * k,
                alpha: fit.opacity,
            });
        }
    }
    pools
}

/// The wheel-void pool behind the cluster (Scrim v3 §2b): a soft ellipse 1800 × 720 (4K px) under
/// the cluster, kept clear of the plate, at `fit.pool` (capped by `cap` for dashes with their own
/// housing). `None` when off, and for a car with no fit, whose [`cover`] backs the cluster.
#[must_use]
pub fn void_pool(fit: &ScrimFit, layout: &Layout, cap: f32) -> Option<Pool> {
    let alpha = fit.pool.min(cap).clamp(0.0, 1.0) * fit.opacity.clamp(0.0, 1.0);
    let plate = matches!(fit.style, ScrimStyle::CarbonGloss | ScrimStyle::CarbonFrosted);
    if alpha <= 0.0 || !plate || fit.is_cover() {
        return None;
    }
    let (k, _) = ref_to_target(layout.target);
    let (rx, ry) = (POOL_HALF.0 * k, POOL_HALF.1 * k);
    let origin = layout.to_target(vec2(0.0, 0.0));
    // The pool fades out exactly at its rim, so its top rim stays under the plate's lower edge.
    let plate_bottom = fit.stencil.bounds().map_or(f32::NEG_INFINITY, |b| {
        let (x, y) = fit.to_local((0.5 * (b.0 + b.2), b.3));
        layout.to_target(vec2(x, y)).y
    });
    let cy = origin.y.max(plate_bottom + ry);
    let pool = Pool::Ellipse {
        center: vec2(origin.x, cy),
        radii: vec2(rx, ry),
        alpha,
    };
    pool.is_visible().then_some(pool)
}

/// Half the wheel-void pool's size (4K reference px): 1800 × 720.
pub const POOL_HALF: (f32, f32) = (900.0, 360.0);
/// The pool's cap for dashes with their own housing (Retro VFD; Scrim v3: at most 0.5).
pub const POOL_HOUSED_CAP: f32 = 0.5;

/// The carbon plate's pieces, loaded once per kit by [`load_plates`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScrimPlates {
    /// One repeat of the gloss face.
    pub gloss: Option<ImageId>,
    /// One repeat of the frosted face.
    pub frosted: Option<ImageId>,
    /// The Dzus quarter-turn fastener.
    pub dzus: Option<ImageId>,
}

/// Loads the carbon plate's pieces from `assets/scrim/plate/` and keeps them in the kit's image
/// store for [`draw_scrim`]. A missing face leaves its finish flat in the cowl's tone.
pub fn load_plates(setup: &mut Setup<'_>) -> ScrimPlates {
    let Some(dir) = setup.assets.map(|a| a.join("scrim").join("plate")) else {
        return ScrimPlates::default();
    };
    let mut one = |rel: &str| -> Option<ImageId> {
        let path = dir.join(rel);
        if !path.is_file() {
            tracing::debug!(path = %path.display(), "no carbon plate piece: the dash blocker draws it flat");
            return None;
        }
        match setup.images.load_file(setup.device, setup.queue, &path, None) {
            Ok(id) => Some(id),
            Err(error) => {
                tracing::warn!(%error, file = rel, "a carbon plate piece did not load: the dash blocker draws it flat");
                None
            }
        }
    };
    let plates = ScrimPlates {
        gloss: one("gloss/body.png"),
        frosted: one("frosted/body.png"),
        dzus: one("dzus.png"),
    };
    setup.images.set_scrim_plates(plates);
    plates
}

/// The binnacle ambient wash: a thin arc of the cluster colour along the dome's top edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wash {
    /// Colour (the cluster palette's `primary`).
    pub color: Color,
    /// Peak alpha, 0 (off) or [`WASH_ALPHA_MIN`]..=[`WASH_ALPHA_MAX`].
    pub alpha: f32,
}

impl Wash {
    /// The wash from `AmbientGlowEnabled` / `AmbientGlowIntensity` (0..1 maps onto alpha 12–35).
    /// `NightAmbientGlowEnabled` lifts the intensity to at least
    /// `NightAmbientGlowIntensityPct` / 100 ("brighter at night").
    #[must_use]
    pub fn from_config(cfg: &AppConfig, color: Color) -> Self {
        if !cfg.ambient_glow_enabled {
            return Self { color, alpha: 0.0 };
        }
        let mut k = if cfg.ambient_glow_intensity.is_finite() {
            cfg.ambient_glow_intensity.clamp(0.0, 1.0)
        } else {
            0.25
        };
        if cfg.night_ambient_glow_enabled {
            k = k.max((cfg.night_ambient_glow_intensity_pct.clamp(0, 100) as f32) / 100.0);
        }
        Self {
            color,
            alpha: WASH_ALPHA_MIN + (WASH_ALPHA_MAX - WASH_ALPHA_MIN) * k,
        }
    }
}

/// Draws the wash on top of the scrim. Its alpha scales with the scrim opacity (no dome, no
/// lip), and it is only ever a line and a faint halo, never a fill.
pub fn draw_wash(p: &mut Painter<'_>, fit: &ScrimFit, wash: Wash) {
    let a = wash.alpha.clamp(0.0, WASH_ALPHA_MAX) * fit.opacity.clamp(0.0, 1.0);
    if !fit.visible() || fit.style != ScrimStyle::Dome || a <= 0.0 {
        return;
    }
    let d = dome(fit);
    let (cx, cy) = fit.center;
    let (sa, sb) = fit.semi_axes;
    let top = cy - sb;
    let clip_bottom = cy - WASH_TOP_FRACTION * sb;
    let feather = fit.feather.0.max(fit.feather.1);
    let clip = Rect::from_points(
        vec2(cx - sa - feather, top - feather),
        vec2(cx + sa + feather, clip_bottom),
    );
    // Fades out towards the ends of the arc so it never stops on a hard corner.
    let c = wash.color.with_alpha(1.0);
    let ramp = Gradient::linear(vec2(cx - sa, top), vec2(cx + sa, top))
        .stop(0.0, c.with_alpha(0.0))
        .stop(0.22, c.with_alpha(a * 0.6))
        .stop(0.5, c.with_alpha(a))
        .stop(0.78, c.with_alpha(a * 0.6))
        .stop(1.0, c.with_alpha(0.0));
    let shape = Shape::Dome(d);
    p.scoped(|p| {
        p.clip(clip, 0.0);
        // Fixed in device pixels: the spill stays a thin halo at any cluster scale.
        p.glow(&shape, ramp, Glow::new(WASH_HALO_PX * p.device_px(), 0.5));
        p.stroke(&shape, ramp, Stroke::rim_px(WASH_LIP_PX));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cluster::View;
    use crate::tokens::Tokens;
    use fh6_core::fit::{speed_zoom, FitView, SCREEN_CENTRE};
    use fh6_core::stencil::MEASURED_CARS;

    #[test]
    fn the_plate_face_never_repeats_inside_a_wide_plate() {
        // The 1983 Skyline's binnacle, 2060 px wide: wider than one 2048 px tile.
        let (lo, hi) = (vec2(880.0, 1654.0), vec2(2940.0, 2160.0));
        for px in [1.0, 2.0] {
            let tile = plate_tile(lo, hi, LIP_FUSE, px);
            assert!(tile.min.x <= lo.x && tile.min.y <= lo.y, "{tile:?}");
            assert!(tile.max.x >= hi.x && tile.max.y >= hi.y, "{tile:?}");
        }
        // A plate that fits keeps one texel per device pixel.
        let small = plate_tile(vec2(1672.0, 1415.0), vec2(2188.0, 1620.0), LIP_FUSE, 1.0);
        assert!((small.max.x - small.min.x - PLATE_TILE).abs() < 0.01);
    }

    #[test]
    fn dome_matches_the_fit() {
        let fit = ScrimFit::from_config(&AppConfig::default(), FitView::Cockpit);
        let d = dome(&fit);
        assert_eq!(d.center, vec2(0.0, -75.0));
        assert_eq!(d.semi_axes, vec2(640.0, 470.0));
        assert_eq!(d.feather_top, 96.0);
        assert_eq!(d.feather_side, 120.0);
        assert_eq!(d.feather_bottom, 140.0);
        assert_eq!(d.void_half_width, 110.0);
    }

    /// The reference car's plate.
    fn carbon() -> ScrimFit {
        let cfg = AppConfig {
            oem_gauge_shapes: Stencil::reference_plate(),
            oem_dash_style: ScrimStyle::CarbonFrosted,
            oem_dash_opaque_pct: 100,
            ..AppConfig::default()
        };
        ScrimFit::from_config(&cfg, FitView::Cockpit)
    }

    #[test]
    fn plate_look_options_are_bounded() {
        let d = PlateLook::DEFAULT;
        assert_eq!(
            (d.fuse, d.lip_shadow),
            (None, LIP_SHADOW_ALPHA),
            "the shipped look is the darkest plate with the hood lip's shadow"
        );
        assert_eq!(PlateLook { lip_shadow: 0.0, ..d }, PlateLook::DARKEST);
        assert_eq!(d.fused(-3.0).fuse, Some(0.0));
        assert_eq!(d.with_lip_shadow(2.0).lip_shadow, 1.0);
        assert_eq!(d.with_lip_shadow(f32::NAN).lip_shadow, 0.0);
    }

    #[test]
    fn the_plate_tone_sits_under_the_cowl_and_never_brightens() {
        // Frosted on the reference cowl: 0.75 x 0.040 / 0.048.
        let t = plate_tone(0.0, FROSTED_P50);
        assert!((t - 0.625).abs() < 1e-3, "{t}");
        // A bright cowl never lifts the face past its capped light.
        assert_eq!(plate_tone(0.5, GLOSS_P50), 1.0);
        // A black interior takes the face right down.
        assert!(plate_tone(0.002, FROSTED_P50) <= 0.1 + 1e-6);
        assert!(plate_tone(f32::NAN, f32::NAN).is_finite());
        // The plate looks are darker than the cowl, in order, and stay finite on a bad cowl.
        let cowl = DEFAULT_COWL;
        let looks = [PlateLook::DARK, PlateLook::DARKER, PlateLook::DARKEST];
        for w in looks.windows(2) {
            assert!(w[1].median(cowl) < w[0].median(cowl));
            assert!(w[1].fade < w[0].fade);
        }
        assert!(looks.iter().all(|l| l.median(cowl) < 0.5 * cowl));
        assert!(PlateLook::DEFAULT.median(f32::NAN).is_finite());
    }

    #[test]
    fn the_fasteners_sit_inside_the_plate() {
        let fit = carbon();
        let (pieces, n) = plate_pieces(&fit.stencil);
        let smooth = plate_fuse(&fit.stencil);
        assert_eq!(smooth, LIP_FUSE, "the reference plate has a hood lip");
        let centres = fastener_centres(&pieces[..n], smooth).unwrap();
        for c in centres {
            let d = blob_distance(&pieces[..n], smooth, c);
            assert!(d <= -(FASTENER * 0.5), "fastener at {c:?} is {d} from the edge");
        }
        // The lip does not flare the plate's top past the board's plate (x 1672–2188, ±8 px).
        for x in [1655.0, 2205.0] {
            for y in [1395.0, 1420.0, 1500.0] {
                assert!(blob_distance(&pieces[..n], smooth, vec2(x, y)) > 0.0, "({x}, {y})");
            }
        }
        // Two dials far apart still get four fasteners on the plate.
        let two = Stencil::from_shapes(&[
            GaugeShape::Circle {
                cx: 1780.0,
                cy: 1500.0,
                r: 90.0,
            },
            GaugeShape::Circle {
                cx: 2060.0,
                cy: 1500.0,
                r: 90.0,
            },
        ]);
        let (pieces, n) = plate_pieces(&two);
        assert_eq!(plate_fuse(&two), PLATE_FUSE);
        for c in fastener_centres(&pieces[..n], PLATE_FUSE).unwrap() {
            assert!(blob_distance(&pieces[..n], PLATE_FUSE, c) < 0.0, "{c:?}");
        }
    }

    #[test]
    fn the_pool_stays_clear_of_the_plate_and_off_with_the_dome() {
        let fit = carbon();
        let layout = Layout::centered(vec2(1920.0, 1835.0), 1.0, (3840, 2160));
        let Some(Pool::Ellipse { center, radii, alpha }) = void_pool(&fit, &layout, 1.0) else {
            panic!("a carbon plate in the cockpit has a pool");
        };
        assert!((alpha - 0.82).abs() < 1e-5);
        let bottom = fit.stencil.bounds().unwrap().3;
        assert!(center.y - radii.y >= bottom - 0.5, "the pool reaches the plate");
        assert!(void_pool(&fit, &layout, POOL_HOUSED_CAP).is_some_and(|p| match p {
            Pool::Ellipse { alpha, .. } => (alpha - 0.5).abs() < 1e-5,
            Pool::RoundRect { .. } => false,
        }));
        let dome = AppConfig {
            oem_dash_style: ScrimStyle::Dome,
            ..AppConfig::default()
        };
        let dome = ScrimFit::from_config(&dome, FitView::Cockpit);
        assert!(void_pool(&dome, &layout, 1.0).is_none());
    }

    #[test]
    fn a_car_with_no_fit_never_shows_a_factory_dial() {
        // TJX, 2026-12-16: in the cockpit without a wheel the factory dash never shows. Every dial
        // measured so far, on three screens, parked and at speed, whether or not the game widens
        // its view.
        let cfg = AppConfig {
            oem_dash_opaque_pct: 100,
            ..AppConfig::default()
        };
        for target in [(3840, 2160), (1920, 1080), (5120, 2160)] {
            let base = Layout::from_config(&cfg, &Tokens::default(), View::Cockpit, target);
            let (px, dx) = ref_to_target(target);
            let parked = pinned(ScrimFit::from_config(&cfg, FitView::Cockpit), &base);
            for mph in [0.0, 60.0, 130.0, 200.0, 261.0] {
                let fit = parked.at_speed(mph, &cfg);
                let pools = pools(&fit, &base, 1.0);
                assert_eq!(pools.as_slice().len(), 3, "the cover, and no wheel-void pool");
                let zoom = speed_zoom(mph, cfg.wheel_less_cockpit_fov);
                for (car, dials) in MEASURED_CARS {
                    for (dial, z) in dials.iter().flat_map(|d| [(d, 1.0), (d, zoom)]) {
                        let at = dial.transformed(SCREEN_CENTRE, (z, z), (0.0, 0.0));
                        let (x0, y0, x1, y1) = at.bounds();
                        for i in 0..=24 {
                            for j in 0..=24 {
                                let x = x0 + (x1 - x0) * i as f32 / 24.0;
                                let y = y0 + (y1 - y0) * j as f32 / 24.0;
                                if at.distance(x, y) > 0.0 {
                                    continue;
                                }
                                let p = vec2(x * px + dx, y * px);
                                let a = Pool::combined_alpha(pools.as_slice(), p);
                                assert!(a >= 0.998, "{car} at {mph} mph: ({x}, {y}) is {a} covered");
                            }
                        }
                    }
                }
            }
        }
        // A fitted car, the dome, 0% and the hood view have no cover.
        let layout = Layout::centered(vec2(1920.0, 1835.0), 1.0, (3840, 2160));
        let off = AppConfig {
            oem_dash_opaque_pct: 0,
            ..AppConfig::default()
        };
        let dome = AppConfig {
            oem_dash_style: ScrimStyle::Dome,
            ..AppConfig::default()
        };
        for fit in [
            carbon(),
            ScrimFit::from_config(&dome, FitView::Cockpit),
            ScrimFit::from_config(&off, FitView::Cockpit),
            ScrimFit::from_config(&cfg, FitView::Hood),
        ] {
            assert!(cover(&fit, &layout).as_slice().is_empty(), "{fit:?}");
        }
        assert_eq!(
            pools(&carbon(), &layout, 1.0).as_slice().len(),
            1,
            "the wheel-void pool"
        );
    }

    #[test]
    fn the_scrim_stays_on_the_dials_when_the_cluster_is_clamped() {
        // Lowered all the way and at full size, the cluster stops at the safe zone. What covers
        // the dials must not stop with it.
        for (height, scale) in [(0.0, 1.0), (-240.0, 1.0), (0.0, 1.4), (-240.0, 1.4), (240.0, 1.4)] {
            let cfg = AppConfig {
                cockpit_height_offset_px: height,
                cluster_scale: scale,
                ..AppConfig::default()
            };
            for target in [(3840, 2160), (1920, 1080), (5120, 2160)] {
                let base = Layout::from_config(&cfg, &Tokens::default(), View::Cockpit, target);
                let fit = pinned(ScrimFit::from_config(&cfg, FitView::Cockpit), &base);
                let (px, dx) = ref_to_target(target);
                for (x, y) in [(1672.0, 1385.0), (1920.0, 1500.0), (2746.0, 2156.0)] {
                    let (lx, ly) = fit.to_local((x, y));
                    let at = base.to_target(vec2(lx, ly));
                    let want = vec2(x * px + dx, y * px);
                    assert!(
                        (at - want).length() < 0.05,
                        "{height} px at {scale}: {at:?}, not {want:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_plate_maps_onto_the_screen_through_the_cluster_space() {
        let fit = carbon();
        let layout = Layout::centered(vec2(1920.0, 1835.0), 1.0, (3840, 2160));
        let _ = layout;
        // At the default fit the cluster's origin is its anchor at scale 1.
        let (x, y) = fit.to_local((1920.0, 1835.0));
        assert!(x.abs() < 1e-3 && y.abs() < 1e-3, "({x}, {y})");
        let b = bounds(&fit);
        assert!(b.max.y < 0.0, "the plate sits above the anchor: {b:?}");
    }

    #[test]
    fn wash_alpha_stays_in_the_spec_band() {
        let mut cfg = AppConfig::default();
        let w = Wash::from_config(&cfg, Color::WHITE);
        assert!((WASH_ALPHA_MIN..=WASH_ALPHA_MAX).contains(&w.alpha));
        cfg.ambient_glow_intensity = 9.0;
        assert_eq!(Wash::from_config(&cfg, Color::WHITE).alpha, WASH_ALPHA_MAX);
        cfg.ambient_glow_intensity = f32::NAN;
        assert!(Wash::from_config(&cfg, Color::WHITE).alpha.is_finite());
        cfg.ambient_glow_intensity = 0.0;
        cfg.night_ambient_glow_enabled = true;
        cfg.night_ambient_glow_intensity_pct = 100;
        assert_eq!(Wash::from_config(&cfg, Color::WHITE).alpha, WASH_ALPHA_MAX);
        cfg.ambient_glow_enabled = false;
        assert_eq!(Wash::from_config(&cfg, Color::WHITE).alpha, 0.0);
    }
}
