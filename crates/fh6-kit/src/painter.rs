//! The immediate-mode [`Painter`]: what a cluster's `draw` calls.
//!
//! Every call appends to the frame's [`Scene`] arena (no heap allocation once warm). Draws that
//! share a blend mode and texture are merged into one instanced GPU draw; a typical cluster is a
//! handful of draw calls whatever its shape count.
use crate::color::Color;
use crate::images::{light_of, Images, OWN_COLOUR_MOST};
use crate::math::{finite_or, note_repair, vec2, Affine, Rect, Vec2};
use crate::mesh::{MeshCmd, MeshDraw};
use crate::paint::{
    BlendMode, Environment, GradientKind, Grooves, ImageId, ImageWrap, OpticalGlass, Paint, Refraction, Spread,
};
use crate::palette::Palette;
use crate::ribbon::{self, RibbonNode, Strip};
use crate::scene::{
    pack_bloom, Bloom, DrawCmd, GpuClip, GpuPaint, Instance, LayerOptions, Scene, Segment, MAX_CLIPS, MAX_INSTANCES,
    MAX_MESHES, MAX_MISSING, MAX_NODES, MAX_PAINTS, MAX_POINTS, MAX_SEGMENTS,
};
use crate::shape::{
    encode_piece, encode_simple, flag, kind, mode, Encoded, Glow, Piece, Shadow, Shape, Stroke, StrokeAlign,
    StrokeUnit, MAX_BLOB_PIECES, PIECE_RECORDS,
};
use crate::text::{Fonts, TextMetrics, TextStyle};
use crate::tokens::Tokens;

/// Most nested `save` levels.
const MAX_DEPTH: usize = 32;

/// How far (target pixels) a glass quad trimmed to a clip reaches past the clip's rectangle.
/// The clip's coverage, `clamp(0.5 - distance)`, is zero from half a pixel out, so one pixel
/// keeps every pixel the untrimmed draw wrote, with room for rounding.
const GLASS_CLIP_SLACK_PX: f32 = 1.0;

/// Paint kinds (must match `shape.wgsl`).
pub(crate) mod paint_kind {
    pub const SOLID: u32 = 0;
    pub const LINEAR: u32 = 1;
    pub const RADIAL: u32 = 2;
    pub const CONIC: u32 = 3;
    pub const IMAGE: u32 = 4;
    pub const GLASS: u32 = 5;
    pub const OPTIC: u32 = 6;
    /// The standing waves of the optical-glass record before it (never drawn by itself).
    pub const WAVES: u32 = 7;
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct SegmentKey {
    blur_px: f32,
    backdrop_px: Option<f32>,
}

#[derive(Debug, Clone, Copy)]
struct State {
    xf: Affine,
    opacity: f32,
    blend: BlendMode,
    clip: u32,
    clip_rect: Option<Rect>,
    bloom: Option<Bloom>,
    segment: SegmentKey,
    /// When false, `layer` ignores backdrop requests (glass draws tint, rim and sheen only).
    backdrops: bool,
    /// Text whose cap height comes out smaller than this many target pixels is not drawn.
    min_text_px: f32,
}

/// Records one frame of drawing. Created by [`crate::Kit::begin_frame`].
///
/// Coordinates are **local**: by default 4K reference pixels around the cluster anchor at user
/// scale 1.0 (the host sets the base transform from the [`crate::Layout`]).
#[derive(Debug)]
pub struct Painter<'f> {
    scene: &'f mut Scene,
    fonts: &'f Fonts,
    images: &'f Images,
    palette: &'f Palette,
    tokens: &'f Tokens,
    state: State,
    stack: [Option<State>; MAX_DEPTH],
    depth: usize,
    segment_open: bool,
    last_paint: Option<(Paint, u32)>,
}

impl<'f> Painter<'f> {
    pub(crate) fn new(
        scene: &'f mut Scene,
        fonts: &'f Fonts,
        images: &'f Images,
        palette: &'f Palette,
        tokens: &'f Tokens,
        base: Affine,
    ) -> Self {
        Self {
            scene,
            fonts,
            images,
            palette,
            tokens,
            state: State {
                xf: base,
                opacity: 1.0,
                blend: BlendMode::Normal,
                clip: 0,
                clip_rect: None,
                bloom: None,
                segment: SegmentKey {
                    blur_px: 0.0,
                    backdrop_px: None,
                },
                backdrops: true,
                min_text_px: 0.0,
            },
            stack: [None; MAX_DEPTH],
            depth: 0,
            segment_open: false,
            last_paint: None,
        }
    }

    /// The active palette (factory, custom or random), mapped onto token roles.
    #[must_use]
    pub fn palette(&self) -> &Palette {
        self.palette
    }

    /// The design tokens.
    #[must_use]
    pub fn tokens(&self) -> &Tokens {
        self.tokens
    }

    /// The loaded fonts (for measuring text).
    #[must_use]
    pub fn fonts(&self) -> &Fonts {
        self.fonts
    }

    /// The loaded images (for their sizes).
    #[must_use]
    pub fn images(&self) -> &Images {
        self.images
    }

    // ----- state -------------------------------------------------------------------------

    /// Pushes the current transform, opacity, blend mode, clip and layer onto the stack.
    pub fn save(&mut self) {
        if self.depth < MAX_DEPTH {
            self.stack[self.depth] = Some(self.state);
        } else {
            tracing::warn!("painter save stack overflow; restore will be ignored");
        }
        self.depth += 1;
    }

    /// Pops the state pushed by the matching [`Painter::save`].
    pub fn restore(&mut self) {
        if self.depth == 0 {
            return;
        }
        self.depth -= 1;
        if let Some(saved) = self.stack.get(self.depth).copied().flatten() {
            // Leaving a glass layer does not need a new pass: the backdrop was snapshotted when the
            // layer began, so later draws continue in the same segment. A blur change does.
            let blur_changed = saved.segment.blur_px != self.state.segment.blur_px;
            if blur_changed || saved.segment.backdrop_px.is_some() && saved.segment != self.state.segment {
                self.segment_open = false;
            }
            self.state = saved;
        }
    }

