//! The hardware: the rendered pictures of the three planes, and the light sprites. Without the
//! files (`assets/clusters/rack_focus/`) every part is drawn plain, so a player with no assets
//! still gets the whole dash.
//!
//! Each plane was rendered under three studio lights ([`super::barrel::studio`]): the one at rest
//! is drawn, and the nearer swung one over it as far as the light has turned. A lit lamp, cell or
//! jewel is a white picture of nothing but its light, tinted and added.
use super::barrel::PHASES;
use super::geom::{
    pod_x, Geom, Lamps, AXIS, DRIVE_CELL, IRIS_R, IRIS_X, JEWEL_SPRITE, LAMP_SPRITE, POD, POD_SPRITE, SEAT,
};
use super::revs::{CELLS, PODS};
use fh6_kit::cluster::Setup;
use fh6_kit::math::{vec2, Rect, Vec2};
use fh6_kit::{BlendMode, Color, Glow, Gradient, ImageId, ImagePaint, Painter, Shape, Stroke};

/// A picture under the light at rest, swung back and swung on.
type Lit = [ImageId; 3];

/// Which light is on: the swung picture to lay over the one at rest, and how much of it.
pub(super) type Studio = (usize, f32);

/// A view's pictures.
#[derive(Debug, Clone, Copy)]
struct Plates {
    rail: Lit,
    stone: Lit,
    wells: Lit,
    cells: ImageId,
}

