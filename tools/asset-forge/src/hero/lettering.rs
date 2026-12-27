//! Lettering and scales that are part of the metal: cut into a [`super::edge::Plate`], or standing
//! proud of it. Text laid over a finished render reads as a sticker.
//!
//! ```ignore
//! let face = Face::new("Barlow Semi Condensed", 600)?;
//! let dial = Dial { at: [0.0, 0.0], from: -120.0, to: 120.0 };
//! let mut marks = dial.ticks([118.0, 128.0], 1.6, 60);
//! marks.extend(dial.numerals(104.0, 15.0, &["0", "50", "100"]));
//! let plate = Plate::new(outline, 9.0).engraved(face.draw(&marks)?, Cut::Vee(1.2));
//! ```
//!
//! Every mark is drawn once, small and sharp, and turned into distances to the nearest border of
//! its strokes. The mesh is then cut along that border, so letters keep smooth outlines at a
//! quarter of a px a cell, and a flank can follow the stroke.
use super::geom::{cast_cells, round_over, Mesh};
use crate::error::{tool_err, Result};
use crate::paths::Paths;
use crate::svg;
use resvg::usvg;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

/// Raster px per local px.
const K: f32 = 8.0;
/// Distances are known this far round a letter (local px); further off reads as this far.
const REACH: f32 = 3.0;
/// Grid step of raised letters (px).
const STEP: f32 = 0.2;
/// Times the distances are softened, each by one raster px (a nose of about 0.2 px).
const NOSE: usize = 3;
/// Slope of a graver's flank: 30 degrees.
const FLANK: f32 = 0.57735;

/// How far the broken edge of a milled letter runs out into the face (px). It ends at 45 degrees, so
/// somewhere on it every lamp of the rig is mirrored.
const EASE: f32 = 1.2;

/// How letters are cut into a face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cut {
    /// A flat floor this many px down between upright walls: milled or etched, often filled with
    /// paint.
    Flat(f32),
    /// As [`Cut::Flat`], with its upper edge broken by the cutter: a fine round edge in the face's own metal
    /// that gleams on one side of each stroke. The film's engraved words.
    Milled(f32),
    /// Two flanks that meet in the middle of each stroke, this many px down at the most: a graver's
    /// cut, or a V-bit's of 120 degrees. At that slope a flank mirrors
    /// [`super::rig::Rig::surround`], so the letters are drawn by light; at 45 degrees they go black.
    Vee(f32),
}

impl Cut {
    /// The deepest it goes (px).
    #[must_use]
    pub fn depth(self) -> f32 {
        match self {
            Cut::Flat(d) | Cut::Milled(d) | Cut::Vee(d) => d,
        }
    }

    /// How deep it is `d` px in from the border of a stroke.
    pub(super) fn at(self, d: f32) -> f32 {
        match self {
            Cut::Flat(depth) | Cut::Milled(depth) => depth,
            Cut::Vee(depth) => (d * FLANK).clamp(0.0, depth.max(0.0)),
        }
    }

    /// How far the face falls `d` px outside a stroke: the broken edge.
    pub(super) fn ease(self, d: f32) -> f32 {
        match self {
            Cut::Milled(depth) => (0.5 * depth).min(0.6) * (1.0 - d / EASE).clamp(0.0, 1.0).powi(2),
            Cut::Flat(_) | Cut::Vee(_) => 0.0,
        }
    }
}

/// One mark, in the part's own px. Angles are degrees clockwise from 12 o'clock. Words sit with the
/// middle of their capitals on the point or the ring.
#[derive(Debug, Clone, PartialEq)]
pub enum Mark {
    /// A word on a straight line, centred on `at` and turned by `turn`.
    Word {
        /// The word.
        text: String,
        /// Its centre.
        at: [f32; 2],
        /// Font size.
        size: f32,
        /// Turned this far.
        turn: f32,
    },
    /// A word along a ring, centred on `angle`.
    Ring {
        /// The word.
        text: String,
        /// The ring's centre.
        at: [f32; 2],
        /// The ring's radius.
        radius: f32,
        /// Where on the ring.
        angle: f32,
        /// Font size.
        size: f32,
        /// Its feet point at the centre, as on the upper half of a dial. Off, its head does, so that
        /// a word at the foot of the dial still reads the right way up.
        feet_in: bool,
    },
    /// SVG shapes, filled white by default.
    Svg(String),
}

