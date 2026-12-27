//! `--fonts`: one specimen sheet per catalog category (`mockups/fonts/<Category>.png`), drawn by
//! the kit's MTSDF text exactly as a dash draws it, at the tokens' 4K sizes on OLED black: per
//! face of the category's type set (`fh6_clusters::common::type_sets`): the hero gear (cap 200) and
//! tabular hero speed (cap 112) for hero faces, primary and secondary figures (cap 44 and 30)
//! for figure faces, and for every face the wordmark and the micro-label (cap 16), with its name,
//! weight, uses, tabular fit and reason.
//!
//! Each sheet gets a fresh kit, so one sheet's faces never crowd the next sheet's glyph atlas.
use super::save::{self, Saver};
use super::{Result, H, MAX_GLYPH_PASSES, W};
use fh6_clusters::catalog::Category;
use fh6_clusters::common::type_sets::{TypeFace, TypeSet, TypeUse};
use fh6_gpu::GpuContext;
use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
use fh6_kit::{vec2, Align, Color, FontId, FontRole, Kit, Layout, Rect, Shape, TextStyle, Tokens, VAlign};
use std::path::Path;

/// Left edge of the samples and of the caption column.
const LEFT: f32 = 160.0;
const CAPTION_X: f32 = 2620.0;
/// Left edge of the figures, wordmark and label column.
const FIGURES_X: f32 = 1180.0;
/// Top of the first face row and the height of a row.
const TOP: f32 = 190.0;
const ROW: f32 = 390.0;

/// Every glyph the sheet draws, preloaded so the first frame is complete.
const SAMPLE: &str = "0123456789 R N 4 rpm km/h °C : . + - · OIL TEMP LAP DELTA BOOST FUEL PORSCHE 911 GT3 TJX";

/// Renders the nine sheets into `out/fonts/`. Returns their paths.
pub fn run(ctx: &GpuContext, tokens: &Tokens, assets: &Path, out: &Path) -> Result<Vec<std::path::PathBuf>> {
    let dir = out.join("fonts");
    std::fs::create_dir_all(&dir)?;
    let target = Offscreen::new(&ctx.device, W, H);
    let mut written = Vec::new();
    let saver = Saver::new()?;
    for category in Category::ALL {
        let mut kit = Kit::new(&ctx.device, &ctx.queue, tokens.clone())?;
        let faces = kit.fonts_mut().load_dir(&assets.join("fonts"))?;
        kit.bind_font_roles();
        let set = TypeSet::of(category);
        let img = sheet(ctx, &mut kit, tokens, &target, set)?;
        let path = dir.join(format!("{}.png", category.label().replace(' ', "")));
        let file = path.clone();
        saver.save(move || save::png(&img, &file))?;
        println!(
            "  {} ({} faces in the pack): {}",
            category.label(),
            faces.len(),
            path.display()
        );
        written.push(path);
    }
    saver.finish()?;
    Ok(written)
}

/// The resolved face of each row: the face at its working weight.
struct Row {
    face: &'static TypeFace,
    id: FontId,
    found: bool,
}