    /// Runs `f` between [`Painter::save`] and [`Painter::restore`].
    pub fn scoped<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        self.save();
        let r = f(self);
        self.restore();
        r
    }

    /// Applies `t` in local space (it runs before the current transform).
    pub fn transform(&mut self, t: &Affine) {
        let xf = t.then(&self.state.xf);
        if xf.is_finite() {
            self.state.xf = xf;
        } else {
            note_repair();
        }
    }

    /// Moves the local origin.
    pub fn translate(&mut self, d: Vec2) {
        self.transform(&Affine::translate(d));
    }

    /// Scales local space about the origin.
    pub fn scale(&mut self, s: f32) {
        self.transform(&Affine::scale(s));
    }

    /// Rotates local space about `center`.
    pub fn rotate_about(&mut self, angle: f32, center: Vec2) {
        self.transform(&Affine::rotate_about(angle, center));
    }

    /// Replaces the local-to-target transform (e.g. `Affine::IDENTITY` to draw in target
    /// pixels for a HUD readout). Restored by the matching [`Painter::restore`].
    pub fn set_transform(&mut self, xf: Affine) {
        if xf.is_finite() {
            self.state.xf = xf;
        } else {
            note_repair();
        }
    }

    /// The current local-to-target transform.
    #[must_use]
    pub fn current_transform(&self) -> Affine {
        self.state.xf
    }

    /// Local units per device pixel at the current transform (1 px rims, hairlines).
    #[must_use]
    pub fn device_px(&self) -> f32 {
        let s = self.state.xf.scale_factor();
        if s > 1e-6 {
            1.0 / s
        } else {
            1.0
        }
    }

    /// Multiplies the opacity of everything drawn until the matching restore.
    pub fn set_opacity(&mut self, opacity: f32) {
        self.state.opacity *= finite_or(opacity, 0.0).clamp(0.0, 1.0);
    }

    /// Allows or suppresses backdrop snapshots for glass layers until the matching restore.
    /// Suppressed, a glass layer draws in the current segment: tint, rims, sheen and fresnel
    /// without frost (each backdrop costs a copy and blur of the work rectangle, so previews
    /// and thumbnails drawn inside another surface turn it off).
    pub fn set_backdrops(&mut self, on: bool) {
        self.state.backdrops = on;
    }

    /// Leaves out text whose cap height would come out under `px` target pixels, until the
    /// matching restore. A cluster drawn as a small thumbnail sets its labels and footers at a
    /// few pixels, where they read as grey bars; its gear, speed and shapes still draw. `text`
    /// still returns the bounds the text would have had, so layouts built on them hold.
    pub fn set_min_text_px(&mut self, px: f32) {
        self.state.min_text_px = finite_or(px, 0.0).max(0.0);
    }

    /// Sets the blend mode until the matching restore.
    pub fn set_blend(&mut self, blend: BlendMode) {
        self.state.blend = blend;
    }

    /// Clips further drawing to `rect` (local) with rounded corners. The clip is the
    /// axis-aligned target-space bounds of the transformed rectangle, intersected with any
    /// current clip.
    pub fn clip(&mut self, rect: Rect, radius: f32) {
        let r = finite_or(radius, 0.0).max(0.0) * self.state.xf.scale_factor();
        self.clip_target(self.state.xf.apply_rect(&rect), r);
    }

    /// [`Painter::clip`] to a rectangle in target pixels: two that share an edge on a whole pixel
    /// meet without a seam.
    pub(crate) fn clip_px(&mut self, rect: Rect) {
        self.clip_target(rect, 0.0);
    }

    fn clip_target(&mut self, world: Rect, r: f32) {
        let world = match self.state.clip_rect {
            Some(c) => world.intersect(&c),
            None => world,
        };
        if self.scene.clips.len() >= MAX_CLIPS {
            self.scene.dropped += 1;
            return;
        }
        self.scene.clips.push(GpuClip {
            rect: world.to_array(),
            params: [r, 0.0, 0.0, 0.0],
        });
        self.state.clip = (self.scene.clips.len() - 1) as u32;
        self.state.clip_rect = Some(world);
    }

    /// Runs `f` in a new layer: bloom, blur, glass backdrop and opacity apply to everything it
    /// draws. Layers nest; inner options replace outer ones for their draws.
    pub fn layer<R>(&mut self, opts: LayerOptions, f: impl FnOnce(&mut Self) -> R) -> R {
        self.save();
        let s = self.state.xf.scale_factor();
        let key = SegmentKey {
            blur_px: opts.blur.map_or(0.0, |b| finite_or(b, 0.0).max(0.0) * s),
            backdrop_px: opts
                .backdrop
                .filter(|_| self.state.backdrops)
                .map(|b| finite_or(b.frost_sigma, 0.0).max(0.0) * s),
        };
        if key != self.state.segment || key.backdrop_px.is_some() {
            self.state.segment = key;
            self.segment_open = false;
        }
        self.state.bloom = opts.bloom;
        self.set_opacity(opts.opacity);
        let r = f(self);
        self.restore();
        r
    }

    // ----- drawing -----------------------------------------------------------------------

    /// Fills `shape` with `paint`.
    pub fn fill(&mut self, shape: &Shape<'_>, paint: impl Into<Paint>) {
        self.draw(shape, &paint.into(), mode::FILL, [0.0; 4], 0, 0.0);
    }

    /// Strokes the outline of `shape`.
    pub fn stroke(&mut self, shape: &Shape<'_>, paint: impl Into<Paint>, stroke: Stroke) {
        let w = finite_or(stroke.width, 0.0).max(0.0);
        let align = match stroke.align {
            StrokeAlign::Center => 0.0,
            StrokeAlign::Inner => -1.0,
            StrokeAlign::Outer => 1.0,
        };
        let (flags, w_local) = match stroke.unit {
            StrokeUnit::Local => (0, w),
            StrokeUnit::DevicePx => (flag::STROKE_PX, w * self.device_px()),
        };
        let outward = match stroke.align {
            StrokeAlign::Center => w_local * 0.5,
            StrokeAlign::Inner => 0.0,
            StrokeAlign::Outer => w_local,
        };
        self.draw(shape, &paint.into(), mode::STROKE, [w, align, 0.0, 0.0], flags, outward);
    }

    /// Draws a soft outer glow of `shape` (Gaussian falloff of the distance).
    pub fn glow(&mut self, shape: &Shape<'_>, paint: impl Into<Paint>, glow: Glow) {
        let sigma = finite_or(glow.sigma, 0.0).max(1e-3);
        let flags = if glow.fill_inside { flag::GLOW_FILL } else { 0 };
        self.draw(
            shape,
            &paint.into(),
            mode::GLOW,
            [sigma, finite_or(glow.intensity, 0.0).max(0.0), 0.0, 0.0],
            flags,
            sigma * 3.0,
        );
    }

    /// Draws a blurred, offset shadow of `shape`. Draw it before the shape itself.
    pub fn shadow(&mut self, shape: &Shape<'_>, shadow: Shadow) {
        let sigma = finite_or(shadow.sigma, 0.0).max(1e-3);
        let off = shadow.offset.sanitized();
        let spread = finite_or(shadow.spread, 0.0);
        let pad = sigma * 3.0 + spread.max(0.0) + off.x.abs().max(off.y.abs());
        self.draw(
            shape,
            &Paint::Solid(shadow.color),
            mode::SHADOW,
            [off.x, off.y, sigma, spread],
            0,
            pad,
        );
    }

    /// Draws `image` stretched over `rect`.
    pub fn image(&mut self, rect: Rect, image: ImageId) {
        self.fill(&Shape::rect(rect), crate::paint::ImagePaint::new(image, rect));
    }

    /// Draws `image` as a 9-slice: corners keep their size (`insets` in local units: left, top,
    /// right, bottom), edges stretch in one direction, the centre in both. `uv_insets` are the
    /// matching source insets as fractions of the image.
    pub fn nine_slice(&mut self, rect: Rect, image: ImageId, insets: [f32; 4], uv_insets: [f32; 4], tint: Color) {
        let paint = Paint::Image(crate::paint::ImagePaint::new(image, rect).tint(tint));
        let enc = Encoded {
            kind: kind::NINESLICE,
            flags: 0,
            p0: [rect.min.x, rect.min.y, rect.width(), rect.height()],
            p1: insets.map(|v| finite_or(v, 0.0).max(0.0)),
            p2: uv_insets.map(|v| finite_or(v, 0.0).clamp(0.0, 0.5)),
        };
        self.push(enc, rect, &paint, mode::FILL, [0.0; 4]);
    }

    /// Lays `image` along a path: a strip through the cross-sections `nodes`, such as a road, a
    /// trail of light or a wall seen in perspective.
    ///
    /// Neighbours meet without a seam or a line drawn twice, also when they add light, so one
    /// strip may be cut into several calls that share a node. Its two long sides are soft; its
    /// two ends are not. Ribbons that follow each other with the same blend mode and image are
    /// one draw call.
    ///
    /// A node behind the eye (a depth of 0 or less), far off the screen or with a value that is
    /// no number ends the strip there; the next one starts another. When the frame's list of
    /// nodes is full the rest is left out and counted ([`Scene::dropped`]).
    pub fn ribbon(&mut self, image: ImageId, nodes: impl IntoIterator<Item = RibbonNode>) {
        if self.state.opacity <= 0.0 {
            return;
        }
        let first = self.scene.nodes.len();
        let strip = Strip {
            xf: self.state.xf,
            opacity: self.state.opacity,
            clip: self.state.clip,
            bloom: pack_bloom(self.state.bloom),
            straight: self.images.is_straight(image),
        };
        let (mut bounds, dropped) = ribbon::record(&mut self.scene.nodes, MAX_NODES, &strip, nodes.into_iter());
        self.scene.dropped += u32::from(dropped);
        if let Some(clip) = self.state.clip_rect {
            bounds = bounds.intersect(&clip.expand(1.0));
        }
        if bounds.is_empty() || !self.ensure_segment() {
            self.scene.nodes.truncate(first);
            return;
        }
        self.mark_drawn(&bounds);
        self.scene.bloom_used |= strip.bloom != 0;
        let blend = self.state.blend;
        let added = first as u32..self.scene.nodes.len() as u32;
        let open = self.last_draw_is_open();
        match self.scene.draws.last_mut() {
            Some(DrawCmd::Ribbon {
                nodes,
                blend: b,
                image: i,
            }) if open && *b == blend && *i == image => nodes.end = added.end,
            _ => self.scene.draws.push(DrawCmd::Ribbon {
                nodes: added,
                blend,
                image,
            }),
        }
        if let Some(seg) = self.scene.segments.last_mut() {
            seg.draws.end = self.scene.draws.len() as u32;
        }
    }

    /// Records a mesh draw (glTF car) at the current layer. The mesh pass is depth-tested and
    /// unlit / matcap with a rim light.
    pub fn mesh(&mut self, draw: &MeshDraw) {
        if self.scene.meshes.len() >= MAX_MESHES {
            self.scene.dropped += 1;
            return;
        }
        if !self.ensure_segment() {
            return;
        }
        let viewport = self.state.xf.apply_rect(&draw.viewport);
        self.mark_drawn(&viewport);
        self.scene.meshes.push(MeshCmd {
            draw: *draw,
            viewport,
            opacity: self.state.opacity,
            bloom: pack_bloom(self.state.bloom),
        });
        let idx = (self.scene.meshes.len() - 1) as u32;
        self.scene.draws.push(DrawCmd::Mesh(idx));
        if let Some(seg) = self.scene.segments.last_mut() {
            seg.draws.end = self.scene.draws.len() as u32;
        }
    }

    /// Draws `text` with its pen origin at `pos` (see [`TextStyle`] for alignment). Returns the
    /// bounds of the set text in local units. Glyphs missing from the atlas are generated after
    /// the frame and appear on the next one.
    pub fn text(&mut self, pos: Vec2, text: &str, style: &TextStyle) -> Rect {
        let fonts = self.fonts;
        let Some(run) = fonts.prepare_run(text, style) else {
            return Rect::from_points(pos, pos);
        };
        let origin = run.origin(pos);
        if style.cap * self.state.xf.scale_factor() < self.state.min_text_px {
            return run.bounds(origin);
        }
        let paint = style.paint;
        let mut xf_saved = None;
        let across = style.across();
        if style.slant.abs() > 1e-4 || (across - 1.0).abs() > 1e-4 {
            xf_saved = Some(self.state.xf);
            // It leans about the middle of its capitals, so a centred line stays centred.
            let pivot = vec2(origin.x, origin.y - style.cap * 0.5);
            let shape = Affine::translate(-pivot)
                .then(&Affine::scale_xy(across, 1.0))
                .then(&Affine::skew_x(-style.slant))
                .then(&Affine::translate(pivot));
            self.state.xf = shape.then(&self.state.xf);
        }
        let font_index = run.font_index();
        fonts.layout(text, style, &run, origin, |g| match g {
            Ok(g) => {
                let enc = Encoded {
                    kind: kind::GLYPH,
                    flags: 0,
                    p0: g.uv,
                    p1: [
                        g.local_per_texel,
                        g.px_range,
                        finite_or(style.weight, 0.0).clamp(-1.0, 1.0),
                        0.0,
                    ],
                    p2: g.quad.to_array(),
                };
                self.push(enc, g.quad, &paint, mode::FILL, [0.0; 4]);
            }
            Err(ch) => {
                if self.scene.missing_glyphs.len() < MAX_MISSING
                    && !self.scene.missing_glyphs.contains(&(font_index, ch))
                {
                    self.scene.missing_glyphs.push((font_index, ch));
                }
            }
        });
        if let Some(xf) = xf_saved {
            self.state.xf = xf;
        }
        run.bounds(origin)
    }

    /// Measures `text` without drawing it.
    #[must_use]
    pub fn measure(&self, text: &str, style: &TextStyle) -> TextMetrics {
        self.fonts.measure(text, style)
    }

    /// Draws an integer in `cells` fixed-width digit cells (tabular, tokens `type`): cells
    /// without a digit show a ghost `8` in `ghost` when given, so the field width never changes.
    /// `pos` is the field's anchor per `style.align`. Allocation-free.
    ///
    /// With [`Figures::Set`](crate::text::Figures::Set) the digits stand by their ink with the same
    /// air between them, the last one at the left of a cell of the widest digit: `pos` anchors the
    /// figure itself, there is no ghost, and the rectangle returned is
    /// [`Fonts::set_width`](crate::Fonts::set_width) wide. Right-aligned, the last digit never moves;
    /// centred, it steps only where [`Fonts::set_room`](crate::Fonts::set_room) does.
    pub fn number(&mut self, pos: Vec2, value: i64, cells: u8, style: &TextStyle, ghost: Option<Paint>) -> Rect {
        let mut buf = [0u8; 24];
        let text = format_int(value, &mut buf);
        let cells = usize::from(cells.clamp(1, 20));
        if style.figures == crate::text::Figures::Set {
            return self.set_number(pos, value, &text[text.len().saturating_sub(cells)..], style);
        }
        let mut tab = *style;
        tab.figures = crate::text::Figures::Tabular;
        let cell_w = self.fonts.tabular_cell(&tab);
        let field_w = cell_w * cells as f32;
        let left = match style.align {
            crate::text::Align::Left => pos.x,
            crate::text::Align::Center => pos.x - field_w * 0.5,
            crate::text::Align::Right => pos.x - field_w,
        };
        let shown = &text[text.len().saturating_sub(cells)..];
        let empty = cells - shown.len();
        let mut left_style = tab;
        left_style.align = crate::text::Align::Left;
        if let Some(ghost_paint) = ghost {
            let mut g = left_style;
            g.paint = ghost_paint;
            let eights = [b'8'; 20];
            if let Ok(s) = std::str::from_utf8(&eights[..empty]) {
                if !s.is_empty() {
                    self.text(vec2(left, pos.y), s, &g);
                }
            }
        }
        let r = self.text(vec2(left + cell_w * empty as f32, pos.y), shown, &left_style);
        Rect::from_points(vec2(left, r.min.y), vec2(left + field_w, r.max.y))
    }

    // ----- internals ---------------------------------------------------------------------

    /// [`Painter::number`] with `Figures::Set`; `digits` is `value` in ASCII.
    fn set_number(&mut self, pos: Vec2, value: i64, digits: &str, style: &TextStyle) -> Rect {
        let width = self.fonts.set_width(value, style);
        let right = match style.align {
            crate::text::Align::Left => pos.x + width,
            crate::text::Align::Center => pos.x + self.fonts.set_room(value, style) * 0.5,
            crate::text::Align::Right => pos.x,
        };
        let mut own = *style;
        own.figures = crate::text::Figures::Proportional;
        own.align = crate::text::Align::Left;
        let air = self.fonts.set_air(style);
        let cell = self.fonts.set_field(1, style);
        // From the last digit, at the left of a cell of the widest one, back to the first: every gap
        // is the same, before a last 1 too (centred there, 121 read as 12 1).
        let mut x = right - cell;
        let mut field = Rect::from_points(vec2(right - width, pos.y), vec2(right, pos.y));
        for i in (0..digits.len()).rev() {
            let one = digits.get(i..i + 1).unwrap_or_default();
            let (bearing, ink) = self.fonts.set_ink(one, style);
            if i + 1 < digits.len() {
                x -= ink + air;
            }
            let r = self.text(vec2(x - bearing, pos.y), one, &own);
            field.min.y = field.min.y.min(r.min.y);
            field.max.y = field.max.y.max(r.max.y);
        }
        field
    }

    fn draw(&mut self, shape: &Shape<'_>, paint: &Paint, coverage_mode: u32, style: [f32; 4], flags: u32, pad: f32) {
        let enc = match *shape {
            Shape::Polyline { points, width, closed } => self.encode_points(points, kind::POLYLINE, width, closed),
            Shape::Polygon { points } => self.encode_points(points, kind::POLYGON, 0.0, true),
            Shape::Blob { pieces, smooth } => self.encode_blob(pieces, smooth),
            _ => encode_simple(shape),
        };
        let Some(mut enc) = enc else { return };
        enc.flags |= flags;
        let bbox = shape.bounds().expand(pad.max(0.0));
        self.push(enc, bbox, paint, coverage_mode, style);
    }

    fn encode_points(&mut self, points: &[Vec2], k: u32, width: f32, closed: bool) -> Option<Encoded> {
        let min = if k == kind::POLYGON { 3 } else { 2 };
        if points.len() < min {
            return None;
        }
        if self.scene.points.len() + points.len() > MAX_POINTS {
            self.scene.dropped += 1;
            return None;
        }
        let first = self.scene.points.len();
        self.scene
            .points
            .extend(points.iter().map(|p| [finite_or(p.x, 0.0), finite_or(p.y, 0.0)]));
        Some(Encoded {
            kind: k,
            flags: if closed { flag::CLOSED } else { 0 },
            p0: [first as f32, points.len() as f32, 0.0, 0.0],
            p1: [finite_or(width, 0.0).max(0.0) * 0.5, 0.0, 0.0, 0.0],
            p2: [0.0; 4],
        })
    }

    /// Appends the pieces of a blob to the point list ([`PIECE_RECORDS`] records each).
    fn encode_blob(&mut self, pieces: &[Piece], smooth: f32) -> Option<Encoded> {
        let pieces = &pieces[..pieces.len().min(MAX_BLOB_PIECES)];
        if pieces.is_empty() {
            return None;
        }
        if self.scene.points.len() + pieces.len() * PIECE_RECORDS > MAX_POINTS {
            self.scene.dropped += 1;
            return None;
        }
        let first = self.scene.points.len();
        for piece in pieces {
            self.scene.points.extend_from_slice(&encode_piece(piece));
        }
        Some(Encoded {
            kind: kind::BLOB,
            flags: 0,
            p0: [first as f32, pieces.len() as f32, finite_or(smooth, 0.0).max(0.0), 0.0],
            p1: [0.0; 4],
            p2: [0.0; 4],
        })
    }

    /// Opens a segment for the current layer options if none is open. False when full.
    fn ensure_segment(&mut self) -> bool {
        if self.segment_open {
            return true;
        }
        if self.scene.segments.len() >= MAX_SEGMENTS {
            // Keep drawing into the last segment rather than dropping content, but count it: the
            // layer loses its own blur or backdrop.
            self.scene.dropped += 1;
            self.segment_open = !self.scene.segments.is_empty();
            return self.segment_open;
        }
        let at = self.scene.draws.len() as u32;
        self.scene.segments.push(Segment {
            draws: at..at,
            blur_px: self.state.segment.blur_px,
            backdrop_px: self.state.segment.backdrop_px,
            mirror: Rect::EMPTY,
            bounds: Rect::EMPTY,
            glass: false,
        });
        self.segment_open = true;
        true
    }

    /// Adds what a draw over `world` (target pixels) reaches to the bounds of the frame and of
    /// the open segment: the draw itself and, in a blurred layer, the three sigma its light
    /// spreads to. The renderer blurs and composites a layer only inside these bounds
    /// (`blur_region`), so every kind of draw must come through here.
    fn mark_drawn(&mut self, world: &Rect) {
        let drawn = world.expand(self.state.segment.blur_px * 3.0);
        self.scene.bounds = self.scene.bounds.union(&drawn);
        if let Some(seg) = self.scene.segments.last_mut() {
            seg.bounds = seg.bounds.union(&drawn);
        }
    }

    /// Whether the last draw call is the open segment's, so that more of the same may join it.
    fn last_draw_is_open(&self) -> bool {
        self.scene
            .segments
            .last()
            .is_some_and(|s| s.draws.end == self.scene.draws.len() as u32 && s.draws.start < s.draws.end)
    }

    fn push(&mut self, enc: Encoded, bbox: Rect, paint: &Paint, coverage_mode: u32, style: [f32; 4]) {
        if self.scene.instances.len() >= MAX_INSTANCES {
            self.scene.dropped += 1;
            return;
        }
        let xf = self.state.xf;
        let px_scale = xf.scale_factor();
        if !(bbox.min.is_finite() && bbox.max.is_finite()) {
            note_repair();
            return;
        }
        if px_scale <= 1e-6 || bbox.is_empty() && enc.kind != kind::GLYPH {
            return;
        }
        if !self.ensure_segment() {
            return;
        }
        let Some((paint_index, color)) = self.encode_paint(paint) else {
            self.scene.dropped += 1;
            return;
        };
        let is_glass = paint.is_glass();
        let blend = if is_glass { BlendMode::Add } else { self.state.blend };
        let image = paint.image();

        // Anti-aliasing margin: 1.5 device pixels.
        let frame = bbox.expand(1.5 / px_scale);
        let mut bbox = frame;
        // Trim the quad to the clip when the transform is axis-aligned: pixels outside the clip
        // are discarded anyway, so a large clipped shape (a dome lip, a masked sweep, a lens
        // drawn band by band) costs only the clipped area.
        if let Some(clip) = self.state.clip_rect {
            let [a, b, c, d, tx, ty] = xf.m;
            if b == 0.0 && c == 0.0 && a > 1e-6 && d > 1e-6 {
                // The clip's anti-aliased edge covers pixel centres up to half a pixel outside
                // its rectangle. Glass keeps those pixels, so its trimmed draw writes exactly what
                // the untrimmed one did; other shapes keep the trim they always had.
                let clip = if is_glass {
                    clip.expand(GLASS_CLIP_SLACK_PX)
                } else {
                    clip
                };
                let local = Rect::from_points(
                    vec2((clip.min.x - tx) / a, (clip.min.y - ty) / d),
                    vec2((clip.max.x - tx) / a, (clip.max.y - ty) / d),
                );
                bbox = bbox.intersect(&local);
                if bbox.is_empty() && enc.kind != kind::GLYPH {
                    return;
                }
            }
        }
        // Glass derives its optics (centre, rim gradient, sheen, caustic, the fallback outline)
        // from the shape's own bounds, never from the trimmed quad. A glass paint has no solid
        // colour, so the instance colour carries those bounds (`shape.wgsl` `glass_frame`).
        let color = if is_glass { frame.to_array() } else { color.to_array() };
        // Glass keeps its whole shape in the work rectangle: its refraction and frost sample
        // the backdrop beyond the trimmed quad, and must find the same cleared margin there.
        self.mark_drawn(&xf.apply_rect(if is_glass { &frame } else { &bbox }));
        // Optical glass under a studio or a map mirrors the plane round it (`docs/specs/optics.md`
        // §7), which it averages over a pixel's footprint from the backdrop's mip chain: the
        // renderer builds that chain round these bounds.
        if matches!(paint, Paint::OpticalGlass(gl) if !matches!(gl.environment, Environment::Uniform)) {
            let world = xf.apply_rect(&frame);
            if let Some(seg) = self.scene.segments.last_mut() {
                seg.mirror = seg.mirror.union(&world);
            }
        }
        let bloom = if is_glass { 0 } else { pack_bloom(self.state.bloom) };
        if bloom != 0 {
            self.scene.bloom_used = true;
        }
        let [a, b, c, d, tx, ty] = xf.m;
        self.scene.instances.push(Instance {
            xform: [a, b, c, d],
            xlate: [tx, ty, px_scale, self.state.opacity],
            bbox: bbox.to_array(),
            p0: enc.p0,
            p1: enc.p1,
            p2: enc.p2,
            style,
            color,
            ids: [
                enc.kind | (coverage_mode << 8) | (enc.flags << 16),
                paint_index,
                self.state.clip,
                bloom,
            ],
        });
        let index = (self.scene.instances.len() - 1) as u32;

        let extend = matches!(
            self.scene.draws.last(),
            Some(DrawCmd::Shapes { instances, blend: b, image: i }) if *b == blend && *i == image && instances.end == index
        ) && self.last_draw_is_open();
        if extend {
            if let Some(DrawCmd::Shapes { instances, .. }) = self.scene.draws.last_mut() {
                instances.end = index + 1;
            }
        } else {
            self.scene.draws.push(DrawCmd::Shapes {
                instances: index..index + 1,
                blend,
                image,
            });
        }
        if let Some(seg) = self.scene.segments.last_mut() {
            seg.draws.end = self.scene.draws.len() as u32;
            seg.glass |= is_glass;
        }
    }

    /// Returns `(paint index, solid colour)`. Solid paints live in the instance (index 0).
    fn encode_paint(&mut self, paint: &Paint) -> Option<(u32, Color)> {
        if let Paint::Solid(c) = paint {
            return Some((0, *c));
        }
        if let Some((last, idx)) = self.last_paint {
            if last == *paint {
                return Some((idx, Color::WHITE));
            }
        }
        // Optical glass with standing waves or a ring light takes a second record right after
        // its own.
        let (waves, flags) = match paint {
            Paint::OpticalGlass(gl) => extra_record(gl),
            _ => (None, 0),
        };
        let slots = 1 + usize::from(waves.is_some());
        if self.scene.paints.len() + slots > MAX_PAINTS {
            return None;
        }
        let mut gpu = gpu_paint(paint, self.images);
        gpu.head[1] |= flags;
        self.scene.paints.push(gpu);
        let idx = (self.scene.paints.len() - 1) as u32;
        if let Some(w) = waves {
            self.scene.paints.push(w);
        }
        self.last_paint = Some((*paint, idx));
        Some((idx, Color::WHITE))
    }
}