impl Mark {
    /// A straight word.
    #[must_use]
    pub fn word(text: &str, at: [f32; 2], size: f32) -> Self {
        Self::Word {
            text: text.to_owned(),
            at,
            size,
            turn: 0.0,
        }
    }

    /// A word along a ring round `at`, the right way up at `angle`.
    #[must_use]
    pub fn ring(text: &str, at: [f32; 2], radius: f32, angle: f32, size: f32) -> Self {
        Self::Ring {
            text: text.to_owned(),
            at,
            radius,
            angle,
            size,
            feet_in: angle.to_radians().cos() >= -1e-3,
        }
    }

    /// A line from `a` to `b`, `width` px wide, with square ends.
    #[must_use]
    pub fn line(a: [f32; 2], b: [f32; 2], width: f32) -> Self {
        Self::Svg(format!(
            r##"<path d="M{} {}L{} {}" fill="none" stroke="#fff" stroke-width="{width}"/>"##,
            a[0], a[1], b[0], b[1]
        ))
    }

    fn name(&self) -> String {
        match self {
            Self::Word { text, .. } | Self::Ring { text, .. } => format!("\"{text}\""),
            Self::Svg(_) => "an SVG mark".into(),
        }
    }
}

/// The scale of a dial round `at`, from `from` to `to` (degrees clockwise from 12 o'clock).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dial {
    /// Centre.
    pub at: [f32; 2],
    /// Where it begins.
    pub from: f32,
    /// Where it ends.
    pub to: f32,
}

impl Dial {
    /// The point `share` (0 to 1) of the way along the scale at radius `r`.
    #[must_use]
    pub fn point(&self, share: f32, r: f32) -> [f32; 2] {
        let (s, c) = (self.from + (self.to - self.from) * share).to_radians().sin_cos();
        [self.at[0] + r * s, self.at[1] - r * c]
    }

    /// `n` equal steps, so `n` + 1 ticks, between two radii.
    #[must_use]
    pub fn ticks(&self, radii: [f32; 2], width: f32, n: usize) -> Vec<Mark> {
        let n = n.max(1);
        (0..=n)
            .map(|k| k as f32 / n as f32)
            .map(|t| Mark::line(self.point(t, radii[0]), self.point(t, radii[1]), width))
            .collect()
    }

    /// Upright numerals, evenly spread from one end of the scale to the other.
    #[must_use]
    pub fn numerals(&self, radius: f32, size: f32, labels: &[&str]) -> Vec<Mark> {
        let last = labels.len().saturating_sub(1).max(1) as f32;
        labels
            .iter()
            .enumerate()
            .map(|(k, text)| Mark::word(text, self.point(k as f32 / last, radius), size))
            .collect()
    }
}

/// A typeface of the font pack (`assets/fonts`).
pub struct Face {
    opt: usvg::Options<'static>,
    family: String,
    weight: u16,
    /// Extra room between two letters, as a share of the font size.
    pub spacing: f32,
    /// Height of a capital, as a share of the font size.
    cap: f32,
}

impl Face {
    /// The family at a weight it has. A family or a weight that is not in the pack is refused: a
    /// stand-in would draw other letters without a word.
    pub fn new(family: &str, weight: u16) -> Result<Self> {
        Self::from_dir(&Paths::discover().assets().join("fonts"), family, weight)
    }

