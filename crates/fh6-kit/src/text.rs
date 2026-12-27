//! Text: multi-channel signed distance field (MTSDF) glyph atlas, kerning, tracking and tabular
//! figures.
//!
//! Glyphs are generated with `fdsm` (a pure-Rust msdfgen) when a font loads, for the preload
//! charset, and on demand afterwards (a glyph first used mid-frame appears on the next frame, or
//! once a thread has made it: [`Fonts::rasterise_in_background`]).
//! Kerning pairs are measured once per face with `rustybuzz` (GPOS and `kern`), so laying out a
//! string at draw time is table lookups only: no shaping and no allocation.
//!
//! Sizes are **cap heights** in local units (tokens `type`): a user font replacing the display
//! face keeps the same optical size.
use crate::arrivals::Workers;
use crate::color::Color;
use crate::math::{finite_or, vec2, Rect, Vec2};
use crate::paint::Paint;
use fdsm::bezier::scanline::FillRule;
use fdsm::bezier::{Point, Segment};
use fdsm::correct_error::{correct_error_mtsdf, ErrorCorrectionConfig};
use fdsm::generate::generate_mtsdf;
use fdsm::render::correct_sign_mtsdf;
use fdsm::shape::{Contour, Shape};
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use ttf_parser::{GlyphId, OutlineBuilder, Tag};

/// Atlas pixels per em.
pub const ATLAS_EM: f32 = 64.0;
/// Distance range in atlas pixels (the MSDF "pxRange").
pub const PX_RANGE: f32 = 8.0;
/// Atlas width in texels.
pub const ATLAS_WIDTH: u32 = 2048;
/// Largest atlas height in texels: it starts at [`ATLAS_FIRST_HEIGHT`] and doubles, or has this
/// height at once ([`Fonts::rasterise_in_background`]).
pub const ATLAS_MAX_HEIGHT: u32 = 4096;
const ATLAS_FIRST_HEIGHT: u32 = 1024;
/// Tabular digit cell, in em (tokens `type.tabular`: 0.60 em).
pub const TABULAR_CELL_EM: f32 = 0.60;
/// Air between the ink of two digits under [`Figures::Set`], in em: 0.14 of the digits' height, as
/// on real instruments and in TJX's Tourbillon film.
const SET_AIR_EM: f32 = 0.10;
/// Air beside the widest digit in a tight tabular cell ([`Fonts::tabular_tight`]), in em. Less than
/// [`SET_AIR_EM`], for nearly every digit is narrower than its cell and brings air of its own.
const CELL_AIR_EM: f32 = 0.065;
/// Characters generated when a font loads.
pub const PRELOAD: &str =
    " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~°·–—±×";
/// Characters whose pairs are kerned.
const KERN_SET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.,-/:'";

/// The bundled fallback face (Noto Sans Regular, OFL), used until the Phase 6 font pack lands.
static NOTO_SANS: &[u8] = include_bytes!("../../fh6-osd/assets/fonts/NotoSans-Regular.ttf");

/// A loaded font face (a family at one weight and style).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FontId(pub(crate) u16);

impl FontId {
    /// The embedded fallback face (Noto Sans Regular).
    pub const FALLBACK: FontId = FontId(0);
}

/// Token font roles (tokens `type.roles`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontRole {
    /// Hero gear, speed, primary metrics (motorsport default: Saira Condensed).
    Display,
    /// Labels, units, micro-labels (Titillium Web).
    Text,
    /// Floating light numerals (Saira light).
    Light,
    /// Analog dial numerals (Barlow Semi Condensed).
    Dial,
    /// Wordmarks, the custom name (Michroma).
    Wide,
    /// Sci-Fi labels (Chakra Petch).
    Tech,
    /// Fluid / generative numerals (Exo 2).
    Fluid,
    /// HUD numerics (B612 Mono).
    Aviation,
    /// Race Dash gear and values.
    Race,
}

impl FontRole {
    /// All roles.
    pub const ALL: [FontRole; 9] = [
        FontRole::Display,
        FontRole::Text,
        FontRole::Light,
        FontRole::Dial,
        FontRole::Wide,
        FontRole::Tech,
        FontRole::Fluid,
        FontRole::Aviation,
        FontRole::Race,
    ];

    fn index(self) -> usize {
        self as usize
    }

    /// The role for a tokens key (`display`, `text`, ...).
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "display" => FontRole::Display,
            "text" => FontRole::Text,
            "light" => FontRole::Light,
            "dial" => FontRole::Dial,
            "wide" => FontRole::Wide,
            "tech" => FontRole::Tech,
            "fluid" => FontRole::Fluid,
            "aviation" => FontRole::Aviation,
            "race" => FontRole::Race,
            _ => return None,
        })
    }
}

/// Horizontal alignment of a text run relative to its anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    /// Anchor at the left edge.
    Left,
    /// Anchor at the centre.
    #[default]
    Center,
    /// Anchor at the right edge.
    Right,
}

/// Vertical alignment of a text run relative to its anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VAlign {
    /// Anchor on the baseline.
    Baseline,
    /// Anchor at the middle of the cap height (centres numerals optically).
    #[default]
    CapMiddle,
    /// Anchor at the top of the capitals.
    CapTop,
}

/// Digit widths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Figures {
    /// The font's own advances (with kerning).
    #[default]
    Proportional,
    /// Fixed 0.60 em cells for `0-9`, so values never shift as they change.
    Tabular,
    /// For [`crate::Painter::number`]: the digits stand by their ink with the same air between
    /// them, so 118 stays one figure in every font, and the last one is centred in a cell of the
    /// widest digit, so counting moves nothing. In any other run it is the same as
    /// [`Figures::Proportional`].
    Set,
}

/// How to set a run of text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    /// The face.
    pub font: FontId,
    /// Cap height in local units (tokens scale: gearHero 200, speedHero 112, microLabel 16 ...).
    pub cap: f32,
    /// Fill.
    pub paint: Paint,
    /// Horizontal alignment.
    pub align: Align,
    /// Vertical alignment.
    pub valign: VAlign,
    /// Extra spacing between letters, in em (tokens: micro-labels +0.16).
    pub tracking: f32,
    /// Digit widths.
    pub figures: Figures,
    /// Synthetic weight offset, -1 (thinner) to 1 (bolder). Prefer a real weight face.
    pub weight: f32,
    /// Synthetic slant (horizontal shear about the middle of the capitals), 0 = upright, about
    /// 0.2 = italic.
    pub slant: f32,
    /// Letters and spacing this much wider or narrower than the face draws them, 1 = as drawn. A
    /// real width of the family is better: this is for a machine's own letters, of which the pack
    /// has one width only.
    pub stretch: f32,
}

impl TextStyle {
    /// Centred white text of cap height `cap` in `font`.
    #[must_use]
    pub fn new(font: FontId, cap: f32) -> Self {
        Self {
            font,
            cap,
            paint: Paint::Solid(Color::WHITE),
            align: Align::Center,
            valign: VAlign::CapMiddle,
            tracking: 0.0,
            figures: Figures::Proportional,
            weight: 0.0,
            slant: 0.0,
            stretch: 1.0,
        }
    }

    /// [`TextStyle::stretch`] as a safe factor: 0.5 to 2, 1 for anything that is not a number.
    pub(crate) fn across(&self) -> f32 {
        finite_or(self.stretch, 1.0).clamp(0.5, 2.0)
    }

    /// With a paint.
    #[must_use]
    pub fn paint(mut self, paint: impl Into<Paint>) -> Self {
        self.paint = paint.into();
        self
    }

    /// With an alignment.
    #[must_use]
    pub fn align(mut self, align: Align, valign: VAlign) -> Self {
        self.align = align;
        self.valign = valign;
        self
    }

    /// With tabular figures.
    #[must_use]
    pub fn tabular(mut self) -> Self {
        self.figures = Figures::Tabular;
        self
    }

    /// With digits that stand by their ink, the last one in a fixed cell ([`Figures::Set`]).
    #[must_use]
    pub fn set_figures(mut self) -> Self {
        self.figures = Figures::Set;
        self
    }

    /// With tracking in em.
    #[must_use]
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }

    /// With letters `width` times as wide ([`TextStyle::stretch`]).
    #[must_use]
    pub fn stretched(mut self, width: f32) -> Self {
        self.stretch = width;
        self
    }
}

/// The measured size of a run, in local units.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TextMetrics {
    /// Advance width including tracking.
    pub width: f32,
    /// Cap height.
    pub cap: f32,
    /// Em size.
    pub em: f32,
}

/// What a font is, for lookup.
#[derive(Debug, Clone, PartialEq)]
pub struct FontDesc {
    /// Family name, e.g. "Saira Condensed".
    pub family: String,
    /// CSS weight, 100..=900.
    pub weight: u16,
    /// Italic face.
    pub italic: bool,
}

/// Errors loading fonts.
#[derive(Debug, thiserror::Error)]
pub enum FontError {
    /// The bytes are not a font ttf-parser can read.
    #[error("not a readable font: {0}")]
    Parse(String),
    /// Too many faces are loaded.
    #[error("too many font faces (limit {0})")]
    TooMany(usize),
    /// Reading a font file failed.
    #[error("reading {path}: {source}")]
    Io {
        /// The file.
        path: String,
        /// The cause.
        source: std::io::Error,
    },
}

#[derive(Debug, Clone, Copy)]
struct Glyph {
    /// Texel rectangle in the atlas `[x0, y0, x1, y1]`.
    texels: [u32; 4],
    /// Plane rectangle relative to the pen, in em, y down: `[left, top, right, bottom]`.
    plane: [f32; 4],
    /// Advance in em.
    advance: f32,
    /// Glyph id (for kerning).
    gid: u16,
    /// Whether the glyph has an outline (space has none).
    visible: bool,
}

impl Glyph {
    /// Stands for a letter that no face has, or that found no room in the atlas, so that it is not
    /// tried again every frame.
    const BLANK: Self = Self {
        texels: [0; 4],
        plane: [0.0; 4],
        advance: 0.5,
        gid: 0,
        visible: false,
    };

    fn is_blank(&self) -> bool {
        !self.visible && self.gid == 0
    }
}

#[derive(Debug)]
struct Face {
    desc: FontDesc,
    /// Shared with the threads that rasterise its glyphs.
    data: Arc<Cow<'static, [u8]>>,
    index: u32,
    /// `wght` value for variable fonts.
    wght: Option<f32>,
    units_per_em: f32,
    /// Cap height / em, clamped to 0.60..=0.78 (tokens: user-font rule).
    cap_ratio: f32,
    /// Advance of the widest digit `0-9`, in em (0 when the face has no digits).
    digit_em: f32,
    /// Where the ink of each digit begins on its advance and how wide it is, in em.
    digit_ink: [(f32, f32); 10],
    glyphs: HashMap<char, Glyph>,
    kerning: HashMap<(u16, u16), f32>,
    /// Whether [`PRELOAD`] has been rasterised (folder loads defer it until the face is used).
    preloaded: bool,
    /// Letters the background found the face does not have: the embedded face stands in for them.
    lacks: HashSet<char>,
    /// A glyph of it found no room in the atlas.
    short: bool,
    /// The frame ([`Fonts::next_frame`]) it was last drawn or asked for as a whole in; 0 is never.
    drawn: Cell<u32>,
}

/// One glyph quad, ready for the painter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GlyphQuad {
    /// Quad in local units.
    pub quad: Rect,
    /// Normalised atlas UV `[u0, v0, u1, v1]`.
    pub uv: [f32; 4],
    /// Local units per atlas texel.
    pub local_per_texel: f32,
    /// Distance range in atlas texels.
    pub px_range: f32,
}

/// A prepared text run: font chosen, width measured.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Run {
    face: u16,
    em: f32,
    width: f32,
    cap: f32,
    align: Align,
    valign: VAlign,
}

impl Run {
    /// The pen origin (left end of the baseline) for an anchor at `pos`.
    pub fn origin(&self, pos: Vec2) -> Vec2 {
        let x = match self.align {
            Align::Left => pos.x,
            Align::Center => pos.x - self.width * 0.5,
            Align::Right => pos.x - self.width,
        };
        let y = match self.valign {
            VAlign::Baseline => pos.y,
            VAlign::CapMiddle => pos.y + self.cap * 0.5,
            VAlign::CapTop => pos.y + self.cap,
        };
        vec2(x, y)
    }

    /// Cap box of the run whose pen origin is `origin`.
    pub fn bounds(&self, origin: Vec2) -> Rect {
        Rect::from_points(
            vec2(origin.x, origin.y - self.cap),
            vec2(origin.x + self.width, origin.y),
        )
    }

    /// Index of the primary face.
    pub fn font_index(&self) -> u16 {
        self.face
    }
}

/// A rectangle of atlas texels that changed and must be uploaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DirtyRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// The MTSDF atlas: RGBA8, rows of `ATLAS_WIDTH` texels.
#[derive(Debug)]
pub(crate) struct Atlas {
    pub pixels: Vec<u8>,
    pub height: u32,
    shelf_x: u32,
    shelf_y: u32,
    shelf_h: u32,
    pub dirty: Vec<DirtyRect>,
    /// Bumped when the atlas grows (the GPU texture must be recreated).
    pub generation: u32,
    /// A glyph found no room at [`ATLAS_MAX_HEIGHT`].
    full: bool,
}

