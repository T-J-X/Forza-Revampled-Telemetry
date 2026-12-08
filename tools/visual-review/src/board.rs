//! `render-svg`: an SVG design board drawn to a 4K PNG on the CPU (resvg, pure Rust) with the
//! repo's OFL font pack, so a board can be drafted and iterated offline, with no browser, no
//! Penpot writer tab and no GPU lock, and taken to Penpot only for the reviewed final.
//!
//! `--guide` also writes the board with the binnacle guide of `CATALOG.md` ("Design boards"):
//! the cockpit and hood anchors and envelopes from `data/design_tokens.json`. `--dash
//! <snake_name>` writes into that dash's `boards\` folder on the FH6 drive (`docs/storage.md`).
use crate::args::Args;
use crate::cli::{self, Ctx};
use crate::error::{file_err, image_err, usage, Error, Result};
use crate::overlay::parse_color;
use crate::tokens::{Tokens, View};
use resvg::{tiny_skia, usvg};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

/// The font pack, relative to the repo root.
pub const FONT_DIR: &str = "assets/fonts";
/// The face for text that names no family (the pack's `text` role).
pub const DEFAULT_FAMILY: &str = "Titillium Web";
/// The faces the CSS generic families resolve to, when the pack has them.
const GENERIC_FACES: [(&str, &str); 3] = [
    ("sans-serif", "Titillium Web"),
    ("serif", "Fraunces"),
    ("monospace", "IBM Plex Mono"),
];
/// Generic family names a board may use; they always resolve.
const GENERIC: [&str; 6] = ["serif", "sans-serif", "monospace", "cursive", "fantasy", "system-ui"];
/// The environment variable that overrides the FH6 drive's root for `--dash`.
pub const ROOT_ENV: &str = "FH6_ROOT";
/// The FH6 drive's root when `FH6_ROOT` is not set (`docs/storage.md`).
pub const ROOT_DEFAULT: &str = r"D:\FH6";
/// The guide's cockpit colour.
const COCKPIT_COLOR: &str = "#40DCFF";
/// The guide's hood colour.
const HOOD_COLOR: &str = "#FFD60A";
/// The share by which the board's aspect ratio may differ from the output's before a note.
const ASPECT_TOLERANCE: f64 = 0.005;

/// The flags `render-svg` takes (`--guide` is a switch).
const FLAGS: [&str; 7] = [
    "--size",
    "--guide",
    "--fonts",
    "--dash",
    "--out",
    "--background",
    "--root",
];

/// The font database every board is drawn with.
pub struct Fonts {
    /// resvg's options, holding the loaded faces.
    pub opt: usvg::Options<'static>,
    /// Font files loaded.
    pub files: usize,
    /// Every family name the loaded faces carry, lower-cased.
    pub families: BTreeSet<String>,
}

/// Every `.ttf` and `.otf` file under `dir`, sorted, so the load order never changes.
fn font_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    let entries = std::fs::read_dir(dir).map_err(|e| file_err(dir, e))?;
    for entry in entries {
        let path = entry.map_err(|e| file_err(dir, e))?.path();
        if path.is_dir() {
            font_files(&path, out)?;
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("ttf") || e.eq_ignore_ascii_case("otf"))
        {
            out.push(path);
        }
    }
    Ok(())
}

impl Fonts {
    /// Loads every font file under each of `dirs`.
    ///
    /// # Errors
    /// A file error when a folder cannot be read, or when no font is found at all.
    pub fn load(dirs: &[PathBuf]) -> Result<Self> {
        let mut paths = Vec::new();
        for d in dirs {
            font_files(d, &mut paths)?;
        }
        paths.sort();
        let mut opt = usvg::Options::default();
        let mut files = 0;
        {
            let db = Arc::make_mut(&mut opt.fontdb);
            for p in &paths {
                match std::fs::read(p) {
                    Ok(bytes) => {
                        db.load_font_data(bytes);
                        files += 1;
                    }
                    Err(e) => warn!("warning: {}: {e}; skipped", p.display()),
                }
            }
        }
        let families: BTreeSet<String> = opt
            .fontdb
            .faces()
            .flat_map(|f| f.families.iter().map(|(name, _)| name.to_lowercase()))
            .collect();
        if families.is_empty() {
            let list: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
            return Err(Error::File {
                path: list.join(", "),
                msg: "no .ttf or .otf font found".into(),
            });
        }
        {
            let db = Arc::make_mut(&mut opt.fontdb);
            for (generic, face) in GENERIC_FACES {
                if families.contains(&face.to_lowercase()) {
                    match generic {
                        "sans-serif" => db.set_sans_serif_family(face),
                        "serif" => db.set_serif_family(face),
                        _ => db.set_monospace_family(face),
                    }
                }
            }
        }
        opt.font_family = DEFAULT_FAMILY.to_string();
        Ok(Self { opt, files, families })
    }

