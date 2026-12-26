//! Shared GPU harness for the integration tests (goldens and component shots): one headless
//! device and kit per test binary, bound to the repo tokens and the Phase 6 font pack.
#![allow(dead_code)]
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test harness: a GPU setup, readback or golden that fails should stop the test with its message"
)]

use fh6_clusters::review::{DriveContext, Driver, ReviewState};
use fh6_clusters::{housing, placement};
use fh6_core::{AppConfig, LimiterStyle};
use fh6_gpu::{AdapterSummary, GpuContext};
use fh6_kit::cluster::ClusterEntry;
use fh6_kit::testing::{compare, Offscreen, RgbaImage, Tolerance, OFFSCREEN_FORMAT};
use fh6_kit::{Kit, Layout, Logo, Painter, Palette, Rect, Shape, Tokens, View};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Golden and shot resolution (half of 4K; layouts scale with the target height).
pub const W: u32 = 1920;
/// See [`W`].
pub const H: u32 = 1080;
/// Size of the kit's work textures at the start of every dash's goldens: room for both views at this
/// resolution (the hood is cropped to 928 x 248, the cockpit to 768 x 329), in the kit's steps of 256.
const WORK: (u32, u32) = (1024, 512);
/// Frame time used to settle clusters.
pub const DT: f32 = 1.0 / 60.0;

/// The repository root.
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `tests/golden/images/`.
pub fn golden_dir() -> PathBuf {
    repo_root().join("tests/golden/images")
}

/// The device, kit and tokens shared by every test in one binary.
pub struct Gpu {
    /// Headless DX12 (or WARP) device.
    pub ctx: GpuContext,
    /// The kit, fonts loaded.
    pub kit: Kit,
    /// Repo tokens.
    pub tokens: Tokens,
    /// `assets/`.
    pub assets: PathBuf,
}

static GPU: OnceLock<Mutex<Gpu>> = OnceLock::new();