    fn from_dir(dir: &Path, family: &str, weight: u16) -> Result<Self> {
        let fault = |why: String| Err(tool_err("lettering", why));
        let mut opt = usvg::Options::default();
        let db = std::sync::Arc::make_mut(&mut opt.fontdb);
        db.load_fonts_dir(dir);
        let (own, others): (Vec<_>, Vec<_>) = db
            .faces()
            .map(|f| (f.id, f.weight.0, f.families.iter().any(|(n, _)| n == family)))
            .partition(|f| f.2);
        for (id, ..) in others {
            db.remove_face(id);
        }
        if own.is_empty() {
            return fault(format!("no font \"{family}\" in {}", dir.display()));
        }
        if !own.iter().any(|f| f.1 == weight) {
            let has: BTreeSet<u16> = own.iter().map(|f| f.1).collect();
            return fault(format!("\"{family}\" has no weight {weight}, only {has:?}"));
        }
        let mut face = Self {
            opt,
            family: family.to_owned(),
            weight,
            spacing: 0.0,
            cap: 0.0,
        };
        let h = face.tree(r#"<text font-size="100">H</text>"#, "the letter H")?;
        face.cap = h.root().abs_stroke_bounding_box().map_or(0.0, |b| b.height()) / 100.0;
        Ok(face)
    }

    /// With this much more room between two letters (share of the font size).
    #[must_use]
    pub fn spaced(mut self, share: f32) -> Self {
        self.spacing = share;
        self
    }

    /// Height of a capital at `size` (px).
    #[must_use]
    pub fn capital(&self, size: f32) -> f32 {
        self.cap * size
    }

    /// Draws the marks. One that draws nothing, or needs a letter the face lacks, is refused.
    pub fn draw(&self, marks: &[Mark]) -> Result<Lettering> {
        let tiles = marks.iter().map(|m| self.tile(m)).collect::<Result<Vec<_>>>()?;
        Ok(Lettering { tiles })
    }

    fn tree(&self, body: &str, what: &str) -> Result<usvg::Tree> {
        let doc = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="1" height="1"><g fill="#fff" font-family="{}" font-weight="{}" text-anchor="middle">{body}</g></svg>"##,
            self.family, self.weight
        );
        svg::parse(doc.as_bytes(), &self.opt, what)
    }

    /// True when the face can draw every letter of `text`.
    fn has(&self, text: &str) -> bool {
        let id = self
            .opt
            .fontdb
            .faces()
            .find(|f| f.weight.0 == self.weight)
            .map(|f| f.id);
        id.and_then(|id| {
            self.opt.fontdb.with_face_data(id, |data, index| {
                ttf_parser::Face::parse(data, index)
                    .is_ok_and(|f| text.chars().all(|c| c.is_whitespace() || f.glyph_index(c).is_some()))
            })
        })
        .unwrap_or(false)
    }

    fn body(&self, mark: &Mark) -> String {
        let mut out = String::new();
        let _ = match mark {
            Mark::Word { text, at, size, turn } => write!(
                out,
                r#"<text transform="translate({} {}) rotate({turn})" y="{}" font-size="{size}" letter-spacing="{}">{}</text>"#,
                at[0],
                at[1],
                0.5 * self.capital(*size),
                self.spacing * size,
                escape(text)
            ),
            Mark::Ring {
                text,
                at,
                radius,
                angle,
                size,
                feet_in,
            } => {
                // The baseline is the inner or the outer ring of the capitals.
                let side = if *feet_in { 1.0 } else { -1.0 };
                let r = radius - side * 0.5 * self.capital(*size);
                let point = |deg: f32| {
                    let (s, c) = deg.to_radians().sin_cos();
                    [at[0] + r * s, at[1] - r * c]
                };
                let ([x0, y0], [x1, y1]) = (point(angle - side * 90.0), point(angle + side * 90.0));
                write!(
                    out,
                    r##"<path id="ring" d="M{x0} {y0}A{r} {r} 0 0 {} {x1} {y1}" fill="none"/><text font-size="{size}" letter-spacing="{}"><textPath xlink:href="#ring" startOffset="50%">{}</textPath></text>"##,
                    u8::from(*feet_in),
                    self.spacing * size,
                    escape(text)
                )
            }
            Mark::Svg(body) => write!(out, "{body}"),
        };
        out
    }