    /// The `font-family` lists in `svg` for which the loaded faces hold none of the names.
    pub fn missing(&self, svg: &str) -> BTreeSet<String> {
        font_lists(svg)
            .into_iter()
            .filter(|list| {
                !family_names(list)
                    .iter()
                    .any(|n| GENERIC.contains(&n.as_str()) || self.families.contains(n))
            })
            .collect()
    }
}

/// The names in one `font-family` value, lower-cased, without quotes.
fn family_names(list: &str) -> Vec<String> {
    list.split(',')
        .map(|n| n.trim().trim_matches(['\'', '"']).trim().to_lowercase())
        .filter(|n| !n.is_empty())
        .collect()
}

/// Every `font-family` value in `svg`: attributes (`font-family="A, B"`) and CSS, in a `style`
/// attribute or a `<style>` block (`font-family: 'A', B;`). `&quot;` counts as a quote.
pub fn font_lists(svg: &str) -> Vec<String> {
    let text = svg.replace("&quot;", "'").replace("&apos;", "'");
    let key = "font-family";
    let mut out = Vec::new();
    let mut rest = text.as_str();
    while let Some(i) = rest.find(key) {
        rest = &rest[i + key.len()..];
        let t = rest.trim_start();
        let value = if let Some(after) = t.strip_prefix('=') {
            let after = after.trim_start();
            let Some(q) = after.chars().next().filter(|c| *c == '"' || *c == '\'') else {
                continue;
            };
            let body = &after[q.len_utf8()..];
            body.find(q).map(|end| &body[..end])
        } else if let Some(after) = t.strip_prefix(':') {
            let end = after.find([';', '}', '"', '<', '\n']).unwrap_or(after.len());
            Some(&after[..end])
        } else {
            None
        };
        if let Some(v) = value.map(str::trim).filter(|v| !v.is_empty()) {
            out.push(v.to_string());
        }
    }
    out
}

/// Whether `svg` holds an `<image>` that points at a raster file or a raster data URI (PNG,
/// JPEG, GIF, WebP), which resvg without its `raster-images` feature leaves out.
pub fn has_raster_image(svg: &str) -> bool {
    let lower = svg.to_ascii_lowercase();
    lower.split("<image").skip(1).any(|tail| {
        let tag = tail.split('>').next().unwrap_or("");
        [
            ".png",
            ".jpg",
            ".jpeg",
            ".gif",
            ".webp",
            "image/png",
            "image/jp",
            "image/gif",
            "image/webp",
        ]
        .iter()
        .any(|k| tag.contains(k))
    })
}

/// One drawn board.
pub struct Drawn {
    /// The output, `size` pixels.
    pub pixmap: tiny_skia::Pixmap,
    /// The board's own size, in SVG user units.
    pub board: (f32, f32),
    /// The scale from the board to the output.
    pub scale: f32,
}

/// Draws the SVG `data` into `size` pixels, scaled to fit and centred, over `background` (`None`
/// keeps transparency). `resources` is the folder relative `<image>` paths are read from.
///
/// # Errors
/// [`Error::Overlay`] when the SVG does not parse or the size is empty.
pub fn draw(
    data: &[u8],
    fonts: &Fonts,
    resources: Option<&Path>,
    size: (u32, u32),
    background: Option<[u8; 3]>,
) -> Result<Drawn> {
    let opt = usvg::Options {
        resources_dir: resources.map(Path::to_path_buf),
        font_family: fonts.opt.font_family.clone(),
        fontdb: Arc::clone(&fonts.opt.fontdb),
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_data(data, &opt).map_err(|e| Error::Overlay(e.to_string()))?;
    let mut pixmap = tiny_skia::Pixmap::new(size.0, size.1)
        .ok_or_else(|| Error::Overlay(format!("cannot draw a {}x{} board", size.0, size.1)))?;
    if let Some([r, g, b]) = background {
        pixmap.fill(tiny_skia::Color::from_rgba8(r, g, b, 255));
    }
    let board = (tree.size().width(), tree.size().height());
    let scale = (size.0 as f32 / board.0).min(size.1 as f32 / board.1);
    let tx = (size.0 as f32 - board.0 * scale) / 2.0;
    let ty = (size.1 as f32 - board.1 * scale) / 2.0;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, tx, ty),
        &mut pixmap.as_mut(),
    );
    Ok(Drawn { pixmap, board, scale })
}

