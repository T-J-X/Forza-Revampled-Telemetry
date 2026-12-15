//! `--fit`: the cockpit fit review (Phase 8). Composites the kit scrim, its lip wash and a
//! cluster over `assets/reference/cockpit_with_wheel.jpg` upscaled to 4K, exactly as the overlay
//! would sit over the game frame:
//! 3 clusters (the Liquid Glass pilot and the Porsche Analog scaffold, whose brackets mark the
//! view envelope, plus that scaffold at user scale 1.25 to check that the dome scales with the
//! cluster)
//! x 3 scrim opacities (0, 50, 100%) x 2 cluster heights (0 and +170 px)
//! -> `mockups/fit/<cluster>_scrim<pct>_h<height>.png` plus a crop around the dome, a thumbnail
//! and a script-free `mockups/fit/index.html`. Two extra frames put Liquid Glass over the
//! low-seat, wide-FOV target view (`target_wide_cockpit_fov.jpg`).
//!
//! It also renders the kit scrim alone at 0/50/100% over black into `Scrim/OemScrim_<pct>pct.png`
//! (replacing the v1 tiny-skia scrim renders).
use super::states::STATES;
use super::{Result, DT, H, W};
use fh6_clusters::registry;
use fh6_core::{AppConfig, ClusterTheme, FitView, GaugeShape, ScrimFit, ScrimStyle, Stencil};
use fh6_gpu::GpuContext;
use fh6_kit::scrim::{self, Wash};
use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
use fh6_kit::{
    vec2, Color, Family, FrameInput, Gradient, ImagePaint, Kit, Layout, Logo, Painter, Palette, Radii, Rect, Shadow,
    Shape, SignalSmoother, Stroke, Tokens, View,
};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// Scrim opacities reviewed.
pub const OPACITIES: [i32; 3] = [0, 50, 100];
/// Cluster heights reviewed (px at 4K, positive raises).
pub const HEIGHTS: [f32; 2] = [0.0, 170.0];

/// Name, cluster and user scale (`ClusterScale`).
const CLUSTERS: [(&str, ClusterTheme, f32); 3] = [
    ("LiquidGlass", ClusterTheme::LiquidGlass, 1.0),
    ("Analog", ClusterTheme::PorscheAnalog, 1.0),
    ("Analog_x1.25", ClusterTheme::PorscheAnalog, 1.25),
];

/// Decodes a reference photo and resizes it to 4K (Catmull-Rom), as opaque RGBA8.
pub(crate) fn background(root: &Path, file: &str) -> Result<RgbaImage> {
    let path = root.join("assets/reference").join(file);
    let img = image::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let rgba = img
        .resize_exact(W, H, image::imageops::FilterType::CatmullRom)
        .to_rgba8();
    Ok(RgbaImage {
        width: W,
        height: H,
        pixels: rgba.into_raw(),
    })
}

/// Premultiplied `top` over opaque `bottom`, in encoded space (what DWM does).
pub(crate) fn composite(top: &RgbaImage, bottom: &RgbaImage) -> RgbaImage {
    let mut out = bottom.clone();
    for (o, t) in out.pixels.chunks_exact_mut(4).zip(top.pixels.chunks_exact(4)) {
        let a = f32::from(t[3]) / 255.0;
        for c in 0..3 {
            o[c] = (f32::from(t[c]) + f32::from(o[c]) * (1.0 - a))
                .round()
                .clamp(0.0, 255.0) as u8;
        }
        o[3] = 255;
    }
    out
}

struct Ctx<'a> {
    gpu: &'a GpuContext,
    kit: &'a mut Kit,
    tokens: &'a Tokens,
    target: &'a Offscreen,
    /// The asset folder dashes are built with, or `None` (`--no-assets`).
    assets: Option<&'a Path>,
    /// The logo zone of every cluster drawn.
    logo: &'a Logo,
    /// How dark and faded the carbon plate is drawn.
    look: scrim::PlateLook,
    /// Anodise the plate's fasteners in the dash's primary colour.
    anodise: bool,
    /// A housing concept around the dash, with the dash's drawn bounds (local units).
    housing: Option<(Housing, Rect)>,
}