impl Atlas {
    /// An empty one that is `height` rows high.
    fn new(height: u32) -> Self {
        Self {
            pixels: vec![0; (ATLAS_WIDTH * height * 4) as usize],
            height,
            shelf_x: 0,
            shelf_y: 0,
            shelf_h: 0,
            dirty: Vec::with_capacity(256),
            generation: 0,
            full: false,
        }
    }

    /// Makes it `height` rows high, unless it is higher already.
    fn grow_to(&mut self, height: u32) {
        if self.height < height {
            self.height = height;
            self.pixels.resize((ATLAS_WIDTH * height * 4) as usize, 0);
            self.generation = self.generation.wrapping_add(1);
        }
    }

    /// Reserves a `w x h` cell (1 texel of padding), growing the atlas when needed.
    fn allocate(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        let (pw, ph) = (w + 1, h + 1);
        if pw > ATLAS_WIDTH {
            return None;
        }
        if self.shelf_x + pw > ATLAS_WIDTH {
            self.shelf_y += self.shelf_h;
            self.shelf_x = 0;
            self.shelf_h = 0;
        }
        while self.shelf_y + ph > self.height {
            if self.height >= ATLAS_MAX_HEIGHT {
                self.full = true;
                return None;
            }
            self.grow_to(self.height * 2);
        }
        let at = (self.shelf_x, self.shelf_y);
        self.shelf_x += pw;
        self.shelf_h = self.shelf_h.max(ph);
        Some(at)
    }

    /// The rows from the top that hold a glyph.
    pub(crate) fn rows_in_use(&self) -> u32 {
        (self.shelf_y + self.shelf_h).min(self.height)
    }

    fn blit(&mut self, x: u32, y: u32, w: u32, h: u32, rgba: &[u8]) {
        for row in 0..h {
            let src = (row * w * 4) as usize;
            let dst = (((y + row) * ATLAS_WIDTH + x) * 4) as usize;
            if let (Some(s), Some(d)) = (
                rgba.get(src..src + (w * 4) as usize),
                self.pixels.get_mut(dst..dst + (w * 4) as usize),
            ) {
                d.copy_from_slice(s);
            }
        }
        self.dirty.push(DirtyRect { x, y, w, h });
    }

    /// Copies the glyph at `texels` of the atlas `from` into this one; returns where it is now.
    fn take(&mut self, from: &Self, texels: [u32; 4]) -> Option<[u32; 4]> {
        let [x0, y0, x1, y1] = texels;
        let (w, h) = (x1 - x0, y1 - y0);
        let (x, y) = self.allocate(w, h)?;
        for row in 0..h {
            let at = |x: u32, y: u32| (((y + row) * ATLAS_WIDTH + x) * 4) as usize;
            let (src, dst, len) = (at(x0, y0), at(x, y), (w * 4) as usize);
            if let (Some(s), Some(d)) = (from.pixels.get(src..src + len), self.pixels.get_mut(dst..dst + len)) {
                d.copy_from_slice(s);
            }
        }
        self.dirty.push(DirtyRect { x, y, w, h });
        Some([x, y, x + w, y + h])
    }
}

/// Most threads that rasterise glyphs ([`Fonts::rasterise_in_background`]): the game needs the
/// other processors.
const GLYPH_THREADS: usize = 6;
/// Glyphs in one job for them. A glyph takes 6 to 20 ms, so what a dash waits for is soon in.
const GLYPHS_PER_JOB: usize = 4;

/// Stands for the letter spacing of a face among the letters that are on their way.
const SPACING: char = '\0';

/// Some glyphs of a face for a thread to rasterise, or its letter spacing ([`SPACING`]) to measure.
#[derive(Debug)]
struct GlyphJob {
    face: u16,
    data: Arc<Cow<'static, [u8]>>,
    index: u32,
    wght: Option<f32>,
    units_per_em: f32,
    chars: Vec<char>,
}

/// A [`GlyphJob`] as it comes back: the face has none of the `chars` that are not in `made`.
#[derive(Debug)]
struct GlyphsMade {
    face: u16,
    chars: Vec<char>,
    made: Vec<Rendered>,
    spacing: Option<Kerning>,
}

fn make_glyphs(job: GlyphJob) -> GlyphsMade {
    let work = || match job.chars[..] {
        [SPACING] => (Vec::new(), Some(measure_kerning(&job.data, job.index, job.wght))),
        _ => {
            let made = render_chunk(&job.data, job.index, job.wght, job.units_per_em, &job.chars);
            (made, None)
        }
    };
    // Whoever asked is waiting for an answer: a rasteriser that gives up in a panic is one too.
    let (made, spacing) = std::panic::catch_unwind(work).unwrap_or_default();
    GlyphsMade {
        face: job.face,
        chars: job.chars,
        made,
        spacing,
    }
}

/// The glyphs that are rasterised beside the frames ([`Fonts::rasterise_in_background`]).
#[derive(Debug)]
struct Background {
    workers: Workers<GlyphJob, GlyphsMade>,
    /// Asked for and not in yet, so that no glyph is asked for twice.
    coming: HashSet<(u16, char)>,
    /// See [`Fonts::take_asked`].
    asked: HashSet<(u16, char)>,
}

impl Background {
    /// Asks for `chars` of `face`, the face with number `id`, before everything else: also for
    /// those that are on their way and lie beneath what was asked for since.
    fn ask(&mut self, id: u16, face: &Face, chars: &[char]) {
        if chars.iter().any(|&ch| self.coming.contains(&(id, ch))) {
            self.workers
                .raise(|job| job.face == id && job.chars.iter().any(|ch| chars.contains(ch)));
        }
        for job in self.jobs(id, face, chars) {
            self.workers.ask(job);
        }
    }

    /// Asks for `chars` of `face` after everything else.
    fn ask_last(&mut self, id: u16, face: &Face, chars: &[char]) {
        for job in self.jobs(id, face, chars) {
            self.workers.ask_last(job);
        }
    }

    /// The jobs for those of `chars` that are not on their way yet: now they are.
    fn jobs(&mut self, id: u16, face: &Face, chars: &[char]) -> Vec<GlyphJob> {
        let new = |ch: &char| !face.lacks.contains(ch) && self.coming.insert((id, *ch));
        let chars: Vec<char> = chars.iter().copied().filter(new).collect();
        let job = |part: &[char]| GlyphJob {
            face: id,
            data: Arc::clone(&face.data),
            index: face.index,
            wght: face.wght,
            units_per_em: face.units_per_em,
            chars: part.to_vec(),
        };
        chars.chunks(GLYPHS_PER_JOB).map(job).collect()
    }

    /// Notes those of `chars` that are on their way as asked for ([`Fonts::take_asked`]).
    fn note(&mut self, id: u16, chars: &[char]) {
        let glyphs = chars.iter().map(|&ch| (id, ch));
        self.asked.extend(glyphs.filter(|glyph| self.coming.contains(glyph)));
    }
}

/// The figures or the alphabet `ch` belongs to: what a dash that shows one of them shows next. And
/// the space: it draws nothing, but a line without it is set too wide.
fn kin(ch: char) -> &'static str {
    match ch {
        '0'..='9' => " 0123456789.,:+-",
        'A'..='Z' => " ABCDEFGHIJKLMNOPQRSTUVWXYZ",
        'a'..='z' => " abcdefghijklmnopqrstuvwxyz",
        _ => " ",
    }
}

/// Every loaded face, the role table and the shared glyph atlas.
#[derive(Debug)]
pub struct Fonts {
    faces: Vec<Face>,
    roles: [FontId; 9],
    pub(crate) atlas: Atlas,
    background: Option<Background>,
    /// Counts the frames, for [`Face::drawn`]; the first is 1.
    frame: u32,
    /// See [`Fonts::times_dropped`].
    dropped: u32,
}

/// Most faces that can be loaded (the font pack is about 180 with its variable instances, plus
/// the fallback and user fonts).
pub const MAX_FACES: usize = 256;

/// The `wght` instances loaded from a variable font of the pack whose family lists no
/// `instances`: the weights the token roles and the user font choice ask for.
const PACK_WEIGHTS: [u16; 4] = [300, 400, 500, 600];

/// `fonts.json` of the font pack (asset-forge): only the fields the loader needs.
#[derive(Debug, serde::Deserialize)]
struct PackManifest {
    families: Vec<PackFamily>,
}

#[derive(Debug, serde::Deserialize)]
struct PackFamily {
    /// The family name every face of it gets ("Saira Condensed").
    family: String,
    /// The family folder, relative to `assets/` (`fonts/saira-condensed`).
    dir: String,
    files: Vec<PackFile>,
    /// The `wght` instances to load from its variable file (the category type sets ship 700 and
    /// 800 for hero numerals); empty or missing: [`PACK_WEIGHTS`].
    #[serde(default)]
    instances: Vec<u16>,
}

#[derive(Debug, serde::Deserialize)]
struct PackFile {
    file: String,
    #[serde(default)]
    variable: bool,
    #[serde(default)]
    axes: Vec<PackAxis>,
}

#[derive(Debug, serde::Deserialize)]
struct PackAxis {
    tag: String,
    min: f32,
    max: f32,
}

fn is_font_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("ttf") || e.eq_ignore_ascii_case("otf"))
}

/// One face to load from a font folder: the file, the `wght` instance of a variable font and the
/// family name when a manifest gives it.
type FaceSource = (std::path::PathBuf, Option<u16>, Option<String>);

/// Kerning of a face: glyph pair -> adjustment in em.
type Kerning = HashMap<(u16, u16), f32>;

