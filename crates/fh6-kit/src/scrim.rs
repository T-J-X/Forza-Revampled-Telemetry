//! The OEM dash scrim and the binnacle ambient wash, drawn with the kit
//! (`docs/design/SCRIM_FIT.md` §2 and §3).
//!
//! The scrim comes in the styles of [`ScrimStyle`], which the driver picks in the OSD: the dome, or
//! one plate over the car's own dials, of carbon, of black, or of black with a soft edge.
//!
//! Both draw in cluster local space (4K px at scale 1.0 around the anchor), so they follow the
//! cluster's anchor and scale; `ScrimFit` cancels the cockpit height offset and [`pinned`] the
//! screen clamp, so they stay on the factory binnacle when the user raises, lowers or scales the
//! cluster. Draw them before the cluster: game frame, scrim, wash, cluster, OSD.
//!
//! ```no_run
//! # use fh6_kit::{scrim, Painter, Color};
//! # use fh6_core::{AppConfig, FitView, ScrimFit};
//! # fn draw(p: &mut Painter<'_>, cfg: &AppConfig) {
//! let fit = ScrimFit::from_config(cfg, FitView::Cockpit);
//! // The soft black, which is all of the soft shadow style: `kit.set_pools(scrim::pools(...))`.
//! scrim::draw_scrim(p, &fit);
//! let wash = scrim::Wash::from_config(cfg, p.palette().primary);
//! scrim::draw_wash(p, &fit, wash);
//! # }
//! ```
use crate::anim::Spring;
use crate::cluster::{Layout, Setup};
use crate::color::Color;
use crate::hollow::{around, Holes};
use crate::math::{deg, vec2, Affine, Rect, Vec2};
use crate::paint::{Gradient, ImageId, ImagePaint, Relight};
use crate::painter::Painter;
use crate::pool::{Pool, Pools};
use crate::shape::{blob_distance, polygon_distance, Dome, Glow, Outline, Piece, Shadow, Shape, Stroke};
use crate::tokens::Tokens;
use fh6_core::binnacle::GLASS_CLEAR_PX;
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
/// bolted forged-carbon blanking plate in the outline of [`ScrimFit::stencil`], fixed on the factory
/// binnacle (drawn in the cluster's local space through [`ScrimFit::to_local`], so it follows the
/// cluster when the OSD moves it), and with its shadow on the cabin round it in
/// [`ScrimStyle::CarbonShadow`]. Without its pieces loaded the plate is drawn flat and dark (never
/// the dome). Black OLED: the same outline in plain black. Nothing is drawn at 0% or with the style
/// off, nor for the soft shadow, which is in [`pools`].
pub fn draw_scrim(p: &mut Painter<'_>, fit: &ScrimFit) {
    draw_scrim_with(p, fit, PlateLook::DEFAULT, None);
}

/// How the carbon plate is lit (TJX, 2026-12-15: "dark faded forged carbon", "frosted darkest").
/// It sits in the dark of the binnacle: little light reaches it but for one soft pool under the
/// hood lip, where the flakes that face the key glint and travel with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlateLook {
    /// The light on the face away from the pool, as a share of the brightest it was baked for.
    pub ambient: f32,
    /// What the pool adds at its centre. With `ambient` it stays at or below 1, so the face holds
    /// the cap it was baked to (p95 at most 0.20, sparse glints at most 0.35).
    pub pool: f32,
    /// The clear coat's haze at the pool's centre (linear).
    pub veil: f32,
    /// Where the key stands: -1 swung left, 0 at rest, 1 swung right ([`KeySwing`]).
    pub swing: f32,
    /// The machined edge's light at its brightest (linear).
    pub edge: f32,
    /// The light on the plate's top wall at its brightest (linear): see [`PLATE_WALL`]. It is under
    /// a third of the edge's, so the two read as the corner of a board and not as one wide line.
    pub wall: f32,
    /// The hood lip's shadow on the plate's top edge, 0..=1 (its alpha at the lip; 0 draws none).
    /// It fades out [`LIP_SHADOW`] below the lip.
    pub lip_shadow: f32,
}

impl PlateLook {
    /// What the overlay draws at rest.
    pub const DEFAULT: Self = Self {
        ambient: 0.30,
        pool: 0.70,
        veil: 0.003,
        swing: 0.0,
        edge: 0.10,
        wall: 0.03,
        lip_shadow: LIP_SHADOW_ALPHA,
    };