impl Ctx<'_> {
    /// One kit frame: scrim + wash, then (optionally) a kit cluster warmed up on `state`.
    fn frame(&mut self, cfg: &AppConfig, cluster: Option<ClusterTheme>, frames: u32) -> Result<RgbaImage> {
        let layout = Layout::from_config(cfg, self.tokens, View::Cockpit, (W, H));
        let fit = ScrimFit::from_config(cfg, FitView::Cockpit);
        let fit = match self.housing {
            Some((Housing::Panel, b)) => panel_fit(&fit, b),
            _ => fit,
        };
        let family = cluster.map_or(Family::LiquidGlass, |t| registry::resolve(t).family);
        let palette = Palette::family(self.tokens, family.key());
        self.kit.set_palette(palette);
        let wash = Wash::from_config(cfg, palette.primary);
        let mut built = match cluster {
            Some(theme) => {
                let entry = registry::resolve(theme);
                let mut setup = self.kit.setup(&self.gpu.device, &self.gpu.queue, self.assets);
                Some((entry.make)(&mut setup))
            }
            None => None,
        };
        if let Some(c) = built.as_mut() {
            let fonts = self.kit.font_choice(None);
            let data = STATES[1].telemetry();
            let mut smoother = SignalSmoother::new();
            let mut t = 0.0;
            for _ in 0..=frames {
                let signals = smoother.update(&data, cfg, self.tokens, DT);
                c.update(&FrameInput {
                    telemetry: &data,
                    signals: &signals,
                    dt: DT,
                    t,
                    config: cfg,
                    palette: &palette,
                    tokens: self.tokens,
                    fonts,
                    logo: self.logo,
                    view: View::Cockpit,
                    reduced_flash: false,
                });
                t += DT;
            }
        }
        // The wheel-void pool under the cluster, as the overlay draws it (carbon plates only;
        // the housed Retro dashes cap it).
        let housed = cluster
            .and_then(fh6_clusters::catalog::entry)
            .is_some_and(|e| e.category == fh6_clusters::catalog::Category::Retro);
        let cap = if housed { scrim::POOL_HOUSED_CAP } else { 1.0 };
        let pool = built.as_ref().and_then(|_| scrim::void_pool(&fit, &layout, cap));
        self.kit.set_pools(pool.as_slice());
        let mut img = None;
        // Twice: glyphs queued on the first frame appear on the second.
        for _ in 0..2 {
            {
                let mut p = self.kit.begin_frame(&layout);
                let look = if self.anodise {
                    self.look.anodised(palette.primary)
                } else {
                    self.look
                };
                scrim::draw_scrim_with(&mut p, &fit, look);
                scrim::draw_wash(&mut p, &fit, wash);
                if let Some((kind, b)) = self.housing {
                    housing_under(&mut p, kind, b, &fit, look);
                }
                if let Some(c) = built.as_ref() {
                    c.draw(&mut p, &layout);
                }
                if let Some((kind, b)) = self.housing {
                    housing_over(&mut p, kind, b);
                }
            }
            let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
            self.kit.render(
                &self.gpu.device,
                &self.gpu.queue,
                &mut encoder,
                self.target.view(),
                OFFSCREEN_FORMAT,
                (W, H),
                1.0,
            );
            self.target.copy_out(&mut encoder);
            self.gpu.queue.submit(Some(encoder.finish()));
            img = Some(self.target.read(&self.gpu.device)?);
        }
        self.kit.set_pools(&[]);
        if self.gpu.has_failed() {
            return Err("wgpu reported an error in the fit render".into());
        }
        img.ok_or_else(|| "no frame".into())
    }
}

fn config(pct: i32, height: f32, scale: f32) -> AppConfig {
    AppConfig {
        current_camera_index: 3,
        custom_driver_name: super::DRIVER_NAME.to_string(),
        oem_dash_opaque_pct: pct,
        cockpit_height_offset_px: height,
        cluster_scale: scale,
        ambient_glow_enabled: true,
        ..AppConfig::default()
    }
}