/// What every view shares.
#[derive(Debug, Clone, Copy)]
struct Sprites {
    pod: ImageId,
    jewel: ImageId,
    lamp: ImageId,
    drive: Lit,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Plane {
    Rail,
    Stone,
    Wells,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Lamp {
    Pod,
    Jewel,
    Telltale,
}

/// The dash's pictures. A view is drawn from its pictures only when all of them loaded.
#[derive(Debug, Clone, Copy)]
pub(super) struct Art {
    plates: [Option<Plates>; 3],
    sprites: Option<Sprites>,
}

impl Art {
    pub(super) fn load(setup: &mut Setup<'_>) -> Self {
        let mut one = |name: &str| -> Option<ImageId> {
            let path = setup.assets?.join("clusters/rack_focus").join(name);
            if !path.is_file() {
                return None;
            }
            match setup.images.load_file(setup.device, setup.queue, &path, None) {
                Ok(id) => Some(id),
                Err(e) => {
                    tracing::warn!("RackFocus: {} not loaded: {e}", path.display());
                    None
                }
            }
        };
        let mut lit = |stem: &str| -> Option<Lit> {
            Some([
                one(&format!("{stem}_0.png"))?,
                one(&format!("{stem}_1.png"))?,
                one(&format!("{stem}_2.png"))?,
            ])
        };
        let mut view = |stem: &str| {
            let (rail, stone, wells) = (
                lit(&format!("{stem}_rail"))?,
                lit(&format!("{stem}_stone"))?,
                lit(&format!("{stem}_wells"))?,
            );
            Some((rail, stone, wells))
        };
        let views = Geom::all().map(|g| view(g.stem));
        let drive = lit("drive");
        let plates = std::array::from_fn(|i| {
            let (rail, stone, wells) = views[i]?;
            let cells = one(&format!("{}_lit_bar.png", Geom::all()[i].stem))?;
            Some(Plates {
                rail,
                stone,
                wells,
                cells,
            })
        });
        let mut sprites = || {
            Some(Sprites {
                pod: one("lit_pod.png")?,
                jewel: one("lit_jewel.png")?,
                lamp: one("lit_lamp.png")?,
                drive: drive?,
            })
        };
        Self {
            plates,
            sprites: sprites(),
        }
    }

    fn plates(&self, g: &Geom) -> Option<&Plates> {
        let i = Geom::all().iter().position(|v| v.stem == g.stem)?;
        self.plates[i].as_ref()
    }

    /// One plane of the hardware, unlit.
    pub(super) fn plane(&self, p: &mut Painter<'_>, g: &Geom, plane: Plane, studio: Studio) {
        match (self.plates(g), plane) {
            (Some(v), Plane::Rail) => picture(p, v.rail, g.rail.picture, WHOLE, studio, 1.0),
            (Some(v), Plane::Stone) => picture(p, v.stone, g.stone, WHOLE, studio, 1.0),
            (Some(v), Plane::Wells) => picture(p, v.wells, g.wells, WHOLE, studio, 1.0),
            (None, Plane::Rail) => plain::rail(p, g),
            (None, Plane::Stone) => plain::stone(p, g),
            (None, Plane::Wells) => plain::wells(p, g),
        }
    }

    /// The drive ring turned to `phase`, `smear` of it as motion blur. In the barrel's own
    /// coordinates.
    pub(super) fn drive(&self, p: &mut Painter<'_>, g: &Geom, phase: usize, smear: f32, studio: Studio) {
        let (Some(s), Some(_)) = (&self.sprites, self.plates(g)) else {
            return;
        };
        let at = Rect::from_xywh(g.rail.drive, -DRIVE_CELL.y * 0.5, DRIVE_CELL.x, DRIVE_CELL.y);
        // Half a texel in from each side, so no step shows a line of its neighbour.
        let step = |i: usize| {
            let n = PHASES as f32 + 1.0;
            let inset = 0.5 / DRIVE_CELL.x;
            Rect::from_xywh((i as f32 + inset) / n, 0.0, (1.0 - 2.0 * inset) / n, 1.0)
        };
        if smear < 1.0 {
            picture(p, s.drive, at, step(phase), studio, 1.0);
        }
        if smear > 0.0 {
            picture(p, s.drive, at, step(PHASES), studio, smear);
        }
    }

    /// The light of a lamp centred on `at`, and what it throws on the barrel round it.
    pub(super) fn lamp(&self, p: &mut Painter<'_>, lamp: Lamp, at: Vec2, color: Color, light: f32) {
        if light <= 0.0 {
            return;
        }
        let (size, plain) = match lamp {
            Lamp::Pod => (POD_SPRITE, POD - Vec2::splat(6.0)),
            Lamp::Jewel => (Vec2::splat(JEWEL_SPRITE), Vec2::splat(JEWEL_SPRITE - 10.0)),
            Lamp::Telltale => (Vec2::splat(LAMP_SPRITE), Vec2::splat(LAMP_SPRITE - 18.0)),
        };
        let Some(s) = &self.sprites else {
            let window = Shape::round_rect(Rect::from_center_size(at, plain), plain.y * 0.5);
            if matches!(lamp, Lamp::Pod) {
                p.glow(&window, added(color, 0.10 * light), Glow::new(9.0, 1.0));
            }
            p.fill(&window, added(color, light));
            return;
        };
        let image = match lamp {
            Lamp::Pod => s.pod,
            Lamp::Jewel => s.jewel,
            Lamp::Telltale => s.lamp,
        };
        let r = Rect::from_center_size(at, size);
        p.fill(&Shape::rect(r), ImagePaint::new(image, r).tint(added(color, light)));
    }

    /// The light of the bar's cells `from..to`.
    pub(super) fn cells(&self, p: &mut Painter<'_>, g: &Geom, from: usize, to: usize, color: Color, light: f32) {
        if to <= from || light <= 0.0 {
            return;
        }
        let b = &g.bar;
        let Some(v) = self.plates(g) else {
            for i in from..to {
                p.fill(&Shape::round_rect(plain::cell(g, i), 1.5), added(color, light));
            }
            return;
        };
        // From the middle of one gap to the middle of the next; the ends take their glow along.
        let gap = (b.pitch - b.cell.x) * 0.5;
        let edge = |i: usize| match i {
            0 => b.lit.min.x,
            CELLS => b.lit.max.x,
            _ => b.x + b.pitch * i as f32 - gap,
        };
        let r = Rect::from_points(vec2(edge(from), b.lit.min.y), vec2(edge(to), b.lit.max.y));
        let u = |x: f32| (x - b.lit.min.x) / b.lit.width();
        let paint = ImagePaint {
            uv: Rect::from_points(vec2(u(r.min.x), 0.0), vec2(u(r.max.x), 1.0)),
            ..ImagePaint::new(v.cells, r).tint(added(color, light))
        };
        p.fill(&Shape::rect(r), paint);
    }
}

const WHOLE: Rect = Rect {
    min: vec2(0.0, 0.0),
    max: vec2(1.0, 1.0),
};

/// Light to add: colour without coverage, so it brightens what is under it and hides nothing.
fn added(color: Color, light: f32) -> Color {
    Color {
        a: 0.0,
        ..color.intensity(light)
    }
}

/// The part `uv` of a picture in `rect`, as the studio lights it.
fn picture(p: &mut Painter<'_>, lit: Lit, rect: Rect, uv: Rect, studio: Studio, opacity: f32) {
    let (swung, much) = studio;
    for (id, k) in [(lit[0], 1.0), (lit[swung.min(2)], much)] {
        if k > 1e-3 {
            let paint = ImagePaint {
                uv,
                ..ImagePaint::new(id, rect).tint(Color::WHITE.fade(k * opacity))
            };
            p.fill(&Shape::rect(rect), paint);
        }
    }
}

/// Adds everything `draw` paints.
pub(super) fn adding(p: &mut Painter<'_>, draw: impl FnOnce(&mut Painter<'_>)) {
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        draw(p);
    });
}

