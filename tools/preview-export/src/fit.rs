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
use fh6_core::{AppConfig, ClusterTheme, FitView, ScrimFit, ScrimStyle};
use fh6_gpu::GpuContext;
use fh6_kit::scrim::{self, Wash};
use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
use fh6_kit::{Family, FrameInput, Kit, Layout, Logo, Palette, SignalSmoother, Tokens, View};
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
    /// A soft black seat under the cluster's envelope at this alpha (a mock for TJX's
    /// "seamless, gradient off"; drawn with or without a cluster).
    seat: Option<f32>,
}

impl Ctx<'_> {
    /// One kit frame: scrim + wash, then (optionally) a kit cluster warmed up on `state`.
    fn frame(&mut self, cfg: &AppConfig, cluster: Option<ClusterTheme>, frames: u32) -> Result<RgbaImage> {
        let layout = Layout::from_config(cfg, self.tokens, View::Cockpit, (W, H));
        let fit = ScrimFit::from_config(cfg, FitView::Cockpit);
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
        let seat = self.seat.and_then(|alpha| seat_pool(&layout, alpha));
        let pools: Vec<fh6_kit::Pool> = pool.into_iter().chain(seat).collect();
        self.kit.set_pools(&pools);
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
                if let Some(c) = built.as_ref() {
                    c.draw(&mut p, &layout);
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
        seat: None,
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
        seat: None,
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
/// A soft black seat under the cluster's envelope: `alpha` deep inside, half of it on the
/// envelope's outline, fading over 4 sigmas into the cabin.
fn seat_pool(layout: &Layout, alpha: f32) -> Option<fh6_kit::Pool> {
    let e = layout.envelope;
    let (a, b) = (layout.to_target(e.min), layout.to_target(e.max));
    let rect = fh6_kit::Rect::from_points(a, b);
    let h = (b.y - a.y).abs();
    let pool = fh6_kit::Pool::RoundRect {
        rect,
        radius: 0.45 * h,
        sigma: 0.11 * h,
        alpha,
    };
    pool.is_visible().then_some(pool)
}

/// Fades a premultiplied cluster frame out at its own edges: from 68% of its drawn half-width
/// and 60% of its half-height to nothing at its bounds (a mock of a dash drawn with soft ends).
fn fade_edges(img: &mut RgbaImage) {
    let (w, h) = (img.width as usize, img.height as usize);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if img.pixels[(y * w + x) * 4 + 3] > 4 {
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (cx, cy) = (0.5 * (x0 + x1) as f32, 0.5 * (y0 + y1) as f32);
    let (hw, hh) = (0.5 * (x1 - x0) as f32 + 1.0, 0.5 * (y1 - y0) as f32 + 1.0);
    let smooth = |e0: f32, e1: f32, v: f32| {
        let t = ((v - e0) / (e1 - e0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    for y in y0..=y1 {
        let v = ((y as f32 - cy) / hh).abs();
        let fy = 1.0 - smooth(0.60, 1.0, v);
        for x in x0..=x1 {
            let u = ((x as f32 - cx) / hw).abs();
            let m = fy * (1.0 - smooth(0.68, 1.0, u));
            for c in &mut img.pixels[(y * w + x) * 4..(y * w + x) * 4 + 4] {
                *c = (f32::from(*c) * m).round() as u8;
            }
        }
    }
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
        seat: None,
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
    // TJX, 2026-12-15: "the mbux fit in so badly they should be seamless and nice maybe gradient
    // off not just like that". Now, a soft black seat under the dash, and the seat with the dash's
    // own edges fading off (a mock: the edge fade is applied to the finished dash frame).
    let mbux = dir.join("mbux");
    fs::create_dir_all(&mbux)?;
    for (theme, h) in [
        (ClusterTheme::AmgMbuxSuperscreen, 40.0),
        (ClusterTheme::AmgMbuxSupersport, 90.0),
    ] {
        let cfg = frosted(h);
        let (x, y, w, hh) = VIEW;
        let save = |img: &RgbaImage, name: &str, written: &mut Vec<String>| -> Result<()> {
            let file = mbux.join(format!("{theme:?}_{name}.png"));
            img.crop(x, y, w, hh).downsample(2).save_png(&file)?;
            written.push(file.display().to_string());
            Ok(())
        };
        ctx.seat = None;
        let now = super::osd::over_image(&ctx.frame(&cfg, Some(theme), 30)?, &bg);
        save(&now, "a_now", &mut written)?;
        ctx.seat = Some(0.92);
        let seat = super::osd::over_image(&ctx.frame(&cfg, Some(theme), 30)?, &bg);
        save(&seat, "b_seat", &mut written)?;
        // The plate and the seat without the dash, then the dash alone (scrim off), faded.
        let base = super::osd::over_image(&ctx.frame(&cfg, None, 0)?, &bg);
        ctx.seat = None;
        let alone = AppConfig {
            oem_dash_opaque_pct: 0,
            ..cfg.clone()
        };
        let mut dash = ctx.frame(&alone, Some(theme), 30)?;
        fade_edges(&mut dash);
        save(&super::osd::over_image(&dash, &base), "c_seat_fade", &mut written)?;
        let plate_only = super::osd::over_image(&ctx.frame(&cfg, None, 0)?, &bg);
        save(&super::osd::over_image(&dash, &plate_only), "d_fade", &mut written)?;
    }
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