/// Renders the kit scrim alone over black (the gallery's scrim cards).
pub fn scrims(gpu: &GpuContext, kit: &mut Kit, tokens: &Tokens, assets: Option<&Path>, out: &Path) -> Result<()> {
    let target = Offscreen::new(&gpu.device, W, H);
    // No cluster is drawn here, so no logo either.
    let no_logo = Logo::default();
    let mut ctx = Ctx {
        gpu,
        kit,
        tokens,
        target: &target,
        assets,
        logo: &no_logo,
        look: scrim::PlateLook::DEFAULT,
        anodise: false,
        housing: None,
    };
    for pct in OPACITIES {
        let img = ctx.frame(&config(pct, 0.0, 1.0), None, 0)?;
        img.over([0, 0, 0])
            .save_png(&out.join(format!("Scrim/OemScrim_{pct}pct.png")))?;
    }
    // The carbon plate styles at full strength, with a cluster on top as it would sit.
    for (style, stem) in [
        (ScrimStyle::CarbonGloss, "carbon_gloss"),
        (ScrimStyle::CarbonFrosted, "carbon_frosted"),
    ] {
        let cfg = AppConfig {
            oem_dash_style: style,
            ..config(100, 0.0, 1.0)
        };
        ctx.frame(&cfg, None, 0)?
            .over([0, 0, 0])
            .save_png(&out.join(format!("Scrim/OemScrim_{stem}.png")))?;
        ctx.frame(&cfg, Some(ClusterTheme::LiquidGlass), 30)?
            .over([0, 0, 0])
            .save_png(&out.join(format!("Scrim/OemScrim_{stem}_LiquidGlass.png")))?;
    }
    Ok(())
}

/// Renders, saves (full, crop, thumb) and adds a gallery card.
#[allow(clippy::too_many_arguments)]
fn shoot(
    ctx: &mut Ctx<'_>,
    dir: &Path,
    bg: &RgbaImage,
    cfg: &AppConfig,
    theme: ClusterTheme,
    stem: &str,
    caption: &str,
    frames: u32,
    cards: &mut String,
) -> Result<()> {
    let overlay = ctx.frame(cfg, Some(theme), frames)?;
    let shown = composite(&overlay, bg);
    shown.save_png(&dir.join(format!("{stem}.png")))?;
    let layout = Layout::from_config(cfg, ctx.tokens, View::Cockpit, (W, H));
    let origin = layout.to_target(fh6_kit::vec2(0.0, -75.0));
    let (cx, cy) = (origin.x.max(0.0) as u32, origin.y.max(0.0) as u32);
    let crop = shown.crop(
        cx.saturating_sub(1000),
        cy.saturating_sub(620).min(H - 1125),
        2000,
        1125,
    );
    crop.save_png(&dir.join(format!("{stem}_crop.png")))?;
    crop.downsample(2).save_png(&dir.join(format!("{stem}_thumb.png")))?;
    let _ = write!(
        cards,
        "<figure><a href=\"{stem}.png\"><img src=\"{stem}_thumb.png\" alt=\"{stem}\"></a>\
         <figcaption>{caption}</figcaption></figure>"
    );
    println!("fit {stem}");
    Ok(())
}