/// The hardware without its pictures: the same parts in flat paint, dark enough to stay a ground.
mod plain {
    use super::{pod_x, vec2, Color, Geom, Gradient, Lamps, Painter, Rect, Shape, Stroke, Vec2};
    use super::{AXIS, CELLS, DRIVE_CELL, IRIS_R, IRIS_X, JEWEL_SPRITE, LAMP_SPRITE, POD, PODS, SEAT};

    fn grey(v: u8) -> Color {
        Color::srgb8(v, v, v.saturating_add(v / 12), 255)
    }

    /// A dark recess with a fine lit edge.
    fn recess(p: &mut Painter<'_>, rect: Rect, radius: f32) {
        let shape = Shape::round_rect(rect, radius);
        p.fill(&shape, grey(5));
        p.stroke(&shape, grey(52), Stroke::inner(1.5));
    }

    pub(super) fn cell(g: &Geom, i: usize) -> Rect {
        let b = &g.bar;
        Rect::from_xywh(b.x + b.pitch * i as f32, b.y - b.cell.y * 0.5, b.cell.x, b.cell.y)
    }

    pub(super) fn stone(p: &mut Painter<'_>, g: &Geom) {
        let face = Shape::round_rect(g.face, 14.0);
        let (top, foot) = (g.face.at(0.0, 0.0), g.face.at(0.0, 1.0));
        p.fill(
            &face,
            Gradient::linear(top, foot)
                .stop(0.0, grey(18))
                .stop(0.35, grey(8))
                .stop(1.0, grey(5)),
        );
        p.stroke(&face, grey(40), Stroke::rim_px(1.0));
        for i in 0..CELLS {
            p.fill(&Shape::round_rect(cell(g, i), 1.5), grey(20));
        }
        for at in g.tiles.iter().flat_map(|t| t.seats) {
            recess(p, Rect::from_center_size(at, SEAT), 11.0);
        }
    }

    pub(super) fn wells(p: &mut Painter<'_>, g: &Geom) {
        let d = &g.dish;
        recess(
            p,
            Rect::from_center_size(d.center, Vec2::splat(d.radius * 2.0)),
            d.radius,
        );
        p.stroke(&Shape::circle(d.center, d.per_g), grey(46), Stroke::new(1.5));
        for (half, thick) in [(vec2(d.radius - 6.0, 0.75), 0.0), (vec2(0.75, d.radius - 6.0), 0.0)] {
            p.fill(
                &Shape::round_rect(Rect::from_center_size(d.center, half * 2.0), thick),
                grey(46),
            );
        }
        let slot = g.pedals.size + Vec2::splat(10.0);
        for at in g.pedals.at {
            recess(p, Rect::from_center_size(at, slot), slot.x * 0.5);
        }
        if let Lamps::Lenses(lamps) = g.lamps {
            let size = LAMP_SPRITE - 8.0;
            for at in lamps {
                recess(p, Rect::from_center_size(at, Vec2::splat(size)), size * 0.5);
            }
        }
    }

    pub(super) fn rail(p: &mut Painter<'_>, g: &Geom) {
        let half = g.rail.picture.width() * 0.5 / g.rail.zoom - 4.0;
        p.scoped(|p| {
            p.translate(vec2(0.0, AXIS));
            p.scale(g.rail.zoom);
            let band = |p: &mut Painter<'_>, x0: f32, x1: f32, r: f32| {
                let rect = Rect::from_points(vec2(x0, -r), vec2(x1, r));
                p.fill(
                    &Shape::round_rect(rect, 2.0),
                    Gradient::linear(rect.at(0.0, 0.0), rect.at(0.0, 1.0))
                        .stop(0.0, grey(6))
                        .stop(0.22, grey(48))
                        .stop(0.45, grey(24))
                        .stop(1.0, grey(4)),
                );
            };
            band(p, -half, half, 42.0);
            band(p, IRIS_X, IRIS_X + 66.0, IRIS_R);
            band(p, g.rail.drive + 6.0, g.rail.drive + DRIVE_CELL.x - 5.0, 45.5);
            for i in 0..PODS {
                recess(p, Rect::from_center_size(vec2(pod_x(i), 0.0), POD), POD.y * 0.5);
            }
            let r = JEWEL_SPRITE * 0.5 - 2.0;
            recess(p, Rect::from_center_size(Vec2::ZERO, Vec2::splat(r * 2.0)), r);
        });
    }
}