    fn tile(&self, mark: &Mark) -> Result<Tile> {
        let what = mark.name();
        if let Mark::Word { text, .. } | Mark::Ring { text, .. } = mark {
            if !self.has(text) {
                return Err(tool_err(
                    "lettering",
                    format!("{what}: \"{}\" lacks a letter of it", self.family),
                ));
            }
        }
        let tree = self.tree(&self.body(mark), &what)?;
        let ink = tree.root().abs_stroke_bounding_box();
        let Some(b) = ink.filter(|b| b.width() * b.height() > 0.0) else {
            return Err(tool_err("lettering", format!("{what} draws nothing")));
        };
        let at = [b.x() - REACH, b.y() - REACH];
        let size = |ink: f32| ((ink + 2.0 * REACH) * K).ceil() as u32;
        let (w, h) = (size(b.width()), size(b.height()));
        let img = svg::render_area(&tree, at, [w, h], K, &what)?;
        let cover: Vec<f32> = img.data.chunks_exact(img.c).map(|p| p[img.c - 1]).collect();
        let mut d = distances(&cover, img.w, img.h);
        // A cutter has a nose. This rounds the bottom of a groove over a cell on either side, where a
        // crisp valley came out dotted; the straight borders stay where they are.
        for _ in 0..NOSE {
            d = softened(&d, img.w, img.h);
        }
        Ok(Tile {
            at,
            w: img.w,
            h: img.h,
            d: d.iter().map(|d| (d / K).max(-REACH)).collect(),
        })
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}

/// Distance of every raster px to the nearest border of the drawn shape, positive inside it, from
/// its coverage (0 to 1). Exact Euclidean distances (Felzenszwalb and Huttenlocher), with the
/// half-covered px of the border placed by their coverage.
fn distances(cover: &[f32], w: usize, h: usize) -> Vec<f32> {
    let far = ((w + h) * (w + h)) as f32;
    // Squared distance of every px to the shape, or to the ground round it.
    let to = |ground: bool| -> Vec<f32> {
        let mut g: Vec<f32> = cover
            .iter()
            .map(|&a| match if ground { 1.0 - a } else { a } {
                a if a >= 1.0 => 0.0,
                a if a <= 0.0 => far,
                a => (0.5 - a).max(0.0).powi(2),
            })
            .collect();
        for x in 0..w {
            let line: Vec<f32> = (0..h).map(|y| g[y * w + x]).collect();
            for (y, v) in parabolas(&line).into_iter().enumerate() {
                g[y * w + x] = v;
            }
        }
        for row in g.chunks_exact_mut(w.max(1)) {
            let line = parabolas(row);
            row.copy_from_slice(&line);
        }
        g
    };
    let (shape, ground) = (to(false), to(true));
    shape.iter().zip(&ground).map(|(s, g)| g.sqrt() - s.sqrt()).collect()
}

/// `d` with every px averaged with its neighbours, the nearer ones more (1 4 6 4 1 both ways).
fn softened(d: &[f32], w: usize, h: usize) -> Vec<f32> {
    let pass = |d: &[f32], across: bool| -> Vec<f32> {
        (0..w * h)
            .map(|k| {
                let (x, y) = ((k % w) as isize, (k / w) as isize);
                [(-2, 1.0), (-1, 4.0), (0, 6.0), (1, 4.0), (2, 1.0)]
                    .iter()
                    .map(|&(o, share): &(isize, f32)| {
                        let (i, j) = if across { (x + o, y) } else { (x, y + o) };
                        let (i, j) = (i.clamp(0, w as isize - 1), j.clamp(0, h as isize - 1));
                        d[j as usize * w + i as usize] * share / 16.0
                    })
                    .sum()
            })
            .collect()
    };
    pass(&pass(d, true), false)
}

/// For every place `q` of a line the least `f[p] + (q - p)^2`: the lower envelope of parabolas.
fn parabolas(f: &[f32]) -> Vec<f32> {
    let meet = |p: usize, q: usize| {
        let (a, b) = (p as f32, q as f32);
        ((f[q] + b * b) - (f[p] + a * a)) / (2.0 * (b - a))
    };
    // The parabolas of the envelope, each with where it takes over.
    let mut env: Vec<(usize, f32)> = Vec::with_capacity(f.len());
    for q in 0..f.len() {
        let mut from = f32::NEG_INFINITY;
        while let Some(&(p, start)) = env.last() {
            from = meet(p, q);
            if from > start {
                break;
            }
            env.pop();
            from = f32::NEG_INFINITY;
        }
        env.push((q, from));
    }
    let mut k = 0;
    (0..f.len())
        .map(|q| {
            while env.get(k + 1).is_some_and(|next| next.1 <= q as f32) {
                k += 1;
            }
            let p = env[k].0;
            let step = q as f32 - p as f32;
            f[p] + step * step
        })
        .collect()
}

/// The distances round one mark.
#[derive(Debug, Clone, PartialEq)]
struct Tile {
    at: [f32; 2],
    w: usize,
    h: usize,
    d: Vec<f32>,
}

impl Tile {
    fn bounds(&self) -> [f32; 4] {
        let [x, y] = self.at;
        [x, y, x + self.w as f32 / K, y + self.h as f32 / K]
    }