/// The full fit review, every cluster showing `logo`.
pub fn run(
    gpu: &GpuContext,
    kit: &mut Kit,
    tokens: &Tokens,
    root: &Path,
    assets: Option<&Path>,
    out: &Path,
    frames: u32,
    logo: &Logo,
) -> Result<()> {
    let bg = background(root, "cockpit_with_wheel.jpg")?;
    let low_seat = background(root, "target_wide_cockpit_fov.jpg")?;
    let dir = out.join("fit");
    fs::create_dir_all(&dir)?;
    let target = Offscreen::new(&gpu.device, W, H);
    let mut ctx = Ctx {
        gpu,
        kit,
        tokens,
        target: &target,
        assets,
        logo,
        look: scrim::PlateLook::DEFAULT,
        anodise: false,
        housing: None,
    };
    let mut cards = String::new();
    for (name, theme, scale) in CLUSTERS {
        for pct in OPACITIES {
            for height in HEIGHTS {
                let cfg = config(pct, height, scale);
                let stem = format!("{name}_scrim{pct:03}_h{:+04}", height as i32);
                let caption = format!("{name} · scrim {pct}% · height {:+} px", height as i32);
                shoot(&mut ctx, &dir, &bg, &cfg, theme, &stem, &caption, frames, &mut cards)?;
            }
        }
    }
    // The low-seat, wide-FOV target view (SCRIM_FIT §5), scrim 100%.
    for height in HEIGHTS {
        let cfg = config(100, height, 1.0);
        let stem = format!("LowSeat_LiquidGlass_scrim100_h{:+04}", height as i32);
        let caption = format!(
            "Low seat target view · Liquid Glass · scrim 100% · height {:+} px",
            height as i32
        );
        shoot(
            &mut ctx,
            &dir,
            &low_seat,
            &cfg,
            ClusterTheme::LiquidGlass,
            &stem,
            &caption,
            frames,
            &mut cards,
        )?;
    }
    let html = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>FH6 cockpit fit</title>\
         <style>body{{background:#000;color:#ddd;font:14px Bahnschrift,sans-serif;padding:24px}}\
         main{{display:grid;grid-template-columns:repeat(auto-fill,minmax(480px,1fr));gap:16px}}\
         img{{width:100%;display:block}}figure{{margin:0}}</style></head><body>\
         <h1>Cockpit fit: scrim × cluster × height</h1>\
         <p>Over <code>cockpit_with_wheel.jpg</code> (and the low-seat target view) at 4K. Crops are \
         2000×1125 around the dome centre; click for the full 4K frame.</p>\
         <main>{cards}</main></body></html>"
    );
    fs::write(dir.join("index.html"), html)?;
    Ok(())
}

/// The Scrim v3 carbon plate over a game frame (`--fit --backdrop PNG`): the default (frosted,
/// darkest, 73%) alone and at 100%, under two clusters, with bare and anodised fasteners
/// → `Scrim/plate/<name>.png` (4K) and a 1:1 crop of the binnacle.
/// A housing for the dash in the steering-wheel delete (TJX, 2026-12-15: "maybe not fade maybe
/// encapsulate better"). Concepts for the board; nothing here reaches the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Housing {
    /// The AMG SL's answer: the screen sits inside a hooded carbon visor, not free-standing.
    Visor,
    /// A race display: a machined black case on a carbon bracket bolted to the column.
    Race,
    /// One piece: the blanking plate grows down round the dash and the screen is cut into it.
    Panel,
}

/// A grey in linear light, opaque.
fn grey(v: f32) -> Color {
    Color::linear(v, v, v, 1.0)
}

/// Black at `a`.
fn shade(a: f32) -> Color {
    Color::linear(0.0, 0.0, 0.0, a)
}

/// The plate's frosted carbon in the same look, on any shape.
fn carbon(p: &mut Painter<'_>, shape: &Shape<'_>, at: Rect, fit: &ScrimFit, look: scrim::PlateLook) {
    let m = look.median(fit.cowl_luma);
    p.fill(shape, grey(m));
    if let Some(body) = p.images().scrim_plates().frosted {
        let tone = (m / scrim::FROSTED_P50).clamp(0.0, 1.0);
        let side = scrim::PLATE_TILE * p.device_px();
        let tile = Rect::from_xywh(at.min.x, at.min.y, side, side);
        let tint = grey(tone).fade(look.fade.clamp(0.0, 1.0));
        p.fill(shape, ImagePaint::new(body, tile).repeat().tint(tint));
    }
}