/// Locks the shared GPU (tests in one binary run one at a time on it).
pub fn gpu() -> MutexGuard<'static, Gpu> {
    let cell = GPU.get_or_init(|| {
        let ctx = GpuContext::headless().expect("a DX12 adapter or WARP");
        // The goldens bind to the repo tokens, so a token edit shows up as a visual diff.
        let tokens = Tokens::load(&repo_root().join("data/design_tokens.json")).expect("data/design_tokens.json");
        let mut kit = Kit::new(&ctx.device, &ctx.queue, tokens.clone()).expect("kit");
        let assets = repo_root().join("assets");
        let fonts = assets.join("fonts");
        if fonts.is_dir() {
            kit.fonts_mut().load_dir(&fonts).expect("assets/fonts");
            kit.bind_font_roles();
        }
        Mutex::new(Gpu {
            ctx,
            kit,
            tokens,
            assets,
        })
    });
    // A failed test poisons the lock; the GPU state is still usable for the next test.
    cell.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Gpu {
    /// Forgets what earlier drawings left in the shared kit and later pictures would show: the
    /// letters in the glyph atlas, and the size of the work textures. The next pictures are then the
    /// same drawn alone, in any order, and after another dash brings new faces.
    pub fn forget_earlier_drawings(&mut self) {
        self.kit.fonts_mut().forget_glyphs();
        self.kit.reset_work_size(&self.ctx.device, WORK);
    }

    /// Renders whatever `draw` records under `layout` into a `W` x `H` image (repeating the frame
    /// until every glyph is in the atlas).
    pub fn render(&mut self, layout: &Layout, mut draw: impl FnMut(&mut Painter<'_>, &Layout)) -> RgbaImage {
        let target = Offscreen::new(&self.ctx.device, layout.target.0, layout.target.1);
        let mut img = None;
        for _ in 0..16 {
            let missing = {
                draw(&mut self.kit.begin_frame(layout), layout);
                self.kit.scene().missing_glyph_count()
            };
            let mut encoder = self.ctx.device.create_command_encoder(&Default::default());
            self.kit.render(
                &self.ctx.device,
                &self.ctx.queue,
                &mut encoder,
                target.view(),
                OFFSCREEN_FORMAT,
                layout.target,
                1.0,
            );
            target.copy_out(&mut encoder);
            self.ctx.queue.submit(Some(encoder.finish()));
            img = Some(target.read(&self.ctx.device).expect("readback"));
            if missing == 0 {
                break;
            }
        }
        assert!(!self.ctx.has_failed(), "wgpu reported an error");
        img.expect("rendered")
    }

    /// Builds `entry`'s cluster, settles it on `state` in `view` and renders it at `W` x `H`,
    /// cropped to the view envelope plus a margin.
    pub fn render_cluster(&mut self, entry: &ClusterEntry, view: View, state: &ReviewState) -> RgbaImage {
        self.render_cluster_with(entry, view, state, &name_only(), false)
    }

    /// [`Self::render_cluster`] with `logo` in the logo zone, where the goldens have the name, and with
    /// the black of a dash blocker behind the dash when `blocker` is set, as in the game's cockpit.
    pub fn render_cluster_with(
        &mut self,
        entry: &ClusterEntry,
        view: View,
        state: &ReviewState,
        logo: &Logo,
        blocker: bool,
    ) -> RgbaImage {
        self.render_settled(entry, view, &settings(), logo, blocker, |driver, cluster, ctx| {
            driver.settle(cluster, state, ctx, 30, DT);
        })
    }

    /// [`Self::render_cluster`] with the dash's housing switched off, by the setting the OSD writes.
    pub fn render_cluster_unframed(&mut self, entry: &ClusterEntry, view: View, state: &ReviewState) -> RgbaImage {
        let mut cfg = settings();
        housing::set(&mut cfg, entry.theme, false);
        self.render_settled(entry, view, &cfg, &name_only(), false, |driver, cluster, ctx| {
            driver.settle(cluster, state, ctx, 30, DT);
        })
    }

    /// [`Self::render_cluster`] on review state `index` in a race (`review::RACE_STATES`,
    /// `Driver::settle_race`).
    pub fn render_cluster_race(&mut self, entry: &ClusterEntry, view: View, index: usize) -> RgbaImage {
        self.render_settled(entry, view, &settings(), &name_only(), false, |driver, cluster, ctx| {
            driver.settle_race(cluster, index, ctx, 30, DT);
        })
    }

    /// Builds `entry`, lets `settle` drive it under `cfg`, and renders it cropped to the view's envelope.
    fn render_settled(
        &mut self,
        entry: &ClusterEntry,
        view: View,
        cfg: &AppConfig,
        logo: &Logo,
        blocker: bool,
        settle: impl FnOnce(&mut Driver, &mut dyn fh6_kit::Cluster, &DriveContext<'_>),
    ) -> RgbaImage {
        let layout = placement::layout(entry.theme, cfg, &self.tokens, view, (W, H));
        let palette = Palette::family(&self.tokens, entry.family.key());
        self.kit.set_palette(palette);
        let assets = self.assets.clone();
        let mut cluster = {
            let mut setup = self.kit.setup(&self.ctx.device, &self.ctx.queue, Some(&assets));
            (entry.make)(&mut setup)
        };
        let tokens = self.tokens.clone();
        let ctx = DriveContext {
            config: cfg,
            palette: &palette,
            tokens: &tokens,
            fonts: self.kit.font_choice(None),
            logo,
            view,
            limiter_style: LimiterStyle::Strobe,
        };
        settle(&mut Driver::new(), cluster.as_mut(), &ctx);
        let img = self.render(&layout, |p, l| {
            if blocker {
                p.fill(&Shape::rect(l.envelope), palette.roles.oled_black);
            }
            cluster.draw(p, l);
        });
        let crop = envelope_crop(&layout, 24.0);
        img.crop(crop.0, crop.1, crop.2, crop.3).over([0, 0, 0])
    }
}

/// The settings every dash is drawn with: the defaults and a set driver name, so PorscheAnalog's
/// parked greeting does not follow the default.
fn settings() -> AppConfig {
    AppConfig {
        custom_driver_name: "TJX".into(),
        ..AppConfig::default()
    }
}

/// What the goldens have in the logo zone: the driver's name and no picture.
fn name_only() -> Logo {
    Logo {
        custom_name: "TJX".into(),
        ..Logo::default()
    }
}

/// The layout's envelope in target pixels, grown by `margin`, clamped to the target.
pub fn envelope_crop(layout: &Layout, margin: f32) -> (u32, u32, u32, u32) {
    let env = layout.envelope;
    let a = layout.to_target(env.min);
    let b = layout.to_target(env.max);
    let r = Rect::from_points(a, b);
    let x0 = (r.min.x - margin).max(0.0).floor() as u32;
    let y0 = (r.min.y - margin).max(0.0).floor() as u32;
    let x1 = (r.max.x + margin).min(layout.target.0 as f32).ceil() as u32;
    let y1 = (r.max.y + margin).min(layout.target.1 as f32).ceil() as u32;
    (x0, y0, x1.saturating_sub(x0).max(1), y1.saturating_sub(y0).max(1))
}

/// What the image goldens do on the adapter a test binary runs on.
///
/// The goldens are written and checked on Mesa's software Vulkan driver, lavapipe, in WSL on the PC
/// only (`docs/goldens.md`; TJX, 2026-11-29: "Cloud lavapipe only", and 2026-11-30: "WSL lavapipe
/// here"). Any other adapter (the PC's card, WARP)
/// draws near-black steps a level apart, so there the clusters are still rendered (a wgpu error or
/// a panic still fails the test) but nothing is compared or written, unless `FH6_GOLDEN_STRICT=1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoldenMode {
    /// Compare with `tests/golden/images/` (lavapipe, or any adapter under `FH6_GOLDEN_STRICT=1`).
    Check,
    /// Write `tests/golden/images/` (`FH6_UPDATE_GOLDEN` on lavapipe, or under `FH6_GOLDEN_STRICT=1`).
    Write,
    /// Render only: not the reference adapter, so the goldens are neither compared nor written.
    RenderOnly,
    /// `FH6_UPDATE_GOLDEN` on another adapter: refused, so card renders never overwrite lavapipe's.
    WriteRefused,
}

/// Whether `adapter` is the golden reference renderer: lavapipe, which names itself llvmpipe, on
/// wgpu's Vulkan backend as a CPU device.
pub fn is_reference_adapter(adapter: &AdapterSummary) -> bool {
    let named = |s: &str| {
        let s = s.to_ascii_lowercase();
        s.contains("llvmpipe") || s.contains("lavapipe")
    };
    adapter.backend == "Vulkan" && adapter.device_type == "Cpu" && (named(&adapter.name) || named(&adapter.driver))
}

/// The [`GoldenMode`] for `adapter` and the environment (`FH6_UPDATE_GOLDEN`, `FH6_GOLDEN_STRICT`).
pub fn golden_mode(adapter: &AdapterSummary) -> GoldenMode {
    let update = std::env::var_os("FH6_UPDATE_GOLDEN").is_some();
    let strict = std::env::var("FH6_GOLDEN_STRICT").is_ok_and(|v| v == "1");
    let mode = match (is_reference_adapter(adapter) || strict, update) {
        (true, true) => GoldenMode::Write,
        (true, false) => GoldenMode::Check,
        (false, true) => GoldenMode::WriteRefused,
        (false, false) => GoldenMode::RenderOnly,
    };
    // One line per test binary: the adapter is the evidence a golden run quotes (DGM13).
    static NOTE: std::sync::Once = std::sync::Once::new();
    NOTE.call_once(|| match mode {
        GoldenMode::RenderOnly => println!(
            "image goldens are checked on lavapipe only (TJX, 2026-11-29: \"Cloud lavapipe only\"); \
             rendered on {adapter} without comparing (FH6_GOLDEN_STRICT=1 compares anyway)"
        ),
        _ => println!("image goldens: {mode:?} on {adapter}"),
    });
    mode
}

/// Compares `img` with `tests/golden/images/<name>.png`, or writes it there, as `mode` says.
/// Returns the failure text, if any.
pub fn check_golden(name: &str, img: &RgbaImage, mode: GoldenMode) -> Option<String> {
    let path = golden_dir().join(format!("{name}.png"));
    match mode {
        GoldenMode::Check => {}
        GoldenMode::RenderOnly => return None,
        GoldenMode::WriteRefused => {
            return Some(format!(
                "{name}: goldens are written on lavapipe only (TJX, 2026-11-29: \"Cloud lavapipe only\"), \
                 not on this adapter; FH6_GOLDEN_STRICT=1 writes anyway"
            ))
        }
        GoldenMode::Write => {
            return img
                .save_png(&path)
                .err()
                .map(|e| format!("{name}: writing the golden failed: {e}"));
        }
    }
    if !path.exists() {
        return Some(format!("{name}: golden missing (run with FH6_UPDATE_GOLDEN=1)"));
    }
    let golden = match RgbaImage::load_png(&path) {
        Ok(g) => g,
        Err(e) => return Some(format!("{name}: reading the golden failed: {e}")),
    };
    let diff = compare(img, &golden, Tolerance::default());
    if diff.pass {
        let _ = std::fs::remove_file(golden_dir().join(format!("{name}.actual.png")));
        return None;
    }
    let actual = golden_dir().join(format!("{name}.actual.png"));
    let _ = img.save_png(&actual);
    Some(format!(
        "{name}: {:.2}% of pixels differ (mean dE {:.2}, max {:.1}); wrote {}",
        diff.fraction_over * 100.0,
        diff.mean,
        diff.max,
        actual.display()
    ))
}

/// Writes a component shot to `target/component-shots/<name>.png` for visual review and returns
/// its path.
pub fn save_shot(name: &str, img: &RgbaImage) -> PathBuf {
    let dir = repo_root().join("target/component-shots");
    let path = dir.join(format!("{name}.png"));
    img.over([0, 0, 0]).save_png(&path).expect("write shot");
    path
}

/// A centred layout for component shots: anchor in the middle of a `W` x `H` target at 4K
/// authoring scale (local units = 4K px).
pub fn shot_layout() -> Layout {
    Layout::centered(fh6_kit::vec2(W as f32 * 0.5, H as f32 * 0.5), H as f32 / 2160.0, (W, H))
}

/// True if `path` exists (helper for tests that want an optional asset).
pub fn exists(path: &Path) -> bool {
    path.exists()
}
