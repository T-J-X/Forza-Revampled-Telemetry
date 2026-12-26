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
use super::save::{self, Saver};
use super::{Result, DT, H, MAX_GLYPH_PASSES, W};
use fh6_clusters::binnacle;
use fh6_clusters::placement;
use fh6_clusters::registry;
use fh6_clusters::review::{DriveContext, Driver, ReviewState, STATES};
use fh6_core::{AppConfig, ClusterTheme, GaugeShape, ScrimFit, ScrimStyle};
use fh6_gpu::GpuContext;
use fh6_kit::scrim::{self, Wash};
use fh6_kit::testing::{Offscreen, RgbaImage, OFFSCREEN_FORMAT};
use fh6_kit::{
    vec2, Color, Family, Gradient, ImagePaint, Kit, Layout, Logo, Painter, Palette, Piece, Rect, Shadow, Shape, Stroke,
    Tokens, Vec2, View,
};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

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
    /// How the carbon plate is lit.
    look: scrim::PlateLook,
    /// Housing r2: the dash drawn in its housing (placement A or B).
    r2: Option<R2Frame>,
    /// The review state the dash is driven with.
    state: ReviewState,
    saver: Saver,
}

impl Ctx<'_> {
    /// One kit frame: scrim + wash, then (optionally) a kit cluster warmed up on `state`.
    fn frame(&mut self, cfg: &AppConfig, cluster: Option<ClusterTheme>, frames: u32) -> Result<RgbaImage> {
        let theme = cluster.unwrap_or(cfg.cockpit_hud_style);
        let own = placement::layout(theme, cfg, self.tokens, View::Cockpit, (W, H));
        // Set into the car's binnacle where the app would; housing r2 has its own places.
        let placed = match cluster {
            Some(theme) if self.r2.is_none() => binnacle::place(theme, cfg, own),
            _ => binnacle::Placed::at(own),
        };
        let base = placed.layout;
        let layout = match self.r2 {
            Some(r) if !r.column => Layout::centered(r.placed.anchor, r.placed.scale, (W, H)),
            _ => base,
        };
        let cover = placement::scrim(theme, cfg, self.tokens, View::Cockpit, (W, H));
        let mut fit = placed.scrim(scrim::pinned(cover, &base));
        if let Some(r) = self.r2.filter(|r| !r.column) {
            // Reference px map 1:1 to the target through the dash's own layout.
            fit.cluster_origin = (r.placed.anchor.x, r.placed.anchor.y);
            fit.cluster_scale = r.placed.scale;
        }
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
            let drive = DriveContext {
                config: cfg,
                palette: &palette,
                tokens: self.tokens,
                fonts: self.kit.font_choice(None),
                logo: self.logo,
                view: View::Cockpit,
                limiter_style: cfg.limiter_style,
            };
            Driver::new().settle(c.as_mut(), &self.state, &drive, frames, DT);
        }
        // The soft black under the frame, as the overlay draws it; without a cluster there is no
        // wheel-void pool.
        let cap = cluster.map_or(0.0, |theme| placed.void_cap(theme));
        self.kit.set_pools(scrim::pools(&fit, &layout, cap).as_slice());
        let mut img = None;
        // Glyphs queued on one frame appear on the next: repeat until every glyph is in the atlas.
        for _ in 0..MAX_GLYPH_PASSES {
            {
                let mut p = self.kit.begin_frame(&layout);
                let look = self.look;
                match self.r2 {
                    Some(r) => {
                        scrim::draw_wash(&mut p, &fit, wash);
                        p.scoped(|p| {
                            p.transform(&scrim::reference_to_local(&fit));
                            housing(p, &r, &fit, look);
                        });
                        if let (Some(c), Some(inv)) = (built.as_ref(), layout.transform().inverse()) {
                            let s = layout.scale.max(1e-3);
                            let clip = r.placed.clip;
                            let local = Rect::from_points(inv.apply(clip.min), inv.apply(clip.max));
                            p.scoped(|p| {
                                p.clip(local, r.placed.clip_radius / s);
                                c.draw(p, &layout);
                            });
                        }
                    }
                    None => {
                        scrim::draw_scrim_with(&mut p, &fit, look, placed.seat.as_ref());
                        scrim::draw_wash(&mut p, &fit, wash);
                        if let Some(seat) = placed.seat.as_ref() {
                            scrim::draw_seat(&mut p, seat, look);
                        }
                        if let Some(c) = built.as_ref() {
                            c.draw(&mut p, &layout);
                        }
                    }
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
            if self.kit.scene().missing_glyph_count() == 0 {
                break;
            }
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
        // The review's cockpit photo is the reference car's.
        oem_gauge_shapes: fh6_core::Stencil::reference_plate(),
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
        r2: None,
        state: STATES[1],
        saver: Saver::new()?,
    };
    for pct in OPACITIES {
        let img = ctx.frame(&config(pct, 0.0, 1.0), None, 0)?;
        let path = out.join(format!("Scrim/OemScrim_{pct}pct.png"));
        ctx.saver.save(move || save::png(&img.over([0, 0, 0]), &path))?;
    }
    // The plate styles at full strength, with a cluster on top as it would sit.
    for (style, stem) in [
        (ScrimStyle::CarbonGloss, "carbon_gloss"),
        (ScrimStyle::CarbonFrosted, "carbon_frosted"),
        (ScrimStyle::CarbonShadow, "carbon_shadow"),
        (ScrimStyle::BlackOled, "black_oled"),
        (ScrimStyle::SoftShadow, "soft_shadow"),
    ] {
        let cfg = AppConfig {
            oem_dash_style: style,
            ..config(100, 0.0, 1.0)
        };
        for (cluster, frames, end) in [(None, 0, ""), (Some(ClusterTheme::LiquidGlass), 30, "_LiquidGlass")] {
            let img = ctx.frame(&cfg, cluster, frames)?;
            let path = out.join(format!("Scrim/OemScrim_{stem}{end}.png"));
            ctx.saver.save(move || save::png(&img.over([0, 0, 0]), &path))?;
        }
    }
    ctx.saver.finish()?;
    Ok(())
}

/// Renders, saves (full, crop, thumb) and adds a gallery card.
#[allow(clippy::too_many_arguments)]
fn shoot(
    ctx: &mut Ctx<'_>,
    dir: &Path,
    bg: &Arc<RgbaImage>,
    cfg: &AppConfig,
    theme: ClusterTheme,
    stem: &str,
    caption: &str,
    frames: u32,
    cards: &mut String,
) -> Result<()> {
    let overlay = ctx.frame(cfg, Some(theme), frames)?;
    let layout = placement::layout(theme, cfg, ctx.tokens, View::Cockpit, (W, H));
    let origin = layout.to_target(fh6_kit::vec2(0.0, -75.0));
    let (cx, cy) = (origin.x.max(0.0) as u32, origin.y.max(0.0) as u32);
    let bg = Arc::clone(bg);
    let [full, crop_path, thumb] = ["", "_crop", "_thumb"].map(|part| dir.join(format!("{stem}{part}.png")));
    ctx.saver.save(move || {
        let shown = composite(&overlay, &bg);
        save::png(&shown, &full)?;
        let crop = shown.crop(
            cx.saturating_sub(1000),
            cy.saturating_sub(620).min(H - 1125),
            2000,
            1125,
        );
        save::png(&crop, &crop_path)?;
        save::png(&crop.downsample(2), &thumb)
    })?;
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
    let bg = Arc::new(background(root, "cockpit_with_wheel.jpg")?);
    let low_seat = Arc::new(background(root, "target_wide_cockpit_fov.jpg")?);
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
        r2: None,
        state: STATES[1],
        saver: Saver::new()?,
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
    ctx.saver.finish()?;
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

/// Housing r2, placement A (TJX, 2026-12-15: "i think we can do way better so research this"):
/// the dash becomes the car's cluster. One panel fills the binnacle under the car's own hood (it
/// reaches the hood's inner walls and its top follows the lip, the plate's Arch), the screen is
/// #000000 dead-front glass and the dash is scaled to the opening. The finish is the family's
/// (Lead · Design, 2026-12-15). A study for the board; nothing here reaches the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Finish {
    /// Motorsport: carbon, Dzus at the panel's corners.
    Race,
    /// Supercar and Hypercar: forged carbon, bonded, no fasteners.
    Bonded,
    /// Dead-front black glass (Apple Vision, ADAS, Sci-Fi, Abstract, Psychedelic, MBUX).
    Glass,
    /// Liquid Glass: a frameless smoked field with a 2 px lit chamfer.
    Smoked,
    /// Retro: the period's cowl (grained black ABS).
    Retro,
}

fn finish_of(theme: ClusterTheme) -> Finish {
    use fh6_clusters::catalog::Category;
    let mbux = matches!(
        theme,
        ClusterTheme::AmgMbuxSupersport | ClusterTheme::AmgMbuxSuperscreen
    );
    match fh6_clusters::catalog::entry(theme).map(|e| e.category) {
        Some(Category::Motorsport) => Finish::Race,
        Some(Category::Supercar) if mbux => Finish::Glass,
        Some(Category::Supercar | Category::Hypercar) => Finish::Bonded,
        Some(Category::LiquidGlass) => Finish::Smoked,
        Some(Category::Retro) => Finish::Retro,
        _ => Finish::Glass,
    }
}

/// Dashes that draw their own unit (a DDU case, a VFD bezel, Valkyrie's forged face with its
/// knurled rotaries): the cut follows the unit, and the unit's own rim is the cut's edge.
fn own_unit(theme: ClusterTheme) -> bool {
    matches!(
        theme,
        ClusterTheme::BoschDdu | ClusterTheme::RetroCyber | ClusterTheme::ValkyrieLmp1
    )
}

/// Placement B's corner radius (4K px).
const PANEL_RADIUS: f32 = 28.0;

/// Clear glass round the dash's drawn content (4K px).
const CLEAR: f32 = 20.0;
/// How far the panel reaches past the plate's sides, to the hood's inner walls (GT-R, 4K px).
const HOOD_REACH: f32 = 60.0;
/// The carbon or cowl round a cut (4K px).
const WALL: f32 = 24.0;
/// The race panel's wall: wide enough for the Dzus to sit clear of the window (4K px).
const RACE_WALL: f32 = 32.0;
/// How far a Dzus sits in from the race panel's edge (4K px).
const DZUS_INSET: f32 = 18.0;

/// The wall round the cut for a finish.
fn wall_of(finish: Finish) -> f32 {
    match finish {
        Finish::Glass | Finish::Smoked => 0.0,
        Finish::Race => RACE_WALL,
        Finish::Bonded | Finish::Retro => WALL,
    }
}
/// The size floor (Lead · Design, 2026-12-15): the gear's cap height at 4K.
const GEAR_FLOOR_PX: f32 = 72.0;
/// The speed figure's floor at 4K. Lead · Design set 22 px for every live figure; the blur gate
/// then failed VisionSpatialGlass's speed at 28 px (3.8:1 for 4.5:1) and passed every speed of
/// 37 px and up, so the primary figure gets 36 px. Secondary figures (boost, g, hp, shift) are
/// reported on the board, not enforced: several are under 22 px at the dash's own scale 1.
const SPEED_FLOOR_PX: f32 = 36.0;
/// How far the panel may reach from the column's centre line before it meets the vent on the
/// left (x 1460) and the centre screen on the right (x 2380) of the GT-R frame (4K px).
const CABIN_HALF: f32 = 450.0;
/// The panel's smooth union of lip and body.
const PANEL_FUSE: f32 = 24.0;

/// The gear's cap height and the speed figures' height of each dash at scale 1 (4K px), measured
/// on 2026-12-15 from the kit's own renders of each dash alone (a connected-component scan of the
/// glyphs, checked by eye). For the size floor only; a dash missing here gets no floor.
fn glyphs_at_1(theme: ClusterTheme) -> Option<(f32, f32)> {
    Some(match theme {
        ClusterTheme::AmgMbuxSuperscreen => (112.0, 64.0),
        ClusterTheme::AmgMbuxSupersport => (150.0, 78.0),
        ClusterTheme::BoschDdu => (132.0, 60.0),
        ClusterTheme::Gt7CockpitPro => (120.0, 85.0),
        ClusterTheme::Gt7HoodPro => (72.0, 51.0),
        ClusterTheme::LiquidGlass => (178.0, 114.0),
        ClusterTheme::PorscheAnalog => (102.0, 69.0),
        ClusterTheme::RetroCyber => (164.0, 130.0),
        ClusterTheme::TeslaAdas => (160.0, 98.0),
        ClusterTheme::ValkyrieLmp1 => (168.0, 106.0),
        ClusterTheme::VisionSpatialGlass => (236.0, 66.0),
        _ => return None,
    })
}

/// The binnacle opening under the hood, from the fitted plate (reference px).
#[derive(Debug, Clone, Copy)]
struct Binnacle {
    /// The lip's centre, its centre-line radius and half width (the plate's grown Arch).
    centre: Vec2,
    r: f32,
    w: f32,
    x0: f32,
    x1: f32,
    /// The plate's bottom: the panel always covers the factory dials.
    plate_bottom: f32,
}

impl Binnacle {
    fn of(fit: &ScrimFit) -> Option<Self> {
        let (mut arch, mut body) = (None, None);
        for shape in fit.stencil.shapes() {
            match *shape {
                GaugeShape::Arch { cx, cy, r, w, .. } => arch = Some((vec2(cx, cy), r, w)),
                GaugeShape::RoundRect { x0, x1, y1, .. } => body = Some((x0, x1, y1)),
                GaugeShape::Circle { .. } => {}
            }
        }
        let ((centre, r, w), (x0, x1, y1)) = (arch?, body?);
        Some(Self {
            centre,
            r,
            w,
            x0: x0 - HOOD_REACH,
            x1: x1 + HOOD_REACH,
            plate_bottom: y1,
        })
    }

    /// The panel's top at `x`: the lip's outer edge.
    fn top(&self, x: f32) -> f32 {
        let ro = self.r + self.w;
        let dx = x - self.centre.x;
        self.centre.y - (ro * ro - dx * dx).max(0.0).sqrt()
    }

    /// The panel: the lip's band over a body down to `bottom`.
    fn pieces(&self, bottom: f32) -> [Piece; 2] {
        let half = 0.5 * (self.x1 - self.x0);
        let a = ((half - self.w) / self.r).clamp(0.0, 1.0).asin();
        let arc = Piece::arc(
            self.centre,
            self.r,
            2.0 * self.w,
            -std::f32::consts::FRAC_PI_2 - a,
            2.0 * a,
        );
        let side = self.top(self.x0) + self.w;
        let body = Piece::round_rect(Rect::from_points(vec2(self.x0, side), vec2(self.x1, bottom)), 24.0);
        [arc, body]
    }
}

/// Where the screen goes and how large the dash is drawn (reference px = target px at 4K).
#[derive(Debug, Clone, Copy)]
struct Placed {
    /// The dash's scale and where its local origin lands.
    scale: f32,
    anchor: Vec2,
    /// What the dash is clipped to (the glass, or the cut round its own unit).
    clip: Rect,
    clip_radius: f32,
    /// The cut in the carbon or cowl (carbon and cowl only).
    cut: Rect,
    cut_radius: f32,
    /// The panel's bottom.
    bottom: f32,
    /// Placement B's panel on the column (fused with the plate).
    panel: Rect,
    /// The whole housing's bounds.
    outer: Rect,
    /// The dash draws its own unit: no lip of the housing's at the cut.
    own: bool,
}

#[derive(Debug, Clone, Copy)]
struct R2Frame {
    finish: Finish,
    bin: Binnacle,
    placed: Placed,
    /// Placement B: the dash at today's size and place, its panel and the plate one piece.
    column: bool,
}

/// The union of two bounds.
fn union(a: Option<Rect>, b: Option<Rect>) -> Option<Rect> {
    match (a, b) {
        (Some(a), Some(b)) => Some(Rect::from_points(
            vec2(a.min.x.min(b.min.x), a.min.y.min(b.min.y)),
            vec2(a.max.x.max(b.max.x), a.max.y.max(b.max.y)),
        )),
        (a, None) => a,
        (None, b) => b,
    }
}

/// Placement B: the dash stays at today's size and place on the column; one panel round it,
/// fused with the plate into one part.
fn place_b(bin: &Binnacle, layout: &Layout, finish: Finish, content: Rect, unit: Option<Rect>) -> Placed {
    let glass = matches!(finish, Finish::Glass | Finish::Smoked);
    let wall = wall_of(finish);
    let t = layout.transform();
    let to_px = |r: Rect| Rect::from_points(t.apply(r.min), t.apply(r.max));
    let window = to_px(content).expand(CLEAR);
    let (cut, cut_radius) = match unit {
        Some(u) => (to_px(u).expand(3.0), 40.0 * layout.scale),
        None => (window, 16.0),
    };
    let panel = window.expand(wall);
    let top = bin.top(bin.centre.x);
    let outer = Rect::from_points(
        vec2(panel.min.x.min(bin.x0 + HOOD_REACH), top),
        vec2(panel.max.x.max(bin.x1 - HOOD_REACH), panel.max.y),
    );
    Placed {
        scale: layout.scale,
        anchor: layout.anchor,
        clip: if glass { window } else { cut },
        clip_radius: if glass { PANEL_RADIUS } else { cut_radius },
        cut,
        cut_radius,
        bottom: panel.max.y,
        panel,
        outer,
        own: unit.is_some(),
    }
}

/// Scales the dash's drawn `content` (local units at scale 1) into the binnacle; `unit` is the
/// bounds of the dash's own unit, when it draws one.
fn place_a(bin: &Binnacle, finish: Finish, content: Rect, unit: Option<Rect>, floor: f32) -> (Binnacle, Placed) {
    let glass = matches!(finish, Finish::Glass | Finish::Smoked);
    let wall = wall_of(finish);
    let cx = 0.5 * (bin.x0 + bin.x1);
    let width = content.width().max(1.0);
    let fit = (bin.x1 - bin.x0 - 2.0 * (wall + CLEAR)) / width;
    let most = (2.0 * (CABIN_HALF - wall - CLEAR)) / width;
    // Fit the binnacle; grow past the hood's walls (A-wide) only as far as the size floor needs,
    // and never into the vent or the centre screen.
    let scale = fit.max(floor).min(most).min(1.0);
    let half = (0.5 * width * scale + CLEAR + wall).max(0.5 * (bin.x1 - bin.x0));
    let bin = Binnacle {
        x0: cx - half,
        x1: cx + half,
        ..*bin
    };
    let (wx0, wx1) = (bin.x0 + wall, bin.x1 - wall);
    let (cw, ch) = (content.width() * scale, content.height() * scale);
    let top = if glass {
        bin.top(cx - 0.5 * cw).max(bin.top(cx + 0.5 * cw)) + CLEAR
    } else {
        bin.top(wx0 + 16.0) + 8.0 + CLEAR
    };
    let anchor = vec2(cx - 0.5 * cw - content.min.x * scale, top - content.min.y * scale);
    let window = if glass {
        Rect::from_points(
            vec2(cx - 0.5 * cw - CLEAR, top - CLEAR),
            vec2(cx + 0.5 * cw + CLEAR, top + ch + CLEAR),
        )
    } else {
        Rect::from_points(vec2(wx0, top - CLEAR), vec2(wx1, top + ch + CLEAR))
    };
    let (cut, cut_radius) = match unit {
        Some(u) => (
            Rect::from_points(u.min * scale + anchor, u.max * scale + anchor).expand(3.0),
            40.0 * scale,
        ),
        None => (window, 16.0),
    };
    let clip = if glass { window } else { cut };
    let clip_radius = if glass { 0.0 } else { cut_radius };
    let bottom = (window.max.y + wall).max(bin.plate_bottom);
    let outer = Rect::from_points(vec2(bin.x0, bin.top(cx)), vec2(bin.x1, bottom));
    (
        bin,
        Placed {
            scale,
            anchor,
            clip,
            clip_radius,
            cut,
            cut_radius,
            bottom,
            panel: outer,
            outer,
            own: unit.is_some(),
        },
    )
}

fn grey(v: f32) -> Color {
    Color::linear(v, v, v, 1.0)
}

fn shade(a: f32) -> Color {
    Color::linear(0.0, 0.0, 0.0, a)
}

/// The housing and its screen, in reference px (under the dash).
fn housing(p: &mut Painter<'_>, r: &R2Frame, fit: &ScrimFit, look: scrim::PlateLook) {
    let bin = &r.bin;
    let mut pieces: Vec<Piece> = Vec::new();
    let smooth = if r.column {
        let (plate, n) = scrim::plate_pieces(&fit.stencil);
        pieces.extend_from_slice(&plate[..n]);
        pieces.push(Piece::round_rect(r.placed.panel, PANEL_RADIUS));
        PANEL_FUSE
    } else {
        pieces.extend_from_slice(&bin.pieces(r.placed.bottom));
        PANEL_FUSE
    };
    let panel = Shape::Blob {
        pieces: &pieces,
        smooth,
    };
    let o = r.placed.outer;
    let top = o.min.y;
    let side = bin.top(bin.x0);
    // Seated in the cabin: a contact shadow on the column under the part, and the dark gap
    // round it. The light comes from the windscreen above, so nothing falls on the face.
    p.shadow(&panel, Shadow::new(vec2(0.0, 8.0), 9.0, shade(0.5)));
    p.shadow(&panel, Shadow::new(vec2(0.0, 24.0), 30.0, shade(0.28)));
    p.stroke(&panel, shade(0.8), Stroke::outer(3.0));
    let glass = matches!(r.finish, Finish::Glass | Finish::Smoked);
    match r.finish {
        Finish::Glass | Finish::Smoked => p.fill(&panel, Color::BLACK),
        Finish::Race | Finish::Bonded => {
            let cabin = scrim::cabin_light(fit.cowl_luma);
            if let Some(body) = p.images().scrim_plates().frosted {
                let tile_side = scrim::PLATE_TILE * p.device_px();
                let tile = Rect::from_xywh(o.min.x, o.min.y, tile_side, tile_side);
                p.fill(&panel, scrim::face_paint(body, tile, look.light(o.min, o.max), cabin));
            } else {
                p.fill(&panel, grey(scrim::FLAT_FACE * cabin));
            }
        }
        Finish::Retro => {
            // Grained black ABS: dark, with a broad soft sheen across the crown.
            let g = Gradient::linear(vec2(o.min.x, top), vec2(o.min.x, top + 150.0))
                .stop(0.0, grey(0.022))
                .stop(1.0, grey(0.0105));
            p.fill(&panel, g);
        }
    }
    // One light: the windscreen above. Every edge is lit from the top and falls off downwards.
    if glass {
        // The cover glass's roll-off: the side edges catch the side glass and the windscreen as
        // a thin line that fades towards the bottom; nothing on the face.
        let peak = if r.finish == Finish::Smoked { 0.05 } else { 0.07 };
        let g = Gradient::linear(vec2(o.min.x, side), vec2(o.min.x, o.max.y))
            .stop(0.0, grey(peak))
            .stop(0.5, grey(peak * 0.4))
            .stop(1.0, grey(peak * 0.12));
        p.stroke(&panel, g, Stroke::inner(2.0));
    } else {
        // The machined edge.
        let e = look.edge.clamp(0.0, scrim::PLATE_EDGE_LIGHT);
        let edge = Gradient::linear(vec2(o.min.x, top), vec2(o.min.x, o.max.y))
            .stop(0.0, grey(e))
            .stop(0.3, grey(e * 0.35))
            .stop(1.0, grey(e * 0.12));
        p.stroke(&panel, edge, Stroke::inner(2.0));
    }
    if !r.column {
        // The car's hood shades the top of the panel (under the data: black on black on glass).
        let hood = Gradient::linear(vec2(o.min.x, top), vec2(o.min.x, top + 70.0))
            .stop(0.0, shade(0.55))
            .stop(1.0, shade(0.0));
        p.fill(&panel, hood);
    }
    if glass {
        // The glass's top edge: the light that reaches under the hood, along the lip only.
        let (width, peak) = if r.finish == Finish::Smoked {
            (2.0, 0.055)
        } else {
            (3.0, 0.072)
        };
        let g = Gradient::linear(vec2(o.min.x, top), vec2(o.min.x, side + 14.0))
            .stop(0.0, grey(peak))
            .stop(1.0, grey(peak * 0.15));
        p.scoped(|p| {
            p.clip(
                Rect::from_points(vec2(o.min.x - 4.0, top - 4.0), vec2(o.max.x + 4.0, side + 14.0)),
                0.0,
            );
            p.stroke(&panel, g, Stroke::inner(width));
        });
    } else {
        let cut = Shape::round_rect(r.placed.cut, r.placed.cut_radius);
        if !r.placed.own {
            // The cut: a 45-degree chamfer down to the glass; its lower lip turns up to the light.
            let c = r.placed.cut;
            let lip = Gradient::linear(vec2(c.min.x, c.min.y), vec2(c.min.x, c.max.y + 8.0))
                .stop(0.0, grey(0.0035))
                .stop(0.7, grey(0.006))
                .stop(1.0, grey(0.05));
            p.stroke(&cut, lip, Stroke::outer(8.0));
        }
        p.fill(&cut, Color::BLACK);
    }
    if r.finish == Finish::Race {
        if let Some(dzus) = p.images().scrim_plates().dzus {
            let size = vec2(scrim::FASTENER, scrim::FASTENER);
            let centres = if r.column {
                scrim::fastener_centres(&pieces, smooth, |_| f32::MAX).map(|(c, _)| c)
            } else {
                let (x0, x1) = (bin.x0 + DZUS_INSET, bin.x1 - DZUS_INSET);
                [
                    vec2(x0, bin.top(x0) + DZUS_INSET + 6.0),
                    vec2(x1, bin.top(x1) + DZUS_INSET + 6.0),
                    vec2(x0, r.placed.bottom - DZUS_INSET),
                    vec2(x1, r.placed.bottom - DZUS_INSET),
                ]
            };
            for c in centres {
                let rr = Rect::from_center_size(c, size);
                p.fill(&Shape::rect(rr), ImagePaint::new(dzus, rr));
            }
        }
    }
}

/// The bounds (local units) of a dash's pixels above `alpha`, from a frame of the dash alone.
fn drawn_bounds(img: &RgbaImage, layout: &Layout, alpha: u8) -> Option<Rect> {
    let (w, h) = (img.width as usize, img.height as usize);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if img.pixels[(y * w + x) * 4 + 3] > alpha {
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

/// Hands the picture `make` returns to the workers and notes its file in `written`.
fn put(
    saver: &Saver,
    written: &mut Vec<String>,
    file: PathBuf,
    make: impl FnOnce() -> RgbaImage + Send + 'static,
) -> Result<()> {
    written.push(file.display().to_string());
    saver.save(move || save::png(&make(), &file))?;
    Ok(())
}

/// The Scrim v3 carbon plate over a game frame (`--fit --backdrop PNG`): the shipped look alone and
/// under every shipped dash, and the raw layers of the housing study
/// → `Scrim/plate/<name>.png` and a 1:1 crop of the binnacle.
pub fn plates_over(
    gpu: &GpuContext,
    kit: &mut Kit,
    tokens: &Tokens,
    assets: Option<&Path>,
    backdrop: &RgbaImage,
    out: &Path,
) -> Result<Vec<String>> {
    let bg = Arc::new(super::osd::fit_backdrop(backdrop));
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
        r2: None,
        state: STATES[1],
        saver: Saver::new()?,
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
    // A housed dash: its 1:1 crop, and the whole view at half size where `view` names a file.
    let housed = |ctx: &Ctx<'_>, written: &mut Vec<String>, img: RgbaImage, close: PathBuf, view: Option<PathBuf>| {
        written.push(close.display().to_string());
        written.extend(view.as_ref().map(|file| file.display().to_string()));
        let bg = Arc::clone(&bg);
        ctx.saver.save(move || {
            let shown = super::osd::over_image(&img, &bg);
            save::png(&shown.crop(1180, 1250, 1500, 850), &close)?;
            let (x, y, w, h) = VIEW;
            view.map_or(Ok(()), |file| save::png(&shown.crop(x, y, w, h).downsample(2), &file))
        })
    };
    let mut shoot = |ctx: &mut Ctx<'_>, file: PathBuf, cfg: &AppConfig, cluster: Option<ClusterTheme>| -> Result<()> {
        let (img, bg) = (ctx.frame(cfg, cluster, 30)?, Arc::clone(&bg));
        put(&ctx.saver, &mut written, file, move || {
            let (x, y, w, h) = VIEW;
            super::osd::over_image(&img, &bg).crop(x, y, w, h).downsample(2)
        })
    };
    ctx.look = PlateLook::DEFAULT;
    shoot(&mut ctx, dir.join("00_stock.png"), &config(0, 0.0, 1.0), None)?;
    shoot(&mut ctx, dir.join("01_plate.png"), &frosted(0.0), None)?;
    {
        let (img, bg) = (ctx.frame(&frosted(0.0), None, 0)?, Arc::clone(&bg));
        let path = dir.join("01_plate_crop.png");
        ctx.saver.save(move || {
            let shown = super::osd::over_image(&img, &bg);
            save::png(&shown.crop(1380, 1180, 1080, 640), &path)
        })?;
    }
    // The shipped dashes only (the rest still draw the under-construction scaffold).
    let built = fh6_clusters::registry::REGISTRY
        .iter()
        .filter(|e| fh6_clusters::catalog::is_shipped(e.theme));
    for (i, entry) in built.enumerate() {
        let h = HEIGHTS[i % HEIGHTS.len()];
        let file = dashes.join(format!("{:02}_{:?}_h{:+.0}.png", i + 1, entry.theme, h));
        shoot(&mut ctx, file, &frosted(h), Some(entry.theme))?;
    }
    // Housing r2 (TJX, 2026-12-15: "i think we can do way better so research this"): the raw
    // layers the r2 housing study composites, at full 4K. Each shipped dash before (as the
    // `dashes/` frames draw it, full size), the plate alone, and each dash alone with no scrim, no
    // pool and no refracted world (premultiplied RGBA).
    let r2 = dir.join("r2");
    fs::create_dir_all(&r2)?;
    let shipped: Vec<_> = fh6_clusters::registry::REGISTRY
        .iter()
        .filter(|e| fh6_clusters::catalog::is_shipped(e.theme))
        .map(|e| e.theme)
        .collect();
    for (i, theme) in shipped.iter().enumerate() {
        let h = HEIGHTS[i % HEIGHTS.len()];
        let (img, bg) = (ctx.frame(&frosted(h), Some(*theme), 30)?, Arc::clone(&bg));
        let file = r2.join(format!("before_{theme:?}_h{h:+.0}.png"));
        put(&ctx.saver, &mut written, file, move || {
            super::osd::over_image(&img, &bg)
        })?;
    }
    super::osd::clear_backing(ctx.kit);
    let bare = AppConfig {
        void_pool_pct: 0,
        ..frosted(0.0)
    };
    let img = ctx.frame(&bare, None, 0)?;
    put(&ctx.saver, &mut written, r2.join("plate_alone.png"), move || img)?;
    let alone = AppConfig {
        oem_dash_opaque_pct: 0,
        ..bare
    };
    for theme in &shipped {
        let img = ctx.frame(&alone, Some(*theme), 30)?;
        let file = r2.join(format!("alone_{theme:?}.png"));
        put(&ctx.saver, &mut written, file, move || img)?;
    }
    // The dashes with a housing option, drawn the other way: Valkyrie's own slab off (the panel
    // houses it), the MBUX dashes' 12.3-inch slab on (AHP6's driver option).
    for (theme, on) in [
        (ClusterTheme::ValkyrieLmp1, false),
        (ClusterTheme::AmgMbuxSupersport, true),
        (ClusterTheme::AmgMbuxSuperscreen, true),
    ] {
        let mut cfg = alone.clone();
        fh6_clusters::housing::set(&mut cfg, theme, on);
        let file = r2.join(format!("alone_{theme:?}_housing_{}.png", if on { "on" } else { "off" }));
        let img = ctx.frame(&cfg, Some(theme), 30)?;
        put(&ctx.saver, &mut written, file, move || img)?;
    }
    // Placement A drawn by the kit: every shipped dash scaled into the binnacle under the hood;
    // placement B: today's size and place, the panel and the plate one part. Gt7HoodPro is a
    // hood-view dash with no plate (Lead · Design, 2026-12-15).
    let bare = frosted(0.0);
    let fit0 = placement::scrim(bare.cockpit_hud_style, &bare, ctx.tokens, View::Cockpit, (W, H));
    if let Some(bin) = Binnacle::of(&fit0) {
        let kit_a = r2.join("kitA");
        let kit_b = r2.join("kitB");
        fs::create_dir_all(&kit_a)?;
        fs::create_dir_all(&kit_b)?;
        let mut sizes = String::new();
        let looks = [(STATES[1], 30, 40), (STATES[2], 30, 120), (STATES[3], 30, 120)];
        for theme in shipped.iter().filter(|t| **t != ClusterTheme::Gt7HoodPro) {
            let cfg = AppConfig {
                void_pool_pct: 0,
                ..frosted(0.0)
            };
            let lone = AppConfig {
                oem_dash_opaque_pct: 0,
                ..cfg.clone()
            };
            let layout = placement::layout(*theme, &lone, ctx.tokens, View::Cockpit, (W, H));
            // What the dash draws in cruise, at the redline and drifting: the window holds all.
            let (mut content, mut unit) = (None, None);
            ctx.r2 = None;
            for (state, frames, alpha) in looks {
                ctx.state = state;
                let dash = ctx.frame(&lone, Some(*theme), frames)?;
                content = union(content, drawn_bounds(&dash, &layout, alpha));
                if own_unit(*theme) {
                    unit = union(unit, drawn_bounds(&dash, &layout, 200));
                }
            }
            let Some(content) = content else {
                continue;
            };
            let finish = finish_of(*theme);
            let glyphs = glyphs_at_1(*theme);
            let floor = glyphs.map_or(0.0, |(gear, figure)| {
                (GEAR_FLOOR_PX / gear).max(SPEED_FLOOR_PX / figure)
            });
            let (wide, placed) = place_a(&bin, finish, content, unit, floor);
            let (gear, figure) = glyphs.map_or((0.0, 0.0), |(g, f)| (g * placed.scale, f * placed.scale));
            sizes.push_str(&format!(
                "{theme:?}\t{finish:?}\tscale {:.3}\tgear {gear:.0} px\tspeed {figure:.0} px\tpanel x {:.0}-{:.0}\t{}\n",
                placed.scale,
                wide.x0,
                wide.x1,
                if wide.x1 - wide.x0 > bin.x1 - bin.x0 + 0.5 { "A-wide" } else { "A" },
            ));
            ctx.r2 = Some(R2Frame {
                finish,
                bin: wide,
                placed,
                column: false,
            });
            for (state, frames, _) in looks {
                ctx.state = state;
                let img = ctx.frame(&cfg, Some(*theme), frames)?;
                let close = kit_a.join(format!("A_{theme:?}_{}_1to1.png", state.name));
                let view = (state == STATES[1]).then(|| kit_a.join(format!("A_{theme:?}_view.png")));
                housed(&ctx, &mut written, img, close, view)?;
            }
            let placed = place_b(&bin, &layout, finish, content, unit);
            ctx.r2 = Some(R2Frame {
                finish,
                bin,
                placed,
                column: true,
            });
            ctx.state = STATES[1];
            let img = ctx.frame(&cfg, Some(*theme), 30)?;
            let close = kit_b.join(format!("B_{theme:?}_1to1.png"));
            let view = kit_b.join(format!("B_{theme:?}_view.png"));
            housed(&ctx, &mut written, img, close, Some(view))?;
            ctx.r2 = None;
        }
        ctx.state = STATES[1];
        let file = kit_a.join("sizes.tsv");
        fs::write(&file, sizes)?;
        written.push(file.display().to_string());
    }
    super::osd::clear_backing(ctx.kit);
    drop(world);
    ctx.saver.finish()?;
    Ok(written)
}

/// The dashes each plate option is shown under: race carbon, black glass and the Liquid Glass
/// field (the glass bends whatever the plate lets through).
const STUDY_DASHES: [ClusterTheme; 3] = [
    ClusterTheme::BoschDdu,
    ClusterTheme::AmgMbuxSupersport,
    ClusterTheme::LiquidGlass,
];
/// The study's crop of the 4K frame for a car shown with the dashes: the binnacle and the
/// steering-wheel delete below it.
const STUDY_CROP: (u32, u32, u32, u32) = (960, 1000, 1920, 1160);

/// The crop round a car's plates alone: both stencils' bounds, grown by the margin and the
/// smooth union's bulge, then padded, inside the 4K frame.
fn plate_crop(hug: &fh6_core::Stencil, fill: &fh6_core::Stencil) -> Option<(u32, u32, u32, u32)> {
    let (a, b) = (hug.bounds()?, fill.bounds()?);
    let grow = 24.0 + 60.0;
    let x0 = (a.0.min(b.0) - grow - 240.0).clamp(0.0, W as f32);
    let y0 = (a.1.min(b.1) - grow - 180.0).clamp(0.0, H as f32);
    let x1 = (a.2.max(b.2) + grow + 240.0).clamp(0.0, W as f32);
    let y1 = (a.3.max(b.3) + grow + 240.0).clamp(0.0, H as f32);
    (x1 > x0 && y1 > y0).then_some((x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32))
}

/// The plate study (`--fit --plate-study FILE`; TJX via the Project Lead, 2026-12-15: "OSD do
/// way more research into the best way"). For every car in `FILE` (a JSON array of
/// `{"name", "backdrop", "hug", "fill", "dashes"}`, the stencils in 4K reference px as in
/// `car_profiles.json`): the stock binnacle, the plate of a car with no fit, the plate the
/// calibration learns, and the plate filling the binnacle (fill) and cut to the car's dials (hug,
/// its rev counter first: the dial the calibration finds),
/// with its light at rest and swung, alone and under the car's dashes, each where the app puts it:
/// set into the binnacle where it reads at that size, else at its own size and place
/// (`"dashes": true` for the study's three, a list of dash names for those, absent or `false` for
/// none) → `plate-study/<car>/<option>_<dash>.png`, plus the overlay alone (premultiplied) as
/// `ov_<option>.png` and each dash alone at its own size and place as `mask_<dash>.png` for
/// measuring. `"options"` (a list of option names) renders only those, with no masks; `"style"` is
/// the plate's style by its config name (`"CarbonFrosted"` when absent), `"strength"` how much it
/// hides in percent (100 when absent; less dims the car's own dials), and `"model"` the car's
/// name, which the learned plate's width goes by. A car with the dashes is cropped to
/// [`STUDY_CROP`], one without to [`plate_crop`]; `crop.txt` says which.
pub fn plate_study(
    gpu: &GpuContext,
    kit: &mut Kit,
    tokens: &Tokens,
    assets: Option<&Path>,
    file: &Path,
    out: &Path,
) -> Result<Vec<String>> {
    let cars: serde_json::Value = serde_json::from_str(&fs::read_to_string(file)?)?;
    let cars = cars
        .as_array()
        .ok_or("plate study: the file must hold a JSON array of cars")?;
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
        r2: None,
        state: STATES[1],
        saver: Saver::new()?,
    };
    let mut written = Vec::new();
    for car in cars {
        let name = car["name"].as_str().ok_or("plate study: a car without a name")?;
        let backdrop = car["backdrop"]
            .as_str()
            .ok_or_else(|| format!("plate study: {name} has no backdrop"))?;
        let hug: fh6_core::Stencil = serde_json::from_value(car["hug"].clone())?;
        let fill: fh6_core::Stencil = serde_json::from_value(car["fill"].clone())?;
        let (width, height, pixels) = fh6_kit::images::decode_png(&fs::read(backdrop)?)?;
        let bg = Arc::new(super::osd::fit_backdrop(&RgbaImage { width, height, pixels }));
        let world = super::osd::attach_world(gpu, ctx.kit, &bg);
        let dir = out.join("plate-study").join(name);
        fs::create_dir_all(&dir)?;
        // Only a car whose backdrop has the game's framing is shown with the dashes; a press
        // photo of the cabin gets its plates alone. `"dashes": true`
        // shows the study's three; a list of names shows those (the fit board's shipped dashes).
        let listed: Vec<ClusterTheme> = match &car["dashes"] {
            serde_json::Value::Array(names) => names
                .iter()
                .map(|n| {
                    serde_json::from_value::<ClusterTheme>(n.clone())
                        .map_err(|e| format!("plate study: {name}: {n} is not a dash name: {e}"))
                })
                .collect::<std::result::Result<_, _>>()?,
            serde_json::Value::Bool(true) => STUDY_DASHES.to_vec(),
            serde_json::Value::Null | serde_json::Value::Bool(false) => Vec::new(),
            other => {
                return Err(format!(
                    "plate study: {name}: \"dashes\" is true, false or a list of dash names, not {other}"
                )
                .into())
            }
        };
        let dashes: &[ClusterTheme] = &listed;
        let (x, y, w, h) = if dashes.is_empty() {
            plate_crop(&hug, &fill).ok_or_else(|| format!("plate study: {name} has an empty stencil"))?
        } else {
            STUDY_CROP
        };
        fs::write(dir.join("crop.txt"), format!("{x} {y} {w} {h}\n"))?;
        let only: Option<Vec<&str>> = car["options"]
            .as_array()
            .map(|names| names.iter().filter_map(serde_json::Value::as_str).collect());
        // Each dash alone, with no plate and no pool: its alpha marks the dash's own pixels.
        for &theme in dashes.iter().filter(|_| only.is_none()) {
            let cfg = AppConfig {
                void_pool_pct: 0,
                ..config(0, 0.0, 1.0)
            };
            let img = ctx.frame(&cfg, Some(theme), 30)?;
            let file = dir.join(format!("mask_{theme:?}.png"));
            put(&ctx.saver, &mut written, file, move || img.crop(x, y, w, h))?;
        }
        // The questions of 2026-12-15 (73% or 100%, round the dials or filling the binnacle) are
        // decided: 100% and filled, under the hood lip's shadow ("fill100lip", what ships). "nofit"
        // is what this car gets before it has a fit, "learned" the plate it gets once the
        // calibration has found its rev counter, "left" and "right" the plate with the key swung
        // all the way in a corner, "fill100" the plate without the lip's shadow.
        let shipped = scrim::PlateLook::DEFAULT;
        let empty = fh6_core::Stencil::EMPTY;
        let half = fh6_core::stencil::fill_half(car["model"].as_str().unwrap_or_default());
        let learned = hug
            .shapes()
            .first()
            .and_then(|dial| {
                let recess = recess_over(&bg, dial.bounds());
                fh6_core::Stencil::from_shapes(&[*dial]).binnacle_fill(half, recess)
            })
            .unwrap_or_default();
        let style: ScrimStyle = match car["style"].as_str() {
            Some(style) => style.parse().map_err(|e| format!("plate study: {name}: {e}"))?,
            None => ScrimStyle::CarbonFrosted,
        };
        let strength = match &car["strength"] {
            serde_json::Value::Null => 100,
            pct => pct
                .as_i64()
                .and_then(|pct| i32::try_from(pct).ok())
                .filter(|pct| (0..=100).contains(pct))
                .ok_or_else(|| {
                    format!("plate study: {name}: \"strength\" is a whole number from 0 to 100, not {pct}")
                })?,
        };
        let options = [
            ("stock", empty, 0, shipped),
            ("nofit", empty, strength, shipped),
            ("learned", learned, strength, shipped),
            ("fill100lip", fill, strength, shipped),
            ("left", fill, strength, shipped.swung(-1.0)),
            ("right", fill, strength, shipped.swung(1.0)),
            ("fill100", fill, strength, shipped.with_lip_shadow(0.0)),
            // The shipped look on the dials' own shapes (circles and rounded rectangles, no arch):
            // the lip shadow falls back to its level band there.
            ("hug100lip", hug, strength, shipped),
        ];
        if let Some(unknown) = only
            .iter()
            .flatten()
            .find(|name| options.iter().all(|(option, ..)| option != *name))
        {
            return Err(format!("plate study: {name}: there is no option {unknown}").into());
        }
        let wanted = |option: &str| only.as_ref().is_none_or(|names| names.contains(&option));
        for (option, stencil, pct, look) in options.into_iter().filter(|(option, ..)| wanted(option)) {
            ctx.look = look;
            let cfg = AppConfig {
                oem_dash_style: style,
                oem_gauge_shapes: stencil,
                oem_gauge_margin_px: 24.0,
                void_pool_pct: 82,
                ..config(pct, 0.0, 1.0)
            };
            let alone = Arc::new(ctx.frame(&cfg, None, 0)?);
            let (img, file) = (Arc::clone(&alone), dir.join(format!("ov_{option}.png")));
            put(&ctx.saver, &mut written, file, move || img.crop(x, y, w, h))?;
            let (under, file) = (Arc::clone(&bg), dir.join(format!("{option}_plate.png")));
            put(&ctx.saver, &mut written, file, move || {
                super::osd::over_image(&alone, &under).crop(x, y, w, h)
            })?;
            for &theme in dashes {
                let (img, under) = (ctx.frame(&cfg, Some(theme), 30)?, Arc::clone(&bg));
                let file = dir.join(format!("{option}_{theme:?}.png"));
                put(&ctx.saver, &mut written, file, move || {
                    super::osd::over_image(&img, &under).crop(x, y, w, h)
                })?;
            }
        }
        super::osd::clear_backing(ctx.kit);
        drop(world);
    }
    ctx.saver.finish()?;
    Ok(written)
}

/// How far the dark recess round `dial` reaches over it in the 4K backdrop `bg`, as the calibration
/// measures it in the game ([`fh6_core::gauge_learn::recess_over`]).
fn recess_over(bg: &RgbaImage, dial: (f32, f32, f32, f32)) -> f32 {
    let luma: Vec<f32> = bg
        .pixels
        .chunks_exact(4)
        .map(|px| {
            let [r, g, b] = [px[0], px[1], px[2]].map(|c| fh6_kit::color::srgb_to_linear(f32::from(c) / 255.0));
            0.2126 * r + 0.7152 * g + 0.0722 * b
        })
        .collect();
    fh6_core::gauge_learn::recess_over(dial, &luma, bg.width as usize, (0.0, 0.0), 1.0)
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