/// An inner edge lit from above: `top` at the top fading to `bottom`.
fn rim(p: &mut Painter<'_>, shape: &Shape<'_>, r: Rect, top: f32, bottom: f32, width: f32) {
    let g = Gradient::linear(vec2(r.min.x, r.min.y), vec2(r.min.x, r.max.y))
        .stop(0.0, grey(top))
        .stop(0.5, grey(0.5 * (top + bottom)))
        .stop(1.0, grey(bottom));
    p.stroke(shape, g, Stroke::inner(width));
}

/// The screen: OLED black glass cut into the housing, its lower lip catching a little light.
fn window(p: &mut Painter<'_>, w: Rect, radius: f32, cut: f32) {
    let win = Shape::round_rect(w, radius);
    p.stroke(&win, shade(0.92), Stroke::outer(cut));
    p.fill(&win, grey(0.0012));
    let lip = Gradient::linear(vec2(w.min.x, w.max.y), vec2(w.min.x, w.max.y - 36.0))
        .stop(0.0, grey(0.05))
        .stop(1.0, shade(0.0));
    p.stroke(&win, lip, Stroke::inner(1.5));
}

/// A faint diagonal sheen across the glass, drawn over the dash.
fn sheen(p: &mut Painter<'_>, w: Rect, radius: f32) {
    let clear = shade(0.0);
    let g = Gradient::linear(w.min, w.max)
        .stop(0.0, clear)
        .stop(0.40, clear)
        .stop(0.47, Color::linear(0.007, 0.007, 0.008, 0.007))
        .stop(0.56, clear)
        .stop(1.0, clear);
    p.fill(&Shape::round_rect(w, radius), g);
}

/// The housing under the dash. `b` is the dash's drawn bounds in local units.
fn housing_under(p: &mut Painter<'_>, kind: Housing, b: Rect, fit: &ScrimFit, look: scrim::PlateLook) {
    match kind {
        Housing::Visor => {
            let r = Rect::from_points(
                vec2(b.min.x - 36.0, b.min.y - 72.0),
                vec2(b.max.x + 36.0, b.max.y + 30.0),
            );
            let shell = Shape::round_rect(r, Radii::new(64.0, 64.0, 36.0, 36.0));
            p.shadow(&shell, Shadow::new(vec2(0.0, 22.0), 34.0, shade(0.8)));
            carbon(p, &shell, r, fit, look);
            rim(p, &shell, r, 0.10, 0.012, 3.0);
            // The visor's top face, turned up to the windscreen.
            let face = Gradient::linear(vec2(r.min.x, r.min.y), vec2(r.min.x, r.min.y + 64.0))
                .stop(0.0, Color::linear(0.03, 0.03, 0.032, 0.03))
                .stop(1.0, shade(0.0));
            p.fill(&shell, face);
            window(p, b.expand(14.0), 24.0, 5.0);
        }
        Housing::Race => {
            let k = Rect::from_points(
                vec2(b.min.x - 64.0, b.min.y - 18.0),
                vec2(b.max.x + 64.0, b.max.y + 76.0),
            );
            let bracket = Shape::round_rect(k, 28.0);
            p.shadow(&bracket, Shadow::new(vec2(0.0, 14.0), 26.0, shade(0.7)));
            carbon(p, &bracket, k, fit, look);
            rim(p, &bracket, k, 0.08, 0.012, 2.5);
            if let Some(dzus) = p.images().scrim_plates().dzus {
                let size = vec2(scrim::FASTENER, scrim::FASTENER);
                for c in [
                    vec2(k.min.x + 36.0, k.max.y - 26.0),
                    vec2(k.max.x - 36.0, k.max.y - 26.0),
                ] {
                    let r = Rect::from_center_size(c, size);
                    p.fill(&Shape::rect(r), ImagePaint::new(dzus, r));
                }
            }
            let c = b.expand(24.0);
            let case = Shape::round_rect(c, 18.0);
            p.shadow(&case, Shadow::new(vec2(0.0, 8.0), 14.0, shade(0.85)));
            let body = Gradient::linear(vec2(c.min.x, c.min.y), vec2(c.min.x, c.max.y))
                .stop(0.0, grey(0.016))
                .stop(1.0, grey(0.006));
            p.fill(&case, body);
            rim(p, &case, c, 0.09, 0.015, 5.0);
            p.stroke(&case, shade(0.9), Stroke::outer(1.0));
            window(p, b.expand(6.0), 8.0, 2.0);
        }
        Housing::Panel => window(p, b.expand(12.0), 16.0, 6.0),
    }
}