/// The kerning of each source (its bytes and requested `wght` instance), measured on up to 8
/// worker threads. `None` for a source whose worker failed (or on wasm32, which has no threads):
/// [`Fonts::add_face`] then measures it itself, so the faces come out the same either way.
fn kerning_in_parallel<P, F>(sources: &[(P, Option<u16>, F, Vec<u8>)]) -> Vec<Option<Kerning>>
where
    P: Sync,
    F: Sync,
{
    let mut out: Vec<Option<Kerning>> = (0..sources.len()).map(|_| None).collect();
    if cfg!(target_arch = "wasm32") || sources.len() < 2 {
        return out;
    }
    let workers = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .clamp(1, 8)
        .min(sources.len());
    let measure = |(_, weight, _, bytes): &(P, Option<u16>, F, Vec<u8>)| {
        let variable = ttf_parser::Face::parse(bytes, 0).is_ok_and(|f| f.is_variable());
        let wght = if variable { weight.map(f32::from) } else { None };
        measure_kerning(bytes, 0, wght)
    };
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                let measure = &measure;
                scope.spawn(move || {
                    sources
                        .iter()
                        .enumerate()
                        .skip(w)
                        .step_by(workers)
                        .map(|(i, s)| (i, measure(s)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for handle in handles {
            match handle.join() {
                Ok(done) => {
                    for (i, kerning) in done {
                        if let Some(slot) = out.get_mut(i) {
                            *slot = Some(kerning);
                        }
                    }
                }
                Err(_) => tracing::warn!("a font kerning worker failed; measuring its faces on this thread"),
            }
        }
    });
    out
}

/// The faces of a pack manifest, in manifest order. Only the last component of each manifest
/// path is used, so a manifest cannot point outside `dir`.
fn manifest_faces(dir: &Path, manifest: &PackManifest) -> Vec<FaceSource> {
    let mut out = Vec::new();
    for family in &manifest.families {
        let Some(folder) = Path::new(&family.dir).file_name() else {
            continue;
        };
        for file in &family.files {
            let Some(name) = Path::new(&file.file).file_name() else {
                continue;
            };
            let path = dir.join(folder).join(name);
            match file.axes.iter().find(|a| a.tag == "wght").filter(|_| file.variable) {
                Some(axis) => {
                    let wanted: &[u16] = if family.instances.is_empty() {
                        &PACK_WEIGHTS
                    } else {
                        &family.instances
                    };
                    let mut weights: Vec<u16> = wanted
                        .iter()
                        .map(|&w| f32::from(w).clamp(axis.min.min(axis.max), axis.max.max(axis.min)) as u16)
                        .collect();
                    weights.sort_unstable();
                    weights.dedup();
                    for w in weights {
                        out.push((path.clone(), Some(w), Some(family.family.clone())));
                    }
                }
                None => out.push((path, None, Some(family.family.clone()))),
            }
        }
    }
    out
}

impl Fonts {
    /// The embedded Noto Sans fallback, assigned to every role.
    ///
    /// # Errors
    /// [`FontError::Parse`] if the embedded font cannot be read (a build defect).
    pub fn new() -> Result<Self, FontError> {
        let mut fonts = Self {
            faces: Vec::new(),
            roles: [FontId::FALLBACK; 9],
            atlas: Atlas::new(ATLAS_FIRST_HEIGHT),
            background: None,
            frame: 1,
            dropped: 0,
        };
        fonts.add_face(
            Cow::Borrowed(NOTO_SANS),
            0,
            None,
            FontDesc {
                family: "Noto Sans".into(),
                weight: 400,
                italic: false,
            },
            true,
            None,
        )?;
        Ok(fonts)
    }

    /// Loads a font from bytes. For a variable font with a `wght` axis, pass `weight` to pick an
    /// instance (load it several times for several weights). With a background
    /// ([`Fonts::rasterise_in_background`]) its letter spacing comes in as its glyphs do.
    ///
    /// # Errors
    /// [`FontError`] when the bytes are not a font or too many faces are loaded.
    pub fn load(&mut self, bytes: Vec<u8>, weight: Option<u16>) -> Result<FontId, FontError> {
        self.load_with(bytes, weight, true, None, None)
    }

    /// [`Fonts::load`], with the glyph preload now (`preload`) or deferred until the face is
    /// first used (a role, [`Fonts::ensure_preloaded`], or its first drawn text).
    ///
    /// `family` names the family when the caller knows it (the pack manifest). Otherwise the
    /// name table decides: the typographic family (name ID 16), which is the same for every
    /// weight, before the legacy family (name ID 1), which carries the weight for all but the
    /// regular and bold files ("Saira Condensed Thin").
    fn load_with(
        &mut self,
        bytes: Vec<u8>,
        weight: Option<u16>,
        preload: bool,
        family: Option<&str>,
        kerning: Option<Kerning>,
    ) -> Result<FontId, FontError> {
        let face = ttf_parser::Face::parse(&bytes, 0).map_err(|e| FontError::Parse(e.to_string()))?;
        let named = |id: u16| {
            face.names()
                .into_iter()
                .filter(|n| n.name_id == id)
                .find_map(|n| n.to_string())
        };
        let family = family
            .map(str::to_owned)
            .or_else(|| named(ttf_parser::name_id::TYPOGRAPHIC_FAMILY))
            .or_else(|| named(ttf_parser::name_id::FAMILY))
            .unwrap_or_else(|| "Unknown".into());
        let italic = face.is_italic();
        let natural = face.weight().to_number();
        let wght = if face.is_variable() {
            weight.map(f32::from)
        } else {
            None
        };

        self.add_face(
            Cow::Owned(bytes),
            0,
            wght,
            FontDesc {
                family,
                weight: weight.filter(|_| wght.is_some()).unwrap_or(natural),
                italic,
            },
            preload,
            kerning,
        )
    }

    /// Loads the fonts in `dir`: the font pack (`assets/fonts/`, one folder per family, listed
    /// by its `fonts.json`) or a user `fonts/` folder beside the exe.
    ///
    /// - With a `fonts.json`, every listed file is loaded; a variable font gets one face per
    ///   weight in 300/400/500/600 that its `wght` axis covers.
    /// - Without one, every `.ttf` / `.otf` in `dir` and in its direct subfolders is loaded.
    ///
    /// The glyph preload of these faces is deferred until a face is used (dozens of faces would
    /// otherwise each rasterise their preload set at start-up). Unreadable files are skipped
    /// with a warning. Returns the faces loaded.
    ///
    /// # Errors
    /// [`FontError::Io`] when `dir` itself cannot be listed.
    pub fn load_dir(&mut self, dir: &Path) -> Result<Vec<FontId>, FontError> {
        let entries = std::fs::read_dir(dir).map_err(|source| FontError::Io {
            path: dir.display().to_string(),
            source,
        })?;
        let manifest = std::fs::read(dir.join("fonts.json")).ok().and_then(|bytes| {
            serde_json::from_slice::<PackManifest>(&bytes)
                .map_err(|err| tracing::warn!(dir = %dir.display(), error = %err, "fonts.json not readable; scanning"))
                .ok()
        });
        let faces = match manifest {
            Some(manifest) => manifest_faces(dir, &manifest),
            None => {
                let mut paths = Vec::new();
                for path in entries.filter_map(Result::ok).map(|e| e.path()) {
                    if path.is_dir() {
                        match std::fs::read_dir(&path) {
                            Ok(sub) => {
                                paths.extend(sub.filter_map(Result::ok).map(|e| e.path()).filter(|p| is_font_file(p)));
                            }
                            Err(err) => {
                                tracing::warn!(path = %path.display(), error = %err, "skipping font folder");
                            }
                        }
                    } else if is_font_file(&path) {
                        paths.push(path);
                    }
                }
                paths.sort();
                paths.into_iter().map(|p| (p, None, None)).collect()
            }
        };
        let mut sources = Vec::with_capacity(faces.len());
        for (path, weight, family) in faces {
            match std::fs::read(&path) {
                Ok(bytes) => sources.push((path, weight, family, bytes)),
                Err(err) => tracing::warn!(path = %path.display(), error = %err, "skipping font"),
            }
        }
        // Kerning is the slow part of a load (a two-letter shape per pair): measure every face's
        // on worker threads first, then add the faces in order, so the result is the same.
        let mut kernings = kerning_in_parallel(&sources).into_iter();
        let mut loaded = Vec::new();
        for (path, weight, family, bytes) in sources {
            let kerning = kernings.next().flatten();
            match self.load_with(bytes, weight, false, family.as_deref(), kerning) {
                Ok(id) => loaded.push(id),
                Err(err) => tracing::warn!(path = %path.display(), error = %err, "skipping font"),
            }
        }
        Ok(loaded)
    }

    /// Rasterises the preload set of `font` if that has not happened yet. Roles do this when
    /// they are assigned; call it for a face picked by [`Fonts::find`] (a user font choice) so
    /// its first frame has every digit and letter.
    ///
    /// Returns whether the set is there, which is always so without a background. With one
    /// ([`Fonts::rasterise_in_background`]) this only asks for what is missing: call it again.
    pub fn ensure_preloaded(&mut self, font: FontId) -> bool {
        let id = usize::from(font.0);
        if let Some(face) = self.faces.get(id) {
            face.drawn.set(self.frame);
        }
        if self.faces.get(id).is_some_and(|f| !f.preloaded) {
            self.generate(font.0, PRELOAD.chars());
            let background = self.background.is_some();
            if let Some(face) = self.faces.get_mut(id) {
                let known = |ch: char| face.glyphs.contains_key(&ch) || face.lacks.contains(&ch);
                face.preloaded = !background || (!face.short && PRELOAD.chars().all(known));
            }
        }
        self.faces.get(id).is_none_or(|f| f.preloaded)
    }

    /// From now on threads rasterise the glyphs, 6 to 20 ms each, and asking for one returns at
    /// once: it is there after an [`Fonts::arrive`]. Where no thread can start (`wasm32`), they are
    /// rasterised as before.
    pub fn rasterise_in_background(&mut self) {
        if self.background.is_none() {
            let threads = std::thread::available_parallelism().map_or(1, |n| n.get() / 2);
            let workers = Workers::start("fh6-glyphs", threads.clamp(1, GLYPH_THREADS), make_glyphs);
            self.background = workers.map(|workers| Background {
                workers,
                coming: HashSet::new(),
                asked: HashSet::new(),
            });
            if self.background.is_some() {
                self.atlas.grow_to(ATLAS_MAX_HEIGHT);
            }
        }
    }

    /// An atlas with nothing in it. With a background it has its full height at once: to grow
    /// means a new texture, and a copy of all there is, in the middle of a frame.
    fn empty_atlas(&self) -> Atlas {
        Atlas::new(if self.background.is_some() {
            ATLAS_MAX_HEIGHT
        } else {
            ATLAS_FIRST_HEIGHT
        })
    }

    /// Whether threads rasterise the glyphs ([`Fonts::rasterise_in_background`]).
    pub(crate) fn has_background(&self) -> bool {
        self.background.is_some()
    }

    /// The glyphs a frame showed or [`Fonts::preload_text`] named since the last call that are
    /// still on their way, and those that come with them ([`kin`]): what whoever asked waits for.
    pub(crate) fn take_asked(&mut self) -> HashSet<(u16, char)> {
        self.background
            .as_mut()
            .map_or_else(HashSet::new, |background| std::mem::take(&mut background.asked))
    }

    /// Whether this glyph of a face is still on its way.
    pub(crate) fn is_coming(&self, glyph: (u16, char)) -> bool {
        self.background.as_ref().is_some_and(|b| b.coming.contains(&glyph))
    }

    /// Whether a glyph that was asked for is still on its way.
    #[must_use]
    pub fn is_rasterising(&self) -> bool {
        self.background.as_ref().is_some_and(|b| !b.coming.is_empty())
    }

    /// Puts the glyphs the threads have made in the atlas. Never waits for one. Never call it
    /// between recording a frame and rendering it: the recorded text would sample another atlas.
    ///
    /// Returns whether any came in.
    pub fn arrive(&mut self) -> bool {
        let mut any = false;
        while let Some(batch) = self.background.as_ref().and_then(|b| b.workers.try_next()) {
            any = true;
            let GlyphsMade {
                face,
                chars,
                made,
                spacing,
            } = batch;
            self.place(face, &made);
            if let Some((f, spacing)) = self.faces.get_mut(usize::from(face)).zip(spacing) {
                f.kerning = spacing;
            }
            for ch in chars {
                if let Some(background) = self.background.as_mut() {
                    background.coming.remove(&(face, ch));
                }
                let Some(f) = self.faces.get_mut(usize::from(face)) else {
                    continue;
                };
                if face != 0 && !made.iter().any(|r| r.ch == ch) {
                    f.lacks.insert(ch);
                } else {
                    f.glyphs.entry(ch).or_insert(Glyph::BLANK);
                }
            }
        }
        any
    }

    /// Asks the background for glyphs that are missing, and beneath them for the rest of the
    /// figures or the alphabet they belong to ([`kin`]). The rest of [`PRELOAD`] follows after
    /// everything else: the gear that is a figure now is an N or an R later.
    fn ask_for(&mut self, missing: &[(u16, char)]) {
        let Some(background) = self.background.as_mut() else {
            return;
        };
        let mut wanted: BTreeMap<u16, BTreeSet<char>> = BTreeMap::new();
        for &(face, ch) in missing {
            let lacks = self.faces.get(usize::from(face)).is_some_and(|f| f.lacks.contains(&ch));
            wanted.entry(if lacks { 0 } else { face }).or_default().insert(ch);
        }
        let absent = |face: &Face, chars: &mut dyn Iterator<Item = char>| -> Vec<char> {
            chars.filter(|ch| !face.glyphs.contains_key(ch)).collect()
        };
        // What is asked for last is made first.
        for (&id, chars) in &wanted {
            let Some(face) = self.faces.get(usize::from(id)) else {
                continue;
            };
            let with_them: BTreeSet<char> = chars.iter().flat_map(|&ch| kin(ch).chars()).collect();
            let with_them = absent(face, &mut with_them.difference(chars).copied());
            background.ask(id, face, &with_them);
            background.note(id, &with_them);
            if !face.preloaded {
                background.ask_last(id, face, &absent(face, &mut PRELOAD.chars()));
            }
        }
        for (&id, chars) in &wanted {
            let Some(face) = self.faces.get(usize::from(id)) else {
                continue;
            };
            let chars = absent(face, &mut chars.iter().copied());
            background.ask(id, face, &chars);
            background.note(id, &chars);
        }
    }

    /// A frame begins: the faces its text uses are the ones [`Fonts::make_room`] keeps.
    pub(crate) fn next_frame(&mut self) {
        self.frame = self.frame.wrapping_add(1).max(1);
    }

    /// Makes room in a full atlas: starts a new one and moves the glyphs of the faces drawn last
    /// into it, until half of its greatest height is taken. Their texels are copied, so no letter
    /// that is being shown is rasterised again or missing for a frame. The other faces start again
    /// when they are drawn.
    ///
    /// Never call it between recording a frame and rendering it.
    pub(crate) fn make_room(&mut self) {
        self.dropped = self.dropped.wrapping_add(1);
        let mut order: Vec<usize> = (0..self.faces.len()).collect();
        // The embedded face first: it stands in for the letters the others lack.
        order.sort_by_key(|&i| (i != 0, std::cmp::Reverse(self.faces[i].drawn.get())));
        let empty = self.empty_atlas();
        let full = std::mem::replace(&mut self.atlas, empty);
        // A new generation makes the renderer start a new texture and upload all of it.
        self.atlas.generation = full.generation.wrapping_add(1);
        for i in order {
            let Some(face) = self.faces.get_mut(i) else { continue };
            let mut glyphs: Vec<(char, Glyph)> = face.glyphs.drain().collect();
            if i != 0 && (face.drawn.get() == 0 || self.atlas.shelf_y >= ATLAS_MAX_HEIGHT / 2) {
                face.preloaded = false;
                face.short = false;
                continue;
            }
            // A letter that found no room is asked for again.
            glyphs.retain(|(_, g)| !g.is_blank());
            face.preloaded &= !face.short;
            face.short = false;
            glyphs.sort_unstable_by_key(|&(ch, g)| (g.texels[1], g.texels[0], ch));
            for (ch, mut glyph) in glyphs {
                if glyph.visible {
                    let Some(texels) = self.atlas.take(&full, glyph.texels) else {
                        face.short = true;
                        continue;
                    };
                    glyph.texels = texels;
                }
                face.glyphs.insert(ch, glyph);
            }
        }
    }

    /// Empties the glyph atlas, so that what is drawn next depends on nothing drawn before it: every
    /// face forgets its glyphs, then the fallback and the role faces get their preload set again.
    ///
    /// The golden tests call it before each dash. Never call it between recording a frame and
    /// rendering it: the recorded text would sample the emptied atlas.
    pub fn forget_glyphs(&mut self) {
        self.dropped = self.dropped.wrapping_add(1);
        for face in &mut self.faces {
            face.glyphs.clear();
            face.preloaded = false;
            face.short = false;
        }
        // A new generation makes the renderer start a new texture and upload all of it.
        let generation = self.atlas.generation.wrapping_add(1);
        self.atlas = self.empty_atlas();
        self.atlas.generation = generation;
        for font in std::iter::once(FontId::FALLBACK).chain(self.roles) {
            self.ensure_preloaded(font);
        }
    }

    /// True once a glyph of a face in use found no room in the atlas at its greatest height. The
    /// letters of a face the driver stepped past in the Font row can come in long after, and need
    /// none.
    pub(crate) fn atlas_full(&self) -> bool {
        // The embedded face is in use as long as any other is: it stands in for what they lack.
        let in_use = |i: usize, f: &Face| i == 0 || self.frame.wrapping_sub(f.drawn.get()) <= 1;
        self.atlas.full && self.faces.iter().enumerate().any(|(i, f)| f.short && in_use(i, f))
    }

    /// How often the atlas has dropped the letters of faces that were not being drawn. A dash that
    /// was rehearsed ([`crate::Kit::rehearse`]) before the last time and not drawn since may lack
    /// some.
    #[must_use]
    pub fn times_dropped(&self) -> u32 {
        self.dropped
    }

    /// Rasterises every character of `text` for `font` now, on top of its preload set, so a face
    /// for a script outside [`PRELOAD`] (a Japanese label face) is complete on its first frame
    /// instead of one frame late. With a background it only asks for them, and the dash that is
    /// being built waits for them ([`crate::Kit::awaiting`]) and for the face's letter spacing. Call
    /// it when the cluster is built, not while drawing.
    pub fn preload_text(&mut self, font: FontId, text: &str) {
        self.ensure_preloaded(font);
        self.generate(font.0, text.chars());
        if let Some(background) = self.background.as_mut() {
            let named: Vec<char> = text.chars().chain([SPACING]).collect();
            background.note(font.0, &named);
        }
    }

    fn add_face(
        &mut self,
        data: Cow<'static, [u8]>,
        index: u32,
        wght: Option<f32>,
        desc: FontDesc,
        preload: bool,
        kerning: Option<Kerning>,
    ) -> Result<FontId, FontError> {
        if self.faces.len() >= MAX_FACES {
            return Err(FontError::TooMany(MAX_FACES));
        }
        let mut face = ttf_parser::Face::parse(&data, index).map_err(|e| FontError::Parse(e.to_string()))?;
        if let Some(w) = wght {
            face.set_variation(Tag::from_bytes(b"wght"), w);
        }
        let upm = face.units_per_em().max(1) as f32;
        let cap = face
            .capital_height()
            .filter(|c| *c > 0)
            .map(f32::from)
            .or_else(|| {
                face.glyph_index('H')
                    .and_then(|g| face.glyph_bounding_box(g))
                    .map(|b| f32::from(b.y_max))
            })
            .unwrap_or(upm * 0.7);
        let cap_ratio = (cap / upm).clamp(0.60, 0.78);
        let digit_em = ('0'..='9')
            .filter_map(|c| face.glyph_index(c).and_then(|g| face.glyph_hor_advance(g)))
            .map(f32::from)
            .fold(0.0_f32, f32::max)
            / upm;
        let digit_ink = std::array::from_fn(|i| {
            let digit = char::from(b'0' + i as u8);
            face.glyph_index(digit)
                .and_then(|g| face.glyph_bounding_box(g))
                .map_or((0.0, 0.0), |b| {
                    (
                        f32::from(b.x_min) / upm,
                        f32::from(b.x_max.saturating_sub(b.x_min)) / upm,
                    )
                })
        });
        let measured_later = kerning.is_none() && self.background.is_some();
        let kerning = kerning.unwrap_or_else(|| {
            if measured_later {
                Kerning::new()
            } else {
                measure_kerning(&data, index, wght)
            }
        });

        let id = FontId(self.faces.len() as u16);
        self.faces.push(Face {
            desc,
            data: Arc::new(data),
            index,
            wght,
            units_per_em: upm,
            cap_ratio,
            digit_em,
            digit_ink,
            glyphs: HashMap::with_capacity(if preload { 160 } else { 0 }),
            kerning,
            preloaded: false,
            lacks: HashSet::new(),
            short: false,
            drawn: Cell::new(0),
        });
        if measured_later {
            self.generate(id.0, std::iter::once(SPACING));
            if let Some(background) = self.background.as_mut() {
                background.note(id.0, &[SPACING]);
            }
        }
        if preload {
            self.ensure_preloaded(id);
        }
        Ok(id)
    }

    /// The face assigned to `role`.
    #[must_use]
    pub fn role(&self, role: FontRole) -> FontId {
        self.roles[role.index()]
    }

    /// Assigns a face to a role (bind from tokens, or a user font choice) and makes sure its
    /// preload set is rasterised.
    pub fn set_role(&mut self, role: FontRole, font: FontId) {
        if usize::from(font.0) < self.faces.len() {
            self.roles[role.index()] = font;
            self.ensure_preloaded(font);
        }
    }

    /// Assigns each token role (`type.fonts`) to its family when that family is loaded, at the
    /// role's working weight. Roles whose family is missing keep their current face (the
    /// embedded Noto until the Phase 6 pack is installed). Returns how many roles were bound.
    pub fn bind_tokens(&mut self, fonts: &[crate::tokens::FontToken]) -> usize {
        let mut bound = 0;
        for token in fonts {
            let Some(role) = FontRole::from_key(&token.role) else {
                continue;
            };
            let weight = match role {
                FontRole::Display | FontRole::Race => 600,
                FontRole::Light => 300,
                FontRole::Dial | FontRole::Tech | FontRole::Fluid => 500,
                FontRole::Text | FontRole::Wide | FontRole::Aviation => 400,
            };
            if let Some(id) = self.find(&token.family, weight, false) {
                self.set_role(role, id);
                bound += 1;
            }
        }
        bound
    }

    /// The face of `family` nearest to `weight`, preferring the requested style.
    #[must_use]
    pub fn find(&self, family: &str, weight: u16, italic: bool) -> Option<FontId> {
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| f.desc.family.eq_ignore_ascii_case(family))
            .min_by_key(|(_, f)| {
                let style_penalty = if f.desc.italic == italic { 0 } else { 10_000 };
                style_penalty + i32::from(f.desc.weight).abs_diff(i32::from(weight))
            })
            .map(|(i, _)| FontId(i as u16))
    }

    /// The description of a face.
    #[must_use]
    pub fn desc(&self, font: FontId) -> Option<&FontDesc> {
        self.faces.get(usize::from(font.0)).map(|f| &f.desc)
    }

    /// The distinct family names of the loaded faces, in load order (the OSD's font list).
    #[must_use]
    pub fn families(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for f in &self.faces {
            if !out.iter().any(|n| n.eq_ignore_ascii_case(&f.desc.family)) {
                out.push(f.desc.family.clone());
            }
        }
        out
    }

    /// Number of loaded faces.
    #[must_use]
    pub fn len(&self) -> usize {
        self.faces.len()
    }

    /// True when no face is loaded (never, after [`Fonts::new`]).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }

    /// Bumped each time the glyph atlas grows. Growing renormalises every glyph's UVs, so two
    /// frames compare bit for bit only when they were recorded at the same generation.
    #[must_use]
    pub fn atlas_generation(&self) -> u32 {
        self.atlas.generation
    }

    /// Cap height / em of a face.
    #[must_use]
    pub fn cap_ratio(&self, font: FontId) -> f32 {
        self.faces.get(usize::from(font.0)).map_or(0.7, |f| f.cap_ratio)
    }

    /// The tracking (em) that makes the fixed [`TABULAR_CELL_EM`] cell fit the widest digit of
    /// `font`, plus `air` em between digits: 0 for faces whose digits fit 0.60 em, more for wide
    /// faces (Michroma, Unbounded, Syne), whose tabular digits would otherwise touch. Pass it to
    /// [`TextStyle::tracking`] on tabular runs. Faces with no digits get `air` alone.
    #[must_use]
    pub fn tabular_fit_tracking(&self, font: FontId, air: f32) -> f32 {
        let widest = self.faces.get(usize::from(font.0)).map_or(0.0, |f| f.digit_em);
        (widest - TABULAR_CELL_EM).max(0.0) + air.max(0.0)
    }

    /// The tracking (em) that brings a tabular cell down to the widest digit of `font` and
    /// [`CELL_AIR_EM`] beside it, never wider than the face's own spacing: figures that change in
    /// every place at once (rpm, power) then stand as close as those of [`Figures::Set`].
    #[must_use]
    pub fn tabular_tight(&self, font: FontId) -> f32 {
        let own = self.faces.get(usize::from(font.0)).map_or(0.0, |f| f.digit_em);
        let ink = self.widest_ink(font);
        if own > 0.0 && ink > 0.0 {
            own.min(ink + CELL_AIR_EM) - TABULAR_CELL_EM
        } else {
            0.0
        }
    }

    /// The ink width of the widest digit of `font`, in em.
    fn widest_ink(&self, font: FontId) -> f32 {
        self.faces
            .get(usize::from(font.0))
            .map_or(0.0, |f| f.digit_ink.iter().fold(0.0_f32, |w, ink| w.max(ink.1)))
    }

    /// Width of one tabular digit cell for `style`, in local units.
    #[must_use]
    pub fn tabular_cell(&self, style: &TextStyle) -> f32 {
        let em = finite_or(style.cap, 0.0).max(0.0) / self.cap_ratio(style.font);
        em * (TABULAR_CELL_EM + style.tracking) * style.across()
    }

    /// One character of a [`Figures::Set`] number: where its ink begins on its advance, and how
    /// wide the ink is, in local units (its whole advance for anything but a digit).
    pub(crate) fn set_ink(&self, one: &str, style: &TextStyle) -> (f32, f32) {
        let digit = one.bytes().next().filter(u8::is_ascii_digit);
        match (digit, self.faces.get(usize::from(style.font.0))) {
            (Some(d), Some(face)) => {
                let em = finite_or(style.cap, 0.0).max(0.0) / face.cap_ratio * style.across();
                let (left, width) = face.digit_ink[usize::from(d - b'0')];
                (left * em, width * em)
            }
            _ => (0.0, self.measure(one, style).width),
        }
    }

    /// The air between two digits under [`Figures::Set`], in local units.
    pub(crate) fn set_air(&self, style: &TextStyle) -> f32 {
        let em = finite_or(style.cap, 0.0).max(0.0) / self.cap_ratio(style.font);
        em * (SET_AIR_EM + style.tracking) * style.across()
    }

    /// The width of a whole number `value` under [`Figures::Set`]: the ink of its digits, the air
    /// between them and a full cell for the last one. A minus is not counted.
    #[must_use]
    pub fn set_width(&self, value: i64, style: &TextStyle) -> f32 {
        const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
        let air = self.set_air(style);
        let mut width = self.set_field(1, style);
        let mut rest = value.unsigned_abs() / 10;
        while rest > 0 {
            width += self.set_ink(DIGITS[(rest % 10) as usize], style).1 + air;
            rest /= 10;
        }
        width
    }

    /// The width a centred number is laid out for under [`Figures::Set`]: one for all values with
    /// as many digits, and a narrower one while the first of them is a 1. Its digits, and a unit
    /// set against its right edge, so hold still while the value counts: they step at 10, 20, 100
    /// and 200, not at every ten.
    #[must_use]
    pub fn set_room(&self, value: i64, style: &TextStyle) -> f32 {
        let typical = match value.unsigned_abs() {
            0..=9 => 0,
            10..=19 => 10,
            20..=99 => 40,
            100..=199 => 100,
            200..=999 => 400,
            1000..=1999 => 1000,
            _ => 4000,
        };
        self.set_width(typical, style)
    }

    /// The room any number of `cells` digits needs under [`Figures::Set`].
    #[must_use]
    pub fn set_field(&self, cells: u8, style: &TextStyle) -> f32 {
        let em = finite_or(style.cap, 0.0).max(0.0) / self.cap_ratio(style.font) * style.across();
        let cell = em * self.widest_ink(style.font);
        cell + f32::from(cells.max(1) - 1) * (cell + self.set_air(style))
    }

    /// Measures `text` in `style`.
    #[must_use]
    pub fn measure(&self, text: &str, style: &TextStyle) -> TextMetrics {
        self.prepare_run(text, style)
            .map_or_else(TextMetrics::default, |r| TextMetrics {
                width: r.width,
                cap: r.cap,
                em: r.em,
            })
    }

    fn face_for(&self, font: FontId) -> u16 {
        if usize::from(font.0) < self.faces.len() {
            font.0
        } else {
            0
        }
    }

    /// The glyph for `ch` in `face`, falling back to the embedded face.
    fn glyph(&self, face: u16, ch: char) -> Option<(u16, &Glyph)> {
        let f = self.faces.get(usize::from(face))?;
        if let Some(g) = f.glyphs.get(&ch) {
            return Some((face, g));
        }
        // Fall back to the embedded face only once this face's preload set exists, or it is known
        // to lack the letter: a deferred face must report its glyphs missing so they get
        // generated, not borrow the fallback's.
        if face != 0 && (f.preloaded || f.lacks.contains(&ch)) {
            if let Some(g) = self.faces.first().and_then(|f| f.glyphs.get(&ch)) {
                return Some((0, g));
            }
        }
        None
    }

    fn advance_of(&self, face: u16, prev: Option<u16>, ch: char, g: &Glyph, em: f32, style: &TextStyle) -> (f32, f32) {
        let tabular = style.figures == Figures::Tabular && ch.is_ascii_digit();
        if tabular {
            let cell = TABULAR_CELL_EM * em;
            let offset = (cell - g.advance * em) * 0.5;
            return (cell, offset);
        }
        let kern = prev
            .and_then(|p| {
                self.faces
                    .get(usize::from(face))
                    .and_then(|f| f.kerning.get(&(p, g.gid)))
            })
            .copied()
            .unwrap_or(0.0);
        (g.advance * em, kern * em)
    }

    pub(crate) fn prepare_run(&self, text: &str, style: &TextStyle) -> Option<Run> {
        let cap = finite_or(style.cap, 0.0);
        if cap <= 0.0 || text.is_empty() {
            return None;
        }
        let face = self.face_for(style.font);
        let em = cap / self.faces.get(usize::from(face))?.cap_ratio;
        let tracking = finite_or(style.tracking, 0.0) * em;
        let mut width = 0.0;
        let mut prev: Option<(u16, u16)> = None;
        let mut n = 0usize;
        for ch in text.chars() {
            let Some((gf, g)) = self.glyph(face, ch) else {
                // Not generated yet: reserve a nominal advance so layout is stable.
                width += 0.5 * em + tracking;
                prev = None;
                n += 1;
                continue;
            };
            let p = prev.filter(|(pf, _)| *pf == gf).map(|(_, gid)| gid);
            let (adv, kern) = self.advance_of(gf, p, ch, g, em, style);
            let kern = if style.figures == Figures::Tabular && ch.is_ascii_digit() {
                0.0
            } else {
                kern
            };
            width += adv + kern + tracking;
            prev = Some((gf, g.gid));
            n += 1;
        }
        if n > 0 {
            width -= tracking;
        }
        Some(Run {
            face,
            em,
            width: width.max(0.0) * style.across(),
            cap,
            align: style.align,
            valign: style.valign,
        })
    }

    /// Emits a quad per visible glyph of `text` (pen origin `origin`), or `Err(ch)` for glyphs
    /// not in the atlas yet.
    pub(crate) fn layout(
        &self,
        text: &str,
        style: &TextStyle,
        run: &Run,
        origin: Vec2,
        mut emit: impl FnMut(Result<GlyphQuad, char>),
    ) {
        if let Some(face) = self.faces.get(usize::from(run.face)) {
            face.drawn.set(self.frame);
        }
        let em = run.em;
        let tracking = finite_or(style.tracking, 0.0) * em;
        let local_per_texel = em / ATLAS_EM;
        let (aw, ah) = (ATLAS_WIDTH as f32, self.atlas.height as f32);
        let mut pen = origin.x;
        let mut prev: Option<(u16, u16)> = None;
        for ch in text.chars() {
            let Some((gf, g)) = self.glyph(run.face, ch) else {
                // A space draws nothing, but the line is too wide until it is in.
                if !ch.is_whitespace() || (ch == ' ' && self.background.is_some()) {
                    emit(Err(ch));
                }
                pen += 0.5 * em + tracking;
                prev = None;
                continue;
            };
            let tabular = style.figures == Figures::Tabular && ch.is_ascii_digit();
            let p = prev.filter(|(pf, _)| *pf == gf).map(|(_, gid)| gid);
            let (adv, offset) = self.advance_of(gf, p, ch, g, em, style);
            let x = pen + offset;
            if g.visible {
                let [l, t, r, b] = g.plane;
                let [x0, y0, x1, y1] = g.texels;
                emit(Ok(GlyphQuad {
                    quad: Rect::from_points(vec2(x + l * em, origin.y + t * em), vec2(x + r * em, origin.y + b * em)),
                    uv: [x0 as f32 / aw, y0 as f32 / ah, x1 as f32 / aw, y1 as f32 / ah],
                    local_per_texel,
                    px_range: PX_RANGE,
                }));
            }
            pen = if tabular {
                pen + adv + tracking
            } else {
                x + adv + tracking
            };
            prev = Some((gf, g.gid));
        }
    }

    /// Generates glyphs for `(face, char)` pairs that are missing (called after a frame).
    /// Returns how many were added: none with a background, which is only asked for them.
    pub(crate) fn generate_missing(&mut self, missing: &[(u16, char)]) -> usize {
        if self.background.is_some() {
            self.ask_for(missing);
            return 0;
        }
        let mut added = 0;
        for &(face, ch) in missing {
            // A deferred face is used for the first time: rasterise its preload set too.
            if self.faces.get(usize::from(face)).is_some_and(|f| !f.preloaded) {
                let before = self.faces.get(usize::from(face)).map_or(0, |f| f.glyphs.len());
                self.ensure_preloaded(FontId(face));
                let after = self.faces.get(usize::from(face)).map_or(0, |f| f.glyphs.len());
                added += after.saturating_sub(before);
                if self
                    .faces
                    .get(usize::from(face))
                    .is_some_and(|f| f.glyphs.contains_key(&ch))
                {
                    continue;
                }
            }
            let target = if self
                .faces
                .get(usize::from(face))
                .and_then(|f| ttf_parser::Face::parse(&f.data, f.index).ok())
                .and_then(|f| f.glyph_index(ch))
                .is_some()
            {
                face
            } else {
                0
            };
            let before = self.faces.get(usize::from(target)).map_or(0, |f| f.glyphs.len());
            self.generate(target, std::iter::once(ch));
            let after = self.faces.get(usize::from(target)).map_or(0, |f| f.glyphs.len());
            if after > before {
                added += 1;
            } else if let Some(f) = self
                .faces
                .get_mut(usize::from(target))
                .filter(|f| !f.glyphs.contains_key(&ch))
            {
                // Not in any face: remember an empty glyph so it is not retried every frame.
                f.glyphs.insert(ch, Glyph::BLANK);
            }
        }
        added
    }

    /// Rasterises the MTSDF of every char in `chars` that face `face` has no glyph for, and packs
    /// them. A background is only asked for them.
    fn generate(&mut self, face: u16, chars: impl Iterator<Item = char>) {
        let Some(f) = self.faces.get(usize::from(face)) else {
            return;
        };
        let todo: Vec<char> = chars.filter(|c| !f.glyphs.contains_key(c)).collect();
        if todo.is_empty() {
            return;
        }
        if let Some(background) = self.background.as_mut() {
            background.ask(face, f, &todo);
            return;
        }
        let rendered = render_glyphs(&f.data, f.index, f.wght, f.units_per_em, &todo);
        self.place(face, &rendered);
    }

    /// Packs glyphs of `face` into the atlas.
    fn place(&mut self, face: u16, rendered: &[Rendered]) {
        let Some(f) = self.faces.get_mut(usize::from(face)) else {
            return;
        };
        for r in rendered {
            let mut glyph = Glyph {
                texels: [0; 4],
                plane: r.plane,
                advance: r.advance,
                gid: r.gid,
                visible: r.w > 0 && r.h > 0,
            };
            if glyph.visible {
                match self.atlas.allocate(r.w, r.h) {
                    Some((x, y)) => {
                        self.atlas.blit(x, y, r.w, r.h, &r.rgba);
                        glyph.texels = [x, y, x + r.w, y + r.h];
                    }
                    None => {
                        tracing::warn!("glyph atlas full; {:?} not added", r.ch);
                        f.short = true;
                        continue;
                    }
                }
            }
            f.glyphs.insert(r.ch, glyph);
        }
    }
}

#[derive(Debug)]
struct Rendered {
    ch: char,
    gid: u16,
    w: u32,
    h: u32,
    rgba: Vec<u8>,
    plane: [f32; 4],
    advance: f32,
}

/// Renders glyphs (in parallel on native targets).
fn render_glyphs(data: &[u8], index: u32, wght: Option<f32>, upm: f32, chars: &[char]) -> Vec<Rendered> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 8);
        if chars.len() > 8 && threads > 1 {
            let chunk = chars.len().div_ceil(threads);
            return std::thread::scope(|s| {
                let handles: Vec<_> = chars
                    .chunks(chunk)
                    .map(|part| s.spawn(move || render_chunk(data, index, wght, upm, part)))
                    .collect();
                handles.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
            });
        }
    }
    render_chunk(data, index, wght, upm, chars)
}