    /// The same look with the key swung to `swing` (-1 left ..= 1 right).
    #[must_use]
    pub fn swung(self, swing: f32) -> Self {
        Self {
            swing: if swing.is_finite() { swing.clamp(-1.0, 1.0) } else { 0.0 },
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

    /// The light on a part whose bounds run from `lo` to `hi`: the pool falls in from the upper
    /// left, in the upper half of the part, and moves across with the key.
    #[must_use]
    pub fn light(self, lo: Vec2, hi: Vec2) -> Relight {
        let size = hi - lo;
        Relight {
            swing: self.swing,
            center: lo + vec2(size.x * (0.40 + 0.16 * self.swing), size.y * 0.30),
            half: vec2(size.x * 0.46, size.y * 0.30),
            ambient: self.ambient,
            pool: self.pool,
            veil: self.veil,
        }
    }
}

/// Lateral G at which the key has swung all the way, like the dashes' own light.
const FULL_SWING_G: f32 = 1.5;

/// The key's swing over the plate: lateral G on the tokens' `light` spring, as the dashes' own
/// lights move, so the plate's glints travel with theirs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeySwing(Spring);

impl KeySwing {
    /// At rest.
    #[must_use]
    pub fn new(tokens: &Tokens) -> Self {
        Self(Spring::new(tokens.springs.light, 0.0))
    }

    /// Advances with the smoothed lateral G; returns the swing for [`PlateLook::swung`].
    pub fn update(&mut self, g_lat: f32, dt: f32) -> f32 {
        let target = if g_lat.is_finite() { g_lat / FULL_SWING_G } else { 0.0 };
        self.0.update(target.clamp(-1.0, 1.0), dt).clamp(-1.0, 1.0)
    }
}

/// [`draw_scrim`] with the plate lit by `look`: the overlay swings the key with lateral G. The carbon
/// that `seat`, drawn next ([`draw_seat`]), covers is left out: a wide dash hides most of its plate.
pub fn draw_scrim_with(p: &mut Painter<'_>, fit: &ScrimFit, look: PlateLook, seat: Option<&Seat>) {
    if !fit.visible() {
        return;
    }
    let plates = *p.images().scrim_plates();
    let body = match fit.style {
        ScrimStyle::Off | ScrimStyle::SoftShadow => return,
        ScrimStyle::Dome => {
            let o = fit.opacity.clamp(0.0, 1.0);
            p.fill(&Shape::Dome(dome(fit)), Color::BLACK.with_alpha(o));
            return;
        }
        ScrimStyle::BlackOled => {
            draw_panel(p, fit);
            return;
        }
        ScrimStyle::CarbonGloss => plates.gloss,
        // A fit holds the cover itself, never the choice to leave it to the cluster.
        ScrimStyle::CarbonFrosted | ScrimStyle::CarbonShadow | ScrimStyle::ClusterOwn => plates.frosted,
    };
    let hidden = seat.map_or(Holes::NONE, |seat| seat.covers().through(&p.current_transform()));
    draw_plate(p, fit, body, plates.dzus, look, seat, &hidden);
}

/// How far apart two dials may sit and still share one plate: the smooth-union blend length
/// (4K reference px). A 911's five dials or a tach beside a screen become one plate.
pub const PLATE_FUSE: f32 = 56.0;
/// The blend where a hood lip meets the plate's body: small, because the smooth union swells an
/// edge by up to `ln 2` times the blend where two pieces meet, and the lip's ends lie on the body's
/// corners (12 px bent the plate's straight sides outwards by 5 px under the lip, and 2 px still by
/// more than one).
pub const LIP_FUSE: f32 = 0.5;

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
/// The shadow the plate throws on the cabin round it in [`ScrimStyle::CarbonShadow`]: how far it
/// falls, its softness (4K reference px) and its darkness (alpha). TJX, 2026-12-22: a tame one.
pub const PLATE_SHADOW: (f32, f32, f32) = (10.0, 20.0, 0.62);
/// How much of the plate's top wall shows over its face (4K reference px). The plate is a board 4 mm
/// thick and the driver looks down on it, about 15 degrees below the horizon: so much of its thickness
/// is in sight along the top, and none of it at the sides and the foot, which taper away behind the
/// face.
pub const PLATE_WALL: f32 = 5.0;
/// The machined edge: one light line just inside the outline (clean pass: 2.5 px).
pub const PLATE_EDGE: f32 = 2.5;
/// The machined edge's light at its brightest (linear; under the 0.20 cap for static parts).
pub const PLATE_EDGE_LIGHT: f32 = 0.16;
/// Where the key over the plate stands at rest and how far it swings to either side with lateral G
/// (degrees, clockwise from 3 o'clock): the three keys its face is baked with.
const PLATE_KEY: (f32, f32) = (-135.0, 25.0);
/// One repeat of the plate face (one texel per device pixel at 4K).
pub const PLATE_TILE: f32 = 2048.0;
/// Size of a Dzus fastener (clean pass: 22 px).
pub const FASTENER: f32 = 22.0;
/// How deep inside the plate a fastener's edge sits.
pub const FASTENER_INSET: f32 = 10.0;
/// The least carbon between a fastener and the plate's edge or what the dash stands on.
pub const FASTENER_CLEAR: f32 = 5.0;
/// Over how much more room than that a fastener fades in, so none pops up as the plate grows.
const FASTENER_FADE: f32 = 0.5;
/// How far a fastener's contact shadow reaches from its centre.
pub const FASTENER_SHADOW: f32 = 28.0;
/// The cowl's luminance in the reference cockpit, next to the dials (Scrim v3 board).
pub const DEFAULT_COWL: f32 = 0.040;
/// The plate's flat tone when its face is not loaded (linear).
pub const FLAT_FACE: f32 = 0.008;
/// The clear coat's faint cool cast on the face (linear, no brighter than white).
const COAT: [f32; 3] = [0.985, 1.0, 1.03];

/// How much of its light the plate keeps beside a cowl that reads `cowl_luma` (linear; 0 or less:
/// not measured). A cabin darker than the reference's takes the plate down with it, to half at the
/// least; a brighter one never lifts it past the cap it was baked to.
#[must_use]
pub fn cabin_light(cowl_luma: f32) -> f32 {
    if cowl_luma.is_finite() && cowl_luma > 0.0 {
        (cowl_luma / DEFAULT_COWL).clamp(0.5, 1.0)
    } else {
        1.0
    }
}

/// The carbon face as a paint: `body` laid over `tile` under `light`, at `cabin` of its light
/// ([`cabin_light`]).
#[must_use]
pub fn face_paint(body: ImageId, tile: Rect, light: Relight, cabin: f32) -> ImagePaint {
    let [r, g, b] = COAT.map(|c| c * cabin.clamp(0.0, 1.0));
    ImagePaint::new(body, tile)
        .repeat()
        .tint(Color::linear(r, g, b, 1.0))
        .relight(light)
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

/// The four Dzus fasteners (top left, top right, bottom left, bottom right): the centre of each and
/// how much of it shows (0 to 1).
pub type Fasteners = [(Vec2, f32); 4];

/// What the places of a plate's fasteners depend on: its shape, and what the dash on it stands on
/// with where that is (`cluster_origin`, `cluster_scale`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FastenerPlate {
    stencil: Stencil,
    dash: Option<(Seat, (f32, f32), f32)>,
}

/// The fasteners of a plate, one in each corner of its body, the piece under the lip that is about as
/// wide as the plate: found by walking into the corner at 45 degrees until [`FASTENER_INSET`] of carbon
/// lies between the fastener and the plate's edge, so all four sit alike. In a plate of separate
/// dials the walk goes from the corner of its bounds towards its centre.
/// `dash` is the distance (4K px) from a point to what the dash stands on,
/// `f32::MAX` for a plate with none. A fastener closer to that than to the plate's edge moves to the
/// middle of the carbon between the two; where less than [`FASTENER_CLEAR`] is left on either side,
/// the dash hides it, and with it its neighbour across the plate, so both sides match.
#[must_use]
pub fn fastener_centres(pieces: &[Piece], smooth: f32, dash: impl Fn(Vec2) -> f32) -> Fasteners {
    let Some((lo, hi)) = blob_bounds(pieces) else {
        return [(Vec2::ZERO, 0.0); 4];
    };
    let centre = (lo + hi) * 0.5;
    let body = pieces
        .iter()
        .filter_map(|piece| match piece.outline {
            Outline::RoundRect { rect, .. } => Some(rect),
            _ => None,
        })
        .max_by(|a, b| a.width().total_cmp(&b.width()))
        .filter(|rect| rect.width() > 0.9 * (hi.x - lo.x));
    let (lo, hi) = body.map_or((lo, hi), |body| (body.min, body.max));
    // The carbon between a fastener at `q` and the plate's edge, and between it and the dash.
    let to_edge = |q: Vec2| -blob_distance(pieces, smooth, q) - 0.5 * FASTENER;
    let to_dash = |q: Vec2| dash(q) - 0.5 * FASTENER;
    let place = |corner: Vec2| {
        let mut span = centre - corner;
        if body.is_some() {
            let side = span.x.abs().min(span.y.abs());
            span = vec2(side.copysign(span.x), side.copysign(span.y));
        }
        let length = span.length().max(1e-3);
        let at = |s: f32| corner + span * (s / length);
        // No distance grows faster than one walks, so a step of what is still missing never passes
        // the place, and the place moves smoothly with a plate that grows at speed.
        let mut s = 0.0;
        for _ in 0..48 {
            let missing = FASTENER_INSET - to_edge(at(s));
            if missing < 0.02 || s >= length {
                break;
            }
            s = (s + missing).min(length);
        }
        if to_dash(at(s)) < to_edge(at(s)) {
            let mut out = 0.0;
            for _ in 0..16 {
                let mid = 0.5 * (out + s);
                if to_edge(at(mid)) < to_dash(at(mid)) {
                    out = mid;
                } else {
                    s = mid;
                }
            }
        }
        let q = at(s);
        let room = to_edge(q).min(to_dash(q)) - FASTENER_CLEAR;
        (q, (room / FASTENER_FADE).clamp(0.0, 1.0))
    };
    let row = |y: f32| {
        let (left, right) = (place(vec2(lo.x, y)), place(vec2(hi.x, y)));
        let shown = left.1.min(right.1);
        ((left.0, shown), (right.0, shown))
    };
    let (top, foot) = (row(lo.y), row(hi.y));
    [top.0, top.1, foot.0, foot.1]
}

/// Draws the plate's outline in plain black: a screen that is off.
fn draw_panel(p: &mut Painter<'_>, fit: &ScrimFit) {
    let (pieces, n) = plate_pieces(&fit.stencil);
    let pieces = &pieces[..n];
    if pieces.is_empty() {
        return;
    }
    let shape = Shape::Blob {
        pieces,
        smooth: plate_fuse(&fit.stencil),
    };
    p.scoped(|p| {
        p.transform(&reference_to_local(fit));
        p.fill(&shape, Color::BLACK.with_alpha(fit.opacity.clamp(0.0, 1.0)));
    });
}

/// Draws the carbon plate in screen space: its shadow in the style that has one, the shadow gap, the
/// lit face, the hood lip's shadow, the machined edge lit from the top left, then the four Dzus in
/// their contact shadows, clear of `seat`. It fades with the fit's opacity. Nothing is drawn in
/// `hidden` (target pixels), which something opaque covers.
fn draw_plate(
    p: &mut Painter<'_>,
    fit: &ScrimFit,
    body: Option<ImageId>,
    dzus: Option<ImageId>,
    look: PlateLook,
    seat: Option<&Seat>,
    hidden: &Holes,
) {
    let (pieces, n) = plate_pieces(&fit.stencil);
    let pieces = &pieces[..n];
    if pieces.is_empty() {
        return;
    }
    let o = fit.opacity.clamp(0.0, 1.0);
    let smooth = plate_fuse(&fit.stencil);
    let shape = Shape::Blob { pieces, smooth };
    let Some((lo, hi)) = blob_bounds(pieces) else { return };
    let to_local = reference_to_local(fit);
    let plate = FastenerPlate {
        stencil: fit.stencil,
        dash: seat.map(|seat| (*seat, fit.cluster_origin, fit.cluster_scale)),
    };
    let fasteners = p.images().scrim_fasteners(plate, || {
        fastener_centres(pieces, smooth, |q| {
            seat.map_or(f32::MAX, |seat| seat.distance(to_local.apply(q)) / seat.px)
        })
    });
    p.scoped(|p| {
        p.transform(&to_local);
        // Strokes that carry an edge keep at least one device pixel at any screen size.
        let px = p.device_px();
        let (gap, line) = (PLATE_GAP.max(px), PLATE_EDGE.max(px));
        let up = vec2(0.0, -PLATE_WALL);
        // Everything the plate draws, and the middle its two strokes along the outline never reach.
        let mut area = Rect { min: lo, max: hi }.expand(gap + swell(smooth) + 2.0 * px);
        area.min.y += up.y;
        let middle = Holes::within(&shape, gap.max(line) + 2.0 * px).through(&p.current_transform());
        if fit.style == ScrimStyle::CarbonShadow {
            let (fall, sigma, alpha) = PLATE_SHADOW;
            let shadow = Shadow::new(vec2(0.0, fall), sigma, Color::BLACK.with_alpha(alpha * o));
            // Nothing visible is left of it four sigmas out. A plate that lets the cabin through
            // would show where it was left out.
            let hidden = if o < 1.0 { &Holes::NONE } else { &middle };
            around(p, area.expand(4.0 * sigma + fall), hidden, |p| p.shadow(&shape, shadow));
        }
        let cabin = cabin_light(fit.cowl_luma);
        // The hood lip's arc when the stencil has one, and how far it falls to the plate's sides.
        let lip = fit.stencil.shapes().iter().find_map(|s| match *s {
            GaugeShape::Arch { cx, cy, r, w, .. } => Some((vec2(cx, cy), r + w)),
            _ => None,
        });
        let sag = lip.map_or(0.0, |(centre, outer)| {
            let half = (0.5 * (hi.x - lo.x)).min(outer);
            (centre.y - (outer * outer - half * half).sqrt() - lo.y).max(0.0)
        });
        // The top wall lies under the face, so a plate that lets the cabin through would show it
        // twice: it is there only with the solid plate, and fades in last.
        let solid = ((o - 0.9) / 0.1).clamp(0.0, 1.0);
        // Under a solid plate the black goes on below its edge: two soft edges side by side would let
        // a line of the cabin through.
        let dark = if o < 1.0 {
            Stroke::outer(gap)
        } else {
            Stroke::new(2.0 * gap)
        };
        // Under a lip the wall is in sight down to where the top corners end. It and its own gap hide
        // the plate's gap there, so a solid plate leaves that one out. The two gaps meet on a whole
        // target pixel, without a seam and without a darker spot.
        let xf = p.current_transform();
        let (mut top, mut rest) = (xf.apply_rect(&area), xf.apply_rect(&area));
        if lip.is_some() {
            let corner = fit.stencil.shapes().iter().map(|s| match *s {
                GaugeShape::RoundRect { r, .. } => r,
                _ => 0.0,
            });
            let eaves = lo.y + sag + corner.fold(0.0, f32::max);
            top.max.y = xf.apply(vec2(lo.x, eaves)).y.round();
            if solid >= 1.0 {
                rest.min.y = top.max.y;
            }
        }
        p.scoped(|p| {
            p.clip_px(rest);
            around(p, area, &middle, |p| {
                p.stroke(&shape, Color::BLACK.with_alpha(0.9 * o), dark)
            });
        });
        if solid > 0.0 {
            p.scoped(|p| {
                p.clip_px(top);
                around(p, area, &middle, |p| {
                    p.translate(up);
                    p.stroke(&shape, Color::BLACK.with_alpha(0.9 * solid), dark);
                    p.fill(&shape, wall_paint(lo, hi, look, cabin, solid));
                });
            });
        }
        match body {
            // One texel per device pixel at any screen size: the flakes keep the size the asset
            // check passed. A plate wider than the tile stretches it instead of repeating it: the
            // tile's light runs from its lit side to its far one, so a repeat shows as a hard seam.
            Some(body) => {
                let tile = plate_tile(lo, hi, smooth, px);
                let mut face = face_paint(body, tile, look.light(lo, hi), cabin);
                face.tint = face.tint.fade(o);
                around(p, area, hidden, |p| p.fill(&shape, face));
            }
            None => {
                let flat = FLAT_FACE * cabin;
                around(p, area, hidden, |p| p.fill(&shape, Color::linear(flat, flat, flat, o)));
            }
        }
        let shadow = look.lip_shadow.clamp(0.0, 1.0) * o;
        if shadow > 0.0 {
            // The hood's lip shades the plate's top: dark at the lip, gone LIP_SHADOW below it,
            // following the lip's arc when the stencil has one (a level band otherwise).
            let (dark, clear) = (Color::BLACK.with_alpha(shadow), Color::BLACK.with_alpha(0.0));
            let paint = match lip {
                Some((centre, outer)) if outer > LIP_SHADOW => Gradient::radial(centre, outer)
                    .stop((outer - LIP_SHADOW) / outer, clear)
                    .stop(1.0, dark),
                _ => Gradient::linear(lo, vec2(lo.x, lo.y + LIP_SHADOW))
                    .stop(0.0, dark)
                    .stop(1.0, clear),
            };
            // It ends below the lip's two ends, the lowest points of the arc.
            let foot = lo.y + sag + 1.5 * LIP_SHADOW;
            p.scoped(|p| {
                p.clip(
                    Rect {
                        max: vec2(area.max.x, foot),
                        ..area
                    },
                    0.0,
                );
                around(p, area, hidden, |p| p.fill(&shape, paint));
            });
        }
        let e = look.edge.clamp(0.0, PLATE_EDGE_LIGHT) * cabin;
        let edge = from_key(lo, hi, deg(PLATE_KEY.0 + PLATE_KEY.1 * look.swing))
            .stop(0.0, Color::linear(e, e, e, o))
            .stop(0.45, Color::linear(e * 0.35, e * 0.35, e * 0.35, o))
            .stop(1.0, Color::linear(e * 0.12, e * 0.12, e * 0.12, o));
        around(p, area, &middle, |p| p.stroke(&shape, edge, Stroke::inner(line)));
        if let Some(dzus) = dzus {
            let size = vec2(FASTENER, FASTENER);
            for (c, shown) in fasteners.into_iter().filter(|(_, shown)| *shown > 0.0) {
                let o = o * shown;
                let shade = |a: f32| Color::BLACK.with_alpha(a * o);
                let seat = Gradient::radial(c, FASTENER_SHADOW)
                    .stop(0.36, shade(0.62))
                    .stop(0.52, shade(0.23))
                    .stop(0.68, shade(0.085))
                    .stop(1.0, shade(0.0));
                p.fill(&Shape::circle(c, FASTENER_SHADOW), seat);
                let r = Rect::from_center_size(c, size);
                p.fill(&Shape::rect(r), ImagePaint::new(dzus, r).tint(Color::WHITE.fade(o)));
            }
        }
    });
}

/// The light along the plate's top wall: brightest where the pool falls in ([`PlateLook::light`]), and
/// falling off to both ends, further to the one away from the key.
fn wall_paint(lo: Vec2, hi: Vec2, look: PlateLook, cabin: f32, alpha: f32) -> Gradient {
    let e = look.wall.clamp(0.0, PLATE_EDGE_LIGHT) * cabin;
    let tone = |k: f32| {
        let [r, g, b] = COAT.map(|c| c * e * k);
        Color::linear(r, g, b, alpha)
    };
    Gradient::linear(lo, vec2(hi.x, lo.y))
        .stop(0.0, tone(0.55))
        .stop(0.40 + 0.16 * look.swing, tone(1.0))
        .stop(1.0, tone(0.30))
}

/// A gradient over a part with the bounds `lo`..`hi`, from its side towards the key at `azimuth`
/// (radians, clockwise from 3 o'clock) to the far one. Its width and height count alike, so a wide
/// part is lit from corner to corner as a square one would be.
fn from_key(lo: Vec2, hi: Vec2, azimuth: f32) -> Gradient {
    let (centre, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    let (kx, ky) = (azimuth.cos(), azimuth.sin());
    let towards = vec2(kx / half.x.max(1e-3), ky / half.y.max(1e-3));
    let reach = (kx.abs() + ky.abs()) / towards.dot(towards).max(1e-12);
    Gradient::linear(centre + towards * reach, centre - towards * reach)
}

/// What a dash stands on in the cockpit, on a plate of carbon, in its local units
/// (`docs/design/SCRIM_FIT.md` §2c).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stand {
    /// A pane of black glass with rounded corners round everything it lights (these bounds).
    Pane(Rect),
    /// A pane of black glass that follows its round dials (centre and radius of each, at most
    /// [`MAX_DIALS`]): round instruments on a tablet look wrong.
    Dials(&'static [(Vec2, f32)]),
    /// Its own case, with this outline.
    Case(Shape<'static>),
}

/// A dash's [`Stand`] at the size it is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    /// What it stands on.
    pub stand: Stand,
    /// One 4K reference px in the dash's local units.
    pub px: f32,
}

/// The most dials one pane follows.
pub const MAX_DIALS: usize = 5;
/// The pane's corner radius in the dash's local units. A larger one brings the corner nearer than
/// [`GLASS_CLEAR_PX`] to a mark (AMG MBUX Superscreen's lowest line).
pub const GLASS_RADIUS: f32 = 48.0;
/// The least corner radius on the screen (4K px).
pub const GLASS_RADIUS_MIN: f32 = 26.0;
/// How far the notch between two dials is filled (4K px): the blend of their smooth union.
pub const GLASS_FILLET: f32 = 8.0;
/// The ground chamfer round the glass (4K px).
pub const GLASS_CHAMFER: f32 = 3.0;
/// The chamfer's light (linear) from the corner that faces the key to the one that looks away:
/// position and light. Bright at the top left, dark at the bottom right.
const CHAMFER_LIGHT: [(f32, f32); 5] = [(0.0, 0.19), (0.25, 0.12), (0.5, 0.05), (0.75, 0.018), (1.0, 0.006)];
/// The chamfer's light where it faces the key straight on (linear), on a short stretch: under the
/// 0.35 a sparse static glint may have.
pub const GLASS_CATCH: f32 = 0.33;
/// The azimuth of the key the chamfer is ground for, and how far it swings to either side with
/// lateral G (degrees, clockwise from 3 o'clock).
const CHAMFER_KEY: (f32, f32) = (-130.0, 20.0);
/// The dark gap between a dash's own case and the carbon (4K px).
pub const CASE_GAP: f32 = 2.0;

impl Seat {
    /// `stand` under a dash drawn through `layout`.
    #[must_use]
    pub fn new(stand: Stand, layout: &Layout) -> Self {
        let (k, _) = ref_to_target(layout.target);
        Self {
            stand,
            px: k / layout.scale.max(1e-3),
        }
    }

    /// The glass: its pieces, how many there are and their blend. No pieces for a dash with its
    /// own case.
    fn glass(&self) -> ([Piece; MAX_DIALS], usize, f32) {
        let clear = GLASS_CLEAR_PX * self.px;
        let mut pieces = [Piece::circle(Vec2::ZERO, 0.0); MAX_DIALS];
        match self.stand {
            Stand::Pane(marks) => {
                let rect = marks.expand(clear);
                let most = 0.5 * rect.width().min(rect.height());
                let radius = GLASS_RADIUS.max(GLASS_RADIUS_MIN * self.px).min(most);
                pieces[0] = Piece::round_rect(rect, radius);
                (pieces, 1, 0.0)
            }
            Stand::Dials(dials) => {
                for (piece, (centre, radius)) in pieces.iter_mut().zip(dials) {
                    *piece = Piece::circle(*centre, radius + clear);
                }
                (pieces, dials.len().min(MAX_DIALS), GLASS_FILLET * self.px)
            }
            Stand::Case(_) => (pieces, 0, 0.0),
        }
    }

    /// The parts it hides whatever is drawn before it: what lies well inside its glass or its case.
    fn covers(&self) -> Holes {
        // Clear of the chamfer and of its anti-aliased edge.
        let margin = (GLASS_CHAMFER + 2.0) * self.px;
        match &self.stand {
            Stand::Case(case) => Holes::within(case, margin),
            Stand::Pane(_) | Stand::Dials(_) => {
                let (pieces, n, _) = self.glass();
                Holes::in_each(&pieces[..n], margin)
            }
        }
    }

    /// How far `at` lies from the edge of the glass, in local units (negative on the glass).
    /// `None` for a dash with its own case.
    #[must_use]
    pub fn glass_distance(&self, at: Vec2) -> Option<f32> {
        let (pieces, n, smooth) = self.glass();
        (n > 0).then(|| blob_distance(&pieces[..n], smooth, at))
    }

    /// How far `at` lies from the edge of what the dash stands on, its glass or its case, in local
    /// units (negative on it).
    #[must_use]
    pub fn distance(&self, at: Vec2) -> f32 {
        match self.stand {
            Stand::Case(Shape::Blob { pieces, smooth }) => blob_distance(pieces, smooth, at),
            Stand::Case(Shape::Polygon { points }) => polygon_distance(points, at),
            // No dash has a case of another kind; its bounds would hold it.
            Stand::Case(other) => Outline::RoundRect {
                rect: other.bounds(),
                radius: 0.0,
            }
            .distance(at),
            Stand::Pane(_) | Stand::Dials(_) => self.glass_distance(at).unwrap_or(f32::MAX),
        }
    }
}

/// Draws what a dash stands on, after the scrim and before the dash: for a dash with its own case
/// the dark gap round it and its shadow; for the others the pane of black glass (the
/// panel's own black, an off pixel) in its contact shadow, with a ground chamfer that is bright
/// towards the key and dark away from it, and swings with the plate's light (`look`).
pub fn draw_seat(p: &mut Painter<'_>, seat: &Seat, look: PlateLook) {
    let px = seat.px;
    let inside = seat.covers();
    let covered = inside.through(&p.current_transform());
    // The middle, where no carbon was drawn, is plain black: only the shadow, the gap and the ground
    // edge need the outline.
    for rect in inside.rects() {
        p.fill(&Shape::rect(rect.expand(p.device_px())), Color::BLACK);
    }
    if let Stand::Case(case) = &seat.stand {
        around(p, case.bounds().expand(48.0 * px), &covered, |p| {
            p.shadow(
                case,
                Shadow {
                    offset: vec2(0.0, 7.0 * px),
                    sigma: 8.0 * px,
                    spread: 2.0 * px,
                    color: Color::BLACK.with_alpha(0.62),
                },
            );
            let gap = Stroke::outer((CASE_GAP * px).max(p.device_px()));
            p.stroke(case, Color::BLACK.with_alpha(0.92), gap);
        });
        return;
    }
    let (pieces, n, smooth) = seat.glass();
    let pieces = &pieces[..n];
    let Some((lo, hi)) = blob_bounds(pieces) else { return };
    let pane = Shape::Blob { pieces, smooth };
    let area = Rect { min: lo, max: hi }.expand(32.0 * px + smooth);
    around(p, area, &covered, |p| {
        p.shadow(
            &pane,
            Shadow {
                offset: vec2(0.0, 2.0 * px),
                sigma: 5.0 * px,
                spread: 6.0 * px,
                color: Color::BLACK.with_alpha(0.72),
            },
        );
        p.fill(&pane, Color::BLACK);
    });
    let ground = Stroke::inner((GLASS_CHAMFER * px).max(p.device_px()));
    let light = |v: f32, a: f32| Color::linear(v, v, v, a);
    let key = deg(CHAMFER_KEY.0 + CHAMFER_KEY.1 * look.swing);
    let along = CHAMFER_LIGHT
        .iter()
        .fold(from_key(lo, hi, key), |g, (at, v)| g.stop(*at, light(*v, 1.0)));
    around(p, area, &covered, |p| p.stroke(&pane, along, ground));
    // The short stretch of each corner or dial that faces the key straight on.
    for (i, piece) in pieces.iter().enumerate() {
        let (at, size) = match piece.outline {
            Outline::RoundRect { rect, radius } => (
                Vec2::polar(rect.min + Vec2::splat(radius), radius, key),
                radius.min(56.0 * px),
            ),
            Outline::Circle { center, radius } => (Vec2::polar(center, radius, key), (0.3 * radius).min(56.0 * px)),
            _ => continue,
        };
        let hidden = |other: &Piece| other.outline.distance(at) < size * 0.5;
        if pieces.iter().enumerate().any(|(j, other)| j != i && hidden(other)) {
            continue;
        }
        let catch = [(0.0, 1.0), (0.2, 0.88), (0.45, 0.5), (0.7, 0.16), (1.0, 0.0)]
            .iter()
            .fold(Gradient::radial(at, size), |g, (t, a)| {
                g.stop(*t, light(GLASS_CATCH, *a))
            });
        p.scoped(|p| {
            p.clip(Rect::from_center_size(at, Vec2::splat(2.0 * size)), 0.0);
            p.stroke(&pane, catch, ground);
        });
    }
}

/// How far a smooth union of a stencil's shapes can swell past the shapes themselves.
fn swell(smooth: f32) -> f32 {
    smooth.max(0.0) * std::f32::consts::LN_2 * MAX_SHAPES.ilog2() as f32
}

/// Where the plate's face is laid: one square tile over the whole plate, its swell from the smooth
/// union included, so it never repeats inside the outline. `px` is one device pixel in 4K
/// reference px.
fn plate_tile(lo: Vec2, hi: Vec2, smooth: f32, px: f32) -> Rect {
    let swell = swell(smooth);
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

/// What the scrim covers, in the cluster's local units: the dome's bounds, or the plate's with its
/// shadow gap (for the idle dim's area and reviews).
#[must_use]
pub fn bounds(fit: &ScrimFit) -> Rect {
    match fit.stencil.bounds() {
        Some((x0, y0, x1, y1)) if fit.style.is_plate() => {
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
/// well): the [`soft_plate`] and the [`void_pool`] behind the cluster.
#[must_use]
pub fn pools(fit: &ScrimFit, layout: &Layout, cap: f32) -> Pools {
    let mut pools = Pools::NONE;
    for pool in [soft_plate(fit, layout), void_pool(fit, layout, cap)]
        .into_iter()
        .flatten()
    {
        pools.push(pool);
    }
    pools
}

/// Softness of the edge of [`ScrimStyle::SoftShadow`] (4K reference px).
pub const SOFT_SIGMA: f32 = 16.0;
/// How far that black reaches past the plate's outline before it is half gone (4K reference px): at
/// the outline 0.6% is left of what lies under it, and of a dial, which lies further in, next to
/// nothing.
pub const SOFT_REACH: f32 = 2.5 * SOFT_SIGMA;
/// Softness of its edge over a display that is only dimmed, in a car whose own outline is known
/// ([`ScrimFit::learned`]): it ends at that outline, so that no smudge lies on a light cowl
/// (Lead · Design, 2026-12-22).
pub const DIM_SIGMA: f32 = 5.0;
/// How far inside the outline the dimming is half gone there, where the outline keeps its margin of
/// 24 px round the dials ([`ScrimFit::margin`]).
pub const DIM_INSET: f32 = 10.0;
/// How far past the dials it is half gone at the least, whatever that margin is: it is whole again
/// over them.
pub const DIM_ROUND: f32 = 14.0;
/// How much further down than the outline it goes there: the lower frame of the car's display can
/// shine under a dash (the Alpine's, whose light rim lies up to 40 px below the plate).
pub const DIM_BELOW: f32 = 72.0;
/// The least radius of its corners there, where the outline goes round a whole binnacle under its
/// lip. A binnacle's hood is arched: on a light cowl the corners of the outline itself stood out
/// like ears (Lead · Design, 2026-12-23).
pub const DIM_CORNER: f32 = 120.0;

/// The whole of [`ScrimStyle::SoftShadow`]: the plate in black with a soft edge, its arched lip
/// included, opaque at the fit's opacity over every factory dial. Below full strength it ends at the
/// outline of a car that has its own ([`DIM_SIGMA`]). `None` for the other styles and when nothing
/// shows.
#[must_use]
pub fn soft_plate(fit: &ScrimFit, layout: &Layout) -> Option<Pool> {
    if fit.style != ScrimStyle::SoftShadow || !fit.visible() {
        return None;
    }
    let shapes = fit.stencil.shapes();
    // What stands under the lip: the body, and every dial wherever it lies.
    let (x0, y0, x1, y1) = shapes
        .iter()
        .filter(|s| !matches!(s, GaugeShape::Arch { .. }))
        .map(GaugeShape::bounds)
        .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
        .or_else(|| fit.stencil.bounds())?;
    let lip = shapes.iter().find_map(|s| match *s {
        GaugeShape::Arch { w, .. } => Some((w, s.bounds().1)),
        _ => None,
    });
    let (corner, rise) = lip.map_or((0.0, 0.0), |(w, top)| (w, (y0 - top).max(0.0)));
    let k = layout.scale / fit.cluster_scale.max(1e-3);
    let at = |x: f32, y: f32| {
        let (x, y) = fit.to_local((x, y));
        layout.to_target(vec2(x, y))
    };
    let (sigma, g, below, least) = if fit.opacity < 1.0 && fit.learned {
        (
            DIM_SIGMA,
            -DIM_INSET.min(fit.margin - DIM_ROUND),
            DIM_BELOW,
            // Round the dials alone a corner can be a display's own.
            if lip.is_some() { DIM_CORNER } else { 0.0 },
        )
    } else {
        (SOFT_SIGMA, SOFT_REACH, 0.0, 0.0)
    };
    Some(Pool::Arched {
        rect: Rect::from_points(at(x0 - g, y0 - g), at(x1 + g, y1 + g + below)),
        radius: (corner + g).max(least) * k,
        rise: rise * k,
        sigma: sigma * k,
        alpha: fit.opacity,
    })
}

/// The wheel-void pool behind the cluster (Scrim v3 §2b): a soft ellipse 1800 × 720 (4K px) under
/// the cluster, kept clear of the plate, at `fit.pool` (capped by `cap`: a dash that stands on the
/// plate needs none, one with its own housing less). `None` when off.
#[must_use]
pub fn void_pool(fit: &ScrimFit, layout: &Layout, cap: f32) -> Option<Pool> {
    let alpha = fit.pool.min(cap).clamp(0.0, 1.0) * fit.opacity.clamp(0.0, 1.0);
    if alpha <= 0.0 || !fit.style.is_plate() {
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
    /// One repeat of the gloss face, under three positions of the key ([`Relight`]).
    pub gloss: Option<ImageId>,
    /// One repeat of the frosted face, under three positions of the key.
    pub frosted: Option<ImageId>,
    /// The Dzus quarter-turn fastener.
    pub dzus: Option<ImageId>,
}

/// Loads the carbon plate's pieces from `assets/scrim/plate/` and keeps them in the kit's image
/// store for [`draw_scrim`]. A missing face leaves its finish flat ([`FLAT_FACE`]).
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
    use fh6_core::binnacle::{DashFace, CARBON_ROUND_PX};
    use fh6_core::fit::{speed_zoom, FitView, SCREEN_CENTRE};
    use fh6_core::stencil::{fill_half, LIP_RISE, MEASURED_CARS};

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
    fn the_glass_holds_every_mark_with_12_px_to_spare_at_any_size() {
        const DIALS: [(Vec2, f32); 3] = [
            (vec2(-396.0, -8.0), 184.0),
            (vec2(0.0, -40.0), 248.0),
            (vec2(396.0, -8.0), 184.0),
        ];
        let marks = Rect::from_points(vec2(-576.0, -297.0), vec2(658.0, 226.0));
        for (scale, target) in [(1.0, (3840, 2160)), (0.64, (3840, 2160)), (0.35, (1920, 1080))] {
            let layout = Layout::centered(vec2(1920.0, 1835.0), scale, target);
            // On the screen, in 4K px.
            let up = scale * 2160.0 / target.1 as f32;
            let pane = Seat::new(Stand::Pane(marks), &layout);
            assert!((pane.px * up - 1.0).abs() < 1e-4, "{scale} {target:?}");
            let c = marks.center();
            for edge in [
                vec2(marks.min.x, c.y),
                vec2(marks.max.x, c.y),
                vec2(c.x, marks.min.y),
                vec2(c.x, marks.max.y),
            ] {
                let d = pane.glass_distance(edge).expect("glass") * up;
                assert!((d + GLASS_CLEAR_PX).abs() < 1e-2, "{scale} {target:?}: {d}");
            }
            // Round dials get round glass: 12 px outside each, never less where two meet.
            let dials = Seat::new(Stand::Dials(&DIALS), &layout);
            for (centre, radius) in DIALS {
                for i in 0..72 {
                    let rim = Vec2::polar(centre, radius, deg(5.0 * i as f32));
                    let d = dials.glass_distance(rim).expect("glass") * up;
                    assert!(d <= -GLASS_CLEAR_PX + 1e-2, "{scale} {target:?}: {d} at {rim:?}");
                }
            }
            let corner = vec2(-396.0 - 184.0, -40.0 - 248.0);
            assert!(
                dials.glass_distance(corner).expect("glass") > 0.0,
                "no glass in the corners"
            );
        }
        let layout = Layout::centered(vec2(1920.0, 1835.0), 1.0, (3840, 2160));
        let case = Seat::new(Stand::Case(Shape::round_rect(marks, 40.0)), &layout);
        assert_eq!(case.glass_distance(Vec2::ZERO), None);
        // Static light stays under the caps of the house rules, and falls off away from the key.
        assert!(GLASS_CATCH <= 0.35 && CHAMFER_LIGHT.iter().all(|(_, v)| *v <= 0.20));
        assert!(CHAMFER_LIGHT.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 > w[1].1));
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
    fn the_plates_light_never_passes_what_its_face_was_baked_for() {
        let look = PlateLook::DEFAULT;
        assert!(look.ambient + look.pool <= 1.0 + 1e-6);
        assert!(look.edge <= PLATE_EDGE_LIGHT);
        let coat = 0.2126 * COAT[0] + 0.7152 * COAT[1] + 0.0722 * COAT[2];
        assert!(coat <= 1.0, "the coat's cast adds light: {coat}");
        // Not measured, brighter than the reference, darker, much darker, broken.
        let cabins = [(0.0, 1.0), (0.5, 1.0), (0.03, 0.75), (0.002, 0.5), (f32::NAN, 1.0)];
        for (cowl, want) in cabins {
            assert!((cabin_light(cowl) - want).abs() < 1e-6, "cowl {cowl}");
        }
        assert_eq!(look.with_lip_shadow(2.0).lip_shadow, 1.0);
        assert_eq!(look.with_lip_shadow(f32::NAN).lip_shadow, 0.0);
    }

    #[test]
    fn the_pool_of_light_stays_on_the_plate_and_follows_the_key() {
        let (lo, hi) = (vec2(1400.0, 1300.0), vec2(2440.0, 1900.0));
        let at = |swing: f32| PlateLook::DEFAULT.swung(swing).light(lo, hi);
        assert!(at(-1.0).center.x < at(0.0).center.x && at(0.0).center.x < at(1.0).center.x);
        for swing in [-1.0, 0.0, 1.0] {
            let c = at(swing).center;
            assert!(
                c.x > lo.x && c.x < hi.x && c.y > lo.y && c.y < 0.5 * (lo.y + hi.y),
                "{c:?}"
            );
        }
        assert_eq!(PlateLook::DEFAULT.swung(9.0).swing, 1.0);
        assert_eq!(PlateLook::DEFAULT.swung(f32::NAN).swing, 0.0);
    }

    #[test]
    fn the_key_swings_with_lateral_g_and_comes_back() {
        let mut key = KeySwing::new(&Tokens::default());
        let settle = |key: &mut KeySwing, g: f32| {
            let mut swing = 0.0;
            for _ in 0..120 {
                swing = key.update(g, 1.0 / 60.0);
            }
            swing
        };
        assert!((settle(&mut key, 0.75) - 0.5).abs() < 1e-3);
        assert!(
            (settle(&mut key, -4.0) + 1.0).abs() < 1e-3,
            "it stops at the last render"
        );
        assert!(
            settle(&mut key, f32::NAN).abs() < 1e-3,
            "a broken reading brings it to rest"
        );
        assert!(key.update(1.5, 1.0 / 60.0) < 0.9, "it moves there, it does not jump");
    }

    #[test]
    fn the_fasteners_sit_inside_the_plate() {
        let fit = carbon();
        let (pieces, n) = plate_pieces(&fit.stencil);
        let smooth = plate_fuse(&fit.stencil);
        assert_eq!(smooth, LIP_FUSE, "the reference plate has a hood lip");
        for (c, shown) in fastener_centres(&pieces[..n], smooth, |_| f32::MAX) {
            let d = blob_distance(&pieces[..n], smooth, c) + 0.5 * FASTENER + FASTENER_INSET;
            assert!(d.abs() < 0.05, "fastener at {c:?} is {d} from its place");
            assert_eq!(shown, 1.0);
        }
        // The plate's sides (x 1672 and 2188) run straight up to its corners under the lip.
        for y in [1455.0, 1470.0, 1500.0, 1560.0] {
            for (x, out) in [(1672.0, -1.0), (2188.0, 1.0)] {
                let past = |by: f32| blob_distance(&pieces[..n], smooth, vec2(x + out * by, y));
                assert!(past(0.5) > 0.0 && past(-0.1) < 0.0, "({x}, {y})");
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
        for (c, shown) in fastener_centres(&pieces[..n], PLATE_FUSE, |_| f32::MAX) {
            assert!(
                shown == 1.0 && blob_distance(&pieces[..n], PLATE_FUSE, c) < -0.5 * FASTENER,
                "{c:?}"
            );
        }
        assert_eq!(fastener_centres(&[], PLATE_FUSE, |_| f32::MAX), [(Vec2::ZERO, 0.0); 4]);
    }

    #[test]
    fn a_fastener_keeps_clear_of_the_dash_or_is_left_out() {
        let fit = carbon();
        let (pieces, n) = plate_pieces(&fit.stencil);
        let (pieces, smooth) = (&pieces[..n], plate_fuse(&fit.stencil));
        let alone = fastener_centres(pieces, smooth, |_| f32::MAX);
        // All four sit alike, as deep in the corners under the lip as in the ones at the foot.
        let (bx0, by0, bx1, by1) = fit.stencil.body().unwrap();
        let depths = alone.map(|(c, _)| ((c.x - bx0).min(bx1 - c.x), (c.y - by0).min(by1 - c.y)));
        for (dx, dy) in depths {
            assert!((dx - dy).abs() < 0.05 && (dx - depths[0].0).abs() < 2.0, "{depths:?}");
        }
        let (x0, y0, x1, y1) = fit.stencil.bounds().unwrap();
        let (mut moved, mut hidden) = (0, 0);
        // A pane that leaves `band` px of the plate round it, a little off the middle.
        for band in 4..90 {
            let band = band as f32;
            let pane = Piece::round_rect(
                Rect::from_points(vec2(x0 + band, y0 + band), vec2(x1 - band - 3.0, y1 - band)),
                48.0,
            );
            let dash = |q: Vec2| pane.outline.distance(q);
            let places = fastener_centres(pieces, smooth, dash);
            for (i, (c, shown)) in places.into_iter().enumerate() {
                assert_eq!(shown, places[i ^ 1].1, "{band}: both sides of a row match");
                if shown == 0.0 {
                    hidden += 1;
                    continue;
                }
                let least = 0.5 * FASTENER + FASTENER_CLEAR - 0.05;
                assert!(dash(c) >= least, "{band}: {c:?} is {} from the dash", dash(c));
                let edge = -blob_distance(pieces, smooth, c);
                assert!(edge >= least, "{band}: {c:?} is {edge} from the edge");
                moved += usize::from((c - alone[i].0).length() > 1.0);
            }
        }
        assert!(moved > 8 && hidden > 8, "{moved} moved, {hidden} hidden");
        let far = fastener_centres(pieces, smooth, |q| q.x.abs() + 1e3);
        assert_eq!(far, alone, "a dash far from the corners moves none");
    }

    #[test]
    fn no_fastener_hops_or_pops_as_the_plate_grows_at_speed() {
        let cfg = AppConfig::default();
        let parked = carbon();
        let (x0, y0, x1, y1) = parked.stencil.bounds().unwrap();
        for band in [f32::INFINITY, 34.0, 40.0] {
            let pane = Piece::round_rect(
                Rect::from_points(vec2(x0 + band, y0 + band), vec2(x1 - band, y1 - band)),
                48.0,
            );
            let mut last: Option<Fasteners> = None;
            // The view widens with the speed: a tenth of a mph is more than a frame ever adds.
            for tenth in 0..2500 {
                let fit = parked.at_speed(tenth as f32 * 0.1, &cfg);
                let (pieces, n) = plate_pieces(&fit.stencil);
                let places = fastener_centres(&pieces[..n], plate_fuse(&fit.stencil), |q| {
                    if band.is_finite() {
                        pane.outline.distance(q)
                    } else {
                        f32::MAX
                    }
                });
                for ((c, shown), (was, before)) in places.into_iter().zip(last.unwrap_or(places)) {
                    let step = (c - was).length();
                    assert!(step < 0.6, "{band}, {tenth}: a hop of {step} px at {c:?}");
                    assert!((shown - before).abs() < 0.9, "{band}, {tenth}: one pops up");
                }
                last = Some(places);
            }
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
            Pool::RoundRect { .. } | Pool::Arched { .. } => false,
        }));
        let dome = AppConfig {
            oem_dash_style: ScrimStyle::Dome,
            ..AppConfig::default()
        };
        let dome = ScrimFit::from_config(&dome, FitView::Cockpit);
        assert!(void_pool(&dome, &layout, 1.0).is_none());
    }

    /// Points all over `dials`, parked and where the game moves them at a view `zoom` (4K px).
    fn dial_points(dials: &[GaugeShape], zoom: f32) -> Vec<(f32, f32)> {
        const STEPS: i32 = 16;
        let mut points = Vec::new();
        for (dial, z) in dials.iter().flat_map(|d| [(d, 1.0), (d, zoom)]) {
            let at = dial.transformed(SCREEN_CENTRE, (z, z), (0.0, 0.0));
            let (x0, y0, x1, y1) = at.bounds();
            for (i, j) in (0..=STEPS).flat_map(|i| (0..=STEPS).map(move |j| (i, j))) {
                let x = x0 + (x1 - x0) * i as f32 / STEPS as f32;
                let y = y0 + (y1 - y0) * j as f32 / STEPS as f32;
                if at.distance(x, y) <= 0.0 {
                    points.push((x, y));
                }
            }
        }
        points
    }

    /// The largest dash bounds in the catalog.
    const LARGEST: DashFace = DashFace {
        marks: (-720.0, -364.0, 720.0, 290.0),
        least_scale: 1.0,
        own_case: false,
    };

    #[test]
    fn no_car_ever_shows_a_factory_dial_beside_its_plate() {
        // TJX, 2026-12-16: in the cockpit without a wheel the factory dash never shows. Every dial
        // measured so far, parked and at speed: before the car is fitted, as the app learns it (one
        // plate over the dials, or the dials alone), and with a large dash on each of these.
        for (car, dials, recess) in MEASURED_CARS {
            let measured = Stencil::from_shapes(dials);
            let learned = Stencil::from_shapes(&dials[..1]).binnacle_fill(fill_half(car), recess);
            let learned = learned.expect("a round rev counter");
            for shapes in [Stencil::EMPTY, learned, measured] {
                let cfg = |style| AppConfig {
                    oem_dash_style: style,
                    oem_dash_opaque_pct: 100,
                    oem_gauge_shapes: shapes,
                    ..AppConfig::default()
                };
                let (solid, soft) = (cfg(ScrimStyle::BlackOled), cfg(ScrimStyle::SoftShadow));
                for target in [(3840, 2160), (1920, 1080), (5120, 2160)] {
                    let base = Layout::from_config(&solid, &Tokens::default(), View::Cockpit, target);
                    let (px, dx) = ref_to_target(target);
                    let fit = |cfg: &AppConfig, mph: f32| {
                        pinned(ScrimFit::from_config(cfg, FitView::Cockpit), &base).at_speed(mph, cfg)
                    };
                    for mph in [0.0, 60.0, 130.0, 261.0] {
                        let points = dial_points(dials, speed_zoom(mph, solid.wheel_less_cockpit_fov));
                        let (bare, faded) = (fit(&solid, mph), fit(&soft, mph));
                        let around = base.plate_box(&LARGEST, CARBON_ROUND_PX);
                        for (plate, black) in [(bare, faded), (bare.holding(around), faded.holding(around))] {
                            assert_eq!(plate.stencil, black.stencil, "one outline for every style");
                            let black = soft_plate(&black, &base);
                            for (x, y) in &points {
                                // The dials alone have the margin and no more.
                                let inside = -plate.stencil.distance(*x, *y);
                                assert!(inside >= 8.0, "{car} at {mph} mph: ({x}, {y}) lies {inside} px in");
                                let p = vec2(x * px + dx, y * px);
                                let a = Pool::combined_alpha(black.as_slice(), p);
                                assert!(a >= 0.998, "{car} at {mph} mph: ({x}, {y}) is {a} covered");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn no_dial_of_a_measured_car_shows_beside_the_dimming() {
        for (car, dials, recess) in MEASURED_CARS {
            let learned = Stencil::from_shapes(&dials[..1]).binnacle_fill(fill_half(car), recess);
            let learned = learned.expect("a round rev counter");
            for margin in [0.0, 12.0, 24.0, 60.0] {
                let cfg = AppConfig {
                    oem_dash_style: ScrimStyle::SoftShadow,
                    oem_dash_opaque_pct: 70,
                    oem_gauge_shapes: learned,
                    oem_gauge_margin_px: margin,
                    ..AppConfig::default()
                };
                for target in [(3840, 2160), (1920, 1080), (5120, 2160)] {
                    let base = Layout::from_config(&cfg, &Tokens::default(), View::Cockpit, target);
                    let (px, dx) = ref_to_target(target);
                    for mph in [0.0, 60.0, 130.0, 261.0] {
                        let fit = pinned(ScrimFit::from_config(&cfg, FitView::Cockpit), &base).at_speed(mph, &cfg);
                        let black = soft_plate(&fit, &base).expect("a pool");
                        let zoom = speed_zoom(mph, cfg.wheel_less_cockpit_fov);
                        // The box measured round the Skyline's warning lamps has an empty corner:
                        // their panel ends on a slant there.
                        let empty = |(x, y): (f32, f32), z: f32| {
                            let (cx, cy) = SCREEN_CENTRE;
                            let (x, y) = (cx + (x - cx) / z, cy + (y - cy) / z);
                            car.contains("Skyline") && x > 2637.0 + 0.45 * (y - 1675.0)
                        };
                        for at in dial_points(dials, zoom) {
                            if empty(at, 1.0) || empty(at, zoom) {
                                continue;
                            }
                            let whole = black.alpha_at(vec2(at.0 * px + dx, at.1 * px)) / fit.opacity;
                            // Less than all of it only at the rim of a box, which is measured to 6 px.
                            assert!(
                                whole > 0.9,
                                "{car}, margin {margin}, {mph} mph, {target:?}: {at:?} is {whole} covered"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn only_the_soft_shadow_is_drawn_as_a_pool() {
        let layout = Layout::centered(vec2(1920.0, 1835.0), 1.0, (3840, 2160));
        let count = |cfg: &AppConfig, view| {
            let fit = ScrimFit::from_config(cfg, view);
            (
                soft_plate(&fit, &layout).as_slice().len(),
                pools(&fit, &layout, 0.0).as_slice().len(),
                pools(&fit, &layout, 1.0).as_slice().len(),
            )
        };
        for style in ScrimStyle::ALL {
            let unfitted = AppConfig {
                oem_dash_style: style,
                oem_dash_opaque_pct: 100,
                ..AppConfig::default()
            };
            let fitted = AppConfig {
                oem_gauge_shapes: Stencil::reference_plate(),
                ..unfitted.clone()
            };
            let black = usize::from(style == ScrimStyle::SoftShadow);
            let wheel_void = usize::from(style.is_plate());
            for cfg in [&fitted, &unfitted] {
                assert_eq!(
                    count(cfg, FitView::Cockpit),
                    (black, black, black + wheel_void),
                    "{style}"
                );
            }
            assert_eq!(count(&unfitted, FitView::Hood), (0, 0, 0), "{style} in the hood view");
            let off = AppConfig {
                oem_dash_opaque_pct: 0,
                ..unfitted
            };
            assert_eq!(count(&off, FitView::Cockpit), (0, 0, 0), "{style} at 0%");
        }
    }

    #[test]
    fn the_soft_shadow_stands_behind_all_of_a_dash_and_ends_soon_after_the_plate() {
        let cfg = AppConfig {
            oem_dash_style: ScrimStyle::SoftShadow,
            oem_gauge_shapes: Stencil::reference_plate(),
            ..AppConfig::default()
        };
        let base = Layout::from_config(&cfg, &Tokens::default(), View::Cockpit, (3840, 2160));
        let around = base.plate_box(&LARGEST, CARBON_ROUND_PX);
        let fit = pinned(ScrimFit::from_config(&cfg, FitView::Cockpit), &base).holding(around);
        let black = soft_plate(&fit, &base);
        let covered = |x: f32, y: f32| Pool::combined_alpha(black.as_slice(), vec2(x, y));
        let (x0, y0, x1, y1) = LARGEST.marks;
        for (x, y) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1), (0.0, y0), (0.0, y1)] {
            let p = base.to_target(vec2(x, y));
            assert!(covered(p.x, p.y) >= 0.998, "({x}, {y}) of the dash");
        }
        let (left, y) = (around.0, 0.5 * (around.1 + around.3));
        assert!((covered(left - SOFT_REACH, y) - 0.5).abs() < 0.01, "half gone");
        assert!(covered(left - SOFT_REACH - 3.0 * SOFT_SIGMA, y) < 0.002, "gone");
    }

    /// The point on `ray` from the middle of the plate of `fit` that lies `far` px outside its
    /// outline (negative inside).
    fn off_the_outline(fit: &ScrimFit, ray: Vec2, far: f32) -> Vec2 {
        let (x0, y0, x1, y1) = fit.stencil.bounds().expect("a plate");
        let middle = vec2(0.5 * (x0 + x1), 0.5 * (y0 + y1));
        let (mut near, mut out) = (0.0, 2.0 * (x1 - x0));
        for _ in 0..40 {
            let q = middle + ray * (0.5 * (near + out));
            if fit.stencil.distance(q.x, q.y) < far {
                near = 0.5 * (near + out);
            } else {
                out = 0.5 * (near + out);
            }
        }
        middle + ray * near
    }

    #[test]
    fn the_dimming_is_whole_over_every_dial_and_ends_at_a_known_outline() {
        // Gone just past the outline the scrim has learned, the foot apart; soft round the board of
        // a car with no fit.
        for (shapes, end, below, corner) in [
            (Stencil::reference_plate(), 8.0, DIM_BELOW, DIM_CORNER),
            (Stencil::EMPTY, SOFT_REACH + 3.0 * SOFT_SIGMA, 0.0, 0.0),
        ] {
            let cfg = AppConfig {
                oem_dash_style: ScrimStyle::SoftShadow,
                oem_dash_opaque_pct: 70,
                oem_gauge_shapes: shapes,
                ..AppConfig::default()
            };
            let base = Layout::from_config(&cfg, &Tokens::default(), View::Cockpit, (3840, 2160));
            let fit = pinned(ScrimFit::from_config(&cfg, FitView::Cockpit), &base);
            let black = soft_plate(&fit, &base).expect("a pool");
            let (x0, top, x1, foot) = fit.stencil.bounds().expect("a plate");
            for i in 0..90 {
                let ray = Vec2::from_angle(deg(4.0 * i as f32));
                let dial = off_the_outline(&fit, ray, -cfg.oem_gauge_margin_px);
                // Its corners are rounder than the outline's, and its arc starts further in: the
                // test before this one looks at the dials there.
                let round = foot - dial.y < corner && (dial.x - x0).min(x1 - dial.x) < corner;
                if !(round || corner > 0.0 && dial.y < top + LIP_RISE + corner) {
                    let dial = black.alpha_at(dial);
                    assert!(dial > 0.99 * fit.opacity, "{} degrees: {dial}", 4 * i);
                }
                // Beside its lower corners the black goes on down to a foot of its own.
                let past = off_the_outline(&fit, ray, end);
                if past.y < foot - 100.0 {
                    let past = black.alpha_at(past);
                    assert!(past < 0.01, "{} degrees: {past}", 4 * i);
                }
            }
            let under = |y: f32| black.alpha_at(vec2(0.5 * (x0 + x1), y));
            assert!(under(top + cfg.oem_gauge_margin_px) > 0.99 * fit.opacity, "the top");
            assert!(
                under(foot + 0.5 * below - DIM_INSET) > 0.99 * fit.opacity,
                "the lower frame"
            );
            assert!(under(foot + below + end) < 0.01, "{}", under(foot + below + end));
        }
    }

    #[test]
    fn the_soft_shadow_fades_at_the_same_distance_all_round_the_plate() {
        // A fitted car's plate, the board of a car with no fit, and each round a large dash. On a
        // ray from the plate's middle it is half gone SOFT_REACH past the outline.
        for shapes in [Stencil::reference_plate(), Stencil::EMPTY] {
            let cfg = AppConfig {
                oem_dash_style: ScrimStyle::SoftShadow,
                oem_gauge_shapes: shapes,
                ..AppConfig::default()
            };
            let base = Layout::from_config(&cfg, &Tokens::default(), View::Cockpit, (3840, 2160));
            let fit = pinned(ScrimFit::from_config(&cfg, FitView::Cockpit), &base);
            for fit in [fit, fit.holding(base.plate_box(&LARGEST, CARBON_ROUND_PX))] {
                let black = soft_plate(&fit, &base).expect("a pool");
                for i in 0..90 {
                    let ray = Vec2::from_angle(deg(4.0 * i as f32));
                    let a = black.alpha_at(off_the_outline(&fit, ray, SOFT_REACH));
                    assert!((a - 0.5).abs() < 0.01, "{} degrees round {fit:?}: {a}", 4 * i);
                }
            }
        }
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