/// What lies over the dash: the visor's shadow on the top of the glass, and the glass sheen.
fn housing_over(p: &mut Painter<'_>, kind: Housing, b: Rect) {
    let (w, radius) = match kind {
        Housing::Visor => (b.expand(14.0), 24.0),
        Housing::Race => (b.expand(6.0), 8.0),
        Housing::Panel => (b.expand(12.0), 16.0),
    };
    if kind == Housing::Visor {
        let g = Gradient::linear(vec2(w.min.x, w.min.y), vec2(w.min.x, w.min.y + 0.22 * w.height()))
            .stop(0.0, shade(0.45))
            .stop(1.0, shade(0.0));
        p.fill(&Shape::round_rect(w, radius), g);
    }
    sheen(p, w, radius);
}

/// The plate grown down round the dash into one piece (reference px), overlapping the plate so
/// the two fuse.
fn panel_fit(fit: &ScrimFit, b: Rect) -> ScrimFit {
    let Some(to_ref) = scrim::reference_to_local(fit).inverse() else {
        return *fit;
    };
    let lo = to_ref.apply(vec2(b.min.x - 40.0, b.min.y - 40.0));
    let hi = to_ref.apply(vec2(b.max.x + 40.0, b.max.y + 40.0));
    let top = fit.stencil.bounds().map_or(lo.y, |s| lo.y.min(s.3 - 24.0));
    let mut shapes: Vec<GaugeShape> = fit.stencil.shapes().to_vec();
    shapes.push(GaugeShape::RoundRect {
        x0: lo.x,
        y0: top,
        x1: hi.x,
        y1: hi.y,
        r: 40.0,
    });
    ScrimFit {
        stencil: Stencil::from_shapes(&shapes),
        ..*fit
    }
}