fn render_chunk(data: &[u8], index: u32, wght: Option<f32>, upm: f32, chars: &[char]) -> Vec<Rendered> {
    let Ok(mut face) = ttf_parser::Face::parse(data, index) else {
        return Vec::new();
    };
    if let Some(w) = wght {
        face.set_variation(Tag::from_bytes(b"wght"), w);
    }
    chars.iter().filter_map(|&ch| render_one(&face, upm, ch)).collect()
}

fn render_one(face: &ttf_parser::Face<'_>, upm: f32, ch: char) -> Option<Rendered> {
    render_one_with(face, upm, ch, OverlapMode::Union)
}

/// How [`render_one_with`] treats a glyph whose contours overlap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OverlapMode {
    /// Union the contours first ([`crate::glyph_union`]); the texel repair if that fails.
    Union,
    /// Only the texel repair ([`crate::glyph_overlap::repair`]), as before 2026-12-01. The
    /// before half of the review images.
    #[cfg_attr(not(test), allow(dead_code))]
    RepairOnly,
}

fn render_one_with(face: &ttf_parser::Face<'_>, upm: f32, ch: char, overlap_mode: OverlapMode) -> Option<Rendered> {
    let gid = face.glyph_index(ch)?;
    let advance = f32::from(face.glyph_hor_advance(gid).unwrap_or(0)) / upm;
    let empty = Rendered {
        ch,
        gid: gid.0,
        w: 0,
        h: 0,
        rgba: Vec::new(),
        plane: [0.0; 4],
        advance,
    };
    let Some(bbox) = face.glyph_bounding_box(gid) else {
        return Some(empty);
    };
    let scale = f64::from(ATLAS_EM / upm);
    let range = f64::from(PX_RANGE);
    let x_min = f64::from(bbox.x_min);
    let y_max = f64::from(bbox.y_max);
    let w = ((f64::from(bbox.x_max) - x_min) * scale + 2.0 * range).ceil().max(1.0) as u32;
    let h = ((y_max - f64::from(bbox.y_min)) * scale + 2.0 * range).ceil().max(1.0) as u32;
    let mut builder = ShapeBuilder {
        shape: Shape::default(),
        contour: Contour::default(),
        start: Point::new(0.0, 0.0),
        last: Point::new(0.0, 0.0),
        map: move |x: f32, y: f32| {
            Point::new(
                (f64::from(x) - x_min) * scale + range,
                (y_max - f64::from(y)) * scale + range,
            )
        },
    };
    face.outline_glyph(gid, &mut builder)?;
    builder.finish_contour();
    let shape = builder.shape;
    if shape.contours.is_empty() {
        return Some(empty);
    }
    // Overlapping contours (kept by many variable fonts) leave edges inside the filled glyph,
    // which `fdsm` (no overlap support) reads as edges: cracks and creases inside the strokes.
    // Such a glyph is generated from the union of its contours; when the union is degenerate
    // the original contours are kept and their cracked texels repaired from the true outline.
    // A glyph without overlaps takes neither path, so its field is unchanged.
    let outline = crate::glyph_overlap::Outline::of(face, gid, |x, y| {
        (
            (f64::from(x) - x_min) * scale + range,
            (y_max - f64::from(y)) * scale + range,
        )
    });
    let overlap = outline.has_overlap();
    let merged = if overlap && overlap_mode == OverlapMode::Union {
        crate::glyph_union::union(&shape)
    } else {
        None
    };
    let repair = overlap && merged.is_none();
    let shape = merged.unwrap_or(shape);
    let colored = Shape::edge_coloring_simple(shape, 0.03, 0x5EED_F46B);
    let prepared = colored.prepare();
    let mut img = image::Rgba32FImage::new(w, h);
    generate_mtsdf(&prepared, range, &mut img);
    correct_error_mtsdf(&mut img, &colored, &prepared, range, &ErrorCorrectionConfig::default());
    correct_sign_mtsdf(&mut img, &prepared, FillRule::Nonzero);
    if repair {
        crate::glyph_overlap::repair(&outline, &mut img, w, h, range);
    }
    let rgba: Vec<u8> = img
        .into_raw()
        .into_iter()
        .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect();
    // Plane bounds in em, y down from the baseline, matching the texel rectangle exactly.
    let em_per_px = 1.0 / f64::from(ATLAS_EM);
    let left = (x_min * scale - range) * em_per_px;
    let top = -(y_max * scale + range) * em_per_px;
    let plane = [
        left as f32,
        top as f32,
        (left + f64::from(w) * em_per_px) as f32,
        (top + f64::from(h) * em_per_px) as f32,
    ];
    Some(Rendered {
        ch,
        gid: gid.0,
        w,
        h,
        rgba,
        plane,
        advance,
    })
}