    fn inside(&self, x: f32, y: f32) -> f32 {
        let (u, v) = ((x - self.at[0]) * K - 0.5, (y - self.at[1]) * K - 0.5);
        if u < 0.0 || v < 0.0 || u >= (self.w - 1) as f32 || v >= (self.h - 1) as f32 {
            return -REACH;
        }
        let (i, j, s, t) = (u as usize, v as usize, u.fract(), v.fract());
        let d = |i: usize, j: usize| self.d[j * self.w + i];
        let row = |j: usize| d(i, j) * (1.0 - s) + d(i + 1, j) * s;
        row(j) * (1.0 - t) + row(j + 1) * t
    }
}

/// Drawn marks, ready to be cut or raised.
#[derive(Debug, Clone, PartialEq)]
pub struct Lettering {
    tiles: Vec<Tile>,
}

impl Lettering {
    /// Px to the nearest border of a letter: positive in its strokes, negative round them (never
    /// under -3).
    #[must_use]
    pub fn inside(&self, x: f32, y: f32) -> f32 {
        self.tiles.iter().fold(-REACH, |m, t| m.max(t.inside(x, y)))
    }

    /// The square blocks of `block` px, counted from `origin`, that come near a letter.
    pub(super) fn blocks(&self, origin: [f32; 2], block: f32) -> BTreeSet<(usize, usize)> {
        let near = 0.2 + block * std::f32::consts::FRAC_1_SQRT_2;
        let cell = |v: f32, o: f32| ((v - o) / block).floor().max(0.0) as usize;
        let mut out = BTreeSet::new();
        for t in &self.tiles {
            let [x0, y0, x1, y1] = t.bounds();
            for j in cell(y0, origin[1])..=cell(y1, origin[1]) {
                for i in cell(x0, origin[0])..=cell(x1, origin[0]) {
                    let mid = |k: usize, o: f32| o + (k as f32 + 0.5) * block;
                    if t.inside(mid(i, origin[0]), mid(j, origin[1])) > -near {
                        out.insert((i, j));
                    }
                }
            }
        }
        out
    }