/// Flags in `head[1]` of an optical-glass record (`shape.wgsl` `optic_glass`).
pub(crate) mod optic_flag {
    /// The piece is a metal: `g0.xyz` is `n` and `g2.xyz` is `k` per channel.
    pub const CONDUCTOR: u32 = 1;
    /// The next record holds standing waves ([`super::extra_record`]).
    pub const STANDING: u32 = 2;
    /// The next record holds a ring light ([`super::extra_record`]).
    pub const RING: u32 = 4;
    /// The next record holds a brushed finish ([`super::extra_record`]).
    pub const BRUSHED: u32 = 8;
}

/// Largest wavenumber the shader takes (radians per local unit; a wavelength of 0.1 px), and
/// largest amplitude, so the waves' second derivatives `k² A` stay finite in `f32`.
const MAX_WAVENUMBER: f32 = 64.0;
/// See [`MAX_WAVENUMBER`].
const MAX_WAVE_AMPLITUDE: f32 = 1.0e4;

/// The record that follows an optical-glass record with standing waves or a ring light, and the
/// flags that say which it holds, or `None` when it has neither: `head` = [`paint_kind::WAVES`],
/// the wave count; `g0` = centre, wavenumber, still radius; `g1.x` = still width; `colors[i]` =
/// unit direction, amplitude and phase of wave `i` (at most [`crate::MAX_STANDING_WAVES`], so
/// `colors[6]` and `colors[7]` are free); `colors[6]` = the ring's angle off axis, half width,
/// arc start and arc span (clamped to a whole turn); `colors[7].xyz` = its radiance and `.w` its
/// soft edge; `g1.yzw` = its base glow; `g2` = the
/// brushed finish's roughness along and across the grooves, the grooves' mode (0 along the
/// outline, 1 fixed, 2 concentric, 3 radial) and fixed angle, `g3.xy` its centre. The
/// wavenumber and amplitudes are clamped to [`MAX_WAVENUMBER`] and [`MAX_WAVE_AMPLITUDE`].
fn extra_record(gl: &OpticalGlass) -> (Option<GpuPaint>, u32) {
    let standing = gl.standing.is_active();
    let ring = gl.ring.is_active();
    if !standing && !ring && gl.brushed.is_none() {
        return (None, 0);
    }
    let mut g: GpuPaint = bytemuck::Zeroable::zeroed();
    let mut flags = 0;
    g.head = [paint_kind::WAVES, 0, 0, 0];
    if standing {
        flags |= optic_flag::STANDING;
        let s = &gl.standing;
        let k = finite_or(s.wavenumber, 0.0).clamp(-MAX_WAVENUMBER, MAX_WAVENUMBER);
        let waves = s.waves();
        g.head[1] = waves.len() as u32;
        g.g0 = [
            finite_or(s.center.x, 0.0),
            finite_or(s.center.y, 0.0),
            k,
            finite_or(s.still_radius, 0.0).max(0.0),
        ];
        g.g1 = [finite_or(s.still_width, 0.0).max(0.0), 0.0, 0.0, 0.0];
        for (slot, w) in g.colors.iter_mut().zip(waves) {
            let e = Vec2::new(finite_or(w.direction.x, 0.0), finite_or(w.direction.y, 0.0)).normalize_or_zero();
            let a = finite_or(w.amplitude, 0.0).clamp(-MAX_WAVE_AMPLITUDE, MAX_WAVE_AMPLITUDE);
            *slot = [e.x, e.y, a, finite_or(w.phase, 0.0)];
        }
    }
    if ring {
        flags |= optic_flag::RING;
        let r = &gl.ring;
        let from = finite_or(r.arc_from, 0.0);
        let span = (finite_or(r.arc_to, 0.0) - from).clamp(0.0, core::f32::consts::TAU);
        g.colors[6] = [
            finite_or(r.angle_off_axis, 0.0).clamp(0.0, core::f32::consts::PI),
            0.5 * finite_or(r.width, 0.0).clamp(0.0, core::f32::consts::PI),
            from.rem_euclid(core::f32::consts::TAU),
            span,
        ];
        g.colors[7] = [
            finite_or(r.radiance[0], 0.0).max(0.0),
            finite_or(r.radiance[1], 0.0).max(0.0),
            finite_or(r.radiance[2], 0.0).max(0.0),
            finite_or(r.soft, 0.0).clamp(0.0, core::f32::consts::FRAC_PI_4),
        ];
        g.g1[1] = finite_or(r.base[0], 0.0).max(0.0);
        g.g1[2] = finite_or(r.base[1], 0.0).max(0.0);
        g.g1[3] = finite_or(r.base[2], 0.0).max(0.0);
    }
    if let Some(b) = gl.brushed {
        flags |= optic_flag::BRUSHED;
        let (mode, angle, centre) = match b.grooves {
            Grooves::AlongOutline => (0.0, 0.0, Vec2::ZERO),
            Grooves::Fixed(a) => (1.0, finite_or(a, 0.0), Vec2::ZERO),
            Grooves::Concentric(c) => (2.0, 0.0, c),
            Grooves::Radial(c) => (3.0, 0.0, c),
        };
        g.g2 = [
            finite_or(b.along, 0.06).clamp(0.02, 1.0),
            finite_or(b.across, 0.06).clamp(0.02, 1.0),
            mode,
            angle,
        ];
        g.g3 = [finite_or(centre.x, 0.0), finite_or(centre.y, 0.0), 0.0, 0.0];
    }
    (Some(g), flags)
}