struct ShapeBuilder<F: Fn(f32, f32) -> Point> {
    shape: Shape<Contour>,
    contour: Contour,
    start: Point,
    last: Point,
    map: F,
}

impl<F: Fn(f32, f32) -> Point> ShapeBuilder<F> {
    fn finish_contour(&mut self) {
        if self.contour.segments.is_empty() {
            return;
        }
        if (self.last - self.start).norm() > 1e-9 {
            self.contour.segments.push(Segment::line(self.last, self.start));
        }
        self.shape.contours.push(std::mem::take(&mut self.contour));
    }
}

impl<F: Fn(f32, f32) -> Point> OutlineBuilder for ShapeBuilder<F> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.finish_contour();
        let p = (self.map)(x, y);
        self.start = p;
        self.last = p;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = (self.map)(x, y);
        if (p - self.last).norm() > 1e-9 {
            self.contour.segments.push(Segment::line(self.last, p));
        }
        self.last = p;
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let c = (self.map)(x1, y1);
        let p = (self.map)(x, y);
        self.contour.segments.push(Segment::quad(self.last, c, p));
        self.last = p;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let c1 = (self.map)(x1, y1);
        let c2 = (self.map)(x2, y2);
        let p = (self.map)(x, y);
        self.contour.segments.push(Segment::cubic(self.last, c1, c2, p));
        self.last = p;
    }
    fn close(&mut self) {
        self.finish_contour();
    }
}