/// One view's guide: the envelope (dashed), the anchor (a cross) and a label.
fn guide_view(s: &mut String, name: &str, v: View, color: &str, ly: i64) {
    use std::fmt::Write as _;
    let r = v.region(0);
    let (ax, ay) = v.anchor;
    let _ = write!(
        s,
        r#"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="{color}" stroke-width="3" stroke-dasharray="24 12"/>"#,
        r.x, r.y, r.w, r.h
    );
    let _ = write!(
        s,
        r#"<path d="M{} {ay}H{}M{ax} {}V{}" stroke="{color}" stroke-width="3"/>"#,
        ax - 40,
        ax + 40,
        ay - 40,
        ay + 40
    );
    let _ = write!(
        s,
        r#"<text x="{}" y="{ly}" fill="{color}" font-family="{DEFAULT_FAMILY}" font-weight="600" font-size="30">{name}: envelope {}x{} from ({}, {}), anchor ({ax}, {ay})</text>"#,
        r.x, r.w, r.h, r.x, r.y
    );
}

/// The binnacle guide of `CATALOG.md` ("Design boards") as an SVG in frame pixels: the cockpit
/// view `[3]` and the hood view `[4]`, each with its anchor and envelope from the tokens.
pub fn guide_svg(t: &Tokens) -> String {
    let (w, h) = t.canvas;
    let mut s = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#);
    // Labels sit outside both envelopes: the cockpit's above them, the hood's below them.
    let (c, hd) = (t.cockpit.region(0), t.hood.region(0));
    let top = (c.y.min(hd.y) - 14).max(30);
    let bottom = (c.bottom().max(hd.bottom()) + 40).min(i64::from(h) - 8);
    guide_view(&mut s, "cockpit [3]", t.cockpit, COCKPIT_COLOR, top);
    guide_view(&mut s, "hood [4]", t.hood, HOOD_COLOR, bottom);
    s.push_str("</svg>");
    s
}

/// `drawn` with the guide over it (the guide scaled from the tokens' canvas to the output).
///
/// # Errors
/// [`Error::Overlay`] when the guide does not parse.
pub fn with_guide(drawn: &tiny_skia::Pixmap, fonts: &Fonts, t: &Tokens) -> Result<tiny_skia::Pixmap> {
    let tree = usvg::Tree::from_str(&guide_svg(t), &fonts.opt).map_err(|e| Error::Overlay(e.to_string()))?;
    let mut out = drawn.clone();
    let k = out.width() as f32 / t.canvas.0 as f32;
    resvg::render(&tree, tiny_skia::Transform::from_scale(k, k), &mut out.as_mut());
    Ok(out)
}

/// The `boards\` folder of dash `snake` under `root`, created if needed. The dash's own folder
/// must already exist, so a misspelt name never makes a stray folder.
///
/// # Errors
/// A usage error for a name that is not snake_case or a dash with no folder; a file error when
/// `boards\` cannot be made.
pub fn dash_boards(root: &Path, snake: &str) -> Result<PathBuf> {
    let ok = !snake.is_empty()
        && snake
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if !ok {
        return Err(usage(format!(
            "--dash {snake:?}: use the dash's snake_name, e.g. gt3_rs_apogee"
        )));
    }
    let dash = root.join("dashes").join(snake);
    if !dash.is_dir() {
        return Err(usage(format!(
            "--dash {snake}: {} does not exist (is the FH6 drive attached? set {ROOT_ENV} or --root to move the root)",
            dash.display()
        )));
    }
    let boards = dash.join("boards");
    std::fs::create_dir_all(&boards).map_err(|e| file_err(&boards, e))?;
    Ok(boards)
}