    /// The letters standing `height` px proud of `base(x, y)` (a plate's [`super::edge::Plate::face`],
    /// or 0), their edges rounded by `round`. Slot 0. Their walls run on a little under the base.
    #[must_use]
    pub fn raised(&self, base: impl Fn(f32, f32) -> f32, height: f32, round: f32) -> Mesh {
        const BLOCK: usize = 5;
        let mut mesh = Mesh {
            smooth: true,
            ..Mesh::default()
        };
        for t in &self.tiles {
            let [x0, y0, x1, y1] = t.bounds();
            let own = Self { tiles: vec![t.clone()] };
            let foot = [
                (x0, y0),
                (x1, y0),
                (x0, y1),
                (x1, y1),
                (0.5 * (x0 + x1), 0.5 * (y0 + y1)),
            ]
            .iter()
            .fold(f32::MAX, |m, p| m.min(base(p.0, p.1)));
            mesh.join(cast_cells(
                [x0, y0],
                STEP,
                fine(&own.blocks([x0, y0], STEP * BLOCK as f32), BLOCK),
                Some((foot - 0.5, 0)),
                |x, y| t.inside(x, y),
                |x, y, d| base(x, y) + height - round + round_over(d, round),
                |_, _, _| 0,
            ));
        }
        mesh
    }
}

/// The cells of blocks that are each cut `n` times across and down.
pub(super) fn fine(blocks: &BTreeSet<(usize, usize)>, n: usize) -> Vec<(usize, usize)> {
    blocks
        .iter()
        .flat_map(|&(i, j)| (0..n * n).map(move |k| (i * n + k % n, j * n + k / n)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face() -> Face {
        Face::new("Barlow Semi Condensed", 600).unwrap()
    }

    /// The box round the ink, from the distances.
    fn ink(l: &Lettering) -> [f32; 4] {
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for t in &l.tiles {
            for (k, d) in t.d.iter().enumerate() {
                if *d > 0.0 {
                    let p = [(k % t.w) as f32 + 0.5, (k / t.w) as f32 + 0.5].map(|v| v / K);
                    let (x, y) = (t.at[0] + p[0], t.at[1] + p[1]);
                    b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
                }
            }
        }
        b
    }

    #[test]
    fn distances_are_px_to_the_border() {
        // A bar 10 px by 4 px, off the raster by a third of a px.
        let l = face()
            .draw(&[Mark::Svg(r#"<rect x="20.33" y="-7.21" width="10" height="4"/>"#.into())])
            .unwrap();
        for (x, y, want) in [
            (25.33, -4.41, 1.2),
            (21.33, -5.21, 1.0),
            (25.33, -7.71, -0.5),
            (32.33, -5.21, -2.0),
            (33.33, -0.21, -3.0),
            (90.0, 90.0, -3.0),
        ] {
            assert!(
                (l.inside(x, y) - want).abs() < 0.09,
                "({x}, {y}): {}, not {want}",
                l.inside(x, y)
            );
        }
    }

    #[test]
    fn a_word_sits_with_its_capitals_on_the_point() {
        let f = face().spaced(0.1);
        let h = f.capital(20.0);
        assert!((12.0..16.0).contains(&h), "a capital is 0.6 to 0.8 of the size: {h}");
        let [x0, y0, x1, y1] = ink(&f.draw(&[Mark::word("HIH", [40.0, -30.0], 20.0)]).unwrap());
        assert!((y1 - y0 - h).abs() < 0.3, "{y0} to {y1}, not {h} high");
        assert!(
            (0.5 * (x0 + x1) - 40.0).abs() < 0.2 && (0.5 * (y0 + y1) + 30.0).abs() < 0.2,
            "{x0} {y0} {x1} {y1}"
        );
        // Turned by a quarter it stands on its side.
        let turned = Mark::Word {
            text: "HIH".into(),
            at: [40.0, -30.0],
            size: 20.0,
            turn: 90.0,
        };
        let [a0, b0, a1, b1] = ink(&f.draw(&[turned]).unwrap());
        assert!((a1 - a0 - (y1 - y0)).abs() < 0.3 && (b1 - b0 - (x1 - x0)).abs() < 0.3);
        // An O is open in the middle.
        let o = f.draw(&[Mark::word("O", [0.0, 0.0], 40.0)]).unwrap();
        assert!(o.inside(0.0, 0.0) < -1.0 && o.inside(0.0, -0.5 * f.capital(40.0) + 2.0) > 0.5);
    }

    #[test]
    fn ring_words_stay_on_the_ring_and_read_upright_on_both_halves() {
        let f = face();
        for angle in [0.0_f32, 60.0, 180.0, 236.0] {
            let l = f.draw(&[Mark::ring("HHH", [10.0, 5.0], 120.0, angle, 14.0)]).unwrap();
            let on = |deg: f32| {
                let (s, c) = (angle + deg).to_radians().sin_cos();
                l.inside(10.0 + 120.0 * s, 5.0 - 120.0 * c)
            };
            let across: Vec<f32> = (-100..=100).map(|q| q as f32 * 0.1).filter(|q| on(*q) > 0.0).collect();
            let (first, last) = (across[0], across[across.len() - 1]);
            assert!((first + last).abs() < 0.25 && last > 4.0, "{angle}: {first} to {last}");
            let (s, c) = angle.to_radians().sin_cos();
            let band: Vec<f32> = (-80..=80)
                .map(|k| k as f32 * 0.1)
                .filter(|e| {
                    (-30..=30).any(|q| {
                        let (qs, qc) = (angle + q as f32 * 0.25).to_radians().sin_cos();
                        l.inside(10.0 + (120.0 + e) * qs, 5.0 - (120.0 + e) * qc) > 0.0
                    })
                })
                .collect();
            let (lo, hi) = (band[0], band[band.len() - 1]);
            assert!(
                (lo + hi).abs() < 0.5 && (hi - lo - f.capital(14.0)).abs() < 0.6,
                "{angle}: {lo} to {hi}"
            );
            // The foot of an L is its wide part: it points down the screen, never up.
            let l = f.draw(&[Mark::ring("L", [0.0, 0.0], 120.0, angle, 40.0)]).unwrap();
            let wide = |up: f32| {
                let r = 120.0 + up * if c >= -1e-3 { 1.0 } else { -1.0 };
                (-40..=40)
                    .filter(|q| {
                        let t = *q as f32 * 0.4;
                        l.inside(r * s + t * c, -r * c + t * s) > 0.0
                    })
                    .count()
            };
            assert!(
                wide(-11.0) > 2 * wide(4.0),
                "{angle}: {} and {}",
                wide(-11.0),
                wide(4.0)
            );
        }
    }

    #[test]
    fn a_stand_in_font_is_never_used() {
        let say = |r: Result<Face>| r.map_or_else(|e| e.to_string(), |_| "found".into());
        assert!(say(Face::new("Comic Sans MS", 400)).contains("no font \"Comic Sans MS\""));
        assert!(say(Face::new("Barlow Semi Condensed", 650)).contains("no weight 650, only {"));
        let draw = |m: Mark| face().draw(&[m]).map_or_else(|e| e.to_string(), |_| "drawn".into());
        assert!(draw(Mark::word("\u{6c49}", [0.0; 2], 12.0)).contains("lacks a letter"));
        assert!(draw(Mark::Svg("<g/>".into())).contains("draws nothing"));
        assert_eq!(draw(Mark::word("A<B & C", [0.0; 2], 12.0)), "drawn");
    }

    #[test]
    fn a_scale_has_its_ticks_and_numerals_where_they_belong() {
        let d = Dial {
            at: [5.0, 8.0],
            from: -120.0,
            to: 120.0,
        };
        let ticks = d.ticks([90.0, 100.0], 1.5, 4);
        assert_eq!(ticks.len(), 5);
        let marks: Vec<Mark> = ticks
            .into_iter()
            .chain(d.numerals(70.0, 14.0, &["0", "1", "2"]))
            .collect();
        let l = face().draw(&marks).unwrap();
        for share in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let [x, y] = d.point(share, 95.0);
            assert!(
                (0.5..0.76).contains(&l.inside(x, y)),
                "tick at {share}: {}",
                l.inside(x, y)
            );
            let [x, y] = d.point(share, 88.0);
            assert!(l.inside(x, y) < -1.5, "tick at {share} is too long");
        }
        let [x, y] = d.point(0.5, 70.0);
        assert_eq!([x, y].map(f32::round), [5.0, -62.0]);
        assert!(
            (-6..=6).any(|k| l.inside(x + k as f32 * 0.5, y) > 0.5),
            "the 1 stands on the middle"
        );
    }

    #[test]
    fn raised_letters_stand_on_the_base_with_round_edges() {
        let l = face().draw(&[Mark::word("O", [0.0, 0.0], 40.0)]).unwrap();
        let m = l.raised(|x, _| 3.0 + 0.01 * x, 2.0, 0.5);
        assert_eq!(m.faces.len(), m.mats.len());
        let (mut top, mut low) = (f32::MIN, f32::MAX);
        for v in &m.verts {
            let d = l.inside(v[0], v[1]);
            assert!(d > -0.06, "nothing outside the letter: {v:?} {d}");
            if d > 0.6 {
                assert!((v[2] - (5.0 + 0.01 * v[0])).abs() < 1e-3, "{v:?}");
            }
            (top, low) = (top.max(v[2]), low.min(v[2]));
        }
        assert!(top < 5.2 && (2.2..2.5).contains(&low), "{low} to {top}");
        assert!((3_000..12_000).contains(&m.faces.len()), "{}", m.faces.len());
    }
}