/// Measures kerning for every pair of [`KERN_SET`] with rustybuzz: GPOS pair adjustments and
/// the legacy `kern` table. Values are in em; zero pairs are not stored.
///
/// `rustybuzz::shape` compiles a shape plan on every call, which dominated the cost of loading
/// a face (4,624 pairs). The two plans it would build are compiled once here instead: Latin
/// for a pair with a letter, and no script for a pair of digits and punctuation, exactly what
/// its script guess gives for [`KERN_SET`].
fn measure_kerning(data: &[u8], index: u32, wght: Option<f32>) -> HashMap<(u16, u16), f32> {
    let mut plans: Option<(rustybuzz::ShapePlan, rustybuzz::ShapePlan)> = None;
    measure_kerning_with(data, index, wght, |face, buffer, has_letter| {
        let (latin, common) = plans.get_or_insert_with(|| {
            let ltr = rustybuzz::Direction::LeftToRight;
            (
                rustybuzz::ShapePlan::new(face, ltr, Some(rustybuzz::script::LATIN), None, &[]),
                rustybuzz::ShapePlan::new(face, ltr, None, None, &[]),
            )
        });
        rustybuzz::shape_with_plan(face, if has_letter { latin } else { common }, buffer)
    })
}

/// The kerning loop over [`KERN_SET`]; `shape` shapes one two-character buffer and is told
/// whether the pair contains a letter.
fn measure_kerning_with(
    data: &[u8],
    index: u32,
    wght: Option<f32>,
    mut shape: impl FnMut(&rustybuzz::Face<'_>, rustybuzz::UnicodeBuffer, bool) -> rustybuzz::GlyphBuffer,
) -> HashMap<(u16, u16), f32> {
    let mut out = HashMap::new();
    let Some(mut face) = rustybuzz::Face::from_slice(data, index) else {
        return out;
    };
    if let Some(w) = wght {
        face.set_variations(&[rustybuzz::Variation {
            tag: Tag::from_bytes(b"wght"),
            value: w,
        }]);
    }
    let upm = face.units_per_em().max(1) as f32;
    let chars: Vec<char> = KERN_SET.chars().collect();
    let gids: Vec<Option<GlyphId>> = chars.iter().map(|c| face.glyph_index(*c)).collect();
    let mut buffer = rustybuzz::UnicodeBuffer::new();
    let mut pair = [0u8; 8];
    for (i, a) in chars.iter().enumerate() {
        let Some(ga) = gids[i] else { continue };
        let nominal = f32::from(face.glyph_hor_advance(ga).unwrap_or(0));
        for (j, b) in chars.iter().enumerate() {
            let Some(gb) = gids[j] else { continue };
            let la = a.encode_utf8(&mut pair).len();
            let lb = b.encode_utf8(&mut pair[la..]).len();
            let Ok(text) = std::str::from_utf8(&pair[..la + lb]) else {
                continue;
            };
            buffer.push_str(text);
            let has_letter = a.is_ascii_alphabetic() || b.is_ascii_alphabetic();
            let glyphs = shape(&face, buffer, has_letter);
            let positions = glyphs.glyph_positions();
            let infos = glyphs.glyph_infos();
            if positions.len() == 2 && infos.first().map(|g| g.glyph_id as u16) == Some(ga.0) {
                let delta = positions[0].x_advance as f32 - nominal + positions[1].x_offset as f32;
                if delta.abs() > 0.5 {
                    out.insert((ga.0, gb.0), delta / upm);
                }
            }
            buffer = glyphs.clear();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonts() -> Fonts {
        Fonts::new().expect("embedded font loads")
    }

    /// The pack file `rel` under `assets/fonts/`.
    fn pack_font(rel: &str) -> Vec<u8> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/fonts")
            .join(rel);
        std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// Exo 2's variable "4" draws its stem across its bar as two overlapping contours, which
    /// cracked along the hidden edges before the overlap repair (2026-11-29), and showed a notch
    /// where the bar's lower edge meets the stem at weight 800 (KineticLiquidMetal's gear) until
    /// the repair read the field as the GPU does (`a4e03309`). Every glyph is checked, and every
    /// failure listed.
    #[test]
    fn overlapping_contours_render_without_cracks() {
        let mut failures: Vec<String> = Vec::new();
        for (file, weight, ch) in [
            ("exo-2/Exo2[wght].ttf", 500.0, '4'),
            ("exo-2/Exo2[wght].ttf", 800.0, '4'),
            ("exo-2/Exo2[wght].ttf", 800.0, 'A'),
            ("exo-2/Exo2[wght].ttf", 800.0, 'H'),
            ("unbounded/Unbounded[wght].ttf", 600.0, '4'),
            ("jost/Jost[wght].ttf", 500.0, '4'),
        ] {
            failures.extend(crack_in(file, weight, ch));
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    /// Renders `ch` of the pack face `file` at `weight` and reads its field as the GPU does;
    /// `Some` describes the worst crack or interior seam its overlapping contours left.
    fn crack_in(file: &str, weight: f32, ch: char) -> Option<String> {
        let bytes = pack_font(file);
        let mut face = ttf_parser::Face::parse(&bytes, 0).unwrap();
        face.set_variation(Tag::from_bytes(b"wght"), weight);
        let upm = f32::from(face.units_per_em());
        let gid = face.glyph_index(ch).unwrap();
        let r = render_one_with(&face, upm, ch, mode).unwrap();
        // The same transform as `render_one`.
        let bbox = face.glyph_bounding_box(gid).unwrap();
        let scale = f64::from(ATLAS_EM / upm);
        let range = f64::from(PX_RANGE);
        let (x_min, y_max) = (f64::from(bbox.x_min), f64::from(bbox.y_max));
        let outline = crate::glyph_overlap::Outline::of(&face, gid, |x, y| {
            (
                (f64::from(x) - x_min) * scale + range,
                (y_max - f64::from(y)) * scale + range,
            )
        });
        assert!(outline.has_overlap(), "{file} {ch} has overlapping contours");
        // No crack: no point 0.6 texel inside the outline (checked on a ring) reads outside it, which
        // would show as a hairline where a hidden edge meets the outline. No seam: a point deeper
        // inside (the deepest ring of 1 to 3.5 texels that fits) reads at least 0.3 texel inside at
        // 1 texel, 0.75 at 1.5, and 0.4 of its depth deeper in. A hidden edge reads near zero
        // wherever it runs, so a seam fails at every depth; an MSDF's own pseudo-distance inside
        // a stroke stays above these (the lowest seen: Jost 500 "4", 0.39 at 1 texel, 0.80 at 1.5,
        // 1.46 at 3; 2026-12-01).
        let within = |cx: f64, cy: f64, radius: f64| {
            (0..16).all(|i| {
                let a = f64::from(i) * std::f64::consts::TAU / 16.0;
                crate::glyph_overlap::inside(&outline, cx + radius * a.cos(), cy + radius * a.sin())
            })
        };
        // Read the field as the GPU does: each channel interpolated between texel centres, then
        // the median, at quarter-texel steps.
        let channel = |x: usize, y: usize, c: usize| f64::from(r.rgba[(y * r.w as usize + x) * 4 + c]) / 255.0;
        let span = |p: f64, n: u32| {
            let last = n as usize - 1;
            if p <= 0.0 {
                return (0, 0, 0.0);
            }
            let a = (p.floor() as usize).min(last);
            (a, (a + 1).min(last), (p - p.floor()).clamp(0.0, 1.0))
        };
        let mut checked = 0;
        // The worst sample: how far it reads below what is expected, where, the reading, the depth.
        let mut worst = (0.0f64, 0.0, 0.0, 0.0, 0.0);
        let mut failed = false;
        for j in 0..r.h * 4 {
            for i in 0..r.w * 4 {
                let (sx, sy) = ((f64::from(i) + 0.5) / 4.0, (f64::from(j) + 0.5) / 4.0);
                if !crate::glyph_overlap::inside(&outline, sx, sy) || !within(sx, sy, 0.6) {
                    continue;
                }
                let depth = [3.5, 3.0, 2.5, 2.0, 1.5, 1.0]
                    .into_iter()
                    .find(|&d| within(sx, sy, d))
                    .unwrap_or(0.6);
                let least = match depth {
                    d if d >= 1.5 => (0.4 * d).max(0.75),
                    d if d >= 1.0 => 0.3,
                    _ => 0.0,
                };
                let ((x0, x1, tx), (y0, y1, ty)) = (span(sx - 0.5, r.w), span(sy - 0.5, r.h));
                let mut v = [0.0f64; 3];
                for (c, slot) in v.iter_mut().enumerate() {
                    let top = channel(x0, y0, c) * (1.0 - tx) + channel(x1, y0, c) * tx;
                    let bottom = channel(x0, y1, c) * (1.0 - tx) + channel(x1, y1, c) * tx;
                    *slot = top * (1.0 - ty) + bottom * ty;
                }
                let read = (v[0].max(v[1]).min(v[0].min(v[1]).max(v[2])) - 0.5) * range;
                if read <= least && (!failed || least - read > worst.0) {
                    worst = (least - read, sx, sy, read, depth);
                    failed = true;
                }
                checked += 1;
            }
        }
        assert!(checked > 1000, "{file} {ch}: checked {checked} samples");
        let (short, sx, sy, read, depth) = worst;
        failed.then(|| {
            format!(
                "{file} {weight} {ch:?}: crack or seam at ({sx:.2}, {sy:.2}): reads {read:.2} texels inside at depth {depth}, \
                 {short:.2} short. The overlap repair that reads the field as the GPU does (a4e03309) guards this."
            )
        })
    }

    /// The goldens of a dash must not move when another dash brings a face of its own: after
    /// `forget_glyphs` the same words land on the same texels, whatever was drawn before.
    #[test]
    fn a_forgotten_atlas_fills_the_same_way_whatever_came_before() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let (mut quiet, mut busy) = (fonts(), fonts());
        for f in [&mut quiet, &mut busy] {
            f.load_dir(&dir).unwrap();
        }
        for family in ["Josefin Sans", "Jost", "Orbitron"] {
            let face = busy.find(family, 500, false).unwrap();
            busy.ensure_preloaded(face);
        }
        let used = busy.atlas_generation();
        for f in [&mut quiet, &mut busy] {
            f.forget_glyphs();
            let face = f.find("Michroma", 400, false).unwrap();
            f.preload_text(face, "mph");
        }
        assert_ne!(busy.atlas_generation(), used, "the renderer needs a new texture");
        assert_eq!(quiet.atlas.height, busy.atlas.height);
        assert!(quiet.atlas.pixels == busy.atlas.pixels, "the two atlases differ");
    }

    #[test]
    fn load_dir_reads_the_font_pack_with_a_deferred_preload() {
        let mut f = fonts();
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let uploads_before = f.atlas.dirty.len();
        let loaded = f.load_dir(&dir).unwrap();
        // 46 families (2026-11-29): the static files, plus each variable font at the `wght`
        // instances its `fonts.json` entry lists (300 / 400 / 500 / 600 when it lists none).
        assert_eq!(loaded.len(), 183, "loaded {}", loaded.len());
        assert!(loaded.len() < MAX_FACES);
        assert_eq!(f.atlas.dirty.len(), uploads_before, "no glyph is rasterised at load");
        assert_eq!(f.families().len(), 46, "{:?}", f.families());

        // Every token role's family is there at (or next to) the weight the role asks for.
        for (family, weight) in [
            ("Saira Condensed", 600),
            ("Titillium Web", 400),
            ("Saira", 300),
            ("Barlow Semi Condensed", 500),
            ("Michroma", 400),
            ("Chakra Petch", 500),
            ("Exo 2", 500),
            ("B612 Mono", 400),
        ] {
            let id = f
                .find(family, weight, false)
                .unwrap_or_else(|| panic!("{family} not loaded"));
            let face = &f.faces[usize::from(id.0)];
            assert!(
                face.desc.weight.abs_diff(weight) <= 100,
                "{family}: wanted {weight}, nearest is {}",
                face.desc.weight
            );
            assert!(!face.preloaded && face.glyphs.is_empty(), "{family} is preloaded early");
        }
        // A variable font is one face per weight, not one default instance.
        let (light, semibold) = (
            f.find("Saira", 300, false).unwrap(),
            f.find("Saira", 600, false).unwrap(),
        );
        assert_ne!(light, semibold);
        assert_eq!(f.faces[usize::from(light.0)].desc.weight, 300);
        assert_eq!(f.faces[usize::from(semibold.0)].desc.weight, 600);

        // A deferred face found with `find` reports its glyphs missing (it does not borrow the
        // fallback's) and the first generate pass rasterises its preload set.
        let condensed = f.find("Saira Condensed", 800, false).unwrap();
        let style = TextStyle::new(condensed, 100.0);
        assert!(
            f.glyph(condensed.0, '4').is_none(),
            "a deferred face borrows the fallback glyph"
        );
        f.generate_missing(&[(condensed.0, '4')]);
        assert!(f.faces[usize::from(condensed.0)].preloaded);
        assert_eq!(f.glyph(condensed.0, '4').map(|(face, _)| face), Some(condensed.0));
        let w4 = f.measure("4", &style).width;
        let fallback4 = f.measure("4", &TextStyle::new(FontId::FALLBACK, 100.0)).width;
        assert!(
            (w4 - fallback4).abs() > 1.0,
            "its own advance: {w4} vs the fallback {fallback4}"
        );

        // Using a face rasterises its preload set once.
        f.set_role(FontRole::Display, semibold);
        assert!(f.faces[usize::from(semibold.0)].preloaded);
        let glyphs = f.faces[usize::from(semibold.0)].glyphs.len();
        assert!(glyphs >= 60, "{glyphs} glyphs");
        f.ensure_preloaded(semibold);
        assert_eq!(f.faces[usize::from(semibold.0)].glyphs.len(), glyphs);
        assert!(!f.faces[usize::from(light.0)].preloaded, "other faces stay deferred");
    }

    #[test]
    fn set_figures_keep_a_number_together_and_every_digit_fits_the_last_cell() {
        let mut f = fonts();
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        f.load_dir(&dir).unwrap();
        for (family, weight) in [
            ("Inter Tight", 700),
            ("Outfit", 500),
            ("Titillium Web", 700),
            ("Saira", 500),
        ] {
            let id = f.find(family, weight, false).unwrap();
            f.ensure_preloaded(id);
            let set = TextStyle::new(id, 100.0).set_figures();
            let cells = TextStyle::new(id, 100.0).tabular();
            let widest = f.set_field(1, &set);
            for digit in ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"] {
                let (_, ink) = f.set_ink(digit, &set);
                assert!(
                    ink > 10.0 && ink <= widest,
                    "{family}: {digit} is {ink} wide, the widest {widest}"
                );
            }
            // As wide as its digits and the air between them: narrower than three fixed cells.
            let width = |v: i64| f.set_width(v, &set);
            assert!(width(118) < 3.0 * f.tabular_cell(&cells), "{family}: {}", width(118));
            assert!(width(118) < width(128), "{family}: a 1 takes no more room than a 1");
            assert_eq!(width(110), width(119), "{family}: counting moves nothing");
            // Centred, the last digit holds still over a ten, and the figure stays near its centre.
            let room = |v: i64| f.set_room(v, &set);
            assert_eq!(room(109), room(110), "{family}: 109 to 110");
            assert_eq!(room(29), room(30), "{family}: 29 to 30");
            for v in 0..=420 {
                let off = (room(v) - width(v)) * 0.5;
                assert!(off.abs() < 30.0, "{family}: {v} stands {off} off its centre");
            }
            for v in [0, 8, 10, 88, 100, 288, 400, 888] {
                let cells = v.to_string().len() as u8;
                assert!(width(v) <= f.set_field(cells, &set) + 1e-3, "{family}: {v}");
            }
            let tight = cells.tracking(f.tabular_tight(id));
            assert!(
                f.tabular_cell(&tight) >= widest,
                "{family}: digits in tight cells do not touch"
            );
        }
    }

    #[test]
    fn stretched_letters_take_that_much_more_room_and_nothing_else() {
        let f = fonts();
        let id = f.role(FontRole::Display);
        let own = TextStyle::new(id, 50.0).tracking(0.02);
        let wide = own.stretched(1.28);
        for text in ["PEDALS", "118", "psi"] {
            let (a, b) = (f.measure(text, &own), f.measure(text, &wide));
            assert!(
                (b.width - a.width * 1.28).abs() < 1e-3,
                "{text}: {} and {}",
                a.width,
                b.width
            );
            assert_eq!((a.cap, a.em), (b.cap, b.em), "{text}: as tall as before");
        }
        for (a, b) in [
            (f.tabular_cell(&own), f.tabular_cell(&wide)),
            (f.set_field(3, &own), f.set_field(3, &wide)),
            (f.set_width(118, &own), f.set_width(118, &wide)),
        ] {
            assert!((b - a * 1.28).abs() < 1e-3, "{a} and {b}");
        }
        // One is exactly the face's own width, and nonsense is one.
        assert_eq!(f.measure("118", &own), f.measure("118", &own.stretched(1.0)));
        assert_eq!(f.measure("118", &own), f.measure("118", &own.stretched(f32::NAN)));
    }

    #[test]
    fn a_font_without_a_manifest_takes_its_typographic_family() {
        // A user drops single files in `fonts/`: every weight must land in one family, not in
        // "Saira Condensed Thin" and friends (the legacy family name carries the weight).
        let mut f = fonts();
        let thin = f
            .load(pack_font("saira-condensed/SairaCondensed-Thin.ttf"), None)
            .unwrap();
        let bold = f
            .load(pack_font("saira-condensed/SairaCondensed-Bold.ttf"), None)
            .unwrap();
        let var = f.load(pack_font("saira/Saira[wdth,wght].ttf"), Some(500)).unwrap();
        assert_eq!(f.faces[usize::from(thin.0)].desc.family, "Saira Condensed");
        assert_eq!(f.faces[usize::from(bold.0)].desc.family, "Saira Condensed");
        assert_eq!(f.faces[usize::from(var.0)].desc.family, "Saira");
        assert_eq!(f.find("Saira Condensed", 700, false), Some(bold));
        assert_eq!(f.families(), ["Noto Sans", "Saira Condensed", "Saira"]);
    }

    #[test]
    fn load_dir_without_a_manifest_scans_the_folder_and_its_subfolders() {
        let root = std::env::temp_dir().join(format!("fh6_fonts_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("family")).unwrap();
        std::fs::write(root.join("flat.ttf"), NOTO_SANS).unwrap();
        std::fs::write(root.join("family/nested.TTF"), NOTO_SANS).unwrap();
        std::fs::write(root.join("family/OFL.txt"), b"licence").unwrap();
        std::fs::write(root.join("broken.otf"), b"not a font").unwrap();
        let mut f = fonts();
        let loaded = f.load_dir(&root).unwrap();
        assert_eq!(
            loaded.len(),
            2,
            "the flat file and the nested file; the broken one is skipped"
        );
        // An unreadable manifest falls back to the scan.
        std::fs::write(root.join("fonts.json"), b"{ not json").unwrap();
        assert_eq!(fonts().load_dir(&root).unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(&root);
        assert!(matches!(fonts().load_dir(&root), Err(FontError::Io { .. })));
    }

    #[test]
    fn a_manifest_cannot_point_outside_the_font_folder() {
        let manifest: PackManifest = serde_json::from_str(
            r#"{"families":[{"family":"Elsewhere","dir":"../../elsewhere","files":[
                {"file":"..\\..\\secret.ttf"},
                {"file":"sub/Var[wght].ttf","variable":true,"axes":[{"tag":"wght","min":400.0,"max":500.0}]}
            ]}]}"#,
        )
        .unwrap();
        let dir = Path::new("fonts");
        let faces = manifest_faces(dir, &manifest);
        for (path, _, family) in &faces {
            assert_eq!(family.as_deref(), Some("Elsewhere"));
            assert!(path.starts_with(dir.join("elsewhere")), "{}", path.display());
            assert_eq!(path.components().count(), 3, "{}", path.display());
        }
        // The variable file: 300 clamps to 400, then 400 (same), 500, and 600 clamps to 500.
        let weights: Vec<_> = faces.iter().filter_map(|(_, w, _)| *w).collect();
        assert_eq!(weights, [400, 500]);
    }

    #[test]
    fn cached_shape_plans_measure_the_same_kerning_as_per_pair_shaping() {
        // The reference: `rustybuzz::shape`, which guesses the script and compiles a plan per pair.
        let reference = |data: &[u8], wght| {
            measure_kerning_with(data, 0, wght, |face, buffer, _| rustybuzz::shape(face, &[], buffer))
        };
        // The embedded fallback, a GPOS-kerned static face, a variable face at two weights and
        // a monospaced face.
        let saira = pack_font("saira-condensed/SairaCondensed-SemiBold.ttf");
        let exo = pack_font("exo-2/Exo2[wght].ttf");
        let mono = pack_font("b612-mono/B612Mono-Regular.ttf");
        let cases: [(&str, &[u8], Option<f32>); 5] = [
            ("Noto Sans", NOTO_SANS, None),
            ("Saira Condensed", &saira, None),
            ("Exo 2 at 300", &exo, Some(300.0)),
            ("Exo 2 at 600", &exo, Some(600.0)),
            ("B612 Mono", &mono, None),
        ];
        let mut kerned_faces = 0;
        for (name, data, wght) in cases {
            let fast = measure_kerning(data, 0, wght);
            let slow = reference(data, wght);
            assert_eq!(fast.len(), slow.len(), "{name}: pair count");
            for (pair, value) in &slow {
                assert_eq!(fast.get(pair), Some(value), "{name}: pair {pair:?}");
            }
            if !fast.is_empty() {
                kerned_faces += 1;
            }
        }
        assert!(kerned_faces >= 3, "the test must cover faces that really kern");
    }

    #[test]
    fn preload_generates_digits_and_letters() {
        let f = fonts();
        for ch in "0123456789AVWa".chars() {
            assert!(f.glyph(0, ch).is_some(), "{ch} generated");
        }
        assert!(f.atlas.dirty.len() > 50, "atlas has uploads pending");
    }

    #[test]
    fn families_lists_each_family_once() {
        let f = fonts();
        let fams = f.families();
        assert!(!fams.is_empty());
        let first = &fams[0];
        assert_eq!(fams.iter().filter(|n| n.eq_ignore_ascii_case(first)).count(), 1);
        assert!(f.find(first, 400, false).is_some());
    }

    #[test]
    fn tabular_digits_have_fixed_width() {
        let f = fonts();
        let style = TextStyle::new(FontId::FALLBACK, 100.0).tabular();
        let w1 = f.measure("111", &style).width;
        let w8 = f.measure("888", &style).width;
        assert!((w1 - w8).abs() < 1e-3, "{w1} vs {w8}");
        let cell = f.tabular_cell(&style);
        assert!((w8 - cell * 3.0).abs() < 1e-3);
        let prop = TextStyle::new(FontId::FALLBACK, 100.0);
        assert!(f.measure("III", &prop).width < f.measure("WWW", &prop).width);
    }

    #[test]
    fn tabular_fit_tracking_widens_cells_only_for_wide_digits() {
        let f = fonts();
        // Noto Sans digits are 0.572 em: the 0.60 em cell fits, so only the air is added.
        assert!((f.tabular_fit_tracking(FontId::FALLBACK, 0.0)).abs() < 1e-6);
        assert!((f.tabular_fit_tracking(FontId::FALLBACK, 0.04) - 0.04).abs() < 1e-6);
        assert!(
            (f.tabular_fit_tracking(FontId::FALLBACK, -1.0)).abs() < 1e-6,
            "negative air is ignored"
        );
        // A face that is not loaded has no digits to fit.
        assert!((f.tabular_fit_tracking(FontId(u16::MAX), 0.0)).abs() < 1e-6);
    }

    #[test]
    fn kerning_tightens_av() {
        let f = fonts();
        let style = TextStyle::new(FontId::FALLBACK, 100.0);
        let av = f.measure("AV", &style).width;
        let a = f.measure("A", &style).width;
        let v = f.measure("V", &style).width;
        assert!(av < a + v - 1.0, "AV kerned: {av} vs {}", a + v);
    }

    #[test]
    fn layout_alignment_and_missing_glyphs() {
        let f = fonts();
        let style = TextStyle::new(FontId::FALLBACK, 50.0);
        let run = f.prepare_run("Hi", &style).expect("run");
        let o = run.origin(vec2(100.0, 100.0));
        assert!((o.x + run.width * 0.5 - 100.0).abs() < 1e-3, "centred");
        assert!((o.y - 125.0).abs() < 1e-3, "cap middle");
        let mut quads = 0;
        let mut missing = Vec::new();
        f.layout("Hi死", &style, &run, o, |g| match g {
            Ok(_) => quads += 1,
            Err(c) => missing.push(c),
        });
        assert_eq!(quads, 2);
        assert_eq!(missing, vec!['死']);
    }

    #[test]
    fn missing_glyphs_are_generated_or_marked() {
        let mut f = fonts();
        f.generate_missing(&[(0, 'é'), (0, '死')]);
        assert!(f.glyph(0, 'é').is_some_and(|(_, g)| g.visible));
        assert!(
            f.glyph(0, '死').is_some_and(|(_, g)| !g.visible),
            "unsupported char remembered as blank"
        );
    }

    /// The pack's fonts with a background.
    #[cfg(not(target_arch = "wasm32"))]
    fn pack_in_background() -> Fonts {
        let mut f = fonts();
        f.load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts"))
            .unwrap();
        f.rasterise_in_background();
        f
    }

    /// Frames until no glyph is on its way.
    #[cfg(not(target_arch = "wasm32"))]
    fn settle(f: &mut Fonts) {
        let started = std::time::Instant::now();
        while f.is_rasterising() {
            f.arrive();
            assert!(started.elapsed().as_secs() < 60, "a glyph never came in");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_missing_glyph_is_only_asked_for_and_brings_its_kin() {
        let mut f = pack_in_background();
        let face = f.find("Michroma", 400, false).unwrap().0;
        f.generate_missing(&[(face, '4')]);
        assert!(f.glyph(face, '4').is_none(), "the frame waited for it");
        // What the frame waits for: the figure, the other nine and the space beside them.
        let asked = f.take_asked();
        for ch in "0123456789 ".chars() {
            assert!(asked.contains(&(face, ch)), "{ch:?}");
        }
        assert!(
            !asked.contains(&(face, 'A')),
            "no frame waits for what it does not show"
        );
        settle(&mut f);
        for ch in "0123456789".chars() {
            let found = f.glyph(face, ch).map(|(from, g)| (from, g.visible));
            assert_eq!(found, Some((face, true)), "{ch:?}");
        }
        // A gear that is a figure now is an N or an R later.
        for ch in PRELOAD.chars() {
            assert!(f.glyph(face, ch).is_some(), "{ch:?} did not follow");
        }
        f.generate_missing(&[(face, '7')]);
        assert!(!f.is_rasterising(), "what is there is not asked for again");
    }

    /// Without its space a line is set with the nominal half em, more than twice the space of most
    /// faces.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_line_is_as_wide_as_without_a_background() {
        let mut now = fonts();
        now.load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts"))
            .unwrap();
        let mut later = pack_in_background();
        let face = now.find("Titillium Web", 600, false).unwrap();
        let line = "Left brings the last one back";
        let missing: Vec<(u16, char)> = line
            .chars()
            .filter(|ch| !ch.is_whitespace())
            .map(|ch| (face.0, ch))
            .collect();
        let mut widths = [&mut now, &mut later].map(|f| {
            f.generate_missing(&missing);
            let asked = f.take_asked();
            while asked.iter().any(|&glyph| f.is_coming(glyph)) {
                f.arrive();
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            f.prepare_run(line, &TextStyle::new(face, 24.0)).unwrap().width
        });
        widths.sort_by(f32::total_cmp);
        assert!(widths[1] - widths[0] < 0.01, "{widths:?}");
    }

    /// The letters can be there before the space is, when another dash asked for them. Then this one
    /// was shown with wide gaps between its words, for as long as the space took.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_line_without_its_space_is_not_complete() {
        let mut f = pack_in_background();
        let face = f.find("Michroma", 400, false).unwrap();
        f.ensure_preloaded(face);
        settle(&mut f);
        f.faces[usize::from(face.0)].glyphs.remove(&' ');
        let missing = |f: &Fonts| {
            let style = TextStyle::new(face, 10.0);
            let run = f.prepare_run("4 7", &style).unwrap();
            let mut missing = String::new();
            f.layout("4 7", &style, &run, Vec2::ZERO, |glyph| missing.extend(glyph.err()));
            missing
        };
        assert_eq!(missing(&f), " ");
        // Without a background it comes with the first letter, in the same frame.
        f.background = None;
        assert_eq!(missing(&f), "");
    }

    /// TeslaAdas brings a Japanese face of its own. How its letters are spaced was measured in the
    /// frame that built the dash, 4761 pairs.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_face_that_a_dash_brings_is_measured_beside_the_frames() {
        let bytes = pack_font("saira-condensed/SairaCondensed-SemiBold.ttf");
        let mut now = fonts();
        let there = now.load(bytes.clone(), None).unwrap();
        let mut f = fonts();
        f.rasterise_in_background();
        let face = f.load(bytes, None).unwrap();
        let spacing = |f: &Fonts, face: FontId| f.faces[usize::from(face.0)].kerning.clone();
        assert!(spacing(&f, face).is_empty(), "the frame waited for it");
        // The dash waits for it, and so does another one that finds the face.
        let waits = |f: &mut Fonts| f.take_asked().into_iter().any(|glyph| f.is_coming(glyph));
        assert!(waits(&mut f), "its first text would move when the spacing comes in");
        f.preload_text(face, "");
        assert!(waits(&mut f), "the next dash");
        settle(&mut f);
        assert!(!spacing(&f, face).is_empty());
        assert_eq!(spacing(&f, face), spacing(&now, there));
        assert!(!f.is_rasterising(), "it is measured once");
        // The letter that stands for it can come in a name from a file: once, and it does no harm.
        for _ in 0..3 {
            f.generate_missing(&[(face.0, SPACING), (face.0, '\u{e9}')]);
            settle(&mut f);
        }
        assert_eq!(spacing(&f, face), spacing(&now, there));
        f.generate_missing(&[(face.0, SPACING)]);
        assert!(!f.is_rasterising(), "asked for in every frame");
    }

    /// The letters of the dash that is chosen now come before those of the dashes passed by.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_letter_asked_for_again_does_not_wait_behind_the_others() {
        let mut f = pack_in_background();
        let faces: Vec<FontId> = (1..7).map(FontId).collect();
        for &face in &faces {
            f.ensure_preloaded(face);
        }
        // The first of them is at the bottom of the pile.
        let glyph = (faces[0].0, '4');
        f.generate_missing(&[glyph]);
        let started = std::time::Instant::now();
        while f.is_coming(glyph) {
            f.arrive();
            assert!(started.elapsed().as_secs() < 60, "it never came in");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let waits = |face: &FontId| PRELOAD.chars().filter(|&ch| f.is_coming((face.0, ch))).count();
        let left: usize = faces.iter().map(waits).sum();
        assert!(left > 300, "it came in with the last {left} of 600");
    }

    /// Growing it, or starting a new one, copies up to 32 MiB to the card in one frame.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn with_a_background_the_atlas_has_its_full_height_from_the_start() {
        let mut f = fonts();
        let before = f.glyph(0, 'I').unwrap().1.texels;
        f.rasterise_in_background();
        assert_eq!(f.atlas.height, ATLAS_MAX_HEIGHT);
        assert_eq!(
            f.glyph(0, 'I').unwrap().1.texels,
            before,
            "what was there keeps its place"
        );
        let generation = f.atlas.generation;
        f.ensure_preloaded(FontId::FALLBACK);
        settle(&mut f);
        assert_eq!(f.atlas.generation, generation);
        f.make_room();
        assert_eq!(f.atlas.height, ATLAS_MAX_HEIGHT);
        // Only the rows that hold a glyph are copied to the card.
        let [_, _, _, last] = f.glyph(0, '±').unwrap().1.texels;
        assert!(
            (last..ATLAS_MAX_HEIGHT / 4).contains(&f.atlas.rows_in_use()),
            "{} rows for a face that ends at {last}",
            f.atlas.rows_in_use()
        );
    }

    /// The Font row turned to a face whose letters had found no room: the dash had none for as
    /// long as it took to make them again.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_face_that_found_no_room_is_not_there_yet() {
        let mut f = pack_in_background();
        let face = f.find("Michroma", 400, false).unwrap();
        f.atlas.shelf_y = ATLAS_MAX_HEIGHT;
        assert!(!f.ensure_preloaded(face));
        settle(&mut f);
        assert!(f.atlas_full());
        assert!(!f.ensure_preloaded(face), "none of its letters has a place");
        f.make_room();
        assert!(!f.ensure_preloaded(face), "asked for again");
        settle(&mut f);
        assert!(f.ensure_preloaded(face));
        assert!(f.glyph(face.0, 'R').is_some_and(|(_, g)| g.visible));
    }

    /// The driver steps through the Font row faster than the letters come in and closes the menu. To
    /// make room for the last of them then would cost a frame on the road.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn the_letters_of_a_face_that_was_passed_by_ask_for_no_room() {
        let mut f = pack_in_background();
        let face = f.find("Michroma", 400, false).unwrap();
        f.atlas.shelf_y = ATLAS_MAX_HEIGHT;
        f.next_frame();
        f.ensure_preloaded(face);
        f.next_frame();
        f.next_frame();
        settle(&mut f);
        assert!(!f.atlas_full(), "nobody shows it");
        assert!(!f.ensure_preloaded(face), "chosen after all, it has no letters");
        assert!(f.atlas_full());
        // The embedded face shows without being chosen: it stands in for the others.
        f.next_frame();
        f.next_frame();
        assert!(!f.atlas_full());
        f.generate_missing(&[(0, '\u{e9}')]);
        settle(&mut f);
        assert!(f.atlas_full());
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn the_background_makes_the_same_glyphs() {
        let mut now = fonts();
        now.load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts"))
            .unwrap();
        let mut later = pack_in_background();
        let face = now.find("Michroma", 400, false).unwrap();
        assert!(
            now.ensure_preloaded(face),
            "without a background the set is there at once"
        );
        assert!(!later.ensure_preloaded(face), "with one it is only asked for");
        settle(&mut later);
        assert!(later.ensure_preloaded(face));
        assert!(!later.is_rasterising(), "the set is not asked for twice");
        let look = |f: &Fonts, ch: char| {
            let (from, g) = f.glyph(face.0, ch).unwrap_or_else(|| panic!("{ch:?} is missing"));
            let [x0, y0, x1, y1] = g.texels;
            let rows = (y0..y1).flat_map(|y| {
                let at = |x: u32| ((y * ATLAS_WIDTH + x) * 4) as usize;
                f.atlas.pixels[at(x0)..at(x1)].to_vec()
            });
            (from, g.plane, g.advance, g.gid, g.visible, rows.collect::<Vec<u8>>())
        };
        for ch in PRELOAD.chars() {
            assert!(look(&now, ch) == look(&later, ch), "{ch:?} differs");
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_letter_the_face_lacks_comes_from_the_embedded_one() {
        let mut f = pack_in_background();
        let face = f.find("Michroma", 400, false).unwrap().0;
        let has = |id: u16, ch: char| {
            let face = &f.faces[usize::from(id)];
            let parsed = ttf_parser::Face::parse(&face.data, face.index).unwrap();
            parsed.glyph_index(ch).is_some()
        };
        let foreign = ('\u{a1}'..'\u{500}')
            .find(|&ch| has(0, ch) && !has(face, ch))
            .expect("a letter only the embedded face has");
        // Once to learn that the face lacks it, once for the one that stands in.
        for ch in [foreign, '死'] {
            for _ in 0..2 {
                assert!(f.glyph(face, ch).is_none());
                f.generate_missing(&[(face, ch)]);
                settle(&mut f);
            }
        }
        assert!(f.glyph(face, foreign).is_some_and(|(from, g)| from == 0 && g.visible));
        assert!(
            f.glyph(face, '死').is_some_and(|(_, g)| !g.visible),
            "a letter of no face is remembered as blank"
        );
    }

    #[test]
    fn mtsdf_inside_is_bright() {
        let f = fonts();
        let (_, g) = f.glyph(0, 'I').expect("I");
        let [x0, y0, x1, y1] = g.texels;
        let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
        let i = ((cy * ATLAS_WIDTH + cx) * 4) as usize;
        let px = &f.atlas.pixels[i..i + 4];
        assert!(px[3] > 128, "true SDF positive inside the stem, got {px:?}");
        let corner = ((y0 * ATLAS_WIDTH + x0) * 4) as usize;
        assert!(f.atlas.pixels[corner + 3] < 128, "outside is negative");
    }
}