fn sheet(ctx: &GpuContext, kit: &mut Kit, tokens: &Tokens, target: &Offscreen, set: &TypeSet) -> Result<RgbaImage> {
    let fonts = kit.fonts_mut();
    let rows: Vec<Row> = set
        .faces
        .iter()
        .map(|face| {
            let found = fonts.find(face.family, face.weight, false).is_some();
            let id = face.resolve(fonts, face.uses.first().copied().unwrap_or(TypeUse::Hero));
            fonts.preload_text(id, SAMPLE);
            Row { face, id, found }
        })
        .collect();
    let caption = fonts.role(FontRole::Text);
    fonts.preload_text(
        caption,
        "abcdefghijklmnopqrstuvwxyz ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789 ,.;:·—–-()/'",
    );

    let layout = Layout::centered(vec2(0.0, 0.0), 1.0, (W, H));
    let ink = Color::WHITE;
    let label_ink = Color::srgb8(154, 164, 178, 255);
    let ghost = Color::srgb8(38, 42, 48, 255);
    let rule = Color::srgb8(26, 28, 32, 255);
    let mut img = None;
    for _ in 0..MAX_GLYPH_PASSES {
        {
            let mut p = kit.begin_frame(&layout);
            p.fill(
                &Shape::rect(Rect::from_xywh(0.0, 0.0, W as f32, H as f32)),
                Color::BLACK,
            );
            let head = TextStyle::new(caption, 30.0)
                .paint(label_ink)
                .align(Align::Left, VAlign::CapMiddle)
                .tracking(0.12);
            p.text(
                vec2(LEFT, 96.0),
                &format!(
                    "{} · TYPE SET · 4K 1:1 TOKEN SIZES ON OLED BLACK · docs/design/fonts.md",
                    set.category.label().to_uppercase()
                ),
                &head,
            );
            for (i, row) in rows.iter().enumerate() {
                let y = TOP + ROW * i as f32;
                let mid = y + ROW * 0.5;
                if i > 0 {
                    p.fill(&Shape::rect(Rect::from_xywh(LEFT, y, W as f32 - 2.0 * LEFT, 2.0)), rule);
                }
                let fit = p.fonts().tabular_fit_tracking(row.id, 0.0);
                let hero = row.face.is_for(TypeUse::Hero);
                let figures = row.face.is_for(TypeUse::Figures);
                if hero {
                    // Hero gear (tokens gearHero: cap 200) and tabular hero speed (speedHero:
                    // cap 112), only for faces chosen for them.
                    let gear = TextStyle::new(row.id, 200.0)
                        .paint(ink)
                        .align(Align::Center, VAlign::CapMiddle);
                    p.text(vec2(LEFT + 110.0, mid), "4", &gear);
                    let speed = TextStyle::new(row.id, 112.0)
                        .paint(ink)
                        .align(Align::Left, VAlign::Baseline)
                        .tracking(fit);
                    let speed_rect = p.number(vec2(LEFT + 300.0, mid + 56.0), 287, 3, &speed, Some(ghost.into()));
                    let unit = TextStyle::new(row.id, 30.0)
                        .paint(label_ink)
                        .align(Align::Left, VAlign::Baseline);
                    p.text(vec2(speed_rect.max.x + 24.0, mid + 56.0), "km/h", &unit);
                } else {
                    // A wordmark or label face: its wordmark large where the hero would be.
                    let large = TextStyle::new(row.id, 80.0)
                        .paint(ink)
                        .align(Align::Left, VAlign::CapMiddle)
                        .tracking(0.06);
                    p.text(vec2(LEFT, mid), "PORSCHE", &large);
                }
                if figures {
                    // Primary and secondary figures (metricPrimary cap 44, metricSecondary cap 30).
                    let primary = TextStyle::new(row.id, 44.0)
                        .paint(ink)
                        .align(Align::Left, VAlign::Baseline)
                        .tabular()
                        .tracking(fit);
                    p.text(vec2(FIGURES_X, mid - 40.0), "7 850 rpm  1:42.381  +0.27", &primary);
                    let secondary = TextStyle::new(row.id, 30.0)
                        .paint(label_ink)
                        .align(Align::Left, VAlign::Baseline)
                        .tabular()
                        .tracking(fit);
                    p.text(vec2(FIGURES_X, mid + 30.0), "0123456789   92 °C   1.4 bar", &secondary);
                }
                // Wordmark (cap 40, tracked caps) and micro-label (tokens microLabel cap 16).
                let wordmark = TextStyle::new(row.id, 40.0)
                    .paint(ink)
                    .align(Align::Left, VAlign::Baseline)
                    .tracking(0.08);
                p.text(vec2(FIGURES_X, mid + 112.0), "PORSCHE 911 GT3 · TJX", &wordmark);
                let micro = TextStyle::new(row.id, tokens.type_scale.micro_label)
                    .paint(label_ink)
                    .align(Align::Left, VAlign::Baseline)
                    .tracking(tokens.type_scale.label_tracking);
                p.text(
                    vec2(FIGURES_X, mid + 160.0),
                    "OIL TEMP · LAP DELTA · BOOST · FUEL",
                    &micro,
                );
                // Caption: family, weight, uses, reason (and a warning if the face is missing).
                let name = TextStyle::new(caption, 34.0)
                    .paint(ink)
                    .align(Align::Left, VAlign::Baseline);
                p.text(
                    vec2(CAPTION_X, mid - 60.0),
                    &format!("{} {}", row.face.family, row.face.weight),
                    &name,
                );
                let uses: Vec<&str> = row.face.uses.iter().map(|u| use_name(*u)).collect();
                let meta = TextStyle::new(caption, 22.0)
                    .paint(label_ink)
                    .align(Align::Left, VAlign::Baseline);
                let status = if row.found {
                    ""
                } else {
                    "  ·  NOT IN THE PACK (fallback role shown)"
                };
                p.text(
                    vec2(CAPTION_X, mid - 14.0),
                    &format!("{}  ·  tabular fit +{:.2} em{status}", uses.join(" / "), fit),
                    &meta,
                );
                let why = TextStyle::new(caption, 20.0)
                    .paint(label_ink)
                    .align(Align::Left, VAlign::Baseline);
                for (k, line) in wrap(row.face.why, 52).iter().enumerate() {
                    p.text(vec2(CAPTION_X, mid + 30.0 + 30.0 * k as f32), line, &why);
                }
            }
        }
        let missing = kit.scene().missing_glyph_count();
        let mut encoder = ctx.device.create_command_encoder(&Default::default());
        kit.render(
            &ctx.device,
            &ctx.queue,
            &mut encoder,
            target.view(),
            OFFSCREEN_FORMAT,
            (W, H),
            1.0,
        );
        target.copy_out(&mut encoder);
        ctx.queue.submit(Some(encoder.finish()));
        img = Some(target.read(&ctx.device)?);
        kit.frame_submitted();
        if missing == 0 {
            break;
        }
    }
    if ctx.has_failed() {
        return Err(format!("wgpu reported an error rendering the {} type set", set.category.label()).into());
    }
    img.ok_or_else(|| "no frame".into())
}

fn use_name(u: TypeUse) -> &'static str {
    match u {
        TypeUse::Hero => "hero",
        TypeUse::Figures => "figures",
        TypeUse::Label => "label",
        TypeUse::Wordmark => "wordmark",
    }
}

/// Splits `text` into lines of at most about `width` characters, at spaces.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::wrap;

    #[test]
    fn wrap_breaks_at_spaces_within_the_width() {
        let lines = wrap("one two three four five six", 10);
        assert_eq!(lines, ["one two", "three four", "five six"]);
        assert!(wrap("", 10).is_empty());
    }
}