/// Converts a paint to its GPU record.
fn gpu_paint(paint: &Paint, images: &Images) -> GpuPaint {
    let mut g: GpuPaint = bytemuck::Zeroable::zeroed();
    match paint {
        Paint::Solid(c) => {
            g.head = [paint_kind::SOLID, 1, 0, 0];
            g.colors[0] = c.to_array();
        }
        Paint::Gradient(grad) => {
            let (kind, g0) = match grad.kind {
                GradientKind::Linear { start, end } => (paint_kind::LINEAR, [start.x, start.y, end.x, end.y]),
                GradientKind::Radial { center, radius } => (
                    paint_kind::RADIAL,
                    [center.x, center.y, finite_or(radius, 1.0).max(1e-3), 0.0],
                ),
                GradientKind::Conic { center, start_angle } => (
                    paint_kind::CONIC,
                    [center.x, center.y, finite_or(start_angle, 0.0), 0.0],
                ),
            };
            let spread = match grad.spread {
                Spread::Pad => 0,
                Spread::Repeat => 1,
                Spread::Reflect => 2,
            };
            let stops = grad.stops();
            g.head = [kind, stops.len() as u32, spread, 0];
            g.g0 = g0.map(|v| finite_or(v, 0.0));
            for (i, s) in stops.iter().enumerate() {
                g.colors[i] = s.color.to_array();
                g.offsets[i / 4][i % 4] = s.offset;
            }
        }
        Paint::Image(img) => {
            let wrap = match img.wrap {
                ImageWrap::Clamp => 0,
                ImageWrap::Repeat => 1,
            };
            let (w, h) = images.size(img.image).unwrap_or((1, 1));
            g.head = [paint_kind::IMAGE, 0, wrap, 1];
            g.g0 = [img.rect.min.x, img.rect.min.y, img.rect.width(), img.rect.height()];
            g.g1 = [img.uv.min.x, img.uv.min.y, img.uv.width(), img.uv.height()];
            let straight = if images.is_straight(img.image) { 1.0 } else { 0.0 };
            g.g2 = [w as f32, h as f32, images.mip_count(img.image) as f32, straight];
            let tint = if images.keeps_colour(img.image) {
                light_of(img.tint, OWN_COLOUR_MOST)
            } else {
                img.tint
            };
            g.colors[0] = tint.to_array();
            if let Some(light) = img.relight {
                let share = |v: f32| finite_or(v, 0.0).max(0.0);
                let per = |half: f32| 1.0 / finite_or(half, 1.0).abs().max(1e-3);
                let [left, rest, right] = light.mix();
                let c = light.center.sanitized();
                g.head[1] = 1;
                g.g3 = [left, rest, right, share(light.veil)];
                g.colors[1] = [c.x, c.y, per(light.half.x), per(light.half.y)];
                g.colors[2] = [share(light.ambient), share(light.pool), 0.0, 0.0];
            }
        }
        Paint::Glass(gl) => {
            let (w, h) = gl.caustic.and_then(|c| images.size(c)).unwrap_or((1, 1));
            g.head = [paint_kind::GLASS, 0, 0, u32::from(gl.caustic.is_some())];
            g.g0 = [
                finite_or(gl.frost, 0.0).clamp(0.0, 1.0),
                finite_or(gl.frost_noise, 0.0).max(0.0),
                finite_or(gl.lens, 0.0),
                finite_or(gl.lens_band, 1.0).max(1e-3),
            ];
            g.g1 = [
                finite_or(gl.fresnel, 0.0).max(0.0),
                finite_or(gl.inner_rim_inset, 0.0).max(0.0),
                finite_or(gl.sheen, 0.0).max(0.0),
                finite_or(gl.sheen_height, 0.0).clamp(0.0, 1.0),
            ];
            g.g2 = [
                finite_or(gl.sheen_sag, 0.0),
                finite_or(gl.light_angle, 0.0),
                finite_or(gl.caustic_strength, 0.0).max(0.0),
                match gl.refraction {
                    Refraction::OwnLayers => 0.0,
                    Refraction::World => 1.0,
                },
            ];
            g.g3 = [w as f32, h as f32, 0.0, 0.0];
            g.colors[0] = gl.tint.to_array();
            g.colors[1] = gl.rim_top.to_array();
            g.colors[2] = gl.rim_mid.to_array();
            g.colors[3] = gl.rim_bottom.to_array();
            g.colors[4] = gl.inner_rim.to_array();
        }
        Paint::OpticalGlass(gl) => {
            let (env_kind, env_mips) = match gl.environment {
                Environment::Studio => (0.0, 1.0),
                Environment::Uniform => (1.0, 1.0),
                Environment::Map(image) => (2.0, images.mip_count(image) as f32),
            };
            let unit = |v: f32, fallback: f32| finite_or(v, fallback);
            g.head = [paint_kind::OPTIC, 0, 0, 0];
            g.g0 = [
                unit(gl.ior[0], 1.5).clamp(1.0001, 4.0),
                unit(gl.ior[1], 1.5).clamp(1.0001, 4.0),
                unit(gl.ior[2], 1.5).clamp(1.0001, 4.0),
                unit(gl.frost, 0.0).clamp(0.0, 1.0),
            ];
            g.g1 = [
                unit(gl.profile.thickness, 0.0).max(0.0),
                unit(gl.profile.bevel, 1.0).max(1e-3),
                unit(gl.profile.base, 0.0).max(0.0),
                unit(gl.profile.exponent, 2.0).clamp(1.0, 8.0),
            ];
            g.g2 = [
                unit(gl.absorption[0], 0.0).max(0.0),
                unit(gl.absorption[1], 0.0).max(0.0),
                unit(gl.absorption[2], 0.0).max(0.0),
                unit(gl.roughness, 0.06).clamp(0.02, 1.0),
            ];
            let l = gl.light_dir.normalize_or_zero();
            g.g3 = [unit(l.x, 0.0), unit(l.y, 0.0), unit(l.z, 1.0), env_kind];
            g.colors[0] = [
                unit(gl.light[0], 0.0).max(0.0),
                unit(gl.light[1], 0.0).max(0.0),
                unit(gl.light[2], 0.0).max(0.0),
                match gl.refraction {
                    Refraction::OwnLayers => 0.0,
                    Refraction::World => 1.0,
                },
            ];
            g.colors[1] = [
                unit(gl.env_gain[0], 0.0).max(0.0),
                unit(gl.env_gain[1], 0.0).max(0.0),
                unit(gl.env_gain[2], 0.0).max(0.0),
                env_mips,
            ];
            // The ripple rides in the spare lanes: amplitude and wavelength beside the first two
            // rotation rows, its centre and radius beside the materialise level.
            let wave = gl.ripple;
            let spare = [unit(wave.amplitude, 0.0), unit(wave.wavelength, 0.0).max(0.0), 0.0];
            for (row, v) in gl.env_rotation.iter().enumerate() {
                g.colors[2 + row] = [unit(v.x, 0.0), unit(v.y, 0.0), unit(v.z, 0.0), spare[row]];
            }
            g.colors[5] = [
                unit(gl.materialize, 1.0).clamp(0.0, 1.0),
                unit(wave.center.x, 0.0),
                unit(wave.center.y, 0.0),
                unit(wave.radius, 0.0),
            ];
            // A metal transmits nothing, so its complex index takes the index and absorption
            // lanes: n in g0.xyz (it may be below 1), k in g2.xyz.
            if let Some(m) = gl.conductor {
                g.head[1] |= optic_flag::CONDUCTOR;
                g.g0 = [
                    unit(m.n[0], 1.0).clamp(1e-3, 16.0),
                    unit(m.n[1], 1.0).clamp(1e-3, 16.0),
                    unit(m.n[2], 1.0).clamp(1e-3, 16.0),
                    0.0,
                ];
                g.g2 = [
                    unit(m.k[0], 0.0).clamp(0.0, 32.0),
                    unit(m.k[1], 0.0).clamp(0.0, 32.0),
                    unit(m.k[2], 0.0).clamp(0.0, 32.0),
                    g.g2[3],
                ];
            }
        }
    }
    g
}

/// Formats `v` into `buf` without allocating; returns the digits (with a leading `-`).
fn format_int(v: i64, buf: &mut [u8; 24]) -> &str {
    let neg = v < 0;
    let mut n = v.unsigned_abs();
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    if neg {
        i -= 1;
        buf[i] = b'-';
    }
    std::str::from_utf8(&buf[i..]).unwrap_or("0")
}

#[cfg(test)]
mod tests {
    use super::format_int;

    #[test]
    fn integers_format_without_allocation() {
        let mut b = [0u8; 24];
        assert_eq!(format_int(0, &mut b), "0");
        assert_eq!(format_int(118, &mut b), "118");
        assert_eq!(format_int(-42, &mut b), "-42");
        assert_eq!(format_int(i64::MIN, &mut b), "-9223372036854775808");
    }
}