/// `<file>_guide.png` beside `file`.
fn guide_path(file: &Path) -> PathBuf {
    let name = format!("{}_guide.png", cli::stem(file));
    file.with_file_name(name)
}

/// Writes `pixmap` as a PNG at `path`, making its folder.
fn save(pixmap: &tiny_skia::Pixmap, path: &Path) -> Result<()> {
    if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| file_err(dir, e))?;
    }
    pixmap.save_png(path).map_err(|e| image_err(path, e))
}

/// `render-svg BOARD.svg ...`.
///
/// # Errors
/// Usage errors for bad flags; file, image and SVG errors as they happen.
pub fn run(args: &Args, ctx: &Ctx) -> Result<()> {
    args.known(&FLAGS)?;
    let inputs = args.pos();
    if inputs.is_empty() {
        return Err(usage("render-svg needs at least one BOARD.svg"));
    }
    let size = match args.one("--size") {
        Some(s) => cli::size(s, "--size")?,
        None => ctx.tokens.canvas,
    };
    let background = match args.one("--background") {
        None => Some([0, 0, 0]),
        Some(s) if s.eq_ignore_ascii_case("none") => None,
        Some(s) => Some(parse_color(s, "--background")?),
    };
    let out_file = args
        .one("--out")
        .filter(|o| o.to_ascii_lowercase().ends_with(".png"))
        .map(PathBuf::from);
    if out_file.is_some() && inputs.len() > 1 {
        return Err(usage("--out FILE.png takes one board; give a folder for several"));
    }
    let dash_dir = match args.one("--dash") {
        Some(snake) => {
            if args.one("--out").is_some() {
                return Err(usage("--dash and --out both name the output: give one"));
            }
            let root = match args.one("--root") {
                Some(r) => PathBuf::from(r),
                None => std::env::var_os(ROOT_ENV).map_or_else(|| PathBuf::from(ROOT_DEFAULT), PathBuf::from),
            };
            Some(dash_boards(&root, snake)?)
        }
        None => None,
    };

    let start = Instant::now();
    let mut dirs = vec![ctx.root.join(FONT_DIR)];
    dirs.extend(args.all("--fonts").into_iter().map(PathBuf::from));
    let fonts = Fonts::load(&dirs)?;
    out!(
        "fonts: {} files, {} families ({:.2} s)",
        fonts.files,
        fonts.families.len(),
        start.elapsed().as_secs_f64()
    );

    for input in inputs {
        let t0 = Instant::now();
        let path = Path::new(input);
        let data = std::fs::read(path).map_err(|e| file_err(path, e))?;
        let text = String::from_utf8_lossy(&data);
        for list in fonts.missing(&text) {
            warn!(
                "warning: {input}: no face in the font pack for font-family \"{list}\"; that text is drawn in a fallback face (add the font to {FONT_DIR} or pass --fonts DIR)"
            );
        }
        if has_raster_image(&text) {
            warn!(
                "warning: {input}: raster <image> elements are not drawn (this build of resvg has no raster decoders); nested SVG images are drawn"
            );
        }
        let resources = path.parent().filter(|p| !p.as_os_str().is_empty());
        let drawn = draw(&data, &fonts, resources, size, background)?;
        let name = format!("{}.png", cli::stem(path));
        let file = match (&out_file, &dash_dir) {
            (Some(f), _) => f.clone(),
            (None, Some(d)) => d.join(&name),
            (None, None) => cli::out_named(args, ctx, path, &name),
        };
        save(&drawn.pixmap, &file)?;
        let (bw, bh) = drawn.board;
        let aspect = f64::from(bw / bh) / (f64::from(size.0) / f64::from(size.1));
        out!(
            "{input} -> {} ({}x{}, board {bw}x{bh} at {:.3}x, {:.2} s)",
            file.display(),
            size.0,
            size.1,
            drawn.scale,
            t0.elapsed().as_secs_f64()
        );
        if (aspect - 1.0).abs() > ASPECT_TOLERANCE {
            out!(
                "note: the board is not {}:{}; it is centred with empty margins",
                size.0,
                size.1
            );
        }
        if args.has("--guide") {
            let g = guide_path(&file);
            save(&with_guide(&drawn.pixmap, &fonts, &ctx.tokens)?, &g)?;
            out!("guide -> {}", g.display());
        }
    }
    if let Some(note) = cli::view_note(size.0, size.1) {
        out!("{note}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx::new(false).expect("tokens")
    }

    fn fonts() -> Fonts {
        Fonts::load(&[ctx().root.join(FONT_DIR)]).expect("the repo's font pack")
    }

    /// RGBA of one pixel.
    fn px(p: &tiny_skia::Pixmap, x: u32, y: u32) -> [u8; 4] {
        let c = p.pixel(x, y).expect("in the pixmap");
        [c.red(), c.green(), c.blue(), c.alpha()]
    }

    /// Lit pixels (any channel above 40) inside a rectangle.
    fn lit(p: &tiny_skia::Pixmap, x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
        let mut n = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                let [r, g, b, _] = px(p, x, y);
                if r.max(g).max(b) > 40 {
                    n += 1;
                }
            }
        }
        n
    }

    #[test]
    fn font_lists_reads_attributes_styles_and_entities() {
        let svg = r#"<svg><style>.a { font-family: 'Saira Condensed', sans-serif; }</style>
            <text font-family="Inter Tight">a</text>
            <text style="fill:#fff;font-family:Michroma">b</text>
            <text font-family="&quot;No Such Face&quot;, Nope">c</text></svg>"#;
        assert_eq!(
            font_lists(svg),
            vec![
                "'Saira Condensed', sans-serif".to_string(),
                "Inter Tight".to_string(),
                "Michroma".to_string(),
                "'No Such Face', Nope".to_string(),
            ]
        );
    }

    #[test]
    fn the_pack_loads_and_only_unknown_families_are_reported() {
        let f = fonts();
        assert!(f.files >= 50, "font files: {}", f.files);
        for face in ["titillium web", "saira condensed", "michroma", "ibm plex mono"] {
            assert!(f.families.contains(face), "{face} missing from the pack");
        }
        let svg = r#"<text font-family="Saira Condensed">a</text><text font-family="'No Such Face', serif">b</text>
            <text font-family="Wingdings 9">c</text>"#;
        let missing: Vec<String> = f.missing(svg).into_iter().collect();
        assert_eq!(missing, vec!["Wingdings 9".to_string()]);
    }

    #[test]
    fn a_board_scales_to_4k_over_oled_black() {
        let f = fonts();
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="384" height="216" viewBox="0 0 384 216">
            <rect x="100" y="50" width="20" height="10" fill="#ff0000"/></svg>"##;
        let d = draw(svg, &f, None, (3840, 2160), Some([0, 0, 0])).expect("drawn");
        assert_eq!((d.pixmap.width(), d.pixmap.height()), (3840, 2160));
        assert!((d.scale - 10.0).abs() < 1e-4);
        assert_eq!(px(&d.pixmap, 1100, 550), [255, 0, 0, 255]);
        assert_eq!(
            px(&d.pixmap, 990, 550),
            [0, 0, 0, 255],
            "outside the rect is OLED black"
        );
        assert_eq!(px(&d.pixmap, 1210, 600), [0, 0, 0, 255]);
    }

    #[test]
    fn transparency_is_kept_when_asked() {
        let f = fonts();
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect width="10" height="10" fill="#fff"/></svg>"##;
        let d = draw(svg, &f, None, (100, 100), None).expect("drawn");
        assert_eq!(px(&d.pixmap, 5, 5)[3], 255);
        assert_eq!(px(&d.pixmap, 50, 50)[3], 0);
    }

    #[test]
    fn a_wider_board_is_centred() {
        let f = fonts();
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="100"><rect width="400" height="100" fill="#fff"/></svg>"##;
        let d = draw(svg, &f, None, (400, 400), Some([0, 0, 0])).expect("drawn");
        assert_eq!(px(&d.pixmap, 200, 50), [0, 0, 0, 255], "the margin above");
        assert_eq!(px(&d.pixmap, 200, 200), [255, 255, 255, 255], "the board");
        assert_eq!(px(&d.pixmap, 200, 360), [0, 0, 0, 255], "the margin below");
    }

    #[test]
    fn pack_text_draws_and_an_unknown_family_still_draws_in_a_fallback() {
        let f = fonts();
        for family in ["Saira Condensed", "No Such Face"] {
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="300"><text x="20" y="220" font-family="{family}" font-size="200" fill="#fff">4 7</text></svg>"##
            );
            let d = draw(svg.as_bytes(), &f, None, (800, 300), Some([0, 0, 0])).expect("drawn");
            assert!(lit(&d.pixmap, 0, 0, 800, 300) > 2000, "{family}: no text drawn");
        }
    }

    #[test]
    fn two_pack_faces_draw_differently() {
        let f = fonts();
        let draw_in = |family: &str| {
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="300"><text x="20" y="220" font-family="{family}" font-size="200" fill="#fff">R47</text></svg>"##
            );
            draw(svg.as_bytes(), &f, None, (800, 300), Some([0, 0, 0]))
                .expect("drawn")
                .pixmap
        };
        assert_ne!(draw_in("Saira Condensed").data(), draw_in("Michroma").data());
    }

    #[test]
    fn the_guide_holds_the_tokens_envelopes() {
        let c = ctx();
        let t = &c.tokens;
        let s = guide_svg(t);
        let cockpit = t.cockpit.region(0);
        let hood = t.hood.region(0);
        assert!(s.contains(&format!(
            r#"x="{}" y="{}" width="{}" height="{}""#,
            cockpit.x, cockpit.y, cockpit.w, cockpit.h
        )));
        assert!(s.contains(&format!(
            r#"x="{}" y="{}" width="{}" height="{}""#,
            hood.x, hood.y, hood.w, hood.h
        )));
        let f = fonts();
        let blank = tiny_skia::Pixmap::new(t.canvas.0, t.canvas.1).expect("pixmap");
        let g = with_guide(&blank, &f, t).expect("guide");
        // The cockpit envelope's left edge and the anchor cross are drawn; the frame's corner is not.
        let (ax, ay) = t.cockpit.anchor;
        assert!(
            lit(
                &g,
                cockpit.x as u32 - 2,
                cockpit.y as u32,
                cockpit.x as u32 + 2,
                cockpit.bottom() as u32
            ) > 100
        );
        assert!(lit(&g, ax as u32 - 30, ay as u32 - 1, ax as u32 + 30, ay as u32 + 2) > 30);
        assert_eq!(lit(&g, 0, 0, 200, 200), 0);
    }

    #[test]
    fn dash_boards_needs_an_existing_dash_folder() {
        let root = std::env::temp_dir().join(format!("vr-render-svg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("dashes").join("gt3_rs_apogee")).expect("temp dash");
        let boards = dash_boards(&root, "gt3_rs_apogee").expect("boards");
        assert!(boards.is_dir());
        assert!(boards.ends_with("boards"));
        assert!(dash_boards(&root, "gt3_rs_apgee").is_err(), "a misspelt dash");
        assert!(
            dash_boards(&root, "Gt3RsApogee").is_err(),
            "a theme name, not the snake_name"
        );
        assert!(dash_boards(&root, "../x").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn raster_images_are_flagged_and_svg_images_are_not() {
        assert!(has_raster_image(
            r#"<svg><image href="plates/tunnel.PNG" width="10"/></svg>"#
        ));
        assert!(has_raster_image(
            r#"<svg><image xlink:href="data:image/jpeg;base64,AAAA"/></svg>"#
        ));
        assert!(!has_raster_image(r#"<svg><image href="logo.svg"/></svg>"#));
        assert!(!has_raster_image(r#"<svg><rect/><text>image.png</text></svg>"#));
    }

    #[test]
    fn a_nested_svg_image_is_drawn() {
        let f = fonts();
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><image x="40" y="40" width="20" height="20" href="data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxMCIgaGVpZ2h0PSIxMCI+PHJlY3Qgd2lkdGg9IjEwIiBoZWlnaHQ9IjEwIiBmaWxsPSIjZmZmIi8+PC9zdmc+"/></svg>"##;
        let d = draw(svg, &f, None, (100, 100), Some([0, 0, 0])).expect("drawn");
        assert_eq!(px(&d.pixmap, 50, 50), [255, 255, 255, 255]);
        assert_eq!(px(&d.pixmap, 10, 10), [0, 0, 0, 255]);
    }

    #[test]
    fn the_guide_file_sits_beside_the_board() {
        assert_eq!(
            guide_path(Path::new("out/r1_tach.png")),
            PathBuf::from("out/r1_tach_guide.png")
        );
    }
}