/// The dash's drawn bounds in local units, from a frame of the dash alone.
fn drawn_bounds(img: &RgbaImage, layout: &Layout) -> Option<Rect> {
    let (w, h) = (img.width as usize, img.height as usize);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if img.pixels[(y * w + x) * 4 + 3] > 40 {
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let inv = layout.transform().inverse()?;
    let a = inv.apply(vec2(x0 as f32, y0 as f32));
    let b = inv.apply(vec2((x1 + 1) as f32, (y1 + 1) as f32));
    Some(Rect::from_points(a, b))
}

pub fn plates_over(
    gpu: &GpuContext,
    kit: &mut Kit,
    tokens: &Tokens,
    assets: Option<&Path>,
    backdrop: &RgbaImage,
    out: &Path,
) -> Result<Vec<String>> {
    let bg = super::osd::fit_backdrop(backdrop);
    let world = super::osd::attach_world(gpu, kit, &bg);
    let target = Offscreen::new(&gpu.device, W, H);
    let no_logo = Logo::default();
    let mut ctx = Ctx {
        gpu,
        kit,
        tokens,
        target: &target,
        assets,
        logo: &no_logo,
        look: scrim::PlateLook::DEFAULT,
        anodise: false,
        housing: None,
    };
    let plate = |style, pool, margin| AppConfig {
        oem_dash_style: style,
        void_pool_pct: pool,
        oem_gauge_margin_px: margin,
        ..config(100, 0.0, 1.0)
    };
    use scrim::PlateLook;
    // TJX, 2026-12-15: the frosted plate in the darkest look, tucked under the binnacle lip, every
    // dash in the steering-wheel delete at mixed heights, framed without Forza's own HUD.
    const HEIGHTS: [f32; 4] = [0.0, 90.0, 170.0, 40.0];
    const VIEW: (u32, u32, u32, u32) = (600, 650, 2640, 1485);
    let frosted = |height| AppConfig {
        cockpit_height_offset_px: height,
        ..plate(ScrimStyle::CarbonFrosted, 82, 24.0)
    };
    let dir = out.join("Scrim/plate");
    let dashes = dir.join("dashes");
    fs::create_dir_all(&dashes)?;
    let mut written = Vec::new();
    let mut shoot = |ctx: &mut Ctx<'_>, file: &Path, cfg: &AppConfig, cluster: Option<ClusterTheme>| -> Result<()> {
        let img = ctx.frame(cfg, cluster, 30)?;
        let shown = super::osd::over_image(&img, &bg);
        let (x, y, w, h) = VIEW;
        shown.crop(x, y, w, h).downsample(2).save_png(file)?;
        written.push(file.display().to_string());
        Ok(())
    };
    ctx.look = PlateLook::DEFAULT;
    shoot(&mut ctx, &dir.join("00_stock.png"), &config(0, 0.0, 1.0), None)?;
    shoot(&mut ctx, &dir.join("01_plate.png"), &frosted(0.0), None)?;
    {
        let cfg = frosted(0.0);
        let img = ctx.frame(&cfg, None, 0)?;
        super::osd::over_image(&img, &bg)
            .crop(1380, 1180, 1080, 640)
            .save_png(&dir.join("01_plate_crop.png"))?;
    }
    // The shipped dashes only (the rest still draw the under-construction scaffold).
    let built = fh6_clusters::registry::REGISTRY
        .iter()
        .filter(|e| fh6_clusters::catalog::is_shipped(e.theme));
    for (i, entry) in built.enumerate() {
        let h = HEIGHTS[i % HEIGHTS.len()];
        let file = dashes.join(format!("{:02}_{:?}_h{:+.0}.png", i + 1, entry.theme, h));
        shoot(&mut ctx, &file, &frosted(h), Some(entry.theme))?;
    }
    // TJX, 2026-12-15, on the MBUX dashes: "maybe not fade maybe encapsulate better". Three
    // housings round the dash's drawn bounds: a hooded visor, a race case on a carbon bracket,
    // and the plate grown into one panel with the screen cut in.
    let hdir = dir.join("housing");
    fs::create_dir_all(&hdir)?;
    let concepts = [
        ("0_now", None),
        ("1_visor", Some(Housing::Visor)),
        ("2_race", Some(Housing::Race)),
        ("3_panel", Some(Housing::Panel)),
    ];
    for (theme, h) in [
        (ClusterTheme::AmgMbuxSupersport, 90.0),
        (ClusterTheme::AmgMbuxSuperscreen, 40.0),
        (ClusterTheme::TeslaAdas, 40.0),
        (ClusterTheme::LiquidGlass, 0.0),
    ] {
        let cfg = frosted(h);
        let alone = AppConfig {
            oem_dash_opaque_pct: 0,
            ..cfg.clone()
        };
        ctx.housing = None;
        let dash = ctx.frame(&alone, Some(theme), 30)?;
        let layout = Layout::from_config(&cfg, ctx.tokens, View::Cockpit, (W, H));
        let Some(b) = drawn_bounds(&dash, &layout) else {
            continue;
        };
        for (name, kind) in concepts {
            ctx.housing = kind.map(|k| (k, b));
            let img = super::osd::over_image(&ctx.frame(&cfg, Some(theme), 30)?, &bg);
            let file = hdir.join(format!("{theme:?}_{name}.png"));
            let (x, y, w, hh) = VIEW;
            img.crop(x, y, w, hh).downsample(2).save_png(&file)?;
            written.push(file.display().to_string());
        }
    }
    ctx.housing = None;
    super::osd::clear_backing(ctx.kit);
    drop(world);
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composite_is_premultiplied_over() {
        let top = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![0, 0, 0, 128],
        };
        let bottom = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![200, 100, 50, 255],
        };
        assert_eq!(composite(&top, &bottom).pixels, vec![100, 50, 25, 255]);
    }
}
